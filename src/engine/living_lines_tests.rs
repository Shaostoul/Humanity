//! Tests of living_lines.rs and living_strips.rs, and their pictures: `just snapshot living_lines` (or GitHub's pictures.yml with
//! names="living_lines").

use humanity_core::embedded_data::MARKS_LIVING_RON;

use super::*;
use crate::engine::way_tracks::tests::{eye_at, floor_of, laid as lines};

fn shipped() -> Built {
    Built::of(Living::parse(MARKS_LIVING_RON).expect("the shipped railroad reads"))
}

/// A LITTLE TRAIN FITS ITS LINE: no car is wider than its share of the bundle, or as high as a hand is long; and all of it is light enough
/// for the card.
#[test]
fn a_little_train_fits_its_line() {
    let b = shipped();
    let ways = lines().1;
    let apart = ways.main_m.windows(2).map(|w| w[1] - w[0]).fold(f32::MAX, f32::min);
    for (r, made) in b.living.railroads.iter().zip(&b.roads) {
        let triangles = |of: std::ops::Range<usize>| b.parts[of].iter().map(|p| b.meshes[p.mesh].1.triangles()).sum::<usize>();
        for (car, name) in made.cars.iter().zip(&made.names) {
            let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
            for p in &b.parts[car.clone()] {
                let ((a, z), (at, _)) = (b.meshes[p.mesh].1.reach(), p.moves.stands(0.0));
                (low, high) = (low.min(a + at), high.max(z + at));
            }
            let size = high - low;
            assert!(size.x < apart * 0.5 && (0.05..0.135).contains(&high.y), "{name} is {size} m large and {} m high", high.y);
            assert!(low.y > -0.004, "{name} reaches {} m under the rails", low.y);
            assert!((size.z - r.cars[name].long * r.scale).abs() < 0.03, "{name} is {} m long, and says {}", size.z, r.cars[name].long * r.scale);
            assert!(triangles(car.clone()) < 9_000, "{name} has {} triangles", triangles(car.clone()));
        }
        // As the budget says: every train and piece of track there can be in reach, on two streets that cross.
        let trains = r.trains.iter().map(|t| t.iter().map(|c| triangles(made.cars[made.names.iter().position(|n| n == c).unwrap()].clone())).sum::<usize>()).max().unwrap();
        let (trains, track) = (trains as f64 * 4.0 * r.seen_m / r.show.apart_m, triangles(made.laid.piece.0.clone()) as f64 * 4.0 * r.track_m / f64::from(r.track.long * r.scale));
        assert!(trains + track < 900_000.0, "{trains} triangles of trains and {track} of track");
        assert!(b.meshes.len() < 520, "{} draws, with all lines in view", b.meshes.len());
    }
}

#[test]
fn a_broken_railroad_says_why() {
    let broken = |from: &str, to: &str| {
        assert!(MARKS_LIVING_RON.contains(from), "{from}");
        Living::parse(&MARKS_LIVING_RON.replacen(from, to, 1)).unwrap_err()
    };
    assert!(broken("\"engine\", \"tender\", \"boxcar\"", "\"engine\", \"boat\", \"boxcar\"").contains("no car is called boat"));
    assert!(broken("of: \"brass\"", "of: \"gold\"").contains("no finish is called gold"));
    assert!(broken("apart_m: 7.0", "apart_m: 0.9").contains("more than that"));
    assert!(broken("long: 1.72", "long: 0.2").contains("reaches it"));
    assert!(broken("scale: 0.026", "scale: 2.0").contains("scale"));
    assert!(broken("glows: 500.0", "glows: 9000.0").contains("8000 nits"));
}

/// WHAT ROLLS DOES NOT SLIP: where a wheel touches the rail it stands still while the engine goes on; and the rod from the wheel ends
/// where the piston is, all the way round.
/// Seen red (2026-12-26), with wheels that turn a twentieth too fast: "it slips by [0, 0.00000025890768, -0.0000049993396]".
#[test]
fn what_rolls_does_not_slip() {
    let (radius, crank, long, height) = (0.0213, 0.0078, 0.0447, 0.0234);
    for k in 0..100 {
        let run = k as f32 * 0.0031;
        let touches = |run: f32| {
            let (at, turn) = Moves::Rolls { z: 0.01, radius }.stands(run);
            // The spot of the tire that is lowest at `run`.
            at + turn * (Moves::Rolls { z: 0.01, radius }.stands(k as f32 * 0.0031).1.inverse() * Vec3::new(0.0, -radius, 0.0)) + Vec3::Z * run
        };
        assert!((touches(run + 1.0e-4) - touches(run)).length() < 2.0e-6, "it slips by {}", touches(run + 1.0e-4) - touches(run));
        for x in [0.024, -0.024] {
            let of = |slides: bool| Moves::Drives { z: 0.01, radius, crank, x, long, height, slides }.stands(run);
            let ((pin, turn), (piston, _)) = (of(false), of(true));
            assert!((pin + turn * Vec3::Z * long - piston).length() < 1.0e-5, "the rod ends {} from the piston", pin + turn * Vec3::Z * long - piston);
            assert_eq!(pin, Moves::Round { z: 0.01, radius, crank, x }.stands(run).0, "both rods hold the same pin");
        }
    }
}

