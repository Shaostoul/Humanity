//! Harm by place: each row of combat-on-two-rings.md section 2, both sides of each line, and a home stays safe.

use super::*;
use crate::harm::Harm;
use crate::people_blows::{People, Rules, Stands, Strike};
use humanity_ship::at_home::Homes;
use humanity_ship::ship_structure::ShipStructure;

fn shipped() -> Places {
    Places::load(&humanity_core::storage::data_dir()).expect("data/combat/places.ron")
}

fn ship() -> ShipStructure {
    ShipStructure::ship_for_relay(&humanity_core::storage::data_dir()).expect("the shipped ship")
}

fn town_spot(ring: u8, town: u8) -> Spot {
    Spot { ring, town, street: Some(18), home: false, arena: false, in_match: false }
}

fn here(places: &Places, spot: Spot) -> HarmHere {
    harm_by_place(places, spot)
}

/// RING 1 QUIET SIDE: Towns 7, 8, 1, 2, 3. Guns put themselves away, no aliens, nobody hurt by a person.
///
/// RED 2027-01-01 with harm_by_place treating every spot as ring 2.
#[test]
fn ring_1_quiet_side_puts_guns_away_and_nobody_is_hurt() {
    let places = shipped();
    for town in [7, 8, 1, 2, 3] {
        let h = here(&places, town_spot(1, town));
        assert_eq!((h.guns, h.aliens, h.hurt, h.blast_knocks), (Guns::Away, Aliens::Never, Hurt::No, false), "town {town}");
    }
}

/// RING 1 GUNS SIDE: Towns 4, 5, 6. Guns yes, no aliens, nobody hurt by a person, a blast may knock you over.
///
/// RED 2027-01-01 with harm_by_place treating every spot as ring 2.
#[test]
fn ring_1_guns_side_fires_and_nobody_is_hurt() {
    let places = shipped();
    for town in [4, 5, 6] {
        let h = here(&places, town_spot(1, town));
        assert_eq!((h.guns, h.aliens, h.hurt, h.blast_knocks), (Guns::Yes, Aliens::Never, Hurt::No, true), "town {town}");
    }
}

/// RING 2, ALL OF IT: guns, aliens, people can be hurt.
///
/// RED 2027-01-01 with harm_by_place putting guns away on every ring.
#[test]
fn ring_2_all_of_it_guns_aliens_and_people_can_be_hurt() {
    let places = shipped();
    for town in 1..=8 {
        let h = here(&places, town_spot(2, town));
        assert_eq!((h.guns, h.aliens, h.hurt), (Guns::Yes, Aliens::Yes, Hurt::Yes), "ring 2 town {town}");
    }
}

/// THE ARENA: every weapon, inside the match only.
///
/// RED 2027-01-01 with harm_by_place treating the Arena as ring 2.
#[test]
fn the_arena_every_weapon_inside_the_match_only() {
    let places = shipped();
    let inside = here(&places, Spot::arena(true));
    assert_eq!((inside.guns, inside.aliens, inside.hurt), (Guns::Every, Aliens::Match, Hurt::Match));
    let outside = here(&places, Spot::arena(false));
    assert_eq!(outside.hurt, Hurt::No, "outside the match nobody is hurt");
    assert_eq!(outside.guns, Guns::Every);
}

/// BOTH SIDES OF EACH LINE: quiet to guns (town 3|4 and 6|7), ring 1 to ring 2, and the Arena's match.
///
/// RED 2027-01-01 with harm_by_place treating every spot as ring 2.
#[test]
fn both_sides_of_each_line_between_places() {
    let places = shipped();
    let quiet = here(&places, town_spot(1, 3));
    let guns = here(&places, town_spot(1, 4));
    assert_eq!(quiet.guns, Guns::Away);
    assert_eq!(guns.guns, Guns::Yes);
    assert_ne!(quiet.guns, guns.guns, "town 3 and town 4");

    let guns6 = here(&places, town_spot(1, 6));
    let quiet7 = here(&places, town_spot(1, 7));
    assert_eq!(guns6.guns, Guns::Yes);
    assert_eq!(quiet7.guns, Guns::Away);
    assert_ne!(guns6.guns, quiet7.guns, "town 6 and town 7");

    let ring1 = here(&places, town_spot(1, 1));
    let ring2 = here(&places, town_spot(2, 1));
    assert_eq!(ring1.hurt, Hurt::No);
    assert_eq!(ring2.hurt, Hurt::Yes);
    assert_ne!(ring1.hurt, ring2.hurt, "ring 1 and ring 2");

    assert_ne!(here(&places, Spot::arena(true)).hurt, here(&places, Spot::arena(false)).hurt, "the match line");
}

