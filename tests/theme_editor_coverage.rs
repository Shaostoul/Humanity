//! Every value of the theme can be changed inside the app.
//!
//! HumanityOS rule: every colour and every size in `src/gui/theme.rs` has a row on the Theme page
//! (`src/gui/pages/theme_page/`, a file for each part; until 2026-12-23 they were in Settings). A value
//! added and never given a row breaks that quietly: the person looks for it and it is not there (the
//! nav_* colours, v0.175). This reads the theme's fields and the page's files, and names what is missing.
//!
//! That each row is in the part whose "Put this part back" puts it back is held by
//! `src/gui/theme/parts.rs`.

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

/// What the page's files say, and Settings' beside them (it holds the Developer mode switch).
fn editor() -> String {
    let root = project_root();
    let folder = root.join("src/gui/pages/theme_page");
    let mut src = fs::read_to_string(root.join("src/gui/pages/settings.rs")).expect("read src/gui/pages/settings.rs");
    let mut files = 0;
    for file in fs::read_dir(&folder).expect("read src/gui/pages/theme_page/").flatten() {
        if file.path().extension().is_some_and(|e| e == "rs") && file.file_name() != "tests.rs" {
            src.push('\n');
            src.push_str(&fs::read_to_string(file.path()).expect("read a part of the Theme page"));
            files += 1;
        }
    }
    assert!(files >= 5, "the Theme page is a file for each part: {files} read");
    src
}

fn theme_src() -> String {
    fs::read_to_string(project_root().join("src/gui/theme.rs")).expect("read src/gui/theme.rs")
}

#[test]
fn every_theme_color_token_has_editor_row() {
    let color_tokens = extract_color_fields(&theme_src());
    assert!(color_tokens.len() > 50, "the theme's colours were read: {}", color_tokens.len());
    let editor_refs = extract_editor_refs(&editor());
    let missing: Vec<String> = color_tokens.iter().filter(|t| !editor_refs.contains(*t)).map(|n| format!("  theme.{n}")).collect();
    assert!(
        missing.is_empty(),
        "\n\n{} colour(s) of src/gui/theme.rs cannot be changed on the Theme page:\n\n{}\n\n\
         Add a row, (t(\"theme_page.colors.names.<name>\"), &mut theme.<name>), to the card it belongs to in \
         src/gui/pages/theme_page/colors.rs (corners.rs for the corners' and the menu's).\n",
        missing.len(),
        missing.join("\n")
    );
}

#[test]
fn every_theme_size_token_has_editor_row() {
    let size_tokens = extract_size_fields(&theme_src());
    assert!(size_tokens.len() > 50, "the theme's sizes were read: {}", size_tokens.len());
    let editor_refs = extract_editor_refs(&editor());

    // Some size-shaped fields are intentionally not user-editable
    // (computed from others, or context-bound). List them here with a
    // reason and they'll be excluded from the coverage requirement.
    // The layer scale (z_*, navigation rung 3) is the order itself, not a look: one changed alone
    // could put the top menu over a popup, so it is set in theme.ron and nowhere in the app.
    // `cheats_enabled` is the cheats switch, edited on the Cheats page beside the cheats it turns on
    // (src/gui/pages/cheats.rs, 2026-12-11): one switch, so not a second copy elsewhere.
    let intentionally_omitted: HashSet<&str> = ["cheats_enabled", "max_messages", "z_page", "z_page_float", "z_footer", "z_warning", "z_menu_2", "z_menu_2_drop", "z_menu_1", "z_menu_1_drop", "z_shade", "z_popup", "z_popup_controls", "z_urgent", "z_tooltip"].iter().copied().collect();

    let missing: Vec<String> = size_tokens
        .iter()
        .filter(|t| !editor_refs.contains(*t) && !intentionally_omitted.contains(t.as_str()))
        .map(|n| format!("  theme.{n}"))
        .collect();
    assert!(
        missing.is_empty(),
        "\n\n{} value(s) of src/gui/theme.rs cannot be changed on the Theme page:\n\n{}\n\n\
         Add a look.slider(..) or a switch in the part it belongs to (src/gui/pages/theme_page/controls.rs, \
         corners.rs or movement.rs). One that is no look goes in `intentionally_omitted` here, with its reason.\n",
        missing.len(),
        missing.join("\n")
    );
}

