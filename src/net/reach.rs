//! "Who can reach me" (step B, docs/design/blocking-and-safe-mode.md section 10c): the native
//! client's model, with no socket and no GUI, so every rule here has a unit test.
//!
//! The relay enforces who may reach a person; this file is what the client needs to agree with
//! it: the four kinds of contact the relay checks today (message, voice message, call, give) and who sees the
//! person's name in the shared world (2026-12-25, docs/design/names-in-the-world.md), the five audiences each can be set to, the safe defaults, the `reach_set` / `reach_settings` frames,
//! the "show as a request" rule the client applies to any DM that its own settings would have
//! refused (so a modified sender gains nothing by skipping the contact-request flag), and the
//! contact request itself: an ordinary signed sealed DM whose text is a control marker carrying
//! the requester's name and the pass they give the recipient (10c, amended in review).
//!
//! The kinds and audiences are protocol words fixed by the relay (10c, "exact names"), signed
//! into nothing and compared by string, so they live here as a closed set rather than in a data
//! file: adding one is a protocol change on three programs, never a content edit.

use humanity_core::i18n::{list_and, t, t_dyn, tf};
use serde::{Deserialize, Serialize};

use super::dm_store::SentPass;

/// A kind of contact the relay checks against the recipient's settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReachKind {
    /// `dm_put`: a sealed direct message (and every control message, which rides one).
    Message,
    /// `dm_put` with `voice_message: true`: a sealed direct message carrying a recorded voice
    /// message (2026-12-08, docs/design/voice-messages.md).
    VoiceMessage,
    /// `voice_call` rings and the call's signals.
    Call,
    /// Somebody near, in the game, holding a thing out by hand.
    Give,
    /// Not a way in, but asked and kept like one: seeing the person's name in the shared world.
    Name,
}

impl ReachKind {
    /// In the order the Safety page lists them.
    pub const ALL: [ReachKind; 5] = [ReachKind::Message, ReachKind::VoiceMessage, ReachKind::Call, ReachKind::Give, ReachKind::Name];

    /// May it be set to `audience`? A name is for nobody, for friends or for everybody: a friend goes by one name.
    pub fn takes(self, audience: Audience) -> bool {
        self != ReachKind::Name || matches!(audience, Audience::Nobody | Audience::Friends | Audience::Anyone)
    }

    /// The kinds that have a tick beside each friend in "People I choose" (10c-ii). A voice message
    /// has none of its own: it travels with the Message tick (`MESSAGE_TICK_WORDS`), so a friend
    /// ticked for Message may also send voice messages to a row set to People I choose.
    pub const TICKS: [ReachKind; 3] = [ReachKind::Message, ReachKind::Call, ReachKind::Give];

    /// The word the relay uses (`reach_set`, `reach_settings`, `reach_refused`), which is also
    /// the word a friendship pass's `may` uses for the same kind.
    pub fn wire(self) -> &'static str {
        match self {
            ReachKind::Message => "message",
            ReachKind::VoiceMessage => "voice_message",
            ReachKind::Call => "call",
            ReachKind::Give => "give",
            ReachKind::Name => "name",
        }
    }

    pub fn from_wire(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.wire() == word)
    }

    /// The row's name on the Safety page (`reach.kind.*` in en.json).
    pub fn label(self) -> &'static str {
        match self {
            ReachKind::Message => t("reach.kind.message"),
            ReachKind::VoiceMessage => t("reach.kind.voice_message"),
            ReachKind::Call => t("reach.kind.call"),
            ReachKind::Give => t("reach.kind.give"),
            ReachKind::Name => t("reach.kind.name"),
        }
    }

    /// The tick's name beside each friend in "People I choose" (10c-ii): one thing they may do. A
    /// voice message is under the Message tick (`TICKS`), and the name has none.
    pub fn tick_label(self) -> &'static str {
        match self {
            ReachKind::Message | ReachKind::VoiceMessage => t("reach.tick.message"),
            ReachKind::Call => t("reach.tick.call"),
            ReachKind::Give => t("reach.tick.give"),
            ReachKind::Name => "",
        }
    }
}

/// Who gets through for one kind of contact, narrowest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Audience {
    /// No one.
    Nobody,
    /// Holders of a valid pass from me whose `may` includes this kind.
    Chosen,
    /// Holders of any valid pass from me.
    Friends,
    /// Friends, plus people who share a P2P group with me.
    Groups,
    /// Everyone (strangers still spend the relay's daily knock budget).
    Anyone,
}

impl Audience {
    /// Narrowest first: the order the Safety page offers them in.
    pub const ALL: [Audience; 5] = [Audience::Nobody, Audience::Chosen, Audience::Friends, Audience::Groups, Audience::Anyone];

