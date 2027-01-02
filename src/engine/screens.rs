//! In-world screens (rungs 1 and 2 of the screens ladder,
//! docs/design/in-world-screens.md): the engine side of a native egui page
//! shown on a flat display placed in the 3D world.
//!
//! What lives here:
//!
//! * The GEOMETRY of a screen as a world quad (`QuadGeom`,
//!   `quad_from_placement`) and the ray test that turns a look ray into a
//!   (u, v) on it (`ray_hit_uv`). Pure functions with unit tests; the
//!   convention they pin is "(0, 0) is the top-left corner AS SEEN BY SOMEONE
//!   FACING THE SCREEN, u runs to their right, v runs down", which is egui's
//!   own y-down coordinate system, so text on a wall is never mirrored or
//!   upside down.
//! * `Screens` on `EngineState`: the surfaces, one per placed machine with a
//!   `screen` in its catalog def, their quads, the hover / focus state, and
//!   the per-frame `update` (look ray -> pointer events), `frame_surfaces`
//!   (draw the pages into their textures) and `push_render_objects` (the
//!   display quads for the scene pass).
//! * The event routing lib.rs calls from its winit handlers: `route_button`,
//!   `route_scroll`, `route_key`.
//!
//! ORDERING RULE, load-bearing: `frame_surfaces` runs a page under the
//! surface's own context with `&mut GuiState`, so it must run OUTSIDE the
//! main UI's `egui_ctx.run` closure (which holds the same borrow for the
//! whole main frame) and BEFORE the scene passes that sample the surface
//! texture, or the wall shows the previous frame's page. lib.rs calls
//! `update` + `frame_surfaces` right before the scene passes for exactly
//! this reason.

use crate::engine::state::{EngineState, HomeFrame, SceneDrawLists};
use crate::gui::screen_surface::{turn_plan, LoadState, ScreenProvider, ScreenSource, ScreenSurface, ScreenWorld, Turn, SURFACE_FORMAT};
use crate::gui::GuiPage;
use humanity_ship::machines::{CameraPose, PlacedMachine};
use crate::renderer::mesh::Mesh;
use humanity_core::vertex::Vertex;
use crate::renderer::RenderObject;
use glam::{Quat, Vec3};

/// Providers, one file each: the MJPEG live stream and the in-game camera
/// (rung 3), the video clip (rung 5) and the readable web (rung 6).
pub mod camera;
pub mod light;
pub mod live;
pub mod video;
pub mod web;
/// Aim assist (2026-11-06): the nearest clickable widget within a cone of the crosshair, the line
/// and the outline, and the reach that grows with a screen's size.
pub mod aim;
/// Build mode's handles on a screen (2026-11-06): resize by the edges and corners, move along its
/// wall, the cog that opens its settings panel.
pub mod edit;

/// Screens farther than this from the camera keep their last image instead
/// of re-running their page every frame.
pub const FRAME_RANGE_M: f32 = 40.0;
/// At most this many surfaces re-run their page in one frame (the nearest
/// ones); the rest keep their last image until they come closer.
pub const MAX_FRAMES_PER_TICK: usize = 4;
/// Of those, at most this many PAGE screens (a page, no provider) are drawn in one frame, taking
/// turns, the longest-undrawn first ([`page_turns`]); the hovered screen, a dev-IPC target and a
/// screen with a provider (a video, a camera, the web view) are drawn every frame as before. Measured
/// 2026-10-31 (the stutter survey, sim-frame-cost.md): four page screens in view cost 5 to 11 ms of
/// every frame, about 2 to 3 ms each; taking turns, each of four still redraws 15 times a second at
/// 60 fps, and a single one every frame.
pub const PAGE_FRAMES_PER_TICK: usize = 1;
/// How far the display quad floats in front of the body face, so it never
/// z-fights with the box it sits on.
pub const PROUD_M: f32 = 0.002;

/// A screen's rectangle in space. `origin` is the TOP-LEFT corner as seen
/// by a viewer facing the screen; `u_axis` runs along the full width from
/// that corner to the top-right (the viewer's rightward), `v_axis` along the
/// full height to the bottom-left (the viewer's downward, egui y-down);
/// `normal` points OUT of the face, toward that viewer. So `origin + u*u_axis
/// + v*v_axis` is the world point of egui coordinate (u, v) in 0..1.
///
/// Handedness: `v_axis x u_axis == normal` (equivalently `u_axis x v_axis`
/// points INTO the screen). That is what a right-handed world gives for
/// "right, then down, as seen from the front"; the test
/// `axes_are_right_handed_for_a_front_viewer` pins it, and the corner test
/// proves it is the un-mirrored reading.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuadGeom {
    pub origin: Vec3,
    pub u_axis: Vec3,
    pub v_axis: Vec3,
    pub normal: Vec3,
}

impl QuadGeom {
    /// Its middle.
    pub(crate) fn middle(&self) -> Vec3 {
        self.origin + (self.u_axis + self.v_axis) * 0.5
    }

    /// A screen of the home's as it is drawn this frame: on its own plate of the ring's floor, in render space.
    pub(crate) fn drawn(&self, home: &HomeFrame) -> QuadGeom {
        let (turn, step) = home.standing_at(self.middle());
        QuadGeom { origin: turn * self.origin + step, u_axis: turn * self.u_axis, v_axis: turn * self.v_axis, normal: turn * self.normal }
    }
}

/// A placed screen: its geometry in the HOME frame (`QuadGeom::drawn` puts it into
/// render space), the surface it shows and its renderer slots.
#[derive(Debug, Clone)]
pub struct ScreenQuad {
    /// The placed machine instance id (`wall_screen_1`).
    pub id: String,
    pub geom: QuadGeom,
    /// Index into `Screens::surfaces`.
    pub surface: usize,
    /// Renderer mesh slot of the display quad (LOCAL vertices: the body's
    /// origin, unrotated; `position` + `yaw` place it like the body mesh).
    pub mesh: usize,
    /// Renderer material slot (type 24, albedo view = the surface texture).
    pub material: usize,
    /// The body's draw position and yaw, the same transform the machine
    /// mesh gets, so the quad follows the body exactly.
    pub position: Vec3,
    pub yaw_deg: f32,
    /// The body size and the def pixel size this quad was built for (the placement's, which a
    /// resized screen changes, 2026-11-06): what `follow_placements` compares to know a screen was
    /// resized and its body, quad and surface must follow.
    pub body_size: (f32, f32, f32),
    pub px: (u32, u32),
    /// The display's own brightness (its def's), which its light in the room takes too (screens/light.rs).
    pub brightness: f32,
}

/// Local-space basis of one box face: (outward normal, the viewer's right,
/// the viewer's down, extent along right, extent along down, face centre)
/// for a box `w` x `h` x `d` centred in x/z with its base at y = 0 (the
/// `Mesh::box_xyz` convention every machine body uses).
///
/// "front" is the -Z face (glTF forward, docs/game/model-pipeline.md). The
/// viewer's right is `forward x up` for a viewer looking at the face along
/// `-normal` with world +Y up: for the front face that is -X, which is why
/// u runs from +x to -x there. "left" and "right" are the viewer's left and
/// right when facing the front. "top" is read by a viewer standing at the
/// front looking down, so its top edge is the far (+Z) edge.
fn face_basis(face: &str, w: f32, h: f32, d: f32) -> Option<(Vec3, Vec3, Vec3, f32, f32, Vec3)> {
    let up = Vec3::Y;
    let hh = h * 0.5;
    Some(match face {
        "front" => (-Vec3::Z, -Vec3::X, -up, w, h, Vec3::new(0.0, hh, -d * 0.5)),
        "back" => (Vec3::Z, Vec3::X, -up, w, h, Vec3::new(0.0, hh, d * 0.5)),
        "left" => (Vec3::X, -Vec3::Z, -up, d, h, Vec3::new(w * 0.5, hh, 0.0)),
        "right" => (-Vec3::X, Vec3::Z, -up, d, h, Vec3::new(-w * 0.5, hh, 0.0)),
        "top" => (Vec3::Y, -Vec3::X, -Vec3::Z, w, d, Vec3::new(0.0, h, 0.0)),
        _ => return None,
    })
}

/// The screen rectangle of a box placed at `pos` (base centre, the machine
/// draw position) with size `(w, h, d)` and yaw `rotation_deg` about Y, on
/// `face`, inset by `bezel` metres on every side and `PROUD_M` in front of
/// the face. Unknown faces fall back to "front" (the caller logs it).
pub fn quad_from_placement(pos: Vec3, size: (f32, f32, f32), rotation_deg: f32, face: &str, bezel: f32) -> QuadGeom {
    let (w, h, d) = size;
    let (n, right, down, lu, lv, centre) =
        face_basis(face, w, h, d).unwrap_or_else(|| face_basis("front", w, h, d).expect("front exists"));
    // A bezel can never eat the whole face: keep at least 2 mm of display.
    let b = bezel.max(0.0).min((lu.min(lv) * 0.5 - 0.001).max(0.0));
    let origin_local = centre + n * PROUD_M - right * (lu * 0.5 - b) - down * (lv * 0.5 - b);
    let rot = Quat::from_rotation_y(rotation_deg.to_radians());
    QuadGeom {
        origin: pos + rot * origin_local,
        u_axis: rot * (right * (lu - 2.0 * b)),
        v_axis: rot * (down * (lv - 2.0 * b)),
        normal: rot * n,
    }
}

/// Intersect a ray with a screen. Returns `(u, v, distance)` with u, v in
/// 0..1 when the ray hits the FRONT of the quad; `None` when it misses, runs
/// parallel, starts past it, or comes from behind (a screen has one face).
pub fn ray_hit_uv(ray_origin: Vec3, ray_dir: Vec3, quad: &QuadGeom) -> Option<(f32, f32, f32)> {
    let denom = ray_dir.dot(quad.normal);
    // From the front the ray travels AGAINST the outward normal. A ray
    // travelling with it is behind the screen, looking at its back.
    if denom >= -1.0e-6 {
        return None;
    }
    let t = (quad.origin - ray_origin).dot(quad.normal) / denom;
    if t <= 0.0 {
        return None;
    }
    let p = ray_origin + ray_dir * t;
    let rel = p - quad.origin;
    let uu = quad.u_axis.length_squared();
    let vv = quad.v_axis.length_squared();
    if uu <= 0.0 || vv <= 0.0 {
        return None;
    }
    let u = rel.dot(quad.u_axis) / uu;
    let v = rel.dot(quad.v_axis) / vv;
    // A ray aimed at the exact edge lands a rounding error outside 0..1;
    // the edge is part of the screen, so accept a hair beyond it and clamp.
    const EDGE_EPS: f32 = 1.0e-4;
    if !(-EDGE_EPS..=1.0 + EDGE_EPS).contains(&u) || !(-EDGE_EPS..=1.0 + EDGE_EPS).contains(&v) {
        return None;
    }
    Some((u.clamp(0.0, 1.0), v.clamp(0.0, 1.0), t))
}

