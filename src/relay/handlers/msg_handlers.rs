//! Message handler functions extracted from handle_connection's match arms.
//! Each function handles one logical group of WebSocket message types.
//! Pure refactor — no behavior changes.

use std::collections::HashSet;
use std::sync::Arc;

use rand::RngExt;

use crate::relay::relay::*;
// The handler test modules below reach it through `use super::*`.
#[cfg(test)]
use crate::relay::storage::Storage;
use crate::relay::handlers::broadcast::*;
use crate::relay::handlers::reach::{self, DM_KNOCKS_PER_DAY};
use crate::relay::handlers::dm_rate;
use crate::relay::handlers::dm_answer::{answer_dm_put_stating, answered_ref, DmPutRefusal};

// ── Sync handlers (raw JSON, not RelayMessage enum) ──

/// Whether `data` is a settings-sync copy the website sealed (AES-256-GCM under a key from the
/// person's recovery phrase, web/chat/app.js `encryptSyncData`): `{v: 1, iv, encrypted}` with a
/// 12-byte nonce and at least the 16-byte tag, in base64. The server cannot open one and keeps
/// nothing else (BUG-283, 2026-11-07: a website with no key sent the notes, to-dos, garden and
/// settings unsealed, and they were stored as sent, readable by the server's operator).
pub fn is_sealed_sync_blob(data: &str) -> bool {
    use base64::{engine::general_purpose::STANDARD as B64, Engine};
    let Ok(v) = serde_json::from_str::<serde_json::Value>(data) else { return false };
    let b64 = |field: &str| v.get(field).and_then(|x| x.as_str()).and_then(|s| B64.decode(s).ok());
    v.get("v").and_then(|x| x.as_u64()) == Some(1)
        && b64("iv").is_some_and(|iv| iv.len() == 12)
        && b64("encrypted").is_some_and(|ct| ct.len() >= 16)
}

pub async fn handle_sync_save(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    if let Some(data) = raw.get("data").and_then(|d| d.as_str()) {
        if data.len() > 512 * 1024 {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: "Sync data too large (max 512KB).".to_string(),
            };
            let _ = state.broadcast_tx.send(private);
        } else if !is_sealed_sync_blob(data) {
            // Never kept unsealed (BUG-283). The website of today never sends one; this answers
            // an older copy of it still open in a browser.
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: "Your notes and settings were not kept: this server keeps them only sealed with your key.".to_string(),
            };
            let _ = state.broadcast_tx.send(private);
        } else {
            if let Err(e) = state.db.save_user_data(my_key, data) {
                tracing::error!("Failed to save user data: {e}");
            }
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: "sync_ack".to_string(),
            };
            let _ = state.broadcast_tx.send(private);
        }
    }
}

pub async fn handle_sync_load(
    state: &Arc<RelayState>,
    my_key: &str,
) {
    match state.db.load_user_data(my_key) {
        Ok(Some((data, updated_at))) => {
            let resp = serde_json::json!({
                "type": "sync_data",
                "data": data,
                "updated_at": updated_at
            });
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: format!("__sync_data__:{}", resp.to_string()),
            };
            let _ = state.broadcast_tx.send(private);
        }
        Ok(None) => {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: "__sync_data__:null".to_string(),
            };
            let _ = state.broadcast_tx.send(private);
        }
        Err(e) => {
            tracing::error!("Failed to load user data: {e}");
        }
    }
}

// Full-PQ: the Ed25519 dual-sign key-rotation handler was removed.
// Keys derive deterministically from the BIP39 seed; "rotation" = restore
// from a new seed. The `key_rotations` table is left inert (the Inc6
// fresh-schema wipe simply won't carry it forward meaningfully).

// ── Skill handlers ──

pub async fn handle_skill_update(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    if let (Some(skill_id), Some(reality_xp), Some(fantasy_xp), Some(level)) = (
        raw.get("skill_id").and_then(|v| v.as_str()),
        raw.get("reality_xp").and_then(|v| v.as_f64()),
        raw.get("fantasy_xp").and_then(|v| v.as_f64()),
        raw.get("level").and_then(|v| v.as_i64()),
    ) {
        let _ = state.db.upsert_skill(my_key, skill_id, reality_xp, fantasy_xp, level as i32);
    }
}

pub async fn handle_skill_verify_request(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    if let (Some(skill_id), Some(to_name)) = (
        raw.get("skill_id").and_then(|v| v.as_str()),
        raw.get("to_name").and_then(|v| v.as_str()),
    ) {
        let level = raw.get("level").and_then(|v| v.as_i64()).unwrap_or(0);
        let from_name = {
            let peers = state.peers.read().await;
            peers.get(my_key).and_then(|p| p.display_name.clone()).unwrap_or_else(|| "Someone".to_string())
        };
        // Find target key by name
        if let Ok(Some(true)) = state.db.check_name(to_name, "") {
            // Name exists but belongs to someone else — good, find them
        }
        let target_key = {
            let peers = state.peers.read().await;
            peers.iter().find(|(_, p)| p.display_name.as_deref() == Some(to_name)).map(|(k, _)| k.clone())
        };
        if let Some(tk) = target_key {
            let msg = format!("__skill_verify_req__:{{\"from_key\":\"{}\",\"from_name\":\"{}\",\"skill_id\":\"{}\",\"level\":{}}}", my_key, from_name, skill_id, level);
            let private = RelayMessage::Private {
                to: tk,
                message: msg,
            };
            let _ = state.broadcast_tx.send(private);
        }
    }
}

pub async fn handle_skill_verify_response(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    if let (Some(skill_id), Some(to_key), Some(approved)) = (
        raw.get("skill_id").and_then(|v| v.as_str()),
        raw.get("to_key").and_then(|v| v.as_str()),
        raw.get("approved").and_then(|v| v.as_bool()),
    ) {
        if approved {
            let note = raw.get("note").and_then(|v| v.as_str()).unwrap_or("Verified");
            let _ = state.db.store_skill_verification(skill_id, my_key, to_key, note);
            let from_name = {
                let peers = state.peers.read().await;
                peers.get(my_key).and_then(|p| p.display_name.clone()).unwrap_or_else(|| "Someone".to_string())
            };
            let msg = format!("__skill_verify_resp__:{{\"from_key\":\"{}\",\"from_name\":\"{}\",\"skill_id\":\"{}\",\"approved\":true,\"note\":\"{}\"}}", my_key, from_name, skill_id, note);
            let private = RelayMessage::Private {
                to: to_key.to_string(),
                message: msg,
            };
            let _ = state.broadcast_tx.send(private);
        }
    }
}

pub async fn handle_skill_endorsements_request(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    let target_key = raw.get("user_key")
        .and_then(|v| v.as_str())
        .unwrap_or(my_key)
        .to_string();
    if let Ok(counts) = state.db.get_skill_endorsement_counts(&target_key) {
        let entries: Vec<serde_json::Value> = counts.into_iter().map(|(skill_id, count, endorser)| {
            serde_json::json!({ "skill_id": skill_id, "count": count, "last_endorser": endorser })
        }).collect();
        let payload = serde_json::json!({ "type": "skill_endorsements", "user_key": target_key, "endorsements": entries }).to_string();
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: format!("__skill_endorsements__:{}", payload),
        };
        let _ = state.broadcast_tx.send(private);
    }
}

// ── Raw JSON task handlers (from the raw JSON type match, not RelayMessage) ──
//
// WHO MAY CHANGE THE BOARD (BUG-221, 2026-11-01). `task_create`, `task_update` and `task_comment`
// are matched as raw messages BEFORE the RelayMessage enum is tried (relay.rs), so the enum
// handlers' role checks below never ran for them, and these three checked nothing: anyone signed
// in could create a task or edit any task. Each now asks for exactly what its enum twin asks,
// through the same two answers.

/// Whether `role` is an admin's: `admin`, or the server's `owner`, who counts as an admin
/// everywhere the relay checks for one (BUG-330, 2026-11-20: `mod_action_refusal` left the owner
/// out; the marketplace, review, project and voice channel checks below did too until hide and
/// keep's rung 5, BUG-332).
pub(crate) fn is_admin_role(role: &str) -> bool {
    matches!(role, "admin" | "owner")
}

/// Whether `role` is an admin's or a moderator's (both spellings, as the relay accepts both).
pub(crate) fn is_staff_role(role: &str) -> bool {
    is_admin_role(role) || matches!(role, "mod" | "moderator")
}

/// May someone with `role` create, edit, move or delete a board task? A moderator or an admin
/// (the owner included).
pub(crate) fn may_edit_tasks(role: &str) -> bool {
    is_staff_role(role)
}

/// May someone with `role` comment on a board task? Verified, a donor, a moderator or an admin.
pub(crate) fn may_comment_on_tasks(role: &str) -> bool {
    may_edit_tasks(role) || role == "verified" || role == "donor"
}

/// Tell `my_key` (only) why the board refused them.
fn refuse_board(state: &Arc<RelayState>, my_key: &str, message: &str) {
    let _ = state.broadcast_tx.send(RelayMessage::Private { to: my_key.to_string(), message: message.to_string() });
}

pub async fn handle_raw_task_update(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    if !may_edit_tasks(&state.db.get_role(my_key).unwrap_or_default()) {
        refuse_board(state, my_key, "Only admins and mods can edit tasks.");
        return;
    }
    if let Some(task_id) = raw.get("task_id").and_then(|v| v.as_i64()) {
        let valid_statuses  = ["backlog", "in_progress", "testing", "done"];
        let valid_priorities = ["low", "medium", "high", "critical"];
        let new_status   = raw.get("status").and_then(|v| v.as_str()).filter(|s| valid_statuses.contains(s));
        let new_priority = raw.get("priority").and_then(|v| v.as_str()).filter(|p| valid_priorities.contains(p));
        let new_title    = raw.get("title").and_then(|v| v.as_str());
        let assignee_present = raw.get("assignee").is_some();
        let new_assignee_str = raw.get("assignee").and_then(|v| v.as_str());
        if let Ok(Some(task)) = state.db.get_task(task_id) {
            if let Some(ns) = new_status {
                if ns != task.status.as_str() {
                    let _ = state.db.move_task(task_id, ns);
                }
            }
            if new_priority.is_some() || new_title.is_some() || assignee_present {
                let priority = new_priority.unwrap_or(&task.priority);
                let title    = new_title.unwrap_or(&task.title);
                let assignee = if assignee_present {
                    new_assignee_str.filter(|s| !s.is_empty())
                } else {
                    task.assignee.as_deref()
                };
                let _ = state.db.update_task(task_id, title, &task.description, priority, assignee, &task.labels);
            }
            if let Ok(Some(updated)) = state.db.get_task(task_id) {
                // Its assignee told, when it was given to them or theirs changed (notifications rung 3).
                let by = crate::relay::handlers::task_notice::name_of(state, my_key).await;
                crate::relay::handlers::task_notice::after_change(state, my_key, &by, Some(&task), &updated).await;
                let cc = state.db.get_task_comment_counts().unwrap_or_default();
                let td = TaskData {
                    id: updated.id, title: updated.title, description: updated.description,
                    status: updated.status, priority: updated.priority, assignee: updated.assignee,
                    created_by: updated.created_by, created_at: updated.created_at,
                    updated_at: updated.updated_at, position: updated.position,
                    labels: updated.labels,
                    comment_count: *cc.get(&task_id).unwrap_or(&0),
                    project: updated.project,
                };
                let _ = state.broadcast_tx.send(RelayMessage::TaskUpdated { task: td });
            }
        }
    }
}

pub async fn handle_raw_task_comment(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    if !may_comment_on_tasks(&state.db.get_role(my_key).unwrap_or_default()) {
        refuse_board(state, my_key, "Only verified users can comment on tasks.");
        return;
    }
    if let (Some(task_id), Some(content)) = (
        raw.get("task_id").and_then(|v| v.as_i64()),
        raw.get("content").and_then(|v| v.as_str()),
    ) {
        let content = content.trim().to_string();
        if content.is_empty() || content.len() > 2000 {
            return;
        }
        let author_name = {
            let peers = state.peers.read().await;
            peers.get(my_key).and_then(|p| p.display_name.clone()).unwrap_or_else(|| my_key.chars().take(8).collect())
        };
        if let Ok(cid) = state.db.add_task_comment(task_id, my_key, &author_name, &content) {
            let msg = serde_json::json!({
                "type": "task_comment_added",
                "task_id": task_id,
                "comment_id": cid,
                "author_name": author_name,
                "content": content,
                "created_at": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs(),
            }).to_string();
            let _ = state.broadcast_tx.send(RelayMessage::System { message: format!("__task_comment__:{}", msg) });
        }
    }
}

pub async fn handle_raw_task_create(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    if !may_edit_tasks(&state.db.get_role(my_key).unwrap_or_default()) {
        refuse_board(state, my_key, "Only admins and mods can create tasks.");
        return;
    }
    let title = raw.get("title").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if title.is_empty() || title.len() > 200 {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "Task title must be 1-200 characters.".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
        return;
    }
    let desc    = raw.get("description").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let status  = raw.get("status").and_then(|v| v.as_str()).unwrap_or("backlog");
    let prio    = raw.get("priority").and_then(|v| v.as_str()).unwrap_or("medium");
    let labels  = raw.get("labels").and_then(|v| v.as_str()).unwrap_or("[]");
    // Its name here, else the start of its key (by characters: a byte slice panicked on a key
    // under eight bytes).
    let creator_name = crate::relay::handlers::task_notice::name_of(state, my_key).await;
    let valid_statuses  = ["backlog", "in_progress", "testing", "done"];
    let valid_priorities = ["low", "medium", "high", "critical"];
    let status  = if valid_statuses.contains(&status)  { status  } else { "backlog" };
    let prio    = if valid_priorities.contains(&prio)  { prio    } else { "medium"  };
    if desc.len() > 5000 {
        refuse_board(state, my_key, "Task description too long (max 5000 chars).");
        return;
    }
    // The assignee and the project the website's form sends (2026-11-01: this handler dropped
    // both, so a task given to someone at its creation was given to nobody, and every task landed
    // in the default project). An assignee is a name, as the form's 80 characters allow.
    let assignee = raw.get("assignee").and_then(|v| v.as_str()).map(str::trim).filter(|a| !a.is_empty() && a.chars().count() <= 80);
    let project = raw.get("project").and_then(|v| v.as_str()).map(str::trim).filter(|p| !p.is_empty()).unwrap_or("default");
    match state.db.create_task_in_project(&title, &desc, status, prio, assignee, &creator_name, labels, project) {
        Ok(id) => {
            if let Ok(Some(task)) = state.db.get_task(id) {
                // Given to someone at its creation: they are told (notifications rung 3).
                crate::relay::handlers::task_notice::after_change(state, my_key, &creator_name, None, &task).await;
                let td = TaskData {
                    id: task.id, title: task.title, description: task.description,
                    status: task.status, priority: task.priority, assignee: task.assignee,
                    created_by: task.created_by, created_at: task.created_at,
                    updated_at: task.updated_at, position: task.position,
                    labels: task.labels, comment_count: 0, project: task.project,
                };
                let _ = state.broadcast_tx.send(RelayMessage::TaskCreated { task: td });
            }
        }
        Err(e) => {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: format!("Failed to create task: {e}"),
            };
            let _ = state.broadcast_tx.send(private);
        }
    }
}

// ── DM handlers (sealed-sender mailbox, 2026-08-23) ──
//
// The relay's entire DM role is now: accept sealed envelopes addressed
// to a mailbox key, deliver them, expire them. It never learns or stores
// who a message is FROM — the sender's identity is Dilithium-signed
// INSIDE the ciphertext (net::dm_pq v2) and only the recipient can read
// it. One user-visible DM arrives here as TWO dm_put calls: the
// recipient's copy and the sender's self-copy (addressed to their own
// key, so their other devices can fetch sent history).
//
// What the relay still knows, honestly stated: the authenticated socket
// key of whoever is depositing (needed for abuse gates + rate limiting,
// held in memory for the connection, never written to the mailbox), and
// each mailbox's row count / day-granularity arrival dates. A subpoena
// of the database yields sender-less ciphertext blobs, nothing more.

/// Ceiling for one sealed envelope. ML-KEM-768 ek_ct alone is ~1.45 KB
/// of base64; a max-length plaintext with its Dilithium signature still
/// lands far below this.
const DM_ENVELOPE_MAX: usize = 131_072;

/// Rows per dm_batch page.
const DM_FETCH_PAGE: usize = 200;

/// Envelope bytes per dm_batch page (BUG-465, 2026-12-08). A page is ONE websocket message, and
/// 200 envelopes near DM_ENVELOPE_MAX are about 26 MB, past the 16 MiB frame limit of the
/// desktop's websocket client (tungstenite's default, src/net/ws_client.rs): its fetch failed and
/// retried for ever, and anyone holding a friendship pass could cause that in about two minutes.
/// A page stops before this many envelope bytes (always carrying at least one envelope) and says
/// more remain; every client already pages on `done: false`. 1 MiB rather than more: one page is
/// one write to a socket, and a slow phone's socket that stalls on a large write falls behind the
/// relay's broadcast channel (relay.rs `recv_skipping_lag`). About 200 ordinary DMs still fit.
const DM_BATCH_BYTES: usize = 1024 * 1024;

/// Wire-shape gate: the relay can't see inside a sealed envelope, but it
/// CAN refuse to store anything that isn't one. There is no plaintext DM
/// path in the v2 protocol at all — this replaces the old HIGH-1
/// `encrypted:false` rejection with something structurally stronger.
fn is_v2_envelope(content: &str) -> bool {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(content) else {
        return false;
    };
    v.get("v").and_then(|x| x.as_u64()) == Some(2)
        && ["ek_ct_b64", "nonce_b64", "ct_b64"].iter().all(|f| {
            v.get(f).and_then(|x| x.as_str()).map_or(false, |s| !s.is_empty())
        })
}

// The stranger's daily knock budget (DM_KNOCKS_PER_DAY, spend_knock) moved to handlers/reach.rs
// with step B ("who can reach me", 2026-10-09), which decides who is a stranger at every door.

/// `ask`: an ordinary message, a contact request (the sender asks to be let in rather than
/// writing, carrying their own pass for the recipient) or a report about a group to its creator
/// (handlers/reach.rs, each request with its own daily budget). Each is a signed sealed DM.
/// `put_ref`: the sender's id for this send; with a valid one, a put to someone else is answered
/// to the sender alone (spec 10l, handlers/dm_answer.rs).
pub async fn handle_dm_put(
    state: &Arc<RelayState>,
    my_key: &str,
    to: String,
    content: String,
    friend_cert: Option<String>,
    ask: reach::DmAsk,
    put_ref: Option<String>,
    file_pass: Option<serde_json::Value>,
    door: super::door::DoorPut,
) {
    let answer_as = answered_ref(my_key, &to, put_ref.as_deref());
    // A door note to someone else: its answer states the key's door bytes spent today (BUG-504).
    let door_note = door.org_pass.is_some() && to != my_key;
    let outcome = deposit_dm(state, my_key, to, content, friend_cert, ask, file_pass, door).await;
    if let Some(r) = answer_as {
        let spent = (door_note && outcome.is_ok()).then(|| state.reach.door.spent_today(my_key, super::door::today()));
        answer_dm_put_stating(state, my_key, r, outcome, spent);
    }
}

/// Store one `dm_put` in its mailbox and deliver it live, or say why not. Each refusal tells the
/// sender in words exactly as it did before spec 10l (a notice or `reach_refused`, where it ever
/// did); the returned reason is only for the answer to a ref.
async fn deposit_dm(
    state: &Arc<RelayState>,
    my_key: &str,
    to: String,
    content: String,
    friend_cert: Option<String>,
    ask: reach::DmAsk,
    file_pass: Option<serde_json::Value>,
    door: super::door::DoorPut,
) -> Result<(), DmPutRefusal> {
    if content.is_empty() || to.is_empty() {
        return Err(DmPutRefusal::Other);
    }
    if content.len() > DM_ENVELOPE_MAX {
        let _ = state.broadcast_tx.send(RelayMessage::Private {
            to: my_key.to_string(),
            message: format!("DM rejected: envelope exceeds {} bytes.", DM_ENVELOPE_MAX),
        });
        return Err(DmPutRefusal::Size);
    }
    // Fail closed: only sealed v2 envelopes are storable. A buggy or
    // hostile client cannot downgrade a DM to plaintext because the
    // protocol has no field to carry one.
    if !is_v2_envelope(&content) {
        let _ = state.broadcast_tx.send(RelayMessage::Private {
            to: my_key.to_string(),
            message: "DM rejected: not a sealed v2 envelope. Update your client — messages must be end-to-end encrypted.".to_string(),
        });
        return Err(DmPutRefusal::Other);
    }
    // Bots authenticate via bot_secret and have no seed to seal/sign
    // with; the old plaintext bot-DM lane died with the plaintext path.
    // Bots still have channels and Private system messages.
    if my_key.starts_with("bot_") {
        let _ = state.broadcast_tx.send(RelayMessage::Private {
            to: my_key.to_string(),
            message: "Bots cannot send DMs (no seal keypair). Use a channel.".to_string(),
        });
        return Err(DmPutRefusal::Other);
    }

    let is_self_copy = to == my_key;
    let user_role = state.db.get_role(my_key).unwrap_or_default();

    // Mute has to consult the muted_members TABLE, not just the legacy role.
    // Since v0.246 `/mute` writes only to that table and deliberately leaves
    // user_roles alone (see the schema note on muted_members, and the
    // `is_muted_is_table_only_not_legacy_role` test in storage/channels.rs), so
    // a role check on its own matched nobody: every muted person could still
    // DM, which is the harassment case mute exists for. Public chat has always
    // called is_muted (relay.rs); this path never did. The legacy role is kept
    // in the check because old rows may still carry it.
    if user_role == "muted" || state.db.is_muted(my_key).unwrap_or(false) {
        let _ = state.broadcast_tx.send(RelayMessage::Private {
            to: my_key.to_string(),
            message: "You are muted and cannot send DMs.".to_string(),
        });
        return Err(DmPutRefusal::Other);
    }

    // Who can reach me (step B, 2026-10-09, handlers/reach.rs): the recipient's message audience,
    // checked with the friendship pass they gave the sender (the server keeps no friends list),
    // or a contact request's or group report's own rules. Mail to OTHER people only: the self-copy
    // (sent history for the sender's other devices) is always theirs to write. No role is exempt
    // here. What a send costs (a knock, a contact request, a group report) is paid after the rate
    // limiter below, so a send it slows down spends nothing. No admin has to grant anyone the
    // right to write (the no-gatekeeper default, 2026-09-06): the audience is the recipient's own
    // choice.
    // The organisation door (handlers/door.rs): a note carrying the recipient's org pass comes in
    // free whatever their audience; an invalid one is refused as reach.
    let door_mark = super::door::check(state, my_key, &to, &door)?;
    let cost = if is_self_copy || door_mark.is_some() {
        reach::Cost::Free
    } else {
        match reach::dm_gate(state, my_key, &to, friend_cert.as_deref(), ask, &user_role, file_pass.as_ref()) {
            Some(cost) => cost,
            None => return Err(DmPutRefusal::Reach),
        }
    };

    // The DM send limiter (handlers/dm_rate.rs, 2026-10-10): a bucket of quick sends per sender,
    // its own and not channel chat's, so the apps' quick pairs (a follow then a friendship pass)
    // land. Ticked ONLY on the recipient-addressed copy so the paired self-copy of the same message
    // doesn't count twice. (A client spamming self-copies only fills its own mailbox, which the
    // TTL bounds.)
    if !is_self_copy && !dm_rate::allow(state, my_key, &user_role) {
        return Err(DmPutRefusal::Rate);
    }
    if !reach::pay(state, my_key, cost).await {
        return Err(DmPutRefusal::Rate);
    }
    super::door::spend(state, my_key, &to, door_mark.as_ref(), content.len())?;

    let id = match state.db.mailbox_put_door(&to, &content, door_mark.as_ref()) {
        Ok(id) => id,
        Err(e) => {
            tracing::error!("Failed to store DM envelope: {e}");
            return Err(DmPutRefusal::Other);
        }
    };

    // Live delivery to every online socket bound to the mailbox key. For
    // the self-copy that's the sender's own other devices (the sending
    // device dedupes by the envelope's inner signature).
    let _ = state.broadcast_tx.send(RelayMessage::DmNew {
        target: Some(to.clone()),
        id,
        content,
        door: super::door::DoorTag::of(door_mark.as_ref()),
    });

    // Push notification for an offline recipient. Deliberately generic:
    // the push payload transits Google/Mozilla/Apple push infrastructure,
    // so it must not carry the sender's name or any message preview. Only when the person's DM
    // switch is on (docs/design/notifications.md, 2026-10-30).
    // Never for a door note: nothing through the door is ever shown as a message (D3).
    if !is_self_copy && door_mark.is_none() && state.db.wants_push(&to, crate::relay::storage::PushKind::Dm) {
        let target_online = state.peers.read().await.contains_key(&to);
        if !target_online {
            state.send_push_notification(
                &to,
                "New message",
                "You have a new encrypted message.",
                "dm",
                "/chat",
            );
        }
    }
    Ok(())
}

