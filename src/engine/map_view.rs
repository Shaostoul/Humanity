//! The Maps page's WORLD layer (Maps increment 1, docs/design/maps-zoom-to-anything.md
//! 5.2 and 5.6): the real world rendered from the map's camera, so the ship
//! on the map is the real ship, every mesh and light, the hull wrap, the glass
//! roofs and the gardens under them, the player's own build, lit by the real
//! Sun with the real Earth behind it. The page draws the texture as its
//! canvas backdrop and its symbols over it (`gui/pages/maps/you_layer.rs`).
//!
//! How:
//! * The camera. The page's `MapCamera` gives a pose in the world frame, f64
//!   (`camera.rs`). `render_camera` turns it into the renderer's `Camera` in
//!   the RENDER frame, the one the draw lists are in: relative to the ship
//!   frame's origin and, while riding, in its axes (`station::to_hull`).
//!   `a_point_on_the_hull_lands_where_the_symbols_say` holds the two together.
//! * The draw lists are still in the HOME frame here (`station_off` is added only in the live
//!   branch). Riding, it is zero and the two frames agree; that is why the whole world is drawn
//!   only aboard (`maps/world_layer.rs`).
//! * The render. `engine::ipc::render_view_onto_kept` with `ViewPasses::Everything`
//!   (the hi-res screenshot's passes) into a texture registered with the window's egui
//!   renderer, after the ship's outside and the shadows were made ready for this eye.
//!   The whole world reaches out to the edge of near space (2 million km, the ship
//!   itself as far as `MapSelf::drawn_within_m`), and wherever it cannot be drawn but
//!   the world is loaded (the solar-system band, the Diagram, away from the ship, off
//!   Live) the layer is the STAR SKY alone, `ViewPasses::SkyOnly`.
//! * When. Only when something changed: the camera moved, the canvas resized, the ship was hidden
//!   or shown, or a second passed (the clock, the clouds, an edit). While the camera moves it renders
//!   at HALF resolution, whole 250 ms after it stops. Under a camera at rest the ship's rings turn (the
//!   render frame is the home's, so to it the camera goes round): 30 whole pictures a second.
//! * Cost. While a page is open the live frame is not drawn, so this spends what the game would have, never more.
//!   Its passes are keyed as the live frame's, plus `cpu.map_view` for the whole render;
//!   `Renderer::mark_view_frame` makes a page frame that drew it count on the Performance page.
//!
//! Cloud history (the design's risk 1): a temporal map by direction from the camera. The clouds are
//! 36,000 km off, so it fits the map's camera and the player's; the rig's `maps-closed-after` checks it.

use std::time::{Duration, Instant};

use glam::{DVec3, Vec3};

use crate::engine::ipc::{render_view_onto_kept, ViewPasses};
use crate::engine::state::{EngineState, SceneDrawLists};
use crate::gui::pages::maps::camera::{MapCamera, MapPose, MapScene};
use crate::gui::pages::maps::you_layer::{world_layer_want, WorldLayerWant};
use crate::gui::MapSelf;
use crate::gui::GuiPage;
use crate::renderer::camera::Camera;
use crate::renderer::line::LineVertex;
use crate::renderer::local_shadows::CasterList;
use crate::renderer::RenderObject;

/// How long after the camera stops before the full-resolution render.
const REFINE_AFTER: Duration = Duration::from_millis(250);
/// The longest the layer goes unrendered at rest (the clock, the clouds,
/// an edit to the ship all show within this).
const REST_REFRESH: Duration = Duration::from_millis(1000);
/// The longest while nobody touches the camera and the ship's rings turn under it: 30 pictures a second.
const TURNING_REFRESH: Duration = Duration::from_millis(33);

/// One texture the world is rendered into.
pub(crate) struct Target {
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
    id: egui::TextureId,
    size: (u32, u32),
}