/// The display quad mesh in the body's LOCAL space (two triangles). UV (0,0)
/// at the top-left corner as seen from the front, (1,1) bottom-right, which
/// matches the egui page's own pixel layout in the surface texture. Wound
/// counter-clockwise as seen from the front so back-face culling keeps the
/// visible side: `(BL - TL) x (BR - TL)` points along the outward normal.
pub fn screen_quad_mesh(device: &wgpu::Device, local: &QuadGeom) -> Mesh {
    let (vertices, indices) = screen_quad_vertices(local);
    Mesh::from_vertices(device, &vertices, &indices)
}

/// The quad's four vertices and six indices, GPU-free so a test can check
/// the exact data the mesh is built from: vertex 0 is the top-left corner
/// at uv (0,0), 1 top-right (1,0), 2 bottom-right (1,1), 3 bottom-left
/// (0,1); the index order winds both triangles so their face normal is the
/// outward normal (counter-clockwise seen from the front).
pub fn screen_quad_vertices(local: &QuadGeom) -> ([Vertex; 4], [u32; 6]) {
    let tl = local.origin;
    let tr = local.origin + local.u_axis;
    let br = local.origin + local.u_axis + local.v_axis;
    let bl = local.origin + local.v_axis;
    let n = local.normal.to_array();
    let v = |p: Vec3, uv: [f32; 2]| Vertex { position: p.to_array(), normal: n, uv };
    let vertices = [v(tl, [0.0, 0.0]), v(tr, [1.0, 0.0]), v(br, [1.0, 1.0]), v(bl, [0.0, 1.0])];
    let indices = [0u32, 3, 2, 0, 2, 1];
    (vertices, indices)
}

/// The ONE registry of content providers: which `ScreenProvider` serves a
/// non-page source. A page source needs none (the surface draws it through
/// `gui::dispatch`); a kind with no arm yet draws the "not wired" notice.
/// Each rung of the screens ladder adds its arm here and its provider in
/// its own file under `src/engine/screens/`, so the live-feed, video and web
/// rungs never edit each other's code.
pub fn provider_for(source: &ScreenSource) -> Option<Box<dyn ScreenProvider>> {
    match source {
        ScreenSource::Page(_) | ScreenSource::Unknown(_) => None,
        // Rung 3: an MJPEG live stream (its own viewer per screen) and an
        // in-game camera (the world rendered from a placed camera post).
        ScreenSource::Live(stream) => Some(Box::new(live::LiveProvider::new(stream))),
        ScreenSource::Camera(instance) => Some(Box::new(camera::CameraProvider::new(instance))),
        // The readable web view on a wall (rung 6): fetches its url once
        // while in-app web reading is on, draws the off notice otherwise.
        ScreenSource::Web(url) => Some(Box::new(web::WebProvider::new(url))),
        // A WebM clip through the purpose-built player, looping, with its
        // sound placed at the screen (rung 5, `screens/video.rs`).
        ScreenSource::Video(path) => Some(Box::new(video::VideoProvider::new(path))),
    }
}

/// How long the dev IPC's `wait_ready` waits for a provider to report
/// ready (or an error) before giving up. A readable-web fetch has a 10 s
/// whole-request timeout of its own, so 15 s covers it with a margin; a
/// wait that runs out is reported as a failure, never as ready.
pub const WAIT_READY_LIMIT: std::time::Duration = std::time::Duration::from_secs(15);

/// The dev IPC's `link` verb: the (u, v) to click for the `index`-th link
/// rect a provider drew, on a surface of `size` pixels. The point is the
/// rect's centre after clipping the rect to the surface, so a link whose
/// label runs past the edge still gets a point that is ON the screen; a
/// rect wholly off the surface, or an index past the end, is `None`.
pub fn link_uv(rects: &[egui::Rect], index: usize, size: (u32, u32)) -> Option<(f32, f32)> {
    let rect = *rects.get(index)?;
    let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(size.0 as f32, size.1 as f32));
    let on_screen = rect.intersect(screen);
    if !on_screen.is_positive() {
        return None;
    }
    let c = on_screen.center();
    Some((c.x / size.0 as f32, c.y / size.1 as f32))
}

/// The dev IPC's `wait_ready` verb, decided from what the provider reports
/// and how long the wait has run: `None` = keep waiting (still loading and
/// under the limit); `Some(Ok(()))` = ready, or static content that has
/// nothing to wait for; `Some(Err(reason))` = the provider failed, or the
/// wait ran past `WAIT_READY_LIMIT`. Pure, so the bound is unit-tested.
pub fn wait_ready_outcome(state: &LoadState, elapsed: std::time::Duration) -> Option<Result<(), String>> {
    match state {
        LoadState::Static | LoadState::Ready => Some(Ok(())),
        LoadState::Error(e) => Some(Err(format!("the screen's content failed: {e}"))),
        LoadState::Loading if elapsed >= WAIT_READY_LIMIT => {
            Some(Err(format!("wait_ready timed out after {} s, still loading", WAIT_READY_LIMIT.as_secs())))
        }
        LoadState::Loading => None,
    }
}

/// How long the dev IPC's `scroll` waits for the page to stop moving. A wheel notch lands over
/// about 14 of the screen's runs (`ScreenCore::input_settled`) and the target screen runs every
/// frame while the request is in flight, so even a low-impact boot at 10 frames a second settles
/// in under 2 s; a page still moving after this is reported as a failure, never as settled.
pub const SCROLL_SETTLE_LIMIT: std::time::Duration = std::time::Duration::from_secs(10);

/// The dev IPC's `scroll` verb (BUG-412), decided after each run of the target screen: `None` =
/// keep running (the scroll is still moving the page, and under the limit); `Some(Ok(()))` = the
/// page has come to rest, so the done file and every request after it see where the scroll
/// left the content; `Some(Err(reason))` = still moving at `SCROLL_SETTLE_LIMIT`. Pure, so the
/// bound is unit-tested. Before this the done file came after one run while egui still had most
/// of the notch to apply, and the screens rig's next find and click met a page still moving.
pub fn scroll_outcome(settled: bool, elapsed: std::time::Duration) -> Option<Result<(), String>> {
    if settled {
        Some(Ok(()))
    } else if elapsed >= SCROLL_SETTLE_LIMIT {
        Some(Err(format!("scroll: the page was still moving {} s after the wheel event", SCROLL_SETTLE_LIMIT.as_secs())))
    } else {
        None
    }
}

/// The egui key for a winit key name: winit says "KeyA" and "Digit1" where
/// egui says "A" and "1"; everything else ("Enter", "ArrowLeft",
/// "Backspace") is spelled the same. `None` for keys egui has no name for.
pub fn egui_key_from_winit_name(key_name: &str) -> Option<egui::Key> {
    let name = key_name.strip_prefix("Key").or_else(|| key_name.strip_prefix("Digit")).unwrap_or(key_name);
    egui::Key::from_name(name)
}

/// A dev-IPC interaction in progress (see `engine::ipc::poll_screen_request`).
/// The engine holds it across frames because a click is three frames, hover
/// then press then release (`IpcStage` says why), and the snapshot must be
/// read AFTER the surface has drawn the frame the last event landed in.
#[derive(Debug, Clone)]
pub struct ScreenIpc {
    /// Index into `Screens::surfaces`.
    pub surface: usize,
    pub action: String,
    pub uv: (f32, f32),
    pub stage: IpcStage,
    pub snapshot: bool,
    /// `link`: which of the provider's link rects to click (0-based).
    pub link_index: usize,
    /// `find`: the drawn text to locate.
    pub find_text: String,
    /// `wait_ready` and `scroll`: when the wait began.
    pub started: Option<std::time::Instant>,
}

/// Where a dev-IPC request is in its frame sequence. A click is THREE
/// frames, hover then press then release, the sequence the headless click
/// test proved against re-interacted rows (the inventory's container
/// headers register nothing on a same-frame move + press, and need the
/// release on yet another frame). The done file is written after the
/// surface has drawn the frame the last event landed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpcStage {
    /// The request was parsed this frame; its first event is queued next.
    Queue,
    /// The pointer is on the target (hover frame drawn); the press goes next.
    Press,
    /// The press was drawn; the release goes next.
    Release,
    /// Every event was drawn: write the done file after `frame_surfaces`.
    Complete,
    /// `wait_ready`: polling the provider each frame, bounded by
    /// `WAIT_READY_LIMIT`; the surface stays framed meanwhile.
    Waiting,
    /// `scroll`: the wheel event was queued; the surface runs every frame until the page stops
    /// moving (`scroll_outcome`, bounded by `SCROLL_SETTLE_LIMIT`), then the done file is written.
    Settling,
}

/// Every in-world screen, on `EngineState`.
#[derive(Default)]
pub struct Screens {
    pub surfaces: Vec<ScreenSurface>,
    pub quads: Vec<ScreenQuad>,
    /// The surface under the look ray / cursor this frame, with the hit as
    /// a (u, v) pair stored in a `Pos2` (x = u, y = v, both 0..1).
    pub hover: Option<(usize, egui::Pos2)>,
    /// The surface that took the last click; it receives typed text while
    /// its page wants keyboard input. Escape or a click elsewhere clears it.
    pub focused: Option<usize>,
    /// A dev-IPC interaction in flight; while set, the look ray leaves that
    /// surface's pointer alone so the synthetic events are not overwritten.
    pub ipc: Option<ScreenIpc>,
    /// The request's one-shot payloads (wheel notches, typed text), read
    /// once when the event is queued.
    pub ipc_payload: Option<(f32, String)>,
    /// Monotonic per-session counter for `debug/screen_<id>_N.png`.
    pub snapshot_counter: u32,
    /// Every placed machine with a `camera` in its def, resolved to the
    /// pose its lens looks from (rung 3): what a `camera:<id>` screen asks
    /// for by id. Rebuilt from the placements on every editor rebuild AND
    /// every count-unchanged move (`update_poses`), so a post dragged in the
    /// editor pans its screen the same frame.
    pub camera_posts: Vec<(String, CameraPose)>,
    /// The pages the screens framed this tick show (`frame_surfaces`), each once: what the
    /// next frame's page data reads to know a wall screen draws a page ([`page_drawn`]). Empty
    /// while a page covers the world (lib.rs frames no screen then, and clears it).
    pub framed_pages: Vec<GuiPage>,
    /// Counts `frame_surfaces` calls: the clock the page screens' turns are kept by.
    pub frame_tick: u64,
    /// The tick each surface's page was last drawn, by surface index (None: never, or the surfaces
    /// were rebuilt since). What [`page_turns`] ranks by.
    pub page_drawn_at: Vec<Option<u64>>,
    /// Aim assist (2026-11-06): the widget chosen last frame, by surface index and egui id, which
    /// the hysteresis keeps (`aim::pick`).
    pub aim_target: Option<(usize, egui::Id)>,
    /// What the main UI draws this frame for the chosen widget: its outline and, when the pointer
    /// was snapped onto it, the line from the crosshair (`aim::draw_overlay`). World space.
    pub aim_shown: Option<aim::Shown>,
    /// A press on a screen still held: the pointer moves by the ray's movement since the press
    /// (`aim::PressHold`), so a click stays a click.
    pub press: Option<aim::PressHold>,
    /// Where the pointing ray met the hovered screen's plane this frame (surface index, pixels):
    /// what a press records as its start.
    // reuse: not a reuse: this frame's input, written every frame.
    pub last_raw: Option<(usize, egui::Pos2)>,
}

