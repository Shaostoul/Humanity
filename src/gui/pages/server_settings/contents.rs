//! Server settings, one topic at a time (2026-12-25). The operator, of the page as one long column of forty
//! parts: "It feels a bit overwhelming at the moment. Maybe it needs a table of contents panel on the left?
//! Like the apps page?"
//!
//! LEFT, "Find a setting" and the topics under their headings (widgets/contents_list.rs, the Apps page's
//! list), only those you may use. RIGHT, the topic: its name, a sentence of what it is for, its parts
//! ([`super::PARTS`]) and one Save for its settings (settings_draft.rs). WHAT THE SERVER ANSWERED stands under
//! the topic, in sight however far it is scrolled.
//!
//! WHAT ONLY AN EXPERT TOUCHES is folded away at the topic's end, under "For experts" and a sentence about when
//! somebody needs it (2026-12-25; the operator: "Just gotta make it tech illiterate friendly is the main thing.").
//! The search knows it all the same, and going to it opens the fold. The topics nobody else needs stand together
//! under the last heading, which is folded away at first in the same way (`Heading::closed`).
//!
//! A WINDOW TOO NARROW for both has the topics in one menu on top, as Settings has.
//!
//! THE KEYBOARD: the arrow keys move through the topics; Enter in the box opens the first thing found.
//!
//! "FIND A SETTING" knows the topics by their names and by the other words people use for them, and what each
//! part shows by the keys the data file names. A press opens the topic, brings the setting into sight and marks
//! it for a few seconds (widgets/finder.rs), as Settings' own does.
//!
//! THE FIRST PAGE for whoever looks after the server is how it does and what is most often done there
//! (overview.rs); everybody else's is about themselves.
//!
//! A PART WITH PANES OF ITS OWN (the channels, channels.rs) has all the room under the topic's name, and scrolls
//! inside them.

use std::collections::BTreeSet;
use std::sync::Arc;

use egui::{Color32, Rect, RichText, ScrollArea, Ui, Vec2};
use humanity_core::i18n::{t, t_dyn};

use super::{numbers, settings_draft};
use super::topics::{self, File, Half, Heading, Job, Part, Topic};
use crate::gui::history::{At, Place};
use crate::gui::theme::Theme;
use crate::gui::widgets::contents_list::{self, Did, Group};
use crate::gui::widgets::panes::{self, Arrange};
use crate::gui::widgets::tint_section::{self, Tint};
use crate::gui::widgets::touch::TouchField as _;
use crate::gui::widgets::{self, finder, icons, Hint as _};
use crate::gui::{GuiPage, GuiState, How};

/// The panes at their narrowest, and the shares they open at.
const NARROWEST: f32 = 270.0;
const SHARES: [f32; 2] = [0.24, 0.76];

/// The page's own state, for as long as the app runs.
#[derive(Debug, Clone, Default)]
pub struct Page {
    /// The topic shown, by its id. Empty, or one this person does not see: the first in their list.
    pub topic: String,
    /// What is typed in "Find a setting".
    pub(crate) typed: String,
    /// The headings somebody folded away, or opened where the file has them closed ([`Page::folded`]).
    turned: BTreeSet<String>,
    /// The topics whose part for experts is open.
    experts: BTreeSet<String>,
    /// The topic the list last had chosen: another one, wherever it was opened from, is brought into its sight.
    listed: String,
    /// The two panes' shares, once a drag moved them.
    shares: Vec<f32>,
    /// The topics, read when the page opens, so an edit to the file is there the next time.
    topics: Option<Arc<File>>,
    /// The pass this page was last drawn in.
    last_pass: u64,
    /// The setting gone to.
    gone_to: Option<GoneTo>,
}

impl Page {
    fn folded(&self, heading: &Heading) -> bool {
        heading.closed != self.turned.contains(&heading.id)
    }

    /// Fold `heading` away, or open it.
    fn turn(&mut self, heading: &Heading) {
        if !self.turned.remove(&heading.id) {
            self.turned.insert(heading.id.clone());
        }
    }
}

