//! The key schedule's properties (2026-11-29): what each binding is for, held by a test that fails
//! when it is taken away. The exact bytes are the vectors' job (key_schedule_vectors.rs).

use super::*;
use std::collections::HashSet;

const SPK: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
const CT0: [u8; 6] = [9, 10, 11, 12, 13, 14];
const RPK: [u8; 5] = [15, 16, 17, 18, 19];

fn base<'a>(spk: &'a [u8], ct0: &'a [u8], rpk: &'a [u8]) -> Start<'a> {
    Start {
        kem: "mlkem768",
        sender: [0xA0; FINGERPRINT_LEN],
        sender_device: [0xDA; DEVICE_ID_LEN],
        recipient: [0xB0; FINGERPRINT_LEN],
        recipient_device: [0xDB; DEVICE_ID_LEN],
        spk_id: 7,
        spk,
        ct0,
        rpk,
        sid: [0x51; SESSION_ID_LEN],
    }
}

fn flipped(x: &[u8]) -> Vec<u8> {
    let mut v = x.to_vec();
    v[0] ^= 1;
    v
}

/// EVERY FIELD OF A START REACHES ITS TRANSCRIPT: who started it and from which device, whom it is
/// for and which device, which prekey (its number and its key), the start's ciphertext, the first
/// ratchet key, the session id and the KEM's name. A start's keys therefore belong to that one start:
/// a session id or a device swapped in transit gives other keys, and the message does not open.
///
/// Seen red 2026-11-29 with `sid` left out of `transcript_input`: "the session id" failed (the
/// transcript did not change).
#[test]
fn every_field_of_a_start_reaches_its_transcript() {
    let (spk2, ct02, rpk2) = (flipped(&SPK), flipped(&CT0), flipped(&RPK));
    let b = base(&SPK, &CT0, &RPK);
    let mut seen = HashSet::new();
    seen.insert(b.transcript());
    let variants: Vec<(&str, Start)> = vec![
        ("the KEM's name", Start { kem: "xwing", ..b }),
        ("the sender", Start { sender: [0xA1; FINGERPRINT_LEN], ..b }),
        ("the sender's device", Start { sender_device: [0xDC; DEVICE_ID_LEN], ..b }),
        ("the recipient", Start { recipient: [0xB1; FINGERPRINT_LEN], ..b }),
        ("the recipient's device", Start { recipient_device: [0xDD; DEVICE_ID_LEN], ..b }),
        ("the prekey's number", Start { spk_id: 8, ..b }),
        ("the prekey", Start { spk: &spk2, ..b }),
        ("the start's ciphertext", Start { ct0: &ct02, ..b }),
        ("the first ratchet key", Start { rpk: &rpk2, ..b }),
        ("the session id", Start { sid: [0x52; SESSION_ID_LEN], ..b }),
        ("sender and recipient swapped", Start { sender: b.recipient, sender_device: b.recipient_device, recipient: b.sender, recipient_device: b.sender_device, ..b }),
    ];
    for (what, v) in variants {
        assert!(seen.insert(v.transcript()), "{what}: changing it must change the transcript");
    }
}

/// A BYTE MOVED FROM ONE FIELD TO THE NEXT CHANGES THE TRANSCRIPT: every variable-length field
/// carries its length, so `ct0 = 1 2 3, rpk = 4 5` and `ct0 = 1 2, rpk = 3 4 5` are different starts.
/// Without the lengths the two would hash the same bytes, and the KEM's sizes alone would have to
/// keep fields apart (they cannot across two KEMs).
///
/// Seen red 2026-11-29 with the length prefixes taken out of `transcript_input`: "ct0 and rpk"
/// failed.
#[test]
fn a_byte_moved_from_one_field_to_the_next_changes_the_transcript() {
    let a = base(&[1, 2, 3], &[4, 5, 6], &[7, 8]);
    assert_ne!(a.transcript(), base(&[1, 2, 3], &[4, 5], &[6, 7, 8]).transcript(), "ct0 and rpk");
    assert_ne!(a.transcript(), base(&[1, 2], &[3, 4, 5, 6], &[7, 8]).transcript(), "spk and ct0");
    let t = Turn { epoch_s: 1, epoch_r: 1, ct: &[1, 2, 3], rpk: &[4, 5] };
    assert_ne!(t.binding(), Turn { ct: &[1, 2], rpk: &[3, 4, 5], ..t }.binding(), "a turn's ct and rpk");
}