/// THE LINES ON THE SHIP: feet just on each side of a town line, mapped from the ship as it is.
///
/// RED 2027-01-01 with Spot::aboard naming every feet town 0, or harm_by_place treating every spot as ring 2.
#[test]
fn both_sides_of_each_line_on_the_ship() {
    let places = shipped();
    let ship = ship();
    let homes = Homes::of(&ship);
    let floor = ship.floor.expect("the ring's floor");
    let map = ship.rings.first().expect("ring 1's map");
    assert_eq!(map.squares.len(), 8, "eight towns a ring");

    let feet_in_town = |town: u8| {
        let col = map.squares[(town - 1) as usize].1;
        let z = floor.plate(floor.plate_of(col)).middle() as f32;
        let x = map.row_x(map.squares[(town - 1) as usize].0) as f32 + 1.0;
        glam::Vec3::new(x, 0.0, z)
    };

    for (a, b) in [(3u8, 4u8), (6, 7), (8, 1), (4, 5)] {
        let sa = Spot::aboard(&ship, &homes, feet_in_town(a));
        let sb = Spot::aboard(&ship, &homes, feet_in_town(b));
        assert_eq!((sa.ring, sa.town), (1, a), "feet in town {a}: {sa:?}");
        assert_eq!((sb.ring, sb.town), (1, b), "feet in town {b}: {sb:?}");
        let (ha, hb) = (here(&places, sa), here(&places, sb));
        if [3, 4, 6, 7].contains(&a) && [3, 4, 6, 7].contains(&b) && a != b && (a + b == 7 || a + b == 13) {
            assert_ne!(ha.guns, hb.guns, "town {a} and town {b} on the ship");
        }
    }

    // Ring 1 and ring 2: x just on the first ring, and x past its aft end.
    let mid_z = feet_in_town(1).z;
    let on_ring1 = glam::Vec3::new(((floor.ends_x[0] + floor.ends_x[1]) / 2.0) as f32, 0.0, mid_z);
    let past = glam::Vec3::new((floor.ends_x[1] + 10.0) as f32, 0.0, mid_z);
    let s1 = Spot::aboard(&ship, &homes, on_ring1);
    let s2 = Spot::aboard(&ship, &homes, past);
    assert_eq!(s1.ring, 1, "{s1:?} at {on_ring1}");
    assert_eq!(s2.ring, 2, "{s2:?} at {past}");
    assert_eq!(here(&places, s1).hurt, Hurt::No);
    assert_eq!(here(&places, s2).hurt, Hurt::Yes);
}

/// A HOME ALWAYS STAYS SAFE: on the quiet side, the guns side, ring 2, and in the Arena.
///
/// RED 2027-01-01 with harm_by_place letting a home be hurt on ring 2.
#[test]
fn a_home_always_stays_safe() {
    let places = shipped();
    for spot in [
        Spot { home: true, ..town_spot(1, 1) },
        Spot { home: true, ..town_spot(1, 5) },
        Spot { home: true, ..town_spot(2, 1) },
        Spot { home: true, arena: true, in_match: true, ring: 0, town: 0, street: None },
    ] {
        let h = here(&places, spot);
        assert_eq!(h.hurt, Hurt::No, "a home at {spot:?}");
    }

    let ship = ship();
    let homes = Homes::of(&ship);
    let plot = ship.plots.iter().find(|p| humanity_ship::ring_plots::shared_cell_plot(&p.id).is_none()).expect("a home");
    let (low, high) = plot.aabb();
    let middle = glam::Vec3::new((low.x + high.x) * 0.5, low.y, (low.z + high.z) * 0.5);
    let spot = Spot::aboard(&ship, &homes, middle);
    assert!(spot.home, "{middle} is on {}", plot.id);
    assert_eq!(here(&places, spot).hurt, Hurt::No, "a home on the ship");
}

