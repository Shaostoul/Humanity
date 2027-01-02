//! The town's people as the app shows them (engine/town_life.rs). That they are the same on every
//! computer, stand in nobody and nothing and are never sent has its tests beside the planner
//! (crates/humanity-ship/src/town_life/tests.rs).

use super::*;
use humanity_ship::town_life::plan::BLOCK_S;

/// What is asked of the thread for the world's ship at `hour` of its third day, for the fewest people.
fn job(hour: f64, afresh: bool) -> Job {
    let ship = humanity_ship::ring_plots::world_ship(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the world ship");
    let day = told().day.expect("data/crowd/town_day.ron reads");
    let site = sites(&ship, &day).into_iter().next().expect("the ship has a town centre");
    let parts = Parts::of(&ship, &day, &site, std::iter::empty()).expect("the town centre's parts");
    let what = What { site, ship: (1, 1), day: 1, groups: 1, rhythm: Rhythm { rate: 1.0, day_s: 86_400.0, ahead_h: 0.0 }, block: block_of((48.0 + hour) * 3600.0) };
    Job { what, day, parts, afresh, stop: Arc::default() }
}

/// The thread's answer to that.
fn answered(town: &mut Option<Town>, hour: f64, afresh: bool) -> (Arc<TownDay>, Answer) {
    let job = job(hour, afresh);
    (job.day.clone(), answer(town, job, &mut |_| ()).expect("nobody stops it"))
}

/// PEOPLE NOBODY NEEDS ARE NOT WORKED OUT TO THE END (2026-12-31: the world came up at midnight, was told it was evening, and the square
/// stayed empty till everybody of the midnight was worked out as well). The thread stops for another hour, another
/// square and another clock; the next half hour, a new chair or more people it finishes first, or a house being built would keep them from ever coming.
#[test]
fn a_plan_nobody_needs_is_stopped() {
    let asked = job(0.25, false);
    let now = asked.what.clone();
    assert!(now.served_by(&now) && What { block: now.block + 1, ..now.clone() }.served_by(&now));
    assert!(What { ship: (7, 7), groups: 3, ..now.clone() }.served_by(&now));
    let evening = What { block: now.block + 40, ..now.clone() };
    let others = [evening.clone(), What { block: now.block - 1, ..now.clone() }, What { day: 2, ..now.clone() }, What { rhythm: Rhythm { rate: 72.0, ..now.rhythm }, ..now.clone() }];
    assert!(others.iter().all(|o| !o.served_by(&now)));

    let mut life = TownLife::default();
    life.ask(asked);
    life.keep_at_it(Some(&now));
    let stopped = |l: &TownLife| l.worker.as_ref().and_then(|w| w.at_it.as_ref()).is_none_or(|a| a.1.load(Ordering::Relaxed));
    assert!(!stopped(&life), "what is wanted goes on");
    life.keep_at_it(Some(&evening));
    assert!(stopped(&life));
    while life.worker.as_ref().is_some_and(|w| w.at_it.is_some()) {
        life.hear();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(life.shown.is_none() && life.worker.is_some(), "the thread is there for the evening, and nobody of the midnight came");
}

/// THE FIRST SHOW BEFORE THE OTHERS ARE WORKED OUT (until 2027-01-01 nobody did): each group's people are told of as soon as they are
/// known, and they are the same people at the same places as when all of them are. Fewer never take the place of more.
#[test]
fn the_first_people_show_before_the_others_are_worked_out() {
    let mut asked = job(2.6, false);
    asked.what.groups = asked.day.groups_of("busy");
    let (groups, from, mut told) = (asked.what.groups, asked.what.block as f64 * BLOCK_S, Vec::new());
    let all = answer(&mut None, asked, &mut |some| told.push(some)).expect("nobody stops it");
    assert!(all.whole && groups > 1);
    assert_eq!(told.iter().map(|a| (a.what.groups, a.whole)).collect::<Vec<_>>(), (1..=groups).map(|g| (g, false)).collect::<Vec<_>>());
    let about = |a: &Answer| people_at(&a.blocks, from).iter().map(|p| (p.id, p.feet)).collect::<Vec<_>>();
    let everybody = about(&all);
    for some in &told {
        let some = about(some);
        assert!(!some.is_empty() && some.iter().all(|p| everybody.contains(p)), "{some:?} of {everybody:?}");
    }

    assert!(told[0].adds_to(None) && told[1].adds_to(Some(&told[0])) && all.adds_to(told.last()));
    assert!(!told[0].adds_to(Some(&all)), "nobody goes when it is asked again");
    told[0].what.block += 1;
    assert!(!told[0].adds_to(Some(&all)), "nor at the next half hour");
    told[0].what.block += 20;
    assert!(told[0].adds_to(Some(&all)), "another time's people are no use");
}

/// The clock: the game's own, put right by a little more or less speed when a server's word moves it a
/// little and at once when it moves it far; still while the game's clock is still; and no clock at all
/// while a night is slept through.
/// Seen red with JUMP_S at 0 ("they jumped 1.017 s in a frame").
#[test]
fn the_people_s_clock_is_put_right_without_a_jump() {
    let mut c = Clock::default();
    let dt = 1.0 / 60.0;
    let mut game = 72_000.0;
    let mut t = c.advance(game, 72.0, 86_400.0, -8.0, dt).expect("people are about").1;
    assert_eq!(t, 1000.0, "a clock 72 times as fast as life: 1,000 real seconds");
    for k in 0..60 * 40 {
        game += 72.0 * dt;
        // A server's word a second ahead of us after ten seconds.
        if k == 600 {
            game += 72.0;
        }
        let now = c.advance(game, 72.0, 86_400.0, -8.0, dt).expect("people are about").1;
        assert!(now > t && now - t < dt * 1.06, "they jumped {:.3} s in a frame", now - t);
        t = now;
    }
    assert!((t - game / 72.0).abs() < 1e-6, "put right in 40 seconds: {t} for {}", game / 72.0);
    game += 72.0 * 3600.0;
    assert_eq!(c.advance(game, 72.0, 86_400.0, -8.0, dt).map(|n| n.1), Some(game / 72.0), "another hour of the day comes at once");
    // Held still by a rig or the F11 panel (rate 0), or stopped with the game (the rate stays).
    let held = c.advance(game, 0.0, 86_400.0, -8.0, dt).expect("they stand");
    assert_eq!((held.0.rate, held.1), (72.0, game / 72.0));
    for _ in 0..600 {
        t = c.advance(game, 72.0, 86_400.0, -8.0, dt).expect("they stand").1;
    }
    assert!((t - game / 72.0).abs() < STILL_S + 2.0 * dt, "nobody walks on in a stopped game: {:.2} s", t - game / 72.0);
    assert_eq!(c.advance(game, 7200.0, 86_400.0, -8.0, dt), None, "a night slept through");
}

/// The square shown is the player's own when they are by one, whatever a camera shows; else the camera's.
/// Seen red with the farthest in reach taken ("the one they stand on, not the one 75 m off").
#[test]
fn the_square_shown_is_the_nearest_to_the_first_eye_by_one() {
    let square = humanity_ship::crowd_nav::FloorRect { min: (30.0, 0.0), max: (60.0, 50.0) };
    let at = |id: &str, x: f32| Site { id: id.into(), corner: Vec3::new(x, 10.0, 0.0), square, doors: Vec::new() };
    // The first two are both in sight of somebody on the first.
    let squares = [at("c", 90.0), at("a", 0.0), at("b", 1000.0)];
    let name = |eyes: &[Vec3]| choose(&squares, eyes, 130.0).map(|s| s.id.as_str());
    let (by_a, by_b, home) = (Vec3::new(45.0, 11.7, 25.0), Vec3::new(1100.0, 11.7, 25.0), Vec3::new(500.0, 11.7, 25.0));
    assert_eq!(name(&[by_a, by_b]), Some("a"), "the one they stand on, not the one 75 m off");
    assert_eq!(name(&[by_b, by_a]), Some("b"), "40 m outside it");
    assert_eq!(name(&[home, by_b]), Some("b"), "a screen at home shows the camera's");
    assert_eq!(name(&[home]), None);
    assert_eq!(name(&[]), None);
    assert!(squares[1].off(by_a - Vec3::Y * 1.7) < 0.001, "on the square");
}

/// What the thread answers is what the planner works out, and working it out afresh changes nothing (the
/// Dev page's switch). The people are put into the ship's own metres, only those in sight are kept, only
/// those by its edge or by a door on it open doors, and only a near one shows a name, with what brings them.
/// Seen red with `everybody` leaving the corner out ("over the floor of the town centre: 0 of 18").
#[test]
fn the_people_shown_are_the_people_worked_out() {
    let mut town = None;
    let (day, a) = answered(&mut town, 12.25, false);
    let (_, again) = answered(&mut town, 12.25, true);
    assert!(!a.blocks.is_empty() && a.blocks == again.blocks, "worked out afresh they are the same");
    let t = (48.0 + 12.4) * 3600.0;
    assert_eq!(block_of(t), a.what.block, "in the half hour {BLOCK_S} s long that was asked for");
    let site = a.what.site.clone();
    let middle = site.corner + Vec3::new((site.square.min.0 + site.square.max.0) * 0.5, 1.7, (site.square.min.1 + site.square.max.1) * 0.5);
    let all = everybody(&a, &day, t, &[middle]);
    assert_eq!(all.len(), people_at(&a.blocks, t).len(), "all are in sight of the middle");
    assert!(all.len() >= 6, "lunch time: {}", all.len());
    let on = all.iter().filter(|p| site.square.contains(p.feet.x - site.corner.x, p.feet.z - site.corner.z) && (p.feet.y - site.corner.y).abs() < 0.1).count();
    assert!(on * 2 > all.len(), "over the floor of the town centre: {on} of {}", all.len());
    assert!(everybody(&a, &day, t, &[middle + Vec3::X * 1000.0]).is_empty(), "nobody is drawn a kilometre off");

    let life = TownLife { here: all.clone(), shown: Some(a), ..Default::default() };
    for (feet, _) in life.at_the_doors() {
        let (p, s) = (feet - site.corner, site.square);
        let in_by = (p.x - s.min.0).min(s.max.0 - p.x).min(p.z - s.min.1).min(s.max.1 - p.z);
        let by_one = site.doors.iter().any(|d| (d.x - p.x).hypot(d.z - p.z) <= AT_THE_EDGE_M);
        assert!(in_by <= AT_THE_EDGE_M || by_one, "nobody opens a door from the middle: {in_by}");
    }
    let one = all[0];
    let labels = life.labels(one.feet + Vec3::Y * 1.7, HomeFrame::at(Vec3::ZERO));
    let near = all.iter().filter(|p| p.feet.distance(one.feet + Vec3::Y * 1.7) <= day.named_within_m).count();
    assert_eq!(labels.len(), near, "a name for each near one");
    let label = labels.iter().find(|l| (l.pos.x - one.feet.x).hypot(l.pos.z - one.feet.z) < 0.01).expect("theirs");
    assert!(label.name.contains(' ') && label.pos.y > one.feet.y + 1.6, "{} over their head", label.name);
    let Brings::Errand(errand) = one.brings else { panic!("the square's people come on errands") };
    assert!(!label.activity.is_empty() && label.activity != day.errands[errand].id, "in words: {}", label.activity);
}

/// NOBODY WALKS THROUGH THE SHUT DOOR OF THE STATION'S GLASS HEAD, which stands in the middle of the square: whoever comes within
/// its reach opens it. Until 2027-01-01 only those by the square's edge opened a door.
#[test]
fn whoever_comes_to_the_station_s_door_opens_it() {
    let (day, a) = answered(&mut None, 12.25, false);
    let site = a.what.site.clone();
    assert!(!site.doors.is_empty(), "the station's glass head stands on the square");
    let eye = site.corner + site.doors[0];
    let mut met = 0;
    for s in 0..900 {
        for p in everybody(&a, &day, a.what.block as f64 * BLOCK_S + f64::from(s), &[eye]) {
            let at = p.feet - site.corner;
            if at.y.abs() < 1.0 && site.doors.iter().any(|d| (d.x - at.x).hypot(d.z - at.z) < 2.6) {
                assert!(p.by_a_door, "{} at {at:?}", p.id);
                met += 1;
            }
        }
    }
    assert!(met > 20, "people come up from the station at lunch: {met}");
}

/// THE PEOPLE ON THE TOWN HALL'S ROOF sit on the benches that stand there and have their hands in the leaves. Whoever sits
/// stands before a seat of the ship's furniture, their back to it; the act goes in, holds and comes out again inside the stop,
/// their feet beginning and ending where they walked to; and only those on the ground open doors.
#[test]
fn the_people_on_a_planted_roof_sit_on_its_benches_and_tend_its_beds() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ship = humanity_ship::ring_plots::world_ship(&data).expect("the world ship");
    let rows = humanity_ship::machines::MachineHome::load_file(&data.join("machines/ship.ron")).expect("data/machines/ship.ron parses");
    let pieces = rows.placements(&HashMap::new(), Some(&ship.zone_rects()));
    let types = rows.instance_types();
    let lib = crate::engine::animation::read_library(&data).expect("the shipped character data reads");
    let day = told().day.expect("data/crowd/town_day.ron reads");
    let site = sites(&ship, &day).into_iter().next().expect("the ship has a town centre");
    let mut life = TownLife::default();
    // The seats, found as the app finds them: the nearest of the ship's own.
    for (round, r) in day.elsewhere.rounds.iter().enumerate() {
        let mut feet = Vec3::ZERO;
        for (leg, l) in r.way.iter().enumerate() {
            match l {
                Leg::To(x, y, z) => feet = site.corner + Vec3::new(*x, *y, *z),
                Leg::Sit { seat, look, .. } => {
                    let anchor = lib.anchors.index(seat).unwrap_or_else(|| panic!("no seat {seat} in interactions.ron"));
                    let def = &lib.anchors.anchors[anchor];
                    let of_it = |p: &&humanity_ship::machines::PlacedMachine| types.get(&p.id).and_then(|t| rows.catalog.get(t)).is_some_and(|m| m.anchors.contains(seat));
                    let seats = pieces.iter().filter(of_it).map(|p| Placed { anchor, origin: Vec3::from(p.pos), yaw: p.anchor_yaw_deg().to_radians(), object: ObjectRef::Shown });
                    let placed = seats.min_by(|a, b| a.approach(def).distance(feet).total_cmp(&b.approach(def).distance(feet))).expect("a seat");
                    let off = placed.approach(def).distance(feet);
                    assert!(off < 0.05, "{}: sits down {off:.2} m from the seat, at {:?}", r.id, feet - site.corner);
                    let (ahead, at) = (placed.root(def).1, feet - site.corner);
                    let to = Vec2::new(look.0 - at.x, look.1 - at.z).normalize();
                    assert!(to.dot(Vec2::new(ahead.sin(), ahead.cos())) > 0.98, "{}: turns {to:?} on a seat that faces {:.0} degrees", r.id, ahead.to_degrees());
                    life.seats.found.insert((round, leg), Some(placed));
                }
                _ => {}
            }
        }
    }
    let rhythm = Rhythm { rate: 1.0, day_s: 86_400.0, ahead_h: 0.0 };
    let over = site.corner + Vec3::new(20.0, 5.0, 27.0);
    let (mut sat, mut tended, mut idle, mut before) = (0, 0, 0, HashMap::<u32, Vec3>::new());
    for k in 0..30 * 60 * 10 {
        let t = 60.0 * 3600.0 + f64::from(k) * 0.1;
        // Only who was there the moment before can jump: a gardener goes in by one side of a door and comes out by the other.
        let mut now = HashMap::new();
        for p in on_rounds(&site, &day, rhythm, t, &[over]) {
            assert_eq!(p.by_a_door, p.feet.y - site.corner.y < 1.0, "a door is opened from the ground");
            let Brings::Round(_, stop) = p.brings else { panic!("they come on rounds") };
            let act = life.act_in(&lib, &p, 0);
            let leg = stop.and_then(|at| leg_at(&day, at));
            match (&act, leg) {
                (Some((a, ..)), Some(Leg::Sit { .. })) => sat += usize::from(a.phase == Some(Phase::Hold)),
                (Some((a, ..)), Some(Leg::Tend { .. })) => tended += usize::from(a.phase == Some(Phase::Hold)),
                (Some(_), other) => panic!("somebody acts at {other:?}"),
                (None, Some(Leg::Tend { .. })) => idle += 1,
                _ => {}
            }
            let feet = act.map_or(p.feet, |(_, feet, _)| feet);
            if let Some(was) = before.get(&p.id) {
                assert!(was.distance(feet) < 0.3, "{} jumped {:.2} m at {t:.1}", p.id, was.distance(feet));
            }
            now.insert(p.id, feet);
        }
        before = now;
    }
    // In half an hour each round comes round once at least: 26 minutes on a bench, 33 beside a bush.
    assert!(sat > 20 * 600, "{} s on a bench", sat / 10);
    assert!(tended > 12 * 600 && idle > 5 * 600, "{} s with their hands in the leaves, {} s without", tended / 10, idle / 10);
}

/// A player who stands almost on somebody has room a second later, where the ship's own metres say the
/// player is, and nobody farther off has moved.
#[test]
fn somebody_makes_way_for_a_player_where_the_player_is() {
    let (day, a) = answered(&mut None, 12.25, false);
    let ground = a.ground.clone().expect("the ground they stand on");
    let corner = a.what.site.corner;
    let middle = corner + Vec3::new(45.0, 1.7, 27.0);
    let all = everybody(&a, &day, (48.0 + 12.4) * 3600.0, &[middle]);
    let standing: Vec<usize> = (0..all.len()).filter(|&i| all[i].pace < 0.05).collect();
    let mut gave_room = 0;
    for &i in &standing {
        let player = all[i].feet + Vec3::X * 0.2;
        let (mut aside, mut here) = (Aside::default(), all.clone());
        for _ in 0..60 {
            here = all.clone();
            make_way(&mut here, &mut aside, &ground, corner, &[player], day.make_way_m, 1.0 / 60.0);
        }
        gave_room += usize::from(here[i].feet.distance(player) > 0.6);
        let far = all.iter().zip(&here).filter(|(was, _)| was.feet.distance(player) > 3.0);
        assert!(far.into_iter().all(|(was, is)| was == is), "somebody far off moved");
    }
    assert!(standing.len() >= 3 && gave_room * 4 >= standing.len() * 3, "{gave_room} of {} standing gave a player room", standing.len());
}

/// EVERY LEVEL AND EVERY ERRAND HAS ITS WORDS, and the level a new player has is one of them.
/// Seen red with a level called "crowded" added: "no words for graphics.townspeople_choice.crowded".
#[test]
fn every_level_and_errand_has_its_words() {
    let day = told().day.expect("data/crowd/town_day.ron reads");
    let levels = day.levels.iter().flat_map(|l| [format!("graphics.townspeople_choice.{}", l.id), format!("graphics.townspeople_says.{}", l.id)]);
    let doing = day.errands.iter().map(|e| &e.id).chain(day.elsewhere.rounds.iter().map(|r| &r.id));
    for key in levels.chain(doing.map(|id| format!("town_life.doing.{id}"))) {
        assert!(humanity_core::words::known(&key).is_some(), "no words for {key}");
    }
    assert!(day.levels.iter().any(|l| l.id == humanity_ship::town_life::DEFAULT_LEVEL));
    assert_eq!(crate::config::AppConfig::default().townspeople, humanity_ship::town_life::DEFAULT_LEVEL);
    assert_eq!(words_for("made_up"), "made_up", "an errand somebody wrote themselves shows its own name");
}