/// Where the pointing ray lands this frame (`Screens::aim_at`): the screen, where its pointer goes,
/// where the ray met its plane, the widget chosen, and the overlay to draw.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Aimed {
    pub surface: usize,
    pub pointer: egui::Pos2,
    pub raw: Option<egui::Pos2>,
    pub target: Option<aim::Target>,
    pub shown: Option<aim::Shown>,
    /// The pointer follows a held press (the target and the overlay are kept as they were).
    pub held: bool,
}

/// Which of the page screens in view (`waiting`, by surface index) are drawn this frame: at most
/// `budget`, the longest-undrawn first (never-drawn before any), ties to the nearer (the order of
/// `waiting`). Every one when `reuse` is off: the Dev page's "turn off all reuse" switch draws every
/// screen in view every frame, as before 2026-10-31, since a screen's kept picture is a reuse.
pub(crate) fn page_turns(waiting: &[usize], drawn_at: &[Option<u64>], budget: usize, reuse: bool) -> Vec<usize> {
    if !reuse {
        return waiting.to_vec();
    }
    let mut order: Vec<(usize, usize)> = waiting.iter().copied().enumerate().collect();
    // None sorts before Some, then the older tick first; the stable sort keeps the nearer first.
    order.sort_by_key(|&(_, si)| drawn_at.get(si).copied().flatten());
    order.into_iter().take(budget).map(|(_, si)| si).collect()
}

/// The screens in view and in range that are framed this tick, before the turns (`ranked`: surface
/// index and distance, nearest first; `has_provider`: whether that surface has a provider;
/// `on_screen`: whether its picture is inside the camera's view). A screen whose picture is outside
/// the view is not framed at all: a camera screen downstairs that the old "in front of the camera"
/// test framed rendered the world for a picture nobody could see (1.85 ms of `cpu.screen_scene` in
/// the Bedroom's corner, measured 2026-11-27).
pub(crate) fn framed_in_view(ranked: &[(usize, f32)], has_provider: impl Fn(usize) -> bool, on_screen: impl Fn(usize) -> bool) -> Vec<usize> {
    let mut providers = 0usize;
    ranked
        .iter()
        .filter_map(|&(si, _)| {
            if !on_screen(si) {
                None
            } else if has_provider(si) {
                // A provider draws its own frame every time it is framed: the nearest four in view.
                providers += 1;
                (providers <= MAX_FRAMES_PER_TICK).then_some(si)
            } else {
                // A page screen in view takes turns with every other one, one page draw a frame.
                Some(si)
            }
        })
        .collect()
}

/// Whether a screen whose centre is `to` from the eye (and whose picture reaches `radius` metres from
/// that centre) is inside a view looking along `fwd` with `right` and `up`, `tan_half_v` the tangent
/// of half the lens's height and `aspect` its width over height.
pub(crate) fn in_view(to: Vec3, fwd: Vec3, right: Vec3, up: Vec3, tan_half_v: f32, aspect: f32, radius: f32) -> bool {
    let z = to.dot(fwd);
    if z <= -radius {
        return false;
    }
    let z = z.max(0.0);
    // The cone widened by the picture's own size, so a screen half in view still counts.
    to.dot(right).abs() <= z * tan_half_v * aspect + radius && to.dot(up).abs() <= z * tan_half_v + radius
}

/// Whether surface `si` is drawn every frame instead of taking turns: a screen with a provider
/// (video, camera, web), the hovered one, the dev-IPC target, and the one holding keyboard focus,
/// so a key typed into it shows at once and `wants_keyboard` lets game keys go the frame its field
/// lets go (the seams review of 2026-10-31: a focused screen not under the mouse waited up to four
/// frames for its turn).
pub(crate) fn drawn_every_frame(si: usize, has_provider: bool, hover: Option<usize>, ipc: Option<usize>, focused: Option<usize>) -> bool {
    has_provider || hover == Some(si) || ipc == Some(si) || focused == Some(si)
}

/// The camera posts among `placements`: (instance id, lens pose). Pure, so
/// a test can pin the pose a placed post resolves to.
pub fn camera_posts_from(placements: &[PlacedMachine]) -> Vec<(String, CameraPose)> {
    placements.iter().filter_map(|p| p.camera_pose().map(|pose| (p.id.clone(), pose))).collect()
}

impl Screens {
    /// Index of the surface for machine instance `id`.
    pub fn surface_index(&self, id: &str) -> Option<usize> {
        self.surfaces.iter().position(|s| s.core.id == id)
    }

    /// Whether a screen currently owns the keyboard: it holds focus AND its
    /// page has a focused text field. lib.rs skips gameplay key presses while
    /// this is true, the same way it does for an open in-world modal.
    pub fn keyboard_captured(&self) -> bool {
        self.focused.and_then(|i| self.surfaces.get(i)).map_or(false, |s| s.core.wants_keyboard())
    }

    /// Drop the dev-IPC interaction in flight because the screen it targets
    /// no longer exists (`why` names the cause: a placement rebuild, or a
    /// surface index that is gone), clearing its one-shot payload with it,
    /// and hand back the failure the caller writes to
    /// `debug/screen_done.json` (`ipc::write_screen_done`). `None` when
    /// nothing was in flight, so callers write nothing then. This is the
    /// one shape for "the request cannot finish": a rig waiting on the done
    /// file reads `{"ok": false, "error"}` at once instead of waiting out
    /// its own timeout, which is what happened before 2026-09-17, when two
    /// paths dropped the record silently (found by an adversarial review).
    /// Tested on a bare `Screens` because an `EngineState` needs a GPU.
    pub fn abandon_ipc(&mut self, why: &str) -> Option<serde_json::Value> {
        self.ipc_payload = None;
        let ipc = self.ipc.take()?;
        let msg = format!("screen request {:?} abandoned: {why}", ipc.action);
        log::warn!("Screen request: {msg}");
        Some(serde_json::json!({
            "ok": false,
            "error": msg,
            "action": ipc.action,
            "surface": ipc.surface,
        }))
    }

    /// Route a primary button press or release. Returns true when a screen
    /// took it (the caller then skips the game's own click action for a
    /// press). A press with no screen under the ray releases keyboard focus,
    /// so clicking away from a screen you were typing on hands the keys back
    /// to the game.
    pub fn route_button(&mut self, pressed: bool) -> bool {
        match self.hover {
            Some((si, uv)) => {
                if let Some(s) = self.surfaces.get_mut(si) {
                    // The surface's own entry point: the egui core AND the
                    // provider (a clip pauses on click) see the event.
                    s.button((uv.x, uv.y), pressed);
                    let (w, h) = s.core.size();
                    if pressed {
                        self.set_focus(Some(si));
                        // Aim assist: while the press is held the pointer moves only by the ray's
                        // movement from here (`aim::PressHold`), so the release lands where the
                        // press did and egui counts a click.
                        let pointer = egui::pos2(uv.x * w as f32, uv.y * h as f32);
                        let raw = self.last_raw.filter(|(r, _)| *r == si).map_or(pointer, |(_, p)| p);
                        self.press = Some(aim::PressHold { surface: si, pointer, raw });
                    } else {
                        self.press = None;
                    }
                    return true;
                }
                false
            }
            None => {
                if pressed {
                    self.set_focus(None);
                } else {
                    self.press = None;
                }
                false
            }
        }
    }

    /// Where the pointing ray (`eye`, unit `dir`, in the world frame; the quads are in the home
    /// frame, `so` is the station offset between them) lands this frame, with the aim assist on or
    /// off (`assist`, its cone `cone_deg`). The design's "How it picks":
    ///
    /// - A held press keeps its screen; the pointer moves by the ray's movement since the press.
    /// - Of the screens whose PICTURE the ray hits within each one's reach (`aim::reach_m`, which
    ///   grows with its size), the nearest; with the assist on, the widget on it is chosen by
    ///   `aim::pick` (the pointer may snap onto it).
    /// - With the assist on and no picture hit, the screens whose picture is within the cone, the
    ///   nearest in angle first: the first with a widget in the cone.
    pub(crate) fn aim_at(&self, eye: Vec3, dir: Vec3, home: &HomeFrame, assist: bool, cone_deg: f32, tuning: &crate::gui::screen_tuning::AimTuning) -> Option<Aimed> {
        let world = |q: &ScreenQuad| q.geom.drawn(home);
        if let Some(h) = self.press {
            let q = self.quads.iter().find(|q| q.surface == h.surface)?;
            let px = self.surfaces.get(h.surface)?.core.size();
            let raw = aim::plane_px(eye, dir, &world(q), px).map(|(r, _)| r);
            return Some(Aimed { surface: h.surface, pointer: h.pointer_for(raw, px), raw, target: None, shown: None, held: true });
        }
        let mut direct: Option<(usize, egui::Pos2, f32)> = None;
        let mut near: Vec<(usize, egui::Pos2, f32)> = Vec::new();
        for (qi, q) in self.quads.iter().enumerate() {
            let Some(s) = self.surfaces.get(q.surface) else { continue };
            let g = world(q);
            let px = s.core.size();
            let Some((raw, t)) = aim::plane_px(eye, dir, &g, px) else { continue };
            if t > aim::reach_m(&g, tuning) {
                continue;
            }
            if aim::on_picture(raw, px) {
                if direct.map_or(true, |b| t < b.2) {
                    direct = Some((qi, raw, t));
                }
            } else if assist {
                let a = aim::picture_angle_deg(eye, dir, &g, px, raw);
                if a <= cone_deg {
                    near.push((qi, raw, a));
                }
            }
        }
        let on = |qi: usize, raw: egui::Pos2| -> Option<Aimed> {
            let q = &self.quads[qi];
            let s = self.surfaces.get(q.surface)?;
            let px = s.core.size();
            let clamp = |p: egui::Pos2| egui::pos2(p.x.clamp(0.0, px.0 as f32), p.y.clamp(0.0, px.1 as f32));
            if !assist {
                return Some(Aimed { surface: q.surface, pointer: clamp(raw), raw: Some(raw), target: None, shown: None, held: false });
            }
            let current = self.aim_target.filter(|(si, _)| *si == q.surface).map(|(_, id)| id);
            let found = aim::targets(s.core.ctx());
            let p = aim::pick(eye, dir, &world(q), px, raw, &found, current, cone_deg, tuning);
            let shown = p.target.map(|t| aim::Shown::of(&world(q), px, &t, p.pointer, p.snapped));
            Some(Aimed { surface: q.surface, pointer: clamp(p.pointer), raw: Some(raw), target: p.target, shown, held: false })
        };
        if let Some((qi, raw, _)) = direct {
            return on(qi, raw);
        }
        near.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));
        near.into_iter().filter_map(|(qi, raw, _)| on(qi, raw)).find(|a| a.target.is_some())
    }

    /// Route a wheel notch to the hovered screen. Returns true when taken.
    pub fn route_scroll(&mut self, lines: f32) -> bool {
        if let Some((si, uv)) = self.hover {
            if let Some(s) = self.surfaces.get_mut(si) {
                s.core.scroll((uv.x, uv.y), lines);
                return true;
            }
        }
        false
    }

    /// Route a key event (and the text it typed, if any) to the focused
    /// screen while its page wants keyboard input. The Back key (`back`: the
    /// keymap's menu_back, Escape as shipped) always releases focus instead.
    /// Returns true when the screen took the event, in which case the caller
    /// runs no gameplay handler for it.
    ///
    /// `key_name` is the winit `KeyCode` debug name ("KeyA", "Digit1",
    /// "Enter", "ArrowLeft"); egui's `Key::from_name` reads the un-prefixed
    /// forms, so the two prefixes are stripped here.
    pub fn route_key(&mut self, key_name: &str, back: bool, pressed: bool, text: Option<&str>, modifiers: egui::Modifiers) -> bool {
        let Some(si) = self.focused else { return false };
        if back {
            if pressed {
                self.set_focus(None);
            }
            return true;
        }
        let Some(s) = self.surfaces.get_mut(si) else { return false };
        if !s.core.wants_keyboard() {
            return false;
        }
        if let Some(key) = egui_key_from_winit_name(key_name) {
            s.core.key(key, pressed, modifiers);
        }
        // Typed text only on the press, and never while Ctrl is held (a
        // Ctrl+A is a shortcut, not the letter a).
        if pressed && !modifiers.ctrl && !modifiers.command {
            if let Some(t) = text {
                if !t.chars().any(|c| c.is_control()) {
                    s.core.text(t);
                }
            }
        }
        true
    }

    fn set_focus(&mut self, next: Option<usize>) {
        if self.focused == next {
            return;
        }
        if let Some(prev) = self.focused.and_then(|i| self.surfaces.get_mut(i)) {
            prev.core.set_focus(false);
        }
        if let Some(s) = next.and_then(|i| self.surfaces.get_mut(i)) {
            s.core.set_focus(true);
        }
        self.focused = next;
    }

    /// The display quads for the scene pass, one `RenderObject` each, placed
    /// with the body's own position + yaw.
    pub fn push_render_objects(&self, out: &mut Vec<RenderObject>) {
        for q in &self.quads {
            out.push(RenderObject {
                fade: 0.0,
                position: q.position,
                rotation: Quat::from_rotation_y(q.yaw_deg.to_radians()),
                scale: Vec3::ONE,
                mesh: q.mesh,
                material: q.material,
            });
        }
    }

    /// Recompute the quads' world geometry for a count-unchanged move (an
    /// editor drag). No surface or renderer slot changes.
    pub fn update_poses(&mut self, placements: &[PlacedMachine]) {
        for q in &mut self.quads {
            let Some(p) = placements.iter().find(|p| p.id == q.id) else { continue };
            let Some(def) = p.screen.as_ref() else { continue };
            let pos = Vec3::new(p.pos.0, p.pos.1, p.pos.2);
            q.position = pos;
            q.yaw_deg = p.rotation;
            q.geom = quad_from_placement(pos, p.size, p.rotation, &def.face, def.bezel_m);
        }
        // A camera post moves with the same drag; its screen follows on the
        // next due render.
        self.camera_posts = camera_posts_from(placements);
    }
}

