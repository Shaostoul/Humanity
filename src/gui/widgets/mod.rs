//! Reusable egui widgets styled by the HumanityOS theme.
//!
//! **For buttons, prefer `widgets::button::Button` (builder API).** The free
//! functions below (`primary_button`, `secondary_button`, `danger_button`)
//! are kept as thin wrappers for existing call sites.

pub mod amount_field; // One control for picking an amount: a count, or a weight of a material.
pub mod button;
pub mod row;
// The app's own voice in the chat: its mark, which no network row can carry (2026-11-21).
pub mod app_line;
// Characters past a field's limit in red on dark red, and its count (2026-10-24).
pub mod over_limit;
pub mod icons;
pub mod search_bar;
pub mod help_modal;
pub mod passphrase_modal;
pub mod identity_restore;
pub mod image_cache;
pub mod image_cache_view;
pub mod form_row;
pub mod alert;
pub mod dialog;
// A list that drops down under (or up over) the button that opens it (egui 0.32's `Popup`).
pub mod drop_down;
// Every window fits the visible area: a phone's, above its keyboard (2026-11-23).
pub mod window_fit;
// A finger's controls on a phone: the small button, text boxes and short buttons at the touch
// target (docs/design/phone-tester-path.md).
pub mod touch;
// A greyed control that cannot be used here and opens in place to say why (2026-12-10).
pub mod unavailable;
pub use touch::TouchField;
// The app's text box through egui 0.37's widget themes: the margin and height of before (2026-12-07).
pub mod text_box_style;
// A flicked list keeps scrolling and slows to a stop, on a phone that draws few frames (2026-12-01).
pub mod fling;
pub mod tree;
pub mod body_pill;
// The level picker (Maps increment 3, 2026-10-22): a multi-level place's levels top to bottom, yours
// marked, the one shown highlighted (web twin: web/shared/level-picker.js).
pub mod level_picker;
// A card floating over a picture, as tall as what is in it (2026-12-22): the Map page's Find box and level
// picker, and where they stand for the names that keep off them.
pub mod floating_card;
pub mod markdown;
pub mod msg_format;
pub mod msg_links;
pub mod file_browser;
// The file picker's favorite folders and last folder, on this computer (2026-10-16).
pub mod file_picker_memory;
// The recovery phrase and the device-link code, covered until shown (2026-10-16).
pub mod phrase_cover;
// The recovery phrase as it is typed, numbered under its box (2026-11-22).
pub mod phrase_typed;
// A passphrase, PIN or token box with a Show / Hide eye, hidden again when closed (2026-11-22).
pub mod secret_field;
// The word of caution under a file someone was sent, and Show in folder (2026-10-17).
pub mod file_caution;
// A file's type, always beside its name (2026-10-17).
pub mod file_badge;
// A window's parts in the chat sidebar's colours, darker (2026-10-17).
pub mod tint_section;
// The file picker's List, Details and Pictures views, and the pictures' previews (2026-10-17).
pub mod file_views;
pub mod thumbnails;
// A cover slot (a picture, or a plain panel with the name), a thin progress line and choice pills
// (2026-10-19): the Apps page's tiles and toolbar.
pub mod cover_tile;
// A library shelf (2026-10-19): the toolbar, the Grid and its tiles, the List, and the details panel
// the Apps page's parts share.
pub mod shelf;
// Cards that use the width (2026-10-30): a grid of cards in rows that fill the window, and a card's
// parts (a status pill, a have-of-need gauge, a fold for the long words). The Home page first.
pub mod cards;
// The update card (2026-12-17): one release, on the Devlog and the Roadmap (web/shared/front-door.js `updateCard`).
pub mod update_card;
// Table or cards (2026-10-30): the toggle any list can show itself by, and the compact table it
// switches to. The Home page's animals and loops first.
pub mod view_toggle;
pub mod data_table;
// The dashboard's widgets (2026-12-18, Your home; docs/design/companion-play.md, "The dashboard"):
// a tile that says how one thing stands, with a click to its widget; a grid of small tiles, one per
// place of something (a tower's cups, a bed's plots); a bar of a whole's parts with its legend; a
// tank's or a battery's level as a picture; a reading on its scale with its good band. Native
// only until the website mirrors Your home (rung 12).
pub mod band_bar;
pub mod level;
pub mod stacked_bar;
pub mod stat_tile;
pub mod tile_grid;
// Where an amount comes from and goes, as bands as wide as the amounts (a flow chart), and readings
// over time as lines with their legend (2026-12-18): Your home's power, water and air, which took
// in the Ship status page.
pub mod flow;
pub mod line_graph;
// A video fetched and played in the app, with its sound (2026-10-18): the Media page and the chat.
pub mod video_view;
// A sound played in the app with its waveform and spectrum, and the waveform itself (2026-10-19):
// the Media page's middle pane.
pub mod sound_view;
pub mod waveform;
// Panes side by side or stacked, each a card, with handles to drag between them (2026-10-19): the
// Media page's list, viewer and details.
pub mod panes;
// One column at a time where a page's columns do not fit side by side (2026-12-07, a phone upright):
// Crafting, Studio and the Solar System map.
pub mod one_pane;
// "How this page works" (2026-10-20): a page's explanations folded behind one small toggle, the
// reasons kept one click away (the Apps and Files pages).
pub mod how_it_works;
// The readable web view (2026-09-16): draws a `web_reader::Page` with
// clickable links, history and a URL row. Used by the Websites page; the
// in-world monitor surface is the next rung up.
pub mod web_view;
/// Pie chart (resource budgets increment 1): the widget the Performance page
/// draws its GPU / CPU / VRAM / RAM budgets with.
pub mod pie;
/// Map label placement (2026-09-27): the greedy collision pass the Maps views
/// run so star and street names never print over each other. Web twin:
/// `web/shared/label-placer.js`.
pub mod label_placer;
/// A plain-language hint on every control, by key, honouring the hint mode
/// (the ELI5 mandate, 2026-10-22). See `widgets/hint.rs`.
pub mod hint;
pub use hint::{with_hint, Hint};
/// Words with glossary terms in them: a `[[term]]` mark in `data/i18n/` draws
/// underlined and shows its definition on hover, the desktop twin of the
/// website's `[data-term]` overlay (2026-10-23). See `widgets/glossary_text.rs`.
pub mod glossary_text;
pub use glossary_text::{definition_card, glossary_line, glossary_note, glossary_text, glossary_words};
/// Lay out only what is on screen (2026-10-31): a block of a long list that lies wholly outside
/// its scroll area's view takes the space it took last time instead of being laid out, keyed by
/// what decides its size and off with the Dev page's "Turn off all reuse". The Avatar page's
/// Garden section is the first user. See `widgets/offscreen.rs`.
pub mod offscreen;
/// The chat button (2026-12-18, the notice bell before it): a chat button with the count of notices
/// not opened yet and a dot for unread conversations, opening the chat box (`gui/chat_box.rs`); web
/// twin `.hos-chat-button`. See `widgets/chat_button.rs`.
pub mod chat_button;
/// The in-world notice banner (rung 2, part 2): a short banner at the top of the screen while
/// playing, painted inside the HUD. See `widgets/notice_banner.rs`.
pub mod notice_banner;
/// A card PAINTED on a layer, taking no click (2026-11-15, BUG-316's follow-up): the F2/F3/F4
/// readouts, the planet card, the drop notes and the hover tips over a bar. See
/// `widgets/painted_card.rs`.
pub mod painted_card;
/// Emoji in text (2026-11-20, docs/design/emoji.md): the matcher the website's emoji.js also follows
/// (rung 1) and pictures in a line of text (rung 3). See `widgets/emoji/`.
pub mod emoji;
/// A media player's controls as drawn icons (2026-11-21, docs/design/music-page.md section 28: play,
/// pause, previous, next, shuffle, repeat, the list, the heart, the speaker) and the icon button that
/// carries one, its name as its accessible name and its words as its hint. See
/// `widgets/transport_icons.rs`.
pub mod transport_icons;
/// A QR code as a texture: the device link's and My code's (widgets/qr.rs, 2026-11-30).
pub mod qr;
/// A link's mark on one tile (2026-11-29): a site's real logo in its brand's colour, or a neutral
/// icon, every one the same size on both apps (data/social/sites.json `logo_tile`). Web twin
/// `HosProfileLinks.tileHtml` + `.logo-tile`. See `widgets/logo_tile.rs`.
pub mod logo_tile;
/// Text with the words a search found washed in the accent (2026-12-08, the search inside
/// messages). Web twin `.hos-mark`. See `widgets/marked_text.rs`.
pub mod marked_text;

use egui::{Color32, Rect, RichText, CornerRadius, Sense, Stroke, Ui, Vec2};
use super::theme::Theme;

// Re-export the universal button builder + variant enums so call sites only
// need `use crate::gui::widgets;` and then write `widgets::Button::primary(…)`.
pub use amount_field::amount_field;
pub use button::{Button, ButtonSize, ButtonVariant};

// Legacy free-function aliases now delegate to the universal Button builder.
// New code should prefer `Button::primary(label).show(ui, theme)`.
pub use button::{primary_button, secondary_button, danger_button, compact_button};

// Convenience re-exports for the common widget surface so call sites
// can write `widgets::form_row(...)`, `widgets::alert(...)`, `widgets::dialog(...)`.
pub use form_row::{form_row, form_row_wide, form_row_with_help};
pub use alert::{alert, alert_with_title, AlertKind};
pub use dialog::{dialog, dialog_anchored, dialog_scrolling};
pub use tree::{tree_node, tree_leaf, tree_leaf_colored, TreeState, TreeNodeResponse};

/// Draw + expire the confirmation toasts (v0.861). Stacked at bottom-center, each
/// fading out over its last half-second. Call once per frame from the main render
/// loop, ABOVE the pages, so a "Theme saved" style confirmation floats over whatever
/// is on screen. The universal answer to "the save button doesn't show it worked".
/// Fullscreen underwater tint (v0.903 diving v1): a translucent blue-green
/// wash whenever the camera is below the sea surface, so being in the water
/// LOOKS like being in water. Painted on egui's background layer - over the
/// 3D scene, under every panel and HUD element.
pub fn draw_underwater_tint(ctx: &egui::Context, state: &super::GuiState) {
    if !state.world.underwater {
        return;
    }
    let painter = crate::gui::layers::painter(ctx, egui::Id::unique("underwater_tint"), crate::gui::layers::Layer::Page);
    let r = ctx.content_rect();
    // v0.907 depth grading: light dies with depth. The wash deepens from
    // the v0.903 surface tint to near-opaque by ~1 km and the hue slides
    // toward abyssal navy by ~4 km, so the Marianas run actually goes
    // DARK instead of staying snorkel-blue at 10,900 m.
    let d = state.world.underwater_depth_m.max(0.0);
    let k = (d / 1000.0).clamp(0.0, 1.0);
    let k2 = (d / 4000.0).clamp(0.0, 1.0);
    let a = (110.0 + 108.0 * k) as u8;
    let rc = (8.0 * (1.0 - k2) + 1.0 * k2) as u8;
    let gc = (46.0 * (1.0 - k2) + 7.0 * k2) as u8;
    let bc = (64.0 * (1.0 - k2) + 20.0 * k2) as u8;
    // theme-exempt: environmental water tint, not a UI token.
    painter.rect_filled(r, 0.0, crate::gui::theme::translucent(egui::Color32::from_rgb(rc, gc, bc), a)); // theme-exempt: underwater wash
    // Depth readout: divers get one number they actually want. Top-center,
    // clear of both the vitals HUD (left) and compass strip (right).
    let txt = if d >= 1000.0 {
        humanity_core::i18n::tf("underwater.depth_km", &[("n", &format!("{:.2}", d / 1000.0))])
    } else {
        humanity_core::i18n::tf("underwater.depth_m", &[("n", &format!("{d:.0}"))])
    };
    painter.text(
        egui::pos2(r.center().x, r.top() + 54.0),
        egui::Align2::CENTER_TOP,
        txt,
        egui::FontId::proportional(16.0),
        crate::gui::theme::translucent(egui::Color32::from_rgb(210, 235, 245), 220), // theme-exempt: underwater HUD overlay
    );
}

/// The widest a toast's text runs before it wraps, in points: about a hundred characters at
/// the body size. A narrower window wraps it sooner (`toast_wrap_width`).
const TOAST_TEXT_MAX_W: f32 = 760.0;
/// What a toast adds beside its text, in points: the status dot and the gaps after it, the
/// frame's side margins and its stroke.
const TOAST_CHROME_W: f32 = 9.0 + 10.0 + 28.0 + 3.0;
/// The room a toast keeps from the window's sides, in points.
const TOAST_SIDE_GAP: f32 = 16.0;

