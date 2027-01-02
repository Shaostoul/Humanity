//! # humanity-protocol (docs/crates/humanity-protocol.md)
//!
//! What the app and the server both speak. It was the one crate's `relay::core` module until the
//! crate split's rung 1 (2026-11-01, docs/design/crate-split.md) cut it out; its modules kept their
//! names, so a caller names them `humanity_protocol::pq_crypto::...`.
//!
//! Core types for the Humanity Network:
//! - Canonical CBOR encoding/decoding
//! - BLAKE3 hashing (object_id, block_id)
//! - Post-quantum signing (ML-DSA-65 / Dilithium3) and KEM (ML-KEM-768 / Kyber768)
//! - Argon2id-based password KDF
//! - Ed25519's check of one half of the hybrid release signature (release_signature, release_hold);
//!   the wallet's Ed25519 key, Ed25519's only other role, is the app's (src/net/identity.rs)
//! - The immutable signed Object model
//!
//! This crate has no storage code. It may use only the core (scripts/crate-layers.json), and its code
//! uses none (only its tests do, through a dev-dependency), so it compiles beside the core rather
//! than after it. The server (relay), the app's network side (net) and the GUI build on it.

/// What a picture's or video's hidden information says, in plain words, for the attach step
/// (2026-10-11): a port of the web's `HosStrip.describe`, held to it by shared fixtures.
pub mod describe_metadata;
/// One calendar event (2026-12-10, docs/design/organisations.md section 8c.2): the record, its
/// limits, its repeats in the reader's own calendar and the merge, for my own events on the
/// Calendar and an organisation's events. web/shared/calendar-event.js is its twin.
pub mod calendar;
/// Reminders for the Calendar's events (2026-12-14, docs/design/organisations.md section 8c.4, rung
/// 3f): when an occurrence's reminder is due, worked out on the device only, and the lists a device
/// keeps of what rang and of the reminder chosen for each organisation's event, read strictly.
/// web/shared/calendar-remind.js is its twin.
pub mod calendar_remind;
/// A price over time, as candles or as a line (2027-01-01, docs/design/price-chart.md): what is known of each
/// stretch of time and the sums of drawing it. web/shared/candles.js is its twin.
pub mod candles;
/// Chat access levels (2026-11-02, docs/design/chat-access.md): who can read and who can post in
/// each channel, the ranks, and the one-link rule below Verified. Shared by the relay and the
/// desktop app; web/shared/chat-access.js is its twin.
pub mod chat_access;
/// What the Solana blockchain says about who can change a coin (2026-12-22, docs/design/wallet.md,
/// "Checking a coin"): which accounts to read, what their bytes say, and which sentence each fact is.
/// Read by the server; the apps draw its sentences. No network and no verdict.
pub mod coin_facts;
/// What the blockchain tells of a coin's trades (docs/design/price-chart.md, rung 2): a transaction read as a trade, and
/// trades put into candles. Read by the server. No network, and never who traded.
pub mod coin_trades;
pub mod did;
pub mod encoding;
pub mod error;
pub mod hash;
/// The one way a reqwest client is built, and the TLS every Rust connection speaks: rustls with
/// aws-lc-rs, the hybrid post-quantum key exchange X25519MLKEM768 first, and the Mozilla roots
/// compiled in (2026-12-06). The desktop's ureq agents take the same provider (src/net/http.rs), and
/// tungstenite's sockets take it as the only one compiled.
pub mod http_client;
pub mod kdf;
/// How long a room keeps its messages (2026-12-24, docs/design/chat-channels.md section 9): the
/// server's time and each room's own, in minutes. web/shared/keep-time.js is its twin.
pub mod keep_time;
/// Key cards (2026-10-22): a person's Kyber768 key signed by their own Dilithium3 identity, so
/// any app can check the key it seals to really is theirs whatever server delivered it. Shared by
/// the relay and the desktop app; web/shared/key-card.js is its twin.
pub mod key_card;
/// A person's whole key goes over a connection once, and a number stands for it after that (2026-12-26). Shared by the relay
/// and the desktop app; web/shared/keys-once.js is its twin.
pub mod keys_once;
/// The seal on a held copy (2026-11-20, docs/design/hide-and-keep.md): a reported post's words
/// and files sealed to the server owner's key card, the DM seal's construction in pieces.
pub mod held_seal;
/// The seal on a home that only some people may come into (2026-12-25, docs/design/who-may-come-in.md): the copy visitors are
/// shown, sealed to their key cards by its person's app.
pub mod home_seal;
/// What a name on a server may be made of, in any alphabet, and when two names are the same or look
/// alike (2026-12-22, docs/design/names.md). web/shared/names.js is its twin.
pub mod names;
/// Market signed-object payload validators (provider_v1, offering_v1).
pub mod market_payloads;
/// Signed moderation objects (mod_action_v1, space_policy_v1). Rung 1 of
/// docs/design/signed_moderation_logs.md: the encoding half, byte-locked to
/// the web twin by .
pub mod moderation;
pub mod merkle_disclosure;
pub mod object;
/// An open question (2027-01-01, docs/design/votes-with-choices.md): a vote with answers of its own and no last day,
/// who leads it and what is decided. web/shared/pq-object.js writes the same bytes.
pub mod open_votes;
/// Organisations (2026-11-14, docs/design/organisations.md): the founding, the signed log of
/// changes and its fold, the directory and the audit log. web/shared/org-log.js is its twin.
pub mod org;
/// Answers to an organisation's events, Going, Maybe and Can't go (2026-12-13, docs/design/
/// organisations.md section 8c.2, rung 3e): the `rsvp` light item of an organisation's note, its
/// strict reader, who it is taken from, and the counts and names. web/shared/org-answers.js is its
/// twin.
pub mod org_answers;
/// An organisation's chat (2026-12-14, docs/design/organisations.md section 8c.2, rung 3g): the
/// `say` light item of an organisation's note, its strict reader, who a line is taken from, and the
/// lines a device keeps. web/shared/org-chat.js is its twin.
pub mod org_chat;
pub mod pq_crypto;
/// The messages on the local pipe between the base service and the programs that talk to it
/// (docs/design/base-service.md, rung 0, 2026-12-15): the frame, the hello, and the pipe check.
pub mod pipe;
/// The copy of a person's profile that other servers keep (BUG-191, 2026-10-12): the public copy
/// rule, the words its owner's app signs, the limits, when to ask, and the time on it. Shared by
/// the relay and the desktop app; web/shared/profile-copy.js is its twin.
pub mod profile_copy;
/// A person's links to their accounts on other sites and their "I'm live" (2026-11-29,
/// docs/design/stream-live-status.md): the shape of the two link sets a profile carries, the limits,
/// and when a "streaming live now" badge shows. Shared by the relay and the desktop app;
/// web/shared/profile-links.js is its twin.
pub mod profile_links;
/// Your earnings: the entries of what somebody earned, sold and paid, and a year's sums (2027-01-01,
/// docs/design/earnings.md). Kept on their own device only.
pub mod earnings;
pub mod puzzle;
/// Recovery through trusted people (2026-10-21): Shamir pieces of the recovery phrase sealed to
/// trusted people, the one-time key a new device asks with, and the code that names an ask.
/// Shared by the relay and the desktop app; web/shared/recovery.js is its twin.
pub mod recovery;
/// Recalled products by the number on their label (2027-01-01, docs/design/real-products.md, rung 2): what the
/// server makes of the US agency's list, and how a device looks a number up in it, at home.
pub mod recalls;
/// Checking that the project's release keys made a release (moved from the app's release_update on
/// 2026-11-02): the desktop updater checks a download by it, and the server checks a signed pair by
/// it before the website marks that release Signed (docs/design/front-door.md, section 3.1).
pub mod release_signature;
/// Holding back a bad release (2026-11-28): a statement signed with the release keys that no app
/// installs the release it names (docs/ai/release.md, "When a bad release ships").
pub mod release_hold;
/// What giving goes to (2027-01-01, docs/design/funding.md): the Donate page's monthly steps and its
/// wishlist: the shape, its limits and the sums. web/shared/giving.js is its twin.
pub mod giving;
/// A server's books (2026-12-22, docs/design/money-page.md): what a server costs, what comes in and every
/// payment its owner wrote down: the shape, the one encoding, the rule that a published line stays, and
/// the page's arithmetic. web/shared/server-books.js is its twin.
pub mod server_books;
/// What an owner's editor does to their copy of the books, one press at a time.
pub mod server_books_edit;
/// The one shape a signed REQUEST has (2026-11-20): `hum/request/v1`, the purpose, the time, so no
/// chat message signature can ever stand in for one. The relay, the desktop app and the website
/// (web/chat/pq.js) all build it from here or its twin.
pub mod signed_request;
/// Strict JSON (BUG-517, 2026-12-13): the one way both apps read a signed JSON text they hold whole
/// (no key twice, whole numbers written as whole numbers up to 2^53 - 1, Unicode, at most 16 deep),
/// and the one spelling of base64 and hex. web/shared/strict-json.js is its twin.
pub mod strict_json;
/// HEIF still picture (HEIC, AVIF) metadata removal in place: the Exif and
/// XMP items are overwritten with zeros where they stand, so the file keeps
/// its exact size and the picture's own items never move.
pub mod strip_heif_metadata;
pub mod strip_metadata;
/// One limited picture decode for every picture from other people or the network (BUG-442).
pub mod picture_decode;
/// TIFF and DNG metadata removal (and the safe part of a camera raw file): where,
/// when and which camera come out of the IFDs, in a buffer (2026-12-08).
pub mod strip_tiff_metadata;
/// Video metadata removal in place: MP4, MOV and 3GP (the boxes that carry where a
/// video was filmed renamed `free` and zeroed, the times in its headers zeroed) and
/// WebM and Matroska (date, title, programs and tags turned into Void), so the file
/// keeps its exact size and nothing it plays from moves.
pub mod strip_video_metadata;
