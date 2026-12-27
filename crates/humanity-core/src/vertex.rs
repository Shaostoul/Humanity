//! The one mesh vertex: position, normal and UV, the shape every CPU-side mesh builder writes
//! (the ship's structure and hull, the terrain's patches and asteroids, the plant and tree
//! generators, the asset manager's glTF reader) and the renderer uploads as it is.
//!
//! WHY IT LIVES IN THE CORE (the crate split's rung 0, 2026-10-31,
//! docs/design/crate-split.md): it was `renderer::mesh::Vertex`, so the ship and the terrain
//! reached up into the renderer for a plain struct of eight floats. A vertex is data; the GPU
//! side is the buffer layout that describes it to wgpu, which stays in the renderer
//! (`renderer::mesh::vertex_layout`). `bytemuck`'s `Pod` and `Zeroable` are a plain byte-casting
//! crate, no GPU: they let the renderer hand a slice of these to a buffer without a copy.

use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};

/// Vertex with position, normal, and UV coordinates.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

/// Steps of a packed direction's two numbers, and what is added to tell it from an ordinary one (whose x is at most 1).
const STEPS: f32 = 4094.0;
const PACKED: f32 = 2.0;
/// The bit that makes any 28 others a number the card hands on as it is: neither too small to keep nor no number at all.
const KEPT: u32 = 0x2000_0000;

/// A direction in one number, 2 and up, so that a corner's other two are free for more: how far it is from its face's edges
/// (the renderer's soft_edges.rs), or what a plant's corner is told ([`Vertex::tell_plant`]).
pub fn pack_direction(n: Vec3) -> f32 {
    let n = n / (n.x.abs() + n.y.abs() + n.z.abs());
    let turned = |a: f32, b: f32| (1.0 - b.abs()) * if a >= 0.0 { 1.0 } else { -1.0 };
    let o = if n.z >= 0.0 { Vec2::new(n.x, n.y) } else { Vec2::new(turned(n.x, n.y), turned(n.y, n.x)) };
    let step = |v: f32| ((v * 0.5 + 0.5) * STEPS).round();
    step(o.x) * 4096.0 + step(o.y) + PACKED
}

/// WHERE ON ITS LEAF a corner lies, a petal being a leaf too: which kind of leaf (1 to 254; 0 is none, and
/// 255 a blade of grass, which has no picture), and where on that kind's
/// picture (the renderer's leaf_pictures.rs). The leaf lies flat in its box: `along` 0 at its stalk and 1 at its tip, `across`
/// 0.5 on its middle rib and 0 and 1 where it is widest, seen from above with the tip up.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct LeafSpot {
    pub kind: u8,
    pub along: f32,
    pub across: f32,
}

impl Vertex {
    /// The way this corner looks, whether it has been told anything or not. Twin: `corner_of` in 00-bindings-vertex.wgsl.
    pub fn direction(&self) -> Vec3 {
        let n = self.normal[0];
        if n < 1.5 {
            return Vec3::from(self.normal);
        }
        let p = (n - PACKED) as u32;
        let o = Vec2::new((p >> 12) as f32, (p & 4095) as f32) / STEPS * 2.0 - 1.0;
        let z = 1.0 - o.x.abs() - o.y.abs();
        let t = (-z).max(0.0);
        let back = |v: f32| v - if v >= 0.0 { t } else { -t };
        Vec3::new(back(o.x), back(o.y), z).normalize()
    }

    /// Tells a plant's corner how open it stands (to above and to below in front of it, then both behind it, 0 to 1; all 0: that
    /// is not told) and where on its leaf it lies. Both go into its direction's three numbers, so from then on it is read with
    /// [`Vertex::direction`]. Twin: `leaf_corner_of` in 00-bindings-vertex.wgsl.
    pub fn tell_plant(&mut self, open: [f32; 4], spot: LeafSpot) {
        let part = |v: f32, most: f32| (v.clamp(0.0, 1.0) * most).round() as u32;
        let open = open.iter().enumerate().fold(0, |bits, (k, v)| bits | part(*v, 127.0) << (7 * k));
        let spot = part(spot.along, 1023.0) | part(spot.across, 1023.0) << 10 | u32::from(spot.kind) << 20;
        self.normal = [pack_direction(self.direction()), f32::from_bits(KEPT | open), f32::from_bits(KEPT | spot)];
    }

    /// This corner on a leaf, not told yet how open it stands.
    pub fn on_leaf(mut self, spot: LeafSpot) -> Self {
        self.tell_plant([0.0; 4], spot);
        self
    }

    /// Turns this corner to look `way`; what it was told stays.
    pub fn turn_to(&mut self, way: Vec3) {
        if self.normal[0] < 1.5 {
            self.normal = way.into();
        } else {
            self.normal[0] = pack_direction(way);
        }
    }

    /// Where on its leaf a plant's corner lies; kind 0 if it was told of none.
    pub fn leaf_spot(&self) -> LeafSpot {
        if self.normal[0] < 1.5 {
            return LeafSpot::default();
        }
        let bits = self.normal[2].to_bits();
        LeafSpot { kind: (bits >> 20 & 255) as u8, along: (bits & 1023) as f32 / 1023.0, across: (bits >> 10 & 1023) as f32 / 1023.0 }
    }

