//! The messages on the local pipe between the base service and the programs that talk to it
//! (docs/design/base-service.md, section 8, rung 0; 2026-12-15).
//!
//! WHAT IT IS. HumanityOS splits into two programs: the base service (`HumanityOS --background`, which
//! holds the person's key and, from rung 1, their connections) and the game, with tool windows
//! opened by the base service. They talk over a LOCAL pipe only (rule 4 of the design: a named pipe on
//! Windows, a socket file in the person's own folder elsewhere, never a network socket). The pipe's
//! two halves are the base service's server (`src/base/pipe_server.rs`) and the client every other
//! program uses (`src/net/local_pipe.rs`); this file is what they say, beside the server's own
//! messages, so both halves compile the very same types.
//!
//! THE FRAME. Each message is one JSON object after its length: four bytes, little-endian, then that
//! many bytes of UTF-8 JSON. A length over [`MAX_FRAME_BYTES`] is refused before anything is
//! allocated, so a broken or hostile peer cannot make the other side reserve gigabytes.
//!
//! THE CONVERSATION. A connection opens with [`ToBase::Hello`] carrying the sender's version. The
//! base service answers [`FromBase::Welcome`] when the versions match; after the welcome, each
//! request gets exactly one answer, in order.
//!
//! ACROSS VERSIONS (rung 1, piece 1a). One file keeps both programs the same version, so another
//! version at the hello means an update replaced the exe under a running base service. The base
//! service then answers [`FromBase::OtherVersion`] (its version, and whether its game runs) and takes
//! exactly ONE more request, only one of [`ToBase::Play`], [`ToBase::Stop`] or [`ToBase::Ping`],
//! then closes. That is how a launch of the new version reaches an old base service: with no game
//! running it asks it to stop and starts its own; with a game running it asks Play, which brings that
//! game forward (the update applies when the person closes it). These five messages and their
//! answers ([`FromBase::Playing`], [`FromBase::Stopping`], [`FromBase::Pong`]) are THE STABLE SUBSET:
//! every version must read them the same way, so change their shape only together with a way to
//! reach the bases already running (before v1.0 nothing else here is kept for older versions).
//!
//! WHO MAY ASK WHAT. Every program at the other end is this person's (the pipe admits only their
//! account). Play, Stop and Ping are harmless and answered for any of their programs, including
//! another copy or version of HumanityOS; signing (the pipe check) and the game's line only for this
//! very program file (src/base/mod.rs decides, from the peer the server half checked).
//!
//! THE GAME'S LINE (piece 1a). The base service starts the game (`HumanityOS --play`) and the game
//! connects back as it starts. Its line is a long poll: the game asks [`ToBase::GameEvents`] and the
//! answer waits until the base service has something for it ([`FromBase::Focus`]: a second launch
//! wants the game in front), then the game asks again. So the pipe stays one answer per request, and
//! neither side polls.
//!
//! THE SETTINGS (piece 1b). The base service is the one writer of config.json. The game sends what
//! it changed as a merge patch (RFC 7396, `humanity_core::merge_patch`) against the settings it last
//! knew ([`ToBase::Settings`], answered [`FromBase::Saved`] once the file is written); the base
//! service applies it to the file as it is on disk, so a change made elsewhere meanwhile survives,
//! and passes a change the game did not make to it on its line ([`FromBase::SettingsChanged`]). Only
//! this very program may send settings.
//!
//! THE UNLOCK (piece 1c). The base service holds the person's identity unlocked, the way they chose
//! it unlocks: "Remember on this device" opens it without asking, Quick PIN and Always ask leave it
//! locked until the person types the PIN or the passphrase into the base service's own unlock window.
//! [`ToBase::Unlock`] asks for that (the tray's Unlock, `HumanityOS --unlock`): answered
//! [`FromBase::Unlocked`] when it is unlocked (opened from the key store, or already), or
//! [`FromBase::Opened`] with the page `unlock` when the window now asks. The PIN and the passphrase are
//! never sent over the pipe. [`ToBase::Lock`] locks it (the key is wiped from the base service's
//! memory), answered [`FromBase::Locked`]. Both are answered for any of the person's programs: Unlock
//! only shows a window or does what their own choice already lets the device do, and Lock only takes
//! away.
//!
//! THE PIPE CHECK (rung 0's "one signed round trip"). A program sends 32 random bytes
//! ([`ToBase::SignCheck`]); the base service adds 32 of its own and signs [`pipe_check_preimage`]:
//! the domain `hum/base-pipe-check/v1` and the SHA-256 of both nonces in hex. Neither side chooses the
//! signed bytes alone, and their shape is no other signature's: every other preimage the identity
//! signs has its own domain (`hum/request/v2`, `hum/identify/v2`, a signed object's CBOR), and a chat
//! message's (`content\ntimestamp`) would need its last line to be a decimal number, never 64 hex
//! characters. So a program that can reach the pipe learns the base service holds the key and how
//! fast it signs, and gets nothing it could pass off as the person's message, vote or request. The
//! signing policy for real requests (the design's "Before rung 1", item 2) comes with rung 1.

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{self, Read, Write};

