//! THE WALL OF FACES ON THE AVATAR PAGE (2026-12-25, docs/design/bodies-from-bones.md, "A wall of faces"): made-up
//! people from everywhere to start from (`data/characters/faces.ron`, `humanity_core::faces`), grouped by place and
//! hung in a new order each time the page opens, so nobody is the first or the usual one. A click starts from
//! somebody; more clicks mix a few of them like a family. Face, skin, hair and body come each on its own. The person
//! on the stage changes at once, every slider goes on from there, and one button brings back the look they had before
//! they picked.

use egui::{Rect, RichText, ScrollArea, Vec2};
use humanity_core::faces::{Faces, Take};
use humanity_core::i18n::{t, t_dyn, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, thumbnails, Hint};
use crate::gui::GuiState;

/// How high the wall is before it scrolls, in lines of text and as a share of the panel it is in (the sliders under it stay
/// in sight in a low window), and the least width of a face on it (points).
const WALL_LINES: f32 = 24.0;
const WALL_SHARE: f32 = 0.5;
const TILE_MIN: f32 = 76.0;
/// A picture's height beside its width.
const TALL: f32 = 1.25;

/// Another order each time.
pub(super) fn fresh_seed() -> u32 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_millis() as u32)
}

pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let Some(faces) = state.player.characters.faces.clone() else { return };
    thumbnails::next_frame();
    // Opened anew: a new order, and nobody picked.
    let pass = ui.ctx().cumulative_pass_nr();
    let wall = &mut state.player.characters.wall;
    if wall.drawn == 0 || pass > wall.drawn + 1 {
        *wall = crate::gui::characters::FacesWall { seed: fresh_seed(), take: wall.take, ..Default::default() };
    }
    wall.drawn = pass;
    let (seed, picked, was) = (wall.seed, wall.picked.clone(), wall.take);

    super::rows::section(ui, theme, t("characters.faces"));
    super::hint(ui, theme, &tf("characters.faces_note", &[("n", &faces.most)]));
    let mut take = was;
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("characters.faces_take")).color(theme.text_secondary()));
        for (on, word, words) in [
            (&mut take.face, "characters.faces_take_face", "characters.faces_take_face_hint"),
            (&mut take.skin, "characters.faces_take_skin", "characters.faces_take_skin_hint"),
            (&mut take.hair, "characters.faces_take_hair", "characters.faces_take_hair_hint"),
            (&mut take.body, "characters.faces_take_body", "characters.faces_take_body_hint"),
        ] {
            if ui.selectable_label(*on, t(word)).hint(words).clicked() {
                *on = !*on;
            }
        }
    });

    let mut clicked = None;
    let reduce = state.prefs.settings.reduce_motion;
    let area = ScrollArea::vertical().max_height((theme.font_size_body * WALL_LINES).min(ui.clip_rect().height() * WALL_SHARE)).auto_shrink([false, true]);
    let list = widgets::fling::vertical(ui, "faces_wall", reduce, area, |ui| {
        let gap = theme.spacing_xs;
        ui.spacing_mut().item_spacing = Vec2::splat(gap);
        let width = ui.available_width();
        let across = (((width + gap) / (TILE_MIN + gap)).floor() as usize).max(1);
        let w = ((width - gap * (across - 1) as f32) / across as f32).floor();
        for (place, of) in faces.shuffled(seed) {
            let name = t_dyn(&format!("characters.place_{place}"));
            ui.label(RichText::new(name).size(theme.font_size_small).color(theme.text_secondary()));
            for row in of.chunks(across) {
                ui.horizontal(|ui| {
                    for &i in row {
                        if tile(ui, theme, &faces, i, name, w, picked.contains(&i)) {
                            clicked = Some(i);
                        }
                    }
                });
            }
        }
    });
    widgets::hint::name_scroll_area(ui, list.id, t("characters.faces"), "characters.faces_wall_hint");

    let mut again = false;
    let mut back = false;
    if !picked.is_empty() {
        ui.horizontal_wrapped(|ui| {
            if picked.len() > 1 {
                again = ui.button(t("characters.faces_again")).hint("characters.faces_again_hint").clicked();
            }
            back = ui.button(t("characters.faces_back")).hint("characters.faces_back_hint").clicked();
        });
    }
    ui.add_space(theme.spacing_sm);
    act(state, &faces, take, clicked, again, back);
}