    /// How open a plant's corner stands, as it was told; all 0 if it was not.
    pub fn leaf_open(&self) -> [f32; 4] {
        if self.normal[0] < 1.5 {
            return [0.0; 4];
        }
        let bits = self.normal[1].to_bits();
        std::array::from_fn(|k| (bits >> (7 * k) & 127) as f32 / 127.0)
    }
}

/// A vertex that bends with a skeleton (character animation rung 1, 2026-11-08,
/// docs/design/character-animation.md section 2.2): today's `Vertex` plus the four joints that
/// move it and how much each one counts, the glTF `JOINTS_0` and `WEIGHTS_0` attributes.
///
/// 48 bytes, every field 4-byte aligned, so the GPU reads it two ways from ONE buffer: as vertex
/// attributes (`Float32x3, Float32x3, Float32x2, Uint16x4, Unorm16x4`) for the vertex-shader
/// skinning of middle-distance bodies, and as twelve `u32` words per vertex from a storage buffer
/// for the compute skinning of near bodies (`assets/shaders/skinning.wgsl`). `joints` index the
/// skin's joint list (the pose palette's rows for that body); `weights` are unorm16 (65535 = 1.0)
/// and sum to 65535, which the glTF reader makes true whatever the file wrote.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
pub struct SkinnedVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub joints: [u16; 4],
    pub weights: [u16; 4],
}

impl SkinnedVertex {
    /// Bytes per vertex: the stride both GPU paths read with.
    pub const BYTES: usize = 48;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WHAT A PLANT'S CORNER IS TOLD COMES BACK: its direction every way round, how open it stands and its place on its leaf, each to the step it
    /// is kept in; telling it one again keeps the other. The two numbers are ordinary ones whatever is in them, so no card
    /// changes them on the way; and a corner that was told nothing says so.
    #[test]
    fn a_plants_corner_keeps_what_it_is_told() {
        let plain = Vertex { position: [1.0, 2.0, 3.0], normal: [0.0, 1.0, 0.0], uv: [70_000.0, 0.25] };
        assert_eq!((plain.leaf_spot(), plain.leaf_open(), plain.direction()), (LeafSpot::default(), [0.0; 4], Vec3::Y));
        for k in 0..64u8 {
            let share = |m: f32| (f32::from(k) * m).fract();
            let way = Vec3::new(share(0.37) - 0.5, share(0.71) - 0.5, share(0.13) - 0.45).normalize();
            let (open, spot) = ([share(0.11), 1.0, 0.0, share(0.9)], LeafSpot { kind: 255 - k * 4, along: share(0.61), across: share(0.29) });
            let mut v = Vertex { normal: way.into(), ..plain }.on_leaf(spot);
            assert_eq!(v.leaf_open(), [0.0; 4]);
            v.tell_plant(open, v.leaf_spot());
            assert_eq!((v.position, v.uv), (plain.position, plain.uv));
            assert!((v.direction() - way).length() < 1.0e-3, "{way} came back as {}", v.direction());
            assert!(v.leaf_open().iter().zip(open).all(|(a, b)| (a - b).abs() < 0.0041), "{open:?} came back as {:?}", v.leaf_open());
            let back = v.leaf_spot();
            assert!(back.kind == spot.kind && (back.along - spot.along).abs() < 6.0e-4 && (back.across - spot.across).abs() < 6.0e-4, "{spot:?} came back as {back:?}");
            assert!(v.normal.iter().all(|n| n.is_normal()), "{:?}", v.normal);
            v.turn_to(-way);
            assert!((v.direction() + way).length() < 1.0e-3 && v.leaf_spot() == back, "turned round it is {v:?}");
        }
        let mut turned = plain;
        turned.turn_to(Vec3::X);
        assert_eq!(turned.normal, [1.0, 0.0, 0.0]);
        for full in [LeafSpot::default(), LeafSpot { kind: 255, along: 1.0, across: 1.0 }] {
            let mut v = plain;
            v.tell_plant([f32::from(full.kind); 4], full);
            assert!(v.normal.iter().all(|n| n.is_normal()) && v.leaf_spot() == full, "{full:?}: {:?}", v.normal);
        }
    }

    /// The two GPU paths read a skinned vertex as 48 bytes, 12 words: a field added or reordered
    /// here must change the vertex layout and the compute shader in the same commit.
    /// Seen red 2026-11-08 with `BYTES` written as 40 (the layout without the weights).
    #[test]
    fn a_skinned_vertex_is_the_48_bytes_both_gpu_paths_read() {
        assert_eq!(std::mem::size_of::<super::SkinnedVertex>(), super::SkinnedVertex::BYTES);
        assert_eq!(std::mem::size_of::<super::SkinnedVertex>() % 4, 0);
        assert_eq!(std::mem::offset_of!(super::SkinnedVertex, joints), 32);
        assert_eq!(std::mem::offset_of!(super::SkinnedVertex, weights), 40);
    }
}
