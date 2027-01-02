//! Your profile as the others on a server see it, at the top of the Profile page and changing as you type (2027-01-01,
//! docs/design/page-walk-2027-01.md: the page opened on measurements nobody else sees). Two ways to look: what everyone
//! sees, and what your friends see. The website's is web/pages/profile-card.js.

use super::{own_profile, profile_links};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, view_toggle::{self, Choice, Picture}};
use crate::gui::pages::chat::person_color;
use crate::gui::GuiState;
use egui::{pos2, vec2, Color32, Rect, RichText, Sense, Vec2};
use humanity_core::i18n::t;

/// The picture, and how much of it stands over the coloured band at the card's top.
const PICTURE: f32 = 96.0;
const BAND: f32 = 84.0;

/// What one way of looking shows: a line left out is None.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Seen<'a> {
    pub pronouns: Option<&'a str>,
    pub location: Option<&'a str>,
    pub website: Option<&'a str>,
    pub links: Vec<&'a str>,
}

/// What a friend sees, or everyone: a field or a link kept for friends is left out for everyone else.
pub(crate) fn seen(state: &GuiState, friend: bool) -> Seen<'_> {
    let p = &state.profile;
    let field = |i: usize, words: &'static str, v| {
        let v: &str = v;
        let v = v.trim();
        (!v.is_empty() && (friend || !p.own_profile.friends_only.0[i]) && own_profile::field_problem(words, v).is_none()).then_some(v)
    };
    Seen {
        pronouns: field(0, "pronouns", &p.profile_pronouns),
        location: field(1, "location", &p.profile_location),
        website: field(2, "website", &p.profile_website),
        links: p.profile_links.links.iter().filter(|l| friend || !l.friends_only).map(|l| l.url.as_str()).collect(),
    }
}

/// The card, as wide as it is given.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let id = egui::Id::unique("profile_seen_by");
    let mut who = ui.data(|d| d.get_temp::<usize>(id)).unwrap_or(0);
    let ways = [
        Choice { word: t("profile.seen_by_everyone"), hint: "profile.seen_by_everyone_hint", picture: Picture::None },
        Choice { word: t("profile.seen_by_friends"), hint: "profile.seen_by_friends_hint", picture: Picture::None },
    ];
    if view_toggle::show_choices(ui, theme, id, &ways, &mut who) {
        ui.data_mut(|d| d.insert_temp(id, who));
    }
    ui.add_space(theme.spacing_sm);
    // Their picture's address is asked for once nobody is typing, so half an address is never asked for.
    let address = state.profile.profile_network_avatar.trim().to_string();
    if !address.is_empty() && own_profile::field_problem("avatar", &address).is_none() && ui.memory(|m| m.focused().is_none()) {
        state.chat.image_cache.request(&address);
    }
    let state = &*state;
    egui::Frame::NONE
        .fill(theme.bg_card())
        .corner_radius(theme.border_radius)
        .stroke(egui::Stroke::new(1.0_f32, theme.border()))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = theme.spacing_xs;
            let hue = person_color::hue_of_key(&state.profile.profile_public_key).map_or(theme.text_muted(), |h| theme.people().picture(h));
            let (top, _) = ui.allocate_exact_size(vec2(ui.available_width(), BAND + PICTURE * 0.5), Sense::hover());
            band(ui, theme, Rect::from_min_size(top.min, vec2(top.width(), BAND)).shrink(1.0), hue);
            let disc = Rect::from_center_size(pos2(top.left() + theme.spacing_lg + PICTURE * 0.5, top.top() + BAND), Vec2::splat(PICTURE));
            picture(ui, theme, state, disc, hue, &address);
            egui::Frame::NONE.inner_margin(theme.spacing_lg).show(ui, |ui| {
                ui.set_width(ui.available_width());
                words(ui, theme, state, &seen(state, who == 1));
            });
        });
}

/// The band behind the picture, in the person's own colour, darker to the right.
fn band(ui: &egui::Ui, theme: &Theme, r: Rect, hue: Color32) {
    let (bright, dark) = (theme.bg_card().lerp_to_gamma(hue, 0.65), theme.bg_card().lerp_to_gamma(hue, 0.12));
    let mut mesh = egui::Mesh::default();
    for (p, c) in [(r.left_top(), bright), (r.right_top(), dark), (r.right_bottom(), dark), (r.left_bottom(), bright)] {
        mesh.colored_vertex(p, c);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(mesh);
}

/// Their picture, round, or their initial in their own colour while there is none.
fn picture(ui: &egui::Ui, theme: &Theme, state: &GuiState, r: Rect, hue: Color32, address: &str) {
    let painter = ui.painter();
    painter.circle_filled(r.center(), PICTURE * 0.5 + 4.0, theme.bg_card());
    if let Some(tex) = state.chat.image_cache.get_texture(address) {
        let size = tex.resolution_vec2();
        let cut = (size - Vec2::splat(size.min_elem())) * 0.5 / size; // the middle square of a picture that is not square
        let uv = Rect::from_min_max(pos2(cut.x, cut.y), pos2(1.0 - cut.x, 1.0 - cut.y));
        egui::Image::from_texture((tex.id(), size)).uv(uv).corner_radius(PICTURE * 0.5).paint_at(ui, r);
        return;
    }
    painter.circle_filled(r.center(), PICTURE * 0.5, hue);
    let initial = name(state).chars().next().map_or_else(|| "?".to_string(), |c| c.to_uppercase().to_string());
    painter.text(r.center(), egui::Align2::CENTER_CENTER, initial, egui::FontId::proportional(PICTURE * 0.5), Theme::ink_on(hue));
}

/// The name people see: the one chosen in Settings, or the server's word for them.
pub(crate) fn name(state: &GuiState) -> &str {
    let (own, servers) = (state.profile.user_name.trim(), state.profile.profile_name.trim());
    if own.is_empty() { servers } else { own }
}

fn words(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, seen: &Seen) {
    let muted = |s: &str| RichText::new(s).color(theme.text_secondary());
    let name = name(state);
    ui.horizontal_wrapped(|ui| {
        let (said, ink) = if name.is_empty() { (t("profile.no_name_yet"), theme.text_muted()) } else { (name, theme.text_primary()) };
        widgets::emoji::label(ui, RichText::new(said).size(theme.font_size_title).color(ink));
        if let Some(p) = seen.pronouns {
            widgets::emoji::label(ui, muted(p));
        }
    });
    if profile_links::live_shown(state.profile.profile_links.live, profile_links::now_ms()) {
        ui.label(RichText::new(t("profile_links.live_now")).color(theme.danger()));
    }
    let bio = state.profile.profile_network_bio.trim();
    if bio.is_empty() {
        ui.label(RichText::new(t("profile.no_bio_yet")).color(theme.text_muted()));
    } else {
        widgets::emoji::label(ui, RichText::new(bio).color(theme.text_primary()));
    }
    for line in [seen.location, seen.website].into_iter().flatten() {
        widgets::emoji::label(ui, muted(line));
    }
    if !seen.links.is_empty() {
        ui.add_space(theme.spacing_xs);
        profile_links::draw_marks(ui, theme, &seen.links);
    }
}