    pub fn wire(self) -> &'static str {
        match self {
            Audience::Nobody => "nobody",
            Audience::Chosen => "chosen",
            Audience::Friends => "friends",
            Audience::Groups => "groups",
            Audience::Anyone => "anyone",
        }
    }

    pub fn from_wire(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.wire() == word)
    }

    /// The plain words 10c gives for each audience (`reach.audience.*`).
    pub fn label(self) -> &'static str {
        match self {
            Audience::Nobody => t("reach.audience.nobody"),
            Audience::Chosen => t("reach.audience.chosen"),
            Audience::Friends => t("reach.audience.friends"),
            Audience::Groups => t("reach.audience.groups"),
            Audience::Anyone => t("reach.audience.anyone"),
        }
    }

    /// The one line under a row saying what this choice means for that kind of contact:
    /// `reach.meaning.<kind>.<audience>` in en.json, by the two wire words (every pair has one,
    /// `every_kind_and_audience_has_its_sentence`). The three "People I choose" lines name the
    /// list the ticks are on (10c-ii), and the voice message's names the Message tick that
    /// carries it (`MESSAGE_TICK_WORDS`). Under "People I choose" a contact request still gets
    /// through for messages (the relay refuses one only under "Nobody"). The web client says the
    /// same words (web/shared/reach.js `reachExplain`; scripts/tests/reach-web.test.js reads
    /// them out of en.json).
    pub fn meaning(self, kind: ReachKind) -> &'static str {
        t_dyn(&format!("reach.meaning.{}.{}", kind.wire(), self.wire()))
    }
}

/// One person's audiences on one server: what the relay last said (`reach_settings`), or the
/// safe defaults when it has said nothing yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReachSettings {
    pub message: Audience,
    /// Voice messages (2026-12-08). Read as the safe default from a DM store written before the
    /// row existed, which is the default's meaning anyway (the server sends the real word with its
    /// next `reach_settings`); without it such a store would not open at all.
    #[serde(default = "voice_message_default")]
    pub voice_message: Audience,
    pub call: Audience,
    pub give: Audience,
    /// The name in the shared world (2026-12-25): read from an older DM store as the voice messages are.
    #[serde(default = "name_default")]
    pub name: Audience,
}

/// The safe default for voice messages: from friends (10a, the operator's answer).
fn voice_message_default() -> Audience {
    Audience::Friends
}

/// The safe default for the name in the shared world: friends see it (the operator, 2026-12-23: "people can be anonymous by default").
fn name_default() -> Audience {
    Audience::Friends
}

impl Default for ReachSettings {
    /// The safe defaults (10c): messages and gifts from friends, who also see the name, calls only from people the
    /// person chooses, an empty list until they add someone.
    fn default() -> Self {
        Self { message: Audience::Friends, voice_message: voice_message_default(), call: Audience::Chosen, give: Audience::Friends, name: name_default() }
    }
}

impl ReachSettings {
    pub fn get(&self, kind: ReachKind) -> Audience {
        match kind {
            ReachKind::Message => self.message,
            ReachKind::VoiceMessage => self.voice_message,
            ReachKind::Call => self.call,
            ReachKind::Give => self.give,
            ReachKind::Name => self.name,
        }
    }

    pub fn set(&mut self, kind: ReachKind, audience: Audience) {
        match kind {
            ReachKind::Message => self.message = audience,
            ReachKind::VoiceMessage => self.voice_message = audience,
            ReachKind::Call => self.call = audience,
            ReachKind::Give => self.give = audience,
            ReachKind::Name => self.name = audience,
        }
    }

    /// Read the relay's `{"type":"reach_settings","settings":{...}}`. The relay fills in all
    /// five kinds; a frame missing one, or carrying a word this client does not know, is not
    /// read at all (None), so the page never shows a guess as though the server had said it.
    pub fn from_frame(frame: &serde_json::Value) -> Option<Self> {
        let settings = frame.get("settings")?;
        let read = |kind: ReachKind| settings.get(kind.wire()).and_then(|v| v.as_str()).and_then(Audience::from_wire);
        Some(Self {
            message: read(ReachKind::Message)?,
            voice_message: read(ReachKind::VoiceMessage)?,
            call: read(ReachKind::Call)?,
            give: read(ReachKind::Give)?,
            name: read(ReachKind::Name)?,
        })
    }

    /// The `reach_set` frame asking the relay to make `changes` (any subset of kinds).
    pub fn reach_set_frame(changes: &[(ReachKind, Audience)]) -> serde_json::Value {
        let mut settings = serde_json::Map::new();
        for (kind, audience) in changes {
            settings.insert(kind.wire().to_string(), serde_json::Value::String(audience.wire().to_string()));
        }
        serde_json::json!({ "type": "reach_set", "settings": settings })
    }
}

/// What this client knows about someone, for deciding whether its own settings let them reach
/// it: the same facts the relay checks (10c's audience table), seen from this side.
#[derive(Debug, Clone, Copy)]
pub struct Relation<'a> {
    /// The person is us (the self-copy of our own message): always let through.
    pub is_me: bool,
    /// The passes we gave them that still stand (none: they are not a friend at the relay).
    pub passes: &'a [SentPass],
    /// They share a P2P group with us.
    pub shares_group: bool,
}

/// Would `audience` let this person reach us with `kind`? The relay's rule, applied by the
/// client to what actually arrives.
pub fn admits(audience: Audience, kind: ReachKind, rel: &Relation) -> bool {
    if rel.is_me {
        return true;
    }
    let holds_pass = !rel.passes.is_empty();
    let pass_allows = rel.passes.iter().any(|p| p.may.split(',').any(|k| k == kind.wire()));
    match audience {
        Audience::Nobody => false,
        Audience::Chosen => pass_allows,
        Audience::Friends => holds_pass,
        Audience::Groups => holds_pass || rel.shares_group,
        Audience::Anyone => true,
    }
}

