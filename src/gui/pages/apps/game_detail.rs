//! A game's details on the Apps page (and those of a thing added by hand), at the right of the
//! parts while it is chosen, and its screenshot shown large (the Games library's, 2026-10-19).
//! Drawn from what the page's worker read (src/games/), so nothing here reads a file: the
//! screenshots are shrunk for drawing by widgets/thumbnails.rs on its own workers.
//!
//! Top to bottom: its banner slot (games/art.rs: Steam's cached banner with the game's lettering
//! over it, or Epic's cover when the person turned those on, else a plain panel with its name and
//! its program's icon), where it came from and Close; why it cannot start, when it cannot; Play
//! (Launch for a thing added), the store's own button and Show in folder (Rename and Remove for a
//! thing added by hand); its numbers (time played, last played, size on the disk, last updated,
//! version, the folder it is in); its achievements, unlocked first with the day; the person's
//! screenshots; its Workshop mods; and its links, in Steam and on the web.

use egui::{Rect, RichText, Sense, Stroke, Vec2};
use humanity_core::i18n::{t, tf, tn};

use super::games::{self as g, ShowAll};
use super::{Act, AppsState};
use crate::games::links::{self, Opens};
use crate::games::{Game, State, Store};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, cover_tile, icons, shelf, thumbnails};
use crate::gui::GuiState;

/// The banner slot's shape (Steam's library banner is about 3.1 to 1).
const HERO_ASPECT: f32 = 3.1;
/// How many achievements, screenshots and mods show before "Show all".
const FIRST_ACHIEVEMENTS: usize = 8;
const FIRST_SCREENSHOTS: usize = 9;
const FIRST_MODS: usize = 6;
/// At most this many screenshots are drawn even with Show all (the rest: Show in folder).
const MOST_SCREENSHOTS: usize = 60;
/// Screenshots to a row.
const SHOTS_ACROSS: usize = 3;


/// A section's heading, a note beside it, and a line under it (the shelf's).
fn heading(ui: &mut egui::Ui, theme: &Theme, text: &str, note: Option<&str>) {
    shelf::section_heading(ui, theme, text, note);
}

/// The game's details, in the details panel (apps/detail.rs).
pub(super) fn body(ui: &mut egui::Ui, theme: &Theme, page: &AppsState, game: &Game, acts: &mut Vec<Act>) {
    let width = ui.available_width();
    // The banner slot: a picture when the app may show one (games/art.rs; Epic's cover when the
    // person turned those on), else the plain panel with the game's name.
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, (width / HERO_ASPECT).round().max(80.0)), Sense::hover());
    let art = &game.details.art;
    let banner = art.hero.as_deref().or(art.cover.as_deref());
    let remote = page.covers.banner_of(game);
    let picture = remote.or_else(|| banner.and_then(|p| thumbnails::get(ui.ctx(), p, width)));
    // Whether it HAS a picture, not whether it is read yet: the name's line under it is there from
    // the first frame, so nothing below moves when the picture comes in.
    let has_picture = banner.is_some() || remote.is_some();
    let title = if has_picture { "" } else { game.name.as_str() };
    cover_tile::paint_cover(ui.painter(), theme, rect, picture, page.games.icon_of(game), title, &game.id, theme.font_size_title, theme.border_radius_lg);
    // The game's own title lettering over its banner, as Steam's library shows it.
    if picture.is_some() {
        if let Some((logo, size)) = art.logo.as_deref().and_then(|p| thumbnails::get(ui.ctx(), p, width * 0.5)) {
            let pad = theme.spacing_md;
            let room = Vec2::new(rect.width() * 0.5, rect.height() * 0.6);
            let k = (room.x / size.x).min(room.y / size.y);
            let at = Rect::from_min_size(egui::pos2(rect.left() + pad, rect.bottom() - pad - size.y * k), size * k);
            ui.painter().with_clip_rect(rect).image(logo, at, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
        }
    }
    ui.add_space(theme.spacing_sm);
    if has_picture {
        ui.label(RichText::new(&game.name).size(theme.font_size_title).color(theme.text_primary()));
    }

    ui.horizontal(|ui| {
        ui.label(RichText::new(if game.store == Store::Added { super::Section::Added.words() } else { game.store.name() }).size(theme.font_size_small).color(theme.text_secondary()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::Button::ghost(t("common.close")).size(widgets::ButtonSize::Small).tooltip(t("apps_shelf.close_hint")).show(ui, theme) {
                acts.push(Act::CloseDetails);
            }
        });
    });
    if let Some(words) = g::why_not_words(game) {
        ui.label(RichText::new(words).size(theme.font_size_small).color(theme.warning()));
    }
    ui.add_space(theme.spacing_xs);
    let part = &page.games;
    actions(ui, theme, part, game, acts);
    about(ui, theme, game);
    achievements(ui, theme, part, game, acts);
    screenshots(ui, theme, part, game, acts);
    mods(ui, theme, part, game, acts);
    links_section(ui, theme, game, acts);
    ui.add_space(theme.spacing_lg);
}

