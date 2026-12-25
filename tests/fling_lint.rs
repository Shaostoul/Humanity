//! A finger's flick keeps every list scrolling (2026-12-01; src/gui/widgets/fling.rs). The operator,
//! on his phone, after the Menu and the People list got the fling: "standard on every long list".
//! egui's own vertical ScrollArea stops dead where the finger lifts on a phone (its kinetic scroll
//! needs three positions in the finger's last 0.1 s, and a phone draws only when something changes),
//! so a page's vertical list goes through `widgets::fling::vertical`, which takes the ScrollArea as
//! the page builds it (its id, its sizes, sticking to the bottom) and adds the finger's drag and the
//! fling, off with Reduce motion. HOW A NEW PAGE GETS IT: by building its list as
//! `widgets::fling::vertical(ui, "its_id", state.settings.reduce_motion, egui::ScrollArea::vertical()..., |ui| ...)`
//! instead of `egui::ScrollArea::vertical()....show(ui, |ui| ...)`; a page that is one column of reading
//! or settings gets both the fling and its column from `widgets::single_column::scroll`. This lint is what makes it the
//! default: the pages' bare vertical ScrollAreas (the ones still without the fling, small popups
//! among them) are counted, and the count may only go DOWN, so a new page that writes a bare one
//! fails here and is pointed at the fling.
//!
//! Counted per file under src/gui/pages (test files left out): `ScrollArea::vertical()` in code,
//! less the `fling::vertical(` calls that take one.
//!
//! Seen red 2026-12-01 with Settings' list put back on a bare ScrollArea: "bare vertical
//! ScrollAreas in src/gui/pages: 1 more than the 87 allowed".
//!
//! Std-only, compiled standalone like the other lints:
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/fling_lint.rs

use std::fs;
use std::path::{Path, PathBuf};

/// How many bare vertical ScrollAreas the pages still have. Only goes down.
const MOST: usize = 64;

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
fn page_lists_scroll_with_the_fling() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rust_files(&root.join("src/gui/pages"), &mut files);
    files.sort();
    let mut total = 0;
    let mut per_file = Vec::new();
    for f in &files {
        let rel = f.strip_prefix(root).unwrap_or(f).to_string_lossy().replace('\\', "/");
        if rel.ends_with("tests.rs") || rel.contains("/tests/") {
            continue;
        }
        let Ok(text) = fs::read_to_string(f) else { continue };
        let code: String = text.lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n");
        let areas = code.matches("ScrollArea::vertical()").count();
        let flung = code.matches("fling::vertical(").count();
        let bare = areas.saturating_sub(flung);
        if bare > 0 {
            per_file.push(format!("{rel}: {bare}"));
        }
        total += bare;
    }
    assert!(
        total <= MOST,
        "bare vertical ScrollAreas in src/gui/pages: {} more than the {MOST} allowed. Build the list with \
         crate::gui::widgets::fling::vertical (see this lint's notes) so a finger's flick keeps it scrolling:\n  {}",
        total - MOST,
        per_file.join("\n  ")
    );
    assert!(total >= MOST, "bare vertical ScrollAreas in src/gui/pages: {total}, under the {MOST} allowed: lower MOST in tests/fling_lint.rs to {total}");
}
