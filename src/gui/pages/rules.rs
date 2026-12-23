//! The Rules page (built on the desktop 2026-12-17; docs/design/navigation.md section 9): this
//! server's rules, who moderates and what they can do, how to report, what to do when your work was
//! put here without permission, where legal notices go, how to appeal, what the server does not have
//! yet, how the rules change, and what to do if you disagree.
//!
//! Every block comes from `data/rules/page.json`, in order, and every word from `data/i18n/en.json`
//! (`rules.*`), so editing either in Notepad changes the page with no rebuild: the file is read again
//! whenever its modified time changes. The website's /rules (web/pages/rules.html) is the same blocks
//! written out as HTML, because a rules page must read with JavaScript off and by a person who is
//! banned; scripts/tests/rules-web.test.js holds the two to the same keys and links in the same
//! order (docs/design/web-native-parity.md, "The Humanity row's pages").
//!
//! Two blocks ask the server. The public takedown log is the Files page's own log window (the
//! website draws it inline; here one press opens it, read from the server then), and who receives
//! legal notices is `GET /api/server-operator`, asked on each visit as the website asks on each load.

use std::sync::mpsc::Receiver;
use std::sync::Arc;

use egui::{CornerRadius, Frame, RichText, ScrollArea, Stroke};
use serde::Deserialize;

use crate::gui::pages::server_settings::operator::Served;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::kept_json::KeptJson;
use crate::gui::{GuiPage, GuiState, How};
use humanity_core::i18n::{t, t_dyn, tf};

/// The widest the page's words run, in points (the website's `.rules-wrap` is 46rem): a line much
/// longer than this is hard to read.
const COLUMN: f32 = 760.0;

/// One piece of a paragraph: plain words, bold words, or a link (all by key).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Part {
    Words(String),
    Bold { b: String },
    Link {
        link: String,
        to: String,
        #[serde(default)]
        hint: String,
    },
}

/// One row of the table of moderation powers.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Power {
    pub action: String,
    pub who: String,
    pub does: String,
    pub undo: String,
    /// It cannot be undone (the undo words show bold, as the website's `<strong>No</strong>`).
    #[serde(default, rename = "final")]
    pub is_final: bool,
}

/// One block of the page (`data/rules/page.json` `_comment` says what each holds). Untagged: each
/// is told apart by the field it must have.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Block {
    H1 { h1: String },
    H2 { h2: String },
    H3 { h3: String },
    Para { p: Vec<Part> },
    Note { note: Vec<Part> },
    Rule { rule: (String, String) },
    List { list: Vec<Vec<Part>> },
    Callout { callout: String, blocks: Vec<Block> },
    Powers { powers: Vec<Power> },
    TakedownLog { takedown_log: bool },
    Notices { notices: bool },
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct RulesPage {
    #[serde(default)]
    pub blocks: Vec<Block>,
}

/// Where a link goes.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    /// A page of the Library, by its slug.
    Library(String),
    /// A page of the app.
    Page(GuiPage),
    /// An address on the web, opened in the browser (https only).
    Web(String),
}

/// A link's `to` as a [`Target`]; None for anything else (a page id that does not exist, an address
/// that is not https), which draws as plain words.
pub fn target_of(to: &str) -> Option<Target> {
    if let Some(slug) = to.strip_prefix("library:") {
        return (!slug.is_empty()).then(|| Target::Library(slug.to_string()));
    }
    if let Some(id) = to.strip_prefix("page:") {
        return crate::gui::dispatch::page_from_id(id).map(Target::Page);
    }
    to.starts_with("https://").then(|| Target::Web(to.to_string()))
}

/// The page's state between frames (`GuiState.governance.rules`).
#[derive(Default)]
pub struct RulesState {
    /// The server asked who receives legal notices.
    pub server: String,
    /// Its answer, or why there is none.
    pub notices: Option<Result<Served, String>>,
    asking: Option<Receiver<Result<Served, String>>>,
    /// When the page was last drawn (egui seconds), to ask again on each visit.
    pub drawn_at: f64,
}

