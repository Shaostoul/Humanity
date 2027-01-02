//! Organisations page (rung 1, 2026-11-14, docs/design/organisations.md): your organisations, start
//! one, open an invitation, acceptance or update someone sent you, and for each organisation its
//! members (the directory with privacy levels), invitations, roles, the record of changes (the
//! audit log), its settings and how you are listed. Every change is an `org_entry_v1` signed with
//! your key (`humanity_protocol::org`); the logs are kept by `crate::gui::orgs_store`. Every action
//! is listed in the admin action registry as `orgs.*` (`data/admin/actions.json`, run "device").
//! The website's mirror is web/pages/orgs-app.js.
//!
//! Rung 1 carries changes as text the person copies (an invitation, an acceptance, "the latest");
//! rung 2 sends them as sealed messages to each member.

use std::collections::{BTreeMap, BTreeSet};

use egui::{Frame, RichText};
use humanity_core::i18n::{t, t_dyn, tf, tn};
use humanity_core::sealed_file::Problem;
use humanity_protocol::object::Object;
use humanity_protocol::org::{self, Act, Directory, Listing, OrgState, ReadRefusal, Role, Shown};

use crate::gui::org_mail::{self, MailState, OutItem};
use crate::gui::orgs_store::OrgStore;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, lively, picture_cards::{self, Card}, Hint};
use crate::gui::GuiState;

/// Which part of the page shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    #[default]
    List,
    Found,
    Open,
    Org,
}

/// The tabs of one organisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Members,
    Invite,
    Roles,
    Log,
    Settings,
    Me,
}

/// Everything the page keeps between frames.
pub struct OrgsPage {
    store: Option<OrgStore>,
    store_for: String,
    /// Each organisation's fold and the store version it was made at (rebuilt when the store
    /// changes, and every frame with the reuse switch off: CLAUDE.md, the reuse rule).
    folded: BTreeMap<String, (u64, Result<OrgState, org::FoldError>)>,
    pub view: View,
    pub tab: Tab,
    pub selected: Option<String>,
    found_name: String,
    found_about: String,
    found_directory: Directory,
    paste: String,
    /// An invitation for me found in the last opened text: (org id, invite id).
    pending_invite: Option<(String, String)>,
    invite_key: String,
    invite_role: String,
    invite_days: u32,
    /// A text to copy and what it is.
    out_text: String,
    out_note: &'static str,
    my_name: String,
    my_level: Listing,
    role_name: String,
    role_rank: u64,
    role_perms: BTreeSet<String>,
    set_name: String,
    /// What the name said when the Settings tab took it, or when it was last sent (as `set_about_was`).
    set_name_was: String,
    set_about: String,
    /// What the About said when the Settings tab took it, or when it was last sent: an About that
    /// differs is an edit not yet saved (src/gui/drafts.rs, 2026-11-28).
    set_about_was: String,
    set_directory: Directory,
    pub status: String,
    roles_book: Option<org::RoleBook>,
    /// Delivery's memory (rung 2, engine/org_mail.rs): sends awaiting answers, members the server
    /// could not reach, notes parked for the log that proves their sender.
    pub(crate) mail: MailState,
    /// The organisation door's memory for this run (engine/org_door.rs): never saved.
    pub(crate) door_live: crate::gui::org_door::DoorLive,
    /// The accept card's box (D4): members may send this app the organisation's updates. Ticked by
    /// default for every invitation shown.
    pub(crate) door_box: bool,
    /// Switches turned on this page, (org, member hex or "all", off), for engine/org_door.rs to apply.
    pub(crate) door_todo: Vec<(String, String, bool)>,
    /// "Send my pass again" pressed on this page, (org, member hex), for engine/org_door.rs to send.
    pub(crate) pass_again_todo: Vec<(String, String)>,
    /// The member a handover is being offered to (the Settings tab), as key hex.
    handover_to: String,
    /// "Open in the Calendar" pressed on the Coming up card (rung 3d): the organisation and the day
    /// number, for `draw` to open once the page is put back.
    open_in_calendar: Option<(String, i64)>,
    /// "Open the chat" pressed on the Latest announcement card (rung 3g): the organisation, for
    /// `draw` to open in the one Chat once the page is put back.
    open_chat: Option<String>,
    /// Notices raised by a live note's lines, announcements or events (rung 3g, engine/org_chat.rs),
    /// for the live mailbox path to deliver (engine/mailbox.rs `on_new`) and a mailbox page to drop:
    /// only live arrivals ring (organisations.md section 8c.4).
    pub(crate) heard: Vec<crate::notifications::Candidate>,
    /// The Chat's "Post as an announcement" tick for the open organisation (chat/org_chat.rs).
    pub(crate) announce_tick: bool,
    /// What the Chat's rows of the open organisation were made from: (org, chats' version, logs'
    /// version) (chat/org_chat.rs `project`).
    /// reuse: obeys the switch at its one reader (`reuse::keeps` in `project`).
    pub(crate) projected: Option<(String, u64, u64)>,
}

impl Default for OrgsPage {
    fn default() -> Self {
        Self {
            store: None,
            store_for: String::new(),
            folded: BTreeMap::new(),
            view: View::List,
            tab: Tab::Members,
            selected: None,
            found_name: String::new(),
            found_about: String::new(),
            found_directory: Directory::Members,
            paste: String::new(),
            pending_invite: None,
            invite_key: String::new(),
            invite_role: org::MEMBER.into(),
            invite_days: 7,
            out_text: String::new(),
            out_note: "",
            my_name: String::new(),
            my_level: Listing::Members,
            role_name: String::new(),
            role_rank: 20,
            role_perms: BTreeSet::new(),
            set_name: String::new(),
            set_name_was: String::new(),
            set_about: String::new(),
            set_about_was: String::new(),
            set_directory: Directory::Members,
            status: String::new(),
            roles_book: None,
            mail: MailState::default(),
            door_live: Default::default(),
            door_box: true,
            door_todo: Vec::new(),
            pass_again_todo: Vec::new(),
            handover_to: String::new(),
            open_in_calendar: None,
            open_chat: None,
            heard: Vec::new(),
            announce_tick: false,
            projected: None,
        }
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// `YYYY-MM-DD HH:MM` (UTC) of a time in ms.
pub fn when(ms: u64) -> String {
    let secs = ms / 1000;
    let days = (secs / 86_400) as i64;
    let (h, m) = ((secs % 86_400) / 3600, (secs % 3600) / 60);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(mo <= 2);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{m:02}")
}

/// The Dilithium3 keypair of the identity whose seed is `seed`.

/// The words for role `id` in `st`: the app's own for owner, admin and member, the organisation's
/// for a custom role.
pub fn role_word(st: &OrgState, id: &str) -> String {
    if org::is_built_in(id) {
        return t_dyn(&format!("orgs.role.{id}")).to_string();
    }
    st.role(id).map(|r| if r.name.is_empty() { r.id.clone() } else { r.name.clone() }).unwrap_or_else(|| id.to_string())
}

fn perm_word(p: &str) -> &'static str {
    t_dyn(&format!("orgs.perm.{}", p.replace('.', "_")))
}

/// How a person is named to the reader: their name, the start of their id, or "a member" for one
/// who keeps their listing to organisers (also the Calendar's answers, gui/calendar_orgs.rs).
pub(crate) fn shown_word(s: &Shown) -> String {
    match s {
        Shown::Private => t("orgs.private_person").to_string(),
        Shown::Named { did, name, .. } => match name {
            Some(n) => n.clone(),
            None => short_did(did),
        },
    }
    .replace('\n', " ")
    .chars()
    .take(80)
    .collect::<String>()
}

fn short_did(did: &str) -> String {
    let tail = did.strip_prefix("did:hum:").unwrap_or(did);
    tail.chars().take(10).collect()
}

/// One line of the record of changes, in words.
pub fn log_words(st: &OrgState, line: &org::LogLine, actor: &Shown, subject: Option<&Shown>) -> String {
    let who = shown_word(actor);
    let subj = subject.map(shown_word).unwrap_or_default();
    let what = match (&line.act, line.entry_id == st.org_id) {
        (_, true) => t("orgs.act.founding").to_string(),
        (None, _) => t("orgs.act.unknown").to_string(),
        (Some(a), _) => {
            let role = match a {
                Act::Invite { role, .. } | Act::Assign { role, .. } | Act::RoleDrop { role } => role_word(st, role),
                Act::RoleSet { role } => if role.name.is_empty() { role.id.clone() } else { role.name.clone() },
                _ => String::new(),
            };
            humanity_core::i18n::fill(t_dyn(&format!("orgs.act.{}", a.word())), &[("subject", &subj), ("role", &role)])
        }
    };
    let mut s = format!("{}  {}", when(line.at), humanity_core::i18n::labelled(&who, &what));
    if let Some(r) = line.refused {
        s.push_str("  ");
        s.push_str(&tf("orgs.not_applied", &[("why", &t_dyn(&format!("orgs.refused.{}", r.word())))]));
    }
    s
}

impl OrgsPage {
    /// Load this identity's store when the identity changes.
    fn ensure_store(&mut self, state: &GuiState) {
        let me = state.profile.profile_public_key.clone();
        self.ensure_store_with(&me, state.identity.identity_keys.as_ref());
    }

