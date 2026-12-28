//! The effect files and their player: what a file may say, how it plays, and the two rules no file gets
//! round, three flashes a second and a still version.

use super::*;
use crate::renderer::flash_guard::{FlashGuard, MOST_IN_A_SECOND};
use crate::renderer::tone_curve::tone_curve;

fn data() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn particles() -> ParticleSystem {
    let mut ps = ParticleSystem::new();
    ps.defs.load(&data());
    ps
}

/// The sounds the shipped catalogue has.
fn sounds() -> impl Fn(&str) -> bool {
    // Read as text: the catalogue's own reader is the native build's only.
    let text = std::fs::read_to_string(data().join("sounds.toml")).unwrap();
    move |id: &str| text.contains(&format!("[{id}]"))
}

/// A player with the shipped files, and the particles they use.
pub(super) fn shipped() -> (EffectPlayer, ParticleSystem) {
    let (mut player, ps) = (EffectPlayer::default(), particles());
    let refused = player.read(&data(), &|n| ps.def(n).is_some(), &sounds());
    assert!(refused.is_empty(), "{refused:?}");
    (player, ps)
}

/// The same before eyes that see a lamp so many times brighter than in a lit room.
/// Seen red 2026-12-23 with the eyes not counted: "a lamp of 0.02 that strobes, before eyes of 30: 21 flashes in one second".
fn before((mut player, ps): (EffectPlayer, ParticleSystem), eyes: f32) -> (EffectPlayer, ParticleSystem) {
    player.seen_with(eyes / A_POWER);
    (player, ps)
}

/// Eyes used to a sunny noon, to a street at midnight, and to starlight.
const OTHER_EYES: [f32; 3] = [0.01, 30.0, 8000.0];

/// A player with one file, written here.
fn one_file(text: &str) -> (EffectPlayer, ParticleSystem) {
    let (mut player, ps) = (EffectPlayer::default(), particles());
    let e = Effect::parse(text, &|n| ps.def(n).is_some(), &sounds()).expect(text);
    player.files.insert("x".into(), e.clone());
    player.live.insert("x".into(), e);
    (player, ps)
}

/// A screen that may always flash, and one that never may.
fn yes(_: Ask) -> Option<Yes> {
    Some(1)
}

fn no(_: Ask) -> Option<Yes> {
    None
}

/// How bright the lights are together, in the files' own `power`.
fn glow(player: &EffectPlayer, still: bool) -> f32 {
    player.lights(still, &Frames::default()).iter().map(|l| l.intensity / A_POWER).sum()
}

/// REDUCE MOTION BENDS NOTHING, whatever the file says; without it a bend is where the effect is and as
/// strong as its time has it.
/// Seen red 2026-12-23 with the bend kept: "left: [0.2], right: []".
#[test]
fn nothing_bends_with_reduce_motion() {
    let (mut player, mut ps) = one_file("(lasts_s: 0.0, layers: [Bend(kind: Pull, from: (0.0, 1.0, 0.0), size_m: 2.0, push: 0.2)], still: AsItIs)");
    player.play("x", Place::home(Vec3::new(3.0, 0.0, 0.0)));
    for still in [false, true] {
        player.step(FRAME, still, &mut ps, &mut yes);
        let bends = player.pieces(still, &Frames::default(), Vec3::ZERO, None).bends;
        assert_eq!(bends.iter().map(|b| b.push()).collect::<Vec<_>>(), if still { vec![] } else { vec![0.2] });
    }
}

/// A LOOK IS FOR WHOEVER STANDS IN THE EFFECT: there and up to its reach, not beside it, not on the floor
/// above; and what brightens the picture asks the guard like any flash.
/// Seen red 2026-12-23 with a hundred times the reach: the leap was seen from outside it.
#[test]
fn a_look_is_seen_from_inside_only() {
    let text = "(lasts_s: 1.0, layers: [Look(look: \"leap\", for_s: 1.0, within_m: 1.5)], still: AsItIs)";
    let (mut player, mut ps) = one_file(text);
    player.play("x", Place::home(Vec3::new(10.0, 0.0, 0.0)));
    player.step(FRAME, false, &mut ps, &mut yes);
    let from = |x: f32, y: f32| player.look(false, |_| false, |_| Some(Vec3::new(x, y, 0.0)));
    assert_eq!((from(10.0, 1.6), from(11.4, 1.6)), (Some(("leap", 1.0)), Some(("leap", 1.0))));
    assert_eq!((from(11.6, 1.6), from(10.0, 4.6), player.look(false, |_| false, |_| None)), (None, None, None));
    let (mut player, mut ps) = one_file(text);
    player.play("x", Place::home(Vec3::ZERO));
    player.step(FRAME, false, &mut ps, &mut no);
    assert_eq!(player.look(false, |_| false, |_| Some(Vec3::Y)), None, "a fourth flash is not shown");
    assert!(Effect::parse(&text.replace("leap", "no such"), &|_| true, &|_| true).unwrap_err().contains("no such"));
}

/// WAKING, AS THE FILES HAVE IT: the picture dims slowly from a death on and stays so, never dark; the burst is whole at
/// once and over in two seconds, for whoever wakes and not for somebody beside them; softened there is no burst at all,
/// and the picture comes back from the dark of sleep without a jump.
#[test]
fn the_picture_dims_at_a_death_and_bursts_on_waking() {
    let (mut player, mut ps) = shipped();
    let had = |p: &EffectPlayer, still: bool, others: bool| p.look(still, |_| others, |_| Some(Vec3::new(0.3, 1.6, 0.0))).map(|(l, much)| (l.to_string(), much));
    let asleep = player.play("asleep", Place::home(Vec3::ZERO)).unwrap();
    let mut last = 0.0;
    for i in 0..60 * 30 {
        player.step(FRAME, false, &mut ps, &mut yes);
        let much = had(&player, false, false).map_or(0.0, |(l, much)| (l == "asleep").then_some(much).unwrap());
        assert!(much >= last && much - last < 0.03, "frame {i}: from {last} to {much}");
        last = much;
    }
    assert_eq!(last, 1.0, "it stays until they wake");
    let looks = crate::renderer::effect_looks::all();
    let numbers = |name: &str| looks.now("", Some((name, 1.0)), false).unwrap();
    assert!((0.1..0.5).contains(&numbers("asleep")[11]) && numbers("asleep")[27] == 0.0, "dim, and never out");
    assert!(numbers("waking")[27] > 0.8 && numbers("waking")[24..27].iter().all(|c| *c > 0.9), "white, whatever the room");
    for still in [false, true] {
        let mut ps = particles();
        let mut player = shipped().0;
        let play = player.play("asleep", Place::home(Vec3::ZERO)).unwrap();
        (0..180).for_each(|_| _ = player.step(FRAME, still, &mut ps, &mut yes));
        player.end(play);
        player.play("awakening", Place::home(Vec3::ZERO));
        let mut seen = Vec::new();
        for _ in 0..60 * 4 {
            player.step(FRAME, still, &mut ps, &mut yes);
            seen.push(had(&player, still, false));
            assert_eq!(had(&player, still, true), None, "somebody beside them, on the very spot, keeps their own eyes");
        }
        let burst = seen.iter().take_while(|s| s.as_ref().is_some_and(|s| s.0 == "waking")).count();
        if still {
            assert_eq!(burst, 0, "softened, there is no burst");
            let much: Vec<f32> = seen.iter().map(|s| s.as_ref().map_or(0.0, |s| s.1)).collect();
            assert!(much[0] > 0.9 && much.windows(2).all(|w| w[1] <= w[0] + 1e-4 && w[0] - w[1] < 0.05), "{much:?}");
        } else {
            assert!((60..=120).contains(&burst) && seen[0].as_ref().unwrap().1 > 0.95, "{burst} frames, first {:?}", seen[0]);
        }
        assert_eq!(seen[60 * 3], None, "then the room is as it is");
    }
    player.end(asleep);
    // In a fight the flash guard says no at first: the picture goes dark a little later, and stays so.
    let (mut player, mut ps) = shipped();
    player.play("asleep", Place::home(Vec3::ZERO));
    (0..90).for_each(|_| _ = player.step(FRAME, false, &mut ps, &mut no));
    assert!(had(&player, false, false).is_none_or(|(_, much)| much < 0.5), "not while it may not");
    (0..5).for_each(|_| _ = player.step(FRAME, false, &mut ps, &mut yes));
    assert!(had(&player, false, false).is_some_and(|(l, much)| l == "asleep" && much > 0.9), "and then it does");
}

/// Whether it has a surface, a beam or a trail to draw now.
fn drawn(player: &EffectPlayer, still: bool) -> bool {
    !player.pieces(still, &Frames::default(), Vec3::ZERO, None).is_empty() || !player.waters(still, &Frames::default()).is_empty()
}

const FRAME: f32 = 1.0 / 60.0;

