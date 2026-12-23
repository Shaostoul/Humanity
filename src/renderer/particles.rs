//! The particle system: what is in the air, simulated on the CPU and drawn as billboards.
//!
//! What each effect is (its row of `data/particles.ron`, read live) is `particle_defs.rs`. Rain and
//! snow can run on the graphics card instead (`particles_gpu.rs`), from the same rows.
//!
//! TWO KINDS OF EMITTER. The ambient ones (leaves, dust, rain) are one of a kind, found by their
//! effect's name (`emitter_by_type_mut`) and moved about by `engine/frame_particles.rs`. Everything
//! else is started with `start`, which answers with an `EmitterId` that stays its name for as long
//! as it lives (places in the list move whenever another ends).
//!
//! TWO FRAMES (`Space`). The ambient ones are in RENDER space, which the floating origin moves under
//! them (`shift_all`). An effect on the home (a stand on the street, a campfire) is in HOME metres,
//! turned and moved to where the home is drawn as it is collected: while the ship rides its orbit,
//! shifting it as the ambient ones are shifted would throw it off the street.

use glam::{Quat, Vec3};

pub use crate::renderer::particle_defs::{EffectDefs, EmitterDef};

/// A single live particle.
#[derive(Clone)]
/// One live particle - ONLY what varies per particle (v0.1067).
///
/// It used to also carry size_start/size_end/color_start/color_end/emissive/
/// shape, all copied verbatim from the emitter def into every single particle:
/// 48 bytes of pure duplication against 32 bytes of real state, so 60% of the
/// struct was a constant repeated a million times.
///
/// That mattered because this loop is MEMORY-bound, not compute-bound. The
/// per-particle maths is a few flops; the cost is streaming the pool through
/// cache twice a frame (advance, then collect). Measured proof: adding rayon
/// across 6 cores bought only 1.25x, which is the signature of a bandwidth
/// limit rather than a compute one. Shrinking 80 bytes to 32 removes 2.5x of
/// that traffic, which is the actual lever.
///
/// The constants now come from the def at collect time, where they are read
/// once from L1 rather than fetched per particle.
struct Particle {
    position: Vec3,
    velocity: Vec3,
    age: f32,
    lifetime: f32,
}

/// Names one started emitter for as long as it lives. 0 is no name: the ambient emitters, found by
/// their effect's name.
pub type EmitterId = u64;

/// Which frame an emitter's place and its particles are in (this file's header).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Space {
    /// Render space: moved with the floating origin.
    #[default]
    Render,
    /// The home's own metres: drawn wherever the home is drawn.
    Home,
}

/// An active emitter instance in the world.
pub struct Emitter {
    id: EmitterId,
    pub emitter_type: String,
    pub position: Vec3,
    pub space: Space,
    pub active: bool,
    /// Sends its effect out in a steady stream; off, it gives only the bursts asked of it.
    pub streams: bool,
    /// This emitter's own row in place of its effect's: a stand's calmer or stronger copy.
    pub own: Option<EmitterDef>,
    /// Particles end where they reach this height (home metres): rain on a street stops at the
    /// street instead of falling through the deck into the hangar under it.
    pub floor: Option<f32>,
    /// What it takes the processor a frame, in milliseconds, smoothed. Started emitters only.
    pub cpu_ms: f32,
    /// Per-instance emission direction override (v0.1033, precipitation):
    /// the shared def says "straight down", but live wind TILTS rain -
    /// the weather-driven emitter updates this every frame. None = def.
    pub dir_override: Option<Vec3>,
    /// Per-instance spawn-rate multiplier (v0.1033): weather intensity
    /// scales drizzle -> downpour without forking the def.
    pub rate_scale: f32,
    /// Multiplies the emitter def's max_particles at runtime (v0.1060).
    /// Operator: "We could make the rain/snow/hail/whatever even denser, maybe
    /// a slider that goes fairly extreme so we can test limits?" - and the
    /// limit they were hitting is exactly this: rate_scale only ever changed
    /// the spawn RATE, while the population ceiling stayed pinned at the RON's
    /// max_particles (1600 for rain). Past that cap a higher rate buys nothing
    /// at all, which is why heavy rain looked like light rain. Scaling the cap
    /// is what actually makes a downpour.
    pub cap_scale: f32,
    particles: Vec<Particle>,
    spawn_accumulator: f32,
    rng_state: u32,
}