/// THE "show as a request" rule (10c): a DM from someone our own message setting would refuse
/// is shown as a contact request, the sender's name only and never its text, whatever path it
/// arrived by. A relay that let it through (an older one, a misconfigured one) or a sender that
/// skipped the contact-request flag gains nothing.
pub fn shows_as_request(settings: &ReachSettings, rel: &Relation) -> bool {
    !admits(settings.message, ReachKind::Message, rel)
}

// ── Contact requests ────────────────────────────────────────────────────────

/// The control marker a contact request's DM text starts with (10c, amended in review). The JSON
/// `{"name":...,"pass":...}` follows it directly. Must match the web client.
pub const CONTACT_REQUEST_MARKER: &str = "[[hum:contact-request:v1]]";

/// The text of a contact request DM: the marker, then `{"name":"<my registered name>","pass":
/// "<my v2 pass for the recipient, as its JSON string>"}`. The DM around it is an ordinary signed
/// sealed v2 DM, so the recipient knows who sent it from the signature, not from `name`. The pass
/// is the requester's consent to hear back: the accepter's reply carries it past the requester's
/// own gate, which is what lets two people on the safe defaults become friends at all.
pub fn contact_request_text(name: &str, pass: &str) -> String {
    format!("{CONTACT_REQUEST_MARKER}{}", serde_json::json!({ "name": name, "pass": pass }))
}

/// Read a contact request's text: the claimed name and the pass, or None when the text is not a
/// contact request (or its JSON is not the right shape). The pass is NOT checked here; that needs
/// the server, the signed sender and us (engine/reach.rs `contact_request_in`).
pub fn parse_contact_request_text(text: &str) -> Option<(String, String)> {
    let json = text.strip_prefix(CONTACT_REQUEST_MARKER)?;
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let pass = v.get("pass").and_then(|x| x.as_str())?.to_string();
    Some((name, pass))
}

/// One entry of the Requests list: a contact request (whose pass checked out), or a DM our own
/// settings would have refused (10c). Kept in the encrypted DM store, per server, until Accept or
/// Ignore. Who it is comes from the DM's signature; its name is the one the member list holds for
/// that key, never the name the request claimed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactRequest {
    /// The sender's identity key (checked by the DM's signature). Also the entry's id.
    pub key: String,
    /// When it was written (the signed DM time, ms).
    #[serde(default)]
    pub ts: u64,
    /// The pass the requester gave us (empty for a refused DM, which carries none). Kept here,
    /// not with the passes we hold, until Accept: Ignore then leaves nothing behind.
    #[serde(default)]
    pub pass: String,
}

// ── "People I choose": a tick per friend (10c-ii, 2026-10-10) ───────────────

/// The words a pass carries when its Message tick is on: an invitation and a voice message are
/// forms of messaging, so they travel together with it (10c-ii). The relay enforces `message` and
/// (since 2026-12-08) `voice_message`; `invite` stays in the pass for when it is enforced as well.
pub const MESSAGE_TICK_WORDS: [&str; 3] = ["message", "invite", "voice_message"];

/// The one word a pass carries when all three ticks are off. See [`intended_may`] for why.
pub const NO_TICKS_WORD: &str = "invite";

/// One friend's ticks in Settings > Safety's "People I choose" (10c-ii): which kinds of contact
/// the pass I give them allows. They count only for a row set to "People I choose"; under
/// "Friends" every friend gets through whatever is ticked. Kept per friend in the DM store (per
/// server, encrypted); a friend with no saved choice has the defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendTicks {
    pub message: bool,
    pub call: bool,
    pub give: bool,
}

impl Default for FriendTicks {
    /// Message and Give ticked, Call not: the same as a new friend's pass (step A), so a friend
    /// nobody has chosen anything for holds exactly the pass they were first given.
    fn default() -> Self {
        Self { message: true, call: false, give: true }
    }
}

impl FriendTicks {
    /// Nothing ticked: how "People I choose" draws a friend whose choice another of the person's
    /// devices made and this one has not heard yet (10n N6).
    pub const NONE: FriendTicks = FriendTicks { message: false, call: false, give: false };

    /// A voice message reads and sets the Message tick, which carries it (`ReachKind::TICKS`); the name has none.
    pub fn get(&self, kind: ReachKind) -> bool {
        match kind {
            ReachKind::Message | ReachKind::VoiceMessage => self.message,
            ReachKind::Call => self.call,
            ReachKind::Give => self.give,
            ReachKind::Name => false,
        }
    }

    pub fn set(&mut self, kind: ReachKind, on: bool) {
        match kind {
            ReachKind::Message | ReachKind::VoiceMessage => self.message = on,
            ReachKind::Call => self.call = on,
            ReachKind::Give => self.give = on,
            ReachKind::Name => {}
        }
    }

    /// The ticks a `may` (canonical or not) stands for: how the Safety page draws the choice kept
    /// for a friend (10n: a `may` with its time, net/dm_store.rs `choices`).
    pub fn from_may(may: &str) -> Self {
        Self { message: may_names(may, ReachKind::Message), call: may_names(may, ReachKind::Call), give: may_names(may, ReachKind::Give) }
    }
}