    /// [`Self::ensure_store`] from the key and seed (the engine's delivery, engine/org_mail.rs, calls
    /// it with the page not drawn). True when a store for `me` is open. Test builds never read or
    /// write the person's real file.
    pub(crate) fn ensure_store_with(&mut self, me: &str, keys: Option<&crate::net::keys::IdentityKeys>) -> bool {
        if self.store.is_some() && self.store_for == me {
            return true;
        }
        self.folded.clear();
        self.selected = None;
        self.mail = Default::default();
        #[cfg(not(test))]
        let open = |keys: &crate::net::keys::IdentityKeys| OrgStore::load(keys, me);
        #[cfg(test)]
        let open = |keys: &crate::net::keys::IdentityKeys| OrgStore::load_at(keys, None);
        self.store = keys.filter(|_| !me.is_empty()).map(open);
        self.store_for = me.to_string();
        self.set_me(me);
        self.store.is_some()
    }

    /// Use an in-memory store (tests, snapshots).
    pub fn with_store(store: OrgStore, me_hex: &str) -> Self {
        let mut page = Self { store: Some(store), store_for: me_hex.to_string(), ..Default::default() };
        page.set_me(me_hex);
        page
    }

    /// Tell the store whose it is (my own chat lines are never unread).
    fn set_me(&mut self, me_hex: &str) {
        let did = humanity_protocol::did::did_for_pubkey(&hex::decode(me_hex).unwrap_or_default());
        if let Some(s) = self.store.as_mut() {
            s.set_me(&did);
        }
    }

    /// A test's store kept in files at `path` (a scratch folder, never the person's own), so a test
    /// can count what the store writes (the B4 acceptance test, engine/org_mail_tests.rs).
    #[cfg(test)]
    pub(crate) fn store_on_disk(&mut self, me: &str, keys: &crate::net::keys::IdentityKeys, path: std::path::PathBuf) {
        self.store = Some(OrgStore::load_at(keys, Some(path)));
        self.store_for = me.to_string();
        self.set_me(me);
    }

    /// How many bytes the store has written (tests).
    #[cfg(test)]
    pub(crate) fn store_bytes_written(&self) -> u64 {
        self.store.as_ref().map_or(0, OrgStore::bytes_written)
    }

    // ── For the delivery (engine/org_mail.rs) ──

    pub(crate) fn objects(&self, org_id: &str) -> &[Object] {
        self.store.as_ref().map(|s| s.objects(org_id)).unwrap_or(&[])
    }
    pub(crate) fn add(&mut self, org_id: &str, objects: Vec<Object>) -> usize {
        self.store.as_mut().map(|s| s.add(org_id, objects)).unwrap_or(0)
    }
    pub(crate) fn pick(&self, org_id: &str, ids: &[String]) -> Vec<Object> {
        self.store.as_ref().map(|s| s.pick(org_id, ids)).unwrap_or_default()
    }
    pub(crate) fn queue(&mut self, items: Vec<OutItem>) {
        if let Some(s) = self.store.as_mut() {
            s.queue(items);
        }
    }
    pub(crate) fn outbox_len(&self) -> usize {
        self.store.as_ref().map_or(0, |s| s.outbox().len())
    }
    pub(crate) fn outbox_item(&self, i: usize) -> Option<OutItem> {
        self.store.as_ref().and_then(|s| s.outbox().get(i).cloned())
    }
    pub(crate) fn take_out(&mut self, i: usize) -> Option<OutItem> {
        self.store.as_mut().and_then(|s| s.take_out(i))
    }
    /// Put a delivery that could not go yet back in its place, with the passes that joined it.
    pub(crate) fn put_back(&mut self, i: usize, item: OutItem) {
        if let Some(s) = self.store.as_mut() {
            s.put_back(i, item);
        }
    }
    /// Write what changed now (gui/orgs_store.rs: saved once per batch).
    pub(crate) fn flush_store(&mut self) {
        if let Some(s) = self.store.as_mut() {
            s.flush();
        }
    }
    /// Write what changed when the batch is due (quiet for 2 s, or 10 s since it began).
    pub(crate) fn flush_due(&mut self, now: std::time::Instant) {
        if let Some(s) = self.store.as_mut() {
            s.flush_due(now);
        }
    }
    /// The organisation door's record (rung 0, gui/org_door.rs), when a store is open.
    pub(crate) fn door(&self) -> Option<&crate::gui::org_door::DoorRecord> {
        self.store.as_ref().map(|s| s.door())
    }
    /// Change the door's record (its own file, written with the batch).
    pub(crate) fn door_edit<T>(&mut self, f: impl FnOnce(&mut crate::gui::org_door::DoorRecord) -> T) -> Option<T> {
        self.store.as_mut().map(|s| s.door_edit(f))
    }
    /// The answers to `org_id`'s events kept here (rung 3e), if any.
    pub(crate) fn answers(&self, org_id: &str) -> Option<&humanity_protocol::org_answers::Book> {
        self.store.as_ref().and_then(|s| s.answers(org_id))
    }
    /// Change the answers to `org_id`'s events (written with the batch when `f` changed something).
    pub(crate) fn answers_edit(&mut self, org_id: &str, f: impl FnOnce(&mut humanity_protocol::org_answers::Book) -> bool) -> bool {
        self.store.as_mut().is_some_and(|s| s.answers_edit(org_id, f))
    }
    /// Organisation `org_id`'s chat kept here (rung 3g), if any line is.
    pub(crate) fn chat(&self, org_id: &str) -> Option<&crate::gui::orgs_store::ChatBook> {
        self.store.as_ref().and_then(|s| s.chat(org_id))
    }
    /// Bumped whenever a chat changes (the Chat's projection follows it, chat/org_chat.rs).
    pub(crate) fn chat_version(&self) -> u64 {
        self.store.as_ref().map_or(0, |s| s.chat_version())
    }
    /// The store's version (bumped when a log changes).
    pub(crate) fn store_version(&self) -> u64 {
        self.store.as_ref().map_or(0, |s| s.version())
    }
    /// How many lines of `org_id`'s chat are unread.
    pub(crate) fn unread(&self, org_id: &str) -> usize {
        self.store.as_ref().map_or(0, |s| s.unread(org_id))
    }
    /// `org_id`'s chat was read now.
    pub(crate) fn mark_seen(&mut self, org_id: &str) {
        if let Some(s) = self.store.as_mut() {
            s.mark_seen(org_id, now_ms());
        }
    }
    /// Take a note's lines into `org_id`'s chat by the chat's rule (gui/orgs_store_chat.rs), against
    /// my copy's fold, made again only when the log moved (a line changes none, so a busy chat folds
    /// nothing).
    pub(crate) fn take_lines(&mut self, org_id: &str, me: &[u8], from: &[u8], lines: &[humanity_protocol::org_chat::Line]) -> Vec<humanity_protocol::org_chat::Kept> {
        self.state_of(org_id);
        let st = self.folded.get(org_id).and_then(|(_, r)| r.as_ref().ok());
        self.store.as_mut().map(|s| s.take_lines(org_id, st, me, from, lines, now_ms())).unwrap_or_default()
    }
    /// The ids of the organisations this device holds.
    pub(crate) fn org_ids(&self) -> Vec<String> {
        self.store.as_ref().map(|s| s.ids()).unwrap_or_default()
    }
    /// How many deliveries of `org_id` wait to go.
    fn waiting_for(&self, org_id: &str) -> usize {
        self.store.as_ref().map_or(0, |s| s.outbox().iter().filter(|i| i.org == org_id).count())
    }