/// A setting gone to: brought into sight in the first frame, then marked for a while.
#[derive(Debug, Clone, PartialEq)]
struct GoneTo {
    topic: String,
    part: String,
    /// The words it shows.
    name: String,
    /// When its mark goes (egui's clock); None until it is in sight.
    until: Option<f64>,
}

/// Something the typed words mean: a topic, or something in one of its parts.
#[derive(Debug, Clone, PartialEq)]
struct Found {
    topic: String,
    setting: Option<(String, &'static str)>,
}

/// A place in the page, for the history and the pages that lead here.
pub fn place(topic: &str) -> Place {
    Place { page: GuiPage::ServerSettings, at: At::Section(topic.to_string()) }
}

/// The colour of heading `at`, by its place among those with a name, as on the Apps page. The first page, which has
/// none, is blue: it says by its own colours how the server does. What is folded away until somebody wants it has
/// none: it asks for nothing.
fn tint_of(seen: &[(&Heading, Vec<&Topic>)], at: usize) -> Option<Tint> {
    if seen[at].0.id.is_empty() {
        return Some(Tint::Blue);
    }
    if seen[at].0.closed {
        return None;
    }
    let named = seen[..at].iter().filter(|(h, _)| !h.id.is_empty()).count();
    Some([Tint::Red, Tint::Green, Tint::Blue, Tint::Cyan, Tint::Magenta, Tint::Yellow][named % 6])
}

/// The ink of what stands under heading `at`: its topics' pictures, and its name in the menu.
fn ink_of(theme: &Theme, seen: &[(&Heading, Vec<&Topic>)], at: usize) -> Color32 {
    tint_of(seen, at).map_or(theme.text_secondary(), |tint| tint_section::edge(theme, tint))
}

/// The topics, read again whenever the page was closed.
fn topics_now(ctx: &egui::Context, page: &mut Page) -> Arc<File> {
    let pass = ctx.cumulative_pass_nr();
    if pass > page.last_pass + 1 {
        page.topics = None;
    }
    page.last_pass = pass;
    page.topics.get_or_insert_with(|| Arc::new(topics::read())).clone()
}

/// The topic shown: the chosen one if this person sees it, else their first.
fn shown<'a>(page: &Page, seen: &[(&'a Heading, Vec<&'a Topic>)]) -> Option<(usize, &'a Topic)> {
    let mut first = None;
    for (h, (_, topics)) in seen.iter().enumerate() {
        for topic in topics {
            if topic.id == page.topic {
                return Some((h, *topic));
            }
            first = first.or(Some((h, *topic)));
        }
    }
    first
}

/// Everything `typed` means here, the best first, and of what is as good, what bears exactly that name, then a topic
/// before a setting.
fn found(typed: &str, seen: &[(&Heading, Vec<&Topic>)], role: &str) -> Vec<Found> {
    let named = |name: &str| name.trim().to_lowercase() == typed.trim().to_lowercase();
    let mut out: Vec<((u8, bool), Found)> = Vec::new();
    let topics: Vec<(&Heading, &Topic)> = seen.iter().flat_map(|(h, topics)| topics.iter().map(move |t| (*h, *t))).collect();
    for (heading, topic) in &topics {
        out.extend(finder::rank(typed, topic.name(), topic.called(), heading.name()).map(|r| ((r, !named(topic.name())), Found { topic: topic.id.clone(), setting: None })));
    }
    for (_, topic) in &topics {
        let mut said = BTreeSet::from([topic.name()]);
        for part in topic.parts_for(role) {
            for key in part.settings_for(role) {
                let name = t_dyn(key);
                if said.insert(name) {
                    let it = Found { topic: topic.id.clone(), setting: Some((part.id.clone(), name)) };
                    out.extend(finder::rank(typed, name, "", topic.name()).map(|r| ((r, !named(name)), it)));
                }
            }
        }
    }
    out.sort_by_key(|(r, _)| *r);
    out.into_iter().map(|(_, f)| f).collect()
}

