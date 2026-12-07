//! THE KEY SCHEDULE'S VECTORS (2026-11-29): one whole conversation's keys, every intermediate value,
//! from fixed inputs, in scripts/tests/fixtures/dm-v3/key-schedule-v1.json. This crate's tests hold
//! the code to them; the website's test (scripts/tests/dm3-key-schedule.test.js) recomputes every
//! value from the design's section 5.8 with an independent BLAKE3 and ML-KEM (the vendored noble
//! bundle), so the vectors, the text of the specification and this code are held to one another,
//! and an outside reviewer can check the vectors without reading Rust (the design's section 15).
//!
//! The conversation: person A's device starts a session with person B's device (B's prekey 7, the
//! start's encapsulation, A's first ratchet key) and sends three messages; B's device takes a turn
//! (encapsulating to A's ratchet key) and sends two; A takes a turn and sends two; B one more. Every
//! KEM value is a real ML-KEM-768 value made from fixed seeds and fixed randomness (ml-kem's
//! `from_seed` and fixed-randomness encapsulation, as `humanity_protocol::pq_crypto` and its ACVP
//! tests use them), every encapsulation is opened by the device it was made to, so the two devices
//! of the conversation reach each key the same way, and each person's fingerprint is that of their
//! real ML-DSA-65 identity (the project's derivation, `hum/dilithium3/v1`, written out below so this
//! crate depends on no crate of ours, even in its tests: it is compiled to WebAssembly on its own).
//!
//!   node scripts/lib-tests.js --crate humanity-dm write_the_vectors --ignored
//!
//! rewrites the file: only for an intended change of the key schedule, made on both sides of the
//! specification at once.

use super::*;
use ml_dsa::{signature::Keypair, MlDsa65, SigningKey};
use ml_kem::{
    array::Array,
    kem::{Decapsulate, FromSeed, Key, KeyExport},
    DecapsulationKey, EncapsulationKey, MlKem768,
};
use serde_json::{json, Value};

const KEM: &str = "mlkem768";
const A_MASTER_BYTE: u8 = 11;
const B_MASTER_BYTE: u8 = 22;
const A_DEVICE: [u8; DEVICE_ID_LEN] = [0xDA; DEVICE_ID_LEN];
const B_DEVICE: [u8; DEVICE_ID_LEN] = [0xDB; DEVICE_ID_LEN];
const SID: [u8; SESSION_ID_LEN] = [0x51; SESSION_ID_LEN];
const SPK_ID: u32 = 7;
/// B's device's prekey: an ML-KEM-768 key pair from this 64-byte seed (random in the app).
const SPK_SEED: [u8; 64] = [0x5B; 64];
/// The start: A's first ratchet key's seed and the encapsulation's randomness.
const START_RPK_SEED: [u8; 64] = [0xA1; 64];
const START_M: [u8; 32] = [0x01; 32];
/// Messages A sends on the start's chain.
const START_MESSAGES: usize = 3;

/// One change of turn: who takes it, the new ratchet key's seed, the encapsulation's randomness and
/// how many messages are sent on its chain.
struct TurnIn {
    by: &'static str,
    epoch_s: u32,
    epoch_r: u32,
    rpk_seed: [u8; 64],
    m: [u8; 32],
    messages: usize,
}

const TURNS: [TurnIn; 3] = [
    TurnIn { by: "b", epoch_s: 1, epoch_r: 1, rpk_seed: [0xB1; 64], m: [0x02; 32], messages: 2 },
    TurnIn { by: "a", epoch_s: 2, epoch_r: 1, rpk_seed: [0xA2; 64], m: [0x03; 32], messages: 2 },
    TurnIn { by: "b", epoch_s: 2, epoch_r: 2, rpk_seed: [0xB2; 64], m: [0x04; 32], messages: 1 },
];

