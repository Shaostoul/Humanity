//! Tests of where a home's house is (indoors.rs), on the shipped homes.
use super::*;

fn homes() -> impl Iterator<Item = (&'static str, &'static HomeDesign)> {
    HomeDesign::shipped().filter(|(_, d)| d.kind == crate::ring_plots::PLOT_KIND)
}

/// EVERY ROOM OF EVERY SHIPPED HOME IS THE HOUSE, its greenhouses, its hens' run and a court with the house round it too, AND ITS GARDEN
/// IS NOT, by what each design says its ground is; the same with the home turned half round.
#[test]
fn rooms_are_indoors_and_gardens_are_not() {
    let (mut rooms, mut gardens) = (0, 0);
    for (id, design) in homes() {
        let turned = design.body.half_turned();
        for body in [&design.body, &turned] {
            let house = Indoors::of(body);
            assert!(!house.boxes().is_empty() && house.boxes().len() <= MOST_BOXES, "{id}: in {} boxes", house.boxes().len());
            for zone in body.zones.iter().filter(|z| z.origin.1 == 0.0 && z.room_type.is_some()) {
                let garden = zone.room_type.as_deref() == Some("garden") && zone.id != "room-court";
                // Its middle and, half a metre in from them, its corners.
                let (x0, z0, w, d) = (zone.origin.0, zone.origin.2, zone.size.0, zone.size.2);
                let mut spots = vec![(x0 + w * 0.5, z0 + d * 0.5)];
                if garden {
                    spots.extend([(x0 + 1.0, z0 + 1.0), (x0 + w - 1.0, z0 + 1.0), (x0 + 1.0, z0 + d - 1.0), (x0 + w - 1.0, z0 + d - 1.0)]);
                }
                for (x, z) in spots {
                    assert_eq!(house.holds(x, z), !garden, "{id}: ({x}, {z}) in {} ({})", zone.id, zone.label);
                    assert_eq!(house.off(x, z) == 0.0, !garden, "{id}: how far off");
                }
                if garden { gardens += 1 } else { rooms += 1 }
            }
        }
    }
    assert!(rooms >= 2 * 5 * 8 && gardens >= 2 * 5, "{rooms} rooms and {gardens} gardens");
}

/// EVERY HOME IS ENTERED BY A DOOR and every door into it says which way the house is; its garden gate leads from garden to garden. What a
/// passer-by meets there hangs on no lock and has no panel to press.
#[test]
fn a_passer_by_meets_the_doors_into_a_house_and_its_gates() {
    let mut gates = 0;
    for (id, design) in homes() {
        for (body, turned) in [(design.body.clone(), false), (design.body.half_turned(), true)] {
            let house = ShippedHouse::on(id, turned).expect("a shipped design");
            assert_eq!(house.indoors, Indoors::of(&body), "{id}: as it stands");
            let ways: Vec<_> = house.doors.iter().filter(|p| p.into.is_some()).collect();
            assert!(!ways.is_empty(), "{id}: no door leads into it");
            for p in &ways {
                let way = p.into.expect("a way in");
                let (inside, outside) = (p.center + way * BESIDE_M, p.center - way * BESIDE_M);
                assert!(house.indoors.holds(inside.x, inside.z) && !house.indoors.holds(outside.x, outside.z), "{id}: the door at {:?}", p.center);
                // Who stands before it does not open it; who is in the doorway or behind it does.
                assert!(!p.comes_through(p.center - way) && p.comes_through(p.center) && p.comes_through(inside), "{id}: whom it opens to");
            }
            assert!(house.doors.iter().all(|p| !p.is_window && p.auto_open && p.locks.is_empty() && !p.locked && !p.control_panel), "{id}");
            gates += house.doors.iter().filter(|p| p.into.is_none()).count();
        }
    }
    assert!(gates > 0, "no garden gate in any of them");
}

/// A plot of 20 by 20 m with a house of 6 by 6 m in it and `walls` more, its edge open over what is `fence_m` high, or walled.
fn plot_with(walls: &str, fence_m: Option<f32>) -> HomeStructure {
    let corners = [(0, 0), (20, 0), (20, 20), (0, 20)];
    let fence = |h: f32| (0..4).map(|i| format!("(a: {:?}, b: {:?}, height: {h:?}),", corners[i], corners[(i + 1) % 4])).collect::<String>();
    let text = format!(
        "(width: 20, depth: 20, height: 4, open_shell: [{}], walls: [
            (a: (7, 7), b: (13, 7), openings: [(kind: Door, at: 2.5, width: 1, height: 2.1)]), (a: (13, 7), b: (13, 13)), (a: (13, 13), b: (7, 13)), (a: (7, 13), b: (7, 7)),
            {walls}
        ])",
        fence_m.map(fence).unwrap_or_default()
    );
    ron::from_str(&text).expect("a home")
}

/// A WALL IN THE GARDEN IS NO HOUSE, a low fence round the plot keeps nobody's garden a room, and a plot walled all round is one house to
/// its edge.
#[test]
fn a_garden_wall_is_no_house_and_a_walled_plot_is_one() {
    for fence in [0.0, 0.1, 1.2] {
        let house = Indoors::of(&plot_with("(a: (2, 3), b: (9, 3))", Some(fence)));
        assert!(house.holds(10.0, 10.0) && house.holds_well(8.0, 8.0, 0.5), "the room");
        assert!(!house.holds_well(7.2, 10.0, 0.5), "its wall is not half a metre in");
        for (x, z) in [(1.0, 1.0), (5.0, 3.0), (5.0, 2.0), (19.0, 19.0), (10.0, 5.5)] {
            assert!(!house.holds(x, z), "({x}, {z}) is garden, its fence {fence} m");
        }
        assert!((house.off(10.0, 4.0) - 2.75).abs() < 0.3, "{}", house.off(10.0, 4.0));
    }
    let walled = Indoors::of(&plot_with("", None));
    assert!([(1.0, 1.0), (10.0, 10.0), (19.0, 19.0)].into_iter().all(|(x, z)| walled.holds(x, z)), "nobody gets in from its edge");
}

/// What an owner's app says is taken only when it is a house on that plot.
#[test]
fn a_house_that_is_none_is_not_read() {
    let good = Indoors::of(&plot_with("", Some(0.1)));
    assert_eq!(Indoors::read(good.boxes(), (20.0, 20.0)), Some(good));
    assert_eq!(Indoors::read(&[], (20.0, 20.0)), Some(Indoors::default()), "a plot with no house is all garden");
    let bad: [(&[[f32; 4]], &str); 5] = [
        (&[[1.0, 1.0, 21.0, 5.0]], "over the edge"),
        (&[[-1.0, 1.0, 5.0, 5.0]], "under it"),
        (&[[5.0, 1.0, 1.0, 5.0]], "inside out"),
        (&[[f32::NAN, 1.0, 5.0, 5.0]], "no number"),
        (&[[1.0, 1.0, f32::INFINITY, 5.0]], "without end"),
    ];
    for (boxes, why) in bad {
        assert_eq!(Indoors::read(boxes, (20.0, 20.0)), None, "{why}");
    }
    assert_eq!(Indoors::read(&vec![[1.0, 1.0, 2.0, 2.0]; MOST_BOXES + 1], (20.0, 20.0)), None, "too many");
}