/// EVERY SHIPPED EFFECT READS, has a name in the words and a still version, and plays: something
/// comes of it, and one that ends does end, giving everything back.
/// Seen red 2026-12-23 with an ended one kept: "air_stone left something behind".
#[test]
fn every_shipped_effect_plays_and_ends() {
    let (mut player, mut ps) = shipped();
    let names: Vec<String> = player.names().map(str::to_string).collect();
    assert!(names.len() >= 20, "{names:?}");
    for name in names {
        assert!(humanity_core::words::known(&format!("effects_row.name.{name}")).is_some(), "{name} has no name in data/i18n/en.json");
        for still in [false, true] {
            let id = player.play(&name, Place::home(Vec3::ZERO)).unwrap();
            let (mut lit, mut sent, mut heard) = (false, false, 0);
            for _ in 0..90 {
                heard += player.step(FRAME, still, &mut ps, &mut yes).len();
                ps.tick(FRAME);
                lit |= glow(&player, still) > 0.0 || drawn(&player, still) || player.look(still, |_| false, |_| Some(Vec3::Y)).is_some();
                sent |= ps.emitters.iter().any(|e| e.slots() > 0);
            }
            assert!(lit || sent || heard > 0, "{name} (still: {still}) showed nothing");
            let lasts = player.get(&name).unwrap().lasts_s;
            assert_eq!(player.is_playing(id), lasts == 0.0 || lasts + FADE_S > 1.5, "{name}");
            player.end(id);
            for _ in 0..60 * 12 {
                player.step(FRAME, still, &mut ps, &mut yes);
                ps.tick(FRAME);
            }
            assert!(!player.is_playing(id) && ps.emitters.is_empty() && glow(&player, still) == 0.0 && !drawn(&player, still), "{name} left something behind");
        }
    }
}

/// Counts flashes as WCAG 2.3.1 does, at one place on the screen: a change of a tenth of its white or more and one back,
/// the darker of the two below four fifths of it; and for saturated red a change of 20 in 320.
#[derive(Default)]
struct Eye {
    /// Of the brightness and of the red: on its way up, its last turn, and when each flash began.
    white: (bool, f32, Vec<f64>),
    red: (bool, f32, Vec<f64>),
    was_red: bool,
    open: bool,
}

impl Eye {
    fn sees(&mut self, now: f64, light: [f32; 3]) {
        let [r, g, b] = light.map(tone_curve);
        let is_red = r > 0.0 && r >= 0.8 * (r + g + b);
        self.was_red |= is_red;
        let (white, much_red) = (0.2126 * r + 0.7152 * g + 0.0722 * b, (r - g - b).max(0.0));
        if !std::mem::replace(&mut self.open, true) {
            // What was there when it looked first is no flash.
            (self.white.1, self.red.1) = (white, much_red);
        }
        let turn = |(up, turn, began): &mut (bool, f32, Vec<f64>), now_is: f32, step: f32, counts: &dyn Fn(f32) -> bool| {
            if if *up { now_is <= *turn - step } else { now_is >= *turn + step } {
                if !*up && counts(*turn) {
                    began.push(now);
                }
                (*up, *turn) = (!*up, now_is);
            } else {
                *turn = if *up { turn.max(now_is) } else { turn.min(now_is) };
            }
        };
        turn(&mut self.white, white, FLASH_STEP, &|dark| dark < 0.8);
        let red = is_red || self.was_red;
        turn(&mut self.red, much_red, 20.0 / 320.0, &|_| red);
    }

    /// The most in any one second.
    fn worst(&self) -> usize {
        let of = |t: &[f64]| t.iter().map(|a| t.iter().filter(|b| **b >= *a && **b < *a + 1.0 - 1.0e-6).count()).max().unwrap_or(0);
        of(&self.white.2).max(of(&self.red.2))
    }
}

/// Play these over and over at one place, every `every_s` seconds and every other one half that later, and look at it:
/// at white walls right against the lamps, in a small white room and in the open, and farther and farther off; and
/// through what glows and hides, at three points of it, near its middle and far out, where its edge goes over them and
/// where its lines, its patches and its beads go past, before what is dark, dim, lit and in the sun, by the lamps or
/// without them. Back come the most flashes in a second at the worst of them, and how many
/// were let through. One that goes on by itself is ended when it is started again, or with `steady` is started once and stays. All of them give `light` times
/// their light.
fn flashes((mut player, mut ps): (EffectPlayer, ParticleSystem), names: &[&str], every_s: f64, fps: f32, lamps: usize, still: bool, steady: bool, light: f32) -> (usize, usize) {
    const WALLS: [f32; 5] = [0.5, 0.32, 0.17, 0.05, 0.01];
    // How much of the lamps' light falls on what is behind, and how light that is already.
    const BEHIND: [(f32, f32); 7] = [(0.0, 0.0), (0.05, 0.0), (0.5, 0.0), (0.0, 0.1), (0.1, 0.3), (0.0, 1.0), (0.0, 5.0)];
    // How far out a point is, as a part of a surface's size, and how late it is eaten away.
    const OUT: [(f32, f32); 3] = [(0.15, 0.95), (0.6, 0.5), (0.95, 0.2)];
    // At each of them seven ways to see it.
    const POINTS: usize = 21;
    let shown = |c: Vec3| {
        let peak = c.max_element().max(1.0);
        c.to_array().map(|v| tone_curve_inverse(v / peak) * peak)
    };
    let (mut guard, mut now, mut asked) = (FlashGuard::default(), 0.0_f64, 0);
    let mut next: Vec<(f64, Option<PlayId>)> = (0..names.len()).map(|i| ((i % 2) as f64 * every_s / 2.0, None)).collect();
    let mut eyes: Vec<Eye> = (0..WALLS.len() * 3 + POINTS * BEHIND.len()).map(|_| Eye::default()).collect();
    while now < 5.0 {
        for (name, (at, last)) in names.iter().zip(&mut next).filter(|(_, n)| now >= n.0 && now < 3.5) {
            *at += every_s;
            if let Some(id) = last.filter(|_| player.get(name).is_some_and(|e| e.lasts_s == 0.0)) {
                if steady {
                    continue;
                }
                player.end(id);
            }
            *last = player.play(name, Place::home(Vec3::ZERO));
            if let Some(id) = *last {
                player.scale(id, Scale { light, ..Default::default() });
            }
        }
        player.keep_lamps(still, &Frames::default(), &[Vec3::new(0.0, 1.7, 3.0)], lamps);
        player.step(1.0 / fps, still, &mut ps, &mut |ask| {
            let yes = guard.answer(now, ask);
            asked += usize::from(yes.is_some() && matches!(ask, Ask::New { .. }));
            yes
        });
        let lamps: Vec3 = player.lights(still, &Frames::default()).iter().map(|l| Vec3::from(l.color) * l.intensity * player.exposure.unwrap_or(1.0 / A_POWER)).sum();
        // What is left of what is behind, and what is added, at each point: the shaders' own sums at their most
        // (effect_surface.wgsl, effect_strip.wgsl).
        let mut through = [(1.0_f32, Vec3::ZERO); POINTS];
        for p in &player.playing {
            for (i, (l, run)) in player.live[&p.effect].layers(still).iter().zip(&p.layers).enumerate().filter(|(_, (_, run))| run.bright > 0.0) {
                let glow = |c: (f32, f32, f32), much: f32| Vec3::from(c) * (much * run.bright * p.scale.light);
                let mut lay = |i: usize, light: Vec3, hides: f32, sides: usize| {
                    for _ in 0..sides {
                        let (left, added) = &mut through[i];
                        let keeps = 1.0 - (hides * run.bright).clamp(0.0, 1.0);
                        (*left, *added) = (*left * keeps, *added * keeps + Vec3::from(shown(light)));
                    }
                };
                // What goes past `often` times in a second, one after another at three points: from -1 to 1 and back.
                let past = |k: usize, often: f32| ((k as f32 / 3.0 + p.id as f32 * 0.37 + i as f32 * 0.21 - often * p.age_s) * std::f32::consts::TAU).sin();
                match l {
                    Layer::Surface(s) => {
                        let out = run.grown / s.grow.iter().copied().fold(if s.grow.is_empty() { 1.0 } else { 1.0e-6 }, f32::max);
                        let (lines, even) = (if s.lines > 0.0 { 2.66 } else { 1.0 }, 1.0 + s.uneven);
                        let edge = s.edge * (1.0 + f32::from(s.touch_m > 0.0) + 2.0 * f32::from(run.gone > 0.0));
                        let (face, rim) = (glow(s.color, s.light * s.face), glow(s.edge_color, s.light * edge));
                        let [drift, turning, climb] = s.paces(1.0, 1.0);
                        let patches = (s.uneven_speed.abs() * drift + Vec3::from(s.size).max_element() * std::f32::consts::PI * s.turns.abs() * turning) / (2.0 * s.uneven_m.max(0.01));
                        for (k, (far, _)) in OUT.iter().enumerate().filter(|(_, (far, eaten))| out >= *far && run.gone < *eaten) {
                            let mut spots = vec![face, face * lines * even, face + rim, face + if out < far * 1.15 { rim } else { Vec3::ZERO }];
                            for n in 0..3 {
                                let patch = 1.0 + s.uneven * past(n, patches);
                                let line = if s.lines > 0.0 { 2.66 * (0.5 + 0.5 * past(n, s.lines * s.lines_speed * climb)).powi(2) } else { 1.0 };
                                spots.push(face * patch * line + if n == 2 { rim * (0.5 + 0.5 * patch) } else { Vec3::ZERO });
                            }
                            spots.iter().enumerate().for_each(|(i, light)| lay(i * 3 + k, *light, s.covers, 2));
                        }
                    }
                    Layer::Beam(Beam { color, light, covers, .. }) | Layer::Trail(Trail { color, light, covers, .. }) => {
                        let c = glow(*color, *light);
                        let core = c.lerp(Vec3::splat(c.max_element()), 0.65) * 1.6;
                        for (i, light) in [core, c * 0.5, c * 1.2, c].into_iter().enumerate() {
                            (0..3).for_each(|k| lay(i * 3 + k, light, *covers, 1));
                        }
                        for n in 0..3 {
                            let here = match l {
                                Layer::Beam(b) => {
                                    let bead = if b.beads > 0.0 { 0.45 + 0.9 * (0.5 + 0.5 * past(n, b.beads * b.beads_speed * held(b.beads * b.beads_speed))).powi(2) } else { 1.0 };
                                    // A bolt goes over into its next way, and off the point.
                                    bead * if b.again_s > 0.0 { 0.5 + 0.5 * past(n, 1.0 / b.again_s.max(1.0 / MOST_PAST)) } else { 1.0 }
                                }
                                Layer::Trail(t) if t.circle_s > 0.0 => {
                                    let round = t.circle_s.max(1.0 / MOST_PAST);
                                    let since = (p.age_s / round + n as f32 / 3.0).fract() * round;
                                    if since > p.age_s + 1.0e-3 { 0.0 } else { (1.0 - since / t.lasts_s.max(0.01)).max(0.0) }
                                }
                                _ => 1.0,
                            };
                            [core, c, c * 1.2].into_iter().enumerate().for_each(|(k, light)| lay(12 + n * 3 + k, light * here, *covers, 1));
                        }
                    }
                    _ => {}
                }
            }
        }
        let walls = [0.0, 0.1, 1.0].into_iter().flat_map(|lit| WALLS.map(|part| lamps * part + Vec3::splat(lit)));
        let points = through.iter().flat_map(|(left, added)| BEHIND.map(|(part, lit)| (lamps * part + Vec3::splat(lit)) * *left + *added));
        for (eye, light) in eyes.iter_mut().zip(walls.chain(points)) {
            eye.sees(now, light.to_array());
        }
        now += f64::from(1.0 / fps);
    }
    (eyes.iter().map(Eye::worst).max().unwrap(), asked)
}

