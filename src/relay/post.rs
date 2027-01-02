//! The post: what the relay says, put where whoever it is for finds it (2026-12-26, docs/design/flood-defense.md section 20).
//!
//! Every connection has a mailbox of its own. A chat line for everybody goes into all of them, a private answer or somebody's
//! welcome into the one or two of the person it is for ([`whom`]), each in the order it was said.
//!
//! WHY NOT ONE QUEUE FOR ALL, as it was: every connection read, copied and looked through everything that was said to anybody.
//! With 1,600 people coming, 20 a second, that was some 300 messages a second, each of them 1,600 times; whoever fell 256
//! behind missed the lot, their own welcome with it, and stood before a world that never opened.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

use tokio::sync::Notify;

use crate::relay::flood::{key_id, KeyId};
use crate::relay::handlers::game_interest::Each;
use crate::relay::relay::RelayMessage;

/// Whom a message is for.
#[derive(Debug)]
pub enum For<'a> {
    Everybody,
    /// Nobody at all: an answer that names no one is never told to all.
    Nobody,
    /// The person with this key, on every connection of theirs.
    One(&'a str),
    These(&'a HashSet<String>),
    /// Each their own part.
    Parts(&'a Each),
}

/// Whom `msg` is for: the one place that says so. A kind of message that names somebody stands here, or it goes to everybody
/// (post_tests.rs looks for one that was forgotten).
pub fn whom(msg: &RelayMessage) -> For<'_> {
    use RelayMessage as M;
    match msg {
        M::Private { to, .. }
        | M::ChatRefused { to, .. }
        | M::MyLimits { to, .. }
        | M::MyName { to, .. }
        | M::VoiceCall { to, .. }
        | M::WebrtcSignal { to, .. }
        | M::VoiceRoomSignal { to, .. }
        | M::CertRevoked { to, .. }
        | M::CertRows { to, .. }
        | M::CertRestored { to, .. }
        | M::CertRefused { to, .. }
        | M::KeyCards { to, .. }
        | M::BlockList { to, .. }
        | M::ReachSettings { to, .. }
        | M::ReachRefused { sender: to, .. }
        | M::DmPutOk { sender: to, .. }
        | M::DmPutRefused { sender: to, .. }
        | M::ReportReceived { to, .. }
        | M::Reports { to, .. }
        | M::HeldItems { to, .. }
        | M::OwnerReply { to, .. }
        | M::OwnerChangeReady { to, .. }
        | M::OwnerChangeCheck { to, .. }
        | M::CallCredentials { to, .. }
        | M::AccountErased { to, .. }
        | M::AdminEraseDone { to, .. } => For::One(to),
        // An answer to whoever asked; with nobody named it is told to nobody (a ban list, a mailbox).
        M::DmNew { target, .. }
        | M::DmBatch { target, .. }
        | M::DmPurged { target, .. }
        | M::SearchResults { target, .. }
        | M::TaskListResponse { target, .. }
        | M::TaskCommentsResponse { target, .. }
        | M::TaskNotice { target, .. }
        | M::ProjectListResponse { target, .. }
        | M::BannedList { target, .. }
        | M::BackupList { target, .. }
        | M::MutedList { target, .. }
        | M::ServiceState { target, .. }
        | M::FriendCodeResponse { target, .. }
        | M::FriendCodeResult { target, .. }
        | M::MemberListResponse { target, .. }
        | M::ListingList { target, .. }
        | M::NotificationPrefsData { target, .. }
        | M::ThreadResponse { target, .. }
        | M::DeviceList { target, .. } => target.as_deref().map_or(For::Nobody, For::One),
        // An answer to whoever asked, or, when it changed, for everybody.
        M::ProfileData { target, .. } | M::ServerSettingsState { target, .. } | M::RoleList { target, .. } => target.as_deref().map_or(For::Everybody, For::One),
        M::GameTo { to, .. } | M::LineFor { to, .. } => For::These(to),
        M::GameEach(each) => For::Parts(each),
        _ => For::Everybody,
    }
}

/// The most that waits for one connection (data/server-config.json `waiting_messages`, `waiting_mb`). The oldest goes first, and
/// its app is then told that it missed something (`resync`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Most {
    pub messages: usize,
    /// Of what is for this person alone. What is for everybody is held once, whoever still has to read it.
    pub bytes: usize,
}

#[derive(Default)]
struct Waits {
    list: VecDeque<(Arc<RelayMessage>, usize)>,
    bytes: usize,
    missed: bool,
}

#[derive(Default)]
struct Mailbox {
    waits: Mutex<Waits>,
    news: Notify,
}

impl Mailbox {
    fn put(&self, msg: Arc<RelayMessage>, bytes: usize, most: Most) {
        let mut waits = self.waits.lock().unwrap_or_else(PoisonError::into_inner);
        waits.list.push_back((msg, bytes));
        waits.bytes += bytes;
        // The newest always stays, however long it is.
        while waits.list.len() > 1 && (waits.list.len() > most.messages || waits.bytes > most.bytes) {
            let gone = waits.list.pop_front().map_or(0, |(_, bytes)| bytes);
            waits.bytes -= gone;
            waits.missed = true;
        }
        drop(waits);
        self.news.notify_one();
    }

    fn take(&self) -> Option<RelayMessage> {
        let mut waits = self.waits.lock().unwrap_or_else(PoisonError::into_inner);
        if std::mem::take(&mut waits.missed) {
            return Some(RelayMessage::Resync);
        }
        let (msg, bytes) = waits.list.pop_front()?;
        waits.bytes -= bytes;
        drop(waits);
        Some(Arc::unwrap_or_clone(msg))
    }

