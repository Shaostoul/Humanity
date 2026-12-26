//! A LOOK FROM STRAIGHT ABOVE at what stands round a place, for its heights (2026-12-24, docs/design/water-effects.md,
//! section 5): the Pool tool needs the ground's own shape, a bowl's hollow and a rim's top, not the boxes round things.
//! assets/shaders/ground_look.wgsl.
//!
//! Drawn once when somebody asks, on a square of its own, and read back a frame or two later without waiting for it.
//! Nothing is kept: not the pipeline either, for it is asked for when a home changes, not every frame.

use std::sync::mpsc::{channel, Receiver, TryRecvError};

use glam::{Mat4, Vec3};

use super::{RenderObject, Renderer};

/// Dots each way.
pub const DOTS: u32 = 512;
/// How far under the level it looks, metres.
const DOWN_M: f32 = 40.0;
/// Heights under this are none: nothing was seen there.
const NOTHING_M: f32 = -5.0e3;

/// What to look at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The square's middle, and how far it goes each way.
    pub at: (f32, f32),
    pub reach_m: f32,
    /// Things are cut at this height, and nothing over `top` is seen at all: the ceiling of the room.
    pub plane: f32,
    pub top: f32,
}

/// What was seen.
#[derive(Clone, Debug, PartialEq)]
pub struct Ground {
    pub look: Look,
    /// For each dot, row after row along x: the highest thing under the level, the highest of all, and how many
    /// surfaces lie over the level.
    under: Vec<f32>,
    top: Vec<f32>,
    over: Vec<u32>,
}

/// One that was asked for.
pub struct Asked {
    look: Look,
    back: wgpu::Buffer,
    done: Receiver<bool>,
}

fn f16_to_f32(h: u16) -> f32 {
    let (sign, exp, frac) = (if h & 0x8000 != 0 { -1.0 } else { 1.0 }, i32::from(h >> 10 & 0x1f), f32::from(h & 0x3ff));
    match exp {
        0 => sign * frac * 2f32.powi(-24),
        31 => sign * f32::INFINITY,
        e => sign * (1.0 + frac / 1024.0) * 2f32.powi(e - 15),
    }
}

impl Look {
    pub fn cell_m(&self) -> f32 {
        2.0 * self.reach_m / DOTS as f32
    }
    pub fn corner(&self) -> (f32, f32) {
        (self.at.0 - self.reach_m, self.at.1 - self.reach_m)
    }
}

impl Ground {
    /// How high the ground is in each dot for water that stands about as high as the level: the top of what the level is
    /// in, else what lies under it. Nothing seen: no ground.
    pub fn floor(&self) -> Vec<f32> {
        (0..self.under.len())
            .map(|i| {
                let high = if self.over[i] % 2 == 1 { self.top[i] } else { self.under[i] };
                if high < NOTHING_M { f32::NEG_INFINITY } else { self.look.plane + high }
            })
            .collect()
    }

    /// The top of what hangs over that ground in each dot; under any height where nothing does.
    pub fn hangs(&self) -> Vec<f32> {
        (0..self.top.len()).map(|i| if self.over[i] > 0 && self.over[i] % 2 == 0 { self.look.plane + self.top[i] } else { f32::MIN }).collect()
    }

    /// Where a line of sight first meets something under the look's level, and whether that is its side, as a wall's: what it
    /// passes under does not count.
    pub fn met(&self, eye: Vec3, way: Vec3) -> Option<(Vec3, bool)> {
        let cell = self.look.cell_m();
        let corner = self.look.corner();
        let flat = way.x.hypot(way.z).max(1.0e-4);
        // Two looks to a dot, as far as the square and what lies under it go.
        let step = (0.5 * cell / flat).min(0.02 / way.y.abs().max(1.0e-4)).max(0.002);
        let most = eye.distance(Vec3::new(self.look.at.0, self.look.plane, self.look.at.1)) + 3.0 * self.look.reach_m + 4.0;
        for i in 1..(most / step) as usize {
            let p = eye + way * (step * i as f32);
            let (x, z) = ((p.x - corner.0) / cell, (p.z - corner.1) / cell);
            if !(x >= 0.0 && z >= 0.0 && x < DOTS as f32 && z < DOTS as f32) || p.y > self.look.plane {
                continue;
            }
            let c = x as usize + z as usize * DOTS as usize;
            let floor = if self.over[c] % 2 == 1 { f32::INFINITY } else { self.look.plane + self.under[c] };
            if p.y <= floor {
                // From above: on it. From the side: where the line went in.
                let side = floor - p.y > 0.03 + step * way.y.abs();
                return Some((if side { p } else { Vec3::new(p.x, floor, p.z) }, side));
            }
        }
        None
    }
}