/// THE TRAINS RUN TO THE STOP, each in one piece: a moment later every car is that much nearer the door, on its own rails; car
/// stands behind car as long as they are; and no two are in one place.
/// Seen red (2026-12-26), with trains that run the other way: "it went 0.009999999999763531 m, -1".
#[test]
fn the_trains_run_to_the_stop() {
    let b = shipped();
    let (plan, ways, net, left) = lines();
    let (g, f) = (&plan.rings[0].grid, &floor_of(&plan));
    let (r, made) = (&b.living.railroads[0], &b.roads[0]);
    let line = ways.lines.iter().position(|l| l.look == r.on).expect("a line of rails is shipped");
    let eye = eye_at(g, f, g.round_path_x(g.pairs / 2) + 3.0, 5.0, 1.7);
    let tracks = Tracks::near((g, f), &net, &ways, &left[line], eye, r.seen_m);
    // A year on, a step is still a step.
    for run in [0.0, 3.7, 3.0e7] {
        let (now, soon) = (riding(r, made, r.show, &tracks, run), riding(r, made, r.show, &tracks, run + 0.01));
        assert!(now.len() > 10, "{} cars are near", now.len());
        let mut same = 0;
        for c in &now {
            let next = soon.iter().filter(|d| d.train == c.train && d.car == c.car).map(|d| (d.on.at - c.on.at).length()).fold(f64::MAX, f64::min);
            if next < 0.05 {
                let to = soon.iter().find(|d| (d.on.at - c.on.at).length() == next).unwrap().on.at - c.on.at;
                assert!((0.007..0.012).contains(&next) && to.normalize().dot(c.on.ahead) > 0.9, "it went {next} m, {}", to.normalize().dot(c.on.ahead));
                same += 1;
            }
            assert_eq!(now.iter().filter(|d| d.on.at.distance(c.on.at) < 0.03).count(), 1, "two cars are in one place");
        }
        assert!(same * 10 > now.len() * 8, "{same} of {} cars go on", now.len());
        // The tender is right behind its engine.
        let place = |n: &str| made.names.iter().position(|c| c == n).unwrap();
        let k = f64::from(r.scale) * 0.5 * f64::from(r.cars["engine"].long + r.cars["tender"].long);
        let mut pairs = 0;
        for e in now.iter().filter(|c| c.first) {
            // (Where two ways meet the same train may still come on both.)
            let nearest = |a: &&Rides, b: &&Rides| a.on.at.distance(e.on.at).total_cmp(&b.on.at.distance(e.on.at));
            if let Some(t) = now.iter().filter(|t| t.car == place("tender") && t.train == e.train && t.on.at.distance(e.on.at) < 0.4).min_by(nearest) {
                let off = t.on.at - e.on.at;
                assert!((off.length() - k).abs() < 0.04 * k + 0.006 && off.dot(e.on.ahead) < 0.0, "the tender is {} m behind, not {k}", off.length());
                pairs += 1;
            }
        }
        assert!(pairs > 1);
    }
}

/// THE NAMES STAY TO BE READ: no track is laid over one, everywhere else it is whole, and the numbers are the shader's own.
/// Seen red (2026-12-26), with track laid up to where it begins and not to where it ends: "assertion failed: pieces.iter().all(|(a, z, _)|
/// on.iter().all(|(x, y)| z <= x || a >= y))".
#[test]
fn no_track_lies_on_a_name() {
    let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/87-way-lines.wgsl"));
    for own in ["const WAY_DOT: f32 = 0.0037;", "0.32 * (f32(n) - 2.0)", "starts + name_long + 0.1 < until", "let r = 0.35;"] {
        assert!(shader.contains(own), "the shader has {own}: change it here too");
    }
    let b = shipped();
    let (plan, ways, net, left) = lines();
    let (g, f) = (&plan.rings[0].grid, &floor_of(&plan));
    let r = &b.living.railroads[0];
    let line = ways.lines.iter().position(|l| l.look == r.on).unwrap();
    let eye = eye_at(g, f, g.round_path_x(g.pairs / 2) + 3.0, 5.0, 1.7);
    let tracks = Tracks::near((g, f), &net, &ways, &left[line], eye, 60.0);
    let name = Name { wide: 300, dots: Vec::new() };
    let mut names = 0;
    for t in &tracks.stretches {
        let on = names_on(t, line, Some(&name), f64::from(ways.names_m));
        names += on.len();
        let pieces = laid(&b.roads[0].laid, t, &on);
        assert!(pieces.iter().all(|(a, z, _)| on.iter().all(|(x, y)| z <= x || a >= y)));
        let covered: f64 = pieces.iter().map(|(a, z, _)| z - a).sum();
        let free: f64 = on.iter().map(|(x, y)| y - x).sum();
        let long = f64::from(r.track.long * r.scale);
        assert!((t.long_m - free - covered).abs() <= 2.0 * long * on.len() as f64 + 1.0e-6, "{covered} m of track and {free} m of names on {} m", t.long_m);
        assert!(laid(&b.roads[0].laid, t, &[]).windows(2).all(|w| (w[0].1 - w[1].0).abs() < 1.0e-9));
    }
    assert!(names > 5, "{names} names near the town hall");
}