/// The editor's count-unchanged rebuild (a move, a resize, the cog's choice, 2026-11-06): the
/// placed screens follow their placements. A move recomputes geometry only (`update_poses`: no
/// surface or renderer slot is touched, so a page keeps its scroll state). A resize (a new body
/// size or surface pixel size) or a new source rebuilds that screen's body mesh here and the
/// screen set through `sync_screens`, which keeps every surface it can (a page surface is resized
/// in place). `placements` is in the order of `state.machine_objects`, the fast path's own
/// invariant (`home_meshes::rebuild_machine_objects`).
pub(crate) fn follow_placements(state: &mut EngineState, placements: &[PlacedMachine]) {
    let mut reshape = placements.iter().filter(|p| p.screen.is_some()).count() != state.screens.quads.len();
    for (i, p) in placements.iter().enumerate() {
        let Some(def) = p.screen.as_ref() else { continue };
        let Some(q) = state.screens.quads.iter().find(|q| q.id == p.id) else {
            reshape = true;
            continue;
        };
        let source_changed = state.screens.surfaces.get(q.surface).map_or(true, |s| s.core.source_id != def.source);
        if q.body_size != p.size {
            // The body follows the picture (`body_size_for_display`), its mesh replaced in its own
            // slot. A model body keeps its model: a model is fitted to the def's height, never
            // stretched (no shipped screen has one).
            if p.model.is_none() {
                if let Some(&(mesh_slot, _, _, _)) = state.machine_objects.get(i) {
                    let mesh = crate::engine::home_meshes::machine_mesh(&gpu!(state).renderer.device, &p.shape, p.size);
                    gpu!(state).renderer.replace_mesh(mesh_slot, mesh);
                }
            }
            reshape = true;
        }
        if source_changed || q.px != def.px {
            reshape = true;
        }
    }
    if reshape {
        sync_screens(state, placements);
    } else {
        state.screens.update_poses(placements);
    }
}

/// Rebuild the screen set from the current placements: create a surface and
/// a display quad for every placed machine whose def has a `screen`, REUSE
/// the surface of an instance that already had one (an editor move must not
/// recreate contexts, which would drop the page's scroll state), and drop
/// the surfaces of instances that are gone. Renderer mesh/material slots
/// follow the same prior-slot reuse the machine bodies use: a screen that
/// persists keeps its slots (mesh replaced in place), a new one gets fresh
/// slots, a removed one's slots are orphaned once (bounded).
pub(crate) fn sync_screens(state: &mut EngineState, placements: &[PlacedMachine]) {
    let mut old_surfaces = std::mem::take(&mut state.screens.surfaces);
    let old_quads = std::mem::take(&mut state.screens.quads);
    let mut surfaces: Vec<ScreenSurface> = Vec::new();
    let mut quads: Vec<ScreenQuad> = Vec::new();
    for p in placements {
        let Some(def) = p.screen.as_ref() else { continue };
        if face_basis(&def.face, 1.0, 1.0, 1.0).is_none() {
            log::warn!(
                "[Screens] {}: unknown face {:?} (front/back/left/right/top); using front",
                p.id,
                def.face
            );
        }
        let (w, h) = (def.px.0.max(1), def.px.1.max(1));
        // Reuse the existing surface when it still shows the same source; a
        // changed source means a new context, texture and provider. A page
        // surface whose pixel size changed (the screen was resized in the
        // build editor, 2026-11-06) is resized IN PLACE, so its context, and
        // with it the page's scroll and open state, survives the resize. A
        // provider may have resized its surface to its frame (see
        // `ScreenSurface::resize`), so a surface with a provider keeps its size;
        // when its screen's shape changes it is made anew (a stream letterboxes
        // into, and a clip remembers, the surface it started on), but not while
        // that screen is being dragged (a new socket or decoder every frame):
        // the release asks for one more rebuild, which makes it then.
        let old_px = old_quads.iter().find(|q| q.id == p.id).map(|q| q.px);
        let dragging = matches!(&state.construction_object_grab, Some(crate::engine::state::ObjectGrab::Screen(g)) if g.id == p.id);
        let reused = old_surfaces
            .iter()
            .position(|s| s.core.id == p.id)
            .map(|i| old_surfaces.remove(i))
            .filter(|s| s.core.source_id == def.source && (s.provider().is_none() || dragging || old_px == Some(def.px)));
        // The pixel size this quad's surface was made for: a provider surface kept through a drag
        // keeps its old one, so the rebuild after the release sees the change.
        let built_px = match &reused {
            Some(s) if s.provider().is_some() => old_px.unwrap_or(def.px),
            _ => def.px,
        };
        let mut resized = false;
        let (surface, surface_is_new) = match reused {
            Some(mut s) => {
                if s.provider().is_none() && s.size() != (w, h) {
                    s.resize(&gpu!(state).renderer.device, w, h);
                    resized = s.take_view_changed();
                }
                (s, false)
            }
            None => {
                // The provider comes first because it decides the texture
                // format: a camera screen is written by the present pass
                // (the world is drawn into a scratch, then presented), which
                // draws in the display's format (renderer/scene_target.rs).
                let provider = provider_for(&ScreenSource::parse(&def.source));
                let format = provider
                    .as_ref()
                    .map_or(SURFACE_FORMAT, |pr| pr.surface_format(gpu!(state).renderer.surface_format())); // display-format: the present pass writes a camera screen
                let mut s = ScreenSurface::new_with_format(
                    &gpu!(state).renderer.device,
                    &p.id,
                    &def.source,
                    w,
                    h,
                    &state.theme,
                    format,
                );
                s.set_provider(provider);
                // The frame-cost timers, so the screen's egui pass is timed
                // as `gpu.screen_ui` (None on an adapter without timestamp
                // queries: the pass is then simply untimed).
                s.set_gpu_timers(gpu!(state).renderer.gpu_timers());
                (s, true)
            }
        };
        let si = surfaces.len();
        surfaces.push(surface);
        let pos = Vec3::new(p.pos.0, p.pos.1, p.pos.2);
        let local = quad_from_placement(Vec3::ZERO, p.size, 0.0, &def.face, def.bezel_m);
        let mesh = screen_quad_mesh(&gpu!(state).renderer.device, &local);
        // The material tints the page white (the page as drawn) at the def's
        // brightness; roughness 1 / metallic 0 are ignored by the emitter
        // path but keep the uniform sane if the type is ever bisected.
        let (mesh_slot, material_slot) = match old_quads.iter().find(|q| q.id == p.id) {
            Some(prior) => {
                gpu!(state).renderer.replace_mesh(prior.mesh, mesh);
                gpu!(state).renderer.update_material_full(
                    prior.material,
                    [1.0, 1.0, 1.0, 1.0],
                    0.0,
                    1.0,
                    crate::renderer::materials::MATERIAL_TYPE_SCREEN,
                    def.brightness,
                );
                if surface_is_new || resized {
                    gpu!(state).renderer.set_material_albedo_view(prior.material, surfaces[si].view());
                }
                (prior.mesh, prior.material)
            }
            None => {
                let mi = gpu!(state).renderer.add_mesh(mesh);
                let ma = gpu!(state).renderer.add_material_with_albedo_view(
                    [1.0, 1.0, 1.0, 1.0],
                    0.0,
                    1.0,
                    crate::renderer::materials::MATERIAL_TYPE_SCREEN,
                    def.brightness,
                    surfaces[si].view(),
                );
                (mi, ma)
            }
        };
        quads.push(ScreenQuad {
            id: p.id.clone(),
            geom: quad_from_placement(pos, p.size, p.rotation, &def.face, def.bezel_m),
            surface: si,
            mesh: mesh_slot,
            material: material_slot,
            position: pos,
            yaw_deg: p.rotation,
            body_size: p.size,
            px: built_px,
            brightness: def.brightness,
        });
    }
    if !old_surfaces.is_empty() {
        log::info!("[Screens] dropped {} surface(s) whose machine is gone", old_surfaces.len());
    }
    // Indices changed: hover is recomputed next frame, focus is released,
    // and any IPC interaction in flight is abandoned WITH a done file (a
    // rig must never wait out its own timeout on a request the engine
    // dropped; the helper clears the one-shot payload too).
    state.screens.surfaces = surfaces;
    state.screens.quads = quads;
    state.screens.hover = None;
    state.screens.focused = None;
    // Surface indices changed: the aim assist's choice, its overlay and a held press go with them.
    state.screens.aim_target = None;
    state.screens.aim_shown = None;
    state.screens.press = None;
    state.screens.last_raw = None;
    // The page screens' turns start over: every screen is drawn as if it never was.
    state.screens.page_drawn_at.clear();
    if let Some(done) = state.screens.abandon_ipc("the placed screens were rebuilt while it was in flight") {
        crate::engine::ipc::write_screen_done(done);
    }
    state.screens.camera_posts = camera_posts_from(placements);
    if !state.screens.quads.is_empty() {
        log::info!("[Screens] {} in-world screen(s) placed", state.screens.quads.len());
    }
}

