//! EVERY SHADER THE GAME BUILDS, through what wgpu does with it before a graphics driver sees it (2026-12-25): parsed, validated, its
//! switches filled in, written out anew with what that settles and validated once more (`shader_loader::check_any`). The last step runs in
//! the game only when a pipeline is made, so a fault there passed every check and showed itself as a world that drew nothing.
//!
//! No graphics card is needed, so GitHub's machines run it as this PC does. It walks the folders, so a new shader file is checked without
//! a line here, unless it is put together from other files in a way of its own (`whole`).

use super::{big_leaves, clear_vessels, kept_lamps, moving_water, room_probes_gpu, shader_loader, ship_outside, sun_glare, tone_curve};
use std::path::{Path, PathBuf};

/// Every file under `dir` whose name ends in `end`, the parts of the surface shader and of the moving water's left out: those are read put
/// together.
fn files(dir: &Path, end: &str, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{dir:?}: {e}")).flatten().map(|e| e.path()) {
        if e.is_dir() {
            if !e.ends_with("shaders/pbr") && !e.ends_with("shaders/moving_water") {
                files(&e, end, out);
            }
        } else if e.to_string_lossy().ends_with(end) {
            out.push(e);
        }
    }
}

/// The shader a file is built into, or None for one that is only ever a piece of another. LOCKSTEP with who builds it.
fn whole(name: &str, text: &str, surface: &str) -> Option<String> {
    Some(match name {
        // The glare's shape stands in the present pass and the eye's; the rooms' blocks in the light probes' shader; the star's
        // view over the ship in front of what draws into it (ship_shade.rs); the petals' two looks in front of the leaves (big_leaves.rs);
        // the outside's bare metal in front of it (ship_outside.rs); the ship's paint in front of whoever wears it (ship_paint.rs).
        "sun_glare.wgsl" | "room_blocks.wgsl" | "ship_view.wgsl" | "leaf_wing.wgsl" | "leaf_film.wgsl" | "ship_metal.wgsl" | "ship_paint.wgsl" => return None,
        "present.wgsl" | "exposure_meter.wgsl" => tone_curve::with_curve(&sun_glare::with_glare(text)),
        "upscale.wgsl" => tone_curve::with_curve(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/taa.wgsl"))) + text,
        // Behind the whole surface shader.
        "near_shade.wgsl" | "lit_air.wgsl" | "skinning_vs.wgsl" | "strands_vs.wgsl" => format!("{surface}\n{text}"),
        "clear_vessels.wgsl" => clear_vessels::source(),
        "big_leaves.wgsl" => big_leaves::source(),
        "leaves_shade.wgsl" => big_leaves::shade_source(),
        "ship_outside.wgsl" => ship_outside::source(),
        "room_probes_update.wgsl" => room_probes_gpu::UPDATE_SHADER.to_owned(),
        // By itself, or behind the shared tone curve.
        _ if shader_loader::check_any(text, &[]).is_ok() => text.to_owned(),
        _ => tone_curve::with_curve(text),
    })
}

/// Seen red 2026-12-25 with the fault of the day before put into lit_air.wgsl, a `let` of a constant vector used more than once. Only a
/// shader that reaches one of the switches can have it: naga leaves the others as they are.
#[test]
fn every_shader_the_game_builds_is_right_after_its_switches_are_filled_in() {
    let root = Path::new(env!("HUMANITY_REPO_ROOT"));
    let surface = shader_loader::assembled_pbr_source();
    let known = shader_loader::check_any(surface, &[]).unwrap_or_else(|e| panic!("the surface shader: {e}"));
    shader_loader::check_any(shader_loader::assembled_pbr_batch_source(), &[]).unwrap_or_else(|e| panic!("the terrain's surface shader: {e}"));
    shader_loader::check_any(kept_lamps::EMPTY_WGSL, &[]).unwrap_or_else(|e| panic!("the kept lamps' empty face: {e}"));

    let (mut shaders, mut code) = (Vec::new(), Vec::new());
    files(&root.join("assets/shaders"), ".wgsl", &mut shaders);
    files(&root.join("src"), ".wgsl", &mut shaders);
    files(&root.join("src"), ".rs", &mut code);
    let code: String = code.iter().filter(|p| !p.ends_with("all_shaders_tests.rs")).map(|p| std::fs::read_to_string(p).expect("a source file reads")).collect();
    let (mut faults, mut built) = (Vec::new(), 0);
    for (name, source) in moving_water::sources(surface) {
        let known: &[String] = if source.len() > surface.len() { &known } else { &[] };
        match shader_loader::check_any(&source, known) {
            Ok(entries) if entries.is_empty() => faults.push(format!("the moving water, {name}: no entry point")),
            Ok(_) => built += 1,
            Err(e) => faults.push(format!("the moving water, {name}: {e}")),
        }
    }
    for path in &shaders {
        let name = path.file_name().expect("a file has a name").to_string_lossy();
        // One that no code names is built by nobody.
        // (`ship_metal.wgsl` is not `metal.wgsl`.)
        if !code.match_indices(&*name).any(|(at, _)| !code[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_')) {
            continue;
        }
        let text = std::fs::read_to_string(path).expect("a shader file reads").replace("\r\n", "\n");
        let Some(source) = whole(&name, &text, surface) else { continue };
        let known: &[String] = if source.len() > surface.len() { &known } else { &[] };
        match shader_loader::check_any(&source, known) {
            Ok(entries) if entries.is_empty() => faults.push(format!("{name}: no entry point; if it is a piece of another shader, say so in `whole`")),
            Ok(_) => built += 1,
            Err(e) => faults.push(format!("{name}: {e}")),
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    assert!(built >= 40, "only {built} shaders found");
}