/// THE GUNS-SIDE TOWNS ARE DATA: changing the file changes which towns fire.
///
/// RED 2027-01-01 with the towns written in code.
#[test]
fn the_guns_side_towns_are_data() {
    let text = std::fs::read_to_string(humanity_core::storage::data_dir().join(FILE)).unwrap();
    let edited = text.replace("towns: [4, 5, 6]", "towns: [5]").replace("towns: [7, 8, 1, 2, 3]", "towns: [7, 8, 1, 2, 3, 4, 6]");
    let places = Places::from_ron(edited.as_bytes()).expect("the edited file");
    assert_eq!(here(&places, town_spot(1, 5)).guns, Guns::Yes);
    assert_eq!(here(&places, town_spot(1, 4)).guns, Guns::Away, "town 4 followed the file");
    assert_eq!(here(&places, town_spot(1, 6)).guns, Guns::Away, "town 6 followed the file");
}

/// THE SERVER'S RULE OF 7.5 ASKS IT: in Combat, a blow on ring 1 takes nothing; on ring 2 it does; at a home it never does.
///
/// RED 2027-01-01 with People::hurts asking only Harm::Combat.
#[test]
fn the_server_rule_asks_whether_a_person_may_be_hurt_here() {
    let places = shipped();
    let rules = Rules::from_ron(&std::fs::read(humanity_core::storage::data_dir().join(crate::people_blows::FILE)).unwrap()).unwrap();
    let data = {
        let mut d = humanity_core::hot_reload::data_store::DataStore::new();
        let read = |f: &str| std::fs::read(humanity_core::storage::data_dir().join(f)).unwrap();
        d.insert(crate::attack_strikes::GEAR_KEY, crate::equipment::EquipmentRegistry::from_csv(&read("equipment.csv")).unwrap());
        d.insert(crate::attack_strikes::ABILITIES_KEY, crate::abilities::AbilityRegistry::from_csv(&read("abilities.csv")).unwrap());
        d
    };

    let strike = |spot_by: Spot, spot_on: Spot, harm: Harm| {
        let hurt_by = harm_by_place(&places, spot_by).hurt == Hurt::Yes;
        let hurt_on = harm_by_place(&places, spot_on).hurt == Hurt::Yes;
        let mut people = People::default();
        let at = [
            Stands { who: 1, feet: glam::Vec3::ZERO, out: false, home: spot_by.home, hurt_here: hurt_by },
            Stands { who: 2, feet: glam::Vec3::X, out: false, home: spot_on.home, hurt_here: hurt_on },
        ];
        for _ in 0..((rules.safe_s + 0.5) / 0.1).round() as usize {
            people.step(at.iter().copied(), &rules, 0.1);
        }
        people.strike(1, &Strike { whom: 2, with: None }, harm, &data, |_, _| false).unwrap().hurts
    };

    assert!(!strike(town_spot(1, 1), town_spot(1, 1), Harm::Combat), "ring 1 quiet, Combat server");
    assert!(!strike(town_spot(1, 5), town_spot(1, 5), Harm::Combat), "ring 1 guns, Combat server");
    assert!(strike(town_spot(2, 1), town_spot(2, 1), Harm::Combat), "ring 2, Combat server");
    assert!(!strike(town_spot(2, 1), town_spot(2, 1), Harm::Peaceful), "Peaceful still holds");
    let home = Spot { home: true, ..town_spot(2, 1) };
    assert!(!strike(home, home, Harm::Combat), "a home on ring 2");
}