/// The world layer's GPU side and its refresh bookkeeping
/// (`EngineState::map_view`).
#[derive(Default)]
pub(crate) struct MapViewGpu {
    full: Option<Target>,
    half: Option<Target>,
    /// reuse: site: the Maps world layer's last view, rendered again every frame with the switch
    /// off (`world_layer_due`).
    last_key: Option<ViewKey>,
    // reuse: no picture, only whether somebody moved the page's camera since the last look, by hand or a flight.
    last_camera: Option<MapCamera>,
    last_render: Option<Instant>,
    last_move: Option<Instant>,
    last_half: bool,
    /// Buffers are parked in the renderer for the next render.
    buffers_kept: bool,
    /// The plan tiles (Maps increment 3, engine/map_tiles.rs).
    pub(crate) tiles: crate::engine::map_tiles::MapTilesGpu,
}

/// What a render depends on, in the render frame.
#[derive(Clone, Copy, PartialEq)]
struct ViewKey {
    eye: [u32; 3],
    fwd: [u32; 3],
    up: [u32; 3],
    size: (u32, u32),
    draw_ship: bool,
    sky_only: bool,
    /// The level shown cut open, and the home's rebuilds (Maps increment 3): a pick or an edit
    /// shows at once, not at the next rest refresh.
    level: Option<i32>,
    edits: u64,
}

impl ViewKey {
    fn pose_part(&self) -> [[u32; 3]; 3] { [self.eye, self.fwd, self.up] }
}

fn bits(v: Vec3) -> [u32; 3] {
    [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]
}

/// The renderer camera for a map pose: the same eye, look and up, in the render frame, the same field
/// of view, and the canvas's aspect.
pub(crate) fn render_camera(pose: &MapPose, me: &MapSelf, aspect: f32) -> Camera {
    let to_render = |v: DVec3| humanity_ship::station::to_hull(me.aboard, me.ship_rot, v);
    let eye = to_render(pose.eye - me.ship_pos_m).as_vec3();
    let fwd = to_render(pose.forward).normalize().as_vec3();
    let up = to_render(pose.up).normalize().as_vec3();
    let mut cam = Camera::new();
    cam.position = eye;
    // The surface basis takes any up, so the renderer's look_at gets the
    // map's own up and no roll is lost (`camera_angles::surface_look_angles`).
    cam.surface_mode = true;
    cam.surface_up = up;
    cam.up = up;
    let (yaw, pitch) = humanity_core::camera_angles::surface_look_angles(up, fwd);
    cam.yaw = yaw;
    cam.pitch = pitch;
    cam.roll = 0.0;
    cam.fov_degrees = pose.fov_y.to_degrees() as f32;
    cam.aspect = if aspect.is_finite() && aspect > 0.0 { aspect } else { 16.0 / 9.0 };
    cam.near = 0.1;
    cam
}

/// Once a frame, from lib.rs's page branch, before the egui pass: render the
/// world layer if the Maps page wants it and something changed, and write
/// the rig's report when one is due.
#[allow(clippy::too_many_arguments)]
pub(crate) fn frame(
    state: &mut EngineState,
    celestial: &[RenderObject],
    celestial_transparent: &[RenderObject],
    orbit_lines: &[LineVertex],
    opaque: &[RenderObject],
    transparent: &[RenderObject],
    overlay: &[RenderObject],
    ring_lines: &[LineVertex],
) {
    if state.gui_state.shell.active_page != GuiPage::Maps {
        release(state);
        crate::engine::map_rig::write_report_if_due(state, None);
        return;
    }
    let want = world_layer_want(&state.gui_state.tools.maps);
    crate::engine::map_tiles::frame(state, want == WorldLayerWant::Plan);
    if state.world_loaded && (want == WorldLayerWant::Draw || want.draws_sky()) {
        let lists = SceneDrawLists { celestial, celestial_transparent, orbit_lines, opaque, transparent, overlay, ring_lines };
        render_if_due(state, &lists, want != WorldLayerWant::Draw);
    }
    crate::engine::map_rig::write_report_if_due(state, Some(want));
}

