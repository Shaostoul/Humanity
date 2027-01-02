//! Who may build where, as the wire says it: a household permit (`Permit`, a plot holder's
//! signed leave for one person to build on their plot, on one server, until a date), the
//! longest one may run (`PERMIT_MAX_DAYS`), and the codes a refused build names (`Why`).
//!
//! WHY IT LIVES IN THE CORE (the crate split's rung 0, 2026-10-31,
//! docs/design/crate-split.md): these were `systems::construction::shared`'s, the build
//! contract both the game and the relay compile; the permit book on the app's network side
//! (`net::household`: the permits a player holds and gives, and the relay's verdict on each)
//! speaks them too, and the network side sits beside the simulation, not on it. Plain serde
//! data, std only. What a refusal SAYS (`why_words`, `refusal_message`) stays with the contract;
//! the protocol's `verify_plot_permit` checks a permit's signature.

use serde::{Deserialize, Serialize};

/// The longest a household permit may run, days (the operator, 2026-10-05: every permit has an
/// end date, renewable; no endless permits). The relay enforces it in
/// `relay::core::pq_crypto::verify_plot_permit` (its `PLOT_PERMIT_MAX_DAYS`, which must equal
/// this: the pq_crypto test pins them together), and [`Why::PermitTooLong`]'s words name it.
pub const PERMIT_MAX_DAYS: u64 = 90;

/// What a household permit lets its holder do on the plot (docs/design/who-may-come-in.md, rung 1,
/// 2026-12-25). Until then every permit let its holder build, so nobody could let a friend look
/// round their home without also letting them build there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermitMay {
    /// Come in: walk, look, sit, use the doors, the lift and the lamps.
    #[default]
    ComeIn,
    /// Come in, and build there: put pieces up, and take their own down.
    Build,
    /// All that, and live there with whoever gave it: wake there (docs/design/joined-homes.md, section 5). When it ends,
    /// what they built there goes home with them.
    Live,
}

impl PermitMay {
    /// All three, least first: each lets its holder do what those before it do.
    pub const ALL: [PermitMay; 3] = [PermitMay::ComeIn, PermitMay::Build, PermitMay::Live];

    /// The word a permit's signed words carry, which is also its word on the wire
    /// (the protocol's `PLOT_PERMIT_MAY`, pinned to these by its test).
    pub fn as_str(self) -> &'static str {
        match self {
            PermitMay::ComeIn => "come_in",
            PermitMay::Build => "build",
            PermitMay::Live => "live",
        }
    }
}

/// Who may come into a home, besides those its person gave a permit (docs/design/who-may-come-in.md, rung 2):
/// their one choice, kept on the server beside the home. Whoever comes in by it looks round, sits and uses the
/// doors, the lift and the lamps, as with [`PermitMay::ComeIn`]; never more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HomeGuests {
    /// As every home starts.
    #[default]
    Nobody,
    /// Whoever holds a friendship pass of theirs that still stands.
    Friends,
    /// Everybody in the server's shared world.
    Everybody,
}

impl HomeGuests {
    /// All three, fewest guests first.
    pub const ALL: [HomeGuests; 3] = [HomeGuests::Nobody, HomeGuests::Friends, HomeGuests::Everybody];

    /// Its word, on the wire and in the server's table.
    pub fn as_str(self) -> &'static str {
        match self {
            HomeGuests::Nobody => "nobody",
            HomeGuests::Friends => "friends",
            HomeGuests::Everybody => "everybody",
        }
    }

    pub fn read(word: &str) -> Option<HomeGuests> {
        Self::ALL.into_iter().find(|g| g.as_str() == word)
    }
}

