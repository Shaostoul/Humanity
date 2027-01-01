//! A native egui page rendered into its own texture, so a flat SCREEN placed
//! in the 3D world can show it (in-world screens, rung 1; the design doc is
//! docs/design/in-world-screens.md).
//!
//! The operator asked for the ACTUAL app pages on in-game touchscreens, not
//! web pages: "include the menu pages as in-game touchscreens for like the
//! inventory page. Not the webpage but, the actual native app inventory
//! page." So a surface runs the very same page function the full-screen UI
//! runs (`gui::dispatch::draw_tool_page`) against the very same `GuiState`
//! (same inventory, same tasks, same chat), only under a SECOND
//! `egui::Context` of its own. Its own context means its own egui memory:
//! scroll positions, open/closed headers and text-field focus are per screen,
//! so two wall screens showing the inventory can be scrolled to different
//! places while the main UI's copy stays where the player left it.
//!
//! The file is split in two halves so the interaction logic is testable on a
//! machine with no GPU (CI):
//!
//! * [`ScreenCore`] owns the context, the pending synthetic events, the
//!   pointer position and the keyboard-focus flag, and runs the page. Pure
//!   egui; every unit test below drives this half.
//! * [`ScreenSurface`] wraps a core with an `egui_wgpu::Renderer`, a wgpu
//!   texture and its view, and turns each run into pixels. The scene's PBR
//!   material samples that texture directly (`Renderer::
//!   add_material_with_albedo_view`), so there is no readback and no copy.
//!
//! THE CONTEXT-BOUND TEXTURE RULE. An `egui::TextureHandle` belongs to the
//! `Context` that created it; using it under another context draws garbage
//! or nothing. `GuiState` holds four such sets (`image_cache`,
//! `watch_texture`, `link_device_qr`, and `chat_video`, the chat's inline
//! videos and their stills since 2026-11-06), all created by whichever context ran
//! the page that made them. A surface therefore keeps its OWN
//! [`ScreenTextures`] and swaps them into `GuiState` for the duration of its
//! page draw, restoring the main UI's on every exit path. The swap is a guard
//! struct whose `Drop` swaps back, so a panic inside a page unwinds through
//! the guard and the main UI never ends up holding the screen's handles.
//!
//! KNOWN LIMIT (v1, documented on purpose): some pages keep `thread_local`
//! page state (`pages/inventory.rs` has one, others do too). That state is
//! per THREAD, not per context, so the main UI and a screen showing the same
//! page share it: opening the inventory's garden editor on a wall screen
//! opens it on the full-screen Home page as well. Acceptable for rung 1; the
//! fix is moving that state into egui memory (`ctx.data`), page by page.

use super::dispatch::{draw_tool_page, page_from_id};
use super::theme::Theme;
use super::widgets::image_cache::ImageCache;
use super::{GuiPage, GuiState};
use humanity_ship::machines::CameraPose;
use crate::renderer::camera::Camera;
use crate::renderer::exposure::Eye;
use std::time::{Duration, Instant};

/// The `GuiState` fields that hold egui `TextureHandle`s, one set per
/// surface. See the module doc for why these must be swapped, not shared.
pub struct ScreenTextures {
    /// reuse: an `ImageCache`, which obeys the switch inside (`image_cache::image_kept`).
    pub image_cache: ImageCache,
    pub watch_texture: Option<egui::TextureHandle>,
    pub link_device_qr: Option<(String, egui::TextureHandle)>,
    /// The chat's inline videos as this screen shows them: their players' pictures and stills are
    /// this screen's textures (2026-11-06, pages/chat/inline_video.rs), and its sound is placed at
    /// the screen (BUG-258, `ScreenCore::sync_page_sound`). Full window, pressed on a wall screen,
    /// opens on THAT screen: the screen's own run draws its window (`draw_screen_full_views`).
    pub(crate) chat_video: crate::gui::pages::chat::inline_video::ChatVideos,
    /// The picture viewer and the 3D view a page opened ON THIS SCREEN (2026-11-06, the operator:
    /// "the whole display would be dedicated to the whole page that we're on tailored to that
    /// display size/aspect ratio"). They were one `GuiState` field each, shared with the app
    /// screen, so a picture pressed on a wall opened over the app screen, where the person at the
    /// wall could not close it; swapped per screen, the screen's own run draws them, filling it.
    pub image_viewer_url: Option<String>,
    pub chat_model_view: Option<crate::gui::model_view::Viewer>,
    /// The spec sheet a page opened on this screen (widgets/spec_sheet.rs).
    pub spec_sheet: Option<crate::gui::widgets::spec_sheet::SpecSheet>,
}

impl Default for ScreenTextures {
    fn default() -> Self {
        Self {
            image_cache: ImageCache::new(),
            watch_texture: None,
            link_device_qr: None,
            chat_video: crate::gui::pages::chat::inline_video::ChatVideos::on_a_wall_screen(),
            image_viewer_url: None,
            chat_model_view: None,
            spec_sheet: None,
        }
    }
}

impl ScreenTextures {
    /// Exchange this set with the one currently in `state`. Calling it twice
    /// is the identity, which is what the guard below relies on.
    fn swap_with(&mut self, state: &mut GuiState) {
        std::mem::swap(&mut self.image_cache, &mut state.chat.image_cache);
        std::mem::swap(&mut self.watch_texture, &mut state.tools.watch_texture);
        std::mem::swap(&mut self.link_device_qr, &mut state.identity.link_device_qr);
        std::mem::swap(&mut self.chat_video, &mut state.chat.chat_video);
        std::mem::swap(&mut self.image_viewer_url, &mut state.chat.image_viewer_url);
        std::mem::swap(&mut self.chat_model_view, &mut state.chat.chat_model_view);
        std::mem::swap(&mut self.spec_sheet, &mut state.shell.spec_sheet);
    }
}

/// The full views a page drawn on a wall screen opened, drawn by that screen's own run over its
/// page, so they fill THAT screen and are closed from it with its own controls (aimed at with the
/// look ray, the aim assist helping): the picture viewer, the 3D view, a spec sheet, and a chat video's Full
/// window, then the end of the frame for the screen's chat videos. Under the screen's swapped state
/// (`ScreenTextures`), so none of them ever opens on the app screen. The 3D view needs the model
/// viewer's GPU pieces in the surface's own renderer, which a wall screen does not have yet: there
/// it shows the viewer's plain words instead ("needs the app's graphics"), never a window elsewhere.
pub(crate) fn draw_screen_full_views(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    crate::gui::widgets::image_cache_view::draw(ctx, theme, state);
    crate::gui::pages::chat::draw_model_window(ctx, theme, &mut state.chat.chat_model_view);
    crate::gui::widgets::spec_sheet::draw_window(ctx, theme, &mut state.shell.spec_sheet);
    crate::gui::pages::chat::draw_video_window(ctx, theme, &mut state.chat.chat_video);
}

/// The swap guard. Constructing it puts the screen's handles into
/// `GuiState`; dropping it, including during a panic unwind, puts the main
/// UI's back. Holding `&mut` to both halves for the guard's lifetime is also
/// what makes it impossible to forget: the page draw borrows `state` THROUGH
/// the guard, so it cannot run outside the swapped window.
struct TextureSwap<'a> {
    state: &'a mut GuiState,
    slot: &'a mut ScreenTextures,
}

impl<'a> TextureSwap<'a> {
    fn new(state: &'a mut GuiState, slot: &'a mut ScreenTextures) -> Self {
        slot.swap_with(state);
        Self { state, slot }
    }
}

impl Drop for TextureSwap<'_> {
    fn drop(&mut self) {
        self.slot.swap_with(self.state);
    }
}

/// What a screen shows, parsed once from the data file's `source` string.
///
/// The string carries a scheme prefix so one field names every kind of
/// content a display can carry (infinite-of-x: a new kind is a new arm here
/// and a provider in `engine::screens`, never a new field per kind):
///
/// | string                        | variant                      |
/// |-------------------------------|------------------------------|
/// | `avatar` or `page:avatar`     | `Page(GuiPage::Avatar)`        |
/// | `watch:<stream id>`           | `Live` (an MJPEG live stream)  |
/// | `camera:<machine instance id>`| `Camera` (an in-game camera)   |
/// | `video:<path>`                | `Video` (a WebM clip)          |
/// | `web:<url>`                   | `Web` (the readable web)       |
///
/// Anything else (a page id that does not exist, an unknown scheme) is
/// `Unknown` and draws a plain notice naming the string, never a panic: a
/// typo in home.ron must not take the world down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScreenSource {
    Page(GuiPage),
    Live(String),
    Camera(String),
    Video(String),
    Web(String),
    Unknown(String),
}

impl ScreenSource {
    /// Parse a data-file source string. A bare id with no colon is a page,
    /// because "play" on a wall is the common case and reads best.
    pub fn parse(s: &str) -> Self {
        let s = s.trim();
        match s.split_once(':') {
            Some(("page", id)) => match page_from_id(id.trim()) {
                Some(p) => Self::Page(p),
                None => Self::Unknown(s.to_string()),
            },
            Some(("watch", id)) if !id.trim().is_empty() => Self::Live(id.trim().to_string()),
            Some(("camera", id)) if !id.trim().is_empty() => Self::Camera(id.trim().to_string()),
            Some(("video", path)) if !path.trim().is_empty() => Self::Video(path.trim().to_string()),
            // A URL keeps its own colons ("web:https://..."), hence the
            // split at the FIRST colon only and the untrimmed remainder.
            Some(("web", url)) if !url.trim().is_empty() => Self::Web(url.trim().to_string()),
            Some(_) => Self::Unknown(s.to_string()),
            None => match page_from_id(s) {
                Some(p) => Self::Page(p),
                None => Self::Unknown(s.to_string()),
            },
        }
    }

    /// The scheme name, for the dev IPC's done file and log lines.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Page(_) => "page",
            Self::Live(_) => "watch",
            Self::Camera(_) => "camera",
            Self::Video(_) => "video",
            Self::Web(_) => "web",
            Self::Unknown(_) => "unknown",
        }
    }
}

/// What the world hands a provider once per frame, framed or not: where its
/// screen is, where the listener (the camera) is and which way is the
/// listener's right, all in the same world frame in metres, plus the audio
/// manager when the machine has an audio device. A provider that places
/// sound at its screen (a clip's soundtrack) reads these; every other kind
/// ignores them. Plain arrays rather than a vector type so this file, the
/// GUI's, does not pick up a maths dependency for one struct.
pub struct ScreenWorld<'a> {
    /// The centre of the display rectangle.
    pub screen_centre: [f32; 3],
    /// The camera's effective position.
    pub listener_pos: [f32; 3],
    /// The camera's right-hand direction (unit length), for stereo panning.
    pub listener_right: [f32; 3],
    /// `None` on a machine with no audio device; sound then plays nowhere.
    pub audio: Option<&'a mut humanity_core::audio::AudioManager>,
}

/// Content that is not a plain page: a live stream, a camera, a clip, a web
/// page. A provider owns the per-screen state of one such source (the
/// decoder, the viewer, the browsing history) and takes over the surface's
/// per-frame draw. `engine::screens::provider_for` builds the right one for
/// a `ScreenSource`; each kind lives in its own file under
/// `src/engine/screens/`, so the rungs that add them never edit each other.
///
/// A provider draws in one of two ways, both methods on the surface it is
/// handed: `run_and_render` for egui content (a status page, the web view)
/// and `write_pixels` for finished frames (a decoded video or stream frame).
pub trait ScreenProvider: Send {
    /// The world context, once per frame for EVERY surface with a provider,
    /// whether or not that surface is framed this tick (a clip keeps
    /// sounding from its screen while the player faces away, so this is not
    /// tied to the framing budget). Runs before `frame`. Default: nothing.
    fn world_update(&mut self, _world: &mut ScreenWorld<'_>) {}

    /// Draw this frame. Called instead of the surface's default page draw,
    /// with the same ordering guarantees (outside the main egui closure,
    /// before the scene passes). `surface` is the provider's own surface
    /// with the provider temporarily taken out of it, so no double borrow.
    fn frame(
        &mut self,
        surface: &mut ScreenSurface,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        theme: &mut Theme,
        gui_state: &mut GuiState,
    );

    /// The scheme this provider serves ("watch", "video", ...).
    fn kind(&self) -> &'static str;

    /// Extra fields merged into `debug/screen_done.json` (a stream's
    /// connection state, a clip's position, a web view's url and title), so
    /// the rig can wait for and assert on provider state.
    fn status(&self) -> serde_json::Value {
        serde_json::json!({})
    }

    /// A primary button press or release landed on the screen at `uv`
    /// (0..1 each). Return true to say the provider acted on it (a click that
    /// pauses a clip); the egui core still receives the event either way.
    fn on_button(&mut self, _uv: (f32, f32), _pressed: bool) -> bool {
        false
    }

    /// The texture format this provider's surface must be created with.
    /// Default: [`SURFACE_FORMAT`]. A provider that has the game world
    /// rendered for it (the camera provider) returns `display_format`, the
    /// swapchain's format: the world is drawn into a scratch target and the
    /// renderer's present pass, built for the display format, writes the
    /// surface (renderer/scene_target.rs, 2026-09-27). Asked once, when the
    /// surface is created (`engine::screens::sync_screens`).
    fn surface_format(&self, _display_format: wgpu::TextureFormat) -> wgpu::TextureFormat {
        SURFACE_FORMAT
    }

    /// A WORLD SCREEN shows the game world itself (an in-game camera) and
    /// needs the engine's renderer and the frame's draw lists, which `frame`
    /// is not handed. Such a provider returns `Some` here, with when it last
    /// had the world rendered for it and how often it wants one, and the
    /// engine (`engine::screens::frame_surfaces`) serves at most ONE world
    /// screen per frame, the most-starved due one, through `render_world`
    /// before the usual `frame`. Default: not a world screen.
    fn world_render(&self) -> Option<WorldRenderState> {
        None
    }

    /// Render the world for this screen: the engine's `world` handle gives
    /// the pose of any placed camera and renders a view from any pose into
    /// any target. Called only for a world screen, only when it is due, and
    /// for at most one screen per frame. `surface` is this provider's own
    /// surface, its texture the natural target.
    fn render_world(&mut self, _surface: &mut ScreenSurface, _world: &mut dyn WorldRender, _now: Instant) {}

    /// How far along the provider's content is, for the dev IPC's
    /// `wait_ready` action (the rig waits for a web page to arrive before it
    /// clicks a link). A provider whose content is always there (a status
    /// page) keeps the default.
    fn load_state(&self) -> LoadState {
        LoadState::Static
    }

    /// The rectangles, in surface PIXELS, of the links the provider drew on
    /// its last frame, in drawing order. The dev IPC's `link` action clicks
    /// the Nth one through the normal event API, so a rig never has to
    /// guess pixel coordinates from a screenshot. Empty for content with no
    /// links.
    fn link_rects(&self) -> Vec<egui::Rect> {
        Vec::new()
    }

    /// Open a media file on this screen, exactly as the screen's own Open
    /// button would (the dev IPC's `video_open` verb drives it). Returns
    /// false when this kind of screen plays no media (a page, a camera), so
    /// the IPC can say so instead of silently doing nothing.
    fn open_media(&mut self, _path: &std::path::Path) -> bool {
        false
    }
}

/// A world screen's scheduling state (see `ScreenProvider::world_render`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldRenderState {
    /// When the world was last rendered for this screen; `None` = never.
    pub last: Option<Instant>,
    /// The least time between two renders of this screen (the camera
    /// budget: 100 ms, 10 Hz).
    pub interval: Duration,
}