impl Emitter {
    fn new(emitter_type: String, position: Vec3) -> Self {
        Self {
            id: 0,
            emitter_type,
            position,
            space: Space::Render,
            active: true,
            streams: true,
            own: None,
            floor: None,
            cpu_ms: 0.0,
            dir_override: None,
            rate_scale: 1.0,
            cap_scale: 1.0,
            particles: Vec::new(),
            spawn_accumulator: 0.0,
            rng_state: (position.x.to_bits() ^ position.y.to_bits() ^ position.z.to_bits())
                .wrapping_add(42),
        }
    }

    /// Simple fast pseudo-random [0, 1)
    fn rand(&mut self) -> f32 {
        self.rng_state = self.rng_state.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.rng_state >> 9) as f32 / (1u32 << 23) as f32
    }

    fn rand_range(&mut self, min: f32, max: f32) -> f32 {
        min + self.rand() * (max - min)
    }

    /// Particle count above which the physics advance is worth handing to
    /// rayon (v0.1067). Below this the pool fits in cache and the fork/join
    /// costs more than the work: measured, a 10k pool is 0.168 ms serial, and
    /// thread wakeup alone is tens of microseconds. Small emitters - sparks,
    /// smoke puffs, the ambient dust - stay on the fast serial path.
    /// MEASURED: at 10k the parallel path was SLOWER (0.319 ms vs 0.168 ms
    /// serial) - fork/join costs more than a pool that already fits in cache.
    /// Parallelism only pays once the pool is big enough to be streaming from
    /// memory anyway.
    const PAR_THRESHOLD: usize = 50_000;

    fn tick(&mut self, dt: f32, def: &EmitterDef) {
        // ── ADVANCE (parallel above PAR_THRESHOLD) ──
        // Split into a parallel ADVANCE and a serial COMPACT. The old
        // retain_mut did both at once, which is tidy but inherently serial:
        // removal has to know the surviving order. Advancing is per-particle
        // and shares nothing, so it parallelises exactly; the compaction that
        // follows is a memmove over a Vec, which is memory-bound and cheap.
        //
        // Measured before this change: 17-20 ns per particle per frame on one
        // core, which put the practical ceiling near 50k particles at 120 fps.
        let g = def.gravity;
        let floor = self.floor.unwrap_or(f32::NEG_INFINITY);
        if self.particles.len() >= Self::PAR_THRESHOLD {
            use rayon::prelude::*;
            self.particles.par_iter_mut().for_each(|p| {
                p.age += dt;
                p.velocity += g * dt;
                p.position += p.velocity * dt;
            });
            self.particles.retain(|p| p.age < p.lifetime && p.position.y >= floor);
        } else {
            // Serial path keeps advance and removal FUSED in one pass. Splitting
            // them (as the parallel path must) costs a second walk of the array,
            // and for a pool small enough to sit in cache that second walk is
            // pure overhead - measured at 10k it turned 0.168 ms into 0.233 ms.
            // Small emitters are the common case, so they keep the fast shape.
            self.particles.retain_mut(|p| {
                p.age += dt;
                if p.age >= p.lifetime {
                    return false;
                }
                p.velocity += g * dt;
                p.position += p.velocity * dt;
                p.position.y >= floor
            });
        }

        // Spawn new particles
        if self.active && self.streams {
            let cap = self.cap(def);
            // ── STEADY-STATE RATE CLAMP (v0.1064) ──
            // Operator: "the rain kinda pulses from heavy to light to heavy. It
            // should be consistent."
            //
            // A pool of N particles each living L seconds can only sustain N/L
            // spawns per second - that is what steady state MEANS. Asking for
            // more does not make denser rain; it fills the pool in a burst, the
            // cap then blocks all spawning, the whole cohort dies together
            // because they were born together, and the cycle repeats. That is
            // the pulse, and raising precip_density made it worse by widening
            // the gap between the requested rate and the sustainable one.
            //
            // Clamping the rate to the sustainable value keeps the pool full
            // AND lets ages spread out, so deaths become uniform and the fall
            // looks continuous. Density still rises with the cap, which is the
            // knob that actually adds rain.
            let life_avg = ((def.lifetime_min + def.lifetime_max) * 0.5).max(0.05);
            let sustainable = cap as f32 / life_avg;
            let want_rate = def.spawn_rate * self.rate_scale.max(0.0);
            self.spawn_accumulator += want_rate.min(sustainable) * dt;
            while self.spawn_accumulator >= 1.0 && self.particles.len() < cap {
                self.spawn_accumulator -= 1.0;
                self.spawn_particle(def);
            }
        }
    }

    /// The most particles it may have alive.
    fn cap(&self, def: &EmitterDef) -> usize {
        ((def.max_particles as f32) * self.cap_scale.max(0.0)) as usize
    }

    /// Its name (`ParticleSystem::start`); 0 for an ambient one.
    pub fn id(&self) -> EmitterId {
        self.id
    }

    /// How many particles are alive.
    pub fn alive(&self) -> usize {
        self.particles.len()
    }

    fn spawn_particle(&mut self, def: &EmitterDef) {
        let lifetime = self.rand_range(def.lifetime_min, def.lifetime_max);
        let speed = self.rand_range(def.speed_min, def.speed_max);

        // Random direction within cone
        let spread_rad = def.spread_angle_deg.to_radians();
        let theta = self.rand() * std::f32::consts::TAU;
        let phi = self.rand() * spread_rad;
        let sin_phi = phi.sin();
        let local_dir = Vec3::new(sin_phi * theta.cos(), phi.cos(), sin_phi * theta.sin());

        // Rotate local direction to align with emitter direction
        // (instance override wins - wind-tilted precipitation).
        let up = self.dir_override.unwrap_or(def.direction).normalize_or_zero();
        let velocity = if up.length_squared() < 0.001 {
            // Omnidirectional
            let rx = self.rand() * 2.0 - 1.0;
            let ry = self.rand() * 2.0 - 1.0;
            let rz = self.rand() * 2.0 - 1.0;
            Vec3::new(rx, ry, rz).normalize_or_zero() * speed
        } else {
            // Build rotation from Y-axis to emitter direction
            let right = up.cross(Vec3::Z).normalize_or_zero();
            let right = if right.length_squared() < 0.001 { up.cross(Vec3::X).normalize() } else { right };
            let forward = right.cross(up).normalize();
            (right * local_dir.x + up * local_dir.y + forward * local_dir.z).normalize() * speed
        };

        // Volume jitter (v0.966): random point in a cube of spawn_radius
        // (slight corner bias is fine for ambience).
        let jitter = if def.spawn_radius > 0.0 {
            Vec3::new(
                self.rand() * 2.0 - 1.0,
                self.rand() * 2.0 - 1.0,
                self.rand() * 2.0 - 1.0,
            ) * def.spawn_radius
        } else {
            Vec3::ZERO
        };
        self.particles.push(Particle {
            position: self.position + jitter,
            velocity,
            age: 0.0,
            lifetime,
        });
    }

    /// Collect vertex data for GPU upload; `streak_s` is the emitter def's
    /// motion-blur seconds (0 = round sprites). Parallel above the same threshold: this is a
    /// pure map with no shared state, and it was HALF the measured per-particle
    /// cost (the colour lerp plus the struct write).
    fn collect_vertices(&self, streak_s: f32, def: &EmitterDef, frame: Placed, out: &mut Vec<ParticleVertexData>) {
        if self.particles.len() >= Self::PAR_THRESHOLD {
            use rayon::prelude::*;
            out.par_extend(self.particles.par_iter().map(|p| Self::vertex_for(p, streak_s, def, frame)));
            return;
        }
        out.extend(self.particles.iter().map(|p| Self::vertex_for(p, streak_s, def, frame)));
    }

    /// One particle's vertex data. Extracted so the serial and parallel paths
    /// cannot drift apart.
    fn vertex_for(p: &Particle, streak_s: f32, def: &EmitterDef, frame: Placed) -> ParticleVertexData {
        let t = (p.age / p.lifetime).clamp(0.0, 1.0);
        let size = def.size_start + (def.size_end - def.size_start) * t;
        let color = [
            def.color_start[0] + (def.color_end[0] - def.color_start[0]) * t,
            def.color_start[1] + (def.color_end[1] - def.color_start[1]) * t,
            def.color_start[2] + (def.color_end[2] - def.color_start[2]) * t,
            def.color_start[3] + (def.color_end[3] - def.color_start[3]) * t,
        ];
        let (at, s) = match frame {
            None => (p.position, p.velocity * streak_s),
            Some((rot, off)) => (rot * p.position + off, rot * (p.velocity * streak_s)),
        };
        ParticleVertexData {
            position: at.to_array(),
            color,
            size_emissive: [size, def.emissive, def.shape],
            stretch: s.to_array(),
        }
    }
}

