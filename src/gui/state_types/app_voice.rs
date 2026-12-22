//! The app's own voice, as a type (the owner branch's eighth review, 2026-11-22).
//!
//! Eight reviews in a row each found one more route by which text a relay chose reached a chat line
//! drawn with the app's own mark. Chasing routes one at a time could never end, so the default is
//! flipped: a line carries the app's mark ONLY when it was built HERE, from an i18n key (or one of
//! the sentences both apps pin, [`Pinned`]) and typed arguments. Nothing else can build one:
//! [`AppVoice`] has no public field and no public constructor but [`AppVoice::say`] and
//! [`AppVoice::pinned`], so `LineOrigin::App` cannot hold a plain `String`, and the drawing side
//! (widgets/app_line.rs, the HUD's chat feed) takes the `AppVoice`, never words.
//!
//! An argument that came from the network is a [`Relayed`], and a `Relayed` is never written out
//! raw (it has no accessor for its text): a name goes through `names::check` (a name an honest relay
//! could list, else the refused-name words), any other text becomes one short line in quotation
//! marks, marked as the server's words. The only other arguments are a number this device counted
//! and another key's words, and a frame can choose neither.
//!
//! The website's twin is web/chat/app.js `appLine(key, args)`.
//!
//! A key is a [`VoiceKey`], which only [`voice_key!`] makes, from a STRING LITERAL written in the
//! code (its matcher is `$k:literal`, so `t_dyn(..)`, a variable or `concat!` never match), and
//! tests/app_voice_key_lint.rs checks each such literal is in data/i18n/en.json and refuses the
//! macro's one hidden constructor anywhere else. Until the round-10 critic the key was a plain
//! `&'static str` held to literals by a lint over the call sites, which aliases (`type V = AppVoice`,
//! `use Arg as A`), a macro taking the type as an ident and an inherent impl elsewhere all got past;
//! now each of those is a type error.

use humanity_core::i18n::{t, tf};
use humanity_protocol::key_card;

/// An i18n key the app speaks in its own voice: built only by [`voice_key!`] from a string literal,
/// so no text from the network can become one (`humanity_core::i18n::t_dyn` turns any text into a
/// `&'static str`, never into a `VoiceKey`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceKey(&'static str);

impl VoiceKey {
    /// For [`voice_key!`] alone: tests/app_voice_key_lint.rs refuses this name anywhere else.
    #[doc(hidden)]
    pub const fn __literal(key: &'static str) -> Self {
        Self(key)
    }

    /// The key.
    pub fn as_str(&self) -> &'static str {
        self.0
    }
}

/// The [`VoiceKey`] for i18n key `$k`, which must be a string literal (checked by the matcher) that is
/// in data/i18n/en.json (checked by tests/app_voice_key_lint.rs): `crate::voice_key!("owner.claim_help")`.
#[macro_export]
macro_rules! voice_key {
    ($k:literal) => {
        $crate::gui::VoiceKey::__literal($k)
    };
}

/// The longest quotation of the server's words an app line holds (characters), so no relay can
/// fill the app's line with a paragraph of its own.
pub const QUOTE_MAX: usize = 80;

/// Text that came from the network (a name a relay listed, a reason it gave). It can be wrapped by
/// anyone and never unwrapped: the only ways out are [`Relayed::as_name`] and
/// [`Relayed::as_quote`], both of which a relay cannot use to write a sentence.
#[derive(Clone, PartialEq, Eq)]
pub struct Relayed(String);

impl Relayed {
    /// Wrap text a frame carried (or anything derived from one).
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    /// As a name in the app's words: itself when an honest relay could have listed it
    /// (humanity_protocol::names::check: 1 to 24 letters of one alphabet, digits, `_` or `-`, none of
    /// the app's or the server's own names), else the refused-name words. The website's twin is app.js
    /// `shownName`.
    pub fn as_name(&self) -> String {
        if humanity_protocol::names::check(&self.0).is_ok() {
            self.0.clone()
        } else {
            t("owner.name_refused").to_string()
        }
    }

    /// As a quotation inside the app's words: one line (every run of white space, a line break
    /// included, one space), at most [`QUOTE_MAX`] characters with an ellipsis after, every
    /// quotation mark and lookalike in it ([`quote_like`]) made one plain apostrophe (a run of them
    /// one), so it cannot close the quotation early, then set in the words that mark it as the
    /// server's.
    pub fn as_quote(&self) -> String {
        let one_line = self.0.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut plain = String::with_capacity(one_line.len());
        for c in one_line.chars() {
            if !quote_like(c) {
                plain.push(c);
            } else if !plain.ends_with('\'') {
                plain.push('\'');
            }
        }
        let short: String = if plain.chars().count() > QUOTE_MAX { plain.chars().take(QUOTE_MAX).collect::<String>() + "\u{2026}" } else { plain };
        tf("chat.server_quote", &[("text", &short)])
    }
}