impl Asked {
    /// What was seen, once it has come. Err: it never will.
    pub fn take(&mut self) -> Result<Option<Ground>, ()> {
        match self.done.try_recv() {
            Ok(true) => {}
            Err(TryRecvError::Empty) => return Ok(None),
            Ok(false) | Err(TryRecvError::Disconnected) => return Err(()),
        }
        let seen: Vec<u16> = self.back.slice(..).get_mapped_range().map_err(|_| ())?.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
        self.back.unmap();
        let of = |k: usize| seen.chunks_exact(4).map(move |d| f16_to_f32(d[k]));
        Ok(Some(Ground { look: self.look, under: of(0).collect(), top: of(1).collect(), over: of(3).map(|n| n.round() as u32).collect() }))
    }
}

/// One thing to look at: its corners, its triangles, and how it stands.
struct Thing<'a> {
    vertices: &'a wgpu::Buffer,
    indices: &'a wgpu::Buffer,
    range: std::ops::Range<u32>,
    base: i32,
    stands: Mat4,
}

fn ask(device: &wgpu::Device, queue: &wgpu::Queue, look: Look, things: &[Thing]) -> Asked {
    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("ground_look"),
        source: wgpu::ShaderSource::Wgsl(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/ground_look.wgsl")).into()),
    });
    let four = |shader_location| wgpu::VertexAttribute { offset: 16 * u64::from(shader_location - 1), shader_location, format: wgpu::VertexFormat::Float32x4 };
    let add = |operation| wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation };
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("ground_look"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_look"),
            buffers: &[
                Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<humanity_core::vertex::Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[wgpu::VertexAttribute { offset: 0, shader_location: 0, format: wgpu::VertexFormat::Float32x3 }],
                }),
                Some(wgpu::VertexBufferLayout { array_stride: 64, step_mode: wgpu::VertexStepMode::Instance, attributes: &[four(1), four(2), four(3), four(4)] }),
            ],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_look"),
            targets: &[Some(wgpu::ColorTargetState {
                format: FORMAT,
                blend: Some(wgpu::BlendState { color: add(wgpu::BlendOperation::Max), alpha: add(wgpu::BlendOperation::Add) }),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    use wgpu::util::DeviceExt;
    let buffer = |contents: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("ground_look"), contents, usage });
    let told: [f32; 8] = [look.at.0, look.at.1, 1.0 / look.reach_m, 0.0, look.plane, look.top, look.plane - DOWN_M, 0.0];
    let told = buffer(bytemuck::cast_slice(&told), wgpu::BufferUsages::UNIFORM);
    let stands: Vec<[f32; 16]> = things.iter().map(|t| t.stands.to_cols_array()).chain([Mat4::IDENTITY.to_cols_array()]).collect();
    let stands = buffer(bytemuck::cast_slice(&stands), wgpu::BufferUsages::VERTEX);
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("ground_look"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: told.as_entire_binding() }],
    });
    let size = wgpu::Extent3d { width: DOTS, height: DOTS, depth_or_array_layers: 1 };
    let picture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("ground_look"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let back = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ground_look"),
        size: u64::from(DOTS * DOTS) * 8,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ground_look") });
    {
        let none = f64::from(2.0 * NOTHING_M);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ground_look"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &picture.create_view(&Default::default()),
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: none, g: none, b: 0.0, a: 0.0 }), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.set_vertex_buffer(1, stands.slice(..));
        for (t, i) in things.iter().zip(0u32..) {
            pass.set_vertex_buffer(0, t.vertices.slice(..));
            pass.set_index_buffer(t.indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(t.range.clone(), t.base, i..i + 1);
        }
    }
    encoder.copy_texture_to_buffer(
        picture.as_image_copy(),
        wgpu::TexelCopyBufferInfo { buffer: &back, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(DOTS * 8), rows_per_image: None } },
        size,
    );
    queue.submit([encoder.finish()]);
    let (tell, done) = channel();
    back.slice(..).map_async(wgpu::MapMode::Read, move |r| {
        let _ = tell.send(r.is_ok());
    });
    Asked { look, back, done }
}

impl Renderer {
    /// Look at `objects` from above, in the metres they stand in.
    pub fn look_from_above(&self, look: Look, objects: &[RenderObject]) -> Asked {
        let things: Vec<Thing> = objects
            .iter()
            .filter_map(|o| {
                let m = self.meshes.get(o.mesh).filter(|m| m.index_count > 0)?;
                let stands = Mat4::from_scale_rotation_translation(o.scale, o.rotation, o.position);
                let [x, y, z, r] = m.bounds;
                let (at, r) = (stands.transform_point3(Vec3::new(x, y, z)), r * o.scale.abs().max_element());
                let beside = (at.x - look.at.0).abs().max((at.z - look.at.1).abs()) > look.reach_m + r;
                (m.bounds[3] < 0.0 || !beside).then(|| Thing { vertices: &m.vertex_buffer, indices: &m.index_buffer, range: m.indices(), base: m.base_vertex, stands })
            })
            .collect();
        ask(&self.device, &self.queue, look, &things)
    }
}