/// `fetch_ref`: the asking device's id for this fetch (spec 10o), echoed on its page when valid.
pub async fn handle_dm_fetch(
    state: &Arc<RelayState>,
    my_key: &str,
    after_id: i64,
    fetch_ref: Option<String>,
) {
    // Fetch one extra row to learn whether more pages remain.
    let mut rows = match state.db.mailbox_fetch(my_key, after_id, DM_FETCH_PAGE + 1) {
        Ok(rows) => rows,
        Err(e) => {
            tracing::error!("Failed to fetch DM mailbox: {e}");
            return;
        }
    };
    // Keep rows up to DM_FETCH_PAGE and DM_BATCH_BYTES (BUG-465), always at least one. Done only
    // when every row fetched was kept: the extra row, or a row cut for bytes, means more remain.
    let fetched = rows.len();
    let mut keep = 0;
    let mut bytes = 0;
    for row in rows.iter().take(DM_FETCH_PAGE) {
        if keep > 0 && bytes + row.content.len() > DM_BATCH_BYTES {
            break;
        }
        bytes += row.content.len();
        keep += 1;
    }
    let done = keep == fetched;
    rows.truncate(keep);
    let messages: Vec<DmMailItem> = rows
        .into_iter()
        .map(|r| DmMailItem { id: r.id, door: super::door::DoorTag::of(r.door.as_ref()), content: r.content })
        .collect();
    let _ = state.broadcast_tx.send(RelayMessage::DmBatch {
        target: Some(my_key.to_string()),
        messages,
        done,
        today: super::door::today(),
        door_day_mib: super::door::day_mib(state),
        door_spent: state.reach.door.spent_today(my_key, super::door::today()),
        fetch_ref: fetch_ref.filter(|r| super::dm_answer::valid_put_ref(r)),
    });
}

pub async fn handle_dm_purge(
    state: &Arc<RelayState>,
    my_key: &str,
) {
    // Authenticated socket key = the only mailbox it may purge.
    let count = match state.db.mailbox_purge(my_key) {
        Ok(n) => n,
        Err(e) => {
            tracing::error!("Failed to purge DM mailbox: {e}");
            return;
        }
    };
    let _ = state.broadcast_tx.send(RelayMessage::DmPurged {
        target: Some(my_key.to_string()),
        count,
    });
}

// ── Voice handlers ──

/// Whether a sender may be told that `target`, who has no live connection
/// right now, is "not online". Call it only for a target that is offline.
///
/// Presence privacy (2026-10-09, blocking-and-safe-mode.md 3.7.3): a person who
/// hides their presence is shown offline in every member list, but a call, a
/// connection offer or a trade request sent to them used to answer "not
/// online" only when they really were offline and stay silent when they were
/// online. So anyone could learn a hidden person's real presence by ringing
/// them. Now the relay answers a hidden target's senders as it would if they
/// were online, whether they are or not, and still delivers only to a target
/// who is really connected.
///
/// Why "as if online" (silence for calls and connection signals) and not the
/// offline answer for everyone hidden: hiding is the default privacy tier, so
/// it is most people. The offline answer would land on every ring and on every
/// ICE frame of a call that is actually working, and in a voice room on every
/// frame sent to a hidden participant, telling the caller "not online" while
/// the call connects. And a trade cannot be both refused and delivered:
/// the trade the relay creates for an online target shows up in the sender's
/// own trade list. What silence still tells a sender is that the target hides
/// their presence (someone who does not would have been reported offline), which
/// is the default setting and says nothing about where they are or whether they
/// are connected.
fn may_report_offline(state: &Arc<RelayState>, target: &str) -> bool {
    !state.db.presence_hidden(target)
}

pub async fn handle_voice_call(
    state: &Arc<RelayState>,
    my_key: &str,
    to: String,
    action: String,
    friend_cert: Option<String>,
) {
    // Who can reach me (handlers/reach.rs): a ring the callee's call setting refuses, and any
    // other call message outside a call it let through, hears nothing at all, whatever the
    // callee's presence: it rings out (10c, BUG-172).
    if !reach::call_may_pass(state, my_key, &to, &action, friend_cert.as_deref()) {
        return;
    }
    let peer = state.peers.read().await.get(my_key).cloned();
    let sender_name = peer.as_ref()
        .and_then(|p| p.display_name.clone());
    let target_connected = state.peers.read().await.contains_key(&to);
    if !target_connected {
        // A hidden target's caller hears nothing either way (see
        // may_report_offline), the same as when an online person lets it ring.
        if may_report_offline(state, &to) && action == "ring" {
            // In the call's own words, from the callee (BUG-456, 2026-12-01): the caller's app
            // ends its ring and says "<name> is not online right now". A bare "User is not
            // online." line was tied to no ring, so the phone kept "calling". The call the ring
            // opened (handlers/reach.rs) is closed: nobody is there to answer it.
            reach::end_call(state, my_key, &to);
            let offline = RelayMessage::VoiceCall {
                from: to.clone(),
                from_name: state.db.current_name_for_key(&to).ok().flatten(),
                to: my_key.to_string(),
                action: "offline".to_string(),
                friend_cert: None,
            };
            let _ = state.broadcast_tx.send(offline);
        }
    } else {
        // The pass stays here: the callee issued it and has no use for its echo.
        let msg = RelayMessage::VoiceCall {
            from: my_key.to_string(),
            from_name: sender_name,
            to,
            action,
            friend_cert: None,
        };
        let _ = state.broadcast_tx.send(msg);
    }
}

pub async fn handle_webrtc_signal(
    state: &Arc<RelayState>,
    my_key: &str,
    to: String,
    signal_type: String,
    data: serde_json::Value,
    friend_cert: Option<String>,
    file_pass: Option<serde_json::Value>,
) {
    // Who can reach me (handlers/reach.rs): a direct-connection offer only from someone the target
    // knows (or holding their file pass for one transfer), and a call's signals only within a
    // call that was let through. Refusals are silent.
    if !reach::signal_may_pass(state, my_key, &to, &signal_type, friend_cert.as_deref(), file_pass.as_ref()).await {
        return;
    }
    let target_connected = state.peers.read().await.contains_key(&to);
    if !target_connected {
        // Same rule as handle_voice_call: no answer for a hidden target, so
        // a connection offer cannot be used to probe whether they are online.
        if may_report_offline(state, &to) {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: "User is not online.".to_string(),
            };
            let _ = state.broadcast_tx.send(private);
        }
    } else {
        // Neither pass is forwarded: the target issued both and has no use for their echo. A
        // `dc_offer` that came in on a file pass carries that transfer's id instead, so the
        // file's sender asks the forwarder for that transfer alone.
        let file = if signal_type == "dc_offer" {
            reach::file_pass_of(state, &to, my_key, file_pass.as_ref()).map(|p| p.id)
        } else {
            None
        };
        let msg = RelayMessage::WebrtcSignal {
            from: my_key.to_string(),
            to,
            signal_type,
            data,
            friend_cert: None,
            file_pass: None,
            file,
        };
        let _ = state.broadcast_tx.send(msg);
    }
}

/// Why a voice room name (already trimmed) is refused, or None (BUG-331, 2026-11-20). An admin or
/// mod types it and every client shows it, so: 1 to 48 characters, and no control character or
/// text-direction control (a name that hides or reverses text). Refused with this message, never
/// silently rewritten. Markup characters are allowed: the pages escape the name.
pub(crate) fn voice_room_name_problem(name: &str) -> Option<&'static str> {
    let count = name.chars().count();
    if count == 0 || count > 48 {
        return Some("Voice channel name must be 1-48 characters.");
    }
    let direction = |c: char| matches!(c, '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}');
    if name.chars().any(|c| c.is_control() || direction(c)) {
        return Some("Voice channel name may not hold control characters.");
    }
    None
}

/// `conn_id` is the socket the request arrived on: a join gives it the
/// identity's voice seat, so its close takes them out of voice even while
/// another socket of theirs stays open (2026-10-02, `live_conns`).
pub async fn handle_voice_room(
    state: &Arc<RelayState>,
    my_key: &str,
    conn_id: u64,
    action: String,
    room_id: Option<String>,
    room_name: Option<String>,
) {
    let peer = state.peers.read().await.get(my_key).cloned();
    let display = peer.as_ref().and_then(|p| p.display_name.clone()).unwrap_or_else(|| "Anonymous".to_string());
    let user_role = state.db.get_role(my_key).unwrap_or_default();
    match action.as_str() {
        "create" => {
            if !is_staff_role(&user_role) {
                let private = RelayMessage::Private { to: my_key.to_string(), message: "Only admins and mods can create voice channels.".to_string() };
                let _ = state.broadcast_tx.send(private);
            } else {
                let rname = room_name.unwrap_or_else(|| format!("{}'s Room", display)).trim().to_string();
                if let Some(why) = voice_room_name_problem(&rname) {
                    let private = RelayMessage::Private { to: my_key.to_string(), message: why.to_string() };
                    let _ = state.broadcast_tx.send(private);
                    return;
                }
                match state.db.create_voice_channel(&rname, my_key) {
                    Ok(_id) => {
                        broadcast_voice_channel_list(state).await;
                    }
                    Err(e) => {
                        tracing::error!("Failed to create voice channel: {e}");
                    }
                }
            }
        }
        "join" => {
            if let Some(rid) = room_id {
                // Legacy "group:<id>" voice rooms died with the plaintext
                // group system (2026-08-23). P2P E2EE groups will get voice
                // when their transport lands (P3); until then a synthetic
                // group room id is simply refused.
                let (allowed, deny_message, display_name_override): (bool, Option<String>, Option<String>) = if rid.starts_with("group:") {
                    (false, Some("Legacy group voice rooms no longer exist.".to_string()), None)
                } else {
                    // `rid` is the TEXT channel's string id. Voice is per-channel via
                    // the voice_enabled flag (v0.493), not the legacy voice_channels
                    // table — so validate + name from the channels table.
                    (state.db.channel_voice_enabled(&rid), Some("Voice is not enabled for this channel.".to_string()), None)
                };
                if !allowed {
                    let private = RelayMessage::Private { to: my_key.to_string(), message: deny_message.unwrap_or_default() };
                    let _ = state.broadcast_tx.send(private);
                } else {
                    let mut rooms = state.voice_rooms.write().await;
                    let room = rooms.entry(rid.clone()).or_insert_with(|| {
                        // `channel_display_name` has no row for a "group:<id>" synthetic id --
                        // use the group's real name (already resolved above) when this is a
                        // group room.
                        let name = display_name_override
                            .or_else(|| state.db.channel_display_name(&rid))
                            .unwrap_or_else(|| "Voice".to_string());
                        VoiceRoom { name, participants: vec![] }
                    });
                    // The joining socket holds the seat, also when the person
                    // was already listed: a client that re-joins after a
                    // reconnect takes the seat onto its new socket, and the
                    // others are sent nothing (no roster, no new_participant).
                    // Taken while `rooms` is locked: the old socket's close
                    // decides under the same lock (`depart_voice_seat`), so
                    // the two never interleave (2026-10-02).
                    crate::relay::handlers::live_conns::take_voice_seat(state, my_key, conn_id).await;
                    if !room.participants.iter().any(|(k, _)| k == my_key) {
                        let existing: Vec<(String, String)> = room.participants.clone();
                        room.participants.push((my_key.to_string(), display.clone()));
                        drop(rooms);
                        for (pk, _) in &existing {
                            let _ = state.broadcast_tx.send(RelayMessage::VoiceRoomSignal {
                                from: my_key.to_string(),
                                to: pk.clone(),
                                room_id: rid.clone(),
                                signal_type: "new_participant".to_string(),
                                data: serde_json::json!({ "key": my_key, "name": display }),
                            });
                        }
                        broadcast_voice_channel_list(state).await;
                    } else {
                        drop(rooms);
                    }
                }
            }
        }
        "leave" => {
            crate::relay::handlers::live_conns::release_voice_seat(state, my_key).await;
            leave_voice_room(state, my_key).await;
        }
        "rename" => {
            if !is_staff_role(&user_role) {
                let private = RelayMessage::Private { to: my_key.to_string(), message: "Only admins and mods can rename voice channels.".to_string() };
                let _ = state.broadcast_tx.send(private);
            } else if let Some(rid) = room_id {
                let id_num: i64 = rid.parse().unwrap_or(0);
                let new_name = room_name.unwrap_or_default().trim().to_string();
                if id_num <= 0 {
                    let private = RelayMessage::Private { to: my_key.to_string(), message: "Voice channel not found.".to_string() };
                    let _ = state.broadcast_tx.send(private);
                } else if let Some(why) = voice_room_name_problem(&new_name) {
                    let private = RelayMessage::Private { to: my_key.to_string(), message: why.to_string() };
                    let _ = state.broadcast_tx.send(private);
                } else {
                    match state.db.rename_voice_channel(id_num, &new_name) {
                        Ok(true) => {
                            if let Some(room) = state.voice_rooms.write().await.get_mut(&rid) {
                                room.name = new_name.clone();
                            }
                            broadcast_voice_channel_list(state).await;
                        }
                        Ok(false) => {
                            let private = RelayMessage::Private { to: my_key.to_string(), message: "Voice channel not found.".to_string() };
                            let _ = state.broadcast_tx.send(private);
                        }
                        Err(e) => tracing::error!("Failed to rename voice channel: {e}"),
                    }
                }
            }
        }
        "delete" => {
            if !is_staff_role(&user_role) {
                let private = RelayMessage::Private { to: my_key.to_string(), message: "Only admins and mods can delete voice channels.".to_string() };
                let _ = state.broadcast_tx.send(private);
            } else if let Some(rid) = room_id {
                let id_num: i64 = rid.parse().unwrap_or(0);
                if id_num > 0 {
                    let _ = state.db.delete_voice_channel(id_num);
                    state.voice_rooms.write().await.remove(&rid);
                    broadcast_voice_channel_list(state).await;
                }
            }
        }
        "list" => {
            broadcast_voice_channel_list(state).await;
        }
        _ => {}
    }
}

pub async fn handle_voice_room_signal(
    state: &Arc<RelayState>,
    my_key: &str,
    to: String,
    room_id: String,
    signal_type: String,
    data: serde_json::Value,
) {
    let rooms = state.voice_rooms.read().await;
    let valid = rooms.get(&room_id).map(|r| {
        r.participants.iter().any(|(k, _)| k == my_key) &&
        r.participants.iter().any(|(k, _)| k == &to)
    }).unwrap_or(false);
    drop(rooms);
    if valid {
        let _ = state.broadcast_tx.send(RelayMessage::VoiceRoomSignal {
            from: my_key.to_string(),
            to,
            room_id,
            signal_type,
            data,
        });
    }
}

// ── Task handlers (RelayMessage enum variants) ──

pub async fn handle_task_list(
    state: &Arc<RelayState>,
    my_key: &str,
) {
    let tasks = build_task_list(&state.db);
    let _ = state.broadcast_tx.send(RelayMessage::TaskListResponse {
        target: Some(my_key.to_string()),
        tasks,
    });
}

pub async fn handle_task_create(
    state: &Arc<RelayState>,
    my_key: &str,
    title: String,
    description: String,
    status: String,
    priority: String,
    assignee: Option<String>,
    labels: String,
    project: String,
) {
    if !may_edit_tasks(&state.db.get_role(my_key).unwrap_or_default()) {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "Only admins and mods can create tasks.".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
    } else {
        let valid_statuses = ["backlog", "in_progress", "testing", "done"];
        let valid_priorities = ["low", "medium", "high", "critical"];
        let s = if valid_statuses.contains(&status.as_str()) { &status } else { "backlog" };
        let p = if valid_priorities.contains(&priority.as_str()) { &priority } else { "medium" };
        let proj = if project.is_empty() { "default" } else { &project };
        if title.trim().is_empty() || title.len() > 200 {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: "Task title must be 1-200 characters.".to_string(),
            };
            let _ = state.broadcast_tx.send(private);
        } else if description.len() > 5000 {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: "Task description too long (max 5000 chars).".to_string(),
            };
            let _ = state.broadcast_tx.send(private);
        } else {
            match state.db.create_task_in_project(&title, &description, s, p, assignee.as_deref(), my_key, &labels, proj) {
                Ok(id) => {
                    if let Ok(Some(task)) = state.db.get_task(id) {
                        let by = crate::relay::handlers::task_notice::name_of(state, my_key).await;
                        crate::relay::handlers::task_notice::after_change(state, my_key, &by, None, &task).await;
                        let td = TaskData {
                            id: task.id, title: task.title, description: task.description,
                            status: task.status, priority: task.priority, assignee: task.assignee,
                            created_by: task.created_by, created_at: task.created_at,
                            updated_at: task.updated_at, position: task.position, labels: task.labels,
                            comment_count: 0, project: task.project,
                        };
                        let _ = state.broadcast_tx.send(RelayMessage::TaskCreated { task: td });
                    }
                }
                Err(e) => {
                    tracing::error!("Failed to create task: {e}");
                }
            }
        }
    }
}

pub async fn handle_task_update_msg(
    state: &Arc<RelayState>,
    my_key: &str,
    id: i64,
    title: String,
    description: String,
    priority: String,
    assignee: Option<String>,
    labels: String,
    project: String,
) {
    if !may_edit_tasks(&state.db.get_role(my_key).unwrap_or_default()) {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "Only admins and mods can edit tasks.".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
    } else {
        let valid_priorities = ["low", "medium", "high", "critical"];
        let p = if valid_priorities.contains(&priority.as_str()) { &priority } else { "medium" };
        let proj = if project.is_empty() { "default" } else { &project };
        let before = state.db.get_task(id).ok().flatten();
        match state.db.update_task_with_project(id, &title, &description, p, assignee.as_deref(), &labels, proj) {
            Ok(true) => {
                if let Ok(Some(task)) = state.db.get_task(id) {
                    let by = crate::relay::handlers::task_notice::name_of(state, my_key).await;
                    crate::relay::handlers::task_notice::after_change(state, my_key, &by, before.as_ref(), &task).await;
                    let cc = state.db.get_task_comment_counts().unwrap_or_default();
                    let td = TaskData {
                        id: task.id, title: task.title, description: task.description,
                        status: task.status, priority: task.priority, assignee: task.assignee,
                        created_by: task.created_by, created_at: task.created_at,
                        updated_at: task.updated_at, position: task.position, labels: task.labels,
                        comment_count: *cc.get(&task.id).unwrap_or(&0), project: task.project,
                    };
                    let _ = state.broadcast_tx.send(RelayMessage::TaskUpdated { task: td });
                }
            }
            Ok(false) => {
                let private = RelayMessage::Private {
                    to: my_key.to_string(),
                    message: "Task not found.".to_string(),
                };
                let _ = state.broadcast_tx.send(private);
            }
            Err(e) => tracing::error!("Task update error: {e}"),
        }
    }
}

pub async fn handle_task_move(
    state: &Arc<RelayState>,
    my_key: &str,
    id: i64,
    status: String,
) {
    if !may_edit_tasks(&state.db.get_role(my_key).unwrap_or_default()) {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "Only admins and mods can move tasks.".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
    } else {
        let valid_statuses = ["backlog", "in_progress", "testing", "done"];
        if !valid_statuses.contains(&status.as_str()) {
            return;
        }
        let before = state.db.get_task(id).ok().flatten();
        match state.db.move_task(id, &status) {
            Ok(true) => {
                if let Ok(Some(after)) = state.db.get_task(id) {
                    let by = crate::relay::handlers::task_notice::name_of(state, my_key).await;
                    crate::relay::handlers::task_notice::after_change(state, my_key, &by, before.as_ref(), &after).await;
                }
                let _ = state.broadcast_tx.send(RelayMessage::TaskMoved { id, status });
            }
            Ok(false) => {
                let private = RelayMessage::Private {
                    to: my_key.to_string(),
                    message: "Task not found.".to_string(),
                };
                let _ = state.broadcast_tx.send(private);
            }
            Err(e) => tracing::error!("Task move error: {e}"),
        }
    }
}