/// Play (Launch for a thing added), the store's own button, Show in folder; Rename and Remove for a thing added by hand.
fn actions(ui: &mut egui::Ui, theme: &Theme, page: &g::GamesPart, game: &Game, acts: &mut Vec<Act>) {
    ui.horizontal_wrapped(|ui| {
        if game.play.is_some() && widgets::Button::primary(g::play_words(game.store)).size(widgets::ButtonSize::Large).tooltip(g::play_tip(game.store)).show(ui, theme) {
            acts.push(Act::Play(game.clone()));
        }
        if let Some(b) = game.store_button() {
            if widgets::Button::secondary(b.label).tooltip(b.tip).show(ui, theme) {
                acts.push(Act::Open(b.open));
            }
        }
        // With its program gone, the folder itself is what is there to show.
        let shown = if game.state == State::ProgramGone { game.folder.clone() } else { game.show.clone() };
        if game.folder_here && widgets::Button::ghost(t("chat.transfer_rows.show_in_folder")).tooltip(t("apps_shelf.show_in_folder_hint")).show(ui, theme) {
            acts.push(Act::Open(crate::games::Launch::ShowInFolder(shown)));
        }
    });
    if game.store != Store::Added {
        return;
    }
    let editing = page.renaming.as_ref().filter(|(p, _)| g::same_file(p, &game.show)).map(|(_, n)| n.clone());
    ui.horizontal_wrapped(|ui| match editing {
        Some(typed) => {
            let mut typed = typed;
            let edit = ui.add(egui::TextEdit::singleline(&mut typed).desired_width(240.0).hint_text(t("apps_shelf.its_name")));
            let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if edit.changed() {
                acts.push(Act::StartRename(game.show.clone(), typed.clone()));
            }
            if widgets::Button::primary(t("common.save")).size(widgets::ButtonSize::Small).show(ui, theme) || enter {
                acts.push(Act::Rename(game.show.clone(), typed.clone()));
            }
            if widgets::Button::secondary(t("common.cancel")).size(widgets::ButtonSize::Small).show(ui, theme) {
                acts.push(Act::CancelRename);
            }
        }
        None => {
            if widgets::Button::ghost(t("files.edit.rename")).size(widgets::ButtonSize::Small).tooltip(t("apps_shelf.rename_hint")).show(ui, theme) {
                acts.push(Act::StartRename(game.show.clone(), game.name.clone()));
            }
            if widgets::Button::ghost(t("files.edit.remove")).size(widgets::ButtonSize::Small).tooltip(t("apps_shelf.remove_hint")).show(ui, theme) {
                acts.push(Act::Remove(game.show.clone()));
            }
        }
    });
}

/// Its numbers, each only when its store keeps it.
fn about(ui: &mut egui::Ui, theme: &Theme, game: &Game) {
    let d = &game.details;
    let mut rows: Vec<(&str, String)> = Vec::new();
    if let Some(m) = d.played_minutes.filter(|m| *m > 0) {
        rows.push((t("apps_shelf.played"), g::played_words(m)));
    }
    if let Some(at) = d.last_played {
        rows.push((t("characters.last_played"), g::day_words(at, false)));
    }
    if let Some(s) = d.size {
        rows.push((t("apps_shelf.size_on_disk"), g::size_words(s)));
    }
    if let Some(at) = d.updated {
        rows.push((t("apps_shelf.last_updated"), g::day_words(at, false)));
    }
    if let Some(v) = &d.version {
        rows.push((t("diagnostics.version"), v.clone()));
    }
    rows.push((t("apps_shelf.installed_in"), game.folder.display().to_string()));
    heading(ui, theme, t("apps_shelf.about"), None);
    shelf::facts(ui, theme, ("apps_game_about", &game.id), &rows);
}