    /// A delivered text brought an organisation this device did not hold: when it holds an open
    /// invitation for me, the page shows it (as opening the text would).
    pub(crate) fn note_invitation(&mut self, org_id: &str, st: &OrgState, me: &[u8], now: u64) {
        if st.member(me).is_some() {
            return;
        }
        if let Some(inv) = st.open_invites(now).into_iter().find(|i| i.who == me) {
            self.pending_invite = Some((org_id.to_string(), inv.id.clone()));
            self.status = tf("orgs.mail.invited", &[("org", &st.name)]);
        }
    }

    fn book(&mut self) -> Option<&org::RoleBook> {
        if self.roles_book.is_none() {
            let path = humanity_core::storage::data_dir().join("orgs").join("roles.json");
            match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| org::role_book_from_json(&t)) {
                Ok(b) => self.roles_book = Some(b),
                Err(e) => log::warn!("[orgs] {}: {e}", path.display()),
            }
        }
        self.roles_book.as_ref()
    }

    /// The fold of `org_id`, refolded when the store changed (or always, with reuse off).
    pub fn state_of(&mut self, org_id: &str) -> Option<&OrgState> {
        let store = self.store.as_ref()?;
        let v = store.version();
        let keep = humanity_core::reuse::enabled() && self.folded.get(org_id).is_some_and(|(at, _)| *at == v);
        if !keep {
            let st = org::fold(org_id, store.objects(org_id), now_ms());
            self.folded.insert(org_id.to_string(), (v, st));
        }
        self.folded.get(org_id).and_then(|(_, r)| r.as_ref().ok())
    }

    /// The fold of `org_id` as [`Self::state_of`] last made it, without refolding: for reading
    /// several organisations' at once (the Calendar, gui/calendar_orgs.rs, rung 3d).
    pub(crate) fn folded(&self, org_id: &str) -> Option<&OrgState> {
        self.folded.get(org_id).and_then(|(_, r)| r.as_ref().ok())
    }

    /// Start an organisation: sign its founding with `seed`'s key. Its id.
    pub fn found(&mut self, keys: &crate::net::keys::IdentityKeys, name: &str, about: &str, directory: Directory) -> Result<String, String> {
        let roles = self.book().map(|b| b.roles.clone()).ok_or("data/orgs/roles.json")?;
        let f = org::Founding { name: name.trim().to_string(), about: about.trim().to_string(), directory, roles };
        let o = keys.with_signing_key(crate::net::keys::Signing::Organisation, |kp| org::build_founding(kp, &f, now_ms()))?;
        let id = o.object_id().map_err(|e| e.to_string())?.to_hex();
        self.store.as_mut().ok_or("no store")?.add(&id, vec![o]);
        // My other devices hold it too (rung 2).
        let me = keys.public_key_hex();
        self.queue(vec![org_mail::delivery(&id, &me, std::slice::from_ref(&id))]);
        self.flush_store(); // the person's own act is written at once
        Ok(id)
    }

    /// What a new entry of `act` follows (rung 2): the heads of this log as a member's fold sees
    /// it; for an acceptance, as the invitee's fold sees the invitation (a member's fold holds the
    /// invitation's entries, whose own `prev` name entries it leaves out).
    fn prev_for(&mut self, org_id: &str, act: &Act) -> Vec<String> {
        if matches!(act, Act::Accept { .. }) {
            let objects = self.store.as_ref().map(|s| s.objects(org_id).to_vec()).unwrap_or_default();
            return org::fold_invitation(org_id, &objects, now_ms()).map(|st| st.heads).unwrap_or_default();
        }
        self.state_of(org_id).map(|st| st.heads.clone()).unwrap_or_default()
    }

    /// Sign one change to `org_id` with `seed`'s key, keep it, and say whether the fold applied it.
    ///
    /// Rung 2: an applied change is queued at once for delivery (saved with the log, sent by
    /// engine/org_mail.rs): to my own other devices, to every member it concerns, and an invitation
    /// to the person invited (gui/org_mail.rs `deliveries`).
    pub fn sign(&mut self, keys: &crate::net::keys::IdentityKeys, org_id: &str, act: Act) -> Result<(Object, Option<org::Refusal>), String> {
        let prev = self.prev_for(org_id, &act);
        let o = keys.with_signing_key(crate::net::keys::Signing::Organisation, |kp| org::build_entry(kp, org_id, &act, &prev, now_ms()))?;
        let id = o.object_id().map_err(|e| e.to_string())?.to_hex();
        self.store.as_mut().ok_or("no store")?.add(org_id, vec![o.clone()]);
        // An acceptance is judged as the invitee sees the invitation; anything else as a member does.
        let after = if matches!(act, Act::Accept { .. }) {
            org::fold_invitation(org_id, self.objects(org_id), now_ms()).ok()
        } else {
            self.state_of(org_id).cloned()
        };
        let refused = after.as_ref().and_then(|st| st.log.iter().find(|l| l.entry_id == id)).and_then(|l| l.refused);
        if let (None, Some(st)) = (refused, after.as_ref()) {
            let invitation = match &act {
                Act::Invite { .. } => st.invites.get(&id).map(|i| std::iter::once(org_id.to_string()).chain(i.support.iter().cloned()).chain(std::iter::once(id.clone())).collect::<Vec<_>>()),
                _ => None,
            };
            let items = org_mail::deliveries(st, &keys.public_key(), &id, &act, invitation.as_deref());
            self.queue(items);
            // This device signed it (X3): a join through an invitation is streamed by the device
            // that signed it, remembered until it can no longer be accepted; any other entry for a
            // day (BUG-504).
            let now = now_ms();
            let keep = match &act {
                Act::Invite { until, .. } => (*until).max(now + 86_400_000),
                _ => now + 86_400_000,
            };
            self.door_edit(|r| r.note_signed(org_id, &id, keep, now));
            self.door_owed(org_id, st, &act);
        }
        self.flush_store(); // the person's own act is written at once
        Ok((o, refused))
    }

    /// Answer occurrence `n` of the event `event` of `org_id` with `seed`'s key (rung 3e,
    /// docs/design/organisations.md section 8c.2): kept as mine, dated now or one past my last answer
    /// to it (so it always wins on my other devices), and queued to every other member of my copy and
    /// my own mailbox, written at once (the person's own act). Only a member answers, and only an event
    /// of my copy that is not called off.
    pub fn answer(&mut self, keys: &crate::net::keys::IdentityKeys, org_id: &str, event: &str, n: u64, say: humanity_protocol::org_answers::Say) -> Result<humanity_protocol::org_answers::Rsvp, String> {
        use humanity_protocol::org_answers::Rsvp;
        let me = keys.public_key();
        let st = self.state_of(org_id).cloned().ok_or(t("calendar.answer_not_member"))?;
        if st.member(&me).is_none() {
            return Err(t("calendar.answer_not_member").into());
        }
        if !st.events.get(event).is_some_and(|r| !r.event.cancelled) {
            return Err(t("calendar.answer_gone").into());
        }
        let did = humanity_protocol::did::did_for_pubkey(&me);
        let last = self.answers(org_id).and_then(|b| b.of(&did, event, n)).map_or(0, |(_, at)| at + 1);
        let r = Rsvp { event: event.to_string(), n, say, at: now_ms().max(last) };
        self.answers_edit(org_id, |b| b.keep(&did, &r));
        let mine = hex::encode(&me);
        let items = st
            .members
            .values()
            .map(|m| hex::encode(&m.key))
            .filter(|k| *k != mine)
            .chain(std::iter::once(mine.clone()))
            .map(|to| OutItem { org: org_id.to_string(), to, rsvp: vec![r.clone()], ..OutItem::default() })
            .collect();
        self.queue(items);
        self.flush_store(); // the person's own act is written at once
        Ok(r)
    }