pub async fn handle_task_delete(
    state: &Arc<RelayState>,
    my_key: &str,
    id: i64,
) {
    if !may_edit_tasks(&state.db.get_role(my_key).unwrap_or_default()) {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "Only admins and mods can delete tasks.".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
    } else {
        match state.db.delete_task(id) {
            Ok(true) => {
                let _ = state.broadcast_tx.send(RelayMessage::TaskDeleted { id });
            }
            Ok(false) => {
                let private = RelayMessage::Private {
                    to: my_key.to_string(),
                    message: "Task not found.".to_string(),
                };
                let _ = state.broadcast_tx.send(private);
            }
            Err(e) => tracing::error!("Task delete error: {e}"),
        }
    }
}

pub async fn handle_task_comment_msg(
    state: &Arc<RelayState>,
    my_key: &str,
    task_id: i64,
    content: String,
) {
    if !may_comment_on_tasks(&state.db.get_role(my_key).unwrap_or_default()) {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "Only verified users can comment on tasks.".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
    } else if content.trim().is_empty() || content.len() > 2000 {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "Comment must be 1-2000 characters.".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
    } else {
        let peer = state.peers.read().await.get(my_key).cloned();
        let author_name = peer.as_ref()
            .and_then(|p| p.display_name.clone())
            .unwrap_or_else(|| "Anonymous".to_string());
        match state.db.add_task_comment(task_id, my_key, &author_name, &content) {
            Ok(comment_id) => {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis() as i64;
                let comment = TaskCommentData {
                    id: comment_id,
                    task_id,
                    author_key: my_key.to_string(),
                    author_name,
                    content,
                    created_at: now,
                };
                let _ = state.broadcast_tx.send(RelayMessage::TaskCommentAdded { task_id, comment });
            }
            Err(e) => tracing::error!("Task comment error: {e}"),
        }
    }
}

pub async fn handle_task_comments_request(
    state: &Arc<RelayState>,
    my_key: &str,
    task_id: i64,
) {
    match state.db.get_task_comments(task_id) {
        Ok(records) => {
            let comments: Vec<TaskCommentData> = records.into_iter().map(|r| TaskCommentData {
                id: r.id, task_id: r.task_id, author_key: r.author_key,
                author_name: r.author_name, content: r.content, created_at: r.created_at,
            }).collect();
            let _ = state.broadcast_tx.send(RelayMessage::TaskCommentsResponse {
                target: Some(my_key.to_string()),
                task_id,
                comments,
            });
        }
        Err(e) => tracing::error!("Task comments load error: {e}"),
    }
}

// ── Moderation handlers ──

/// Handle a moderation action (kick / ban / mute / mod / unmod) sent by
/// a moderator or admin from the user-profile modal.
///
/// Authorization:
///   - kick / mute      → requires moderator OR admin
///   - ban / mod / unmod → requires admin only
///
/// Effects per action:
///   - kick: DELETE FROM server_members for target; broadcast MemberLeft
///   - ban:  same as kick, PLUS persists to `banned_keys` (`Storage::ban_user`) --
///     the identify handshake (`src/relay/relay.rs`, `is_banned` check) rejects
///     any banned key and closes the socket, so they can never rejoin until an
///     admin unbans them. (This doc comment used to say the table was a TODO
///     and ban==kick; that was stale -- the real table + enforcement have
///     existed since before this comment was last touched, found + corrected
///     during the 2026-07-01 overnight chat-completeness sweep.)
///   - mute: persists to `muted_members` (`Storage::mute_user`/`is_muted`) --
///     a muted user can still read but message-send is rejected both in chat
///     (`src/relay/relay.rs`) and DMs (`handle_dm`, this file). Also stale in
///     the old version of this comment; corrected the same sweep.
///   - mod:  set target's role to "mod"
///   - unmod: set target's role to "member"
///
///   - warn: tells the target (every key under their name) that a moderator warned them; nothing
///     is stored. Added 2026-10-09 for a report's decision (handlers/reports.rs).
///
/// All actions report success / failure as a Private message to the caller.
pub async fn handle_mod_action(
    state: &Arc<RelayState>,
    my_key: &str,
    action: &str,
    target: &str,
    target_name: &str,
) {
    // In the admin log either way, as the action registry logs its own (admin/members.rs
    // `log_moderation`, BUG-535): the buttons and a report's decision never reached it.
    if let Some(why) = mod_action_refusal(state, my_key, action, target, target_name) {
        crate::relay::admin::members::log_moderation(state, my_key, action, false);
        let _ = state.broadcast_tx.send(RelayMessage::Private { to: my_key.to_string(), message: why });
        return;
    }
    // The first eight characters, never bytes: a byte cut through a character panics.
    let display_name = if !target.is_empty() {
        state.db.name_for_key(target).ok().flatten().unwrap_or_else(|| target.chars().take(8).collect())
    } else {
        target_name.to_string()
    };
    let applied = mod_action_carry_out(state, my_key, action, target, target_name, display_name).await;
    crate::relay::admin::members::log_moderation(state, my_key, action, applied);
}

/// Why the moderation rules refuse `my_key` taking `action` against `target` (a key) and/or
/// `target_name`, or None when they allow it. The rules: only a moderator or admin acts; ban,
/// mod, unmod, verify and unverify are for admins; a key or a name must be given; nobody kicks,
/// bans, mutes or warns themselves; and only an admin acts on an admin. `handle_mod_action` and a
/// report's decision (handlers/reports.rs `handle_decide`) both ask this, so one set of rules
/// holds for both (split out of `handle_mod_action` unchanged, 2026-10-09).
pub fn mod_action_refusal(state: &RelayState, my_key: &str, action: &str, target: &str, target_name: &str) -> Option<String> {
    let my_role = state.db.get_role(my_key).unwrap_or_default();
    // The owner is an admin here as everywhere else (BUG-330, 2026-11-20: this read "admin" alone,
    // so the server's own owner could not decide a report it was shown).
    let is_admin = is_admin_role(&my_role);
    let is_mod = is_staff_role(&my_role);
    if !is_mod {
        return Some("You don't have permission to perform moderation actions.".to_string());
    }
    // Admin-only actions.
    if matches!(action, "ban" | "mod" | "unmod" | "verify" | "unverify") && !is_admin {
        return Some(format!("'{action}' requires admin privileges."));
    }
    // Caller must supply at least one identifier (key OR name).
    if target.is_empty() && target_name.is_empty() {
        return Some(format!("{action}: no target specified."));
    }
    // Resolve EVERY public key this action could touch: the explicit
    // target key (if any) PLUS every key registered under target_name
    // (case-insensitive, multi-device). The protection checks below run
    // against this whole set so a name-only kick/ban can't sneak past
    // the role check just because no key was supplied. (v0.247 — closes
    // the documented name-only-bypass security gap.)
    let mut candidate_keys: Vec<String> = Vec::new();
    if !target.is_empty() {
        candidate_keys.push(target.to_string());
    }
    if !target_name.is_empty() {
        if let Ok(name_keys) = state.db.keys_for_name(target_name) {
            candidate_keys.extend(name_keys);
        }
    }
    candidate_keys.sort();
    candidate_keys.dedup();

    // Never let someone kick/ban/mute/warn themselves through the moderation
    // UI — checked against the resolved key set so a name-only
    // self-target is caught too (previously only `target == my_key`).
    if matches!(action, "kick" | "ban" | "mute" | "warn")
        && candidate_keys.iter().any(|k| k == my_key)
    {
        return Some(format!("You can't {action} yourself."));
    }
    // Nobody, admins included, kicks, bans, mutes, warns or changes the role of the server's owner
    // (handlers/owner.rs).
    if let Some(why) = crate::relay::handlers::owner::refuse_if_owner(state, &candidate_keys, action) {
        return Some(why);
    }
    // Don't allow non-admins to act on a protected (admin/owner)
    // account. Now checks ALL resolved keys — if ANY registration under
    // the target name is an admin, a non-admin mod is refused, even on
    // the name-only path that used to skip this entirely.
    if !is_admin {
        let touches_protected = candidate_keys.iter().any(|k| is_admin_role(&state.db.get_role(k).unwrap_or_default()));
        if touches_protected {
            return Some("Only an admin can act on another admin.".to_string());
        }
    }
    None
}

/// The effect of a moderation action `mod_action_refusal` allowed (`handle_mod_action`), and
/// whether it applied (for the admin log): false when there was nobody to act on, nothing could be
/// saved, or the action is not one.
async fn mod_action_carry_out(state: &Arc<RelayState>, my_key: &str, action: &str, target: &str, target_name: &str, display_name: String) -> bool {
    match action {
        "warn" => {
            let mut keys: Vec<String> = Vec::new();
            if !target.is_empty() {
                keys.push(target.to_string());
            }
            if !target_name.is_empty() {
                keys.extend(state.db.keys_for_name(target_name).unwrap_or_default());
            }
            keys.retain(|k| !k.is_empty());
            keys.sort();
            keys.dedup();
            for k in &keys {
                let _ = state.broadcast_tx.send(RelayMessage::Private {
                    to: k.clone(),
                    message: "A moderator has warned you. Please keep to this server's rules: more trouble can lead to a mute or a ban.".to_string(),
                });
            }
            let _ = state.broadcast_tx.send(RelayMessage::Private { to: my_key.to_string(), message: format!("✓ Warned {display_name}.") });
            !keys.is_empty()
        }
        "kick" | "ban" => {
            // Delete by public_key (preferred) AND/OR by name (fallback
            // for users with empty/unknown key — e.g. DesktopUser_4000
            // had an empty key in registered_names so key-based kick
            // was a no-op). Both paths run; whichever finds rows removes
            // them. Operator feedback 2026-05-12.
            let mut total_members_deleted: usize = 0;
            let mut total_names_deleted: usize = 0;
            // Every public key this action touches. Used to (a) force-close
            // any live socket for the user immediately (kick + ban) and
            // (b) persist a ban so they can't reconnect (ban only).
            let mut affected_keys: std::collections::HashSet<String> =
                std::collections::HashSet::new();
            // The names the kick takes, read before they go: each one's status leaves memory once
            // nobody holds it (2026-11-29, handlers/profile_gate.rs `forget_statuses_of_released`).
            let mut names_taken: Vec<String> = Vec::new();
            if !target.is_empty() {
                names_taken.extend(state.db.names_of_key(target));
            }
            if !target_name.is_empty() {
                names_taken.push(target_name.to_string());
            }
            if !target.is_empty() {
                affected_keys.insert(target.to_string());
                if let Ok(true) = state.db.leave_server(target) {
                    total_members_deleted += 1;
                }
                total_names_deleted += state.db.delete_registered_name(target).unwrap_or(0);
            }
            if !target_name.is_empty() {
                // Name-based fallback — removes ALL rows matching this
                // display name (case-insensitive). For users with multiple
                // device keys this kicks all of them, which is the right
                // behaviour for a mod action.
                if let Ok(name_keys) = state.db.keys_for_name(target_name) {
                    for k in &name_keys {
                        affected_keys.insert(k.clone());
                        if let Ok(true) = state.db.leave_server(k) {
                            total_members_deleted += 1;
                        }
                    }
                }
                total_names_deleted += state.db
                    .delete_registered_names_by_name(target_name)
                    .unwrap_or(0);
            }

            let did_something = total_members_deleted > 0 || total_names_deleted > 0;
            // A ban keeps every key it found from coming back, member or not.
            let applied = did_something || (action == "ban" && affected_keys.iter().any(|k| !k.is_empty()));
            crate::relay::handlers::profile_gate::forget_statuses_of_released(state, &names_taken).await;

            // BAN: persist every affected key to the banned_keys table,
            // recording the display name (the kick path above already
            // deleted the registered_names rows, so the name has to be
            // captured here or the admin "Banned users" panel can't show
            // who it is). The identify handler (relay.rs connection gate)
            // rejects any banned key and closes the socket, so the user
            // can never rejoin until an admin unbans them. KICK is
            // transient — removed from the member list, may reconnect.
            if action == "ban" {
                for k in &affected_keys {
                    if k.is_empty() {
                        continue; // can't ban a keyless registration by key
                    }
                    if let Err(e) = state.db.ban_user(k, &display_name) {
                        tracing::error!("mod_action ban set_banned error: {e}");
                    }
                    // Honoured in the rooms this server shares with linked servers (federation_log.rs).
                    crate::relay::handlers::federation_log::after_ban(state, k, &display_name, true).await;
                }
            }

            // Force-close any live socket for the affected keys (both kick
            // and ban). The per-connection send/recv tasks poll
            // kicked_keys and self-terminate; removing the peer stops new
            // broadcasts reaching them. kicked_keys is cleared on
            // disconnect (relay.rs) so a kicked user can reconnect; a
            // banned user is stopped by the persistent banned_keys gate.
            if !affected_keys.is_empty() {
                {
                    let mut kicked = state.kicked_keys.write().await;
                    for k in &affected_keys {
                        if !k.is_empty() {
                            kicked.insert(k.clone());
                        }
                    }
                }
                {
                    let mut peers = state.peers.write().await;
                    for k in &affected_keys {
                        peers.remove(k);
                    }
                }
            }

            if did_something {
                let _ = state.broadcast_tx.send(RelayMessage::MemberLeft {
                    public_key: target.to_string(),
                    reason: action.to_string(),
                });
                crate::relay::handlers::broadcast::broadcast_full_user_list(state).await;
                // Past-tense verb, spelled out so "ban" -> "banned"
                // (not "baned") and "kick" -> "kicked".
                let past = if action == "ban" { "Banned" } else { "Kicked" };
                let private = RelayMessage::Private {
                    to: my_key.to_string(),
                    message: format!("✓ {past} {display_name}."),
                };
                let _ = state.broadcast_tx.send(private);
            } else {
                let private = RelayMessage::Private {
                    to: my_key.to_string(),
                    message: format!("{display_name} wasn't a member of this server."),
                };
                let _ = state.broadcast_tx.send(private);
            }
            applied
        }
        "mute" | "unmute" => {
            // v0.246: mute is orthogonal to role (the old /mute clobbered
            // it). Resolve every key for this user (target + all keys
            // sharing the display name, for multi-device) and add/remove
            // each from muted_members. The user stays in the member list
            // — they just can't post until unmuted.
            let mut keys: std::collections::HashSet<String> =
                std::collections::HashSet::new();
            if !target.is_empty() {
                keys.insert(target.to_string());
            }
            if !target_name.is_empty() {
                if let Ok(name_keys) = state.db.keys_for_name(target_name) {
                    for k in name_keys {
                        keys.insert(k);
                    }
                }
            }
            keys.retain(|k| !k.is_empty());
            if keys.is_empty() {
                let private = RelayMessage::Private {
                    to: my_key.to_string(),
                    message: format!(
                        "Can't {action} {display_name}: no resolvable account key \
                         (they may have an unregistered/empty key)."
                    ),
                };
                let _ = state.broadcast_tx.send(private);
                return false;
            }
            let muting = action == "mute";
            let mut saved = 0;
            for k in &keys {
                let res = if muting {
                    state.db.mute_user(k, &display_name)
                } else {
                    state.db.unmute_user(k)
                };
                match res {
                    Ok(_) => saved += 1,
                    Err(e) => tracing::error!("mod_action {action} error: {e}"),
                }
            }
            // Tell the actor + the affected user.
            let (actor_msg, target_msg) = if muting {
                (
                    format!("✓ Muted {display_name}. They can read but not post until unmuted."),
                    "You have been muted — you can read but not send messages.".to_string(),
                )
            } else {
                (
                    format!("✓ Unmuted {display_name}."),
                    "You have been unmuted — you can send messages again.".to_string(),
                )
            };
            let _ = state.broadcast_tx.send(RelayMessage::Private {
                to: my_key.to_string(),
                message: actor_msg,
            });
            for k in &keys {
                let _ = state.broadcast_tx.send(RelayMessage::Private {
                    to: k.clone(),
                    message: target_msg.clone(),
                });
            }
            saved > 0
        }
        "mod" => {
            if let Err(e) = state.db.set_role(target, "mod") {
                tracing::error!("mod_action set_role mod error: {e}");
                return false;
            }
            crate::relay::handlers::broadcast::send_line_limit(state, target); // their new role's line limit
            crate::relay::handlers::broadcast::broadcast_full_user_list(state).await;
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: format!("✓ Promoted {target_name} to moderator."),
            };
            let _ = state.broadcast_tx.send(private);
            true
        }
        // Verified badge (v0.687; hardened v0.692 after the range review). The
        // single role column makes verify a role REPLACEMENT, so the arm must
        // never touch elevated targets: the unguarded version let one Verify
        // click silently demote a moderator, another admin, or the CALLER
        // THEMSELVES (a sole-admin lockout recoverable only by DB edit).
        "verify" | "unverify" => {
            // An empty key would upsert a bogus role row for "" and silently do
            // nothing for the real user (the DesktopUser_4000 empty-key case).
            if target.trim().is_empty() {
                let private = RelayMessage::Private {
                    to: my_key.to_string(),
                    message: format!("Can't {action} {target_name}: no registered key."),
                };
                let _ = state.broadcast_tx.send(private);
                return false;
            }
            let current = state.db.get_role(target).unwrap_or_default();
            let ok_to_touch = if action == "verify" {
                // Only plain members (or role-less users) can be verified.
                matches!(current.as_str(), "" | "member" | "user" | "unverified")
            } else {
                // Only currently-verified users can be unverified.
                current == "verified"
            };
            if !ok_to_touch {
                let private = RelayMessage::Private {
                    to: my_key.to_string(),
                    message: format!(
                        "Can't {action} {target_name}: their role is '{current}'. \
                         Use the role controls for mods/admins.",
                        current = if current.is_empty() { "member" } else { &current }
                    ),
                };
                let _ = state.broadcast_tx.send(private);
                return false;
            }
            let new_role = if action == "verify" { "verified" } else { "member" };
            if let Err(e) = state.db.set_role(target, new_role) {
                tracing::error!("mod_action set_role {new_role} error: {e}");
                return false;
            }
            // Their new role's line limit, so a verified member's longer lines are taken at once.
            crate::relay::handlers::broadcast::send_line_limit(state, target);
            // Push the fresh role to every client NOW -- without this the V
            // badge only appeared after a reconnect (range-review follow-up).
            crate::relay::handlers::broadcast::broadcast_full_user_list(state).await;
            let verbed = if action == "verify" { "Verified" } else { "Unverified" };
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: format!("✓ {verbed} {target_name}."),
            };
            let _ = state.broadcast_tx.send(private);
            true
        }
        "unmod" => {
            if let Err(e) = state.db.set_role(target, "member") {
                tracing::error!("mod_action set_role member error: {e}");
                return false;
            }
            crate::relay::handlers::broadcast::send_line_limit(state, target); // their new role's line limit
            crate::relay::handlers::broadcast::broadcast_full_user_list(state).await;
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: format!("✓ Demoted {target_name} to member."),
            };
            let _ = state.broadcast_tx.send(private);
            true
        }
        _ => {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: format!("Unknown moderation action '{action}'."),
            };
            let _ = state.broadcast_tx.send(private);
            false
        }
    }
}

// ── Social handlers ──
// (handle_follow/handle_unfollow removed 2026-08-24: following is
// client-side over sealed control messages; friendship certificates
// replace the server-side friends check. The relay stores no edges.)

pub async fn handle_friend_code_request(
    state: &Arc<RelayState>,
    my_key: &str,
) {
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let expires = now_ms + 24 * 60 * 60 * 1000;
    match state.db.create_friend_code(my_key, expires, 1) {
        Ok(code) => {
            let _ = state.broadcast_tx.send(RelayMessage::FriendCodeResponse {
                code,
                target: Some(my_key.to_string()),
            });
        }
        Err(e) => {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: format!("❌ {e}"),
            };
            let _ = state.broadcast_tx.send(private);
        }
    }
}

pub async fn handle_friend_code_redeem(
    state: &Arc<RelayState>,
    my_key: &str,
    code: String,
) {
    match state.db.redeem_friend_code(&code) {
        Ok(Some((owner_key, owner_name))) => {
            if owner_key == my_key {
                let _ = state.broadcast_tx.send(RelayMessage::FriendCodeResult {
                    success: false,
                    name: None,
                    owner_key: None,
                    message: "You can't redeem your own friend code.".to_string(),
                    target: Some(my_key.to_string()),
                });
                return;
            }
            let my_name = state.db.name_for_key(my_key).ok().flatten().unwrap_or_else(|| "Someone".to_string());
            let oname = owner_name.clone().unwrap_or_else(|| "Unknown".to_string());

            // Follows-graph removal (2026-08-24): the relay creates NO
            // follow rows. It hands the redeemer the owner's identity;
            // the CLIENTS complete the friendship over sealed control
            // messages (follow notice + certificate exchange). The
            // owner_key rides in FriendCodeResult's name slot? No — a
            // dedicated field, so clients can start the exchange.
            let _ = state.broadcast_tx.send(RelayMessage::FriendCodeResult {
                success: true,
                name: owner_name.clone(),
                message: format!("🎉 Friend code accepted. Say hello to {oname}; your clients will exchange friendship credentials."),
                owner_key: Some(owner_key.clone()),
                target: Some(my_key.to_string()),
            });

            let private = RelayMessage::Private {
                to: owner_key.clone(),
                message: format!("🎉 {my_name} redeemed your friend code. When their hello arrives, add them back to complete the friendship."),
            };
            let _ = state.broadcast_tx.send(private);
        }
        Ok(None) => {
            let _ = state.broadcast_tx.send(RelayMessage::FriendCodeResult {
                success: false,
                name: None,
                message: "Invalid or expired friend code.".to_string(),
                owner_key: None,
                target: Some(my_key.to_string()),
            });
        }
        Err(e) => {
            tracing::error!("Friend code redeem error: {e}");
            let _ = state.broadcast_tx.send(RelayMessage::FriendCodeResult {
                success: false,
                name: None,
                message: "Server error while redeeming code.".to_string(),
                owner_key: None,
                target: Some(my_key.to_string()),
            });
        }
    }
}

// ── Account sovereignty handlers (2026-08-23) ──

/// Send the caller everything this server stores about them.
// (handle_account_export removed 2026-09-06: see POST /api/account/export in
// api.rs. Exporting over the broadcast channel meant every connected client
// cloned the payload before it was filtered down to a single recipient.)

