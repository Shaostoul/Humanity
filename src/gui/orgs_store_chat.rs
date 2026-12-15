//! Child of gui/orgs_store.rs (#[path]): each organisation's chat as this device keeps it
//! (organisations rung 3g, 2026-12-14, docs/design/organisations.md section 8c.2;
//! `humanity_protocol::org_chat`).
//!
//! ONE RECORD PER LINE. `<stem>.<24 hex of BLAKE3("org chat\n" + org id)>.say` beside the main file,
//! each record sealed on its own and appended as `[4-byte big-endian length][sealed bytes]`, as a
//! part's objects are: a kept line `{"org", "from", "got", "line"}` (`org_chat::Kept`), or a read
//! mark `{"org", "seen"}` (when I last read the conversation, Unix ms; the last one stands). Written
//! with the store's batch, nothing ever rewritten; a torn tail is cut off at the next open; a file
//! whose records are not all this organisation's is set aside, never written over.
//!
//! UNREAD. A line from someone else that this device got after the last read mark is unread; the
//! count is kept as lines come and reset when the conversation is read, so the Groups row's dot
//! costs nothing a frame.

use std::path::PathBuf;

use humanity_core::sealed_file;
use humanity_protocol::org::OrgState;
use humanity_protocol::org_chat::{self, Chat, Kept, Line};

use super::{records, OrgStore};

/// One organisation's chat on this device.
#[derive(Debug, Clone, Default)]
pub struct ChatBook {
    pub chat: Chat,
    /// When I last read the conversation (Unix ms; 0: never).
    pub seen: u64,
    /// Lines from others got after `seen`.
    unread: usize,
    /// Records not yet on disk, in order (written with the store's batch).
    /// reuse: writes still owed, not a kept result.
    owed: Vec<String>,
}

/// One record of a chat file.
enum Record {
    Line(Kept),
    Seen(u64),
}

/// A chat record's text read: its organisation and what it holds.
fn read_record(text: &str) -> Option<(String, Record)> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    if let Some(seen) = v.get("seen") {
        return Some((v["org"].as_str()?.to_string(), Record::Seen(seen.as_u64()?)));
    }
    let (org, kept) = Kept::from_json(&v)?;
    Some((org, Record::Line(kept)))
}

impl OrgStore {
    /// Where organisation `org_id`'s chat is kept, so the file's name says nothing of it.
    fn chat_path(&self, org_id: &str) -> Option<PathBuf> {
        let path = self.path.as_ref()?;
        let stem = path.file_stem()?.to_string_lossy().into_owned();
        let tag = blake3::hash(format!("org chat\n{org_id}").as_bytes());
        Some(path.with_file_name(format!("{stem}.{}.say", humanity_core::text::prefix(&tag.to_hex(), 24))))
    }

    /// Open every chat file beside the main file (at load).
    pub(super) fn load_chats(&mut self) {
        for file in self.files_ending(".say") {
            let raw = std::fs::read(&file).unwrap_or_default();
            let (recs, good) = records(&self.key, &raw, read_record);
            let id = recs.first().map(|(id, _)| id.clone());
            let Some(id) = id.filter(|id| self.chat_path(id).as_ref() == Some(&file) && recs.iter().all(|(r, _)| r == id)) else {
                self.problem = Some(sealed_file::set_aside(&file, "orgs"));
                continue;
            };
            if good < raw.len() {
                log::warn!("[orgs] the last {} bytes of an organisation's chat did not open (a write cut short); kept the {} records before them", raw.len() - good, recs.len());
                if let Ok(f) = std::fs::OpenOptions::new().write(true).open(&file) {
                    let _ = f.set_len(good as u64);
                }
            }
            let mut book = ChatBook::default();
            let mut lines = Vec::new();
            for (_, rec) in recs {
                match rec {
                    Record::Seen(at) => book.seen = book.seen.max(at),
                    Record::Line(k) => lines.push(k),
                }
            }
            for k in lines {
                book.chat.keep(k);
            }
            book.unread = book.chat.lines().iter().filter(|k| k.got > book.seen && k.from != self.me_did).count();
            self.chats.insert(id, book);
        }
    }

    /// Say whose store this is (`did:hum:...`): my own lines are never unread.
    pub fn set_me(&mut self, did: &str) {
        self.me_did = did.to_string();
        for book in self.chats.values_mut() {
            book.unread = book.chat.lines().iter().filter(|k| k.got > book.seen && k.from != did).count();
        }
    }