/// WHAT LIVES ON A LINE KEEPS TO IT: nothing that stands or goes there reaches over the next line, or higher than a hand is long but for
/// what flies; and all of it is light enough for the card.
/// Seen red (2026-12-26), with everything 1.6 times too large: "flower_violet reaches -0.026190206 m down from where it stands"; and before
/// there were simpler shapes for a few steps off: "8901660 triangles with every line in view".
#[test]
fn what_lives_on_a_line_keeps_to_it() {
    let b = shipped();
    let (plan, ways, net, left) = lines();
    let (g, f) = (&plan.rings[0].grid, &floor_of(&plan));
    let eye = eye_at(g, f, g.round_path_x(g.pairs / 2) + 3.0, 5.0, 1.7);
    let names: Vec<&String> = b.living.things.keys().collect();
    assert_eq!(b.living.strips.len(), 4, "each of the other lines lives");
    let (mut whole, mut told) = (0, String::new());
    for (strip, ground) in b.living.strips.iter().zip(&b.strips) {
        let line = ways.lines.iter().position(|l| l.look == strip.on).expect("a line has that look");
        let tracks = Tracks::near((g, f), &net, &ways, &left[line], eye, strip.seen_m);
        let words = named(&tracks, line, Some(&Name { wide: 300, dots: Vec::new() }), f64::from(ways.names_m));
        let all: Vec<Put> = standing(strip, &names, &tracks, &words, eye).into_iter().chain(going(strip, &names, &tracks, Uses::Show, 12.3, eye)).collect();
        assert!(all.len() > 50, "{:?}: {} things", strip.on, all.len());
        let triangles = |of: std::ops::Range<usize>, off: f64| of.filter_map(|n| b.mesh(n, off)).map(|m| b.meshes[m].1.triangles()).sum::<usize>();
        whole += all.iter().map(|p| triangles(b.things[p.thing].clone(), p.on.at.distance(eye))).sum::<usize>();
        for (i, t) in tracks.stretches.iter().enumerate() {
            for (from, to, _) in laid(ground, t, &[]) {
                let off = tracks.at(i, 0.5 * (from + to)).map_or(f64::MAX, |m| m.at.distance(eye));
                whole += if off < strip.laid_m { triangles(ground.piece.0.clone(), off) } else { 0 };
            }
        }
        told += &format!(" {:?} {whole}", strip.on);
        for p in all {
            // The line's own middle under it: the nearest spot of its stretches would be the long way; its row says how far aside it is.
            let (turn, size) = (looks(Vec3::Y, Vec3::Z), Vec3::new(p.size, p.size, p.size * p.long));
            let (mut wide, mut high, mut low) = (0.0f32, 0.0f32, 0.0f32);
            for part in &b.parts[b.things[p.thing].clone()] {
                let (moved, turned) = part.moves.by_itself(&p, 12.3);
                for v in &b.meshes[part.mesh].1.points {
                    let v = turn * (moved * size) + turned * (Vec3::from(v.position) * size);
                    (wide, high, low) = (wide.max(v.x.abs()), high.max(v.y), low.min(v.y));
                }
            }
            let name = names[p.thing];
            assert!(wide < 0.056 && high < 0.115, "{name} is {wide} m to a side and {high} m high");
            // (A bolt hangs 7 cm up.)
            assert!(low > if name == "bolt" { -0.04 } else { -0.024 }, "{name} reaches {low} m down from where it stands");
            // (What spans two places looks straight at the next one, which may stand on the next of the floor's flat plates.)
            let leans = p.on.ahead.dot(p.on.up).abs();
            assert!(leans < 0.05 && (p.on.ahead.length() - 1.0).abs() < 1.0e-6, "{name} leans {leans}");
        }
    }
    assert!(whole < 2_000_000, "{whole} triangles all round the eye, line by line:{told}");
}

/// EVERYBODY SEES THE SAME LEAF, AND ALL THAT MOVES GOES TO THE DOOR: what stands is where it stood when the eye is elsewhere, and what goes is
/// a little farther on a moment later, by its own number.
/// Seen red (2026-12-26), with looks dealt by where the eye is: "Vine: 0 of 180 are seen by both".
#[test]
fn the_same_leaf_for_everybody() {
    let b = shipped();
    let (plan, ways, net, left) = lines();
    let (g, f) = (&plan.rings[0].grid, &floor_of(&plan));
    let names: Vec<&String> = b.living.things.keys().collect();
    let x = g.round_path_x(g.pairs / 2);
    let (one, other) = (eye_at(g, f, x + 3.0, 5.0, 1.7), eye_at(g, f, x + 9.0, 7.0, 1.6));
    for strip in &b.living.strips {
        let line = ways.lines.iter().position(|l| l.look == strip.on).unwrap();
        let of = |eye: DVec3| {
            let tracks = Tracks::near((g, f), &net, &ways, &left[line], eye, strip.seen_m);
            let words = named(&tracks, line, None, 6.5);
            let stands = standing(strip, &names, &tracks, &words, eye);
            (stands, going(strip, &names, &tracks, Uses::Show, 1.0e7, eye), going(strip, &names, &tracks, Uses::Show, 1.0e7 + 0.2, eye))
        };
        let ((a, goes, soon), (b, ..)) = (of(one), of(other));
        let near = |p: &&Put| p.near_m.is_none() && p.on.at.distance(one) < 8.0;
        let same = a.iter().filter(near).filter(|p| b.iter().any(|q| q.thing == p.thing && q.on.at.distance(p.on.at) < 1.0e-6 && (q.size - p.size).abs() < 1.0e-6)).count();
        assert!(same > 10 && same == a.iter().filter(near).count(), "{:?}: {same} of {} are seen by both", strip.on, a.iter().filter(near).count());
        let mut went = 0;
        for p in goes.iter().filter(|p| p.on.at.distance(one) < 8.0) {
            let Some(q) = soon.iter().filter(|q| q.thing == p.thing && q.size == p.size && q.off == p.off).min_by(|a, b| a.on.at.distance(p.on.at).total_cmp(&b.on.at.distance(p.on.at))) else { continue };
            let way = q.on.at - p.on.at;
            let share = way.length() / (q.went_m - p.went_m);
            assert!((0.6..1.7).contains(&share) && way.normalize().dot(p.on.ahead) > 0.7, "{:?}: it went {share} of its way, {}", strip.on, way.normalize().dot(p.on.ahead));
            went += 1;
        }
        assert!(went > 3, "{:?}: {went} go", strip.on);
    }
}