/// The width a toast's text wraps at on a window `screen_w` points wide (2026-10-04, the
/// first-hour audit's guest notice): the text never wrapped, so a notice longer than the
/// window ran off both edges and could not be read.
fn toast_wrap_width(screen_w: f32) -> f32 {
    (screen_w - 2.0 * TOAST_SIDE_GAP - TOAST_CHROME_W).clamp(120.0, TOAST_TEXT_MAX_W)
}

pub fn draw_toasts(ctx: &egui::Context, theme: &Theme, state: &mut super::GuiState) {
    use super::ToastKind;
    const FADE: f64 = 0.5; // fade-out window at the end of each toast's life

    let now = ctx.input(|i| i.time);
    // Adopt engine-queued toasts (v0.890): stamp them with the egui clock here,
    // the first place both the queue and the clock are in scope.
    for (text, kind) in state.shell.pending_toasts.drain(..).collect::<Vec<_>>() {
        state.toast(text, kind, now);
    }
    for text in state.shell.pending_notices.drain(..).collect::<Vec<_>>() {
        state.notice(text, now);
    }
    state.shell.toasts.retain(|t| now - t.created < t.life);
    if state.shell.toasts.is_empty() {
        keep_toast_rects(ctx, Vec::new());
        return;
    }
    ctx.request_repaint(); // keep the fade animating even with no input

    // The oldest toast sits lowest; newer ones stack upward. Each one's text is laid out
    // here, wrapped to the window (`toast_wrap_width`), so its height is known before it is
    // placed, and each stands above the one below by that one's real height: a fixed 40 point
    // step assumed every toast was one line.
    let wrap_w = toast_wrap_width(crate::gui::bottom_strip::room_above(ctx).width());
    let font = egui::FontId::proportional(theme.font_size_body);
    // From the top of the unfinished-software warning, which egui's anchor does not know about.
    let mut from_bottom = 48.0_f32 + crate::gui::bottom_strip::height(ctx);
    let mut rects = Vec::with_capacity(state.shell.toasts.len());
    for (i, t) in state.shell.toasts.iter().enumerate() {
        let age = now - t.created;
        let alpha = if age > t.life - FADE {
            (((t.life - age) / FADE) as f32).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let a = |c: Color32| crate::gui::theme::translucent(c, (c.a() as f32 * alpha) as u8);
        // Colour carries the kind (green/blue/red). No leading font glyph: the app
        // font renders a check mark / warning sign as tofu, so we paint a small
        // filled dot instead (a shape, never tofu).
        let accent = match t.kind {
            ToastKind::Success => theme.success(),
            ToastKind::Info => theme.accent(),
            ToastKind::Error => theme.danger(),
        };
        let text = ctx.fonts_mut(|f| f.layout(t.text.clone(), font.clone(), a(theme.text_primary()), wrap_w));
        let y_off = -from_bottom;
        // The text (never shorter than the dot), the frame's 9 point top and bottom margins,
        // its stroke, and a small gap before the next toast up.
        let row_h = text.size().y.max(9.0);
        from_bottom += row_h + 2.0 * 9.0 + 3.0 + 4.0;
        // A toast is a tooltip of the whole app (layer 1, gui/layers.rs): over everything, NO CLICK.
        // So it is PAINTED, never an Area (BUG-316, 2026-11-15): egui gives every Area a widget
        // rect the size of what it holds, `interactable(false)` included, and its label one more,
        // and egui's hit test stops at the topmost layer with a widget over the pointer, so a toast
        // took the click of whatever stood under it. A brand-new identity entering the world gets
        // a pile of notices stacked up from the bottom, and the top one sat on the first-run
        // privacy window's "Use this privacy level": the window could not be closed until they
        // faded. A painter draws in the layer and registers nothing, like the HUD (BUG-076).
        let size = egui::vec2(TOAST_CHROME_W + text.size().x, row_h + 2.0 * 9.0 + 3.0);
        let screen = ctx.content_rect();
        let across = crate::gui::bottom_strip::room_above(ctx).center().x;
        let frame = Rect::from_min_size(egui::pos2(across - size.x / 2.0, screen.bottom() + y_off - size.y), size);
        let painter = crate::gui::layers::painter(ctx, egui::Id::unique(("hos_toast", i)), crate::gui::layers::Layer::Tooltip);
        painter.rect(
            frame,
            CornerRadius::same(theme.border_radius as u8),
            a(theme.bg_card()),
            Stroke::new(1.5_f32, a(accent)),
            egui::epaint::StrokeKind::Inside,
        );
        // Inside the stroke and the 14 x 9 point margins: the status dot (painted, so it never
        // tofus), a 10 point gap, then the text, both centred on the row.
        let content = frame.shrink2(egui::vec2(14.0 + 1.5, 9.0 + 1.5));
        painter.circle_filled(egui::pos2(content.left() + 4.5, content.center().y), 4.0, a(accent));
        let text_pos = egui::pos2(content.left() + 9.0 + 10.0, content.center().y - text.size().y / 2.0);
        painter.galley(text_pos, text, a(theme.text_primary()));
        rects.push(frame);
    }
    keep_toast_rects(ctx, rects);
}

const TOAST_RECTS: &str = "hos_toast_rects";

/// Where this frame's toasts were painted, oldest (lowest) first: a painted toast has no Area
/// whose rect egui keeps (BUG-316), so a test or a check that places things round them reads
/// these. Written by every `draw_toasts`, so never older than the last frame.
pub fn toast_rects(ctx: &egui::Context) -> Vec<Rect> {
    ctx.data(|d| d.get_temp::<Vec<Rect>>(egui::Id::unique(TOAST_RECTS))).unwrap_or_default()
}

fn keep_toast_rects(ctx: &egui::Context, rects: Vec<Rect>) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(TOAST_RECTS), rects));
}

/// Styled card container with background.
pub fn card(ui: &mut Ui, theme: &Theme, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::NONE
        .fill(theme.bg_card())
        .corner_radius(CornerRadius::same(theme.border_radius as u8))
        .inner_margin(theme.card_padding)
        .stroke(Stroke::new(1.0_f32, theme.border()))
        .show(ui, |ui| {
            add_contents(ui);
        });
}

