//! The organisation door (rung 0, 2026-12-09; docs/reference/research/2026-12-08-org-round8/design.md,
//! section 3, D2 and D5): the relay's half.
//!
//! An organisation's change notes are ordinary sealed DMs (`dm_put`). Each member's app gives every
//! other member an ORGANISATION PASS (pq_crypto `build_org_pass`): "notes from you to me may come in,
//! until day N". A `dm_put` carrying the RECIPIENT's valid, unwithdrawn, unexpired pass for the
//! sender comes in free whatever the recipient's message audience ("who can reach me"), because the
//! recipient consented on the accept card. Everything else still applies: the envelope size, the
//! sealed-v2 rule, bots, mute and the DM rate (T1 to T4 and T8). An invalid pass is refused as reach
//! (the door decides alone: an app holding the recipient's pass uses it, otherwise the friendship
//! path, never both at once).
//!
//! WHAT THE RELAY KEEPS: on the note's mailbox row, the door word, the pass's serial and its last day
//! (storage/dms.rs `DoorMark`), handed back to the recipient on `dm_new` and in every fetch item as
//! `"door":"org","pass":"<serial>","until":<day>`, so its app can tell door mail from ordinary mail
//! and which of its passes was used. In memory only: each sender's door bytes today, held to the
//! server's `door_day_mib` (256 by default; past it `dm_put_refused` reason `door_budget`), never per
//! pair, and a restart starts it again (as handlers/dm_rate.rs keeps its rate). A sender's
//! self-copies (`"door":"org"` without a pass, to their own key) are marked and expire alike but
//! spend nothing.
//!
//! WITHDRAWALS (D5): `cert_revoke` with `org` ("switch" or "removal", a removal with its `tag`)
//! records an organisation row (storage/org_rows.rs, every rule there); `cert_list` gives the
//! signed-in key its own rows; `cert_restore {serial, org}` deletes one of the kind it names (a
//! switch keeping a removal row beneath it turns back into that row). All three act only on the
//! signed-in key's own rows, under its keyed fingerprint, never the key.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use humanity_protocol::pq_crypto::{friend_cert_serial_ok, parse_org_pass, verify_org_pass, ORG_PASS_MAX_LEN};
use serde::{Deserialize, Serialize};

use crate::relay::handlers::dm_answer::DmPutRefusal;
use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::dms::{unix_day_now, DoorMark, DOOR_ORG, DOOR_ORG_PASS};
use crate::relay::storage::{OrgKind, OrgRestore, OrgWithdrawal};

/// What a `dm_put` adds for the door (flattened into it, so each is a top-level field): the
/// recipient's pass for the sender, the door word on a self-copy, and whether the note carries a
/// pass of its own (then it waits the DM lifetime, 30 days, instead of the door's 7, D7).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DoorPut {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub org_pass: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub door: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub carries_pass: bool,
}

/// What a delivered note says about the door (flattened into `dm_new` and each fetch item): nothing
/// on an ordinary DM; `door` "org" on a door note, with `pass` (the serial) and `until` when it came
/// through a pass (a self-copy needs none).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DoorTag {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub door: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pass: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<i64>,
}

impl DoorTag {
    /// The tag of a stored mark. Both stored words deliver as "org": the receiving app reads the
    /// pass a note carries from inside it; `org-pass` only sets how long the row waits.
    pub fn of(mark: Option<&DoorMark>) -> Self {
        match mark {
            None => DoorTag::default(),
            Some(m) => DoorTag { door: Some(DOOR_ORG.to_string()), pass: m.serial.clone(), until: m.until },
        }
    }
}

/// A sender as the budget map keys it: the BLAKE3 hash of its key, 32 bytes (a signed-in key is
/// 3,904 hex characters: 100,000 of them held 390 MB of text, the delivery critic's finding 10).
type BudgetKey = [u8; 32];

fn budget_key(sender: &str) -> BudgetKey {
    *blake3::hash(sender.as_bytes()).as_bytes()
}

/// Each sender's door bytes today, in memory: BLAKE3(key) -> (Unix day, bytes).
#[derive(Default)]
pub struct DoorBudget {
    spent: Mutex<HashMap<BudgetKey, (i64, u64)>>,
}