/// Erase the caller's account. Requires typing their exact registered
/// name as confirmation; replies with a per-table receipt. Admin accounts
/// must demote themselves first (a server must never lose its last admin
/// to a mistyped confirmation flow). `withdrawal`: the person's signed
/// withdrawal of their profile's copy on linked servers (BUG-191 Wave 2B),
/// passed on before the erase (profile.rs `withdraw_on_erase`).
pub async fn handle_account_delete(
    state: &Arc<RelayState>,
    my_key: &str,
    confirm_name: String,
    withdrawal: Option<crate::relay::handlers::profile::Withdrawal>,
) {
    let name = state.db.name_for_key(my_key).ok().flatten().unwrap_or_default();
    if name.is_empty() || confirm_name.trim() != name {
        let _ = state.broadcast_tx.send(RelayMessage::Private {
            to: my_key.to_string(),
            message: "Account deletion refused: the typed name did not match your registered name.".to_string(),
        });
        return;
    }
    let role = state.db.get_role(my_key).unwrap_or_default();
    if role == crate::relay::storage::owner::OWNER_ROLE {
        let _ = state.broadcast_tx.send(RelayMessage::Private {
            to: my_key.to_string(),
            message: "Account deletion refused: you are this server's owner, and every held copy is sealed to your key card. Hand the owner role to someone first (Server Settings, Hand over ownership).".to_string(),
        });
        return;
    }
    if is_admin_role(&role) {
        let _ = state.broadcast_tx.send(RelayMessage::Private {
            to: my_key.to_string(),
            message: "Account deletion refused: you are an admin. Hand off or remove the admin role first so the server is not orphaned.".to_string(),
        });
        return;
    }
    // Their profile's copy comes off the linked servers first: after the erase there is no copy
    // held here for a withdrawal to replace, so it would go nowhere (BUG-191 Wave 2B).
    crate::relay::handlers::profile::withdraw_on_erase(state, my_key, withdrawal).await;
    // The erase itself: the same steps an admin's erase of someone else takes (account_erase.rs
    // `carry_out`, blocking-and-safe-mode.md 10i), so the two cannot drift apart.
    crate::relay::handlers::account_erase::carry_out(state, my_key, &name, crate::relay::handlers::account_erase::ErasedBy::Themselves).await;
}

// (Legacy group handlers removed 2026-08-23: plaintext group storage
// died with the P2P E2EE group cutover — see storage/groups_p2p.rs.)

pub async fn handle_member_list_request(
    state: &Arc<RelayState>,
    my_key: &str,
    limit: Option<usize>,
    offset: Option<usize>,
    search: Option<String>,
) {
    let limit = limit.unwrap_or(50).min(200);
    let offset = offset.unwrap_or(0);
    let search_ref = search.as_deref();
    let members = state.db.get_members(limit, offset, search_ref).unwrap_or_default();
    let total = state.db.get_member_count(search_ref).unwrap_or(0);
    let data: Vec<MemberData> = members.into_iter().map(|m| MemberData {
        public_key: m.public_key,
        name: m.name,
        role: m.role,
        joined_at: m.joined_at,
        last_seen: m.last_seen,
    }).collect();
    let _ = state.broadcast_tx.send(RelayMessage::MemberListResponse {
        target: Some(my_key.to_string()),
        members: data,
        total,
    });
}

// ── Marketplace handlers ──

pub async fn handle_listing_browse(
    state: &Arc<RelayState>,
    my_key: &str,
) {
    let listings = state.db.get_listings(None, None, 200).unwrap_or_default();
    let data: Vec<ListingData> = listings.iter().map(listing_from_db).collect();
    let _ = state.broadcast_tx.send(RelayMessage::ListingList {
        target: Some(my_key.to_string()),
        listings: data,
    });
}

pub async fn handle_listing_create(
    state: &Arc<RelayState>,
    my_key: &str,
    id: String,
    title: String,
    description: String,
    category: String,
    condition: String,
    price: String,
    payment_methods: String,
    location: String,
) {
    let user_role = state.db.get_role(my_key).unwrap_or_default();
    if !(matches!(user_role.as_str(), "verified" | "donor") || is_staff_role(&user_role)) {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "You must be verified to create listings.".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
        return;
    }
    if title.trim().is_empty() || title.len() > 100 {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "Listing title must be 1-100 characters.".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
        return;
    }
    let seller_name = state.db.name_for_key(my_key).ok().flatten().unwrap_or_else(|| "Anonymous".to_string());
    if let Err(e) = state.db.create_listing(&id, my_key, &seller_name, title.trim(), &description, &category, &condition, &price, &payment_methods, &location) {
        tracing::error!("Failed to create listing: {e}");
        return;
    }
    if let Ok(Some(listing)) = state.db.get_listing_by_id(&id) {
        let _ = state.broadcast_tx.send(RelayMessage::ListingNew {
            listing: listing_from_db(&listing),
        });
    }
}

pub async fn handle_listing_update(
    state: &Arc<RelayState>,
    my_key: &str,
    id: String,
    title: String,
    description: String,
    category: String,
    condition: String,
    price: String,
    payment_methods: String,
    location: String,
    status: Option<String>,
) {
    let user_role = state.db.get_role(my_key).unwrap_or_default();
    let is_admin = is_staff_role(&user_role);
    if let Ok(true) = state.db.update_listing(&id, my_key, title.trim(), &description, &category, &condition, &price, &payment_methods, &location, status.as_deref(), is_admin) {
        if let Ok(Some(listing)) = state.db.get_listing_by_id(&id) {
            let _ = state.broadcast_tx.send(RelayMessage::ListingUpdated {
                listing: listing_from_db(&listing),
            });
        }
    }
}

pub async fn handle_listing_delete(
    state: &Arc<RelayState>,
    my_key: &str,
    id: String,
) {
    let user_role = state.db.get_role(my_key).unwrap_or_default();
    let is_admin = is_staff_role(&user_role);
    if let Ok(true) = state.db.delete_listing(&id, my_key, is_admin) {
        let _ = state.broadcast_tx.send(RelayMessage::ListingDeleted { id });
    }
}

// ── Review handlers ──

pub async fn handle_review_create(
    state: &Arc<RelayState>,
    my_key: &str,
    listing_id: String,
    rating: i32,
    comment: String,
) {
    // Validate rating range.
    if !(1..=5).contains(&rating) {
        let _ = state.broadcast_tx.send(RelayMessage::Private {
            to: my_key.to_string(),
            message: "Rating must be between 1 and 5.".to_string(),
        });
        return;
    }

    // Limit comment length.
    if comment.len() > 2000 {
        let _ = state.broadcast_tx.send(RelayMessage::Private {
            to: my_key.to_string(),
            message: "Review comment must be under 2000 characters.".to_string(),
        });
        return;
    }

    let reviewer_name = state.db.name_for_key(my_key).ok().flatten().unwrap_or_else(|| "Anonymous".to_string());

    match state.db.create_review(&listing_id, my_key, &reviewer_name, rating, &comment) {
        Ok(review_id) => {
            if let Ok(Some(review)) = state.db.get_review_by_id(review_id) {
                let _ = state.broadcast_tx.send(RelayMessage::ReviewCreated {
                    review: review_from_db(&review),
                });
            }
        }
        Err(e) => {
            let _ = state.broadcast_tx.send(RelayMessage::Private {
                to: my_key.to_string(),
                message: e,
            });
        }
    }
}

pub async fn handle_review_delete(
    state: &Arc<RelayState>,
    my_key: &str,
    listing_id: String,
    review_id: i64,
) {
    let user_role = state.db.get_role(my_key).unwrap_or_default();
    let is_admin = is_staff_role(&user_role);

    match state.db.delete_review(review_id, my_key, is_admin) {
        Ok(true) => {
            let _ = state.broadcast_tx.send(RelayMessage::ReviewDeleted {
                listing_id,
                review_id,
            });
        }
        Ok(false) => {
            let _ = state.broadcast_tx.send(RelayMessage::Private {
                to: my_key.to_string(),
                message: "Review not found.".to_string(),
            });
        }
        Err(e) => {
            let _ = state.broadcast_tx.send(RelayMessage::Private {
                to: my_key.to_string(),
                message: e,
            });
        }
    }
}

// ── Notification Preferences handlers ──

/// Only the switches the message names change; the rest keep what is stored (2026-10-30,
/// storage/notification_prefs.rs `NotifPrefsChange`).
pub async fn handle_update_notification_prefs(
    state: &Arc<RelayState>,
    my_key: &str,
    change: crate::relay::storage::NotifPrefsChange,
) {
    let p = match state.db.change_notification_prefs(my_key, &change) {
        Ok(p) => p,
        Err(e) => {
            tracing::error!("Failed to save notification prefs: {e}");
            return;
        }
    };
    // The whole stored set back to every connection of this person, so each device holds what
    // the server holds, not the half that was sent.
    let _ = state.broadcast_tx.send(prefs_data(my_key, Some(p)));
}

/// The whole stored set as `notification_prefs_data` for `my_key`'s connections; the defaults
/// (every switch on, no quiet hours, no exceptions) when nothing is stored.
fn prefs_data(my_key: &str, p: Option<crate::relay::storage::NotifPrefs>) -> RelayMessage {
    match p {
        Some(p) => RelayMessage::NotificationPrefsData {
            dm: p.dm_enabled,
            mentions: p.mentions_enabled,
            tasks: p.tasks_enabled,
            dnd_start: p.dnd_start,
            dnd_end: p.dnd_end,
            quiet_friends: p.quiet_friends,
            quiet_mentions: p.quiet_mentions,
            target: Some(my_key.to_string()),
        },
        None => RelayMessage::NotificationPrefsData {
            dm: true,
            mentions: true,
            tasks: true,
            dnd_start: None,
            dnd_end: None,
            quiet_friends: false,
            quiet_mentions: false,
            target: Some(my_key.to_string()),
        },
    }
}

pub async fn handle_get_notification_prefs(
    state: &Arc<RelayState>,
    my_key: &str,
) {
    let _ = state.broadcast_tx.send(prefs_data(my_key, state.db.get_notification_prefs(my_key)));
}

// ── Device handlers ──

pub async fn handle_device_list_request(
    state: &Arc<RelayState>,
    my_key: &str,
) {
    if let Ok(Some(name)) = state.db.name_for_key(my_key) {
        match state.db.keys_for_name_detailed(&name) {
            Ok(keys) => {
                let peers = state.peers.read().await;
                let devices: Vec<DeviceInfo> = keys.into_iter().map(|(key, label, reg_at)| {
                    let is_online = peers.values().any(|p| p.public_key_hex == key);
                    DeviceInfo {
                        is_current: key == my_key,
                        public_key: key,
                        label,
                        registered_at: reg_at as u64,
                        is_online,
                    }
                }).collect();
                drop(peers);
                let resp = RelayMessage::DeviceList { devices, target: Some(my_key.to_string()) };
                let _ = state.broadcast_tx.send(resp);
            }
            Err(e) => {
                let _ = state.broadcast_tx.send(RelayMessage::Private {
                    to: my_key.to_string(),
                    message: format!("Failed to load devices: {e}"),
                });
            }
        }
    }
}

pub async fn handle_device_label(
    state: &Arc<RelayState>,
    my_key: &str,
    public_key: String,
    label: String,
) {
    if let Ok(Some(name)) = state.db.name_for_key(my_key) {
        let keys = state.db.keys_for_name(&name).unwrap_or_default();
        if keys.contains(&public_key) {
            let label_trimmed = label.trim();
            if label_trimmed.len() > 32 {
                let _ = state.broadcast_tx.send(RelayMessage::Private {
                    to: my_key.to_string(),
                    message: "Label must be 32 characters or less.".to_string(),
                });
            } else {
                let _ = state.db.label_key(&name, &public_key, label_trimmed);
                if let Ok(keys) = state.db.keys_for_name_detailed(&name) {
                    let peers = state.peers.read().await;
                    let devices: Vec<DeviceInfo> = keys.into_iter().map(|(key, label, reg_at)| {
                        let is_online = peers.values().any(|p| p.public_key_hex == key);
                        DeviceInfo {
                            is_current: key == my_key,
                            public_key: key,
                            label,
                            registered_at: reg_at as u64,
                            is_online,
                        }
                    }).collect();
                    drop(peers);
                    let _ = state.broadcast_tx.send(RelayMessage::DeviceList { devices, target: Some(my_key.to_string()) });
                }
            }
        } else {
            let _ = state.broadcast_tx.send(RelayMessage::Private {
                to: my_key.to_string(),
                message: "That key doesn't belong to you.".to_string(),
            });
        }
    }
}

pub async fn handle_device_revoke(
    state: &Arc<RelayState>,
    my_key: &str,
    key_prefix: String,
) {
    // The name this socket shows (else the key's stored one), which the storage checks is still this
    // key's in the revoke's own write; the same command as the chat's /revoke (2026-11-29, the third
    // critic's review; handlers/profile_gate.rs `revoke_command`: at least six plain characters,
    // never this device, revoked devices signed out).
    let shown = state.peers.read().await.get(my_key).and_then(|p| p.display_name.clone());
    let name = match shown {
        Some(n) => Some(n),
        None => state.db.name_for_key(my_key).ok().flatten(),
    };
    let (message, revoked_keys) = crate::relay::handlers::profile_gate::revoke_command(state, my_key, name.as_deref(), &key_prefix).await;
    let _ = state.broadcast_tx.send(RelayMessage::Private { to: my_key.to_string(), message });
    let Some(name) = name.filter(|_| !revoked_keys.is_empty()) else { return };
    // The devices list again, without the revoked ones.
    if let Ok(keys) = state.db.keys_for_name_detailed(&name) {
        let peers = state.peers.read().await;
        let devices: Vec<DeviceInfo> = keys.into_iter().map(|(key, label, reg_at)| {
            let is_online = peers.values().any(|p| p.public_key_hex == key);
            DeviceInfo {
                is_current: key == my_key,
                public_key: key,
                label,
                registered_at: reg_at as u64,
                is_online,
            }
        }).collect();
        drop(peers);
        let _ = state.broadcast_tx.send(RelayMessage::DeviceList { devices, target: Some(my_key.to_string()) });
    }
}

// ── Federation handlers ──

/// Verify an inbound federation hello and, when it passes, return the
/// FederationWelcome to send BACK ON THE PEER'S SOCKET. Returning it (rather
/// than sending) is the 2026-08-13 repair: the old version pushed the
/// welcome into `broadcast_tx`, the channel that fans out to local CHAT
/// CLIENTS, so the peer relay never saw it and every handshake died half
/// open. The caller (federation::run_inbound_peer) owns the socket and
/// delivers the reply.
pub async fn handle_federation_hello(
    state: &Arc<RelayState>,
    server_id: String,
    public_key: String,
    name: String,
    version: String,
    timestamp: u64,
    signature: String,
) -> Option<crate::relay::relay::RelayMessage> {
    // Reject replays before doing any DB work. (Security audit 2026-05-03 H2.)
    if !crate::relay::handlers::broadcast::is_timestamp_fresh(timestamp) {
        tracing::warn!(
            "Federation: rejected hello from {} — timestamp outside ±5 min window (replay?)",
            server_id
        );
        return None;
    }

    if let Ok(servers) = state.db.list_federated_servers() {
        // Match by stored PUBLIC KEY as well as id/url (2026-08-13 repair,
        // defect #6 of the arc): /server-add files a peer under its URL,
        // while a hello introduces itself by its key, so the id/url compares
        // alone could never match a first contact. The key lands on the row
        // at add time via the /api/server-info discovery fetch, which also
        // channel-binds it: the pinned key came from the very URL the
        // operator chose to trust.
        if let Some(server) = servers.iter().find(|s| {
            s.server_id == server_id
                || s.url == server_id
                || s.public_key.as_deref() == Some(public_key.as_str())
        }) {
            if server.trust_tier >= 2 {
                let sig_valid = if let Some(ref stored_pk) = server.public_key {
                    // Canonical preimage "fed_hello\n{server_id}" with the
                    // timestamp appended by the verify helper: exactly what
                    // the sender now signs. (The old verifier checked
                    // "{ts}\n{ts}" against a sender who signed "{ts}";
                    // repaired 2026-08-13.)
                    // Dilithium3 since 2026-09-06: server identity moved off
                    // Ed25519, so a peer pinned before that must be re-pinned.
                    crate::relay::handlers::broadcast::verify_dilithium_signature(
                        stored_pk,
                        &format!("fed_hello\n{}", server_id),
                        timestamp,
                        &signature,
                    )
                } else {
                    // Trust-on-first-contact for the KEY only: the operator
                    // already granted tier 2 to this server row by hand
                    // (/server-trust); the first hello pins its public key,
                    // and every later hello must verify against the pin.
                    let _ = state.db.update_federated_server_info(&server_id, &name, Some(&public_key), false);
                    true
                };
                if sig_valid {
                    let fed_channels = state.db.get_federated_channels().unwrap_or_default();
                    let welcome = RelayMessage::FederationWelcome {
                        server_id: state.db.get_or_create_server_keypair().map(|(pk, _)| pk).unwrap_or_default(),
                        name: std::env::var("SERVER_NAME").unwrap_or_else(|_| "Humanity Relay".to_string()),
                        channels: fed_channels,
                    };
                    let _ = state.db.update_federated_server_status(&server_id, "online");
                    // The version is the peer's own word, outside what it signs: for the log only.
                    tracing::info!("Federation: accepted hello from {} ({}, says it runs {})", name, crate::relay::handlers::federation::key_in_log(&server_id), version);
                    return Some(welcome);
                } else {
                    tracing::warn!("Federation: invalid signature from {}", server_id);
                }
            } else {
                tracing::warn!("Federation: rejected hello from {} — trust tier {} < 2", name, server.trust_tier);
            }
        } else {
            tracing::warn!(
                "Federation: hello from unknown server {} — add it with /server-add and grant trust first",
                server_id
            );
        }
    }
    None
}

pub async fn handle_federated_chat(
    state: &Arc<RelayState>,
    server_id: String,
    server_name: String,
    from_name: String,
    content: String,
    timestamp: u64,
    channel: String,
    signature: Option<String>,
    from_key: String,
) {
    // Security audit 2026-05-03 H3: previously this handler only checked
    // that the source server was trust-tier ≥ 2 and that the channel was
    // federated. The signature field was passed through to broadcast
    // without ever being verified — a compromised tier-2 server could
    // forge chat from any name. Now: require + verify the signature against
    // the source server's stored pubkey. Unsigned messages are rejected outright.
    //
    // Replays (2026-10-22): a chat line arrives NUMBERED in its origin's log
    // (federation_log.rs), applied once and in order, so the old five-minute
    // freshness window, which refused every line a link caught up on, is gone.
    // A line from the future is still refused, and a line already held is not
    // stored twice.
    let a_day_ahead = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64 + 86_400_000;
    if timestamp > a_day_ahead || from_key.is_empty() {
        tracing::warn!("Federation: rejected chat from {}: dated ahead, or no author key", crate::relay::handlers::federation::key_in_log(&server_id));
        return;
    }
    // The author's name is held to the rule this server holds its own members' to (honest_name):
    // an honest origin never lists another, so a line naming its author "System" or a sentence came
    // from a server not following the rules (the owner branch's eighth review: a federated
    // from_name was never checked).
    if !humanity_protocol::key_card::honest_name(&from_name) {
        tracing::warn!("Federation: rejected chat from {}: its author's name is one an honest server never lists", crate::relay::handlers::federation::key_in_log(&server_id));
        return;
    }

    // In a FederatedChat the server_id field IS the sender's public key
    // (forward_to_federation sets it from the keypair), while /server-add
    // files peers under their URL; match by the pinned public_key too or a
    // first-contact peer can never be found (defect #6, 2026-08-13 repair).
    let server = match state.db.list_federated_servers() {
        Ok(list) => list.into_iter().find(|s| {
            s.server_id == server_id
                || s.url == server_id
                || s.public_key.as_deref() == Some(server_id.as_str())
        }),
        Err(_) => None,
    };
    let Some(server) = server else {
        tracing::warn!("Federation: rejected chat from unknown server {}", server_id);
        return;
    };
    if server.trust_tier < 2 {
        tracing::warn!("Federation: rejected chat from {} — trust tier {} < 2", server_id, server.trust_tier);
        return;
    }

    // Verify the signature over the canonical words (federation.rs `chat_words`, the author's key
    // among them); the verify helper appends the time as the signer did.
    let canonical = format!("fed_chat\n{}\n{}\n{}\n{}", from_key, from_name, channel, content);
    let sig_valid = match (signature.as_deref(), server.public_key.as_deref()) {
        (Some(sig), Some(pk)) => crate::relay::handlers::broadcast::verify_dilithium_signature(pk, &canonical, timestamp, sig),
        _ => false,
    };
    if !sig_valid {
        tracing::warn!(
            "Federation: rejected chat from {} on {} — invalid or missing signature",
            server_id, channel
        );
        return;
    }

    if !state.db.is_channel_federated(&channel).unwrap_or(false) {
        return;
    }
    // Moderation honoured across the shared rooms (federation_log.rs, decided 2026-10-22): a key
    // banned HERE, or by any server linked here at tier 2 that shares the rooms, is not shown, and
    // a line already held (a catch-up after a restart) is not stored twice.
    if state.db.is_banned(&from_key).unwrap_or(false) || state.db.fed_banned_by(&from_key).ok().flatten().is_some() {
        tracing::info!("Federation: a chat line from {} by a banned key was not shown", crate::relay::handlers::federation::key_in_log(&server_id));
        return;
    }
    if state.db.fed_message_held(&server_id, &from_key, timestamp).unwrap_or(false) {
        return;
    }
    // Persist BEFORE broadcasting so the line survives a restart. This was
    // the last split-brain of the federation repair (2026-08-13): the
    // verifying handler only broadcast, while the persisting path (the old
    // outbound pump) never verified; each direction had half the correct
    // behavior and the two-relay test caught the union being empty.
    let msg_json = serde_json::json!({
        "type": "federated_chat",
        "server_id": &server_id,
        "server_name": &server_name,
        "from_name": &from_name,
        "content": &content,
        "timestamp": timestamp,
        "channel": &channel,
        // The author: what the origin's edits, deletes and erases name (storage/federation_log.rs).
        "from_key": &from_key,
    });
    let _ = state.db.store_federated_message(
        &channel,
        &from_name,
        &server_id,
        &content,
        timestamp,
        &msg_json.to_string(),
        &server_id,
    );
    let federated_msg = RelayMessage::FederatedChat {
        server_id, server_name, from_name, content, timestamp, channel, signature, from_key: Some(from_key),
    };
    let _ = state.broadcast_tx.send(federated_msg);
}