/// GPU vertex data for a single particle (matches shader ParticleVertex).
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ParticleVertexData {
    pub position: [f32; 3],
    pub color: [f32; 4],
    pub size_emissive: [f32; 3],
    /// World-space motion vector (velocity * streak seconds, v0.1036):
    /// the shader stretches the billboard along its screen projection.
    /// Zero = classic round sprite.
    pub stretch: [f32; 3],
}

/// Where the home is drawn: its turn and its offset. None for what is in render space already.
type Placed = Option<(Quat, Vec3)>;

/// One draw of the frame's particles: a run of them that share a way of being laid on the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParticleBatch {
    pub first: u32,
    pub count: u32,
    pub additive: bool,
    /// The one emitter whose graphics time is being read this frame (`ParticleDraws::measured`).
    pub measured: bool,
}

/// This frame's particles, farthest emitter first, so smoke in front of a fire covers it and smoke
/// behind it does not. The buffer is filled again every frame and kept only for its room.
#[derive(Default)]
pub struct ParticleDraws {
    pub verts: Vec<ParticleVertexData>,
    pub batches: Vec<ParticleBatch>,
}

impl ParticleDraws {
    fn push(&mut self, first: usize, additive: bool, measured: bool) {
        let count = (self.verts.len() - first) as u32;
        if count == 0 {
            return;
        }
        match self.batches.last_mut() {
            Some(b) if b.additive == additive && b.measured == measured => b.count += count,
            _ => self.batches.push(ParticleBatch { first: first as u32, count, additive, measured }),
        }
    }
}