/// At most this many senders' counts are kept; past it, counts of earlier days go first (they are
/// spent anyway), then the smallest tenth of today's spenders are evicted in one pass (D2 of the
/// round-8 design, v16). The map is never cleared: clearing it reset every sender's day, the largest
/// spender's too, whenever about 100,000 keys holding a pass from one account sent a note each
/// (BUG-500). A sender evicted had spent least, so it restarts from zero having lost the least; and
/// evicting a tenth at once means the next 10,000 new senders come in without another scan (one
/// sender at a time cost 406 to 477 microseconds a new key under the lock, BUG-509).
pub const DOOR_BUDGET_KEYS_MAX: usize = 100_000;

impl DoorBudget {
    /// Spend `bytes` of `sender`'s door budget on `today`, out of `limit` bytes. False, spending
    /// nothing, when it would go past.
    pub fn spend(&self, sender: &str, bytes: u64, today: i64, limit: u64) -> bool {
        self.spend_within(sender, bytes, today, limit, DOOR_BUDGET_KEYS_MAX)
    }

    /// [`Self::spend`] with the map held to `keys_max` senders (a test uses a small one).
    pub fn spend_within(&self, sender: &str, bytes: u64, today: i64, limit: u64, keys_max: usize) -> bool {
        let key = budget_key(sender);
        let mut map = self.spent.lock().unwrap_or_else(|p| p.into_inner());
        if map.len() >= keys_max && !map.contains_key(&key) {
            map.retain(|_, (day, _)| *day == today);
            if map.len() >= keys_max {
                evict_smallest_tenth(&mut map);
            }
        }
        let entry = map.entry(key).or_insert((today, 0));
        if entry.0 != today {
            *entry = (today, 0);
        }
        if entry.1 + bytes > limit {
            return false;
        }
        entry.1 += bytes;
        true
    }

    /// The door bytes `sender` spent on `today` (0 for a sender not counted today): the relay states
    /// it in every `dm_batch` and in the answer to each door note, so every device of a key reckons
    /// its reserve from the one count (BUG-504).
    pub fn spent_today(&self, sender: &str, today: i64) -> u64 {
        let map = self.spent.lock().unwrap_or_else(|p| p.into_inner());
        map.get(&budget_key(sender)).filter(|(day, _)| *day == today).map_or(0, |(_, b)| *b)
    }

    /// How many senders are counted, and whether `sender` is one (for the tests).
    #[cfg(test)]
    pub fn holds(&self, sender: &str) -> (usize, bool) {
        let map = self.spent.lock().unwrap_or_else(|p| p.into_inner());
        (map.len(), map.contains_key(&budget_key(sender)))
    }
}

/// Evict the smallest tenth of the spenders in one pass: the spend at the tenth's boundary is found
/// by selection (linear), and everything at or under it goes, up to a tenth.
fn evict_smallest_tenth(map: &mut HashMap<BudgetKey, (i64, u64)>) {
    let tenth = (map.len() / 10).max(1);
    let mut spends: Vec<u64> = map.values().map(|(_, b)| *b).collect();
    let (below, bound, _) = spends.select_nth_unstable(tenth - 1);
    let bound = *bound;
    // Everything under the boundary spend goes; of those AT it, only enough to make up the tenth (a
    // spend shared by many senders must not let one smaller go in place of a larger, so the
    // smaller ones are never left to the map's order).
    let mut at_bound = tenth - below.iter().filter(|b| **b < bound).count();
    map.retain(|_, (_, b)| {
        if *b < bound {
            false
        } else if *b == bound && at_bound > 0 {
            at_bound -= 1;
            false
        } else {
            true
        }
    });
}

/// The relay's day, in Unix days: what passes are minted from (every `dm_batch` states it) and
/// checked against, and what organisation rows are dated by.
pub fn today() -> i64 {
    unix_day_now()
}

/// This server's daily door allowance per sender, in MiB (`door_day_mib`, 256 unless the admin set
/// another; at least 1). Every `dm_batch` states it beside `today`, so the apps keep their reserve
/// against this server's own allowance (BUG-499).
pub fn day_mib(state: &Arc<RelayState>) -> i64 {
    state.db.get_server_settings().map(|s| s.door_day_mib).unwrap_or(256).max(1)
}