// ── Stream handlers ──
//
// Livestreaming moved to its own file in 2026-09-19 under the file-size
// ratchet: eleven handlers, a WebRTC signalling triangle and their own test
// module, all talking only to each other and to `state.live_streams`. A
// `#[path]` CHILD, so `use super::*` gives it everything this file has and
// the re-export keeps every `handle_stream_*` call in relay.rs resolving.
#[path = "stream.rs"]
mod stream;
pub use stream::*;

// ── Project handlers ──

/// Build a ProjectData from a storage record + task count.
fn project_record_to_data(
    rec: &crate::relay::storage::ProjectRecord,
    task_count: i64,
) -> ProjectData {
    ProjectData {
        id: rec.id.clone(),
        name: rec.name.clone(),
        description: rec.description.clone(),
        owner_key: rec.owner_key.clone(),
        visibility: rec.visibility.clone(),
        color: rec.color.clone(),
        icon: rec.icon.clone(),
        created_at: rec.created_at.clone(),
        task_count,
    }
}

pub async fn handle_project_list(
    state: &Arc<RelayState>,
    my_key: &str,
) {
    let projects_with_counts = state.db.get_projects_visible_to(my_key).unwrap_or_default();
    let projects: Vec<ProjectData> = projects_with_counts
        .iter()
        .map(|(rec, tc)| project_record_to_data(rec, *tc))
        .collect();
    let _ = state.broadcast_tx.send(RelayMessage::ProjectListResponse {
        target: Some(my_key.to_string()),
        projects,
    });
}

pub async fn handle_project_create(
    state: &Arc<RelayState>,
    my_key: &str,
    name: String,
    description: String,
    visibility: String,
    color: String,
    icon: String,
) {
    // Validate name.
    if name.trim().is_empty() || name.len() > 100 {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "Project name must be 1-100 characters.".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
        return;
    }
    if description.len() > 2000 {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "Project description too long (max 2000 chars).".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
        return;
    }

    let valid_vis = ["public", "private", "members-only"];
    let vis = if valid_vis.contains(&visibility.as_str()) { &visibility } else { "public" };

    let id = uuid::Uuid::new_v4().to_string();
    match state.db.create_project(&id, &name, &description, my_key, vis, &color, &icon) {
        Ok(()) => {
            if let Ok(Some(rec)) = state.db.get_project_by_id(&id) {
                let pd = project_record_to_data(&rec, 0);
                let _ = state.broadcast_tx.send(RelayMessage::ProjectCreated { project: pd });
            }
        }
        Err(e) => {
            tracing::error!("Failed to create project: {e}");
        }
    }
}

pub async fn handle_project_update(
    state: &Arc<RelayState>,
    my_key: &str,
    id: String,
    name: String,
    description: String,
    visibility: String,
    color: String,
    icon: String,
) {
    if id == "default" {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "Cannot modify the default project.".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
        return;
    }
    if name.trim().is_empty() || name.len() > 100 {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "Project name must be 1-100 characters.".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
        return;
    }

    let valid_vis = ["public", "private", "members-only"];
    let vis = if valid_vis.contains(&visibility.as_str()) { &visibility } else { "public" };
    let is_admin = is_admin_role(&state.db.get_role(my_key).unwrap_or_default());

    match state.db.update_project(&id, my_key, &name, &description, vis, &color, &icon, is_admin) {
        Ok(true) => {
            // Fetch updated record with task count.
            let projects = state.db.get_projects_visible_to(my_key).unwrap_or_default();
            if let Some((rec, tc)) = projects.iter().find(|(r, _)| r.id == id) {
                let pd = project_record_to_data(rec, *tc);
                let _ = state.broadcast_tx.send(RelayMessage::ProjectUpdated { project: pd });
            }
        }
        Ok(false) => {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: "Project not found or you don't have permission.".to_string(),
            };
            let _ = state.broadcast_tx.send(private);
        }
        Err(e) => tracing::error!("Project update error: {e}"),
    }
}

pub async fn handle_project_delete(
    state: &Arc<RelayState>,
    my_key: &str,
    id: String,
) {
    if id == "default" {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "Cannot delete the default project.".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
        return;
    }
    let is_admin = is_admin_role(&state.db.get_role(my_key).unwrap_or_default());
    match state.db.delete_project(&id, my_key, is_admin) {
        Ok(true) => {
            let _ = state.broadcast_tx.send(RelayMessage::ProjectDeleted { id });
        }
        Ok(false) => {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: "Project not found or you don't have permission.".to_string(),
            };
            let _ = state.broadcast_tx.send(private);
        }
        Err(e) => tracing::error!("Project delete error: {e}"),
    }
}

// ── Trade handlers ──

/// Helper: convert a TradeRecord to a TradeDataPayload for sending to clients.
fn trade_to_payload(t: &crate::relay::storage::TradeRecord) -> TradeDataPayload {
    let initiator_items: Vec<TradeItem> = serde_json::from_str(&t.initiator_items).unwrap_or_default();
    let recipient_items: Vec<TradeItem> = serde_json::from_str(&t.recipient_items).unwrap_or_default();
    TradeDataPayload {
        id: t.id.clone(),
        initiator_key: t.initiator_key.clone(),
        recipient_key: t.recipient_key.clone(),
        status: t.status.clone(),
        initiator_items,
        recipient_items,
        initiator_confirmed: t.initiator_confirmed,
        recipient_confirmed: t.recipient_confirmed,
        created_at: t.created_at,
        completed_at: t.completed_at,
        message: t.message.clone(),
    }
}

/// Send trade data to both parties. TARGETED private wrappers only (v0.756):
/// an earlier untargeted `TradeData` broadcast here delivered every trade's
/// item lists to every connected client; the private `__trade_data__:` path
/// (which web and native both consume) was always the intended delivery.
fn send_trade_data(state: &Arc<RelayState>, trade: &crate::relay::storage::TradeRecord) {
    let payload = trade_to_payload(trade);
    let json = serde_json::to_string(&RelayMessage::TradeData { trade: payload }).unwrap_or_default();
    let priv_init = RelayMessage::Private {
        to: trade.initiator_key.clone(),
        message: format!("__trade_data__:{}", json),
    };
    let priv_recv = RelayMessage::Private {
        to: trade.recipient_key.clone(),
        message: format!("__trade_data__:{}", json),
    };
    let _ = state.broadcast_tx.send(priv_init);
    let _ = state.broadcast_tx.send(priv_recv);
}

/// The longest note a trade request may carry when its sender holds no
/// friendship certificate from the person they are asking. Longer notes are
/// cut to this many characters.
///
/// Why 80 (2026-10-09, blocking-and-safe-mode.md 3.7.5): the note is there for
/// "optional greeting / what you are after" (the hint on both clients), and one
/// such line fits easily: "Hi, I have 20 wheat seeds, would you trade a hand
/// axe?" is 54. The trade itself is in the structured item lists, which this
/// does not touch. What 80 rules out is the trade request working as a free
/// letter box to strangers: paragraphs of pitch or abuse that would otherwise
/// arrive outside the knock budget and, unlike a DM, in plain text that the
/// relay stores (`trades.message`). Friends are not cut: they can send each
/// other unlimited sealed DMs anyway.
const TRADE_NOTE_MAX_CHARS_NON_FRIEND: usize = 80;

pub async fn handle_trade_request(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    let target_key = match raw.get("target_key").and_then(|v| v.as_str()) {
        Some(k) if !k.is_empty() && k != my_key => k,
        _ => {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: "Invalid trade target.".to_string(),
            };
            let _ = state.broadcast_tx.send(private);
            return;
        }
    };
    let message = raw.get("message").and_then(|v| v.as_str()).unwrap_or("");

    // Who can reach me (handlers/reach.rs): the target's trade audience, checked with the pass
    // they gave the sender, before anything is said about their presence. Refused: the sender
    // gets `reach_refused` and nothing is stored.
    let Some(admitted) = reach::admit(state, target_key, my_key, reach::Kind::Trade, raw.get("friend_cert").and_then(|v| v.as_str())) else {
        return;
    };

    // Check target is online. A target who hides their presence is treated
    // as reachable whether they are connected or not (see may_report_offline):
    // the trade is created either way, and reaches them now if they are online
    // or in their trade list when they next look.
    let target_online = state.peers.read().await.contains_key(target_key);
    if !target_online && may_report_offline(state, target_key) {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "Trade target is not online.".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
        return;
    }

    // Limit active trades per user (max 10): the ones this person started and has not finished,
    // and the received ones they took up. Requests others sent them that they have not answered
    // do not count (2026-10-10): otherwise ten strangers' pending requests stopped a person from
    // starting a trade of their own (strangers' requests are already capped by the knock budget).
    if let Ok(trades) = state.db.get_trades_for_user(my_key) {
        let active = trades
            .iter()
            .filter(|t| {
                (t.initiator_key == my_key && (t.status == "pending" || t.status == "active"))
                    || (t.recipient_key == my_key && t.status == "active")
            })
            .count();
        if active >= 10 {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: "Too many active trades (max 10). Cancel some first.".to_string(),
            };
            let _ = state.broadcast_tx.send(private);
            return;
        }
    }

    // A trade request is a way to put words in front of someone, so it obeys
    // the same rule as a DM (2026-10-09, blocking-and-safe-mode.md 3.7.5): with
    // a friendship pass from the target it is unlimited; let in without one (an
    // `anyone` or `groups` trade audience) it is a knock, spent from the sender's
    // one daily budget for DMs and trade requests together, and its note is cut
    // short. The pass was checked by `reach::admit` above, exactly as a DM's is
    // (handlers/friend_passes.rs), so the relay still keeps no record of who is
    // friends with whom. Admins and moderators skip the budget, as they do for DMs.
    let is_friend = admitted.pass.is_some();
    if !is_friend {
        let user_role = state.db.get_role(my_key).unwrap_or_default();
        let budget_exempt = is_staff_role(&user_role);
        if !budget_exempt && !reach::spend_knock(state, my_key).await {
            let _ = state.broadcast_tx.send(RelayMessage::Private {
                to: my_key.to_string(),
                message: format!(
                    "🔒 Daily limit for trade requests to people who haven't befriended you yet ({DM_KNOCKS_PER_DAY}/day, shared with messages). Once they add you as a friend, trade requests are unlimited."
                ),
            });
            return;
        }
    }
    let note: String = if is_friend {
        message.to_string()
    } else {
        message.chars().take(TRADE_NOTE_MAX_CHARS_NON_FRIEND).collect()
    };
    if note.len() < message.len() {
        let _ = state.broadcast_tx.send(RelayMessage::Private {
            to: my_key.to_string(),
            message: format!(
                "Your trade note was shortened to {TRADE_NOTE_MAX_CHARS_NON_FRIEND} characters: notes to people who haven't befriended you yet are kept to one short line."
            ),
        });
    }

    let trade_id = format!("trade_{}", rand::rng().random::<u64>());
    match state.db.create_trade(&trade_id, my_key, target_key, if note.is_empty() { None } else { Some(note.as_str()) }) {
        Ok(()) => {
            if let Ok(Some(trade)) = state.db.get_trade(&trade_id) {
                send_trade_data(state, &trade);
            }
        }
        Err(e) => tracing::error!("Trade create error: {e}"),
    }
}

pub async fn handle_trade_response(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    let trade_id = match raw.get("trade_id").and_then(|v| v.as_str()) {
        Some(id) => id,
        None => return,
    };
    let accepted = raw.get("accepted").and_then(|v| v.as_bool()).unwrap_or(false);

    // Only the recipient can respond.
    if let Ok(Some(trade)) = state.db.get_trade(trade_id) {
        if trade.recipient_key != my_key {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: "Only the trade recipient can accept/reject.".to_string(),
            };
            let _ = state.broadcast_tx.send(private);
            return;
        }
        match state.db.respond_to_trade(trade_id, accepted) {
            Ok(true) => {
                if let Ok(Some(updated)) = state.db.get_trade(trade_id) {
                    send_trade_data(state, &updated);
                }
            }
            Ok(false) => {
                let private = RelayMessage::Private {
                    to: my_key.to_string(),
                    message: "Trade not found or not pending.".to_string(),
                };
                let _ = state.broadcast_tx.send(private);
            }
            Err(e) => tracing::error!("Trade response error: {e}"),
        }
    }
}

pub async fn handle_trade_update_items(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    let trade_id = match raw.get("trade_id").and_then(|v| v.as_str()) {
        Some(id) => id,
        None => return,
    };
    let items = match raw.get("items") {
        Some(v) => v.to_string(),
        None => return,
    };

    // Validate items JSON parses as an array.
    if serde_json::from_str::<Vec<TradeItem>>(&items).is_err() {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: "Invalid items format.".to_string(),
        };
        let _ = state.broadcast_tx.send(private);
        return;
    }

    if let Ok(Some(trade)) = state.db.get_trade(trade_id) {
        let side = if my_key == trade.initiator_key {
            "initiator"
        } else if my_key == trade.recipient_key {
            "recipient"
        } else {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: "You are not part of this trade.".to_string(),
            };
            let _ = state.broadcast_tx.send(private);
            return;
        };

        match state.db.update_trade_items(trade_id, side, &items) {
            Ok(true) => {
                if let Ok(Some(updated)) = state.db.get_trade(trade_id) {
                    send_trade_data(state, &updated);
                }
            }
            Ok(false) => {
                let private = RelayMessage::Private {
                    to: my_key.to_string(),
                    message: "Trade not active or not found.".to_string(),
                };
                let _ = state.broadcast_tx.send(private);
            }
            Err(e) => tracing::error!("Trade update items error: {e}"),
        }
    }
}

pub async fn handle_trade_confirm(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    let trade_id = match raw.get("trade_id").and_then(|v| v.as_str()) {
        Some(id) => id,
        None => return,
    };

    match state.db.confirm_trade(trade_id, my_key) {
        Ok((true, both_confirmed)) => {
            if both_confirmed {
                // Both confirmed — complete the trade.
                match state.db.complete_trade(trade_id) {
                    Ok(true) => {
                        if let Ok(Some(completed)) = state.db.get_trade(trade_id) {
                            send_trade_data(state, &completed);
                            // Also send a completion notification.
                            let comp_msg1 = RelayMessage::Private {
                                to: completed.initiator_key.clone(),
                                message: format!("__trade_complete__:{{\"trade_id\":\"{}\"}}", trade_id),
                            };
                            let comp_msg2 = RelayMessage::Private {
                                to: completed.recipient_key.clone(),
                                message: format!("__trade_complete__:{{\"trade_id\":\"{}\"}}", trade_id),
                            };
                            let _ = state.broadcast_tx.send(comp_msg1);
                            let _ = state.broadcast_tx.send(comp_msg2);
                        }
                    }
                    Ok(false) => tracing::warn!("Trade completion failed for {trade_id}"),
                    Err(e) => tracing::error!("Trade complete error: {e}"),
                }
            } else {
                // Only one side confirmed so far — notify both.
                if let Ok(Some(updated)) = state.db.get_trade(trade_id) {
                    send_trade_data(state, &updated);
                }
            }
        }
        Ok((false, _)) => {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: "Trade not active, not found, or you're not part of it.".to_string(),
            };
            let _ = state.broadcast_tx.send(private);
        }
        Err(e) => tracing::error!("Trade confirm error: {e}"),
    }
}

pub async fn handle_trade_cancel(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    let trade_id = match raw.get("trade_id").and_then(|v| v.as_str()) {
        Some(id) => id,
        None => return,
    };

    match state.db.cancel_trade(trade_id, my_key) {
        Ok(true) => {
            if let Ok(Some(cancelled)) = state.db.get_trade(trade_id) {
                send_trade_data(state, &cancelled);
            }
        }
        Ok(false) => {
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: "Trade not found, already completed, or you're not part of it.".to_string(),
            };
            let _ = state.broadcast_tx.send(private);
        }
        Err(e) => tracing::error!("Trade cancel error: {e}"),
    }
}

pub async fn handle_trade_list_request(
    state: &Arc<RelayState>,
    my_key: &str,
) {
    match state.db.get_trades_for_user(my_key) {
        Ok(trades) => {
            let payloads: Vec<TradeDataPayload> = trades.iter().map(trade_to_payload).collect();
            let json = serde_json::json!({
                "type": "trade_list",
                "trades": payloads,
            }).to_string();
            let private = RelayMessage::Private {
                to: my_key.to_string(),
                message: format!("__trade_list__:{}", json),
            };
            let _ = state.broadcast_tx.send(private);
        }
        Err(e) => tracing::error!("Trade list error: {e}"),
    }
}

// ── Game state handlers ──

/// Handle a client joining the game world.
/// Creates a player entity in GameWorld, sends Welcome with world snapshot,
/// and broadcasts PlayerJoined to all other clients.
///
/// `conn_id` is the socket the join arrived on: it takes the identity's game
/// seat, so that socket's close starts the game departure even while another
/// socket of theirs (a web tab) stays open (2026-10-02, `live_conns`).
pub async fn handle_game_join(
    state: &Arc<RelayState>,
    my_key: &str,
    conn_id: u64,
    raw: &serde_json::Value,
) {
    // Clamp the display name like every other relay name path (chat 48,
    // channels 24) -- v0.779: an unclamped name was stamped into
    // the persisted world entity, every broadcast, and every future joiner's
    // snapshot, so a single oversized join bloated them all permanently.
    let player_name = {
        let raw_name = raw.get("player_name").and_then(|v| v.as_str()).unwrap_or("");
        let trimmed = raw_name.trim();
        let clamped: String = trimmed.chars().take(48).collect();
        if clamped.is_empty() { "Anonymous".to_string() } else { clamped }
    };

    // ── Game-world ban gate (v0.474) ──
    // Playing on the shared world is a PRIVILEGE; a game ban blocks the spawn
    // here, BEFORE the world lock, so a banned player never gets an entity and
    // never broadcasts a join. This reads ONLY game_banned_keys and never the
    // chat banned_keys table -- a game-banned user keeps full chat + DM access
    // (free speech is a right). Bots (key starts with "bot_") are exempt, same
    // carve-out as the identify gate. FAIL CLOSED: a DB error denies the join
    // (this is a moderation gate, unlike the fail-open chat connect check).
    if !my_key.starts_with("bot_") {
        match state.db.is_game_banned(my_key) {
            Ok(Some(ban)) => {
                send_game_private(state, my_key, &serde_json::json!({
                    "type": "game_join_denied",
                    "reason": ban.reason,
                    "chat_unaffected": true,
                    "message": "You are banned from the game world. Chat is unaffected.",
                })).await;
                tracing::info!("Game-join denied for a banned key (chat unaffected)");
                return;
            }
            Ok(None) => {}
            Err(e) => {
                tracing::error!("is_game_banned failed: {e} -- denying join (fail closed)");
                send_game_private(state, my_key, &serde_json::json!({
                    "type": "game_join_denied",
                    "reason": "server error",
                    "chat_unaffected": true,
                    "message": "Could not verify game access right now. Chat is unaffected; try again shortly.",
                })).await;
                return;
            }
        }
    }

    // A join naming ANOTHER ship, or naming one when this relay has none, is refused before
    // anything is spawned (home_plots.rs).
    let join_home = crate::relay::handlers::game_state::JoinHome::from_join(raw);
    if crate::relay::handlers::home_plots::refused_join(state, my_key, &join_home).await {
        return;
    }
    let mut world = state.game_world.write().await;
    // Again under the lock (BUG-135): an erase records before it takes this lock, so a join whose first check raced it is refused here (sign_ups.rs).
    if !my_key.starts_with("bot_") && state.db.erased_account_remembered(my_key) { drop(world); crate::relay::handlers::sign_ups::refused_erased_join(state, my_key).await; return; }
    // Their home on the ship (increment 1b): for a join naming this ship, the plot they hold,
    // else the first free one; else a guest spot in the Commons; at their own door
    // (game_state.rs JoinHome). Asked on a rejoin too, so every welcome names it.
    let home = world.assign_home(&state.db, my_key, &join_home);

    // A join for an ALREADY-PRESENT player is a RESYNC, not an error (v0.779).
    // The native client re-sends game_join after a local menu round-trip (it
    // tears down its remote-avatar mirror when leaving the world view); the
    // old silent `return` here meant the rejoiner never got a fresh
    // game_welcome/world snapshot, so everyone on their screen degraded to
    // "Player N" placeholders and stationary players went invisible. Reuse
    // the live entity and fall through to send a fresh welcome; skip the
    // duplicate player_joined broadcast (others still have the entity).
    let mut held_for_grace = false;
    let (player_id, is_rejoin) = match world.find_player_entity(my_key) {
        Some(id) => {
            // They are back inside the grace period (or never really left):
            // cancel the pending despawn and hand them their own entity back,
            // position and in-progress state intact.
            held_for_grace = state.link_dead.write().await.remove(my_key).is_some();
            if held_for_grace {
                tracing::info!("Game: a player reconnected within the grace period; place kept");
            }
            tracing::info!("Game: rejoin -- resyncing entity {}", id);
            (id, true)
        }
        None => {
            // Spawn on their plot (increment 1b). spawn_player always grants the
            // explore_ship starter quest with zeroed stats.
            (world.spawn_player(my_key, home.spawn), false)
        }
    };

    // Re-seed a RETURNING player from durable storage so they keep their
    // quest progress / XP / reputation across relay restarts (or across a
    // world-snapshot version bump, which is keyed separately). A brand-new
    // player has no saved row and keeps the fresh explore_ship grant above.
    // Skipped on a REJOIN: the live entity's progress is newer than the last
    // durable save; re-seeding would roll it back. (v0.779)
    if !is_rejoin {
        match state.db.load_player_progress(my_key) {
            Ok(Some(p)) => {
                world.seed_player_progress(
                    player_id,
                    p.current_quest.as_deref(),
                    &p.completed_quests,
                    p.xp,
                    p.reputation,
                );
                tracing::info!("Restored player progress: quest={:?}, xp={}, rep={}", p.current_quest, p.xp, p.reputation);
            }
            Ok(None) => {} // new player — nothing to restore
            Err(e) => tracing::warn!("Could not load a player's progress: {e}"),
        }
    }
    // The plot their quest's "find your home" step reads (increment 3, ship_world.rs).
    world.set_home_plot(player_id, home.plot.as_ref());

    // Stamp the display name onto the player entity (v0.774) so the world
    // snapshot a LATER joiner receives carries real names for people already
    // present -- without this they'd all read "Player" until they moved. The
    // game_player_joined broadcast already carries the name for the join-after
    // case; this closes the join-before (snapshot) case. Additive component,
    // backward-compatible with existing persisted snapshots.
    // How they look (2026-09-29): clamped here too, then kept on the entity
    // like the name, so a later joiner's snapshot shows them as they are.
    let look = raw.get("appearance").and_then(humanity_core::player_look::PlayerLook::from_json);
    if let Some(e) = world.entities.get_mut(&player_id) {
        if let Some(obj) = e.components.as_object_mut() {
            obj.insert("name".to_string(), serde_json::json!(player_name));
            // Their identity key, like the name, so a player who blocked them can leave their
            // figure and name undrawn (blocking-and-safe-mode.md 4.5). The members list already
            // shows every key beside its name, so this tells nobody anything new.
            obj.insert("key".to_string(), serde_json::json!(my_key));
            if let Some(l) = &look {
                obj.insert("appearance".to_string(), l.to_json());
            }
        }
    }
    // Entity position for the joined broadcast below: the live spot on a
    // rejoin, the spawn point on a fresh join. (v0.779)
    let entity_pos = world
        .entities
        .get(&player_id)
        .map(|e| e.position)
        .unwrap_or([0.0, 1.0, 0.0]);

    // This socket now holds the game seat (a rejoin from a fresh socket moves
    // it). Taken while the world lock is held, so a despawn cannot slip in
    // between the entity existing and the seat naming its socket.
    let seat_was = crate::relay::handlers::live_conns::take_game_seat(state, my_key, conn_id).await;

    // Increment 4: a fresh allowance for a spawn, one move's grant for a reconnect, nothing for
    // a join repeated on the same socket (move_check.rs `JoinKind`); who they see and who sees
    // them (game_interest.rs). Their welcome lists the movers in their view; the others who see
    // them are told of them below, before the world is let go (game_interest.rs, P4).
    world.moves_on_join(player_id, super::move_check::JoinKind::of(is_rejoin, held_for_grace, seat_was, conn_id));
    let changes = world.rejudge_view(player_id);
    let seen_by = world.viewer_keys(player_id);
    let view_msgs = if is_rejoin { world.view_messages(&changes, Some(player_id)) } else { Vec::new() };
    let snapshot = world.snapshot_for(player_id);
    let game_time = world.game_time;
    let ship = serde_json::json!({ "id": world.ship_plots.ship_id, "hash": world.ship_plots.ship_hash });
    // Surface the starter quest in the welcome payload so AI agents
    // (and humans) know what to do without parsing world_snapshot.
    let current_quest = world
        .entities
        .get(&player_id)
        .and_then(|e| e.components.get("current_quest"))
        .cloned();
    // Surface the room list so AI agents can navigate the explore_ship
    // quest without a separate query — each entry has id, name, type,
    // position, size, and the player-spawnable center point.
    let rooms_summary: Vec<serde_json::Value> = world.rooms.iter().map(|r| {
        let center = [
            r.position[0] + r.size[0] / 2.0,
            r.position[1] + 1.0,
            r.position[2] + r.size[2] / 2.0,
        ];
        serde_json::json!({
            "id": r.id,
            "name": r.name,
            "room_type": r.room_type,
            "position": r.position,
            "size": r.size,
            "center": center,
        })
    }).collect();

    // Build snapshot JSON values.
    let snapshot_json: Vec<serde_json::Value> = snapshot.iter().map(|s| {
        serde_json::json!({
            "entity_id": s.entity_id,
            "entity_type": s.entity_type,
            "position": s.position,
            "rotation": s.rotation,
            "components": s.components,
        })
    }).collect();

    // Send Welcome to the joining player.
    let mut welcome = serde_json::json!({
        "type": "game_welcome",
        "player_id": player_id,
        "world_snapshot": snapshot_json,
        "game_time": game_time,
        "rooms": rooms_summary,
        // Increment 1b: where their home is ({id, kind, origin, size}, null for a guest)
        // and which ship (the client refuses to join a ship that is not its own).
        "home_plot": home.home_plot_json(),
        "ship": ship,
        // False when spawned afresh (first join, after a game_leave, the grace or a relay
        // restart): the game then stands where this welcome holds it (home_plot.rs).
        "rejoin": is_rejoin,
        "ranks": super::shared_build::ranks_of(state, my_key), // what they may build or take down beyond their own plot (increment 5)
        "rules": super::gameplay_rules::welcome_field(state), // the gameplay rules everyone here plays by (2026-11-21)
    });
    home.add_to_welcome(&mut welcome); // a guest: which kind was full, how many of each are free (increment 6, game_state.rs)
    if let Some(q) = current_quest {
        welcome["current_quest"] = q;
    }
    let private = RelayMessage::Private {
        to: my_key.to_string(),
        message: format!("__game__:{}", welcome),
    };
    let _ = state.broadcast_tx.send(private);
    super::shared_build::on_join(state, &mut world, player_id, my_key); // the building pieces in their view, after the welcome (increment 5)

    // PlayerJoined to the players who have them in view (increment 4; it went to every socket)
    // -- only for a FRESH join (v0.779): on a rejoin everyone else still has the entity, and
    // one who lost it while they were away is sent it whole. Position comes from the entity
    // (its live spot on a rejoin, the spawn point on a fresh join).
    super::game_interest::send_each(state, view_msgs);
    if !is_rejoin {
        let joined = serde_json::json!({
            "type": "game_player_joined",
            "player_id": player_id,
            "name": player_name,
            "key": my_key,
            "position": entity_pos,
            "appearance": look.map(|l| l.to_json()),
        });
        super::game_interest::send_to(state, seen_by, &joined);
    }
    // Only now let the world go: every message above went out in the order of the world it
    // describes, so no later move can be sent ahead of it (increment 4 review, P4).
    drop(world);

    tracing::info!("Game: a player joined as entity {}", player_id);
}