/// Does a pass's `may` name this kind?
fn may_names(may: &str, kind: ReachKind) -> bool {
    may.split(',').any(|k| k == kind.wire())
}

/// The kinds a pass to a friend should allow, from the person's ticks for them (10c-ii):
/// `message`, `invite` and `voice_message` with Message, `give` with Give, `call` with Call.
pub fn intended_may(ticks: FriendTicks) -> Vec<&'static str> {
    let mut words: Vec<&'static str> = Vec::new();
    if ticks.message {
        words.extend(MESSAGE_TICK_WORDS);
    }
    if ticks.give {
        words.push(ReachKind::Give.wire());
    }
    if ticks.call {
        words.push(ReachKind::Call.wire());
    }
    if words.is_empty() {
        // All three unticked. The pass format refuses an empty `may` (`FriendMay::from_words` in
        // relay/core/pq_crypto.rs), so the pass carries `invite` alone, which gives nothing the
        // relay enforces today. Unticking everything does not end the friendship: it is still a
        // mutual follow, and a row set to "Friends" lets them through, which needs them to hold
        // a pass. So the pass stays, allowing nothing a "People I choose" row checks.
        words.push(NO_TICKS_WORD);
    }
    words
}

/// The canonical `may` (sorted, comma-joined) of [`intended_may`], as passes carry it.
pub fn intended_may_wire(ticks: FriendTicks) -> String {
    humanity_protocol::pq_crypto::FriendMay::from_words(intended_may(ticks)).map(|m| m.wire()).unwrap_or_default()
}

/// Does a pass allowing `may` let its holder through for a kind the relay checks today that
/// `want` does not? That is, would replacing it with a `want` pass TAKE something away? Only the
/// kinds the relay enforces count: going from the all-unticked pass (`invite` alone) to one with
/// Give ticked drops `invite` on the wire, but takes nothing away anyone can feel, and must not
/// withdraw the friend's only pass while the new one waits to go out (engine/dm.rs `follow_choice`).
pub fn grants_beyond(may: &str, want: &str) -> bool {
    ReachKind::ALL.into_iter().any(|k| may_names(may, k) && !may_names(want, k))
}

/// The line above the "People I choose" list saying when its ticks count (10c-ii).
pub fn chosen_ticks_note() -> &'static str {
    t("reach.chosen_ticks_note")
}

/// For the rows NOT set to "People I choose" that share `audience`: "{rows} are set to Friends,
/// so every friend gets through for those." Word for word as the web client says it
/// (web/shared/reach.js `REACH_THROUGH`). One whole sentence per audience, so a language that
/// puts the audience or the verb elsewhere can.
fn others_line(audience: Audience, rows: &str) -> String {
    let key = match audience {
        Audience::Nobody => "reach.others.nobody",
        // Not reached: a row on "People I choose" is named in the "In use now" list instead.
        Audience::Chosen => "reach.others.chosen",
        Audience::Friends => "reach.others.friends",
        Audience::Groups => "reach.others.groups",
        Audience::Anyone => "reach.others.anyone",
    };
    tf(key, &[("rows", &rows)])
}

/// The line directly under [`chosen_ticks_note`] on the Safety page (10c-ii), both above the
/// list: which rows use the ticks now, and for each other row who gets through instead, built
/// from the person's settings. For example "In use now: Calls. Messages and Gifts are set to
/// Friends, so every friend gets through for those." The other rows are grouped by audience in
/// the page's row order (Messages, Voice messages, Calls, Gifts), one sentence each; the name in the world,
/// which no tick is about, is left out. The row names are plural
/// nouns, so "are" and "those" fit even a single row. Word for word as the web client builds it
/// (web/shared/reach.js `reachTicksInUse`), so both apps say the same thing.
pub fn chosen_in_use_line(settings: &ReachSettings) -> String {
    let ways = || ReachKind::ALL.into_iter().filter(|k| k.takes(Audience::Chosen));
    let chosen: Vec<&str> = ways().filter(|k| settings.get(*k) == Audience::Chosen).map(ReachKind::label).collect();
    if chosen.is_empty() {
        return t("reach.chosen_ticks_unused").to_string();
    }
    let mut line = tf("reach.in_use", &[("rows", &list_and(&chosen))]);
    // The other rows' audiences, each once, in the order the rows first show it.
    let mut audiences: Vec<Audience> = Vec::new();
    for kind in ways() {
        let a = settings.get(kind);
        if a != Audience::Chosen && !audiences.contains(&a) {
            audiences.push(a);
        }
    }
    for audience in audiences {
        let rows: Vec<&str> = ways().filter(|k| settings.get(*k) == audience).map(ReachKind::label).collect();
        humanity_core::i18n::add_sentence(&mut line, &others_line(audience, &list_and(&rows)));
    }
    line
}

/// Where a refused message to someone stands, for the notice in our conversation with them. The
/// notice has no button since 2026-12-20: the contact request goes by itself when the person's own
/// Follow or message is refused (engine/reach.rs `ask_by_itself`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Their gate refused a message and no contact request has gone: the notice says the next
    /// message written to them sends one.
    Refused,
    /// We sent them a contact request (by itself after a refusal, or the card's Add).
    RequestSent,
    /// Our contact request was refused too, which only "Nobody" does (the relay marks it
    /// `request: true`, 2026-10-10): the notice says so and no request goes to them again.
    NotTakingRequests,
    /// Their voice-message setting refused a voice message (2026-12-08): the notice says so and
    /// points at typing instead, with no contact request (their message setting may well take us).
    VoiceRefused,
}