    /// Write `text` in `org_id`'s chat with `seed`'s key (rung 3g, docs/design/organisations.md
    /// section 8c.2), answering the line `re` when given: kept as mine at once, and queued to every
    /// other member of my copy and my own mailbox (my other devices), written at once (the person's own
    /// act). Only a member writes. A line goes only to the members of my copy now, so someone who joins
    /// later never gets it: the newcomer rule needs nothing else.
    pub fn say(&mut self, keys: &crate::net::keys::IdentityKeys, org_id: &str, text: &str, re: Option<&str>) -> Result<humanity_protocol::org_chat::Line, String> {
        use humanity_protocol::org_chat::Line;
        let me = keys.public_key();
        let members: Vec<String> = match self.state_of(org_id) {
            Some(st) if st.member(&me).is_some() => st.members.values().map(|m| hex::encode(&m.key)).collect(),
            _ => return Err(t("chat.org_not_member").into()),
        };
        let mut id = [0u8; 16];
        getrandom::fill(&mut id).map_err(|e| e.to_string())?;
        let line = Line::new(id, now_ms(), text, re).map_err(|why| t_dyn(&format!("chat.org_line_{why}")).to_string())?;
        self.take_lines(org_id, &me, &me, std::slice::from_ref(&line));
        let mine = hex::encode(&me);
        let items = members
            .into_iter()
            .filter(|k| *k != mine)
            .chain(std::iter::once(mine.clone()))
            .map(|to| OutItem { org: org_id.to_string(), to, say: vec![line.clone()], ..OutItem::default() })
            .collect();
        self.queue(items);
        self.flush_store(); // the person's own act is written at once
        Ok(line)
    }

    /// The ids of my lines of `org_id` that wait to go to someone (their rows read "Waiting to send").
    pub(crate) fn waiting_line_ids(&self, org_id: &str) -> BTreeSet<String> {
        self.store.as_ref().map(|s| s.outbox().iter().filter(|i| i.org == org_id).flat_map(|i| i.say.iter().map(|l| l.id.clone())).collect()).unwrap_or_default()
    }

    /// How many of my lines of `org_id` wait to go (the composer says why, chat/org_chat.rs).
    pub(crate) fn lines_waiting(&self, org_id: &str) -> usize {
        self.store.as_ref().map_or(0, |s| s.outbox().iter().filter(|i| i.org == org_id).map(|i| i.say.len()).max().unwrap_or(0))
    }

    /// The passes a change of mine owes (D4): an invitation owes the invitee a 30-day pass (it rides
    /// in the invitation's note); an acceptance owes the inviter a full pass when the accept card's
    /// box is ticked, and turns the whole organisation's door off when it is not.
    fn door_owed(&mut self, org_id: &str, st: &OrgState, act: &Act) {
        match act {
            Act::Invite { who, .. } => {
                let who = hex::encode(who);
                self.door_edit(|r| r.owe(org_id, &who, crate::gui::org_door::INVITE_DAYS));
            }
            Act::Accept { invite } => {
                if let Some(by) = st.invites.get(invite).map(|i| hex::encode(&i.by)) {
                    if self.door_box {
                        self.door_edit(|r| r.owe(org_id, &by, humanity_protocol::pq_crypto::ORG_PASS_DAYS));
                    } else {
                        self.door_todo.push((org_id.to_string(), humanity_protocol::pq_crypto::ORG_PASS_ALL.to_string(), true));
                    }
                }
                self.door_box = true;
            }
            // A member I removed waits for its removal row (D5, *Removal rows follow membership*).
            Act::Remove { who } if crate::gui::org_door::is_lost(st, who) => {
                let who = hex::encode(who);
                self.door_edit(|r| r.lost.insert((org_id.to_string(), who)));
            }
            _ => {}
        }
        self.door_live.ask = true; // the next read of my rows follows this change
    }

    /// Open a carried text: merge it in and look for an invitation for `me`. How many were new.
    pub fn open_text(&mut self, text: &str, me: &[u8]) -> Result<(String, usize), String> {
        let (org_id, objects) = org::parse_bundle(text)?;
        let added = self.store.as_mut().ok_or("no store")?.add(&org_id, objects);
        // As the invitee sees it: a member's fold holds the invitation's entries (rung 2).
        let st = org::fold_invitation(&org_id, self.objects(&org_id), now_ms()).map_err(|_| "no_founding")?;
        let pending = st.open_invites(now_ms()).into_iter().find(|i| i.who == me && st.member(me).is_none()).map(|i| i.id.clone());
        self.pending_invite = pending.map(|i| (org_id.clone(), i));
        self.flush_store();
        Ok((org_id, added))
    }

    /// The text a member shares so others catch up: every change.
    pub fn latest_text(&self, org_id: &str) -> Option<String> {
        let store = self.store.as_ref()?;
        Some(org::bundle_text(org_id, store.objects(org_id)))
    }

    /// The text an invitation carries.
    pub fn invite_text(&mut self, org_id: &str, invite_id: &str) -> Option<String> {
        let objects = self.store.as_ref()?.objects(org_id).to_vec();
        self.state_of(org_id)?.invite_bundle(&objects, invite_id)
    }
}

/// The viewer's public key bytes.
fn my_key(state: &GuiState) -> Vec<u8> {
    hex::decode(&state.profile.profile_public_key).unwrap_or_default()
}

/// Whether the page holds words not yet sent: a new organisation's name or About, a pasted card or
/// invitation, a role being added, or a name or About edited in Settings and not saved
/// (src/gui/drafts.rs, which keeps the phone's install by itself from starting over them, 2026-11-28;
/// the one-line boxes since the batch critic's third look).
pub(crate) fn unsent(page: &OrgsPage) -> bool {
    let typed = |text: &str| !text.trim().is_empty();
    typed(&page.found_name)
        || typed(&page.found_about)
        || typed(&page.paste)
        || typed(&page.role_name)
        || page.set_name != page.set_name_was
        || page.set_about != page.set_about_was
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let mut page = std::mem::take(&mut state.chat.orgs_page);
    page.ensure_store(state);
    ctx.root_ui(|root| egui::CentralPanel::default().frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0)).show(root, |ui| {
        widgets::single_column::scroll(ui, theme, "orgs_page", state.prefs.settings.reduce_motion, |ui| draw_body(ui, theme, state, &mut page));
    }));
    let open = page.open_in_calendar.take();
    let chat = page.open_chat.take();
    state.chat.orgs_page = page;
    if let Some((org_id, day)) = open {
        crate::gui::calendar_orgs::open_day(state, &org_id, day);
    }
    if let Some(org_id) = chat {
        crate::gui::pages::chat::org_chat::open(state, &org_id);
    }
}

fn draw_body(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, page: &mut OrgsPage) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("orgs.title")).size(theme.font_size_title).color(theme.text_primary()));
        // In none yet, the two large choices below say the same with pictures.
        if page.store.as_ref().is_none_or(|s| s.ids().is_empty()) {
            return;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::Button::secondary(t("orgs.open_button")).hint("orgs.open_button_hint").show(ui, theme) {
                page.view = View::Open;
                page.out_text.clear();
                page.status.clear();
            }
            if widgets::Button::primary(t("orgs.found_button")).hint("orgs.found_button_hint").show(ui, theme) {
                page.view = View::Found;
                page.status.clear();
            }
        });
    });
    widgets::body_hint(ui, theme, t("orgs.intro"));
    if page.store.is_none() {
        ui.add_space(theme.spacing_md);
        crate::gui::locked::draw(ui, theme, state, t("orgs.sign_in_first"));
        return;
    }
    match page.store.as_ref().and_then(|s| s.problem().cloned()) {
        Some(Problem::KeptAside(p)) => {
            ui.label(RichText::new(tf("orgs.store.kept_aside", &[("path", &p.display())])).color(theme.warning()));
        }
        Some(Problem::Unreadable(e)) => {
            ui.label(RichText::new(tf("orgs.store.unreadable", &[("why", &e)])).color(theme.danger()));
        }
        None => {}
    }
    if !page.status.is_empty() {
        ui.label(RichText::new(&page.status).color(theme.text_secondary()).size(theme.font_size_small));
    }
    ui.add_space(theme.spacing_md);
    match page.view {
        View::List => draw_list(ui, theme, state, page),
        View::Found => draw_found(ui, theme, state, page),
        View::Open => draw_open(ui, theme, state, page),
        View::Org => draw_org(ui, theme, state, page),
    }
}

fn back_button(ui: &mut egui::Ui, theme: &Theme, page: &mut OrgsPage) {
    if widgets::Button::secondary(t("orgs.back")).hint("orgs.back_hint").show(ui, theme) {
        page.view = View::List;
        page.out_text.clear();
        page.pending_invite = None;
    }
}