/// A `card` that acts as one big button: whole-surface click sense, hand
/// cursor + accent border on hover. Returns the Response so callers branch
/// on `.clicked()`. (Web mirror: `.card.clickable` gets the same treatment.)
pub fn card_clickable(ui: &mut Ui, theme: &Theme, add_contents: impl FnOnce(&mut Ui)) -> egui::Response {
    let inner = egui::Frame::NONE
        .fill(theme.bg_card())
        .corner_radius(CornerRadius::same(theme.border_radius as u8))
        .inner_margin(theme.card_padding)
        .stroke(Stroke::new(1.0_f32, theme.border()))
        .show(ui, |ui| {
            add_contents(ui);
        });
    let resp = inner.response.interact(egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_stroke(
            resp.rect,
            CornerRadius::same(theme.border_radius as u8),
            Stroke::new(1.0_f32, theme.accent()),
            egui::epaint::StrokeKind::Outside,
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// A SUGGESTED card: something offered to the person, not one of their own.
/// Hollow (the panel colour inside the same border, where `card` is filled), and
/// it fills the width it is given, so a column of suggestions lines up; put
/// `card_suggested_label` at its top. First used by the Tasks page's suggested
/// cards (2026-10-30). Web mirror: `.card-suggested` in web/shared/theme.css.
pub fn card_suggested(ui: &mut Ui, theme: &Theme, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::NONE
        .fill(theme.bg_panel())
        .corner_radius(CornerRadius::same(theme.border_radius as u8))
        .inner_margin(theme.card_padding)
        .stroke(Stroke::new(1.0_f32, theme.border()))
        .show(ui, |ui| {
            // Inside the Frame, the available width is already the column less
            // the margin and stroke, so this never runs past the column.
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

/// The small muted label ("Suggested") at the top of a `card_suggested`.
/// Web mirror: `.card-suggested-label`.
pub fn card_suggested_label(ui: &mut Ui, theme: &Theme, text: &str) {
    ui.label(RichText::new(text.to_uppercase()).size(theme.font_size_small).strong().color(theme.text_muted()));
}

/// A grid that fits the width it is given: its words wrap instead of running on in one line
/// (BUG-432, 2026-11-29). An egui grid lays each cell's words on one line unless the grid has a
/// largest column width, and remembers its columns' widths from frame to frame, so a level's long
/// description (Settings > Graphics' choices, the fixed shortcuts) made the cell, the grid, and with
/// it the whole Settings scroll about 1,380 points wide on a 412-point phone, every line of every
/// section laid out at that width and cut off at the screen's edge. With a largest width set, egui
/// wraps a cell's words: the last column takes what is left of its row, every other column at most
/// its share (half the room for three columns and more, so a note in the middle wraps too).
pub fn fitted_grid(id_salt: impl egui::AsIdSalt, columns: usize, ui: &Ui) -> egui::Grid {
    let room = ui.available_width().max(1.0);
    let share = if columns <= 2 { room } else { room / (columns as f32 - 1.0) };
    egui::Grid::new(id_salt).num_columns(columns).max_col_width(share)
}

/// In a row that wraps, start a new line when something `width` points wide does not fit in what is left of this one. For
/// what is laid out where the row has got to and only then placed there (a frame, a list choice, a switch): egui cannot
/// see its width in time, and gives the whole row's as the room left, so it ran past the edge.
pub fn wrap_before(ui: &mut Ui, width: f32) {
    if ui.layout().main_wrap() && ui.available_size_before_wrap().x < width - 0.5 {
        ui.end_row();
    }
}

/// Space between two things in a row that wraps, left out where it would end past the row's edge: egui widens the page
/// to hold empty space as it does for anything drawn.
pub fn row_gap(ui: &mut Ui, width: f32) {
    if ui.available_size_before_wrap().x >= width {
        ui.add_space(width);
    }
}

/// A row `width` points wide with `side` at its right edge (a button, a count) and `words` in the room left of it,
/// wrapping there: in egui's own row the words stay on one line and push the side past the edge of a narrow window
/// (BUG-697).
pub fn words_beside(ui: &mut Ui, width: f32, side: impl FnOnce(&mut Ui), words: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(Vec2::new(width, 0.0), egui::Layout::right_to_left(egui::Align::Min), |ui| {
        side(ui);
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), words);
    });
}

/// Columns side by side where each gets at least `least` points, one under another where they would
/// not (BUG-432, 2026-11-29): `ui.columns` splits whatever width there is, so on a phone each of two
/// columns had about 170 points, a fixed-width label or a row of buttons ran past its column, and the
/// page grew wider than the screen. `draw(ui, column)` is called once per column, column 0 first.
pub fn columns_or_stacked(ui: &mut Ui, columns: usize, least: f32, mut draw: impl FnMut(&mut Ui, usize)) {
    if ui.available_width() >= least * columns as f32 {
        ui.columns(columns, |cols| {
            for (i, col) in cols.iter_mut().enumerate() {
                draw(col, i);
            }
        });
    } else {
        for i in 0..columns {
            draw(ui, i);
        }
    }
}

/// Card with a title header.
pub fn card_with_header(ui: &mut Ui, theme: &Theme, title: &str, add_contents: impl FnOnce(&mut Ui)) {
    card(ui, theme, |ui| {
        ui.label(RichText::new(title).size(theme.font_size_heading).color(theme.text_primary()));
        ui.add_space(theme.spacing_sm);
        add_contents(ui);
    });
}

/// Tinted section card — like `card`, but with a colored stroke + tinted
/// background derived from the supplied accent color. Used in pages where
/// privilege tier / nav category needs to be color-coded (e.g. server
/// settings: red = USER, green = MOD, blue = ADMIN). Adds a small uppercase
/// title above the card in the same accent color so the section reads at
/// a glance.
///
/// `max_width` lets the page choose how wide the card sits — a page with
/// multiple stacked sections should pass the SAME value to every call so
/// the cards line up. Pages that mix narrow text-only sections with a
/// wide spreadsheet should pick a width that fits the widest content
/// AND apply it uniformly (operator pushback 2026-05-08: mismatched
/// section widths read as a layout bug).
///
/// Replaces the page-local `color_section` helpers that used to copy this
/// pattern in each file. Edit here to restyle every tinted section.
pub fn tinted_section(
    ui: &mut Ui,
    theme: &Theme,
    title: &str,
    accent: Color32,
    max_width: f32,
    contents: impl FnOnce(&mut Ui, &Theme),
) {
    // Reliable centered fixed-width column.
    //
    // History: `vertical_centered + set_max_width` (v≤0.253) and
    // `horizontal + add_space + allocate_ui_with_layout` (v0.257) BOTH
    // failed to constrain — inside a `ScrollArea::auto_shrink([false,
    // false])` viewport, `set_max_width` is only a soft wrapping hint
    // and `allocate_ui_with_layout`'s size is ambiguous, so `ui.separator
    // ()` / grids / wrapping hints all expanded to the full ~1900px and
    // the section was stranded full-bleed-left (operator 2026-05-16,
    // twice). The ONLY robust egui primitive is a child UI with an
    // EXPLICIT `max_rect` — `available_width()` then derives from that
    // rect, so every child (separators included) is hard-bounded. Same
    // pattern proven in `widgets/body_pill.rs`. Content stays
    // LEFT-aligned inside (forms + data grids scan down a consistent
    // left edge — centering each row would wreck scannability); only the
    // column as a whole is centered.
    let avail = ui.available_rect_before_wrap();
    let full_w = avail.width();
    let col_w = full_w.min(max_width);
    let x0 = avail.left() + ((full_w - col_w) * 0.5).max(0.0);
    // Generous height — top_down grows as content is added; the real
    // used height comes from child.min_rect() afterwards.
    let panel_rect = egui::Rect::from_min_size(
        egui::pos2(x0, avail.top()),
        egui::vec2(col_w, avail.height().max(1.0)),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(panel_rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    {
        let ui = &mut child;
        ui.set_min_width(col_w);
        ui.set_max_width(col_w);
        ui.label(
            RichText::new(title)
                .size(theme.font_size_small)
                .color(accent)
                .strong(),
        );
        ui.add_space(theme.spacing_sm);
        // Tinted background derived from the accent (alpha 18) — same
        // formula color_section used before extraction.
        let tint = crate::gui::theme::translucent(accent, 18);
        egui::Frame::NONE
            .fill(tint)
            .stroke(Stroke::new(1.5_f32, accent))
            .corner_radius(CornerRadius::same(theme.border_radius as u8))
            .inner_margin(theme.card_padding * 1.5)
            .show(ui, |ui| {
                ui.set_min_width(col_w - theme.card_padding * 3.0);
                ui.set_max_width(col_w - theme.card_padding * 3.0);
                contents(ui, theme);
            });
    }
    // Reserve the child's used space in the PARENT so the next section
    // flows below it instead of overlapping (the child was placed at an
    // explicit rect and does not auto-advance the parent cursor).
    let used = child.min_rect();
    ui.allocate_rect(used, egui::Sense::hover());
}

/// Subsection title — bold body-sized label used inside sections to group
/// related controls (e.g. "Registration", "Channels", "User management"
/// inside the Admin section of Server Settings). Pulls font + color from
/// theme tokens so restyling propagates everywhere.
pub fn subsection_label(ui: &mut Ui, theme: &Theme, text: &str) {
    ui.label(
        RichText::new(text)
            .size(theme.font_size_body)
            .color(theme.text_primary())
            .strong(),
    );
    ui.add_space(theme.spacing_xs);
}

/// Pronounced SUBSECTION header for the big Settings sections (v0.1117,
/// operator: "make the subsections more pronounced"). Sits BELOW the section
/// title in the hierarchy: a short painted tick in the section's accent (a
/// shape, never a font glyph, so it cannot tofu), the title in the same
/// accent one step smaller than the big section title (font_size_heading vs
/// font_size_title), and an optional one-line muted note tucked under it.
/// Generous air above and a small gap below, so a long section scan-reads as
/// labelled groups.
///
/// Pass the section's own accent (see `section_accent` in pages/settings.rs)
/// so the header belongs to its tinted band: the band background is the same
/// accent at alpha 12, and this uses the accent at full strength over a small
/// area, which reads clearly on top of the band without fighting it. Theme
/// tokens + the caller's accent only, no literals.
pub fn subsection_header(ui: &mut Ui, theme: &Theme, accent: Color32, title: &str, note: &str) {
    ui.add_space(theme.spacing_lg);
    ui.horizontal(|ui| {
        // Painted tick matched to the title's text height so the pair reads
        // as one unit.
        let tick_h = theme.font_size_heading + 4.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(4.0, tick_h), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(2), accent);
        ui.add_space(theme.spacing_xs);
        // Wrapping (BUG-432, 2026-11-29): a long title ("What is not allowed, and how to report it") ran
        // past a phone's edge.
        ui.add(egui::Label::new(RichText::new(title).size(theme.font_size_heading).color(accent).strong()).wrap());
    });
    if !note.is_empty() {
        // The note hugs its title (same tight rhythm as `setting_hint`).
        let saved = ui.spacing().item_spacing.y;
        ui.spacing_mut().item_spacing.y = theme.spacing_xs;
        ui.label(
            RichText::new(note)
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        ui.spacing_mut().item_spacing.y = saved;
    }
    ui.add_space(theme.spacing_sm);
}

/// Muted body text — paragraph-style hint / description. Used right
/// under headings to explain what a section does. Single source so the
/// "muted hint" voice is consistent across pages.
pub fn body_hint(ui: &mut Ui, theme: &Theme, text: &str) {
    ui.label(
        RichText::new(text)
            .size(theme.font_size_small)
            .color(theme.text_muted()),
    );
}

/// Press-and-HOLD confirmation button (operator, field test 4): destructive
/// actions fire only after the pointer is held down for `hold_seconds`,
/// while a radial "pinwheel" arc fills around the label to show progress.
/// Releasing early resets. Returns true exactly once, on the frame the
/// hold completes. Reusable anywhere a click is too easy to fat-finger
/// (forget server, delete save, etc.).
pub fn hold_to_confirm(
    ui: &mut Ui,
    theme: &Theme,
    id: egui::Id,
    label: &str,
    hold_seconds: f32,
    tooltip: &str,
) -> bool {
    let size = egui::vec2(18.0, 18.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    hold_to_confirm_at(ui, theme, id, label, rect, hold_seconds, tooltip)
}

/// The press-and-hold clock every hold control fills by: how far the hold has got (0 to 1), kept
/// in egui's memory under `id`, and whether it completed on this frame. `holding` is whether the
/// pointer is pressed on the control now; letting go early starts it again from zero, and so does
/// completing. Shared by [`hold_to_confirm_at`], chat.rs `hold_to_confirm_button` and the top
/// menu's Play button (navigation rung 2, pages/escape_menu.rs), so every hold in the app counts
/// time the same way.
pub fn hold_step(ui: &Ui, id: egui::Id, holding: bool, hold_seconds: f32) -> (f32, bool) {
    let mut progress: f32 = ui.ctx().data_mut(|d| d.get_temp(id).unwrap_or(0.0));
    if holding {
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        progress += dt / hold_seconds.max(0.1);
    } else {
        progress = 0.0;
    }
    let fired = progress >= 1.0;
    if fired {
        progress = 0.0;
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, progress));
    (progress, fired)
}

/// Whether a press that began on this control is still held, for every hold control. egui turns
/// a touch held past `max_click_duration` (0.8 s) into a "long touch" for context menus and from
/// then on stops reporting the press as on the widget (egui 0.31 interaction.rs), so on a phone
/// every 3-second hold reset at about a quarter (operator, 2026-12-01: the recovery phrase's
/// show button "gets about the quarter of the way done and then stops"). So the hold remembers,
/// under `id`, that it began here, and lasts while the primary pointer (the finger) stays down.
pub fn held_on(ui: &Ui, id: egui::Id, resp: &egui::Response) -> bool {
    let key = id.with("hold_began_here");
    let down = ui.input(|i| i.pointer.primary_down());
    let began_before = ui.ctx().data(|d| d.get_temp::<bool>(key).unwrap_or(false));
    let holding = down && (resp.is_pointer_button_down_on() || resp.long_touched() || began_before);
    ui.ctx().data_mut(|d| d.insert_temp(key, holding));
    holding
}

/// Rect-positioned variant of [`hold_to_confirm`] for painter-based rows
/// (fixed slot layouts): same press-and-hold pinwheel, at an exact rect.
pub fn hold_to_confirm_at(
    ui: &mut Ui,
    theme: &Theme,
    id: egui::Id,
    label: &str,
    rect: egui::Rect,
    hold_seconds: f32,
    tooltip: &str,
) -> bool {
    let size = rect.size();
    let resp = ui.interact(rect, id.with("hold"), egui::Sense::click_and_drag());
    let center = rect.center();

    let holding = held_on(ui, id, &resp);
    let (progress, fired) = hold_step(ui, id, holding, hold_seconds);

    let color = if holding {
        theme.danger()
    } else if resp.hovered() {
        theme.text_primary()
    } else {
        theme.text_muted()
    };
    ui.painter().text(
        center,
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(theme.font_size_small),
        color,
    );

    // The filling pinwheel: an arc from 12 o'clock, clockwise, reaching a
    // full circle as the hold completes.
    if holding && progress > 0.0 {
        let r = size.x.min(size.y) * 0.5 - 1.0;
        let n = 32usize;
        let filled = ((n as f32 * progress).ceil() as usize).min(n);
        let mut points = Vec::with_capacity(filled + 1);
        for k in 0..=filled {
            let a = -std::f32::consts::FRAC_PI_2
                + std::f32::consts::TAU * (k as f32 / n as f32);
            points.push(egui::pos2(center.x + r * a.cos(), center.y + r * a.sin()));
        }
        ui.painter()
            .add(egui::Shape::line(points, egui::Stroke::new(2.0_f32, theme.danger())));
        ui.ctx().request_repaint();
    }

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.on_hover_text(tooltip);
    fired
}

/// Emit a per-setting DESCRIPTION — the muted help line that sits under one
/// control on the Settings page — grouped to the control above it (v0.1116,
/// operator 2026-08-12).
///
/// The problem it fixes: every description used to be a bare
/// `ui.label(RichText::new("...").color(text_muted).size(font_size_small))`
/// dropped right after a control. egui inserts one item-spacing before it and
/// the caller added another after it, so the gap ABOVE a description equalled
/// the gap BELOW, and a control did not visually own its description — the whole
/// column read as an even "staircase". This helper instead produces the rhythm
///
///   [control][tight gap][description ...][BIG gap][next control][tight][desc]…
///
/// so a control and its description read as ONE unit and the units are
/// separated by air. Multi-line descriptions wrap normally; that is fine.
///
/// `mode` (a [`crate::gui::HintDisplay`], read from
/// `state.settings.hint_display`) chooses:
///   * `Full`  — description drawn inline, tight above, big gap below. Default.
///   * `Off`   — no text; only the between-unit gap is emitted, so the controls
///                keep the same airy rhythm with the descriptions simply gone.
///   * `Hover` — description not shown inline; a small muted "(?)" marker is
///                drawn where the description would begin, tight under the
///                control, and hovering the marker shows the full text.
///
/// Honest note on Hover: it does NOT hover the control itself (the post-control
/// label pattern never captured the control's `Response`, and threading that
/// through every call site is a far bigger change than this warrants). It
/// hovers a dedicated "(?)" marker that stands in for the description.
///
/// Extensible: any future [`crate::gui::HintDisplay`] variant falls through to
/// the `Full` layout here until it earns its own arm, so adding a mode never
/// blanks the help text.
pub fn setting_hint(ui: &mut Ui, theme: &Theme, mode: super::HintDisplay, text: &str) {
    use super::HintDisplay;
    // Off: draw nothing, but keep the unit-separating air so consecutive
    // controls do not crowd together once their descriptions are hidden.
    if matches!(mode, HintDisplay::Off) {
        ui.add_space(theme.spacing_md);
        return;
    }
    // Tighten the gap ABOVE this line. egui inserts `item_spacing.y` before the
    // next widget; shrinking it to spacing_xs (~2 px) pulls the description up
    // against the control it explains. Restored immediately after.
    let saved_spacing = ui.spacing().item_spacing.y;
    ui.spacing_mut().item_spacing.y = theme.spacing_xs;
    match mode {
        HintDisplay::Hover => {
            let marker = ui.label(
                RichText::new("(?)")
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
            marker.on_hover_text(text);
        }
        // Full — and any future variant until it is given its own arm.
        _ => {
            ui.label(
                RichText::new(text)
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
        }
    }
    ui.spacing_mut().item_spacing.y = saved_spacing;
    // Big gap BELOW, so the next control starts a fresh unit. This is added on
    // top of the (restored) normal item-spacing the next widget will also get,
    // guaranteeing below-gap >> above-gap even where the caller adds no spacer.
    ui.add_space(theme.spacing_md);
}

/// Render a text label that, when the user holds Alt and hovers over it,
/// shows the HumanityOS dictionary definition of `term` (looked up
/// case-insensitively in `data/glossary.json`). The visible text can
/// differ from the lookup key — pass the term you want defined as the
/// second argument and the display text as the first.
///
/// Example:
///   `definition_text(ui, "Ed25519", "ed25519")` shows "Ed25519" inline
///   and on Alt+hover pops the definition + Wikipedia link from the
///   glossary.
///
/// If the term isn't in the dictionary, falls back to a plain label
/// (no tooltip) so missing-term tooltips don't surprise users.
///
/// Operator 2026-05-08: "If there's a word on the screen in the menus
/// they should be able to mouse over it and hold the alt key or some
/// other configured key and get the definition of that word as it is
/// in HumanityOS' dictionary."
///
/// Returns the underlying egui Response so callers can chain.
pub fn definition_text(ui: &mut Ui, display: &str, term: &str) -> egui::Response {
    let resp = ui.label(display);
    let entry = crate::gui::glossary::glossary().lookup(term);
    if let Some(e) = entry {
        // Tooltip only fires when Alt is held — without Alt, hovering
        // is silent so the label doesn't spam tooltips when the user
        // is just reading. Matches operator's "Alt + hover" mental model.
        let alt_held = ui.ctx().input(|i| i.modifiers.alt);
        if alt_held {
            let resp_for_tooltip = resp.clone();
            let entry_term = e.term.clone();
            let entry_def = e.definition.clone();
            let entry_link = e.link.clone();
            return resp_for_tooltip.on_hover_ui(move |ui| {
                ui.set_max_width(360.0);
                ui.label(RichText::new(&entry_term).strong());
                ui.add_space(4.0);
                ui.label(&entry_def);
                if !entry_link.is_empty() {
                    ui.add_space(4.0);
                    ui.label(RichText::new(humanity_core::i18n::tf("glossary_card.more", &[("link", &entry_link)])).italics().small());
                }
            });
        }
    }
    resp
}

/// Collapsible section with header. A hint waiting for it (`with_hint`) goes on its
/// header, the part a person presses, and not on the controls inside it.
pub fn collapsible_section(ui: &mut Ui, title: &str, default_open: bool, add_contents: impl FnOnce(&mut Ui)) {
    let key = hint::pending(ui);
    let r = egui::CollapsingHeader::new(title)
        .default_open(default_open)
        .show(ui, |ui| hint::without_pending(ui, add_contents));
    if let Some(key) = key {
        r.header_response.hint(key);
    }
}

/// The least room a settings row's control needs beside its label; with less the row stacks
/// ([`settings_row`]).
const NARROW_ROW_CONTROL: f32 = 260.0;

/// Too narrow for a settings label and its control side by side (a phone held upright): the one
/// rule for when a settings row, or a page laid out like rows (Settings > Controls' keys), stacks
/// its control under its words instead.
pub fn settings_row_stacks(ui: &Ui, theme: &Theme) -> bool {
    ui.available_width() < theme.settings_label_width + NARROW_ROW_CONTROL
}

/// Aligned settings row: fixed-width label on left, control on right.
///
/// The label column is pinned to `settings_label_width` with BOTH min and max
/// width (operator, 2026-08-12: "align the settings, they're still stair
/// stepping"). Without the min, egui advances the cursor by only the label's
/// text width, so a short label ("FOV") pulls its slider left and a long one
/// pushes it right, and every control starts at a different x. With min == max,
/// every control starts at the same x no matter the label, and a label longer
/// than the column WRAPS inside it instead of shoving the control sideways.
/// `horizontal_top` so a wrapped two-line label keeps the control at the top.
pub fn settings_row(ui: &mut Ui, theme: &Theme, label: &str, add_control: impl FnOnce(&mut Ui)) {
    labelled_row(ui, theme, label, false, add_control);
}

/// A row's words. Beside a slider or a list they are plain words. Beside a switch (`toggle`,
/// `switch: true`) they are part of it, and the caller flips the switch when they are clicked, as a
/// box's own words flip it on a web page (2026-12-18, src/gui/click_trap_tests.rs). As plain
/// selectable words they took the press for a text selection and nothing happened; over a clickable
/// surface (the Maps page's "Open where I left it", on the map) the press reached neither the switch
/// nor the map. A click without FOCUSABLE: the box stays the one keyboard stop and the one place a
/// finger is sized for (BUG-452); the words are a second way in, not a second control.
fn row_words(ui: &mut Ui, theme: &Theme, label: &str, switch: bool) -> egui::Response {
    let words = egui::Label::new(RichText::new(label).color(theme.text_secondary())).wrap();
    let words = if switch { words.selectable(false).sense(Sense::CLICK) } else { words }; // hint-exempt: the row's words, carrying its control's waiting hint below
    let words = ui.add(words);
    if switch && words.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    // A hint waiting for this row's control (`with_hint`) shows on its words too: people point at
    // the words, not the box.
    hint::apply_pending(ui, words)
}

/// `settings_row`, its words a switch's own when `switch` (`row_words`): the words' response.
fn labelled_row(ui: &mut Ui, theme: &Theme, label: &str, switch: bool, add_control: impl FnOnce(&mut Ui)) -> egui::Response {
    // Too narrow for the label column and its control beside it (a phone held upright): the label
    // above and the control under it, its pieces wrapping (BUG-432, 2026-11-29: a row of choice
    // buttons beside a 200-point label ran past a phone's edge, and every row after it in Settings
    // was laid out that much wider).
    if settings_row_stacks(ui, theme) {
        let words = row_words(ui, theme, label, switch);
        ui.horizontal_wrapped(|ui| hint::with_name(ui, label, add_control));
        return words;
    }
    let mut words = None;
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(theme.settings_label_width, ui.spacing().interact_size.y),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(theme.settings_label_width);
                ui.set_max_width(theme.settings_label_width);
                // `.wrap()`: a left-to-right layout lays a label on one line whatever its length,
                // so a long one ran past the column and pushed its control right (2026-12-12: the
                // Cheats page's "Fly mode: no gravity, through walls", 14 points; settings_row_tests).
                words = Some(row_words(ui, theme, label, switch));
            },
        );
        // The row's words also NAME its control for a screen reader (a box or
        // a slider that paints itself has no words of its own; WCAG 4.1.2).
        // The control's pieces wrap in the room right of the label, kept to the top as before
        // (2026-12-06: on a phone held sideways the Animations rows' choice buttons ran 836 points
        // wide on a 610-point column, and egui then laid out every row after them that wide). The
        // wrapping row starts one control high, as egui's `horizontal_wrapped` starts it: a
        // wrapping layout's row is as tall as the room it is given, so given the rest of the page
        // it took all of it.
        hint::with_name(ui, label, |ui| {
            let row = Vec2::new(ui.available_width(), ui.spacing().interact_size.y);
            ui.allocate_ui_with_layout(row, egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true), add_control);
        });
    });
    words.expect("the row drew its words")
}

/// A keyboard focus ring (WCAG 2.4.7; the accessibility audit,
/// docs/design/wcag-audit-2026-10-23.md): a 2 px `border_focus` outline around a
/// control the keyboard has reached. egui focuses a button, a box or a slider only
/// through Tab (a click does not), so the ring never shows for the mouse. The
/// project's controls paint their own fill and stroke, which hid egui's focus look.
pub fn focus_ring(ui: &Ui, theme: &Theme, response: &egui::Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(2.0),
            CornerRadius::same((theme.border_radius as u8).saturating_add(2)),
            Stroke::new(2.0_f32, theme.border_focus()),
            egui::epaint::StrokeKind::Outside,
        );
    }
}

/// The step a slider SNAPS to while dragging: the precision its value label
/// displays at (v0.1112, operator: "I don't imagine we really need to concern
/// ourselves with 4 digits of decimal points").
///
/// The label already rounds - 2 decimals on a 0..1 range, 1 up to 20, whole
/// numbers past that (see `labeled_slider`) - while the drag handler wrote
/// `min + t * (max - min)` raw. So Settings read "10" while the engine ran
/// 9.579, and "0.63" while the density was 0.6294372: the stored value and the
/// shown value were different numbers, and the invisible tail was what a
/// stream-agreement test could only ever SAMPLE. Snapping to the display step
/// makes the stored value equal the shown one and the reachable input space
/// FINITE, so such a test can enumerate every value a slider can produce.
///
/// DRAG ONLY. The number box beside a `labeled_slider_entry` still accepts any
/// typed value at full precision - typing is a statement of intent, dragging is
/// aiming with a mouse at screen-pixel resolution, which is far coarser than
/// any of these steps.
pub fn slider_display_step(range_max: f32) -> f32 {
    if range_max <= 1.0 {
        0.01
    } else if range_max <= 20.0 {
        0.1
    } else {
        1.0
    }
}

/// Custom slider with visible track bar and accent fill.
/// Returns true if value changed.
pub fn custom_slider(ui: &mut Ui, theme: &Theme, value: &mut f32, range: std::ops::RangeInclusive<f32>) -> bool {
    let desired_width = ui.available_width().min(250.0);
    custom_slider_with_width(ui, theme, value, range, desired_width)
}

/// Internal slider with explicit pixel width. Used by `custom_slider`
/// (full available width) and `custom_slider_capped` (width minus a
/// reserved tail for the value label).
fn custom_slider_with_width(
    ui: &mut Ui,
    theme: &Theme,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    desired_width: f32,
) -> bool {
    let min = *range.start();
    let max = *range.end();
    let track_h = theme.slider_track_height;
    let thumb_r = theme.slider_thumb_radius;
    // A finger's height on a phone (widgets/touch.rs; the knob alone is 16 points, which the phone
    // sweep counted as a TAP fault on every Settings slider until 2026-12-14), the knob's height
    // elsewhere. The rail and knob are drawn on the rect's centre line either way.
    let widget_height = (thumb_r * 2.0 + 4.0).max(touch::min(ui).y);

    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(desired_width, widget_height),
        Sense::click_and_drag(),
    );
    let response = hint::apply_pending(ui, response);
    let name = hint::pending_name(ui).unwrap_or_default();
    response.widget_info(|| egui::WidgetInfo::slider(ui.is_enabled(), *value as f64, &name));
    // The thumb CENTRE travels between these two x positions, one thumb
    // radius in from each end, so the whole knob stays inside the allocated
    // rect. With the centre running edge to edge, a slider at its maximum
    // painted half its knob over the first character of the value label
    // beside it (2026-09-27 snapshot review, the audio and graphics settings).
    let travel_left = rect.left() + thumb_r;
    let travel_w = (rect.width() - 2.0 * thumb_r).max(1.0);

    // Handle drag/click interaction
    let old_value = *value;
    if response.dragged() || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let t = ((pos.x - travel_left) / travel_w).clamp(0.0, 1.0);
            // Snap to the precision the value label displays at, so the
            // stored number IS the shown number (see `slider_display_step`).
            // Clamped after rounding: half a step of round-up at the top end
            // must not exceed the range the caller promised.
            let step = slider_display_step(max);
            let raw = min + t * (max - min);
            *value = ((raw / step).round() * step).clamp(min, max);
        }
    }
    // The keyboard moves it too (WCAG 2.1.1): once Tab reaches it, the arrow keys
    // step it by the precision its label shows, and stay on it instead of moving
    // focus to the next control.
    if response.has_focus() {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                response.id,
                egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() },
            )
        });
        let step = slider_display_step(max);
        let (down, up) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::ArrowDown),
                i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::ArrowUp),
            )
        });
        if down {
            *value = (*value - step).clamp(min, max);
        }
        if up {
            *value = (*value + step).clamp(min, max);
        }
    }

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let center_y = rect.center().y;
        // PAINT position only, clamped to the track. `labeled_slider_entry`
        // lets a value be TYPED past the slider's right edge; without this
        // clamp the thumb and the gradient fill would be drawn outside the
        // allocated rect and paint over the widget to its right.
        let t = if (max - min).abs() < f32::EPSILON { 0.5 } else { ((*value - min) / (max - min)).clamp(0.0, 1.0) };
        let thumb_x = travel_left + t * travel_w;
        let rounding = CornerRadius::same((track_h / 2.0) as u8);

        // Draw dim track (unfilled portion: thumb to right)
        let track_right = Rect::from_min_max(
            egui::pos2(thumb_x, center_y - track_h / 2.0),
            egui::pos2(rect.right(), center_y + track_h / 2.0),
        );
        painter.rect_filled(track_right, rounding, theme.slider_track());

        // Draw gradient filled portion (left to thumb): blue -> green -> red
        // Paint in thin vertical slices for smooth gradient
        let fill_left = rect.left();
        let fill_width = thumb_x - fill_left;
        if fill_width > 0.5 {
            let steps = (fill_width as usize).max(1).min(120);
            let step_w = fill_width / steps as f32;
            for i in 0..steps {
                let local_t = i as f32 / steps as f32;
                // Blue(0%) -> Green(50%) -> Red(100%)
                let (r, g, b) = if local_t < 0.5 {
                    let s = local_t * 2.0; // 0..1 within first half
                    (0.0, s, 1.0 - s) // blue to green
                } else {
                    let s = (local_t - 0.5) * 2.0; // 0..1 within second half
                    (s, 1.0 - s, 0.0) // green to red
                };
                let color = Color32::from_rgb(
                    (r * 220.0 + 35.0) as u8,
                    (g * 220.0 + 35.0) as u8,
                    (b * 200.0 + 30.0) as u8,
                );
                let x0 = fill_left + i as f32 * step_w;
                let x1 = x0 + step_w + 0.5; // slight overlap to avoid gaps
                let slice = Rect::from_min_max(
                    egui::pos2(x0, center_y - track_h / 2.0),
                    egui::pos2(x1.min(thumb_x), center_y + track_h / 2.0),
                );
                // Only round the leftmost and rightmost slices
                let slice_round = if i == 0 { rounding } else { CornerRadius::ZERO };
                painter.rect_filled(slice, slice_round, color);
            }
        }

        // Draw thumb: filled circle with animated RGB border. The thumb is a
        // light knob that must read against the gradient track: brightest on
        // hover/drag, a step down at rest. Both come from text tokens (primary =
        // the app's brightest ink, secondary = one step down) so a user who
        // restyles the palette gets a thumb that still matches it.
        let thumb_center = egui::pos2(thumb_x, center_y);
        let thumb_fill = if response.hovered() || response.dragged() {
            theme.text_primary()
        } else {
            theme.text_secondary()
        };
        painter.circle_filled(thumb_center, thumb_r, thumb_fill);
        // RGB animated border (1.5px)
        let ctx_time = ui.ctx().input(|i| i.time);
        let rgb_color = crate::gui::widgets::row::rgb_from_time(ctx_time);
        painter.circle_stroke(thumb_center, thumb_r, egui::Stroke::new(1.5_f32, rgb_color));
        // Request repaint for animation
        ui.ctx().request_repaint();
    }
    focus_ring(ui, theme, &response);

    let changed = (*value - old_value).abs() > f32::EPSILON;
    changed
}