/// The organisation pass `text` that `issuer` (the recipient: the frame's `to`) gave `grantee` (the
/// signed-in sender, never a key the message names), if it is good here today and not withdrawn:
/// (serial, until). The audience is asked first (no signature check), the withdrawal last.
pub fn org_pass_of(state: &Arc<RelayState>, issuer: &str, grantee: &str, text: &str, today: i64) -> Option<(String, i64)> {
    if text.is_empty() || text.len() > ORG_PASS_MAX_LEN {
        return None;
    }
    let (claimed, _) = parse_org_pass(text).ok()?;
    crate::relay::audience::pass_is_for_here(state, &claimed.aud)?;
    let pass = verify_org_pass(issuer, grantee, text, today).ok()?;
    if state.db.org_pass_withdrawn(issuer, &pass.serial, today) {
        return None;
    }
    Some((pass.serial, pass.until))
}

/// What the door says about one `dm_put` (handlers/msg_handlers.rs `deposit_dm`, after the mute
/// check): `Ok(None)` for an ordinary DM (the reach gate decides), `Ok(Some(mark))` for a door note
/// let in (free; `mark` is kept on its row), or the refusal. An invalid pass refuses as reach, and the
/// sender is told as for any reach refusal.
pub fn check(state: &Arc<RelayState>, sender: &str, to: &str, put: &DoorPut) -> Result<Option<DoorMark>, DmPutRefusal> {
    if to == sender {
        // A self-copy: the door word alone, no pass, nothing spent.
        return Ok((put.door.as_deref() == Some(DOOR_ORG)).then(|| DoorMark { door: DOOR_ORG.to_string(), serial: None, until: None }));
    }
    let Some(text) = put.org_pass.as_deref() else { return Ok(None) };
    let today = today();
    match org_pass_of(state, to, sender, text, today) {
        Some((serial, until)) => {
            let door = if put.carries_pass { DOOR_ORG_PASS } else { DOOR_ORG };
            Ok(Some(DoorMark { door: door.to_string(), serial: Some(serial), until: Some(until) }))
        }
        None => {
            let _ = state.broadcast_tx.send(RelayMessage::ReachRefused {
                sender: sender.to_string(),
                kind: "message".to_string(),
                to: to.to_string(),
                request: false,
            });
            Err(DmPutRefusal::Reach)
        }
    }
}

/// Spend a door note's bytes from its sender's day (self-copies spend nothing). Called once the rate
/// limiter let the note through, so a slowed send spends nothing.
pub fn spend(state: &Arc<RelayState>, sender: &str, to: &str, mark: Option<&DoorMark>, bytes: usize) -> Result<(), DmPutRefusal> {
    if mark.is_none() || to == sender {
        return Ok(());
    }
    let mib = day_mib(state) as u64;
    if state.reach.door.spend(sender, bytes as u64, today(), mib * 1024 * 1024) {
        Ok(())
    } else {
        Err(DmPutRefusal::DoorBudget)
    }
}

/// The row kind a frame's `org` field names.
fn kind_of(raw: &serde_json::Value) -> Option<OrgKind> {
    raw.get("org").and_then(|v| v.as_str()).and_then(OrgKind::from_word)
}

/// A removal row's tag: 32 lowercase hex characters (pq_crypto `org_pass_tag`), as a serial is.
fn tag_ok(tag: &str) -> bool {
    friend_cert_serial_ok(tag)
}