fn draw_out_text(ui: &mut egui::Ui, theme: &Theme, page: &mut OrgsPage) {
    if page.out_text.is_empty() {
        return;
    }
    widgets::card(ui, theme, |ui| {
        if !page.out_note.is_empty() {
            ui.label(RichText::new(t_dyn(page.out_note)).color(theme.text_primary()));
        }
        ui.horizontal(|ui| {
            if widgets::Button::primary(t("orgs.copy")).hint("orgs.copy_hint").show(ui, theme) {
                ui.ctx().copy_text(page.out_text.clone());
                page.status = t("orgs.copied").to_string();
            }
        });
    });
}

fn draw_list(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, page: &mut OrgsPage) {
    draw_invitation(ui, theme, state, page);
    draw_out_text(ui, theme, page);
    let ids = page.store.as_ref().map(OrgStore::ids).unwrap_or_default();
    if ids.is_empty() {
        // In none yet: two large things to do (web: HosSignIn.choice).
        let card = |name, picture, note| Card { picture: lively::drawing(ui.ctx(), picture), name, note, tag: "", cost: "" };
        let two = [
            card(t("orgs.found_button"), "choice_org_start", t("orgs.found_note")),
            card(t("orgs.invited_button"), "choice_org_invited", t("orgs.invited_note")),
        ];
        match picture_cards::press(ui, theme, "orgs_first", 250.0, 372.0, &two) {
            Some(0) => page.view = View::Found,
            Some(_) => page.view = View::Open,
            None => {}
        }
        return;
    }
    let me = page.store_for.clone();
    let me = hex::decode(me).unwrap_or_default();
    for id in ids {
        let Some(st) = page.state_of(&id) else { continue };
        let role = st.member(&me).map(|m| tf("orgs.my_role", &[("role", &role_word(st, &m.role))])).unwrap_or_else(|| t("orgs.not_member").to_string());
        let label = format!("{}  ({}, {})", st.name, tn("orgs.members_count", st.members.len() as i64, &[]), role);
        if widgets::Button::secondary(&label).hint("orgs.list_hint").show(ui, theme) {
            page.selected = Some(id.clone());
            page.view = View::Org;
            page.tab = Tab::Members;
            page.out_text.clear();
        }
        ui.add_space(theme.spacing_sm);
    }
}

fn draw_found(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, page: &mut OrgsPage) {
    back_button(ui, theme, page);
    ui.label(RichText::new(t("orgs.found_title")).size(theme.font_size_heading).color(theme.accent()));
    widgets::card(ui, theme, |ui| {
        widgets::form_row(ui, theme, t("orgs.name"), |ui| {
            // Names and abouts may hold emoji: the pack's pictures (docs/design/emoji.md rung 5).
            widgets::emoji::text_box::show(egui::TextEdit::singleline(&mut page.found_name).desired_width(320.0).char_limit(org::NAME_MAX).hint_text(t("orgs.name_placeholder")).layouter(&mut widgets::emoji::text_box::one_line), ui).response.response.hint("orgs.name_hint");
        });
        widgets::form_row(ui, theme, t("orgs.about"), |ui| {
            widgets::emoji::text_box::show(egui::TextEdit::multiline(&mut page.found_about).desired_width(320.0).desired_rows(3).char_limit(org::ABOUT_MAX).layouter(&mut widgets::emoji::text_box::lines), ui).response.response.hint("orgs.about_hint");
        });
        directory_choice(ui, theme, &mut page.found_directory);
    });
    ui.add_space(theme.spacing_md);
    let can = !page.found_name.trim().is_empty();
    ui.add_enabled_ui(can, |ui| {
        if widgets::Button::primary(t("orgs.found_submit")).hint("orgs.found_submit_hint").show(ui, theme) {
            if let Some(keys) = state.identity.identity_keys.clone() {
                let (n, a, d) = (page.found_name.clone(), page.found_about.clone(), page.found_directory);
                match page.found(&keys, &n, &a, d) {
                    Ok(id) => {
                        page.selected = Some(id);
                        page.view = View::Org;
                        page.tab = Tab::Members;
                        page.found_name.clear();
                        page.found_about.clear();
                        page.status = t("orgs.signed").to_string();
                    }
                    Err(e) => page.status = tf("orgs.sign_failed", &[("why", &e)]),
                }
            }
        }
    });
}

fn directory_choice(ui: &mut egui::Ui, theme: &Theme, d: &mut Directory) {
    widgets::form_row(ui, theme, t("orgs.directory"), |ui| {
        ui.vertical(|ui| {
            ui.radio_value(d, Directory::Members, t("orgs.dir.members")).hint("orgs.dir.members_hint");
            ui.radio_value(d, Directory::Organisers, t("orgs.dir.organisers")).hint("orgs.dir.organisers_hint");
            ui.radio_value(d, Directory::Public, t("orgs.dir.public")).hint("orgs.dir.public_hint");
        });
    });
}

fn draw_open(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, page: &mut OrgsPage) {
    back_button(ui, theme, page);
    ui.label(RichText::new(t("orgs.open_title")).size(theme.font_size_heading).color(theme.accent()));
    // Whoever invites somebody needs their key first: the step people could not find.
    ui.label(RichText::new(t("orgs.your_key_step")).color(theme.text_primary()));
    if widgets::Button::secondary(t("orgs.your_key")).hint("orgs.your_key_hint").show(ui, theme) {
        ui.ctx().copy_text(state.profile.profile_public_key.clone());
        page.status = t("orgs.copied").to_string();
    }
    ui.label(RichText::new(t("orgs.paste_step")).color(theme.text_primary()));
    widgets::form_row(ui, theme, t("orgs.paste"), |ui| {
        ui.add(egui::TextEdit::multiline(&mut page.paste).desired_width(480.0).desired_rows(5)).hint("orgs.paste_hint");
    });
    if widgets::Button::primary(t("orgs.open_submit")).hint("orgs.open_submit_hint").show(ui, theme) {
        let text = std::mem::take(&mut page.paste);
        match page.open_text(&text, &my_key(state)) {
            Ok((_, 0)) => page.status = t("orgs.opened_nothing").to_string(),
            Ok((_, n)) => page.status = tn("orgs.opened", n as i64, &[]),
            Err(e) => page.status = t_dyn(&format!("orgs.bad.{e}")).to_string(),
        }
    }
    draw_invitation(ui, theme, state, page);
    draw_out_text(ui, theme, page);
}

/// An invitation for me, from an opened text or delivered as a sealed message (rung 2): who
/// invited me, to what, until when, and Accept.
fn draw_invitation(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, page: &mut OrgsPage) {
    if let Some((org_id, inv_id)) = page.pending_invite.clone() {
        // As the invitee sees it: a member's fold holds the invitation's entries (rung 2).
        let Ok(st) = org::fold_invitation(&org_id, page.objects(&org_id), now_ms()) else { return };
        let st = &st;
        let Some(inv) = st.invites.get(&inv_id) else { return };
        let inviter = shown_word(&Shown::Named { did: humanity_protocol::did::did_for_pubkey(&inv.by), name: st.member(&inv.by).and_then(|m| m.name.clone()), role: None });
        let words = tf("orgs.invited", &[("inviter", &inviter), ("org", &st.name), ("role", &role_word(st, &inv.role))]);
        let until = tf("orgs.invited_until", &[("when", &when(inv.until))]);
        let inviter_hex = hex::encode(&inv.by);
        widgets::card(ui, theme, |ui| {
            crate::gui::widgets::emoji::label(ui, RichText::new(words).color(theme.text_primary()));
            ui.label(RichText::new(until).size(theme.font_size_small).color(theme.text_muted()));
            door_ui::accept_box(ui, theme, page, &org_id, &inviter_hex, &inviter);
            ui.horizontal(|ui| {
                if widgets::Button::primary(t("orgs.accept")).hint("orgs.accept_hint").show(ui, theme) {
                    if let Some(keys) = state.identity.identity_keys.clone() {
                        match page.sign(&keys, &org_id, Act::Accept { invite: inv_id.clone() }) {
                            Ok((o, None)) => {
                                // Joining a group is civics practice (data/skills/practice.json).
                                humanity_systems::skills::queue_practice("join_org");
                                page.out_text = org::bundle_text(&org_id, &[o]);
                                page.out_note = "orgs.send_back";
                                page.pending_invite = None;
                                page.status = t("orgs.signed").to_string();
                            }
                            Ok((_, Some(r))) => page.status = tf("orgs.not_applied", &[("why", &t_dyn(&format!("orgs.refused.{}", r.word())))]),
                            Err(e) => page.status = tf("orgs.sign_failed", &[("why", &e)]),
                        }
                    }
                }
                if widgets::Button::secondary(t("orgs.not_now")).hint("orgs.not_now_hint").show(ui, theme) {
                    page.pending_invite = None;
                }
            });
        });
    }
}