/// Every value of the looks the theme holds as a set (src/gui/theme/icon_look.rs, text_look.rs,
/// line_look.rs, game_look.rs and ground_look.rs) has its row on the page's part.
#[test]
fn every_value_of_a_look_has_a_row() {
    for (file, held, part, least) in [("icon_look", "icon", "icon_rows", 15), ("text_look", "text", "text", 9), ("line_look", "lines", "lines", 4), ("game_look", "game", "game", 15), ("ground_look", "ground", "panels", 5)] {
        let src = fs::read_to_string(project_root().join(format!("src/gui/theme/{file}.rs"))).expect("read the look");
        let mut values = extract_color_fields(&src);
        values.extend(extract_size_fields(&src));
        assert!(values.len() >= least, "{file}'s values were read: {values:?}");
        let rows = fs::read_to_string(project_root().join(format!("src/gui/pages/theme_page/{part}.rs"))).expect("read the part");
        let missing: Vec<&String> = values.iter().filter(|v| !rows.contains(&format!("&mut {held}.{v})")) && !rows.contains(&format!("&mut {held}.{v},"))).collect();
        assert!(missing.is_empty(), "no row in src/gui/pages/theme_page/{part}.rs changes {missing:?}");
    }
}

/// Parse `pub <name>: C,` lines from theme.rs to get color field names.
fn extract_color_fields(theme_src: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in theme_src.lines() {
        let l = line.trim();
        // Match either `pub <name>: C,` or `pub <name>: C` (last field).
        if !(l.starts_with("pub ") && (l.contains(": C,") || l.ends_with(": C"))) {
            continue;
        }
        // Skip serde attrs / comments.
        if l.starts_with("//") { continue; }
        // Extract name between `pub ` and `:`.
        let after_pub = &l["pub ".len()..];
        if let Some(colon_idx) = after_pub.find(':') {
            let name = after_pub[..colon_idx].trim().to_string();
            if !name.is_empty() {
                out.push(name);
            }
        }
    }
    out
}

/// Parse `pub <name>: T,` lines for non-color "policy" tokens —
/// numerics (f32, usize, u8), booleans, and similar primitives that
/// drive UI behavior. Anything matching MUST have an editor row.
fn extract_size_fields(theme_src: &str) -> Vec<String> {
    let mut out = Vec::new();
    const PRIMITIVES: &[&str] = &["f32", "usize", "u8", "u16", "u32", "i32", "bool"];
    for line in theme_src.lines() {
        let l = line.trim();
        if !l.starts_with("pub ") { continue; }
        if l.starts_with("//") { continue; }

        let mut matched = false;
        for prim in PRIMITIVES {
            let with_comma = format!(": {},", prim);
            let without = format!(": {}", prim);
            if l.contains(&with_comma) || l.ends_with(&without) {
                matched = true;
                break;
            }
        }
        if !matched { continue; }

        let after_pub = &l["pub ".len()..];
        if let Some(colon_idx) = after_pub.find(':') {
            let name = after_pub[..colon_idx].trim().to_string();
            if !name.is_empty() {
                out.push(name);
            }
        }
    }
    out
}

/// Every theme value the page changes: `&mut theme.<name>` (a row's own hold on it) and
/// `theme.<name> = ...` (a switch written back).
fn extract_editor_refs(editor_src: &str) -> HashSet<String> {
    let name = |s: &str| -> String { s.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect() };
    let mut out: HashSet<String> = editor_src.split("&mut theme.").skip(1).map(name).collect();
    for line in editor_src.lines() {
        if let Some((left, _)) = line.trim_start().strip_prefix("theme.").and_then(|rest| rest.split_once(" = ")) {
            if left == name(left) {
                out.insert(left.to_string());
            }
        }
    }
    out
}

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}
