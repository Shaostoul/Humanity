//! The town's people as the app shows them (engine/town_life.rs). That they are the same on every
//! computer, stand in nobody and nothing and are never sent has its tests beside the planner
//! (crates/humanity-ship/src/town_life/tests.rs).

use super::*;
use humanity_ship::town_life::plan::BLOCK_S;

/// `answer` for the world's ship at `hour` of its third day, for the fewest people.
fn answered(town: &mut Option<Town>, hour: f64, afresh: bool) -> (Arc<TownDay>, Answer) {
    let ship = humanity_ship::ring_plots::world_ship(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the world ship");
    let day = told().day.expect("data/crowd/town_day.ron reads");
    let site = sites(&ship, &day).into_iter().next().expect("the ship has a town centre");
    let parts = Parts::of(&ship, &day, &site, &humanity_ship::wall_collision::ship_wall_segments(&ship), std::iter::empty()).expect("the town centre's parts");
    let what = What { site, ship: (1, 1), day: 1, groups: 1, rhythm: Rhythm { rate: 1.0, day_s: 86_400.0, ahead_h: 0.0 }, block: block_of((48.0 + hour) * 3600.0) };
    let a = answer(town, Job { what, day: day.clone(), parts, afresh });
    (day, a)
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
    let at = |id: &str, x: f32| Site { id: id.into(), corner: Vec3::new(x, 10.0, 0.0), square };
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
/// those by its edge open doors, and only a near one shows a name, with what brings them.
/// Seen red with `everybody` leaving the corner out ("over the floor of the town centre: 0 of 18").
#[test]
fn the_people_shown_are_the_people_worked_out() {
    let mut town = None;
    let (day, a) = answered(&mut town, 12.25, false);
    let (_, again) = answered(&mut town, 12.25, true);
    assert!(!a.blocks.is_empty() && a.blocks == again.blocks, "worked out afresh they are the same");
    let t = (48.0 + 12.4) * 3600.0;
    assert_eq!(block_of(t), a.what.block, "in the half hour {BLOCK_S} s long that was asked for");
    let folk = told().folk;
    let site = a.what.site.clone();
    let middle = site.corner + Vec3::new((site.square.min.0 + site.square.max.0) * 0.5, 1.7, (site.square.min.1 + site.square.max.1) * 0.5);
    let all = everybody(&a, &day, &folk, t, &[middle]);
    assert_eq!(all.len(), people_at(&a.blocks, t).len(), "all are in sight of the middle");
    assert!(all.len() >= 6, "lunch time: {}", all.len());
    let on = all.iter().filter(|p| site.square.contains(p.feet.x - site.corner.x, p.feet.z - site.corner.z) && (p.feet.y - site.corner.y).abs() < 0.1).count();
    assert!(on * 2 > all.len(), "over the floor of the town centre: {on} of {}", all.len());
    assert!(all.iter().all(|p| p.colours.is_some()));
    assert!(everybody(&a, &day, &folk, t, &[middle + Vec3::X * 1000.0]).is_empty(), "nobody is drawn a kilometre off");

    let life = TownLife { here: all.clone(), shown: Some(a), ..Default::default() };
    for (feet, _) in life.at_the_doors() {
        let (p, s) = (feet - site.corner, site.square);
        let in_by = (p.x - s.min.0).min(s.max.0 - p.x).min(p.z - s.min.1).min(s.max.1 - p.z);
        assert!(in_by <= AT_THE_EDGE_M, "nobody opens a door from the middle: {in_by}");
    }
    let one = all[0];
    let labels = life.labels(one.feet + Vec3::Y * 1.7, HomeFrame::at(Vec3::ZERO));
    let near = all.iter().filter(|p| p.feet.distance(one.feet + Vec3::Y * 1.7) <= day.named_within_m).count();
    assert_eq!(labels.len(), near, "a name for each near one");
    let label = labels.iter().find(|l| (l.pos.x - one.feet.x).hypot(l.pos.z - one.feet.z) < 0.01).expect("theirs");
    assert!(label.name.contains(' ') && label.pos.y > one.feet.y + 1.6, "{} over their head", label.name);
    assert!(!label.activity.is_empty() && label.activity != day.errands[one.errand].id, "in words: {}", label.activity);
}

/// A player who stands almost on somebody has room a second later, where the ship's own metres say the
/// player is, and nobody farther off has moved.
#[test]
fn somebody_makes_way_for_a_player_where_the_player_is() {
    let (day, a) = answered(&mut None, 12.25, false);
    let ground = a.ground.clone().expect("the ground they stand on");
    let corner = a.what.site.corner;
    let middle = corner + Vec3::new(45.0, 1.7, 27.0);
    let all = everybody(&a, &day, &told().folk, (48.0 + 12.4) * 3600.0, &[middle]);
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
    for key in levels.chain(day.errands.iter().map(|e| format!("town_life.doing.{}", e.id))) {
        assert!(humanity_core::words::known(&key).is_some(), "no words for {key}");
    }
    assert!(day.levels.iter().any(|l| l.id == humanity_ship::town_life::DEFAULT_LEVEL));
    assert_eq!(crate::config::AppConfig::default().townspeople, humanity_ship::town_life::DEFAULT_LEVEL);
    assert_eq!(words_for("made_up"), "made_up", "an errand somebody wrote themselves shows its own name");
}