#[cfg(all(test, feature = "native"))]
mod tests {
    use super::*;
    use crate::renderer::mesh::Mesh;
    use crate::renderer::moving_water::basin::{Basin, Edge};
    use crate::renderer::test_gpu::{open, Ask};

    /// A basin of four rims and a floor, 1.5 m to its inside, with a tap whose arm reaches over the water.
    fn yard(device: &wgpu::Device) -> Vec<(Mesh, Vec3)> {
        // `box_xyz` stands on its place.
        let mut all = vec![(Mesh::box_xyz(device, 8.0, 0.1, 8.0), Vec3::new(0.0, -0.1, 0.0))];
        for (w, d, at) in [(3.9, 0.45, (0.0, -1.725)), (3.9, 0.45, (0.0, 1.725)), (0.45, 3.0, (-1.725, 0.0)), (0.45, 3.0, (1.725, 0.0))] {
            all.push((Mesh::box_xyz(device, w, 0.45, d), Vec3::new(at.0, 0.0, at.1)));
        }
        all.push((Mesh::box_xyz(device, 0.8, 0.05, 0.05), Vec3::new(1.3, 0.9, 0.3)));
        all
    }

    fn see(device: &wgpu::Device, queue: &wgpu::Queue, look: Look, yard: &[(Mesh, Vec3)]) -> Ground {
        let things: Vec<Thing> = yard
            .iter()
            .map(|(m, at)| Thing { vertices: &m.vertex_buffer, indices: &m.index_buffer, range: m.indices(), base: m.base_vertex, stands: Mat4::from_translation(*at) })
            .collect();
        let mut asked = ask(device, queue, look, &things);
        device.poll(wgpu::PollType::wait_indefinitely()).expect("the look comes back");
        asked.take().expect("it was read").expect("it has come")
    }

    #[test]
    fn a_basin_is_seen_with_its_rim_and_without_the_tap_over_it() {
        let Some(gpu) = open(Ask::new("a look from above")) else { return };
        let yard = yard(&gpu.device);
        let look = Look { at: (0.0, 0.0), reach_m: 3.0, plane: 0.05, top: 2.4 };
        let seen = see(&gpu.device, &gpu.queue, look, &yard);
        let b = Basin::seen(look.corner(), look.cell_m(), DOTS as usize, seen.floor(), &seen.hangs());
        let Edge::Brim { high_m, .. } = b.edge() else { panic!("{:?}", b.edge()) };
        assert!((high_m - 0.45).abs() < 2.0e-3, "its rim is {high_m} m high");
        // 3 by 3 metres, 30 cm deep: 2,700 litres, and the arm over it takes nothing away.
        assert!((b.litres(0.3) - 2700.0).abs() < 25.0, "{} litres", b.litres(0.3));
    }

    #[test]
    fn a_line_of_sight_ends_on_what_it_meets() {
        let Some(gpu) = open(Ask::new("a line of sight")) else { return };
        let yard = yard(&gpu.device);
        let look = Look { at: (0.0, 0.0), reach_m: 3.0, plane: 1.65, top: 2.4 };
        let seen = see(&gpu.device, &gpu.queue, look, &yard);
        let eye = Vec3::new(-2.6, 1.6, 0.0);
        for (p, side) in [(Vec3::new(0.2, 0.0, 0.1), false), (Vec3::new(-1.7, 0.45, 0.2), false), (Vec3::new(-1.95, 0.2, 0.4), true)] {
            let (got, is_side) = seen.met(eye, (p - eye).normalize()).expect("it meets something");
            assert!(got.distance(p) < 0.03 && is_side == side, "{got}, a side: {is_side}, and not {p}");
        }
        assert!(seen.met(eye, Vec3::Y).is_none(), "straight up there is nothing");
    }

    #[test]
    fn half_floats_read() {
        for x in [0.0, 1.0, -2.5, 0.333_007_8, -8192.0, 6.1e-5] {
            let h = f16_to_f32(crate::renderer::atmo_luts::f32_to_f16_bits(x));
            assert!((h - x).abs() <= x.abs() * 1.0e-3 + 1.0e-7, "{x} came back as {h}");
        }
    }
}
