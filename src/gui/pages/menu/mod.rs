//! THE MENU PAGE (docs/design/navigation-redesign.md section 4, rung 2, 2026-11-30): every page of
//! the app in one list, from the operator's words on his phone: "Let's turn the main menu into a
//! hamburger that's a table of contents like scrollable noncollapsible list. Like it takes up the
//! full screen since mobile phone screen space is so limited and people with bad eyesight will be
//! using it."
//!
//! - **A page of the app** (`GuiPage::Menu`), never a drawer or a popup: it takes the whole screen,
//!   its header has its own Back, and it is in the history (question 3, decided 2026-11-30 by the
//!   orchestrator on the operator's "get that menu fixed"). It opens as a step `From` the page under
//!   it, so Back, Escape and the phone's own Back button all return there; choosing a page takes the
//!   Menu's step away first ([`GuiState::leave_menu`]), so Back from the page chosen returns to the
//!   page the Menu was opened over, not to the Menu.
//! - **Chapters, nothing collapses**: each category of `data/gui/navigation.json` is a chapter, in
//!   the file's order (the order the two rows taught, Settings last), its own page first and then
//!   its row's pages, each a row a finger tall at least, its name at the heading size (about 1.4
//!   times the body text, the size section 3 asks for), its icon, and the page's plain-language
//!   hint under it. Then the chapters the file lists after the categories: **Help** (the guidance
//!   for the page the Menu was opened over, the keys list on a computer, Report a problem: where the
//!   "?" went) and **How buttons show** (three radio buttons, the breadcrumb's separator and which
//!   top bar). One scroll, no accordion, no More, no letter index.
//! - **Focus** (section 3): opened from the keyboard, the keyboard goes to the first row; closed
//!   while the keyboard was in it, it goes back to the Menu button (bar.rs).
//! - **The phone's own Back button** ([`phone_back`], engine/frame_keys.rs): closes what is open
//!   nearest first, the Menu and the chat's rooms list included (question 4, decided the same day).
//!
//! - **With the four corners** (corners.rs, 13.8 rung 1, a computer's choice): the top bar stays
//!   over the Menu (its Back is the Menu's, so the Menu draws no header of its own); a corner opens
//!   the Menu holding its realm alone, its groups and their pages A to Z in the language shown, then
//!   the chapters the file gives that realm (Help and How buttons show close System's: the corners
//!   have no Menu button, 13.19). Closed while the keyboard was in it, the keyboard goes back to the
//!   corner that opened it. With every realm (the Menu opened before the corners were chosen), each
//!   in turn, then every chapter.
//!
//! - **On a phone showing the realms** (the corners chosen, prefs.rs `realms_on`, 13.21): the Menu
//!   keeps its header and opens on the realm of the page under it; above the list the four realms
//!   stand as buttons in the corners' order, two by two ([`realm_grid`]), and a press lists that
//!   realm in place, as a corner does on a computer.
//!
//! Every word is a key; every row and radio has its hint by key and its screen-reader name; every
//! colour a theme token. The website mirrors this page next (section 11 of the design says what it
//! needs).

pub mod bar;
pub mod bell;
pub mod clock;
pub mod corners;
pub mod crumbs;
pub mod door;
pub mod language_button;
pub mod prefs;
pub mod prep_band;
// The pages folded together, as tabs in the top bar or a strip under it (13.23, 13.28).
pub mod parts_strip;
// A corner's pages as buttons (13.22, 2026-12-21).
pub mod realm_buttons;
pub mod size_button;
pub mod wip_badge;
mod word_button;

use egui::{CornerRadius, FontId, Frame, Id, Rect, RichText, Sense, Stroke, Vec2};
use humanity_core::i18n::{t, t_dyn, tf};

use crate::gui::navigation::{ChapterKind, Menu, NavButton};
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::hint::Hint;
use crate::gui::{GuiPage, GuiState, How, NavDisplayMode};

/// Set when the Menu was opened from the keyboard: its first row takes the keyboard.
const FOCUS_FIRST: &str = "menu_page_focus_first";
/// Set while the keyboard is inside the Menu page: the Menu button (or, with the corners, the corner
/// that opened it) takes it back when it closes.
const RETURN_FOCUS: &str = "menu_page_return_focus";