/// NO SECOND HOLDS A FOURTH FLASH, WHATEVER A FILE SAYS AND HOWEVER MANY PLAY AT ONCE: every shipped effect started over and
/// over at one place, alone and all together, at three frame rates and both Effects levels, and a light, a shield and a
/// bolt written to strobe twenty times a second; counted as WCAG 2.3.1 does, in light the screen shows. And the guard is
/// a limit and not an off switch: flashes do come.
/// RED 2026-12-23 with a tenth for each to add unasked, as it was until then.
#[test]
fn no_file_flashes_more_than_three_times_in_any_second() {
    let mut over = Vec::new();
    let names: Vec<String> = shipped().0.names().map(str::to_string).collect();
    let all: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut look = |what: String, (worst, asked): (usize, usize), least: usize| {
        if worst > MOST_IN_A_SECOND {
            over.push(format!("{what}: {worst} flashes in one second"));
        }
        assert!(asked >= least, "{what}: only {asked} were let through");
    };
    for (fps, lamps) in [(30.0, 8), (60.0, 64), (144.0, 8)] {
        look(format!("all of them at {fps} frames a second, {lamps} lamps"), flashes(shipped(), &all, 0.23, fps, lamps, false, false, 1.0), 4);
    }
    for n in &all {
        for every_s in [0.12, 0.35] {
            look(format!("{n} every {every_s} s"), flashes(shipped(), &[*n], every_s, 60.0, 8, false, false, 1.0), 0);
        }
    }
    for eyes in OTHER_EYES {
        look(format!("all of them before eyes of {eyes}"), flashes(before(shipped(), eyes), &all, 0.23, 60.0, 64, false, false, 1.0), 4);
        for n in &all {
            look(format!("{n} before eyes of {eyes}"), flashes(before(shipped(), eyes), &[*n], 0.35, 60.0, 8, false, false, 1.0), 0);
        }
        let blinks = (0..400).map(|i| format!("{}.0", i % 2)).collect::<Vec<_>>().join(", ");
        for power in [0.02, 0.6, 6.0] {
            let text = format!("(lasts_s: 10.0, still: AsItIs, layers: [Light(for_s: 10.0, color: (1.0, 0.8, 0.6), power: {power}, reach_m: 9.0, strength: [{blinks}])])");
            look(format!("a lamp of {power} that strobes, before eyes of {eyes}"), flashes(before(one_file(&text), eyes), &["x"], 1.0, 60.0, 64, false, false, 1.0), 0);
        }
    }
    let strobe = (0..400).map(|i| format!("{}.0", i % 2)).collect::<Vec<_>>().join(", ");
    for color in ["(1.0, 1.0, 1.0)", "(1.0, 0.1, 0.05)", "(0.0, 0.0, 0.0)"] {
        let text = format!("(lasts_s: 10.0, still: AsItIs, layers: [Light(for_s: 10.0, color: {color}, power: 6.0, reach_m: 9.0, strength: [{strobe}]), Surface(for_s: 10.0, covers: 1.0, color: {color}, edge_color: {color}, strength: [{strobe}]), Beam(for_s: 10.0, color: {color}, jagged: 0.2, again_s: 0.05, strength: [{strobe}])])");
        look(format!("a strobe of {color}"), flashes(one_file(&text), &["x"], 1.0, 60.0, 64, false, false, 1.0), 6);
        for (grows, covers) in ["grow", "gone"].into_iter().flat_map(|g| [(g, 0.0), (g, 1.0)]) {
            let text = format!("(lasts_s: 10.0, still: AsItIs, layers: [Surface(for_s: 10.0, covers: {covers:?}, color: {color}, edge_color: {color}, {grows}: [{strobe}])])");
            look(format!("a {grows} strobe of {color}, {covers}"), flashes(one_file(&text), &["x"], 1.0, 60.0, 64, false, false, 1.0), if text.contains("covers: 0.0, color: (0.0") { 0 } else { 3 });
        }
    }
    assert!(over.is_empty(), "{over:#?}");
}

/// EVERY SHIPPED EFFECT FITS: played by itself it is let through whole, with Reduce motion and without. One with more
/// flashes than may be drawn would lose its last ones each time, and nobody would know why.
/// Seen red 2026-12-23 with the mind wave's two rings 0.45 seconds apart: "mind_wave (Reduce motion false): refused at 0.5 s".
#[test]
fn every_shipped_effect_fits_by_itself() {
    let mut refused = Vec::new();
    let names: Vec<String> = shipped().0.names().map(str::to_string).collect();
    for (name, still, eyes) in names.iter().flat_map(|n| [false, true].map(|s| (n, s))).flat_map(|(n, s)| [1.0].into_iter().chain(OTHER_EYES).map(move |e| (n, s, e))) {
        let (mut player, mut ps) = before(shipped(), eyes);
        let mut guard = FlashGuard::new();
        player.play(name, Place::home(Vec3::ZERO));
        for i in 0..60 * 8 {
            let now = f64::from(i) / 60.0;
            player.step(FRAME, still, &mut ps, &mut |ask| {
                assert!(!still || matches!(ask, Ask::New { still: true } | Ask::GoesOn(_)), "{name}: Reduce motion lets through one a second");
                let yes = guard.answer(now, ask);
                if yes.is_none() && matches!(ask, Ask::New { .. }) {
                    refused.push(format!("{name} (Reduce motion {still}, eyes {eyes}): refused at {now:.1} s"));
                }
                yes
            });
        }
    }
    refused.dedup();
    assert!(refused.is_empty(), "{refused:#?}");
}

/// THE EYES' OWN CHANGE IS NO FLASH: a fire that burns while they get used to the dark, two thousand times over in twenty
/// seconds, and back to the day in two, is never asked about again and never goes dim.
/// Seen red 2026-12-23 with their change counted: "from 8.081645 to 6.838708 after 20 frames".
#[test]
fn a_fire_burns_on_while_the_eyes_change() {
    let (mut player, mut ps) = before(shipped(), 1.0);
    player.play("campfire", Place::home(Vec3::ZERO));
    (0..180).for_each(|_| _ = player.step(FRAME, false, &mut ps, &mut yes));
    let burns = glow(&player, false);
    for i in 0..60 * 22 {
        let part = if i < 1200 { i as f32 / 1200.0 } else { 1.0 - (i - 1200) as f32 / 120.0 };
        player.seen_with(2000.0_f32.powf(part) / A_POWER);
        player.step(FRAME, false, &mut ps, &mut no);
        let now = glow(&player, false);
        assert!(now > burns * 0.85, "from {burns} to {now} after {i} frames");
    }
}

/// WHAT GOES ON COMES UP AND IS QUIET: all the effects that do, begun at once, come up one after another, and then
/// none of them flashes or asks any more. The bursts on the street wait for that (effects_row.rs).
/// Seen red 2026-12-23 with a flash held while its light stays up: "the last flash or question at 59.98 s, of 12 effects".
#[test]
fn what_goes_on_leaves_the_guard_quiet() {
    let (mut player, mut ps) = shipped();
    let steady: Vec<String> = player.names().filter(|n| player.get(n).is_some_and(|e| e.lasts_s == 0.0)).map(str::to_string).collect();
    assert!(steady.len() >= 6, "{steady:?}");
    for n in &steady {
        player.play(n, Place::home(Vec3::ZERO));
    }
    let (mut guard, mut last) = (FlashGuard::new(), 0.0_f64);
    for i in 0..60 * 60 {
        let now = f64::from(i) / 60.0;
        player.step(FRAME, false, &mut ps, &mut |ask| {
            let yes = guard.answer(now, ask);
            if yes.is_some() || matches!(ask, Ask::New { .. }) {
                last = now;
            }
            yes
        });
    }
    assert!((1.0..25.0).contains(&last), "the last flash or question at {last} s, of {} effects", steady.len());
}

