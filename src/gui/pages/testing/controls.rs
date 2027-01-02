//! Testing > Controls (2027-01-01, docs/design/ui-system.md, "Lively controls"): every lively control side by side,
//! at work on something harmless, so that they can be judged in one look and tried by hand. What is set here is
//! kept by nobody. The website's twin is /widgets.

use egui::{Color32, Painter, Rect, RichText, Vec2};
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets::before_after::{self, Side};
use crate::gui::widgets::dial::{self, Look as DialLook};
use crate::gui::widgets::hint::with_hint;
use crate::gui::widgets::lively::Picture;
use crate::gui::widgets::look_field::{self, Look as LookRound};
use crate::gui::widgets::marked_slider::{self, Look, Mark};
use crate::gui::widgets::picture_cards::{self, Card};
use crate::gui::widgets::setting_preview::{self, Ask};
use crate::gui::widgets::swatches::{self, Swatch};
use crate::gui::widgets::view_toggle::{self, Choice};
use crate::gui::widgets::{lively, ring, shelf, sound_meter, touches, Button};
use crate::gui::GuiState;

/// What the samples stand at, in the context's memory.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Set {
    tried: usize,
    place: usize,
    edge: usize,
    scale: f32,
    loud: f32,
    hour: f32,
    color: [f32; 3],
    size: usize,
    done: u32,
    coins: f32,
    /// When the sample sound was pressed, in the context's seconds.
    sound_at: f64,
}

impl Default for Set {
    fn default() -> Self {
        Set { tried: 0, place: 0, edge: 1, scale: 100.0, loud: 70.0, hour: 9.5, color: COLORS[2].1, size: 1, done: 3, coins: 1250.0, sound_at: f64::NEG_INFINITY }
    }
}

/// The colours to press: the key of each one's name, and its amounts of light.
const COLORS: [(&str, [f32; 3]); 7] = [
    ("lively.color_red", [0.60, 0.03, 0.03]),
    ("lively.color_orange", [0.84, 0.26, 0.02]),
    ("lively.color_gold", [0.84, 0.56, 0.05]),
    ("lively.color_green", [0.05, 0.42, 0.10]),
    ("lively.color_blue", [0.03, 0.20, 0.75]),
    ("lively.color_violet", [0.25, 0.06, 0.60]),
    ("lively.color_white", [0.90, 0.90, 0.90]),
];

/// A thing to try out: the key of its name, and its settings at their simplest and their fullest.
type Tried = (&'static str, Vec<(&'static str, [serde_json::Value; 2])>);

fn tried() -> [Tried; 6] {
    [
        ("lively.preview_shadows", vec![("sun_shadows", [false.into(), true.into()]), ("local_shadows", ["off".into(), "full".into()])]),
        ("lively.preview_water", vec![("clear_water", ["off".into(), "full".into()]), ("real_waves", [false.into(), true.into()])]),
        ("lively.preview_plants", vec![("grass_density", [0.0.into(), 1.0.into()]), ("grass_far_m", [20.0.into(), 80.0.into()])]),
        ("lively.preview_edges", vec![("anti_aliasing", ["off".into(), "temporal".into()])]),
        ("lively.preview_far", vec![("tree_model_distance", [40.0.into(), 400.0.into()]), ("render_distance", [500.0.into(), 2000.0.into()])]),
        ("lively.preview_leaves", vec![("leaf_light", ["simplified".into(), "full".into()])]),
    ]
}

/// A setting tried out: its simplest and its fullest, whichever it is not now, drawn in the world you stand in.
fn try_out(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, which: &mut usize) {
    let all = tried();
    let names = all.each_ref().map(|(word, _)| Choice { word: humanity_core::i18n::t_dyn(word), hint: "lively.preview_choose_hint", picture: view_toggle::Picture::None });
    view_toggle::show_choices(ui, theme, "testing_tried", &names, which);
    ui.add_space(theme.spacing_sm);
    let (_, ways) = &all[(*which).min(all.len() - 1)];
    let fullest = ways.iter().all(|(key, [_, most])| setting_preview::value_of(&state.prefs.settings, key) == *most);
    let change: Vec<_> = ways.iter().map(|(key, [least, most])| (*key, if fullest { least.clone() } else { most.clone() })).collect();
    let other = if fullest { t("lively.preview_least") } else { t("lively.preview_most") };
    setting_preview::show(ui, theme, state, 640.0, &Ask { change: &change, now: t("lively.preview_as_now"), other });
}