/// The notice's words when `name` is not taking contact requests (the web chat says the same).
pub fn not_taking_requests(name: &str) -> String {
    humanity_core::i18n::tf("chat.reach.not_taking_requests", &[("name", &name)])
}

/// The Safety page's state that lives only in this run: what we asked the relay for and are
/// waiting to hear back about, and which people refused our messages (for the notice in their
/// conversation). Reset with the other per-server transients on a server switch.
#[derive(Debug, Default)]
pub struct ReachUi {
    /// A `reach_set` sent and not yet answered by a `reach_settings`, and when.
    pub asked: Option<(ReachSettings, std::time::Instant)>,
    /// People whose gate refused a message from us (`reach_refused`), by key, and where that stands.
    pub refused: std::collections::HashMap<String, Refusal>,
    /// People the person just did something toward that their gate may refuse, and when: followed
    /// them (Follow back, a friend code), or wrote them a message whose refusal has come
    /// (operator, 2026-12-20). A refusal for one of them within engine/reach.rs `ACT_WAIT` sends
    /// the contact request by itself (`ask_by_itself`), once; the entry goes when it does, and on
    /// Unfollow. Nothing the app sends on its own (a pass, a permit, an Unfollow notice) puts
    /// anyone here.
    pub wants_request: std::collections::HashMap<String, std::time::Instant>,
    /// A one-line result to show on the Safety page or in the notice (e.g. why a request could
    /// not be sent).
    pub status: String,
    /// Friends whose pass the server refused for THEIR settings (`dm_put_refused` with reason
    /// `reach`, 10m R7), in this run only. Two friends whose settings both say Friends and who
    /// hold no pass from each other cannot give each other one, so re-sending it on every member
    /// list only repeated the refusal. The sweep leaves them alone until their pass reaches us,
    /// or the person follows, accepts or changes ticks for them (engine/dm.rs `person_chose`).
    pub pass_refused: std::collections::HashSet<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pass(may: &str) -> SentPass {
        SentPass { serial: "00".repeat(16), may: may.into(), at: 0 }
    }

    /// The settings model: safe defaults with nothing said; the relay's frame read whole or not
    /// at all; `reach_set` carries exactly the words asked for; every audience round-trips its
    /// wire word and has a label and a meaning for every kind.
    /// Seen red 2026-10-09 with `Default` giving calls `Friends`: "safe default for calls is
    /// People I choose", left `Friends`.
    #[test]
    fn settings_model_defaults_frames_and_words() {
        let d = ReachSettings::default();
        assert_eq!(d.get(ReachKind::Message), Audience::Friends, "safe default for messages is Friends");
        assert_eq!(d.get(ReachKind::Call), Audience::Chosen, "safe default for calls is People I choose");
        assert_eq!(d.get(ReachKind::Give), Audience::Friends, "safe default for gifts is Friends");
        assert_eq!(d.get(ReachKind::VoiceMessage), Audience::Friends, "safe default for voice messages is Friends");
        assert_eq!(d.get(ReachKind::Name), Audience::Friends, "and friends see the name in the world");

        let frame = serde_json::json!({ "type": "reach_settings", "settings": { "message": "anyone", "voice_message": "chosen", "call": "nobody", "give": "groups", "name": "anyone" } });
        let s = ReachSettings::from_frame(&frame).expect("a full frame is read");
        assert_eq!((s.message, s.voice_message, s.call, s.give, s.name), (Audience::Anyone, Audience::Chosen, Audience::Nobody, Audience::Groups, Audience::Anyone));
        let missing = serde_json::json!({ "type": "reach_settings", "settings": { "message": "anyone", "call": "nobody", "give": "groups", "name": "friends" } });
        assert_eq!(ReachSettings::from_frame(&missing), None, "a frame missing a kind is not read");
        let unknown = serde_json::json!({ "type": "reach_settings", "settings": { "message": "everyone", "voice_message": "friends", "call": "nobody", "give": "friends", "name": "friends" } });
        assert_eq!(ReachSettings::from_frame(&unknown), None, "an unknown audience word is not read");

        let set = ReachSettings::reach_set_frame(&[(ReachKind::Call, Audience::Friends)]);
        assert_eq!(set, serde_json::json!({ "type": "reach_set", "settings": { "call": "friends" } }), "reach_set carries only what was asked");

        let mut s = ReachSettings::default();
        s.set(ReachKind::Give, Audience::Anyone);
        assert_eq!(s.give, Audience::Anyone);
        for a in Audience::ALL {
            assert_eq!(Audience::from_wire(a.wire()), Some(a));
            assert!(!a.label().is_empty());
            for k in ReachKind::ALL.into_iter().filter(|k| k.takes(a)) {
                assert!(!a.meaning(k).is_empty());
                assert_eq!(ReachKind::from_wire(k.wire()), Some(k));
            }
        }
        assert_eq!(Audience::ALL.map(|a| a.label()), ["Nobody", "People I choose", "Friends", "Friends and people in my groups", "Anyone"], "the plain words of 10c");
        assert_eq!(ReachKind::TICKS.map(|k| k.tick_label()), ["Message", "Call", "Give"], "the ticks' words of 10c-ii");
        assert_eq!(ReachKind::VoiceMessage.tick_label(), "Message", "voice messages ride on the Message tick");
        assert_eq!(ReachKind::ALL.map(|k| k.label()), ["Messages", "Voice messages", "Calls", "Gifts", "Your name in the world"], "the Safety page's five rows");
        assert_eq!(Audience::ALL.map(|a| ReachKind::Name.takes(a)), [true, false, true, false, true], "a name is for nobody, for friends or for everybody");
    }

