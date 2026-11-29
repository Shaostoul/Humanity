//! The simulation computes the same bits on every computer (BUG-426, 2026-11-28;
//! `humanity_core::det_math` says why at length). Rust's `f64::exp`, `ln`, `powf`, `sin`, `cos`,
//! `atan2` and the rest call the operating system's maths library, and Microsoft's, glibc's and
//! Apple's round the last bit differently for some inputs: the farming golden recorded on Windows
//! ended in another state on Linux x64 and arm64 the first time the release workflow ran the relay's
//! tests there. A home simulated on a Linux host (docs/design/companion-play.md) and on the player's
//! Windows desktop must agree to the bit, and so must an MMO server and its clients.
//!
//! So in the non-test code of the four crates the server and the desktop both compile (the core, the
//! ship, the terrain and the systems), and in the engine's simulation files (the world entry, the step
//! and the soak: tests/sim_random_lint.rs's list), no std transcendental: no `.exp(`, `.ln(`, `.powf(`, `.powi(`,
//! `.sin(`, `.cos(`, `.atan2(` and the rest as a method, and no `f32::sin(` or `f64::atan2(` as a
//! path. Call `crate::det_math::exp(x)` and the others instead (each takes f32 or f64; in the engine
//! `humanity_core::det_math::exp(x)`). WHERE THE
//! LINE IS: these four crates whole, the meshes and colours the terrain builds included, because
//! everything in them can be computed on a server and a client alike (the server build compiles all
//! four), and libm's sin and cos cost the same as the platform's, so drawing a line inside a crate
//! would buy nothing and leave a list to keep. The renderer, the GUI and the engine (`src/`) stay on
//! std: they draw, and nothing they compute is simulated or sent.
//!
//! A line that must keep the std call (a glam vector's own `powf`, which a text lint cannot tell from
//! a float's) ends with `// det-math-exempt: <why>`, the reason required.
//!
//! What is read: every `.rs` under the four crates' `src`, minus files named `*tests.rs`, folders
//! named `*tests` (the crossing tests) and inline `#[cfg(test)]` modules. Comments and string
//! literals are left out, so a doc line that quotes `x.exp()` is not a call.
//!
//! Seen red 2026-11-28 on the tree before the change (main at 646fba00a): "the platform's maths in
//! the simulation: 481 calls", among them "crates/humanity-systems/src/farming/pests.rs line 434
//! calls the platform's `ln`" (a pest's logistic growth, which takes a logarithm every tick: the
//! golden diverged through Microsoft's `ln`) and "src/engine/world_sim.rs line 438 calls the
//! platform's `sin`" (where a herd is scattered at world entry).

use std::fs;
use std::path::{Path, PathBuf};

/// The crates whose non-test code must be deterministic.
const SIM_CRATES: &[&str] = &[
    "crates/humanity-core/src",
    "crates/humanity-ship/src",
    "crates/humanity-terrain/src",
    "crates/humanity-systems/src",
];

/// The engine's simulation files (tests/sim_random_lint.rs's list): the world entry, the step and the
/// soak. They call `humanity_core::det_math`.
const ENGINE_SIM_FILES: &[&str] = &[
    "src/engine/sim_boot.rs",
    "src/engine/world_sim.rs",
    "src/engine/frame_sim.rs",
    "src/engine/frame_sim_requests.rs",
    "src/engine/sim_home.rs",
    "src/engine/sim_soak.rs",
    "src/engine/sim_routine.rs",
];

/// The std float methods that call the platform's maths library (or, for `powi`, whose rounding Rust
/// leaves unspecified). `sqrt`, `mul_add`, `abs`, `floor`, `round`, `to_radians` are exact everywhere
/// and not here.
const PLATFORM_MATHS: &[&str] = &[
    "exp", "exp2", "exp_m1", "ln", "ln_1p", "log", "log2", "log10", "powf", "powi", "sin", "cos", "tan",
    "sin_cos", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "cbrt",
    "hypot",
];

/// The escape: the line keeps its std call, for the reason written after the colon.
const EXEMPT: &str = "det-math-exempt:";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// A line's code: string literals blanked (their quotes kept) and everything from a `//` comment on
/// dropped. A string that runs over several lines is rare in these crates and only ever hides a
/// call, never invents one.
fn code_of(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    let mut in_str = false;
    while let Some(c) = chars.next() {
        if in_str {
            if c == '\\' {
                chars.next();
                out.push(' ');
            } else if c == '"' {
                in_str = false;
                out.push('"');
            } else {
                out.push(' ');
            }
            continue;
        }
        if c == '/' && chars.peek() == Some(&'/') {
            break;
        }
        if c == '"' {
            in_str = true;
        }
        out.push(c);
    }
    out
}

/// Every `.rs` file under `dir`, relative to the repo root, `/`-separated, minus test files and
/// test folders.
fn rust_files(dir: &Path, out: &mut Vec<String>) {
    let mut entries: Vec<_> = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if p.is_dir() {
            if !name.ends_with("tests") {
                rust_files(&p, out);
            }
        } else if name.ends_with(".rs") && !name.ends_with("tests.rs") {
            out.push(p.strip_prefix(root()).expect("under the repo").to_string_lossy().replace('\\', "/"));
        }
    }
}

