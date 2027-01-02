//! Settings-persistence lint (2026-07-30).
//!
//! A setting is only real if it survives a restart. That means making the whole
//! round trip:
//!
//!   bound to a widget in src/gui/pages/settings.rs (or a section it draws
//!   from another file: SETTINGS_FILES)
//!     -> field on `AppConfig`            (src/config.rs)
//!     -> written by `from_gui_state`     (the save leg)
//!     -> read by `apply_to_state`        (the load leg)
//!
//! Miss any leg and the control works, takes effect immediately, and then
//! silently reverts on the next launch. Nothing errors, nothing logs, and the
//! person has no way to tell. An audit on 2026-07-30 found SEVEN settings in
//! that state, including both privacy toggles (someone who made themselves
//! private was public again next launch) and the font-size accessibility
//! slider.
//!
//! Std-only file scanner (no crate imports), compiled standalone like the other
//! lints so it never links the native bin (Windows LNK1318 gotcha):
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/settings_persistence_lint.rs
//! or run it through `just lints`.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    fs::read_to_string(repo().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// Settings that are deliberately transient: scratch UI state that must NOT be
/// written to disk. `seed_phrase_*` especially: persisting a recovery phrase to
/// a plaintext config would be a security bug, not a convenience.
const INTENTIONALLY_TRANSIENT: &[&str] = &[
    "category",                    // which settings section is open
    "front",                       // whether the page of pictures stands there
    "folds",                       // which groups of settings stand open
    "looked_at",                   // which setting the live picture is of
    "scroll_to_section",           // one-frame scroll request
    "find",                        // what is typed in "Find a setting"
    "seed_phrase_input",           // typed recovery phrase, never persist
    "seed_phrase_visible",         // reveal toggle for the above
    "seed_phrase_show_recover",    // panel open/closed
    "seed_phrase_recovery_status", // transient status line
];

