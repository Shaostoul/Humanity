//! AN IDENTITY NEVER VANISHES WITHOUT A COPY (BUG-443, 2026-12-01).
//!
//! A save that would replace a config.json holding the desktop identity (a non-empty
//! `encrypted_private_key`, the passphrase vault, or `pin_encrypted_seed`, the PIN unlock's copy)
//! with one where that field is empty first keeps the file it replaces, whole, beside it as
//! [`KEPT_FILE`], and logs a warning naming that file. It never blocks the save.
//! Both save paths reach it (`save_order::write`, which `AppConfig::save_at` and the writer thread
//! behind `AppConfig::save_soon` both call).
//!
//! Since the identity moved into its own file (config/identity_file.rs, 2026-12-01) no settings
//! save writes those fields at all, so every save drops them from an old config.json that still
//! holds them. That is the one-time move's last step, and it keeps no copy when identity.json
//! beside holds the same identity (the move landed). When it does not (the move failed, or an
//! older build wrote another identity into config.json), the old file is kept, and the start
//! screen offers it back (gui/widgets/identity_restore.rs).
//!
//! On 2026-12-01 a lib test saved its own settings over the person's real config.json and emptied
//! all three identity fields; nothing kept the file it replaced. The test builds now never reach
//! that file (config/stand_in_tests.rs); this is the defence for whatever else ever does.
//!
//! The old file is read only as text and parsed for the two fields; their values are never logged.

use std::path::Path;

/// The copy's name, beside config.json.
pub(crate) const KEPT_FILE: &str = "config.identity-kept.json";

/// The fields whose loss loses the identity.
const IDENTITY_FIELDS: [&str; 2] = ["encrypted_private_key", "pin_encrypted_seed"];

/// Each identity field's value in a config file's text (empty where it holds nothing). A text
/// that does not parse holds nothing.
fn held(text: &str) -> [String; 2] {
    let parsed: Option<serde_json::Value> = serde_json::from_str(text).ok();
    IDENTITY_FIELDS.map(|field| {
        parsed
            .as_ref()
            .and_then(|v| v.get(field))
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string()
    })
}

/// Before `new_json` replaces the file at `path`: if the file holds an identity field that
/// `new_json` leaves empty, and identity.json beside does not hold that same value, write the file
/// whole to [`KEPT_FILE`] beside it and say so.
pub(super) fn keep_if_dropped(path: &Path, new_json: &str) {
    let after = held(new_json);
    if after.iter().all(|v| !v.is_empty()) {
        return;
    }
    let Ok(old) = std::fs::read_to_string(path) else {
        return;
    };
    let before = held(&old);
    let dropped: Vec<usize> = (0..2).filter(|&i| !before[i].is_empty() && after[i].is_empty()).collect();
    if dropped.is_empty() {
        return;
    }
    // Safe in identity.json already (the one-time move landed): nothing is lost.
    if let super::identity_file::Read::Held(id) = super::identity_file::read_at(&super::identity_file::path_beside(path)) {
        let there = [id.encrypted_private_key, id.pin_encrypted_seed];
        if dropped.iter().all(|&i| there[i] == before[i]) {
            return;
        }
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

    /// An old config.json (before identity.json), holding `field`, written as text.
    fn old_config_holding(path: &Path, field: &str) {
        let text = serde_json::json!({ "user_name": "Keyed", field: VAULT }).to_string();
        std::fs::write(path, text).unwrap();
    }

    /// Save `config` to `path` until the file holds it (its user_name). `save_order` drops a save
    /// that reaches the disk after a later-numbered one, and other tests' saves (to their own
    /// folders) take numbers too, so one try can be dropped by a save that has nothing to do with
    /// this file.
    fn save_until_written(config: &AppConfig, path: &Path) {
        for _ in 0..50 {
            config.save_at(path);
            let on_disk: Option<serde_json::Value> =
                std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok());
            if on_disk.is_some_and(|v| v["user_name"] == config.user_name.as_str()) {
                return;
            }
        }
        panic!("the save to {} never landed", path.display());
    }

    /// (b) A settings save over an old config.json that holds the identity, with no identity.json
    /// beside it, leaves the old file whole in the kept copy, and the save itself still lands
    /// (it is never blocked), for each of the two fields.
    ///
    /// Seen RED 2026-12-01 with the drop check inverted (`b && a` in `keep_if_dropped`, so a drop
    /// kept nothing), and again run alone: "no kept copy after the encrypted_private_key was
    /// emptied". Rewritten the same day for identity.json (a settings save can no longer write
    /// the fields, so the old file is written as text).
    #[test]
    fn saving_a_keyless_config_over_a_keyed_one_keeps_the_keyed_file() {
        for field in ["encrypted_private_key", "pin_encrypted_seed"] {
            let dir = humanity_core::test_temp::dir("identity_kept_b");
            let path = dir.join("config.json");
            old_config_holding(&path, field);

            let mut keyless = AppConfig::default();
            keyless.user_name = "Player".into();
            save_until_written(&keyless, &path);

            let kept = std::fs::read_to_string(dir.join(KEPT_FILE))
                .unwrap_or_else(|_| panic!("no kept copy after the {field} was emptied"));
            let kept: serde_json::Value = serde_json::from_str(&kept).expect("the kept copy is not whole JSON");
            assert_eq!(kept[field], VAULT, "the kept copy does not hold the {field}");
            assert_eq!(kept["user_name"], "Keyed", "the kept copy is not the file that was replaced");
            let now = std::fs::read_to_string(&path).unwrap();
            assert!(!now.contains(field) && now.contains("Player"), "the save was blocked, or wrote the identity: {now}");
        }
    }

    /// (c) The save that drops the identity from an old config.json keeps no copy when
    /// identity.json beside holds that same identity (the one-time move landed).
    ///
    /// Seen RED 2026-12-01 with the move skipped (the `lay_over` call in `AppConfig::load_from`
    /// commented out, so identity.json never held it): "the move's last save kept a copy of an
    /// identity already safe in identity.json".
    #[test]
    fn the_save_after_the_move_keeps_no_copy() {
        let dir = humanity_core::test_temp::dir("identity_kept_c");
        let path = dir.join("config.json");
        old_config_holding(&path, "encrypted_private_key");
        let moved = AppConfig::load_from(&path).expect("the old config loads");
        assert_eq!(moved.encrypted_private_key, VAULT, "the load lost the identity");
        let mut after = moved.clone();
        after.user_name = "After".into();
        save_until_written(&after, &path);
        assert!(
            !dir.join(KEPT_FILE).exists(),
            "the move's last save kept a copy of an identity already safe in identity.json"
        );
    }
}