/// Open the Menu over the page on screen (the bar's Menu button, its "..." level). `keyboard`: it
/// was opened from the keyboard, so its first row takes the keyboard.
pub fn open(ctx: &egui::Context, state: &mut GuiState, keyboard: bool) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(FOCUS_FIRST), keyboard));
    // Every page, never one realm's (a corner opens one: corners.rs `open_realm`); on a phone showing
    // the realms, the realm of the page it opens over (13.21), every page from a page in none.
    state.shell.nav.realm = if corners::phone_realms(state) {
        let menu = crate::gui::navigation::menu();
        menu.realm_of(state.shell.active_page, &state.shell.active_dev_section).and_then(|i| menu.realms.get(i)).map(|r| r.id.clone())
    } else {
        None
    };
    if state.shell.active_page != GuiPage::Menu {
        state.go(GuiPage::Menu, How::From);
    }
}

/// Whether the Menu button should take the keyboard back (the Menu closed while the keyboard was in
/// it). Asked once by the button; the answer is used up.
pub(crate) fn take_return_focus(ctx: &egui::Context) -> bool {
    let id = Id::unique(RETURN_FOCUS);
    let back = ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    if back {
        ctx.data_mut(|d| d.insert_temp(id, false));
    }
    back
}

/// The page the Menu was opened over, and the Dev page's part then: the history's step before the
/// Menu's. None when the Menu is the first step (nothing under it).
fn under(state: &GuiState) -> Option<(GuiPage, String)> {
    if state.shell.active_page != GuiPage::Menu {
        return Some((state.shell.active_page, state.shell.active_dev_section.clone()));
    }
    let prev = state.shell.history.previous()?;
    let section = match &prev.at {
        crate::gui::history::At::Section(s) if prev.page == GuiPage::Dev => s.clone(),
        _ => state.shell.active_dev_section.clone(),
    };
    Some((prev.page, section))
}

/// Go where a row of the Menu says: the Menu's step goes first, then the page opens the way a menu
/// click opens it (escape_menu.rs `open`: a step beside the page you were on).
pub fn choose(state: &mut GuiState, b: &NavButton) {
    state.leave_menu();
    em::open(state, b);
}

/// THE PHONE'S OWN BACK BUTTON (engine/frame_keys.rs; Android gives it to winit as the "go back"
/// key, which egui does not read). Nearest first: an open popup or drop-down, the pinned help panel, the Menu page, the chat's own sheets on a phone (My code, the rooms list, the
/// People list: [`close_chat_sheet`]), then the history's Back. On
/// the title screen it does nothing; in the world it brings back the page left. True when it did
/// something. A device must confirm it: winit's mapping is read from its source, not seen on a
/// phone (docs/design/navigation-redesign.md section 10, question 4).
pub fn phone_back(ctx: &egui::Context, state: &mut GuiState) -> bool {
    if crate::gui::history::close_popup(ctx) {
        return true;
    }
    // The scanner, over every page while open: Back closes it and stops the camera (gui/scan/).
    if crate::gui::scan::close(state) {
        return true;
    }
    if state.shell.help_panel_pinned {
        state.shell.help_panel_pinned = false;
        return true;
    }
    match state.shell.active_page {
        GuiPage::Title => false,
        GuiPage::None => {
            state.leave_world();
            true
        }
        GuiPage::Menu => state.back(),
        GuiPage::Chat if close_chat_sheet(ctx) => true,
        GuiPage::Tasks if crate::gui::pages::tasks::close_details() => true,
        _ => state.back(),
    }
}

/// The chat's own sheets on a phone, nearest first, for [`phone_back`]: My code (a window over the
/// rest), the rooms list, the People list (BUG-449, 2026-12-01: Back with the People list or My code
/// up left Chat). True when one was up, now closed.
fn close_chat_sheet(ctx: &egui::Context) -> bool {
    use crate::gui::pages::chat;
    chat::people::my_code::close(ctx) || chat::close_rooms_list(ctx) || chat::people::close(ctx)
}