    fn len(&self) -> usize {
        self.waits.lock().unwrap_or_else(PoisonError::into_inner).list.len()
    }
}

type Boxes = RwLock<HashMap<KeyId, Vec<Arc<Mailbox>>>>;

pub struct Post {
    boxes: Arc<Boxes>,
    most: Most,
    /// What may wait for one connection now, never more than `most.bytes`: less when many are here and memory is short.
    bytes_now: AtomicUsize,
    /// A test hears everything that is said, to whomever.
    #[cfg(test)]
    everything: tokio::sync::broadcast::Sender<RelayMessage>,
}

impl Post {
    pub fn new(most: Most) -> Self {
        Post {
            boxes: Arc::default(),
            most: Most { messages: most.messages.max(1), ..most },
            bytes_now: AtomicUsize::new(most.bytes),
            #[cfg(test)]
            everything: tokio::sync::broadcast::channel(most.messages.max(1)).0,
        }
    }

    /// So many bytes may wait for one connection from here on (connections.rs, every second). Whoever has more waiting loses
    /// the oldest of it with the next message, and is told, as always.
    pub fn may_wait(&self, bytes: usize) {
        self.bytes_now.store(bytes.min(self.most.bytes), Relaxed);
    }

    fn most(&self) -> Most {
        Most { bytes: self.bytes_now.load(Relaxed), ..self.most }
    }

    /// A mailbox for a connection of the person `id`: from here on it is told all that is for them, until this is dropped.
    pub fn open(&self, id: KeyId) -> Mail {
        let mine: Arc<Mailbox> = Arc::default();
        self.boxes.write().unwrap_or_else(PoisonError::into_inner).entry(id).or_default().push(mine.clone());
        Mail { id, mine, boxes: self.boxes.clone() }
    }

    /// Say it to whoever it is for.
    pub fn send(&self, msg: RelayMessage) {
        #[cfg(test)]
        let _ = self.everything.send(msg.clone());
        let (msg, most) = (Arc::new(msg), self.most());
        let boxes = self.boxes.read().unwrap_or_else(PoisonError::into_inner);
        let put = |id: &KeyId, bytes: &dyn Fn() -> usize| {
            if let Some(theirs) = boxes.get(id) {
                let bytes = bytes();
                theirs.iter().for_each(|b| b.put(msg.clone(), bytes, most));
            }
        };
        match whom(&msg) {
            For::Everybody => boxes.values().flatten().for_each(|b| b.put(msg.clone(), 0, most)),
            For::Nobody => {}
            For::One(key) => put(&key_id(key), &|| weight(&msg)),
            For::These(keys) => keys.iter().for_each(|key| put(&key_id(key), &|| weight(&msg))),
            For::Parts(each) => each.people().for_each(|id| put(id, &|| each.for_key(id).iter().map(crate::relay::relay::frame_len).sum())),
        }
    }

    /// Every connection of `key` goes through its loop once: one that finds itself in `kicked_keys` closes.
    pub fn wake(&self, key: &str) {
        let boxes = self.boxes.read().unwrap_or_else(PoisonError::into_inner);
        boxes.get(&key_id(key)).into_iter().flatten().for_each(|b| b.put(Arc::new(RelayMessage::Resync), 0, self.most()));
    }

    /// How many messages wait for the connection that is furthest behind.
    pub fn furthest_behind(&self) -> usize {
        self.boxes.read().unwrap_or_else(PoisonError::into_inner).values().flatten().map(|b| b.len()).max().unwrap_or(0)
    }

    #[cfg(test)]
    pub fn subscribe(&self) -> tokio::sync::broadcast::Receiver<RelayMessage> {
        self.everything.subscribe()
    }
}

/// How long it is on the line, near enough to hold a mailbox to its size.
fn weight(msg: &RelayMessage) -> usize {
    struct Count(usize);
    impl std::io::Write for Count {
        fn write(&mut self, part: &[u8]) -> std::io::Result<usize> {
            self.0 += part.len();
            Ok(part.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let words = match msg {
        RelayMessage::Private { message, .. } | RelayMessage::GameTo { message, .. } => return message.len(),
        RelayMessage::LineFor { line, .. } => return weight(line),
        other => other,
    };
    let mut count = Count(0);
    let _ = serde_json::to_writer(&mut count, words);
    count.0
}

/// One connection's mailbox, closed when this is dropped.
pub struct Mail {
    id: KeyId,
    mine: Arc<Mailbox>,
    boxes: Arc<Boxes>,
}

impl Mail {
    /// The next message for this connection; `Resync` where it was so far behind that some are gone. Can be given up while it
    /// waits (`select!`): nothing is lost.
    ///
    /// Too far behind is never a reason to close: whoever stalls for a moment (a laptop's lid, a train in a tunnel) misses some
    /// words and is told so (BUG-466), and their app asks for its mailbox and who is around again.
    pub async fn next(&self) -> RelayMessage {
        loop {
            if let Some(msg) = self.mine.take() {
                return msg;
            }
            self.mine.news.notified().await;
        }
    }
}

impl Drop for Mail {
    fn drop(&mut self) {
        let mut boxes = self.boxes.write().unwrap_or_else(PoisonError::into_inner);
        if let Some(theirs) = boxes.get_mut(&self.id) {
            theirs.retain(|b| !Arc::ptr_eq(b, &self.mine));
            if theirs.is_empty() {
                boxes.remove(&self.id);
            }
        }
    }
}

#[cfg(test)]
#[path = "post_tests.rs"]
mod tests;