/// Whether screens take input this frame: the world is up, no menu page is
/// covering it, and no editor / showroom / modal / death screen owns the
/// pointer instead.
fn interactive(state: &EngineState) -> bool {
    state.world_loaded
        && state.gui_state.shell.active_page == GuiPage::None
        && !state.gui_state.build.construction_active
        && !state.gui_state.build.showroom_active
        && !state.gui_state.in_world_modal_open()
        && state.gui_state.world.player_death_cause.is_none()
}

/// The ray the player points with: the camera's own look ray while the
/// cursor is grabbed (mouse-look), the cursor's world ray while it is free
/// (Alt held, the F10 sidebar) unless the main UI has something interactive
/// under the cursor, in which case the world gets no ray at all.
fn pointing_ray(state: &EngineState) -> Option<(Vec3, Vec3)> {
    if state.cursor_free {
        if state.egui_ctx.egui_wants_pointer_input() {
            return None;
        }
        let sz = gpu_ref!(state).window.inner_size();
        let (o, d) = state.camera.pick_ray(state.cursor_pos, (sz.width as f32, sz.height as f32));
        if d.length_squared() < 0.5 {
            return None;
        }
        Some((o, d))
    } else {
        Some((state.camera.effective_position(), state.camera.forward()))
    }
}

/// Per frame, BEFORE the scene passes: aim the ray, find the nearest screen
/// within reach, and move that screen's pointer (or take it away). Also
/// The click / wheel / key events themselves are routed at winit event time
/// against the hover computed here, one frame stale at most; `route_button`
/// returns true when a screen took the press and lib.rs withholds that
/// press from the game's own click action.
pub(crate) fn update(state: &mut EngineState) {
    if state.screens.surfaces.is_empty() {
        return;
    }
    let ray = if interactive(state) { pointing_ray(state) } else { None };
    if ray.is_none() || !state.lmb_held {
        // No pointing (a menu, the editor, a modal), or the button is already up (its release
        // went to a panel and never reached the screen): a held press cannot be released on a
        // screen any more, so it is dropped rather than left to steer the next look.
        state.screens.press = None;
    }
    let home = state.home_frame();
    let assist = state.gui_state.prefs.settings.screen_aim_assist;
    let cone = state.gui_state.prefs.settings.screen_aim_cone_deg;
    let aimed = ray.and_then(|(o, d)| state.screens.aim_at(o, d.normalize_or_zero(), &home, assist, cone, &crate::gui::screen_tuning::tuning().aim));
    let screens = &mut state.screens;
    let held = screens.ipc.as_ref().map(|i| i.surface);
    let prev = screens.hover.map(|(si, _)| si);
    let next = aimed.map(|a| a.surface);
    if let Some(p) = prev {
        if next != Some(p) && held != Some(p) {
            if let Some(s) = screens.surfaces.get_mut(p) {
                s.core.pointer_gone();
            }
        }
    }
    match aimed {
        Some(a) => {
            let Some((w, h)) = screens.surfaces.get(a.surface).map(|s| s.core.size()) else {
                screens.hover = None;
                return;
            };
            let uv = (a.pointer.x / w.max(1) as f32, a.pointer.y / h.max(1) as f32);
            if held != Some(a.surface) {
                if let Some(s) = screens.surfaces.get_mut(a.surface) {
                    s.core.pointer_moved(uv);
                }
            }
            screens.hover = Some((a.surface, egui::pos2(uv.0, uv.1)));
            screens.last_raw = a.raw.map(|r| (a.surface, r));
            if !a.held {
                screens.aim_target = a.target.map(|t| (a.surface, t.id));
                screens.aim_shown = a.shown;
            }
        }
        None => {
            screens.hover = None;
            screens.last_raw = None;
            screens.aim_target = None;
            screens.aim_shown = None;
        }
    }
}

/// The way from the eye to a screen whose middle is at `middle` (ship metres), and how far it is: None for one past `FRAME_RANGE_M`, one
/// behind the lens, and one over the deck while the eye is in the closed space under it (`rooms`, closed_rooms.rs). The last since
/// 2027-01-01: the square's screen was drawn for a person in the hall 18 m under it, 4.4 ms of the processor's time a frame, and
/// while any camera's screen is drawn all that stands on the deck is made ready too.
fn before_you(middle: Vec3, home: &HomeFrame, cam: Vec3, fwd: Vec3, rooms: Option<&crate::engine::closed_rooms::ClosedRooms>) -> Option<(Vec3, f32)> {
    if rooms.is_some_and(|r| !r.reached(middle, 0.0)) {
        return None;
    }
    let to = home.to_render(middle) - cam;
    let dist = to.length();
    (dist <= FRAME_RANGE_M && to.dot(fwd) > 0.0).then_some((to, dist))
}

/// Draw the pages of the surfaces that matter this frame into their
/// textures: the nearest `MAX_FRAMES_PER_TICK` within `FRAME_RANGE_M` and in
/// front of the camera, plus the hovered one and any dev-IPC target. Of the
/// nearest, the PAGE screens take turns, `PAGE_FRAMES_PER_TICK` a frame
/// ([`page_turns`]); the hovered one, the IPC target and any screen with a
/// provider are drawn every frame. A surface not drawn keeps its last image
/// (the texture persists), so a distant wall still shows a page, just a
/// frozen one, and a near one between its turns.
///
/// Must run outside the main egui closure and before the scene passes (see
/// the module doc). `lists` is this frame's draw lists as built so far, in
/// the HOME frame: what a camera screen renders (rung 3).
///
/// Camera screens: among the surfaces chosen this frame, the world is
/// rendered for AT MOST ONE world screen, the most-starved one that is due
/// (`camera::pick_due`: never rendered first, then the oldest render, each
/// at least `camera::CAMERA_INTERVAL` after its last). The render happens
/// here, before the surfaces' own `frame`, so the scene pass that follows
/// samples this frame's view, never last frame's. Skipped screens keep
/// their last image.
pub(crate) fn frame_surfaces(state: &mut EngineState, lists: &SceneDrawLists) {
    if state.screens.surfaces.is_empty() {
        state.screens.framed_pages.clear();
        return;
    }
    let cam = state.camera.effective_position();
    let fwd = state.camera.forward();
    let right = state.camera.right();
    let home = state.home_frame();
    let mut ranked: Vec<(usize, f32)> = Vec::new();
    // Which screens' pictures are inside the view (rung 3, the control room): every PAGE screen in
    // view takes turns, so one off to the side or behind the lens's edge does not take a turn from
    // one the player can see.
    let up = right.cross(fwd).normalize_or_zero();
    let tan_half_v = (state.camera.fov_degrees.to_radians() * 0.5).tan();
    let aspect = state.camera.aspect.max(0.1);
    let mut on_screen = vec![false; state.screens.surfaces.len()];
    let rooms = crate::engine::closed_rooms::around_the_eye(state);
    for q in &state.screens.quads {
        if let Some((to, dist)) = before_you(q.geom.middle(), &home, cam, fwd, rooms.as_ref()) {
            ranked.push((q.surface, dist));
            let radius = (q.geom.u_axis + q.geom.v_axis).length() * 0.5;
            if let Some(v) = on_screen.get_mut(q.surface) {
                *v = in_view(to, fwd, right, up, tan_half_v, aspect, radius);
            }
        }
    }
    // The world context for EVERY surface with a provider, framed or not: a
    // clip's sound keeps coming from its screen while the player faces away
    // or walks off, so its volume and pan follow the listener every frame,
    // independent of the framing budget below. A surface with no provider
    // is skipped inside `world_update` (nothing to place).
    //
    // This walks the QUADS, and relies on there being exactly one quad per
    // surface, which `sync_screens` guarantees by construction (one
    // placement makes one surface and one quad, `surface: si`). If a surface
    // ever gets a second quad (a two-sided display, a mirror), this loop
    // must dedupe by surface index, or that surface's provider would get two
    // world updates a frame and its mix would be sent twice (harmless for
    // the epsilon gate, wasteful for the audio thread). Not deduped today
    // because the invariant holds and a per-frame seen-set is a cost paid
    // for a case that does not exist.
    {
        let EngineState { screens, audio, .. } = state;
        let Screens { surfaces, quads, .. } = screens;
        for q in quads.iter() {
            let Some(s) = surfaces.get_mut(q.surface) else { continue };
            let centre = home.to_render(q.geom.middle());
            if s.provider().is_none() {
                // A page screen: the sound of the videos its chat plays, from where it is (BUG-258).
                if let Some(audio) = audio.as_mut() {
                    place_page_sound(&mut s.core, centre, cam, right, audio);
                }
                continue;
            }
            let mut world = ScreenWorld {
                screen_centre: centre.to_array(),
                listener_pos: cam.to_array(),
                listener_right: right.to_array(),
                audio: audio.as_mut(),
            };
            s.world_update(&mut world);
        }
    }
    ranked.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    let mut chosen: Vec<usize> = {
        let surfaces = &state.screens.surfaces;
        framed_in_view(&ranked, |si| surfaces.get(si).is_some_and(|s| s.provider().is_some()), |si| on_screen.get(si).copied().unwrap_or(false))
    };
    if let Some((si, _)) = state.screens.hover {
        if !chosen.contains(&si) {
            chosen.push(si);
        }
    }
    if let Some(si) = state.screens.ipc.as_ref().map(|i| i.surface) {
        if !chosen.contains(&si) {
            chosen.push(si);
        }
    }
    // The screen being resized or moved in the build editor (2026-11-06) is drawn every frame, so
    // its page follows its new shape at once instead of waiting for its turn.
    let edited = match &state.construction_object_grab {
        Some(crate::engine::state::ObjectGrab::Screen(g)) => state.screens.surface_index(&g.id),
        _ => None,
    };
    if let Some(si) = edited {
        if !chosen.contains(&si) {
            chosen.push(si);
        }
    }

    // World screens (rung 3): one render this frame at most. The surfaces
    // are taken out of the state for the call because the render needs the
    // WHOLE engine state (renderer, star renderer, sun, anchors) while the
    // provider needs its surface as the target; nothing in the render path
    // reads `screens.surfaces`, and they go straight back.
    let now = std::time::Instant::now();
    let candidates: Vec<(usize, Option<std::time::Instant>)> = chosen
        .iter()
        .filter_map(|&si| {
            let st = state.screens.surfaces.get(si)?.world_render()?;
            st.due(now).then_some((si, st.last))
        })
        .collect();
    if let Some(si) = camera::pick_due(&candidates) {
        let mut surfaces = std::mem::take(&mut state.screens.surfaces);
        if let Some(s) = surfaces.get_mut(si) {
            let mut world = camera::EngineWorld { state, lists, surface: si };
            s.render_world(&mut world, now);
        }
        state.screens.surfaces = surfaces;
    }

    // Disjoint borrows of EngineState: the surfaces, the renderer's device
    // and queue, the theme and the shared GuiState.
    // The pages the screens framed this tick show. A screen showing the Avatar page needs the
    // Garden data, built only on a frame that draws that page (engine/garden_mirror.rs); the
    // Quests chain window stays open while one shows Quests (lib.rs, the quest mirror, next frame).
    let framed = pages_of(chosen.iter().filter_map(|&si| state.screens.surfaces.get(si)).map(|s| &s.core.source));
    // The page screens take turns (PAGE_FRAMES_PER_TICK, 2026-10-31): the hovered screen, the focused
    // one, the dev-IPC target and every screen with a provider are drawn every frame
    // (`drawn_every_frame`); of the other screens in view,
    // the longest-undrawn are drawn this frame and the rest keep their picture. `framed_pages` still
    // names every page in view, so the Quests chain window stays open between a screen's turns.
    let tick = state.screens.frame_tick;
    state.screens.frame_tick = tick.wrapping_add(1);
    let n_surfaces = state.screens.surfaces.len();
    state.screens.page_drawn_at.resize(n_surfaces, None);
    let (hover, ipc, focused) = (state.screens.hover.map(|(h, _)| h), state.screens.ipc.as_ref().map(|i| i.surface), state.screens.focused);
    let every_frame = |si: usize, s: &ScreenSurface| drawn_every_frame(si, s.provider().is_some(), hover, ipc, focused) || edited == Some(si);
    let waiting: Vec<usize> = chosen
        .iter()
        .copied()
        .filter(|&si| state.screens.surfaces.get(si).is_some_and(|s| !every_frame(si, s)))
        .collect();
    // Of those only the ones due for another look (`ScreenSurface::page_due`, 2026-12-28); the others keep their picture.
    let now = std::time::Instant::now();
    let due: Vec<usize> = waiting.iter().copied().filter(|&si| state.screens.surfaces.get(si).is_some_and(|s| s.page_due(now))).collect();
    let turns = page_turns(&due, &state.screens.page_drawn_at, PAGE_FRAMES_PER_TICK, humanity_core::reuse::enabled());
    let drawn: Vec<usize> = chosen.iter().copied().filter(|si| !waiting.contains(si) || turns.contains(si)).collect();
    for &si in &drawn {
        state.screens.page_drawn_at[si] = Some(tick);
    }
    // A screen showing the Home page needs the Garden data, built only on a frame that draws
    // that page (the Garden section of its Your things); from a wall screen it rotates through its
    // rows rather than rebuilding all of them at once when the screen comes back into view
    // (engine/garden_mirror.rs).
    if pages_of(drawn.iter().filter_map(|&si| state.screens.surfaces.get(si)).map(|s| &s.core.source)).contains(&GuiPage::YourHome) {
        crate::engine::garden_mirror::build_for_wall_screen(state);
    }
    // A page screen's first sight is spread over its first turns (stutter survey 2, 2026-10-31,
    // `screen_surface::turn_plan`): the turn that builds its page's own data (above) draws nothing
    // more, the next runs the page's warm-up, the one after paints. Not for the dev IPC's target.
    let spread = humanity_core::reuse::enabled();
    let readying: Vec<usize> = drawn
        .iter()
        .copied()
        .filter(|&si| {
            state.screens.surfaces.get(si).is_some_and(|s| {
                Some(si) != ipc && turn_plan(s.core.runs(), s.data_readied, page_has_frame_data(&s.core.source), spread) == Turn::ReadyData
            })
        })
        .collect();
    for &si in &readying {
        if let Some(s) = state.screens.surfaces.get_mut(si) {
            s.data_readied = true;
        }
    }
    let drawn: Vec<usize> = drawn.into_iter().filter(|si| !readying.contains(si)).collect();
    for &si in &drawn {
        if let Some(s) = state.screens.surfaces.get_mut(si) {
            s.ipc_target = Some(si) == ipc;
        }
    }
    state.screens.framed_pages = framed;
    let EngineState { screens, gpu, theme, gui_state, .. } = state;
    let renderer = &mut gpu.as_mut().expect("the view ran with no GPU").renderer;
    let Screens { surfaces, quads, .. } = screens;
    // A page on a wall screen is not one the player opened (2026-10-04): the
    // views it marks for a quest step are dropped (`quest_hooks::off_the_record`),
    // or the Entry's inventory wall would finish the opening's "check
    // your vitals: press I" the moment the player woke up facing it.
    crate::engine::quest_hooks::off_the_record(gui_state, |gui_state| {
        for si in drawn {
            if let Some(s) = surfaces.get_mut(si) {
                s.frame(&renderer.device, &renderer.queue, theme, gui_state);
                // A provider that resized its surface to its frame left the
                // scene material pointing at the old texture; rebind it now,
                // before the scene pass samples it.
                if s.take_view_changed() {
                    for q in quads.iter().filter(|q| q.surface == si) {
                        renderer.set_material_albedo_view(q.material, s.view());
                    }
                }
            }
        }
    });
}