/// THE SAME OF EVERY MIX (and of the strong row's light): each shipped effect started over every twentieth of a second to every second, all of them at
/// once, each with each other one, and each beside one that stays, at both Effects levels, and with Reduce motion. It takes minutes, so it is run by
/// name, after a change to the guard, to the player or to what an effect gives.
#[test]
#[ignore = "takes minutes; run it by name after a change to the flash guard, the player or an effect"]
fn no_mix_of_the_shipped_effects_flashes_more_than_three_times_in_any_second() {
    let names: Vec<String> = shipped().0.names().map(str::to_string).collect();
    let all: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut runs: Vec<(Vec<&str>, f64, f32, usize, bool, bool, f32)> = Vec::new();
    for every_s in (1..=20).map(|i| f64::from(i) * 0.05) {
        for n in &all {
            runs.extend([(64, false, 1.0), (8, false, 1.0), (64, true, 1.0), (64, false, 2.0)].map(|(lamps, still, light)| (vec![*n], every_s, 60.0, lamps, still, false, light)));
        }
        if every_s > 0.1 {
            runs.extend([(30.0, 64, 1.0), (60.0, 8, 1.0), (144.0, 64, 1.0), (60.0, 64, 2.0)].map(|(fps, lamps, light)| (all.clone(), every_s, fps, lamps, false, false, light)));
        }
    }
    for (i, a) in all.iter().enumerate() {
        for (k, b) in all[i + 1..].iter().enumerate() {
            runs.extend([(0.13, 60.0), (0.31, 30.0), (0.47, 60.0)].map(|(every_s, fps)| (vec![*a, *b], every_s, fps, if (i + k) % 2 == 0 { 8 } else { 64 }, false, false, 1.0)));
        }
    }
    // One that goes on, and beside it one that comes again and again.
    let goes_on = |n: &&&str| shipped().0.get(n).is_some_and(|e| e.lasts_s == 0.0);
    let (stay, come): (Vec<&str>, Vec<&str>) = (all.iter().filter(goes_on).copied().collect(), all.iter().filter(|n| !goes_on(n)).copied().collect());
    for (a, b) in stay.iter().flat_map(|a| come.iter().map(move |b| (*a, *b))) {
        for light in [1.0, 2.0] {
            runs.extend([0.13, 0.35, 0.6, 0.9].map(|every_s| (vec![a, b], every_s, 60.0, 64, false, true, light)));
        }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let over = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                loop {
                    // Each mix before each pair of eyes.
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((names, every_s, fps, lamps, still, steady, light)) = runs.get(i / 4) else { break };
                    let eyes = [1.0, OTHER_EYES[0], OTHER_EYES[1], OTHER_EYES[2]][i % 4];
                    let (worst, _) = flashes(before(shipped(), eyes), names, *every_s, *fps, *lamps, *still, *steady, *light);
                    if worst > MOST_IN_A_SECOND {
                        let who = if names.len() > 2 { "all".to_string() } else { names.join(" and ") };
                        over.lock().unwrap().push(format!("{worst} flashes in one second: {who} every {every_s:.2} s, {fps} frames, {lamps} lamps, Reduce motion {still}, the first stays {steady}, {light} times their light, eyes {eyes}"));
                    }
                }
            });
        }
    });
    let over = over.into_inner().unwrap();
    assert!(over.is_empty(), "{} of {} mixes: {:#?}", over.len(), runs.len(), &over[..over.len().min(40)]);
}

/// WHAT HIDES NEVER HIDES MORE THAN ALL, and it hides as much however much light it gives: every shipped effect in the
/// calm row, as it is and in the strong row, and files that ask for more. Past one, the picture behind is shown in
/// opposite colours.
/// RED 2026-12-23 with the light multiplied into it, as the strong row had it.
#[test]
fn nothing_hides_more_than_all_of_what_is_behind_it() {
    let look = |(mut player, mut ps): (EffectPlayer, ParticleSystem), name: &str, light: f32| -> Vec<f32> {
        let id = player.play(name, Place::home(Vec3::ZERO)).unwrap();
        player.scale(id, Scale { light, ..Default::default() });
        let frames = (0..200).flat_map(|_| {
            player.step(FRAME, false, &mut ps, &mut yes);
            player.pieces(false, &Frames::default(), Vec3::ZERO, None).covers()
        });
        frames.collect()
    };
    let names: Vec<String> = shipped().0.names().map(str::to_string).collect();
    let mut hides = 0;
    for name in &names {
        let own = look(shipped(), name, 1.0);
        hides += usize::from(own.iter().any(|c| *c > 0.2));
        for light in [2.0, 0.4] {
            let covers = look(shipped(), name, light);
            let most = covers.iter().copied().fold(0.0, f32::max);
            assert!(covers.iter().all(|c| (0.0..=1.0).contains(c)), "{name} gives {light} times its light and hides {most}");
            assert_eq!(covers, own, "{name} hides as much at {light} times its light");
        }
    }
    assert!(hides >= 5, "{hides} of {} hide something", names.len());
    for layer in ["Surface(covers: 3.0)", "Beam(covers: 3.0)", "Trail(covers: 3.0, circle_m: 1.0, circle_s: 4.0)"] {
        let covers = look(one_file(&format!("(still: AsItIs, layers: [{layer}])")), "x", 2.0);
        assert!(!covers.is_empty() && covers.iter().all(|c| (0.0..=1.0).contains(c)), "{layer}: {covers:?}");
    }
    // One that comes up hides more and more, and not all of it at once.
    let covers = look(one_file("(still: AsItIs, layers: [Beam(covers: 1.0, rise_s: 1.0)])"), "x", 1.0);
    assert!(covers[0] < 0.05 && covers.last().is_some_and(|c| *c == 1.0), "{:?}", &covers[..4]);
}

/// THE COUNTING ITSELF: ten blinks a second are ten, a change of nine hundredths is none, one that stays above four
/// fifths is none, and red counts from a sixteenth.
#[test]
fn flashes_are_counted_as_the_rule_has_them() {
    let blinks = |a: [f32; 3], b: [f32; 3]| {
        let mut eye = Eye::default();
        for i in 0..100 {
            eye.sees(f64::from(i) * 0.05, if i % 2 == 0 { a } else { b }.map(tone_curve_inverse));
        }
        eye.worst()
    };
    assert_eq!(blinks([0.0; 3], [0.5; 3]), 10);
    assert_eq!((blinks([0.0; 3], [0.09; 3]), blinks([0.0; 3], [0.11; 3])), (0, 10));
    assert_eq!((blinks([0.82; 3], [0.98; 3]), blinks([0.75; 3], [0.98; 3])), (0, 10));
    assert_eq!((blinks([0.0; 3], [0.08, 0.0, 0.0]), blinks([0.0; 3], [0.05, 0.0, 0.0])), (10, 0));
}

/// WHAT IS DRAWN NEVER STROBES, whichever line of a file tries: its strength, its size, how much of it is there, a
/// small part of a huge light, a waver; as a light, a surface, a beam, a trail or a bend. Watched at what the card is
/// told and not at what the player thinks. Each still flashes, as often as it may.
/// Written against the first player, which asked only when `strength` rose by a tenth: "Surface(for_s: 10.0, gone:
/// ..." flashed 20 times in one second, and so did `grow` and the light of a thousand.
/// Seen red 2026-12-23 with a rise drawn without asking: a light "flashed 20 times in one second".
#[test]
fn no_line_of_a_file_makes_what_is_drawn_strobe() {
    let strobe = |to: &str| (0..400).map(|i| if i % 2 == 0 { "0.0" } else { to }).collect::<Vec<_>>().join(", ");
    let (all, bit) = (strobe("1.0"), strobe("0.09"));
    let low = (0..400).map(|i| if i % 2 == 0 { "0.1" } else { "0.195" }).collect::<Vec<_>>().join(", ");
    let lamp = "for_s: 10.0, color: (1.0, 1.0, 1.0), reach_m: 9.0";
    let files = [
        format!("Light({lamp}, power: 6.0, strength: [{all}])"),
        format!("Light({lamp}, power: 1000.0, strength: [{bit}])"),
        format!("Light({lamp}, power: 1000.0, waver: 1.0)"),
        // Between a tenth and a fifth of a white wall's light, where the tone curve is steepest.
        format!("Light({lamp}, power: 6.0, strength: [{low}])"),
        format!("Surface(for_s: 10.0, strength: [{all}])"),
        format!("Surface(for_s: 10.0, gone: [{all}])"),
        format!("Surface(for_s: 10.0, filled: [{all}])"),
        format!("Surface(for_s: 10.0, grow: [{all}])"),
        format!("Surface(for_s: 10.0, light: 100.0, strength: [{bit}])"),
        format!("Surface(for_s: 10.0, light: 0.1, edge: 1000.0, strength: [{bit}])"),
        format!("Beam(for_s: 10.0, light: 1.0, strength: [{all}])"),
        format!("Beam(for_s: 10.0, light: 100.0, strength: [{bit}])"),
        format!("Trail(for_s: 10.0, light: 1.0, circle_m: 1.0, circle_s: 1.0, strength: [{all}])"),
        format!("Bend(for_s: 10.0, kind: Pull, push: 0.5, strength: [{all}])"),
    ];
    for layer in files {
        let (mut player, mut ps) = one_file(&format!("(lasts_s: 10.0, still: AsItIs, layers: [{layer}])"));
        player.play("x", Place::home(Vec3::ZERO));
        let (mut guard, mut now, mut flashes) = (FlashGuard::default(), 0.0_f64, Vec::new());
        // A lamp's light as the screen shows it on a white wall right against it and on walls farther and farther off, which
        // get a part of it; and what the effect draws itself, at its brightest and where it is softer.
        let walls = [1.0, 0.5, 0.2, 0.1, 0.03, 0.01, 0.001];
        let mut places = [(false, 0.0_f32); 14];
        for _ in 0..600 {
            player.step(FRAME, false, &mut ps, &mut |ask| guard.answer(now, ask));
            let lamp = glow(&player, false) / 2.0;
            let drawn = player.pieces(false, &Frames::default(), Vec3::ZERO, None).light();
            for (i, (up, turn)) in places.iter_mut().enumerate() {
                let part = walls[i % walls.len()];
                let seen = if i < walls.len() { tone_curve(lamp * part) } else { tone_curve(light_shown(drawn * part)) };
                // A hundredth more than the step, so that rounding is no flash.
                let turned = if *up { seen <= *turn - FLASH_STEP * 1.01 } else { seen >= *turn + FLASH_STEP * 1.01 };
                *turn = if turned { seen } else if *up { turn.max(seen) } else { turn.min(seen) };
                *up ^= turned;
                if turned && *up {
                    flashes.push((i, now));
                }
            }
            now += f64::from(FRAME);
        }
        let worst = flashes.iter().map(|(i, t)| flashes.iter().filter(|(j, u)| i == j && *u >= *t && *u < *t + 1.0).count()).max().unwrap_or(0);
        let most = (0..places.len()).map(|i| flashes.iter().filter(|(j, _)| i == *j).count()).max().unwrap_or(0);
        let what = &layer[..layer.len().min(90)];
        assert!(worst <= MOST_IN_A_SECOND, "{what} ... flashed {worst} times in one second");
        assert!(layer.contains("waver") || most >= 10, "{what} ... flashed {most} times in all");
    }
}