/// Labeled slider with aligned label and custom track. Returns true if value changed.
///
/// Layout: `[settings_label][slider track][value text]`. The slider reserves
/// 56px on its right for the numeric value so they never overlap, even when
/// the user has set spacing tokens to near-zero.
pub fn labeled_slider(ui: &mut Ui, theme: &Theme, label: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>) -> bool {
    let mut changed = false;
    settings_row(ui, theme, label, |ui| {
        // Reserve space for the value label so the slider doesn't overlap it.
        // Without this, custom_slider grabs all remaining width and the
        // numeric value paints on top — the FOV-overlap bug operator hit.
        const VALUE_RESERVE: f32 = 56.0;
        changed = custom_slider_capped(ui, theme, value, range.clone(), VALUE_RESERVE);
        // Show numeric value after slider
        let max = *range.end();
        let value_text = if max <= 1.0 {
            format!("{:.2}", *value)
        } else if max <= 20.0 {
            format!("{:.1}", *value)
        } else {
            format!("{:.0}", *value)
        };
        ui.label(RichText::new(value_text).color(theme.text_muted()).size(theme.font_size_small));
    });
    changed
}

/// Labeled slider PLUS a typed number box, for settings whose useful range is
/// far wider than one slider can show at a useful resolution.
///
/// Layout: `[settings_label][slider track][number box]`. The slider covers the
/// COMMON band (`slider_range`). The number box accepts anything from that
/// band's floor up to `hard_max`, including values the slider cannot reach:
/// drag it, or click it and type. Past the band the thumb pins at the track's
/// right edge and the box keeps showing the true value; clicking the track
/// afterwards pulls the value back into the band, which is a deliberate action
/// rather than a silent clamp.
///
/// WHY this exists rather than just widening the slider: the vegetation LOD
/// ranges are logarithmic in practice (grass is interesting from 12 m to 250 m,
/// tree models from 0 m to 2 km), and a slider stretched over the whole span
/// gives one pixel per several metres exactly where the defaults live. Operator
/// request, 2026-08-03: "sliders or maybe just number selectors so we can go to
/// any value to adjust the different ranges for LODs of trees/grass. Then I
/// wouldn't have to ask you to increase the ceiling."
///
/// `speed` is metres (or units) per pixel of drag on the number box.
pub fn labeled_slider_entry(
    ui: &mut Ui,
    theme: &Theme,
    label: &str,
    value: &mut f32,
    slider_range: std::ops::RangeInclusive<f32>,
    hard_max: f32,
    speed: f32,
) -> bool {
    let mut changed = false;
    let lo = *slider_range.start();
    let hi = hard_max.max(*slider_range.end());
    settings_row(ui, theme, label, |ui| {
        // The number box is the wide-range control, so it gets fixed room and
        // the slider takes what is left (same reserve trick as labeled_slider,
        // which exists because the value text used to paint over the track).
        const ENTRY_RESERVE: f32 = 92.0;
        if custom_slider_capped(ui, theme, value, slider_range.clone(), ENTRY_RESERVE) {
            changed = true;
        }
        let mut typed = *value;
        let resp = ui.add(
            egui::DragValue::new(&mut typed)
                .speed(speed as f64)
                .range(lo..=hi)
                .max_decimals(2),
        );
        let resp = hint::apply_pending(ui, resp);
        if resp.changed() && (typed - *value).abs() > f32::EPSILON {
            *value = typed;
            changed = true;
        }
    });
    changed
}