/// `cert_revoke {serial, org, tag?}` from `my_key`, when it names `org`: records the organisation
/// row and answers `cert_revoked {serial, org, org_until}` to the key alone. True when the frame was
/// an organisation one (handled here), false to leave it to the friendship path.
pub fn handle_org_revoke(state: &Arc<RelayState>, my_key: &str, raw: &serde_json::Value, serial: &str) -> bool {
    let Some(org) = raw.get("org") else { return false };
    let tell = |message: &str| {
        let _ = state.broadcast_tx.send(RelayMessage::Private { to: my_key.to_string(), message: message.to_string() });
    };
    let Some(kind) = org.as_str().and_then(OrgKind::from_word) else {
        tell("Withdrawal refused: an organisation withdrawal is a switch or a removal.");
        return true;
    };
    let tag = raw.get("tag").and_then(|v| v.as_str());
    if kind == OrgKind::Removal && !tag.is_some_and(tag_ok) {
        tell("Withdrawal refused: a removal row carries its tag.");
        return true;
    }
    let tag = if kind == OrgKind::Removal { tag } else { None };
    match state.db.withdraw_org_pass(my_key, serial, kind, tag, today()) {
        Ok(OrgWithdrawal::Recorded { org_until } | OrgWithdrawal::Moved { org_until } | OrgWithdrawal::SwitchOverRemoval { org_until }) => {
            let _ = state.broadcast_tx.send(RelayMessage::CertRevoked { to: my_key.to_string(), serial: serial.to_string(), org: Some(kind.word().to_string()), org_until: Some(org_until) });
        }
        // Nothing to change, and the serial stays withdrawn: confirmed like a recorded one.
        Ok(OrgWithdrawal::SwitchStands | OrgWithdrawal::Friendship) => {
            let _ = state.broadcast_tx.send(RelayMessage::CertRevoked { to: my_key.to_string(), serial: serial.to_string(), org: Some(kind.word().to_string()), org_until: None });
        }
        Ok(OrgWithdrawal::Full) => {
            let _ = state.broadcast_tx.send(RelayMessage::CertRefused { to: my_key.to_string(), serial: serial.to_string(), reason: "full".to_string() });
        }
        Ok(OrgWithdrawal::CannotKeep) => tracing::error!("organisation passes: a withdrawal was not recorded: this run cannot keep its erased-accounts.key secret"),
        Err(e) => tracing::error!("organisation passes: could not record a withdrawal: {e}"),
    }
    true
}

/// `cert_list`: the signed-in key's own organisation rows, with the relay's day.
pub fn handle_cert_list(state: &Arc<RelayState>, my_key: &str) {
    if my_key.starts_with("bot_") {
        return;
    }
    let today = today();
    let rows = state
        .db
        .org_rows_of(my_key, today)
        .into_iter()
        .map(|r| {
            let mut row = serde_json::json!({ "serial": r.serial, "org": r.kind.word(), "org_until": r.org_until });
            if let Some(tag) = r.tag {
                row["tag"] = tag.into();
            }
            if let Some(under) = r.under_until {
                row["under_until"] = under.into();
            }
            row
        })
        .collect();
    let _ = state.broadcast_tx.send(RelayMessage::CertRows { to: my_key.to_string(), today, rows });
}

/// `cert_restore {serial, org}`: delete the signed-in key's own organisation row of the kind named
/// (a switch keeping a removal row beneath it turns back into that row). Answers
/// `cert_restored {serial, org, kept}`: `kept` is the removal row's day when one came back.
pub fn handle_cert_restore(state: &Arc<RelayState>, my_key: &str, raw: &serde_json::Value) {
    if my_key.starts_with("bot_") {
        return;
    }
    let serial = raw.get("serial").and_then(|v| v.as_str()).unwrap_or("");
    let Some(kind) = kind_of(raw).filter(|_| friend_cert_serial_ok(serial)) else {
        let _ = state.broadcast_tx.send(RelayMessage::Private { to: my_key.to_string(), message: "Restore refused: name a pass serial and its kind (switch or removal).".to_string() });
        return;
    };
    let kept = match state.db.restore_org_pass(my_key, serial, kind, today()) {
        Ok(OrgRestore::BackToRemoval { org_until }) => Some(org_until),
        Ok(OrgRestore::Deleted | OrgRestore::Nothing) => None,
        Ok(OrgRestore::CannotKeep) => return tracing::error!("organisation passes: a restore was not recorded: this run cannot keep its erased-accounts.key secret"),
        Err(e) => return tracing::error!("organisation passes: could not restore a row: {e}"),
    };
    let _ = state.broadcast_tx.send(RelayMessage::CertRestored { to: my_key.to_string(), serial: serial.to_string(), org: kind.word().to_string(), kept });
}

#[cfg(test)]
#[path = "door_tests.rs"]
mod tests;