/// THE START'S SHARED SECRET AND ITS TRANSCRIPT EACH REACH BOTH FIRST KEYS: a different secret (the
/// KEM's work) or a different transcript (the start's facts) gives another root key and another
/// chain key, and the two keys of one start are not the same bytes.
///
/// Seen red 2026-11-29 with `init` deriving from `ss0` alone: "another transcript" failed.
#[test]
fn the_starts_secret_and_transcript_each_reach_both_first_keys() {
    let t = base(&SPK, &CT0, &RPK).transcript();
    let t2 = Start { sid: [0x52; SESSION_ID_LEN], ..base(&SPK, &CT0, &RPK) }.transcript();
    let (rk, ck) = init(&SharedSecret::new([1; 32]), &t);
    assert_ne!(rk.secret_bytes(), ck.secret_bytes(), "the root key is not the chain key");
    for (what, (rk2, ck2)) in [
        ("another shared secret", init(&SharedSecret::new([2; 32]), &t)),
        ("another transcript", init(&SharedSecret::new([1; 32]), &t2)),
    ] {
        assert_ne!(rk.secret_bytes(), rk2.secret_bytes(), "{what}: another root key");
        assert_ne!(ck.secret_bytes(), ck2.secret_bytes(), "{what}: another chain key");
    }
}

/// EVERY VALUE OF A CHANGE OF TURN REACHES THE NEW KEYS: the old root key, the fresh KEM secret, both
/// turn numbers, the ciphertext and the new ratchet key. The fresh secret is what heals a session
/// after its state was copied; the public values bind the turn to what its messages carry.
///
/// Seen red 2026-11-29 with `epoch_r` left out of `Turn::binding`: "the other device's turn number"
/// failed.
#[test]
fn every_value_of_a_change_of_turn_reaches_the_new_keys() {
    let turn = Turn { epoch_s: 2, epoch_r: 1, ct: &CT0, rpk: &RPK };
    let (ct2, rpk2) = (flipped(&CT0), flipped(&RPK));
    let step = |rk: [u8; 32], ss: [u8; 32], t: &Turn<'_>| {
        let (r, c) = RootKey(rk).step(&SharedSecret::new(ss), t);
        (*r.secret_bytes(), *c.secret_bytes())
    };
    let (r0, c0) = step([7; 32], [9; 32], &turn);
    assert_ne!(r0, c0, "the new root key is not the new chain key");
    let mut roots = HashSet::from([r0]);
    let mut chains = HashSet::from([c0]);
    for (what, (r, c)) in [
        ("the old root key", step([8; 32], [9; 32], &turn)),
        ("the fresh secret", step([7; 32], [10; 32], &turn)),
        ("the turn-taker's turn number", step([7; 32], [9; 32], &Turn { epoch_s: 3, ..turn })),
        ("the other device's turn number", step([7; 32], [9; 32], &Turn { epoch_r: 2, ..turn })),
        ("the ciphertext", step([7; 32], [9; 32], &Turn { ct: &ct2, ..turn })),
        ("the new ratchet key", step([7; 32], [9; 32], &Turn { rpk: &rpk2, ..turn })),
    ] {
        assert!(roots.insert(r), "{what}: another root key");
        assert!(chains.insert(c), "{what}: another chain key");
    }
}