/// How many steps the ring's sample takes to be full.
const STEPS: u32 = 5;
/// How long the sample sound is shown, in seconds.
const SOUND_S: f64 = 4.0;

/// A made-up sound, `s` seconds after it began: four beats that die away.
fn sample_level(s: f64) -> f32 {
    if !(0.0..SOUND_S).contains(&s) {
        return 0.0;
    }
    let beat = (s % 1.0) as f32;
    (0.95 - 0.15 * s as f32) * (-2.6 * beat).exp() + 0.08 * (1.0 + (s as f32 * 9.0).sin())
}

/// What smoothing edges does, drawn large: one slanting edge in squares, each square the mean of `n` by `n` looks at it.
fn edge(painter: &Painter, rect: Rect, n: u32, light: Color32, dark: Color32) {
    const ACROSS: u32 = 24;
    let side = rect.width() / ACROSS as f32;
    let down = (rect.height() / side).ceil() as u32;
    for j in 0..down {
        for i in 0..ACROSS {
            let mut hit = 0;
            for v in 0..n {
                for u in 0..n {
                    let (x, y) = (i as f32 + (u as f32 + 0.5) / n as f32, j as f32 + (v as f32 + 0.5) / n as f32);
                    hit += u32::from(y > 11.0 - 0.38 * x && y < 15.5 - 0.38 * x);
                }
            }
            // Both corners by the same sum, so neighbours meet on the same dot of the screen and no dark line shows between them.
            let corner = |i: u32, j: u32| rect.min + Vec2::new(i as f32, j as f32) * side;
            let at = Rect::from_min_max(corner(i, j), corner(i + 1, j + 1));
            painter.rect_filled(at, 0.0, dark.lerp_to_gamma(light, hit as f32 / (n * n) as f32));
        }
    }
}

fn kept_at() -> egui::Id {
    egui::Id::unique("testing_controls")
}

/// A control's name and a line about it, over the control.
fn heading(ui: &mut egui::Ui, theme: &Theme, name: &str, about: &str) {
    shelf::section_heading(ui, theme, name, None);
    ui.label(RichText::new(about).size(theme.font_size_body).color(theme.text_secondary()));
    ui.add_space(theme.spacing_sm);
}

/// The pictures this page shows, for the picture tests, which put them in by hand.
#[cfg(test)]
pub(crate) const PICTURES: [&str; 5] = [
    "gui/pictures/settings/leaf_light/simplified.webp",
    "gui/pictures/settings/leaf_light/full.webp",
    "gui/pictures/settings/places/garden.webp",
    "gui/pictures/settings/places/street.webp",
    "gui/pictures/settings/places/square.webp",
];

pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let before = ui.ctx().data(|d| d.get_temp::<Set>(kept_at())).unwrap_or_default();
    let mut set = before;

    ui.add_space(theme.spacing_md);
    touches::heading_ground(ui, theme, "testing_ground", |ui| {
        ui.label(RichText::new(t("lively.title")).size(theme.font_size_title).color(theme.text_strong()));
        ui.label(RichText::new(t("lively.still_note")).size(theme.font_size_body).color(theme.text_secondary()));
    });

    heading(ui, theme, t("lively.preview_title"), t("lively.preview_about"));
    try_out(ui, theme, state, &mut set.tried);
    let pictures = &mut state.chat.image_cache;
    let mut picture = |path: &str| lively::shipped(pictures, &format!("gui/pictures/settings/{path}.webp"));

    heading(ui, theme, t("lively.before_after"), t("lively.before_after_about"));
    let wide = ui.available_width().min(640.0);
    let (now, then) = (t("lively.leaves_now"), t("lively.leaves_then"));
    let (left, right) = (Side { picture: picture("leaf_light/simplified"), name: now }, Side { picture: picture("leaf_light/full"), name: then });
    with_hint(ui, "lively.before_after_hint", |ui| before_after::show_kept(ui, theme, "testing_leaves", Vec2::new(wide, (wide * 9.0 / 16.0).round()), &left, &right));

    heading(ui, theme, t("lively.cards"), t("lively.cards_about"));
    let cards = [
        Card { picture: picture("places/garden"), name: t("lively.place_garden"), note: t("lively.place_garden_note"), tag: "", cost: "" },
        Card { picture: picture("places/street"), name: t("lively.place_street"), note: t("lively.place_street_note"), tag: "", cost: "" },
        Card { picture: picture("places/square"), name: t("lively.place_square"), note: t("lively.place_square_note"), tag: "", cost: "" },
    ];
    with_hint(ui, "lively.cards_hint", |ui| picture_cards::show(ui, theme, "testing_places", 180.0, 320.0, &cards, &mut set.place));

    ui.add_space(theme.spacing_sm);
    let (light, dark) = (theme.accent(), theme.bg_primary());
    let (off, some, most) = (|p: &Painter, r: Rect| edge(p, r, 1, light, dark), |p: &Painter, r: Rect| edge(p, r, 2, light, dark), |p: &Painter, r: Rect| edge(p, r, 8, light, dark));
    let cards = [
        Card { picture: Picture::Painted(&off), name: t("lively.edge_off"), note: t("lively.edge_off_note"), tag: "1", cost: t("lively.cost_least") },
        Card { picture: Picture::Painted(&some), name: t("lively.edge_some"), note: t("lively.edge_some_note"), tag: "4", cost: t("lively.cost_some") },
        Card { picture: Picture::Painted(&most), name: t("lively.edge_most"), note: t("lively.edge_most_note"), tag: "64", cost: t("lively.cost_most") },
    ];
    with_hint(ui, "lively.cards_hint", |ui| picture_cards::show(ui, theme, "testing_edges", 180.0, 320.0, &cards, &mut set.edge));

    heading(ui, theme, t("lively.slider"), t("lively.slider_about"));
    let marks = [50.0, 75.0, 100.0, 150.0, 200.0].map(|at| (at, percent(at)));
    let marks: Vec<Mark> = marks.iter().map(|(at, name)| Mark { at: *at, name }).collect();
    let look = Look { range: 50.0..=200.0, step: 1.0, marks: &marks, best: Some(100.0), say: &percent, width: ui.available_width().min(460.0), name: t("lively.slider") };
    with_hint(ui, "lively.slider_hint", |ui| marked_slider::show(ui, theme, "testing_scale", &mut set.scale, &look));


    heading(ui, theme, t("lively.dial"), t("lively.dial_about"));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = theme.spacing_xl;
        let look = DialLook { range: 0.0..=100.0, step: 1.0, round: false, size: 150.0, say: &percent, name: t("lively.dial_loud") };
        with_hint(ui, "lively.dial_hint", |ui| dial::show(ui, theme, "testing_loud", &mut set.loud, &look));
        let look = DialLook { range: 0.0..=24.0, step: 0.25, round: true, size: 150.0, say: &clock, name: t("lively.dial_time") };
        with_hint(ui, "lively.dial_hint", |ui| dial::show(ui, theme, "testing_hour", &mut set.hour, &look));
    });

    heading(ui, theme, t("lively.field"), t("lively.field_about"));
    let s = &state.prefs.settings;
    let look = LookRound { speed: s.mouse_sensitivity, invert_y: s.invert_y, fov: s.fov, how: t("lively.field_how") };
    with_hint(ui, "lively.field_hint", |ui| look_field::show(ui, theme, "testing_field", Vec2::new(ui.available_width().min(480.0), 220.0), &look));

    heading(ui, theme, t("lively.colors"), t("lively.colors_about"));
    let colors = COLORS.map(|(key, color)| Swatch { color, name: humanity_core::i18n::t_dyn(key) });
    swatches::show(ui, theme, "testing_colors", &colors, &mut set.color);

    heading(ui, theme, t("lively.switch"), t("lively.switch_about"));
    let sizes = [("lively.size_small", "lively.size_hint"), ("lively.size_medium", "lively.size_hint"), ("lively.size_large", "lively.size_hint"), ("lively.size_best", "lively.size_hint")];
    let sizes = sizes.map(|(word, hint)| Choice { word: humanity_core::i18n::t_dyn(word), hint, picture: view_toggle::Picture::None });
    view_toggle::show_choices(ui, theme, "testing_sizes", &sizes, &mut set.size);

    heading(ui, theme, t("lively.sound"), t("lively.sound_about"));
    let now = ui.input(|i| i.time);
    ui.horizontal_wrapped(|ui| {
        let since = now - set.sound_at;
        let on = (0.0..SOUND_S).contains(&since);
        if Button::secondary(t("lively.sound_try")).hint("lively.sound_try_hint").show(ui, theme) {
            set.sound_at = now;
        }
        with_hint(ui, "lively.sound_hint", |ui| sound_meter::show(ui, theme, "testing_sound", Vec2::new(ui.available_width().min(260.0), 18.0), sample_level(since), on));
    });

    heading(ui, theme, t("lively.ring"), t("lively.ring_about"));
    ui.horizontal_wrapped(|ui| {
        let share = set.done as f32 / STEPS as f32;
        let middle = tf("lively.ring_of", &[("n", &set.done), ("of", &STEPS)]);
        let color = if set.done == STEPS { theme.success() } else { theme.accent() };
        with_hint(ui, "lively.ring_hint", |ui| ring::show(ui, theme, "testing_ring", 92.0, share, color, &middle));
        ui.add_space(theme.spacing_md);
        if Button::secondary(t("lively.ring_more")).hint("lively.ring_more_hint").show(ui, theme) {
            set.done = if set.done == STEPS { 0 } else { set.done + 1 };
        }
    });

    heading(ui, theme, t("lively.touches"), t("lively.touches_about"));
    touches::lit_card(ui, theme, "testing_card", |ui| {
        let shown = touches::counted(ui.ctx(), theme, "testing_coins", set.coins);
        ui.label(RichText::new(t("lively.counted")).size(theme.font_size_small).color(theme.text_secondary()));
        ui.label(RichText::new(tf("lively.counted_n", &[("n", &format!("{shown:.0}"))])).size(theme.font_size_title).color(theme.text_strong()));
        if Button::secondary(t("lively.counted_more")).hint("lively.counted_more_hint").show(ui, theme) {
            set.coins += 480.0;
        }
    });
    ui.add_space(theme.spacing_lg);
    if set != before {
        ui.ctx().data_mut(|d| d.insert_temp(kept_at(), set));
    }
}