/// Draw the Menu page: its header (Back, the title; the chat button stands at its right edge, drawn by the
/// frame's top menu, escape_menu.rs) and the one scroll of chapters.
pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let menu = crate::gui::navigation::menu();
    // With the four corners the top bar stays over the Menu, its Back the Menu's.
    if !corners::on(state) {
        header(ctx, theme, state);
    }
    let focus_first = ctx.data(|d| d.get_temp::<bool>(Id::unique(FOCUS_FIRST))).unwrap_or(false);
    if focus_first {
        ctx.data_mut(|d| d.insert_temp(Id::unique(FOCUS_FIRST), false));
    }
    let under = under(state);
    // A flick keeps the list going and slows to a stop, unless Reduce motion is on (widgets/fling.rs,
    // 2026-12-01: on the operator's phone the list stopped dead where the finger lifted).
    let reduce = state.prefs.settings.reduce_motion;
    ctx.root_ui(|root| egui::CentralPanel::default().frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(egui::Margin::symmetric(8, 0))).show(root, |ui| {
        let scrolled = crate::gui::widgets::single_column::scroll(ui, theme, "menu_page_scroll", reduce, |ui| {
            list(ui, theme, state, &menu, under.as_ref(), focus_first);
        });
        // The scroll bar and the dragged content are Tab stops once the list overflows: named.
        crate::gui::widgets::hint::name_scroll_area(ui, scrolled.id, t("menu.scroll"), "menu.scroll_hint");
    }));
    // The keyboard inside the Menu: the Menu button takes it back when the Menu closes (bar.rs).
    let inside = ctx.memory(|m| m.focused()).is_some();
    ctx.data_mut(|d| d.insert_temp(Id::unique(RETURN_FOCUS), inside));
}

/// The Menu page's header: its Back (closing the Menu: the history's Back, so the page under it
/// comes back) and the title, a row of the top bar's height so the chat button centres in it.
fn header(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    ctx.root_ui(|root| egui::Panel::top("menu_page_header")
        .exact_size(em::primary_height(ctx, theme))
        .frame(Frame::NONE.fill(theme.bg_card()).inner_margin(egui::Margin::symmetric(8, 0)))
        .show_separator_line(false)
        .show(root, |ui| {
            let full = ui.max_rect();
            let bh = em::primary_button_height(ctx, theme);
            let size = theme.font_size_body;
            let words = t("nav.back");
            let tw = ui.painter().layout_no_wrap(words.to_string(), FontId::proportional(size), theme.text_primary()).size().x;
            let icon = theme.nav_icon_size;
            // At its end the language and the size of everything, left of the chat button (which the top menu
            // draws over this row): a phone's place for both (language_button.rs, size_button.rs).
            let before = |end: f32, w: f32| Rect::from_min_size(egui::pos2(end - em::CORNER_GAP - w, full.center().y - bh / 2.0), Vec2::new(w, bh));
            let scale = before(em::chat_button_rect(ctx, theme, state).left(), size_button::width(ctx, theme));
            let lang = before(scale.left(), language_button::width(ctx, theme));
            let room = lang.left() - em::CORNER_GAP;
            // Everything drawn large on a small phone: Back's arrow alone, and no title, before anything runs
            // over the two, which are the way back to a smaller size.
            let whole = (8.0 + icon + 6.0 + tw + 10.0).max(em::least_width(ctx));
            let spelled = full.left() + whole <= room;
            let w = if spelled { whole } else { (icon + 12.0).max(em::least_width(ctx) / ctx.zoom_factor()) };
            let r = Rect::from_min_size(egui::pos2(full.left(), full.center().y - bh / 2.0), Vec2::new(w, bh));
            let resp = em::named(ui.interact(r, Id::unique("menu_page_back"), Sense::click()), true, None, words);
            let fill = if resp.hovered() { theme.hover_over(theme.bg_secondary()) } else { theme.bg_secondary() };
            let p = ui.painter();
            p.rect_filled(r, CornerRadius::same(6), fill);
            if resp.hovered() {
                p.rect_stroke(r, CornerRadius::same(6), theme.hover_stroke(), egui::StrokeKind::Inside);
            }
            crate::gui::widgets::icons::paint_arrow_left(p, Rect::from_min_size(egui::pos2(r.left() + 6.0, r.center().y - icon / 2.0), Vec2::splat(icon)), theme.text_primary());
            if spelled {
                p.text(egui::pos2(r.left() + 8.0 + icon + 6.0, r.center().y), egui::Align2::LEFT_CENTER, words, FontId::proportional(size), theme.text_primary());
            }
            // Named over its hint only where the word is not written on it.
            let resp = if spelled { resp.hint("menu.back_hint") } else { resp.called(words).hint("menu.back_hint") };
            if resp.clicked() && !state.back() {
                // Nothing under the Menu (it was the first step): Home, the breadcrumb's home
                // category (the first category is Life since the order of 2026-12-11).
                let menu = crate::gui::navigation::menu();
                let home = menu.desktop.iter().find(|c| c.id == menu.file.breadcrumb.home).or(menu.desktop.first()).map(|c| c.button.clone());
                if let Some(b) = home {
                    choose(state, &b);
                }
            }
            let title = p.layout_no_wrap(t("menu.title").to_string(), FontId::proportional(theme.font_size_heading), theme.text_strong());
            if r.right() + 14.0 + title.size().x <= room {
                p.galley(egui::pos2(r.right() + 14.0, full.center().y - title.size().y * 0.5), title, theme.text_strong());
            }
            language_button::draw(ui, theme, state, lang, language_button::At::Bar(full.bottom()));
            size_button::draw(ui, theme, state, scale, language_button::At::Bar(full.bottom()));
        }));
    // On a phone showing the realms, in the colour of the realm listed (13.21).
    em::separator(ctx, theme, "menu_page_header_sep", state.acting.attack_pulse_active, corners::line(theme, state));
}

