//! Which effects play, how many particles each sends out and what the card is told of them.

use super::*;
use crate::renderer::particle_pool::BLOCK;

/// A system with the shipped effects.
fn shipped() -> ParticleSystem {
    let mut ps = ParticleSystem::new();
    ps.defs.load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    ps
}

fn scene(home: (Quat, Vec3), measured: Option<EmitterId>) -> Scene<'static> {
    Scene { frames: Frames::flat(home), eye: Vec3::ZERO, look: Vec3::Z, lamps: &[], street: None, sky: [1.0; 3], exposure: 1.0, measured: measured.into_iter().collect() }
}

/// Let time pass in frames of a sixtieth, telling the card each time: how many were born in all.
fn run(ps: &mut ParticleSystem, id: EmitterId, frames: usize) -> u32 {
    let mut born = 0;
    for _ in 0..frames {
        ps.tick(1.0 / 60.0);
        born += ps.get_mut(id).map_or(0, |e| e.born);
        ps.prepare(&scene((Quat::IDENTITY, Vec3::ZERO), None));
    }
    born
}

/// WHAT STANDS ON THE HOME STAYS ON THE HOME (the effects row, 2026-12-22): the floating origin
/// moves 300 m under it and an FTL jump clears render space, and the flame is still told to stand
/// where it stood, in the home's own metres, turned and moved as the home is; the leaf beside it, in
/// render space, is told to move back by what the origin moved.
/// Seen red 2026-12-23 with everything moved a metre each frame: "the flame left the street".
#[test]
fn an_effect_on_the_home_stays_on_the_home() {
    let mut ps = shipped();
    let at = Vec3::new(-3.5, 0.8, 40.0);
    let id = ps.start("fire", at, Space::Home);
    let _ = ps.spawn("leaf_drift", Vec3::ZERO);
    ps.tick(0.5);
    let moved = Vec3::new(300.0, 0.0, 50.0);
    ps.shift(Space::Render, moved);
    let home = (Quat::from_rotation_y(1.1), Vec3::new(20.0, -4.0, 7.0));
    ps.prepare(&scene(home, None));
    let (sources, draws, _) = ps.told();
    assert_eq!((sources.len(), draws.len()), (2, 2));
    let fire = sources[0];
    assert_eq!((fire.origin_radius[..3].to_vec(), fire.shift), (at.to_array().to_vec(), [0.0; 4]), "the flame left the street");
    assert_eq!((fire.turn, fire.step_streak[..3].to_vec()), (home.0.to_array(), home.1.to_array().to_vec()));
    assert_eq!((sources[1].shift, sources[1].turn), (moved.extend(0.0).to_array(), Quat::IDENTITY.to_array()));
    ps.prepare(&scene(home, None));
    assert_eq!(ps.told().0[1].shift, [0.0; 4], "and once only");
    ps.clear(Space::Render);
    assert_eq!(ps.emitters.len(), 1, "the leaves are gone, the flame is not");
    assert!(ps.emitter_by_type_mut("fire").is_none(), "a started fire is not the ambient one");
    assert!(ps.get_mut(id).is_some());
}

/// SMOKE ON A STREET BY NIGHT HAS THE LIGHT OF ITS LAMPS (2027-01-01): they stand in no list, and the smoke round a ghost was black
/// under them, with only its stars to be seen. What shines by itself is told nothing of them.
/// Seen red 2027-01-01 with the street's light times 0.
#[test]
fn smoke_under_a_street_lamp_has_its_light() {
    use crate::renderer::street_light::StreetLight;
    let line = [3.0, 5.0, 20.0, 400.0];
    let street = StreetLight {
        lamps: [[1.0, 0.85, 0.6, 16.0], [0.0, -1.0, 0.0, 4.0], line, [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4]],
        axis: Vec3::Y * 2286.0,
        along: Vec3::X,
        floor_radius_m: 2286.0,
        ends_m: [-1000.0, 1000.0],
    };
    let under = Vec3::new(3.0, 1.0, 5.0);
    let lit = |street: Option<StreetLight>, emissive: f32| {
        let mut ps = shipped();
        let id = ps.start("fire", under, Space::Render);
        ps.get_mut(id).unwrap().own = Some(EmitterDef { emissive, spawn_rate: 60.0, ..Default::default() });
        ps.tick(0.5);
        ps.prepare(&Scene { street, sky: [0.01; 3], exposure: 2.0, ..scene((Quat::IDENTITY, Vec3::ZERO), None) });
        Vec3::from_slice(&ps.told().0[0].lit[..3])
    };
    let dark = lit(None, 0.0);
    assert!((dark - Vec3::splat(0.02)).length() < 1e-6, "the sky's alone: {dark}");
    let want = dark + street.at(under) * 2.0;
    assert!(want.x > 2.0 * dark.x && (lit(Some(street), 0.0) - want).length() < 1e-5, "under a lamp {}, not {want}", lit(Some(street), 0.0));
    assert_eq!(lit(Some(street), 1.0), lit(None, 1.0), "a flame has its own light");
}

