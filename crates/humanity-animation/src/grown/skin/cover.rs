//! What a pattern has to know of each point of a body's skin, and things strewn over it that lie the way it runs.

use std::collections::HashMap;

use glam::{IVec3, Vec3};
use humanity_core::vertex::SkinnedVertex;

use super::noise::{smooth, Dice};
use crate::grown::{field::field, Grown};

/// The skin of a body that stands, in body sizes.
#[derive(Debug, Clone, Default)]
pub struct Cover {
    pub at: Vec<Vec3>,
    pub out: Vec<Vec3>,
    /// The way hair would lie: from the head to the tail, and down the legs.
    pub along: Vec<Vec3>,
    /// How large a pattern is there, against its back.
    pub grain: Vec<f32>,
    /// 1 at a joint, 0 away from one.
    pub bends: Vec<f32>,
    /// How open it is to the light round it.
    pub open: Vec<f32>,
    pub triangles: Vec<[u32; 3]>,
    /// How high its back is.
    pub tall: f32,
}

impl Cover {
    pub fn of(body: &Grown, skin: &[SkinnedVertex], triangles: &[[u32; 3]]) -> Cover {
        let s = body.size_m;
        let rest = |j: usize| body.skeleton.rest_model[j].w_axis.truncate();
        let mut way = vec![Vec3::NEG_Z; body.skeleton.joint_count()];
        let mut joints: Vec<Vec3> = body.back.iter().rev().take(2).map(|j| rest(*j)).collect();
        for l in &body.legs {
            for k in 0..3 {
                way[l.joints[k]] = (rest(l.joints[k + 1]) - rest(l.joints[k])).normalize_or(Vec3::NEG_Y);
                joints.push(rest(l.joints[k]));
            }
            way[l.joints[3]] = Vec3::new(0.0, -0.4, 1.0).normalize();
        }
        let mut c = Cover { triangles: triangles.to_vec(), ..Default::default() };
        for v in skin {
            let (p, out) = (Vec3::from(v.position), Vec3::from(v.normal));
            let each = || v.joints.iter().zip(v.weights).map(|(j, w)| (usize::from(*j), f32::from(w) / 65535.0));
            let along = each().fold(Vec3::ZERO, |a, (j, w)| a + way[j] * w);
            let near = joints.iter().map(|j| j.distance(p)).fold(f32::MAX, f32::min) / s;
            c.at.push(p / s);
            c.out.push(out);
            c.along.push((along - out * along.dot(out)).normalize_or(out.any_orthonormal_vector()));
            c.grain.push(each().map(|(j, w)| body.grain[j] * w).sum());
            c.bends.push(1.0 - smooth(0.02, 0.26, near));
            c.open.push(0.35 + 0.65 * (field(&body.flesh, p + out * (0.1 * s)) / (0.1 * s)).clamp(0.0, 1.0));
        }
        c.tall = c.at.iter().map(|p| p.y).fold(0.0, f32::max);
        c
    }
}

/// One thing on the skin: a scale, a wart, a tuft.
#[derive(Debug, Clone, Copy)]
pub struct Dot {
    pub at: Vec3,
    pub out: Vec3,
    pub along: Vec3,
    pub across: Vec3,
    /// How large it is, body sizes.
    pub size: f32,
    /// A number of its own, 0 to 1.
    pub own: f32,
    /// The point of the skin it is nearest to.
    pub on: u32,
}

/// Things strewn over a skin, no two nearer each other than their size and hardly a gap for another: the way animals' scales and
/// follicles lie.
#[derive(Debug, Clone, Default)]
pub struct Strewn {
    pub dots: Vec<Dot>,
    cell: f32,
    grid: HashMap<IVec3, Vec<u32>>,
}

fn round_about() -> impl Iterator<Item = IVec3> {
    (-1..=1).flat_map(|z| (-1..=1).flat_map(move |y| (-1..=1).map(move |x| IVec3::new(x, y, z))))
}

impl Strewn {
    /// Things of `size` where the grain is 1, on the whole of `c`. `least` is the smallest they get, as a share of that.
    pub fn over(c: &Cover, size: f32, least: f32, seed: u64) -> Strewn {
        let corner = |t: &[u32; 3]| t.map(|i| c.at[i as usize]);
        let mut far = 0.0;
        let areas: Vec<f32> = c.triangles.iter().map(|t| { let [a, b, d] = corner(t); far += (b - a).cross(d - a).length() * 0.5; far }).collect();
        let mut s = Strewn { cell: size, ..Default::default() };
        let mut dice = Dice::new(seed);
        // This many throws for each that would fit fill it to nine tenths.
        for _ in 0..(far / (size * size) * 70.0) as usize {
            let t = {
                let to = dice.roll() * far;
                areas.partition_point(|a| *a < to)
            }.min(c.triangles.len() - 1);
            let (mut u, mut v) = (dice.roll(), dice.roll());
            if u + v > 1.0 {
                (u, v) = (1.0 - u, 1.0 - v);
            }
            let share = [1.0 - u - v, u, v];
            let of = c.triangles[t].map(|i| i as usize);
            let mix = |a: &[Vec3]| (0..3).map(|k| a[of[k]] * share[k]).sum::<Vec3>();
            let at = mix(&c.at);
            let big = size * (0..3).map(|k| c.grain[of[k]] * share[k]).sum::<f32>().clamp(least, 1.0);
            let place = (at / s.cell).floor().as_ivec3();
            let close = |d: &u32| { let d = &s.dots[*d as usize]; d.at.distance(at) < (d.size + big) * 0.5 };
            if round_about().any(|o| s.grid.get(&(place + o)).is_some_and(|g| g.iter().any(close))) {
                continue;
            }
            let out = mix(&c.out).normalize_or(Vec3::Y);
            let along = mix(&c.along);
            let along = (along - out * along.dot(out)).normalize_or(out.any_orthonormal_vector());
            let on = (0..3).max_by(|a, b| share[*a].total_cmp(&share[*b])).map_or(0, |k| of[k]) as u32;
            s.grid.entry(place).or_default().push(s.dots.len() as u32);
            s.dots.push(Dot { at, out, along, across: out.cross(along), size: big, own: dice.roll(), on });
        }
        s
    }

    /// Those that can reach `p`.
    pub fn near(&self, p: Vec3) -> impl Iterator<Item = &Dot> {
        let place = (p / self.cell).floor().as_ivec3();
        round_about().filter_map(move |o| self.grid.get(&(place + o))).flatten().map(move |d| &self.dots[*d as usize])
    }
}