/// The largest frame either side accepts: 4 MiB. Rung 0's messages are a few hundred bytes; rung 1
/// carries the server's frames over the pipe, and the server's own frames are smaller than this.
pub const MAX_FRAME_BYTES: usize = 4 * 1024 * 1024;

/// The domain of the pipe check's signed bytes (the module notes).
pub const PIPE_CHECK_DOMAIN: &str = "hum/base-pipe-check/v1";

/// A pipe check nonce: 32 random bytes as 64 lowercase hex characters.
pub const NONCE_HEX_LEN: usize = 64;

/// What a program sends the base service.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ToBase {
    /// The first message on every connection: the sender's version (its `CARGO_PKG_VERSION`).
    Hello { version: String },
    /// "Are you there?" A second launch asks this to learn whether a base service runs.
    Ping,
    /// Open a tool window drawing this page (`chat` at rung 0), shown as the asker says.
    Open { page: String, show: Show },
    /// Close the tool window drawing this page (as the person closing it would).
    Close { page: String },
    /// Stop the base service, with every window it holds.
    Stop,
    /// Sign the pipe check over this nonce (the module notes).
    SignCheck { nonce: String },
    /// Start the game, or bring it forward when it runs (a plain launch, the tray's Play). In the
    /// stable subset (the module notes). `show`: how the launch was made, which the game it starts
    /// follows (a person's double-click comes forward, a script's launch stays behind).
    Play { show: Show },
    /// The game's line (the module notes): the next thing the base service asks of the game, waited
    /// for. `pid`: the game's own process, which must be the one the base service started.
    GameEvents { pid: u32 },
    /// Save the settings (piece 1b): a merge patch (RFC 7396) to config.json, made against the
    /// settings the asker last knew. Answered [`FromBase::Saved`] once the file holds it.
    Settings { patch: serde_json::Value },
    /// Unlock the identity the way the person chose (piece 1c, the module notes); the unlock window,
    /// when it asks, is shown as `show` says.
    Unlock { show: Show },
    /// Lock the identity: the base service wipes the key from its memory (piece 1c).
    Lock,
    /// Do what a click on the tray's menu line `id` does (piece 1e: `play`, `open:chat`, `unlock`,
    /// `lock`, `mute:<length>`, `unmute`, `quit`, and after a crash `play:simplest`, `crash:log`,
    /// `crash:report`; `state` does nothing), through the same handlers; answered
    /// [`FromBase::Tray`]. A script's base service has no icon to click, so this is a rig's door to
    /// the tray, and a person's other programs may ask it as they may ask Play, Lock or Stop.
    Tray { id: String },
}

/// How a tool window appears. The program that asks decides, because it knows how it was started:
/// a person's click or shortcut brings the window forward, a script's launch never takes the focus
/// (CLAUDE.md: a script-launched instance opens in the background), and a developer's rig hides it
/// from the screen while it is still drawn.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Show {
    /// Shown and given the focus.
    Focus,
    /// Shown behind the other windows, never activated.
    Behind,
    /// Kept off the screen (no taskbar button, not in Alt+Tab) and still drawn: a rig's window.
    Hidden,
}

/// The environment variable the base service sets for the game it starts (piece 1a): how the launch
/// that asked for it was made, `focus` or `behind`. The game decides whether to come forward from its
/// parent process (Explorer means a person's double-click; src/engine/launch_focus.rs); started by
/// the base service, its parent is the base service, which it would read as a script, so the launch's
/// own decision travels with it instead.
pub const LAUNCH_SHOW_ENV: &str = "HUMANITY_LAUNCH_SHOW";

/// The game's argument for the simplest settings, for one run (piece 1e: the tray's Start with the
/// simplest settings after crashes in a row). The base service adds it to `--play`; the game lays the
/// lowest graphics over its settings for that run and never saves them (src/engine/low_impact.rs).
pub const SIMPLEST_ARG: &str = "--simplest";

