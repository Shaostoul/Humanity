//! SCREENS LIGHT THE ROOM (2026-12-23, docs/design/lighting.md "The light of screens"): a wall screen in a dark room
//! throws the colours of what it shows on the floor, the walls and whoever watches.
//!
//! EACH FRAME the pictures of the few nearest screens are averaged on the graphics card (assets/shaders/screen_light.wgsl)
//! and read back two or three frames later without waiting. Each screen is then a lamp like any other: it falls off
//! with distance, throws shadows, is bounced off the walls and counts for the eyes' adaptation. It sends its light the
//! way it faces, most of it straight ahead, as a flat glowing sheet does.
//!
//! engine/screens/light.rs picks the screens and hands their lamps to the frame.
//!
//! BUDGET (stated before it was built): under 0.05 ms for eight screens' means, and what eight more lamps cost the
//! surfaces they reach. Nothing is saved or sent.

use super::hand_in::TakesWork;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

use glam::Vec3;

use super::light::RoomLight;

/// Under the data folder.
pub const FILE: &str = "lighting/screen_light.ron";
/// The most screens the file may ask for.
const MOST: usize = 32;
/// Each screen's answer has a place of its own, as far apart as a buffer may be bound.
const APART: u64 = 256;
/// Readings under way at once.
const RING: usize = 4;
const FREE: u8 = 0;
const SENT: u8 = 1;
const READY: u8 = 2;
/// A real screen's dimmest and brightest white, in the render's units (`screen_white` in 80-fragment-shared.wgsl).
const WHITE: (f32, f32) = (0.0016, 0.05);
/// The lamp hangs this far in front of the glass, metres, so the screen's own body shades nothing.
const OUT_M: f32 = 0.06;

/// data/lighting/screen_light.ron.
#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub screens: usize,
    pub within_m: f32,
    pub reach_m: f32,
}

impl Tuning {
    fn parse(text: &str) -> Result<Self, String> {
        let t: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if t.screens > MOST || !(0.0..=500.0).contains(&t.within_m) || !(0.5..=100.0).contains(&t.reach_m) {
            return Err(format!("screens goes from 0 to {MOST}, within_m from 0 to 500 and reach_m from 0.5 to 100"));
        }
        Ok(t)
    }

    fn read() -> Self {
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |bytes| {
            Self::parse(std::str::from_utf8(bytes).map_err(|e| e.to_string())?)
        })
        .expect("the built-in data/lighting/screen_light.ron reads (a test reads it)")
    }
}

/// How bright a screen's white is at this exposure, in the render's units: as the screens are drawn.
pub fn white(exposure: f32) -> f32 {
    (1.0 / exposure.max(1.0e-6)).clamp(WHITE.0, WHITE.1)
}

/// The lamp a screen is: `half` its half width and half height, `mean` the mean of its picture, `white` what its white
/// sends out (`white` above, times the screen's own brightness). None for a black one.
pub fn lamp(centre: Vec3, normal: Vec3, half: (f32, f32), mean: [f32; 3], white: f32, reach_m: f32) -> Option<RoomLight> {
    let most = mean[0].max(mean[1]).max(mean[2]);
    let ahead = most * white * 4.0 * half.0 * half.1;
    (ahead > 1.0e-6).then(|| RoomLight::sheet(centre + normal * OUT_M, mean.map(|c| c / most), ahead, reach_m, normal, half))
}

struct Reading {
    buffer: wgpu::Buffer,
    state: Arc<AtomicU8>,
    /// Whose means it holds, in order.
    of: Vec<u64>,
}

pub struct ScreenLight {
    /// Settings > Graphics, and the showcase pin over it (`screen_light` "0" is off, "1" on).
    pub on: bool,
    pub pin: Option<bool>,
    tuning: Tuning,
    pipeline: Option<(wgpu::ComputePipeline, wgpu::Sampler, wgpu::Buffer)>,
    ring: Vec<Reading>,
    next: usize,
    /// reuse: not a reuse: this frame's readings, as they come; every one is of the picture as it was then.
    means: HashMap<u64, [f32; 3]>,
}

impl Default for ScreenLight {
    fn default() -> Self {
        Self { on: true, pin: None, tuning: Tuning::read(), pipeline: None, ring: Vec::new(), next: 0, means: HashMap::new() }
    }
}

impl ScreenLight {
    /// The file was saved.
    pub fn reread(&mut self) {
        self.tuning = Tuning::read();
    }

    /// The numbers, with no screens at all while it is off.
    pub fn tuning(&self) -> Tuning {
        Tuning { screens: if self.pin.unwrap_or(self.on) { self.tuning.screens } else { 0 }, ..self.tuning }
    }