    /// The kinds of a `may`, as a set, to say what a change added and dropped.
    fn kinds(may: &str) -> std::collections::BTreeSet<String> {
        may.split(',').filter(|k| !k.is_empty()).map(str::to_string).collect()
    }

    /// 10c-ii: a friend with no saved choice has Message and Give ticked and Call not, and the
    /// pass they get is exactly the step A default pass, so nobody's pass changes until someone
    /// chooses something.
    /// Seen red 2026-10-10 with `FriendTicks::default()` giving `call: true`: "Call is not
    /// ticked by default" failed.
    #[test]
    fn a_friend_with_no_choice_gets_the_default_may() {
        let d = FriendTicks::default();
        assert!(d.message && d.give, "Message and Give are ticked by default");
        assert!(!d.call, "Call is not ticked by default");
        let step_a = humanity_protocol::pq_crypto::FriendMay::from_words(humanity_protocol::pq_crypto::FRIEND_PASS_DEFAULT_MAY).unwrap().wire();
        assert_eq!(intended_may_wire(d), step_a, "the same pass a new friend gets");
        assert_eq!(intended_may_wire(d), "give,invite,message,voice_message");
        assert_eq!(FriendTicks::from_may(&step_a), d, "and that pass reads back as the defaults");
    }

    /// 10c-ii: unticking Message drops `message`, `invite` and `voice_message` together, and
    /// nothing else; ticking it again brings back the same three.
    /// Seen red 2026-10-10 with `invite` and `voice_message` pushed whatever the Message tick
    /// said: "unticking Message drops exactly its three words" failed (only `message` dropped).
    #[test]
    fn unticking_message_drops_exactly_its_three_words() {
        let before = intended_may_wire(FriendTicks::default());
        let after = intended_may_wire(FriendTicks { message: false, ..FriendTicks::default() });
        let dropped: Vec<String> = kinds(&before).difference(&kinds(&after)).cloned().collect();
        let added: Vec<String> = kinds(&after).difference(&kinds(&before)).cloned().collect();
        assert_eq!(dropped, ["invite", "message", "voice_message"], "unticking Message drops exactly its three words");
        assert!(added.is_empty(), "and adds nothing");
        assert_eq!(after, "give", "Give still ticked");
        // The same three, whatever else is ticked.
        let with_call = intended_may_wire(FriendTicks { message: true, call: true, give: false });
        let without = intended_may_wire(FriendTicks { message: false, call: true, give: false });
        assert_eq!(kinds(&with_call).difference(&kinds(&without)).cloned().collect::<Vec<_>>(), ["invite", "message", "voice_message"]);
        assert_eq!(without, "call");
    }

    /// 10c-ii: ticking Call adds `call` and nothing else, from any starting point.
    /// Seen red 2026-10-10 with the Call branch pushing `voice_message` beside `call`: "ticking
    /// Call adds only call" failed (added `call` and `voice_message` with Message unticked).
    #[test]
    fn ticking_call_adds_only_call() {
        for message in [true, false] {
            for give in [true, false] {
                let off = FriendTicks { message, call: false, give };
                let on = FriendTicks { call: true, ..off };
                let (before, after) = (intended_may_wire(off), intended_may_wire(on));
                let added: Vec<String> = kinds(&after).difference(&kinds(&before)).cloned().collect();
                let dropped: Vec<String> = kinds(&before).difference(&kinds(&after)).cloned().collect();
                if !message && !give {
                    // From the all-unticked pass (`invite` alone), the filler word goes once a real
                    // kind is ticked; `call` is still the only thing added.
                    assert_eq!((added.as_slice(), dropped.as_slice()), (&["call".to_string()][..], &["invite".to_string()][..]), "from nothing ticked");
                } else {
                    assert_eq!(added, ["call"], "ticking Call adds only call (message {message}, give {give})");
                    assert!(dropped.is_empty(), "and drops nothing (message {message}, give {give})");
                }
                assert!(FriendTicks::from_may(&after).call, "and reads back as ticked");
            }
        }
    }