/// The main particle system managing all emitters.
#[derive(Default)]
pub struct ParticleSystem {
    /// What each effect is (`particle_defs.rs`).
    pub defs: EffectDefs,
    pub emitters: Vec<Emitter>,
    started: EmitterId,
    draws: ParticleDraws,
}

/// How quickly an emitter's shown processor time follows the measured one.
const COST_FOLLOW: f32 = 0.1;

impl ParticleSystem {
    pub fn new() -> Self {
        Self::default()
    }

    /// Spawn a new ambient emitter at a position in render space (`emitter_by_type_mut` finds it
    /// again). Returns the emitter index.
    pub fn spawn(&mut self, emitter_type: &str, position: Vec3) -> usize {
        let idx = self.emitters.len();
        self.emitters.push(Emitter::new(emitter_type.to_string(), position));
        idx
    }

    /// Start an effect at a place, and say its name for `get_mut` and `end`. An effect that goes off
    /// all at once (a `burst` in its row) waits for `burst`.
    pub fn start(&mut self, emitter_type: &str, position: Vec3, space: Space) -> EmitterId {
        self.started += 1;
        let mut e = Emitter::new(emitter_type.to_string(), position);
        e.id = self.started;
        e.space = space;
        e.rng_state = e.rng_state.wrapping_add((self.started as u32).wrapping_mul(2_654_435_761));
        e.streams = self.defs.get(emitter_type).is_none_or(|d| d.burst == 0);
        self.emitters.push(e);
        self.started
    }

    /// A started emitter; None once it has ended.
    pub fn get_mut(&mut self, id: EmitterId) -> Option<&mut Emitter> {
        self.emitters.iter_mut().find(|e| e.id == id && id != 0)
    }

    /// Let a started emitter send its burst out now. False when it has ended or its row has none.
    /// Who asks for it has asked the flash guard first (`flash_guard.rs`).
    pub fn burst(&mut self, id: EmitterId) -> bool {
        let defs = &self.defs;
        let Some(e) = self.emitters.iter_mut().find(|e| e.id == id && id != 0) else { return false };
        let own = e.own.take();
        let Some(def) = own.as_ref().or_else(|| defs.get(&e.emitter_type)) else { return false };
        let n = def.burst.min(e.cap(def).saturating_sub(e.particles.len()));
        for _ in 0..n {
            e.spawn_particle(def);
        }
        let went = def.burst > 0;
        e.own = own;
        went
    }

    /// End a started emitter: nothing more comes out, and what is in the air lives out its time.
    pub fn end(&mut self, id: EmitterId) {
        if let Some(e) = self.get_mut(id) {
            e.active = false;
        }
    }

