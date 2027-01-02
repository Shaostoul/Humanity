//! Tests of the near shade (near_shade.rs) on a graphics card: a floor, a wall and a small block whose shade is
//! worked out the long way beside it.

use super::*;
use glam::{Mat4, Vec3};

fn shipped() -> Look {
    Look::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/near_shade.ron"))).expect("near_shade.ron reads")
}

#[test]
fn the_shipped_file_reads_and_a_bad_one_is_refused() {
    let look = shipped();
    assert!(!look.level("off").on() && look.level("simplified").on());
    assert_eq!(look.level("no such level").id, DEFAULT_LEVEL);
    let text = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/near_shade.ron"));
    let bad = |from: &str, to: &str| {
        assert!(text.contains(from), "the shipped file says {from}");
        Look::parse(&text.replace(from, to)).expect_err("refused")
    };
    assert!(bad("shades_m: 0.8", "shades_m: 0.0").contains("lengths"));
    assert!(bad("id: \"full\", lines: 2", "id: \"full\", lines: 90").contains("full"));
    assert!(bad("id: \"full\"", "id: \"fuller\"").contains("no level"));
}

/// What stands in the test's room: a floor at 0, and boxes on it from one corner to the other.
struct Room(Vec<(Vec3, Vec3)>);

impl Room {
    /// How far along `way` from `at` something stands.
    fn hit(&self, at: Vec3, way: Vec3) -> f32 {
        let mut near = if way.y < 0.0 { -at.y / way.y } else { f32::INFINITY };
        for (lo, hi) in &self.0 {
            let (a, b) = ((*lo - at) / way, (*hi - at) / way);
            let (enter, leave) = (a.min(b).max_element(), a.max(b).min_element());
            if enter > 1.0e-4 && enter < leave {
                near = near.min(enter);
            }
        }
        near
    }
}

const SIZE: (u32, u32) = (640, 360);

struct Bench {
    gpu: crate::renderer::test_gpu::Gpu,
    passes: Passes,
    camera_layout: wgpu::BindGroupLayout,
    view: Mat4,
    proj: Mat4,
    eye: Vec3,
}

/// What of the surface shader the near shade asks, and no more: the eye, the lamps, the way to the Sun, no head close by with a shadow
/// picture of its own, and the real way of writing a direction in two numbers.
fn stub() -> String {
    let gi = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/85-room-gi.wgsl")).replace('\r', "");
    let from = |name: &str| {
        let at = gi.find(&format!("fn {name}(")).unwrap_or_else(|| panic!("85-room-gi.wgsl has {name}"));
        let end = gi[at..].find("\n}\n").expect("it ends") + at + 3;
        gi[at..end].to_owned()
    };
    format!(
        "struct Eye {{ view_pos: vec4<f32> }}\n@group(0) @binding(0) var<uniform> camera: Eye;\n\
         struct Lamp {{ pos_intensity: vec4<f32>, color_range: vec4<f32>, spot: vec4<f32>, cone_inner: vec4<f32> }}\n\
         @group(0) @binding(1) var<storage, read> scene_lights: array<Lamp>;\n\
         fn key_light_dir(p: vec3<f32>) -> vec3<f32> {{ return vec3<f32>(0.0, 1.0, 0.0); }}\n\
         const HAS_SHADOW_ATLAS: bool = true;\nvar<private> shadow_table: array<vec4<f32>, 1>;\n\
         fn head_view_at(p: vec3<f32>) -> vec3<f32> {{ return vec3<f32>(1.0, 0.0, 0.0); }}\n{}\n{}\n{}\n{WGSL}",
        from("gi_sign_not_zero"),
        from("gi_oct_encode"),
        from("gi_oct_decode")
    )
}

impl Bench {
    /// From a standing eye onto the floor.
    fn open() -> Option<Self> {
        Self::seen(Vec3::new(0.0, 1.6, 0.0), Vec3::new(0.0, 0.0, -3.0), Vec3::Y, 60.0)
    }

