//! The effect files and their player: what a file may say, how it plays, and the two rules no file gets
//! round, three flashes a second and a still version.

use super::*;
use crate::renderer::flash_guard::{FlashGuard, MOST_IN_A_SECOND};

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

/// A player with one file, written here.
fn one_file(text: &str) -> (EffectPlayer, ParticleSystem) {
    let (mut player, ps) = (EffectPlayer::default(), particles());
    let e = Effect::parse(text, &|n| ps.def(n).is_some(), &sounds()).expect(text);
    player.files.insert("x".into(), e.clone());
    player.live.insert("x".into(), e);
    (player, ps)
}

/// How bright the lights are together.
fn glow(player: &EffectPlayer, still: bool) -> f32 {
    player.lights(still, &Frames::default()).iter().map(|l| l.intensity).sum()
}

/// REDUCE MOTION BENDS NOTHING, whatever the file says; without it a bend is where the effect is and as
/// strong as its time has it.
/// Seen red 2026-12-23 with the bend kept: "left: [0.2], right: []".
#[test]
fn nothing_bends_with_reduce_motion() {
    let (mut player, mut ps) = one_file("(lasts_s: 0.0, layers: [Bend(kind: Pull, from: (0.0, 1.0, 0.0), size_m: 2.0, push: 0.2)], still: AsItIs)");
    player.play("x", Place::home(Vec3::new(3.0, 0.0, 0.0)));
    for still in [false, true] {
        player.step(FRAME, still, &mut ps, &mut || true);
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
    player.step(FRAME, false, &mut ps, &mut || true);
    let from = |x: f32, y: f32| player.look(false, |_| Some(Vec3::new(x, y, 0.0)));
    assert_eq!((from(10.0, 1.6), from(11.4, 1.6)), (Some(("leap", 1.0)), Some(("leap", 1.0))));
    assert_eq!((from(11.6, 1.6), from(10.0, 4.6), player.look(false, |_| None)), (None, None, None));
    let (mut player, mut ps) = one_file(text);
    player.play("x", Place::home(Vec3::ZERO));
    player.step(FRAME, false, &mut ps, &mut || false);
    assert_eq!(player.look(false, |_| Some(Vec3::Y)), None, "a fourth flash is not shown");
    assert!(Effect::parse(&text.replace("leap", "no such"), &|_| true, &|_| true).unwrap_err().contains("no such"));
}

/// Whether it has a surface, a beam or a trail to draw now.
fn drawn(player: &EffectPlayer, still: bool) -> bool {
    !player.pieces(still, &Frames::default(), Vec3::ZERO, None).is_empty()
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
                heard += player.step(FRAME, still, &mut ps, &mut || true).len();
                ps.tick(FRAME);
                lit |= glow(&player, still) > 0.0 || drawn(&player, still);
                sent |= ps.emitters.iter().any(|e| e.slots() > 0);
            }
            assert!(lit || sent || heard > 0, "{name} (still: {still}) showed nothing");
            let lasts = player.get(&name).unwrap().lasts_s;
            assert_eq!(player.is_playing(id), lasts == 0.0 || lasts + FADE_S > 1.5, "{name}");
            player.end(id);
            for _ in 0..60 * 12 {
                player.step(FRAME, still, &mut ps, &mut || true);
                ps.tick(FRAME);
            }
            assert!(!player.is_playing(id) && ps.emitters.is_empty() && glow(&player, still) == 0.0 && !drawn(&player, still), "{name} left something behind");
        }
    }
}