/// WHAT IS ON THE GROUND TURNS WITH THE GROUND, falls to it and lies on it: rain on a planet keeps its
/// place while the floating origin rides the planet's spin 7.7 m a frame, comes down along the up that
/// is there, not the scene's, and is told of the ground's own frame. With no ground under the player it
/// is not drawn. (Before 2026-12-22 the rain was moved with space, 465 m a second sideways at the
/// equator.)
/// Seen red 2026-12-23 with everything moved a metre each frame: "it left its place on the ground".
#[test]
fn what_is_on_the_ground_turns_with_it() {
    let mut ps = shipped();
    let up = Vec3::new(0.6, 0.8, 0.0);
    let id = ps.start("fire", Vec3::new(4.0, 2.0, 1.0), Space::Ground);
    let def = EmitterDef { gravity: Vec3::new(0.0, -9.8, 0.0), direction: Vec3::Z, spawn_rate: 60.0, ..Default::default() };
    let e = ps.get_mut(id).unwrap();
    (e.own, e.up, e.floor, e.turn) = (Some(def), up, Some(-1.5), Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
    ps.tick(0.5);
    ps.shift(Space::Render, Vec3::new(7.7, 0.0, 0.0));
    let ground = (Quat::from_rotation_z(0.4), Vec3::new(0.0, 0.0, 9.0));
    ps.prepare(&Scene { frames: Frames { ground: Some(ground), ..Default::default() }, ..scene((Quat::IDENTITY, Vec3::ZERO), None) });
    let (s, drawn) = (ps.told().0[0], ps.told().1.len());
    assert_eq!((s.origin_radius[..3].to_vec(), s.shift, drawn), (vec![4.0, 2.0, 1.0], [0.0; 4], 1), "it left its place on the ground");
    assert_eq!((s.turn, s.step_streak[2]), (ground.0.to_array(), 9.0));
    let pull = Vec3::from_slice(&s.gravity_dt[..3]);
    assert!((pull + up * 9.8).length() < 1e-4, "it falls along {pull:?}");
    assert_eq!(s.floor, [0.6, 0.8, 0.0, -1.5]);
    assert!((Vec3::from_slice(&s.dir_spread[..3]) - Vec3::X).length() < 1e-5, "and points where it is turned");
    ps.prepare(&scene((Quat::IDENTITY, Vec3::ZERO), None));
    assert_eq!(ps.told().1.len(), 0, "no ground, no rain");
    ps.clear(Space::Ground);
    assert!(ps.emitters.is_empty());
}

/// AN EXPLOSION GOES OFF ALL AT ONCE, AND ONLY WHEN IT IS TOLD TO: started, it sends nothing out; a
/// burst sends its whole row out in that instant, in slots no other effect has; and ended, it goes
/// when the last of it has burnt out, giving the slots back.
/// Seen red 2026-12-23 with half of it asked for: "left: 45, right: 90".
#[test]
fn a_burst_comes_out_at_once_and_only_when_asked() {
    let mut ps = shipped();
    let row = ps.def("explosion").unwrap().clone();
    assert!(row.burst > 50, "the explosion is a burst: {}", row.burst);
    let id = ps.start("explosion", Vec3::ZERO, Space::Render);
    assert_eq!(run(&mut ps, id, 60), 0, "nothing before it is told to");
    assert!(ps.burst(id));
    assert_eq!(run(&mut ps, id, 60), row.burst as u32);
    let steady = ps.start("fire", Vec3::ZERO, Space::Render);
    assert!(!ps.burst(steady), "a steady effect has no burst to give");
    assert!(ps.burst(id));
    ps.end(id);
    run(&mut ps, steady, 10);
    assert!(ps.get_mut(id).is_some(), "what is in the air lives out its time");
    run(&mut ps, steady, (row.lifetime_max * 60.0) as usize + 1);
    assert!(ps.get_mut(id).is_none() && !ps.burst(id), "ended");
    assert_eq!(ps.told().2, ps.get_mut(steady).unwrap().run.map_or(0, |r| r.block + r.blocks), "its slots are free again");
}

/// AS MANY COME OUT AS THE ROW SAYS, AT ANY FRAME RATE, none is put where one is still in the air,
/// and the parts of a particle are kept from frame to frame. Half the rate gives half, none gives
/// none, and Settings > Graphics > Effects at Light gives half of everything.
/// Seen red 2026-12-23 with twice as many sent: "slot 0 was still in the air".
#[test]
fn a_steady_effect_sends_out_what_its_row_says() {
    let def = EmitterDef { spawn_rate: 37.0, lifetime_min: 0.5, lifetime_max: 2.0, ..Default::default() };
    for (dt, scale, amount) in [(1.0 / 60.0, 1.0, 1.0), (1.0 / 144.0, 1.0, 1.0), (0.21, 1.0, 1.0), (1.0 / 60.0, 0.5, 1.0), (1.0 / 60.0, 0.0, 1.0), (1.0 / 60.0, 1.0, 0.5)] {
        let mut ps = shipped();
        ps.amount = Amount(amount);
        let id = ps.start("fire", Vec3::ZERO, Space::Render);
        (ps.get_mut(id).unwrap().own, ps.get_mut(id).unwrap().rate_scale) = (Some(def.clone()), scale);
        // The time each slot's particle was born: its longest life must be over when it is taken again.
        let (mut born, mut now, mut since) = (0, 0.0_f32, vec![f32::NEG_INFINITY; 4096]);
        while now < 20.0 {
            ps.tick(dt);
            now += dt;
            let e = ps.get_mut(id).unwrap();
            born += e.born;
            for i in 0..e.born {
                let slot = ((e.next + i) % e.slots()) as usize;
                assert!(now - since[slot] >= def.lifetime_max, "slot {slot} was still in the air at {now}");
                since[slot] = now;
            }
            ps.prepare(&scene((Quat::IDENTITY, Vec3::ZERO), None));
        }
        let want = def.spawn_rate * scale * amount * now;
        assert!((born as f32 - want).abs() <= 1.5, "{born} came out in {now:.1} s, {want:.0} wanted (frames of {dt})");
    }
}

/// RAIN THAT GETS HEAVIER NEVER EMPTIES THE SKY: a downpour comes up over half a minute, its slots are handed out
/// anew each time it needs more, and from frame to frame no more drops are gone than fell. Followed as the card
/// follows them: each drop dies in its own slot, and one in slots nobody has any more is gone.
/// Seen in the shader's own terms before the fix: eleven frames of the thirty seconds had no drop left.
/// Seen red 2026-12-23 with the old drops let go at once: "97 drops, and a frame later 3".
#[test]
fn rain_that_gets_heavier_never_empties_the_sky() {
    let mut ps = shipped();
    let _ = ps.spawn("rain", Vec3::ZERO);
    let life = ps.def("rain").unwrap().lifetime_max;
    let (mut ends, mut now, mut was, mut runs) = (vec![0.0_f32; 1 << 18], 0.0_f32, 0, BTreeSet::new());
    for frame in 0..60 * 30 {
        ps.emitter_by_type_mut("rain").unwrap().rate_scale = 0.25 + 3.0 * frame as f32 / (60.0 * 30.0);
        ps.tick(1.0 / 60.0);
        now += 1.0 / 60.0;
        ps.prepare(&scene((Quat::IDENTITY, Vec3::ZERO), None));
        let (mut there, drawn) = (0, ps.told().1.len());
        assert_eq!(drawn, ps.told().0.len(), "each of its runs is drawn");
        for s in ps.told().0 {
            let ([_, _, first, slots], [next, born, fresh, _]) = (s.slots, s.births);
            runs.insert(first);
            let own = &mut ends[first as usize..(first + slots) as usize];
            if fresh == 1 {
                own.fill(0.0);
            }
            (0..born).for_each(|i| own[((next + i) % slots) as usize] = now + life);
            there += own.iter().filter(|e| **e > now).count();
        }
        assert!(there as f32 >= was as f32 * 0.9 - 2.0, "{was} drops, and a frame later {there}, after {now:.1} s");
        was = there;
    }
    assert!(runs.len() > 3 && was > 500, "it did ask for more room: {runs:?}, {was}");
    let used = ps.told().2;
    ps.clear(Space::Render);
    ps.prepare(&scene((Quat::IDENTITY, Vec3::ZERO), None));
    assert!(used > 0 && ps.told().2 == 0, "all of it is given back");
}

/// BEHIND A PAGE THE AIR STANDS STILL: ten seconds in the inventory, and what was in the air is there as it was, no
/// older, with nothing come out at once to make up for them.
/// Seen red 2026-12-23 with the time kept: "10.0166855 s passed for what is in the air".
#[test]
fn behind_a_page_the_air_stands_still() {
    let mut ps = shipped();
    let id = ps.start("fire", Vec3::ZERO, Space::Render);
    let rate = ps.def("fire").unwrap().spawn_rate;
    run(&mut ps, id, 60);
    let ended = ps.start("smoke", Vec3::ZERO, Space::Render);
    run(&mut ps, ended, 60);
    ps.end(ended);
    for _ in 0..600 {
        ps.tick(1.0 / 60.0);
        ps.hold();
    }
    assert!(ps.get_mut(ended).is_some(), "the last smoke of what had ended is still in the air");
    ps.tick(1.0 / 60.0);
    ps.prepare(&scene((Quat::IDENTITY, Vec3::ZERO), None));
    let s = ps.told().0[0];
    assert!((s.gravity_dt[3] - 1.0 / 60.0).abs() < 1e-5, "{} s passed for what is in the air", s.gravity_dt[3]);
    assert!((s.births[1] as f32) < rate / 60.0 + 2.0 && s.births[2] == 0, "{:?}", s.births);
}

/// SMOKE STILL IN FRONT OF YOU IS DRAWN when what made it has driven past and is behind you; and once it has all
/// gone it is not.
/// Seen red 2026-12-23 with how far it went left out: "gone from in front of you 3.0333333 s in".
#[test]
fn what_a_moving_thing_left_in_front_of_you_is_drawn() {
    let mut ps = shipped();
    let id = ps.start("smoke", Vec3::Z * 9.0, Space::Render);
    // A hundred a second: some come in the first frame.
    let still = EmitterDef { spawn_rate: 100.0, lifetime_min: 4.0, lifetime_max: 4.0, speed_min: 0.0, speed_max: 0.0, size: vec![0.1], ..Default::default() };
    ps.get_mut(id).unwrap().own = Some(still);
    for frame in 0..60 * 4 {
        ps.get_mut(id).unwrap().position.z = 9.0 - 3.0 * frame as f32 / 60.0;
        ps.tick(1.0 / 60.0);
        ps.prepare(&scene((Quat::IDENTITY, Vec3::ZERO), None));
        assert_eq!(ps.told().1.len(), 1, "gone from in front of you {} s in", frame as f32 / 60.0);
    }
    run(&mut ps, id, 60 * 20);
    assert_eq!(ps.told().1.len(), 0, "it stands behind you and so does its smoke");
}

/// A BURST COMES UP ONCE: a row whose colour or size goes up and down makes one flash of its particles, not four; a
/// stream of them may twinkle, for they are never in step. What the shipped rows say is as they say it.
/// Seen red 2026-12-23 with a burst left as its row says: its particles went up and down twice.
#[test]
fn a_burst_comes_up_once() {
    let c = |a: f32| [1.0, 1.0, 1.0, a];
    let def = EmitterDef { burst: 20, emissive: 2.0, size: vec![0.1, 0.3, 0.1, 0.3, 0.1], color: vec![c(0.0), c(1.0), c(0.0), c(1.0), c(0.0)], ..Default::default() };
    let told = |def: &EmitterDef, brief: bool| {
        let mut ps = shipped();
        let id = ps.start("explosion", Vec3::ZERO, Space::Render);
        let e = ps.get_mut(id).unwrap();
        (e.own, e.brief, e.streams) = (Some(def.clone()), brief, def.burst == 0);
        ps.burst(id);
        ps.tick(0.1);
        ps.prepare(&scene((Quat::IDENTITY, Vec3::ZERO), None));
        let s = ps.told().0[0];
        (s.colors.map(|c| c[3]), s.sizes)
    };
    // Up again after it went down. The eight steps may hold its lowest twice, so not in three neighbours.
    let hills = |v: [f32; 8]| v.windows(2).skip_while(|w| w[1] >= w[0] - 1e-4).any(|w| w[1] > w[0] + 1e-4);
    let twinkling = EmitterDef { burst: 0, spawn_rate: 100.0, ..def.clone() };
    let (color, size) = told(&twinkling, false);
    assert!(hills(color) && hills(size), "a stream twinkles: {color:?} {size:?}");
    for (color, size) in [told(&def, false), told(&twinkling, true)] {
        let falls_only_once = |v: [f32; 8]| v.windows(2).skip_while(|w| w[1] >= w[0]).all(|w| w[1] <= w[0]);
        assert!(falls_only_once(color) && falls_only_once(size), "{color:?} {size:?}");
        assert!(color.iter().copied().fold(0.0, f32::max) > 0.8);
    }
    let explosion = shipped().def("explosion").unwrap().clone();
    let (color, _) = told(&explosion, false);
    assert_eq!(color, eight(&explosion.color).map(|c| c[3]));
    let mut big = EmitterDef { lifetime_min: 0.01, lifetime_max: 0.02, size: vec![4.0], ..Default::default() };
    assert!(big.life().0 > 0.33 && big.life().1 > 0.33, "a big one does not come and go in a blink");
    big.size = vec![0.02];
    assert_eq!(big.life(), (0.01, 0.02));
}

/// THE FARTHEST IS DRAWN FIRST, what is behind you is not drawn and goes on all the same, and reading
/// one effect's cost changes no order.
/// Seen red 2026-12-23 with the nearest drawn first: "farthest first".
#[test]
fn the_farthest_effect_is_drawn_first_and_measuring_one_changes_no_order() {
    let mut ps = shipped();
    let near = ps.start("smoke", Vec3::new(0.0, 0.0, 2.0), Space::Render);
    let mid = ps.start("fire", Vec3::new(0.0, 0.0, 12.0), Space::Render);
    let far = ps.start("smoke", Vec3::new(0.0, 0.0, 24.0), Space::Render);
    let behind = ps.start("fire", Vec3::new(0.0, 0.0, -30.0), Space::Render);
    ps.tick(0.5);
    let firsts = [far, mid, near].map(|id| ps.get_mut(id).unwrap().run.unwrap());
    ps.prepare(&scene((Quat::IDENTITY, Vec3::ZERO), None));
    let (sources, draws, used) = ps.told();
    assert_eq!(draws.iter().map(|d| d.run).collect::<Vec<_>>(), firsts, "farthest first");
    assert_eq!(sources.len(), 4, "the one behind goes on");
    assert!(sources.iter().all(|s| s.slots[2] % BLOCK == 0 && s.slots[2] + s.slots[3] <= used * BLOCK));
    let plain = draws.to_vec();
    ps.tick(0.1);
    ps.prepare(&scene((Quat::IDENTITY, Vec3::ZERO), Some(mid)));
    let draws = ps.told().1;
    assert_eq!(draws.iter().map(|d| d.run).collect::<Vec<_>>(), plain.iter().map(|d| d.run).collect::<Vec<_>>());
    assert_eq!(draws.iter().map(|d| d.measured).collect::<Vec<_>>(), [false, true, false]);
    ps.remove(behind);
    ps.remove(near);
    assert_eq!(ps.emitters.len(), 2);
}

/// ANOTHER EYE SEES THE SAME PARTICLES (BUG-836), a portal's or a mirror's: what is before it, as far as it is from
/// there, and what stands behind it is not; an effect started since the card was last told is not there yet, for its
/// slots still hold another's; and what is behind the player is drawn when that eye sees it.
/// Seen red 2026-12-23 with a fresh one drawn too: two draws, the fire's and the new smoke's, where only the fire's belongs.
#[test]
fn another_eye_sees_the_same_particles() {
    let mut ps = shipped();
    let home = (Quat::from_rotation_y(0.4), Vec3::new(50.0, 0.0, 9.0));
    let there = |p: Vec3| home.0 * p + home.1;
    assert!(ps.told_in().is_none() && ps.seen_from(Vec3::ZERO, Vec3::Z).is_empty(), "nothing told yet");
    let near = ps.start("smoke", Vec3::new(0.0, 0.0, 2.0), Space::Home);
    let far = ps.start("fire", Vec3::new(30.0, 0.0, 40.0), Space::Home);
    ps.tick(0.5);
    ps.prepare(&scene(home, None));
    let run_of = |ps: &mut ParticleSystem, id| ps.get_mut(id).unwrap().run.unwrap();
    let (near_run, far_run) = (run_of(&mut ps, near), run_of(&mut ps, far));
    ps.remove(near);
    let new = ps.start("smoke", Vec3::new(30.0, 0.0, 39.0), Space::Home);
    ps.tick(0.5);
    assert_eq!(run_of(&mut ps, new), near_run, "the new one has the old one's slots");
    assert_eq!((ps.told_in().unwrap().home)(Vec3::ZERO), home);
    let seen = ps.seen_from(there(Vec3::new(30.0, 0.0, 34.0)), home.0 * Vec3::Z);
    assert_eq!(seen.iter().map(|d| d.run).collect::<Vec<_>>(), [far_run]);
    assert!((seen[0].away - (6.0 - ps.def("fire").unwrap().spawn_radius)).abs() < 1e-3, "{} m away", seen[0].away);
    assert!(ps.seen_from(there(Vec3::new(30.0, 0.0, 34.0)), home.0 * Vec3::NEG_Z).is_empty(), "looking the other way");
    ps.prepare(&scene(home, None));
    assert_eq!(ps.seen_from(there(Vec3::new(30.0, 0.0, 34.0)), home.0 * Vec3::Z).len(), 2, "and now the new one is there");
}

/// EVERY SHIPPED EFFECT WEARS A PICTURE THERE IS, and what its row says reaches the card: rain is a
/// streak, snow a flake that turns, a spark adds light and smoke covers.
/// Seen red 2026-12-23 with the pictures under other names: "bubbles wears "bubble", and there is no such
/// picture".
#[test]
fn the_shipped_effects_reach_the_card_as_their_rows_say() {
    let mut ps = shipped();
    ps.pictures = Pictures::read(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    let ids: Vec<String> = ps.defs.ids().map(str::to_string).collect();
    for id in &ids {
        let d = ps.def(id).unwrap().clone();
        assert!(ps.pictures.has(&d.picture), "{id} wears {:?}, and there is no such picture", d.picture);
        let e = ps.start(id, Vec3::ZERO, Space::Render);
        let _ = ps.burst(e);
        ps.tick(0.5);
        ps.prepare(&scene((Quat::IDENTITY, Vec3::ZERO), None));
        let s = ps.told().0[0];
        assert_eq!((s.step_streak[3], s.look[0], s.lit[3]), (d.streak_stretch, d.covers, d.emissive), "{id}");
        assert_eq!((s.colors[0], s.sizes[7]), (d.color[0], *d.size.last().unwrap()), "{id}");
        assert_eq!((s.slots[0], s.slots[1]), ps.pictures.find(&d.picture), "{id}");
        ps.remove(e);
    }
    assert!(ps.def("rain").unwrap().streak_stretch > 0.0 && ps.def("snow").unwrap().spin > 0.0);
    assert!(ps.def("sparks").unwrap().covers == 0.0 && ps.def("smoke").unwrap().covers == 1.0);
}