    /// From `eye` towards `to`, `wide` degrees from top to bottom.
    fn seen(eye: Vec3, to: Vec3, up: Vec3, wide: f32) -> Option<Self> {
        use crate::renderer::test_gpu;
        let gpu = test_gpu::open(test_gpu::Ask::new("near shade test"))?;
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        };
        let camera_layout = gpu.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("near shade test camera"),
            entries: &[entry(0, wgpu::BufferBindingType::Uniform), entry(1, wgpu::BufferBindingType::Storage { read_only: true })],
        });
        let passes = Passes::new(&gpu.device, stub(), &camera_layout, wgpu::TextureFormat::Rgba16Float);
        let view = glam::camera::rh::view::look_at_mat4(eye, to, up);
        let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(wide.to_radians(), SIZE.0 as f32 / SIZE.1 as f32, 0.05);
        Some(Self { gpu, passes, camera_layout, view, proj, eye })
    }

    /// The pixel a place is seen in.
    fn pixel(&self, p: Vec3) -> (u32, u32) {
        let c = self.proj * self.view * p.extend(1.0);
        let (x, y) = (c.x / c.w * 0.5 + 0.5, 0.5 - c.y / c.w * 0.5);
        ((x * SIZE.0 as f32) as u32, (y * SIZE.1 as f32) as u32)
    }

    /// Both answers over the whole picture, the mean of `frames` of them, 0 to 1.
    fn shade(&self, room: &Room, lamp: Vec3, look: &Look, frames: u32) -> Vec<(f32, f32)> {
        use wgpu::util::DeviceExt;
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        let ahead = -self.view.row(2).truncate();
        let back = (self.proj * self.view).inverse();
        let mut far = Vec::new();
        for y in 0..SIZE.1 {
            for x in 0..SIZE.0 {
                let at = [(x as f32 + 0.5) / SIZE.0 as f32 * 2.0 - 1.0, 1.0 - (y as f32 + 0.5) / SIZE.1 as f32 * 2.0];
                let to = back * glam::Vec4::new(at[0], at[1], 0.5, 1.0);
                let way = (to.truncate() / to.w - self.eye).normalize();
                far.push((room.hit(self.eye, way) * way.dot(ahead)).min(1.0e8));
            }
        }
        // The picture and its smaller copies, as view_distance.wgsl picks them.
        let mut levels = vec![(SIZE, far)];
        for _ in 1..super::super::view_distance::LEVELS {
            let ((w, h), last) = levels.last().expect("one at least");
            let size = ((w / 2).max(1), (h / 2).max(1));
            let next = (0..size.0 * size.1).map(|i| (i % size.0, i / size.0)).map(|(x, y)| last[((y * 2 + (x & 1)).min(h - 1) * w + (x * 2 + (y & 1)).min(w - 1)) as usize]).collect();
            levels.push((size, next));
        }
        let texture = |label, format, mips: u32, bytes: &[u8]| {
            device
                .create_texture_with_data(
                    queue,
                    &wgpu::TextureDescriptor {
                        label: Some(label),
                        size: wgpu::Extent3d { width: SIZE.0, height: SIZE.1, depth_or_array_layers: 1 },
                        mip_level_count: mips,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format,
                        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                        view_formats: &[],
                    },
                    Default::default(),
                    bytes,
                )
                .create_view(&Default::default())
        };
        let all: Vec<f32> = levels.iter().flat_map(|(_, l)| l.iter().copied()).collect();
        let far = texture("test distances", super::super::view_distance::FORMAT, levels.len() as u32, bytemuck::cast_slice(&all));
        // Half the light from everywhere, half from the first lamp.
        let share: Vec<u16> = (0..SIZE.0 * SIZE.1).flat_map(|_| [128 | (127 << 8), 2]).collect();
        let share = texture("test shares", SHARE_FORMAT, 1, bytemuck::cast_slice(&share));
        let buffer = |usage, rows: &[[f32; 4]]| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("near shade test"), contents: bytemuck::cast_slice(rows), usage });
        let camera = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("near shade test camera"),
            layout: &self.camera_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: buffer(wgpu::BufferUsages::UNIFORM, &[self.eye.extend(1.0).to_array()]).as_entire_binding() },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: buffer(wgpu::BufferUsages::STORAGE, &[lamp.extend(1.0).to_array(), [1.0, 1.0, 1.0, 50.0], [0.0, 0.0, 0.0, -1.0], [0.0; 4]]).as_entire_binding(),
                },
            ],
        });
        let target = |format, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("near shade test"),
                size: wgpu::Extent3d { width: SIZE.0, height: SIZE.1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: usage | wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
        };
        let shade = target(SHADE_FORMAT, wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC);
        let onto = target(wgpu::TextureFormat::Rgba16Float, wgpu::TextureUsages::empty());
        let row = SIZE.0 * 4; // 2,560: a whole number of the 256 a copy wants
        let out = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("near shade test"),
            size: u64::from(row * SIZE.1),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut sum = vec![(0.0, 0.0); (SIZE.0 * SIZE.1) as usize];
        for frame in 0..frames {
            let b = block(look, look.level("full"), self.view, self.proj, SIZE, frame);
            queue.write_buffer(&self.passes.block, 0, bytemuck::bytes_of(&b));
            let mut encoder = device.create_command_encoder(&Default::default());
            self.passes.encode(device, &mut encoder, &camera, &far, &share, &shade.create_view(&Default::default()), &onto.create_view(&Default::default()), [None, None]);
            encoder.copy_texture_to_buffer(
                shade.as_image_copy(),
                wgpu::TexelCopyBufferInfo { buffer: &out, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } },
                wgpu::Extent3d { width: SIZE.0, height: SIZE.1, depth_or_array_layers: 1 },
            );
            queue.submit([encoder.finish()]);
            out.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the picture comes back"));
            let _ = device.poll(wgpu::PollType::wait_indefinitely());
            for (s, p) in sum.iter_mut().zip(out.slice(..).get_mapped_range().expect("mapped").chunks_exact(4)) {
                *s = (s.0 + f32::from(p[0]) / 255.0, s.1 + f32::from(p[1]) / 255.0);
            }
            out.unmap();
        }
        sum.into_iter().map(|(a, b)| (a / frames as f32, b / frames as f32)).collect()
    }

    /// The mean round where `p` is seen.
    fn at(&self, shade: &[(f32, f32)], p: Vec3, wide: u32) -> (f32, f32) {
        let (x, y) = self.pixel(p);
        let mut sum = (0.0, 0.0);
        for j in y - wide..=y + wide {
            for i in x - wide..=x + wide {
                let s = shade[(j * SIZE.0 + i) as usize];
                sum = (sum.0 + s.0, sum.1 + s.1);
            }
        }
        let n = ((2 * wide + 1) * (2 * wide + 1)) as f32;
        (sum.0 / n, sum.1 / n)
    }
}