/// THE LIGHTNING ENDS ON THE COILS, and gives the same light all the time: no bolt comes or goes, each only turns about the line between two coils.
/// Seen red (2026-12-26), with bolts 2 cm too long: "a bolt ends 0.020700003090496466 m from the nearest coil's top".
#[test]
fn the_lightning_ends_on_the_coils() {
    let b = shipped();
    let (plan, ways, net, left) = lines();
    let (g, f) = (&plan.rings[0].grid, &floor_of(&plan));
    let names: Vec<&String> = b.living.things.keys().collect();
    let eye = eye_at(g, f, g.round_path_x(g.pairs / 2) + 3.0, 5.0, 1.7);
    let strip = b.living.strips.iter().find(|s| s.on == Look::Bolt).expect("the reactors' line lives");
    let line = ways.lines.iter().position(|l| l.look == Look::Bolt).unwrap();
    let tracks = Tracks::near((g, f), &net, &ways, &left[line], eye, 12.0);
    let words = named(&tracks, line, Some(&Name { wide: 300, dots: Vec::new() }), f64::from(ways.names_m));
    let all = standing(strip, &names, &tracks, &words, eye);
    let of = |n: &str| all.iter().filter(|p| names[p.thing] == n).collect::<Vec<_>>();
    let (coils, bolts) = (of("coil"), of("bolt"));
    assert!(coils.len() > 20 && bolts.len() > 10 && bolts.len() < coils.len(), "{} coils, {} bolts", coils.len(), bolts.len());
    for bolt in bolts.iter().filter(|p| p.on.at.distance(eye) < 10.0) {
        let far = bolt.on.at + bolt.on.ahead * 0.36 * f64::from(bolt.long);
        for end in [bolt.on.at, far] {
            let near = coils.iter().map(|c| (c.on.at + c.on.up * 0.069).distance(end)).fold(f64::MAX, f64::min);
            assert!(near < 0.004, "a bolt ends {near} m from the nearest coil's top");
        }
        // Its two ends stay where they are however far it has turned.
        for part in &b.parts[b.things[bolt.thing].clone()] {
            for now_s in [0.0, 1.7, 1.0e7] {
                let (moved, turned) = part.moves.by_itself(bolt, now_s);
                assert!(moved == Vec3::ZERO && (turned * Vec3::Z - Vec3::Z).length() < 1.0e-5);
            }
        }
    }
}

/// A moment of the lines for a picture: triangles about the eye, with what each is painted with.
struct Scene {
    /// Three places and three ways out, counted from the eye along the ring, up and round it; the finish; and the dye.
    faces: Vec<([Vec3; 3], [Vec3; 3], usize, [f32; 3])>,
    /// Puffs: where, how large, how thick.
    puffs: Vec<(Vec3, f32, f32)>,
}

/// THE PICTURES: the street as the game's shader draws it, and on it what lives there in light as bright as falls on the
/// street, drawn here without the game: its shadows, mirrors and the steam's own swirls are not in them.
#[test]
#[ignore = "draws pictures: just snapshot living_lines"]
fn snapshot_living_lines() {
    use crate::engine::path_stones::tests as street;
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("living lines")) else {
        return eprintln!("no graphics card: no picture");
    };
    let look = humanity_core_look();
    let b = shipped();
    let (plan, ways, net, left) = lines();
    let (day, p) = (street::the_day(), street::shipped());
    let (g, f) = (&plan.rings[0].grid, &floor_of(&plan));
    let names = crate::engine::street_names::drawn(&ways, &street::data_dir(), "zh");
    let crossing = g.round_path_x(g.pairs / 2);
    const SIZE: (u32, u32) = (1600, 900);
    let nets = [net.clone()];
    // From so far along the ring and round it, so high; the way it looks, and down.
    let draw = |name: &str, lux: f32, now_s: f64, [along, round, up]: [f64; 3], turn: f64, down: f64| {
        let mut here = street::seen_from(&plan, up, along, round);
        here.lux = lux;
        let mut buffer = vec![[0.0, 0.0, f32::from_bits(1), f32::from_bits(1)]];
        buffer.extend(p.rows(&here, None, &nets, &names));
        let how = [
            [turn.to_radians() as f32, down.to_radians() as f32, up as f32, g.radius_m as f32],
            [SIZE.0 as f32, SIZE.1 as f32, light::units(lux, [1.0; 3]) / std::f32::consts::PI, 0.0],
            [(g.margin_m - along) as f32, (g.length_m - g.margin_m - along) as f32, 0.0, 0.0],
        ];
        let ground = street::run(&gpu, &buffer, &how, SIZE);
        let eye = eye_at(g, f, along, round, up);
        let mut whole = Scene { faces: Vec::new(), puffs: Vec::new() };
        for (line, l) in ways.lines.iter().enumerate() {
            let tracks = Tracks::near((g, f), &net, &ways, &left[line], eye, 9.0);
            scene(&mut whole, &b, l.look, &tracks, &named(&tracks, line, names[line].as_ref(), f64::from(ways.names_m)), eye, now_s);
        }
        let seen = painted(&b, &whole, &ground, &how, SIZE);
        crate::renderer::test_pictures::save(&format!("living_lines_{name}"), &seen, &look, SIZE);
    };
    // From one place toward another.
    let look_at = |name: &str, lux: f32, now_s: f64, from: DVec3, to: DVec3| {
        let turned = from.z.atan2(-from.y);
        let to = (to - from).normalize();
        let (up, round) = (to.dot(DVec3::new(0.0, turned.cos(), -turned.sin())), to.dot(DVec3::new(0.0, turned.sin(), turned.cos())));
        let place = [from.x - f.origin_x - f.ends_x[0], turned * g.radius_m, g.radius_m - from.y.hypot(from.z)];
        draw(name, lux, now_s, place, round.atan2(to.x).to_degrees(), -up.asin().to_degrees());
    };
    // Each line from beside it and a little behind, 7 m from the crossing by the town centre; and closer.
    let middle = eye_at(g, f, crossing + 7.0, 10.6 - g.town_path_m / 2.0, 0.0);
    for (line, l) in ways.lines.iter().enumerate() {
        let tracks = Tracks::near((g, f), &net, &ways, &left[line], middle, 12.0);
        let spots = tracks.stretches.iter().enumerate().flat_map(|(i, t)| (0..(t.long_m / 0.1) as i64).map(move |k| (i, k as f64 * 0.1)));
        let on = spots.filter_map(|(i, s)| tracks.at(i, s)).min_by(|a, b| a.at.distance(middle).total_cmp(&b.at.distance(middle))).expect("it lies there");
        let aside = on.up.cross(on.ahead);
        // The moment when a train comes by there.
        let comes = |now_s: &f64| {
            let r = &b.living.railroads[0];
            let cars = riding(r, &b.roads[0], r.show, &tracks, now_s * r.show.speed);
            cars.iter().filter(|c| c.first).map(|c| (c.on.at - on.at - on.ahead * 0.05).length()).fold(f64::MAX, f64::min)
        };
        let now_s = if l.look == Look::Rails { (0..600).map(|k| f64::from(k) * 0.1).min_by(|a, b| comes(a).total_cmp(&comes(b))).unwrap() } else { 9.2 };
        for (when, lux) in [("day", day.day.lux), ("night", 8.0)] {
            let name = |what: &str| format!("{:?}{what}_{when}", l.look).to_lowercase();
            look_at(&name(""), lux, now_s, on.at - on.ahead * 0.42 + aside * 0.13 + on.up * 0.27, on.at + on.ahead * 0.03);
            look_at(&name("_close"), lux, now_s, on.at + on.ahead * 0.30 + aside * 0.17 + on.up * 0.15, on.at - on.ahead * 0.02 + on.up * 0.03);
        }
    }
    let across = |m: f64| m - g.town_path_m / 2.0;
    for (when, lux) in [("day", day.day.lux), ("night", 8.0)] {
        draw(&format!("all_{when}"), lux, 8.0, [crossing + 7.0, across(10.75), 0.62], 180.0, 34.0);
        draw(&format!("standing_{when}"), lux, 8.0, [crossing + 9.0, across(9.6), 1.65], 168.0, 38.0);
        draw(&format!("corner_{when}"), lux, 8.0, [crossing + 4.6, across(9.6), 1.2], 158.0, 40.0);
    }
    draw("above_day", day.day.lux, 8.0, [crossing + 6.5, across(10.65), 0.9], 180.0, 88.0);
}