/// NO STEP OF A LAMP'S LIGHT LOOKS BIGGER THAN IT IS COUNTED: from any brightness to any other, on a white wall beside it
/// and on every one farther off, the screen's change is at most the change by `seen`; and what hides a part of any light
/// behind it, twice, changes the screen by no more than `hidden` has it.
#[test]
fn no_step_of_light_looks_bigger_than_it_is_counted() {
    let lights: Vec<f32> = std::iter::once(0.0).chain((0..60).map(|i| 0.001 * 1.3_f32.powi(i))).collect();
    let mut closest = f32::MAX;
    for (i, &dim) in lights.iter().enumerate() {
        for (less, more) in (0..20).flat_map(|a| (a..=20).map(move |b| (a as f32 / 20.0, b as f32 / 20.0))) {
            let left = |part: f32| tone_curve(dim * (1.0 - part) * (1.0 - part));
            assert!(left(less) - left(more) <= hidden(more) - hidden(less) + 1.0e-5, "{less} to {more} of {dim} hidden");
        }
        for &bright in &lights[i + 1..] {
            for part in (0..60).map(|k| 0.85_f32.powi(k)) {
                let (shown, counted) = (tone_curve(bright * part) - tone_curve(dim * part), seen(bright) - seen(dim));
                assert!(shown <= counted + 1.0e-5, "{dim} to {bright}, {part} of it: {shown} is shown and {counted} counted");
                closest = closest.min(counted / shown.max(1.0e-6));
            }
        }
    }
    assert!(closest < 1.1, "and it is counted no bigger than it needs to be: {closest} times");
}

/// PARTICLES THAT COME TOGETHER ASK TOO: bright ones let out for a moment are a flash like a burst, and wait until
/// they may; what a stream of them that goes on, or a puff of smoke, does is none.
/// Seen red 2026-12-23 with every flash let through: "sparks for 0.4 s".
#[test]
fn a_moment_of_bright_particles_asks_and_waits() {
    let file = |row: &str, for_s: f32| format!("(lasts_s: 2.0, still: AsItIs, layers: [Particles(effect: \"{row}\", for_s: {for_s:?})])");
    for (row, for_s, asks) in [("sparks", 0.4, true), ("sparks", 1.5, false), ("smoke", 0.4, false), ("explosion", 0.0, true)] {
        let (mut player, mut ps) = one_file(&file(row, for_s));
        player.play("x", Place::home(Vec3::ZERO));
        let mut asked = 0;
        player.step(FRAME, false, &mut ps, &mut |_| {
            asked += 1;
            None
        });
        assert_eq!(asked > 0, asks, "{row} for {for_s} s");
        let streams = |ps: &ParticleSystem| ps.emitters.iter().any(|e| e.streams);
        assert_eq!(streams(&ps), !asks);
        player.step(FRAME, false, &mut ps, &mut yes);
        assert_eq!(streams(&ps), row != "explosion", "{row} comes as soon as it may");
    }
}

/// EVERY SHIPPED FILE GETS THE PACE IT ASKS FOR: none is written faster than the game will go, so what stands in it is
/// what is seen.
/// Seen red 2026-12-23 with a ring of the black hole at two turns a second: "singularity: a Ring is held back".
#[test]
fn every_shipped_file_gets_the_pace_it_asks_for() {
    let (player, _) = shipped();
    for name in player.names() {
        let e = player.get(name).unwrap();
        for l in e.layers.iter().chain(e.instead()) {
            match l {
                Layer::Surface(s) => assert_eq!(s.paces(1.0, 1.0), [1.0; 3], "{name}: a {:?} is held back", s.form),
                Layer::Beam(b) => assert!(held(b.beads * b.beads_speed) == 1.0 && (b.again_s == 0.0 || b.again_s * MOST_PAST >= 1.0), "{name}: its beam is held back"),
                Layer::Trail(t) => assert!(t.circle_s == 0.0 || t.circle_s * MOST_PAST >= 1.0, "{name}: its trail is held back"),
                _ => {}
            }
        }
    }
}

/// A BOLT NEVER JUMPS: whatever its file asks for it goes over from one way into the next, no part of it farther in a
/// frame than a few centimetres of its metre; and it does move.
/// Seen red 2026-12-23 with no way from one bolt to the next: "0.32715747 m in a frame".
#[test]
fn a_bolt_never_jumps() {
    let (mut player, mut ps) = one_file("(still: AsItIs, layers: [Beam(to: (0.0, 0.0, 1.0), jagged: 0.2, again_s: 0.01)])");
    player.play("x", Place::home(Vec3::ZERO));
    let (mut was, mut farthest): (Vec<Vec3>, f32) = (Vec::new(), 0.0);
    for _ in 0..120 {
        player.step(FRAME, false, &mut ps, &mut yes);
        let now = player.pieces(false, &Frames::default(), Vec3::X * 5.0, None).strip_corners();
        farthest = was.iter().zip(&now).map(|(a, b)| a.distance(*b)).fold(farthest, f32::max);
        was = now;
    }
    assert!((0.0004..0.08).contains(&farthest), "{farthest} m in a frame");
}

/// A LAYER THAT IS ANOTHER ONE AFTER A SAVE BEGINS ANEW, and the others go on: smoke put where the fire was is smoke,
/// though there are as many layers as before. Reduce motion turned on or off while it plays changes to its other
/// version, whose sound is not made up for.
/// Seen red 2026-12-23 with only the kind of layer compared: the fire went on where sparks had been written.
#[test]
fn another_layer_in_ones_place_begins_anew() {
    let text = r#"(still: Instead([Particles(effect: "dust"), Sound(id: "sfx.crash")]), layers: [Particles(effect: "fire"), Particles(effect: "sparks", amount: 0.5)])"#;
    let (mut player, mut ps) = one_file(text);
    player.play("x", Place::home(Vec3::ZERO));
    player.step(FRAME, false, &mut ps, &mut yes);
    let going = |ps: &ParticleSystem| ps.emitters.iter().filter(|e| e.active).map(|e| (e.emitter_type.clone(), e.id())).collect::<Vec<_>>();
    let first = going(&ps);
    assert_eq!(first.iter().map(|e| e.0.as_str()).collect::<Vec<_>>(), ["fire", "sparks"]);
    player.set("x", Effect::from_text(&text.replace("\"fire\"", "\"smoke\"").replace("0.5", "0.7")).unwrap());
    player.step(FRAME, false, &mut ps, &mut yes);
    let now = going(&ps);
    assert_eq!(now.iter().map(|e| e.0.as_str()).collect::<Vec<_>>(), ["sparks", "smoke"]);
    assert_eq!(now[0], first[1], "the sparks went on, with their new number");
    assert!(player.step(FRAME, true, &mut ps, &mut yes).is_empty(), "no crash long after it");
    assert_eq!(going(&ps).iter().map(|e| e.0.as_str()).collect::<Vec<_>>(), ["dust"]);
}