    /// 10c-ii: with all three unticked the pass is `invite` alone, which the format accepts (an
    /// empty `may` it refuses), so the friend still holds a valid pass that a "Friends" row lets
    /// through and a "People I choose" row does not.
    /// Seen red 2026-10-10 with the `invite` fallback taken out of `intended_may`: "a may the
    /// format accepts" failed (the may was empty).
    #[test]
    fn all_three_unticked_still_gives_a_valid_pass() {
        use humanity_protocol::pq_crypto::{build_friend_cert, derive_dilithium_seed, verify_friend_cert, DilithiumKeypair, FriendMay};
        let none = FriendTicks { message: false, call: false, give: false };
        let may = intended_may_wire(none);
        assert!(FriendMay::parse(&may).is_ok(), "a may the format accepts, got {may:?}");
        assert_eq!(may, "invite", "invite alone");
        assert_eq!(FriendTicks::from_may(&may), none, "which reads back as nothing ticked");

        let seed = [9u8; 32];
        let me = hex::encode(DilithiumKeypair::from_seed(&derive_dilithium_seed(&seed)).public_key());
        let server = "relay.example";
        let cert = build_friend_cert(&seed, server, &me, "ben", &"ab".repeat(16), &intended_may(none)).expect("the pass is minted");
        assert_eq!(verify_friend_cert(&me, "ben", &cert).map(|p| p.may.wire()), Ok("invite".to_string()), "and it checks out");

        let held = [pass(&may)];
        let rel = Relation { is_me: false, passes: &held, shares_group: false };
        for kind in ReachKind::ALL {
            assert!(admits(Audience::Friends, kind, &rel), "Friends still lets them through for {kind:?}");
            assert!(!admits(Audience::Chosen, kind, &rel), "People I choose does not, for {kind:?}");
        }
    }

    /// What a re-issue takes away: only the kinds the relay checks count, so going from nothing
    /// ticked to Give takes nothing away, while unticking Message or Call does.
    /// Seen red 2026-10-10 with `grants_beyond` comparing every word of the pass: "from nothing
    /// ticked to Give takes nothing away" failed (`invite` counted).
    #[test]
    fn what_a_reissue_takes_away() {
        let w = |message, call, give| intended_may_wire(FriendTicks { message, call, give });
        assert!(!grants_beyond(&w(false, false, false), &w(false, false, true)), "from nothing ticked to Give takes nothing away");
        assert!(!grants_beyond(&w(true, false, true), &w(true, true, true)), "ticking Call takes nothing away");
        assert!(grants_beyond(&w(true, false, true), &w(false, false, true)), "unticking Message does");
        assert!(grants_beyond(&w(true, true, true), &w(true, false, true)), "unticking Call does");
        assert!(grants_beyond(&w(true, false, true), &w(false, false, false)), "unticking everything does");
    }

    /// 10c-ii: the "In use now" line for each mix of row settings: none set to People I choose,
    /// one, two, all four, and the other rows grouped by audience in the page's row order
    /// (Messages, Voice messages, Calls, Gifts), one sentence each, in the web client's exact
    /// words (web/shared/reach.js `reachTicksInUse`).
    /// Seen red 2026-10-10 with every row not set to People I choose named under the first
    /// one's audience: "one row, the other two on different audiences" failed (Gifts named
    /// under Anyone). Voice messages' row joined on 2026-12-08.
    #[test]
    fn in_use_now_line_for_each_mix() {
        use Audience::*;
        let s = |message, voice_message, call, give| ReachSettings { message, voice_message, call, give, name: Anyone };
        assert_eq!(chosen_in_use_line(&s(Friends, Friends, Friends, Friends)), "Not in use now: no row is set to People I choose.", "none");
        assert_eq!(chosen_in_use_line(&s(Nobody, Nobody, Anyone, Groups)), "Not in use now: no row is set to People I choose.", "none, other audiences");
        assert_eq!(
            chosen_in_use_line(&ReachSettings::default()),
            "In use now: Calls. Messages, Voice messages and Gifts are set to Friends, so every friend gets through for those.",
            "one row (the safe defaults), the spec's own example"
        );
        assert_eq!(
            chosen_in_use_line(&s(Anyone, Friends, Chosen, Friends)),
            "In use now: Calls. Messages are set to Anyone, so anyone gets through for those. Voice messages and Gifts are set to Friends, so every friend gets through for those.",
            "one row, the others on different audiences"
        );
        assert_eq!(
            chosen_in_use_line(&s(Chosen, Chosen, Chosen, Friends)),
            "In use now: Messages, Voice messages and Calls. Gifts are set to Friends, so every friend gets through for those.",
            "three rows"
        );
        assert_eq!(
            chosen_in_use_line(&s(Chosen, Nobody, Nobody, Chosen)),
            "In use now: Messages and Gifts. Voice messages and Calls are set to Nobody, so no one gets through for those.",
            "two rows, the others on Nobody"
        );
        assert_eq!(
            chosen_in_use_line(&s(Groups, Groups, Chosen, Groups)),
            "In use now: Calls. Messages, Voice messages and Gifts are set to Friends and people in my groups, so every friend and everyone in your groups gets through for those.",
            "one row, the others on groups"
        );
        assert_eq!(
            chosen_in_use_line(&s(Nobody, Friends, Chosen, Anyone)),
            "In use now: Calls. Messages are set to Nobody, so no one gets through for those. Voice messages are set to Friends, so every friend gets through for those. Gifts are set to Anyone, so anyone gets through for those.",
            "one row, the others on three audiences"
        );
        assert_eq!(chosen_in_use_line(&s(Chosen, Chosen, Chosen, Chosen)), "In use now: Messages, Voice messages, Calls and Gifts.", "all four");
        assert_eq!(chosen_ticks_note(), t("reach.chosen_ticks_note"), "the line above, from its key");
    }