/// The list: where you are, the categories' chapters, then the chapters after them. With the corners
/// there is no "You are here" line (13.19): the Menu page is then a realm's table of contents, its
/// heading names the realm and its corner is lit, so a line naming the page it was opened over ("You
/// are here: Humanity · Chat" over Play's pages, the operator's screen of 2026-12-18) would say a
/// third thing, and the wrong one.
fn list(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, menu: &Menu, under: Option<&(GuiPage, String)>, focus_first: bool) {
    ui.add_space(theme.spacing_md);
    // The realms, by the corners on a computer or by the grid on a phone (13.21).
    let corners = corners::realms(state);
    let mut first = focus_first;
    if corners::phone_realms(state) {
        if let Some(id) = realm_grid(ui, theme, state, menu, std::mem::take(&mut first)) {
            corners::open_realm(state, &id);
        }
    }
    if let (false, Some((page, section))) = (corners, under) {
        let path = crumbs::crumbs(menu, *page, section);
        let sep = prefs::separator_text(menu, &state.shell.nav.separator);
        let words = tf("menu.you_are_here", &[("path", &crumbs::path_words(&path, sep))]);
        ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_secondary()));
    }
    let mut chosen: Option<NavButton> = None;
    // One realm's table of contents (a corner opened it), or every page.
    let one_realm = if corners { state.shell.nav.realm.as_deref().and_then(|id| menu.realm_index(id)) } else { None };
    if corners {
        realm_chapters(ui, theme, state.shell.nav.display, menu, under, one_realm, &mut first, &mut chosen);
    } else {
        let here = under.and_then(|(page, section)| menu.place_of(*page, section));
        for (ci, cat) in menu.desktop.iter().enumerate() {
            chapter_heading(ui, theme, t_dyn(&cat.button.label), em::colour(theme, cat));
            let own = std::iter::once((None, &cat.button));
            for (ii, b) in own.chain(cat.items.iter().enumerate().map(|(ii, b)| (Some(ii), b))) {
                let is_here = here == Some((ci, ii));
                let resp = page_row(ui, theme, state.shell.nav.display, b, is_here);
                if std::mem::take(&mut first) {
                    resp.request_focus();
                }
                if resp.clicked() {
                    chosen = Some(b.clone());
                }
            }
        }
    }
    // A realm's own table of contents ends in the chapters the file gives that realm (13.19: Help and
    // How buttons show close System's); every page has them all.
    let one_id = one_realm.map(|i| menu.realms[i].id.as_str());
    let after = menu.file.menu.chapters_after.iter().filter(|ch| one_id.is_none() || ch.realm.as_deref() == one_id);
    for ch in after {
        chapter_heading(ui, theme, t_dyn(&ch.label), theme.accent());
        ui.label(RichText::new(t_dyn(&ch.hint)).size(theme.font_size_body).color(theme.text_muted()));
        match ch.kind {
            ChapterKind::Help => help_chapter(ui, theme, state, under.map(|u| u.0)),
            ChapterKind::BarChoices => {
                if bar_choices(ui, theme, state) {
                    state.prefs.settings_dirty = true;
                }
            }
        }
    }
    ui.add_space(theme.spacing_md * 3.0);
    if let Some(b) = chosen {
        choose(state, &b);
    }
}