/// `data/rules/page.json`, read again whenever the file's modified time changes; None when it cannot
/// be read (the page says so).
pub fn page() -> Option<Arc<RulesPage>> {
    // reuse: site: the parsed page, kept while the file's modified time matches (`reuse::keeps`,
    // in gui/kept_json.rs); with the switch off the file is read again every time.
    static PAGE: KeptJson<RulesPage> = KeptJson::new("rules/page.json");
    PAGE.get()
}

/// Who receives legal notices, as the website's /shared/server-operator.js says it: the person or
/// group responsible and their address, or that the server's owner has not said.
pub fn notices_words(answer: &Option<Result<Served, String>>, asking: bool) -> String {
    match answer {
        _ if asking => t("rules.notices_loading").to_string(),
        Some(Ok(s)) if !s.operator.responsible.trim().is_empty() && !s.operator.contact.trim().is_empty() => {
            tf("server_operator.notices_to", &[("responsible", &s.operator.responsible), ("contact", &s.operator.contact)])
        }
        _ => t("server_operator.not_said").to_string(),
    }
}

/// Ask the connected server who runs it, again on each visit and when the server changes, and take
/// in the answer.
fn pump(ctx: &egui::Context, state: &mut GuiState) {
    let server = state.servers.server_url.clone();
    let now = ctx.input(|i| i.time);
    let r = &mut state.governance.rules;
    if super::devlog::new_visit(r.drawn_at, now) || r.server != server {
        r.server = server.clone();
        r.notices = None;
        r.asking = (!server.is_empty()).then(|| super::server_settings::operator::ask(server));
    }
    r.drawn_at = now;
    if let Some(rx) = &r.asking {
        match rx.try_recv() {
            Ok(v) => {
                r.notices = Some(v);
                r.asking = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(250)),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => r.asking = None,
        }
    }
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    pump(ctx, state);
    let reduce = state.prefs.settings.reduce_motion; // a finger's flick keeps the page going (widgets/fling.rs)
    ctx.root_ui(|root| {
        egui::CentralPanel::default().frame(widgets::page_frame(theme)).show(root, |ui| {
            widgets::fling::vertical(ui, "rules_page", reduce, ScrollArea::vertical().auto_shrink([false, false]), |ui| {
                ui.set_max_width(COLUMN.min(ui.available_width()));
                body(ui, theme, state);
            });
        })
    });
}

/// What a press on the page asked for, done once the page is drawn.
enum Press {
    Follow(Target),
    TakedownLog,
    TakedownForm,
}

fn body(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let Some(page) = page() else {
        widgets::section_header(ui, theme, t("rules.title"));
        ui.label(RichText::new(t("rules.unavailable")).size(theme.font_size_body).italics().color(theme.text_muted()));
        return;
    };
    let notices = notices_words(&state.governance.rules.notices, state.governance.rules.asking.is_some());
    let mut press = None;
    blocks(ui, theme, &page.blocks, &notices, &mut press);
    ui.add_space(theme.spacing_xl);
    match press {
        Some(Press::Follow(Target::Library(slug))) => {
            if !super::library::show_doc(state, &slug) {
                log::warn!("Rules: the Library has no {slug:?} document; opening the Library as it is");
            }
            state.go(GuiPage::Library, How::From);
        }
        Some(Press::Follow(Target::Page(p))) => state.go(p, How::From),
        Some(Press::Follow(Target::Web(url))) => ui.ctx().open_url(egui::OpenUrl::new_tab(url)),
        Some(Press::TakedownLog) => {
            state.go(GuiPage::Files, How::From);
            super::files::takedown::open_log(state);
        }
        Some(Press::TakedownForm) => {
            state.go(GuiPage::Files, How::From);
            super::files::takedown::open_form(state, None);
        }
        None => {}
    }
}

