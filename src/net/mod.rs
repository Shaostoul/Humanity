//! Multiplayer networking: WebSocket client and ECS state synchronization.
//!
//! Native-only (requires tungstenite). The server relay handles message
//! routing; this module is the client side.

#[cfg(feature = "native")]
pub mod protocol;
/// The desktop's HTTP client: ureq 3 with this project's TLS, and the one way a request is begun
/// (2026-12-06; tests/http_client_lint.rs holds every ureq request to it).
#[cfg(feature = "native")]
pub mod http;
/// Files written a piece at a time get their real name only when complete (files-showcase round 3):
/// a download, a transfer, a private file's Save. Here since the crate split's rung 0 (it was
/// `gui::widgets::part_file`), so the file transfer does not reach up into the GUI.
#[cfg(feature = "native")]
pub mod part_file;
#[cfg(feature = "native")]
pub mod sync;
#[cfg(feature = "native")]
pub mod ws_client;
/// The local pipe to the base service: its address and its client half (base-service.md, rung 0).
/// Desktop only: a phone stays one program.
#[cfg(all(feature = "native", not(target_os = "android")))]
pub mod local_pipe;
/// Mail to my own mailbox waits a random while before it goes, so my copy of a message never lands
/// beside the recipient's on the relay (2026-11-06, BUG-259); held by `ws_client::WsClient::send`.
#[cfg(feature = "native")]
pub mod self_mail;
/// A busy server's sign-in puzzle, solved on a thread of its own (docs/design/flood-defense.md).
#[cfg(feature = "native")]
pub mod puzzle_solve;
#[cfg(feature = "native")]
pub mod identity;
/// The key holder: the one place the identity's secret lives, asked by name for every signature
/// (docs/design/base-service.md, prep A, seam 1; tests/key_holder_lint.rs).
#[cfg(feature = "native")]
pub mod keys;
/// A channel's history read from a server, signed as the member reading it (2026-11-02,
/// docs/design/chat-access.md): a channel not open to Anyone is served only that way.
#[cfg(feature = "native")]
pub mod chat_read;

/// How long each server has asked this app to wait before it reads a conversation again (its 429's
/// `Retry-After`): a room's and a private group's reads alike.
#[cfg(feature = "native")]
pub mod read_wait;
/// What a received file is, said before it is opened (data/safety/file_risks.json, 2026-10-17).
#[cfg(feature = "native")]
pub mod file_risk;
/// Post-quantum DM envelope (pure ML-KEM-768 → BLAKE3-KDF →
/// AES-256-GCM). Full-PQ replacement for the deleted ECDH `dm_crypto`;
/// the recipient keypair is deterministic from the BIP39 seed so web
/// and native derive the same key (kills the cross-client DM bug).
#[cfg(feature = "native")]
pub mod dm_pq;

/// A private file's Save, decrypted a megabyte at a time from disk to disk (2026-10-11): the
/// same AES-256-GCM as `dm_pq::decrypt_attachment`, never the whole file in memory.
#[cfg(feature = "native")]
pub mod dm_file_stream;

/// Local encrypted DM history (sealed-sender cutover, 2026-08-23): the
/// relay's mailbox is a delivery window that expires, so long-term DM
/// history lives on-device, AES-GCM-encrypted under a seed-derived key.
#[cfg(feature = "native")]
pub mod dm_store;

/// Files in messages (2026-10-11, docs/design/files-showcase.md, the files section): who files are
/// taken from, whose pictures show, the attach button, the remembered switch and the words.
#[cfg(feature = "native")]
pub mod files_policy;
/// A file cleaned on the sender's device before it leaves, with the relay's own strips, and what
/// the attach step shows about it first (the shared `describe`, and whether it could be checked).
#[cfg(feature = "native")]
pub mod file_clean;
/// The private files a person opened, kept on the device, encrypted under their identity's key.
#[cfg(feature = "native")]
pub mod kept_files;

/// Device-to-device big files (docs/design/files-showcase.md, answer 10, 2026-10-11): the file
/// pass, the offer and its answer and cancel notes, the receiver's question and each transfer's
/// record.
#[cfg(feature = "native")]
pub mod file_offer;
/// What is said on a transfer's `file:<id>` data channel: hashes, get windows, piece checks,
/// resume, pause, cancel and done, as two state machines with no socket.
#[cfg(feature = "native")]
pub mod file_transfer;
/// One transfer's WebRTC connection, on its own thread, through the server's call forwarder only.
#[cfg(feature = "native")]
pub mod file_link;

