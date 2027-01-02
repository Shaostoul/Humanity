use super::*;
use std::path::PathBuf;

fn data() -> PathBuf {
    PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn long(creature: &str) -> f32 {
    if creature == "cow" { 2.4 } else { 1.4 }
}

/// THE FLOCK IS WHERE ITS BLOCK IS, whole, on the grass and inside its fences, and everybody sees the same.
#[test]
fn ship_flock_stands_on_its_block_inside_its_fences() {
    let (plan, gen, floor) = humanity_ship::ring_plots::world_plan(&data()).expect("the ship");
    let herds = ShipHerds::load(&data()).expect("the herds");
    let ring = &plan.rings[0];
    let fields = Fields::of(ring, &gen.rules);
    assert_eq!(fields.sections.len(), herds.data.sections.len());
    let herd = &herds.data.sections[0].herds[0];
    let blocks = fields.sections[0].len() as u64;
    let (along, around) = fields.cell;
    for (days, seconds) in [(0.2, 1.0e6), (4.0, 1.0e6 + 333.0), (100.5, 1.9e9)] {
        for block in herd.stands(blocks, days) {
            let cells = &fields.sections[0][block as usize];
            let corners: Vec<_> = cells.iter().map(|&(x, col)| floor.cell_corner(x, col).as_vec3()).collect();
            let middle = corners.iter().map(|c| (c.x, c.z)).fold((0.0, 0.0), |a, c| (a.0 + c.0 / corners.len() as f32, a.1 + c.1 / corners.len() as f32));
            let now = Now { days, seconds };
            let here = fields.near(&herds, &floor, now, (middle, 400.0), long);
            let on = |g: &&Grazer| corners.iter().any(|c| g.at.0 > c.x + 1.0 && g.at.0 < c.x + along - 1.0 && g.at.1 > c.z + 1.0 && g.at.1 < c.z + around - 1.0);
            let own = here.iter().filter(on).count();
            let heads = herd.animals.iter().map(|a| a.heads).sum::<f64>() / herd.flocks as f64;
            assert!(own as f64 > heads * 0.95 && own as f64 <= heads + 1.0, "{own} of {heads} on block {block}, day {days}");
            assert!(here.iter().all(|g| g.at.0 >= g.yard.0 .0 && g.at.0 <= g.yard.1 .0 && g.at.1 >= g.yard.0 .1 && g.at.1 <= g.yard.1 .1), "each in its yard");
            assert!(here.iter().filter(|g| g.creature == "goat").count() > 10, "its goats walk with the sheep");
            assert_eq!(here, fields.near(&herds, &floor, now, (middle, 400.0), long), "everybody sees the same");
            // No two of one flock in one another.
            let flock: Vec<_> = here.iter().filter(|g| g.creature != "cow").collect();
            let close = flock.iter().enumerate().flat_map(|(i, a)| flock[..i].iter().map(move |b| (a.at.0 - b.at.0).hypot(a.at.1 - b.at.1))).fold(f32::MAX, f32::min);
            assert!(close > 1.35, "two animals stand {close} m apart");
        }
    }
    // Far from every flock there is none.
    let gone = herd.stands(blocks, 0.0)[0];
    let far = fields.sections[0][((gone + blocks / 4) % blocks) as usize][0];
    let corner = floor.cell_corner(far.0, far.1).as_vec3();
    assert!(fields.near(&herds, &floor, Now { days: 0.0, seconds: 5.0 }, ((corner.x, corner.z), 200.0), long).is_empty());
}

/// AN ANIMAL GOES WHERE IT GOES ON ITS FEET: it never jumps, never slides faster than it walks, turns before it goes, grazes most of the
/// time and lifts its head now and then.
#[test]
fn ship_flock_animals_walk_from_spot_to_spot() {
    for key in [3, 4_711, 90_001] {
        let p = Patch { key, at: (4.0, 9.0), side: 5.0, long: 1.4, drift: 18.0 };
        let dt = 0.1;
        let all: Vec<Grazer> = (0..6_000).map(|k| p.stands("sheep", 1.0e6 + k as f64 * dt)).collect();
        for w in all.windows(2) {
            let went = (w[1].at.0 - w[0].at.0).hypot(w[1].at.1 - w[0].at.1);
            assert!(went <= PACE * dt as f32 + 0.02, "{key}: {went} m in {dt} s");
            assert!((w[1].low - w[0].low).abs() < 0.25 && (w[1].walks - w[0].walks).abs() < 0.6, "{key}: {w:?}");
            if went > 0.01 {
                let way = (w[1].at.0 - w[0].at.0).atan2(w[1].at.1 - w[0].at.1);
                let off = (way - w[1].yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                assert!(off.abs() < 0.1, "{key}: it walks {way} and looks {}", w[1].yaw);
                assert!(w[1].low < 0.05, "{key}: it walks with its mouth in the grass");
            }
        }
        let share = |of: &dyn Fn(&Grazer) -> bool| all.iter().filter(|g| of(g)).count() as f32 / all.len() as f32;
        assert!(share(&|g| g.low > 0.9) > 0.45, "{key}: it grazes {} of the time", share(&|g| g.low > 0.9));
        assert!(share(&|g| g.walks > 0.5) > 0.05 && share(&|g| g.turned.abs() > 0.1) > 0.01);
    }
}