/// The value of [`LAUNCH_SHOW_ENV`] for a launch shown as `show` (a hidden rig's launch is quiet by its
/// own environment, which the game inherits, so it reads as behind here).
pub fn launch_show_value(show: Show) -> &'static str {
    match show {
        Show::Focus => "focus",
        Show::Behind | Show::Hidden => "behind",
    }
}

/// Read [`LAUNCH_SHOW_ENV`]'s value: `Some(true)` to come forward, `Some(false)` to open behind, `None`
/// for anything else (not set, or not ours: the game's own test decides).
pub fn launch_show_forward(value: &str) -> Option<bool> {
    match value {
        "focus" => Some(true),
        "behind" => Some(false),
        _ => None,
    }
}

/// What the base service answers.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum FromBase {
    /// The versions match: requests may follow. `pid` is the base service's process.
    Welcome { version: String, pid: u32 },
    /// The request was refused, and why, in words for a log (never shown as they are to a person).
    Refused { why: String },
    /// The answer to [`ToBase::Ping`]: the base service's process and how long it has run.
    Pong { pid: u32, up_ms: u64 },
    /// The tool window for `page` is open (or was already, and is brought forward).
    Opened { page: String },
    /// The tool window for `page` is closed; its GPU device and memory went with it.
    Closed { page: String },
    /// The base service is stopping.
    Stopping,
    /// There is no unlocked identity: nothing was signed (the answer to a pipe check), or the
    /// identity is locked now (the answer to [`ToBase::Lock`]). The identity opens in the base service
    /// by the person's own choice of how it unlocks: the pipe can ask for the unlock window, never
    /// carry a PIN or a passphrase.
    Locked,
    /// The answer to [`ToBase::Unlock`]: the identity is unlocked (opened from the key store as the
    /// person chose, or it was already).
    Unlocked,
    /// The pipe check, signed: the base service's nonce, the identity's public key and the
    /// signature over [`pipe_check_preimage`], all in hex.
    Signed { base_nonce: String, public_key: String, signature: String },
    /// The answer to a hello from another version (the module notes): this base service's version
    /// and process, and whether its game runs. One request of the stable subset may follow.
    OtherVersion { version: String, pid: u32, game: bool },
    /// The answer to [`ToBase::Play`]: the game's process, and whether this request started it
    /// (false: it was already running or starting, and is brought forward).
    Playing { pid: u32, started: bool },
    /// On the game's line: bring the game's window forward (a second launch, the tray's Play).
    Focus,
    /// The answer to [`ToBase::Settings`]: config.json holds the change.
    Saved,
    /// On the game's line (piece 1b): another program changed the settings (a tool window, the tray);
    /// this merge patch is the change, for the game to take.
    SettingsChanged { patch: serde_json::Value },
    /// On the game's line (piece 1e): the person quit HumanityOS (the tray's Quit). The game saves and
    /// closes, as its own close button does.
    Quit,
    /// On the game's line (piece 1f step 2): an identity action in the base service wrote identity.json
    /// (an identity made, restored or replaced in the Identity window, a passphrase or how it unlocks
    /// changed). The game takes the identity from the file as its start would; no key crosses.
    IdentityChanged,
    /// The answer to [`ToBase::Tray`]: the tray after the line ran. `icon`: it shows; `seen`: the
    /// desktop shows it too; `tooltip` its words; `menu` the ids of the lines that can be clicked.
    Tray { icon: bool, seen: bool, tooltip: String, menu: Vec<String> },
}

/// Write one frame: the length, then the message's JSON.
pub fn write_frame<W: Write, T: Serialize>(w: &mut W, msg: &T) -> io::Result<()> {
    let body = serde_json::to_vec(msg).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    if body.len() > MAX_FRAME_BYTES {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("a pipe frame of {} bytes is over the limit", body.len())));
    }
    let mut frame = Vec::with_capacity(4 + body.len());
    frame.extend_from_slice(&(body.len() as u32).to_le_bytes());
    frame.extend_from_slice(&body);
    // One write for the whole frame, so a reader never sees a length whose body is still in our buffer.
    w.write_all(&frame)?;
    w.flush()
}