// ── Game admin: game-world bans (v0.474), SEPARATE from chat moderation ──
//
// These three handlers mirror the chat ban handlers (relay.rs BannedListRequest
// / Unban) but operate ONLY on the game_banned_keys table. They reuse the exact
// same authoritative gate -- `state.db.get_role(my_key)` must be "admin" or
// "owner" -- so there is no new auth surface. The socket's `my_key` is already
// proven by the two-phase Dilithium identify challenge. Replies go out via
// `send_game_private` (a Private targeted to the requesting admin), so the ban
// list never leaks to non-admins and no broadcast-loop edit is needed.

/// True if this key is an admin or owner (the game-admin gate). Defaults to
/// false (deny) on any DB error -- consistent with refusing the action.
pub(crate) fn is_game_admin(state: &Arc<RelayState>, my_key: &str) -> bool {
    is_admin_role(&state.db.get_role(my_key).unwrap_or_default())
}

/// Admin issues a game-world ban. Refuses non-admins, self-targets, and
/// protected (admin/owner) targets. Records `banned_by = my_key` for audit,
/// evicts the target from the live WORLD only (chat untouched), then pushes the
/// refreshed ban list back to the requesting admin.
pub async fn handle_game_ban(state: &Arc<RelayState>, my_key: &str, raw: &serde_json::Value) {
    if !is_game_admin(state, my_key) {
        send_game_private(state, my_key, &serde_json::json!({
            "type": "game_admin_error",
            "message": "Not authorized: game bans require an admin or owner role.",
        })).await;
        return;
    }
    let target = raw.get("target").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let reason = raw.get("reason").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if target.is_empty() {
        send_game_private(state, my_key, &serde_json::json!({
            "type": "game_admin_error",
            "message": "No target public key provided.",
        })).await;
        return;
    }
    if target == my_key {
        send_game_private(state, my_key, &serde_json::json!({
            "type": "game_admin_error",
            "message": "You can't game-ban yourself.",
        })).await;
        return;
    }
    // Don't let an admin game-ban another admin/owner.
    let target_role = state.db.get_role(&target).unwrap_or_default();
    if is_admin_role(&target_role) {
        send_game_private(state, my_key, &serde_json::json!({
            "type": "game_admin_error",
            "message": "That account is protected (admin/owner) and can't be game-banned.",
        })).await;
        return;
    }
    // v1: account-wide game ban (character_id = None).
    if let Err(e) = state.db.game_ban(&target, None, &reason, my_key) {
        tracing::error!("game_ban({}) failed: {}", target, e);
        send_game_private(state, my_key, &serde_json::json!({
            "type": "game_admin_error",
            "message": "Failed to record the game ban.",
        })).await;
        return;
    }
    // Who banned whom is the banned list's (it goes with the account), never the log's: the
    // admin log's rule (storage/admin_log.rs).
    tracing::info!("Game-ban issued (reason: {})", reason);
    // Evict from the live world only: despawn now and broadcast
    // game_player_left, and do NOT close the chat socket. Not
    // handle_game_disconnect (2026-10-03): with a reconnect grace above zero
    // (90 s by default) that only marks the player link-dead and keeps their
    // seat, so a banned figure stood in the world, still moving, for the
    // whole grace, and a socket closing in that window started it over.
    despawn_player_now(state, &target).await;
    // Push the refreshed list back to the issuing admin.
    handle_game_banned_list(state, my_key).await;
}

/// Admin lifts a game-world ban (account-wide). Refuses non-admins.
pub async fn handle_game_unban(state: &Arc<RelayState>, my_key: &str, raw: &serde_json::Value) {
    if !is_game_admin(state, my_key) {
        send_game_private(state, my_key, &serde_json::json!({
            "type": "game_admin_error",
            "message": "Not authorized: game unbans require an admin or owner role.",
        })).await;
        return;
    }
    let target = raw.get("target").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if target.is_empty() {
        return;
    }
    if let Err(e) = state.db.game_unban(&target, None) {
        tracing::error!("game_unban({}) failed: {}", target, e);
    } else {
        tracing::info!("Game-unban issued");
    }
    handle_game_banned_list(state, my_key).await;
}

/// Admin requests the current game-ban list. Refuses non-admins. The reply is
/// targeted privately to the requesting admin (never broadcast).
pub async fn handle_game_banned_list(state: &Arc<RelayState>, my_key: &str) {
    if !is_game_admin(state, my_key) {
        send_game_private(state, my_key, &serde_json::json!({
            "type": "game_admin_error",
            "message": "Not authorized: the game-ban list is admin/owner only.",
        })).await;
        return;
    }
    let bans = state.db.list_game_bans().unwrap_or_default();
    send_game_private(state, my_key, &serde_json::json!({
        "type": "game_banned_list",
        "users": bans,
    })).await;
}

/// The look's rate clock: seconds since the relay first needed it (monotonic, never the wall clock).
fn look_clock() -> f64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
}

/// A CHANGED LOOK (2026-11-09, character animation's "the look"; docs/design/character-animation.md
/// section 16): the player's look read through the one clamping reader (`PlayerLook::from_json`:
/// ranges clamped, unknown sliders, garments and cosmetics dropped, the counts capped), refused when
/// their last one was accepted under `LOOK_EVERY_S` ago (the app collapses its changes to the latest
/// and waits; a modified client is held to it here), kept on their entity so a later joiner's
/// snapshot shows it, and returned with who sees them now. None when refused.
pub(crate) fn take_look(world: &mut crate::relay::handlers::game_state::GameWorld, key: &str, raw: &serde_json::Value, now: f64) -> Option<(u64, serde_json::Value, std::collections::HashSet<String>)> {
    let player_id = world.find_player_entity(key)?;
    if !humanity_core::player_look::look_due(world.look_accepted.get(key).copied(), now) {
        return None;
    }
    let look = raw.get("appearance").and_then(humanity_core::player_look::PlayerLook::from_json)?;
    world.look_accepted.insert(key.to_string(), now);
    let wire = look.to_json();
    if let Some(obj) = world.entities.get_mut(&player_id).and_then(|e| e.components.as_object_mut()) {
        obj.insert("appearance".to_string(), wire.clone());
    }
    Some((player_id, wire, world.viewer_keys(player_id)))
}

pub async fn handle_game_look(state: &Arc<RelayState>, my_key: &str, raw: &serde_json::Value) {
    let mut world = state.game_world.write().await;
    let Some((player_id, appearance, viewers)) = take_look(&mut world, my_key, raw, look_clock()) else { return };
    let msg = serde_json::json!({ "type": "game_player_look", "player_id": player_id, "appearance": appearance });
    super::game_interest::send_to(state, viewers, &msg);
}

/// Handle a position update from a game client.
/// Validates the update, applies it server-side, and relays to other clients.
pub async fn handle_game_position_update(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    let position: [f32; 3] = match raw.get("position").and_then(|v| {
        let arr = v.as_array()?;
        if arr.len() != 3 { return None; }
        Some([
            arr[0].as_f64()? as f32,
            arr[1].as_f64()? as f32,
            arr[2].as_f64()? as f32,
        ])
    }) {
        Some(p) => p,
        None => return,
    };

    let rotation: [f32; 4] = raw.get("rotation").and_then(|v| {
        let arr = v.as_array()?;
        if arr.len() != 4 { return None; }
        Some([
            arr[0].as_f64()? as f32,
            arr[1].as_f64()? as f32,
            arr[2].as_f64()? as f32,
            arr[3].as_f64()? as f32,
        ])
    }).unwrap_or([0.0, 0.0, 0.0, 1.0]);

    let velocity: [f32; 3] = raw.get("velocity").and_then(|v| {
        let arr = v.as_array()?;
        if arr.len() != 3 { return None; }
        Some([
            arr[0].as_f64()? as f32,
            arr[1].as_f64()? as f32,
            arr[2].as_f64()? as f32,
        ])
    }).unwrap_or([0.0, 0.0, 0.0]);

    let timestamp = raw.get("timestamp")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);

    let mut world = state.game_world.write().await;
    let player_id = match world.find_player_entity(my_key) {
        Some(id) => id,
        None => return, // Not in the game world
    };

    // The speed check (ship homes increment 4, move_check.rs): a move faster than anyone can go
    // is answered with a correction to where the relay holds them, never a freeze.
    let (verdict, correction) = world.judge_move(player_id, position, raw);
    if verdict != super::move_check::Verdict::Accept {
        drop(world);
        if let Some(c) = correction {
            // One line per correction sent, with its number, and " sent again" on a resend: the rig
            // counts the new ones against the corrections the game applied (copresence-judge.js
            // `relayCorrections`, the increment 4 review, R7).
            // log-names-person: a correction refuses a move no honest client makes (an abuse signal an operator acts on), and the copresence rigs count each player's by this prefix (scripts/lib/copresence-judge.js relayCorrections).
            tracing::warn!("Game: corrected {}.. (correction {}{}, {}): {}", my_key.get(..16).unwrap_or(my_key), c["seq"], if verdict == super::move_check::Verdict::Resend { " sent again" } else { "" }, c["reason"].as_str().unwrap_or("?"), c["position"]);
            send_game_private(state, my_key, &c).await;
        }
        return;
    }
    world.update_position(player_id, position, rotation);
    // Who sees them now, and who just came into or went out of their view (game_interest.rs).
    let changes = world.rejudge_view(player_id);
    let viewers = world.viewer_keys(player_id);
    let view_msgs = world.view_messages(&changes, None);

    // Quest progress on the explore_ship quest: a first visit to a room of the ship (with its
    // crew member's greeting), or, once every room is visited, stepping onto their own plot
    // ("find your home", increment 3). Some(progress) only when something actually changed.
    let (quest_progress, greeting) = world.quest_step_at(player_id, position);

    // Relay to the players who have them in view, and nobody else (increment 4).
    let mut update = serde_json::json!({
        "type": "game_position_update",
        "player_id": player_id,
        "position": position,
        "rotation": rotation,
        "velocity": velocity,
        "timestamp": timestamp,
    });
    // How they stand (character animation rung 2a, 2026-11-09: crouching, off the ground), clamped
    // by the shared reader and passed on only when it is not plain standing, so a standing player's
    // update is the same bytes as before (humanity_core::stance).
    if let Some(stance) = humanity_core::stance::Posture::from_json(raw.get("stance")).to_json() {
        update["stance"] = stance;
    }
    // Where they look and what they are using (character animation rung 2b, 2026-11-10): the look's
    // pitch (whole degrees, clamped) and the act (an anchor the shipped game knows and a phase 0 to
    // 2), each through its one reader and passed on only when it says something, so an idle
    // player's update is still the same bytes (humanity_core::stance::Doing).
    humanity_core::stance::Doing::from_json(raw, humanity_core::stance::AnchorIds::shipped()).write_json(&mut update);
    // Whoever just came into view is sent whole first, so their game draws them before the move.
    // Both go out before the world is let go (increment 4 review, P4): sent after it, another
    // player's move could take this one out of a viewer's view in between, and this update would
    // then reach them after their `game_out_of_view` and stand a figure there for good.
    super::game_interest::send_each(state, view_msgs);
    super::game_interest::send_to(state, viewers, &update);
    super::shared_build::on_move(state, &mut world, player_id); // building pieces in frames that came into or left their view (increment 5)
    drop(world);

    // If the position update advanced a quest, send a private update to the
    // player and broadcast a public completion event when they finish.
    if let Some(progress) = quest_progress {
        let event_type = if progress.complete {
            "game_quest_completed"
        } else {
            "game_quest_progress"
        };
        let payload = serde_json::json!({
            "type": event_type,
            "player_id": player_id,
            "quest_id": progress.quest_id,
            "step_id": progress.step_id,
            "room_id": progress.room_id,
            "visited_count": progress.visited_count,
            "total": progress.total,
            "complete": progress.complete,
        });
        // Private update to the questing player.
        send_game_private(state, my_key, &payload).await;
        // Public broadcast on completion (so other players can cheer).
        if progress.complete {
            let _ = state.broadcast_tx.send(RelayMessage::System {
                message: format!("__game__:{}", payload),
            });
            // Order matters: apply_quest_reward reads the current_quest
            // (still explore_ship) → fires reward → chain_next_quest swaps
            // it to meet_the_crew → unlock event surfaces the new quest.
            let mut world = state.game_world.write().await;
            let reward = world.apply_quest_reward(player_id);
            let next_quest = world.chain_next_quest(player_id);
            drop(world);
            // Durably persist the player's new progress (xp/reputation bumped,
            // completed_quests appended, current_quest advanced) so it survives
            // a relay restart. Best-effort; never blocks the reward broadcast.
            persist_player_progress(state, my_key, player_id).await;
            if let Some(r) = reward {
                let reward_payload = serde_json::json!({
                    "type": "game_quest_reward",
                    "player_id": player_id,
                    "quest_id": r.quest_id,
                    "xp": r.xp,
                    "reputation": r.reputation,
                    "message": r.message,
                    "xp_total": r.xp_total,
                    "reputation_total": r.reputation_total,
                });
                send_game_private(state, my_key, &reward_payload).await;
            }
            if let Some(q) = next_quest {
                let unlock = serde_json::json!({
                    "type": "game_quest_unlocked",
                    "player_id": player_id,
                    "quest": q,
                });
                send_game_private(state, my_key, &unlock).await;
            }
        }
    }

    // NPC greeting on first entry into a room (v0.169.0). Sent privately
    // so it doesn't spam other players, and only fires the first time the
    // player enters that room (gated by `quest_progress.is_some()` above).
    if let Some((speaker, line)) = greeting {
        let payload = serde_json::json!({
            "type": "game_npc_greeting",
            "player_id": player_id,
            "speaker": speaker,
            "line": line,
        });
        send_game_private(state, my_key, &payload).await;
    }
}

/// Handle a game client disconnecting. Removes their player entity and broadcasts PlayerLeft.
/// A player's socket died. Unless the grace period is disabled, keep their
/// place in the world and let `sweep_link_dead` collect them if they never
/// return.
///
/// The rejoin half of this was already built: `handle_game_join` reuses a live
/// player entity when it finds one (the v0.779 resync path), so a returning
/// player keeps their position and in-progress state with no extra work. The
/// only thing missing was that this function despawned them instantly, so the
/// entity was always gone by the time they got back. Now the entity survives
/// the blip and the existing rejoin does the rest.
pub async fn handle_game_disconnect(
    state: &Arc<RelayState>,
    player_key: &str,
) {
    if !state.reconnect_grace.is_zero() {
        // Only linger someone who is actually IN the world.
        let present = state
            .game_world
            .read()
            .await
            .find_player_entity(player_key)
            .is_some();
        if present {
            state
                .link_dead
                .write()
                .await
                .insert(player_key.to_string(), std::time::Instant::now());
            tracing::info!("Game: a player lost their link; holding their place for {}s", state.reconnect_grace.as_secs());
            return;
        }
    }
    despawn_player_now(state, player_key).await;
}

/// The client stepped out of the shared world on purpose (`game_leave`) and
/// kept its socket. They are taken out of the world AT ONCE: everyone else
/// gets `game_player_left` now, not when the reconnect grace runs out.
///
/// The grace (`reconnect_grace_secs`, 90 s by default) exists for a socket
/// that DROPPED, so a player whose internet blinked comes back to their own
/// figure. Someone who chose to leave is not coming back on that connection,
/// and until 2026-10-02 this went through `handle_game_disconnect`, so their
/// figure stood frozen in everybody's world for the full 90 s after they had
/// gone (the scripted second player, scripts/second-player.js, made it
/// visible). `despawn_player_now` also gives up the game seat, so a later
/// close of this socket does not start a second departure, and it clears any
/// link-dead mark. Real-relay test: features.rs
/// `a_deliberate_leave_despawns_at_once_while_a_dropped_socket_keeps_its_place`.
/// `"give_up_plot": true` gives their plot back first (home_plots.rs, increment 1b).
pub async fn handle_game_leave(state: &Arc<RelayState>, player_key: &str, raw: &serde_json::Value) {
    crate::relay::handlers::home_plots::give_up_plot_if_asked(state, player_key, raw).await;
    despawn_player_now(state, player_key).await;
}

/// Despawn a player and persist their progression. The end of the road for a
/// player who left deliberately, or whose grace period ran out.
pub async fn despawn_player_now(
    state: &Arc<RelayState>,
    player_key: &str,
) {
    state.link_dead.write().await.remove(player_key);
    // Out of the world means no socket holds a game seat for them any more.
    crate::relay::handlers::live_conns::release_game_seat(state, player_key).await;
    let mut world = state.game_world.write().await;
    // Capture the player's progress BEFORE despawning (despawn removes the
    // entity, so we can't read it afterward). Find the entity, snapshot its
    // progression, then despawn.
    let progress = world
        .find_player_entity(player_key)
        .and_then(|id| world.extract_player_progress(id));
    let seen_by = world.find_player_entity(player_key).map(|id| world.viewer_keys(id)).unwrap_or_default();
    if let Some(entity_id) = world.despawn_player(player_key) {
        // To the players who had them in view (increment 4), found before the despawn forgot them,
        // and sent before the world is let go, in order with every other move (review P4).
        super::game_interest::send_to(state, seen_by, &serde_json::json!({ "type": "game_player_left", "player_id": entity_id }));
        drop(world);

        // Durably persist the leaving player's progress so a returning player
        // resumes their quest/XP even if the periodic world snapshot hadn't
        // captured this session yet. Best-effort; failure is logged only.
        if let Some((current_quest, completed, xp, reputation)) = progress {
            if let Err(e) = state.db.save_player_progress(
                player_key,
                current_quest.as_deref(),
                &completed,
                xp,
                reputation,
            ) {
                tracing::warn!("Could not persist a player's progress on disconnect: {e}");
            }
        }

        tracing::info!("Game: a player left (entity {})", entity_id);
    }
}

