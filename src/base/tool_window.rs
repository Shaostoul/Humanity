//! A tool window: one page of the app in a window of its own, drawn by the base service
//! (docs/design/base-service.md, sections 2 and 8; rung 0, 2026-12-15: the Chat window).
//!
//! ONE PAGE, ONE PIECE OF CODE (rule 6): the window draws the very function the app draws
//! (`gui::pages::chat::draw`), with the person's settings and theme, never a copy of the page.
//!
//! ONLY WHAT A PAGE NEEDS. The pages' GPU alone (renderer/pages_gpu.rs: the device and the window's
//! surface, no world renderer, no bakes), egui, the fonts, and a `GuiState` filled from the person's
//! settings. Drawn when something changes, the way the phone draws (engine/redraw.rs): on input, on
//! a resize, or when the page asks for a repaint after a delay (a blinking cursor); otherwise the
//! window costs nothing between events.
//!
//! THE DEVICE. The window opens the device with itself (`Renderer::native_pages_gpu`); closing the
//! window drops it, so a base service with no window holds no GPU memory at all. A second page's
//! window (rung 2) takes its surface from the same instance and device
//! (`renderer::surface::kept_instance`), so the tool windows share one device.
//!
//! SETTINGS (rung 1 piece 1b): a setting changed here (the Font Size, a choice on the page) is saved
//! through the settings store, which hands it to the base service's one writer (settings.rs); a
//! change the game or another window made comes back through [`ToolWindow::take_settings`].
//!
//! THE KEY (rung 1 piece 1c). A window gets a copy of the identity the base service holds (or none
//! while it is locked), never opening the key store itself (`AppConfig::apply_held`); a lock takes the
//! copy away ([`ToolWindow::lock`]). The app's own unlock forms are drawn over any page that asks for
//! them (the Chat page's Unlock), and the unlock window ([`unlock::UNLOCK_PAGE`]) is a window of those
//! forms alone, which closes once its form has ended; a key a window unlocked is held by the base
//! service for every window (src/base/mod.rs, `after_window`).
//!
//! THE CONNECTIONS (rung 1 piece 1d, 2026-12-15). While the base service keeps the person's servers
//! connected (links.rs), the Chat window draws THAT page state, lent to it for each event and frame
//! ([`ToolWindow::on_window_event`]'s `shared`): one owner, so a message the base service took is on
//! the page at once and a click on its notice opens its conversation here. While they do not run (a
//! game holds them, or the identity is locked) the window draws its own state, which never dials: a
//! socket opened on it would be read by nobody and stand beside the game's (the Connect button says
//! why instead, [`ELSEWHERE`]).
//!
//! THE IDENTITY WINDOW (piece 1f step 2, 2026-12-16). On a desktop the identity's own pages are this
//! window's, never the game's (gui/base_identity.rs): the recovery phrase, making, restoring, replacing
//! and linking an identity, how it unlocks and recovery through trusted people, drawn by the very
//! functions Settings > Account draws on a phone. It reads the person's message store and pinned keys
//! for the recovery section, never writing them, and a lock drops them with the key (unlock.rs
//! `lock_state`). Its identity actions write identity.json, and the base service tells the game.
//!
//! THE BUGS WINDOW (piece 1e, 2026-12-15). After the game stopped unexpectedly twice in a row the
//! tray's Report this crash opens the Bugs page here ([`BUGS_PAGE`]), with its Send my log panel open
//! (`gui::pages::bugs::ready_for_crash`), since the game that keeps failing is no place to report it.
//! It shares the connections as the Chat window does, so its Send to... can reach a conversation. The
//! other pages come with rung 2's `light` flag.

use super::unlock;
use crate::gui::theme::{load_theme, Theme};
use crate::gui::GuiState;
use crate::net::keys::IdentityKeys;
use crate::renderer::pages_gpu::PagesGpu;
use humanity_protocol::pipe::Show;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

/// The window's first size, in logical points: room for the chat's server rail, a channel list
/// and the messages. The person resizes it like any window.
const FIRST_SIZE: (f64, f64) = (1000.0, 720.0);

/// The unlock window's first size: its form (400 points wide, gui/widgets/passphrase_modal.rs) and
/// the margins around it.
const UNLOCK_SIZE: (f64, f64) = (480.0, 520.0);