fn blocks(ui: &mut egui::Ui, theme: &Theme, list: &[Block], notices: &str, press: &mut Option<Press>) {
    for block in list {
        match block {
            Block::H1 { h1 } => widgets::section_header(ui, theme, t_dyn(h1)),
            Block::H2 { h2 } => {
                // The website's h2: a rule above, space before.
                ui.add_space(theme.spacing_lg);
                let w = ui.available_width();
                let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 1.0), egui::Sense::hover());
                ui.painter().hline(rect.x_range(), rect.center().y, Stroke::new(1.0_f32, theme.border()));
                ui.add_space(theme.spacing_md);
                ui.label(RichText::new(t_dyn(h2)).size(theme.font_size_heading).strong().color(theme.text_primary()));
                ui.add_space(theme.spacing_sm);
            }
            Block::H3 { h3 } => {
                ui.add_space(theme.spacing_md);
                ui.label(RichText::new(t_dyn(h3)).size(theme.font_size_body).strong().color(theme.text_primary()));
                ui.add_space(theme.spacing_xs);
            }
            Block::Para { p } => {
                parts(ui, theme, p, theme.font_size_body, theme.text_primary(), press);
                ui.add_space(theme.spacing_sm);
            }
            Block::Note { note } => {
                parts(ui, theme, note, theme.font_size_small, theme.text_muted(), press);
                ui.add_space(theme.spacing_sm);
            }
            Block::Rule { rule: (title, words) } => {
                ui.label(RichText::new(t_dyn(title)).size(theme.font_size_body).strong().color(theme.text_primary()));
                ui.label(RichText::new(t_dyn(words)).size(theme.font_size_body).color(theme.text_muted()));
                ui.add_space(theme.spacing_md);
            }
            Block::List { list } => {
                for item in list {
                    ui.horizontal_top(|ui| {
                        ui.label(RichText::new("\u{2022}").size(theme.font_size_body).color(theme.text_muted()));
                        ui.vertical(|ui| parts(ui, theme, item, theme.font_size_body, theme.text_primary(), press));
                    });
                    ui.add_space(theme.spacing_xs);
                }
                ui.add_space(theme.spacing_xs);
            }
            Block::Callout { callout, blocks: inner } => {
                // The website's .callout: the card's ground, its edge, and a coloured bar on the left
                // (the danger colour for the limits that are not negotiable, the warning colour for
                // what the server does not have yet).
                let edge = if callout == "hard" { theme.danger() } else { theme.warning() };
                ui.add_space(theme.spacing_sm);
                let r = Frame::NONE
                    .fill(theme.bg_card())
                    .stroke(Stroke::new(1.0_f32, theme.border()))
                    .corner_radius(CornerRadius::same(theme.border_radius.round().clamp(0.0, 255.0) as u8))
                    .inner_margin(egui::Margin { left: (theme.card_padding + 4.0) as i8, right: theme.card_padding as i8, top: theme.card_padding as i8, bottom: theme.card_padding as i8 })
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        blocks(ui, theme, inner, notices, press);
                    });
                let bar = egui::Rect::from_min_size(r.response.rect.min, egui::vec2(3.0, r.response.rect.height()));
                ui.painter().rect_filled(bar, CornerRadius::same(1), edge);
                ui.add_space(theme.spacing_md);
            }
            Block::Powers { powers } => powers_table(ui, theme, powers),
            Block::TakedownLog { .. } => {
                ui.horizontal_wrapped(|ui| {
                    // The heading above already names the log, so the button says what it does.
                    if widgets::Button::secondary(t("rules.log_open")).hint("rules.log_open_hint").show(ui, theme) {
                        *press = Some(Press::TakedownLog);
                    }
                    if widgets::Button::ghost(t("files.takedown.button")).hint("files.takedown.button_hint").show(ui, theme) {
                        *press = Some(Press::TakedownForm);
                    }
                });
                ui.add_space(theme.spacing_sm);
            }
            Block::Notices { .. } => {
                ui.label(RichText::new(notices).size(theme.font_size_body).strong().color(theme.text_primary()));
                ui.add_space(theme.spacing_sm);
            }
        }
    }
}