/// Per-person controls (2026-11-03, docs/design/per-person-controls.md): what a person chose for one
/// other person on their profile card (notifications from them, files from them), and the files rule.
#[cfg(feature = "native")]
pub mod person_controls;

/// "Who can reach me" (step B of docs/design/blocking-and-safe-mode.md, 2026-10-09): the
/// audiences per kind of contact, the relay's frames, the "show as a request" rule and the
/// contact request itself, with no socket and no GUI so each rule is unit tested.
#[cfg(feature = "native")]
pub mod reach;

/// Block (step C of docs/design/blocking-and-safe-mode.md, 2026-10-09): the identity's block
/// list, encrypted on this device, and the notes to oneself that sync it to its other devices.
#[cfg(feature = "native")]
pub mod block_list;

/// Synced folders (docs/design/synced-folders.md, 2026-12-10): a folder kept the same on all my
/// devices by sealed notes to myself. The records, the merge and the state file; the folders and
/// sockets are engine/synced_folders.rs.
#[cfg(feature = "native")]
pub mod synced_folders;


/// Key cards (2026-10-22, docs/design/key-cards.md): the people's Kyber768 keys this app checked
/// from their own signed key cards and pinned, and keys that changed, waiting to be accepted.
#[cfg(feature = "native")]
pub mod key_pins;

/// The choice for each friend as its own note to oneself (10n of docs/design/blocking-and-safe-mode.md,
/// 2026-10-10): `[[hum:choice:v1]]<friend key>/<may>`, so a person's devices agree on it.
#[cfg(feature = "native")]
pub mod choice;

/// Reports the admins can check (step D of docs/design/blocking-and-safe-mode.md, 2026-10-09):
/// the signed report and its evidence, the evidence picker's choice, and the admins' list.
#[cfg(feature = "native")]
pub mod report;
/// Hide and keep (2026-11-20, docs/design/hide-and-keep.md rung 5): the held copies list, the
/// signed actions, and the owner's Export and Restore opened on this device.
#[cfg(feature = "native")]
pub mod held;
/// The server's owner (2026-11-20, docs/design/hide-and-keep.md, "How the owner role is set"):
/// Claim ownership, Hand over ownership and the named Successor, each checked on this device.
#[cfg(feature = "native")]
pub mod owner;

/// A report about a group reaches the group's creator (10j of docs/design/blocking-and-safe-mode.md,
/// 2026-10-10): the marker and its limits, the dialog's choices, and the creator's checks.
#[cfg(feature = "native")]
pub mod group_report;

/// Removing someone from a group I created (10j): a new group key for everyone else first, then
/// the signed remove, so nobody is removed yet still able to read.
#[cfg(feature = "native")]
pub mod group_remove;

/// Help outside this server, in the report dialog (step D follow-up, blocking-and-safe-mode.md
/// 10e-ii, 2026-10-10): the per-country emergency numbers and child-report lines, and which
/// country the block starts on.
#[cfg(feature = "native")]
pub mod outside_help;

/// Calls through the server (step E of docs/design/blocking-and-safe-mode.md, 2026-10-09): the
/// `call_credentials` request and reply, and the state the call UI shows while it is asked.
#[cfg(feature = "native")]
pub mod call_relay;
/// TURN over TCP and TLS for the call relay client: the stream route a call takes through the
/// server when the network blocks UDP or lets only web traffic out (2026-12-08,
/// docs/reference/research/2026-12-08-calls-over-443/).
#[cfg(feature = "native")]
pub mod turn_stream;

/// How this person's calls and voice rooms connect (10p, 2026-10-22): Private (the server's call
/// relay only, the default), Direct (this device's own addresses too), or Direct also asking a
/// public STUN server the person picked; the words and the public list from data/net/.
#[cfg(feature = "native")]
pub mod call_connection;

/// Warnings, and the recovery-phrase guard (step F of docs/design/blocking-and-safe-mode.md,
/// 2026-10-10): the warnings file, the matching rule both clients share, and the guard's test.
#[cfg(feature = "native")]
pub mod warnings;

/// The protected setup (step G of docs/design/blocking-and-safe-mode.md, 2026-10-10): the preset
/// (data/gui/safety_presets.json), the PIN's verifier and its wait, which actions need the PIN,
/// the review step's rows and the "Forgot the PIN?" phrase check, with no socket and no GUI.
#[cfg(feature = "native")]
pub mod protected;

/// Where the protected setup is kept: its own file beside config.json, read field by field and
/// written whole or not at all, so damage to config.json can never turn it off (2026-10-10).
#[cfg(feature = "native")]
pub mod protected_store;