/// Show another topic: a step of the history, as a section pressed in Settings is.
pub(super) fn open(state: &mut GuiState, topic: &str) {
    if state.servers.server_settings_page.topic != topic {
        state.servers.server_settings_status.clear();
    }
    state.go_to(place(topic), How::Beside);
}

/// Show another topic, and in it the setting `at`: its part, and the words it shows.
pub(crate) fn open_at(state: &mut GuiState, topic: &str, at: Option<(String, &'static str)>) {
    open(state, topic);
    state.servers.server_settings_page.gone_to = at.map(|(part, name)| GoneTo { topic: topic.to_string(), part, name: name.to_string(), until: None });
}

/// The commonest jobs for somebody of this `role` (overview.rs).
pub(super) fn jobs(ctx: &egui::Context, state: &mut GuiState, role: &str) -> Vec<Job> {
    topics_now(ctx, &mut state.servers.server_settings_page).jobs.iter().filter(|j| j.who.sees(role)).cloned().collect()
}

/// The two halves of the Security topic, with the lines somebody of this `role` sees (security.rs).
pub(super) fn security(ctx: &egui::Context, state: &mut GuiState, role: &str) -> Vec<Half> {
    let mut halves = topics_now(ctx, &mut state.servers.server_settings_page).security.clone();
    halves.iter_mut().for_each(|h| h.lines.retain(|l| l.who.sees(role)));
    halves
}

/// The setting of the part called `part` that somebody goes to now, by the words it shows: in the one frame that
/// brings it into sight, so a part with panes can show the one it is on. After that its mark follows whatever is
/// pressed there.
pub(super) fn going_to<'a>(state: &'a GuiState, part: &str) -> Option<&'a str> {
    state.servers.server_settings_page.gone_to.as_ref().filter(|g| g.part == part && g.until.is_none()).map(|g| g.name.as_str())
}

/// The narrowest a pane may be: wider words need wider panes.
pub(super) fn narrowest(theme: &Theme) -> f32 {
    NARROWEST.max(theme.font_size_body * 14.0)
}

/// The box's id, for the keyboard and the tests.
pub(crate) fn box_id() -> egui::Id {
    egui::Id::unique("server_settings_find_box")
}

/// The whole page: its head, then the list and the topic.
pub(super) fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let role = super::current_user_role(state);
    let file = topics_now(ctx, &mut state.servers.server_settings_page);
    let seen = file.seen_by(&role);
    let bring = keys(ctx, state, &seen);
    let side = theme.card_padding.round().clamp(0.0, 127.0) as i8;
    // While somebody types on a phone, the server's name and Back step aside: turned sideways, the box for Find a
    // setting stood under the keyboard. (The panel stays, empty, so what is under it keeps its place in the count of ids.)
    let typing = crate::gui::pages::chat::keyboard_up(ctx);
    ctx.root_ui(|root| {
        let head = egui::Panel::top("server_settings_head");
        if typing {
            head.frame(egui::Frame::NONE).show_separator_line(false).exact_size(0.0).show(root, |_| {});
        } else {
            let around = egui::Margin { left: side, right: side, top: side, bottom: 0 };
            head.frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(around)).show(root, |ui| super::draw_header(ui, theme, state));
        }
        egui::CentralPanel::default().frame(widgets::page_frame(theme)).show(root, |ui| {
            let narrowest = narrowest(theme);
            if ui.available_width() < 2.0 * narrowest + theme.spacing_md {
                menu(ui, theme, state, &seen, &role);
                ui.add_space(theme.spacing_sm);
                topic_pane(ui, theme, state, &seen, &role);
                return;
            }
            let mut shares = panes::checked(&state.servers.server_settings_page.shares, &SHARES);
            let moved = panes::show(ui, theme, egui::Id::unique("server_settings_panes"), Arrange::Across, &mut shares, &SHARES, narrowest, |ui, i, _| match i {
                0 => list_pane(ui, theme, state, &seen, &role, bring),
                _ => topic_pane(ui, theme, state, &seen, &role),
            });
            if moved.changed {
                state.servers.server_settings_page.shares = shares;
            }
        });
    });
}