/// WHAT GOES WITH SOMEBODY FROM THE HOME TO THE GROUND LEAVES WHAT IS IN THE AIR BEHIND: its flames come out in the
/// new frame from an emitter of their own, and the old one ends.
/// Seen red 2026-12-23 with the change of place not looked at: "left: [(Home, true)], right: [(Home, false),
/// (Ground, true)]".
#[test]
fn an_effect_changes_frames_with_whom_it_is_on() {
    let (mut player, mut ps) = one_file(r#"(still: AsItIs, layers: [Particles(effect: "fire"), Trail(lasts_s: 5.0)])"#);
    let id = player.play("x", Place::home(Vec3::ZERO)).unwrap();
    for i in 0..5 {
        player.move_to(id, Place::home(Vec3::X * i as f32));
        player.step(FRAME, false, &mut ps, &mut yes);
    }
    player.move_to(id, Place { space: Space::Ground, ..Place::home(Vec3::Z * 9.0) });
    player.step(FRAME, false, &mut ps, &mut yes);
    let flames: Vec<_> = ps.emitters.iter().map(|e| (e.space, e.active)).collect();
    assert_eq!(flames, [(Space::Home, false), (Space::Ground, true)]);
    assert_eq!(player.playing[0].layers[1].path.len(), 1, "the trail begins where it is now");
}

/// TOLD NO, AN EFFECT LOSES ITS FLASH AND KEEPS THE REST: the light stays out and the bright burst does
/// not come, while its smoke and its sound do; and a burst and a light in the same instant ask once.
/// Seen red 2026-12-23 with the answer not listened to: "left: (true, true), right: (false, false)".
#[test]
fn a_flash_told_no_is_not_drawn_and_the_rest_is() {
    let text = r#"(lasts_s: 1.0, still: AsItIs, layers: [
        Particles(effect: "explosion"), Particles(effect: "smoke"), Sound(id: "sfx.crash"),
        Light(for_s: 0.3, color: (1.0, 0.8, 0.5), power: 40.0, reach_m: 12.0, strength: [1.0, 0.4, 0.0]),
    ])"#;
    for yes in [true, false] {
        let (mut player, mut ps) = one_file(text);
        player.play("x", Place::home(Vec3::ZERO));
        let (mut asked, mut brightest, mut heard) = (0, 0.0_f32, Vec::new());
        for _ in 0..15 {
            heard.extend(player.step(FRAME, false, &mut ps, &mut |ask| {
                asked += usize::from(ask == Ask::New { still: false });
                yes.then_some(1)
            }));
            ps.tick(FRAME);
            brightest = brightest.max(glow(&player, false));
        }
        assert_eq!(heard.iter().map(|h| h.1.as_str()).collect::<Vec<_>>(), ["sfx.crash"], "its sound comes either way");
        let sent = |n: &str| ps.emitters.iter().any(|e| e.emitter_type == n && e.slots() > 0);
        assert!(sent("smoke"));
        assert_eq!((sent("explosion"), brightest > 30.0), (yes, yes));
        if yes {
            assert_eq!(asked, 1, "the burst and its light are one flash");
        } else {
            assert_eq!(brightest, 0.0);
        }
    }
}

/// A STRUCK SHIELD RIPPLES WHERE IT WAS STRUCK, for a while, and the last few places at most; one with no
/// surface has nothing to ripple, and when the screen may not flash nothing is drawn.
/// Seen red 2026-12-23 with where the shield stands left out: "on its face, on that side: [5, 0, 1.05]".
#[test]
fn a_struck_shield_ripples_where_it_was_struck() {
    let (mut player, mut ps) = shipped();
    let id = player.play("shield", Place::home(Vec3::X * 5.0)).unwrap();
    player.step(FRAME, false, &mut ps, &mut yes);
    assert!(!player.hit(id, Vec3::Z, false, &mut no), "the screen said no");
    assert!(player.playing[0].hits.is_empty());
    assert!(player.hit(id, Vec3::Z, false, &mut yes));
    let at = player.playing[0].hits[0].0;
    assert!(at.distance(Vec3::new(5.0, 1.0, 1.05)) < 1e-3, "on its face, on that side: {at}");
    for i in 0..9 {
        assert!(player.hit(id, Vec3::new(i as f32, 1.0, 0.0), false, &mut yes));
    }
    assert_eq!(player.playing[0].hits.len(), crate::renderer::effect_shapes::HITS);
    for _ in 0..(HIT_S / FRAME) as usize + 2 {
        player.step(FRAME, false, &mut ps, &mut yes);
    }
    assert!(player.playing[0].hits.is_empty(), "the ripples die away");
    // Its ring counts for as long as it runs out, and a second more.
    let (mut player, mut ps) = shipped();
    let (mut guard, mut now) = (FlashGuard::new(), 0.0);
    let id = player.play("shield", Place::home(Vec3::ZERO)).unwrap();
    for i in 0..150 {
        now += f64::from(FRAME);
        player.step(FRAME, false, &mut ps, &mut |ask| guard.answer(now, ask));
        if i == 90 {
            assert!(player.hit(id, Vec3::Z, false, &mut |ask| guard.answer(now, ask)));
        }
    }
    assert_eq!(guard.answer(now + 1.0, Ask::GoesOn(2)), Some(2), "its ring is one flash until it is gone");
    let fire = player.play("campfire", Place::home(Vec3::ZERO)).unwrap();
    assert!(!player.hit(fire, Vec3::Z, false, &mut yes));
}

/// A BEAM ENDS AT WHOM IT HITS when the game knows, and where its file says when it does not; and it goes
/// on ending there as they move.
/// Seen red 2026-12-23 with the file's own end used: 3 m ahead, whatever the game said.
#[test]
fn a_beam_ends_where_the_game_says() {
    let (mut player, mut ps) = one_file("(still: AsItIs, layers: [Beam(from: (0.0, 1.0, 0.0), to: (0.0, 1.0, 3.0), width_m: 0.1)])");
    let id = player.play("x", Place::home(Vec3::ZERO)).unwrap();
    player.step(FRAME, false, &mut ps, &mut yes);
    let ends = |player: &EffectPlayer| {
        let c = player.pieces(false, &Frames::default(), Vec3::ZERO, None).strip_corners();
        (c[0], c[c.len() - 1])
    };
    assert_eq!(ends(&player), (Vec3::Y, Vec3::new(0.0, 1.0, 3.0)));
    for far in [Vec3::new(4.0, 2.0, 1.0), Vec3::new(5.0, 2.0, 1.0)] {
        player.move_to(id, Place { to: Some(far), ..Place::home(Vec3::ZERO) });
        assert!(ends(&player).1.distance(far) < 1e-4, "{:?}", ends(&player));
    }
}

/// A TRAIL IS WHERE ITS HEAD HAS BEEN, for as long as it lasts and no longer, and it stays where it is
/// when the ground's frame moves under it.
/// Seen red 2026-12-23 with no point of it ever let go: "half a second of it: 0 to 5.9".
#[test]
fn a_trail_is_where_its_head_has_been() {
    let (mut player, mut ps) = one_file("(still: AsItIs, layers: [Trail(lasts_s: 0.5)])");
    let id = player.play("x", Place { space: Space::Ground, ..Place::home(Vec3::ZERO) }).unwrap();
    for i in 0..60 {
        player.move_to(id, Place { space: Space::Ground, ..Place::home(Vec3::X * i as f32 * 0.1) });
        player.step(FRAME, false, &mut ps, &mut yes);
    }
    let path = |player: &EffectPlayer| player.playing[0].layers[0].path.iter().map(|p| p.0.x).collect::<Vec<_>>();
    let (first, last) = (path(&player)[0], *path(&player).last().unwrap());
    assert!((last - 5.9).abs() < 1e-4 && (last - first - 3.0).abs() < 0.25, "half a second of it: {first} to {last}");
    player.shift(Space::Ground, Vec3::X * 100.0);
    assert!((path(&player)[0] - first - 100.0).abs() < 1e-3);
    // It stands still: the trail runs out behind it, and only its head is left, which draws nothing.
    for _ in 0..40 {
        player.step(FRAME, false, &mut ps, &mut yes);
    }
    assert!(path(&player).len() <= 1, "{:?}", path(&player));
    assert!(player.pieces(false, &Frames { ground: Some((Quat::IDENTITY, Vec3::ZERO)), ..Default::default() }, Vec3::ZERO, None).strip_corners().is_empty());
}

/// Where the puffs of the first layer's smoke are, by how far they are from its point; and how many there are.
fn puffs(player: &EffectPlayer) -> (f32, usize) {
    let all = player.pieces(false, &Frames::default(), Vec3::ZERO, None).smokes.first().map_or(Vec::new(), |s| s.trail.puffs(&s.look));
    (all.iter().map(|p| Vec3::from(p.at).length()).sum::<f32>() / all.len().max(1) as f32, all.len())
}

/// A SMOKE STREAMS BACK FROM WHAT FLIES, and ends a puff at a time: nothing thick is gone from one picture to the next.
/// Seen red (2026-12-26), with the smoke let go when its effect ends: "84 puffs went at once, and 0 are left".
#[test]
fn a_smoke_trails_what_flies_and_dies_a_puff_at_a_time() {
    let (mut player, mut ps) = one_file("(still: AsItIs, layers: [Smoke(lasts_s: 2.0)])");
    let at = |x: f32| Place::home(Vec3::X * x);
    let id = player.play("x", at(0.0)).unwrap();
    for i in 0..180 {
        player.move_to(id, at(i as f32 * 8.0 * FRAME));
        player.step(FRAME, false, &mut ps, &mut yes);
    }
    let pieces = player.pieces(false, &Frames::default(), Vec3::ZERO, None);
    assert_eq!(pieces.smokes.len(), 2, "its body's and its wisps");
    let s = &pieces.smokes[0];
    assert!((s.at - Vec3::new(179.0 * 8.0 * FRAME, 1.25, 0.0)).length() < 1.0e-3, "it hangs on the chest: {}", s.at);
    assert!(s.flight.pace > 0.95 && s.trail.middle().x < -1.5, "at {} of full pace its middle is at {}", s.flight.pace, s.trail.middle());
    player.end(id);
    let mut last = puffs(&player).1;
    let mut most = 0;
    for _ in 0..60 * 4 {
        player.step(FRAME, false, &mut ps, &mut yes);
        let now = puffs(&player).1;
        most = most.max(last.saturating_sub(now));
        last = now;
    }
    assert!(most <= 6 && last == 0 && !player.is_playing(id), "{most} puffs went at once, and {last} are left");
}