/// The Bugs page (piece 1e: the tray's Report this crash).
pub const BUGS_PAGE: &str = "bugs";

/// The Identity window's first size: Settings > Account's identity sections at a reading width.
const IDENTITY_SIZE: (f64, f64) = (760.0, 860.0);

/// Does a window of `page` draw the connections' page state while they run (the module notes)? The
/// Chat window and the Bugs window, whose Send my log sends through a conversation.
pub fn shares_links(page: &str) -> bool {
    page == "chat" || page == BUGS_PAGE
}

/// What the Chat page says when Connect was pressed on the window's own state (the connections are
/// not running here: a game holds them, or the identity is locked).
const ELSEWHERE: &str = "base.chat_connections_elsewhere";

pub struct ToolWindow {
    /// The page it draws (`chat`).
    pub page: String,
    window: Arc<Window>,
    gpu: PagesGpu,
    ctx: egui::Context,
    egui_state: egui_winit::State,
    renderer: egui_wgpu::Renderer,
    theme: Theme,
    state: GuiState,
    /// When the page asked to be drawn again (None: only when something happens).
    repaint_at: Option<Instant>,
    /// The window has the keyboard focus (a notice on its open conversation is then on the screen).
    focused: bool,
}

impl ToolWindow {
    /// Open the window for `page` with a copy of the identity the base service holds (`keys`, `None`
    /// while locked), draw its first frame while it is still hidden (so it never shows a blank or
    /// white window), then show it as `show` says. `shared`: the base service's connections' page
    /// state, drawn in place of the window's own while they run (the module notes).
    pub fn open(event_loop: &ActiveEventLoop, page: &str, show: Show, keys: Option<IdentityKeys>, mut shared: Option<&mut GuiState>) -> Result<ToolWindow, String> {
        let t = Instant::now();
        let (title, size) = match page {
            "chat" => (humanity_core::i18n::t("base.window_chat").to_string(), FIRST_SIZE),
            BUGS_PAGE => (humanity_core::i18n::t("base.window_bugs").to_string(), FIRST_SIZE),
            crate::gui::base_identity::PAGE => (humanity_core::i18n::t("base.window_identity").to_string(), IDENTITY_SIZE),
            unlock::UNLOCK_PAGE => (humanity_core::i18n::t("base.window_unlock").to_string(), UNLOCK_SIZE),
            other => (other.to_string(), FIRST_SIZE),
        };
        let attrs = Window::default_attributes()
            .with_title(title)
            .with_inner_size(winit::dpi::LogicalSize::new(size.0, size.1))
            .with_active(show == Show::Focus)
            .with_visible(false);
        let window = Arc::new(event_loop.create_window(attrs).map_err(|e| format!("the window: {e}"))?);
        let gpu = pollster::block_on(crate::renderer::Renderer::native_pages_gpu(window.clone(), false)).map_err(|e| format!("no GPU could draw the page: {e:?}"))?;
        let ctx = egui::Context::default();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = load_theme();
        theme.apply_to_egui(&ctx);
        let egui_state = egui_winit::State::new(ctx.clone(), ctx.viewport_id(), &window, None, None, None);
        let mut renderer = egui_wgpu::Renderer::new(&gpu.device, gpu.config.format, egui_wgpu::RendererOptions { msaa_samples: 1, dithering: false, ..Default::default() }); // display-format: a tool window has no scene target; egui draws straight to the window
        // The 3D model viewer draws through a paint callback (a model attached in chat), as in the app.
        renderer.callback_resources.insert(crate::gui::model_view::gpu::Gpu::new(&gpu.device, &gpu.queue, gpu.config.format)); // display-format: the model view draws inside egui's pass on the window
        let mut state = GuiState::default();
        // Its settings saves name this window, so the base service passes them to every other
        // program and window but this one (piece 1b; src/base/settings.rs).
        state.prefs.settings_known.origin = u64::from(window.id());
        crate::config::AppConfig::load().apply_held(&mut state, keys);
        // The unlock window is its form alone, asking the way the person chose (unlock.rs).
        if page == unlock::UNLOCK_PAGE {
            state.identity.passphrase_mode = unlock::form(&state).ok_or("there is no identity on this computer to unlock")?;
            state.identity.passphrase_needed = true;
        }
        // The protected setup, from its own file, as the game's start reads it (engine_boot.rs): the
        // chat page keeps to its lock, and a save from this window can never carry it as off.
        state.chat.protected.setup = crate::config::AppConfig::load_protected_setup();
        // The Identity window offers a kept identity back while this computer has none, as the game's
        // start did before the identity's pages moved here (widgets/identity_restore.rs).
        if page == crate::gui::base_identity::PAGE {
            crate::gui::widgets::identity_restore::on_start(&mut state);
        }
        // The Bugs page's lists, which the game's start loads (piece 1e: Report this crash opens it).
        if page == BUGS_PAGE {
            match shared.as_deref_mut() {
                Some(s) => crate::gui::pages::bugs::load_lists(s),
                None => crate::gui::pages::bugs::load_lists(&mut state),
            }
        }
        let mut w = ToolWindow { page: page.to_string(), window, gpu, ctx, egui_state, renderer, theme, state, repaint_at: None, focused: show == Show::Focus };
        // Two frames before it shows: egui sizes its areas on the first and places them on the second.
        w.draw(shared.as_deref_mut());
        w.draw(shared);
        show_window(&w.window, show);
        log::info!("[Base] the {page} window opened in {:.0} ms ({show:?})", t.elapsed().as_secs_f64() * 1000.0);
        Ok(w)
    }