/// Collect players whose grace period expired without them coming back.
/// Driven from the relay's 20 Hz game tick, so the resolution is one tick and
/// the cost is one read-lock over a map that is empty on a healthy server.
pub async fn sweep_link_dead(state: &Arc<RelayState>) {
    if state.reconnect_grace.is_zero() {
        return;
    }
    let expired: Vec<String> = {
        let map = state.link_dead.read().await;
        if map.is_empty() {
            return; // the overwhelmingly common case: one cheap read, no allocation
        }
        map.iter()
            .filter(|(_, dropped_at)| dropped_at.elapsed() >= state.reconnect_grace)
            .map(|(key, _)| key.clone())
            .collect()
    };
    for key in expired {
        tracing::info!("Game: a player's grace period expired; despawning");
        despawn_player_now(state, &key).await;
    }
}

// ── Perception API rate limiting ──

/// Minimum interval between calls of the SAME action type per public key
/// (200ms = 5 calls/sec). Each action (perceive / interact / query_inventory
/// / query_entity) has its own bucket so a "perceive → interact → perceive"
/// flow isn't blocked by a single shared limit. Bucket key = `pubkey|action`.
const PERCEPTION_MIN_INTERVAL_MS: u64 = 200;

/// Returns true if the caller is allowed to make this action right now,
/// false if they need to wait. On false, we send a Private rate-limit warning.
/// `action` is "perceive" / "interact" / "query_inventory" / "query_entity".
pub(crate) fn check_perception_rate(state: &Arc<RelayState>, my_key: &str, action: &str) -> bool {
    let allowed = perception_rate_allows(state, my_key, action);
    if !allowed {
        let private = RelayMessage::Private {
            to: my_key.to_string(),
            message: format!(
                "__game__:{{\"type\":\"game_error\",\"error\":\"rate_limited\",\"action\":\"{}\",\"message\":\"{} calls are limited to {} per second.\"}}",
                action, action,
                1000 / PERCEPTION_MIN_INTERVAL_MS
            ),
        };
        let _ = state.broadcast_tx.send(private);
    }
    allowed
}

/// `check_perception_rate` without the warning: for a caller that answers a refusal in its own
/// words (a fleet give, whose answer must carry the give's id, handlers/fleet_ledger.rs).
pub(crate) fn perception_rate_allows(state: &Arc<RelayState>, my_key: &str, action: &str) -> bool {
    let now = state.perception_now();
    let bucket = format!("{}|{}", my_key, action);
    let mut map = match state.last_perception_times.lock() {
        Ok(m) => m,
        Err(p) => p.into_inner(),
    };
    let allowed = match map.get(&bucket) {
        Some(last) => now.duration_since(*last).as_millis() as u64 >= PERCEPTION_MIN_INTERVAL_MS,
        None => true,
    };
    if allowed {
        map.insert(bucket, now);
    }
    allowed
}

// ── Perception API handlers ──

/// Handle a perception query. Returns the player's surroundings as structured JSON:
/// current room, nearby entities, environment state, and player stats.
pub async fn handle_game_perceive(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    if !check_perception_rate(state, my_key, "perceive") { return; }
    let radius = raw.get("radius")
        .and_then(|v| v.as_f64())
        .unwrap_or(20.0)
        .min(100.0) as f32;

    let world = state.game_world.read().await;

    let player_id = match world.find_player_entity(my_key) {
        Some(id) => id,
        None => {
            send_game_private(state, my_key, &serde_json::json!({
                "type": "game_error",
                "error": "not_in_game",
                "message": "Send game_join first",
            })).await;
            return;
        }
    };

    let player = &world.entities[&player_id];
    let position = player.position;

    let location = world.room_for_position(position);
    let nearby = world.entities_near(position, radius);

    // Filter out self from nearby list.
    let nearby_filtered: Vec<_> = nearby.into_iter()
        .filter(|e| e.entity_id != player_id)
        .collect();

    let response = serde_json::json!({
        "type": "game_perception",
        "position": position,
        "location": location,
        "nearby_entities": nearby_filtered,
        // The ship and its clock (increment 3: the hardcoded "Earth LEO" orbit described the
        // retired Pioneer and nothing the relay knows).
        "environment": {
            "game_time": world.game_time,
            "time_scale": world.time_scale,
            "ship": world.ship_name,
        },
        "player": {
            "entity_id": player_id,
            "health": player.components.get("health"),
            "stamina": player.components.get("stamina"),
        },
    });

    drop(world);
    send_game_private(state, my_key, &response).await;
}

/// How far away a player may ask for an entity's details (`game_query_entity`), metres: 20, and
/// only on their own storey.
const ENTITY_DETAIL_RANGE_M: f32 = 20.0;

/// Handle an interaction with a game entity. Validates distance (within 5 m and on the player's
/// storey, the shared reach rule) and returns entity component data as the interaction result.
pub async fn handle_game_interact(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    if !check_perception_rate(state, my_key, "interact") { return; }
    let entity_id = match raw.get("entity_id").and_then(|v| v.as_u64()) {
        Some(id) => id,
        None => return,
    };
    let action = raw.get("action")
        .and_then(|v| v.as_str())
        .unwrap_or("inspect")
        .to_string();
    // A meal from the ship's food stores (increment 3, ship_stores.rs): the crew's stock too.
    if action == "take_meal" { return super::ship_stores::handle_take_meal(state, my_key, entity_id).await; }

    let world = state.game_world.read().await;

    let player_id = match world.find_player_entity(my_key) {
        Some(id) => id,
        None => {
            send_game_private(state, my_key, &serde_json::json!({
                "type": "game_error",
                "error": "not_in_game",
                "message": "Send game_join first",
            })).await;
            return;
        }
    };

    let player_pos = world.entities[&player_id].position;

    let target = match world.entities.get(&entity_id) {
        Some(e) => e,
        None => {
            drop(world);
            send_game_private(state, my_key, &serde_json::json!({
                "type": "game_interact_result",
                "entity_id": entity_id,
                "action": action,
                "success": false,
                "error": "entity_not_found",
            })).await;
            return;
        }
    };

    // Within the reach of every interaction (5 m) and on the player's storey: the shared reach
    // rule (crates/humanity-ship/src/moves.rs `in_reach`, ship homes increment 7), so nothing on the floor above
    // or below is in reach through the slab between.
    let (eye, at) = (glam::Vec3::from(player_pos), glam::Vec3::from(target.position));
    if !humanity_ship::moves::in_reach(eye, at, humanity_ship::moves::INTERACT_REACH_M) {
        let dist = eye.distance(at);
        let same_floor = humanity_ship::moves::on_my_storey(eye.y, at.y);
        drop(world);
        send_game_private(state, my_key, &serde_json::json!({
            "type": "game_interact_result",
            "entity_id": entity_id,
            "action": action,
            "success": false,
            "error": "too_far",
            "distance": dist,
            "same_floor": same_floor,
        })).await;
        return;
    }

    let interactable = target.components.get("interactable")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    if !interactable {
        drop(world);
        send_game_private(state, my_key, &serde_json::json!({
            "type": "game_interact_result",
            "entity_id": entity_id,
            "action": action,
            "success": false,
            "error": "not_interactable",
        })).await;
        return;
    }

    // If the entity has a `dialog` array (NPC), pick a random line and
    // include it as `dialog_line` in the response. The action "talk" always
    // gets a line; other actions get one too — keeps the API forgiving for
    // AI agents experimenting with verbs.
    let dialog_line: Option<String> = target.components.get("dialog")
        .and_then(|v| v.as_array())
        .filter(|arr| !arr.is_empty())
        .map(|arr| {
            use rand::RngExt;
            let idx = rand::rng().random_range(0..arr.len());
            arr[idx].as_str().unwrap_or("").to_string()
        })
        .filter(|s| !s.is_empty());

    // Only a crew member speaks (a name AND lines to say): the ship's food stores carry a name
    // for perception but are not someone to meet (the review of increment 3, finding 8).
    let speaker_name: Option<String> = world.crew_name_of(entity_id);

    let mut response = serde_json::json!({
        "type": "game_interact_result",
        "entity_id": entity_id,
        "entity_type": target.entity_type,
        "action": action,
        "success": true,
        "components": super::game_interest::components_seen_by_others(target),
        "position": target.position,
    });
    if let Some(line) = &dialog_line {
        response["dialog_line"] = serde_json::Value::String(line.clone());
    }
    if let Some(name) = &speaker_name {
        response["speaker"] = serde_json::Value::String(name.clone());
    }
    // Who is told of it: the players who have the actor in view, and the actor (increment 4
    // review, P5: it went to every socket, chat-only ones included, and it says where they stand).
    let mut told = world.viewer_keys(player_id);
    told.insert(my_key.to_string());

    drop(world);
    send_game_private(state, my_key, &response).await;

    // The interaction to the humans nearby. If a dialog line was returned, it rides along, so
    // they see "Helm Officer Vex: Course laid in." style chat.
    let mut broadcast = serde_json::json!({
        "type": "game_entity_interacted",
        "entity_id": entity_id,
        "player_key": my_key,
        "action": action,
    });
    if let Some(line) = dialog_line {
        broadcast["dialog_line"] = serde_json::Value::String(line);
    }
    if let Some(ref name) = speaker_name {
        broadcast["speaker"] = serde_json::Value::String(name.clone());
    }
    super::game_interest::send_to(state, told, &broadcast);

    // Quest progress for the meet_the_crew (a crew member) AND survey_storage (a storage
    // entity) flows: game_state.rs record_interaction_quest.
    {
        let mut world = state.game_world.write().await;
        let progress = world.record_interaction_quest(player_id, entity_id);
        // Apply reward + chain ONLY when the action completed the quest.
        let reward_and_next = if progress.as_ref().map_or(false, |p| p.complete) {
            let r = world.apply_quest_reward(player_id);
            let n = world.chain_next_quest(player_id);
            Some((r, n))
        } else {
            None
        };
        drop(world);
        // If this interaction completed a quest, the player's xp/reputation/
        // current_quest just changed — persist it durably so it survives a
        // relay restart. Best-effort; never blocks the broadcasts below.
        if reward_and_next.is_some() {
            persist_player_progress(state, my_key, player_id).await;
        }
        if let Some(progress) = progress {
            let event_type = if progress.complete {
                "game_quest_completed"
            } else {
                "game_quest_progress"
            };
            let payload = serde_json::json!({
                "type": event_type,
                "player_id": player_id,
                "quest_id": progress.quest_id,
                "step_id": progress.step_id,
                "room_id": progress.room_id,
                "visited_count": progress.visited_count,
                "total": progress.total,
                "complete": progress.complete,
            });
            send_game_private(state, my_key, &payload).await;
            if progress.complete {
                let _ = state.broadcast_tx.send(RelayMessage::System {
                    message: format!("__game__:{}", payload),
                });
            }
        }
        if let Some((reward, next)) = reward_and_next {
            if let Some(r) = reward {
                let reward_payload = serde_json::json!({
                    "type": "game_quest_reward",
                    "player_id": player_id,
                    "quest_id": r.quest_id,
                    "xp": r.xp,
                    "reputation": r.reputation,
                    "message": r.message,
                    "xp_total": r.xp_total,
                    "reputation_total": r.reputation_total,
                });
                send_game_private(state, my_key, &reward_payload).await;
            }
            if let Some(q) = next {
                let unlock = serde_json::json!({
                    "type": "game_quest_unlocked",
                    "player_id": player_id,
                    "quest": q,
                });
                send_game_private(state, my_key, &unlock).await;
            }
        }
    }
}

/// Handle an inventory query. Returns the player's inventory component.
pub async fn handle_game_query_inventory(
    state: &Arc<RelayState>,
    my_key: &str,
) {
    if !check_perception_rate(state, my_key, "query_inventory") { return; }
    let world = state.game_world.read().await;

    let player_id = match world.find_player_entity(my_key) {
        Some(id) => id,
        None => {
            send_game_private(state, my_key, &serde_json::json!({
                "type": "game_error",
                "error": "not_in_game",
                "message": "Send game_join first",
            })).await;
            return;
        }
    };

    let player = &world.entities[&player_id];
    let inventory = player.components.get("inventory")
        .cloned()
        .unwrap_or(serde_json::json!([]));

    let response = serde_json::json!({
        "type": "game_inventory",
        "player_id": player_id,
        "inventory": inventory,
    });

    drop(world);
    send_game_private(state, my_key, &response).await;
}

/// Handle an entity detail query. Returns full entity snapshot if within
/// perception range (20m).
pub async fn handle_game_query_entity(
    state: &Arc<RelayState>,
    my_key: &str,
    raw: &serde_json::Value,
) {
    if !check_perception_rate(state, my_key, "query_entity") { return; }
    let entity_id = match raw.get("entity_id").and_then(|v| v.as_u64()) {
        Some(id) => id,
        None => return,
    };

    let world = state.game_world.read().await;

    let player_id = match world.find_player_entity(my_key) {
        Some(id) => id,
        None => {
            send_game_private(state, my_key, &serde_json::json!({
                "type": "game_error",
                "error": "not_in_game",
                "message": "Send game_join first",
            })).await;
            return;
        }
    };

    let player_pos = world.entities[&player_id].position;

    let target = match world.entities.get(&entity_id) {
        Some(e) => e,
        None => {
            drop(world);
            send_game_private(state, my_key, &serde_json::json!({
                "type": "game_entity_detail",
                "entity_id": entity_id,
                "found": false,
            })).await;
            return;
        }
    };

    // Within 20 m and on the player's storey (the shared reach rule, crates/humanity-ship/src/moves.rs
    // `in_reach`, ship homes increment 7): what stands on another floor is out of range.
    let (eye, at) = (glam::Vec3::from(player_pos), glam::Vec3::from(target.position));
    if !humanity_ship::moves::in_reach(eye, at, ENTITY_DETAIL_RANGE_M) {
        drop(world);
        send_game_private(state, my_key, &serde_json::json!({
            "type": "game_entity_detail",
            "entity_id": entity_id,
            "found": false,
            "error": "out_of_range",
        })).await;
        return;
    }

    let response = serde_json::json!({
        "type": "game_entity_detail",
        "entity_id": entity_id,
        "found": true,
        "entity_type": target.entity_type,
        "position": target.position,
        "rotation": target.rotation,
        "distance": eye.distance(at),
        "components": super::game_interest::components_seen_by_others(target),
        "owner": target.owner,
    });

    drop(world);
    send_game_private(state, my_key, &response).await;
}

/// Send a game message privately to one player.
pub(crate) async fn send_game_private(state: &Arc<RelayState>, to_key: &str, msg: &serde_json::Value) {
    let private = RelayMessage::Private {
        to: to_key.to_string(),
        message: format!("__game__:{}", msg),
    };
    let _ = state.broadcast_tx.send(private);
}

/// Persist a player's current progression (quest / completed list / xp /
/// reputation) to durable storage. Call this whenever a player's progress
/// changes meaningfully — i.e. after a quest reward is applied / the quest
/// chain advances, and on disconnect — so it survives a relay restart.
///
/// Reads the player entity under a fresh read lock, so callers should invoke
/// this AFTER dropping any write lock they hold. Best-effort: a DB error is
/// logged, not propagated (a failed progress save must never break gameplay).
async fn persist_player_progress(state: &Arc<RelayState>, player_key: &str, player_id: u64) {
    let extracted = {
        let world = state.game_world.read().await;
        world.extract_player_progress(player_id)
    };
    if let Some((current_quest, completed, xp, reputation)) = extracted {
        if let Err(e) = state.db.save_player_progress(
            player_key,
            current_quest.as_deref(),
            &completed,
            xp,
            reputation,
        ) {
            tracing::warn!("Could not persist a player's progress: {e}");
        }
    }
}

// ── handle_mod_action handler-layer tests (v0.250 — regression guards
//    for the v0.245 ban / v0.246 mute / v0.247 name-only-bypass work).
//    RelayState::new(db) needs only a Storage + no network, so the whole
//    handler is testable; we subscribe to broadcast_tx to capture the
//    Private/System feedback it emits. tokio has rt-multi-thread but not
//    `macros`, so we drive the async fn via a manual Runtime. ──
#[cfg(test)]
#[path = "msg_handlers_mod_action_tests.rs"]
mod mod_action_tests;

#[cfg(test)]
#[path = "msg_handlers_voice_name_tests.rs"]
mod voice_name_tests;

// THE LOOK AT THE RELAY (2026-11-09, character animation's "the look").
#[cfg(test)]
mod look_tests {
    use super::*;
    use crate::relay::handlers::game_state::GameWorld;

    /// A CHANGED LOOK IS CAPPED AND CLEANED AT THE RELAY: the first is accepted, kept on the
    /// player's entity (cleaned by the one reader: an unknown slider dropped, an out-of-range value
    /// clamped) and returned with who sees them; another under ten seconds later is refused (a
    /// modified client cannot flood or flicker); one ten seconds on is accepted again.
    /// Seen red 2026-11-09 with `take_look` not consulting `look_accepted` (the rate ignored): "a
    /// second look 3 s later is refused" failed.
    #[test]
    fn a_changed_look_is_capped_and_cleaned_at_the_relay() {
        let mut world = GameWorld::new();
        let a = world.spawn_player("e11e0100", [53.5, 1.7, 40.5]);
        let b = world.spawn_player("e11e0101", [54.5, 1.7, 40.5]);
        world.rejudge_view(a);
        world.rejudge_view(b);
        let look = |nose: f64| serde_json::json!({ "appearance": { "skin": [0.5, 0.4, 0.3], "hair": [0.1, 0.1, 0.1], "height": 1.0, "body": "female", "detail": { "nose_hump": nose, "../bad": 0.5 } } });
        let (id, wire, viewers) = take_look(&mut world, "e11e0100", &look(4.0), 100.0).expect("the first look is accepted");
        assert_eq!(id, a);
        assert_eq!(wire["detail"], serde_json::json!({ "nose_hump": 1.0 }), "clamped, the unknown slider dropped");
        assert!(viewers.contains("e11e0101"), "the player beside them sees it: {viewers:?}");
        assert_eq!(world.entities[&a].components["appearance"], wire, "kept on the entity for later joiners");
        assert!(take_look(&mut world, "e11e0100", &look(0.2), 103.0).is_none(), "a second look 3 s later is refused");
        assert_eq!(world.entities[&a].components["appearance"]["detail"]["nose_hump"], serde_json::json!(1.0), "the refused look changed nothing");
        let (_, wire, _) = take_look(&mut world, "e11e0100", &look(0.2), 110.5).expect("ten seconds on, accepted");
        assert_eq!(wire["detail"]["nose_hump"], serde_json::json!(0.2));
        assert!(take_look(&mut world, "e11e09ff", &look(0.2), 200.0).is_none(), "nobody in the world: refused");
    }
}

// Sealed-sender DM lifecycle tests (2026-08-23). Same in-module pattern as
// mod_action_tests: RelayState::new(db) needs only a Storage, so the whole
// put → gate → store → deliver → fetch → purge path runs against a real
// database with zero network.
#[cfg(test)]
mod dm_mailbox_tests {
    use super::*;
    use crate::relay::relay::RelayState;

    fn fresh_state() -> Arc<RelayState> {
        let db = Storage::open_temp("dmput");
        Arc::new(RelayState::new(db))
    }

    fn block<F: std::future::Future>(f: F) -> F::Output {
        tokio::runtime::Runtime::new().expect("tokio rt").block_on(f)
    }