/// The file's lines, numbered from 1, its inline test modules left out: from a `#[cfg(test)]` over
/// `mod name {` to the `}` at that `mod` line's indent (tests/sim_random_lint.rs's reading).
fn code_lines(text: &str) -> Vec<(usize, &str)> {
    let lines: Vec<&str> = text.lines().collect();
    let indent = |l: &str| l.len() - l.trim_start().len();
    let mut out = Vec::new();
    let mut skip_to_indent: Option<usize> = None;
    for (i, line) in lines.iter().enumerate() {
        if let Some(at) = skip_to_indent {
            if line.trim() == "}" && indent(line) == at {
                skip_to_indent = None;
            }
            continue;
        }
        if line.trim() == "#[cfg(test)]" {
            let next = lines[i + 1..].iter().find(|l| !l.trim().is_empty() && !l.trim().starts_with("#["));
            if let Some(m) = next {
                let code = code_of(m);
                let code = code.trim();
                let is_mod = code.starts_with("mod ") || code.starts_with("pub mod ") || code.starts_with("pub(crate) mod ");
                if is_mod && code.ends_with('{') {
                    skip_to_indent = Some(indent(m));
                    continue;
                }
            }
        }
        out.push((i + 1, *line));
    }
    out
}

/// The platform-maths calls on one line of code: each as the function's name.
fn calls_on(code: &str) -> Vec<&'static str> {
    let b = code.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut found = Vec::new();
    for name in PLATFORM_MATHS {
        // A method: `.name(`, not a range's `..name(` (which is not a call on a float anyway).
        let method = format!(".{name}(");
        let mut from = 0;
        while let Some(at) = code[from..].find(&method) {
            let at = from + at;
            if !(at > 0 && b[at - 1] == b'.') {
                found.push(*name);
            }
            from = at + method.len();
        }
        // A path: `f32::name(` or `f64::name(`, not part of a longer path segment (`xf64::`).
        for ty in ["f32::", "f64::"] {
            let path = format!("{ty}{name}(");
            let mut from = 0;
            while let Some(at) = code[from..].find(&path) {
                let at = from + at;
                if !(at > 0 && (ident(b[at - 1]) || b[at - 1] == b':')) {
                    found.push(*name);
                }
                from = at + path.len();
            }
        }
    }
    found
}

/// Whether a raw line carries the escape with a reason after it.
fn exempt(line: &str) -> bool {
    line.find(EXEMPT).is_some_and(|at| !line[at + EXEMPT.len()..].trim().is_empty())
}

/// Every refused call in one file's text, as messages.
fn refusals(rel: &str, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let path = if rel.starts_with("src/") { "humanity_core::det_math" } else { "crate::det_math" };
    for (n, line) in code_lines(text) {
        if exempt(line) {
            continue;
        }
        let code = code_of(line);
        for name in calls_on(&code) {
            out.push(format!(
                "{rel} line {n} calls the platform's `{name}`: call `{path}::{name}(...)` (the same bits on every \
                 computer), or end the line with `// {EXEMPT} <why>`: {}",
                line.trim()
            ));
        }
    }
    out
}

#[test]
fn the_simulation_uses_only_deterministic_maths() {
    let mut files = Vec::new();
    for dir in SIM_CRATES {
        rust_files(&root().join(dir), &mut files);
    }
    assert!(files.len() > 200, "found only {} files in the simulation crates: the walk is broken", files.len());
    assert!(files.iter().any(|f| f.ends_with("humanity-systems/src/farming/humidity.rs")), "farming/humidity.rs is not among the files read");
    assert!(!files.iter().any(|f| f.contains("crossing_tests")), "a crossing-tests file was read");
    files.extend(ENGINE_SIM_FILES.iter().map(|s| s.to_string()));
    let mut found = Vec::new();
    for rel in &files {
        let text = fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
        found.extend(refusals(rel, &text));
    }
    assert!(found.is_empty(), "the platform's maths in the simulation: {} calls\n  {}", found.len(), found.join("\n  "));
}

/// The reader finds what it must and only that: methods and paths, not comments, strings, ranges, the
/// det_math calls themselves, test modules, or a line that says why it keeps std; and an escape with no
/// reason does not count.
#[test]
fn the_lint_refuses_the_calls_and_only_them() {
    let text = concat!(
        "fn a(x: f64) -> f64 { x.exp() + (x * 2.0).ln() }\n",
        "fn b(y: f32) -> f32 { f32::atan2(y, 1.0) + y.powi(2) }\n",
        "fn c(x: f64) -> f64 { crate::det_math::exp(x) } // x.sin() in a comment\n",
        "fn d() -> &'static str { \"x.cos() in a string\" }\n",
        "fn e(v: glam::Vec3) -> glam::Vec3 { v.powf(2.0) } // det-math-exempt: glam's own, its libm feature\n",
        "fn f(x: f64) -> f64 { x.tan() } // det-math-exempt:\n",
        "fn g(a: f64) -> f64 { a.sin_cos().0 + my_f64::sin(a) }\n",
        "#[cfg(test)]\n",
        "mod tests {\n",
        "    fn t(x: f64) -> f64 { x.cos() }\n",
        "}\n",
        "fn h(x: f64) -> f64 { x.sqrt().floor().mul_add(2.0, 1.0) }\n",
    );
    let got = refusals("fixture.rs", text);
    let lines: Vec<&str> = got.iter().map(|m| m.split(" calls").next().unwrap_or("")).collect();
    assert_eq!(
        lines,
        ["fixture.rs line 1", "fixture.rs line 1", "fixture.rs line 2", "fixture.rs line 2", "fixture.rs line 6", "fixture.rs line 7"],
        "{got:#?}"
    );
    assert!(got.iter().any(|m| m.contains("`atan2`")) && got.iter().any(|m| m.contains("`powi`")) && got.iter().any(|m| m.contains("`sin_cos`")), "{got:#?}");
}