/// How much of the light from everywhere reaches a place on the floor, worked out way by way: a thing hides it
/// whole within two thirds of its reach and less and less to its end.
fn free(room: &Room, p: Vec3, reach: f32) -> f32 {
    let (rings, round) = (60, 120);
    let mut sum = 0.0;
    for i in 0..rings {
        // Rings that take the same light each on a floor.
        let up = (1.0 - (i as f32 + 0.5) / rings as f32).sqrt();
        let out = (1.0 - up * up).sqrt();
        for j in 0..round {
            let a = (j as f32 + 0.5) / round as f32 * std::f32::consts::TAU;
            let d = room.hit(p, Vec3::new(out * a.cos(), up, out * a.sin()));
            sum += ((d / reach - 0.65) / 0.35).clamp(0.0, 1.0);
        }
    }
    sum / (rings * round) as f32
}

/// A CORNER IS AS DARK AS IT IS. The floor beside a wall, against the wall's own part of the half round worked
/// out way by way; and open floor, seen at every slant, shades itself nowhere. Seen red with the strips'
/// parts taken as even ones ("0.05 m from the wall: 0.635 is left, not 0.549") and with the surface's own flat
/// counted ("open floor shades itself: (0.72156864, 1.0)").
#[test]
fn a_floor_beside_a_wall_is_as_dark_as_the_wall_makes_it() {
    let Some(b) = Bench::open() else {
        println!("no GPU adapter; skipping the near shade test");
        return;
    };
    let look = shipped();
    let room = Room(vec![(Vec3::new(-9.0, 0.0, -9.0), Vec3::new(9.0, 6.0, -3.0))]);
    let shade = b.shade(&room, Vec3::new(0.0, 5.0, 0.0), &look, 32);
    for d in [0.05, 0.15, 0.3, 0.5, 0.75] {
        let p = Vec3::new(0.2, 0.0, -3.0 + d);
        let (got, want) = (b.at(&shade, p, 1).0, free(&room, p, look.shades_m));
        assert!((got - want).abs() < 0.06, "{d} m from the wall: {got:.3} is left, not {want:.3}");
    }
    let open = b.shade(&Room(vec![]), Vec3::new(0.0, 5.0, 0.0), &look, 1);
    let floor: Vec<_> = (b.pixel(Vec3::new(0.0, 0.0, -30.0)).1..SIZE.1).flat_map(|y| (0..SIZE.0).map(move |x| (y * SIZE.0 + x) as usize)).map(|i| open[i]).collect();
    let least = floor.iter().fold((1.0f32, 1.0f32), |m, s| (m.0.min(s.0), m.1.min(s.1)));
    assert!(least.0 > 0.97 && least.1 > 0.99, "open floor shades itself: {least:?}");
}