/// The sound of the videos a page screen's chat plays (BUG-258, 2026-11-06), placed at the screen:
/// its centre `centre` heard by a listener at `listener` whose right is `right`, the falloff and the
/// pan of a film on an in-world screen (`video::audio_placement`), on the world-sound bus under the
/// master volume, with the chat's own volume bar and Mute on top. `frame_surfaces` calls it every
/// frame for every page screen, framed or not, so the sound follows the listener the way a clip's
/// does. Before, a wall screen's chat videos were never handed to the mixer: they played silent and
/// their Mute and volume did nothing.
pub(crate) fn place_page_sound(core: &mut crate::gui::screen_surface::ScreenCore, centre: Vec3, listener: Vec3, right: Vec3, audio: &mut humanity_core::audio::AudioManager) {
    let (falloff, pan) = video::audio_placement(centre, listener, right);
    core.sync_page_sound(audio, crate::gui::widgets::video_view::SoundPlace::World { falloff, pan });
}

/// One chat video at a time across the app screen and every wall screen (the operator, 2026-11-06:
/// "Agreed."): every page screen's chat videos give way to a Play pressed since in another set (the
/// app's, or another screen's), framed or not (`ChatVideos::yield_if_elsewhere`). The main loop calls
/// it every frame before the screens are framed, which covers a page covering the world, when no
/// screen draws (so none would otherwise notice the app's video start). A few comparisons a screen.
pub(crate) fn chat_videos_one_at_a_time(screens: &mut Screens) {
    for s in screens.surfaces.iter_mut() {
        s.core.yield_chat_video();
    }
}

#[cfg(test)]
#[path = "screens_sound_tests.rs"]
mod sound_tests;

#[cfg(test)]
#[path = "screens/control_room_tests.rs"]
mod control_room_tests;

/// Whether a screen showing `source` has data of its own built on a frame that draws it: the
/// Home page's Garden rows (engine/garden_mirror.rs, built in `frame_surfaces` before the
/// screens draw), whose first build, every grow area at once, is a turn of its own on the screen's
/// first sight (`screen_surface::Turn::ReadyData`).
pub(crate) fn page_has_frame_data(source: &ScreenSource) -> bool {
    matches!(source, ScreenSource::Page(GuiPage::YourHome))
}

/// The pages that `sources` show, in order, each once.
pub(crate) fn pages_of<'a>(sources: impl Iterator<Item = &'a ScreenSource>) -> Vec<GuiPage> {
    let mut pages = Vec::new();
    for s in sources {
        if let ScreenSource::Page(p) = s {
            if !pages.contains(p) {
                pages.push(*p);
            }
        }
    }
    pages
}

