//! AN IDENTITY NEVER VANISHES WITHOUT A COPY (BUG-443, 2026-12-01).
//!
//! A save that would replace a config.json holding the desktop identity (a non-empty
//! `encrypted_private_key`, the passphrase vault, or `pin_encrypted_seed`, the PIN unlock's copy)
//! with one where that field is empty first keeps the file it replaces, whole, beside it as
//! [`KEPT_FILE`], and logs a warning naming that file. It never blocks the save: an intended
//! sign-out or erase still empties config.json; the kept copy is what lets a mistaken one be undone.
//! Both save paths reach it (`save_order::write`, which `AppConfig::save_at` and the writer thread
//! behind `AppConfig::save_soon` both call).
//!
//! On 2026-12-01 a lib test saved its own settings over the person's real config.json and emptied
//! all three identity fields; nothing kept the file it replaced. The test builds now never reach
//! that file (config/stand_in_tests.rs); this is the defence for whatever else ever does.
//!
//! The old file is read only as text and parsed for the two fields; their values are never logged.

use std::path::Path;

/// The copy's name, beside config.json.
pub(super) const KEPT_FILE: &str = "config.identity-kept.json";

/// The fields whose loss loses the identity.
const IDENTITY_FIELDS: [&str; 2] = ["encrypted_private_key", "pin_encrypted_seed"];

/// Each identity field's value in a config file's text: true where it holds something. A text
/// that does not parse holds nothing.
fn held(text: &str) -> [bool; 2] {
    let parsed: Option<serde_json::Value> = serde_json::from_str(text).ok();
    IDENTITY_FIELDS.map(|field| {
        parsed
            .as_ref()
            .and_then(|v| v.get(field))
            .and_then(|v| v.as_str())
            .is_some_and(|s| !s.is_empty())
    })
}

/// Before `new_json` replaces the file at `path`: if the file holds an identity field that
/// `new_json` leaves empty, write the file whole to [`KEPT_FILE`] beside it and say so.
pub(super) fn keep_if_dropped(path: &Path, new_json: &str) {
    let after = held(new_json);
    if after.iter().all(|&h| h) {
        return;
    }
    let Ok(old) = std::fs::read_to_string(path) else {
        return;
    };
    let before = held(&old);
    let dropped = before.iter().zip(after.iter()).any(|(&b, &a)| b && !a);
    if !dropped {
        return;
    }
    let kept = path.with_file_name(KEPT_FILE);
    match humanity_core::atomic_write::write_atomic(&kept, old.as_bytes()) {
        Ok(_) => log::warn!(
            "This save empties the desktop identity in {}; the file it replaces is kept whole at {}",
            path.display(),
            kept.display()
        ),
        Err(e) => log::warn!(
            "This save empties the desktop identity in {}, and keeping a copy at {} failed: {e}",
            path.display(),
            kept.display()
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::super::AppConfig;
    use super::KEPT_FILE;
    use std::path::Path;

    /// A stand-in for a vault (base64 of "test-vault"), never a real key.
    const VAULT: &str = "dGVzdC12YXVsdA==";

    /// Save `config` to `path` until the file holds it. `save_order` drops a save that reaches
    /// the disk after a later-numbered one, and other tests' saves (to their own folders) take
    /// numbers too, so one try can be dropped by a save that has nothing to do with this file.
    fn save_until_written(config: &AppConfig, path: &Path) {
        for _ in 0..50 {
            config.save_at(path);
            let on_disk: Option<AppConfig> =
                std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok());
            if let Some(c) = on_disk {
                if c.encrypted_private_key == config.encrypted_private_key
                    && c.pin_encrypted_seed == config.pin_encrypted_seed
                    && c.user_name == config.user_name
                {
                    return;
                }
            }
        }
        panic!("the save to {} never landed", path.display());
    }

    /// (b) Saving a keyless config over a keyed one leaves the keyed file whole in the kept copy,
    /// and the save itself still lands (it is never blocked), for each of the two fields.
    ///
    /// Seen RED 2026-12-01 with the drop check inverted (`b && a` in `keep_if_dropped`, so a drop
    /// kept nothing), and again run alone: "no kept copy after the encrypted_private_key was
    /// emptied".
    #[test]
    fn saving_a_keyless_config_over_a_keyed_one_keeps_the_keyed_file() {
        for field in ["encrypted_private_key", "pin_encrypted_seed"] {
            let dir = humanity_core::test_temp::dir("identity_kept_b");
            let path = dir.join("config.json");
            let mut keyed = AppConfig::default();
            keyed.user_name = "Keyed".into();
            match field {
                "encrypted_private_key" => keyed.encrypted_private_key = VAULT.into(),
                _ => keyed.pin_encrypted_seed = VAULT.into(),
            }
            save_until_written(&keyed, &path);
            assert!(!dir.join(KEPT_FILE).exists(), "a first save over no file kept a copy");

            let mut keyless = AppConfig::default();
            keyless.user_name = "Player".into();
            save_until_written(&keyless, &path);

            let kept = std::fs::read_to_string(dir.join(KEPT_FILE))
                .unwrap_or_else(|_| panic!("no kept copy after the {field} was emptied"));
            let kept: serde_json::Value = serde_json::from_str(&kept).expect("the kept copy is not whole JSON");
            assert_eq!(kept[field], VAULT, "the kept copy does not hold the {field}");
            assert_eq!(kept["user_name"], "Keyed", "the kept copy is not the file that was replaced");
            let now: AppConfig = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            assert!(now.encrypted_private_key.is_empty() && now.pin_encrypted_seed.is_empty(), "the save was blocked");
        }
    }

    /// (c) A save that keeps the key (a setting changed) writes no kept copy.
    ///
    /// Seen RED 2026-12-01 with the drop check inverted (`b && a` in `keep_if_dropped`), and again
    /// run alone: "a save that keeps the identity wrote a kept copy".
    #[test]
    fn a_save_that_keeps_the_key_writes_no_kept_copy() {
        let dir = humanity_core::test_temp::dir("identity_kept_c");
        let path = dir.join("config.json");
        let mut keyed = AppConfig::default();
        keyed.encrypted_private_key = VAULT.into();
        keyed.user_name = "Before".into();
        save_until_written(&keyed, &path);
        keyed.user_name = "After".into();
        save_until_written(&keyed, &path);
        assert!(!dir.join(KEPT_FILE).exists(), "a save that keeps the identity wrote a kept copy");
    }
}