/// Its achievements: how many of how many, a bar, and the list (the unlocked first, with the day).
fn achievements(ui: &mut egui::Ui, theme: &Theme, page: &g::GamesPart, game: &Game, acts: &mut Vec<Act>) {
    let Some(a) = &game.details.achievements else { return };
    let count = match a.unlocked() {
        Some(n) => tf("apps_shelf.n_of", &[("n", &n), ("total", &a.total())]),
        None => format!("{}", a.total()),
    };
    heading(ui, theme, t("apps_shelf.achievements"), Some(&count));
    match a.unlocked() {
        Some(n) => cover_tile::thin_bar(ui, theme, n as f32 / a.total().max(1) as f32, ui.available_width()),
        None => {
            ui.label(RichText::new(t("apps_shelf.achievements_unknown")).size(theme.font_size_small).color(theme.text_muted()));
        }
    }
    ui.add_space(theme.spacing_sm);
    let shown = if page.show_all.achievements { a.list.len() } else { FIRST_ACHIEVEMENTS.min(a.list.len()) };
    for item in &a.list[..shown] {
        let unlocked = item.unlocked == Some(true);
        ui.horizontal(|ui| {
            let (icon, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_body + theme.spacing_sm), Sense::hover());
            if unlocked {
                icons::paint_check(ui.painter(), icon, theme.success());
            } else {
                icons::paint_lock(ui.painter(), icon, theme.text_muted());
            }
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let color = if unlocked { theme.text_primary() } else { theme.text_secondary() };
                    ui.label(RichText::new(&item.name).size(theme.font_size_body).color(color));
                    if let Some(at) = item.unlocked_at {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(g::day_words(at, true)).size(theme.font_size_small).color(theme.text_muted()));
                        });
                    }
                });
                let description = if item.hidden && !unlocked { t("apps_shelf.achievement_hidden") } else { item.description.as_str() };
                if !description.is_empty() {
                    ui.add(egui::Label::new(RichText::new(description).size(theme.font_size_small).color(theme.text_muted())).wrap());
                }
            });
        });
        ui.add_space(theme.spacing_xs);
    }
    if a.list.len() > FIRST_ACHIEVEMENTS {
        let words = if page.show_all.achievements { t("apps_shelf.show_fewer").to_string() } else { tf("apps_shelf.show_all", &[("n", &a.list.len())]) };
        if widgets::Button::ghost(&words).size(widgets::ButtonSize::Small).show(ui, theme) {
            acts.push(Act::ShowAll(ShowAll { achievements: !page.show_all.achievements, ..page.show_all }));
        }
    }
}

/// The person's screenshots: small, newest first; a click shows one large.
fn screenshots(ui: &mut egui::Ui, theme: &Theme, page: &g::GamesPart, game: &Game, acts: &mut Vec<Act>) {
    let Some(s) = &game.details.screenshots else { return };
    heading(ui, theme, t("apps_shelf.screenshots"), Some(&s.total.to_string()));
    let gap = theme.spacing_sm;
    let cell_w = ((ui.available_width() - gap * (SHOTS_ACROSS as f32 - 1.0)) / SHOTS_ACROSS as f32).floor();
    let cell = Vec2::new(cell_w, (cell_w * 9.0 / 16.0).round());
    let shown = if page.show_all.screenshots { MOST_SCREENSHOTS.min(s.shots.len()) } else { FIRST_SCREENSHOTS.min(s.shots.len()) };
    for (row, chunk) in s.shots[..shown].chunks(SHOTS_ACROSS).enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (col, shot) in chunk.iter().enumerate() {
                let index = row * SHOTS_ACROSS + col;
                let (rect, resp) = ui.allocate_exact_size(cell, Sense::click());
                // Steam's own small copy when there is one: quicker to read than the picture.
                let source = shot.thumb.as_deref().unwrap_or(&shot.path);
                let picture = thumbnails::get(ui.ctx(), source, cell_w);
                paint_shot(ui, theme, rect, picture, resp.hovered());
                if resp.clicked() {
                    acts.push(Act::ShowShot(index));
                }
                resp.on_hover_text(t("apps_shelf.show_large"));
            }
        });
        ui.add_space(gap);
    }
    ui.horizontal_wrapped(|ui| {
        if s.shots.len() > FIRST_SCREENSHOTS {
            let words = if page.show_all.screenshots { t("apps_shelf.show_fewer").to_string() } else { tf("apps_shelf.show_all", &[("n", &s.total)]) };
            if widgets::Button::ghost(&words).size(widgets::ButtonSize::Small).show(ui, theme) {
                acts.push(Act::ShowAll(ShowAll { screenshots: !page.show_all.screenshots, ..page.show_all }));
            }
        }
        if widgets::Button::ghost(t("chat.transfer_rows.show_in_folder")).size(widgets::ButtonSize::Small).tooltip(t("apps_shelf.steam_shots_hint")).show(ui, theme) {
            acts.push(Act::Open(crate::games::Launch::ShowInFolder(s.folder.clone())));
        }
    });
    if page.show_all.screenshots && s.total > MOST_SCREENSHOTS {
        ui.label(RichText::new(tf("apps_shelf.newest_shots", &[("n", &MOST_SCREENSHOTS)])).size(theme.font_size_small).color(theme.text_muted()));
    }
}