/// What was pressed this frame, done.
fn act(state: &mut GuiState, faces: &Faces, take: Take, clicked: Option<usize>, again: bool, back: bool) {
    let characters = &mut state.player.characters;
    let (wall, look) = (&mut characters.wall, &mut state.player.appearance);
    let was = std::mem::replace(&mut wall.take, take);
    if let Some(i) = clicked {
        // The first pick: this is the look to go back to.
        if wall.picked.is_empty() {
            wall.before = Some(look.clone());
        }
        match wall.picked.iter().position(|&p| p == i) {
            Some(at) => {
                wall.picked.remove(at);
            }
            None => {
                // One more than may be mixed: the one picked longest ago makes room.
                if wall.picked.len() >= faces.most {
                    wall.picked.remove(0);
                }
                wall.picked.push(i);
            }
        }
        wall.child = 0;
    }
    if again {
        wall.child += 1;
    }
    if back {
        wall.picked.clear();
    }
    if !(clicked.is_some() || again || back || was != take) {
        return;
    }
    // What is no longer taken, or taken from nobody any more, is their own again.
    let left = clicked.is_some() || back;
    let own = if wall.picked.is_empty() && left {
        Take::ALL
    } else {
        Take { face: was.face && !take.face, skin: was.skin && !take.skin, hair: was.hair && !take.hair, body: was.body && !take.body }
    };
    if let Some(before) = wall.before.as_ref().filter(|_| left || !wall.picked.is_empty()) {
        faces.copy(before, own, look);
    }
    if let Some(from) = faces.mix(&wall.picked, wall.child) {
        faces.copy(&from, take, look);
    }
    state.player.appearance_dirty = true;
}