/// A WAVE OF ONE EFFECT PUSHES THE SMOKE OF ANOTHER, wherever each is played, as long as that has a place in the scene; and there is none with
/// Reduce motion on.
/// Seen red (2026-12-26), with a push of nothing: "pushed, the puffs are 1.0789976 m away; left alone, 1.0481024".
#[test]
fn a_wave_pushes_every_smoke_in_its_place() {
    let after = |still: bool, space: Space| {
        let (mut player, mut ps) = one_file("(still: AsItIs, layers: [Smoke(lasts_s: 2.6)])");
        let wave = Effect::parse("(lasts_s: 3.0, still: AsItIs, layers: [Wave(for_s: 2.0, from: (0.0, 1.0, 0.0))])", &|_| true, &|_| true).unwrap();
        player.live.insert("w".into(), wave);
        // The home is turned and far off in the scene, and there is no ground: a wave there reaches nothing.
        let (turn, off) = (Quat::from_rotation_z(1.1) * Quat::from_rotation_y(0.4), Vec3::new(700.0, -20.0, 90.0));
        let home = Frames::flat((turn, off));
        player.play("x", Place::home(Vec3::ZERO)).unwrap();
        (0..180).for_each(|_| _ = player.step(FRAME, still, &mut ps, &mut yes));
        let there = if space == Space::Render { Place::render(off, turn * Vec3::Y) } else { Place { space, ..Place::home(Vec3::ZERO) } };
        player.play("w", there).unwrap();
        for _ in 0..40 {
            player.keep_lamps(still, &home, &[Vec3::ZERO], 8);
            player.step(FRAME, still, &mut ps, &mut yes);
        }
        (puffs(&player).0, player.waves().len())
    };
    let (pushed, left) = (after(false, Space::Home), after(false, Space::Ground));
    let from_the_scene = after(false, Space::Render).0;
    assert!((from_the_scene - pushed.0).abs() < 0.05, "the same wave in the scene's own metres: {from_the_scene} m, not {}", pushed.0);
    let still = after(true, Space::Home);
    assert!(pushed.1 == 1 && pushed.0 > left.0 + 0.4, "pushed, the puffs are {} m away; left alone, {}", pushed.0, left.0);
    assert!(still.1 == 0 && (still.0 - left.0).abs() < 0.3, "with Reduce motion on there are {} waves and the puffs are {} m away", still.1, still.0);
}

/// WHAT IS SEEN THROUGH A DOT of the picture is the same for the smoke, in its own turned and smaller metres, as for the camera.
/// Seen red (2026-12-26), with its rays left unturned: "0, 0 is drawn at -0.6151931, 0.27847612".
#[test]
fn a_smoke_sees_the_eye_from_its_own_place() {
    let mut camera = crate::renderer::Camera::new();
    (camera.position, camera.yaw, camera.pitch) = (Vec3::new(3.0, 2.0, 7.0), 0.6, -0.2);
    let (at, turn) = (Vec3::new(1.0, 0.5, 2.0), Quat::from_rotation_y(0.8) * Quat::from_rotation_x(0.3));
    let flight = Flight { way: Vec3::X, pace: 0.0, up: Vec3::Y, feet: Vec3::NEG_Y };
    let s = Smoke { trail: Default::default(), look: Default::default(), flight, wave: None, at, turn, size: 0.5, away: 0.0 };
    let lamp = RoomLight::lamp(Vec3::new(1.0, 3.0, 2.0), [1.0; 3], 800.0, 12.0);
    let seen = s.seen(&camera, (1280, 720), ([0.0, 1.0, 0.0], [1.0; 3], 1.0), Vec3::ZERO, &[lamp]).unwrap();
    for (x, y) in [(0.0, 0.0), (0.8, -0.5), (-0.4, 0.9)] {
        // A point 5 m down that ray, by the smoke's own numbers: the camera draws it in that dot.
        let own = seen.eye + (seen.ahead + seen.right * x + seen.up * y) * 10.0;
        let dot = camera.view_projection_matrix().project_point3(at + turn * own * 0.5);
        assert!((dot.x - x).abs() < 1.0e-3 && (dot.y - y).abs() < 1.0e-3, "{x}, {y} is drawn at {}, {}", dot.x, dot.y);
        let (a, b) = (seen.view_proj.project_point3(own), dot);
        assert!(a.distance(b) < 1.0e-3, "{a} is not {b}");
    }
    // The lamp stands 2.5 m over it: five of its own metres.
    assert!((seen.lamp_at.length() - 5.0).abs() < 1.0e-3 && seen.lamp.x > 0.0, "the lamp is at {}", seen.lamp_at);
}