/// "Find a setting", and under it, while something is typed, what it means, `tallest` at most. True while it does:
/// the topics give way to it.
fn find(ui: &mut Ui, theme: &Theme, state: &mut GuiState, seen: &[(&Heading, Vec<&Topic>)], role: &str, tallest: f32) -> bool {
    let typed = &mut state.servers.server_settings_page.typed;
    let field = ui.add(
        egui::TextEdit::singleline(typed)
            .id(box_id())
            .touch(ui)
            .hint_text(t("settings.find.box"))
            .desired_width(ui.available_width()),
    );
    crate::gui::visible_area::keep_in_view(ui, &field);
    let field = field.called(t("settings.find.box")).hint("server_settings.topics.find.box_hint");
    let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    if typed.trim().is_empty() {
        return false;
    }
    let found = found(typed, seen, role);
    ui.add_space(theme.spacing_sm);
    if widgets::Button::secondary(t("server_settings.topics.find.all")).hint("server_settings.topics.find.all_hint").full_width().show(ui, theme) {
        typed.clear();
    }
    ui.add_space(theme.spacing_sm);
    if found.is_empty() {
        ui.label(RichText::new(t("server_settings.topics.find.none")).size(theme.font_size_body).color(theme.text_secondary()));
        return true;
    }
    let mut go = if entered { found.first().cloned() } else { None };
    let area = ScrollArea::vertical().max_height(tallest).auto_shrink([false, true]);
    let list = widgets::fling::vertical(ui, "server_settings_find_results", state.prefs.settings.reduce_motion, area, |ui| {
        for f in &found {
            let Some((heading, topic)) = seen.iter().enumerate().find_map(|(h, (_, topics))| topics.iter().find(|t| t.id == f.topic).map(|t| (h, *t))) else { continue };
            let (name, under) = f.setting.as_ref().map_or((topic.name(), ""), |(_, name)| (*name, topic.name()));
            if finder::result(ui, theme, name, under, ink_of(theme, seen, heading), "settings.find.result_hint").clicked() {
                go = Some(f.clone());
            }
        }
    });
    widgets::hint::name_scroll_area(ui, list.id, t("settings.find.box"), "settings.find.result_hint");
    if let Some(f) = go {
        open_at(state, &f.topic, f.setting);
    }
    true
}

/// The left pane: the box, and the topics under their headings.
fn list_pane(ui: &mut Ui, theme: &Theme, state: &mut GuiState, seen: &[(&Heading, Vec<&Topic>)], role: &str, bring: bool) {
    if find(ui, theme, state, seen, role, f32::INFINITY) {
        return;
    }
    ui.add_space(theme.spacing_sm);
    let page = &mut state.servers.server_settings_page;
    let chosen = shown(page, seen).and_then(|(h, topic)| seen[h].1.iter().position(|t| t.id == topic.id).map(|r| (h, r)));
    let now = chosen.map_or("", |(h, r)| seen[h].1[r].id.as_str());
    let another = page.listed != now;
    let bring = bring || another;
    if another {
        page.listed = now.to_string();
        // Opened from elsewhere, under a heading that is folded away: the list shows where it stands.
        if let Some((h, _)) = chosen.filter(|(h, _)| page.folded(seen[*h].0)) {
            page.turn(seen[h].0);
        }
    }
    let groups: Vec<Group> = seen
        .iter()
        .enumerate()
        .map(|(i, (h, topics))| Group { title: h.name(), rows: topics.len(), open: !page.folded(h), folds: true, empty: "", tint: tint_of(seen, i) })
        .collect();
    let did = contents_list::show(
        ui,
        theme,
        "server_settings_contents",
        state.prefs.settings.reduce_motion,
        &groups,
        chosen,
        bring,
        contents_list::Rows::default(),
        |g, r| seen[g].1[r].name().to_string(),
        |g, r| hover_words(state, seen[g].1[r], role),
        |ui, rect, g, r| row(ui, theme, state, rect, seen[g].1[r], role, ink_of(theme, seen, g)),
    );
    for d in did {
        match d {
            Did::Fold(g) => state.servers.server_settings_page.turn(seen[g].0),
            Did::Pick(g, r) | Did::Open(g, r) => open(state, &seen[g].1[r].id),
            Did::Move { .. } => {}
        }
    }
}