    /// A REAL Dilithium identity for cert-based tests (follows removal
    /// 2026-08-24: the DM gate verifies certificates, so test keys must
    /// be actual public keys, not fake strings).
    fn identity(seed_byte: u8) -> (Vec<u8>, String) {
        let seed = vec![seed_byte; 32];
        let dil_seed = humanity_protocol::pq_crypto::derive_dilithium_seed(&seed);
        let hex_pk = hex::encode(
            humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&dil_seed).public_key(),
        );
        (seed, hex_pk)
    }

    /// A verified pair where BOB has issued ALICE a friendship cert
    /// (so alice can DM bob freely). Returns (alice_hex, bob_hex, cert).
    fn friends(st: &Arc<RelayState>) -> (String, String, String) {
        let (_alice_seed, alice_hex) = identity(51);
        let (bob_seed, bob_hex) = identity(52);
        st.db.register_name("Alice", &alice_hex).unwrap();
        st.db.register_name("Bob", &bob_hex).unwrap();
        st.db.set_role(&alice_hex, "verified").unwrap();
        st.db.set_role(&bob_hex, "verified").unwrap();
        let (cert, _) = crate::relay::handlers::friend_passes::test_pass(st, &bob_seed, &bob_hex, &alice_hex);
        (alice_hex, bob_hex, cert)
    }

    /// A syntactically valid v2 envelope (the relay can't check more).
    fn envelope() -> String {
        serde_json::json!({
            "v": 2, "ek_ct_b64": "QUJD", "nonce_b64": "REVG", "ct_b64": "R0hJ"
        })
        .to_string()
    }

    /// The load-bearing property: a stored DM row carries NO sender.
    /// The recipient gets a live DmNew; the database knows only (to, blob).
    #[test]
    fn put_stores_senderless_row_and_delivers_targeted() {
        let st = fresh_state();
        let (alice, bob, cert) = friends(&st);
        let mut rx = st.broadcast_tx.subscribe();
        block(handle_dm_put(&st, &alice, bob.clone(), envelope(), Some(cert), reach::DmAsk::Ordinary, None, None, Default::default()));
        // Delivered live, targeted at Bob's mailbox key only.
        let mut saw_dm_new = false;
        while let Ok(msg) = rx.try_recv() {
            if let RelayMessage::DmNew { target, content, .. } = msg {
                assert_eq!(target.as_deref(), Some(bob.as_str()));
                assert_eq!(content, envelope());
                saw_dm_new = true;
            }
        }
        assert!(saw_dm_new, "recipient must get a live dm_new");
        // Stored, addressed-only, and the row physically has no sender —
        // this is what a subpoena of the mailbox table yields.
        let rows = st.db.mailbox_fetch(&bob, 0, 10).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(!rows[0].content.contains(&alice), "envelope must not leak the sender key");
        assert!(st.db.mailbox_fetch(&alice, 0, 10).unwrap().is_empty());
    }

    /// END TO END WITH ROWS KEPT BY MAILBOX (2026-11-06, BUG-259): two DMs from two senders,
    /// interleaved the way the apps used to send them (Alice's copy to Bob, Alice's own copy,
    /// Carol's copy to Dave, Carol's own copy). Each is delivered live with the number it has in
    /// its own mailbox, each mailbox's fetch hands it back under that number, a device that read
    /// to that number finds nothing new, and each sender's own copy is in their own mailbox for
    /// their other devices (their sent history). The numbers are the mailboxes' own, from the day:
    /// all four are the day's first, so they say nothing about which came first.
    ///
    /// The end-to-end guard for the property seen red at the storage level 2026-11-06
    /// (storage/dms.rs `the_stored_rows_do_not_pair_a_message_with_its_self_copy`, against the
    /// AUTOINCREMENT table).
    #[test]
    fn interleaved_dms_deliver_and_keep_sent_history_with_per_mailbox_numbers() {
        let st = fresh_state();
        let (alice, bob, alice_pass) = friends(&st);
        let (_carol_seed, carol) = identity(53);
        let (dave_seed, dave) = identity(54);
        st.db.register_name("Carol", &carol).unwrap();
        st.db.register_name("Dave", &dave).unwrap();
        st.db.set_role(&carol, "verified").unwrap();
        st.db.set_role(&dave, "verified").unwrap();
        let (carol_pass, _) = crate::relay::handlers::friend_passes::test_pass(&st, &dave_seed, &dave, &carol);
        let mut rx = st.broadcast_tx.subscribe();
        block(handle_dm_put(&st, &alice, bob.clone(), envelope(), Some(alice_pass), reach::DmAsk::Ordinary, None, None, Default::default()));
        block(handle_dm_put(&st, &alice, alice.clone(), envelope(), None, reach::DmAsk::Ordinary, None, None, Default::default()));
        block(handle_dm_put(&st, &carol, dave.clone(), envelope(), Some(carol_pass), reach::DmAsk::Ordinary, None, None, Default::default()));
        block(handle_dm_put(&st, &carol, carol.clone(), envelope(), None, reach::DmAsk::Ordinary, None, None, Default::default()));
        let mut live: Vec<(String, i64)> = Vec::new();
        while let Ok(msg) = rx.try_recv() {
            if let RelayMessage::DmNew { target, id, .. } = msg {
                live.push((target.unwrap_or_default(), id));
            }
        }
        let first_of_day = crate::relay::storage::dms::unix_day_now() << crate::relay::storage::dms::DAY_SHIFT;
        assert_eq!(live.len(), 4, "each copy delivered live: {live:?}");
        for (to, id) in &live {
            assert_eq!(*id, first_of_day, "every number is its mailbox's first of the day ({to})");
            let rows = st.db.mailbox_fetch(to, 0, 10).unwrap();
            assert_eq!(rows.iter().map(|r| r.id).collect::<Vec<_>>(), vec![*id], "its mailbox hands it back under that number");
            assert!(st.db.mailbox_fetch(to, *id, 10).unwrap().is_empty(), "a device that read to it finds nothing new");
        }
        for sender in [&alice, &carol] {
            assert_eq!(st.db.mailbox_fetch(sender, 0, 10).unwrap().len(), 1, "the sender's own copy waits for their other devices");
        }
    }

    /// No plaintext path exists: anything that isn't a v2 envelope is
    /// refused outright (structurally stronger than the old HIGH-1 gate).
    #[test]
    fn put_rejects_non_envelope_content() {
        let st = fresh_state();
        let (alice, bob, cert) = friends(&st);
        let mut rx = st.broadcast_tx.subscribe();
        block(handle_dm_put(&st, &alice, bob.clone(), "hi bob, plaintext".to_string(), Some(cert.clone()), reach::DmAsk::Ordinary, None, None, Default::default()));
        block(handle_dm_put(&st, &alice, bob.clone(), r#"{"v":1,"r":{},"s":{}}"#.to_string(), Some(cert), reach::DmAsk::Ordinary, None, None, Default::default()));
        assert!(st.db.mailbox_fetch(&bob, 0, 10).unwrap().is_empty(), "nothing may be stored");
        let mut refusals = 0;
        while let Ok(msg) = rx.try_recv() {
            if let RelayMessage::Private { message, .. } = msg {
                if message.contains("sealed v2 envelope") {
                    refusals += 1;
                }
            }
        }
        assert_eq!(refusals, 2, "both non-envelope puts must be refused with a reason");
    }

    /// A mute must actually stop DMs. `/mute` writes to the muted_members
    /// TABLE and leaves user_roles alone (v0.246), but this path only ever
    /// compared the legacy role, so from v0.246 until 2026-09-06 a muted
    /// person could still DM the very people mute was meant to protect.
    /// Public chat consulted `is_muted` the whole time, which is why the gap
    /// stayed invisible.
    #[test]
    fn a_muted_sender_cannot_dm() {
        let st = fresh_state();
        st.db.register_name("Loud", "loud_key").unwrap();
        st.db.register_name("Quiet", "quiet_key").unwrap();
        st.db.set_reach_settings("quiet_key", &[("message", "anyone")]).unwrap(); // takes strangers' mail (handlers/reach.rs)
        // Mute the way the mod actions actually do it: table only, no role.
        st.db.mute_user("loud_key", "Loud").unwrap();
        assert_eq!(
            st.db.get_role("loud_key").unwrap_or_default(),
            "",
            "precondition: muting does not set a role, which is what hid this"
        );
        let mut rx = st.broadcast_tx.subscribe();
        block(handle_dm_put(&st, "loud_key", "quiet_key".to_string(), envelope(), None, reach::DmAsk::Ordinary, None, None, Default::default()));
        assert!(
            st.db.mailbox_fetch("quiet_key", 0, 10).unwrap().is_empty(),
            "a muted sender's DM must not land"
        );
        let mut told = false;
        while let Ok(msg) = rx.try_recv() {
            if let RelayMessage::Private { message, .. } = msg {
                if message.contains("muted") {
                    told = true;
                }
            }
        }
        assert!(told, "and they must be told why, not silently dropped");
        // Unmuting restores the ability to write.
        st.db.unmute_user("loud_key").unwrap();
        block(handle_dm_put(&st, "loud_key", "quiet_key".to_string(), envelope(), None, reach::DmAsk::Ordinary, None, None, Default::default()));
        assert_eq!(
            st.db.mailbox_fetch("quiet_key", 0, 10).unwrap().len(),
            1,
            "unmute must restore DMs"
        );
    }

    /// No-gatekeeper default (2026-09-06): a brand-new member with NO role
    /// at all can send a DM. Sending used to require the "verified" or
    /// "donor" role, and both were reachable only through an admin-only
    /// command, so a private message was a permission a human granted. The
    /// knock budget is the abuse ceiling now, not an operator's attention.
    #[test]
    fn plain_member_can_dm_without_admin_verification() {
        let st = fresh_state();
        st.db.register_name("Newcomer", "newcomer_key").unwrap();
        st.db.register_name("Stranger", "stranger_key").unwrap();
        st.db.set_reach_settings("stranger_key", &[("message", "anyone")]).unwrap(); // takes strangers' mail (handlers/reach.rs)
        assert_eq!(
            st.db.get_role("newcomer_key").unwrap_or_default(),
            "",
            "precondition: the newcomer holds no granted role"
        );
        let mut rx = st.broadcast_tx.subscribe();
        block(handle_dm_put(&st, "newcomer_key", "stranger_key".to_string(), envelope(), None, reach::DmAsk::Ordinary, None, None, Default::default()));
        assert_eq!(
            st.db.mailbox_fetch("stranger_key", 0, 10).unwrap().len(),
            1,
            "an unverified newcomer's first DM must land"
        );
        while let Ok(msg) = rx.try_recv() {
            if let RelayMessage::Private { message, .. } = msg {
                assert!(
                    !message.contains("Verify your account"),
                    "no verification wall may be shown: {message}"
                );
            }
        }
        // The ceiling still holds: the knock budget bounds a stranger's reach.
        for _ in 0..(DM_KNOCKS_PER_DAY + 5) {
            block(async {
                st.dm_rate.forget("newcomer_key");
                handle_dm_put(&st, "newcomer_key", "stranger_key".to_string(), envelope(), None, reach::DmAsk::Ordinary, None, None, Default::default()).await;
            });
        }
        assert_eq!(
            st.db.mailbox_fetch("stranger_key", 0, 200).unwrap().len() as u32,
            DM_KNOCKS_PER_DAY,
            "removing the role gate must not remove the abuse ceiling"
        );
    }

    /// Follows-graph removal (2026-08-24): certless mail to a stranger is
    /// a "knock" — allowed (client tags it a request) but capped per
    /// sender per day; the self-copy path stays exempt; a FORGED cert
    /// counts as no cert.
    #[test]
    fn knock_budget_and_forged_cert() {
        let st = fresh_state();
        st.db.register_name("Loner", "loner_key").unwrap();
        st.db.set_role("loner_key", "verified").unwrap();
        st.db.register_name("Stranger", "stranger_key").unwrap();
        st.db.set_reach_settings("stranger_key", &[("message", "anyone")]).unwrap(); // takes strangers' mail (handlers/reach.rs)
        // Self-copy: unlimited, no cert, no knock budget spent.
        block(handle_dm_put(&st, "loner_key", "loner_key".to_string(), envelope(), None, reach::DmAsk::Ordinary, None, None, Default::default()));
        assert_eq!(st.db.mailbox_fetch("loner_key", 0, 10).unwrap().len(), 1);
        // Certless knocks land until the daily budget is spent, then stop.
        // (The DM send limiter, handlers/dm_rate.rs, is reset between sends: it
        // is a separate mechanism with its own coverage; here we isolate
        // the knock budget.)
        for _ in 0..(DM_KNOCKS_PER_DAY + 5) {
            block(async {
                st.dm_rate.forget("loner_key");
                handle_dm_put(&st, "loner_key", "stranger_key".to_string(), envelope(), None, reach::DmAsk::Ordinary, None, None, Default::default()).await;
            });
        }
        let landed = st.db.mailbox_fetch("stranger_key", 0, 200).unwrap().len();
        assert_eq!(landed as u32, DM_KNOCKS_PER_DAY, "knocks cap at the daily budget");
        // A forged cert (garbage signature) is treated as no cert: it
        // spends knock budget instead of granting friend status — and the
        // budget is already spent, so nothing lands.
        block(async {
            st.dm_rate.forget("loner_key");
            handle_dm_put(
                &st,
                "loner_key",
                "stranger_key".to_string(),
                envelope(),
                Some("Zm9yZ2VkLXNpZw==".to_string()),
                reach::DmAsk::Ordinary,
                None,
                None, Default::default(),
            )
            .await;
        });
        assert_eq!(
            st.db.mailbox_fetch("stranger_key", 0, 200).unwrap().len() as u32,
            DM_KNOCKS_PER_DAY,
            "a forged cert must not bypass the knock budget"
        );
        // A VALID cert bypasses the exhausted knock budget entirely.
        let (_stranger_seed, _) = identity(53);
        let (recipient_seed, recipient_hex) = identity(54);
        st.db.register_name("Recipient", &recipient_hex).unwrap();
        let (cert, _) = crate::relay::handlers::friend_passes::test_pass(&st, &recipient_seed, &recipient_hex, "loner_key");
        block(async {
            st.dm_rate.forget("loner_key");
            handle_dm_put(&st, "loner_key", recipient_hex.clone(), envelope(), Some(cert), reach::DmAsk::Ordinary, None, None, Default::default()).await;
        });
        assert_eq!(
            st.db.mailbox_fetch(&recipient_hex, 0, 10).unwrap().len(),
            1,
            "friend mail flows despite the spent knock budget"
        );
    }

    /// Bots (no seal keypair) can't DM at all. An unverified human CAN:
    /// that gate was removed 2026-09-06, see
    /// `plain_member_can_dm_without_admin_verification` above. This test
    /// keeps the bot half honest and pins the boundary between the two.
    #[test]
    fn bot_senders_rejected_but_unverified_humans_are_not() {
        let st = fresh_state();
        st.db.register_name("Newbie", "newbie_key").unwrap();
        st.db.register_name("Target", "target_key").unwrap();
        st.db.set_reach_settings("target_key", &[("message", "anyone")]).unwrap(); // takes strangers' mail (handlers/reach.rs)
        block(handle_dm_put(&st, "bot_helper", "target_key".to_string(), envelope(), None, reach::DmAsk::Ordinary, None, None, Default::default()));
        assert!(
            st.db.mailbox_fetch("target_key", 0, 10).unwrap().is_empty(),
            "a bot has no seal keypair, so it can never deposit a sealed DM"
        );
        block(handle_dm_put(&st, "newbie_key", "target_key".to_string(), envelope(), None, reach::DmAsk::Ordinary, None, None, Default::default()));
        assert_eq!(
            st.db.mailbox_fetch("target_key", 0, 10).unwrap().len(),
            1,
            "an unverified human's knock lands: no admin grants permission to speak"
        );
    }

    /// Fetch pages the caller's own mailbox with a correct done flag, and
    /// purge scrubs exactly the caller's queue.
    #[test]
    fn fetch_pages_and_purge_scrubs_own_mailbox() {
        let st = fresh_state();
        st.db.register_name("Bob", "bob_key").unwrap();
        for i in 0..(DM_FETCH_PAGE + 3) {
            st.db.mailbox_put("bob_key", &format!("env-{i}")).unwrap();
        }
        st.db.mailbox_put("carol_key", "not-bobs").unwrap();
        let mut rx = st.broadcast_tx.subscribe();
        block(handle_dm_fetch(&st, "bob_key", 0, Some("fetch-1".into())));
        let mut first_page = None;
        while let Ok(msg) = rx.try_recv() {
            if let RelayMessage::DmBatch { target, messages, done, fetch_ref, .. } = msg {
                assert_eq!(target.as_deref(), Some("bob_key"));
                // Spec 10o: the page carries the asking device's ref, so only that device counts
                // it as its own (every device of Bob's receives it).
                assert_eq!(fetch_ref.as_deref(), Some("fetch-1"), "the page carries its fetch's ref");
                first_page = Some((messages, done));
            }
        }
        let (messages, done) = first_page.expect("a dm_batch must arrive");
        assert_eq!(messages.len(), DM_FETCH_PAGE);
        assert!(!done, "a full page + remainder means more to fetch");
        // Second page from the last id → the remaining 3, done.
        let after = messages.last().unwrap().id;
        block(handle_dm_fetch(&st, "bob_key", after, Some("not a ref!".into())));
        let mut second = None;
        while let Ok(msg) = rx.try_recv() {
            if let RelayMessage::DmBatch { messages, done, fetch_ref, .. } = msg {
                assert_eq!(fetch_ref, None, "an invalid ref is not echoed");
                second = Some((messages.len(), done));
            }
        }
        assert_eq!(second, Some((3, true)));
        // BUG-465: a page is also bounded by BYTES. Forty envelopes near the size limit are about
        // 5 MB, so the first page must stop under DM_BATCH_BYTES and say more remain, and paging on
        // must hand out every one exactly once. (Before the byte bound, 200 such envelopes made
        // one ~26 MB dm_batch, past the desktop's 16 MiB frame limit, and its fetch failed for ever.)
        let big = "e".repeat(DM_ENVELOPE_MAX - 100);
        for _ in 0..40 {
            st.db.mailbox_put("dana_key", &big).unwrap();
        }
        let mut after = 0;
        let mut seen = 0;
        let mut pages = 0;
        loop {
            block(handle_dm_fetch(&st, "dana_key", after, None));
            let mut page = None;
            while let Ok(msg) = rx.try_recv() {
                if let RelayMessage::DmBatch { messages, done, .. } = msg {
                    page = Some((messages, done));
                }
            }
            let (messages, done) = page.expect("a dm_batch must arrive");
            let bytes: usize = messages.iter().map(|m| m.content.len()).sum();
            assert!(!messages.is_empty(), "every page carries at least one envelope");
            assert!(bytes <= DM_BATCH_BYTES, "a page of {bytes} bytes is past the byte bound");
            seen += messages.len();
            pages += 1;
            after = messages.last().unwrap().id;
            if done {
                break;
            }
            assert!(pages < 40, "paging must end");
        }
        assert_eq!(seen, 40, "every envelope handed out exactly once");
        assert!(pages >= 2, "five megabytes of envelopes cannot fit one page");
        // Serialized: the ref rides as `ref`, and is left out when there is none.
        let page = serde_json::to_value(RelayMessage::DmBatch { target: None, messages: vec![], done: true, today: 0, door_day_mib: 0, door_spent: 0, fetch_ref: Some("f2".into()) }).unwrap();
        assert_eq!(page["ref"], "f2");
        let bare = serde_json::to_value(RelayMessage::DmBatch { target: None, messages: vec![], done: true, today: 0, door_day_mib: 0, door_spent: 0, fetch_ref: None }).unwrap();
        assert!(bare.get("ref").is_none(), "no ref field without a ref: {bare}");
        // And read from a dm_fetch as `ref`, leniently.
        let asked: RelayMessage = serde_json::from_value(serde_json::json!({ "type": "dm_fetch", "after_id": 5, "ref": "f3" })).unwrap();
        assert!(matches!(asked, RelayMessage::DmFetch { after_id: 5, fetch_ref: Some(ref r) } if r == "f3"));
        let odd: RelayMessage = serde_json::from_value(serde_json::json!({ "type": "dm_fetch", "after_id": 5, "ref": 7 })).unwrap();
        assert!(matches!(odd, RelayMessage::DmFetch { fetch_ref: None, .. }), "a ref that is not text is no ref");
        // Purge: Bob's queue only; Carol's mail survives.
        block(handle_dm_purge(&st, "bob_key"));
        assert!(st.db.mailbox_fetch("bob_key", 0, 10).unwrap().is_empty());
        assert_eq!(st.db.mailbox_fetch("carol_key", 0, 10).unwrap().len(), 1);
    }
}

/// Who can reach whom, and what a sender learns by trying (2026-10-09,
/// docs/design/blocking-and-safe-mode.md 3.7.3 and 3.7.5): hidden presence must
/// not leak through a call, a connection offer or a trade request, and a trade
/// request to a non-friend is a knock with a short note.
#[cfg(test)]
#[path = "msg_handlers_reach_tests.rs"]
mod reach_tests;

/// The raw task messages keep their typed twins' role rules (BUG-221, 2026-11-01).
#[cfg(test)]
#[path = "msg_handlers_task_rules_tests.rs"]
mod task_rules_tests;

/// Friendship passes v2 at every contact path, and their withdrawal (2026-10-09,
/// docs/design/blocking-and-safe-mode.md 10b).
#[cfg(test)]
#[path = "msg_handlers_pass_tests.rs"]
mod pass_tests;

/// A settings-sync copy is kept only sealed (BUG-283, 2026-11-07).
#[cfg(test)]
#[path = "msg_handlers_sync_tests.rs"]
mod sync_tests;

/// A notification-switch change touches only the switches it names (2026-10-30).
#[cfg(test)]
#[path = "msg_handlers_notif_prefs_tests.rs"]
mod notif_prefs_tests;

#[cfg(test)]
mod reconnect_grace_tests {
    use super::*;
    use crate::relay::relay::RelayState;
    use std::time::Duration;

    fn test_state(grace: Duration) -> Arc<RelayState> {
        let db = crate::relay::storage::Storage::open_temp("grace");
        let mut state = RelayState::new(db);
        state.reconnect_grace = grace;
        Arc::new(state)
    }

    /// The whole point. Before this change `handle_game_disconnect` despawned
    /// on the spot, so this assertion is exactly what used to fail: a player
    /// who blinked out lost their entity, their position, and their place.
    #[tokio::test]
    async fn a_dropped_player_keeps_their_place_during_the_grace() {
        let state = test_state(Duration::from_secs(90));
        let key = "player_grace_1";
        state.game_world.write().await.spawn_player(key, [3.0, 1.0, 4.0]);

        handle_game_disconnect(&state, key).await;

        assert!(
            state.game_world.read().await.find_player_entity(key).is_some(),
            "a dropped player must stay in the world for the grace period"
        );
        assert!(
            state.link_dead.read().await.contains_key(key),
            "and must be tracked as link-dead so the sweep can collect them"
        );
    }

    /// Coming back inside the window returns the SAME entity, which is what
    /// preserves position and in-progress state. The rejoin path in
    /// handle_game_join keys off exactly this.
    #[tokio::test]
    async fn reconnecting_in_time_gets_the_same_entity_back() {
        let state = test_state(Duration::from_secs(90));
        let key = "player_grace_2";
        let original = state.game_world.write().await.spawn_player(key, [7.0, 1.0, 9.0]);

        handle_game_disconnect(&state, key).await;
        sweep_link_dead(&state).await; // a tick fires; 90s has NOT elapsed

        let found = state.game_world.read().await.find_player_entity(key);
        assert_eq!(
            found,
            Some(original),
            "a sweep inside the grace period must not collect anyone"
        );
    }

    /// The other half: the grace is a reprieve, not an amnesty. Someone who
    /// never comes back is despawned, or the world would fill with ghosts.
    #[tokio::test]
    async fn an_expired_grace_despawns_the_player() {
        let state = test_state(Duration::from_millis(30));
        let key = "player_grace_3";
        state.game_world.write().await.spawn_player(key, [1.0, 1.0, 2.0]);

        handle_game_disconnect(&state, key).await;
        assert!(
            state.game_world.read().await.find_player_entity(key).is_some(),
            "still held immediately after the drop"
        );

        tokio::time::sleep(Duration::from_millis(60)).await;
        sweep_link_dead(&state).await;

        assert!(
            state.game_world.read().await.find_player_entity(key).is_none(),
            "an expired grace must despawn the player"
        );
        assert!(
            state.link_dead.read().await.is_empty(),
            "and must not leak the link-dead entry"
        );
    }

    /// Grace 0 is the documented escape hatch back to the old behaviour, so it
    /// must actually behave the old way rather than lingering forever.
    #[tokio::test]
    async fn zero_grace_drops_immediately() {
        let state = test_state(Duration::ZERO);
        let key = "player_grace_4";
        state.game_world.write().await.spawn_player(key, [0.0, 1.0, 0.0]);

        handle_game_disconnect(&state, key).await;

        assert!(
            state.game_world.read().await.find_player_entity(key).is_none(),
            "reconnect_grace_secs = 0 must despawn on the spot"
        );
    }
}