/// Render the world layer if anything it depends on changed: the whole world
/// (`sky_only` false: aboard, live, within near space), or the star sky alone
/// (Maps increment 2: the solar-system band, the Diagram, away from the ship).
fn render_if_due(state: &mut EngineState, lists: &SceneDrawLists, sky_only: bool) {
    let maps = &state.gui_state.tools.maps;
    let (Some(me), Some([w_pt, h_pt])) = (maps.me.clone(), maps.canvas_points) else { return };
    let ppp = maps.pixels_per_point.max(0.25);
    let full = (((w_pt * ppp).round() as u32).max(16), ((h_pt * ppp).round() as u32).max(16));
    let scene = MapScene::new(Some(&me), maps.sim_time_seconds, maps.live).with_diagram(maps.diagram);
    let pose = maps.camera.pose(&scene);
    // The ship's meshes only in the ship band: beyond it the ship is under a
    // pixel and its draw lists would cost their submission for nothing.
    let in_ship_band = (pose.eye - me.ship_centre_m()).length() <= me.drawn_within_m();
    let draw_ship = maps.draw_ship && in_ship_band && !sky_only;
    let mut cam_full = render_camera(&pose, &me, full.0 as f32 / full.1 as f32);
    // The sky depends on the direction only: where the eye is does not count.
    let eye = if sky_only { Vec3::ZERO } else { cam_full.position };
    let level = crate::gui::pages::maps::ship_view::shown_level(maps);
    if draw_ship && level.is_some() { gpu!(state).renderer.expose_rooms(&mut cam_full); }
    let key = ViewKey { eye: bits(eye), fwd: bits(cam_full.forward()), up: bits(cam_full.up), size: full, draw_ship, sky_only, level, edits: state.home_draw.edits };

    let now = Instant::now();
    let mv = &mut state.map_view;
    let turned = mv.last_key.map_or(true, |k| k.pose_part() != key.pose_part());
    // Under a camera that nobody moves the rings turn at full size; a point left behind in space is flown past.
    let calm = mv.last_camera.as_ref() == Some(&maps.camera) && (sky_only || maps.camera.goes_along());
    let moved = turned && !calm;
    if !calm {
        mv.last_camera = Some(maps.camera.clone());
    }
    let rest = if turned { TURNING_REFRESH } else { REST_REFRESH };
    if moved && mv.last_key.is_some() {
        mv.last_move = Some(now);
    }
    let half = mv.last_move.is_some_and(|t| now.duration_since(t) < REFINE_AFTER);
    let changed = moved
        || mv.last_key.map_or(true, |k| (k.size, k.draw_ship, k.sky_only, k.level, k.edits) != (key.size, key.draw_ship, key.sky_only, key.level, key.edits))
        || (mv.last_half && !half)
        || mv.last_render.map_or(true, |t| now.duration_since(t) >= rest);
    if !world_layer_due(humanity_core::reuse::enabled(), changed) {
        return;
    }
    let size = if half { ((full.0 / 2).max(8), (full.1 / 2).max(8)) } else { full };
    let target = ensure_target(state, half, size);
    let _cost = humanity_core::frame_costs::stage("cpu.map_view");
    let empty_objects: [RenderObject; 0] = [];
    let empty_lines: [LineVertex; 0] = [];
    // A level shown: no roof, no hull, nothing over the cut (engine/map_cut.rs).
    let inside = crate::engine::map_cut::inside_lists(state, lists.opaque, lists.transparent, lists.overlay);
    let [opaque, transparent, overlay] = inside.as_ref().map_or([lists.opaque, lists.transparent, lists.overlay], |[o, t, v]| [o.as_slice(), t.as_slice(), v.as_slice()]);
    let ship_lists = SceneDrawLists {
        celestial: lists.celestial,
        celestial_transparent: lists.celestial_transparent,
        orbit_lines: lists.orbit_lines,
        opaque: if draw_ship { opaque } else { &empty_objects },
        transparent: if draw_ship { transparent } else { &empty_objects },
        overlay: if draw_ship { overlay } else { &empty_objects },
        ring_lines: if draw_ship { lists.ring_lines } else { &empty_lines },
    };
    let passes = if sky_only { ViewPasses::SkyOnly } else { ViewPasses::Everything };
    if !sky_only {
        // The ship's petals and leaves (engine/big_leaves.rs) for this eye, none over a level shown, and then everything's shade.
        let half_pixel = (pose.fov_y * 0.5).tan() / f64::from(size.1);
        crate::engine::big_leaves::before_shadows(state, !draw_ship || level.is_some(), Some((&cam_full, half_pixel)));
        let casters = [(ship_lists.opaque, CasterList::Scene), (ship_lists.transparent, CasterList::SeeThrough), (ship_lists.celestial, CasterList::CelestialSurfaces)];
        gpu!(state).renderer.render_shadow_atlas(&cam_full, &casters.map(|(list, kind)| (list, Vec3::ZERO, kind)));
    }
    render_view_onto_kept(state, &cam_full, &target.0, size, &ship_lists, passes, true);
    gpu!(state).renderer.mark_view_frame();
    let mv = &mut state.map_view;
    mv.buffers_kept = true;
    mv.last_key = Some(key);
    mv.last_render = Some(now);
    mv.last_half = half;
    let world = &mut state.gui_state.tools.maps.world;
    world.texture = Some(target.1);
    world.size = [size.0, size.1];
    world.half = half;
    world.renders += 1;
    world.ship_drawn = draw_ship;
    world.sky_only = sky_only;
    world.rendered_seq = state.gui_state.tools.maps.frame_seq;
}