/// A row's hover words: what the topic is for, and that something in it is not saved.
fn hover_words(state: &GuiState, topic: &Topic, role: &str) -> String {
    if unsaved(state, topic, role) {
        format!("{}\n{}", topic.about(), t("server_settings.topics.unsaved"))
    } else {
        topic.about().to_string()
    }
}

/// Whether something typed in this topic is not saved yet.
fn unsaved(state: &GuiState, topic: &Topic, role: &str) -> bool {
    topic.parts_for(role).any(|p| match p.id.as_str() {
        // A channel has a draft only while it differs from what the server has.
        "channels" => !state.servers.server_settings_channel_drafts.is_empty(),
        // And a role.
        "roles" => !state.chat.roles_drafts.is_empty() || settings_draft::unsaved(state, settings_draft::MASTER),
        "line" | "line_more" => numbers::unsaved(state, "line.set"),
        "traffic" => numbers::unsaved(state, "traffic.set"),
        "flood_more" => numbers::unsaved(state, "flood."),
        id => settings_draft::unsaved(state, super::fields_of(id)),
    })
}

/// One row: its icon, its name; at its end how many channels there are, and a dot while something in it is
/// not saved (its hover words say so).
fn row(ui: &mut Ui, theme: &Theme, state: &GuiState, rect: Rect, topic: &Topic, role: &str, ink: Color32) {
    let side = (theme.font_size_body + theme.spacing_xs).round();
    let icon = Rect::from_center_size(egui::pos2(rect.left() + side / 2.0, rect.center().y), Vec2::splat(side));
    if let Some(icon_of) = icons::named(&topic.icon) {
        icon_of.paint(ui.painter(), icon, ink);
    }
    let mut end = rect.right();
    if unsaved(state, topic, role) {
        let r = theme.spacing_xs;
        ui.painter().circle_filled(egui::pos2(end - r, rect.center().y), r, theme.warning());
        end -= 2.0 * r + theme.spacing_sm;
    }
    if topic.id == "channels" && !state.chat.chat_channels.is_empty() {
        let n = contents_list::fitted(ui, &state.chat.chat_channels.len().to_string(), theme.font_size_small, rect.width(), theme.text_muted());
        end -= n.size().x;
        ui.painter().galley(egui::pos2(end, rect.center().y - n.size().y / 2.0), n, theme.text_muted());
        end -= theme.spacing_sm;
    }
    let left = icon.right() + theme.spacing_sm;
    let words = contents_list::fitted(ui, topic.name(), theme.font_size_body, end - left, theme.text_primary());
    ui.painter().galley(egui::pos2(left, rect.center().y - words.size().y / 2.0), words, theme.text_primary());
}

/// A narrow window: the topics in one menu, and the box under it.
fn menu(ui: &mut Ui, theme: &Theme, state: &mut GuiState, seen: &[(&Heading, Vec<&Topic>)], role: &str) {
    let Some((_, now)) = shown(&state.servers.server_settings_page, seen) else { return };
    let mut chosen = None;
    egui::ComboBox::from_id_salt("server_settings_topic_pick")
        .selected_text(now.name())
        .width(ui.available_width() - ui.spacing().item_spacing.x)
        .height(ui.ctx().content_rect().height() * 0.7)
        .show_ui(ui, |ui| {
            for (i, (heading, topics)) in seen.iter().enumerate() {
                if !heading.id.is_empty() {
                    ui.label(RichText::new(heading.name()).size(theme.font_size_small).color(ink_of(theme, seen, i)));
                }
                for topic in topics {
                    if ui.selectable_label(topic.id == now.id, topic.name()).hint("server_settings.topics.option_hint").clicked() {
                        chosen = Some(topic.id.clone());
                    }
                }
            }
        })
        .response
        .hint("server_settings.topics.pick_hint");
    if let Some(topic) = chosen {
        open(state, &topic);
    }
    // What the box finds: at most half the window, so a setting gone to still shows.
    let half = ui.ctx().content_rect().height() * 0.5;
    find(ui, theme, state, seen, role, half);
}

