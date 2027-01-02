//! A simpler figure is drawn once its lists are there, and until then the one before serves. (How much simpler the shipped bodies get:
//! engine/people_pose_tests.rs.)

use super::*;

/// A region without a list of its own for a figure is drawn as the one before it, and whole where there is none; a cleared wardrobe leaves the
/// body's own, and what was asked for before it was cleared comes too late.
/// Seen red on 2027-01-02: with nothing put in the place of a list that is not there yet.
#[test]
fn a_region_is_drawn_whole_until_its_simpler_lists_are_there() {
    let mut s = Simpler::new(100, 200, 1);
    let cloth = skin_wardrobe::WARDROBE_REGION;
    assert_eq!(s.range(0, 2), None, "nothing is there yet");
    s.ranges.insert(0, [Some((100, 30)), None]);
    s.ranges.insert(cloth, [None, Some((130, 12))]);
    (s.room[1], s.own) = (142, 130);
    assert_eq!([0, 1, 2].map(|level| s.range(0, level)), [None, Some((100, 30)), Some((100, 30))]);
    assert_eq!([0, 1, 2].map(|level| s.range(cloth, level)), [None, None, Some((130, 12))]);
    assert_eq!((s.round_of(0), s.round_of(cloth)), (1, 1));
    s.wardrobe_cleared(7);
    assert_eq!((s.range(0, 1), s.range(cloth, 2), s.room[1]), (Some((100, 30)), None, 130));
    assert_eq!((s.round_of(0), s.round_of(cloth)), (1, 7), "only the clothes' lists are asked for again");
}