    pub fn id(&self) -> WindowId {
        self.window.id()
    }

    /// What this window's settings saves are named by (`SettingsKnown::origin`).
    pub fn origin(&self) -> u64 {
        u64::from(self.window.id())
    }

    /// This window's copy of the key, if it has one.
    pub fn keys(&self) -> Option<&IdentityKeys> {
        self.state.identity.identity_keys.as_ref()
    }

    /// Take the key the base service now holds (unlocked elsewhere), as the app takes an unlocked key.
    pub fn take_keys(&mut self, keys: IdentityKeys) {
        self.state.identity.identity_keys = Some(keys);
        self.state.apply_pq_identity();
        // A form still asking to unlock has nothing left to ask: it ends (the unlock window then
        // closes), with what was typed into it wiped.
        if self.state.identity.passphrase_needed && matches!(self.state.identity.passphrase_mode, crate::gui::PassphraseMode::Unlock | crate::gui::PassphraseMode::PinUnlock) {
            self.state.identity.passphrase_needed = false;
            humanity_core::platform::key_wrap::wipe_string(&mut self.state.identity.passphrase_input);
            humanity_core::platform::key_wrap::wipe_string(&mut self.state.identity.pin_input);
        }
        self.window.request_redraw();
    }

    /// The base service locked: this window's copy of the key goes.
    pub fn lock(&mut self) {
        unlock::lock_state(&mut self.state);
        self.window.request_redraw();
    }

    /// The window's own page state (drawn while the connections do not run).
    pub fn state(&self) -> &GuiState {
        &self.state
    }

    /// An unlock window whose form has ended (the identity unlocked, or the person chose to go on
    /// without it): the window is done.
    pub fn finished(&self) -> bool {
        self.page == unlock::UNLOCK_PAGE && !self.state.identity.passphrase_needed
    }

    /// Take a settings change another program or window made (piece 1b), and draw it.
    pub fn take_settings(&mut self, patch: &serde_json::Value) {
        crate::config::take_settings(&mut self.state, patch);
        // A tool window has no frame tail to apply settings: what it draws reads them each frame.
        self.state.prefs.settings_dirty = false;
        self.window.request_redraw();
    }

    /// Asked to open again while open: show it as asked (a person's request brings it forward).
    pub fn bring_forward(&self, show: Show) {
        if show == Show::Focus {
            self.window.set_minimized(false);
            self.window.focus_window();
        }
    }

    /// The window has the keyboard focus.
    pub fn focused(&self) -> bool {
        self.focused
    }

    /// Ask for a frame: what it draws changed (the connections took a message, or opened or closed).
    pub fn request_redraw(&self) {
        self.window.request_redraw();
    }

    /// When this window wants its next frame without any event (None: it does not).
    pub fn repaint_at(&self) -> Option<Instant> {
        self.repaint_at
    }

    /// Ask for the frame the page scheduled, once its time has come.
    pub fn request_redraw_if_due(&self) {
        if self.repaint_at.is_some_and(|at| at <= Instant::now()) {
            self.window.request_redraw();
        }
    }