/// THE GLASS OVER MAIN STREET, by day and after dark, for the show and as it would be: the street by the game's own shader, the glass and
/// its light on the paving drawn here (87-marks.wgsl has the same light, `mark_light`).
#[test]
#[ignore = "draws pictures: just snapshot glass_strings"]
fn snapshot_glass_strings() {
    use crate::engine::living_strings::frame;
    use crate::engine::path_stones::tests as street;
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("glass over the street")) else {
        return eprintln!("no graphics card: no picture");
    };
    let (look, b) = (humanity_core_look(), shipped());
    let (plan, ways, net, _) = lines();
    let (day, p) = (street::the_day(), street::shipped());
    let (g, f) = (&plan.rings[0].grid, &floor_of(&plan));
    let lamps = StreetLamps::load(&street::data_dir()).expect("the shipped lamps read");
    let names = crate::engine::street_names::drawn(&ways, &street::data_dir(), "zh");
    const SIZE: (u32, u32) = (1600, 900);
    let nets = [net];
    let s = &b.living.strings[0];
    let start = g.round_path_x(g.pairs / 2) + 14.0;
    for (name, lux, how, up, turn, down) in [
        ("day", day.day.lux, &s.show, 1.65, 4.0f64, -6.0f64),
        ("night", 8.0, &s.show, 1.65, 4.0, -6.0),
        ("real_day", day.day.lux, &s.real, 1.65, 4.0, -6.0),
        ("ground_day", day.day.lux, &s.show, 1.65, 8.0, 28.0),
        ("ground_night", 8.0, &s.show, 1.65, 8.0, 28.0),
        ("from_above_day", day.day.lux, &s.show, 7.5, 12.0, 34.0),
    ] {
        let mut here = street::seen_from(&plan, up, start, 0.8);
        here.lux = lux;
        let mut buffer = vec![[0.0, 0.0, f32::from_bits(1), f32::from_bits(1)]];
        buffer.extend(p.rows(&here, None, &nets, &names));
        let light = light::units(lux, [1.0; 3]) / std::f32::consts::PI;
        let view = [
            [turn.to_radians() as f32, down.to_radians() as f32, up as f32, g.radius_m as f32],
            [SIZE.0 as f32, SIZE.1 as f32, light, 0.0],
            [(g.margin_m - start) as f32, (g.length_m - g.margin_m - start) as f32, 0.0, 0.0],
        ];
        let mut ground = street::run(&gpu, &buffer, &view, SIZE);
        let eye = eye_at(g, f, start, 0.8, up);
        let turned = eye.z.atan2(-eye.y);
        let (over, round) = (DVec3::new(0.0, turned.cos(), -turned.sin()), DVec3::new(0.0, turned.sin(), turned.cos()));
        let way = |d: DVec3| Vec3::new(d.x as f32, d.dot(over) as f32, d.dot(round) as f32);
        let mut whole = Scene { faces: Vec::new(), puffs: Vec::new() };
        let mut casts = Vec::new();
        let mut add = |mesh: usize, at: Vec3, turn: Quat, size: Vec3, dye: [f32; 3]| {
            let (finish, shape) = &b.meshes[mesh];
            for t in shape.corners.chunks_exact(3) {
                let p = [0, 1, 2].map(|k| &shape.points[t[k] as usize]);
                whole.faces.push((p.map(|p| at + turn * (Vec3::from(p.position) * size)), p.map(|p| turn * (Vec3::from(p.normal) / size).normalize_or(Vec3::Y)), *finish, dye));
            }
        };
        for across in lamps.across(g, f, eye, s.seen_m) {
            let (middle, up, ahead) = frame(&across);
            let turn = looks(way(up), way(ahead));
            let long = across.feet[0].distance(across.feet[1]);
            for part in b.strings[0].wire.clone() {
                add(b.parts[part].mesh, way(middle + up * s.high_m - eye), turn, Vec3::new(1.0, s.sags_m as f32, (long / WIRE_M) as f32), [1.0; 3]);
            }
            for hung in s.on(how, &across, Some(9.0)) {
                casts.push(s.cast(how, (up, ahead), &hung, 1.0));
                for part in b.things[b.strings[0].pieces[hung.piece]].clone() {
                    let mesh = b.parts[part].mesh;
                    let dyes = &s.dyes[hung.dye];
                    let dye = if b.meshes[mesh].0 == b.strings[0].dyed[0] { dyes.0 } else if b.meshes[mesh].0 == b.strings[0].dyed[1] { dyes.1 } else { [1.0; 3] };
                    add(mesh, way(hung.at - eye), turn * hung.turned, Vec3::splat(how.size), dye);
                }
            }
        }
        // The light on the paving, as the shader lays it.
        let clear = if how.light.kind == "glass_light" { (0.72f32, 0.35f32, 0.7f32, 0.92f32) } else { (0.0, 0.0, 0.0, 1.0) };
        let (flat, tilt) = (Vec3::new(view[0][0].cos(), 0.0, view[0][0].sin()), view[0][1]);
        let (forward, right, above) = (flat * tilt.cos() - Vec3::Y * tilt.sin(), Vec3::new(-view[0][0].sin(), 0.0, view[0][0].cos()), flat * tilt.sin() + Vec3::Y * tilt.cos());
        let dark = lux < 100.0;
        for (i, seen) in ground.iter_mut().enumerate() {
            let (x, y) = ((i % SIZE.0 as usize) as f32 + 0.5 - 0.5 * SIZE.0 as f32, 0.5 * SIZE.1 as f32 - (i / SIZE.0 as usize) as f32 - 0.5);
            let ray = forward * (0.785 * SIZE.1 as f32) + right * x + above * y;
            if ray.y >= -1.0e-3 {
                continue;
            }
            let at = ray * (up as f32 / -ray.y);
            for c in casts.iter().filter(|c| c.at.distance(eye) < how.light.seen_m) {
                let d = way(c.at - eye) - at;
                let r = d.x.hypot(d.z) / c.half_m;
                let petals = if c.petals { 0.76 + 0.24 * (4.0 * d.x.atan2(d.z)).cos().abs() } else { 1.0 };
                let falls = 1.0 - ((r / petals - 0.86 * clear.0) / (1.0 - 0.86 * clear.0)).clamp(0.0, 1.0);
                let falls = falls * falls * (3.0 - 2.0 * falls);
                if falls <= 0.0 {
                    continue;
                }
                let rim = 1.0 + clear.1 * ((r - 0.35) / 0.45).clamp(0.0, 1.0);
                for k in 0..3 {
                    let dye = c.dye[k] * rim;
                    if dark {
                        // What the paving sends back of the lamps' light says how pale it is.
                        seen[k] += seen[k] / light * dye * light::units(c.after_dark, [1.0; 3]) * falls;
                    } else {
                        seen[k] *= 1.0 + (dye * (1.0 + clear.2) - 1.0) * falls * c.by_day * clear.3;
                    }
                }
            }
        }
        let seen = painted(&b, &whole, &ground, &view, SIZE);
        crate::renderer::test_pictures::save(&format!("glass_strings_{name}"), &seen, &look, SIZE);
    }
}