    /// Organisation `org_id`'s chat, if any line is kept.
    pub fn chat(&self, org_id: &str) -> Option<&ChatBook> {
        self.chats.get(org_id)
    }

    /// Bumped whenever a chat changes.
    pub fn chat_version(&self) -> u64 {
        self.chat_version
    }

    /// How many lines of `org_id`'s chat are unread.
    pub fn unread(&self, org_id: &str) -> usize {
        self.chats.get(org_id).map_or(0, |b| b.unread)
    }

    /// Take the `lines` a note from `from` carried into `org_id`'s chat by the chat's rule
    /// (`org_chat::take`: from my own key `me` or a current member of `st` only, each kept once by
    /// sender and id), written with the batch. The lines newly kept.
    pub fn take_lines(&mut self, org_id: &str, st: Option<&OrgState>, me: &[u8], from: &[u8], lines: &[Line], got: u64) -> Vec<Kept> {
        let me_did = self.me_did.clone();
        let book = self.chats.entry(org_id.to_string()).or_default();
        let new = org_chat::take(&mut book.chat, st, me, from, lines, got);
        for k in &new {
            book.owed.push(k.to_json(org_id).to_string());
            book.unread += usize::from(k.got > book.seen && k.from != me_did);
        }
        if new.is_empty() {
            if book.chat.is_empty() {
                self.chats.remove(org_id);
            }
        } else {
            self.chat_version += 1;
            self.dirty_chats.insert(org_id.to_string());
            self.touched();
        }
        new
    }

    /// The conversation was read at `now`: nothing is unread. Written only when something was.
    pub fn mark_seen(&mut self, org_id: &str, now: u64) {
        let Some(book) = self.chats.get_mut(org_id) else { return };
        if book.unread == 0 {
            return;
        }
        book.unread = 0;
        book.seen = book.seen.max(now);
        book.owed.push(serde_json::json!({ "org": org_id, "seen": book.seen }).to_string());
        self.chat_version += 1;
        self.dirty_chats.insert(org_id.to_string());
        self.touched();
    }

    /// Forget `org_id`'s chat on this device (with the organisation): its file is deleted at once.
    pub(super) fn forget_chat(&mut self, org_id: &str) {
        self.dirty_chats.remove(org_id);
        if self.chats.remove(org_id).is_some() {
            self.chat_version += 1;
        }
        if let Some(file) = self.chat_path(org_id) {
            let _ = std::fs::remove_file(file);
        }
    }

    /// Append each chat's owed records to its file (the store's batch, `OrgStore::flush`). A store
    /// kept in memory only drops them.
    pub(super) fn flush_chats(&mut self) {
        for id in std::mem::take(&mut self.dirty_chats) {
            let owed = self.chats.get_mut(&id).map(|b| std::mem::take(&mut b.owed)).unwrap_or_default();
            let Some(file) = self.chat_path(&id).filter(|_| !owed.is_empty()) else { continue };
            let sealed: Option<Vec<Vec<u8>>> = owed.iter().map(|r| sealed_file::seal(&self.key, r.as_bytes())).collect();
            let mut bytes = Vec::new();
            for rec in sealed.unwrap_or_default() {
                bytes.extend_from_slice(&(rec.len() as u32).to_be_bytes());
                bytes.extend_from_slice(&rec);
            }
            if bytes.is_empty() || !self.append(&file, &bytes) {
                // Tried again with the next batch.
                if let Some(b) = self.chats.get_mut(&id) {
                    let later = std::mem::replace(&mut b.owed, owed);
                    b.owed.extend(later);
                }
                self.dirty_chats.insert(id);
            }
        }
    }