/// THE FOUR CORNERS' TABLE OF CONTENTS (corners.rs, 13.8 rung 1): with a realm chosen by its corner,
/// that realm alone: its name over a line in its colour, a line saying what it holds, then its groups
/// and their pages, A to Z in the language shown (corners.rs `sorted`). With none (the Menu button),
/// every realm in turn the same way, in the operator's order (Life, System, Play, Society).
#[allow(clippy::too_many_arguments)]
fn realm_chapters(ui: &mut egui::Ui, theme: &Theme, mode: NavDisplayMode, menu: &Menu, under: Option<&(GuiPage, String)>, one: Option<usize>, first: &mut bool, chosen: &mut Option<NavButton>) {
    let here = under.and_then(|(page, section)| menu.realm_button(*page, section)).map(|(_, b)| b.id.clone());
    let shown: Vec<usize> = match one {
        Some(i) => vec![i],
        None => {
            ui.label(RichText::new(t("realm.all_note")).size(theme.font_size_body).color(theme.text_muted()));
            (0..menu.realms.len()).collect()
        }
    };
    for ri in shown {
        let r = &menu.realms[ri];
        let c = corners::colour(theme, r);
        chapter_heading(ui, theme, t_dyn(&r.label), c);
        if one.is_some() {
            ui.label(RichText::new(corners::view_note(r)).size(theme.font_size_body).color(theme.text_muted()));
        }
        // What it opens with: the title screen, in System's (13.39).
        for b in &r.first {
            ui.add_space(theme.spacing_sm);
            if page_row(ui, theme, mode, b, false).clicked() {
                *chosen = Some(b.clone());
            }
        }
        for (words, items) in corners::sorted(r) {
            group_heading(ui, theme, words, c);
            for b in items {
                let resp = page_row(ui, theme, mode, b, here.as_deref() == Some(b.id.as_str()));
                if std::mem::take(first) {
                    resp.request_focus();
                }
                if resp.clicked() {
                    *chosen = Some(b.clone());
                }
            }
        }
    }
}

