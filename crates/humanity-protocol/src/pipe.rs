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
//! base service answers [`FromBase::Welcome`] when the versions match and [`FromBase::Refused`] when
//! they do not, then closes: one file keeps both programs the same version (the design, rung 0), so
//! a mismatch means an update happened under a running base service, and nothing is guessed across
//! versions. After the welcome, each request gets exactly one answer, in order.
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
    /// There is no unlocked identity: nothing was signed. The identity opens in the base service by
    /// the person's own choice of how it unlocks, never by being asked over the pipe.
    Locked,
    /// The pipe check, signed: the base service's nonce, the identity's public key and the
    /// signature over [`pipe_check_preimage`], all in hex.
    Signed { base_nonce: String, public_key: String, signature: String },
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
            FromBase::Signed { base_nonce: "cd".repeat(32), public_key: "ef".into(), signature: "01".into() },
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
