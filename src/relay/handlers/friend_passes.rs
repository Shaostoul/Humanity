//! Friendship passes at the relay (v2, 2026-10-09, docs/design/blocking-and-safe-mode.md 10b).
//!
//! Two jobs, both small:
//!
//! - [`friend_pass`]: the one check every contact path makes (dm_put, holding something out,
//!   voice_call, a dc_offer, a profile request), and the door of a home open to friends (home_guests.rs). It takes the pass's audience only when it is
//!   one of the relay's OWN names and the presenter may use it (audience.rs `pass_is_for_here`,
//!   v3, 2026-11-21), rebuilds the rest of the signed words from the relay's own facts (the
//!   person being reached as issuer, the sender's signed-in socket key as grantee), so a pass
//!   given at another server (one claiming this relay's did:hum included), by someone else or to
//!   someone else does not count, and then asks the withdrawal list whether the issuer has taken
//!   it back.
//! - [`handle_cert_revoke`]: `{"type":"cert_revoke","serial":"<32 lowercase hex>"}` from the
//!   issuer's own signed-in socket withdraws the pass with that serial. The issuer is the socket
//!   key, so no further signature is needed and nobody can withdraw a pass they did not give.
//!   The answer, `cert_revoked {serial}`, goes to the issuer's own devices, which stop resending
//!   it; a withdrawal sent while offline waits in the client until one is answered. The row is
//!   kept under a keyed fingerprint of the issuer's key, not the key, and outlives an account
//!   erase (storage/friend_passes.rs). A run that cannot keep that fingerprint's secret records
//!   nothing and confirms nothing, and counts every pass as withdrawn until it can.
//!
//! Until step B ("who can reach me") ships, a pass only does what v1's certificate did: a valid
//! one lifts the stranger's daily budget on DMs.
//! voice_call and dc_offer read it and refuse nothing new.

use std::sync::Arc;

use humanity_protocol::pq_crypto::{friend_cert_serial_ok, parse_friend_cert, verify_friend_cert, FriendPass};
use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::FriendCertWithdrawal;

/// The pass `cert` that `issuer` (the person being reached) gave `grantee` (the sender: always
/// the signed-in socket's key, never a key the message names), if it is good here and not
/// withdrawn. None for no pass, a pass made out at another server address (or naming a loopback
/// or LAN name of this one from a client not there), a pass that does not check out, or one its
/// issuer took back. The audience is asked first: it costs no signature check.
pub fn friend_pass(state: &Arc<RelayState>, issuer: &str, grantee: &str, cert: Option<&str>) -> Option<FriendPass> {
    let cert = cert.filter(|c| !c.is_empty())?;
    let (claimed, _) = parse_friend_cert(cert).ok()?;
    crate::relay::audience::pass_is_for_here(state, &claimed.aud)?;
    let pass = verify_friend_cert(issuer, grantee, cert).ok()?;
    if state.db.friend_cert_withdrawn(issuer, &pass.serial) {
        return None;
    }
    Some(pass)
}

/// The pass `cert` that any of `owners` (the keys one name is registered to: one person's devices,
/// each a key of its own) gave `grantee`, as [`friend_pass`] checks it: verified against the key
/// that gave it, and withdrawn when that key took it back (storage/friend_passes.rs, the module
/// note: a withdrawal is its key's, whatever names the key holds). The same check every reach gate
/// makes (handlers/reach.rs, which call [`friend_pass`]).
pub fn friend_pass_from_owner(state: &Arc<RelayState>, owners: &[String], grantee: &str, cert: Option<&str>) -> Option<FriendPass> {
    owners.iter().find_map(|owner| friend_pass(state, owner, grantee, cert))
}

/// For tests: mint the pass `issuer_hex` (whose BIP39 seed is `issuer_seed`) gives `grantee` on
/// THIS relay (for a name of it any client may use), with a fresh serial and the defaults two new
/// friends get. Returns (pass, serial).
#[cfg(test)]
pub(crate) fn test_pass(state: &Arc<RelayState>, issuer_seed: &[u8], issuer_hex: &str, grantee: &str) -> (String, String) {
    use humanity_protocol::pq_crypto::{build_friend_cert, new_friend_cert_serial, FRIEND_PASS_DEFAULT_MAY};
    let aud = crate::relay::audience::test_pass_audience(state);
    let serial = new_friend_cert_serial().expect("randomness");
    let pass = build_friend_cert(issuer_seed, &aud, issuer_hex, grantee, &serial, &FRIEND_PASS_DEFAULT_MAY).expect("a pass");
    (pass, serial)
}

/// Today, in Unix days: all a withdrawal row keeps of when it was made.
fn today() -> i64 {
    (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() / 86_400) as i64
}

/// `cert_revoke {serial}`: the signed-in `my_key` takes back the pass it gave with `serial`.
pub async fn handle_cert_revoke(state: &Arc<RelayState>, my_key: &str, raw: &serde_json::Value) {
    let tell = |message: &str| {
        let _ = state.broadcast_tx.send(RelayMessage::Private { to: my_key.to_string(), message: message.to_string() });
    };
    let serial = raw.get("serial").and_then(|v| v.as_str()).unwrap_or("");
    if !friend_cert_serial_ok(serial) {
        tell("Withdrawal refused: that is not a pass or permit serial.");
        return;
    }
    // A bot has no seed, so it never gave anyone a pass.
    if my_key.starts_with("bot_") {
        return;
    }
    // An organisation pass's withdrawal (`org` named): counted apart (handlers/door.rs).
    if super::door::handle_org_revoke(state, my_key, raw, serial) {
        return;
    }
    match state.db.withdraw_friend_cert(my_key, serial, today()) {
        Ok(FriendCertWithdrawal::Recorded | FriendCertWithdrawal::AlreadyWithdrawn) => {
            let _ = state.broadcast_tx.send(RelayMessage::CertRevoked { to: my_key.to_string(), serial: serial.to_string(), org: None, org_until: None });
            super::names_shown::taken_back(state, my_key, serial).await;
        }
        Ok(FriendCertWithdrawal::TooMany) => {
            tell("Withdrawal refused: this server already keeps the most pass and permit withdrawals it holds for one account.");
        }
        // Not confirmed, so the issuer's client keeps resending until a run can keep it. Every
        // pass counts as withdrawn meanwhile (storage/friend_passes.rs), so nothing is lost by
        // waiting. Said once per attempt in the log, never to the person (it is the server's
        // file to fix, and their app retries by itself).
        Ok(FriendCertWithdrawal::CannotKeep) => {
            tracing::error!("friend passes: a withdrawal was not recorded: this run cannot keep its erased-accounts.key secret");
        }
        Err(e) => tracing::error!("friend passes: could not record a withdrawal: {e}"),
    }
}