/// THE FOUR REALMS ON A PHONE (13.21, the operator, 2026-12-19: "Let's commit to the coloring on pages,
/// even when using the mobile menu so the four corners is at least partly on the web"). A phone keeps
/// the Menu page (13.6); with the corners chosen its list opens under the four realms as buttons in the
/// corners' order, two by two: Life top left, System top right, Play bottom left, Society bottom right
/// (the data's corners, so a moved corner moves its button). Each is its realm's colour with its icon
/// and word in the corners' ink, the icon on the side its corner stands, at the screen's edge; the
/// realm listed is in its corner's bright shade (13.26), its word underlined and an outline round it;
/// under the pointer or the keyboard, the hover outline. A finger and a quarter tall, half the width each, or one below
/// the other over the whole width where a word has no room in half of it (large letters, 2027-01-01). Returns the realm pressed.
fn realm_grid(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, menu: &Menu, focus: bool) -> Option<String> {
    use crate::gui::navigation::Corner;
    let lit = corners::lit(menu, state);
    let gap = theme.spacing_sm;
    let h = theme.touch_target * 1.25;
    let font = FontId::proportional(theme.font_size_heading);
    let (icon, pad) = (theme.nav_icon_size * 1.2, theme.spacing_lg);
    let full = ui.available_width().max(1.0);
    let widest = menu.realms.iter().map(|r| ui.painter().layout_no_wrap(t_dyn(&r.label).to_string(), font.clone(), egui::Color32::PLACEHOLDER).size().x).fold(0.0, f32::max);
    let abreast = if widest + icon + theme.spacing_md + 2.0 * pad <= (full - gap) / 2.0 { 2 } else { 1 };
    let w = ((full + gap) / abreast as f32 - gap).max(1.0);
    let mut pressed = None;
    for row in [Corner::TopLeft, Corner::TopRight, Corner::BottomLeft, Corner::BottomRight].chunks(abreast) {
        let (line, _) = ui.allocate_exact_size(Vec2::new(full, h), Sense::hover());
        for (k, &corner) in row.iter().enumerate() {
            let Some((ri, r)) = menu.realms.iter().enumerate().find(|(_, r)| r.corner == corner) else { continue };
            let rect = Rect::from_min_size(egui::pos2(line.left() + k as f32 * (w + gap), line.top()), Vec2::new(w, h));
            let words = t_dyn(&r.label);
            let is_lit = lit == Some(ri);
            let resp = ui.interact(rect, Id::unique(("menu_realm_button", r.id.as_str())), Sense::click()).hint_dyn(&r.hint);
            let resp = em::named(resp, true, Some(is_lit), words);
            if focus && corner == Corner::TopLeft {
                resp.request_focus();
            }
            let (hover, focused) = (resp.hovered(), resp.has_focus());
            let shades = corners::shades(theme, r);
            let fill = if is_lit { shades.bright } else { shades.middle };
            let ink = theme.realm_ink_on(fill);
            let radius = CornerRadius::same(theme.border_radius as u8);
            let p = ui.painter();
            p.rect_filled(rect, radius, fill);
            if focused {
                p.rect_stroke(rect, radius, theme.focus_stroke_on(fill), egui::StrokeKind::Inside);
            } else if hover {
                p.rect_stroke(rect, radius, theme.hover_stroke_on(fill), egui::StrokeKind::Inside);
            } else if is_lit {
                p.rect_stroke(rect, radius, Stroke::new(theme.nav_active_border_width, ink), egui::StrokeKind::Inside);
            }
            let g = p.layout_no_wrap(words.to_string(), font.clone(), ink);
            let gs = g.size();
            let (icon_x, word_x) = if corner.left() {
                (rect.left() + pad, rect.left() + pad + icon + theme.spacing_md)
            } else {
                (rect.right() - pad - icon, rect.right() - pad - icon - theme.spacing_md - gs.x)
            };
            if let Some(picture) = crate::gui::widgets::icons::named(&r.icon) {
                picture.paint(p, Rect::from_min_size(egui::pos2(icon_x, rect.center().y - icon / 2.0), Vec2::splat(icon)), ink);
            }
            let at = egui::pos2(word_x, rect.center().y - gs.y / 2.0);
            p.galley(at, g, ink);
            if is_lit {
                // The realm listed, said without colour too: its word underlined, as the lit corner's.
                p.hline(at.x..=at.x + gs.x, at.y + gs.y + 1.0, Stroke::new(2.0, ink));
            }
            if resp.clicked() {
                pressed = Some(r.id.clone());
            }
        }
        ui.add_space(gap);
    }
    pressed
}

/// A group's heading inside a realm: its words at the body size, strong, a thin line in the realm's
/// colour under them. Not a control. The title screen's realms use it too (title.rs, 13.20).
pub(crate) fn group_heading(ui: &mut egui::Ui, theme: &Theme, words: &str, colour: egui::Color32) {
    ui.add_space(theme.spacing_md);
    let r = ui.label(RichText::new(words).size(theme.font_size_body).strong().color(theme.text_secondary())).rect;
    let line = Rect::from_min_size(egui::pos2(r.left(), r.bottom() + 1.0), Vec2::new(ui.available_width(), 1.0));
    ui.painter().rect_filled(line, CornerRadius::ZERO, colour);
    ui.add_space(theme.spacing_sm);
}

/// A chapter's heading: its words at the heading size, a line in its colour under them. Not a
/// control (a heading, read in order).
fn chapter_heading(ui: &mut egui::Ui, theme: &Theme, words: &str, colour: egui::Color32) {
    ui.add_space(theme.spacing_md * 2.0);
    let r = ui.label(RichText::new(words).size(theme.font_size_heading).strong().color(theme.text_strong())).rect;
    let line = Rect::from_min_size(egui::pos2(r.left(), r.bottom() + 2.0), Vec2::new(ui.available_width(), 3.0));
    ui.painter().rect_filled(line, CornerRadius::same(1), colour);
    ui.add_space(theme.spacing_sm + 4.0);
}

/// What sits at a big row's left.
enum Mark<'a> {
    /// A page's icon, by its name (widgets/icons.rs `named`), when "How buttons show" shows icons.
    Icon(&'a str),
    /// A radio button, chosen or not.
    Radio(bool),
}