impl WorldRenderState {
    /// Whether a render is due at `now`: never rendered, or `interval` has
    /// passed since the last one.
    pub fn due(&self, now: Instant) -> bool {
        self.last.map_or(true, |t| now.duration_since(t) >= self.interval)
    }
}

/// What the engine offers a world screen while serving it: implemented in
/// `engine::screens::camera` over the engine state and the frame's draw
/// lists, named here so the provider trait stays free of engine types.
pub trait WorldRender {
    /// The pose of the placed camera machine `instance_id` (its def has a
    /// `camera` and it is placed right now), or `None`. Re-resolved on every
    /// call, so a post moved or removed in the editor is seen at once.
    fn camera_pose(&self, instance_id: &str) -> Option<CameraPose>;

    /// The GPU device, so a world screen can resize its surface to the
    /// camera's own render size (`CameraPose::px`) before the render; the
    /// provider's `render_world` is otherwise handed no device.
    fn device(&self) -> &wgpu::Device;

    /// Render the world as seen by `camera` into `target`, a render
    /// attachment of `size` pixels in the scene's own format. Returns
    /// whether a view was actually rendered: `false` means the engine
    /// skipped it (the world is not loaded) and the target is untouched, so
    /// the provider must not count it as a picture. `eye` is the camera's own
    /// (renderer/exposure.rs), made on its first picture: a camera in a dark
    /// field and one in a lit room each find their own exposure. `since` is
    /// how long ago its last picture was, seconds.
    fn render_view(&mut self, camera: &Camera, target: &wgpu::TextureView, size: (u32, u32), eye: &mut Option<Eye>, since: f32) -> bool;
}

/// Where a provider's content stands, as reported through
/// [`ScreenProvider::load_state`] for the dev IPC's `wait_ready`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadState {
    /// The content is always there (a page, a notice): nothing to wait for.
    Static,
    /// Something is on its way (a fetch in flight, a clip opening).
    Loading,
    /// The content arrived and is drawn.
    Ready,
    /// It will not arrive; the string is the one-line reason.
    Error(String),
}

/// What `ScreenCore::find_text` found on the last frame: the first drawn
/// text matching the query, in surface pixels, and how many texts matched.
#[derive(Debug, Clone, PartialEq)]
pub struct FoundText {
    /// The full text of the matching galley (a label's whole string).
    pub text: String,
    /// The text's rectangle on the surface, in pixels, clipped to the
    /// region it was actually drawn in.
    pub rect: egui::Rect,
    /// How many drawn texts matched the query (the first one is returned).
    pub matches: usize,
}

/// Search the shapes egui produced for one frame for a drawn text. Three
/// tiers, best first: an EXACT match (the galley's whole text equals
/// `query`), then a text that STARTS WITH it, then one that merely
/// CONTAINS it; within a tier the first in drawing order wins. So asking
/// for "Home" on the Home page finds the container header "Home" before the
/// heading "Home storage" and the person row "You  (Home)" that only mentions it.
/// Texts clipped entirely away (a label scrolled out of its scroll area)
/// are skipped. This is the only per-widget text lookup egui affords:
/// widget rects carry ids, not labels, so the drawn galleys are the honest
/// source.
pub fn find_text_in_shapes(shapes: &[egui::epaint::ClippedShape], query: &str) -> Option<FoundText> {
    let query = query.trim();
    if query.is_empty() {
        return None;
    }
    // Best candidate per tier: 0 exact, 1 prefix, 2 substring.
    let mut best: [Option<(String, egui::Rect)>; 3] = [None, None, None];
    let mut matches = 0usize;
    for cs in shapes {
        visit_text(&cs.shape, cs.clip_rect, &mut |text, rect| {
            let tier = if text == query {
                0
            } else if text.starts_with(query) {
                1
            } else if text.contains(query) {
                2
            } else {
                return;
            };
            matches += 1;
            if best[tier].is_none() {
                best[tier] = Some((text.to_string(), rect));
            }
        });
    }
    best.into_iter().flatten().next().map(|(text, rect)| FoundText { text, rect, matches })
}

/// Walk one shape (recursing into `Shape::Vec`) and call `f` with every
/// text galley's string and its on-surface rect, clipped to `clip`.
fn visit_text(shape: &egui::Shape, clip: egui::Rect, f: &mut impl FnMut(&str, egui::Rect)) {
    match shape {
        egui::Shape::Text(t) => {
            let rect = t.galley.rect.translate(t.pos.to_vec2()).intersect(clip);
            if rect.is_positive() {
                f(t.galley.text(), rect);
            }
        }
        egui::Shape::Vec(v) => {
            for s in v {
                visit_text(s, clip, f);
            }
        }
        _ => {}
    }
}

/// The GPU-free half of a screen: an egui context plus the synthetic input
/// that drives it. Everything a test needs to prove "the page on a screen
/// really reacts to a click" lives here.
pub struct ScreenCore {
    /// The placed machine instance id this screen belongs to (`wall_screen_1`).
    pub id: String,
    /// The source string from the data file, kept verbatim for messages and
    /// for the reuse check when placements rebuild.
    pub source_id: String,
    /// The parsed source. `Page` draws through `gui::dispatch`; `Unknown`
    /// draws a plain notice; the other kinds draw through their provider (or
    /// a "not wired" notice when no provider exists for them yet).
    pub source: ScreenSource,
    ctx: egui::Context,
    size: (u32, u32),
    /// Events queued since the last run, in arrival order.
    events: Vec<egui::Event>,
    /// Where the pointer is on this screen in PIXELS, `None` when it left.
    pointer: Option<egui::Pos2>,
    /// Whether this screen currently receives typed text and keys.
    focus: bool,
    /// `ctx.wants_keyboard_input()` as of the end of the last run.
    wants_keyboard: bool,
    /// After the last run: did egui report a layer (panel, window, area)
    /// under the pointer? This is the honest "something is under the
    /// pointer" signal egui exposes; per-widget hover is not public.
    hover_layer: bool,
    /// The cursor icon egui asked for after the last run (Text over a text
    /// field, PointingHand over a link), reported by the dev IPC.
    cursor_icon: egui::CursorIcon,
    /// How many runs have completed. The first frame after creation runs
    /// twice (see `ScreenSurface::frame`).
    runs: u64,
    textures: ScreenTextures,
    /// A text lookup the dev IPC asked for; answered from EVERY run's
    /// shapes until the answer is read back with `take_found_text`, so a
    /// frame that runs the content twice (the warm-up) reports the settled
    /// layout, not the first pass (see `find_text` / `take_found_text`).
    find_query: Option<String>,
    find_result: Option<Option<FoundText>>,
    /// After the last run: did it take no events, with nothing of a wheel scroll left to apply?
    /// See [`input_settled`](Self::input_settled).
    settled: bool,
    /// After the last run: how soon egui wants the next one, `Duration::MAX` when nothing on the page moves.
    again_in: Duration,
}

impl ScreenCore {
    /// Build a core for `source_id` at `w` x `h` pixels with the app theme and
    /// the main UI's font chains applied. An unknown page id is logged once
    /// here and becomes a blank notice screen, never a panic: a typo in
    /// home.ron must not take the world down.
    pub fn new(id: &str, source_id: &str, w: u32, h: u32, theme: &Theme) -> Self {
        let ctx = egui::Context::default();
        super::install_fonts(&ctx);
        theme.apply_to_egui(&ctx);
        // A wall screen keeps one pixel per point whatever the person's size of everything (the main
        // window's zoom, gui/font_size.rs), and egui's built-in Ctrl and + zoom, on in every new
        // context, would grow it from a key typed into the focused screen (and egui 0.34's Ctrl+Q
        // would ask to close the window).
        ctx.options_mut(|o| (o.zoom_with_keyboard, o.quit_shortcuts) = (false, Vec::new()));
        let source = ScreenSource::parse(source_id);
        if let ScreenSource::Unknown(_) = source {
            log::warn!(
                "[Screens] {id}: no source named {source_id:?} (a page id from gui::dispatch::page_id, or watch:/camera:/video:/web: plus an argument); showing a notice screen"
            );
        }
        Self {
            id: id.to_string(),
            source_id: source_id.to_string(),
            source,
            ctx,
            size: (w.max(1), h.max(1)),
            events: Vec::new(),
            pointer: None,
            focus: false,
            wants_keyboard: false,
            hover_layer: false,
            cursor_icon: egui::CursorIcon::Default,
            runs: 0,
            textures: ScreenTextures::default(),
            find_query: None,
            find_result: None,
            settled: true,
            again_in: Duration::ZERO,
        }
    }

    /// [`new`](Self::new) for a test that runs the screen without painting it: its frames' texture
    /// changes are dropped as each frame ends (gui/headless.rs). `run_and_render`, the painter,
    /// takes them itself.
    #[cfg(test)]
    pub fn new_headless(id: &str, source_id: &str, w: u32, h: u32, theme: &Theme) -> Self {
        let core = Self::new(id, source_id, w, h, theme);
        crate::gui::headless::no_painter(&core.ctx);
        core
    }

    /// Ask for the on-surface position of a drawn text. The answer comes
    /// from the shapes of every run from now until it is read back with
    /// `take_found_text` (a text is only where the frame put it), and the
    /// LAST run's answer is the one read: a surface's first frame runs its
    /// content twice and only the second run is settled, so a query
    /// consumed by the first run would report a layout nothing is drawn at
    /// any more. Used by the dev IPC's `find` action so a rig can click
    /// "the Home header" instead of guessing pixel coordinates; see
    /// `find_text_in_shapes` for the matching rule.
    pub fn find_text(&mut self, query: &str) {
        self.find_query = Some(query.to_string());
        self.find_result = None;
    }

    /// The answer to the last `find_text`, once a run has happened: outer
    /// `None` = no run yet, inner `None` = nothing on the surface matched.
    /// Reading the answer ends the lookup (the query is dropped with it),
    /// so later frames do not keep answering a question nobody is waiting
    /// on.
    pub fn take_found_text(&mut self) -> Option<Option<FoundText>> {
        self.find_query = None;
        self.find_result.take()
    }

    /// Pixel size of the surface.
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Follow a surface resize (see `ScreenSurface::resize`): the next run
    /// lays the content out at the new size. The pointer is dropped because
    /// its pixel position meant something on the old layout.
    pub fn set_size(&mut self, w: u32, h: u32) {
        self.size = (w.max(1), h.max(1));
        self.pointer = None;
    }

    /// The screen's own context, for tests and the dev IPC (reading egui
    /// memory back after a run).
    pub fn ctx(&self) -> &egui::Context {
        &self.ctx
    }

    /// Number of completed runs.
    pub fn runs(&self) -> u64 {
        self.runs
    }

    /// How many times the content runs on the NEXT frame: twice on the very
    /// first frame after creation (the warm-up, see `ScreenSurface::frame`:
    /// egui Windows and Areas measure themselves on run 1 and settle on run
    /// 2), once on every frame after. `run_and_render` reads the count from
    /// here so a headless test can drive the same double run without a GPU.
    pub fn runs_this_frame(&self) -> usize {
        if self.runs == 0 { 2 } else { 1 }
    }

    /// Map a (u, v) in 0..1 across the screen (u left to right, v top to
    /// bottom, both as seen by someone facing the screen) to egui points.
    /// The surface renders at one point per pixel, so this is the pixel
    /// position too.
    pub fn uv_to_pos(&self, uv: (f32, f32)) -> egui::Pos2 {
        egui::pos2(uv.0 * self.size.0 as f32, uv.1 * self.size.1 as f32)
    }

    /// The pointer arrived at or moved to `uv`. A repeat of the current
    /// position queues nothing (the look ray reports every frame).
    pub fn pointer_moved(&mut self, uv: (f32, f32)) {
        let pos = self.uv_to_pos(uv);
        if self.pointer == Some(pos) {
            return;
        }
        self.pointer = Some(pos);
        self.events.push(egui::Event::PointerMoved(pos));
    }

    /// The pointer left the screen (the look ray moved off it).
    pub fn pointer_gone(&mut self) {
        if self.pointer.take().is_some() {
            self.events.push(egui::Event::PointerGone);
        }
    }