/// Like custom_slider but reserves `reserve_right` pixels of horizontal
/// space (for a trailing value label / icon / etc). Returns true if changed.
pub fn custom_slider_capped(
    ui: &mut Ui,
    theme: &Theme,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    reserve_right: f32,
) -> bool {
    let avail = ui.available_width();
    let target_w = (avail - reserve_right).max(60.0).min(250.0);
    custom_slider_with_width(ui, theme, value, range, target_w)
}

/// Add an `egui::Slider` in the house look. EVERY plain egui slider in the
/// app goes through here (`tests/theme_token_lint.rs` fails on one that does
/// not), for the times the house `custom_slider` is not enough: integer
/// ranges, suffixes, logarithmic ranges, a value box beside the track.
///
/// Why a wrapper rather than one line in `Theme::apply_to_egui`: egui paints a
/// slider's rail, and its knob at rest, from `widgets.inactive.bg_fill`, and
/// that same field is the resting fill of every egui checkbox and radio
/// button. The theme keeps it at `bg_card` so those boxes stay flat and dark
/// like the house `custom_checkbox`, which on the near-black panels made the
/// rail invisible: an egui slider drew as a lone hollow circle that read as a
/// radio button (Cloud dev, Governance, Studio, Construction, found in the
/// 2026-09-27 snapshot review). Scoping the change to the slider is the only
/// way to fix the rail without restyling 90-odd checkboxes and radios.
///
/// Look, all from theme tokens: the rail in `slider_track` at
/// `slider_track_height`, the part left of the knob filled with the accent
/// (egui's trailing fill reads `selection.bg_fill`), and the knob a
/// `slider_track` disc ringed in `text_secondary` (egui's inactive stroke).
pub fn slider(ui: &mut Ui, theme: &Theme, slider: egui::Slider<'_>) -> egui::Response {
    ui.scope(|ui| {
        ui.visuals_mut().widgets.inactive.bg_fill = theme.slider_track();
        ui.visuals_mut().selection.bg_fill = theme.accent();
        ui.spacing_mut().slider_rail_height = theme.slider_track_height;
        // egui sizes a slider by the interact height: a finger's on a phone (widgets/touch.rs), egui's
        // own elsewhere.
        let finger = touch::min(ui).y;
        let interact = &mut ui.spacing_mut().interact_size;
        interact.y = interact.y.max(finger);
        ui.add(slider.trailing_fill(true))
    })
    .inner
}

/// Custom checkbox with visible border when unchecked.
/// Returns true if value changed.
pub fn custom_checkbox(ui: &mut Ui, theme: &Theme, value: &mut bool) -> bool {
    let size = theme.checkbox_size;
    // On a phone the place a finger taps is the touch size (widgets/touch.rs, BUG-452: the box
    // alone was 16 points square, under a finger's 44), with the box drawn at its own size in the
    // middle of it; elsewhere the box's own size, exactly as before.
    let (place, response) = ui.allocate_exact_size(Vec2::splat(checkbox_place(ui, theme)), Sense::click());
    let rect = Rect::from_center_size(place.center(), Vec2::splat(size));
    let response = hint::apply_pending(ui, response);

    if response.clicked() {
        *value = !*value;
    }
    let name = hint::pending_name(ui).unwrap_or_default();
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *value, &name));
    focus_ring(ui, theme, &response);

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let rounding = CornerRadius::same(3);

        if *value {
            // Checked: filled accent background + checkmark
            painter.rect_filled(rect, rounding, theme.accent());

            // Draw checkmark
            let check_color = theme.text_on_accent();
            let cx = rect.center().x;
            let cy = rect.center().y;
            let s = size * 0.25;
            let points = [
                egui::pos2(cx - s, cy),
                egui::pos2(cx - s * 0.3, cy + s * 0.7),
                egui::pos2(cx + s, cy - s * 0.6),
            ];
            painter.line_segment([points[0], points[1]], Stroke::new(2.0_f32, check_color));
            painter.line_segment([points[1], points[2]], Stroke::new(2.0_f32, check_color));
        } else {
            // Unchecked: a clearly visible outline. Uses text_muted, not the
            // card border token, because on a dark panel the border token is
            // near-invisible and an unchecked box reads as empty space
            // (operator: "the outline of the setting is also black or very dark
            // gray, hard to read"). A faint fill lifts it off the background too.
            painter.rect_filled(rect, rounding, theme.bg_tertiary());
            painter.rect_stroke(rect, rounding, Stroke::new(1.5_f32, theme.text_muted()), egui::epaint::StrokeKind::Outside);
        }
    }

    response.clicked()
}

/// Toggle switch with label and visible checkbox. Returns true if value changed.
///
/// The label column is `settings_label_width` wide so toggles line up with the
/// other settings rows, EXCEPT where that would push the box off the edge: in a
/// narrow side panel the column shrinks to what is left beside the box and the
/// label wraps inside it. A fixed 200 px column cut the box off in Studio's
/// 220 px right panel and in the Maps station row (2026-09-27 snapshot
/// review). Wide pages lay out exactly as before.
/// The square a checkbox takes: its own size, or a finger's on a phone ([`custom_checkbox`]).
fn checkbox_place(ui: &Ui, theme: &Theme) -> f32 {
    touch::target(ui.ctx()).map_or(theme.checkbox_size, |t| t.max(theme.checkbox_size))
}

pub fn toggle(ui: &mut Ui, theme: &Theme, label: &str, value: &mut bool) -> bool {
    // The box's unchecked outline is stroked OUTSIDE its rect (1.5 px), so
    // leave 2 px for it or a box flush with the panel edge loses its right side.
    let box_w = checkbox_place(ui, theme) + ui.spacing().item_spacing.x + 2.0;
    let room = ui.available_width() - box_w;
    // Its words are the switch's own: a click on them flips it (`row_words`, 2026-12-18).
    if room >= theme.settings_label_width {
        let mut changed = false;
        let words = labelled_row(ui, theme, label, true, |ui| {
            changed = custom_checkbox(ui, theme, value);
        });
        if words.clicked() {
            *value = !*value;
            changed = true;
        }
        return changed;
    }
    // As wide as the row, so in a row that wraps it takes a line of its own (BUG-697).
    wrap_before(ui, room + box_w);
    let label_w = room.max(40.0);
    let mut changed = false;
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(label_w, ui.spacing().interact_size.y),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(label_w);
                ui.set_max_width(label_w);
                if row_words(ui, theme, label, true).clicked() {
                    *value = !*value;
                    changed = true;
                }
            },
        );
        changed |= custom_checkbox(ui, theme, value);
    });
    changed
}

/// Progress bar (0.0 to 1.0).
pub fn progress_bar(ui: &mut Ui, theme: &Theme, progress: f32, label: Option<&str>) {
    let bar = egui::ProgressBar::new(progress.clamp(0.0, 1.0))
        .fill(theme.accent());
    let bar = if let Some(text) = label {
        bar.text(text)
    } else {
        bar
    };
    ui.add(bar);
}

