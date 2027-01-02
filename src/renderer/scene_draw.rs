//! The SCENE passes: the draw loops that put the near world (the ship, the
//! home, props, vegetation, water, holograms) on a target, plus the two
//! screen-space passes that finish that image.
//!
//! Extracted VERBATIM from `renderer/mod.rs` (v0.1319) under the file-size
//! ratchet, which mod.rs had outgrown badly: 5,652 lines against a 3,883
//! budget. Second of four clusters out in that pass.
//!
//! WHY THIS CLUSTER. Read it top to bottom and it is one story: build the
//! per-object uniforms (`upload_object_uniforms`), then draw the opaque list
//! class by class (`draw_opaque_objects`), then the same onto a caller's
//! target (`render_scene_onto`, from as many cores as there are: scene_share.rs), then the transparent list over it
//! (`render_transparent_onto`), then the overlay slot that ignores depth
//! (`render_overlay_onto`), then god rays over the finished colour
//! (`render_godrays_onto`). `render_scene` and `render`
//! are the whole-frame convenience wrappers around that sequence. Nothing
//! here configures a device, registers a material or knows what a planet is.
//!
//! THE CELESTIAL PASS IS NOT HERE, on purpose. It draws the far world at
//! planet scale with its own far plane, its own uniform packing and its own
//! shadow and cloud work, and it is long enough to be its own file:
//! `renderer/celestial.rs`. The one rule that spans the two files is the
//! ORDER the frame loop calls them in, which each function's own doc states.
//!
//! TWO CLASS RULES LIVE IN `things_in_order` (scene_share.rs) and are the reason a
//! list is drawn class by class rather than as it stands. Every megashader PSO
//! compiles ONE fragment class entry (see `pipeline.rs` `ShaderClass` and
//! `PSO_REGISTRY`), so a draw must pick its pipeline by the object's class or
//! it renders through an entry that has no branch for its material type -
//! visibly wrong, with no error in release. And a shell, cloud or water
//! material in an OPAQUE list is a caller bug, which the debug assert names
//! rather than letting it pass silently.
//!
//! NO RE-EXPORT SHIM IS NEEDED, for the same reason `materials.rs`,
//! `capture.rs` and `surface.rs` needed none: these are inherent methods on
//! `Renderer`, resolved by receiver type rather than by module path, so every
//! call site in the crate keeps working untouched.
//!
//! The glob import below is deliberate and is the arrangement
//! `tree_mesh`/`tree_species` already uses: a child module can see its
//! parent's private items AND its parent's private `use` bindings, so the
//! ~20 names this file needs (`Camera`, `RenderObject`, `MAX_OBJECTS`,
//! `ObjectUniforms`, `ShaderClass`, `frame_costs`, the glam types, ...)
//! arrive through one line instead of a list that would go stale on every
//! edit, and no `Renderer` field has to be widened to `pub(super)`.

use super::*;

