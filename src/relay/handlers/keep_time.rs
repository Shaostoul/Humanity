//! Rooms cleaned by the time each one keeps its messages (docs/design/chat-channels.md section 9),
//! and the apps told what went, so a line leaves the screen as it leaves the server. The clean-up
//! itself is storage/keep_time.rs; its callers are here:
//!   - [`watch`]: about once a minute, the rooms that keep their messages a day or less;
//!   - [`sweep_all`]: everything this server keeps for a set time (storage/expiry.rs), every six hours
//!     before the backup (relay/mod.rs), and when an admin saves the server's settings;
//!   - [`sweep_rooms`]: every room, when an admin changes one room's time.
//! Each runs on a blocking thread: a clean-up deletes files, and the whole list's held-copy sweep
//! takes the held folder's lock, which a hide holds across its whole seal (the owner branch's seventh
//! review, L1).

use std::sync::Arc;

use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::files::Folders;
use crate::relay::storage::{Expired, Storage};

/// How often [`watch`] looks.
const EVERY: std::time::Duration = std::time::Duration::from_secs(60);

/// Clean the rooms that keep their messages a day or less, about once a minute, for as long as the
/// server runs.
pub async fn watch(state: Arc<RelayState>) {
    loop {
        tokio::time::sleep(EVERY).await;
        run(&state, |db| db.expire_short_rooms_in(Folders::live())).await;
    }
}

/// Everything kept only for a set time.
pub async fn sweep_all(state: &Arc<RelayState>) {
    run(state, |db| Ok(db.run_expiry_sweeps())).await;
}

/// Every room, by its time as it is now.
pub async fn sweep_rooms(state: &Arc<RelayState>) {
    run(state, |db| db.expire_rooms_in(db.get_server_settings()?.message_keep_minutes, Folders::live())).await;
}

async fn run(state: &Arc<RelayState>, clean: impl FnOnce(&Storage) -> Result<Vec<Expired>, rusqlite::Error> + Send + 'static) {
    let sweeper = state.clone();
    match tokio::task::spawn_blocking(move || clean(&sweeper.db)).await {
        Ok(Ok(taken)) => tell(state, &taken),
        Ok(Err(e)) => tracing::error!("Rooms' keep times: the clean-up failed: {e}"),
        Err(e) => tracing::error!("Rooms' keep times: the clean-up stopped ({e})"),
    }
}

/// Tell the apps which lines are gone. A room's own goes only to those who may read it
/// (chat_access.rs `line_channel`).
fn tell(state: &RelayState, taken: &[Expired]) {
    for t in taken {
        let _ = state.broadcast_tx.send(RelayMessage::MessagesExpired { channel: t.room.clone(), before: t.before });
    }
}