    /// A screen's mean, once it has been read.
    pub fn mean(&self, id: u64) -> Option<[f32; 3]> {
        self.means.get(&id).copied()
    }

    /// Takes the readings that have come, the newest last: only the screens it was asked about are kept.
    pub fn take(&mut self) {
        let n = self.ring.len();
        for k in 0..n {
            let r = &mut self.ring[(self.next + k) % n];
            if r.state.load(Ordering::Acquire) != READY {
                continue;
            }
            let got: Vec<[f32; 4]> = match r.buffer.slice(..).get_mapped_range() {
                Ok(v) => v.chunks_exact(APART as usize).map(|b| bytemuck::pod_read_unaligned(&b[..16])).collect(),
                Err(_) => Vec::new(),
            };
            r.buffer.unmap();
            r.state.store(FREE, Ordering::Release);
            if !got.is_empty() {
                self.means = r.of.iter().zip(&got).map(|(&id, m)| (id, [m[0], m[1], m[2]])).collect();
            }
        }
    }

    /// Asks for the means of these pictures. Nothing when every reading is still on its way.
    pub fn ask(&mut self, device: &wgpu::Device, queue: &impl TakesWork, pictures: &[(u64, &wgpu::TextureView)], timer: Option<wgpu::ComputePassTimestampWrites<'_>>) {
        use wgpu::BufferUsages as U;
        let pictures = &pictures[..pictures.len().min(MOST)];
        if pictures.is_empty() {
            return;
        }
        let buffer = |label: &str, usage: U| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: MOST as u64 * APART, usage, mapped_at_creation: false });
        let (pipeline, sampler, out) = &*self.pipeline.get_or_insert_with(|| {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Screen Light Shader"),
                source: wgpu::ShaderSource::Wgsl(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/screen_light.wgsl")).into()),
            });
            (
                device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                    label: Some("Screen Light Pipeline"),
                    layout: None,
                    module: &module,
                    entry_point: Some("cs_mean"),
                    compilation_options: Default::default(),
                    cache: None,
                }),
                device.create_sampler(&wgpu::SamplerDescriptor { label: Some("Screen Light Sampler"), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() }),
                buffer("Screen Means", U::STORAGE | U::COPY_SRC),
            )
        });
        if self.ring.is_empty() {
            self.ring = (0..RING).map(|_| Reading { buffer: buffer("Screen Light Reading", U::COPY_DST | U::MAP_READ), state: Arc::new(AtomicU8::new(FREE)), of: Vec::new() }).collect();
        }
        let r = &mut self.ring[self.next];
        if r.state.load(Ordering::Acquire) != FREE {
            return;
        }
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Screen Light Encoder") });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("Screen Light Pass"), timestamp_writes: timer });
            pass.set_pipeline(pipeline);
            for (k, (_, picture)) in pictures.iter().enumerate() {
                let place = wgpu::BufferBinding { buffer: out, offset: k as u64 * APART, size: wgpu::BufferSize::new(16) };
                let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("Screen Light Bind Group"),
                    layout: &pipeline.get_bind_group_layout(0),
                    entries: &[
                        wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(picture) },
                        wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(sampler) },
                        wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Buffer(place) },
                    ],
                });
                pass.set_bind_group(0, &group, &[]);
                pass.dispatch_workgroups(1, 1, 1);
            }
        }
        encoder.copy_buffer_to_buffer(out, 0, &r.buffer, 0, MOST as u64 * APART);
        r.of = pictures.iter().map(|p| p.0).collect();
        r.state.store(SENT, Ordering::Release);
        let state = r.state.clone();
        encoder.map_buffer_on_submit(&r.buffer, wgpu::MapMode::Read, .., move |got| state.store(if got.is_ok() { READY } else { FREE }, Ordering::Release));
        queue.hand_in(encoder);
        self.next = (self.next + 1) % RING;
    }
}

impl super::Renderer {
    /// The window's exposure, which a screen's white follows.
    pub fn window_exposure(&self) -> f32 {
        self.eyes.window().exposure()
    }

    /// Asks what these screens show (`ScreenLight::ask`).
    pub fn ask_screen_light(&mut self, pictures: &[(u64, &wgpu::TextureView)]) {
        let _cost = humanity_core::frame_costs::stage("cpu.screen_light");
        let timer = self.gpu_timers.clone();
        self.screen_light.ask(&self.device, &self.queue, pictures, timer.as_ref().and_then(|t| t.compute_writes("gpu.screen_light")));
    }
}

#[cfg(all(test, feature = "native"))]
#[path = "screen_light_tests.rs"]
mod tests;