    /// Primary button press or release at `uv`. Moves the pointer there first
    /// if it is not already, so a click is always attributed to what is under
    /// it (egui hit-tests the press against the previous frame's rects at
    /// the pointer position carried in the event).
    pub fn button(&mut self, uv: (f32, f32), pressed: bool) {
        let pos = self.uv_to_pos(uv);
        if self.pointer != Some(pos) {
            self.pointer = Some(pos);
            self.events.push(egui::Event::PointerMoved(pos));
        }
        self.events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        });
    }

    /// Wheel scroll at `uv`; `lines` is in wheel notches, positive = the
    /// content moves down (revealing what is above), egui's own convention
    /// and the same sign winit's `LineDelta` carries, so lib.rs passes the
    /// winit value straight through.
    pub fn scroll(&mut self, uv: (f32, f32), lines: f32) {
        let pos = self.uv_to_pos(uv);
        if self.pointer != Some(pos) {
            self.pointer = Some(pos);
            self.events.push(egui::Event::PointerMoved(pos));
        }
        self.events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, lines),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::default(),
        });
    }

    /// Typed text (a committed character or string) for the focused field.
    pub fn text(&mut self, s: &str) {
        if !s.is_empty() {
            self.events.push(egui::Event::Text(s.to_string()));
        }
    }

    /// A named key press or release (Enter, Backspace, arrows, letters).
    pub fn key(&mut self, key: egui::Key, pressed: bool, modifiers: egui::Modifiers) {
        self.events.push(egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
    }

    /// How many synthetic events are queued for the next run.
    pub fn pending_events(&self) -> usize {
        self.events.len()
    }

    /// Where the pointer is on this screen as a (u, v) pair in 0..1, or
    /// `None` when it is not on the screen. A provider that shows controls
    /// only while the screen is looked at reads this before it decides
    /// whether to run egui this tick (the video control strip).
    pub fn pointer_uv(&self) -> Option<(f32, f32)> {
        let p = self.pointer?;
        let (w, h) = (self.size.0.max(1) as f32, self.size.1.max(1) as f32);
        Some((p.x / w, p.y / h))
    }

    /// Whether a dev-IPC `find` is waiting for a run to answer it. A
    /// provider that skips egui runs while nothing changed (a playing clip)
    /// runs one when this is set, or the lookup would report nothing.
    pub fn find_pending(&self) -> bool {
        self.find_query.is_some()
    }

    /// Throw away every queued event and forget the pointer, for a frame
    /// whose picture came from BYTES rather than from a run (a playing clip
    /// or a live stream written with `write_pixels`). Returns how many were
    /// dropped.
    ///
    /// Why this exists: the look ray reports a `PointerMoved` every frame it
    /// is on a screen and moving, and the queue is only ever drained by a
    /// run. A playing clip never runs egui, so without this the backlog
    /// grew without bound for as long as the player watched the film, and
    /// the click that paused it replayed the whole backlog through egui in
    /// one run. Forgetting the pointer as well means the next look-ray
    /// report re-announces the position (it is deduplicated against the
    /// remembered one), so egui's first run after the drop starts from a
    /// fresh `PointerMoved` rather than from nothing.
    pub fn drop_pending_events(&mut self) -> usize {
        let n = self.events.len();
        self.events.clear();
        self.pointer = None;
        n
    }

    /// Whether a text field on this screen had keyboard focus at the end of
    /// the last run. lib.rs routes typed text here only while this is true,
    /// so pressing W to walk never types into a wall screen by accident.
    pub fn wants_keyboard(&self) -> bool {
        self.wants_keyboard
    }

    /// Whether egui reported a layer under the pointer after the last run.
    pub fn hover_widget(&self) -> bool {
        self.hover_layer
    }

    /// The cursor egui asked for after the last run.
    pub fn cursor_icon(&self) -> egui::CursorIcon {
        self.cursor_icon
    }

    /// Whether the last run is where the content comes to rest: it took no events, and egui has
    /// nothing of a wheel scroll left to apply. False on the run that took a wheel notch and on
    /// the runs after it while the scroll is still moving the page.
    ///
    /// Why it exists (BUG-412, 2026-11-29): egui spreads a wheel notch over several runs (its
    /// `InputState` smoothing reaches 90% of the scroll in 0.1 s of frame time, and a wall
    /// screen's run counts as 1/60 s, so a notch takes about 14 runs to land), and a wall screen
    /// out of the player's view runs only while a dev-IPC request works it. The IPC's `scroll`
    /// answered after ONE run, so the rest of the scroll landed during the requests after it: the
    /// screens rig found the Home header, the page then moved about 50 pixels under the
    /// resting pointer, and its click opened or closed the next header down (Garage) instead. A
    /// person's wheel never meets this: the screen they scroll is the one they look at, framed
    /// every frame. Read from the input state after the run: no events came in and no wheel scroll
    /// was applied in it (so none is left to apply); a page that asks for repaints of its own (an
    /// animation) does not keep it false. Until egui 0.32 this was `InputState::wants_repaint_after`,
    /// which egui then made private; its own test ends one run sooner, on the run that applies the
    /// last of a scroll.
    pub fn input_settled(&self) -> bool {
        self.settled
    }

    /// Something on it waits for the next frame: input to take, a wheel's scroll to finish, a chat video that plays.
    fn in_use(&self) -> bool {
        !self.events.is_empty() || !self.settled || self.textures.chat_video.playing().is_some()
    }

    /// Keyboard-focus flag, owned by the engine's `Screens` (the last screen
    /// clicked holds focus until Escape or a click elsewhere).
    pub fn set_focus(&mut self, focus: bool) {
        self.focus = focus;
    }

    pub fn has_focus(&self) -> bool {
        self.focus
    }

    /// The sound of the videos this screen's chat plays, through the app's mixer, heard from
    /// `place` (where the screen is: `engine::screens::place_page_sound`, every frame, framed or
    /// not, so it fades and pans as the listener moves). BUG-258: a wall screen's chat videos were
    /// never handed to the mixer. A page with no videos has nothing to hand over.
    pub(crate) fn sync_page_sound(&mut self, audio: &mut humanity_core::audio::AudioManager, place: crate::gui::widgets::video_view::SoundPlace) {
        self.textures.chat_video.sync_sound(audio, place);
    }

    /// Is one of this screen's chat videos' sound playing (the live music sits under it: BUG-269)?
    pub(crate) fn chat_video_sounding(&self) -> bool {
        self.textures.chat_video.sounding()
    }

    /// This screen's chat videos give way to a chat video started since anywhere else (the app
    /// screen, another wall screen): one at a time across them all (2026-11-06,
    /// `engine::screens::chat_videos_one_at_a_time`, every frame, framed or not).
    pub(crate) fn yield_chat_video(&mut self) {
        self.textures.chat_video.yield_if_elsewhere();
    }

    /// This screen's own chat videos (tests drive them: the fetch stand-in, what was pressed).
    #[cfg(test)]
    pub(crate) fn chat_videos(&mut self) -> &mut crate::gui::pages::chat::inline_video::ChatVideos {
        &mut self.textures.chat_video
    }

    /// Run the page with every event queued since the last run: once, and a
    /// second time when the page asks for its frame to be laid out again
    /// (egui's `request_discard`; the events are the first time's alone).
    /// Returns egui's output (shapes + texture deltas) for the GPU half to draw.
    /// Reads `wants_keyboard` and the hover state back afterwards.
    ///
    /// Ordering rule for callers: this borrows `gui_state` mutably for the
    /// whole page draw, so it must run OUTSIDE the main UI's `ctx.run`
    /// closure (which holds the same borrow), and BEFORE the scene pass that
    /// samples the surface texture, or the wall shows last frame's page.
    pub fn run(&mut self, theme: &mut Theme, gui_state: &mut GuiState) -> egui::FullOutput {
        let source = self.source.clone();
        let source_id = self.source_id.clone();
        self.run_with(gui_state, |ctx, state| match &source {
            ScreenSource::Page(p) => {
                draw_tool_page(ctx, *p, theme, state);
                // The main loop drains decoded chat images into egui textures
                // after every page draw; a screen showing chat needs the same,
                // against ITS cache (the swapped-in one) and ITS context.
                state.chat.image_cache.poll(ctx);
                // The full views the page opened on THIS screen (the picture viewer, the 3D view, a
                // chat video's Full window), filling it, and the end of the frame for ITS chat videos
                // (the main loop's is in `chat::draw_video_window`): one plays at a time, a row off
                // this screen drops its player.
                draw_screen_full_views(ctx, theme, state);
            }
            ScreenSource::Unknown(_) => notice(ctx, &humanity_core::i18n::tf("screens.no_source", &[("source", &source_id)])),
            // A provider normally draws these before this path is reached
            // (see `ScreenSurface::frame`); reaching it means no provider
            // exists for the kind yet, which is a wiring gap, not an error.
            other => notice(ctx, &humanity_core::i18n::tf("screens.not_wired", &[("kind", &other.kind()), ("source", &source_id)])),
        })
    }

    /// The general form of [`run`](Self::run): draw with `f` under this
    /// screen's context with the texture swap in place. Public so a test can
    /// prove the guard restores the main UI's handles even when `f` panics.
    pub fn run_with(
        &mut self,
        gui_state: &mut GuiState,
        mut f: impl FnMut(&egui::Context, &mut GuiState),
    ) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(self.size.0 as f32, self.size.1 as f32),
            )),
            events: std::mem::take(&mut self.events),
            focused: true,
            ..Default::default()
        };
        // The guard holds the swapped-in state for exactly the span of the
        // run below. `self.textures` (borrowed by the guard) and `self.ctx`
        // (borrowed by the run) are disjoint fields, so both borrows coexist.
        let guard = TextureSwap::new(gui_state, &mut self.textures);
        // Whether a run applied part of a wheel scroll, read before the content runs: a scroll
        // area takes what it uses out of `smooth_scroll_delta`, so it reads zero afterwards.
        let mut scrolled = false;
        let out = self.ctx.run_pass(input, |ctx| {
            scrolled |= ctx.input(|i| i.smooth_scroll_delta != egui::Vec2::ZERO);
            // Every pass draws: one that did not left the wall blank for a frame (BUG-751).
            f(ctx, &mut *guard.state);
        });
        // Explicit, so the restore point is visible: the main UI's handles
        // are back in `gui_state` from here on (and on a panic above, the
        // unwind ran this same Drop).
        drop(guard);
        self.wants_keyboard = self.ctx.egui_wants_keyboard_input();
        self.hover_layer = self.pointer.map_or(false, |p| self.ctx.layer_id_at(p).is_some());
        self.cursor_icon = out.platform_output.cursor_icon;
        // The input state of the run just finished: not settled while this run took events or
        // applied part of a wheel scroll (see `input_settled`).
        self.settled = !scrolled && self.ctx.input(|i| i.events.is_empty());
        self.again_in = out.viewport_output.get(&egui::ViewportId::ROOT).map_or(Duration::MAX, |v| v.repaint_delay);
        // A pending text lookup is answered from THIS run's shapes, before
        // the GPU half tessellates them away, and answered again by every
        // later run until it is read back, so the LAST run of a frame wins
        // (the warm-up double run on frame 1 then reports the settled
        // layout). Costs nothing when no lookup is pending (the normal
        // case: it is a dev-IPC verb).
        if let Some(q) = &self.find_query {
            self.find_result = Some(find_text_in_shapes(&out.shapes, q));
        }
        self.runs += 1;
        out
    }
}

/// A one-line centred notice filling the screen: the "no such source" and
/// "not wired yet" fallbacks, and any provider's status line. Plain text on
/// the theme's panel so it reads from across the room.
pub fn notice(ctx: &egui::Context, text: &str) {
    ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
        ui.centered_and_justified(|ui| {
            ui.label(text);
        });
    }));
}

/// sRGB byte to linear float, for the clear colour of an sRGB render target
/// (wgpu encodes the clear value, so it must be given in linear light).
fn srgb_to_lin(c: u8) -> f64 {
    let c = c as f64 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

/// The GPU half: a core plus the renderer and texture that turn its runs
/// into pixels the scene samples.
pub struct ScreenSurface {
    pub core: ScreenCore,
    renderer: egui_wgpu::Renderer,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    /// The texture's format: [`SURFACE_FORMAT`] for every page and every
    /// provider that draws pixels or egui content; the display (swapchain)
    /// format for a surface the present pass writes a world view into (see
    /// `ScreenProvider::surface_format`). The readback and the pixel upload
    /// swizzle for a BGRA format so their byte contract stays RGBA.
    format: wgpu::TextureFormat,
    /// The content provider for a non-page source, built by
    /// `engine::screens::provider_for`. `None` = the default page draw (or
    /// the not-wired notice for a kind with no provider yet).
    provider: Option<Box<dyn ScreenProvider>>,
    /// Set by `resize` (a provider matched the texture to its frame size)
    /// and cleared by `take_view_changed`: the scene material binds the OLD
    /// view until `engine::screens::frame_surfaces` rebinds it.
    view_changed: bool,
    /// The renderer's frame-cost timestamp ring, shared by `Arc`
    /// (`Renderer::gpu_timers`), so the egui-to-texture pass below can open
    /// a `gpu.screen_ui` scope the way every renderer pass opens its own.
    /// `None` on an adapter without timestamp queries, and for the headless
    /// twin (tests, snapshots) that never had a renderer; the pass is then
    /// simply untimed. Installed by `engine::screens::sync_screens` right
    /// after creation (`set_gpu_timers`); the constructors take no renderer
    /// so the tests can build a surface from a bare device.
    gpu_timers: Option<std::sync::Arc<crate::renderer::gpu_costs::GpuTimers>>,
    /// Its first turn readied its page's own data and drew nothing (`Turn::ReadyData`): set by
    /// `engine::screens::frame_surfaces`.
    pub data_readied: bool,
    /// It has painted a picture of its own (`run_and_render`); until then its turns are logged.
    painted: bool,
    /// Set by `frame` for the page draw's own run: its first frame may be spread (`turn_plan`).
    spread_first: bool,
    /// The dev IPC works this screen this frame (`engine::screens::frame_surfaces`): its first
    /// frame is not spread.
    pub ipc_target: bool,
    /// This run is the page's own (`frame`), not a provider's, which may write its picture some other way too.
    own_page: bool,
    /// When its page was last run for a picture (`page_due`).
    /// reuse: site: a page nobody touches is looked at again a few times a second; with the switch off on every frame.
    looked_at: Option<Instant>,
    /// What its picture was painted from, and the colour behind it.
    /// reuse: site: a run that comes out the same is not painted again; with the switch off every run is.
    shown: Vec<egui::epaint::ClippedShape>,
    shown_bg: egui::Color32,
}

/// Whether a page screen in view is run again now (2026-12-28: one page took 8 ms of every frame in the kitchen, where no screen can be
/// seen at all). `since`: how long ago it last was, None for never; `wants`: how soon egui asks for the next run; `in_use`: it waits for
/// this very frame. Pure, so it is tested; `reuse` off: always.
pub fn look_due(since: Option<Duration>, wants: Duration, in_use: bool, refresh: &super::screen_tuning::RefreshTuning, reuse: bool) -> bool {
    let Some(since) = since else { return true };
    let quiet = 1.0 / refresh.quiet_per_s.max(0.01);
    let moving = 1.0 / refresh.moving_per_s.max(0.01);
    !reuse || in_use || since.as_secs_f32() >= wants.as_secs_f32().clamp(moving.min(quiet), quiet)
}

/// What a surface does on its turn (stutter survey 2, 2026-10-31). A page screen's first sight was
/// one frame that built its page's data (the Avatar page's Garden rows, every grow area at
/// once), ran the page twice (egui's warm-up: Windows and Areas measure themselves on the first
/// run and settle on the second), uploaded its new font atlas and painted: 16 to 42 ms of the
/// main thread when it came into view (the Library, the Crafting and the Quests pages the worst),
/// against a frame's 13 ms. Spread, those come on the screen's first turns, one each: the data, the
/// warm-up run, then a run that paints. The picture is the one the double run painted (two runs
/// before it, as before), a turn or two later; until then the screen shows what it showed (dark,
/// for a screen never drawn).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// Build what its page reads on a frame that draws it, and draw nothing.
    ReadyData,
    /// Run the page once and paint nothing (its texture deltas, the font atlas, are uploaded).
    WarmUp,
    /// Run the page `runs` times and paint the last.
    Paint { runs: usize },
}

