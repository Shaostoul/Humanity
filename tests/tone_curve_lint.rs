//! ONE TONE CURVE lint (2026-12-22; docs/design/hdr-scene-target.md increments 5 and 6).
//!
//! The scene target holds light, and `assets/shaders/present.wgsl` shows the finished frame through
//! one tone curve. Until this landed eleven shaders carried their own copy of the curve and wrote
//! display colours, so every blend in the scene (haze over ground, cloud over sky, glass) added
//! colours already squeezed for the screen, and nothing could be brighter than white. Two checks
//! keep that from creeping back:
//! 1. The curve's own numbers appear in two files only: the shared WGSL and its CPU twin. A module
//!    that needs the curve is built behind the shared file (`tone_curve::with_curve`).
//! 2. The forward curve is called only where light becomes a shown colour: the present pass, the
//!    item preview (it draws straight to the interface), and three places inside the scene that need to
//!    know how bright something will LOOK (the cloud march's history, that history re-exposed when
//!    the eye adapts, and Edges only, which smooths where two pixels will look different). A scene shader that calls it anywhere else is writing display colours into light.
//!
//! Std-only, compiled standalone like the other lints (no native bin link):
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/tone_curve_lint.rs

use std::fs;
use std::path::{Path, PathBuf};

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The two files that hold the curve's numbers.
const HOMES: &[&str] = &["assets/shaders/pbr/07-tone-curve.wgsl", "src/renderer/tone_curve.rs"];

/// A shader no program loads (the megashader before it was split into parts), left as it was.
const LOADED_BY_NOTHING: &[&str] = &["assets/shaders/pbr.wgsl"];

/// The shaders that may call the forward curve, and how many times.
const SHOWS: &[(&str, usize)] = &[
    ("assets/shaders/present.wgsl", 1),
    ("src/gui/model_view/model_view.wgsl", 1),
    ("assets/shaders/pbr/45-cloud-temporal.wgsl", 1),
    ("assets/shaders/cloud_resolve.wgsl", 1),
    ("assets/shaders/edges_only.wgsl", 1),
];

/// The shaders that may use the frame's exposure, and how many times: what a lit surface writes, how far the
/// sunlight is held back, and which lamps are too faint to matter; the far gardens' copies of the first two;
/// which lamps are too faint to light the air; and the ship's big leaves and the lamps on its hull, which have shaders of their own.
/// The clouds once took it a second time and turned solid white under the Moon (2026-12-23).
const EXPOSES: &[(&str, usize)] =
    &[("assets/shaders/big_leaves.wgsl", 1), ("assets/shaders/lit_air.wgsl", 1), ("assets/shaders/pbr/80-fragment-shared.wgsl", 3), ("assets/shaders/plant_impostor.wgsl", 2), ("assets/shaders/ship_outside.wgsl", 1)];

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().is_none_or(|n| n != "target") {
                walk(&p, out);
            }
        } else if p.extension().is_some_and(|x| x == "wgsl" || x == "rs") {
            out.push(p);
        }
    }
}

/// Every shader and Rust file, by its path from the repo root.
fn sources() -> Vec<(String, String)> {
    let mut files = Vec::new();
    for d in ["assets/shaders", "src", "crates"] {
        walk(&repo().join(d), &mut files);
    }
    let rel = |p: &Path| p.strip_prefix(repo()).unwrap_or(p).to_string_lossy().replace('\\', "/");
    files.into_iter().map(|p| (rel(&p), fs::read_to_string(&p).unwrap_or_default())).filter(|(r, _)| !LOADED_BY_NOTHING.contains(&r.as_str())).collect()
}

/// `src` without its `//` comments.
fn code(src: &str) -> String {
    src.lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n")
}

/// Whether the number `n` stands alone somewhere in `src` (2.51, not 32.51 or 2.512).
fn has_number(src: &str, n: &str) -> bool {
    src.match_indices(n).any(|(i, _)| {
        let before = src[..i].chars().next_back();
        let after = src[i + n.len()..].chars().next();
        !before.is_some_and(|c| c.is_ascii_digit() || c == '.') && !after.is_some_and(|c| c.is_ascii_digit() || c == '.')
    })
}

/// The curve's two leading numbers, both in one file.
fn holds_the_curve(src: &str) -> bool {
    let c = code(src);
    has_number(&c, "2.51") && has_number(&c, "2.43")
}

/// Calls of the forward curve (not its definition, its inverse, or a longer name).
fn forward_calls(src: &str) -> usize {
    let c = code(src);
    c.match_indices("tone_curve(")
        .filter(|(i, _)| {
            let before = &c[..*i];
            !before.ends_with("fn ") && !before.chars().next_back().is_some_and(|p| p.is_alphanumeric() || p == '_')
        })
        .count()
}

#[test]
fn the_scanners_catch_what_they_are_for() {
    assert!(holds_the_curve("let a = 2.51;\nlet c = 2.43;"));
    assert!(holds_the_curve("(x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)"));
    assert!(!holds_the_curve("// 2.51 and 2.43 in prose\nlet a = 32.51; let b = 2.43;"));
    assert_eq!(forward_calls("fn tone_curve(x: f32) {}\nlet a = tone_curve(b) + tone_curve_inverse(c); // tone_curve(d)\nmy_tone_curve(e)"), 1);
}

#[test]
fn the_curve_is_written_once() {
    let files = sources();
    assert!(files.len() > 500, "the source walk found only {} files", files.len());
    let mut holders: Vec<&str> = files.iter().filter(|(_, s)| holds_the_curve(s)).map(|(r, _)| r.as_str()).collect();
    holders.sort();
    let mut homes = HOMES.to_vec();
    homes.sort();
    assert_eq!(
        holders, homes,
        "\n\nA SECOND COPY OF THE TONE CURVE (left: the files that hold its numbers; right: the two that may).\n\
         The scene target holds light. A scene shader writes `light_out(color)`; a module that must show or\n\
         undo the curve is built behind the shared file with `tone_curve::with_curve`.\n"
    );
}

#[test]
fn light_takes_the_exposure_once() {
    let files = sources();
    let mut found: Vec<(&str, usize)> = files.iter().filter(|(p, _)| p.ends_with(".wgsl")).map(|(p, s)| (p.as_str(), code(s).matches("exposure.x").count())).filter(|(_, n)| *n > 0).collect();
    found.sort();
    assert_eq!(
        found, EXPOSES,
        "\n\nTHE EXPOSURE IS USED SOMEWHERE NEW (left: found; right: expected).\n\
         Light takes it once, in `light_seen`. If a value came out of `light_seen` it has it already.\n"
    );
}

#[test]
fn only_what_shows_calls_the_curve() {
    let mut problems = Vec::new();
    let files = sources();
    for (path, src) in files.iter().filter(|(p, _)| p.ends_with(".wgsl")) {
        let (n, want) = (forward_calls(src), SHOWS.iter().find(|(p, _)| p == path).map_or(0, |(_, n)| *n));
        if n != want {
            problems.push(format!("  {path}: {n} call(s) of tone_curve, {want} expected"));
        }
    }
    for (p, _) in SHOWS {
        assert!(files.iter().any(|(f, _)| f == p), "{p} is gone: update SHOWS in tests/tone_curve_lint.rs");
    }
    assert!(
        problems.is_empty(),
        "\n\nTHE TONE CURVE IS CALLED WHERE LIGHT IS STILL LIGHT (or no longer where it should be):\n{}\n\n\
         Only the present pass turns the scene's light into display colours. If this place truly needs to\n\
         know how bright something will look, add it to SHOWS with the reason in this file's header.\n",
        problems.join("\n")
    );
}
