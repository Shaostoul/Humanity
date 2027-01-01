//! Which pieces of the lowest floor are drawn from where.

use super::*;

fn low() -> Arc<Lowest> {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    humanity_ship::ring_plots::world_ship(&data).expect("the world ship").lowest.expect("its lowest floor")
}

/// IN HOME 1'S HALL THE HALL IS DRAWN AS FAR AS IT CAN BE SEEN, the strips beside it through their doors, and nothing past them;
/// under an avenue the lane is seen through them all. Nearest first, and nothing twice.
#[test]
fn the_halls_in_sight_are_the_ones_the_eye_can_see() {
    let low = low();
    let at = |x: f32, z: f32| in_sight(&low, Vec3::new(x, low.y as f32 + 1.7, z));
    let hall = at(0.0, 90.0);
    assert_eq!(hall[0], (Space::Hall(16), 0), "the piece the eye is in comes first");
    assert_eq!(hall.len(), 5 + 2 * 3, "{hall:?}");
    assert!(hall.contains(&(Space::Strip(15), 0)) && hall.contains(&(Space::Strip(16), 1)) && !hall.contains(&(Space::Hall(17), 0)));
    let yard = at(28.0, 60.0);
    assert!(yard[0] == (Space::Strip(16), 0) && yard.contains(&(Space::Hall(16), 0)) && yard.contains(&(Space::Hall(17), 0)), "{yard:?}");
    // In the lane under the first avenue: its plate is block 1's, home 1's cells are block 0's.
    let lane = at(10.0, 223.0);
    assert!((-3..=3).all(|k: i64| [0, 1].iter().all(|b| lane.contains(&(Space::Hall((16 + k) as usize), *b)))), "{lane:?}");
    let mut once = lane.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), lane.len(), "a piece is drawn twice");
    // At the ring's first hall there is nothing before it, and outside the ring nothing at all.
    let first = at(low.halls[0][0] as f32 + 1.0, 90.0);
    assert_eq!(first.len(), 5 + 3, "{first:?}");
    assert!(at(low.halls[0][0] as f32 - 5.0, 90.0).is_empty());
}