/// A row of the Menu, the whole width and at least a finger tall: its mark, its name at the heading
/// size and its plain-language hint (`hint`, a key) written under it, and given as its hint too.
/// `selected`: the page you are on (marked), or the chosen radio. The response is the row's, named
/// for screen readers (a button, or a radio button).
fn big_row(ui: &mut egui::Ui, theme: &Theme, id: Id, mark: Mark, name: &str, hint: &str, selected: bool) -> egui::Response {
    let line = t_dyn(hint);
    let width = ui.available_width();
    let pad = theme.spacing_md;
    let mark_w = theme.font_size_heading;
    let show_mark = match mark {
        Mark::Icon(icon) => crate::gui::widgets::icons::named(icon).is_some(),
        Mark::Radio(_) => true,
    };
    let text_x = pad + mark_w + pad;
    let wrap = (width - text_x - pad).max(40.0);
    let name_g = ui.painter().layout(name.to_string(), FontId::proportional(theme.font_size_heading), theme.text_strong(), wrap);
    let line_g = ui.painter().layout(line.to_string(), FontId::proportional(theme.font_size_body), theme.text_secondary(), wrap);
    let h = (pad + name_g.size().y + 2.0 + line_g.size().y + pad).max(theme.touch_target);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let resp = ui.interact(rect, id, Sense::click()).hint_dyn(hint);
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, CornerRadius::same(6), em::tint(theme.accent(), 40));
        p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(4.0, rect.height())), CornerRadius::same(2), theme.accent());
    } else if resp.hovered() || resp.has_focus() {
        p.rect_filled(rect, CornerRadius::same(6), theme.bg_tertiary());
    }
    let mark_rect = Rect::from_min_size(egui::pos2(rect.left() + pad, rect.top() + pad + (name_g.size().y - mark_w) * 0.5), Vec2::splat(mark_w));
    match mark {
        Mark::Icon(icon) if show_mark => {
            if let Some(icon) = crate::gui::widgets::icons::named(icon) {
                icon.paint(p, mark_rect.shrink(mark_w * 0.1), theme.text_primary());
            }
        }
        Mark::Icon(_) => {}
        Mark::Radio(on) => {
            let c = mark_rect.center();
            let r = mark_w * 0.38;
            p.circle_stroke(c, r, Stroke::new(2.0_f32, if on { theme.accent() } else { theme.text_muted() }));
            if on {
                p.circle_filled(c, r * 0.55, theme.accent());
            }
        }
    }
    let name_y = rect.top() + pad;
    let ink = theme.text_strong();
    p.galley(egui::pos2(rect.left() + text_x, name_y), name_g.clone(), ink);
    p.galley(egui::pos2(rect.left() + text_x, name_y + name_g.size().y + 2.0), line_g, theme.text_secondary());
    resp.widget_info(|| match mark {
        Mark::Radio(on) => egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, name),
        Mark::Icon(_) => egui::WidgetInfo::selected(egui::Role::Button, true, selected, name),
    });
    resp
}

/// One page's row: its icon (as "How buttons show" says), its name, its hint under it.
fn page_row(ui: &mut egui::Ui, theme: &Theme, mode: NavDisplayMode, b: &NavButton, here: bool) -> egui::Response {
    let id = Id::unique(("menu_page_row", b.id.as_str()));
    let icon = if mode.show_icon() { b.icon.as_str() } else { "" };
    big_row(ui, theme, id, Mark::Icon(icon), t_dyn(&b.label), &b.hint, here)
}

/// One radio button of the Menu's last chapter (and Theme > Menu and corners). True when chosen now.
fn radio(ui: &mut egui::Ui, theme: &Theme, id: &str, on: bool, name: &str, hint: &str) -> bool {
    big_row(ui, theme, Id::unique(("menu_radio", id)), Mark::Radio(on), t_dyn(name), hint, on).clicked() && !on
}