/// The rule for [`Turn`], pure so it is tested: `runs` the page's runs so far, `readied` whether its
/// data turn was taken, `has_data` whether its page builds data of its own on a frame that draws it,
/// `spread` false with the Dev page's "Turn off all reuse" (and while a dev-IPC lookup waits on the
/// screen), when the first frame runs twice and paints, as before.
/// reuse: site: a page screen's first sight comes over its first turns; with the switch off a first
/// sight runs twice and paints on one frame.
pub fn turn_plan(runs: u64, readied: bool, has_data: bool, spread: bool) -> Turn {
    match (runs, spread) {
        (0, false) => Turn::Paint { runs: 2 },
        (0, true) if has_data && !readied => Turn::ReadyData,
        (0, true) => Turn::WarmUp,
        _ => Turn::Paint { runs: 1 },
    }
}

/// The texture format of every surface that draws pixels or egui content.
/// It is the SAME format `renderer/materials.rs` uses for albedo textures
/// (`Rgba8UnormSrgb`), which is what makes binding the surface's view at the
/// material's albedo slot correct without a conversion: the PBR sampler
/// decodes sRGB to linear on read exactly as it does for any other albedo
/// image. A world screen uses the scene's format instead (`new_with_format`);
/// the sampler handles both the same way.
pub const SURFACE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// Whether `format` stores its channels blue-first, so RGBA bytes must be
/// swizzled on the way in and out of the texture.
fn is_bgra(format: wgpu::TextureFormat) -> bool {
    matches!(format, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb)
}

/// Swap the red and blue byte of every pixel in place (RGBA <-> BGRA).
fn swap_rb(pixels: &mut [u8]) {
    for px in pixels.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
}

impl ScreenSurface {
    /// Create the surface and its texture at a fixed pixel size in
    /// [`SURFACE_FORMAT`]. The texture is a render target (egui draws into
    /// it), a sampled texture (the scene reads it), and copyable both ways
    /// (the dev IPC snapshot reads it back; a provider writes frames into it).
    pub fn new(device: &wgpu::Device, id: &str, source_id: &str, w: u32, h: u32, theme: &Theme) -> Self {
        Self::new_with_format(device, id, source_id, w, h, theme, SURFACE_FORMAT)
    }

    /// [`new`](Self::new) with an explicit texture format: the scene's
    /// swapchain format for a surface the world is rendered straight into
    /// (the camera provider). The surface's own egui renderer is created for
    /// the same format, so a notice page draws into it correctly too.
    pub fn new_with_format(
        device: &wgpu::Device,
        id: &str,
        source_id: &str,
        w: u32,
        h: u32,
        theme: &Theme,
        format: wgpu::TextureFormat,
    ) -> Self {
        let core = ScreenCore::new(id, source_id, w, h, theme);
        let (w, h) = core.size();
        let renderer = egui_wgpu::Renderer::new(device, format, egui_wgpu::RendererOptions { msaa_samples: 1, dithering: false, ..Default::default() });
        let (texture, view) = Self::make_texture(device, w, h, format);
        Self {
            core,
            renderer,
            texture,
            view,
            format,
            provider: None,
            view_changed: false,
            gpu_timers: None,
            data_readied: false,
            painted: false,
            spread_first: false,
            ipc_target: false,
            own_page: false,
            looked_at: None,
            shown: Vec::new(),
            shown_bg: egui::Color32::TRANSPARENT,
        }
    }

    /// Whether its page is run again now (`look_due`).
    pub fn page_due(&self, now: Instant) -> bool {
        let since = self.looked_at.map(|t| now.saturating_duration_since(t));
        look_due(since, self.core.again_in, self.core.in_use(), &super::screen_tuning::tuning().refresh, humanity_core::reuse::enabled())
    }

    /// Hand the surface the renderer's frame-cost timers so its egui pass is
    /// timed as `gpu.screen_ui` (see the field). Called once at creation by
    /// `engine::screens::sync_screens`; a surface never given one draws
    /// untimed, which is what the headless twin wants.
    pub fn set_gpu_timers(
        &mut self,
        timers: Option<std::sync::Arc<crate::renderer::gpu_costs::GpuTimers>>,
    ) {
        self.gpu_timers = timers;
    }

    /// The texture every surface draws into: a render target (egui draws
    /// into it, the world is rendered into it), a sampled texture (the scene
    /// reads it), and copyable both ways (the dev IPC snapshot reads it back;
    /// a provider writes frames into it).
    fn make_texture(device: &wgpu::Device, w: u32, h: u32, format: wgpu::TextureFormat) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Screen Surface Texture"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }

    /// The view the scene material binds at its albedo slot.
    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    pub fn texture(&self) -> &wgpu::Texture {
        &self.texture
    }

    /// The texture's format (see the `format` field).
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    pub fn size(&self) -> (u32, u32) {
        self.core.size()
    }

    /// Install (or remove) the content provider. Called once when the
    /// surface is created for a non-page source.
    pub fn set_provider(&mut self, provider: Option<Box<dyn ScreenProvider>>) {
        self.provider = provider;
    }

    pub fn provider(&self) -> Option<&dyn ScreenProvider> {
        self.provider.as_deref()
    }

    /// The provider, mutably: for the dev IPC's `video_open`, which hands a
    /// path to the provider outside a frame.
    /// The stored provider is a ` + 'static` box, and a mutable reference
    /// cannot shorten the trait object's lifetime (mutable references are
    /// invariant), so the bound is spelled out rather than elided.
    pub fn provider_mut(&mut self) -> Option<&mut (dyn ScreenProvider + 'static)> {
        self.provider.as_deref_mut()
    }

    /// Register a wgpu texture (format `SURFACE_FORMAT`) with this
    /// surface's egui renderer so the provider's egui content can draw it
    /// with `egui::Image` or `Painter::image`: the video provider keeps its
    /// decoded frame in its own texture and composes it with its control
    /// strip this way, the GPU doing the scaling. Linear filtering.
    pub fn register_native_texture(&mut self, device: &wgpu::Device, view: &wgpu::TextureView) -> egui::TextureId {
        self.renderer.register_native_texture(device, view, wgpu::FilterMode::Linear)
    }

    /// Point an id from `register_native_texture` at a new texture (the
    /// clip changed size, so the frame texture was reallocated).
    pub fn update_native_texture(&mut self, device: &wgpu::Device, view: &wgpu::TextureView, id: egui::TextureId) {
        self.renderer.update_egui_texture_from_wgpu_texture(device, view, wgpu::FilterMode::Linear, id);
    }

    /// The provider's world-screen scheduling state, `None` for a page or a
    /// provider that draws its own content (see `ScreenProvider::world_render`).
    pub fn world_render(&self) -> Option<WorldRenderState> {
        self.provider.as_ref().and_then(|p| p.world_render())
    }

    /// Have the world rendered for this screen's provider (a world screen
    /// only; the engine calls this for at most one screen per frame). The
    /// provider is taken out for the call, like in `frame`, so it can be
    /// handed the surface it lives in.
    pub fn render_world(&mut self, world: &mut dyn WorldRender, now: Instant) {
        if let Some(mut provider) = self.provider.take() {
            provider.render_world(self, world, now);
            self.provider = Some(provider);
        }
    }

    /// True once after `resize` changed the texture: the caller rebinds the
    /// scene material to the new `view()`.
    pub fn take_view_changed(&mut self) -> bool {
        std::mem::replace(&mut self.view_changed, false)
    }

    /// A primary button event on this screen: the egui core gets it (so a
    /// page reacts) and the provider is told (so a clip can pause). One
    /// entry point, so the look ray and the dev IPC cannot disagree.
    pub fn button(&mut self, uv: (f32, f32), pressed: bool) {
        self.core.button(uv, pressed);
        if let Some(p) = self.provider.as_mut() {
            p.on_button(uv, pressed);
        }
    }

    /// Hand the provider this frame's world context (see
    /// `ScreenProvider::world_update`). A surface without a provider has
    /// nothing to place, so this is a no-op for plain pages.
    pub fn world_update(&mut self, world: &mut ScreenWorld<'_>) {
        if let Some(p) = self.provider.as_mut() {
            p.world_update(world);
        }
    }

    /// Reallocate the texture at a new pixel size (a provider matching the
    /// surface to its frame). The egui renderer is format-bound, not
    /// size-bound, so it carries over; the scene material still points at
    /// the old view until the caller sees `take_view_changed`.
    pub fn resize(&mut self, device: &wgpu::Device, w: u32, h: u32) {
        let (w, h) = (w.max(1), h.max(1));
        if self.core.size() == (w, h) {
            return;
        }
        let (texture, view) = Self::make_texture(device, w, h, self.format);
        self.texture = texture;
        self.view = view;
        self.core.set_size(w, h);
        self.shown.clear();
        self.view_changed = true;
    }