    /// One of the window's events; `shared` is the connections' page state while they run.
    pub fn on_window_event(&mut self, event: WindowEvent, shared: Option<&mut GuiState>) {
        match &event {
            WindowEvent::RedrawRequested => {
                self.draw(shared);
                return;
            }
            WindowEvent::Resized(size) => self.gpu.resize(size.width.max(1), size.height.max(1)),
            WindowEvent::Focused(f) => self.focused = *f,
            _ => {}
        }
        if self.egui_state.on_window_event(&self.window, &event).repaint {
            self.window.request_redraw();
        }
    }

    /// One frame: the page laid out by egui, painted on the surface, and the next repaint noted. It
    /// draws `shared` (the connections' page state) when given, else the window's own.
    fn draw(&mut self, shared: Option<&mut GuiState>) {
        self.gpu.apply_pending_surface_config();
        let own = shared.is_none();
        let state = match shared {
            Some(s) => s,
            None => &mut self.state,
        };
        let mut input = self.egui_state.take_egui_input(&self.window);
        // The person's Font Size, as the app applies it before every pass.
        if crate::gui::font_size::before_frame(&self.ctx, &mut input, &mut state.prefs.settings.font_size, &state.prefs.keybinds) {
            state.prefs.settings_dirty = true;
        }
        let page = self.page.clone();
        let theme = &self.theme;
        let mut output = self.ctx.run_pass(input, |ctx| {
            if page == "chat" {
                crate::gui::pages::chat::draw(ctx, theme, state);
            } else if page == BUGS_PAGE {
                crate::gui::pages::bugs::draw(ctx, theme, state);
            } else if page == crate::gui::base_identity::PAGE {
                crate::gui::base_identity::draw_window(ctx, theme, state);
            } else if page == unlock::UNLOCK_PAGE {
                // The unlock window: the theme's page behind the form, as the app shows it over a page.
                ctx.root_ui(|root| egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_primary())).show(root, |_| {}));
            }
            // The app's own unlock forms, over the page that asked for them (frame_ui_run.rs draws them
            // the same way in the app).
            if state.identity.passphrase_needed {
                crate::gui::widgets::passphrase_modal::draw(ctx, theme, state);
            }
            // The protected setup's PIN, asked before the recovery phrase or a device-link code is
            // shown while that setup is on (step G), as the app draws it.
            crate::gui::pages::safety_protected::draw_pin_prompt(ctx, theme, state);
        });
        self.egui_state.handle_platform_output(&self.window, output.platform_output);
        // A setting changed in this window goes to the one writer (piece 1b), which writes it and
        // passes it on to the game and the other windows; the store sends only what changed.
        if std::mem::take(&mut state.prefs.settings_dirty) {
            state.save_settings_soon();
        }
        // The window's own state never keeps a connection (the module notes): one the page opened
        // (its Connect) is let go at once, and the page says where the connections are.
        if own && state.chat.ws_client.take().is_some() {
            log::info!("[Base] the {} window's Connect: the connections run only in the base service's own (a game holds them now, or the identity is locked)", self.page);
            state.chat.ws_status = humanity_core::i18n::t(ELSEWHERE).to_string();
            self.window.request_redraw();
        }
        self.repaint_at = output.viewport_output.get(&egui::ViewportId::ROOT).and_then(|v| {
            let delay = v.repaint_delay;
            (delay != Duration::MAX).then(|| Instant::now() + delay)
        });

        let jobs = self.ctx.tessellate(output.shapes, output.pixels_per_point);
        // Taken, not borrowed: since egui 0.36 a debug build checks that no frame's texture changes
        // are dropped unapplied.
        for (id, deltas) in output.textures_delta.set.drain() {
            deltas.iter().for_each(|delta| self.renderer.update_texture(&self.gpu.device, &self.gpu.queue, id, delta));
        }
        let screen = egui_wgpu::ScreenDescriptor { size_in_pixels: [self.gpu.config.width, self.gpu.config.height], pixels_per_point: output.pixels_per_point };
        // The theme's page colour, in the linear light the sRGB surface expects (egui's Rgba converts).
        let clear = egui::Rgba::from(self.theme.bg_primary());
        let clear = wgpu::Color { r: clear.r() as f64, g: clear.g() as f64, b: clear.b() as f64, a: 1.0 };
        match self.gpu.acquire_surface_cleared(clear) {
            Ok((frame, view)) => {
                let mut encoder = self.gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("tool window egui") });
                let extra = self.renderer.update_buffers(&self.gpu.device, &self.gpu.queue, &mut encoder, &jobs, &screen);
                {
                    let mut pass = encoder
                        .begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: Some("tool window egui pass"),
                            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                view: &view,
                                depth_slice: None,
                                resolve_target: None,
                                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                            })],
                            ..Default::default()
                        })
                        .forget_lifetime();
                    self.renderer.render(&mut pass, &jobs, &screen);
                }
                self.gpu.queue.submit(extra.into_iter().chain(std::iter::once(encoder.finish())));
                self.gpu.queue.present(frame); // wgpu 30: the queue presents
            }
            // Lost or outdated (a resize or a minimise in between): the next event draws again.
            Err(e) => log::debug!("[Base] the {} window skipped a frame: {e:?}", self.page),
        }
        for id in output.textures_delta.free.drain() {
            self.renderer.free_texture(&id);
        }
    }
}