/// HOW BUTTONS SHOW (the Menu's last chapter; also Theme > Menu and corners): the three styles of the
/// bar's, the pages' and the corners' buttons, the breadcrumb's separator (from data/gui/navigation.json), and
/// which top bar. True when a choice changed (the caller marks the settings to be saved).
pub fn bar_choices(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) -> bool {
    let mut changed = false;
    let sub = |ui: &mut egui::Ui, key: &'static str| {
        ui.add_space(theme.spacing_md);
        ui.label(RichText::new(t(key)).size(theme.font_size_body).strong().color(theme.text_primary()));
    };
    let shown = state.shell.nav.display;
    sub(ui, "nav.display_mode");
    for (mode, id) in [(NavDisplayMode::Both, "both"), (NavDisplayMode::IconOnly, "icon"), (NavDisplayMode::TextOnly, "text")] {
        let name = format!("nav.display_{id}");
        if radio(ui, theme, &name, shown == mode, &name, &format!("{name}_hint")) {
            state.shell.nav.display = mode;
            changed = true;
        }
    }
    sub(ui, "nav.breadcrumb_separator");
    let menu = crate::gui::navigation::menu();
    let current = prefs::separator_id(&menu, &state.shell.nav.separator).to_string();
    for s in &menu.file.breadcrumb.separators {
        let name = tf("nav.separator_choice", &[("name", &t_dyn(&s.label)), ("text", &s.text)]);
        let resp = big_row(ui, theme, Id::unique(("menu_radio_sep", s.id.as_str())), Mark::Radio(current == s.id), &name, &s.hint, current == s.id);
        if resp.clicked() && current != s.id {
            state.shell.nav.separator = s.id.clone();
            changed = true;
        }
    }
    sub(ui, "nav.top_bar");
    let phone = humanity_core::platform::device::phone();
    // On a phone the corners chosen draw the bar with the realms (13.21): the choice is what is marked.
    let current = if prefs::realms_on(state.shell.nav.top_bar) { prefs::TopBar::Corners } else { prefs::top_bar(state.shell.nav.top_bar, phone) };
    // A to Z in the words shown. On a phone the corners are the realms on the Menu page and the page's
    // colour (13.6 keeps the phone's bar; 13.21), and say so.
    let mut bars = vec![(prefs::TopBar::Menu, "nav.top_bar_menu"), (prefs::TopBar::Rows, "nav.top_bar_rows"), (prefs::TopBar::Corners, "nav.top_bar_corners")];
    bars.sort_by_cached_key(|(_, name)| t_dyn(name).to_lowercase());
    for (bar, name) in bars {
        let hint = if phone && bar == prefs::TopBar::Corners { "nav.top_bar_corners_phone_hint".to_string() } else { format!("{name}_hint") };
        if radio(ui, theme, name, current == bar, name, &hint) {
            state.shell.nav.top_bar = Some(bar);
            changed = true;
        }
    }
    changed
}

/// HELP (the Menu's Help chapter; where the top bar's "?" went): the guidance written for the page
/// the Menu was opened over (data/help/topics.json, what the "?" panel showed), the keys on a
/// computer (data/keymaps.ron), and Report a problem.
fn help_chapter(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, page: Option<GuiPage>) {
    let topics: Vec<crate::gui::widgets::help_modal::HelpTopic> =
        page.map(|p| state.shell.help_registry.topics_for_page(&format!("{p:?}")).into_iter().cloned().collect()).unwrap_or_default();
    if topics.is_empty() {
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("menu.help_none")).size(theme.font_size_body).color(theme.text_secondary()));
    }
    for topic in &topics {
        ui.add_space(theme.spacing_md);
        ui.label(RichText::new(&topic.title).size(theme.font_size_heading).strong().color(theme.text_primary()));
        for paragraph in &topic.body {
            ui.label(RichText::new(crate::gui::widgets::help_modal::strip_html(paragraph)).size(theme.font_size_body).color(theme.text_secondary()));
            ui.add_space(theme.spacing_xs);
        }
    }
    // The keys list: a phone has no keyboard shortcuts to list (2026-11-23).
    if !humanity_core::platform::device::phone() {
        ui.add_space(theme.spacing_md);
        ui.label(RichText::new(t("menu.keys")).size(theme.font_size_body).strong().color(theme.text_primary()));
        egui::Grid::new("menu_page_keys").num_columns(2).spacing([28.0, 6.0]).show(ui, |ui| {
            for b in crate::gui::pages::keymap::binds_for(state, "Menu") {
                ui.label(RichText::new(&b.action).size(theme.font_size_body).color(theme.text_secondary()));
                ui.label(RichText::new(&b.keys).size(theme.font_size_body).strong().color(theme.text_primary()));
                ui.end_row();
            }
        });
    }
    ui.add_space(theme.spacing_md);
    let resp = big_row(ui, theme, Id::unique("menu_report_problem"), Mark::Icon("bug"), t("help.report_problem"), "help.report_problem_hint", false);
    if resp.clicked() {
        state.leave_menu();
        state.go(GuiPage::BugReport, How::From);
    }
}

#[cfg(test)]
#[path = "menu_tests.rs"]
mod tests;