fn clock(v: f32) -> String {
    let minutes = (v * 60.0).round() as u32 % (24 * 60);
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

fn percent(v: f32) -> String {
    tf("lively.percent", &[("n", &format!("{v:.0}"))])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::pages::testing;
    use crate::gui::ui_snapshots::{render_page_png, render_page_png_pointer};

    fn frame(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState) {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        for path in PICTURES {
            let key = format!("data:{path}");
            if state.chat.image_cache.get_texture(&key).is_none() {
                let bytes = std::fs::read(data.join(path)).expect("the picture ships");
                state.chat.image_cache.insert_for_test(ctx, &key, &bytes).expect("the picture decodes");
            }
        }
        ctx.data_mut(|d| d.insert_temp(testing::open_half(), 1_usize));
        testing::draw(ctx, theme, state);
    }

    /// Every lively control on Testing > Controls, at rest and with the pointer on one.
    #[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_testing_controls() {
        render_page_png("testing_controls", 1280, 3800, frame);
    }

    /// On a phone, with a finger's sizes; and with the room it has left when everything is twice as large (206 points).
    #[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_testing_controls_phone() {
        let touched = |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
            theme.touch_style(ctx);
            frame(ctx, theme, state);
        };
        render_page_png("testing_controls_phone", 412, 5000, touched);
        render_page_png("testing_controls_phone_twice", 206, 6400, touched);
    }

    #[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_testing_controls_pointer_card() {
        render_page_png_pointer("testing_controls_pointer_card", 1280, 1500, egui::pos2(640.0, 1150.0), frame);
    }

    #[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_testing_controls_pointer_slider() {
        render_page_png_pointer("testing_controls_pointer_slider", 1280, 2000, egui::pos2(520.0, 1663.0), frame);
    }
}
