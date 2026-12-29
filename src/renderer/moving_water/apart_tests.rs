//! How falling water comes apart (assets/shaders/moving_water/21-apart.wgsl), run on the processor: a lump is one skin, its
//! holes open, and in the end it is drops; and nothing of it ever jumps.

use glam::{Vec2, Vec3};

use super::draw::APART;
use super::tests::town;
use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};

/// Lumps by their own numbers, small and large.
const LUMPS: [u32; 5] = [1, 77, 4021, 123_457, 8_388_607];

/// The file, and two functions that give back plain numbers.
fn source() -> String {
    format!(
        "{APART}
fn skin_told(spot: vec2<f32>, t: f32, grows: f32, seed: u32) -> vec4<f32> {{ let s = skin_at(spot, t, grows, seed); return vec4<f32>(s.at, s.bead); }}
"
    )
}

/// Spots all over a round skin, as evenly as can be (the sunflower's pattern).
fn spots(n: usize) -> Vec<Vec2> {
    (0..n).map(|i| Vec2::from_angle(i as f32 * 2.399_963) * ((i as f32 + 0.5) / n as f32).sqrt()).collect()
}

struct Water<'m>(Evaluator<'m>);

impl Water<'_> {
    fn at(&self, spot: Vec2, t: f32, grows: f32, lump: u32) -> Vec3 {
        let told = vec![Value::vec(&[spot.x, spot.y]), Value::F32(t), Value::F32(grows), Value::U32(lump)];
        let v = self.0.call("skin_told", told).expect("it runs").floats().expect("numbers");
        Vec3::new(v[0], v[1], v[2])
    }

    fn torn(&self, spot: Vec2, lump: u32, open: f32) -> Vec2 {
        let v = self.0.call("torn", vec![Value::vec(&[spot.x, spot.y]), Value::U32(lump), Value::F32(open)]).expect("it runs").floats().expect("numbers");
        Vec2::new(v[0], v[1])
    }
}

/// How many separate things these are, when what is closer than `near` hangs together.
fn things(all: &[Vec3], near: f32) -> usize {
    let mut left: Vec<Vec3> = all.to_vec();
    let mut n = 0;
    while let Some(first) = left.pop() {
        n += 1;
        let mut open = vec![first];
        while let Some(p) = open.pop() {
            let (with, others) = left.iter().partition(|q| q.distance(p) < near);
            left = others;
            let with: Vec<Vec3> = with;
            open.extend(with);
        }
    }
    n
}

/// ONE SKIN AT FIRST, DROPS IN THE END. How near counts as hanging together is what tells them apart: 5 cm in the end, where a skin with holes but no
/// drops is 2 to 12 pieces and one with drops is 65 or more; 1 cm at the start, where one that is drops at once is over 40.
/// Seen red 2026-12-26 with drops that never form: "lump 1: 1 drops in the end".
#[test]
fn a_falling_lump_is_a_skin_that_tears_into_drops() {
    let module = Evaluator::parse(&source()).expect("the shader reads");
    let water = Water(Evaluator::new(&module));
    let grows = town().1.show.skin_m;
    for lump in LUMPS {
        let after = |t: f32, near: f32| things(&spots(600).iter().map(|s| water.at(*s, t, grows, lump)).collect::<Vec<_>>(), near);
        let (whole, drops) = (after(0.15, 0.010), after(1.3, 0.050));
        assert!(whole == 1, "lump {lump}: {whole} pieces before it can tear");
        assert!(drops >= 40, "lump {lump}: {drops} drops in the end");
    }
}

/// Holes: what a skin covers gets less, down to its strands, and none of it leaves the skin's own place.
/// Seen red 2026-12-26 with holes that stay a tenth of their size: "lump 1: 330, 332, 332".
#[test]
fn holes_open_until_only_strands_are_left() {
    let module = Evaluator::parse(&source()).expect("the shader reads");
    let water = Water(Evaluator::new(&module));
    for lump in LUMPS {
        let covers = |open: f32| {
            let there = spots(900).into_iter().map(|s| water.torn(s, lump, open));
            there.map(|p| ((p.x * 10.0).floor() as i32, (p.y * 10.0).floor() as i32)).collect::<std::collections::BTreeSet<_>>().len()
        };
        let (shut, half, open) = (covers(0.0), covers(0.5), covers(1.0));
        assert!(shut > half && half > open, "lump {lump}: {shut}, {half}, {open}");
        assert!(open * 10 < shut * 7, "lump {lump}: {open} of {shut} are still covered with the holes open");
        for s in spots(200) {
            let went = water.torn(s, lump, 1.0).distance(s);
            assert!(went < 0.43, "lump {lump}: a bit went {went} through the skin");
        }
    }
}

/// A frame later everything is a little further on: nothing blinks from one place to another, at any moment of the fall.
/// Seen red 2026-12-26 with holes that open in a moment: "lump 1: 3.118916 m/s beside the lump's own fall, 0.24 s on".
#[test]
fn no_bit_of_it_jumps() {
    let module = Evaluator::parse(&source()).expect("the shader reads");
    let water = Water(Evaluator::new(&module));
    let grows = town().1.show.skin_m;
    for lump in LUMPS {
        for s in spots(40) {
            for i in 0..80 {
                let t = i as f32 * 0.02;
                let fast = water.at(s, t, grows, lump).distance(water.at(s, t + 0.002, grows, lump)) / 0.002;
                assert!(fast < 2.5, "lump {lump}: {fast} m/s beside the lump's own fall, {t} s on");
            }
        }
    }
}