/// Whether `c` is a quotation mark or looks like one, so [`Relayed::as_quote`] makes it plain: every
/// character of Unicode general categories Pi and Pf and of the Quotation_Mark property, and the
/// lookalikes (accents, primes, modifier-letter apostrophes, the Hebrew geresh and gershayim, the
/// heavy ornaments, the ditto mark, the saltillo), closed under Unicode normalization (U+0374,
/// U+1FEF and U+1FFD are canonical twins of members: the round-10 critic). Round 9 caught six marks, and the ninth review
/// closed a quotation with U+FF02, U+201F, U+2033, U+301E and U+275E. Exactly the set in
/// scripts/tests/fixtures/quote-marks.json, which the website's web/chat/app.js `APP_QUOTE_LIKE`
/// also matches (both checked against it).
pub fn quote_like(c: char) -> bool {
    matches!(
        c,
        '"' | '\'' | '`' | '\u{A8}' | '\u{AB}' | '\u{B4}' | '\u{BB}'
            | '\u{2B9}'..='\u{2BD}' | '\u{2C8}' | '\u{2DD}' | '\u{2EE}' | '\u{2F6}' | '\u{374}' | '\u{5F3}' | '\u{5F4}'
            | '\u{1FEF}' | '\u{1FFD}'
            | '\u{2018}'..='\u{201F}' | '\u{2032}'..='\u{2037}' | '\u{2039}' | '\u{203A}' | '\u{2057}'
            | '\u{275B}'..='\u{2760}' | '\u{2E02}'..='\u{2E05}' | '\u{2E09}' | '\u{2E0A}' | '\u{2E0C}' | '\u{2E0D}'
            | '\u{2E1C}' | '\u{2E1D}' | '\u{2E20}' | '\u{2E21}' | '\u{2E42}' | '\u{3003}' | '\u{300C}'..='\u{300F}'
            | '\u{301D}'..='\u{301F}' | '\u{A78B}' | '\u{A78C}' | '\u{FE41}'..='\u{FE44}' | '\u{FF02}' | '\u{FF07}'
            | '\u{FF40}' | '\u{FF62}' | '\u{FF63}' | '\u{1F676}'..='\u{1F678}'
    )
}

// Debug shows how the text WOULD be drawn, never a way to print it raw into a line by accident.
impl std::fmt::Debug for Relayed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Relayed({} chars)", self.0.chars().count())
    }
}

/// One argument of an app line.
pub enum Arg<'a> {
    /// A number this device counted.
    Count(u64),
    /// More of the app's own words, by i18n key ([`voice_key!`]).
    Words(VoiceKey),
    /// A name from the network ([`Relayed::as_name`]).
    Name(&'a Relayed),
    /// Other text from the network ([`Relayed::as_quote`]).
    Quote(&'a Relayed),
}

impl Arg<'_> {
    fn render(&self) -> String {
        match self {
            Arg::Count(n) => n.to_string(),
            Arg::Words(key) => t(key.as_str()).to_string(),
            Arg::Name(r) => r.as_name(),
            Arg::Quote(r) => r.as_quote(),
        }
    }
}

/// The sentences both apps pin (the shared fixture scripts/tests/fixtures/key-card-v1.json holds
/// them word for word), which take a person's name. Their keys come from
/// humanity_protocol::key_card, which has no word source of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pinned {
    /// Why nothing was sealed to them ([`key_card::Refusal::key`]).
    NotSent(key_card::Refusal),
}

/// A line in the app's own voice. Built only by [`AppVoice::say`] and [`AppVoice::pinned`]; drawn
/// only through [`AppVoice::text`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppVoice {
    key: &'static str,
    text: String,
}

impl AppVoice {
    /// The words of i18n `key` with its `{{placeholders}}` filled from `args`, each by its type.
    pub fn say(key: VoiceKey, args: &[(&'static str, Arg<'_>)]) -> Self {
        let key = key.as_str();
        let filled: Vec<(&str, String)> = args.iter().map(|(name, arg)| (*name, arg.render())).collect();
        let vars: Vec<(&str, &dyn std::fmt::Display)> = filled.iter().map(|(name, value)| (*name, value as &dyn std::fmt::Display)).collect();
        Self { key, text: tf(key, &vars) }
    }

    /// One of the pinned sentences, naming `name` through [`Relayed::as_name`].
    pub fn pinned(words: Pinned, name: &Relayed) -> Self {
        match words {
            Pinned::NotSent(why) => Self { key: why.key(), text: tf(why.key(), &[("name", &name.as_name())]) },
        }
    }

    /// The words, as drawn.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Which words these are: the i18n key.
    pub fn key(&self) -> &'static str {
        self.key
    }
}

/// A chat row in the app's own voice, in `channel` of `server`, at `ts_ms`. The ONE place an
/// App-origin [`super::ChatMessage`] is put together.
pub fn app_row(voice: AppVoice, channel: String, server: String, ts_ms: u64) -> super::ChatMessage {
    super::ChatMessage {
        sender_name: String::new(),
        sender_key: String::new(),
        content: voice.text().to_string(),
        timestamp: crate::gui::pages::chat::format_timestamp(ts_ms),
        timestamp_ms: ts_ms,
        channel,
        server,
        origin: super::LineOrigin::App(voice),
        ..Default::default()
    }
}