    /// End a started emitter and clear what it has in the air, now.
    pub fn remove(&mut self, id: EmitterId) {
        self.emitters.retain(|e| e.id != id || id == 0);
    }

    /// Advance all particles by dt seconds.
    pub fn tick(&mut self, dt: f32) {
        let defs = &self.defs;
        self.emitters.retain_mut(|emitter| {
            let began = (emitter.id != 0).then(std::time::Instant::now);
            let own = emitter.own.take();
            let known = match own.as_ref().or_else(|| defs.get(&emitter.emitter_type)) {
                Some(def) => {
                    emitter.tick(dt, def);
                    true
                }
                None => false,
            };
            emitter.own = own;
            if let Some(began) = began {
                // This frame's step; collecting them (`collect`) adds its own part after it.
                let ms = began.elapsed().as_secs_f32() * 1000.0;
                emitter.cpu_ms += (ms - emitter.cpu_ms) * COST_FOLLOW;
            }
            // Remove emitters that are inactive with no live particles
            known && (emitter.active || !emitter.particles.is_empty())
        });
    }

    /// An effect's live row (v0.1068): the GPU path builds its uniform from the SAME row the CPU
    /// path uses, so the two never drift.
    pub fn def(&self, name: &str) -> Option<&EmitterDef> {
        self.defs.get(name)
    }

    /// The ambient emitter of an effect (leaves, dust, rain are one of a kind, managed by their
    /// effect's name because emitter INDICES are unstable across tick()'s retain). Never a started
    /// one: a stand showing rain on the street is not the weather's rain.
    pub fn emitter_by_type_mut(&mut self, t: &str) -> Option<&mut Emitter> {
        self.emitters.iter_mut().find(|e| e.id == 0 && e.emitter_type == t)
    }

    /// Shift every render-space particle + emitter by a delta (v0.966): the
    /// floating origin rebases render space around the camera, so
    /// world-anchored ambience must move opposite the ship each frame or it
    /// teleports with you (the camera-pinned test-light lesson). What stands on the home is in the
    /// home's metres, which do not move.
    pub fn shift_all(&mut self, delta: Vec3) {
        for e in self.emitters.iter_mut().filter(|e| e.space == Space::Render) {
            e.position += delta;
            for p in &mut e.particles {
                p.position += delta;
            }
        }
    }

    /// Drop everything in render space (an FTL jump moved it too far to shift). The home came along
    /// on the jump, and so does what stands on it.
    pub fn clear(&mut self) {
        self.emitters.retain(|e| e.space == Space::Home);
    }

    /// Work out this frame's particles for drawing (`draws`): every emitter's, farthest first from
    /// `eye` (render space), what stands on the home put where the home is drawn (`home`: its turn
    /// and its offset). `measured` is the emitter whose graphics time is read this frame: it gets
    /// draws of its own, in its own place in the order, so reading it changes nothing on screen.
    pub fn collect(&mut self, home: (Quat, Vec3), eye: Vec3, measured: Option<EmitterId>) {
        self.draws.verts.clear();
        self.draws.batches.clear();
        let mut order: Vec<(f32, usize)> = Vec::with_capacity(self.emitters.len());
        for (i, e) in self.emitters.iter().enumerate() {
            if e.particles.is_empty() {
                continue;
            }
            let at = if e.space == Space::Home { home.0 * e.position + home.1 } else { e.position };
            let reach = e.own.as_ref().or_else(|| self.defs.get(&e.emitter_type)).map_or(0.0, |d| d.spawn_radius);
            // Around the eye (rain, drifting leaves) is nearest of all: in front of everything.
            order.push(((at.distance(eye) - reach).max(0.0), i));
        }
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, i) in order {
            let e = &mut self.emitters[i];
            let began = (e.id != 0).then(std::time::Instant::now);
            let Some(def) = e.own.as_ref().or_else(|| self.defs.get(&e.emitter_type)) else { continue };
            let frame = (e.space == Space::Home).then_some(home);
            let first = self.draws.verts.len();
            e.collect_vertices(def.streak_stretch, def, frame, &mut self.draws.verts);
            self.draws.push(first, def.blend_additive, e.id != 0 && measured == Some(e.id));
            if let Some(began) = began {
                e.cpu_ms += began.elapsed().as_secs_f32() * 1000.0 * COST_FOLLOW;
            }
        }
    }

    /// What `collect` worked out.
    pub fn draws(&self) -> &ParticleDraws {
        &self.draws
    }
}