/// The files whose controls are drawn inside the Settings page: settings.rs
/// itself, and the sections it hands to another file. Settings > Safety lives in
/// safety.rs, and its "Warnings on messages" switch (step F, 2026-10-10) is an
/// AppConfig setting like any other, so the scan covers that file too. The
/// Report dialog's "Help outside this server" country (10e-ii, 2026-10-10) is
/// picked in the dialog, not on the Settings page, but it is kept the same way
/// and must survive a restart the same way, so its file is scanned as well.
const SETTINGS_FILES: &[&str] = &[
    "src/gui/pages/settings.rs",
    // Settings > Graphics moved to its own file on 2026-11-10 (every control with its cost on this
    // computer, docs/design/graphics-settings.md): its settings round-trip as before.
    "src/gui/pages/settings/graphics.rs",
    // The folder a person's pictures go to (2026-12-24), a section of Settings > Graphics > Image.
    "src/gui/pages/settings/pictures.rs",
    "src/gui/pages/safety.rs",
    "src/gui/pages/chat/report_dialog.rs",
    // Settings > Privacy's Files in messages and Settings > Data's Kept files (2026-10-11), and the
    // attach step's remembered switch, all one `files_in_messages` setting. Without these two the
    // scan never saw it: with its save leg removed, it then failed "files_in_messages: never
    // written by from_gui_state".
    "src/gui/pages/files/in_messages.rs",
    "src/gui/pages/chat/attach_step.rs",
    // The Media page's Your folders (2026-10-18): the folders added there are a setting kept in
    // AppConfig like the others (`files_folders`), changed on that tab, not on the Settings page.
    // Seen red 2026-10-18 with its load leg removed from config.rs: "files_folders: never read by
    // apply_to_state".
    "src/gui/pages/files/your_folders.rs",
    // The Media page's view (Panes or Gallery) and the split of its three panes (2026-10-19,
    // pages/files/panes.rs), changed on the page, kept in AppConfig (`files_layout`). Seen red
    // 2026-10-19 with its load leg removed from config.rs: "files_layout: never read by
    // apply_to_state".
    "src/gui/pages/files/panes.rs",
    // The Apps page (2026-10-19; the Games library and the Tools page made one), whose remembered
    // choices are AppConfig settings changed on the page, not on the Settings page:
    // - what was added by hand (`apps_added`): Add a program, Rename and Remove, in apps/games.rs.
    //   Seen red 2026-10-18 (as the Games page's `added_games`) with its load leg removed from
    //   config.rs: "added_games: never read by apply_to_state".
    // - its view (`apps_view`: Grid or List, the order, the part, the categories), kept by
    //   `keep_view` in apps.rs. Seen red 2026-10-19 (as `games_layout`, then `tools_view`) with
    //   its load leg removed: "games_layout: never read by apply_to_state".
    // - Epic's covers switch (`apps_epic_covers`), in apps/covers.rs. Seen red 2026-10-19 with its
    //   load leg removed from config.rs: "apps_epic_covers: never read by apply_to_state".
    // - whether its "How this page works" is open (`apps_how_open`, 2026-10-20), its toggle in
    //   apps.rs `draw_head`. Seen red 2026-10-20 with its load leg removed from config.rs:
    //   "apps_how_open: never read by apply_to_state".
    "src/gui/pages/apps.rs",
    "src/gui/pages/apps/games.rs",
    "src/gui/pages/apps/covers.rs",
    // The Files page's "How this page works" (`files_how_open`, 2026-10-20), its toggle in
    // pages/files/how.rs. Seen red 2026-10-20 with its save leg removed from config.rs:
    // "files_how_open: never written by from_gui_state".
    "src/gui/pages/files/how.rs",
    // The Roadmap's "As a list" and "As a path" (`roadmap_list`, 2026-12-25). Seen red 2026-12-25 with its
    // load leg removed from config.rs: "roadmap_list: never read by apply_to_state".
    "src/gui/pages/roadmap/fly.rs",
    "src/gui/pages/roadmap/list.rs",
    // The person's one saved place (`place`, 2026-12-25, widgets/place_picker.rs), chosen on Laws or How-to.
    "src/gui/pages/laws.rs",
    "src/gui/pages/how_to/view.rs",
    // Settings > Privacy's "Calls and voice rooms" (10p, 2026-10-22): how calls connect
    // (`call_connection`) and the public service the third mode asks (`call_public_stun`), drawn
    // by settings/calls.rs. Seen red 2026-10-22 with the load leg of `call_connection` removed
    // from config.rs: "call_connection: never read by apply_to_state".
    "src/gui/pages/settings/calls.rs",
    // Settings > Notifications (2026-10-30, docs/design/notifications.md): this device's choices
    // and its mutes, one `notifications` setting, drawn by settings/notifications.rs and changed by
    // the chat's Mute server / Mute room too (chat/mute_menu.rs). Seen red 2026-10-30 with the load
    // leg of `notifications` removed from config.rs: "notifications: never read by apply_to_state".
    "src/gui/pages/settings/notifications.rs",
    "src/gui/pages/chat/mute_menu.rs",
    // Settings > Privacy (pages/privacy.rs): its level cards, the presence switch, and the DM
    // list's message previews (2026-11-03, `dm_preview_lines`, chosen there and in the DMs cog).
    // Seen red 2026-11-03 with the previews' load leg removed from config.rs:
    // "dm_preview_lines: never read by apply_to_state".
    "src/gui/pages/privacy.rs",
    // Settings > Graphics > Furniture (2026-11-09, docs/design/simready-props.md): Furniture detail
    // (`furniture_detail`), drawn by settings/furniture.rs. Seen red 2026-11-09 with its load leg
    // removed from config.rs: "furniture_detail: never read by apply_to_state".
    "src/gui/pages/settings/furniture.rs",
    // Settings > Graphics > Garment textures (2026-11-10, docs/design/character-animation.md
    // section 16): Full or Low memory (`garment_textures`), drawn by settings/garments.rs. Seen red
    // 2026-11-10 with its load leg removed from config.rs: "garment_textures: never read by
    // apply_to_state".
    "src/gui/pages/settings/garments.rs",
    // The profile card's "Your settings for <name>" (2026-11-03, docs/design/per-person-controls.md):
    // what was chosen for each person (`person_controls`), changed on the card, kept in AppConfig.
    // Seen red 2026-11-03 with its load leg removed from config.rs: "person_controls: never read by
    // apply_to_state".
    "src/gui/pages/chat/person_controls.rs",
    // Settings > Data > Map packs (2026-12-09, docs/design/platforms.md S8): on the phone, "Download
    // them by themselves on Wi-Fi" (`map_packs_on_wifi`), drawn by settings/map_packs.rs. Seen red
    // 2026-12-09 with its load leg removed from config.rs: "map_packs_on_wifi: never read by
    // apply_to_state".
    "src/gui/pages/settings/map_packs.rs",
];