/// One screenshot in its cell: the picture cropped to fill, or a faint picture mark while it is read.
fn paint_shot(ui: &egui::Ui, theme: &Theme, rect: Rect, picture: Option<(egui::TextureId, Vec2)>, hovered: bool) {
    let corners = egui::CornerRadius::same(theme.border_radius as u8);
    match picture {
        Some((tex, size)) => {
            ui.painter().add(egui::epaint::RectShape::filled(rect, corners, egui::Color32::WHITE).with_texture(tex, cover_tile::fill_uv(size, rect.size())));
        }
        None => {
            ui.painter().rect_filled(rect, corners, theme.bg_tertiary());
            let mark = Rect::from_center_size(rect.center(), Vec2::splat(rect.height() * 0.4));
            icons::paint_picture(ui.painter(), mark, theme.text_muted());
        }
    }
    let stroke = if hovered { Stroke::new(2.0_f32, theme.accent()) } else { Stroke::new(1.0_f32, theme.border()) };
    ui.painter().rect_stroke(rect, corners, stroke, egui::StrokeKind::Inside);
}

/// Its Workshop mods: how many and how large, then each by its number, its size and its day.
fn mods(ui: &mut egui::Ui, theme: &Theme, page: &g::GamesPart, game: &Game, acts: &mut Vec<Act>) {
    let Some(w) = &game.details.workshop else { return };
    let n = w.items.len();
    let note = tn("apps_shelf.workshop", n as i64, &[("size", &g::size_words(w.total_size))]);
    heading(ui, theme, t("apps_shelf.mods"), Some(&note));
    let shown = if page.show_all.mods { n } else { FIRST_MODS.min(n) };
    for item in &w.items[..shown] {
        ui.horizontal(|ui| {
            // The button takes its place first, so a longer language's facts are cut short (whole on
            // hover) and never run under it.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(open) = links::workshop_item(&item.id) {
                    if widgets::Button::ghost(t("apps_shelf.open_in_steam")).size(widgets::ButtonSize::Small).tooltip(t("apps_shelf.mod_open_hint")).show(ui, theme) {
                        acts.push(Act::Open(open));
                    }
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let (icon, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_body), Sense::hover());
                    icons::paint_wrench(ui.painter(), icon.shrink(1.0), theme.text_muted());
                    ui.label(RichText::new(tf("apps_shelf.mod_item", &[("id", &item.id)])).size(theme.font_size_body).color(theme.text_primary()));
                    let mut facts = Vec::new();
                    if let Some(size) = item.size {
                        facts.push(g::size_words(size));
                    }
                    if let Some(at) = item.updated {
                        facts.push(tf("apps_shelf.updated_on", &[("day", &g::day_words(at, true))]));
                    }
                    if !facts.is_empty() {
                        let facts = RichText::new(facts.join(t("common.list_separator"))).size(theme.font_size_small).color(theme.text_muted());
                        ui.add(egui::Label::new(facts).truncate());
                    }
                });
            });
        });
    }
    ui.horizontal_wrapped(|ui| {
        if n > FIRST_MODS {
            let words = if page.show_all.mods { t("apps_shelf.show_fewer").to_string() } else { tf("apps_shelf.show_all", &[("n", &n)]) };
            if widgets::Button::ghost(&words).size(widgets::ButtonSize::Small).show(ui, theme) {
                acts.push(Act::ShowAll(ShowAll { mods: !page.show_all.mods, ..page.show_all }));
            }
        }
        if w.folder_here && widgets::Button::ghost(t("chat.transfer_rows.show_in_folder")).size(widgets::ButtonSize::Small).tooltip(t("apps_shelf.steam_mods_hint")).show(ui, theme) {
            acts.push(Act::Open(crate::games::Launch::ShowInFolder(w.folder.clone())));
        }
    });
    ui.label(RichText::new(t("apps_shelf.mods_note")).size(theme.font_size_small).color(theme.text_muted()));
}