impl ParticleVertexData {
    /// Per-INSTANCE vertex layout for the billboard pipeline (v0.966): one
    /// instance per particle; the quad corners come from vertex_index.
    pub fn instance_layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<ParticleVertexData>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: 12,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x4,
                },
                wgpu::VertexAttribute {
                    offset: 28,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: 40,
                    shader_location: 3,
                    format: wgpu::VertexFormat::Float32x3,
                },
            ],
        }
    }
}

/// Build the particle billboard pipeline pair (alpha, additive) + the
/// frame-uniform bind group layout. Mirrors build_line_pipeline's shape:
/// reverse-Z depth test, no depth write, drawn as a post-pass onto the
/// rendered frame.
pub fn build_particle_pipelines(
    device: &wgpu::Device,
    scene_format: wgpu::TextureFormat,
    camera_bgl: &wgpu::BindGroupLayout,
) -> (wgpu::RenderPipeline, wgpu::RenderPipeline, wgpu::BindGroupLayout) {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("Particle Shader"),
        source: wgpu::ShaderSource::Wgsl(super::tone_curve::with_curve(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/particles.wgsl"))).into()),
    });
    let frame_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("Particle Frame BGL"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("Particle Pipeline Layout"),
        bind_group_layouts: &[Some(camera_bgl), Some(&frame_bgl)],
        immediate_size: 0,
    });
    let build = |label: &str, entry: &str, blend: wgpu::BlendState| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(ParticleVertexData::instance_layout())],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some(entry),
                targets: &[Some(wgpu::ColorTargetState {
                    format: scene_format,
                    blend: Some(blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            // Reverse-Z like the line pipeline: test against the scene,
            // never write (particles must not occlude each other).
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Greater),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        })
    };
    let alpha = build(
        "Particle Pipeline (alpha)",
        "fs_main",
        wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent::OVER,
        },
    );
    let additive = build(
        "Particle Pipeline (additive)",
        "fs_add",
        wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent::OVER,
        },
    );
    (alpha, additive, frame_bgl)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def() -> EmitterDef {
        EmitterDef { spawn_rate: 100.0, max_particles: 1000, ..Default::default() }
    }

    /// v0.1033 precipitation controls: the per-instance rate multiplier
    /// scales emission, and the direction override retargets the cone.
    #[test]
    fn rate_scale_and_dir_override_drive_the_instance() {
        let d = def();
        let mut full = Emitter::new("t".into(), Vec3::ZERO);
        let mut half = Emitter::new("t".into(), Vec3::ZERO);
        half.rate_scale = 0.5;
        full.tick(1.0, &d);
        half.tick(1.0, &d);
        assert_eq!(full.particles.len(), 100);
        assert_eq!(half.particles.len(), 50, "rate_scale must halve emission");
        // Override: emit straight -X; every velocity should lean -X.
        let mut tilted = Emitter::new("t".into(), Vec3::ZERO);
        tilted.dir_override = Some(Vec3::new(-1.0, 0.0, 0.0));
        tilted.tick(1.0, &d);
        for p in &tilted.particles {
            assert!(p.velocity.x < 0.0, "override ignored: {:?}", p.velocity);
        }
        // Zero scale = no emission at all (indoors-later posture).
        let mut off = Emitter::new("t".into(), Vec3::ZERO);
        off.rate_scale = 0.0;
        off.tick(1.0, &d);
        assert!(off.particles.is_empty());
    }

    /// A system with the shipped effects.
    fn shipped() -> ParticleSystem {
        let mut ps = ParticleSystem::new();
        ps.defs.load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
        ps
    }

    /// The vertices an emitter gives, where it stands.
    fn verts(e: &Emitter, streak_s: f32, d: &EmitterDef) -> Vec<ParticleVertexData> {
        let mut out = Vec::new();
        e.collect_vertices(streak_s, d, None, &mut out);
        out
    }

    /// v0.1036 streaks: the shipped defs parse with the field (rain
    /// streaked, snow round via the serde default), and collected
    /// vertices carry velocity * streak seconds.
    #[test]
    fn shipped_defs_parse_streak_and_vertices_carry_it() {
        let ps = shipped();
        assert!(ps.def("rain").unwrap().streak_stretch > 0.0, "rain streaks");
        assert_eq!(ps.def("snow").unwrap().streak_stretch, 0.0, "snow stays round");
        // Vertex packing: stretch = velocity * streak seconds.
        let mut d = def();
        d.speed_min = 10.0;
        d.speed_max = 10.0;
        d.direction = Vec3::new(0.0, -1.0, 0.0);
        d.spread_angle_deg = 0.0;
        let mut e = Emitter::new("t".into(), Vec3::ZERO);
        e.tick(0.1, &d);
        let streaked = verts(&e, 0.05, &d);
        assert!(!streaked.is_empty());
        for v in &streaked {
            let mag = (v.stretch[0].powi(2) + v.stretch[1].powi(2) + v.stretch[2].powi(2)).sqrt();
            assert!((mag - 0.5).abs() < 0.05, "10 m/s * 0.05 s should be ~0.5 m, got {mag}");
        }
        assert!(verts(&e, 0.0, &d).iter().all(|v| v.stretch == [0.0; 3]));
    }

    /// WHAT STANDS ON THE HOME STAYS ON THE HOME (the effects row, 2026-12-22): the floating origin
    /// moves 300 m under it and an FTL jump clears render space, and the flame still draws where the
    /// home is drawn, turned as the home is turned, its particles' streaks with it.
    /// Seen red 2026-12-22 with `shift_all` moving every emitter: "the flame left the street".
    #[test]
    fn an_effect_on_the_home_is_drawn_where_the_home_is_drawn() {
        let mut ps = shipped();
        let at = Vec3::new(-3.5, 0.8, 40.0);
        let id = ps.start("fire", at, Space::Home);
        let _ = ps.spawn("dust", Vec3::ZERO);
        ps.tick(0.5);
        ps.shift_all(Vec3::new(300.0, 0.0, -50.0));
        let home = (Quat::from_rotation_y(1.1), Vec3::new(20.0, -4.0, 7.0));
        let want = home.0 * at + home.1;
        ps.clear();
        assert_eq!(ps.emitters.len(), 1, "the dust is gone, the flame is not");
        assert!(ps.emitter_by_type_mut("fire").is_none(), "a started fire is not the ambient one");
        ps.collect(home, Vec3::ZERO, None);
        assert!(!ps.draws().verts.is_empty());
        for v in &ps.draws().verts {
            let d = Vec3::from_array(v.position).distance(want);
            assert!(d < 1.5, "the flame left the street: {d} m from its stand");
        }
        assert!(ps.get_mut(id).is_some_and(|e| e.cpu_ms > 0.0), "its cost is read");
    }

    /// AN EXPLOSION GOES OFF ALL AT ONCE, AND ONLY WHEN IT IS TOLD TO: started, it sends nothing out;
    /// a burst sends its whole row out in that instant; and with nothing more asked for it burns out.
    /// Seen red 2026-12-22 with a started explosion left streaming: "nothing before it is told to", 20.
    #[test]
    fn a_burst_comes_out_at_once_and_only_when_asked() {
        let mut ps = shipped();
        let burst = ps.def("explosion").unwrap().burst;
        assert!(burst > 100, "the explosion is a burst: {burst}");
        let id = ps.start("explosion", Vec3::ZERO, Space::Render);
        ps.tick(1.0);
        assert_eq!(ps.get_mut(id).unwrap().alive(), 0, "nothing before it is told to");
        assert!(ps.burst(id));
        assert_eq!(ps.get_mut(id).unwrap().alive(), burst);
        for _ in 0..20 {
            ps.tick(0.1);
        }
        assert_eq!(ps.get_mut(id).unwrap().alive(), 0, "burnt out");
        let steady = ps.start("fire", Vec3::ZERO, Space::Render);
        assert!(!ps.burst(steady), "a steady effect has no burst to give");
        ps.end(id);
        ps.tick(0.1);
        assert!(ps.get_mut(id).is_none() && !ps.burst(id), "ended");
    }

    /// RAIN ON THE STREET STOPS AT THE STREET: with a floor, nothing is left under it, and without
    /// one it falls on.
    /// Seen red 2026-12-22 with the floor not read: "a drop at -7.9 m under the street".
    #[test]
    fn particles_end_at_the_floor() {
        let lowest = |floor: Option<f32>| {
            let mut e = Emitter::new("t".into(), Vec3::new(0.0, 2.5, 0.0));
            e.floor = floor;
            let d = EmitterDef { direction: Vec3::NEG_Y, speed_min: 9.0, speed_max: 9.0, lifetime_min: 2.0, lifetime_max: 2.0, spread_angle_deg: 0.0, ..def() };
            for _ in 0..30 {
                e.tick(0.04, &d);
            }
            assert!(e.alive() > 0);
            e.particles.iter().map(|p| p.position.y).fold(f32::INFINITY, f32::min)
        };
        let low = lowest(Some(0.0));
        assert!(low >= 0.0, "a drop at {low:.1} m under the street");
        assert!(lowest(None) < -5.0);
    }

    /// THE FARTHEST IS DRAWN FIRST, and reading one emitter's cost gives it a draw of its own without
    /// changing the order anything is drawn in. Seen red 2026-12-22 with the emitters in the order
    /// they were started: "farthest first".
    #[test]
    fn the_farthest_effect_is_drawn_first_and_measuring_one_changes_no_order() {
        let mut ps = shipped();
        let eye = Vec3::ZERO;
        let near = ps.start("smoke", Vec3::new(0.0, 0.0, 2.0), Space::Render);
        let mid = ps.start("fire", Vec3::new(0.0, 0.0, 12.0), Space::Render);
        let _far = ps.start("smoke", Vec3::new(0.0, 0.0, 24.0), Space::Render);
        ps.tick(0.5);
        let read = |ps: &mut ParticleSystem, m| {
            ps.collect((Quat::IDENTITY, Vec3::ZERO), eye, m);
            (ps.draws().verts.iter().map(|v| v.position[2]).collect::<Vec<_>>(), ps.draws().batches.clone())
        };
        let (plain, batches) = read(&mut ps, None);
        assert!(plain.first().unwrap() > &20.0 && plain.last().unwrap() < &4.0, "farthest first");
        assert_eq!(batches.iter().map(|b| b.additive).collect::<Vec<_>>(), [false, true, false], "smoke, fire, smoke");
        let (measured, with) = read(&mut ps, Some(mid));
        assert_eq!(plain, measured, "the same particles in the same order");
        assert_eq!(with.iter().map(|b| b.measured).collect::<Vec<_>>(), [false, true, false]);
        assert_eq!(with.iter().map(|b| b.count).sum::<u32>() as usize, plain.len());
        ps.remove(near);
        assert_eq!(ps.emitters.len(), 2);
    }
}