/// Show a window the way the asker said (`Show`'s notes). Behind and Hidden never activate it.
fn show_window(window: &Window, show: Show) {
    match show {
        Show::Focus => window.set_visible(true),
        Show::Behind => platform::show_behind(window, false),
        Show::Hidden => platform::show_behind(window, true),
    }
}

#[cfg(windows)]
mod platform {
    //! Showing without activating, as the app's own background boots do (engine/launch_focus.rs,
    //! engine/rig_window.rs): winit's `set_visible` always activates on Windows, so the window is shown
    //! with SW_SHOWNOACTIVATE at the bottom of the Z order; a hidden one is first cloaked from the
    //! screen by the compositor and given a tool window's style (no taskbar button, not in Alt+Tab),
    //! and is still drawn. The base service may not use the engine's copies (the crate plan), so
    //! these few calls are its own; rung 1 moves the shared ones to one home both programs use.
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use winit::window::Window;

    const SW_SHOWNOACTIVATE: i32 = 4;
    const HWND_BOTTOM: isize = 1;
    const SWP_NOSIZE: u32 = 0x1;
    const SWP_NOMOVE: u32 = 0x2;
    const SWP_NOACTIVATE: u32 = 0x10;
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TOOLWINDOW: u32 = 0x80;
    const WS_EX_APPWINDOW: u32 = 0x40000;
    const DWMWA_CLOAK: u32 = 13;

    #[link(name = "user32")]
    extern "system" {
        fn ShowWindow(hwnd: isize, cmd: i32) -> i32;
        fn SetWindowPos(hwnd: isize, after: isize, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
        fn GetWindowLongW(hwnd: isize, index: i32) -> i32;
        fn SetWindowLongW(hwnd: isize, index: i32, value: i32) -> i32;
    }
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, attribute: u32, value: *const core::ffi::c_void, size: u32) -> i32;
    }

    pub fn show_behind(window: &Window, hide: bool) {
        let Ok(handle) = window.window_handle() else {
            log::warn!("[Base] no window handle: the window is shown the ordinary way");
            return window.set_visible(true);
        };
        let RawWindowHandle::Win32(h) = handle.as_raw() else {
            return window.set_visible(true);
        };
        let hwnd = h.hwnd.get();
        unsafe {
            if hide {
                let on: i32 = 1;
                let hr = DwmSetWindowAttribute(hwnd, DWMWA_CLOAK, &on as *const i32 as *const core::ffi::c_void, 4);
                if hr < 0 {
                    log::warn!("[Base] the compositor refused the cloak (HRESULT 0x{:08X}): the window will show behind the others", hr as u32);
                }
                let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
                SetWindowLongW(hwnd, GWL_EXSTYLE, ((ex | WS_EX_TOOLWINDOW) & !WS_EX_APPWINDOW) as i32);
            }
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            SetWindowPos(hwnd, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE);
        }
    }
}

#[cfg(not(windows))]
mod platform {
    //! Elsewhere winit has no "show without activating"; the window is shown the ordinary way, and a
    //! hidden one is minimised as it shows. (The Linux laptop's rigs: docs/ai/linux-dev-box.md.)
    use winit::window::Window;

    pub fn show_behind(window: &Window, hide: bool) {
        window.set_visible(true);
        if hide {
            window.set_minimized(true);
        }
    }
}