/// Its links: in the store's own app, and on the web (each opened only on a click).
fn links_section(ui: &mut egui::Ui, theme: &Theme, game: &Game, acts: &mut Vec<Act>) {
    let all = links::links(game);
    if all.is_empty() {
        return;
    }
    heading(ui, theme, t("profile_links.links_heading"), None);
    let in_store: Vec<_> = all.iter().filter(|l| matches!(l.opens, Opens::InStore(_))).collect();
    let web: Vec<_> = all.iter().filter(|l| matches!(l.opens, Opens::Web(_))).collect();
    for (title, group) in [(t("apps_shelf.in_steam"), in_store), (t("apps_shelf.on_the_web"), web)] {
        if group.is_empty() {
            continue;
        }
        ui.label(RichText::new(title).size(theme.font_size_small).color(theme.text_secondary()));
        ui.horizontal_wrapped(|ui| {
            for link in group {
                if widgets::Button::secondary(link.label).size(widgets::ButtonSize::Small).tooltip(link.tip).show(ui, theme) {
                    acts.push(match &link.opens {
                        Opens::InStore(l) => Act::Open(l.clone()),
                        Opens::Web(u) => Act::OpenWeb(u.clone()),
                    });
                }
            }
        });
        ui.add_space(theme.spacing_xs);
    }
}

/// A screenshot shown large, over the page: Previous, Next (and the arrow keys), Show in folder.
pub(super) fn viewer(ctx: &egui::Context, theme: &Theme, state: &GuiState) -> Vec<Act> {
    let mut acts = Vec::new();
    let (Some(index), Some(game)) = (state.tools.apps.games.viewer, state.tools.apps.selected_game()) else { return acts };
    let Some(shots) = &game.details.screenshots else { return acts };
    let Some(shot) = shots.shots.get(index) else { return acts };
    let mut open = true;
    let title = tf("apps_shelf.shot_title", &[("name", &game.name), ("n", &(index + 1)), ("total", &shots.shots.len())]);
    let screen = ctx.content_rect().size();
    let max = Vec2::new((screen.x * 0.8).max(320.0), (screen.y * 0.7).max(200.0));
    widgets::dialog(ctx, theme, "apps_screenshot", &title, &mut open, |ui| {
        let picture = thumbnails::get(ui.ctx(), &shot.path, max.x);
        let size = match picture {
            Some((_, s)) => {
                let k = (max.x / s.x).min(max.y / s.y);
                Vec2::new(s.x * k, s.y * k)
            }
            None => Vec2::new(max.x.min(960.0), max.x.min(960.0) * 9.0 / 16.0),
        };
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        paint_shot(ui, theme, rect, picture, false);
        ui.add_space(theme.spacing_sm);
        let (left, right) = ui.input(|i| (i.key_pressed(egui::Key::ArrowLeft), i.key_pressed(egui::Key::ArrowRight)));
        ui.horizontal(|ui| {
            if (widgets::Button::secondary(t("apps_shelf.shot_previous")).disabled(index == 0).show(ui, theme) || left) && index > 0 {
                acts.push(Act::ShowShot(index - 1));
            }
            if (widgets::Button::secondary(t("apps_shelf.shot_next")).disabled(index + 1 >= shots.shots.len()).show(ui, theme) || right) && index + 1 < shots.shots.len() {
                acts.push(Act::ShowShot(index + 1));
            }
            if widgets::Button::ghost(t("chat.transfer_rows.show_in_folder")).tooltip(t("apps_shelf.show_in_folder_hint")).show(ui, theme) {
                acts.push(Act::Open(crate::games::Launch::ShowInFolder(shot.path.clone())));
            }
        });
    });
    if !open {
        acts.push(Act::CloseShot);
    }
    acts
}