/// Read one frame. `UnexpectedEof` when the peer closed between frames; `InvalidData` for a length
/// over the limit (refused before allocating) or a body that is not the expected message.
pub fn read_frame<R: Read, T: DeserializeOwned>(r: &mut R) -> io::Result<T> {
    let mut len = [0u8; 4];
    r.read_exact(&mut len)?;
    let len = u32::from_le_bytes(len) as usize;
    if len > MAX_FRAME_BYTES {
        return Err(io::Error::new(io::ErrorKind::InvalidData, format!("a pipe frame announced {len} bytes, over the limit")));
    }
    let mut body = vec![0u8; len];
    r.read_exact(&mut body)?;
    serde_json::from_slice(&body).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// The bytes the base service signs for a pipe check (the module notes): the domain, a newline, and
/// the SHA-256 of the program's nonce followed by the base service's, in lowercase hex.
pub fn pipe_check_preimage(client_nonce: &[u8; 32], base_nonce: &[u8; 32]) -> String {
    let mut h = Sha256::new();
    h.update(client_nonce);
    h.update(base_nonce);
    format!("{PIPE_CHECK_DOMAIN}\n{}", hex::encode(h.finalize()))
}

/// A nonce from its hex: exactly 64 lowercase hex characters, else `None` (nothing else is signed).
pub fn parse_nonce(text: &str) -> Option<[u8; 32]> {
    if text.len() != NONCE_HEX_LEN || !text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return None;
    }
    let mut out = [0u8; 32];
    hex::decode_to_slice(text, &mut out).ok()?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every message survives a frame both ways, and frames read back in the order written.
    #[test]
    fn frames_round_trip_in_order() {
        let sent = vec![
            ToBase::Hello { version: "1.2.3".into() },
            ToBase::Ping,
            ToBase::Open { page: "chat".into(), show: Show::Behind },
            ToBase::Close { page: "chat".into() },
            ToBase::SignCheck { nonce: "ab".repeat(32) },
            ToBase::Play { show: Show::Focus },
            ToBase::GameEvents { pid: 42 },
            ToBase::Settings { patch: serde_json::json!({"fov": 75, "volumes": {"music": null}}) },
            ToBase::Unlock { show: Show::Focus },
            ToBase::Lock,
            ToBase::Tray { id: "mute:1h".into() },
            ToBase::Stop,
        ];
        let mut buf = Vec::new();
        for m in &sent {
            write_frame(&mut buf, m).unwrap();
        }
        let mut r = &buf[..];
        for m in &sent {
            assert_eq!(&read_frame::<_, ToBase>(&mut r).unwrap(), m);
        }
        let end = read_frame::<_, ToBase>(&mut r).unwrap_err();
        assert_eq!(end.kind(), io::ErrorKind::UnexpectedEof, "a closed pipe between frames reads as the end");

        let answers = vec![
            FromBase::Welcome { version: "1.2.3".into(), pid: 7 },
            FromBase::Refused { why: "version".into() },
            FromBase::Pong { pid: 7, up_ms: 9 },
            FromBase::Opened { page: "chat".into() },
            FromBase::Closed { page: "chat".into() },
            FromBase::Stopping,
            FromBase::Locked,
            FromBase::Unlocked,
            FromBase::Signed { base_nonce: "cd".repeat(32), public_key: "ef".into(), signature: "01".into() },
            FromBase::OtherVersion { version: "1.2.2".into(), pid: 7, game: true },
            FromBase::Playing { pid: 8, started: true },
            FromBase::Focus,
            FromBase::Saved,
            FromBase::SettingsChanged { patch: serde_json::json!({"language": "fr"}) },
            FromBase::Quit,
            FromBase::IdentityChanged,
            FromBase::Tray { icon: true, seen: false, tooltip: "HumanityOS".into(), menu: vec!["play".into(), "quit".into()] },
        ];
        let mut buf = Vec::new();
        for m in &answers {
            write_frame(&mut buf, m).unwrap();
        }
        let mut r = &buf[..];
        for m in &answers {
            assert_eq!(&read_frame::<_, FromBase>(&mut r).unwrap(), m);
        }
    }

    /// The wire shape is a tagged JSON object, so a later rung can add a message without breaking
    /// the ones here (and a person reading a capture can tell them apart).
    #[test]
    fn the_wire_shape_is_tagged_json() {
        let mut buf = Vec::new();
        write_frame(&mut buf, &ToBase::Open { page: "chat".into(), show: Show::Hidden }).unwrap();
        assert_eq!(u32::from_le_bytes(buf[..4].try_into().unwrap()) as usize, buf.len() - 4);
        assert_eq!(std::str::from_utf8(&buf[4..]).unwrap(), r#"{"t":"open","page":"chat","show":"hidden"}"#);
    }

    /// The stable subset's wire shape (the module notes): a launch of one version and a base service
    /// of another must read these exactly the same way, so their JSON is pinned here. A change that
    /// fails this test reaches every base service already running: change it only with a way to
    /// reach them.
    #[test]
    fn the_stable_subset_keeps_its_shape() {
        let json = |m: &ToBase| serde_json::to_string(m).unwrap();
        assert_eq!(json(&ToBase::Hello { version: "1.2.3".into() }), r#"{"t":"hello","version":"1.2.3"}"#);
        assert_eq!(json(&ToBase::Play { show: Show::Focus }), r#"{"t":"play","show":"focus"}"#);
        assert_eq!(json(&ToBase::Stop), r#"{"t":"stop"}"#);
        assert_eq!(json(&ToBase::Ping), r#"{"t":"ping"}"#);
        let back = |m: &FromBase| serde_json::to_string(m).unwrap();
        assert_eq!(back(&FromBase::Welcome { version: "1.2.3".into(), pid: 1 }), r#"{"t":"welcome","version":"1.2.3","pid":1}"#);
        assert_eq!(back(&FromBase::OtherVersion { version: "1.2.2".into(), pid: 1, game: true }), r#"{"t":"other_version","version":"1.2.2","pid":1,"game":true}"#);
        assert_eq!(back(&FromBase::Playing { pid: 2, started: false }), r#"{"t":"playing","pid":2,"started":false}"#);
        assert_eq!(back(&FromBase::Stopping), r#"{"t":"stopping"}"#);
        assert_eq!(back(&FromBase::Pong { pid: 1, up_ms: 5 }), r#"{"t":"pong","pid":1,"up_ms":5}"#);
    }

    /// A length over the limit is refused before anything is allocated; a body cut short, or one that
    /// is not a message, is an error too, never a guess.
    #[test]
    fn a_bad_frame_is_refused() {
        let mut huge = ((MAX_FRAME_BYTES as u32) + 1).to_le_bytes().to_vec();
        huge.extend_from_slice(b"{}");
        let e = read_frame::<_, ToBase>(&mut &huge[..]).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::InvalidData);

        let mut short = 50u32.to_le_bytes().to_vec();
        short.extend_from_slice(br#"{"t":"ping"}"#);
        assert_eq!(read_frame::<_, ToBase>(&mut &short[..]).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);

        let mut unknown = Vec::new();
        let body = br#"{"t":"format_the_disk"}"#;
        unknown.extend_from_slice(&(body.len() as u32).to_le_bytes());
        unknown.extend_from_slice(body);
        assert_eq!(read_frame::<_, ToBase>(&mut &unknown[..]).unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    /// The signed bytes carry the domain and a hash of both nonces: changing either nonce changes
    /// them, and their last line is 64 hex characters, which no chat message's timestamp line can be.
    #[test]
    fn the_pipe_check_preimage_is_its_own_shape() {
        let a = [1u8; 32];
        let b = [2u8; 32];
        let p = pipe_check_preimage(&a, &b);
        let (domain, tail) = p.split_once('\n').unwrap();
        assert_eq!(domain, PIPE_CHECK_DOMAIN);
        assert_eq!(tail.len(), 64);
        assert!(tail.bytes().all(|c| c.is_ascii_hexdigit()));
        assert!(tail.parse::<u64>().is_err(), "the last line must never read as a chat timestamp");
        assert_ne!(p, pipe_check_preimage(&b, &a), "the order of the nonces matters");
        assert_ne!(p, pipe_check_preimage(&a, &a));
        assert!(!p.starts_with(crate::signed_request::REQUEST_DOMAIN));
        assert!(!p.starts_with(crate::signed_request::IDENTIFY_DOMAIN));
    }

    /// How a launch was made reaches the game it starts, and reads back the same; anything else is
    /// no answer, so the game's own test decides.
    #[test]
    fn the_launch_show_reads_back() {
        assert_eq!(launch_show_forward(launch_show_value(Show::Focus)), Some(true));
        assert_eq!(launch_show_forward(launch_show_value(Show::Behind)), Some(false));
        assert_eq!(launch_show_forward(launch_show_value(Show::Hidden)), Some(false));
        assert_eq!(launch_show_forward(""), None);
        assert_eq!(launch_show_forward("FOCUS"), None);
    }

    /// Only exactly 64 lowercase hex characters are a nonce.
    #[test]
    fn a_nonce_is_strict() {
        assert_eq!(parse_nonce(&"0f".repeat(32)), Some([0x0f; 32]));
        assert_eq!(parse_nonce(&"0F".repeat(32)), None, "upper case is refused: one spelling only");
        assert_eq!(parse_nonce(&"0f".repeat(31)), None);
        assert_eq!(parse_nonce(&format!("{}zz", "0f".repeat(31))), None);
        assert_eq!(parse_nonce(""), None);
    }
}