    /// Write a finished RGBA8 frame (sRGB bytes, top row first) into the
    /// surface. A frame of another size resizes the surface to match, so a
    /// 1920 x 1080 stream on a 1280 x 720 wall shows every pixel and the
    /// quad (whose physical size comes from the machine def) stretches it
    /// by the aspect difference; providers that care scale before writing
    /// (the live provider letterboxes into the surface's own size, see
    /// `engine::screens::live::letterbox_into`). The bytes are RGBA whatever
    /// the texture's format; a BGRA surface swizzles on the way in.
    ///
    /// This frame's picture is bytes, not a run, so the core's queued input
    /// has no page to land on: it is dropped here (`drop_pending_events`),
    /// for every provider that writes pixels, so a backlog can never build
    /// behind a stream or a clip. A provider whose frames arrive slower than
    /// the render rate should also drop on the ticks it does NOT write (the
    /// video provider does, in `plan_frame`).
    pub fn write_pixels(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, rgba: &[u8], w: u32, h: u32) {
        if w == 0 || h == 0 || rgba.len() != (w as usize) * (h as usize) * 4 {
            log::warn!("[Screens] {}: write_pixels got {} bytes for {w}x{h}; frame dropped", self.core.id, rgba.len());
            return;
        }
        self.core.drop_pending_events();
        self.resize(device, w, h);
        let swizzled;
        let bytes: &[u8] = if is_bgra(self.format) {
            let mut v = rgba.to_vec();
            swap_rb(&mut v);
            swizzled = v;
            &swizzled
        } else {
            rgba
        };
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytes,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * w), rows_per_image: Some(h) },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
    }

    /// Draw this frame into the texture: the provider's content when the
    /// source has one, else the source's page (or its notice).
    ///
    /// Ordering: see `ScreenCore::run`. Call after the main egui closure has
    /// returned and before the scene passes.
    pub fn frame(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, theme: &mut Theme, gui_state: &mut GuiState) {
        // The provider is taken out for the call so it can be handed the
        // surface it lives in (a provider inside `self` cannot also borrow
        // `self`), then put back whatever it did.
        if let Some(mut provider) = self.provider.take() {
            provider.frame(self, device, queue, theme, gui_state);
            self.provider = Some(provider);
            return;
        }
        // A page screen's first sight is spread over its turns (`turn_plan`). Only a page's: a
        // provider (a video, the web, a camera) may draw its egui content once and keep the
        // picture (a camera's notice is drawn when it changes), so its first frame paints.
        // Nor while the dev IPC works the screen (a snapshot or a click on it reads this frame's
        // picture): `ipc_target`, set by `engine::screens::frame_surfaces`.
        self.spread_first = !self.ipc_target;
        self.own_page = true;
        self.run_and_render(device, queue, theme, gui_state, |core, theme, state| core.run(theme, state));
        self.own_page = false;
        self.spread_first = false;
    }

    /// Run egui content through the core with the pending events and draw
    /// the result into the texture. `draw` is handed the core so it can call
    /// `ScreenCore::run` (the source's page) or `ScreenCore::run_with` (any
    /// other egui content, the way a provider draws a status page or the web
    /// view) and must return that run's output.
    ///
    /// Before its first picture the content runs twice: egui Windows and
    /// Areas measure themselves on run 1 and only settle their position on
    /// run 2, so a single run leaves Window-based pages blank (the same
    /// warm-up `ui_snapshots::render_page_png` does). Both runs' texture
    /// deltas are applied because the font atlas is created on run 1. A
    /// page's two runs come on two of its turns, the first painting nothing
    /// (`turn_plan`, stutter survey 2, 2026-10-31); a provider's, a dev-IPC
    /// target's and every one with the Dev page's "Turn off all reuse" on one
    /// frame.
    ///
    /// The theme is re-applied every frame. It is two small style writes,
    /// and it means a theme edit in Settings reaches every wall screen the
    /// same frame it reaches the main UI, with no change-tracking to get
    /// stale.
    pub fn run_and_render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        theme: &mut Theme,
        gui_state: &mut GuiState,
        mut draw: impl FnMut(&mut ScreenCore, &mut Theme, &mut GuiState) -> egui::FullOutput,
    ) {
        // `cpu.screen_ui`: the egui run(s), tessellation and submit for this
        // screen, CPU side. Several screens a frame sum under the one id;
        // pairs with the pass's `gpu.screen_ui` for the no-timestamp
        // fallback rule.
        let _cost = humanity_core::frame_costs::stage("cpu.screen_ui");
        theme.apply_to_egui(&self.core.ctx);
        // The first frame's two runs (the warm-up) come on two turns, the first painting nothing
        // (`turn_plan`, stutter survey 2); with the Dev page's "Turn off all reuse", or a dev-IPC
        // lookup waiting on this screen, both on one frame as before. A pending `find` is answered
        // by EVERY run and the last answer wins, so after the warm-up the reported rect is the
        // settled one.
        let spread = self.spread_first && humanity_core::reuse::enabled() && !self.core.find_pending();
        let (runs, paint) = match turn_plan(self.core.runs(), true, false, spread) {
            Turn::Paint { runs } => (runs, true),
            Turn::WarmUp | Turn::ReadyData => (1, false),
        };
        // A surface's turns up to its first picture, in parts (stutter survey 2, 2026-10-31): each
        // run, the texture uploads (the font atlas is made on the first run) and the paint, logged
        // once per surface and kept as `cpu.screen_first.*` so their worst frame shows beside the
        // average.
        let first = !self.painted;
        let mut parts: Vec<(f64, f64)> = Vec::new();
        let mut atlas_px: usize = 0;
        let t_first = std::time::Instant::now();
        let mut last: Option<egui::FullOutput> = None;
        let mut new_textures = false;
        for _ in 0..runs {
            let t_run = std::time::Instant::now();
            let mut out = draw(&mut self.core, theme, gui_state);
            let t_tex = std::time::Instant::now();
            // Taken as they are applied (and the frees below as they are freed): since egui 0.36 a
            // debug build checks that no texture change is dropped unapplied.
            for (id, deltas) in out.textures_delta.set.drain() {
                new_textures = true;
                for delta in deltas {
                    if first {
                        atlas_px += delta.image.width() * delta.image.height();
                    }
                    self.renderer.update_texture(device, queue, id, &delta);
                }
            }
            if first {
                parts.push((t_tex.duration_since(t_run).as_secs_f64() * 1000.0, t_tex.elapsed().as_secs_f64() * 1000.0));
            }
            if let Some(mut prev) = last.replace(out) {
                for id in prev.textures_delta.free.drain() {
                    self.renderer.free_texture(&id);
                }
            }
        }
        let Some(mut out) = last else { return };
        if !paint {
            // The warm-up turn: the run's texture deltas are in, its shapes are not painted.
            for id in out.textures_delta.free.drain() {
                self.renderer.free_texture(&id);
            }
            if first {
                self.note_first_turn("warm-up turn", t_first, &parts, None, atlas_px);
            }
            return;
        }
        let bg = theme.bg_primary();
        let keeps = self.own_page && humanity_core::reuse::enabled();
        self.looked_at = keeps.then(Instant::now);
        // The same picture as the one on the wall: nothing to paint.
        if keeps && self.painted && !new_textures && out.textures_delta.free.is_empty() && self.shown_bg == bg && self.shown == out.shapes {
            return;
        }
        self.shown = if keeps { out.shapes.clone() } else { Vec::new() };
        self.shown_bg = bg;
        let t_paint = std::time::Instant::now();
        let _first_paint = first.then(|| humanity_core::frame_costs::stage("cpu.screen_first.paint"));
        let (w, h) = self.core.size();
        let ppp = 1.0_f32;
        let clipped = self.core.ctx.tessellate(out.shapes, ppp);
        let screen = egui_wgpu::ScreenDescriptor { size_in_pixels: [w, h], pixels_per_point: ppp };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Screen Surface Encoder"),
        });
        let user_cmds = self.renderer.update_buffers(device, queue, &mut encoder, &clipped, &screen);
        {
            let mut rpass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Screen Surface Pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.view, depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: srgb_to_lin(bg.r()),
                                g: srgb_to_lin(bg.g()),
                                b: srgb_to_lin(bg.b()),
                                a: 1.0,
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    // One `gpu.screen_ui` scope per framed screen; the
                    // frame-cost store sums same-id passes, so the pie shows
                    // all the screens' egui passes as one number.
                    timestamp_writes: self.gpu_timers.as_ref().and_then(|t| t.writes("gpu.screen_ui")),
                    occlusion_query_set: None, multiview_mask: None,
                })
                .forget_lifetime();
            self.renderer.render(&mut rpass, &clipped, &screen);
        }
        queue.submit(user_cmds.into_iter().chain(std::iter::once(encoder.finish())));
        for id in out.textures_delta.free.drain() {
            self.renderer.free_texture(&id);
        }
        if first {
            self.painted = true;
            self.note_first_turn("first picture", t_first, &parts, Some(t_paint.elapsed()), atlas_px);
        }
    }

    /// Log and record one of a surface's turns up to its first picture (stutter survey 2): its
    /// whole as `cpu.screen_first`, each run and its texture uploads, and the paint when it painted.
    fn note_first_turn(&self, what: &str, t0: std::time::Instant, runs: &[(f64, f64)], paint: Option<std::time::Duration>, atlas_px: usize) {
        let whole = t0.elapsed();
        let ms = |v: f64| std::time::Duration::from_secs_f64(v.max(0.0) / 1000.0);
        humanity_core::frame_costs::record_cpu("cpu.screen_first", whole);
        humanity_core::frame_costs::record_cpu("cpu.screen_first.runs", ms(runs.iter().map(|r| r.0).sum()));
        humanity_core::frame_costs::record_cpu("cpu.screen_first.textures", ms(runs.iter().map(|r| r.1).sum()));
        let each: Vec<String> = runs.iter().enumerate().map(|(i, (r, t))| format!("run {} {r:.1} (its textures {t:.1})", i + 1)).collect();
        let paint = paint.map_or(String::new(), |p| format!(", paint {:.1}", p.as_secs_f64() * 1000.0));
        log::info!(
            "[Screens] {} ({}) {what} {:.1} ms: {}{paint} ({atlas_px} texture pixels uploaded)",
            self.core.id,
            self.core.source_id,
            whole.as_secs_f64() * 1000.0,
            each.join(", "),
        );
    }

    /// Read the surface back as tightly packed RGBA8 rows (top row first),
    /// for the dev IPC snapshot. Blocks on the GPU; dev tooling only. A
    /// BGRA surface (a world screen in the scene's format) is swizzled so
    /// the caller always gets RGBA.
    pub fn read_rgba(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> Vec<u8> {
        let mut pixels = self.read_raw(device, queue);
        if is_bgra(self.format) {
            swap_rb(&mut pixels);
        }
        pixels
    }

    /// The readback in the texture's own byte order.
    fn read_raw(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> Vec<u8> {
        let (w, h) = self.core.size();
        // wgpu requires copy rows padded to 256 bytes.
        let bpr = ((w * 4 + 255) / 256) * 256;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Screen Surface Readback"),
            size: (bpr * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bpr),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        queue.submit([encoder.finish()]);
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        // wgpu 30 says when the buffer did not map (a lost device) instead of panicking: an empty
        // readback, which the dev IPC snapshot reports as a size mismatch.
        let data = match slice.get_mapped_range() {
            Ok(data) => data,
            Err(e) => {
                log::warn!("[Screens] {}: the readback did not map: {e}", self.core.id);
                return Vec::new();
            }
        };
        let mut pixels = Vec::with_capacity((w * h * 4) as usize);
        for row in 0..h {
            let start = (row * bpr) as usize;
            pixels.extend_from_slice(&data[start..start + (w * 4) as usize]);
        }
        drop(data);
        buffer.unmap();
        pixels
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::theme::load_theme;

    fn inventory_state() -> GuiState {
        let mut s = GuiState::default();
        let data = std::path::Path::new("data");
        s.homes.places = crate::gui::load_places(data);
        s.build.placed_items = crate::gui::flatten_placed_items(&s.homes.places);
        s.homes.homestead_design = crate::gui::load_homestead_design(data);
        s
    }

    /// (c) THE SURFACE EVENT API DRIVES A REAL PAGE. The same "shows != works"
    /// check `ui_snapshots::your_home_container_header_click_toggles_open`
    /// makes for the main UI, but every event goes through
    /// `ScreenCore::pointer_moved` / `button` with a UV-to-pixel mapping, the
    /// way the look ray feeds a wall screen. The Home container header must
    /// toggle its open state. Proven able to fail: with the v axis flipped
    /// (`1.0 - v`) the click lands on nothing and the assertion fires.
    #[test]
    fn screen_click_through_uv_toggles_your_homes_home_header() {
        let mut theme = load_theme();
        let mut state = inventory_state();
        let (w, h) = (1280u32, 1700u32);
        let mut core = ScreenCore::new_headless("test_screen", "your_home", w, h, &theme);
        assert_eq!(core.source, ScreenSource::Page(GuiPage::YourHome));

        crate::gui::pages::inventory::test_clear_recorded_rects();
        crate::gui::pages::inventory::test_close_garden_edit();
        crate::gui::pages::inventory::test_close_mining_edit();
        crate::gui::pages::inventory::test_clear_placed();
        // Settle twice so the places section expands and records its rects.
        core.run(&mut theme, &mut state);
        core.run(&mut theme, &mut state);

        let rect = crate::gui::pages::inventory::test_recorded_header_rect("1")
            .expect("Home container header rect should be recorded on the screen context");
        // Left edge of the header (the full-row target can run wider than
        // the screen, so its centre may be off it), expressed as UV.
        let px = egui::pos2(rect.left() + 30.0, rect.center().y);
        let uv = (px.x / w as f32, px.y / h as f32);
        assert!(uv.0 >= 0.0 && uv.0 <= 1.0 && uv.1 >= 0.0 && uv.1 <= 1.0, "header lies on the screen");

        let open_id = egui::Id::unique(("place_open", "1"));
        let before = core.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(true);
        core.pointer_moved(uv);
        core.run(&mut theme, &mut state);
        core.button(uv, true);
        core.run(&mut theme, &mut state);
        core.button(uv, false);
        core.run(&mut theme, &mut state);
        let after = core.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(true);
        crate::gui::pages::inventory::test_clear_recorded_rects();
        assert!(
            crate::gui::pages::inventory::test_header_was_clicked("1"),
            "the synthetic screen click was not attributed to the Home header"
        );
        assert_ne!(before, after, "clicking the Home header through the screen's UV event API did not toggle it");
        assert!(core.hover_widget(), "egui should report a layer under the pointer after the click");
    }

    /// A PAGE THAT ASKS FOR ITS FRAME TO BE LAID OUT AGAIN IS DRAWN AGAIN (BUG-751): what the wall
    /// shows is the second drawing, not nothing, and a press counts once.
    ///
    /// Seen red 2026-12-24 with `run_with` drawing its content in the first pass only, as it did:
    /// "drawn twice, pressed once" (left: (1, 1), right: (2, 1)).
    #[test]
    fn a_page_that_asks_to_be_laid_out_again_is_drawn_again() {
        let theme = load_theme();
        let mut state = GuiState::default();
        let mut core = ScreenCore::new_headless("test_screen", "tasks", 640, 360, &theme);
        core.pointer_moved((0.5, 0.5));
        core.run_with(&mut state, |ctx, _| notice(ctx, "first"));
        core.button((0.5, 0.5), true);
        let (mut drawn, mut presses) = (0, 0);
        let out = core.run_with(&mut state, |ctx, _| {
            drawn += 1;
            presses += ctx.input(|i| i.pointer.any_pressed()) as u32;
            notice(ctx, if drawn == 1 { "too high" } else { "in its place" });
            if drawn == 1 {
                ctx.request_discard("a test page moved its lines");
            }
        });
        assert_eq!((drawn, presses), (2, 1), "drawn twice, pressed once");
        assert!(find_text_in_shapes(&out.shapes, "in its place").is_some(), "the wall shows the second drawing");
        assert!(find_text_in_shapes(&out.shapes, "too high").is_none(), "and not the first");
    }

    /// A page nobody touches asks for nothing after a while, and then comes out the same run for run: it is neither run on every frame
    /// nor painted again (2026-12-28). One changed word is another picture.
    #[test]
    fn a_page_nobody_touches_comes_to_rest_and_stays_the_same_picture() {
        let mut theme = load_theme();
        let mut state = GuiState::default();
        let mut core = ScreenCore::new_headless("test_screen", "tasks", 640, 360, &theme);
        let mut last = core.run(&mut theme, &mut state);
        for _ in 0..60 {
            last = core.run(&mut theme, &mut state);
        }
        assert!(core.again_in >= Duration::from_millis(500), "it still asks for the next run in {:?}", core.again_in);
        assert!(!core.in_use());
        let again = core.run(&mut theme, &mut state);
        assert!(!again.shapes.is_empty() && again.shapes == last.shapes, "the same page, another picture");
        core.pointer_moved((0.5, 0.5));
        assert!(core.in_use(), "a pointer is answered on the next frame");
        let mut say = |text: &str| core.run_with(&mut state, |ctx, _| notice(ctx, text)).shapes;
        say("first");
        let first = say("first");
        assert!(first == say("first") && first != say("other"), "a word that changes is seen");
    }

    /// How often it is looked at: twice a second at rest, ten times at most while something moves, at once when it is in use or never
    /// was drawn, and on every frame with the reuse switch off.
    #[test]
    fn a_page_is_looked_at_again_as_often_as_it_needs() {
        let refresh = crate::gui::screen_tuning::RefreshTuning::default();
        let due = |ms: u64, wants: Duration| look_due(Some(Duration::from_millis(ms)), wants, false, &refresh, true);
        assert!(!due(480, Duration::MAX) && due(501, Duration::MAX), "at rest");
        assert!(!due(90, Duration::ZERO) && due(101, Duration::ZERO), "while something moves");
        assert!(!due(240, Duration::from_millis(250)) && due(251, Duration::from_millis(250)), "when it asks to be");
        assert!(look_due(None, Duration::MAX, false, &refresh, true), "never drawn");
        assert!(look_due(Some(Duration::ZERO), Duration::MAX, true, &refresh, true), "in use");
        assert!(look_due(Some(Duration::ZERO), Duration::MAX, false, &refresh, false), "all reuse off");
    }

    /// THE DEV IPC's `find` VERB, END TO END ON A REAL PAGE: ask the core
    /// where the text "Home" is drawn, click THERE through the same UV event
    /// API, and the Home container header must toggle. This is what lets the
    /// runtime rig click a named widget instead of a guessed pixel. Proven
    /// able to fail (2026-09-16): with the found rect shifted one row down
    /// (`+ 40.0` on y) the click lands on the container's body and the
    /// toggle assertion fires with `left: true, right: true`.
    #[test]
    fn find_text_locates_the_home_header_and_a_click_there_toggles_it() {
        let mut theme = load_theme();
        let mut state = inventory_state();
        let (w, h) = (1280u32, 1700u32);
        let mut core = ScreenCore::new_headless("test_screen", "your_home", w, h, &theme);
        crate::gui::pages::inventory::test_clear_recorded_rects();
        crate::gui::pages::inventory::test_close_garden_edit();
        crate::gui::pages::inventory::test_close_mining_edit();
        crate::gui::pages::inventory::test_clear_placed();
        core.run(&mut theme, &mut state);
        core.run(&mut theme, &mut state);

        assert!(core.take_found_text().is_none(), "no lookup was asked for yet");
        core.find_text("Home");
        core.run(&mut theme, &mut state);
        let found = core
            .take_found_text()
            .expect("a run happened after the lookup")
            .expect("Your home's Your things draws a container named Home");
        // The header is the whole word, so it must beat "You  (Home)" and "Home storage", which are
        // drawn first and only contain or start with it.
        assert_eq!(found.text, "Home", "the exact match must win over the others");
        assert!(found.matches >= 2, "both the Home header and the You row mention Home: {}", found.matches);
        // BUG-870: the home names the place the person chose (`prefs.settings.place`), and no place
        // at all until they choose one. The starting data once gave everybody's home a real town and a
        // point on the map. With no place the header is exactly "Home", which is how the rig finds it
        // (scripts/verify-screens.js INVENTORY_TARGET).
        let laws = crate::gui::laws::install();
        let theirs = laws.jurisdictions.iter().rfind(|j| j.parent.is_some()).expect("a place to choose");
        for (chosen, header) in [(theirs.id.as_str(), format!("Home  ({})", theirs.name)), ("", "Home".to_string())] {
            state.prefs.settings.place = chosen.to_string();
            core.find_text(&header);
            core.run(&mut theme, &mut state);
            let found = core.take_found_text().expect("a run happened after the lookup").expect("the Home place's header is drawn");
            assert_eq!(found.text, header, "the Home place's header with {chosen:?} chosen");
        }
        core.find_text("Home");
        core.run(&mut theme, &mut state);
        let found = core.take_found_text().expect("a run happened after the lookup").expect("the Home place's header is drawn");
        // The found text is the header's label; the header's own recorded
        // click rect must contain it (same row), which ties the shape scan
        // to the widget the page actually made clickable.
        let header = crate::gui::pages::inventory::test_recorded_header_rect("1").expect("Home header rect");
        assert!(
            header.contains(found.rect.center()),
            "found text {:?} is not inside the Home header row {header:?}",
            found.rect
        );

        let uv = (found.rect.center().x / w as f32, found.rect.center().y / h as f32);
        let open_id = egui::Id::unique(("place_open", "1"));
        let before = core.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(true);
        assert!(before, "Home starts open (a depth-0 container defaults to open)");
        // (c) The child row the screens rig watches (`INVENTORY_CHILD` in
        // scripts/verify-screens.js): "Garage" is Home's one room in
        // data/places/seed.json, nested as its own card inside Home's open
        // body and drawn nowhere else on the page. Present while Home is
        // open, with the pointer already resting on the header (the rig's
        // own order: hover, then find the child, then click)...
        core.find_text("Garage");
        core.pointer_moved(uv);
        core.run(&mut theme, &mut state);
        let garage = core.take_found_text().flatten().expect("Garage is drawn while Home is open");
        assert_eq!(garage.text, "Garage", "the room's own header, an exact match: {:?}", garage.text);
        core.button(uv, true);
        core.run(&mut theme, &mut state);
        core.button(uv, false);
        core.run(&mut theme, &mut state);
        let after = core.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(true);
        crate::gui::pages::inventory::test_clear_recorded_rects();
        assert_ne!(before, after, "clicking at the FOUND text did not toggle the Home header");
        // (b) After the release frame the pointer still rests on the header
        // row, whose hover sets PointingHand (inventory.rs, `row.hovered()`).
        // The rig requires exactly this of the click's done file, as proof
        // the point landed on the row and not merely on the panel (any
        // point over the CentralPanel reports hover_widget).
        assert!(core.hover_widget(), "egui reports a layer under the pointer after the click");
        assert_eq!(core.cursor_icon(), egui::CursorIcon::PointingHand, "the header row's own cursor after the click");
        // ...and gone once Home is closed: the semantic proof of the toggle
        // that the rig's `inventory_toggled` check rests on. A deleted
        // toggle leaves Garage drawn and fails here.
        core.find_text("Garage");
        core.run(&mut theme, &mut state);
        assert!(core.take_found_text().flatten().is_none(), "Garage is still drawn after Home was closed");
        // The lookup is one-shot: nothing is pending after it was answered.
        core.run(&mut theme, &mut state);
        assert!(core.take_found_text().is_none(), "a find is answered once, not on every later frame");
    }

    /// THE RIG's PRECONDITION: on a wall-sized inventory (1280 x 720, the
    /// `wall_screen` def's px) the Home header must be drawn ON the surface
    /// without scrolling, or `scripts/verify-screens.js` has nothing to
    /// click. If the inventory layout ever pushes the places tree below a
    /// 720 px fold, this fails first and says why, instead of the rig
    /// failing with "found: false" at 2am. And a section's TITLE collapses
    /// it when clicked on a wall, as on the main screen.
    #[test]
    fn a_section_title_click_collapses_it_and_home_is_on_the_wall() {
        // A section's title on a wall: on the Avatar page, a click on the
        // "Status" TITLE collapses it (the rig clicked it until 2026-12-20 to
        // bring the Home header up, the live run of 2026-09-18 having found
        // no "Home" text at all). That only works because the section
        // widget's title is a non-selectable label: a selectable one takes
        // the press for a text-selection drag and the section stays open
        // (the widget fix in `widgets::section_disclosure`; with it reverted,
        // "Weight" is still drawn after the click and this fails).
        let mut theme = load_theme();
        let mut state = inventory_state();
        let (w, h) = (1280u32, 720u32);
        let mut core = ScreenCore::new_headless("wall_screen_1", "avatar", w, h, &theme);
        crate::gui::pages::inventory::test_clear_recorded_rects();
        crate::gui::pages::inventory::test_close_garden_edit();
        crate::gui::pages::inventory::test_close_mining_edit();
        crate::gui::pages::inventory::test_clear_placed();
        core.run(&mut theme, &mut state);
        core.run(&mut theme, &mut state);
        let find = |core: &mut ScreenCore, theme: &mut Theme, state: &mut GuiState, text: &str| {
            core.find_text(text);
            core.run(theme, state);
            core.take_found_text().flatten()
        };
        let status = find(&mut core, &mut theme, &mut state, "Status").expect("the Status section title is drawn");
        assert!(find(&mut core, &mut theme, &mut state, "Weight").is_some(), "Status is open: its Weight card is drawn");
        // The same three-frame click the dev IPC sends, at the title's centre.
        let c = status.rect.center();
        let uv = (c.x / w as f32, c.y / h as f32);
        core.pointer_moved(uv);
        core.run(&mut theme, &mut state);
        core.button(uv, true);
        core.run(&mut theme, &mut state);
        core.button(uv, false);
        core.run(&mut theme, &mut state);
        assert!(
            find(&mut core, &mut theme, &mut state, "Weight").is_none(),
            "clicking the Status TITLE must collapse the section (its Weight card must no longer be drawn)"
        );
        // The Home container header is on the Home page's wall (wall_screen_1 shows the Home page since
        // 2026-12-20, its Your things the home's storage), with nothing clicked first. Found by its
        // own word, no place being chosen (scripts/verify-screens.js INVENTORY_TARGET).
        let mut core = ScreenCore::new_headless("wall_screen_1", "your_home", w, h, &theme);
        core.run(&mut theme, &mut state);
        core.run(&mut theme, &mut state);
        let home = find(&mut core, &mut theme, &mut state, "Home").expect("Home is drawn on the Home page's wall");
        assert_eq!(home.text, "Home");
        let hc = home.rect.center();
        assert!(
            hc.x > 0.0 && hc.x < w as f32 && hc.y > 0.0 && hc.y < h as f32,
            "the Home header centre {hc:?} must lie on the {w} x {h} wall"
        );
        crate::gui::pages::inventory::test_clear_recorded_rects();
    }

    /// BUG-412: THE SCREENS RIG's INVENTORY LEG, HEADLESS, frame for frame as the dev IPC drives
    /// a wall screen nobody is looking at (`scripts/verify-screens.js` parks the camera at the
    /// web wall, so the inventory wall runs only while a request works it: one run per frame).
    /// On a 1280 x 720 wall with the starter kit's 23 stacks in the backpack, the rig scrolls
    /// until the Home header is in the upper half (three notches while it is not drawn, a nudge to
    /// just above the middle once it is), finds it, hovers it,
    /// finds the child row Garage, takes a snapshot (one more frame), clicks at the found point
    /// and finds Garage again. egui lands a wheel notch over about 14 runs; while `scroll`
    /// answered after its first run, the rest of the notch landed during the requests after it,
    /// the page slid under the resting pointer, and the click toggled whichever header had moved
    /// under it (Garage, in the live runs of 2026-11-28) instead of Home. Now a scroll is answered
    /// as `engine::ipc` answers it: the screen runs every frame until `scroll_outcome` says the
    /// page is at rest.
    ///
    /// Seen red first (2026-11-29) with `input_settled` forced true, the old one-run answer: "6
    /// scroll(s), then: the Home header moved after the find (found at [206.9 198.9], at
    /// Some([206.9 118.2]) when clicked) ... the click at the found Home header was taken by the
    /// header(s) ["1/0/0"], not Home's ("1") alone ... did not toggle Home ... Garage ... must be
    /// drawn before the click and gone after it: before=Some(..) after=Some(..)", the live
    /// symptom (here the page slid further, onto the Mountaineering pack inside Garage).
    #[test]
    fn a_scroll_answers_at_rest_so_the_rigs_click_lands_on_the_header_it_found() {
        use crate::gui::pages::inventory as inv;
        let mut theme = load_theme();
        let mut state = inventory_state();
        // The starter kit's size (the live rig's backpack held 23 stacks).
        state.world.inventory_items = (0..23)
            .map(|i| Some(crate::gui::GuiItemSlot { item_id: format!("probe_{i}"), name: format!("Probe {i}"), quantity: 1, ..Default::default() }))
            .collect();
        // The header itself, never the person row "You  (Home)" that only mentions it.
        const HOME: &str = "Home";
        let header = |f: Option<FoundText>| f.filter(|f| f.text == HOME);
        // Home's header stands in the upper half of the rig's 1280 x 720 wall (on the Home page since
        // 2026-12-20, near the top of its Your things). So the wall here is a short one, as tall as
        // starts Home's header 10 points under its middle: measured on a 720 wall first (the page
        // lays out from the top, so the header stands at the same height on both), so whatever the
        // page draws above it, the scroll path runs and one nudge settles it.
        let w = 1280u32;
        let probe_y = {
            let mut probe = ScreenCore::new_headless("wall_screen_1", "your_home", w, 720, &theme);
            probe.run(&mut theme, &mut state);
            probe.run(&mut theme, &mut state);
            probe.find_text(HOME);
            probe.run(&mut theme, &mut state);
            header(probe.take_found_text().flatten()).expect("precondition: the Home header is drawn on a 1280 x 720 wall").rect.center().y
        };
        let h = (2.0 * (probe_y - 10.0)).round() as u32;
        let mut core = ScreenCore::new_headless("wall_screen_1", "your_home", w, h, &theme);
        inv::test_clear_recorded_rects();
        inv::test_close_garden_edit();
        inv::test_close_mining_edit();
        inv::test_clear_placed();
        core.run(&mut theme, &mut state);
        core.run(&mut theme, &mut state);

        // A `find` request: queued, then the frame that answers it.
        fn find(core: &mut ScreenCore, theme: &mut Theme, state: &mut GuiState, text: &str) -> Option<FoundText> {
            core.find_text(text);
            core.run(theme, state);
            core.take_found_text().flatten()
        }
        // A `scroll` request, answered the way `engine::ipc` answers it: one run per frame until
        // `input_settled`, the condition `engine::screens::scroll_outcome` answers on (its time
        // bound is unit-tested beside it; here a frame count stands in for the wall clock, and
        // the engine is not reached from this crate's tests: scripts/check-crate-layers.js).
        // The wheel turns over Home's header where it is drawn (`u`), as the rig's does.
        fn scroll(core: &mut ScreenCore, theme: &mut Theme, state: &mut GuiState, u: f32, dy: f32) -> usize {
            core.scroll((u, 0.5), dy);
            for frames in 1..=600 {
                core.run(theme, state);
                if core.input_settled() {
                    return frames;
                }
            }
            panic!("the page was still moving 600 frames after the wheel event");
        }
        // The rig's reveal loop (verify-screens.js, a0b).
        let mut scrolls = 0;
        for _ in 0..12 {
            let at = header(find(&mut core, &mut theme, &mut state, HOME));
            if at.as_ref().is_some_and(|f| f.rect.center().y <= h as f32 * 0.5) {
                break;
            }
            // Over the header when it is drawn, else over the middle of the page (Your home scrolls
            // as one page). A drawn header is nudged to 10 points above the middle (egui moves 40
            // points a line): a whole turn of three lines (about 120 points) carried it past the
            // top, out of sight, where the loop never found it again (2026-12-19). One not drawn yet
            // gets the whole turn.
            let (u, dy) = match &at {
                Some(f) => (f.rect.center().x / w as f32, -(f.rect.center().y - (h as f32 * 0.5 - 10.0)) / 40.0),
                None => (0.5, -3.0),
            };
            scroll(&mut core, &mut theme, &mut state, u, dy);
            scrolls += 1;
        }
        assert!(scrolls > 0, "precondition: Home starts in the lower half of the wall or below it, so the scroll path runs");

        let found = header(find(&mut core, &mut theme, &mut state, HOME)).expect("the Home header is on the wall after the scrolls");
        let c = found.rect.center();
        let uv = (c.x / w as f32, c.y / h as f32);
        // Hover, the child row, the snapshot's frame: three requests, three frames.
        core.pointer_moved(uv);
        core.run(&mut theme, &mut state);
        let garage_before = find(&mut core, &mut theme, &mut state, "Garage");
        core.run(&mut theme, &mut state);
        // Where the header is at the moment of the click: where it was found, or the page moved.
        let at_click = header(find(&mut core, &mut theme, &mut state, HOME)).map(|f| f.rect.center());

        let open_id = egui::Id::unique(("place_open", "1"));
        let before = core.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(true);
        core.pointer_moved(uv);
        core.run(&mut theme, &mut state);
        core.button(uv, true);
        core.run(&mut theme, &mut state);
        core.button(uv, false);
        core.run(&mut theme, &mut state);
        let after = core.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(true);
        let garage_after = find(&mut core, &mut theme, &mut state, "Garage");
        inv::test_clear_recorded_rects();

        // Every failure at once, so a red run reads like the rig's verdict.
        let mut faults: Vec<String> = Vec::new();
        if at_click != Some(c) {
            faults.push(format!(
                "the Home header moved after the find (found at {c:?}, at {at_click:?} when clicked): the scroll was answered before the page came to rest"
            ));
        }
        let clicked = inv::test_clicked_headers();
        if clicked != ["1"] {
            faults.push(format!("the click at the found Home header was taken by the header(s) {clicked:?}, not Home's (\"1\") alone"));
        }
        if before == after {
            faults.push("the click at the found Home header did not toggle Home".to_string());
        }
        if !(garage_before.is_some() && garage_after.is_none()) {
            faults.push(format!(
                "Garage (drawn only while Home is open) must be drawn before the click and gone after it: before={:?} after={:?}",
                garage_before.map(|f| f.rect),
                garage_after.map(|f| f.rect)
            ));
        }
        assert!(faults.is_empty(), "{scrolls} scroll(s), then:\n  {}", faults.join("\n  "));
    }

    /// A `find` asked BEFORE a surface's first frame must answer from the
    /// settled layout, not the warm-up. The first frame runs the content
    /// twice (`runs_this_frame` is 2 on a fresh core, the count
    /// `run_and_render` uses) because some egui layouts place things by
    /// what they measured LAST frame and so sit in the wrong place on run
    /// 1. The content here is the plainest such case: a two-column
    /// `egui::Grid` places column 2 by the previous frame's column-1 width,
    /// which on frame 1 is the 40 pt minimum no matter how wide the real
    /// label is (egui 0.31 `GridLayout::advance`, `prev_col_width`), so the
    /// second-column label is drawn ~40 pt in on run 1 and ~300 pt in on run
    /// 2. The answer after the double run must be where a later, fully
    /// settled frame draws the label. Proven red before the fix
    /// (2026-09-17): with the query consumed by the first run, the double
    /// run answered `found: false` for the second-column label (it is not
    /// drawn on a Grid's first frame at all) while the settled frame found
    /// it, and the `expect` below fired.
    #[test]
    fn a_find_asked_before_the_first_frame_answers_from_the_settled_run() {
        let theme = load_theme();
        let mut state = GuiState::default();
        let (w, h) = (640u32, 360u32);
        let mut core = ScreenCore::new_headless("probe", "avatar", w, h, &theme);
        // A capture-free closure is Copy, so the same draw can run again.
        let draw = |ctx: &egui::Context, _: &mut GuiState| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                egui::Grid::new("settle_probe").show(ui, |ui| {
                    ui.label("A first-column label a good deal wider than forty points");
                    ui.label("Settled label");
                    ui.end_row();
                });
            }));
        };
        assert_eq!(core.runs_this_frame(), 2, "a fresh surface runs its content twice on frame 1");
        // The rig's own order: the lookup is queued, THEN the frame runs.
        core.find_text("Settled label");
        for _ in 0..core.runs_this_frame() {
            core.run_with(&mut state, draw);
        }
        assert_eq!(core.runs_this_frame(), 1, "after frame 1 every frame is one run");
        let warm = core
            .take_found_text()
            .expect("the double run answered the lookup")
            .expect("the label is drawn after the warm-up frame");
        // A fully settled frame, asked the same question, is the reference.
        core.run_with(&mut state, draw);
        core.find_text("Settled label");
        core.run_with(&mut state, draw);
        let settled = core.take_found_text().flatten().expect("the label is drawn on a settled frame");
        assert_eq!(warm.text, settled.text, "the warm-up frame's answer names a different text");
        // The grid really did move the label between run 1 and run 2, or
        // this test would prove nothing: the settled x must be well past the
        // 40 pt first-frame column.
        assert!(settled.rect.min.x > 100.0, "the second column settled at x = {}", settled.rect.min.x);
        assert!(
            (warm.rect.min - settled.rect.min).length() < 0.5,
            "the warm-up frame's answer {:?} is not where the settled layout draws it {:?}",
            warm.rect,
            settled.rect
        );
    }

    /// A PAGE SCREEN'S FIRST SIGHT COMES ON ITS FIRST TURNS (stutter survey 2, 2026-10-31): the
    /// page's own data, then the warm-up run, then a run that paints; one turn each, and only on a
    /// screen never run. With the Dev page's "Turn off all reuse" the first frame runs twice and
    /// paints, as before.
    ///
    /// Seen red 2026-10-31 with `turn_plan` the old rule (two runs and a paint on the first frame
    /// whatever `spread` said): "a page with data of its own readies it first".
    #[test]
    fn a_first_sight_comes_on_the_screens_first_turns() {
        assert_eq!(turn_plan(0, false, true, true), Turn::ReadyData, "a page with data of its own readies it first");
        assert_eq!(turn_plan(0, true, true, true), Turn::WarmUp, "then runs its warm-up and paints nothing");
        assert_eq!(turn_plan(0, false, false, true), Turn::WarmUp, "a page with no data of its own starts at the warm-up");
        assert_eq!(turn_plan(1, true, true, true), Turn::Paint { runs: 1 }, "then one run, painted");
        assert_eq!(turn_plan(7, false, false, true), Turn::Paint { runs: 1 }, "and every turn after");
        for (readied, has_data) in [(false, false), (false, true), (true, true)] {
            assert_eq!(turn_plan(0, readied, has_data, false), Turn::Paint { runs: 2 }, "the switch off: the warm-up and the paint on one frame");
        }
        assert_eq!(turn_plan(3, false, true, false), Turn::Paint { runs: 1 });
    }

    /// THE SPREAD FIRST SIGHT PAINTS WHAT THE DOUBLE RUN PAINTED (stutter survey 2): the warm-up run
    /// on one turn and the painted run on the next draw exactly the shapes the old first frame's
    /// second run drew, on a layout that moves between egui's first and second run (a Grid's second
    /// column, `a_find_asked_before_the_first_frame_answers_from_the_settled_run`). The headless
    /// twin of `ScreenSurface::run_and_render`, which follows `turn_plan` the same way.
    #[test]
    fn a_spread_first_sight_paints_what_the_double_run_painted() {
        let theme = load_theme();
        let mut state = GuiState::default();
        let draw = |ctx: &egui::Context, _: &mut GuiState| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                egui::Grid::new("settle_probe").show(ui, |ui| {
                    ui.label("A first-column label a good deal wider than forty points");
                    ui.label("Settled label");
                    ui.end_row();
                });
            }));
        };
        let painted = |spread: bool, state: &mut GuiState| {
            let mut core = ScreenCore::new_headless("probe", "avatar", 640, 360, &theme);
            let mut frames = 0;
            loop {
                frames += 1;
                let (runs, paint) = match turn_plan(core.runs(), true, false, spread) {
                    Turn::Paint { runs } => (runs, true),
                    _ => (1, false),
                };
                core.find_text("Settled label");
                for _ in 0..runs {
                    core.run_with(state, draw);
                }
                let found = core.take_found_text().flatten();
                if paint {
                    return (frames, found.map(|f| f.rect));
                }
            }
        };
        let (double_frames, double) = painted(false, &mut state);
        let (spread_frames, spread) = painted(true, &mut state);
        assert_eq!((double_frames, spread_frames), (1, 2), "the double run paints on its first frame, the spread one on its second turn");
        let (double, spread) = (double.expect("drawn by the double run"), spread.expect("drawn by the spread run"));
        assert!(double.min.x > 100.0, "the grid settled its second column (x = {}), or this proves nothing", double.min.x);
        assert!((double.min - spread.min).length() < 0.5 && (double.max - spread.max).length() < 0.5, "the same picture: {double:?} and {spread:?}");
    }

    /// The matching rule on synthetic shapes: exact beats prefix beats
    /// substring, the count covers all three, clipped-away text is
    /// invisible, and nested `Shape::Vec` is walked.
    #[test]
    fn find_text_prefers_exact_matches_and_skips_clipped_text() {
        let ctx = crate::gui::headless::context();
        let mk = |text: &str, pos: egui::Pos2| {
            let galley = ctx.fonts_mut(|f| f.layout_no_wrap(text.to_string(), egui::FontId::proportional(14.0), egui::Color32::WHITE));
            egui::Shape::Text(egui::epaint::TextShape::new(pos, galley, egui::Color32::WHITE))
        };
        // Fonts need one frame to exist before galleys can be laid out.
        let _ = ctx.run_pass(Default::default(), |_| {});
        let big = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1000.0, 1000.0));
        let none = egui::emath::TSTransform::IDENTITY;
        let shapes = vec![
            egui::epaint::ClippedShape { clip_rect: big, shape: mk("Take me Home tonight", egui::pos2(10.0, 10.0)), transform_after_tessellation: none },
            egui::epaint::ClippedShape {
                clip_rect: big,
                shape: egui::Shape::Vec(vec![mk("Home", egui::pos2(10.0, 100.0)), mk("Homestead", egui::pos2(10.0, 200.0))]),
                transform_after_tessellation: none,
            },
            // Drawn entirely outside its clip rect: not on the surface.
            egui::epaint::ClippedShape {
                clip_rect: egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(5.0, 5.0)),
                shape: mk("Home", egui::pos2(500.0, 500.0)),
                transform_after_tessellation: none,
            },
        ];
        let found = find_text_in_shapes(&shapes, "Home").expect("found");
        assert_eq!(found.text, "Home", "the exact match, not the first substring match");
        assert!((found.rect.min.y - 100.0).abs() < 1.0, "the exact match's own position: {:?}", found.rect);
        assert_eq!(found.matches, 3, "one substring + one prefix + one exact; the clipped one does not count");
        // Prefix beats substring: "Homes" is the start of "Homestead" and
        // appears in nothing else.
        let prefix = find_text_in_shapes(&shapes, "Homes").expect("prefix match");
        assert_eq!(prefix.text, "Homestead");
        // Substring only: drawn first, but "me Home" starts no text, so it
        // is found through the last tier.
        let partial = find_text_in_shapes(&shapes, "me Home").expect("substring match");
        assert_eq!(partial.text, "Take me Home tonight");
        assert!(find_text_in_shapes(&shapes, "nowhere").is_none());
        assert!(find_text_in_shapes(&shapes, "   ").is_none(), "an empty query matches nothing");
    }

    /// An unknown page id in data must warn and draw a notice, never panic.
    #[test]
    fn unknown_page_id_falls_back_to_a_blank_notice() {
        let mut theme = load_theme();
        let mut state = GuiState::default();
        let mut core = ScreenCore::new_headless("s", "no_such_page", 320, 200, &theme);
        assert!(matches!(core.source, ScreenSource::Unknown(_)), "{:?}", core.source);
        let out = core.run(&mut theme, &mut state);
        assert!(!out.shapes.is_empty(), "the notice screen draws something");
    }

    /// Every source scheme parses to its variant, a bare id is a page, and
    /// both a missing page and an unknown scheme are `Unknown` (never a
    /// panic, never a silent fallback to some other page).
    #[test]
    fn source_strings_parse_by_scheme() {
        assert_eq!(ScreenSource::parse("avatar"), ScreenSource::Page(GuiPage::Avatar));
        assert_eq!(ScreenSource::parse("page:tasks"), ScreenSource::Page(GuiPage::Tasks));
        assert_eq!(ScreenSource::parse(" page: chat "), ScreenSource::Page(GuiPage::Chat));
        assert_eq!(ScreenSource::parse("watch:home-cam"), ScreenSource::Live("home-cam".into()));
        assert_eq!(ScreenSource::parse("camera:camera_post_1"), ScreenSource::Camera("camera_post_1".into()));
        assert_eq!(ScreenSource::parse("video:media/demo.webm"), ScreenSource::Video("media/demo.webm".into()));
        // A URL keeps every colon after the first.
        assert_eq!(
            ScreenSource::parse("web:https://united-humanity.us/library#slug"),
            ScreenSource::Web("https://united-humanity.us/library#slug".into())
        );
        assert!(matches!(ScreenSource::parse("page:no_such_page"), ScreenSource::Unknown(_)));
        assert!(matches!(ScreenSource::parse("no_such_page"), ScreenSource::Unknown(_)));
        assert!(matches!(ScreenSource::parse("hologram:x"), ScreenSource::Unknown(_)));
        assert!(matches!(ScreenSource::parse("watch:"), ScreenSource::Unknown(_)), "an empty argument is not a source");
        assert_eq!(ScreenSource::parse("video:x").kind(), "video");
    }

    /// A non-page source with no provider installed draws the not-wired
    /// notice rather than a blank or a panic (the state every phase-2 rung
    /// starts from).
    #[test]
    fn unwired_source_draws_a_notice() {
        let mut theme = load_theme();
        let mut state = GuiState::default();
        let mut core = ScreenCore::new_headless("s", "video:media/nothing.webm", 320, 200, &theme);
        assert_eq!(core.source, ScreenSource::Video("media/nothing.webm".into()));
        let out = core.run(&mut theme, &mut state);
        assert!(!out.shapes.is_empty(), "the not-wired notice draws something");
    }

    /// (d) THE WATCH PAGE UNDER A SECOND CONTEXT, with the texture swap in
    /// place. `watch_texture` is created by the MAIN context; the screen must
    /// draw the page without panicking and hand the main handle back intact.
    #[test]
    fn watch_page_draws_under_a_screen_context_and_the_swap_restores_handles() {
        let main_ctx = crate::gui::headless::context();
        let mut theme = load_theme();
        let mut state = GuiState::default();
        // A handle bound to the main context, like a decoded stream frame.
        let img = egui::ColorImage::filled([4, 4], egui::Color32::WHITE);
        let main_handle = main_ctx.load_texture("watch_frame", img, egui::TextureOptions::LINEAR);
        let main_id = main_handle.id();
        state.tools.watch_texture = Some(main_handle);
        state.identity.link_device_qr = None;

        let mut core = ScreenCore::new_headless("s", "watch", 640, 360, &theme);
        assert_eq!(core.source, ScreenSource::Page(GuiPage::Watch));
        for _ in 0..3 {
            core.run(&mut theme, &mut state);
        }
        // Whatever the watch page did on the screen, it did to the SCREEN's
        // slot; the main UI's handle is back in GuiState untouched.
        let restored = state.tools.watch_texture.as_ref().map(|t| t.id());
        assert_eq!(restored, Some(main_id), "the swap guard must restore the main context's watch texture");
    }

    /// The guard restores on the PANIC path too. A page that panics under a
    /// screen must not leave the main UI holding the screen's handles.
    #[test]
    fn texture_swap_restores_when_the_page_panics() {
        let main_ctx = crate::gui::headless::context();
        let theme = load_theme();
        let mut state = GuiState::default();
        let img = egui::ColorImage::filled([2, 2], egui::Color32::RED);
        let main_handle = main_ctx.load_texture("qr", img, egui::TextureOptions::LINEAR);
        let main_id = main_handle.id();
        state.identity.link_device_qr = Some(("payload".into(), main_handle));

        let mut core = ScreenCore::new_headless("s", "avatar", 64, 64, &theme);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            core.run_with(&mut state, |_ctx, st| {
                // Inside the swap: the main handle is NOT here.
                assert!(st.identity.link_device_qr.is_none(), "the screen's own (empty) slot is swapped in");
                panic!("page blew up");
            });
        }));
        assert!(result.is_err(), "the panic propagates");
        let back = state.identity.link_device_qr.as_ref().map(|(_, t)| t.id());
        assert_eq!(back, Some(main_id), "after the panic the main handle must be back in GuiState");
    }

    /// The event queue is bounded by a drop, and the drop is complete: N
    /// distinct pointer reports queue N events; `drop_pending_events` empties
    /// the queue and the very next run sees NO events at all (read back from
    /// egui's input inside the run, not from the counter); and because the
    /// pointer is forgotten too, the next report of the same position is
    /// not deduplicated away but queued afresh, so egui learns where the
    /// pointer is before the first click after a drop. Proven able to fail:
    /// with the drop's `clear()` removed the count stays N and the run sees
    /// N events.
    #[test]
    fn dropping_pending_events_empties_the_queue_and_the_next_run_sees_none() {
        let mut state = GuiState::default();
        let theme = load_theme();
        let mut core = ScreenCore::new_headless("s", "video:x", 320, 180, &theme);
        let n = 25;
        for i in 0..n {
            // Distinct positions, as a look ray sweeping across a screen.
            core.pointer_moved((i as f32 / n as f32, 0.5));
        }
        assert_eq!(core.pending_events(), n, "one event per distinct position");
        // A repeat of the current position queues nothing (the existing dedupe).
        core.pointer_moved(((n - 1) as f32 / n as f32, 0.5));
        assert_eq!(core.pending_events(), n);

        assert_eq!(core.drop_pending_events(), n, "the drop reports what it threw away");
        assert_eq!(core.pending_events(), 0);
        let mut seen = None;
        core.run_with(&mut state, |ctx, _| seen = Some(ctx.input(|i| i.events.len())));
        assert_eq!(seen, Some(0), "the run after a drop must receive no events");

        // The pointer was forgotten: the same position is announced again.
        core.pointer_moved(((n - 1) as f32 / n as f32, 0.5));
        assert_eq!(core.pending_events(), 1, "after a drop the position is re-announced, not deduplicated");
        let mut seen = None;
        core.run_with(&mut state, |ctx, _| seen = Some(ctx.input(|i| i.events.len())));
        assert_eq!(seen, Some(1));
        assert_eq!(core.pending_events(), 0, "a run drains what it was given");
    }

    /// Keyboard routing evidence: a text field on a screen reports
    /// wants_keyboard only once it has been clicked, so lib.rs's "route keys
    /// while the screen wants them" gate is anchored to real focus.
    #[test]
    fn wants_keyboard_follows_text_field_focus() {
        let mut state = GuiState::default();
        let theme = load_theme();
        let mut core = ScreenCore::new_headless("s", "avatar", 300, 120, &theme);
        let mut text = String::new();
        let draw = |ctx: &egui::Context, _st: &mut GuiState, text: &mut String| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                ui.put(
                    egui::Rect::from_min_size(egui::pos2(20.0, 20.0), egui::vec2(200.0, 24.0)),
                    egui::TextEdit::singleline(text),
                );
            }));
        };
        core.run_with(&mut state, |c, s| draw(c, s, &mut text));
        assert!(!core.wants_keyboard(), "nothing focused yet");
        let uv = (100.0 / 300.0, 32.0 / 120.0);
        core.pointer_moved(uv);
        core.run_with(&mut state, |c, s| draw(c, s, &mut text));
        core.button(uv, true);
        core.run_with(&mut state, |c, s| draw(c, s, &mut text));
        core.button(uv, false);
        core.run_with(&mut state, |c, s| draw(c, s, &mut text));
        assert!(core.wants_keyboard(), "clicking the text field focuses it");
        core.text("hi");
        core.run_with(&mut state, |c, s| draw(c, s, &mut text));
        assert_eq!(text, "hi", "typed text reaches the focused field");
    }

    /// A WALL SCREEN KEEPS ITS OWN SCALE (BUG-225, gui/font_size.rs). The person's size of everything is
    /// the main window's zoom; a screen in the world is drawn at one pixel per point whatever it
    /// is, and Ctrl and + typed into a focused screen do not zoom it either (egui's built-in
    /// keyboard zoom is on in every new context).
    ///
    /// Seen red 2026-11-03 without the `zoom_with_keyboard = false` in `ScreenCore::new`: "Ctrl
    /// and = zoomed the wall screen to 1.1 pixels per point".
    #[test]
    fn font_size_leaves_a_wall_screen_at_its_own_scale() {
        let mut state = GuiState::default();
        state.prefs.settings.font_size = crate::gui::font_size::MAX_PERCENT;
        let theme = load_theme();
        let mut core = ScreenCore::new_headless("s", "avatar", 400, 300, &theme);
        let draw = |ctx: &egui::Context, _: &mut GuiState| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| ui.label("x")));
        };
        core.run_with(&mut state, draw);
        core.set_focus(true);
        core.key(egui::Key::Equals, true, egui::Modifiers::COMMAND);
        for _ in 0..2 {
            core.run_with(&mut state, draw);
        }
        let ppp = core.ctx().pixels_per_point();
        assert_eq!(ppp, 1.0, "Ctrl and = zoomed the wall screen to {ppp} pixels per point");
    }

    /// A PAGE DRAWN ON A WALL SCREEN MAY NOT STEER THE APP.
    ///
    /// The incident (v0.1322.0 and v0.1322.1; the operator: "I tried to log
    /// into the game but instead of loading the game world it threw me into the
    /// profile page. I can't seem to get into game"). The redesigned home put a
    /// standing mirror in the bedroom, and its screen declares
    /// `source: "profile"`. Screens draw through `gui::dispatch::draw_tool_page`
    /// against the VERY SAME `GuiState` the main UI uses, and `profile::draw`
    /// (the `Profile` alias then) wrote `active_page = GuiPage::Real` as its way of
    /// aliasing itself onto the Real page (since 2026-11-27 the one Profile page,
    /// `profile_page::draw`). So the moment the world drew, the mirror navigated the whole
    /// application out of the world and onto the Profile page. Play was unusable
    /// for two releases, and nothing in the build said a word: the page rendered
    /// correctly, the world loaded correctly, and the only symptom was that the
    /// game would not start.
    ///
    /// This walks the SHIPPED home rather than a hand-written list, so a screen
    /// anyone adds later is covered without anyone remembering this test exists.
    ///
    /// PROVEN RED: put `state.active_page = GuiPage::Profile;` at the top of
    /// `pages::profile_page::draw` and this fails, naming the Profile screen. Since
    /// 2026-11-21 the standing mirror is a real mirror (docs/design/mirrors.md)
    /// and the Profile page has its own wall screen beside it, `profile_screen_1`,
    /// which is now the screen this test names.
    #[test]
    fn no_page_drawn_on_a_wall_screen_changes_the_app_page() {
        let home = humanity_systems::grow_machines::load_home(std::path::Path::new(
            "data/machines/home.ron",
        ))
        .expect("the shipped home loads");

        // Every screen the home declares, paired with the id that will name it
        // in a failure: the catalog's default source, and each instance's
        // override of it.
        let mut sources: Vec<(String, String)> = Vec::new();
        for (id, def) in home.catalog.iter() {
            if let Some(s) = def.screen.as_ref() {
                sources.push((id.clone(), s.source.clone()));
            }
        }
        for inst in home.instances.iter() {
            if let Some(src) = inst.screen_source.as_ref() {
                sources.push((inst.id.clone(), src.clone()));
            }
        }

        let mut theme = load_theme();
        let mut checked: Vec<String> = Vec::new();
        for (owner, src) in sources {
            let page = match ScreenSource::parse(&src) {
                ScreenSource::Page(p) => p,
                // A stream, a camera, a clip, the web reader: drawn by a
                // provider, not by the page dispatch, so not this test's ground.
                _ => continue,
            };
            let mut state = inventory_state();
            // GuiPage::None is the value that means "the player is in the world",
            // which is exactly when wall screens draw.
            state.shell.active_page = GuiPage::None;
            let mut core = ScreenCore::new_headless(&owner, &src, 640, 480, &theme);
            // The same number of runs the real frame path does.
            for _ in 0..core.runs_this_frame() {
                core.run(&mut theme, &mut state);
            }
            assert_eq!(
                state.shell.active_page,
                GuiPage::None,
                "the {owner} screen (source {src:?}, page {page:?}) navigated the app \
                 while merely drawing itself. A page drawn on a wall must not write \
                 active_page: the player is standing in the world looking at it."
            );
            checked.push(owner);
        }

        // A gate that checks nothing passes, so say out loud what was covered.
        assert!(
            checked.len() >= 8,
            "only {} page screens found in the shipped home ({checked:?}); this test \
             would be passing by checking almost nothing",
            checked.len()
        );
        assert!(
            checked.iter().any(|id| id == "profile_screen_1"),
            "the bedroom's Profile screen (the standing mirror's page until 2026-11-21) is \
             the screen this test exists for, and it was not among the ones checked: {checked:?}"
        );
    }

    /// What `text` the surface painted on its settled run, if any (the dev IPC's `find`).
    fn painted_text(core: &mut ScreenCore, theme: &mut Theme, state: &mut GuiState, text: &str) -> Option<FoundText> {
        core.run(theme, state);
        core.find_text(text);
        core.run(theme, state);
        core.take_found_text().flatten()
    }

    /// THE BEDROOM'S PROFILE SCREEN SHOWS THE PART OF PROFILE LAST CHOSEN (2026-11-28). Since the
    /// rename of 2026-11-27 the wall screen by the mirror (`profile_screen_1`, source "profile")
    /// draws the one Profile page against the app's own GuiState, so it follows
    /// `active_profile_section`: the part the main screen last chose is the part the wall shows,
    /// and a tap on the wall's own list of parts chooses for the main page too. One choice, not two
    /// (the old alias forced a part of its own). This pins that: the body's part, then the Skills
    /// part, then a tap on Skills on the wall moving the app's choice.
    ///
    /// Seen red 2026-11-28 with profile_page::draw made to force its part
    /// (`state.active_profile_section = "body".into()` at its top): "the wall left the body part".
    #[test]
    fn the_profile_wall_screen_follows_the_profile_part() {
        let mut theme = load_theme();
        let mut state = inventory_state();
        state.shell.active_page = GuiPage::None;
        let (w, h) = (1280u32, 720u32);
        let mut core = ScreenCore::new_headless("profile_screen_1", "profile", w, h, &theme);

        state.profile.active_profile_section = "body".into();
        assert!(painted_text(&mut core, &mut theme, &mut state, "Clothing Measurements").is_some(), "the wall shows the body part the app last chose");

        // Interests (Skills until 2026-12-20, when the skill sheet moved to Avatar).
        state.profile.active_profile_section = "interests".into();
        assert!(painted_text(&mut core, &mut theme, &mut state, "Clothing Measurements").is_none(), "the wall left the body part");
        let interests = painted_text(&mut core, &mut theme, &mut state, "Interests").expect("the Interests title or its row");
        assert!(interests.matches >= 2, "the wall shows the Interests part the app last chose (its row and its title): {} match", interests.matches);

        // A tap on the wall's Interests row, from the body's part: the app's own choice moves with it.
        state.profile.active_profile_section = "body".into();
        let row = painted_text(&mut core, &mut theme, &mut state, "Interests").expect("the Interests row in the wall's list");
        let uv = (row.rect.center().x / w as f32, row.rect.center().y / h as f32);
        core.button(uv, true);
        core.run(&mut theme, &mut state);
        core.button(uv, false);
        core.run(&mut theme, &mut state);
        assert_eq!(state.profile.active_profile_section, "interests", "a tap on the wall's Interests chooses Interests for the app too");
        assert_eq!(state.shell.active_page, GuiPage::None, "and the app stays in the world");
    }

    /// BUG-136, THE TILE ITSELF: the Avatar page's Weight tile draws the
    /// inventory system's limit (`GuiState.world.carry`), with the worn pack's
    /// bonus and the gravity where the player stands, and the line under the
    /// tiles says where the limit comes from. The original bug lived in
    /// exactly this wiring: the page kept its own fixed 50 kg while the
    /// system knew better. Seen red with the tile put back on a fixed 50 kg:
    /// "assertion `left == right` failed: the tile shows the pack's limit;
    /// left: None, right: Some(\"62.0 / 75.0 kg\")" (it drew 62.0 / 50.0 kg).
    #[test]
    fn the_weight_tile_draws_the_systems_limit_and_why() {
        use humanity_systems::encumbrance::{evaluate, CarryInput, CarryMode, ONE_G_M_S2};
        let mut theme = load_theme();
        let mut state = inventory_state();
        let mut core = ScreenCore::new_headless("test_screen", "avatar", 1280, 1700, &theme);
        crate::gui::pages::inventory::test_clear_recorded_rects();
        let pack = CarryInput { carried_kg: 62.0, capacity_kg: 50.0, bonus_kg: 25.0, ..CarryInput::default() };
        let mut find = |state: &mut GuiState, text: &str| {
            core.run(&mut theme, state);
            core.find_text(text);
            core.run(&mut theme, state);
            core.take_found_text().flatten().map(|f| f.text)
        };
        // 1 g with a large backpack: 50 + 25 kg.
        state.world.carry = evaluate(pack, ONE_G_M_S2, CarryMode::Forgiving);
        assert_eq!(find(&mut state, "62.0 / 75.0 kg").as_deref(), Some("62.0 / 75.0 kg"), "the tile shows the pack's limit");
        let note = find(&mut state, "plus 25 kg from what you wear").expect("the note says where the limit comes from");
        assert!(note.contains("You can carry 75 kg comfortably at 1 g"), "{note}");
        // The Moon: the same pack carries 9.81 / 1.62 times as much.
        state.world.carry = evaluate(pack, 1.62, CarryMode::Forgiving);
        assert_eq!(find(&mut state, "62.0 / 454.2 kg").as_deref(), Some("62.0 / 454.2 kg"), "the limit follows gravity");
        // Realistic and over the limit at 1 g: the note says why you are slow.
        state.world.carry = evaluate(CarryInput { carried_kg: 90.0, ..pack }, ONE_G_M_S2, CarryMode::Realistic);
        let why = find(&mut state, "Overloaded by 15.0 kg").expect("the note says the player is overloaded");
        assert!(why.contains("walk at 80% speed and cannot jump"), "{why}");
        crate::gui::pages::inventory::test_clear_recorded_rects();
    }
}
