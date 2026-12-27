//! Tests for the butterflies and the bees (small_life.rs).

use super::*;

fn at_a_flower(n: usize) -> Visit {
    let foot = Vec3::new(0.3 + 0.37 * n as f32 % 9.4, 0.0, 0.2 + 0.23 * n as f32 % 1.6);
    Visit { foot, head: foot + Vec3::Y * 0.7, lo: Vec3::ZERO, hi: Vec3::new(10.0, 0.0, 2.0) }
}

/// It sits on its flower, flies off and comes back, without a jump on the way and without leaving the ground its flower stands on.
#[test]
fn a_visitor_comes_back_to_its_flower_and_stays_over_its_ground() {
    for is in [Flier::Butterfly, Flier::Bee] {
        for v in (0..40).map(at_a_flower) {
            let (mut sat, mut flew, mut before) = (0, 0, v.now(is, 5000.0));
            // Half a minute, 50 times a second.
            for n in 1..1500 {
                let p = v.now(is, 5000.0 + n as f64 * 0.02);
                assert!((p.at - before.at).length() < 0.06, "{is:?} jumps {:.2} m", (p.at - before.at).length());
                assert!((0.0..=10.0).contains(&p.at.x) && (0.0..=2.0).contains(&p.at.z), "{is:?} left its ground: {}", p.at);
                assert!(p.at.y > 0.55, "{is:?} is {:.2} m high at a flower of 0.7", p.at.y);
                if p.at == v.head {
                    sat += 1;
                } else {
                    flew += 1;
                }
                before = p;
            }
            assert!(sat > 100 && flew > 100, "{is:?} sat {sat} and flew {flew}");
        }
    }
}

/// Each kind is as large as its row says and small enough to have forty of, and both halves of a butterfly together are even.
#[test]
fn each_visitor_is_as_large_as_its_row_says() {
    let lawns = humanity_ship::lawns::Lawns::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("data/ship/lawns.ron");
    let comes = lawns.visitors.expect("visitors");
    assert!(comes.kinds.iter().any(|k| k.is == Flier::Butterfly) && comes.kinds.iter().any(|k| k.is == Flier::Bee));
    for k in &comes.kinds {
        let (vs, is) = mesh(k);
        let of = |n: usize| vs.iter().map(|v| v.position[n].abs()).fold(0.0, f32::max);
        // A butterfly across its open wings, of which this is the one, and a bee from head to tail.
        let size = 2000.0 * if k.is == Flier::Butterfly { of(0) } else { of(2) };
        assert!((size - k.size_mm).abs() < 0.5, "{} is {size} mm, not {}", k.name, k.size_mm);
        assert!(is.len() / 3 * turns(k.is, &at_a_flower(1).now(k.is, 0.0)).len() < 400, "{}: {} triangles", k.name, is.len() / 3);
    }
    let flat = turns(Flier::Butterfly, &Pose { at: Vec3::ZERO, yaw: 0.0, wings: 0.3 });
    let (right, left) = (flat[0] * Vec3::X, flat[1] * Vec3::X);
    assert!((right.x + left.x).abs() < 1e-6 && (right.y - left.y).abs() < 1e-6 && right.y > 0.0, "{right} and {left}");
}