/// A household permit (ship homes section 4): a plot's holder lets one person come into their home
/// on that plot, build there too, or live there with them (`may`), on one server, until a date. Held by the grantee and
/// shown to the relay, which checks it without storing it
/// (`relay::core::pq_crypto::verify_plot_permit`), the friendship certificate's pattern. The
/// relay takes `aud` only when it is one of its own names (relay/audience.rs
/// `OwnNames::admit_pass`) and rebuilds the rest of the signed words from what it knows (the
/// frame's plot, the sender's own id), so `plot` and `grantee` here only say what the permit
/// claims to be for: the grantee's game files it by them and shows them.
///
/// v4 (2026-12-25): what it lets its holder do (`may`) is among the signed words, so nobody can
/// turn leave to come in into leave to build.
///
/// v3 (2026-11-21): the server is named by the address the giver's app opened (`aud`), no longer
/// by the server's did:hum (`server`), which the app learned from the server itself.
///
/// v2 (ship homes 5b, amendment A1, 2026-10-12): a permit names a `serial` its giver chose, so
/// the giver can take it back before its end date: `cert_revoke {serial}` on their own signed-in
/// socket puts it on the relay's withdrawal list (the one friendship passes use), and the relay
/// refuses it from then on as [`Why::PermitWithdrawn`]. The fields are in the order the words are
/// signed in, which is also the order a permit note's JSON is written in (net/household.rs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Permit {
    /// The plot holder's Dilithium3 public key, hex: whose signature this is.
    pub issuer: String,
    /// The server it was given on: the address the giver's app opened to reach it (a canonical
    /// audience, `signed_request::audience_of`). Good on that server only: one person often holds
    /// the same plot id on several servers.
    pub aud: String,
    /// The plot it is for, by its ship-file id (`r0-38-0`, not `plot:r0-38-0`).
    pub plot: String,
    /// Who it lets in: the grantee's id as a relay holds plots under it (`did:hum:...`,
    /// `relay::storage::plots::plot_owner_id`).
    pub grantee: String,
    /// What it lets them do there.
    pub may: PermitMay,
    /// The name its giver chose for it: 16 random bytes in lowercase hex, the friendship pass's
    /// serial shape (`relay::core::pq_crypto::friend_cert_serial_ok`). What a withdrawal names.
    pub serial: String,
    /// When it runs out, Unix seconds; never more than [`PERMIT_MAX_DAYS`] days ahead.
    pub expiry: u64,
    /// The issuer's Dilithium3 signature over
    /// `hum/permit/v4\n{aud}\n{plot}\n{grantee}\n{may}\n{serial}\n{expiry}`, base64.
    pub sig: String,
}

/// Why a request was `not_allowed`: the `why` code that comes with it, exactly as it goes on the
/// wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// Someone else's plot, and no household permit for it.
    NotYourPlot,
    /// A take-down by a permit holder of a piece someone else put up.
    NotYourPiece,
    /// The sender holds no plot on this ship (a guest) and brought no permit.
    Guest,
    /// The household permit has run out.
    PermitExpired,
    /// The permit's signer does not hold the plot (it may have changed hands).
    PermitNotFromHolder,
    /// The permit is malformed, was given at another server address, or its signature does not
    /// check out.
    PermitBad,
    /// The permit runs out more than [`PERMIT_MAX_DAYS`] days ahead.
    PermitTooLong,
    /// The plot's holder took this permit back (ship homes 5b, amendment A1): its serial is on the
    /// relay's withdrawal list, the one friendship passes use (`friend_cert_revocations`).
    PermitWithdrawn,
    /// The permit lets its holder come in, not build ([`PermitMay::ComeIn`]).
    PermitOnlyToComeIn,
    /// A shared space (`zone:*`), and the sender lacks the `can_edit_ship` rank.
    ShipRank,
    /// The sender is a visitor on this server (the relay's visitors.rs), who builds nothing anywhere.
    Visitor,
    /// A code this game does not know (a newer server). Never sent.
    #[serde(other)]
    Unknown,
}

impl Why {
    /// Every code the relay sends.
    pub const ALL: [Why; 11] = [
        Why::NotYourPlot,
        Why::NotYourPiece,
        Why::Guest,
        Why::PermitExpired,
        Why::PermitNotFromHolder,
        Why::PermitBad,
        Why::PermitTooLong,
        Why::PermitWithdrawn,
        Why::PermitOnlyToComeIn,
        Why::ShipRank,
        Why::Visitor,
    ];

    /// The code as it goes on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            Why::NotYourPlot => "not_your_plot",
            Why::NotYourPiece => "not_your_piece",
            Why::Guest => "guest",
            Why::PermitExpired => "permit_expired",
            Why::PermitNotFromHolder => "permit_not_from_holder",
            Why::PermitBad => "permit_bad",
            Why::PermitTooLong => "permit_too_long",
            Why::PermitWithdrawn => "permit_withdrawn",
            Why::PermitOnlyToComeIn => "permit_only_to_come_in",
            Why::ShipRank => "ship_rank",
            Why::Visitor => "visitor",
            Why::Unknown => "unknown",
        }
    }
}