/// A CHAIN NEVER REPEATS A KEY: over a thousand messages every message key, every chain key and
/// every AES key is new, and no message key is ever a chain key (the two keyed-hash inputs differ).
///
/// Seen red 2026-11-29 with CHAIN_NEXT set to CHAIN_MESSAGE: "a message key is never a chain key"
/// failed at the first message.
#[test]
fn a_chain_never_repeats_a_key() {
    let (_, mut ck) = init(&SharedSecret::new([3; 32]), &[4; 32]);
    let mut keys = HashSet::new();
    let mut aes = HashSet::new();
    keys.insert(*ck.secret_bytes());
    for n in 0..1000 {
        let (mk, next) = ck.next();
        assert_ne!(mk.secret_bytes(), next.secret_bytes(), "a message key is never a chain key (message {n})");
        assert!(keys.insert(*mk.secret_bytes()), "message {n}: a new message key");
        assert!(keys.insert(*next.secret_bytes()), "message {n}: a new chain key");
        let seal = mk.seal_key();
        assert!(aes.insert(*seal.key()), "message {n}: a new AES key");
        ck = next;
    }
}

/// THE DOMAIN STRINGS ARE DISTINCT AND VERSIONED: each derivation has its own context, all under
/// `hum/dm3/` (no other part of the project uses that prefix) and each ending in its own version.
///
/// Seen red 2026-11-29 with MSG_DOMAIN set to ROOT_DOMAIN's text: "four distinct contexts" failed.
#[test]
fn the_domain_strings_are_distinct_and_versioned() {
    let set: HashSet<&str> = DOMAINS.iter().copied().collect();
    assert_eq!(set.len(), DOMAINS.len(), "four distinct contexts");
    for d in DOMAINS {
        assert!(d.starts_with("hum/dm3/") && d.ends_with("/v1"), "{d}: hum/dm3/<step>/v1");
    }
    assert_ne!(CHAIN_MESSAGE, CHAIN_NEXT);
}

/// A SECRET IS NEVER PRINTED: Debug shows the type's name only, so a stray `{:?}` in a log line
/// cannot write a key into game.log (BUG-179 wrote file keys into it until 2026-10-10).
///
/// Seen red 2026-11-29 with `#[derive(Debug)]` in place of the hand-written Debug: "no key bytes in
/// a Debug line" failed.
#[test]
fn a_secret_is_never_printed() {
    let (rk, ck) = init(&SharedSecret::new([0xAB; 32]), &[0xCD; 32]);
    // A derived Debug would print the bytes in decimal: 0xAB is 171.
    let line = format!("{rk:?} {ck:?} {:?}", SharedSecret::new([0xAB; 32]));
    assert_eq!(line, "RootKey(..) ChainKey(..) SharedSecret(..)", "no key bytes in a Debug line");
    assert!(!line.contains("171"));
    let (mk, _) = ck.next();
    assert_eq!(format!("{mk:?}"), "MessageKey(..)");
    assert_eq!(format!("{:?}", mk.seal_key()), "SealKey(..)");
}

/// A ROLLED-BACK DEVICE CANNOT REPEAT A (KEY, NONCE) PAIR: a session state restored from an older
/// copy (a disk image, a virtual machine snapshot, a phone backup, a browser profile) steps the same
/// chain again and gets the very same message key and AES key, as it must (the chain is
/// deterministic, so the receiver can follow it). So the key schedule gives the AES key ONLY: a
/// [`SealKey`] is the 32-byte key and nothing else, and the nonce of every seal under it is the
/// sealer's own random draw, carried in the wrap (the design's 5.8). A derived nonce would make the
/// rolled-back device's second seal reuse key and nonce together, which in AES-GCM gives away the XOR
/// of the two content keys and the authentication key.
///
/// Seen red 2026-11-29 with the previous commit's SealKey, which also held a 12-byte nonce derived
/// from the message key: "a seal key holds the AES key and no nonce" failed (44 bytes, not 32).
#[test]
fn a_rolled_back_device_cannot_repeat_a_key_and_nonce() {
    let chain = || init(&SharedSecret::new([5; 32]), &[6; 32]).1;
    let (first, _) = chain().next();
    let (again, _) = chain().next();
    assert_eq!(first.seal_key().key(), again.seal_key().key(), "a rolled-back chain derives the same AES key");
    assert_eq!(std::mem::size_of::<SealKey>(), AES_KEY_LEN, "a seal key holds the AES key and no nonce");
}