/// One compact stat row: `name · value · thin bar`, all on ONE line (replacing the
/// old two-row "label, then a tall ProgressBar below"). The name + value columns
/// have fixed shared widths (so stacked rows align into columns); the value is
/// right-aligned (numbers line up); the bar is a thin 6px fill taking the rest of
/// the width. Call several in a vertical for an aligned "stat table". Reusable
/// anywhere a 0..1 stat needs a compact row (vitals, later the inventory tree, …).
pub fn stat_row(
    ui: &mut Ui,
    theme: &Theme,
    name: &str,
    value: &str,
    value_color: egui::Color32,
    frac: f32,
    fill: egui::Color32,
) {
    ui.horizontal(|ui| {
        let h = theme.font_size_body + 2.0;
        ui.allocate_ui_with_layout(
            egui::vec2(theme.stat_name_width, h),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.label(
                    egui::RichText::new(name)
                        .color(theme.text_secondary())
                        .size(theme.font_size_small),
                );
            },
        );
        ui.allocate_ui_with_layout(
            egui::vec2(theme.stat_value_width, h),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                ui.label(
                    egui::RichText::new(value)
                        .color(value_color)
                        .size(theme.font_size_small),
                );
            },
        );
        // Capped width (theme.status_bar_width, default 200px) so the bars stay a
        // tidy fixed column instead of spanning the panel (operator 2026-06-08).
        ui.add(
            egui::ProgressBar::new(frac.clamp(0.0, 1.0))
                .fill(fill)
                .desired_height(theme.status_bar_height)
                .desired_width(theme.status_bar_width),
        );
    });
}

/// A square +/- stepper button with state-driven colours: an enabled "+" gets a
/// green border + very-dark-green fill + white glyph; an enabled "-" the same in
/// red; a DISABLED button is flat dark gray (glyph included). Width = height (a
/// square). Returns true on a click while enabled.
pub fn stepper_button(
    ui: &mut Ui,
    theme: &Theme,
    symbol: &str,
    enabled: bool,
    positive: bool,
) -> bool {
    // Slim square sized to the compact-button height so the +/- match the garden's
    // inline buttons (operator 2026-06-08).
    let s = theme.compact_button_height;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(s, s), egui::Sense::click());
    let resp = hint::apply_pending(ui, resp);
    let (border, fill, fg) = if !enabled {
        (theme.text_muted(), theme.bg_secondary(), theme.text_muted())
    } else if positive {
        let g = theme.success();
        let dark = egui::Color32::from_rgb(g.r() / 5, g.g() / 5, g.b() / 5); // theme-exempt: very-dark fill derived from the success token, not a literal
        (g, dark, theme.text_primary())
    } else {
        let r = theme.danger();
        let dark = egui::Color32::from_rgb(r.r() / 5, r.g() / 5, r.b() / 5); // theme-exempt: very-dark fill derived from the danger token, not a literal
        (r, dark, theme.text_primary())
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(3),
        fill,
        egui::Stroke::new(1.5_f32, border),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        symbol,
        egui::FontId::proportional(theme.font_size_body),
        fg,
    );
    enabled && resp.clicked()
}

/// A node in a [`tree_list`] — the uniform recursive container model: a node carries
/// an optional `detail` value and any number of child nodes. A "container" is a node
/// with children; an "item" is a leaf. The same shape serves your inventory, a
/// vehicle's hold, a home's rooms — anything nested, any depth.
#[derive(Debug, Clone, Default)]
pub struct TreeNode {
    /// Selection id — empty means the row isn't clickable. For a backpack item this
    /// is its slot index; clicking it is how the caller drives the item detail panel.
    pub id: String,
    pub label: String,
    /// Right-aligned secondary text (quantity, weight, location, …). Empty = none.
    pub detail: String,
    /// Optional colour swatch painted before the label — caller-resolved (e.g. by
    /// entity/kind) so the tree is scannable at a glance. `None` = no swatch.
    pub color: Option<Color32>,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn leaf(label: impl Into<String>, detail: impl Into<String>) -> Self {
        Self { id: String::new(), label: label.into(), detail: detail.into(), color: None, children: Vec::new() }
    }
    /// A clickable leaf — clicking it makes [`tree_list`] return `id`.
    pub fn selectable(id: impl Into<String>, label: impl Into<String>, detail: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), detail: detail.into(), color: None, children: Vec::new() }
    }
    pub fn branch(label: impl Into<String>, detail: impl Into<String>, children: Vec<TreeNode>) -> Self {
        Self { id: String::new(), label: label.into(), detail: detail.into(), color: None, children }
    }
    /// Attach a colour swatch (builder).
    pub fn with_color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }
}

fn tree_detail(ui: &mut Ui, theme: &Theme, detail: &str) {
    if !detail.is_empty() {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(detail)
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
        });
    }
}

/// Render ONE leaf row (swatch + name cell + inline detail), clickable when it
/// carries an id. Shared by the single-column path and the multi-column grid, so a
/// big flat list of leaves (dozens of seeds) can flow into columns instead of one
/// very tall column. The inline expand-card is rendered by the CALLER (under the
/// row in single-column, below the grid in multi-column).
fn leaf_row(ui: &mut Ui, theme: &Theme, node: &TreeNode, selected: &str, clicked: &mut Option<String>) {
    ui.horizontal(|ui| {
        paint_swatch(ui, node.color);
        row_cell(ui, theme.cell_name_width, |ui| {
            if node.id.is_empty() {
                ui.label(egui::RichText::new(&node.label).color(theme.text_primary()));
            } else if ui
                .selectable_label(
                    selected == node.id,
                    egui::RichText::new(&node.label).color(theme.text_primary()),
                )
                .clicked()
            {
                *clicked = Some(node.id.clone());
            }
        });
        if !node.detail.is_empty() {
            ui.label(
                egui::RichText::new(&node.detail)
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
        }
    });
}

fn container_node(
    ui: &mut Ui,
    theme: &Theme,
    node: &TreeNode,
    selected: &str,
    clicked: &mut Option<String>,
    default_open: bool,
    force: Option<bool>,
    inline: &mut dyn FnMut(&mut Ui, &str),
) {
    if node.children.is_empty() {
        leaf_row(ui, theme, node, selected, clicked);
        // Inline EXPAND-IN-PLACE body (operator 2026-06-08: "click an item row to
        // expand in place ... instead of a popup/top detail"). When this leaf is the
        // selected one, render its detail card directly under the row, indented so it
        // visually belongs to the row above. `inline` is a no-op for trees that don't
        // use it (e.g. the plain `tree_list`).
        if !node.id.is_empty() && selected == node.id {
            ui.indent(("inline_body", &node.id), |ui| inline(ui, &node.id));
        }
    } else {
        // A branch IS the universal [`expandable_row`] (v0.414 — same persisted
        // collapse state, same Collapse/Expand-all `force`, one nesting primitive
        // across the app). Header clicks on a selectable container land in a local
        // and merge into `clicked` after the call, because the body closure needs
        // `clicked` itself for the recursion.
        let mut header_clicked: Option<String> = None;
        expandable_row(
            ui,
            "tree_node",
            default_open,
            force,
            |ui| {
                paint_swatch(ui, node.color);
                // A container header is itself SELECTABLE when it carries an id (so a
                // garden plot / tower can be picked, not only expanded); plain label
                // otherwise. The collapse triangle stays an independent control.
                if node.id.is_empty() {
                    ui.label(egui::RichText::new(&node.label).color(theme.text_primary()).strong());
                } else if ui
                    .selectable_label(
                        selected == node.id,
                        egui::RichText::new(&node.label).color(theme.text_primary()).strong(),
                    )
                    .clicked()
                {
                    header_clicked = Some(node.id.clone());
                }
                tree_detail(ui, theme, &node.detail);
            },
            |ui| {
                // If this container holds MANY leaf items (e.g. dozens of seeds),
                // flow them into columns so it does not become one very tall column;
                // the selected item's inline card renders full-width below the grid.
                // Mixed or few children recurse sequentially as before.
                let all_leaves = node.children.iter().all(|c| c.children.is_empty());
                if all_leaves && node.children.len() > 12 {
                    let avail = ui.available_width();
                    let ncols = (avail / 260.0).floor().clamp(2.0, 4.0) as usize;
                    ui.columns(ncols, |cols| {
                        for (j, child) in node.children.iter().enumerate() {
                            leaf_row(&mut cols[j % ncols], theme, child, selected, clicked);
                        }
                    });
                    if !selected.is_empty() {
                        if let Some(sel) = node.children.iter().find(|c| selected == c.id) {
                            ui.indent(("inline_body", &sel.id), |ui| inline(ui, &sel.id));
                        }
                    }
                } else {
                    for (j, child) in node.children.iter().enumerate() {
                        ui.push_id(j, |ui| {
                            container_node(ui, theme, child, selected, clicked, default_open, force, inline)
                        });
                    }
                }
            },
        );
        if header_clicked.is_some() {
            *clicked = header_clicked;
        }
    }
}

/// Paint a small colour swatch before a tree row's label (skipped when `None`).
/// Vertically centred with the row by the horizontal layout's default align.
fn paint_swatch(ui: &mut Ui, color: Option<Color32>) {
    if let Some(c) = color {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(2), c);
        ui.add_space(4.0);
    }
}

/// Render a list of [`TreeNode`] roots as an expand/collapse tree — the reusable
/// nested container/inventory view. Branches use egui's persistent collapsing state
/// (open by default, child indentation handled for us); leaves are rows, clickable if
/// they carry an `id`. Returns the id of a leaf clicked this frame. The SAME widget
/// renders a real inventory or any sim entity's — the caller just hands it a different
/// root, which is how Real and Sim stay structurally separate (different pages, same
/// widget). `selected` highlights the current selection.
pub fn tree_list(ui: &mut Ui, theme: &Theme, roots: &[TreeNode], selected: &str) -> Option<String> {
    tree_list_ex(ui, theme, roots, selected, true, None, &mut |_, _| {})
}

/// [`tree_list`] with explicit collapse control: `default_open` sets the initial
/// state of branches that have no stored state yet (the "Start collapsed"
/// preference passes `false`); `force` overrides EVERY branch open/closed for this
/// frame (the Collapse-all / Expand-all buttons), after which the state persists
/// until the next manual toggle.
pub fn tree_list_ex(
    ui: &mut Ui,
    theme: &Theme,
    roots: &[TreeNode],
    selected: &str,
    default_open: bool,
    force: Option<bool>,
    // Renders the inline expand-in-place body for the SELECTED leaf (called with its
    // id). Pass `&mut |_, _| {}` for a plain tree with no inline detail.
    inline: &mut dyn FnMut(&mut Ui, &str),
) -> Option<String> {
    let mut clicked = None;
    // If the ROOTS are a big flat list of leaves (the flat backpack fallback, when the
    // entity spine isn't loaded), flow them into columns too -- the same treatment a
    // leaf-heavy CONTAINER gets in container_node -- so the layout doesn't depend on
    // whether the spine loaded. The selected item's inline card renders below the grid.
    let all_leaf_roots = roots.iter().all(|n| n.children.is_empty());
    if all_leaf_roots && roots.len() > 12 {
        let avail = ui.available_width();
        let ncols = (avail / 260.0).floor().clamp(2.0, 4.0) as usize;
        ui.columns(ncols, |cols| {
            for (i, node) in roots.iter().enumerate() {
                leaf_row(&mut cols[i % ncols], theme, node, selected, &mut clicked);
            }
        });
        if !selected.is_empty() {
            if let Some(sel) = roots.iter().find(|n| selected == n.id) {
                ui.indent(("inline_body", &sel.id), |ui| inline(ui, &sel.id));
            }
        }
        return clicked;
    }
    for (i, node) in roots.iter().enumerate() {
        ui.push_id(i, |ui| {
            container_node(ui, theme, node, selected, &mut clicked, default_open, force, inline)
        });
    }
    clicked
}

/// A single EXPANDABLE ROW — the universal nesting primitive (operator 2026-06-08:
/// "this nesting style ... should be a universal widget with configurable columns
/// per implementation"). The `header` closure renders the row's content (e.g. a set
/// of fixed-width column cells + inline buttons); clicking the row's triangle toggles
/// the `body` (e.g. nested expandable rows, or a multi-row detail card). `default_open`
/// + `force` wire it to the standard Collapse/Expand/Start-collapsed controls (pass
/// the page's tree_default_open / tree_force). COMPOSE them to any depth: a group row
/// whose body is more `expandable_row`s, whose bodies are detail cards. Reusable across
/// the app (garden towers/slots, mining, the inventory tree, future sections).
pub fn expandable_row(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    default_open: bool,
    force: Option<bool>,
    header: impl FnOnce(&mut Ui),
    body: impl FnOnce(&mut Ui),
) {
    let id = ui.make_persistent_id(id_salt);
    expandable_row_id(ui, id, default_open, force, header, body);
}