/// A FILE WITH NO STILL VERSION DOES NOT LOAD, nor one that names particles or a sound there are none
/// of, nor one with a wild number; a good file that is then spoiled stays as it was, and the others
/// are not disturbed.
/// Seen red 2026-12-23 with the numbers not held to their range: an amount of -1 was read.
#[test]
fn a_file_with_a_mistake_is_refused() {
    let good = r#"(lasts_s: 1.0, still: AsItIs, layers: [Particles(effect: "smoke", amount: 0.5)])"#;
    let say = |text: &str| Effect::parse(text, &|n| n == "smoke", &|s| s == "bang").unwrap_err();
    assert!(Effect::parse(good, &|n| n == "smoke", &|_| false).is_ok());
    assert!(say(&good.replace("still: AsItIs,", "")).contains("still"), "{}", say(&good.replace("still: AsItIs,", "")));
    assert!(say(&good.replace("smoke", "smok")).contains("smok"));
    assert!(say(&good.replace("0.5", "-1.0")).contains("-1"));
    assert!(say(r#"(still: Instead([Sound(id: "bong")]), layers: [])"#).contains("bong"), "the still version is looked at too");

    let dir = std::env::temp_dir().join(format!("hos-effects-{}", std::process::id()));
    std::fs::create_dir_all(dir.join(DIR)).unwrap();
    let write = |name: &str, text: &str| std::fs::write(dir.join(DIR).join(name), text).unwrap();
    let mut player = EffectPlayer::default();
    write("a.ron", good);
    write("b.ron", good);
    assert!(player.read(&dir, &|n| ["fire", "smoke"].contains(&n), &|_| true).is_empty());
    let was = player.version();
    write("a.ron", "(oh no");
    write("smoke.ron", good);
    write("b.ron", &good.replace("0.5", "2.0"));
    let mut refused = player.read(&dir, &|n| ["fire", "smoke"].contains(&n), &|_| true);
    refused.sort();
    assert_eq!(refused.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["a", "smoke"], "and one named as an effect of data/particles.ron");
    assert!(player.version() > was);
    let amount = |p: &EffectPlayer, n: &str| p.get(n).unwrap().layers[0].numbers()[0].1.clone();
    assert_eq!((amount(&player, "a"), amount(&player, "b")), ("0.5".into(), "2.0".into()));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A CLOUD'S SLIDERS ARE SAVED in its own shipped file and read back as they were, the steady stars' sizes too, with its notes left alone.
#[test]
fn a_clouds_sliders_are_saved() {
    let dir = std::env::temp_dir().join(format!("hos-cloud-save-{}", std::process::id()));
    std::fs::create_dir_all(dir.join(DIR)).unwrap();
    let path = dir.join(DIR).join("star_cloud.ron");
    let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(DIR).join("star_cloud.ron")).unwrap();
    std::fs::write(&path, &text).unwrap();
    let mut player = EffectPlayer::default();
    // (No row of data/particles.ron has its name.)
    assert_eq!(player.read(&dir, &|_| false, &|_| true), []);
    let mut changed = player.get("star_cloud").unwrap().clone();
    let Layer::Smoke(s) = &mut changed.layers[0] else { panic!("a smoke") };
    (s.cloud, s.billows, s.glow, s.moves, s.stars, s.star_m) = (1.5, 2.0, 0.5, 0.25, 1234, 0.0071);
    s.star_color = (1.0, 0.5, 0.25);
    s.steady.iter_mut().for_each(|b| b.size = 2.0);
    player.set("star_cloud", changed.clone());
    player.save(&dir, "star_cloud").unwrap();
    assert_eq!(player.file("star_cloud"), Some(&changed));
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(text.lines().filter(|l| l.trim_start().starts_with("//")).all(|l| saved.contains(l)), "a note is gone:\n{saved}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// SAVE WRITES ONLY WHAT WAS CHANGED, INTO THE RIGHT LAYER, with every note left alone, and Put back is
/// what the file says; a save in Notepad meanwhile does not undo what is being changed at the stand.
/// Seen red 2026-12-23 with the first layer always written: "top-level field 'layers, item 1' not found".
#[test]
fn a_changed_effect_is_saved_in_its_own_layer() {
    let dir = std::env::temp_dir().join(format!("hos-effect-save-{}", std::process::id()));
    std::fs::create_dir_all(dir.join(DIR)).unwrap();
    let path = dir.join(DIR).join("camp.ron");
    let text = "// A fire.\n(\n    still: AsItIs, // nothing in it moves fast\n    layers: [\n        Particles(effect: \"fire\"),\n        // its glow\n        Light(\n            color: (1.0, 0.6, 0.3),\n            power: 5.0, // a lamp is 6\n            reach_m: 7.0,\n        ),\n    ],\n)\n";
    std::fs::write(&path, text).unwrap();
    let mut player = EffectPlayer::default();
    assert!(player.read(&dir, &|n| ["fire", "smoke"].contains(&n), &|_| true).is_empty());
    let mut changed = player.get("camp").unwrap().clone();
    if let Layer::Light { power, .. } = &mut changed.layers[1] {
        *power = 8.5;
    }
    if let Layer::Particles { amount, .. } = &mut changed.layers[0] {
        *amount = 1.5;
    }
    player.set("camp", changed.clone());
    assert_eq!(player.get("camp"), Some(&changed));
    // Notepad saves the same file with another number while the panel is open.
    std::fs::write(&path, text.replace("reach_m: 7.0", "reach_m: 9.0")).unwrap();
    player.read(&dir, &|n| ["fire", "smoke"].contains(&n), &|_| true);
    assert_eq!(player.get("camp"), Some(&changed), "what is being changed stays");
    player.put_back("camp");
    assert!(matches!(player.get("camp").unwrap().layers[1], Layer::Light { reach_m: 9.0, power: 5.0, .. }));
    std::fs::write(&path, text).unwrap();
    player.read(&dir, &|n| ["fire", "smoke"].contains(&n), &|_| true);
    player.set("camp", changed.clone());
    player.save(&dir, "camp").unwrap();
    let saved = std::fs::read_to_string(&path).unwrap();
    assert_eq!(saved, text.replace("(effect: \"fire\")", "(effect: \"fire\", amount: 1.5)").replace("power: 5.0,", "power: 8.5,"));
    assert_eq!(player.file("camp"), Some(&changed));

    // Its version for Reduce motion is another list of the same file.
    let both = text.replace("still: AsItIs,", "still: Instead([Light(color: (1.0, 0.6, 0.3), power: 3.0, reach_m: 5.0)]),");
    let mut start = |text: &str| {
        std::fs::write(&path, text).unwrap();
        player.read(&dir, &|n| ["fire", "smoke"].contains(&n), &|_| true);
        player.put_back("camp");
        player.get("camp").unwrap().clone()
    };
    let mut calm = start(&both);
    if let Layer::Light { power, .. } = &mut calm.layers_mut(true)[0] {
        *power = 2.0;
    }
    player.set("camp", calm);
    player.save(&dir, "camp").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), both.replace("power: 3.0", "power: 2.0"));

    // What the game could not read again is not written, nor a number into a layer that is another one by now.
    let mut start = |text: &str| {
        std::fs::write(&path, text).unwrap();
        player.read(&dir, &|n| ["fire", "smoke"].contains(&n), &|_| true);
        player.put_back("camp");
        player.get("camp").unwrap().clone()
    };
    let mut wild = start(text);
    if let Layer::Light { power, .. } = &mut wild.layers[1] {
        *power = 2500.0;
    }
    player.set("camp", wild);
    assert!(player.save(&dir, "camp").unwrap_err().contains("2500"));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    assert!(player.edited("camp"), "it is still to be saved");
    let other = text.replace("Particles(effect: \"fire\")", "Particles(effect: \"smoke\")");
    std::fs::write(&path, &other).unwrap();
    player.set("camp", changed);
    assert!(player.save(&dir, "camp").is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), other);
    let _ = std::fs::remove_dir_all(&dir);
}

/// ONE LAMP'S FLASH PUTS NO OTHER OUT AND ON AGAIN UNASKED, where only a few may be lit: eight fires burn, a bolt strikes
/// and takes one's place, and the fire comes back only when the flash guard says so.
#[test]
fn a_lamp_that_made_room_for_a_flash_asks_before_it_comes_back() {
    let (mut player, mut ps) = shipped();
    for i in 0..8 {
        player.play("campfire", Place::home(Vec3::new(i as f32, 0.0, 0.0)));
    }
    let mut run = |player: &mut EffectPlayer, seconds: f32, yes: bool| {
        for _ in 0..(seconds / FRAME) as usize {
            player.keep_lamps(false, &Frames::default(), &[Vec3::new(3.5, 1.7, 3.0)], 8);
            player.step(FRAME, false, &mut ps, &mut |_| yes.then_some(1));
        }
        let on = player.lights(false, &Frames::default());
        assert!(on.len() <= 8, "{} are lit", on.len());
        on.iter().filter(|l| l.intensity > A_POWER).count()
    };
    assert_eq!(run(&mut player, 3.0, true), 8, "eight fires burn");
    player.play("lightning", Place::home(Vec3::new(3.5, 0.0, 0.0)));
    run(&mut player, 0.1, true);
    let after = run(&mut player, 3.0, false);
    assert!(after < 8, "{after} burn, and nobody was asked");
    assert_eq!(run(&mut player, 1.0, true), 8, "all are back once they may be");
}

/// A FIRE BEYOND THE PORTAL YOU LOOK THROUGH LIGHTS THE PLACE THERE (BUG-NEW), among the few lamps there may be: its lamp is
/// near when it is near to where you would stand there. Seen red 2026-12-23 with your own eye asked alone: "left: false,
/// right: true", its lamp was out.
#[test]
fn a_lamp_beyond_a_portal_is_near_to_the_eye_there() {
    let (mut player, mut ps) = shipped();
    for i in 0..9 {
        player.play("campfire", Place::home(Vec3::X * if i == 8 { 200.0 } else { i as f32 }));
    }
    let eye = Vec3::new(3.5, 1.7, 3.0);
    for (eyes, there) in [(vec![eye], false), (vec![eye, eye + Vec3::X * 196.5], true)] {
        for _ in 0..90 {
            player.keep_lamps(false, &Frames::default(), &eyes, 8);
            player.step(FRAME, false, &mut ps, &mut |_| Some(1));
        }
        let on = player.lights(false, &Frames::default());
        assert!(on.len() <= 8, "{} are lit", on.len());
        assert_eq!(on.iter().any(|l| l.pos.x > 100.0 && l.intensity > A_POWER), there, "{eyes:?}");
    }
}

/// OF MANY LAMPS THE ONES THAT LIGHT THE PLACE ROUND YOU BEST ARE KEPT, and walking past a street of them
/// none goes on or off at once: a step of five centimetres changes no lamp by more than a tenth of its light.
/// RED 2026-12-23 with the last ones left at full: "lamp 0 went from 6 to 0 at 8.05 m".
#[test]
fn the_lamps_that_matter_most_are_kept_and_none_blinks() {
    let worth = |x: f32| -> Vec<f32> {
        let away = |i: usize| Vec3::new(i as f32 * 2.0, 1.0, 3.0).distance_squared(Vec3::new(x, 1.0, 0.0));
        (0..40).map(|i| if i == 39 { 60.0 } else { 6.0 } / (1.0 + away(i))).collect()
    };
    assert_eq!(lit_parts(&worth(0.0), 40), [1.0; 40], "as many as may be shine as they are");
    // How much of each is lit, seen from `x` metres along the street.
    let from = |x: f32| {
        let lit = lit_parts(&worth(x), 8);
        assert!(lit.iter().filter(|p| **p > 0.0).count() <= 8, "{lit:?}");
        lit
    };
    let near = from(20.0);
    assert_eq!((near[10], near[0], near[30]), (1.0, 0.0, 0.0), "{near:?}");
    assert!(from(60.0)[39] > 0.1, "a far one that is ten times as bright counts for more");
    let mut last = from(0.0);
    for step in 1..1200 {
        let now = from(step as f32 * 0.05);
        for i in 0..39 {
            assert!((now[i] - last[i]).abs() <= 0.1, "lamp {i} went from {} to {} at {} m", last[i], now[i], step as f32 * 0.05);
        }
        last = now;
    }
}

/// AN EFFECT FACES THE WAY IT IS PLAYED, on a planet's side as well as aboard: its own up is the ground's
/// up there, its third number goes along, and what stands on the home is lit where the home is drawn.
/// Seen red 2026-12-23 with its sides swapped: "[-1, 0, 0] is not [1, 0, 0]".
#[test]
fn an_effect_faces_the_way_it_is_played() {
    let near = |a: Vec3, b: Vec3| assert!(a.distance(b) < 1e-4, "{a} is not {b}");
    let up = Vec3::new(1.0, 0.0, 0.0);
    let side = Place::render(Vec3::ZERO, up).turn();
    near(side * Vec3::Y, up);
    let ahead = Place::render(Vec3::ZERO, up).facing(Vec3::new(0.0, 0.0, -3.0)).turn();
    near(ahead * Vec3::Z, Vec3::NEG_Z);
    near(ahead * Vec3::Y, up);
    let down = Place::home(Vec3::ZERO).facing(Vec3::NEG_Y).turn();
    near(down * Vec3::Z, Vec3::NEG_Y);
    assert!((down.length() - 1.0).abs() < 1e-5);

    let (mut player, mut ps) = one_file(r#"(still: AsItIs, layers: [Light(from: (0.0, 1.0, 0.0), color: (1.0, 1.0, 1.0), power: 4.0, reach_m: 6.0)])"#);
    let id = player.play("x", Place::home(Vec3::new(2.0, 0.0, 0.0))).unwrap();
    player.step(FRAME, false, &mut ps, &mut yes);
    let home = Frames::flat((Quat::from_rotation_z(std::f32::consts::FRAC_PI_2), Vec3::new(0.0, 100.0, 0.0)));
    let lights = player.lights(false, &home);
    near(lights[0].pos, Vec3::new(-1.0, 102.0, 0.0));
    player.scale(id, Scale { light: 0.5, size: 2.0, ..Default::default() });
    let l = &player.lights(false, &home)[0];
    assert!((l.intensity / lights[0].intensity - 0.5).abs() < 0.05 && (l.range - 12.0).abs() < 1e-3);
}