/// The right pane: the topic, and under it what the server last answered.
fn topic_pane(ui: &mut Ui, theme: &Theme, state: &mut GuiState, seen: &[(&Heading, Vec<&Topic>)], role: &str) {
    let Some((heading, topic)) = shown(&state.servers.server_settings_page, seen) else { return };
    if !state.servers.server_settings_status.is_empty() {
        egui::Panel::bottom("server_settings_status").frame(egui::Frame::NONE.inner_margin(theme.spacing_xs)).show_separator_line(false).show(ui, |ui| {
            super::draw_status_banner(ui, theme, &state.servers.server_settings_status);
        });
    }
    let page = &mut state.servers.server_settings_page;
    page.gone_to.take_if(|g| g.topic != topic.id);
    let colour = ink_of(theme, seen, heading);
    if let Some(part) = topic.parts_for(role).find(|p| p.panes) {
        topic_head(ui, theme, state, topic, colour);
        part_drawn(ui, theme, state, &part.id, colour);
        return;
    }
    // Each topic keeps its own place when it is left and opened again.
    let salt = format!("server_settings_topic_{}", topic.id);
    let still = state.prefs.settings.reduce_motion;
    let body = |ui: &mut Ui| topic_body(ui, theme, state, topic, colour, role);
    if topic.wide {
        // Sideways too: a table with more columns than the window has room for.
        widgets::fling::vertical(ui, &salt, still, ScrollArea::both().auto_shrink([false, false]), body);
    } else {
        widgets::single_column::scroll(ui, theme, &salt, still, body);
    }
}

/// A topic's name and what it is for.
fn topic_head(ui: &mut Ui, theme: &Theme, state: &mut GuiState, topic: &Topic, colour: egui::Color32) {
    // Over whatever is shown, until they are dealt with: a server nobody owns yet, and a change of owner
    // that waits for this device.
    super::owner::draw_claim(ui, theme, state);
    super::owner::draw_check(ui, theme, state);
    ui.horizontal(|ui| {
        if let Some(icon) = icons::named(&topic.icon) {
            // As high as the name's line, so the two are level.
            let line = ui.fonts_mut(|f| f.row_height(&egui::FontId::proportional(theme.font_size_title)));
            let (place, _) = ui.allocate_exact_size(Vec2::new(theme.font_size_title, line), egui::Sense::hover());
            icon.paint(ui.painter(), Rect::from_center_size(place.center(), Vec2::splat(theme.font_size_title)), colour);
        }
        ui.add(egui::Label::new(RichText::new(topic.name()).size(theme.font_size_title).color(theme.text_primary())).wrap());
    });
    widgets::body_hint(ui, theme, topic.about());
    ui.add_space(theme.spacing_md);
}

/// The topic: its name, what it is for, its parts, and at its end, folded away, what only an expert touches.
fn topic_body(ui: &mut Ui, theme: &Theme, state: &mut GuiState, topic: &Topic, colour: egui::Color32, role: &str) {
    topic_head(ui, theme, state, topic, colour);
    let (experts, common): (Vec<&Part>, Vec<&Part>) = topic.parts_for(role).partition(|p| p.experts);
    parts_drawn(ui, theme, state, common, colour);
    if !experts.is_empty() {
        ui.add_space(theme.spacing_xl);
        if experts_fold(ui, theme, state, topic, &experts, colour) {
            ui.add_space(theme.spacing_md);
            parts_drawn(ui, theme, state, experts, colour);
        }
    }
    ui.add_space(theme.spacing_xl);
}