/// Pull every `state.prefs.settings.<field>` that the Settings files bind to a widget
/// or assign to. Those are the fields a person can actually change.
fn bound_settings() -> HashSet<String> {
    let src: String = SETTINGS_FILES.iter().map(|f| read(f)).collect::<Vec<_>>().join("\n");
    let mut out = HashSet::new();
    for pat in ["&mut state.prefs.settings.", "state.prefs.settings."] {
        let mut from = 0usize;
        while let Some(i) = src[from..].find(pat) {
            let start = from + i + pat.len();
            let name: String = src[start..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            from = start;
            if name.is_empty() {
                continue;
            }
            // Only count it if this really is a binding or an assignment, not a
            // read like `state.prefs.settings.font_size` used to size another widget.
            let rest = src[start + name.len()..].trim_start();
            let is_binding = src[..start].ends_with("&mut state.prefs.settings.");
            let is_assign = rest.starts_with('=') && !rest.starts_with("==");
            if is_binding || is_assign {
                out.insert(name);
            }
        }
    }
    assert!(
        out.len() > 30,
        "sanity: found only {} bound settings, the scanner probably broke",
        out.len()
    );
    out
}

/// True if `haystack` contains an assignment to `lhs` (`lhs = ...`), ignoring
/// comparisons (`lhs ==`). Whitespace between the path and `=` is allowed.
fn assigns_in(haystack: &str, lhs: &str) -> bool {
    let mut from = 0usize;
    while let Some(i) = haystack[from..].find(lhs) {
        let after = from + i + lhs.len();
        from = after;
        let rest = haystack[after..].trim_start();
        // Reject a longer identifier that merely starts with `lhs`
        // (`state.prefs.settings.fov` must not match `state.prefs.settings.fov_locked`).
        let next = haystack[after..].chars().next().unwrap_or(' ');
        if next.is_ascii_alphanumeric() || next == '_' {
            continue;
        }
        if rest.starts_with('=') && !rest.starts_with("==") {
            return true;
        }
    }
    false
}

/// config.rs up to its first test module (`#[cfg(test)]` then `mod`). The load
/// leg is looked for here only: config.rs's own tests set fields on a GuiState
/// before saving it (`state.prefs.settings.x = false;`), and counting those as the
/// load leg let a setting with no load leg at all pass (found 2026-10-10 while
/// proving this lint red for step F's "Warnings on messages").
fn production_code(config: &str) -> &str {
    let mut from = 0usize;
    while let Some(i) = config[from..].find("#[cfg(test)]") {
        let at = from + i;
        let rest = config[at + "#[cfg(test)]".len()..].trim_start();
        if rest.starts_with("mod ") {
            return &config[..at];
        }
        from = at + 1;
    }
    config
}

/// Every user-changeable setting must complete the save/load round trip.
#[test]
fn every_setting_the_ui_exposes_is_persisted() {
    let config = read("src/config.rs");

    // AppConfig field list.
    let struct_start = config.find("pub struct AppConfig").expect("AppConfig present");
    let struct_end = config[struct_start..].find("\n}").expect("struct closes") + struct_start;
    let struct_body = &config[struct_start..struct_end];

    // The save leg and the load leg. The save leg is the whole of `from_gui_state`, up to the
    // next function (`apply_to_gui_state`). It was its first 8,000 bytes until 2026-10-22, when
    // the function had grown past that: two lines added near its middle pushed `hud_vitals` and
    // `play_mode` out of the window, and the lint reported them unsaved although they were saved.
    let save_start = config.find("pub fn from_gui_state").expect("from_gui_state present");
    let save_end = config[save_start..]
        .find("pub fn apply_to_gui_state")
        .map_or(config.len(), |i| save_start + i);
    let save_body = &config[save_start..save_end];

    let transient: HashSet<&str> = INTENTIONALLY_TRANSIENT.iter().copied().collect();
    let mut broken = Vec::new();

    for field in bound_settings() {
        if transient.contains(field.as_str()) {
            continue;
        }
        let on_config = struct_body.contains(&format!("pub {field}:"));
        let saved = save_body.contains(&format!("{field}: state.prefs.settings.{field}"));
        // Match the ASSIGNMENT, not a particular right-hand side. Many fields
        // are loaded through a conditional or a match that spans lines
        // (`state.prefs.settings.sky_glow_tier = if self.sky_glow_tier == "ultra" {`),
        // and an exact `= self.<field>` match reports all of those as missing.
        // Searched in the production code only (`production_code`): a test that
        // sets the field before a save is not a load.
        let production = production_code(&config);
        let loaded = assigns_in(production, &format!("state.prefs.settings.{field}"));

        if !on_config || !saved || !loaded {
            let mut missing = Vec::new();
            if !on_config {
                missing.push("not a field on AppConfig");
            }
            if !saved {
                missing.push("never written by from_gui_state");
            }
            if !loaded {
                missing.push("never read by apply_to_state");
            }
            broken.push(format!("  {field}: {}", missing.join(", ")));
        }
    }

    broken.sort();
    assert!(
        broken.is_empty(),
        "\n\nThese settings have a working control but do NOT survive a restart:\n\n{}\n\n\
         The control will move, take effect, and silently revert on the next launch.\n\
         Fix by adding the field to AppConfig, writing it in from_gui_state, and \
         reading it in apply_to_state. If it is genuinely scratch UI state that must \
         not be written to disk, add it to INTENTIONALLY_TRANSIENT with a reason.\n",
        broken.join("\n")
    );
}

/// A setting that never marks the settings dirty is never saved either, because
/// the save is driven by that flag in the render loop. This catches the other
/// half of the same bug: the privacy toggles were discarding the `changed`
/// return of `widgets::toggle`, so nothing ever asked for a write.
#[test]
fn privacy_toggles_mark_settings_dirty() {
    // online_status_visible moved to pages/privacy.rs (2026-08-23, privacy
    // tiers) where the SAME toggle is now also server-enforced via
    // privacy_update; it is checked where it actually renders. (The other
    // privacy toggle this checked, profile_visible, was removed 2026-11-03,
    // BUG-235: it was saved and dirtied faithfully and read by nothing.
    // tests/settings_used_lint.rs is the check for that shape.)
    let checks: [(&str, &str, &str); 1] = [
        ("online_status_visible", "src/gui/pages/privacy.rs", "fn draw_privacy_content"),
    ];
    for (field, file, anchor) in checks {
        let src = read(file);
        let start = src.find(anchor).unwrap_or_else(|| panic!("{anchor} present in {file}"));
        let body = &src[start..];
        // Where it is set (`&mut`): the privacy level's line above it reads it too.
        let idx = body
            .find(&format!("&mut state.prefs.settings.{field}"))
            .unwrap_or_else(|| panic!("{field} should be rendered in {file}'s privacy section"));
        // Window is wide enough to span the toggle's hover-text string
        // between the binding and the dirty-flag assignment.
        let after = &body[idx..(idx + 700).min(body.len())];
        assert!(
            after.contains("settings_dirty = true"),
            "\n\n`{field}` is a PRIVACY toggle that does not set settings_dirty, so \
             changing it is never written to the config. Someone who makes themselves \
             private will be public again on the next launch, with no indication it \
             happened.\n"
        );
    }
}

// ---------------------------------------------------------------------------------------------------
// ONE WAY TO SAVE THE SETTINGS (2026-12-14; docs/design/base-service.md, section 8, prep A, seam 2).
//
// WHY: the base-service split runs the game as a second program. Two programs each writing their own
// snapshot of config.json would undo each other's changes, so the game must ask the base service to
// save. That is one change in one place only if every save already goes through the settings store,
// `GuiState::save_settings` and `GuiState::save_settings_soon` (src/config.rs). Before this seam, 49
// places each wrote `AppConfig::from_gui_state(..).save()` themselves.
//
// WHAT THIS HOLDS, outside src/config.rs and test code: no `from_gui_state(` (the snapshot a save
// writes), except the reads named in SNAPSHOT_READS; no `.save_at(`; no `save_order::`.
//
// Seen red 2026-12-14 on a planted tree: a page saving `AppConfig::from_gui_state(state).save()`, one
// calling `cfg.save_at(path)`, and one reaching `save_order::write`; the same snapshot inside an
// inline test module was rightly left alone.
// ---------------------------------------------------------------------------------------------------

/// Files outside src/config.rs that may build the snapshot without saving it, each with its reason.
const SNAPSHOT_READS: &[&str] = &[
    // A rig sandbox with no config.json lays its light settings over the defaults at boot; never saved.
    "src/engine/engine_boot.rs",
];

fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn is_test_file(rel: &str) -> bool {
    rel.ends_with("_tests.rs") || rel.ends_with("/tests.rs") || rel.contains("/tests/") || rel.contains("crossing_tests") || rel.ends_with("ui_snapshots.rs")
}

/// A file's code without its inline test modules (`#[cfg(test)]` then `mod name {`, skipped to its
/// closing brace) and without line comments.
fn code_without_tests(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(|l| match l.find("//") { Some(at) if !l[..at].contains('"') => &l[..at], _ => l }).collect();
    let mut kept = Vec::with_capacity(lines.len());
    let mut i = 0;
    while i < lines.len() {
        if lines[i].trim() == "#[cfg(test)]" {
            let mut j = i + 1;
            while j < lines.len() && lines[j].trim().is_empty() {
                j += 1;
            }
            let next = lines.get(j).map(|l| l.trim()).unwrap_or("");
            let is_mod = next.starts_with("mod ") || next.starts_with("pub mod ") || next.starts_with("pub(crate) mod ");
            if is_mod && next.ends_with('{') {
                let mut depth = 0i64;
                while j < lines.len() {
                    depth += lines[j].matches('{').count() as i64 - lines[j].matches('}').count() as i64;
                    j += 1;
                    if depth <= 0 {
                        break;
                    }
                }
                i = j;
                continue;
            }
        }
        kept.push(lines[i]);
        i += 1;
    }
    kept.join("\n")
}

/// The one file outside src/config.rs that applies settings changes to config.json: the base service,
/// which hands `config::write_settings_patch` to its one writer thread.
const BASE_WRITER: &str = "src/base/mod.rs";

#[test]
fn every_settings_save_goes_through_the_settings_store() {
    let mut files = Vec::new();
    rust_files(&repo().join("src"), &mut files);
    files.sort();
    let mut wrong = Vec::new();
    for f in &files {
        let rel = f.strip_prefix(repo()).unwrap_or(f).to_string_lossy().replace('\\', "/");
        if rel == "src/config.rs" || rel.starts_with("src/relay/") || is_test_file(&rel) {
            continue;
        }
        let Ok(text) = fs::read_to_string(f) else { continue };
        let code = code_without_tests(&text);
        if code.contains("from_gui_state(") && !SNAPSHOT_READS.contains(&rel.as_str()) {
            wrong.push(format!("{rel}: builds the settings snapshot itself; save with state.save_settings() or state.save_settings_soon()"));
        }
        if code.contains(".save_at(") || code.contains("save_order::") {
            wrong.push(format!("{rel}: writes config.json itself; save with state.save_settings() or state.save_settings_soon()"));
        }
        // The one writer of config.json while the base service runs (docs/design/base-service.md,
        // rung 1 piece 1b, 2026-12-15): only the base service applies a settings change to the file.
        // Seen red 2026-12-15 with a call added to src/engine/base_line.rs.
        if code.contains("write_settings_patch") && rel != BASE_WRITER {
            wrong.push(format!("{rel}: applies a settings change to config.json itself; only the base service's one writer ({BASE_WRITER}) does"));
        }
    }
    assert!(wrong.is_empty(), "a settings save outside the settings store (src/config.rs):\n  {}", wrong.join("\n  "));
}
