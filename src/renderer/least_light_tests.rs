use super::super::light::RoomLight;
use super::super::local_shadows::shadow_reach;
use super::*;

fn least_at(nits: f32, look: &Look) -> f32 {
    LeastLight::default().now(2.0, lux_seen_as(0.001, look.exposure_for(nits), look), false)
}

/// By day a lamp's shadows end where nobody could see them, and where its light is seen they go as far as ever.
/// Seen red 2027-01-01 with the picture's lift forgotten.
#[test]
fn a_lamps_shadows_end_sooner_by_day_and_nowhere_else() {
    let look = Look::read();
    let noon = least_at(7300.0, &look);
    assert!((24.0..=50.0).contains(&noon), "an eye used to noon misses tens of lux: {noon}");
    for (nits, place) in [(200.0, "a bright hall"), (30.0, "a lit room"), (1.0, "a street under its lamps"), (0.02, "moonlight")] {
        assert_eq!(least_at(nits, &look), 2.0, "the level's own in {place}");
    }
    // What is left out would be under a thousandth of white, and a post lamp's shadows go a third as far or less.
    let shown = noon / std::f32::consts::PI / LUX_PER_UNIT * look.exposure_for(7300.0) * look.own.dark.most;
    assert!(shown < 0.001, "what is left out is seen as {shown} of white");
    let post = RoomLight::lamp(glam::Vec3::ZERO, [1.0; 3], 4800.0, 25.0);
    let (night, day) = (shadow_reach(&post, 2.0), shadow_reach(&post, noon));
    assert!(day < night / 3.0 && day > 1.0, "{day} m by day, {night} m by night");
}

/// An eye that settles, or trembles a little, leaves every lamp's reach as it is; one that opens gets its shadows back at once.
/// Seen red 2027-01-01 with `SLACK` at 0.
#[test]
fn the_least_light_goes_in_steps_with_slack() {
    let mut l = LeastLight::default();
    let steps: std::collections::BTreeSet<u32> = (0..600).map(|k| l.now(2.0, 30.0 * (1.0 + 0.1 * (k as f32 * 0.7).sin()), true).to_bits()).collect();
    assert_eq!(steps.len(), 1, "a tenth up and down is one reach");
    let (day, hall) = (l.now(2.0, 30.0, true), l.now(2.0, 1.0, true));
    assert!(day > 16.0 && hall == 2.0, "from {day} lux to {hall} in one picture");
    // From the dark into the Sun and back, slowly: no more reaches than there are steps, whatever the number of pictures.
    let walk = |l: &mut LeastLight, up: bool| {
        let mut seen: Vec<f32> = (0..=2000).map(|k| l.now(2.0, 32f32.powf(if up { k as f32 } else { 2000.0 - k as f32 } / 2000.0) * 1.5, true)).collect();
        seen.dedup();
        seen
    };
    let (up, down) = (walk(&mut l, true), walk(&mut l, false));
    assert!(up.len() <= 11 && down.len() <= 11 && up.is_sorted(), "{up:?} {down:?}");
    // Nothing is ever left out that could be seen, and the pin and "turn off all reuse" do what they say.
    for k in 0..200 {
        let seen = 1.07f32.powi(k % 70);
        for keep in [true, false] {
            assert!(l.now(2.0, seen, keep) <= seen.max(2.0) + 1e-3, "more than the {seen} lux that are missed");
        }
    }
    l.off = true;
    assert_eq!(l.now(2.0, 1.0e6, true), 2.0);
}