/// [`expandable_row`] with its id already made (2026-10-31). A caller that reads the row's open
/// state before drawing it (the Avatar page's Garden groups, to skip a group while it is off
/// screen: `widgets/offscreen.rs`) makes the id once, with `ui.make_persistent_id` in the Ui the
/// row belongs to, and passes it here, so both always name the same row.
pub fn expandable_row_id(
    ui: &mut Ui,
    id: egui::Id,
    default_open: bool,
    force: Option<bool>,
    header: impl FnOnce(&mut Ui),
    body: impl FnOnce(&mut Ui),
) {
    let mut state =
        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, default_open);
    if let Some(open) = force {
        state.set_open(open);
    }
    state.show_header(ui, |ui| header(ui)).body(|ui| body(ui));
}

/// A fixed-width cell for an [`expandable_row`] header (or any aligned column row):
/// allocates exactly `width` and renders `content` left-aligned + clipped, so stacked
/// rows line up into columns without an egui::Grid (which can't host an inline
/// expanding body). Pair several for a configurable-column row.
pub fn row_cell(ui: &mut Ui, width: f32, content: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(
        Vec2::new(width, ui.spacing().interact_size.y),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_clip_rect(ui.max_rect());
            content(ui);
        },
    );
}

/// A deterministic, pleasant color derived from a seed string (e.g. a plant id
/// or category). The same seed always yields the same hue, so a species keeps a
/// stable colour everywhere it appears. Pure FNV-1a-hash → HSV→RGB math — this
/// is an INFINITE, data-seeded palette (one colour per arbitrary id), not a
/// fixed brand colour, so no theme token applies (the args are computed, so the
/// theme-token lint doesn't flag the `from_rgb`). Use for placeholder image
/// tiles, category swatches, avatar fallbacks — anywhere you need "a colour for
/// this thing" without a curated palette.
pub fn swatch_color(seed: &str) -> Color32 {
    // FNV-1a over the bytes — cheap, stable, std-only, well-spread across hues.
    let mut h: u32 = 2166136261;
    for b in seed.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(16777619);
    }
    let hue = (h % 360) as f32;
    let s = 0.55_f32; // muted, so light text reads on top
    let l = 0.42_f32;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = if hue < 60.0 {
        (c, x, 0.0)
    } else if hue < 120.0 {
        (x, c, 0.0)
    } else if hue < 180.0 {
        (0.0, c, x)
    } else if hue < 240.0 {
        (0.0, x, c)
    } else if hue < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    Color32::from_rgb(((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8) // theme-exempt: FNV-1a hash to HSV-to-RGB, an infinite data-seeded palette (one color per arbitrary id)
}

/// A colored placeholder tile for "image / 3D model goes here" slots — a rounded
/// square filled with `color` (typically [`swatch_color`] of the item's id) with
/// `glyph` (e.g. a plant's initial) centered in white. Stands in until a real
/// image/model loads; reusable for garden slots, market listings, avatars, etc.
pub fn placeholder_tile(ui: &mut Ui, theme: &Theme, color: Color32, size: f32, glyph: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let rounding = CornerRadius::same(theme.border_radius_lg as u8);
    ui.painter().rect_filled(rect, rounding, color);
    ui.painter().rect_stroke(
        rect,
        rounding,
        Stroke::new(1.0_f32, theme.border()),
        egui::StrokeKind::Inside,
    );
    if !glyph.is_empty() {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            egui::FontId::proportional(size * 0.46),
            Color32::WHITE,
        );
    }
}

/// A collapsible MAIN-SECTION header (operator 2026-06-08: "every section
/// collapsible + more defined, with the standard Collapse/Expand/Start-collapsed
/// on ALL nested lists"). Draws `title` as a heading with a painted triangle
/// (▶ collapsed / ▼ open — a SHAPE, not a font glyph, so it never renders as
/// tofu) and returns whether the section is OPEN. The caller guards its body
/// with `if section_header(..) { ...body... }`, so the body stays in the caller's
/// scope — no body closure, no re-borrowing of the page's `action_*` locals. The
/// open-state persists per `id_salt` in egui memory; `force` wires the global
/// Collapse-all / Expand-all / Start-collapsed controls (pass the page's
/// `tree_force`) so one control set drives every section + nested tree at once.
/// (Distinct from [`section_header`] — a non-collapsible heading — and from
/// [`collapsible_section`], which takes a body CLOSURE; this one is closure-free
/// and returns the open-state so the caller guards its own body with an `if`.)
pub fn section_disclosure(
    ui: &mut Ui,
    theme: &Theme,
    id_salt: impl egui::AsIdSalt,
    title: &str,
    force: Option<bool>,
) -> bool {
    let id = ui.make_persistent_id(id_salt);
    // Persisted open-state (defaults open). A global Collapse/Expand click
    // (`force`) overrides it this frame AND is written back so it sticks.
    let mut open = ui.data_mut(|d| *d.get_temp_mut_or(id, true));
    if let Some(f) = force {
        open = f;
    }
    let sz = theme.font_size_heading;
    let row = ui.horizontal(|ui| {
        let (tri_rect, _) = ui.allocate_exact_size(Vec2::splat(sz), Sense::hover());
        // A small triangle pointing right (collapsed) or down (open). Painted as
        // a filled polygon so glyph-font coverage is irrelevant.
        let ctr = tri_rect.center();
        let r = sz * 0.28;
        let pts = if open {
            vec![
                ctr + Vec2::new(-r, -r * 0.6),
                ctr + Vec2::new(r, -r * 0.6),
                ctr + Vec2::new(0.0, r * 0.8),
            ]
        } else {
            vec![
                ctr + Vec2::new(-r * 0.6, -r),
                ctr + Vec2::new(-r * 0.6, r),
                ctr + Vec2::new(r * 0.8, 0.0),
            ]
        };
        ui.painter().add(egui::Shape::convex_polygon(pts, theme.text_secondary(), Stroke::NONE));
        // NOT selectable: egui labels default to text selection, and a
        // selectable label takes the press for a selection drag, so clicking
        // the section's TITLE did nothing (only the triangle toggled; the
        // runtime verifier saw the Text cursor over "Status" and no change,
        // 2026-09-16). The title is a control here, not prose: the whole row
        // below is the click target and the title must be part of it.
        ui.add(egui::Label::new(RichText::new(title).size(sz).color(theme.text_primary())).selectable(false));
    });
    let resp = row.response.interact(Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        open = !open;
    }
    ui.data_mut(|d| d.insert_temp(id, open));
    open
}

/// State for a [`lockable_gate`] — kept per-section in GuiState, IN MEMORY ONLY
/// (never persisted), so an app restart re-locks everything.
#[derive(Debug, Default, Clone)]
pub struct LockState {
    /// Currently unlocked (body shown). Cleared on Lock / restart.
    pub unlocked: bool,
    /// Passphrase entry buffer (cleared on successful unlock / on Lock).
    pub input: String,
    /// Reveal the passphrase characters — the header's Show/Hide toggle.
    pub show: bool,
    /// The last unlock attempt failed (shows a hint until the next attempt).
    pub error: bool,
}

/// A private-section gate: collapsed + **locked** by default, with the body
/// rendered by the caller ONLY when this returns `true`. The locked header is
/// `[Title]  [Show/Hide]  [Unlock]  [passphrase entry — fills the rest]`; once
/// unlocked it shows the title + a `[Lock]` button (Lock = collapse = re-lock,
/// the "locked when not actively in use" model). `verify` is the caller's
/// passphrase check (e.g. decrypt the vault) — the widget never handles the
/// secret beyond the typed input, and nothing is persisted, so this is safe for
/// crypto keys / identity / recovery data. All labels are plain text (no glyphs
/// that could render as tofu in the bundled font).
pub fn lockable_gate(
    ui: &mut Ui,
    theme: &Theme,
    lock: &mut LockState,
    title: &str,
    verify: impl Fn(&str) -> bool,
) -> bool {
    if lock.unlocked {
        ui.horizontal(|ui| {
            ui.label(RichText::new(title).strong().color(theme.text_primary()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(humanity_core::i18n::t("lock_gate.lock")).clicked() {
                    lock.unlocked = false;
                    lock.input.clear();
                    lock.error = false;
                }
            });
        });
        ui.separator();
        return true;
    }

    ui.horizontal(|ui| {
        ui.label(RichText::new(title).strong().color(theme.text_primary()));
        ui.add_space(8.0);
        let show_label = if lock.show { humanity_core::i18n::t("secret_field.hide") } else { humanity_core::i18n::t("secret_field.show") };
        if ui.button(show_label).clicked() {
            lock.show = !lock.show;
        }
        let unlock_clicked = ui.button(humanity_core::i18n::t("passphrase.unlock")).clicked();
        let resp = ui.add(
            egui::TextEdit::singleline(&mut lock.input)
                .password(!lock.show)
                .hint_text(humanity_core::i18n::t("lock_gate.passphrase"))
                .desired_width(ui.available_width()),
        );
        // On a phone, a password keyboard with no suggestions and no learning (BUG-461).
        crate::gui::text_input::mark_private(ui.ctx(), resp.id);
        let submit = unlock_clicked
            || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
        if submit {
            if verify(&lock.input) {
                lock.unlocked = true;
                lock.input.clear();
                lock.error = false;
            } else {
                lock.error = true;
            }
        }
    });
    if lock.error {
        ui.label(
            RichText::new(humanity_core::i18n::t("lock_gate.wrong"))
                .size(theme.font_size_small)
                .color(theme.danger()),
        );
    }
    false
}

/// One entry in a [`section_nav`] sidebar / table-of-contents. Carries a stable
/// `id` (returned on click), a display `label`, an `accent` colour (used for the
/// active-row tint and the optional group-header dot), and an optional `group`
/// header rendered above this item when it opens a new group.
#[derive(Debug, Clone)]
pub struct SectionNavItem {
    pub id: String,
    pub label: String,
    pub accent: Color32,
    /// `Some(header)` renders an uppercase group header (with an `accent` dot)
    /// above this item — set it on the FIRST item of each group.
    pub group: Option<String>,
    /// The row's plain-language hint, by its key in `data/i18n/` (`.hint`).
    pub hint: Option<String>,
}

impl SectionNavItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>, accent: Color32) -> Self {
        Self { id: id.into(), label: label.into(), accent, group: None, hint: None }
    }
    /// What this section holds, in plain words, shown when the pointer rests
    /// on the row (`widgets/hint.rs`, the person's hint mode decides).
    pub fn hint(mut self, key: impl Into<String>) -> Self {
        self.hint = Some(key.into());
        self
    }
    /// Open a new group, with `header` shown above this item.
    pub fn group(mut self, header: impl Into<String>) -> Self {
        self.group = Some(header.into());
        self
    }
}

/// Universal section-nav sidebar / table-of-contents — the generalisation of the
/// Profile page's grouped section list, usable on ANY page. Renders an optional
/// `title`, then each item (with a group header where one opens), highlighting the
/// row whose id == `active`. Returns `Some(id)` when a row is clicked. The CALLER
/// owns the active-id state and decides what a click does — switch the shown
/// section, or scroll a long page to that section's anchor — so the same widget
/// drives a switcher page and an infinite-scroll TOC alike.
pub fn section_nav(
    ui: &mut Ui,
    theme: &Theme,
    title: Option<&str>,
    items: &[SectionNavItem],
    active: &str,
) -> Option<String> {
    let mut clicked = None;

    if let Some(t) = title {
        ui.label(RichText::new(t).size(theme.font_size_heading).color(theme.text_primary()));
        ui.add_space(theme.spacing_md);
    }

    let mut first_group = true;
    for item in items {
        // Group header — rendered when this item opens a new group.
        if let Some(header) = &item.group {
            if !first_group {
                ui.add_space(theme.spacing_sm);
            }
            first_group = false;
            ui.horizontal(|ui| {
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 4.0, item.accent);
                ui.label(
                    RichText::new(header)
                        .size(theme.font_size_small)
                        .color(item.accent)
                        .strong(),
                );
            });
            ui.add_space(theme.row_gap);
        }

        let width = ui.available_width();
        if section_button(ui, theme, item, item.id == active, width).clicked() {
            clicked = Some(item.id.clone());
        }
    }

    clicked
}