/// HAIR SHADES A FOREHEAD, AND A COLLAR A NECK (2026-12-25; the operator: people "look very outside graphics wise compared
/// to the rest of the ship"). A band 6 mm thick on a flat, seen from 60 cm as a face in a talk is, with the pixels of a
/// 1440 picture: the light beside it and the lamp's, against what the band leaves worked out way by way.
/// The shader with its steps as they were leaves 0.91 of the light 2.2 mm from the band, not 0.67, and 0.88 of the lamp's
/// (seen by the same two passes run in a browser, 2026-12-25). The steps still pass over a little: 0.70 is left at 1.2 mm where the band leaves
/// 0.60, and 0.80 at 2.2 mm where it leaves 0.67 (GitHub's software card, 2027-01-01, the first card this ran on; the browser
/// had 0.79 there). That is the mean of 3 by 3 pixels: each pixel asks at spots of its own, so one alone is partly chance (0.84 at
/// 2.2 mm, and 0.83 further off, at 3).
#[test]
fn a_thin_band_shades_what_it_lies_on_when_seen_from_close() {
    let Some(b) = Bench::seen(Vec3::new(0.0, 0.6, 0.0), Vec3::ZERO, Vec3::NEG_Z, 16.4) else {
        println!("no GPU adapter; skipping the near shade test");
        return;
    };
    let look = shipped();
    let room = Room(vec![(Vec3::new(0.0, 0.0, -9.0), Vec3::new(0.05, 0.006, 9.0))]);
    let shade = b.shade(&room, Vec3::new(3.0, 3.0, 0.0), &look, 48);
    for (mm, off, lamp) in [(1.2, 0.12, 0.3), (2.2, 0.15, 0.4), (8.0, 0.09, 1.1)] {
        let p = Vec3::new(-mm * 0.001, 0.0, 0.0);
        let (light, of_lamp, want) = (b.at(&shade, p, 1).0, b.at(&shade, p, 0).1, free(&room, p, look.shades_m));
        assert!((light - want).abs() < off, "{mm} mm from the band: {light:.2} of the light is left, not {want:.2}");
        assert!(of_lamp < lamp, "{mm} mm from the band, away from the lamp: {of_lamp:.2} of its light");
    }
    let open = b.at(&shade, Vec3::new(-0.05, 0.0, 0.03), 1);
    assert!(open.0 > 0.97 && open.1 > 0.97, "the open flat shades itself: {open:?}");
}

/// A SMALL THING STANDS ON THE FLOOR: a block 6 cm high in a lamp from the right has its shadow against its
/// left side, and none on its right or an arm's length off. Seen red with the way to the lamp
/// turned round ("at its foot, away from the lamp: 1.00 of the lamp's light").
#[test]
fn a_small_block_has_its_shadow_at_its_foot() {
    let Some(b) = Bench::open() else {
        println!("no GPU adapter; skipping the contact shadow test");
        return;
    };
    let room = Room(vec![(Vec3::new(-0.03, 0.0, -2.03), Vec3::new(0.03, 0.06, -1.97))]);
    let shade = b.shade(&room, Vec3::new(3.0, 3.0, -2.0), &shipped(), 16);
    let lit = |x: f32| b.at(&shade, Vec3::new(x, 0.0, -2.0), 1).1;
    assert!(lit(-0.05) < 0.3, "at its foot, away from the lamp: {:.2} of the lamp's light", lit(-0.05));
    assert!(lit(0.06) > 0.95, "on the lamp's side: {:.2}", lit(0.06));
    assert!(lit(-0.4) > 0.95, "an arm's length off: {:.2}", lit(-0.4));
}

/// A FACE'S FLAT TRIANGLES ARE SHADED ALIKE: a smooth face is lit on triangles turned a little past the light, and
/// what stands over them shades them as it does the ones beside them. Here a wall under a shelf, its lamp overhead,
/// from in front of the wall to behind it: dark under the shelf each time, and open wall shades itself nowhere. Seen
/// in the game 2026-12-25 as bright triangles in the shade beside noses, at noon.
#[test]
fn a_flat_turned_just_past_the_light_is_shaded_like_the_one_beside_it() {
    let Some(b) = Bench::open() else {
        println!("no GPU adapter; skipping the contact shadow test");
        return;
    };
    let room = Room(vec![(Vec3::new(-9.0, 0.0, -9.0), Vec3::new(9.0, 6.0, -3.0)), (Vec3::new(-9.0, 1.0, -3.0), Vec3::new(9.0, 1.08, -2.93))]);
    let (under, open) = (Vec3::new(0.1, 0.95, -3.0), Vec3::new(0.1, 0.4, -3.0));
    for turned in [-0.2f32, -0.05, 0.02, 0.1, 0.3] {
        let lamp = under + Vec3::new(0.0, (1.0 - turned * turned).sqrt(), turned) * 4.0;
        let shade = b.shade(&room, lamp, &shipped(), 16);
        let (dark, light) = (b.at(&shade, under, 0).1, b.at(&shade, open, 1).1);
        assert!(dark < 0.4, "under the shelf, the wall turned {turned} to the lamp: {dark:.2} of its light");
        assert!(light > 0.97, "open wall turned {turned} to the lamp shades itself: {light:.2}");
    }
}