/// "For experts", and when somebody needs what is under it: a press opens it or folds it away. True while it is
/// open; going to a setting in it opens it.
fn experts_fold(ui: &mut Ui, theme: &Theme, state: &mut GuiState, topic: &Topic, parts: &[&Part], colour: egui::Color32) -> bool {
    let page = &mut state.servers.server_settings_page;
    let going = page.gone_to.as_ref().is_some_and(|g| g.until.is_none() && parts.iter().any(|p| p.id == g.part));
    let was = going || !page.experts.is_empty() || topic.id == "keep";
    let mut open = was;
    widgets::experts::fold(ui, theme, &topic.id, topic.experts(), colour, &mut open);
    if open {
        page.experts.insert(topic.id.clone());
    } else {
        page.experts.remove(&topic.id);
    }
    was
}

/// These parts under each other, and one Save under the last of their settings.
fn parts_drawn(ui: &mut Ui, theme: &Theme, state: &mut GuiState, mut parts: Vec<&Part>, colour: egui::Color32) {
    // Until the server's settings arrive their forms are not drawn, so nobody edits what is not the server's.
    if state.servers.server_settings.is_none() {
        let all = parts.len();
        parts.retain(|p| super::form_fields(&p.id).is_empty());
        if parts.len() < all {
            widgets::body_hint(ui, theme, t("server_settings.page.policy_waiting"));
            ui.add_space(theme.spacing_md);
        }
    }
    let fields: Vec<&'static str> = parts.iter().flat_map(|p| super::form_fields(&p.id)).copied().collect();
    let last_form = parts.iter().rposition(|p| !super::form_fields(&p.id).is_empty());
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            ui.add_space(theme.spacing_md);
            ui.separator();
            ui.add_space(theme.spacing_sm);
        }
        part_drawn(ui, theme, state, &part.id, colour);
        if last_form == Some(i) {
            settings_draft::save_bar(ui, theme, state, &fields);
        }
    }
}

/// Draw the part called `id`, and, while a setting of its own is the one gone to, mark that: brought into sight
/// in its first frame, then ringed until its time is up.
fn part_drawn(ui: &mut Ui, theme: &Theme, state: &mut GuiState, id: &str, colour: egui::Color32) {
    let now = ui.input(|i| i.time);
    state.servers.server_settings_page.gone_to.take_if(|g| g.until.is_some_and(|until| now >= until));
    let gone = state.servers.server_settings_page.gone_to.clone().filter(|g| g.part == id);
    // Its own ids, so two parts with a box of the same name are two boxes.
    let mut draw = |ui: &mut Ui| ui.push_id(id, |ui| super::draw_part(ui, theme, state, id)).response.rect;
    let Some(gone) = gone else {
        draw(ui);
        return;
    };
    finder::marked(ui, theme, &gone.name, colour, gone.until.map(|until| until - now), draw);
    // Unless a press in the part went somewhere else meanwhile.
    if let Some(g) = state.servers.server_settings_page.gone_to.as_mut().filter(|g| **g == gone) {
        g.until.get_or_insert(now + finder::MARKED_FOR);
    }
}

/// The arrow keys, unless something is being typed or chosen. True when the topic moved, so the list brings
/// it into sight.
fn keys(ctx: &egui::Context, state: &mut GuiState, seen: &[(&Heading, Vec<&Topic>)]) -> bool {
    use egui::{Key, Modifiers};
    let page = &state.servers.server_settings_page;
    if ctx.memory(|m| m.focused()).is_some() || egui::Popup::is_any_open(ctx) || !page.typed.trim().is_empty() {
        return false;
    }
    let lines: Vec<&str> = seen.iter().filter(|(h, _)| !page.folded(h)).flat_map(|(_, topics)| topics.iter().map(|t| t.id.as_str())).collect();
    let (down, up) = ctx.input_mut(|i| (i.count_and_consume_key(Modifiers::NONE, Key::ArrowDown), i.count_and_consume_key(Modifiers::NONE, Key::ArrowUp)));
    if lines.is_empty() || down == up {
        return false;
    }
    let now = shown(page, seen).and_then(|(_, topic)| lines.iter().position(|l| *l == topic.id));
    let to = now.map_or(0, |i| (i + down).saturating_sub(up).min(lines.len() - 1));
    if now != Some(to) {
        open(state, lines[to]);
    }
    true
}

#[cfg(test)]
#[path = "contents_tests.rs"]
pub(crate) mod tests;