fn draw_org(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, page: &mut OrgsPage) {
    back_button(ui, theme, page);
    let Some(org_id) = page.selected.clone() else { return };
    let me = my_key(state);
    let Some(st) = page.state_of(&org_id).cloned() else { return };
    crate::gui::widgets::emoji::label(ui, RichText::new(&st.name).size(theme.font_size_heading).color(theme.accent()));
    if !st.about.is_empty() {
        widgets::body_hint(ui, theme, &st.about);
    }
    let my_role = st.member(&me).map(|m| m.role.clone());
    ui.horizontal(|ui| {
        let role = my_role.as_deref().map(|r| tf("orgs.my_role", &[("role", &role_word(&st, r))])).unwrap_or_else(|| t("orgs.not_member").to_string());
        ui.label(RichText::new(role).color(theme.text_secondary()));
        if my_role.is_some() && widgets::Button::secondary(t("orgs.share_latest")).hint("orgs.share_latest_hint").show(ui, theme) {
            page.out_text = page.latest_text(&org_id).unwrap_or_default();
            page.out_note = "orgs.share_latest_note";
        }
    });
    if st.waiting > 0 {
        ui.label(RichText::new(tn("orgs.waiting", st.waiting as i64, &[])).size(theme.font_size_small).color(theme.text_muted()));
    }
    draw_delivery(ui, theme, &st, page);
    draw_out_text(ui, theme, page);
    if my_role.is_some() {
        if let Some(day) = coming_up::draw(ui, theme, &st) {
            page.open_in_calendar = Some((org_id.clone(), day));
        }
        if latest::draw(ui, theme, &st, &me) {
            page.open_chat = Some(org_id.clone());
        }
    }
    ui.add_space(theme.spacing_sm);
    ui.horizontal_wrapped(|ui| {
        for (tab, label, hint) in [
            (Tab::Members, "orgs.tab.members", "orgs.tab.members_hint"),
            (Tab::Invite, "orgs.tab.invite", "orgs.tab.invite_hint"),
            (Tab::Roles, "orgs.tab.roles", "orgs.tab.roles_hint"),
            (Tab::Log, "orgs.tab.log", "orgs.tab.log_hint"),
            (Tab::Settings, "orgs.tab.settings", "orgs.tab.settings_hint"),
            (Tab::Me, "orgs.tab.me", "orgs.tab.me_hint"),
        ] {
            if widgets::Button::secondary(t_dyn(label)).active(page.tab == tab).hint(hint).show(ui, theme) {
                page.tab = tab;
                if tab == Tab::Settings {
                    page.set_name = st.name.clone();
                    page.set_name_was = st.name.clone();
                    page.set_about = st.about.clone();
                    page.set_about_was = st.about.clone();
                    page.set_directory = st.directory;
                }
                if tab == Tab::Me {
                    if let Some(m) = st.member(&me) {
                        page.my_name = m.name.clone().unwrap_or_default();
                        page.my_level = m.listing;
                    }
                }
            }
        }
    });
    ui.add_space(theme.spacing_sm);
    let keys = state.identity.identity_keys.clone();
    let mut todo: Option<Act> = None;
    match page.tab {
        Tab::Members => draw_members(ui, theme, &st, &me, page, &mut todo),
        Tab::Invite => draw_invite(ui, theme, &st, &me, page, &mut todo),
        Tab::Roles => draw_roles(ui, theme, &st, &me, page, &mut todo),
        Tab::Log => draw_log(ui, theme, &st, &me),
        Tab::Settings => draw_settings(ui, theme, &st, &me, page, &mut todo),
        Tab::Me => draw_me(ui, theme, &st, &me, page, &mut todo),
    }
    if let (Some(act), Some(keys)) = (todo, keys) {
        let is_invite = matches!(act, Act::Invite { .. });
        match page.sign(&keys, &org_id, act) {
            Ok((o, None)) => {
                page.status = t("orgs.signed").to_string();
                if is_invite {
                    let id = o.object_id().map(|h| h.to_hex()).unwrap_or_default();
                    page.out_text = page.invite_text(&org_id, &id).unwrap_or_default();
                    page.out_note = "orgs.invite_send";
                    page.invite_key.clear();
                }
            }
            Ok((_, Some(r))) => page.status = tf("orgs.not_applied", &[("why", &t_dyn(&format!("orgs.refused.{}", r.word())))]),
            Err(e) => page.status = tf("orgs.sign_failed", &[("why", &e)]),
        }
    }
}

fn draw_members(ui: &mut egui::Ui, theme: &Theme, st: &OrgState, me: &[u8], page: &mut OrgsPage, todo: &mut Option<Act>) {
    let view = match st.directory_for(me) {
        Ok(v) => v,
        Err(r) => {
            let key = match r {
                ReadRefusal::NotAMember => "orgs.refused_read.not_a_member",
                ReadRefusal::OrganisersOnly => "orgs.refused_read.organisers_only",
            };
            ui.label(RichText::new(t_dyn(key)).color(theme.text_muted()));
            return;
        }
    };
    let my_rank = st.rank_of(me).unwrap_or(0);
    let lower_roles: Vec<Role> = st.roles.iter().filter(|r| r.rank < my_rank).cloned().collect();
    for s in &view.named {
        let Shown::Named { did, name, role } = s else { continue };
        let Some(m) = st.members.get(did) else { continue };
        widgets::card(ui, theme, |ui| {
            ui.horizontal_wrapped(|ui| {
                let shown = name.clone().unwrap_or_else(|| t("orgs.no_name").to_string());
                let shown = if m.key == me { humanity_core::i18n::aside(&shown, t("orgs.you")) } else { shown };
                crate::gui::widgets::emoji::label(ui, RichText::new(&shown).color(theme.text_primary()).strong());
                ui.label(RichText::new(role.as_deref().map(|r| role_word(st, r)).unwrap_or_default()).color(theme.text_secondary()));
                ui.label(RichText::new(short_did(did)).size(theme.font_size_small).color(theme.text_muted()));
            });
            let their_rank = st.role(&m.role).map(|r| r.rank).unwrap_or(0);
            if m.key != me && their_rank < my_rank && m.role != org::OWNER {
                ui.horizontal_wrapped(|ui| {
                    if st.can(me, org::perm::ASSIGN) {
                        for r in &lower_roles {
                            if r.id != m.role && widgets::Button::secondary(&role_word(st, &r.id)).hint("orgs.change_role_hint").show(ui, theme) {
                                *todo = Some(Act::Assign { who: m.key.clone(), role: r.id.clone() });
                            }
                        }
                    }
                    if st.can(me, org::perm::REMOVE) && widgets::Button::danger(t("orgs.remove")).hint("orgs.remove_hint").show(ui, theme) {
                        *todo = Some(Act::Remove { who: m.key.clone() });
                    }
                });
            }
            // D4 (v16, the restored install): my pass for this member again, in its own note at once.
            if m.key != me {
                ui.horizontal_wrapped(|ui| door_ui::send_again(ui, theme, page, &st.org_id, &hex::encode(&m.key)));
            }
        });
    }
    door_ui::draw_unreached(ui, theme, st, &view.named, page);
    if view.private > 0 {
        ui.label(RichText::new(tn("orgs.private_count", view.private as i64, &[])).color(theme.text_muted()));
    }
    ui.add_space(theme.spacing_sm);
    widgets::body_hint(ui, theme, t("orgs.privacy_note"));
}