/// Is the world layer rendered again this frame? While the reuse switch is on, the last render is
/// kept until the view changes or [`REST_REFRESH`] passes (`changed`); with it off (2026-11-13) it
/// is rendered every frame the page draws it.
pub(crate) fn world_layer_due(reuse: bool, changed: bool) -> bool {
    changed || !reuse
}

/// The texture for this render (full or half), made or remade at `size`
/// and registered with the window's egui renderer. Returns its view and id.
fn ensure_target(state: &mut EngineState, half: bool, size: (u32, u32)) -> (wgpu::TextureView, egui::TextureId) {
    let slot_ok = {
        let slot = if half { &state.map_view.half } else { &state.map_view.full };
        slot.as_ref().is_some_and(|t| t.size == size)
    };
    if !slot_ok {
        let gpu = gpu!(state);
        let texture = gpu.renderer.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(if half { "Maps World Layer (half)" } else { "Maps World Layer" }),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: gpu.renderer.surface_format(), // display-format: the present pass writes it and egui samples it, as the swapchain
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let old = if half { state.map_view.half.take() } else { state.map_view.full.take() };
        let id = match old {
            Some(old) => {
                let gpu = gpu!(state);
                gpu.egui_renderer.update_egui_texture_from_wgpu_texture(
                    &gpu.renderer.device,
                    &view,
                    wgpu::FilterMode::Linear,
                    old.id,
                );
                old.id
            }
            None => { let gpu = gpu!(state); gpu.egui_renderer.register_native_texture(&gpu.renderer.device, &view, wgpu::FilterMode::Linear) }
        };
        let t = Target { _texture: texture, view, id, size };
        if half {
            state.map_view.half = Some(t);
        } else {
            state.map_view.full = Some(t);
        }
    }
    let t = if half { state.map_view.half.as_ref() } else { state.map_view.full.as_ref() }.expect("made above");
    (t.view.clone(), t.id)
}

/// The page closed: give back the textures, their egui ids and the parked
/// view buffers, so a closed map holds no video memory.
fn release(state: &mut EngineState) {
    crate::engine::map_tiles::release(state);
    for t in [state.map_view.full.take(), state.map_view.half.take()].into_iter().flatten() {
        gpu!(state).egui_renderer.free_texture(&t.id);
    }
    if state.map_view.buffers_kept {
        gpu!(state).renderer.release_view_buffers();
    }
    state.map_view = MapViewGpu::default();
    let world = &mut state.gui_state.tools.maps.world;
    world.texture = None;
    world.renders = 0;
}

#[cfg(test)]
#[path = "map_view_tests.rs"]
mod tests;
