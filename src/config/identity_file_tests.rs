//! The identity in its own file (config/identity_file.rs, 2026-12-01).

use super::super::AppConfig;
use super::*;

/// Stand-ins for vaults (base64 text), never real keys.
const VAULT_A: &str = "dmF1bHQtQQ==";
const VAULT_B: &str = "dmF1bHQtQg==";

fn identity(pk: &str, vault: &str) -> Identity {
    Identity {
        public_key_hex: pk.into(),
        encrypted_private_key: vault.into(),
        key_salt: format!("salt-{pk}"),
        key_iterations: 600_000,
        pin_encrypted_seed: format!("pin-{pk}"),
        pin_salt: format!("pinsalt-{pk}"),
        ..Default::default()
    }
}

/// Save `config` to `path` until the file holds its user_name (`save_order` may drop one try for
/// a later-numbered save of another test's folder; identity_kept.rs says why).
fn save_until_written(config: &AppConfig, path: &Path) {
    for _ in 0..50 {
        config.save_at(path);
        let on_disk: Option<serde_json::Value> = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok());
        if on_disk.is_some_and(|v| v["user_name"] == config.user_name.as_str()) {
            return;
        }
    }
    panic!("the save to {} never landed", path.display());
}

/// (1) AN ORDINARY SETTINGS SAVE CANNOT CHANGE THE IDENTITY: with identity A in identity.json, a
/// settings save of a config whose in-memory identity is B, and then one whose identity is empty
/// (the 2026-12-01 test's save), leave A in place: the next load reads A, identity.json is
/// unchanged, and config.json holds none of the identity's fields.
///
/// Seen RED 2026-12-01 with identity.json not laid over a load (the `lay_over` call in
/// `AppConfig::load_from` commented out, so a load reads config.json alone, as before
/// identity.json): "a settings save changed the identity" (left the empty identity, right A).
#[test]
fn an_ordinary_settings_save_cannot_change_the_identity() {
    let dir = humanity_core::test_temp::dir("identity_file_1");
    let config = dir.join("config.json");
    let a = identity("aaaa", VAULT_A);
    save_at(&path_beside(&config), &a, "test: made").unwrap();
    let file_before = std::fs::read(path_beside(&config)).unwrap();

    let mut other = AppConfig::default();
    other.user_name = "Other".into();
    identity("bbbb", VAULT_B).lay_into(&mut other);
    save_until_written(&other, &config);
    let mut emptied = AppConfig::default();
    emptied.user_name = "Player".into();
    save_until_written(&emptied, &config);

    let loaded = AppConfig::load_from(&config).expect("the config loads");
    assert_eq!(Identity::of_config(&loaded), a, "a settings save changed the identity");
    assert_eq!(std::fs::read(path_beside(&config)).unwrap(), file_before, "a settings save wrote identity.json");
    let text = std::fs::read_to_string(&config).unwrap();
    for field in ["public_key_hex", "encrypted_private_key", "key_salt", "key_iterations", "auto_unlock_mode", "pin_encrypted_seed", "pin_salt"] {
        assert!(!text.contains(field), "config.json holds the identity's {field}: {text}");
    }
}

/// (2) THE ONE-TIME MOVE (an active migration, remove at v1.0): an old config.json that holds the
/// identity loads with that identity, identity.json then holds exactly it, and after the next
/// settings save config.json holds none of it while a fresh load still reads it.
///
/// Seen RED 2026-12-01 with the move skipped (the `lay_over` call in `AppConfig::load_from`
/// commented out): "the move wrote no identity.json (Missing)".
#[test]
fn the_one_time_move_reads_back_the_same_identity() {
    let dir = humanity_core::test_temp::dir("identity_file_2");
    let config = dir.join("config.json");
    let old = serde_json::json!({
        "user_name": "Old",
        "public_key_hex": "cccc",
        "encrypted_private_key": VAULT_A,
        "key_salt": "salt-c",
        "key_iterations": 600000,
        "auto_unlock_mode": "keychain_pin",
        "pin_encrypted_seed": "pin-c",
        "pin_salt": "pinsalt-c",
    });
    std::fs::write(&config, old.to_string()).unwrap();
    let want = Identity {
        public_key_hex: "cccc".into(),
        encrypted_private_key: VAULT_A.into(),
        key_salt: "salt-c".into(),
        key_iterations: 600_000,
        auto_unlock_mode: humanity_core::auto_unlock::AutoUnlockMode::KeychainPin,
        pin_encrypted_seed: "pin-c".into(),
        pin_salt: "pinsalt-c".into(),
    };

    let loaded = AppConfig::load_from(&config).expect("the old config loads");
    assert_eq!(Identity::of_config(&loaded), want, "the load lost the identity");
    match read_at(&path_beside(&config)) {
        Read::Held(moved) => assert_eq!(moved, want, "identity.json does not hold the old identity"),
        other => panic!("the move wrote no identity.json ({other:?})"),
    }

    save_until_written(&loaded, &config);
    let text = std::fs::read_to_string(&config).unwrap();
    assert!(!text.contains("encrypted_private_key") && text.contains("Old"), "config.json still holds the identity: {text}");
    let again = AppConfig::load_from(&config).expect("the config loads again");
    assert_eq!(Identity::of_config(&again), want, "the identity is gone after the move's last save");
}

/// (3) AN IDENTITY ACTION THAT REPLACES A NON-EMPTY IDENTITY KEEPS A COPY: another identity over
/// A keeps A; a passphrase change (same public key, new vault) keeps nothing; emptying keeps the
/// identity it empties; and only the newest three copies stay.
///
/// Seen RED 2026-12-01 with the replace check inverted (`old.same_as(new)` without the `!` in
/// `keep_if_replaced`): "replacing identity A with B kept no copy of A".
#[test]
fn an_identity_action_replacing_a_non_empty_identity_keeps_a_copy() {
    let dir = humanity_core::test_temp::dir("identity_file_3");
    let file = dir.join(FILE);
    let kept = |n: u64| -> Identity {
        match read_at(&dir.join(format!("{KEPT_PREFIX}{n}.json"))) {
            Read::Held(id) => id,
            other => panic!("no kept copy {n} ({other:?})"),
        }
    };
    let a = identity("aaaa", VAULT_A);
    save_at(&file, &a, "test: made").unwrap();
    assert!(kept_copies(&dir).is_empty(), "a first identity kept a copy");

    let b = identity("bbbb", VAULT_B);
    save_at(&file, &b, "test: another identity").unwrap();
    assert_eq!(kept_copies(&dir).len(), 1, "replacing identity A with B kept no copy of A");
    assert_eq!(kept(1), a, "the kept copy is not identity A");

    let mut b_new_passphrase = b.clone();
    b_new_passphrase.encrypted_private_key = "bmV3LXZhdWx0".into();
    save_at(&file, &b_new_passphrase, "test: passphrase changed").unwrap();
    assert_eq!(kept_copies(&dir).len(), 1, "a passphrase change kept a copy (the old passphrase's vault)");

    save_at(&file, &Identity::default(), "test: emptied").unwrap();
    assert_eq!(kept(2), b_new_passphrase, "emptying the identity kept no copy of it");

    // dddd over the empty file keeps nothing; eeee keeps dddd (3), ffff keeps eeee (4).
    for pk in ["dddd", "eeee", "ffff"] {
        save_at(&file, &identity(pk, &format!("vault-{pk}")), "test: more").unwrap();
    }
    let left: Vec<u64> = kept_copies(&dir).into_iter().map(|(n, _)| n).collect();
    assert_eq!(left, vec![2, 3, 4], "not the newest three copies");
}