/// One face, `w` points wide: its picture, or the place's name where it has none. Whether it was clicked.
fn tile(ui: &mut egui::Ui, theme: &Theme, faces: &Faces, i: usize, place: &str, w: f32, picked: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, (w * TALL).round()), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let corners = egui::CornerRadius::same(theme.border_radius as u8);
        ui.painter().rect_filled(rect, corners, theme.bg_card());
        let path = humanity_core::storage::data_dir().join("characters/faces").join(format!("{}.jpg", faces.faces[i].id));
        let across = w * TALL;
        match thumbnails::get(ui.ctx(), &path, across) {
            Some((picture, size)) => {
                // The middle of it, as wide or as high as the tile.
                let fill = (rect.width() / size.x).max(rect.height() / size.y);
                let part = rect.size() / (size * fill) / 2.0;
                egui::Image::new((picture, rect.size())).uv(Rect::from_min_max((egui::vec2(0.5, 0.5) - part).to_pos2(), (egui::vec2(0.5, 0.5) + part).to_pos2())).corner_radius(corners).paint_at(ui, rect);
            }
            None if thumbnails::failed(ui.ctx(), &path, across) => {
                let words = ui.painter().layout(place.to_string(), egui::FontId::proportional(theme.font_size_small), theme.text_secondary(), rect.width() - 2.0 * theme.spacing_xs);
                ui.painter().galley(rect.center() - words.size() / 2.0, words, theme.text_secondary());
            }
            None => {}
        }
        let edge = match (picked, resp.hovered()) {
            (true, _) => egui::Stroke::new(3.0_f32, theme.accent()),
            (_, true) => egui::Stroke::new(1.0_f32, theme.accent_hover()),
            _ => egui::Stroke::new(1.0_f32, theme.border()),
        };
        ui.painter().rect_stroke(rect, corners, edge, egui::StrokeKind::Inside);
    }
    // (Numbered as in the file, so that whoever cannot see the picture can find somebody again.)
    let number = 1 + faces.faces[..i].iter().filter(|f| f.place == faces.faces[i].place).count();
    resp.called(&tf("characters.faces_one", &[("place", &place), ("n", &number)])).hint("characters.faces_one_hint").clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_core::ecs::components::Appearance;

    fn state() -> (GuiState, std::sync::Arc<Faces>) {
        let faces = std::sync::Arc::new(crate::gui::characters::shipped_faces());
        let mut state = GuiState::default();
        state.player.characters.faces = Some(faces.clone());
        state.player.appearance = faces.mix(&[5], 0).unwrap();
        state.player.appearance.height_scale = 1.1;
        (state, faces)
    }

    fn same(a: &Appearance, b: &Appearance) -> bool {
        format!("{a:?}") == format!("{b:?}")
    }

    /// PICK, MIX, LEAVE OUT, TAKE A PART, GO BACK (2026-12-25): one click is that person, two a mix of both, a click on
    /// one of them again leaves the other; what is not taken is one's own again, at once and exactly; and one's height
    /// is one's own all along.
    /// Seen red 2026-12-25 with a part taken back too late: "their own skin again".
    #[test]
    fn a_wall_is_picked_from_and_gone_back_from() {
        let (mut s, f) = state();
        let mine = s.player.appearance.clone();
        let with = |who: &[usize], child: u32| Appearance { height_scale: 1.1, lashes: mine.lashes.clone(), ..f.mix(who, child).unwrap() };
        act(&mut s, &f, Take::ALL, Some(20), false, false);
        assert!(same(&s.player.appearance, &with(&[20], 0)), "one click is that person");
        act(&mut s, &f, Take::ALL, Some(40), false, false);
        assert!(same(&s.player.appearance, &with(&[20, 40], 0)), "two are mixed");
        act(&mut s, &f, Take::ALL, None, true, false);
        assert!(same(&s.player.appearance, &with(&[20, 40], 1)) && s.player.characters.wall.child == 1, "another child");
        act(&mut s, &f, Take::ALL, Some(20), false, false);
        assert!(same(&s.player.appearance, &with(&[40], 0)), "the other alone");
        act(&mut s, &f, Take { skin: false, ..Take::ALL }, None, false, false);
        assert_eq!((s.player.appearance.skin_tone, &s.player.appearance.skin_age), (mine.skin_tone, &mine.skin_age), "their own skin again");
        assert_eq!(s.player.appearance.hair_color, f.mix(&[40], 0).unwrap().hair_color, "and still the other's hair");
        s.player.appearance_dirty = false;
        act(&mut s, &f, Take { skin: false, ..Take::ALL }, None, false, false);
        assert!(!s.player.appearance_dirty, "nothing pressed, nothing done");
        act(&mut s, &f, Take { skin: false, ..Take::ALL }, None, false, true);
        assert!(same(&s.player.appearance, &mine) && s.player.characters.wall.picked.is_empty(), "back to the look they had");
    }

    /// NEVER MORE THAN MAY BE MIXED, AND THE LAST ONE LEFT OUT IS NOBODY: a fifth pick lets the first go; leaving the
    /// only one out brings one's own look back.
    /// Seen red 2026-12-25 with nine more allowed: "left: [10, 11, 12, 13, 14]".
    #[test]
    fn a_fifth_pick_lets_the_first_go() {
        let (mut s, f) = state();
        let mine = s.player.appearance.clone();
        for i in 0..=f.most {
            act(&mut s, &f, Take::ALL, Some(i + 10), false, false);
        }
        assert_eq!(s.player.characters.wall.picked, (11..11 + f.most).collect::<Vec<_>>());
        for i in 11..11 + f.most {
            act(&mut s, &f, Take::ALL, Some(i), false, false);
        }
        assert!(same(&s.player.appearance, &mine), "nobody picked is one's own look");
    }

    /// A SLIDER MOVED WITH NOBODY PICKED STAYS: turning a part on or off then changes nothing, also after somebody was
    /// picked and left out again.
    /// Seen red 2026-12-25 with the look put back whenever a part is chosen: "same(&s.player.appearance, &moved)".
    #[test]
    fn choosing_parts_with_nobody_picked_changes_nothing() {
        let (mut s, f) = state();
        act(&mut s, &f, Take::ALL, Some(3), false, false);
        act(&mut s, &f, Take::ALL, Some(3), false, false);
        s.player.appearance.detail.insert("nose_hump".into(), 0.33);
        let moved = s.player.appearance.clone();
        act(&mut s, &f, Take::NONE, None, false, false);
        act(&mut s, &f, Take::ALL, None, false, false);
        assert!(same(&s.player.appearance, &moved));
    }

    /// EVERY FACE ON THE WALL HAS ITS PICTURE, AND NO PICTURE IS WITHOUT ITS FACE: small, as high as it says, and read.
    /// Seen red 2026-12-25 without the pictures: "arctic_1.jpg: No such file or directory".
    #[test]
    fn every_face_has_its_picture() {
        let f = crate::gui::characters::shipped_faces();
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/characters/faces");
        for p in &f.faces {
            let at = dir.join(format!("{}.jpg", p.id));
            let img = image::open(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display()));
            assert_eq!((img.width(), img.height()), (320, 400), "{}", at.display());
        }
        let there = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).filter(|e| e.file_name().to_string_lossy().ends_with(".jpg")).count();
        assert_eq!(there, f.faces.len(), "pictures and faces");
    }
}