/// Is `page` drawn this frame: the main screen's open page, or the page of an in-world screen
/// framed this tick (`framed`, `Screens::framed_pages`)? What keeps the Quests chain window open
/// on a wall screen (lib.rs, the quest mirror), the way garden_mirror.rs builds the Garden data for
/// an Inventory screen.
pub(crate) fn page_drawn(main: GuiPage, framed: &[GuiPage], page: GuiPage) -> bool {
    main == page || framed.contains(&page)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1.0e-4
    }

    /// NO SCREEN IS DRAWN FOR SOMEBODY UNDER THE DECK IT STANDS ON: from the hall under the town each of its screens is out, near as it is
    /// and looked at; from the square the same ones are in. And one down there is drawn from down there.
    /// Seen red on 2027-01-02: with the rooms in reach not asked.
    #[test]
    fn a_screen_over_the_deck_is_not_drawn_for_an_eye_under_it() {
        use crate::engine::closed_rooms::ClosedRooms;
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, None).expect("the shipped ship");
        let things = humanity_systems::grow_machines::load_home(&data.join("machines/home_cell.ron")).expect("the shipped machines");
        let placed = things.placements(&std::collections::HashMap::new(), Some(&ship.zone_rects()));
        let screen = placed.iter().find(|p| p.id == "square_screen_1").expect("the square has its screen");
        let middle = Vec3::new(screen.pos.0, screen.top_y - 0.6, screen.pos.2);
        let home = HomeFrame::at(Vec3::ZERO);
        // The same eye twice, 4 m beside the screen in plan: in the hall 18 m down, and on the square.
        for (y, drawn) in [(-16.3, false), (1.7, true)] {
            let eye = Vec3::new(middle.x + 4.0, y, middle.z + 1.0);
            let rooms = ClosedRooms::around(&ship, eye);
            assert_eq!(rooms.is_some(), !drawn, "{eye} is under the deck or not");
            let toward = (middle - eye).normalize();
            assert_eq!(before_you(middle, &home, eye, toward, rooms.as_ref()).is_some(), drawn, "from {eye} the screen at {middle}");
            assert!(before_you(middle, &home, eye, toward, None).is_some(), "it is near enough, and looked at");
            let beside = eye + Vec3::new(3.0, 0.0, 0.0);
            assert!(before_you(beside, &home, eye, Vec3::X, rooms.as_ref()).is_some(), "a screen beside the eye is drawn");
        }
    }

    /// A page is drawn on the main screen or on a wall screen framed this tick, and only then
    /// (2026-10-30): the Quests chain window, cleared on every frame its page was not drawn, could
    /// never open on a wall screen, because the main screen's page is None in the world.
    ///
    /// Seen red 2026-10-30 with `page_drawn` reading the main screen only: "a wall screen framed
    /// this tick shows Quests".
    #[test]
    fn a_page_on_a_framed_wall_screen_is_drawn() {
        let framed = pages_of(
            [ScreenSource::Page(GuiPage::Maps), ScreenSource::Video("v".into()), ScreenSource::Page(GuiPage::Maps), ScreenSource::Page(GuiPage::Avatar)].iter(),
        );
        assert_eq!(framed, vec![GuiPage::Maps, GuiPage::Avatar], "each page once, and only pages");
        assert!(page_drawn(GuiPage::Avatar, &[], GuiPage::Avatar), "the main screen's page");
        assert!(page_drawn(GuiPage::None, &framed, GuiPage::Avatar), "a wall screen framed this tick shows Play");
        assert!(!page_drawn(GuiPage::None, &[GuiPage::Maps], GuiPage::Avatar), "another page's screen");
        assert!(!page_drawn(GuiPage::Chat, &[], GuiPage::Avatar), "nowhere");
    }

    /// Page screens in view take turns (2026-10-31, the stutter survey: four page screens in view
    /// cost 5 to 11 ms of EVERY frame, each re-running its page). One a frame, the longest-undrawn
    /// first, a never-drawn one before any, ties to the nearer; over four frames each of four is
    /// drawn once; with the Dev page's "turn off all reuse" switch on, every one every frame.
    ///
    /// Seen red 2026-10-31 with `page_turns` returning every waiting screen (the old behaviour):
    /// "one page screen a frame".
    #[test]
    fn page_screens_take_turns_longest_undrawn_first() {
        // Surfaces 0..4 in view, nearest first: 2, 0, 3, 1. Surface 3 was never drawn.
        let waiting = [2, 0, 3, 1];
        let drawn_at = vec![Some(7), Some(5), Some(6), None];
        assert_eq!(page_turns(&waiting, &drawn_at, 1, true), vec![3], "one page screen a frame: the never-drawn one");
        assert_eq!(page_turns(&waiting, &[Some(7), Some(5), Some(6), Some(8)], 1, true), vec![1], "then the oldest");
        assert_eq!(page_turns(&waiting, &[Some(4), Some(4), Some(4), Some(4)], 1, true), vec![2], "a tie goes to the nearer");
        // Run four frames: each screen once, none twice.
        let mut at: Vec<Option<u64>> = vec![None; 4];
        let mut seen = Vec::new();
        for tick in 0..4 {
            let t = page_turns(&waiting, &at, PAGE_FRAMES_PER_TICK, true);
            assert_eq!(t.len(), 1);
            at[t[0]] = Some(tick);
            seen.push(t[0]);
        }
        seen.sort();
        assert_eq!(seen, vec![0, 1, 2, 3], "four frames draw each of four screens once");
        // Reuse off: every screen in view, every frame (each kept picture is a reuse).
        assert_eq!(page_turns(&waiting, &drawn_at, 1, false), waiting.to_vec());
        // A surface index past the record (surfaces just rebuilt) counts as never drawn.
        assert_eq!(page_turns(&[5, 0], &[Some(1)], 1, true), vec![5]);
    }

    /// TWELVE PAGE SCREENS IN VIEW ARE ALL LIVE (in-world screens rung 3, the control room,
    /// 2026-11-27): every page screen in view and in range joins the turns, one page draw a frame,
    /// so twelve of them are each redrawn within twelve frames and none is frozen; the screens with
    /// a provider (a video, a camera, the web view), drawn by their providers every frame, keep the
    /// nearest-four cap. With the Dev page's "turn off all reuse" switch every one of the twelve is
    /// redrawn every frame.
    ///
    /// Seen red 2026-11-27 with `framed_in_view` keeping today's nearest four of any kind: "the
    /// provider screens keep the nearest-four cap: [12, 0, 1, 2]" (left 1, right 4): the old rule
    /// framed four screens in all, so eight of the twelve page screens never had a turn.
    /// The provider half (a provider screen outside the view is not framed either) seen red the same
    /// day with providers exempt from the view test: the line naming surface 12 failed, 12 framed.
    #[test]
    fn twelve_page_screens_in_view_are_each_redrawn_within_twelve_frames() {
        // Twelve page screens 1 to 12 m away, and five provider screens among them.
        let mut ranked: Vec<(usize, f32)> = (0..12).map(|si| (si, 1.0 + si as f32)).collect();
        ranked.extend((12..17).map(|si| (si, 0.5 + (si - 12) as f32 * 2.5)));
        ranked.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        let provider = |si: usize| si >= 12;
        let all = |_: usize| true;
        let framed = framed_in_view(&ranked, provider, all);
        assert_eq!(framed.iter().filter(|si| provider(**si)).count(), MAX_FRAMES_PER_TICK, "the provider screens keep the nearest-four cap: {framed:?}");
        // A page screen outside the lens's view (in front, but off to the side) takes no turn.
        let off_side = framed_in_view(&ranked, provider, |si| si != 5 && si != 12);
        assert!(!off_side.contains(&5) && off_side.contains(&6), "{off_side:?}");
        // Nor does a provider screen outside it; the next one in view takes its place in the four.
        assert!(!off_side.contains(&12) && off_side.iter().filter(|si| provider(**si)).count() == MAX_FRAMES_PER_TICK, "{off_side:?}");
        // The frame loop as frame_surfaces runs it: the page screens wait for their turns.
        let run = |reuse: bool, frames: u64| -> (Vec<Option<u64>>, usize) {
            let mut at: Vec<Option<u64>> = vec![None; 17];
            let mut most = 0;
            for tick in 0..frames {
                let framed = framed_in_view(&ranked, provider, all);
                let waiting: Vec<usize> = framed.iter().copied().filter(|&si| !drawn_every_frame(si, provider(si), None, None, None)).collect();
                let turns = page_turns(&waiting, &at, PAGE_FRAMES_PER_TICK, reuse);
                most = most.max(turns.len());
                for si in turns {
                    at[si] = Some(tick);
                }
            }
            (at, most)
        };
        let (at, most) = run(true, 12);
        let frozen: Vec<usize> = (0..12).filter(|&si| at[si].is_none()).collect();
        assert!(frozen.is_empty(), "{} of 12 page screens never redrawn in 12 frames: {frozen:?}", frozen.len());
        assert_eq!(most, PAGE_FRAMES_PER_TICK, "still one page draw a frame, however many are in view");
        // Reuse off: every page screen in view, every frame.
        let (at, most) = run(false, 1);
        assert_eq!(most, 12, "the reuse switch redraws all twelve every frame");
        assert!((0..12).all(|si| at[si] == Some(0)));
    }

    /// A SCREEN IS IN VIEW WHEN ITS PICTURE IS INSIDE THE LENS (rung 3): straight ahead, or off to
    /// the side within the lens's width (a 90-degree-tall lens at 16:9 is 121 degrees wide), or half
    /// in view at the edge; not behind the eye, nor above the lens's top.
    ///
    /// Seen red 2026-11-27 with `in_view` answering true for everything: "a screen behind the eye is
    /// not in view".
    #[test]
    fn a_screen_is_in_view_when_its_picture_is_inside_the_lens() {
        let (fwd, right, up) = (Vec3::NEG_Z, Vec3::X, Vec3::Y);
        let iv = |to: Vec3| in_view(to, fwd, right, up, 1.0, 16.0 / 9.0, 0.5);
        assert!(iv(Vec3::new(0.0, 0.0, -5.0)), "straight ahead");
        assert!(iv(Vec3::new(8.0, 0.0, -5.0)), "off to the side, inside the lens's width");
        assert!(iv(Vec3::new(9.3, 0.0, -5.0)), "half in view at the edge");
        assert!(!iv(Vec3::new(0.0, 0.0, 5.0)), "a screen behind the eye is not in view");
        assert!(!iv(Vec3::new(10.0, 0.0, -5.0)), "past the lens's side edge");
        assert!(!iv(Vec3::new(0.0, 6.0, -5.0)), "above the lens's top");
    }

    /// THE SCREENS THAT NEVER WAIT FOR A TURN (2026-10-31, the seams review): a provider's, the
    /// hovered one, the dev-IPC target, and the focused one, so keys typed into a screen the mouse
    /// has left still show the frame they are typed. Seen red with `focused` left out.
    #[test]
    fn a_focused_screen_is_drawn_every_frame() {
        assert!(drawn_every_frame(3, false, None, None, Some(3)), "the focused screen does not wait for its turn");
        assert!(drawn_every_frame(3, true, None, None, None), "a video, camera or web screen");
        assert!(drawn_every_frame(3, false, Some(3), None, None), "the hovered screen");
        assert!(drawn_every_frame(3, false, None, Some(3), None), "the dev-IPC target");
        assert!(!drawn_every_frame(3, false, Some(1), Some(2), Some(0)), "any other page screen takes its turn");
    }

    /// (a) THE FOUR CORNERS OF A YAW-ROTATED QUAD map to (0,0), (1,0), (0,1),
    /// (1,1) with (0,0) at the top-left AS SEEN FROM THE FRONT, and a ray
    /// from behind misses. The screen is a 1.2 x 0.7 wall screen turned 90
    /// degrees so its front (-Z at rest) faces -X; the viewer stands at -X
    /// looking +X, and for that viewer "right" is +Z and "up" is +Y.
    #[test]
    fn corners_map_to_unit_uv_as_seen_from_the_front() {
        let pos = Vec3::new(10.0, 0.0, 5.0);
        let size = (1.2, 0.7, 0.05);
        let q = quad_from_placement(pos, size, 90.0, "front", 0.0);
        // Rotated front normal: -Z turned by +90 about Y is -X.
        assert!(close(q.normal, -Vec3::X), "normal {:?}", q.normal);
        // The viewer at -X looking +X: their right is +Z, so u runs +Z.
        assert!(close(q.u_axis.normalize(), Vec3::Z), "u {:?}", q.u_axis);
        assert!(close(q.v_axis.normalize(), -Vec3::Y), "v {:?}", q.v_axis);
        // The quad sits 2 mm in front of the -X face (x = 10 - 0.025 - 0.002).
        assert!((q.origin.x - (10.0 - 0.025 - PROUD_M)).abs() < 1.0e-4, "origin {:?}", q.origin);

        // World corners for that viewer: top-left is the top edge at the
        // viewer's LEFT, which is -Z; bottom-right is the bottom at +Z.
        let x = q.origin.x;
        let top_left = Vec3::new(x, 0.7, 5.0 - 0.6);
        let top_right = Vec3::new(x, 0.7, 5.0 + 0.6);
        let bottom_left = Vec3::new(x, 0.0, 5.0 - 0.6);
        let bottom_right = Vec3::new(x, 0.0, 5.0 + 0.6);
        let eye = Vec3::new(8.0, 0.35, 5.0); // 2 m in front, facing +X
        for (corner, want) in [
            (top_left, (0.0, 0.0)),
            (top_right, (1.0, 0.0)),
            (bottom_left, (0.0, 1.0)),
            (bottom_right, (1.0, 1.0)),
        ] {
            let dir = (corner - eye).normalize();
            let (u, v, t) = ray_hit_uv(eye, dir, &q).unwrap_or_else(|| panic!("corner {corner:?} should hit"));
            assert!((u - want.0).abs() < 1.0e-3 && (v - want.1).abs() < 1.0e-3, "corner {corner:?} -> ({u}, {v}), want {want:?}");
            assert!(t > 1.9 && t < 2.3, "distance {t}");
        }
        // From BEHIND (at +X looking -X, straight at the centre) the ray misses.
        let behind = Vec3::new(12.0, 0.35, 5.0);
        assert!(ray_hit_uv(behind, -Vec3::X, &q).is_none(), "a ray from behind must miss");
        // And a ray that starts in front but points away misses too.
        assert!(ray_hit_uv(eye, -Vec3::X, &q).is_none());
        // Just outside the rectangle misses.
        let outside = Vec3::new(x, 0.7 + 0.01, 5.0);
        assert!(ray_hit_uv(eye, (outside - eye).normalize(), &q).is_none());
    }

    /// (b) HANDEDNESS. For a viewer facing the screen, right-then-down is a
    /// right-handed pair whose cross product points AWAY from them, into the
    /// screen: `u x v == -normal`, i.e. `v x u == normal`. A quad satisfying
    /// the opposite sign would be mirrored (u running to the viewer's left).
    /// Checked on every face and at three yaws, with the bezel on.
    #[test]
    fn axes_are_right_handed_for_a_front_viewer() {
        for face in ["front", "back", "left", "right", "top"] {
            for yaw in [0.0_f32, 37.0, 180.0] {
                let q = quad_from_placement(Vec3::new(1.0, 2.0, 3.0), (1.2, 0.7, 0.05), yaw, face, 0.03);
                let vxu = q.v_axis.cross(q.u_axis).normalize();
                assert!(close(vxu, q.normal), "{face} at yaw {yaw}: v x u = {vxu:?}, normal = {:?}", q.normal);
                let uxv = q.u_axis.cross(q.v_axis).normalize();
                assert!(close(uxv, -q.normal), "{face} at yaw {yaw}: u x v must point INTO the screen");
                // The axes are perpendicular to each other and to the normal.
                assert!(q.u_axis.dot(q.v_axis).abs() < 1.0e-4);
                assert!(q.u_axis.dot(q.normal).abs() < 1.0e-4);
                assert!(q.v_axis.dot(q.normal).abs() < 1.0e-4);
            }
        }
    }

    /// The bezel insets the display on every side, and the front face at
    /// rest is the -Z face with u running from +x to -x (the viewer at -Z
    /// looking +Z has +x on their LEFT).
    #[test]
    fn bezel_insets_the_display_and_front_is_minus_z() {
        let q = quad_from_placement(Vec3::ZERO, (1.2, 0.7, 0.05), 0.0, "front", 0.05);
        assert!(close(q.normal, -Vec3::Z));
        assert!(close(q.origin, Vec3::new(0.55, 0.65, -0.025 - PROUD_M)), "origin {:?}", q.origin);
        assert!(close(q.u_axis, Vec3::new(-1.1, 0.0, 0.0)), "u {:?}", q.u_axis);
        assert!(close(q.v_axis, Vec3::new(0.0, -0.6, 0.0)), "v {:?}", q.v_axis);
        // An absurd bezel cannot invert the axes.
        let q2 = quad_from_placement(Vec3::ZERO, (1.2, 0.7, 0.05), 0.0, "front", 5.0);
        assert!(q2.u_axis.dot(Vec3::new(-1.0, 0.0, 0.0)) > 0.0 && q2.u_axis.length() > 0.001);
        assert!(q2.v_axis.dot(-Vec3::Y) > 0.0 && q2.v_axis.length() > 0.001);
        // Unknown faces fall back to the front basis.
        let q3 = quad_from_placement(Vec3::ZERO, (1.2, 0.7, 0.05), 0.0, "sideways", 0.05);
        assert_eq!(q3, q);
    }

    /// The mesh data the quad is built from (read from `screen_quad_vertices`,
    /// the exact vertices and index order the GPU mesh gets, not a rebuilt
    /// copy) agrees with the ray test: each vertex's uv is what the ray
    /// reports at that vertex's position, and BOTH triangles, taken in the
    /// production index order, wind so their face normal is the outward
    /// normal. Reversing the index order fails the winding assertions.
    #[test]
    fn quad_mesh_corner_uvs_and_winding_match_the_ray_test() {
        let local = quad_from_placement(Vec3::ZERO, (1.2, 0.7, 0.05), 0.0, "front", 0.0);
        let (verts, idx) = screen_quad_vertices(&local);
        let eye = Vec3::new(0.0, 0.35, -2.0);
        for (i, v) in verts.iter().enumerate() {
            let p = Vec3::from_array(v.position);
            let (u, w, _) = ray_hit_uv(eye, (p - eye).normalize(), &local).unwrap_or_else(|| panic!("vertex {i} hits"));
            assert!((u - v.uv[0]).abs() < 1e-3 && (w - v.uv[1]).abs() < 1e-3, "vertex {i}: mesh uv {:?}, ray uv ({u}, {w})", v.uv);
            assert!(close(Vec3::from_array(v.normal), local.normal), "vertex {i} normal");
        }
        for tri in idx.chunks(3) {
            let a = Vec3::from_array(verts[tri[0] as usize].position);
            let b = Vec3::from_array(verts[tri[1] as usize].position);
            let c = Vec3::from_array(verts[tri[2] as usize].position);
            let face_n = (b - a).cross(c - a).normalize();
            assert!(close(face_n, local.normal), "triangle {tri:?} winds against the outward normal: {face_n:?}");
        }
        assert_eq!(verts[0].uv, [0.0, 0.0], "vertex 0 is the top-left origin");
        assert_eq!(verts[2].uv, [1.0, 1.0], "vertex 2 is the far corner");
    }

    /// Key names from winit reach egui un-prefixed: "KeyA" -> A, "Digit1" -> 1,
    /// the rest as-is. Goes through the PRODUCTION helper `route_key` uses,
    /// so a regression in the prefix strip fails here.
    #[test]
    fn winit_key_names_resolve_to_egui_keys() {
        for (name, want) in [
            ("KeyA", egui::Key::A),
            ("Digit1", egui::Key::Num1),
            ("Enter", egui::Key::Enter),
            ("ArrowLeft", egui::Key::ArrowLeft),
            ("Backspace", egui::Key::Backspace),
        ] {
            assert_eq!(egui_key_from_winit_name(name), Some(want), "{name}");
        }
        assert_eq!(egui_key_from_winit_name("NoSuchKey"), None);
    }

    /// The `link` verb's rect-to-uv mapping: the centre of the Nth rect in
    /// 0..1 on a 1280 x 720 surface; a label that runs off the right edge
    /// is clipped first so the click stays on the screen; wholly off-screen
    /// rects and out-of-range indices map to nothing.
    #[test]
    fn link_uv_maps_the_rect_centre_and_clips_to_the_surface() {
        let size = (1280u32, 720u32);
        let rects = vec![
            egui::Rect::from_min_size(egui::pos2(100.0, 200.0), egui::vec2(120.0, 20.0)),
            // Runs 400 px past the right edge: the usable centre is inside.
            egui::Rect::from_min_size(egui::pos2(1000.0, 300.0), egui::vec2(680.0, 20.0)),
            // Entirely below the surface (scrolled out of view).
            egui::Rect::from_min_size(egui::pos2(100.0, 900.0), egui::vec2(120.0, 20.0)),
        ];
        let (u, v) = link_uv(&rects, 0, size).expect("on screen");
        assert!((u - 160.0 / 1280.0).abs() < 1e-5 && (v - 210.0 / 720.0).abs() < 1e-5, "({u}, {v})");
        let (u, v) = link_uv(&rects, 1, size).expect("partly on screen");
        assert!((u - 1140.0 / 1280.0).abs() < 1e-5, "clipped centre, not the raw centre: u = {u}");
        assert!(u < 1.0 && (v - 310.0 / 720.0).abs() < 1e-5);
        assert!(link_uv(&rects, 2, size).is_none(), "an off-screen link cannot be clicked");
        assert!(link_uv(&rects, 3, size).is_none(), "no such link");
        assert!(link_uv(&[], 0, size).is_none());
    }

    /// The `wait_ready` verb is bounded: loading under the limit keeps
    /// waiting, loading at the limit fails with a timeout, ready and static
    /// content succeed at once, and an error fails at once with the reason.
    #[test]
    fn wait_ready_outcome_is_bounded_by_the_limit() {
        use std::time::Duration;
        assert_eq!(wait_ready_outcome(&LoadState::Loading, Duration::from_secs(1)), None);
        assert_eq!(wait_ready_outcome(&LoadState::Loading, WAIT_READY_LIMIT - Duration::from_millis(1)), None);
        let timed_out = wait_ready_outcome(&LoadState::Loading, WAIT_READY_LIMIT).expect("decided at the limit");
        assert!(timed_out.as_ref().unwrap_err().contains("timed out"), "{timed_out:?}");
        assert_eq!(wait_ready_outcome(&LoadState::Ready, Duration::ZERO), Some(Ok(())));
        assert_eq!(wait_ready_outcome(&LoadState::Static, Duration::from_secs(99)), Some(Ok(())));
        let failed = wait_ready_outcome(&LoadState::Error("HTTP 503".into()), Duration::ZERO).expect("decided");
        assert!(failed.as_ref().unwrap_err().contains("HTTP 503"), "{failed:?}");
    }

    /// The `scroll` verb (BUG-412) answers once the page is at rest and not before, and is
    /// bounded: still moving under the limit keeps running, still moving at the limit fails.
    #[test]
    fn scroll_outcome_waits_for_rest_and_is_bounded() {
        use std::time::Duration;
        assert_eq!(scroll_outcome(false, Duration::ZERO), None, "the wheel's own run is never the answer");
        assert_eq!(scroll_outcome(false, SCROLL_SETTLE_LIMIT - Duration::from_millis(1)), None);
        assert_eq!(scroll_outcome(true, Duration::from_millis(250)), Some(Ok(())));
        let stuck = scroll_outcome(false, SCROLL_SETTLE_LIMIT).expect("decided at the limit");
        assert!(stuck.as_ref().unwrap_err().contains("still moving"), "{stuck:?}");
    }

    /// An IPC interaction whose screen disappears is abandoned WITH a
    /// failure the rig can read (ok false, an error naming the cause and
    /// the verb), and its one-shot payload goes with it; with nothing in
    /// flight there is nothing to write. Both drop paths go through this
    /// helper (`sync_screens` on a placement rebuild,
    /// `ipc::advance_screen_request` on a gone surface index), tested here
    /// on a bare `Screens` because an `EngineState` cannot be built without
    /// a GPU. Before 2026-09-17 both paths cleared the record silently and
    /// `scripts/verify-screens.js` waited out its 30 s timeout.
    #[test]
    fn abandoning_an_ipc_in_flight_reports_the_cause_and_clears_the_payload() {
        let mut screens = Screens::default();
        assert!(screens.abandon_ipc("nothing in flight").is_none(), "nothing to abandon, nothing to write");
        screens.ipc = Some(ScreenIpc {
            surface: 3,
            action: "click".into(),
            uv: (0.1, 0.2),
            stage: IpcStage::Press,
            snapshot: false,
            link_index: 0,
            find_text: String::new(),
            started: None,
        });
        screens.ipc_payload = Some((-3.0, "typed".into()));
        let done = screens.abandon_ipc("the placed screens were rebuilt").expect("a request was in flight");
        assert_eq!(done["ok"], serde_json::json!(false));
        let err = done["error"].as_str().unwrap_or("");
        assert!(err.contains("rebuilt") && err.contains("click"), "the error names the cause and the verb: {err}");
        assert_eq!(done["surface"], serde_json::json!(3));
        assert!(screens.ipc.is_none(), "the in-flight record is cleared");
        assert!(screens.ipc_payload.is_none(), "the one-shot payload is cleared with it");
        assert!(screens.abandon_ipc("again").is_none(), "abandoning twice writes nothing the second time");
    }
}
