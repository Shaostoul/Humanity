//! THE ATTACK ALERT (BUG-569, 2026-12-20): what the screen does when you are hit while a page is
//! open, and when Settings > Animations' "Test attack pulse for 3s" is pressed. The operator, that
//! day: "On the settings page we have the attack indicator test pulse but, when I click it nothing
//! happens. Can we have it flash the vignette red and the lines/edges/borders of the ui elements?"
//!
//! WHAT IT DOES, for [`SECONDS`] after the last hit, on every page (never over the world, whose HUD
//! has its own signs of damage):
//!   - a glow at the screen's edges in the alert's colour ([`draw`]), fading to nothing
//!     `theme.attack_glow_depth` of the window's shorter side in, `theme.attack_glow_alpha` strong
//!     at the very edge;
//!   - every line, edge and border of the UI in the same colour: the theme's `border` token, which
//!     our own widgets outline with (`Theme::border` answers `alert_edges` while it is set), and
//!     egui's own strokes (separators, panel lines, the outlines of checkboxes, radios and egui's
//!     buttons, windows' edges), set at the start of the frame and given back when it ends
//!     ([`begin`]). The menu's separator line and its lit word already took the alert's colour
//!     (escape_menu.rs `channeling_color`, which asks [`look`]).
//! The colour follows the person's style (data/gui/theme.ron `attack_indicator_style`, picked on
//! Settings > Animations): Pulse red pulses the theme's danger token between bright and dark,
//! Pulse yellow its warning token, Flash white blinks between the strong text token and danger,
//! Solid (no motion) holds danger still, and so does every style with the Animations master switch
//! Off. None (sound only) shows nothing. Speed is `attack_indicator_speed`, and no speed takes a style
//! past [`MOST_FLASHES_A_SECOND`].
//!
//! ONE CLOCK. Until BUG-569 the test button stamped the hit with egui's clock (seconds since the
//! window opened) while the frame cleared it against the WORLD's clock (`GameTime.elapsed_seconds`,
//! game seconds since the world was made), so in any world older than the window the alert was
//! cleared on the very next frame and nothing showed. A real hit stamped and cleared on the world's
//! clock, so at a faster time speed it lasted a fraction of a second, and with the clock held still
//! it never ended. The alert is a sign for a person, so it runs on real time: [`clock`], read by
//! every writer ([`hit`]) and by the one place that ends it ([`settle`], each frame from
//! engine/frame_settles.rs).

use egui::{Color32, Context, Id, Rect, Stroke};

use crate::gui::areas::acting::ActingArea;
use crate::gui::theme::Theme;

/// How long one hit, or Settings' test button, keeps the alert up: real seconds after the last.
/// The test button's words say it ("Test attack pulse for 3s", data/i18n/en.json).
pub const SECONDS: f64 = 3.0;

/// The alert's one clock: real seconds since the app started (the module's ONE CLOCK). Never the
/// world's game clock, which runs at the time speed, stops when held, and starts from the world's
/// age.
pub fn clock() -> f64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64() + shift::get()
}

/// A hit, or the test button: the alert goes up, or stays up [`SECONDS`] longer.
pub fn hit(acting: &mut ActingArea) {
    acting.attack_pulse_active = true;
    acting.attack_pulse_last_hit_at = clock();
}

/// Ends the alert once [`SECONDS`] have passed since the last hit. Called once a frame, before
/// anything draws (engine/frame_settles.rs), so the frame that draws it and the one that ends it
/// read the same clock as the hit.
pub fn settle(acting: &mut ActingArea) {
    if acting.attack_pulse_active && clock() - acting.attack_pulse_last_hit_at > SECONDS {
        acting.attack_pulse_active = false;
    }
}

/// The fastest any style may blink or pulse, whatever `attack_indicator_speed` says. Flashing more than
/// three times in any one second can cause seizures in people with photosensitive epilepsy (the web's
/// accessibility standard, WCAG 2.3.1), and 2.5 a second never puts a fourth flash inside a second. Until
/// BUG-686, Flash white blinked 5.7 times a second at the speed the game ships with.
pub const MOST_FLASHES_A_SECOND: f32 = 2.5;

