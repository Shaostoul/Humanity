//! POST-PASSES: thin lines and the effects' particles drawn ON TOP of a frame
//! that has already been rendered.
//!
//! Extracted VERBATIM from `renderer/mod.rs` (v0.1319) under the file-size
//! ratchet, which mod.rs had outgrown badly: 5,652 lines against a 3,883
//! budget. Last of four clusters out in that pass.
//!
//! WHY THIS CLUSTER. Every function here has the same shape, and it is a
//! shape none of the main passes have: build a TRANSIENT per-frame vertex or
//! instance buffer, open a render pass that LOADS the existing colour and
//! depth, depth-TEST against the scene without writing depth, draw, submit.
//! Nothing here owns a persistent buffer except the particle pool, and
//! nothing here is on the critical path of the picture: drop the whole file
//! and the world still renders, minus its orbit rings and its rain.
//!
//! WHICH FAR PLANE decides which line function to call, and it is the one
//! thing in here that is easy to get wrong. `draw_lines_onto` uses the
//! gameplay camera, so a line more than a few hundred metres out is clipped;
//! `draw_celestial_lines_onto` uses the celestial far plane, which is what an
//! AU-scale orbit ring needs, and runs BETWEEN the celestial pass and the
//! scene pass so a ring is occluded by a planet but drawn over by the walls
//! of a room. Each function's own doc states its call position.
//!
//! NO RE-EXPORT SHIM IS NEEDED, for the same reason the other four extracted
//! files needed none: these are inherent methods on `Renderer`, resolved by
//! receiver type rather than by module path, so every call site in the crate
//! keeps working untouched. The glob import is the arrangement
//! `scene_draw.rs` and `celestial.rs` use: a child module sees its parent's
//! private items and private `use` bindings, so no `Renderer` field has to be
//! widened for the move.

use super::*;

