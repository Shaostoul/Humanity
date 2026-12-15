//! The base service's tests (rung 0): the pipe's conversation, the pipe check, and both halves of
//! the pipe in one process (the same steps `HumanityOS --base-selftest` runs on Linux in CI).

use super::pipe_server::{converse, Handler};
use super::*;
use std::io::{self, Read, Write};

/// A scripted connection: what the program sends, and what the base service wrote back.
struct Scripted {
    input: io::Cursor<Vec<u8>>,
    output: Vec<u8>,
}

impl Scripted {
    fn sending(messages: &[ToBase]) -> Scripted {
        let mut input = Vec::new();
        for m in messages {
            pipe::write_frame(&mut input, m).unwrap();
        }
        Scripted { input: io::Cursor::new(input), output: Vec::new() }
    }

    fn answers(&self) -> Vec<FromBase> {
        let mut r = &self.output[..];
        let mut out = Vec::new();
        while let Ok(a) = pipe::read_frame::<_, FromBase>(&mut r) {
            out.push(a);
        }
        out
    }
}

impl Read for Scripted {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.input.read(buf)
    }
}

impl Write for Scripted {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.output.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn pong_handler() -> Handler {
    Arc::new(|request| match request {
        ToBase::Ping => FromBase::Pong { pid: 1, up_ms: 2 },
        ToBase::Stop => FromBase::Stopping,
        other => FromBase::Refused { why: format!("{other:?}") },
    })
}

/// The hello comes first and must carry this version; then one answer per request, in order.
#[test]
fn a_conversation_opens_with_a_matching_hello() {
    let mut s = Scripted::sending(&[ToBase::Hello { version: VERSION.into() }, ToBase::Ping, ToBase::Ping]);
    converse(&mut s, VERSION, &pong_handler());
    let answers = s.answers();
    assert!(matches!(answers[0], FromBase::Welcome { ref version, .. } if version == VERSION), "{answers:?}");
    assert_eq!(&answers[1..], &[FromBase::Pong { pid: 1, up_ms: 2 }, FromBase::Pong { pid: 1, up_ms: 2 }]);
}

/// Another version is refused at the hello and nothing after it is answered (one file keeps both
/// programs the same version); a conversation that skips the hello is refused too.
#[test]
fn another_version_or_no_hello_is_refused() {
    let mut s = Scripted::sending(&[ToBase::Hello { version: "0.0.1".into() }, ToBase::Ping]);
    converse(&mut s, VERSION, &pong_handler());
    let answers = s.answers();
    assert_eq!(answers.len(), 1, "nothing is answered after a refused hello: {answers:?}");
    assert!(matches!(answers[0], FromBase::Refused { .. }));

    let mut s = Scripted::sending(&[ToBase::Ping]);
    converse(&mut s, VERSION, &pong_handler());
    assert!(matches!(s.answers()[..], [FromBase::Refused { .. }]), "{:?}", s.answers());
}

/// A stop is answered and ends the conversation: nothing after it is read.
#[test]
fn a_stop_ends_the_conversation() {
    let mut s = Scripted::sending(&[ToBase::Hello { version: VERSION.into() }, ToBase::Stop, ToBase::Ping]);
    converse(&mut s, VERSION, &pong_handler());
    let answers = s.answers();
    assert_eq!(answers.len(), 2, "{answers:?}");
    assert_eq!(answers[1], FromBase::Stopping);
}

/// The pipe check: locked signs nothing, a malformed nonce signs nothing, and an unlocked identity's
/// signature verifies for this nonce and no other.
#[test]
fn the_pipe_check_signs_only_what_it_should() {
    let nonce = [7u8; 32];
    assert_eq!(sign_check(&hex::encode(nonce), None), FromBase::Locked);
    let keys = IdentityKeys::generate();
    assert!(matches!(sign_check("XYZ", Some(&keys)), FromBase::Refused { .. }));
    assert!(matches!(sign_check(&"AB".repeat(32), Some(&keys)), FromBase::Refused { .. }), "upper-case hex is not a nonce");

    let FromBase::Signed { base_nonce, public_key, signature } = sign_check(&hex::encode(nonce), Some(&keys)) else {
        panic!("an unlocked identity signs the check");
    };
    assert_eq!(public_key, keys.public_key_hex());
    verify_check(&nonce, &base_nonce, &public_key, &signature).expect("the signature verifies");
    assert!(verify_check(&[8u8; 32], &base_nonce, &public_key, &signature).is_err(), "another program's nonce does not verify");
    let mut bad = hex::decode(&signature).unwrap();
    bad[10] ^= 1;
    assert!(verify_check(&nonce, &base_nonce, &public_key, &hex::encode(bad)).is_err(), "a changed signature does not verify");

    // Each check draws a fresh nonce of its own, so two checks of one nonce sign different bytes.
    let FromBase::Signed { base_nonce: again, .. } = sign_check(&hex::encode(nonce), Some(&keys)) else { panic!() };
    assert_ne!(base_nonce, again);
}

/// Both halves of the real pipe in this process: the claim and the refused second claim, the
/// version check, a ping, the pipe check verified, a refused page and a stop.
#[test]
fn the_selftest_passes() {
    let steps = selftest_steps().unwrap_or_else(|e| panic!("the base selftest failed: {e}"));
    assert!(steps.len() >= 8, "{steps:?}");
}
