//! IS IT THE SAME PICTURE? (2026-12-25, docs/design/concurrency-roadmap.md) What a frame saves, by leaving something out or by
//! sharing its work between cores, must never be seen, and two screenshots cannot tell: between them the wind blows, the people
//! walk and the clock runs, so they differ in a fifth of their dots whatever was changed. So one frame draws the same
//! moment several times, from the same lists, and the pictures are held against each other byte for byte. Nothing moves within a
//! frame, so one dot of difference is a fault.
//!
//! `debug/same_picture_request.json`, `{"looks":"40"}`: for that many frames, one direction a frame (the player's own first, then
//! all around, up and down, as a quick turn of the head would), each drawn
//!
//! 1. as it is played,
//! 2. with one core only (humanity_core::cores),
//! 3. with what is out of view drawn too (renderer/in_view.rs),
//! 4. as it was before either: everything, on one core,
//! 5. as it is played once more: a difference HERE says the drawing itself is not steady, and the others prove nothing at
//!    that place,
//! 6. with every thing taken for a point, which loses what reaches into the picture from its edge, and
//! 7. with the last thing of every core's piece lost (renderer/scene_share.rs). These two MUST differ somewhere, or the check could not
//!    have seen a fault either. (With so little to draw that it stays in one piece, nothing was shared: the place says so.)
//! 8. with the solid things' depth drawn first (renderer/scene_share.rs), all or none of them, whichever is not played, and
//! 9. the same with what a picture cuts out, leaves and hair, taken for solid: where there are any it must differ. Where there are
//!    none nothing is said, for then nothing could go wrong either.
//! 10. with a draw and a binding for every single thing, where it is played with alike neighbours as one draw (renderer/scene_share.rs).
//!
//! The answer is `debug/same_picture_done.json`, with the first few pictures that differ beside it. What is drawn is the stars and
//! the scene as the player's own view draws them (`ViewPasses::Own`): the planet and its clouds keep a history from frame to
//! frame, and none of these switches touches them. A mirror, a screen and a portal are drawn earlier in the frame by the same
//! two passes; the window's own picture of them is compared by scripts/same-picture.js.

use std::sync::Mutex;

use crate::engine::ipc::{render_view_onto_kept, take_request_text, ViewPasses};
use crate::engine::state::{EngineState, SceneDrawLists};
use crate::renderer::{in_view, scene_share};
use humanity_core::cores;

const REQUEST_PATH: &str = "debug/same_picture_request.json";
const DONE_PATH: &str = "debug/same_picture_done.json";
/// The most pairs of pictures kept on disk for one request.
const KEEP_PICTURES: usize = 6;

/// One way of drawing the moment.
struct Way {
    name: &'static str,
    unseen: bool,
    one_core: bool,
    fault: Fault,
    /// The solid things' depth first (renderer/scene_share.rs `hold_first`).
    first: bool,
    /// Every thing a draw of its own (renderer/scene_share.rs `set_one_by_one`).
    alone: bool,
}

/// A fault put in on purpose.
#[derive(Clone, Copy, PartialEq)]
enum Fault {
    None,
    /// Every thing is taken for a point when it is asked what is in view.
    Points,
    /// The last thing of every piece is lost.
    Short,
    /// What a picture cuts out is taken for solid when the depths are drawn first.
    CutOuts,
}

/// As it is played: what the others are held against.
const PLAYED: Way = Way { name: "played", unseen: false, one_core: false, fault: Fault::None, first: false, alone: false };
/// The ways, that one first.
const WAYS: [Way; 10] = [
    PLAYED,
    Way { name: "one_core", one_core: true, ..PLAYED },
    Way { name: "all_drawn", unseen: true, ..PLAYED },
    Way { name: "before", unseen: true, one_core: true, ..PLAYED },
    Way { name: "again", ..PLAYED },
    Way { name: "points", fault: Fault::Points, ..PLAYED },
    Way { name: "short", fault: Fault::Short, ..PLAYED },
    Way { name: "depth_first", first: true, ..PLAYED },
    Way { name: "holes", fault: Fault::CutOuts, first: true, ..PLAYED },
    Way { name: "one_by_one", alone: true, ..PLAYED },
];

/// What was asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Ask {
    looks: u32,
    size: (u32, u32),
}

/// Read a request; what it leaves out, or writes in a way that is no number, is the usual.
fn read_ask(text: &str) -> Ask {
    let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    // The rigs write numbers as text (the showcase's way) and as numbers; both are read.
    let n = |key: &str, usual: u32, least: u32, most: u32| {
        let x = v.get(key);
        let x = x.and_then(|x| x.as_u64().or_else(|| x.as_str()?.trim().parse().ok()));
        x.map_or(usual, |x| x.min(most as u64) as u32).clamp(least, most)
    };
    Ask { looks: n("looks", 24, 1, 400), size: (n("width", 960, 64, 3840), n("height", 540, 64, 2160)) }
}

/// How two pictures differ: in how many dots, and by how much at the most (0 to 255).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Differs {
    dots: u32,
    most: u8,
}