/// How the alert looks at one moment: its colour and how strong it is (the pulse's height, 0.55
/// to 1; 1 for a style that holds still or blinks).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub colour: Color32,
    pub strength: f32,
}

impl Look {
    /// The colour for a line: the alert's colour at the pulse's brightness (bright to dark).
    pub fn line(&self) -> Color32 {
        let v = self.strength.clamp(0.0, 1.0);
        let c = self.colour;
        Color32::from_rgb((c.r() as f32 * v) as u8, (c.g() as f32 * v) as u8, (c.b() as f32 * v) as u8) // theme-exempt: brightness of the alert's theme token (danger, warning, text_strong)
    }
}

/// The alert's look at `time` (any seconds clock: it only sets where the pulse is) for the
/// person's style, or None for "None (sound only)".
pub fn look(theme: &Theme, time: f32) -> Option<Look> {
    use crate::gui::theme::attack as atk;
    let style = theme.attack_indicator_style;
    if style == atk::NONE {
        return None;
    }
    let still = Look { colour: theme.danger(), strength: 1.0 };
    if !theme.animations_enabled {
        // The master switch's Off: "attack pulses become a solid danger color".
        return Some(still);
    }
    let speed = theme.attack_indicator_speed.max(0.0);
    // How far a style turns in a second, held to the safe number of flashes.
    let turn = |at_speed_1: f32| (at_speed_1 * speed).min(std::f32::consts::TAU * MOST_FLASHES_A_SECOND);
    let wave = (time * turn(4.0)).sin() * 0.5 + 0.5;
    Some(match style {
        atk::PULSE_RED => Look { colour: theme.danger(), strength: 0.55 + 0.45 * wave },
        atk::PULSE_YELLOW => Look { colour: theme.warning(), strength: 0.55 + 0.45 * wave },
        // A blink about twice a second at speed 1.
        atk::FLASH_WHITE => Look { colour: if (time * turn(12.0)).sin() > 0.0 { theme.text_strong() } else { theme.danger() }, strength: 1.0 },
        // Solid (no motion), and a style this build does not know.
        _ => still,
    })
}

/// The alert's look this frame, if it is up on a page: None in the world (`on_page` false), with
/// None (sound only), or with no hit in the last [`SECONDS`].
pub fn now(theme: &Theme, acting: &ActingArea, on_page: bool) -> Option<Look> {
    if !on_page || !acting.attack_pulse_active {
        return None;
    }
    look(theme, clock() as f32)
}

/// egui's own strokes the alert takes over: separators, panel lines and group frames
/// (`noninteractive`), the outlines of checkboxes, radios and egui's buttons at rest (`inactive`),
/// and windows' edges.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Strokes {
    noninteractive: Stroke,
    inactive: Stroke,
    window: Stroke,
}

impl Strokes {
    fn read(v: &egui::Visuals) -> Self {
        Self { noninteractive: v.widgets.noninteractive.bg_stroke, inactive: v.widgets.inactive.bg_stroke, window: v.window_stroke }
    }

    fn write(self, v: &mut egui::Visuals) {
        v.widgets.noninteractive.bg_stroke = self.noninteractive;
        v.widgets.inactive.bg_stroke = self.inactive;
        v.window_stroke = self.window;
    }

    /// The same strokes, each in `c`, at least a point wide so a hairline still shows.
    fn in_colour(self, c: Color32) -> Self {
        let s = |k: Stroke| Stroke::new(k.width.max(1.0), c);
        Self { noninteractive: s(self.noninteractive), inactive: s(self.inactive), window: s(self.window) }
    }
}

/// Where [`begin`] keeps egui's strokes as they were before the alert, and as it set them.
fn held_id() -> Id {
    Id::unique("attack_alert.strokes")
}