impl Renderer {
    /// Draw world-space thin lines (orbit paths) onto an already-rendered
    /// frame. Call AFTER `render_scene_onto` so the depth buffer holds
    /// the planets — the reverse-Z depth-test (no depth-write) then
    /// occludes any segment passing behind a planet. Same camera as the
    /// scene (full view-proj + floating origin), so lines sit exactly on
    /// the bodies. Transient per-frame vertex buffer (a few thousand
    /// verts — trivial).
    ///
    /// `who`: `gpu.lines` for the live frame, `gpu.screen_lines` for a
    /// camera screen's re-render (see `render_overlay_onto`).
    pub fn draw_lines_onto(
        &self,
        camera: &Camera,
        verts: &[line::LineVertex],
        view: &wgpu::TextureView,
        who: crate::renderer::gpu_costs::SceneView,
    ) {
        let (gpu_id, cpu_id) = who.lines_ids();
        let _cost = frame_costs::stage(cpu_id);
        if verts.len() < 2 {
            return;
        }
        self.queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::bytes_of(&self.lit_uniform(camera.uniforms())),
        );
        let vbuf = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("World Line VB"),
            contents: bytemuck::cast_slice(verts),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("World Line Encoder"),
            });
        {
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("World Line Pass"),
                timestamp_writes: self.pass_timer(gpu_id),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view, depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load, // preserve stars + scene
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load, // test against the planets
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            rp.set_pipeline(&self.line_pipeline);
            rp.set_bind_group(0, &self.camera_bind_group, &[]);
            rp.set_vertex_buffer(0, vbuf.slice(..));
            rp.draw(0..verts.len() as u32, 0..1);
        }
        self.queue.hand_in(encoder);
    }

    /// Step every effect's particles by the time that passed and draw them onto an already-rendered
    /// frame (2026-12-22; before that, billboards made on the processor, v0.966). They are tested
    /// against the scene's depth and never write it; the same depth, read in the shader, is what they
    /// fade into (particle_sprites.wgsl), so the pass holds it read-only.
    ///
    /// The effects' surfaces, beams and trails (`pieces`, effect_shapes.rs) are drawn among them,
    /// everything farthest first. The one effect whose graphics time is being read gets a pass of its
    /// own, timed as `gpu.particles_one`, in its place in that order, so the picture is the same with
    /// or without it.
    pub fn draw_effects_onto(
        &mut self,
        camera: &Camera,
        effects: &mut particles::ParticleSystem,
        frames: particles::Frames,
        measured: Vec<particles::EmitterId>,
        pieces: &effect_shapes::Pieces,
        soft: bool,
        view: &wgpu::TextureView,
    ) {
        let _cost = frame_costs::stage("cpu.particles");
        self.particle_pool.show(&self.device, &self.queue, &effects.pictures);
        // (Rain and smoke are lit by a flash too: renderer/lightning.rs.)
        let sky = (glam::Vec3::from(self.open_light()) + self.lightning.round(camera.drawn_from())).to_array();
        let told = self.sky_told(camera.exposure);
        effects.prepare(&particles::Scene { frames, eye: camera.drawn_from(), look: camera.forward(), lamps: &self.cur_lights, street: self.street_light(), sky, exposure: camera.exposure, measured });
        let (sources, draws, used) = effects.told();
        let flying = !sources.is_empty() && used > 0;
        if !flying && pieces.is_empty() {
            return;
        }
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Particle Encoder") });
        if flying {
            // Claimed only when it is used: a pair of timers no pass writes reads as an old number.
            let timing = self.gpu_timers.as_deref().and_then(|t| t.compute_writes("gpu.particles_sim"));
            self.particle_pool.step(&self.device, &self.queue, &mut encoder, sources, used, told, timing);
        }
        let right = camera.right();
        let axes = (right, right.cross(camera.forward()).normalize_or_zero());
        let seen = self.paint_effects(&mut encoder, camera, axes, draws, pieces, soft, view, "gpu.particles");
        // What bends the picture bends all of it, the effects with it.
        if !pieces.bends.is_empty() {
            let timing = [(); 2].map(|_| self.gpu_timers.as_deref().and_then(|t| t.writes("gpu.bends")));
            self.bend_pass.apply(&self.device, &self.queue, &mut encoder, &self.scene.texture, &self.camera_bind_group, &seen, &pieces.bends, timing);
        }
        self.queue.hand_in(encoder);
    }

    /// THE SAME EFFECTS ONCE MORE, from another eye (2026-12-23, BUG-836): what burns and glows in the picture of a portal or
    /// a mirror (engine/mirrors.rs), between `mirror_begin` and `mirror_end` and after its see-through things. Nothing is
    /// simulated for it and nobody is asked for a flash: it is the same fire at the same moment, which was counted when it
    /// flared up. `seen` looks at them where the card has them (`ParticleSystem::told_in`, `seen_from`), and `axes` are right
    /// and up of a flat thing that faces it.
    ///
    /// Left out: what bends the picture (it needs a copy of the scene, and the picture is small), and smoke with a body (it has a
    /// million cells to work out for each eye).
    pub fn draw_effects_again(&mut self, seen: camera::OffAxis, axes: (Vec3, Vec3), draws: &[particle_pool::Draw], pieces: &effect_shapes::Pieces, soft: bool, exposure: f32, view: &wgpu::TextureView) {
        if draws.is_empty() && pieces.is_empty() {
            return;
        }
        let mut camera = Camera::new();
        (camera.off_axis, camera.exposure) = (Some(seen), exposure);
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Second Effects Encoder") });
        self.paint_effects(&mut encoder, &camera, axes, draws, pieces, soft, view, "gpu.mirror_effects");
        self.queue.hand_in(encoder);
    }

    /// The effects' particles, surfaces and strips over a picture and against its depth, farthest first. Gives back how
    /// they are seen, for what bends it afterwards.
    #[allow(clippy::too_many_arguments)]
    fn paint_effects(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        camera: &Camera,
        (right, up): (Vec3, Vec3),
        draws: &[particle_pool::Draw],
        pieces: &effect_shapes::Pieces,
        soft: bool,
        view: &wgpu::TextureView,
        timer: &'static str,
    ) -> wgpu::BindGroup {
        use effect_shapes::Next;
        // What comes from all round, without the leading light's own part. (Rain and smoke are lit by a flash too: renderer/lightning.rs.)
        let direct = glam::Vec3::from(self.cur_sun.1) * (self.cur_sun.2 * 0.5 * std::f32::consts::FRAC_1_PI);
        let round = (glam::Vec3::from(self.open_light()) + self.lightning.round(camera.drawn_from()) - direct).max(glam::Vec3::ZERO);
        // The lamps along a ring's streets stand in no list (street_light.rs).
        let street = self.street_light();
        let under_lamps = |at: Vec3| street.as_ref().map_or(Vec3::ZERO, |s| s.at(at));
        // A fire's smoke is grey, and seen from any side about half of it is lit.
        let on_smoke = (round + direct * 0.5 + under_lamps(camera.drawn_from())) * (0.4 * camera.exposure);
        self.shape_pass.write(&self.device, &self.queue, pieces, on_smoke, if soft { 1.0 } else { 0.55 });
        let again = timer == "gpu.mirror_effects";
        // Asked only while there is a smoke: it takes the bare queue, and reaching for that waits until every pass so far is finished
        // (renderer/hand_in.rs), the whole scene's among them (2026-12-25 to 2027-01-01 in every picture, smoke or none).
        if !again && !pieces.smokes.is_empty() {
            let format = self.scene_format();
            self.smoke.ready(&self.device, &self.queue, format, pieces.smokes.len());
        } else if !again && humanity_core::cores::off(16) {
            // MEASURING ONLY: the wait as it was.
            let _: &wgpu::Queue = &self.queue;
        }
        self.queue.write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&self.lit_uniform(camera.uniforms())));
        let seen = self.particle_pool.view_group(&self.device, &self.queue, right, up, &camera.projection_matrix(), soft, &self.depth_view);
        // One pass for each run of draws timed alike: one in all, or three round the measured one. A smoke has passes of its own.
        let alone = |n: &Next| matches!(n, Next::Smoke(..));
        for run in effect_shapes::farthest_first(draws, pieces).chunk_by(|a, b| a.0 == b.0 && !alone(&a.1) && !alone(&b.1)) {
            if let Next::Smoke(k, s) = run[0].1 {
                let seen = s.seen(camera, self.scene.size(), self.cur_sun, round + under_lamps(s.at), &self.cur_lights);
                if let (Some(pass), Some(seen), false) = (self.smoke.pass(), seen, again) {
                    let timers = (self.compute_pass_timer("gpu.smoke_cells"), self.pass_timer("gpu.smoke"));
                    pass.one(&self.device, &self.queue, encoder, view, &self.depth_view, s, &seen, k, timers);
                }
                continue;
            }
            let timer = if run[0].0 { "gpu.particles_one" } else { timer };
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Particle Pass"),
                timestamp_writes: self.pass_timer(timer),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &self.depth_view, depth_ops: None, stencil_ops: None }),
                ..Default::default()
            });
            for (_, next) in run {
                match next {
                    Next::Particles(d) => self.particle_pool.draw(&mut rp, &self.camera_bind_group, &seen, std::slice::from_ref(d)),
                    Next::Smoke(..) => {}
                    Next::Piece(p) => self.shape_pass.draw(&mut rp, &self.camera_bind_group, &seen, p),
                }
            }
        }
        seen
    }

    /// Orbit paths drawn with the CELESTIAL far plane (v0.451) so the AU-scale rings
    /// are not clipped by the gameplay far (~500 m) the way `draw_lines_onto` clips them.
    /// Call BETWEEN `render_celestial_onto` and `render_scene_onto`: it loads the
    /// celestial depth (so a ring passing behind a planet is occluded by that body) and
    /// the interior scene then clears depth + draws OVER the rings where home geometry
    /// exists (walls occlude the sky-rings). Same transient-VB approach as `draw_lines_onto`.
    pub fn draw_celestial_lines_onto(
        &self,
        camera: &Camera,
        verts: &[line::LineVertex],
        view: &wgpu::TextureView,
    ) {
        let _cost = frame_costs::stage("cpu.celestial_lines");
        if verts.len() < 2 {
            return;
        }
        self.queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::bytes_of(&camera.celestial_uniforms()),
        );
        let vbuf = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Celestial Line VB"),
            contents: bytemuck::cast_slice(verts),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Celestial Line Encoder"),
            });
        {
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Celestial Line Pass"),
                timestamp_writes: self.pass_timer("gpu.celestial_lines"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view, depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load, // preserve stars + bodies
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load, // test against the celestial bodies
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            rp.set_pipeline(&self.line_pipeline);
            rp.set_bind_group(0, &self.camera_bind_group, &[]);
            rp.set_vertex_buffer(0, vbuf.slice(..));
            rp.draw(0..verts.len() as u32, 0..1);
        }
        self.queue.hand_in(encoder);
    }
}