/// NO SECOND HOLDS A FOURTH FLASH, WHATEVER A FILE SAYS: a light, a shield and a bolt written to strobe twenty times a second,
/// forty blasts of every shipped kind at once, and both together, watched as an eye would watch them: a light, a
/// surface or a beam that climbs by a tenth of its full brightness, after falling by a tenth or from nothing, has
/// flashed. What one effect does within `ONE_FLASH_S` is one flash, unless the same light does it twice. And the
/// light is a light and not an off switch: flashes do come.
/// Seen red 2026-12-23 with a rise drawn without asking: "874 flashes in one second".
#[test]
fn no_file_flashes_more_than_three_times_in_any_second() {
    let strobe = |n: usize| (0..n).map(|i| format!("{}.0", i % 2)).collect::<Vec<_>>().join(", ");
    let text = format!("(lasts_s: 10.0, still: AsItIs, layers: [Light(for_s: 10.0, color: (1.0, 1.0, 1.0), power: 6.0, reach_m: 9.0, strength: [{s}]), Surface(for_s: 10.0, strength: [{s}]), Beam(for_s: 10.0, jagged: 0.2, again_s: 0.05, strength: [{s}])])", s = strobe(400));
    let mut guard = FlashGuard::default();
    let (mut player, mut ps) = one_file(&text);
    let (shipped, _) = shipped();
    for n in shipped.names() {
        player.live.insert(n.to_string(), shipped.get(n).unwrap().clone());
    }
    let names: Vec<String> = player.names().map(str::to_string).collect();
    let (mut now, mut flashes) = (0.0_f64, Vec::new());
    // Each light's top (on its way up) or its lowest (on its way down), and each effect's last flash: when it
    // began, and which of its lights have had their part in it.
    let mut eye: BTreeMap<(PlayId, usize), (bool, f32)> = BTreeMap::new();
    let mut last: BTreeMap<PlayId, (f64, BTreeSet<usize>)> = BTreeMap::new();
    for frame in 0..60 * 12 {
        if frame % 15 == 0 && frame < 60 * 9 {
            for n in &names {
                player.play(n, Place::home(Vec3::X * frame as f32));
            }
        }
        player.step(FRAME, false, &mut ps, &mut || guard.ask(now));
        ps.tick(FRAME);
        for p in &player.playing {
            for (i, l) in p.layers.iter().enumerate().filter(|(_, l)| l.emitter.is_none()) {
                let (up, most) = eye.entry((p.id, i)).or_default();
                let turned = if *up { l.rise.light <= *most - FLASH_STEP } else { l.rise.light >= *most + FLASH_STEP };
                *most = if turned { l.rise.light } else if *up { most.max(l.rise.light) } else { most.min(l.rise.light) };
                *up ^= turned;
                if turned && *up {
                    let (began, had) = last.entry(p.id).or_insert((f64::NEG_INFINITY, BTreeSet::new()));
                    if now - *began > f64::from(ONE_FLASH_S) + 1.0e-3 || !had.insert(i) {
                        (*began, *had) = (now, BTreeSet::from([i]));
                        flashes.push(now);
                    }
                }
            }
        }
        now += f64::from(FRAME);
    }
    let worst = flashes.iter().map(|t| flashes.iter().filter(|u| **u >= *t && **u < *t + 1.0).count()).max().unwrap_or(0);
    assert!(worst <= MOST_IN_A_SECOND, "{worst} flashes in one second");
    assert!(flashes.len() >= 12, "it still flashes: {}", flashes.len());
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
    let lamp = "for_s: 10.0, color: (1.0, 1.0, 1.0), reach_m: 9.0";
    let files = [
        format!("Light({lamp}, power: 6.0, strength: [{all}])"),
        format!("Light({lamp}, power: 1000.0, strength: [{bit}])"),
        format!("Light({lamp}, power: 1000.0, waver: 1.0)"),
        format!("Surface(for_s: 10.0, strength: [{all}])"),
        format!("Surface(for_s: 10.0, gone: [{all}])"),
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
        let (mut up, mut turn) = (false, 0.0_f32);
        for _ in 0..600 {
            player.step(FRAME, false, &mut ps, &mut || guard.ask(now));
            let seen = glow(&player, false) / 6.0 + player.pieces(false, &Frames::default(), Vec3::ZERO, None).light();
            // A hundredth more than the step, so that rounding is no flash.
            let turned = if up { seen <= turn - FLASH_STEP * 1.01 } else { seen >= turn + FLASH_STEP * 1.01 };
            turn = if turned { seen } else if up { turn.max(seen) } else { turn.min(seen) };
            up ^= turned;
            if turned && up {
                flashes.push(now);
            }
            now += f64::from(FRAME);
        }
        let worst = flashes.iter().map(|t| flashes.iter().filter(|u| **u >= *t && **u < *t + 1.0).count()).max().unwrap_or(0);
        let what = &layer[..layer.len().min(90)];
        assert!(worst <= MOST_IN_A_SECOND, "{what} ... flashed {worst} times in one second");
        assert!(layer.contains("waver") || flashes.len() >= 15, "{what} ... flashed {} times in all", flashes.len());
    }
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
        player.step(FRAME, false, &mut ps, &mut || {
            asked += 1;
            false
        });
        assert_eq!(asked > 0, asks, "{row} for {for_s} s");
        let streams = |ps: &ParticleSystem| ps.emitters.iter().any(|e| e.streams);
        assert_eq!(streams(&ps), !asks);
        player.step(FRAME, false, &mut ps, &mut || true);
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
        player.step(FRAME, false, &mut ps, &mut || true);
        let now = player.pieces(false, &Frames::default(), Vec3::X * 5.0, None).strip_corners();
        farthest = was.iter().zip(&now).map(|(a, b)| a.distance(*b)).fold(farthest, f32::max);
        was = now;
    }
    assert!((0.005..0.08).contains(&farthest), "{farthest} m in a frame");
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
    player.step(FRAME, false, &mut ps, &mut || true);
    let going = |ps: &ParticleSystem| ps.emitters.iter().filter(|e| e.active).map(|e| (e.emitter_type.clone(), e.id())).collect::<Vec<_>>();
    let first = going(&ps);
    assert_eq!(first.iter().map(|e| e.0.as_str()).collect::<Vec<_>>(), ["fire", "sparks"]);
    player.set("x", Effect::from_text(&text.replace("\"fire\"", "\"smoke\"").replace("0.5", "0.7")).unwrap());
    player.step(FRAME, false, &mut ps, &mut || true);
    let now = going(&ps);
    assert_eq!(now.iter().map(|e| e.0.as_str()).collect::<Vec<_>>(), ["sparks", "smoke"]);
    assert_eq!(now[0], first[1], "the sparks went on, with their new number");
    assert!(player.step(FRAME, true, &mut ps, &mut || true).is_empty(), "no crash long after it");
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
        player.step(FRAME, false, &mut ps, &mut || true);
    }
    player.move_to(id, Place { space: Space::Ground, ..Place::home(Vec3::Z * 9.0) });
    player.step(FRAME, false, &mut ps, &mut || true);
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
            heard.extend(player.step(FRAME, false, &mut ps, &mut || {
                asked += 1;
                yes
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
    player.step(FRAME, false, &mut ps, &mut || true);
    assert!(!player.hit(id, Vec3::Z, false, &mut || false), "the screen said no");
    assert!(player.playing[0].hits.is_empty());
    assert!(player.hit(id, Vec3::Z, false, &mut || true));
    let at = player.playing[0].hits[0].0;
    assert!(at.distance(Vec3::new(5.0, 1.0, 1.05)) < 1e-3, "on its face, on that side: {at}");
    for i in 0..9 {
        assert!(player.hit(id, Vec3::new(i as f32, 1.0, 0.0), false, &mut || true));
    }
    assert_eq!(player.playing[0].hits.len(), crate::renderer::effect_shapes::HITS);
    for _ in 0..(HIT_S / FRAME) as usize + 2 {
        player.step(FRAME, false, &mut ps, &mut || true);
    }
    assert!(player.playing[0].hits.is_empty(), "the ripples die away");
    let fire = player.play("campfire", Place::home(Vec3::ZERO)).unwrap();
    assert!(!player.hit(fire, Vec3::Z, false, &mut || true));
}

/// A BEAM ENDS AT WHOM IT HITS when the game knows, and where its file says when it does not; and it goes
/// on ending there as they move.
/// Seen red 2026-12-23 with the file's own end used: 3 m ahead, whatever the game said.
#[test]
fn a_beam_ends_where_the_game_says() {
    let (mut player, mut ps) = one_file("(still: AsItIs, layers: [Beam(from: (0.0, 1.0, 0.0), to: (0.0, 1.0, 3.0), width_m: 0.1)])");
    let id = player.play("x", Place::home(Vec3::ZERO)).unwrap();
    player.step(FRAME, false, &mut ps, &mut || true);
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
        player.step(FRAME, false, &mut ps, &mut || true);
    }
    let path = |player: &EffectPlayer| player.playing[0].layers[0].path.iter().map(|p| p.0.x).collect::<Vec<_>>();
    let (first, last) = (path(&player)[0], *path(&player).last().unwrap());
    assert!((last - 5.9).abs() < 1e-4 && (last - first - 3.0).abs() < 0.25, "half a second of it: {first} to {last}");
    player.shift(Space::Ground, Vec3::X * 100.0);
    assert!((path(&player)[0] - first - 100.0).abs() < 1e-3);
    // It stands still: the trail runs out behind it, and only its head is left, which draws nothing.
    for _ in 0..40 {
        player.step(FRAME, false, &mut ps, &mut || true);
    }
    assert!(path(&player).len() <= 1, "{:?}", path(&player));
    assert!(player.pieces(false, &Frames { ground: Some((Quat::IDENTITY, Vec3::ZERO)), ..Default::default() }, Vec3::ZERO, None).strip_corners().is_empty());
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

/// OF MANY LAMPS THE ONES THAT LIGHT THE PLACE ROUND YOU BEST ARE KEPT, and walking past a street of them
/// none goes on or off at once: a step of five centimetres changes no lamp by more than a tenth of its light.
/// RED 2026-12-23 with the last ones left at full: "lamp 0 went from 6 to 0 at 8.05 m".
#[test]
fn the_lamps_that_matter_most_are_kept_and_none_blinks() {
    let street = || -> Vec<RoomLight> { (0..40).map(|i| RoomLight::point(Vec3::new(i as f32 * 2.0, 1.0, 3.0), [1.0, 0.5, 0.2], if i == 39 { 60.0 } else { 6.0 }, 8.0)).collect() };
    let mut few = street();
    keep_lamps(&mut few, Vec3::ZERO, 40);
    assert!(few.iter().zip(street()).all(|(a, b)| (a.pos, a.intensity) == (b.pos, b.intensity)), "as many as may be shine as they are");
    // What each shines with, by its place in the street, seen from `x` metres along it.
    let from = |x: f32| {
        let mut kept = street();
        keep_lamps(&mut kept, Vec3::new(x, 1.0, 0.0), 8);
        assert_eq!(kept.len(), 8);
        let mut out = [0.0f32; 40];
        kept.iter().for_each(|l| out[(l.pos.x / 2.0).round() as usize] = l.intensity);
        out
    };
    let near = from(20.0);
    assert_eq!((near[10], near[0], near[30]), (6.0, 0.0, 0.0), "{near:?}");
    assert!(from(60.0)[39] > 6.0, "a far one that is ten times as bright counts for more");
    let mut last = from(0.0);
    for step in 1..1200 {
        let now = from(step as f32 * 0.05);
        for i in 0..39 {
            assert!((now[i] - last[i]).abs() <= 0.6, "lamp {i} went from {} to {} at {} m", last[i], now[i], step as f32 * 0.05);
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
    player.step(FRAME, false, &mut ps, &mut || true);
    let home = Frames { home: (Quat::from_rotation_z(std::f32::consts::FRAC_PI_2), Vec3::new(0.0, 100.0, 0.0)), ground: None };
    let lights = player.lights(false, &home);
    near(lights[0].pos, Vec3::new(-1.0, 102.0, 0.0));
    player.scale(id, Scale { light: 0.5, size: 2.0, ..Default::default() });
    let l = &player.lights(false, &home)[0];
    assert!((l.intensity / lights[0].intensity - 0.5).abs() < 0.05 && (l.range - 12.0).abs() < 1e-3);
}