/// The vectors' path: the copy HOS_DM3_VECTORS names when it is set (how a changed copy is run to
/// see the test red; the website's test reads the same variable), else the repo's.
fn vectors_path() -> std::path::PathBuf {
    match std::env::var_os("HOS_DM3_VECTORS") {
        Some(p) => std::path::PathBuf::from(p),
        None => std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/dm-v3/key-schedule-v1.json"),
    }
}

fn h(bytes: &[u8]) -> String {
    hex::encode(bytes)
}

/// The fingerprint of the identity the recovery phrase `[master_byte; 32]` makes: the ML-DSA-65 key
/// from the seed BLAKE3 `derive_key("hum/dilithium3/v1", phrase)` (humanity_protocol::pq_crypto's
/// `derive_dilithium_seed` and `DilithiumKeypair::from_seed`, pinned by pq-kat to the website's).
fn fingerprint_of(master_byte: u8) -> [u8; FINGERPRINT_LEN] {
    let seed = blake3::derive_key("hum/dilithium3/v1", &[master_byte; 32]);
    let sk = SigningKey::<MlDsa65>::from_seed(&Array::from(seed));
    identity_fingerprint(sk.verifying_key().encode().as_slice())
}

/// An ML-KEM-768 key pair from a 64-byte seed (FIPS 203 ML-KEM.KeyGen_internal(d, z)).
struct KemPair {
    dk: DecapsulationKey<MlKem768>,
    ek: EncapsulationKey<MlKem768>,
}

impl KemPair {
    fn public_key(&self) -> Vec<u8> {
        self.ek.to_bytes().to_vec()
    }

    fn decapsulate(&self, ct: &[u8]) -> [u8; 32] {
        let ct_arr = Array::try_from(ct).expect("a 1088-byte ciphertext");
        let mut out = [0u8; 32];
        out.copy_from_slice(self.dk.decapsulate(&ct_arr).as_slice());
        out
    }
}

fn kem_pair(seed: &[u8; 64]) -> KemPair {
    let (dk, ek) = MlKem768::from_seed(&Array::from(*seed));
    KemPair { dk, ek }
}

/// ML-KEM-768 encapsulation from fixed randomness `m` (FIPS 203 ML-KEM.Encaps_internal, which
/// humanity-protocol's ACVP tests hold to NIST's vectors). Public in ml-kem 0.3.4, documented only
/// under its `hazmat` feature (off): used in tests and nowhere else.
fn encapsulate_from(ek: &[u8], m: &[u8; 32]) -> (Vec<u8>, [u8; 32]) {
    let key_arr: Key<EncapsulationKey<MlKem768>> = Array::try_from(ek).expect("a 1184-byte key");
    let ek = EncapsulationKey::<MlKem768>::new(&key_arr).expect("a valid key");
    let (ct, ss) = ek.encapsulate_deterministic(&Array::from(*m));
    let mut out = [0u8; 32];
    out.copy_from_slice(ss.as_slice());
    (ct.as_slice().to_vec(), out)
}

/// `count` messages on a chain: each message's key, its AES key and the chain key after. (No nonce:
/// the nonce of each seal is the sealer's random draw, carried in the wrap, 5.8.)
fn messages(mut ck: ChainKey, count: usize) -> (Vec<Value>, ChainKey) {
    let mut out = Vec::new();
    for n in 0..count {
        let (mk, next) = ck.next();
        let mk_hex = h(mk.secret_bytes());
        let seal = mk.seal_key();
        out.push(json!({
            "n": n,
            "mk_hex": mk_hex,
            "aes_key_hex": h(seal.key()),
            "ck_hex": h(next.secret_bytes()),
        }));
        ck = next;
    }
    (out, ck)
}