fn humanity_core_look() -> crate::renderer::exposure::curve::Look {
    crate::renderer::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("the eye's file reads")
}

/// Adds what lives on one line within a few metres of the eye.
fn scene(out: &mut Scene, b: &Built, look: Look, tracks: &Tracks, names: &[Vec<(f64, f64)>], eye: DVec3, now_s: f64) {
    let turned = eye.z.atan2(-eye.y);
    let (up, round) = (DVec3::new(0.0, turned.cos(), -turned.sin()), DVec3::new(0.0, turned.sin(), turned.cos()));
    let way = |d: DVec3| Vec3::new(d.x as f32, d.dot(up) as f32, d.dot(round) as f32);
    let Scene { faces, puffs } = out;
    let mut add = |shape: &(usize, Shape), at: Vec3, turn: Quat, size: Vec3| {
        let s = &shape.1;
        for t in s.corners.chunks_exact(3) {
            let p = [0, 1, 2].map(|k| &s.points[t[k] as usize]);
            faces.push((p.map(|p| at + turn * (Vec3::from(p.position) * size)), p.map(|p| turn * (Vec3::from(p.normal) / size).normalize_or(Vec3::Y)), shape.0, [1.0; 3]));
        }
    };
    let roads = b.living.railroads.iter().zip(&b.roads).filter(|(r, _)| r.on == look);
    let strips = b.living.strips.iter().zip(&b.strips).filter(|(s, _)| s.on == look);
    for ground in roads.clone().map(|(_, m)| &m.laid).chain(strips.clone().map(|(_, l)| l)).filter(|l| !l.piece.0.is_empty()) {
        for (i, (t, names)) in tracks.stretches.iter().zip(names).enumerate() {
            for (from, to, bends) in laid(ground, t, names) {
                let Some(m) = tracks.at(i, 0.5 * (from + to)).filter(|m| m.at.distance(eye) < 14.0) else { continue };
                let (which, long) = if bends { &ground.bend } else { &ground.piece };
                for mesh in which.clone().filter_map(|n| b.mesh(n, m.at.distance(eye))) {
                    add(&b.meshes[mesh], way(m.at - eye), looks(way(m.up), way(m.ahead)), Vec3::new(1.0, 1.0, (to - from) as f32 / long));
                }
            }
        }
    }
    let things: Vec<&String> = b.living.things.keys().collect();
    for (s, _) in strips {
        for p in standing(s, &things, tracks, names, eye).iter().chain(&going(s, &things, tracks, Uses::Show, now_s, eye)).filter(|p| p.there > 0.5 && p.on.at.distance(eye) < 14.0) {
            let (at, turn, size) = (way(p.on.at - eye), looks(way(p.on.up), way(p.on.ahead)), Vec3::new(p.size, p.size, p.size * p.long));
            for n in b.things[p.thing].clone() {
                let (moved, turned) = b.parts[n].moves.by_itself(p, now_s);
                let Some(mesh) = b.mesh(n, p.on.at.distance(eye)) else { continue };
                add(&b.meshes[mesh], at + turn * (moved * size), turn * turned, size);
            }
        }
    }
    for (r, made) in roads {
        let run_m = now_s * r.show.speed;
        for c in riding(r, made, r.show, tracks, run_m).iter().filter(|c| c.on.at.distance(eye) < 14.0 && c.there > 0.5) {
            let (at, turn) = (way(c.on.at + c.on.up * f64::from(r.rails_m * r.scale) - eye), looks(way(c.on.up), way(c.on.ahead)));
            for n in made.cars[c.car].clone() {
                let (moved, turned) = b.parts[n].moves.stands(run_m as f32);
                let Some(mesh) = b.mesh(n, c.on.at.distance(eye)) else { continue };
                add(&b.meshes[mesh], at + turn * moved, turn * turned, Vec3::ONE);
            }
            // As data/effects/little_steam.ron has them, less their swirls.
            for k in (0..34).filter(|_| c.first) {
                let d = |n: u32| crate::engine::street_grass::dice([k, 7, c.train, 0], n);
                let (age, life) = ((k as f32 + d(0)) / 22.0, 1.1 + 0.9 * d(1));
                if age < life {
                    let t = age / life;
                    let rises = (0.16 + 0.10 * d(2)) * (1.0 - (-1.2 * age).exp()) / 1.2 + 0.015 * age * age;
                    let aside = Vec3::new(d(3) - 0.5, d(4) - 0.5, d(5) - 0.5) * 0.09 * age;
                    puffs.push((at + turn * Vec3::new(0.0, 0.12 + rises, 0.088 - r.show.speed as f32 * age) + aside, 0.5 * (0.014 + 0.106 * t), 0.75 * (1.0 - t).powf(1.4)));
                }
            }
        }
    }
}