/// Hold one picture against another (packed RGBA rows). Pictures of different sizes differ everywhere.
fn differs(a: &[u8], b: &[u8]) -> Differs {
    if a.len() != b.len() {
        return Differs { dots: (a.len().max(b.len()) / 4) as u32, most: 255 };
    }
    let mut d = Differs::default();
    for (p, q) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        let most = p.iter().zip(q).map(|(x, y)| x.abs_diff(*y)).max().unwrap_or(0);
        d.dots += (most > 0) as u32;
        d.most = d.most.max(most);
    }
    d
}

/// Where look `i` points, from the player's own yaw and pitch: their own first, then around by the golden
/// angle (so any number of looks is spread evenly), level, down and up in turn.
fn look(i: u32, yaw: f32, pitch: f32) -> (f32, f32) {
    if i == 0 {
        return (yaw, pitch);
    }
    let turn = (i as f32 * 2.399_963_2) % std::f32::consts::TAU;
    (yaw + turn, [0.0, -0.55, 0.45][(i % 3) as usize])
}

/// A request being answered, one look a frame.
struct Run {
    ask: Ask,
    at: u32,
    looks: Vec<serde_json::Value>,
    /// For each way after the first: in how many looks it differed, and the most dots in one of them.
    totals: [(u32, u32); WAYS.len()],
    pictures: Vec<String>,
}

static RUN: Mutex<Option<Run>> = Mutex::new(None);

/// Take a request and answer it, one direction a frame. In the frame's tail, where the lists are whole.
pub(crate) fn poll(state: &mut EngineState, lists: &SceneDrawLists) {
    let Ok(mut run) = RUN.lock() else { return };
    if let Some(text) = take_request_text(std::path::Path::new(REQUEST_PATH)) {
        *run = Some(Run { ask: read_ask(&text), at: 0, looks: Vec::new(), totals: Default::default(), pictures: Vec::new() });
    }
    let Some(r) = run.as_mut() else { return };
    let done = if !state.world_loaded {
        Some(serde_json::json!({ "ok": false, "error": "the 3D world is not loaded: enter it first" }))
    } else {
        match one_look(state, lists, r) {
            Err(e) => Some(serde_json::json!({ "ok": false, "error": e })),
            Ok(()) if r.at < r.ask.looks => None,
            Ok(()) => Some(answer(r)),
        }
    };
    if let Some(done) = done {
        *run = None;
        let _ = std::fs::create_dir_all("debug");
        let _ = std::fs::write(DONE_PATH, done.to_string());
        let said = done.get("verdict").or_else(|| done.get("error")).and_then(|v| v.as_str()).unwrap_or("?");
        log::info!("Same picture: {said}");
    }
}

/// Draw one direction every way and hold the pictures against the first.
fn one_look(state: &mut EngineState, lists: &SceneDrawLists, r: &mut Run) -> Result<(), String> {
    let (w, h) = r.ask.size;
    let mut camera = state.camera.clone();
    (camera.yaw, camera.pitch) = look(r.at, state.camera.yaw, state.camera.pitch);
    camera.aspect = w as f32 / h as f32;
    let (texture, view) = gpu!(state).renderer.create_capture_target(w, h);
    // The person's own switches, put back after.
    let was = (in_view::draws_unseen(), cores::one_core(), scene_share::first(), scene_share::one_by_one());
    let mut first: Vec<u8> = Vec::new();
    let mut ways = serde_json::Map::new();
    let mut sent = (0, 0);
    let mut outcome = Ok(());
    for (n, way) in WAYS.iter().enumerate() {
        in_view::hold(way.unseen, way.fault == Fault::Points);
        scene_share::hold_fault(way.fault == Fault::Short);
        cores::hold(way.one_core);
        // Eight is the other way from the one that is played.
        let other = if was.2 == scene_share::NONE_FIRST { scene_share::ALL_FIRST } else { scene_share::NONE_FIRST };
        let which = if way.fault == Fault::CutOuts { scene_share::ALL_FIRST } else if way.first { other } else { was.2 };
        scene_share::hold_first(which, way.fault == Fault::CutOuts);
        scene_share::set_one_by_one(way.alone || was.3);
        let last = r.at + 1 == r.ask.looks && n + 1 == WAYS.len();
        render_view_onto_kept(state, &camera, &view, (w, h), lists, ViewPasses::Own, !last);
        let picture = match gpu!(state).renderer.read_texture_rgba(&texture, w, h) {
            Ok(p) => p,
            Err(e) => {
                outcome = Err(e);
                break;
            }
        };
        if n == 0 {
            let said = |id: &str| humanity_core::frame_costs::count(id).unwrap_or(0);
            sent = (said("draw.scene_sent"), said("draw.scene_all"));
            first = picture;
            continue;
        }
        let d = differs(&first, &picture);
        ways.insert(way.name.to_string(), serde_json::json!([d.dots, d.most]));
        if d.dots > 0 {
            r.totals[n] = (r.totals[n].0 + 1, r.totals[n].1.max(d.dots));
            if way.fault == Fault::None && r.pictures.len() < KEEP_PICTURES * 2 {
                for (name, p) in [("played", &first), (way.name, &picture)] {
                    let path = format!("debug/same_picture_{}_{name}_{}.png", r.at, way.name);
                    if image::RgbaImage::from_raw(w, h, p.clone()).is_some_and(|img| img.save(&path).is_ok()) {
                        r.pictures.push(path);
                    }
                }
            }
        }
    }
    in_view::hold(was.0, false);
    scene_share::hold_fault(false);
    cores::hold(was.1);
    scene_share::hold_first(was.2, false);
    scene_share::set_one_by_one(was.3);
    r.looks.push(serde_json::json!({ "yaw": camera.yaw, "pitch": camera.pitch, "sent": sent.0, "of": sent.1, "differs": ways }));
    r.at += 1;
    outcome
}