/// The whole conversation's vectors, computed now by this crate from the constants above.
fn vectors_now() -> Value {
    let a_fp = fingerprint_of(A_MASTER_BYTE);
    let b_fp = fingerprint_of(B_MASTER_BYTE);
    let spk = kem_pair(&SPK_SEED);
    let start_rpk = kem_pair(&START_RPK_SEED);
    let (ct0, ss0_bytes) = encapsulate_from(&spk.public_key(), &START_M);
    // B's device opens the start with its prekey secret and reaches the same secret.
    assert_eq!(spk.decapsulate(&ct0), ss0_bytes, "B's device opens the start");
    let spk_pub = spk.public_key();
    let rpk_a1 = start_rpk.public_key();
    let start = Start {
        kem: KEM,
        sender: a_fp,
        sender_device: A_DEVICE,
        recipient: b_fp,
        recipient_device: B_DEVICE,
        spk_id: SPK_ID,
        spk: &spk_pub,
        ct0: &ct0,
        rpk: &rpk_a1,
        sid: SID,
    };
    let transcript = start.transcript();
    let (rk, ck) = init(&SharedSecret::new(ss0_bytes), &transcript);
    let start_json = json!({
        "rpk_seed_hex": h(&START_RPK_SEED),
        "rpk_hex": h(&rpk_a1),
        "m_hex": h(&START_M),
        "ct0_hex": h(&ct0),
        "ss0_hex": h(&ss0_bytes),
        "transcript_input_hex": h(&start.transcript_input()),
        "transcript_hex": h(&transcript),
        "rk_hex": h(rk.secret_bytes()),
        "ck_hex": h(ck.secret_bytes()),
    });
    let (start_msgs, _) = messages(ck, START_MESSAGES);
    let mut turns = vec![json!({ "by": "a", "epoch_s": 1, "chain": "start", "messages": start_msgs })];

    // Each turn encapsulates to the other device's newest ratchet key: A's turn-1 key first.
    let mut rk = rk;
    let mut peer_newest = start_rpk;
    for t in &TURNS {
        let own = kem_pair(&t.rpk_seed);
        let own_pub = own.public_key();
        let (ct, ss_bytes) = encapsulate_from(&peer_newest.public_key(), &t.m);
        assert_eq!(peer_newest.decapsulate(&ct), ss_bytes, "the other device opens turn {} of {}", t.epoch_s, t.by);
        let turn = Turn { epoch_s: t.epoch_s, epoch_r: t.epoch_r, ct: &ct, rpk: &own_pub };
        let binding = turn.binding();
        let (next_rk, ck) = rk.step(&SharedSecret::new(ss_bytes), &turn);
        let rk_hex = h(next_rk.secret_bytes());
        let ck_hex = h(ck.secret_bytes());
        let (msgs, _) = messages(ck, t.messages);
        turns.push(json!({
            "by": t.by,
            "epoch_s": t.epoch_s,
            "epoch_r": t.epoch_r,
            "rpk_seed_hex": h(&t.rpk_seed),
            "rpk_hex": h(&own_pub),
            "m_hex": h(&t.m),
            "ct_hex": h(&ct),
            "ss_hex": h(&ss_bytes),
            "binding_len": binding.len(),
            "binding_blake3": h(blake3::hash(&binding).as_bytes()),
            "rk_hex": rk_hex,
            "ck_hex": ck_hex,
            "messages": msgs,
        }));
        rk = next_rk;
        peer_newest = own;
    }

    json!({
        "about": "DM sessions v3, the key schedule (docs/design/dm-forward-secrecy.md section 5.8): one conversation's every key from fixed inputs. \
                  A's device starts a session with B's device and sends 3 messages; B takes a turn and sends 2; A takes a turn and sends 2; B sends 1. \
                  KEM values are real ML-KEM-768 values from the seeds given (keygen from a 64-byte seed, encapsulation from a 32-byte m). \
                  Fingerprints are BLAKE3 of the ML-DSA-65 public key of the master seed [byte; 32]. Hex throughout.",
        "written_by": "crates/humanity-dm/src/key_schedule_vectors.rs write_the_vectors",
        "checked_by": ["crates/humanity-dm/src/key_schedule_vectors.rs", "scripts/tests/dm3-key-schedule.test.js"],
        "kem": KEM,
        "version": VERSION,
        "domains": { "start": START_DOMAIN, "init": INIT_DOMAIN, "root": ROOT_DOMAIN, "msg": MSG_DOMAIN },
        "chain_bytes": { "message": CHAIN_MESSAGE, "next": CHAIN_NEXT },
        "a": { "master_byte": A_MASTER_BYTE, "device_hex": h(&A_DEVICE), "fingerprint_hex": h(&a_fp) },
        "b": { "master_byte": B_MASTER_BYTE, "device_hex": h(&B_DEVICE), "fingerprint_hex": h(&b_fp) },
        "sid_hex": h(&SID),
        "spk_id": SPK_ID,
        "spk_seed_hex": h(&SPK_SEED),
        "spk_hex": h(&spk_pub),
        "start": start_json,
        "turns": turns,
    })
}