fn draw_invite(ui: &mut egui::Ui, theme: &Theme, st: &OrgState, me: &[u8], page: &mut OrgsPage, todo: &mut Option<Act>) {
    if !st.can(me, org::perm::INVITE) {
        ui.label(RichText::new(t("orgs.invite_needs")).color(theme.text_muted()));
        return;
    }
    let my_rank = st.rank_of(me).unwrap_or(0);
    widgets::card(ui, theme, |ui| {
        widgets::form_row(ui, theme, t("orgs.invite_key"), |ui| {
            ui.add(egui::TextEdit::singleline(&mut page.invite_key).desired_width(320.0)).hint("orgs.invite_key_hint");
        });
        widgets::form_row(ui, theme, t("orgs.invite_role"), |ui| {
            ui.horizontal_wrapped(|ui| {
                for r in st.roles.iter().filter(|r| r.rank < my_rank) {
                    if widgets::Button::secondary(&role_word(st, &r.id)).active(page.invite_role == r.id).hint("orgs.invite_role_hint").show(ui, theme) {
                        page.invite_role = r.id.clone();
                    }
                }
            });
        });
        widgets::form_row(ui, theme, t("orgs.invite_days"), |ui| {
            ui.add(egui::DragValue::new(&mut page.invite_days).range(1..=60)).hint("orgs.invite_days_hint");
        });
    });
    let key = hex::decode(page.invite_key.trim()).ok().filter(|k| k.len() == humanity_protocol::pq_crypto::DILITHIUM_PK_LEN);
    if !page.invite_key.trim().is_empty() && key.is_none() {
        ui.label(RichText::new(t("orgs.invite_key_bad")).color(theme.warning()));
    }
    ui.add_enabled_ui(key.is_some(), |ui| {
        if widgets::Button::primary(t("orgs.invite_submit")).hint("orgs.invite_submit_hint").show(ui, theme) {
            if let Some(who) = key.clone() {
                *todo = Some(Act::Invite { who, role: page.invite_role.clone(), until: now_ms() + u64::from(page.invite_days) * 86_400_000 });
            }
        }
    });
    ui.add_space(theme.spacing_md);
    widgets::subsection_label(ui, theme, t("orgs.open_invites"));
    let open = st.open_invites(now_ms());
    if open.is_empty() {
        ui.label(RichText::new(t("orgs.no_open_invites")).color(theme.text_muted()));
    }
    for inv in open {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("{}  {}  {}", short_did(&inv.who_did), role_word(st, &inv.role), when(inv.until))).color(theme.text_secondary()));
            if widgets::Button::secondary(t("orgs.copy")).hint("orgs.copy_hint").show(ui, theme) {
                let objects = page.store.as_ref().map(|s| s.objects(&st.org_id).to_vec()).unwrap_or_default();
                if let Some(text) = st.invite_bundle(&objects, &inv.id) {
                    ui.ctx().copy_text(text);
                    page.status = t("orgs.copied").to_string();
                }
            }
            if widgets::Button::danger(t("orgs.withdraw")).hint("orgs.withdraw_hint").show(ui, theme) {
                *todo = Some(Act::Withdraw { invite: inv.id.clone() });
            }
        });
    }
}

fn draw_roles(ui: &mut egui::Ui, theme: &Theme, st: &OrgState, me: &[u8], page: &mut OrgsPage, todo: &mut Option<Act>) {
    widgets::body_hint(ui, theme, t("orgs.roles_intro"));
    let my_rank = st.rank_of(me).unwrap_or(0);
    let mut roles = st.roles.clone();
    roles.sort_by(|a, b| b.rank.cmp(&a.rank));
    for r in &roles {
        widgets::card(ui, theme, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(role_word(st, &r.id)).color(theme.text_primary()).strong());
                ui.label(RichText::new(tf("orgs.rank", &[("n", &r.rank)])).size(theme.font_size_small).color(theme.text_muted()));
                if !r.is_built_in() && r.rank < my_rank && st.can(me, org::perm::DEFINE) && widgets::Button::danger(t("orgs.role_drop")).hint("orgs.role_drop_hint").show(ui, theme) {
                    *todo = Some(Act::RoleDrop { role: r.id.clone() });
                }
            });
            if r.perms.is_empty() {
                ui.label(RichText::new(t("orgs.no_perms")).size(theme.font_size_small).color(theme.text_muted()));
            }
            for p in &r.perms {
                ui.label(RichText::new(perm_word(p)).size(theme.font_size_small).color(theme.text_secondary()));
            }
        });
    }
    ui.add_space(theme.spacing_md);
    widgets::subsection_label(ui, theme, t("orgs.new_role"));
    if !st.can(me, org::perm::DEFINE) {
        ui.label(RichText::new(t("orgs.role_needs")).color(theme.text_muted()));
        return;
    }
    let my_perms: Vec<String> = st.member(me).and_then(|m| st.role(&m.role)).map(|r| r.perms.clone()).unwrap_or_default();
    widgets::card(ui, theme, |ui| {
        widgets::form_row(ui, theme, t("orgs.role_name"), |ui| {
            widgets::emoji::text_box::show(egui::TextEdit::singleline(&mut page.role_name).desired_width(240.0).char_limit(org::ROLE_NAME_MAX).layouter(&mut widgets::emoji::text_box::one_line), ui).response.response.hint("orgs.role_name_hint");
        });
        widgets::form_row(ui, theme, t("orgs.role_rank"), |ui| {
            ui.add(egui::DragValue::new(&mut page.role_rank).range(0..=my_rank.saturating_sub(1))).hint("orgs.role_rank_hint");
        });
        for p in &my_perms {
            let mut on = page.role_perms.contains(p);
            if ui.checkbox(&mut on, perm_word(p)).hint("orgs.role_perm_hint").changed() {
                if on {
                    page.role_perms.insert(p.clone());
                } else {
                    page.role_perms.remove(p);
                }
            }
        }
    });
    let id = role_id_from(&page.role_name);
    ui.add_enabled_ui(!id.is_empty() && !org::is_built_in(&id), |ui| {
        if widgets::Button::primary(t("orgs.role_submit")).hint("orgs.role_submit_hint").show(ui, theme) {
            let perms: Vec<String> = my_perms.iter().filter(|p| page.role_perms.contains(*p)).cloned().collect();
            *todo = Some(Act::RoleSet { role: Role { id, name: page.role_name.trim().to_string(), rank: page.role_rank.min(my_rank.saturating_sub(1)), perms } });
            page.role_name.clear();
            page.role_perms.clear();
        }
    });
}

/// A role id from its name: lowercase letters and digits, the rest as `_`, at most 32.
pub fn role_id_from(name: &str) -> String {
    let mut id: String = name.trim().to_lowercase().chars().map(|c| if c.is_ascii_lowercase() || c.is_ascii_digit() { c } else { '_' }).collect();
    id.truncate(org::ROLE_ID_MAX);
    if id.trim_matches('_').is_empty() {
        String::new()
    } else {
        id
    }
}

fn draw_log(ui: &mut egui::Ui, theme: &Theme, st: &OrgState, me: &[u8]) {
    let Ok(lines) = st.audit_log_for(me) else {
        ui.label(RichText::new(t("orgs.refused_read.log_not_a_member")).color(theme.text_muted()));
        return;
    };
    widgets::body_hint(ui, theme, t("orgs.log_intro"));
    for (line, actor, subject) in lines.iter().take(500) {
        let colour = if line.refused.is_some() { theme.text_muted() } else { theme.text_secondary() };
        ui.label(RichText::new(log_words(st, line, actor, subject.as_ref())).size(theme.font_size_small).color(colour));
    }
}

fn draw_settings(ui: &mut egui::Ui, theme: &Theme, st: &OrgState, me: &[u8], page: &mut OrgsPage, todo: &mut Option<Act>) {
    // Rung 3c (section 8c.1): how much of the log's cap is used, shown to every member so a group
    // sees it coming (events and announcements share the 10,000 with membership).
    let thousands = crate::gui::model_view::load::thousands;
    let used = tf("orgs.changes_used", &[("used", &thousands(st.changes_used())), ("max", &thousands(org::MAX_ENTRIES))]);
    ui.label(RichText::new(used).color(theme.text_secondary())).hint("orgs.changes_used_hint");
    if !st.can(me, org::perm::SETTINGS) {
        ui.label(RichText::new(t("orgs.settings_needs")).color(theme.text_muted()));
        return;
    }
    widgets::card(ui, theme, |ui| {
        widgets::form_row(ui, theme, t("orgs.name"), |ui| {
            widgets::emoji::text_box::show(egui::TextEdit::singleline(&mut page.set_name).desired_width(320.0).char_limit(org::NAME_MAX).layouter(&mut widgets::emoji::text_box::one_line), ui).response.response.hint("orgs.name_hint");
        });
        widgets::form_row(ui, theme, t("orgs.about"), |ui| {
            widgets::emoji::text_box::show(egui::TextEdit::multiline(&mut page.set_about).desired_width(320.0).desired_rows(3).char_limit(org::ABOUT_MAX).layouter(&mut widgets::emoji::text_box::lines), ui).response.response.hint("orgs.about_hint");
        });
        directory_choice(ui, theme, &mut page.set_directory);
    });
    let changed = page.set_name.trim() != st.name || page.set_about != st.about || page.set_directory != st.directory;
    ui.add_enabled_ui(changed && !page.set_name.trim().is_empty(), |ui| {
        if widgets::Button::primary(t("orgs.settings_submit")).hint("orgs.settings_submit_hint").show(ui, theme) {
            page.set_name_was = page.set_name.clone();
            page.set_about_was = page.set_about.clone();
            *todo = Some(Act::Settings {
                name: (page.set_name.trim() != st.name).then(|| page.set_name.trim().to_string()),
                about: (page.set_about != st.about).then(|| page.set_about.clone()),
                directory: (page.set_directory != st.directory).then_some(page.set_directory),
            });
        }
    });
}