    /// A store kept in memory only: the chats' owed records are dropped (nothing to write them to).
    pub(super) fn drop_owed_chats(&mut self) {
        for id in std::mem::take(&mut self.dirty_chats) {
            if let Some(b) = self.chats.get_mut(&id) {
                b.owed.clear();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_protocol::org::{build_entry, build_founding, fold, role_book_from_json, Act, Directory, Founding, MEMBER};
    use humanity_protocol::pq_crypto::DilithiumKeypair;

    /// An organisation of `owner` with `member` in it: its id and fold.
    fn two_of_us(owner: &DilithiumKeypair, member: &DilithiumKeypair) -> (String, OrgState) {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/orgs/roles.json");
        let roles = role_book_from_json(&std::fs::read_to_string(path).unwrap()).unwrap().roles;
        let t0 = 1_800_000_000_000;
        let f = build_founding(owner, &Founding { name: "Cart crew".into(), about: String::new(), directory: Directory::Members, roles }, t0).unwrap();
        let org = f.object_id().unwrap().to_hex();
        let mut objs = vec![f];
        let heads = fold(&org, &objs, t0).unwrap().heads;
        let inv = build_entry(owner, &org, &Act::Invite { who: member.public_key(), role: MEMBER.into(), until: t0 + 86_400_000 }, &heads, t0 + 1000).unwrap();
        let inv_id = inv.object_id().unwrap().to_hex();
        objs.push(inv);
        let heads = fold(&org, &objs, t0 + 1000).unwrap().heads;
        objs.push(build_entry(member, &org, &Act::Accept { invite: inv_id }, &heads, t0 + 2000).unwrap());
        let st = fold(&org, &objs, t0 + 2000).unwrap();
        (org, st)
    }

    fn line(id: u8, ts: u64, text: &str) -> Line {
        Line { id: hex::encode([id; 16]), ts, text: text.into(), re: None }
    }

    /// A CHAT SAVED IS A CHAT REOPENED, ONE RECORD PER LINE (rung 3g, section 8c.2): lines from me and
    /// from a member are written with the batch, each its own record appended (the file grows by one
    /// record a line and is never rewritten), encrypted, its name saying nothing of the organisation;
    /// the store reopens to the same lines in the same order with the same unread count, and reading
    /// the conversation is kept too. A stranger's line is never kept. Forgetting the organisation
    /// deletes the file.
    ///
    /// Red first, 2026-12-14: with `load_chats` keeping none of the records it read, "the reopened
    /// store holds every line" failed (left 0, right 3).
    #[test]
    fn a_chat_is_kept_one_record_per_line_and_reopens_with_its_unread() {
        let (owner, member, stranger) = (DilithiumKeypair::from_seed(&[61; 32]), DilithiumKeypair::from_seed(&[62; 32]), DilithiumKeypair::from_seed(&[63; 32]));
        let (org, st) = two_of_us(&owner, &member);
        let me_did = humanity_protocol::did::did_for_pubkey(&owner.public_key());
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let path = std::env::temp_dir().join(format!("hum-orgs-chat-test-{nanos}.orgs"));
        let seed = [7u8; 32];
        let mut s = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), Some(path.clone()));
        s.set_me(&me_did);
        let me = owner.public_key();
        assert_eq!(s.take_lines(&org, Some(&st), &me, &me, &[line(1, 10, "Cans at nine")], 100).len(), 1);
        assert_eq!(s.take_lines(&org, Some(&st), &me, &member.public_key(), &[line(2, 20, "On my way")], 200).len(), 1);
        assert!(s.take_lines(&org, Some(&st), &me, &stranger.public_key(), &[line(3, 30, "Hello")], 300).is_empty(), "a stranger's line is never kept");
        assert_eq!(s.unread(&org), 1, "the member's line is unread; my own never is");
        s.flush();
        let file = s.chat_path(&org).unwrap();
        let one = std::fs::read(&file).unwrap();
        assert!(!String::from_utf8_lossy(&one).contains("Cans"), "the file is encrypted");
        assert!(!file.file_name().unwrap().to_string_lossy().contains(humanity_core::text::prefix(&org, 12)), "its name says nothing of the organisation");
        s.take_lines(&org, Some(&st), &me, &member.public_key(), &[line(4, 40, "Here")], 400);
        s.flush();
        let two = std::fs::read(&file).unwrap();
        assert_eq!(&two[..one.len()], &one[..], "a new line is appended; nothing before it is rewritten");
        drop(s);

        let mut back = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), Some(path.clone()));
        back.set_me(&me_did);
        let texts: Vec<String> = back.chat(&org).map(|b| b.chat.lines().iter().map(|k| k.line.text.clone()).collect()).unwrap_or_default();
        assert_eq!(texts.len(), 3, "the reopened store holds every line");
        assert_eq!(texts, vec!["Cans at nine".to_string(), "On my way".into(), "Here".into()], "in the writers' order");
        assert_eq!(back.unread(&org), 2, "the unread count survives");
        back.mark_seen(&org, 500);
        back.flush();
        drop(back);
        let mut again = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), Some(path.clone()));
        again.set_me(&me_did);
        assert_eq!(again.unread(&org), 0, "reading the conversation is kept");
        again.forget(&org);
        assert!(!file.exists(), "forgetting the organisation deletes its chat");
        drop(again);
        for e in std::fs::read_dir(path.parent().unwrap()).unwrap().flatten() {
            if e.file_name().to_string_lossy().starts_with(&path.file_stem().unwrap().to_string_lossy().into_owned()) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
}