impl Renderer {
    /// Batched object-uniform upload (v0.891): build every per-object uniform
    /// block in ONE staging vec and issue ONE queue.write_buffer, instead of a
    /// queue call per object. At 3000+ terrain patches the per-call overhead
    /// (per-call validation + copy scheduling) dominated CPU frame time.
    /// `pub(super)` only because the celestial pass (celestial.rs) and the
    /// instanced path (mod.rs) upload their own object blocks through it: it
    /// was private while all three lived in one file, and this is one of the
    /// two privacy widenings the v0.1319 move cost.
    pub(super) fn upload_object_uniforms<'a>(&self, objects: impl Iterator<Item = &'a RenderObject>) {
        self.upload_object_uniforms_motion(objects, None);
    }

    /// `upload_object_uniforms` with each object's PREVIOUS model matrix for the motion target
    /// (renderer/taa.rs): `motion` is (the celestial list?, how many leading objects are this
    /// view's opaque colour draws), whose previous models come from the motion book; every other
    /// object (shadow casters, the transparent list, an off-screen view) carries its own model.
    pub(super) fn upload_object_uniforms_motion<'a>(&self, objects: impl Iterator<Item = &'a RenderObject>, motion: Option<(bool, usize)>) {
        const ALIGN: usize = 256;
        // Room for all of them at once (the lists know their length): growing to it moved the whole block five times a view.
        let mut staging: Vec<u8> = Vec::with_capacity(ALIGN * objects.size_hint().0.min(MAX_OBJECTS));
        for (i, obj) in objects.enumerate() {
            if i >= MAX_OBJECTS {
                break;
            }
            let clean =
                Mat4::from_scale_rotation_translation(obj.scale, obj.rotation, obj.position);
            // Normal matrix from the CLEAN transform - the fade smuggled into
            // the w row below would corrupt the inverse.
            let normal_matrix = clean.inverse().transpose();
            // LOD crossfade (v0.920) rides model[0].w; the vertex shader
            // rebuilds the homogeneous w after transforming, so this slot is
            // free per-object metadata (see RenderObject::fade).
            let mut model = clean;
            model.x_axis.w = obj.fade;
            // Beside it, what its mesh tells the vertex step (mesh::Mesh::told).
            model.y_axis.w = self.meshes.get(obj.mesh).map_or(0.0, |m| m.told);
            let list = motion.filter(|(_, n)| i < *n).map(|(celestial, _)| celestial);
            let prev = self.taa_prev_model(obj.mesh, clean, list);
            let uniforms = ObjectUniforms {
                model: model.to_cols_array_2d(),
                normal_matrix: normal_matrix.to_cols_array_2d(),
                prev_model: prev.to_cols_array_2d(),
            };
            // Pad the previous slot out to the 256-byte dynamic-offset
            // alignment, then append this 128-byte block.
            staging.resize(i * ALIGN, 0);
            staging.extend_from_slice(bytemuck::bytes_of(&uniforms));
        }
        if !staging.is_empty() {
            self.queue.write_buffer(&self.object_buffer, 0, &staging);
        }
    }

    /// The camera uniform for one of the main view's colour passes: the lit uniform with this
    /// frame's jitter and previous view-projection (renderer/taa.rs `taa_camera`; none for an
    /// off-screen view or after the resolve).
    pub(super) fn colour_uniform(&self, camera: &Camera) -> camera::CameraUniforms {
        let mut u = self.lit_uniform(camera.uniforms());
        // The shader's "up": the row the celestial pass writes `aerial_up` to.
        u.light_cone_inner[3][1..].copy_from_slice(&camera.sky_up.to_array());
        self.taa_camera(&mut u, false);
        u
    }

    /// Render a frame with the given camera and objects.
    pub fn render(&self, camera: &Camera, objects: &[RenderObject]) -> Result<(), surface::SurfaceError> {
        let (output, _view) = self.render_scene(camera, objects)?;
        self.queue.present(output);
        Ok(())
    }

    /// Render the 3D scene and return the surface texture + view for further
    /// overlay rendering (e.g., egui). Caller must present it (`queue.present(output)`, wgpu 30)
    /// after all overlay passes are complete.
    pub fn render_scene(
        &self,
        camera: &Camera,
        objects: &[RenderObject],
    ) -> Result<(wgpu::SurfaceTexture, wgpu::TextureView), surface::SurfaceError> {
        // Update camera uniforms
        self.queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::bytes_of(&self.colour_uniform(camera)),
        );

        let output = surface::next_texture(self.live_surface()?)?;
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        {
            let [motion, near, surf] = self.motion_attachments(taa::MotionLoad::Clear);
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Main Render Pass"),
                timestamp_writes: self.pass_timer("gpu.scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view, depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        // A dark blue-grey as it shows, written as the light that shows so.
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: tone_curve::tone_curve_inverse(0.1) as f64,
                            g: tone_curve::tone_curve_inverse(0.1) as f64,
                            b: tone_curve::tone_curve_inverse(0.15) as f64,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                }), motion, near, surf],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0.0), // reverse-Z: clear to 0 (farthest)
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });

            // Slot 1: zero per-instance data for classic draws (increment 2).
            render_pass.set_vertex_buffer(1, self.dummy_instance_buf.slice(..));
            render_pass.set_bind_group(0, &self.camera_bind_group, &[]);

            // One batched object-uniform upload (v0.891).
            self.upload_object_uniforms_motion(objects.iter(), Some((false, objects.len())));

            // The list may carry surfaces, vegetation and terrain (P3): one
            // pass per class present, each through its own class PSO.
            self.draw_opaque_objects(&mut render_pass, objects, &(0..0), "scene opaque pass");
        }

        self.queue.hand_in(encoder);
        Ok((output, view))
    }

    /// Draw an OPAQUE object list into `pass`, all but the objects `colour_skip` names by their place (shadow-only ones: the
    /// sun's shadow pass draws those, never a colour pass). In which order and through which pipelines:
    /// `things_in_order` (scene_share.rs). Group 0 and the pass's own state are the caller's; the objects' numbers must be
    /// in the object buffer. `pub(super)` because the celestial pass (celestial.rs) draws its planet-sized list through it.
    pub(super) fn draw_opaque_objects(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        objects: &[RenderObject],
        colour_skip: &std::ops::Range<usize>,
        site: &str,
    ) {
        let things = self.things_in_order(objects, |i| !colour_skip.contains(&i), site);
        self.draw_in_order(pass, &things);
    }

    /// Render 3D objects onto an already-acquired surface texture.
    /// Uses LoadOp::Load to preserve existing content (e.g. stars rendered first).
    ///
    /// `who` says whose frame this pass is, which decides the cost keys it
    /// is published under: the live window (`gpu.scene`) or a camera
    /// screen's 10 Hz re-render (`gpu.screen_scene`). Same pass, same
    /// pipeline; only the bookkeeping differs, so the Performance page can
    /// show the camera wall as its own number.
    pub fn render_scene_onto(
        &self,
        camera: &Camera,
        objects: &[RenderObject],
        view: &wgpu::TextureView,
        who: crate::renderer::gpu_costs::SceneView,
    ) {
        let (gpu_id, cpu_id) = who.scene_ids();
        let _cost = frame_costs::stage(cpu_id);
        let uniform = self.colour_uniform(camera);
        self.queue.write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&uniform));
        // What this view sees, by the very matrix it draws with (renderer/in_view.rs).
        let seen = self.in_view(objects, &uniform.view_proj, who, ["draw.scene_sent", "draw.scene_all"]);

        // One batched object-uniform upload (v0.891), with the motion book's previous models, and after the list the slot this
        // view's copies ride (renderer/copies.rs). All of the list, seen or not: the book hands the models out in its order.
        let live = who == crate::renderer::gpu_costs::SceneView::Main;
        let (copies, grass) = (live && self.copies.any(false), live && self.grass_aboard);
        self.upload_object_uniforms_motion(objects.iter().chain((copies || grass).then_some(&copies::COPY_SLOT)), Some((false, objects.len())));

        // The homes on the far plots, one mesh at many places, go after the near homes and before the ship's own floor and
        // frame: what is behind is then never worked out only to be painted over (engine/plot_copies.rs `place`).
        let behind = if copies { self.copies.before.min(objects.len()) } else { objects.len() };
        let mut things = self.things_in_order(objects, |i| i < behind && seen.has(i), "scene opaque pass");
        let near = things.len();
        let eye = glam::Vec3::new(uniform.view_pos[0], uniform.view_pos[1], uniform.view_pos[2]);
        self.nearest_first(&mut things, objects, eye);
        things.append(&mut self.things_in_order(objects, |i| i >= behind && seen.has(i), "scene opaque pass"));
        self.nearest_first(&mut things[near..], objects, eye);
        let strands = self.strands_upload(Mat4::from_cols_array_2d(&uniform.view_proj));
        // Written down and finished on as many cores as are given, in the row's order (scene_share.rs).
        self.hand_over_scene(view, &things, copies.then_some((near, objects.len())), grass.then_some(objects.len()), &strands, &seen, gpu_id);
        // A mirror's reflection pass, counted where it is drawn (renderer/mirror.rs; the mirror
        // probe reads the count, so a test counts real passes rather than reading a flag).
        if who == crate::renderer::gpu_costs::SceneView::Mirror {
            self.mirror.passes.set(self.mirror.passes.get() + 1);
        }
    }

    /// Render TRANSPARENT objects (glass windows, the portal) over the already-drawn scene,
    /// alpha-blended (v0.456). Call AFTER `render_scene_onto`: it preserves the colour
    /// (LoadOp::Load) and LOADS the scene depth (so glass behind a wall is occluded) but does
    /// not WRITE depth (so you see through it). A material's `base_color.a` is its opacity.
    /// `who` picks the cost keys the same way it does for `render_scene_onto`.
    pub fn render_transparent_onto(
        &self,
        camera: &Camera,
        objects: &[RenderObject],
        view: &wgpu::TextureView,
        who: crate::renderer::gpu_costs::SceneView,
    ) {
        let (gpu_id, cpu_id) = who.transparent_ids();
        let _cost = frame_costs::stage(cpu_id);
        let copies = who == crate::renderer::gpu_costs::SceneView::Main && self.copies.any(true);
        if objects.is_empty() && !copies {
            return;
        }
        // THE BLUR BEHIND A FROSTED FILM (2026-11-13, renderer/film_blur.rs): in the live view, with
        // Frosted plastic Blurred, the films' far faces are drawn first and the colour pyramid of the
        // scene behind them taken, then this pass draws their near faces over it. Otherwise (and in
        // a camera screen's re-render) every film is drawn whole, as before.
        // Since 2026-11-14 all of it rides this pass's own encoder and submit, the films' object
        // uniforms in the list's own slots (one upload for both passes).
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Transparent Encoder"),
            });
        // One batched object-uniform upload (v0.891).
        let uniform_align = 256_u64;
        self.upload_object_uniforms(objects.iter().chain(copies.then_some(&copies::COPY_SLOT)));
        let blurred = matches!(who, crate::renderer::gpu_costs::SceneView::Main) && {
            let films = self.film_objects(objects);
            self.film_blur_behind(&mut encoder, camera, objects, &films, view)
        };
        self.queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::bytes_of(&self.transparent_uniform(camera, blurred)),
        );

        {
            let [motion, near, surf] = self.motion_attachments(taa::MotionLoad::Load);
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Transparent Pass"),
                timestamp_writes: self.pass_timer(gpu_id),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view, depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load, // blend over the scene
                        store: wgpu::StoreOp::Store,
                    },
                }), motion, near, surf],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load, // test against the opaque scene; no write
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });

            // Slot 1: zero per-instance data for classic draws (increment 2).
            render_pass.set_vertex_buffer(1, self.dummy_instance_buf.slice(..));
            render_pass.set_bind_group(0, &self.camera_bind_group, &[]);

            // The far homes' glass first (renderer/copies.rs): what is nearer the eye, or the ship's
            // own glass in front of them, is then blended over it.
            if copies {
                self.draw_copies(&mut render_pass, objects.len(), true);
            }

            let mut bound_material = usize::MAX;
            // The pipeline is picked by the material's CLASS (P2,
            // pipeline.rs `shader_class`): glass, holograms and particles
            // ride the general transparent PSO, a shell rides the shell or
            // cloud one. Switched only when the class changes, so a list of
            // general objects binds one pipeline once, as before.
            let mut bound_class: Option<ShaderClass> = None;
            // Farthest first, pane by pane (renderer/see_through.rs).
            let near = &objects[..objects.len().min(MAX_OBJECTS)];
            for piece in super::see_through::order(near, camera.drawn_from(), self.see_through_listed, |o| self.meshes.get(o.mesh)) {
                let (i, obj) = (piece.object, &objects[piece.object]);
                let mesh = match self.meshes.get(obj.mesh) { Some(m) => m, None => continue };
                let material = match self.materials.get(obj.material) { Some(m) => m, None => continue };
                // Hashed alpha (renderer roadmap rung 1b, renderer/hashed_alpha.rs): under Temporal
                // the hair's core draws its fringe in the opaque pass, so the blended fringe pass is
                // left out of the main view (an off-screen view, with no resolve, still draws it).
                if self.hashed_skips(material) {
                    continue;
                }
                let class = pipeline::shader_class(material.material_type);
                // `None` = the cloud shell's PSO is still compiling in the
                // background (2026-10-18): that object is skipped this frame.
                let Some(pso) = self.pipeline.transparent_for(class) else { continue };
                if bound_class != Some(class) {
                    bound_class = Some(class);
                    render_pass.set_pipeline(pso);
                    // Rebind slot 1 and force the material rebind after a
                    // pipeline switch, the same belt-and-braces the v0.1060
                    // water switch uses.
                    render_pass.set_vertex_buffer(1, self.dummy_instance_buf.slice(..));
                    bound_material = usize::MAX;
                }
                let dynamic_offset = (uniform_align as u32) * (i as u32);
                render_pass.set_bind_group(1, &self.object_bind_group, &[dynamic_offset]);
                // Material bind groups (2 + 3) skipped when unchanged
                // (v0.891): terrain patches share one material, so 3000+
                // redundant rebinds per frame collapse to one.
                if bound_material != obj.material {
                    bound_material = obj.material;
                    render_pass.set_bind_group(2, &material.bind_group, &[]);
                    // Group 3 (v0.811): the material's albedo texture when it
                    // has one (textured planets), the 1x1 white fallback
                    // otherwise -- the shared pipeline layout requires
                    // SOMETHING bound here.
                    render_pass.set_bind_group(
                        3,
                        material.albedo_group().unwrap_or(&self.default_texture_bind_group),
                        &[],
                    );
                }
                mesh.bind_vertices(&mut render_pass);
                render_pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                let first = mesh.first_index + piece.first;
                render_pass.draw_indexed(first..first + piece.count, mesh.base_vertex, 0..1);
            }
        }

        self.queue.hand_in(encoder);
    }

    /// Render editor GIZMOS on top of everything (v0.560): same as the transparent pass but with the
    /// depth-test-disabled `overlay_pipeline`, so corner orbs / the avatar / rings show THROUGH walls
    /// + floors. Call AFTER `render_transparent_onto`. Reuses the shared object buffer (the prior pass
    /// already drew), so the writes are safe.
    ///
    /// `who` names whose frame this is for the cost keys (`gpu.overlay` for the live frame,
    /// `gpu.screen_overlay` for a camera screen's re-render), the same split `render_scene_onto`
    /// makes; before it a camera wall's overlay draw was summed into the live frame's number.
    pub fn render_overlay_onto(
        &self,
        camera: &Camera,
        objects: &[RenderObject],
        view: &wgpu::TextureView,
        who: crate::renderer::gpu_costs::SceneView,
    ) {
        let (gpu_id, cpu_id) = who.overlay_ids();
        let _cost = frame_costs::stage(cpu_id);
        if objects.is_empty() {
            return;
        }
        self.queue.write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&self.colour_uniform(camera)));
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Overlay Encoder") });
        {
            let [motion, near, surf] = self.motion_attachments(taa::MotionLoad::Load);
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Overlay Pass"),
                timestamp_writes: self.pass_timer(gpu_id),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view, depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                }), motion, near, surf],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    // CLEAR depth (reverse-Z far = 0.0) so gizmos ignore the world but still depth-sort
                    // among themselves; the colour is Loaded so they blend over the rendered scene.
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            // Slot 1: zero per-instance data for classic draws (increment 2).
            render_pass.set_vertex_buffer(1, self.dummy_instance_buf.slice(..));
            render_pass.set_bind_group(0, &self.camera_bind_group, &[]);
            // One batched object-uniform upload (v0.891).
            let uniform_align = 256_u64;
            self.upload_object_uniforms(objects.iter());
            let mut bound_material = usize::MAX;
            // Pipeline by material class (P2), switched only on a class
            // change: the gizmo list is all general, so this binds the
            // general overlay PSO once. See `Pipeline::overlay_for`.
            let mut bound_class: Option<ShaderClass> = None;
            for (i, obj) in objects.iter().enumerate() {
                if i >= MAX_OBJECTS { break; }
                let mesh = match self.meshes.get(obj.mesh) { Some(m) => m, None => continue };
                let material = match self.materials.get(obj.material) { Some(m) => m, None => continue };
                let class = pipeline::shader_class(material.material_type);
                if bound_class != Some(class) {
                    bound_class = Some(class);
                    render_pass.set_pipeline(self.pipeline.overlay_for(class));
                    render_pass.set_vertex_buffer(1, self.dummy_instance_buf.slice(..));
                    bound_material = usize::MAX;
                }
                let dynamic_offset = (uniform_align as u32) * (i as u32);
                render_pass.set_bind_group(1, &self.object_bind_group, &[dynamic_offset]);
                // Material bind groups (2 + 3) skipped when unchanged
                // (v0.891): terrain patches share one material, so 3000+
                // redundant rebinds per frame collapse to one.
                if bound_material != obj.material {
                    bound_material = obj.material;
                    render_pass.set_bind_group(2, &material.bind_group, &[]);
                    // Group 3 (v0.811): the material's albedo texture when it
                    // has one (textured planets), the 1x1 white fallback
                    // otherwise -- the shared pipeline layout requires
                    // SOMETHING bound here.
                    render_pass.set_bind_group(
                        3,
                        material.albedo_group().unwrap_or(&self.default_texture_bind_group),
                        &[],
                    );
                }
                mesh.bind_vertices(&mut render_pass);
                render_pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                render_pass.draw_indexed(mesh.indices(), mesh.base_vertex, 0..1);
            }
        }
        self.queue.hand_in(encoder);
    }

    /// Render CELESTIAL bodies (planet + Sun + solar-system bodies) onto the frame with a
    /// HUGE far plane, so they are not clipped by the gameplay far (~500 m). Call BETWEEN the
    /// star pass and `render_scene_onto`: it preserves the stars (LoadOp::Load color) and
    /// clears its own depth so the bodies depth-sort among themselves; the interior scene then
    /// clears depth again and draws OVER the bodies' color where home geometry exists. (v0.450)
    /// Crepuscular god rays (v0.895): call BETWEEN the celestial pass and
    /// the scene pass, while the shared depth buffer still holds the
    /// terrain + bodies silhouettes (the scene pass clears it right after).
    /// `sun_dir` = world direction TOWARD the sun; the pass skips itself
    /// when the sun projects behind the camera or intensity is 0.
    pub fn render_godrays_onto(
        &self,
        camera: &Camera,
        sun_dir: Vec3,
        view: &wgpu::TextureView,
        weather_scale: f32,
    ) {
        let _cost = frame_costs::stage("cpu.godrays");
        // Settings slider at 0 = pass off entirely (v0.907); the showcase pin
        // `godrays` turns it off for an A/B.
        if self.godray_intensity <= 0.001 || self.godrays_pin == Some(false) {
            return;
        }
        // The SAME projection the celestial pass rendered depth with
        // (reverse-Z, far plane at 1e13) — a mismatched matrix would park
        // the sun uv in the wrong place and bend every shaft.
        let view_proj = camera.celestial_projection() * camera.view_matrix();
        // The Moon's shafts are far too faint to see, so while it leads there are none.
        let (_, colour, strength) = self.cloud_ref_sun();
        let sunlight = if self.leading_moon().is_some() { 0.0 } else { strength * super::light::luminance(colour) };
        self.godrays.render(
            &self.device,
            &self.queue,
            &self.depth_view,
            self.clouds_drawn(),
            view,
            view_proj,
            camera.drawn_from(),
            sun_dir,
            camera.aspect,
            self.godray_intensity * weather_scale.clamp(0.0, 1.0),
            sunlight / super::key_lights::CELESTIAL_SUN_I * camera.exposure,
            // The timers, not a claimed slot: the pass has early returns and
            // claims its own slot only once it knows it will draw (a slot
            // claimed here for a pass that skipped read as a frozen 35 ms).
            self.gpu_timers.as_deref(),
        );
    }
}