    /// The help line under a row set to "People I choose" names the list for each kind
    /// (10c-ii), in the web client's exact words (web/shared/reach.js `reachExplain`).
    /// Seen red 2026-10-10 with the Calls line still naming "People who may call me": "Calls
    /// names the new list" failed.
    #[test]
    fn people_i_choose_rows_name_the_list() {
        for (kind, key) in [
            (ReachKind::Message, "reach.meaning.message.chosen"),
            (ReachKind::Call, "reach.meaning.call.chosen"),
            (ReachKind::Give, "reach.meaning.give.chosen"),
        ] {
            let said = Audience::Chosen.meaning(kind);
            assert_eq!(said, t(key), "{kind:?} reads its key");
            assert!(said.contains(&format!("tick for {} on your \"People I choose\" list", kind.tick_label())), "{kind:?} names the new list: {said}");
        }
    }

    /// Every row and audience has its sentence, its name and its tick in en.json (the sentence's
    /// key is built from the wire words, so no literal key shows it to the held-key check).
    #[test]
    fn every_kind_and_audience_has_its_sentence() {
        for kind in ReachKind::ALL {
            assert!(humanity_core::i18n::has(&format!("reach.kind.{}", kind.wire())), "{kind:?} has a name");
            for audience in Audience::ALL.into_iter().filter(|a| kind.takes(*a)) {
                let key = format!("reach.meaning.{}.{}", kind.wire(), audience.wire());
                assert!(humanity_core::i18n::has(&key), "{key} is in en.json");
                assert_ne!(audience.meaning(kind), key, "{key} shows words, not the key");
            }
        }
    }

    /// The "show as a request" rule, under each audience: a friend (any standing pass), a chosen
    /// friend (a pass whose may names the kind), a group mate with no pass, a stranger, and us.
    /// Seen red 2026-10-09 with `Audience::Groups` checking only `shares_group` (friends left
    /// out): "a friend gets through Friends and people in my groups", shown as a request.
    #[test]
    fn show_as_request_follows_the_message_audience() {
        let friend_passes = [pass("give,invite,message,voice_message")];
        let call_only = [pass("call")];
        let friend = Relation { is_me: false, passes: &friend_passes, shares_group: false };
        let pass_without_messages = Relation { is_me: false, passes: &call_only, shares_group: false };
        let group_mate = Relation { is_me: false, passes: &[], shares_group: true };
        let stranger = Relation { is_me: false, passes: &[], shares_group: false };
        let me = Relation { is_me: true, passes: &[], shares_group: false };
        let with = |message: Audience| ReachSettings { message, ..ReachSettings::default() };

        let defaults = ReachSettings::default();
        assert!(!shows_as_request(&defaults, &friend), "a friend's DM is a DM under the defaults");
        assert!(shows_as_request(&defaults, &stranger), "a stranger's DM is a request under the defaults");
        assert!(shows_as_request(&defaults, &group_mate), "a group mate is not a friend");
        assert!(!shows_as_request(&defaults, &me), "our own self-copy is never a request");

        assert!(shows_as_request(&with(Audience::Nobody), &friend), "Nobody refuses friends too");
        assert!(!shows_as_request(&with(Audience::Nobody), &me));
        assert!(!shows_as_request(&with(Audience::Chosen), &friend), "a pass naming messages gets through People I choose");
        assert!(shows_as_request(&with(Audience::Chosen), &pass_without_messages), "a pass that does not name messages does not");
        assert!(!shows_as_request(&with(Audience::Friends), &pass_without_messages), "but any pass gets through Friends");
        assert!(!shows_as_request(&with(Audience::Groups), &friend), "a friend gets through Friends and people in my groups");
        assert!(!shows_as_request(&with(Audience::Groups), &group_mate), "so does a group mate");
        assert!(shows_as_request(&with(Audience::Groups), &stranger));
        assert!(!shows_as_request(&with(Audience::Anyone), &stranger), "Anyone lets a stranger's DM through");

        // The call row is judged by the same rule with its own kind.
        assert!(admits(Audience::Chosen, ReachKind::Call, &pass_without_messages), "a pass naming calls lets them call");
        assert!(!admits(Audience::Chosen, ReachKind::Call, &friend), "a default pass does not");
    }

    /// A contact request's text: the marker, then the name and the pass as JSON, read back the
    /// same, quotes and all; text without the marker, or with no pass, is not a request.
    /// Seen red 2026-10-09 with the parser reading the JSON without stripping the marker first:
    /// "it reads back", None.
    #[test]
    fn contact_request_text_round_trip() {
        let pass = r#"{"v":2,"serial":"00112233445566778899aabbccddeeff","may":"give,invite,message,voice_message","sig":"QUJD"}"#;
        let text = contact_request_text("Ann", pass);
        assert!(text.starts_with("[[hum:contact-request:v1]]{"), "the marker, then the JSON");
        assert_eq!(parse_contact_request_text(&text), Some(("Ann".to_string(), pass.to_string())), "it reads back");
        assert_eq!(parse_contact_request_text("hello"), None, "an ordinary DM is not a request");
        assert_eq!(parse_contact_request_text("[[hum:contact-request:v1]]{\"name\":\"Ann\"}"), None, "no pass, no request");
        assert_eq!(parse_contact_request_text(text.get(1..).unwrap()), None, "the marker must lead");
    }
}