/// The verdict: the same, by a check that has shown it can see a fault, at a place that holds still.
fn verdict(totals: &[(u32, u32); WAYS.len()]) -> &'static str {
    let looks = |name: &str| WAYS.iter().position(|w| w.name == name).map_or(0, |i| totals[i].0);
    if looks("again") > 0 {
        "not steady: the same way drawn twice differs"
    } else if looks("one_core") + looks("all_drawn") + looks("before") + looks("depth_first") + looks("one_by_one") > 0 {
        "different"
    } else if looks("points") == 0 {
        "blind: nothing here reaches into the picture from its edge, so no fault could show"
    } else if looks("short") == 0 {
        "blind: what each core drew last was never seen, or there was too little to share"
    } else {
        "the same"
    }
}

fn answer(r: &Run) -> serde_json::Value {
    let verdict = verdict(&r.totals);
    let totals: serde_json::Map<String, serde_json::Value> =
        WAYS.iter().zip(&r.totals).skip(1).map(|(w, t)| (w.name.to_string(), serde_json::json!({ "looks": t.0, "most_dots": t.1 }))).collect();
    serde_json::json!({
        "ok": true, "same": verdict == "the same", "verdict": verdict,
        "size": [r.ask.size.0, r.ask.size.1], "totals": totals, "looks": r.looks, "pictures": r.pictures,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_read_with_numbers_or_text_and_kept_in_bounds() {
        assert_eq!(read_ask(""), Ask { looks: 24, size: (960, 540) });
        assert_eq!(read_ask(r#"{"looks":"40","width":640,"height":"360"}"#), Ask { looks: 40, size: (640, 360) });
        assert_eq!(read_ask(r#"{"looks":0,"width":1,"height":99999}"#), Ask { looks: 1, size: (64, 2160) });
        assert_eq!(read_ask(r#"{"looks":"many"}"#).looks, 24);
    }

    /// One dot, one step of one colour, is found and measured; no difference is none.
    #[test]
    fn one_dot_off_by_one_is_a_difference() {
        let a = vec![7_u8; 4 * 50];
        let mut b = a.clone();
        assert_eq!(differs(&a, &b), Differs { dots: 0, most: 0 });
        b[4 * 31 + 2] = 8;
        assert_eq!(differs(&a, &b), Differs { dots: 1, most: 1 });
        b[4 * 31] = 0;
        b[4 * 2] = 9;
        assert_eq!(differs(&a, &b), Differs { dots: 2, most: 7 }, "a dot counts once, by its largest step");
        assert_eq!(differs(&a, &b[..8]).dots, 50, "a picture of another size differs everywhere");
    }

    /// The first look is the player's own; the others leave no wide gap around them.
    #[test]
    fn the_looks_go_all_the_way_round() {
        assert_eq!(look(0, 1.25, -0.2), (1.25, -0.2));
        let mut yaws: Vec<f32> = (0..24).map(|i| look(i, 0.0, 0.0).0).collect();
        yaws.sort_by(f32::total_cmp);
        // Round to the first again: the gap behind the last look counts too.
        yaws.push(yaws[0] + std::f32::consts::TAU);
        let widest = yaws.windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
        assert!(widest < 0.6, "a gap of {widest} radians between two looks");
        let pitches: std::collections::HashSet<i32> = (1..24).map(|i| (look(i, 0.0, 0.3).1 * 100.0) as i32).collect();
        assert_eq!(pitches.len(), 3, "level, down and up: {pitches:?}");
    }

    /// "The same" is said only when the check could have seen a fault, at a place that holds still.
    #[test]
    fn the_verdict_needs_a_steady_place_and_a_check_that_sees() {
        let at = |name: &str| WAYS.iter().position(|w| w.name == name).expect("one of the ways");
        let mut seen = [(0, 0); WAYS.len()];
        (seen[at("points")], seen[at("short")]) = ((3, 900), (9, 40_000));
        assert_eq!(verdict(&seen), "the same");
        let with = |name: &str, t: (u32, u32)| {
            let mut s = seen;
            s[at(name)] = t;
            s
        };
        for name in ["one_core", "all_drawn", "before", "depth_first", "one_by_one"] {
            assert_eq!(verdict(&with(name, (1, 1))), "different", "{name}");
        }
        assert!(verdict(&with("again", (1, 1))).starts_with("not steady"));
        for name in ["points", "short"] {
            assert!(verdict(&with(name, (0, 0))).starts_with("blind"), "{name}");
        }
    }
}