fn draw_me(ui: &mut egui::Ui, theme: &Theme, st: &OrgState, me: &[u8], page: &mut OrgsPage, todo: &mut Option<Act>) {
    let Some(m) = st.member(me) else {
        ui.label(RichText::new(t("orgs.not_member")).color(theme.text_muted()));
        forget_button(ui, theme, st, page);
        return;
    };
    widgets::card(ui, theme, |ui| {
        widgets::form_row(ui, theme, t("orgs.me_name"), |ui| {
            widgets::emoji::text_box::show(egui::TextEdit::singleline(&mut page.my_name).desired_width(240.0).char_limit(org::LISTING_NAME_MAX).layouter(&mut widgets::emoji::text_box::one_line), ui).response.response.hint("orgs.me_name_hint");
        });
        widgets::form_row(ui, theme, t("orgs.me_level"), |ui| {
            ui.vertical(|ui| {
                ui.radio_value(&mut page.my_level, Listing::Members, t("orgs.listing.members")).hint("orgs.listing.members_hint");
                ui.radio_value(&mut page.my_level, Listing::Organisers, t("orgs.listing.organisers")).hint("orgs.listing.organisers_hint");
            });
        });
    });
    if widgets::Button::primary(t("orgs.me_submit")).hint("orgs.me_submit_hint").show(ui, theme) {
        *todo = Some(Act::Listing { name: page.my_name.trim().to_string(), level: page.my_level });
    }
    door_ui::draw_door(ui, theme, st, me, page);
    ui.add_space(theme.spacing_md);
    if m.role == org::OWNER {
        ui.label(RichText::new(t("orgs.leave_owner")).size(theme.font_size_small).color(theme.text_muted()));
    } else if widgets::Button::danger(t("orgs.leave")).hint("orgs.leave_hint").show(ui, theme) {
        *todo = Some(Act::Leave);
    }
    ui.add_space(theme.spacing_md);
    draw_handover(ui, theme, st, me, page, todo);
}

/// How delivery stands for this organisation (rung 2): how changes travel, what waits to go, which
/// members the server could not reach (their "who can reach me"), and what waits for an earlier
/// change.
fn draw_delivery(ui: &mut egui::Ui, theme: &Theme, st: &OrgState, page: &OrgsPage) {
    ui.label(RichText::new(t("orgs.mail.how")).size(theme.font_size_small).color(theme.text_muted()));
    let waiting = page.waiting_for(&st.org_id);
    if waiting > 0 {
        ui.label(RichText::new(tn("orgs.mail.waiting", waiting as i64, &[])).size(theme.font_size_small).color(theme.text_secondary()));
    }
    let names: Vec<String> = page
        .mail
        .unreachable
        .iter()
        .filter(|(o, _)| *o == st.org_id)
        .filter_map(|(_, k)| hex::decode(k).ok())
        .map(|k| shown_word(&Shown::Named { did: humanity_protocol::did::did_for_pubkey(&k), name: st.member(&k).and_then(|m| m.name.clone()), role: None }))
        .collect();
    if !names.is_empty() {
        ui.label(RichText::new(tf("orgs.mail.unreachable", &[("names", &names.join(t("common.list_separator")))])).size(theme.font_size_small).color(theme.warning()));
    }
    if st.held > 0 {
        ui.label(RichText::new(tn("orgs.held", st.held as i64, &[])).size(theme.font_size_small).color(theme.text_muted()));
    }
}

/// Handing the organisation on (rung 2): the owner offers it to a member, the member it names
/// takes it here, and the owner's role moves only with both signatures.
fn draw_handover(ui: &mut egui::Ui, theme: &Theme, st: &OrgState, me: &[u8], page: &mut OrgsPage, todo: &mut Option<Act>) {
    let now = now_ms();
    let open = st.open_transfer(now).cloned();
    let name_of = |key: &[u8]| shown_word(&Shown::Named { did: humanity_protocol::did::did_for_pubkey(key), name: st.member(key).and_then(|m| m.name.clone()), role: None });
    if let Some(tr) = open.as_ref().filter(|tr| tr.who == me) {
        widgets::card(ui, theme, |ui| {
            crate::gui::widgets::emoji::label(ui, RichText::new(tf("orgs.handover.offered_you", &[("who", &name_of(&tr.by)), ("when", &when(tr.until))])).color(theme.text_primary()));
            if widgets::Button::primary(t("orgs.handover.take")).hint("orgs.handover.take_hint").show(ui, theme) {
                *todo = Some(Act::AcceptTransfer { transfer: tr.id.clone() });
            }
        });
        return;
    }
    if st.member(me).map(|m| m.role.as_str()) != Some(org::OWNER) {
        return;
    }
    ui.label(RichText::new(t("orgs.handover.title")).size(theme.font_size_heading).color(theme.accent()));
    widgets::body_hint(ui, theme, t("orgs.handover.intro"));
    if let Some(tr) = open {
        crate::gui::widgets::emoji::label(ui, RichText::new(tf("orgs.handover.offered", &[("who", &name_of(&tr.who)), ("when", &when(tr.until))])).color(theme.text_secondary()));
        if widgets::Button::secondary(t("orgs.handover.withdraw")).hint("orgs.handover.withdraw_hint").show(ui, theme) {
            *todo = Some(Act::Withdraw { invite: tr.id });
        }
        return;
    }
    let others: Vec<(String, String)> = st.members.values().filter(|m| m.key != me).map(|m| (hex::encode(&m.key), name_of(&m.key))).collect();
    widgets::form_row(ui, theme, t("orgs.handover.member"), |ui| {
        let chosen = others.iter().find(|(k, _)| *k == page.handover_to).map(|(_, n)| n.clone()).unwrap_or_else(|| t("orgs.handover.pick").to_string());
        egui::ComboBox::from_id_salt("orgs_handover_to")
            .selected_text(chosen)
            .show_ui(ui, |ui| {
                for (k, n) in &others {
                    ui.selectable_value(&mut page.handover_to, k.clone(), n).hint("orgs.handover.member_hint");
                }
            })
            .response
            .hint("orgs.handover.member_hint");
    });
    let picked = hex::decode(&page.handover_to).ok().filter(|k| st.member(k).is_some() && k.as_slice() != me);
    ui.add_enabled_ui(picked.is_some(), |ui| {
        if widgets::Button::primary(t("orgs.handover.offer")).hint("orgs.handover.offer_hint").show(ui, theme) {
            if let Some(who) = picked.clone() {
                *todo = Some(Act::Transfer { who, until: now + 7 * 86_400_000 });
                page.handover_to.clear();
            }
        }
    });
}

fn forget_button(ui: &mut egui::Ui, theme: &Theme, st: &OrgState, page: &mut OrgsPage) {
    if widgets::Button::danger(t("orgs.forget")).hint("orgs.forget_hint").show(ui, theme) {
        if let Some(s) = page.store.as_mut() {
            s.forget(&st.org_id);
        }
        page.folded.remove(&st.org_id);
        page.selected = None;
        page.view = View::List;
    }
}

#[path = "orgs_door.rs"]
mod door_ui;

#[path = "orgs_coming_up.rs"]
mod coming_up;
#[path = "orgs_latest.rs"]
mod latest;

#[cfg(test)]
#[path = "orgs_tests.rs"]
mod tests;