/// Household permits (ship homes 5b, 2026-10-12): the permit note, what is kept of permits held
/// and given, the rules for keeping them, the session's state and the lengths offered, with no
/// socket and no GUI. src/engine/household.rs acts on them.
#[cfg(feature = "native")]
pub mod household;
/// Sending the copy of my home that visitors are shown, while it is open to everybody.
#[cfg(feature = "native")]
pub mod open_rooms;

/// The pace of background `dm_put`s (the friendship-pass sweep): a burst of six, then one a
/// second, under the server's limit so nothing sent in the background is refused (2026-10-10).
#[cfg(feature = "native")]
pub mod put_pacer;

/// Passes on their way: a `dm_put` that changes friendship state carries a `ref` and counts only
/// once the server answers `dm_put_ok` for it (section 10l, 2026-10-10).
#[cfg(feature = "native")]
pub mod put_answers;

/// One connection's own mailbox fetch (section 10o O1, 2026-10-10): a fresh ref on every
/// `dm_fetch`, and only pages carrying it count as this connection's.
#[cfg(feature = "native")]
pub mod mailbox_fetch;

/// An admin erases another person's data (section 10i of docs/design/blocking-and-safe-mode.md,
/// 2026-10-10): who is offered it, the typed-name check, the `admin_erase` frame and the receipt.
#[cfg(feature = "native")]
pub mod admin_erase;

/// Who counts as an admin or a moderator, the owner an admin (BUG-332's sweep, 2026-11-20): the
/// one helper every role gate in the app asks.
#[cfg(feature = "native")]
pub mod roles;

/// Native client → relay v2 signed-object submission + invite ticket helpers
/// (P2P groups). HTTP via the same blocking-ureq pattern as image upload.
#[cfg(feature = "native")]
pub mod api_v2;
/// The upload token on reads of a members-only room's files (BUG-282).
pub mod upload_auth;
// Live Earth weather fetcher (NASA GIBS): needs ureq + the renderer, both
// native-only. Ungated it would break the relay CI build (see CLAUDE.md
// gotcha: the v0.381-v0.414 red-deploy incident).
#[cfg(feature = "native")]
pub mod live_weather;

/// P2P group end-to-end encrypted messaging (Phase 2). Epoch-key sealing via
/// the same ML-KEM-768 → BLAKE3-KDF → AES-256-GCM scheme as `dm_pq`, and
/// AES-256-GCM message ciphertext under that epoch key. Byte-compatible with
/// the web client's `pq-object.js` Phase-2 helpers.
#[cfg(feature = "native")]
pub mod group_e2ee;

/// Native WebRTC DataChannel P2P transport (increment 1). Sans-IO via the
/// `str0m` crate, driven from a blocking-UDP `std::thread` — the same
/// thread+mpsc model as `ws_client`, no async runtime. Opens an ordered data
/// channel to a peer via the relay's `webrtc_signal` and round-trips frames
/// off-server. Group mesh = inc-2, STUN/TURN = inc-3.
#[cfg(feature = "native")]
pub mod webrtc;

/// Native voice audio (v0.485): mic capture, Opus codec, speaker playback, and
/// (later phases) WebRTC audio media + the voice mesh. See voice.rs.
#[cfg(feature = "native")]
pub mod voice;

/// Ogg Opus files (RFC 7845): the one format a voice message is, written and read here and by the
/// website's twin (web/shared/ogg-opus.js), with no codec in it (2026-12-08).
#[cfg(feature = "native")]
pub mod ogg_opus;

/// Voice messages (2026-12-08, docs/design/voice-messages.md): the rules from
/// data/chat/voice_messages.json, a recording made into one Ogg Opus file and back, and the
/// recorder, which opens the microphone the way a call does (`voice`).
#[cfg(feature = "native")]
pub mod voice_note;

/// Live video publishing (v0.853): GPU frame -> downscale -> JPEG -> binary
/// WebSocket -> the relay's /live/pub fanout. This is what makes Studio's
/// "Go Live" actually leave the machine. See `docs/design/streaming.md`.
#[cfg(feature = "native")]
pub mod live;

/// Live video viewing (v0.857): the receive side. Connects to /ws/live/sub,
/// decodes the MJPEG frames, and hands the newest to the Watch page so streams
/// play inside the native app, not only on the web.
#[cfg(feature = "native")]
pub mod live_viewer;

// Tests of the crates below that reach the network side to do it, moved up from beside their code (the crate
// split, 2026-10-31, docs/design/crate-split.md): src/net/crossing_tests.rs.
#[cfg(test)]
mod crossing_tests;