/// The start of a frame: while the alert is up (`look`), egui's strokes in its line colour; the
/// frame after it ends, the strokes as they were. Call first in the frame's pass, before any panel
/// is laid out, so every widget of the frame takes it. A theme applied while the alert is up
/// (Settings' editor, a reload) is taken as the strokes to give back.
pub fn begin(ctx: &Context, look: Option<Look>) {
    let held = ctx.data(|d| d.get_temp::<(Strokes, Strokes)>(held_id()));
    let current = Strokes::read(&ctx.global_style().visuals);
    match (look, held) {
        (Some(l), held) => {
            let resting = match held {
                Some((resting, set)) if set == current => resting,
                _ => current,
            };
            let set = resting.in_colour(l.line());
            ctx.global_style_mut(|s| set.write(&mut s.visuals));
            ctx.data_mut(|d| d.insert_temp(held_id(), (resting, set)));
        }
        (None, Some((resting, set))) => {
            // Given back only if nothing else replaced them meanwhile.
            if set == current {
                ctx.global_style_mut(|s| resting.write(&mut s.visuals));
            }
            ctx.data_mut(|d| d.remove::<(Strokes, Strokes)>(held_id()));
        }
        (None, None) => {}
    }
}

/// The glow at the screen's edges, while the alert is up, on the urgent layer (gui/layers.rs: over
/// every page and popup, under tooltips; painted, so it takes no click). Asks for the next frame
/// while up, so a phone, which draws only when something changes (engine/redraw.rs), keeps
/// drawing until [`settle`] ends it.
pub fn draw(ctx: &Context, theme: &Theme, look: Option<Look>) {
    let Some(l) = look else {
        return;
    };
    ctx.request_repaint();
    let screen = ctx.content_rect();
    let depth = screen.width().min(screen.height()) * theme.attack_glow_depth.clamp(0.0, 0.5);
    let alpha = theme.attack_glow_alpha.clamp(0.0, 1.0) * l.strength.clamp(0.0, 1.0);
    let mesh = glow_mesh(screen, l.colour, alpha, depth);
    if mesh.is_empty() {
        return;
    }
    let painter = crate::gui::layers::painter(ctx, Id::unique("attack_alert.glow"), crate::gui::layers::Layer::Urgent);
    painter.add(egui::Shape::mesh(mesh));
}

/// The glow's mesh: `c` at `alpha` along `screen`'s four edges, fading to nothing `depth` points
/// in. Four strips meeting on the diagonals, eight points in all.
pub(crate) fn glow_mesh(screen: Rect, c: Color32, alpha: f32, depth: f32) -> egui::Mesh {
    let mut m = egui::Mesh::default();
    if alpha <= 0.0 || depth <= 0.0 || screen.width() <= 0.0 || screen.height() <= 0.0 {
        return m;
    }
    let inner = screen.shrink(depth.min(screen.width() / 2.0).min(screen.height() / 2.0));
    let edge = c.gamma_multiply(alpha);
    let outer = [screen.left_top(), screen.right_top(), screen.right_bottom(), screen.left_bottom()];
    let inside = [inner.left_top(), inner.right_top(), inner.right_bottom(), inner.left_bottom()];
    for p in outer {
        m.colored_vertex(p, edge);
    }
    for p in inside {
        m.colored_vertex(p, Color32::TRANSPARENT);
    }
    // Strip k runs from outer corner k to k+1, and in from inner k+1 to k.
    for k in 0..4u32 {
        let n = (k + 1) % 4;
        m.add_triangle(k, n, 4 + n);
        m.add_triangle(k, 4 + n, 4 + k);
    }
    m
}

/// A test's hand on [`clock`]: seconds added to it on this thread only, so a test can step past
/// [`SECONDS`] without waiting, and tests running at once never move each other's clock.
mod shift {
    #[cfg(test)]
    thread_local! {
        static SHIFT: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
    }

    #[cfg(test)]
    pub(super) fn get() -> f64 {
        SHIFT.with(|s| s.get())
    }

    #[cfg(not(test))]
    pub(super) fn get() -> f64 {
        0.0
    }

    #[cfg(test)]
    pub(crate) fn by(seconds: f64) {
        SHIFT.with(|s| s.set(s.get() + seconds));
    }
}

#[cfg(test)]
pub(crate) use shift::by as shift_clock;

#[cfg(test)]
#[path = "attack_alert_tests.rs"]
mod tests;