/// The faces and puffs over the ground's own picture, four looks a pixel.
fn painted(b: &Built, scene: &Scene, ground: &[[f32; 4]], how: &[[f32; 4]; 3], (w, h): (u32, u32)) -> Vec<[f32; 4]> {
    let (turn, down) = (how[0][0], how[0][1]);
    // The eye's own axes, as `way` in the ground's shader has them: ahead, to the right, up.
    let flat = Vec3::new(turn.cos(), 0.0, turn.sin());
    let (ahead, right, up) = (flat * down.cos() - Vec3::Y * down.sin(), Vec3::new(-turn.sin(), 0.0, turn.cos()), flat * down.sin() + Vec3::Y * down.cos());
    let (sw, sh) = (w as usize * 2, h as usize * 2);
    let on = |p: Vec3| {
        let z = p.dot(ahead);
        let k = 0.785 * sh as f32 / z;
        (Vec3::new(p.dot(right) * k + sw as f32 * 0.5, sh as f32 * 0.5 - p.dot(up) * k, z), z > 0.02)
    };
    let sun = Vec3::new(0.5, 1.0, 0.4).normalize();
    let bright = how[1][2];
    let mut near = vec![f32::MAX; sw * sh];
    let mut seen: Vec<Vec3> = (0..sw * sh).map(|i| Vec3::from_slice(&ground[(i / sw / 2) * w as usize + (i % sw) / 2][..3])).collect();
    let mut shade = vec![false; sw * sh];
    // Every spot of a triangle on the picture: its place there and its shares of the corners.
    let fill = |c: [Vec3; 3], put: &mut dyn FnMut(usize, [f32; 3], f32)| {
        let area = (c[1] - c[0]).truncate().perp_dot((c[2] - c[0]).truncate());
        if area.abs() < 1.0e-6 {
            return;
        }
        let (lo, hi) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
        for y in (lo.y.max(0.0) as usize)..=(hi.y.min(sh as f32 - 1.0).max(0.0) as usize) {
            for x in (lo.x.max(0.0) as usize)..=(hi.x.min(sw as f32 - 1.0).max(0.0) as usize) {
                let p = glam::Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let share = |i: usize| (c[(i + 2) % 3].truncate() - c[(i + 1) % 3].truncate()).perp_dot(p - c[(i + 1) % 3].truncate()) / area;
                let s = [share(0), share(1), share(2)];
                if s.iter().all(|s| *s >= 0.0) {
                    // Shares in space, not on the picture.
                    let over = [s[0] / c[0].z, s[1] / c[1].z, s[2] / c[2].z];
                    let z = 1.0 / (over[0] + over[1] + over[2]);
                    put(y * sw + x, over.map(|o| o * z), z);
                }
            }
        }
    };
    // Its shadow on the ground, by day: only of what stands on it. The game's own copies cast none, and glass overhead throws its color.
    let low = -how[0][2];
    for (c, ..) in scene.faces.iter().filter(|(c, ..)| c[0].y < low + 2.5) {
        let c = c.map(|p| on(p - sun * ((p.y - low) / sun.y)));
        if c.iter().all(|c| c.1) {
            fill(c.map(|c| c.0), &mut |i, _, _| shade[i] = true);
        }
    }
    let stones = light::units(6.0, [1.0; 3]);
    for (i, s) in seen.iter_mut().enumerate() {
        if shade[i] {
            *s *= if bright > stones { 0.35 } else { 0.8 };
        }
    }
    // What a way out into the open shows: sky above, the street below.
    let open = |d: Vec3| {
        let t = (d.y * 4.0).clamp(-1.0, 1.0) * 0.5 + 0.5;
        Vec3::new(0.30, 0.27, 0.22).lerp(Vec3::new(0.55, 0.68, 0.90) * (0.75 + 0.5 * d.y.max(0.0)), t) * bright * 0.9 + Vec3::new(0.35, 0.5, 0.6) * stones * (1.0 - t)
    };
    for (c, n, of, dye) in &scene.faces {
        let q = c.map(on);
        if q.iter().any(|q| !q.1) || (c[1] - c[0]).cross(c[2] - c[0]).dot(c[0]) > 0.0 {
            continue;
        }
        let f = b.finishes[*of];
        let color = Vec3::from(f.color) * Vec3::from(*dye);
        let sends = color * light::units(f.shines(if bright > stones { 0.0 } else { 1.0 }), [1.0; 3]) ;
        fill(q.map(|q| q.0), &mut |i, s, z| {
            if z >= near[i] {
                return;
            }
            near[i] = z;
            let at = c[0] * s[0] + c[1] * s[1] + c[2] * s[2];
            let n = (n[0] * s[0] + n[1] * s[1] + n[2] * s[2]).normalize_or(Vec3::Y);
            let v = -at.normalize_or(Vec3::Y);
            let (nl, nv) = (n.dot(sun).max(0.0), n.dot(v).max(0.05));
            let half = (sun + v).normalize();
            let a2 = f.rough.max(0.12).powi(4);
            let lobe = n.dot(half).max(0.0).powi(2) * (a2 - 1.0) + 1.0;
            let back = Vec3::splat(0.04).lerp(color, f.metal);
            let grazing = back + (Vec3::ONE - back) * (1.0 - nv).powi(5) * (1.0 - f.rough);
            let mirrors = open((n * 2.0 * n.dot(v) - v).normalize_or(n)).lerp(open(n), f.rough);
            seen[i] = color * (1.0 - f.metal) * (Vec3::splat(nl * 1.19 * bright) + open(n) * 0.5) + grazing * mirrors + back * (a2 / (lobe * lobe) * nl * 0.3 * bright).min(20.0 * bright) + sends;
        });
    }
    // The puffs, the farthest first: round and lit from above.
    let mut puffs: Vec<_> = scene.puffs.iter().map(|p| (on(p.0), p.1, p.2)).filter(|p| p.0 .1).collect();
    puffs.sort_by(|a, b| b.0 .0.z.total_cmp(&a.0 .0.z));
    for ((c, _), wide, thick) in puffs {
        let k = wide * 0.785 * sh as f32 / c.z;
        for y in ((c.y - k).max(0.0) as usize)..((c.y + k).clamp(0.0, sh as f32) as usize) {
            for x in ((c.x - k).max(0.0) as usize)..((c.x + k).clamp(0.0, sw as f32) as usize) {
                let d = glam::Vec2::new(x as f32 + 0.5 - c.x, c.y - y as f32 - 0.5) / k;
                let r2 = d.length_squared();
                if r2 >= 1.0 || near[y * sw + x] < c.z {
                    continue;
                }
                let cover = thick * (1.0 - r2).powf(1.2);
                let lit = Vec3::new(0.95, 0.95, 0.97) * ((0.62 + 0.38 * d.y) * bright * 1.1 + (0.5 - 0.3 * d.y) * stones * 0.5);
                seen[y * sw + x] = seen[y * sw + x].lerp(lit, cover);
            }
        }
    }
    (0..(w * h) as usize)
        .map(|i| {
            let (x, y) = (i % w as usize * 2, i / w as usize * 2);
            let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| seen[(y + b) * sw + x + a]);
            ((four[0] + four[1] + four[2] + four[3]) * 0.25).extend(1.0).to_array()
        })
        .collect()
}

/// The steam stays over the street: an engine that stands still on a ring that turns lets it go at the same place aboard, whichever way
/// the ring has turned meanwhile, and up and ahead are the ship's own.
#[test]
fn living_lines_steam_is_let_go_in_the_ships_own_frame() {
    let stands = Vec3::new(14.0, 0.1, -1.5);
    let seen_from = |turned: f32, off: Vec3| {
        let home = humanity_ship::home_frame::HomeFrame { rot: Quat::from_rotation_x(turned), ..humanity_ship::home_frame::HomeFrame::at(off) };
        aboard(&home, home.to_render(stands), home.rot * Vec3::Y, home.rot * Vec3::X)
    };
    let (one, two) = (seen_from(0.0, Vec3::ZERO), seen_from(0.3, Vec3::new(0.0, 250.0, -130.0)));
    let apart = one.at.distance(two.at);
    assert!(apart < 0.001, "after the turn it is let go {apart} m away");
    assert!(one.at.distance(stands) < 0.001 && two.up.distance(Vec3::Y) < 1e-4 && two.along.distance(Vec3::X) < 1e-4, "{:?} {:?}", two.up, two.along);
    assert_eq!(two.space, crate::renderer::particles::Space::Home);
}