/// The first place two JSON values differ, as a path (`turns[2].messages[0].mk_hex`), or None.
fn first_difference(want: &Value, got: &Value, path: &str) -> Option<String> {
    match (want, got) {
        (Value::Object(w), Value::Object(g)) => {
            for k in w.keys().chain(g.keys()) {
                let p = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
                match (w.get(k), g.get(k)) {
                    (Some(a), Some(b)) => {
                        if let Some(d) = first_difference(a, b, &p) {
                            return Some(d);
                        }
                    }
                    _ => return Some(format!("{p} (present on one side only)")),
                }
            }
            None
        }
        (Value::Array(w), Value::Array(g)) => {
            if w.len() != g.len() {
                return Some(format!("{path} (length {} pinned, {} now)", w.len(), g.len()));
            }
            w.iter().zip(g).enumerate().find_map(|(i, (a, b))| first_difference(a, b, &format!("{path}[{i}]")))
        }
        _ if want == got => None,
        _ => Some(format!("{path}: pinned {want}, now {got}")),
    }
}

/// WRITES scripts/tests/fixtures/dm-v3/key-schedule-v1.json. Run only for an intended change of the
/// key schedule (see the module's notes).
#[test]
#[ignore = "writes scripts/tests/fixtures/dm-v3/key-schedule-v1.json; run: node scripts/lib-tests.js --crate humanity-dm write_the_vectors --ignored"]
fn write_the_vectors() {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/dm-v3/key-schedule-v1.json");
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("the folder");
    std::fs::write(&path, format!("{}\n", serde_json::to_string_pretty(&vectors_now()).expect("JSON"))).expect("written");
}

/// EVERY KEY OF THE PINNED CONVERSATION IS WHAT THIS CRATE DERIVES: the fingerprints, the prekey,
/// the start's encapsulation, transcript input and hash, the first root and chain keys, every
/// change of turn's binding and new keys, and every message's key, AES key and following chain key.
/// A change to any derivation, encoding, domain string or order fails here, naming the first value
/// that moved; so does a vectors file with a turn or a message missing (the arrays' lengths).
///
/// Seen red 2026-11-29 with one hex digit of `turns[2].messages[1].nonce_hex` changed in a copy of
/// the vectors (HOS_DM3_VECTORS; the field the first version had); with CHAIN_NEXT set to
/// CHAIN_MESSAGE in the source: "chain_bytes.next: pinned 2, now 1"; with MSG_DOMAIN set to the root
/// step's text: "domains.msg: pinned \"hum/dm3/msg/v1\""; and, after the nonce left the vectors, with
/// one hex digit of `turns[2].messages[1].aes_key_hex` changed in a copy, and with
/// `turns[2].messages` emptied in a copy: "turns[2].messages (length 0 pinned, 2 now)".
#[test]
fn every_key_of_the_pinned_conversation_is_what_this_crate_derives() {
    let path = vectors_path();
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{} is there: {e}", path.display()));
    let pinned: Value = serde_json::from_str(&text).expect("the vectors are JSON");
    if let Some(d) = first_difference(&pinned, &vectors_now(), "") {
        panic!("the key schedule moved: {d}");
    }
}