/// One section's row or chip in [`section_nav`] and [`section_nav_wrapped`]: the active one gets a
/// tinted fill and stroke from the item's accent (alpha-derived from the caller's colour, so no
/// hardcoded palette here), and its hint by key.
fn section_button(ui: &mut Ui, theme: &Theme, item: &SectionNavItem, is_active: bool, min_width: f32) -> egui::Response {
    let text_color = if is_active { Color32::WHITE } else { theme.text_muted() };
    let a = item.accent;
    let fill = if is_active {
        crate::gui::theme::translucent(a, 30)
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if is_active {
        Stroke::new(1.0_f32, crate::gui::theme::translucent(a, 100))
    } else {
        Stroke::NONE
    };
    let btn = egui::Button::new(
        RichText::new(&item.label).size(theme.font_size_body).color(text_color),
    )
    .fill(fill)
    .stroke(stroke)
    .corner_radius(CornerRadius::same(4))
    .min_size(Vec2::new(min_width, 28.0));
    let resp = ui.add(btn);
    match &item.hint {
        Some(key) => resp.hint_dyn(key),
        None => resp,
    }
}

/// [`section_nav`] laid out across, for a pane too short for a row per section (the Files page's
/// places when its panes are stacked on a tall window, 2026-11-03): each group on a wrapped line
/// of its own, its dot and heading in its accent first, then its sections as chips styled as
/// `section_nav`'s rows are. Returns `Some(id)` when one is clicked. The website's twin is the
/// `.files-places` row layout (web/shared/files-places.css).
pub fn section_nav_wrapped(ui: &mut Ui, theme: &Theme, items: &[SectionNavItem], active: &str) -> Option<String> {
    let mut clicked = None;
    let mut start = 0;
    while start < items.len() {
        // One group: this item and those after it until the next group opens.
        let mut end = start + 1;
        while end < items.len() && items[end].group.is_none() {
            end += 1;
        }
        ui.horizontal_wrapped(|ui| {
            let first = &items[start];
            if let Some(header) = &first.group {
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 4.0, first.accent);
                ui.label(RichText::new(header).size(theme.font_size_small).color(first.accent).strong());
            }
            for item in &items[start..end] {
                if section_button(ui, theme, item, item.id == active, 0.0).clicked() {
                    clicked = Some(item.id.clone());
                }
            }
        });
        start = end;
    }
    clicked
}

/// Tab bar. Updates active index, returns true if changed.
///
/// Uses the universal `Button` builder under the hood — every tab/nav button
/// across the app flows through the same widget. Edit `Button::show` once and
/// every tab updates: header menu, settings categories, marketplace filters,
/// chat channel switcher, all of them.
pub fn tab_bar(ui: &mut Ui, theme: &Theme, tabs: &[&str], active: &mut usize) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        for (i, tab) in tabs.iter().enumerate() {
            let is_active = i == *active;
            if Button::tab(tab, is_active).show(ui, theme) && !is_active {
                *active = i;
                changed = true;
            }
        }
    });
    changed
}

/// Role badge pill.
pub fn role_badge(ui: &mut Ui, theme: &Theme, role: &str) {
    let (color, letter) = match role {
        "admin" => (Theme::c32(&theme.badge_admin), "A"),
        "mod" => (Theme::c32(&theme.badge_mod), "M"),
        "verified" => (Theme::c32(&theme.badge_verified), "V"),
        "donor" => (Theme::c32(&theme.badge_donor), "D"),
        _ => return,
    };
    let text = RichText::new(letter).size(theme.font_size_small).color(Theme::ink_on(color));
    egui::Frame::NONE
        .fill(color)
        .corner_radius(CornerRadius::same(3))
        .inner_margin(Vec2::new(4.0, 1.0))
        .show(ui, |ui| { ui.label(text); });
}

// ─────────────────────── UNIVERSAL WIDGETS ───────────────────────
// Shared across all pages. Use these instead of building inline.

/// Colored badge pill. Replaces 20+ inline badge patterns across pages.
/// `text` is the display label, `color` is the badge background.
pub fn badge(ui: &mut Ui, theme: &Theme, text: &str, color: Color32) {
    egui::Frame::NONE
        .fill(color)
        .corner_radius(CornerRadius::same(theme.badge_radius as u8))
        .inner_margin(theme.badge_padding())
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(theme.small_size).color(Theme::ink_on(color)));
        });
}

/// Small badge variant (tighter padding).
pub fn badge_sm(ui: &mut Ui, theme: &Theme, text: &str, color: Color32) {
    egui::Frame::NONE
        .fill(color)
        .corner_radius(CornerRadius::same(theme.badge_radius as u8))
        .inner_margin(Vec2::new(4.0, 1.0))
        .show(ui, |ui| {
            // A badge is one word or two and never breaks: in a wrapping row
            // with little room left, a wrapping label split "Medium" into
            // "Medi / um" inside its pill (Tasks, 2026-09-27 snapshot review).
            ui.add(egui::Label::new(RichText::new(text).size(theme.small_size).color(Theme::ink_on(color))).extend());
        });
}

/// Label: Value detail row. Used in maps, inventory, crafting detail panels.
pub fn detail_row(ui: &mut Ui, theme: &Theme, label: &str, value: &str) {
    // Wrapped, so a long value breaks onto the next line instead of running off the page
    // (the Home page's loop rows ran past the window, 2026-10-12).
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(humanity_core::words::label_alone(label))
                .color(theme.text_secondary())
                .size(theme.small_size),
        );
        ui.label(
            RichText::new(value)
                .color(theme.text_primary())
                .size(theme.small_size),
        );
    });
}

/// Bold label: Value row (for headers/important stats).
pub fn detail_row_bold(ui: &mut Ui, theme: &Theme, label: &str, value: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(humanity_core::words::label_alone(label))
                .color(theme.text_secondary())
                .size(theme.body_size)
                .strong(),
        );
        ui.label(
            RichText::new(value)
                .color(theme.text_primary())
                .size(theme.body_size)
                .strong(),
        );
    });
}

/// Search bar with label. Returns true if the text changed.
///
/// The box is 200 points wide, or the width left beside its label where that is less (a phone held
/// upright, a page beside its categories): a wider box ran off the screen and widened every row
/// drawn under it with it (the Market directory's cards in the phone sweep, BUG-526). On a phone it
/// is a finger tall (`TouchField::touch`) and stays above the keyboard, as `search_bar::search_bar`.
pub fn search_bar(ui: &mut Ui, theme: &Theme, value: &mut String, hint: &str) -> bool {
    let before = value.clone();
    ui.horizontal(|ui| {
        ui.label(RichText::new(humanity_core::i18n::t("common.search_label")).color(theme.text_secondary()).size(theme.body_size));
        let width = ui.available_width().min(200.0).max(ui.spacing().interact_size.x);
        let resp = ui.add(
            egui::TextEdit::singleline(value)
                .touch(ui)
                .desired_width(width)
                .hint_text(hint),
        );
        crate::gui::visible_area::keep_in_view(ui, &resp);
        self::hint::apply_pending(ui, resp);
    });
    *value != before
}

/// Sidebar navigation with active-state highlighting.
/// Returns Some(index) if a new item was clicked.
///
/// Uses the universal `Button` builder — same styling rules as tabs and the
/// header menu. Active item flips to filled-accent automatically.
pub fn sidebar_nav(
    ui: &mut Ui,
    theme: &Theme,
    items: &[&str],
    active: usize,
) -> Option<usize> {
    let mut clicked = None;
    for (i, label) in items.iter().enumerate() {
        let is_active = i == active;
        if Button::tab(label, is_active).full_width().show(ui, theme) {
            clicked = Some(i);
        }
    }
    clicked
}

/// Horizontal category filter buttons. Returns Some(new_index) if changed.
///
/// Uses the universal `Button` builder with `Small` size and `active` state —
/// same look as tabs and the header menu but at filter-pill size.
pub fn category_filter(
    ui: &mut Ui,
    theme: &Theme,
    categories: &[&str],
    active: usize,
) -> Option<usize> {
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        for (i, cat) in categories.iter().enumerate() {
            let is_active = i == active;
            if Button::tab(cat, is_active)
                .size(ButtonSize::Small)
                .show(ui, theme)
            {
                clicked = Some(i);
            }
        }
    });
    clicked
}

/// Stat card for dashboards (label, big value, optional trend text, optional progress bar).
pub fn stat_card(
    ui: &mut Ui,
    theme: &Theme,
    label: &str,
    value: &str,
    trend: Option<&str>,
    progress: Option<f32>,
) {
    card(ui, theme, |ui| {
        ui.label(RichText::new(label).size(theme.small_size).color(theme.text_muted()));
        ui.label(RichText::new(value).size(theme.heading_size).color(theme.text_primary()).strong());
        if let Some(trend_text) = trend {
            let color = if trend_text.starts_with('+') { theme.success() } else { theme.danger() };
            ui.label(RichText::new(trend_text).size(theme.small_size).color(color));
        }
        if let Some(pct) = progress {
            progress_bar(ui, theme, pct, None);
        }
    });
}

/// Standard page frame. Use this instead of a hardcoded panel fill -- it reads
/// the `bg_panel` theme token, so the Settings colour editor restyles every page.
pub fn page_frame(theme: &Theme) -> egui::Frame {
    egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding)
}

/// Standard sidebar frame. Use this instead of a hardcoded sidebar fill -- it
/// reads the `bg_sidebar` theme token.
pub fn sidebar_frame(theme: &Theme) -> egui::Frame {
    egui::Frame::NONE.fill(theme.bg_sidebar()).inner_margin(theme.panel_margin)
}

/// Dark sidebar frame (for chat-style panels). Uses bg_sidebar_dark.
pub fn sidebar_dark_frame(theme: &Theme) -> egui::Frame {
    egui::Frame::NONE.fill(theme.bg_sidebar_dark()).inner_margin(0.0)
}

/// Section header with consistent styling across all pages.
pub fn section_header(ui: &mut Ui, theme: &Theme, text: &str) {
    ui.add_space(theme.section_gap);
    ui.label(
        RichText::new(text)
            .size(theme.heading_size)
            .color(theme.text_primary())
            .strong(),
    );
    ui.add_space(theme.row_gap);
}

/// Separator with theme-consistent spacing.
pub fn themed_separator(ui: &mut Ui, theme: &Theme) {
    ui.add_space(theme.section_gap);
    ui.separator();
    ui.add_space(theme.section_gap);
}

/// A 1px full-width divider that slowly cycles through the RGB hue spectrum —
/// drawn between main sections (operator 2026-06-08). Animated: requests a repaint
/// each frame. Reuses `row::rgb_from_time` (same hue helper as the nav separators);
/// the time is scaled so a full sweep takes ~40s ("slow").
pub fn rgb_section_divider(ui: &mut Ui, theme: &Theme) {
    let time = ui.input(|i| i.time);
    let color = row::rgb_from_time(time * 0.3);
    ui.add_space(theme.spacing_sm);
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, color);
    ui.add_space(theme.spacing_sm);
    ui.ctx().request_repaint(); // keep the colour animating
}


#[cfg(test)]
#[path = "settings_row_tests.rs"]
mod settings_row_tests;

#[cfg(test)]
mod slider_snap_tests {
    use super::slider_display_step;

    /// The whole point of the snap is that the STORED value equals the SHOWN
    /// value, so the gate is exactly that: simulate the drag write at many
    /// thumb positions across the real slider ranges Settings uses, format
    /// each result with `labeled_slider`'s own display rule, parse it back,
    /// and require a round trip with nothing lost. Before the snap this fails
    /// on nearly every position (0.6294372 displays as "0.63").
    #[test]
    fn a_dragged_value_survives_its_own_display_format() {
        // (min, max) of real Settings sliders: density 0.1..1, split_px 2..24,
        // fog 0..8, render distance 50..2000, card cutoff 100..3000.
        let ranges: [(f32, f32); 5] =
            [(0.1, 1.0), (2.0, 24.0), (0.0, 8.0), (50.0, 2000.0), (100.0, 3000.0)];
        for (min, max) in ranges {
            let step = slider_display_step(max);
            for i in 0..=1000 {
                let t = i as f32 / 1000.0;
                // The drag handler's write, verbatim.
                let raw = min + t * (max - min);
                let stored = ((raw / step).round() * step).clamp(min, max);
                // The value label's rule, verbatim from `labeled_slider`.
                let shown = if max <= 1.0 {
                    format!("{stored:.2}")
                } else if max <= 20.0 {
                    format!("{stored:.1}")
                } else {
                    format!("{stored:.0}")
                };
                let round_trip: f32 = shown.parse().unwrap();
                assert!(
                    (round_trip - stored).abs() < 1e-4,
                    "range {min}..{max} at t={t}: the slider stored {stored} \
                     but Settings displays \"{shown}\" - the stored value and \
                     the shown value are different numbers again. If the \
                     display rule in labeled_slider changed, change \
                     slider_display_step in the same commit.",
                );
                assert!(
                    (min..=max).contains(&stored),
                    "range {min}..{max} at t={t}: snap escaped the range ({stored})"
                );
            }
        }
    }
}