/// One paragraph's parts, flowing as one paragraph: words, bold words and links, a space between
/// each (none before a part that starts with punctuation, so "Accord, which" reads as written).
fn parts(ui: &mut egui::Ui, theme: &Theme, list: &[Part], size: f32, colour: egui::Color32, press: &mut Option<Press>) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let space = ui.fonts_mut(|f| f.glyph_width(&egui::FontId::proportional(size), ' '));
        for (i, part) in list.iter().enumerate() {
            let words = match part {
                Part::Words(k) | Part::Bold { b: k } | Part::Link { link: k, .. } => t_dyn(k),
            };
            if i > 0 && !words.starts_with([',', '.', ';', ':', ')']) {
                ui.add_space(space);
            }
            match part {
                Part::Words(_) => {
                    ui.label(RichText::new(words).size(size).color(colour));
                }
                Part::Bold { .. } => {
                    ui.label(RichText::new(words).size(size).strong().color(theme.text_primary()));
                }
                Part::Link { to, hint, .. } => match target_of(to) {
                    Some(target) => {
                        let resp = widgets::touch::link(ui, RichText::new(words).size(size).color(theme.accent()).underline())
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .hint_dyn(hint);
                        if resp.clicked() {
                            *press = Some(Press::Follow(target));
                        }
                    }
                    None => {
                        ui.label(RichText::new(words).size(size).color(colour));
                    }
                },
            }
        }
    });
}

/// The table of moderation powers: action, who, what it does, whether it can be undone. On a narrow
/// window each row stacks (the website scrolls its table sideways instead).
fn powers_table(ui: &mut egui::Ui, theme: &Theme, powers: &[Power]) {
    let width = ui.available_width();
    let head = |ui: &mut egui::Ui, key: &'static str| {
        ui.label(RichText::new(t(key).to_uppercase()).size(theme.font_size_small).strong().color(theme.text_muted()));
    };
    let undo = |p: &Power| {
        let r = RichText::new(t_dyn(&p.undo)).size(theme.font_size_small).color(theme.text_primary());
        if p.is_final { r.strong() } else { r }
    };
    ui.add_space(theme.spacing_sm);
    if width >= 600.0 {
        let gap = theme.spacing_md;
        let (a, w, u) = (110.0_f32, 150.0_f32, 130.0_f32);
        let d = (width - a - w - u - 3.0 * gap - 8.0).max(160.0);
        egui::Grid::new("rules_powers").num_columns(4).spacing([gap, theme.spacing_sm]).striped(true).show(ui, |ui| {
            for (key, cw) in [("rules.col_action", a), ("rules.col_who", w), ("rules.col_does", d), ("rules.col_undo", u)] {
                ui.allocate_ui(egui::vec2(cw, 0.0), |ui| {
                    ui.set_width(cw);
                    head(ui, key);
                });
            }
            ui.end_row();
            for p in powers {
                let cells: [(RichText, f32); 4] = [
                    (RichText::new(t_dyn(&p.action)).size(theme.font_size_small).strong().color(theme.text_primary()), a),
                    (RichText::new(t_dyn(&p.who)).size(theme.font_size_small).color(theme.text_primary()), w),
                    (RichText::new(t_dyn(&p.does)).size(theme.font_size_small).color(theme.text_primary()), d),
                    (undo(p), u),
                ];
                for (words, cw) in cells {
                    ui.allocate_ui(egui::vec2(cw, 0.0), |ui| {
                        ui.set_width(cw);
                        ui.add(egui::Label::new(words).wrap());
                    });
                }
                ui.end_row();
            }
        });
    } else {
        for p in powers {
            widgets::card(ui, theme, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new(t_dyn(&p.action)).size(theme.font_size_body).strong().color(theme.text_primary()));
                ui.label(RichText::new(humanity_core::i18n::labelled(t("rules.col_who"), t_dyn(&p.who))).size(theme.font_size_small).color(theme.text_muted()));
                ui.label(RichText::new(t_dyn(&p.does)).size(theme.font_size_small).color(theme.text_primary()));
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(humanity_core::words::label_alone(t("rules.col_undo"))).size(theme.font_size_small).color(theme.text_muted()));
                    ui.label(undo(p));
                });
            });
            ui.add_space(theme.spacing_xs);
        }
    }
    ui.add_space(theme.spacing_md);
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
