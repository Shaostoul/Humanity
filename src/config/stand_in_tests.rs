//! A TEST BUILD NEVER REACHES THE PERSON'S OWN FOLDERS (BUG-443, 2026-12-01).
//!
//! On 2026-12-01 a lib test wrote its own GuiState over the operator's real config.json: his saved
//! servers became a test's closed port, his name "Player", and his desktop identity (the encrypted
//! key, its salt, the PIN seed) was emptied. `AppConfig::config_path` found the OS settings folder
//! from a test build exactly as from the app, and the only guard was `keep_saves_off_disk`, which a
//! test had to remember to call. Since the phone menu work (2026-11-30) a chat room change saves the
//! settings, so every test that switched servers or rooms saved over the real file.
//!
//! So every resolver of the person's own folders answers, in a test build, a folder of the test
//! program's own in the system temp folder (`humanity_core::storage::test_stand_in_root`), and
//! everything that derives its folder from them (the stores beside config.json, the saves, the
//! direct messages) follows. This test pins each resolver.

use std::path::{Path, PathBuf};

/// The person's own folders on this platform, where the app keeps their settings and stores.
/// (Not %LOCALAPPDATA% on Windows: the system temp folder lives under it.)
fn persons_own_folders() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(appdata) = std::env::var_os("APPDATA").filter(|v| !v.is_empty()) {
        out.push(PathBuf::from(appdata));
    }
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        out.push(PathBuf::from(xdg));
    }
    if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        let home = PathBuf::from(home);
        out.push(home.join(".config"));
        out.push(home.join(".local").join("share"));
        out.push(home.join(".humanityos"));
        out.push(home.join("Library").join("Application Support"));
    }
    out
}

/// Seen RED 2026-12-01 on the code before the fix, run alone and again by lib-tests' rerun (`node
/// scripts/lib-tests.js config::stand_in_tests --crate humanity-engine`), the only test run before
/// the fix was in: "a test build reaches the person's own folders:
/// config.json (AppConfig::config_path): C:\Users\<name>\AppData\Roaming\HumanityOS\config.json;
/// the OS folder (storage::os_root): ...\AppData\Roaming\HumanityOS; game saves
/// (persistence::saves_dir): ...\AppData\Roaming\HumanityOS\saves; direct messages
/// (DmStore::store_dir): ...\AppData\Roaming\HumanityOS\dms; the weather map
/// (live_weather::cache_path): ...\AppData\Roaming\HumanityOS\cache\earth_weather.rg".
#[test]
fn a_test_build_never_reaches_the_persons_own_folders() {
    let temp = std::env::temp_dir();
    let own = persons_own_folders();
    let resolved: Vec<(&str, PathBuf)> = vec![
        ("config.json (AppConfig::config_path)", super::AppConfig::config_path()),
        ("the OS folder (storage::os_root)", humanity_core::storage::os_root().unwrap_or_default()),
        ("game saves (persistence::saves_dir)", humanity_systems::persistence::saves_dir()),
        ("direct messages (DmStore::store_dir)", crate::net::dm_store::DmStore::store_dir()),
        ("the weather map (live_weather::cache_path)", crate::net::live_weather::cache_path()),
    ];
    let inside = |p: &Path, root: &Path| p.starts_with(root);
    let reached: Vec<String> = resolved
        .iter()
        .filter(|(_, p)| !inside(p, &temp) || own.iter().any(|o| inside(p, o)))
        .map(|(what, p)| format!("{what}: {}", p.display()))
        .collect();
    assert!(reached.is_empty(), "a test build reaches the person's own folders: {}", reached.join("; "));
}
