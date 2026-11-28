//! A finger can hit every small button (2026-11-27; src/gui/widgets/touch.rs,
//! docs/design/phone-tester-path.md). egui's own small button stays at its small text's height
//! (about 16 points) whatever the style asks, so on a phone it is a third of a finger's 44 points;
//! the app's `widgets::touch::small_button` is the same button on a desktop and a finger's size on a
//! phone. This lint refuses egui's in any source file but the touch module itself, so a new page
//! cannot bring the 16-point button back.
//!
//! Seen red 2026-11-27 on the tree before the calls were moved (HEAD's src/ with the touch module
//! added): "egui's small button (use crate::gui::widgets::touch::small_button) in:
//! src/gui/pages/construction/finishes.rs:202 ..." with 73 lines listed, the first-run card's five
//! among them (src/gui/pages/main_menu.rs:202, 379, 383, 743, 854: Skip setup, Skip, Back, Restore
//! an existing account, Back).
//!
//! Std-only, compiled standalone like the other lints:
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/touch_widgets_lint.rs

use std::fs;
use std::path::{Path, PathBuf};

/// The one file that may call egui's small button: the touch-sized wrapper.
const ALLOWED: &str = "src/gui/widgets/touch.rs";

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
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

#[test]
fn no_egui_small_button_outside_the_touch_module() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rust_files(&root.join("src"), &mut files);
    let mut hits = Vec::new();
    for f in &files {
        let rel = f.strip_prefix(root).unwrap_or(f).to_string_lossy().replace('\\', "/");
        if rel == ALLOWED {
            continue;
        }
        let Ok(text) = fs::read_to_string(f) else { continue };
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            // `ui.small_button(` on one line, or a chain broken before `.small_button(`.
            if code.contains(".small_button(") && !code.contains("touch::small_button(") {
                hits.push(format!("{rel}:{}", i + 1));
            }
        }
    }
    assert!(hits.is_empty(), "egui's small button (use crate::gui::widgets::touch::small_button) in:\n  {}", hits.join("\n  "));
    assert!(root.join(ALLOWED).exists(), "{ALLOWED} is gone: move this lint's allowance with it");
}