#[cfg(test)]
mod perf_probe {
    use super::*;

    /// MEASURED particle-budget probe (v0.1066). Ignored by default - it is a
    /// timing measurement, not an assertion, and timings do not belong in a
    /// gate. Run it deliberately:
    ///   cargo test --features native --lib perf_probe -- --ignored --nocapture
    ///
    /// It exists because "what is our particle ceiling" is a question the
    /// operator asks and the honest answer needs a number, not an estimate:
    /// draw submission is O(1) here (one instanced draw for all alpha
    /// particles), bandwidth is trivial, so the CPU update+collect loop is the
    /// real serial cost and this is what measures it.
    #[test]
    #[ignore]
    fn particle_update_cost_per_frame() {
        let def = EmitterDef {
            max_particles: 1_000_000,
            spawn_rate: 1.0e9,
            lifetime_min: 100.0,
            lifetime_max: 100.0,
            speed_min: 1.0,
            speed_max: 2.0,
            ..Default::default()
        };
        for n in [10_000usize, 100_000, 1_000_000] {
            let mut e = Emitter::new("probe".to_string(), Vec3::ZERO);
            e.cap_scale = 1.0;
            // Fill the pool DIRECTLY. Going through tick() cannot get there:
            // the v0.1065 steady-state clamp deliberately limits spawning to
            // cap/lifetime per second, which is the point of it.
            for _ in 0..n {
                e.spawn_particle(&def);
            }
            assert_eq!(e.particles.len(), n, "pool did not fill");
            let t0 = std::time::Instant::now();
            let frames = 30;
            let mut sink = 0usize;
            for _ in 0..frames {
                e.tick(1.0 / 60.0, &def);
                let mut out = Vec::new();
                e.collect_vertices(0.0, &def, None, &mut out);
                sink += out.len();
            }
            let ms = t0.elapsed().as_secs_f64() * 1000.0 / frames as f64;
            println!(
                "[ParticleProbe] {:>9} particles -> {:.3} ms/frame update+collect ({} sink)",
                n, ms, sink
            );
        }
    }
}
