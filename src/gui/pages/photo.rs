//! PHOTO MODE's panel (2026-12-23, docs/design/camera-blur.md section 4): the lens, the focus, the brightness and the
//! button, beside the picture. The camera itself, its keys and the saved file are engine/photo_mode.rs; this only
//! turns the knobs kept in `GuiState.world.photo`. The panel is drawn after the picture is taken, so it is never in it.
//!
//! PEOPLE IN THE PICTURE (2026-12-24): `PhotoState::people`, who stand in the poses of data/characters/poses.ron
//! (engine/photo_people.rs). Their place is kept from where you stand, so they stay put while the camera flies; the
//! panel shows it as the camera sees it, because that is what somebody framing a picture is looking at.

use egui::{Context, RichText};
use humanity_core::i18n::{t, t_dyn, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets::window_fit::Fitted as _;
use crate::gui::widgets::{self, with_hint};
use crate::gui::GuiState;
use crate::renderer::camera_blur;

/// Somebody made up, standing in the picture.
#[derive(Debug, Clone, PartialEq)]
pub struct PhotoPerson {
    /// Their number, which says who they are: their name, their body and their clothes.
    pub who: u32,
    /// Their name, once engine/photo_people.rs has looked it up; two names for two who come together.
    pub name: String,
    /// A row of data/characters/poses.ron.
    pub pose: String,
    pub crew: bool,
    /// Where they stand from you: to your left and ahead, metres, and over the ground there.
    pub left: f32,
    pub ahead: f32,
    pub over_m: f32,
    /// How far they are turned from the way you face, degrees.
    pub turned_deg: f32,
}

/// Where the camera is from where you stand (as `PhotoPerson`), and how far off somebody new is put.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Camera {
    pub left: f32,
    pub ahead: f32,
    pub turned_deg: f32,
    pub aim_m: f32,
}

/// Degrees, from -180 to 180.
fn round_once(deg: f32) -> f32 {
    (deg + 180.0).rem_euclid(360.0) - 180.0
}

impl Camera {
    /// Somebody's place as the camera sees it: metres to the right of the picture's middle, metres off, and degrees
    /// turned from facing the camera.
    fn sees(&self, p: &PhotoPerson) -> [f32; 3] {
        let (sin, cos) = self.turned_deg.to_radians().sin_cos();
        let (left, ahead) = (p.left - self.left, p.ahead - self.ahead);
        [ahead * sin - left * cos, left * sin + ahead * cos, round_once(p.turned_deg - self.turned_deg - 180.0)]
    }

    /// The other way: put them where the camera would see this.
    fn put(&self, p: &mut PhotoPerson, [right, off, turned]: [f32; 3]) {
        let (sin, cos) = self.turned_deg.to_radians().sin_cos();
        p.left = self.left + off * sin - right * cos;
        p.ahead = self.ahead + off * cos + right * sin;
        p.turned_deg = round_once(turned + self.turned_deg + 180.0);
    }
}

/// Photo mode's knobs, while it is open and until the app closes.
#[derive(Debug, Clone, PartialEq)]
pub struct PhotoState {
    pub open: bool,
    /// A button asked for it to be opened or closed (engine/photo_mode.rs does it).
    pub asked: bool,
    /// The lens, millimetres on a full-frame camera, and its range (data/gui/photo_mode.ron).
    pub lens_mm: f32,
    pub lens_range: (f32, f32),
    pub f_number: f32,
    /// Focus on what is at `focus_at` (0..1 from the picture's top left), or at `focus_m` metres.
    pub focus_by_hand: bool,
    pub focus_at: [f32; 2],
    pub focus_m: f32,
    /// The distance in focus now.
    pub in_focus_m: Option<f32>,
    /// Stops brighter or darker than the eye would have it.
    pub brightness: f32,
    pub tilt_deg: f32,
    pub most_tilt_deg: f32,
    pub hide_me: bool,
    /// Who else is in the picture, the most there may be, the one whose knobs are shown, and the poses to choose from.
    pub people: Vec<PhotoPerson>,
    pub most_people: usize,
    /// There are as many as there may be, whoever comes with somebody counted too.
    pub full: bool,
    pub chosen: usize,
    pub poses: Vec<String>,
    pub camera: Camera,
    /// Nothing moves while the picture is made; only in a world of your own.
    pub hold_still: bool,
    pub alone: bool,
    /// Take the picture of the next frame.
    pub take: bool,
    /// Where the last one went, or why it did not.
    pub said: Option<Result<std::path::PathBuf, String>>,
}

impl Default for PhotoState {
    fn default() -> Self {
        Self {
            open: false,
            asked: false,
            lens_mm: 35.0,
            lens_range: (14.0, 200.0),
            f_number: 2.0,
            focus_by_hand: false,
            focus_at: [0.5, 0.5],
            focus_m: 3.0,
            in_focus_m: None,
            brightness: 0.0,
            tilt_deg: 0.0,
            most_tilt_deg: 45.0,
            hide_me: false,
            people: Vec::new(),
            most_people: 0,
            full: false,
            chosen: 0,
            poses: Vec::new(),
            camera: Camera::default(),
            hold_still: true,
            alone: true,
            take: false,
            said: None,
        }
    }
}

/// How far apart somebody new and whoever is there already stand, metres: room for a dancer's arms.
const BESIDE_M: f32 = 1.2;

impl PhotoState {
    /// Where the camera sees somebody new: in the middle of the picture as far off as it aims, or beside whoever
    /// stands there already, right, left, and on outwards.
    fn a_free_place(&self) -> [f32; 3] {
        let off = self.camera.aim_m;
        let taken = |right: f32| {
            self.people.iter().any(|q| {
                let [r, o, _] = self.camera.sees(q);
                (r - right).hypot(o - off) < BESIDE_M * 0.8
            })
        };
        // Each of them can stand in the way of two places at the most, so one more than that is enough.
        let place = |n: usize| n.div_ceil(2) as f32 * if n % 2 == 1 { BESIDE_M } else { -BESIDE_M };
        [(0..=self.people.len() * 2).map(place).find(|r| !taken(*r)).unwrap_or(0.0), off, 0.0]
    }

    /// Photo mode closed: the panel goes, and everybody who was only there for the picture.
    pub fn close(&mut self) {
        self.open = false;
        self.people.clear();
    }
}

/// The keys an action has now, for the panel's words.
fn keys(state: &GuiState, action: humanity_core::input::bindings::GameAction) -> String {
    state.prefs.keybinds.key_words(action)
}

/// What a pose is called: its words, or its own name for one somebody added to the file.
fn pose_words(id: &str) -> String {
    let key = format!("photo.pose.{id}");
    if humanity_core::i18n::has(&key) { t_dyn(&key).to_string() } else { id.replace('_', " ") }
}

/// Who else is in the picture.
fn draw_people(ui: &mut egui::Ui, theme: &Theme, p: &mut PhotoState) {
    use crate::gui::widgets::Hint;
    let small = |words: &str| RichText::new(words).size(theme.font_size_small);
    if p.poses.is_empty() {
        ui.label(small(t("photo.no_poses")).color(theme.text_secondary()));
        return;
    }
    if widgets::Button::secondary(t("photo.add_person")).hint("photo.add_person_hint").disabled(p.full).show(ui, theme) {
        // Somebody not in the picture yet; another day begins with other people.
        let first = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| (d.as_secs() / 60 % 100_000) as u32);
        let who = p.people.iter().map(|q| q.who + 1).max().unwrap_or(first);
        let mut new = PhotoPerson { who, name: String::new(), pose: p.poses[p.people.len() % p.poses.len()].clone(), crew: false, left: 0.0, ahead: 0.0, over_m: 0.0, turned_deg: 0.0 };
        p.camera.put(&mut new, p.a_free_place());
        p.chosen = p.people.len();
        p.people.push(new);
    }
    if p.full {
        ui.label(small(&tf("photo.full", &[("most", &p.most_people.to_string())])).color(theme.text_secondary()));
    }
    if p.people.is_empty() {
        return;
    }
    p.chosen = p.chosen.min(p.people.len() - 1);
    ui.horizontal_wrapped(|ui| {
        for (i, q) in p.people.iter().enumerate() {
            if ui.selectable_label(p.chosen == i, small(&q.name)).hint("photo.person_hint").clicked() {
                p.chosen = i;
            }
        }
    });
    let next = p.people.iter().map(|q| q.who + 1).max().unwrap_or(0);
    let (camera, one) = (p.camera, &mut p.people[p.chosen]);
    ui.horizontal_wrapped(|ui| {
        for id in &p.poses {
            if ui.selectable_label(one.pose == *id, small(&pose_words(id))).hint("photo.pose_hint").clicked() {
                (one.pose, one.name) = (id.clone(), String::new());
            }
        }
    });
    let mut seen = camera.sees(one);
    let was = seen;
    with_hint(ui, "photo.right_hint", |ui| widgets::labeled_slider(ui, theme, t("photo.right"), &mut seen[0], -5.0..=5.0));
    with_hint(ui, "photo.off_hint", |ui| widgets::labeled_slider(ui, theme, t("photo.off"), &mut seen[1], 0.5..=15.0));
    with_hint(ui, "photo.turned_hint", |ui| widgets::labeled_slider(ui, theme, t("photo.turned"), &mut seen[2], -180.0..=180.0));
    if seen != was {
        camera.put(one, seen);
    }
    with_hint(ui, "photo.over_m_hint", |ui| widgets::labeled_slider(ui, theme, t("photo.over_m"), &mut one.over_m, -1.0..=3.0));
    with_hint(ui, "photo.crew_hint", |ui| widgets::toggle(ui, theme, t("photo.crew"), &mut one.crew));
    let mut gone = false;
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::secondary(t("photo.middle")).hint("photo.middle_hint").show(ui, theme) {
            camera.put(one, [0.0, camera.aim_m, 0.0]);
        }
        if widgets::Button::secondary(t("photo.somebody_else")).hint("photo.somebody_else_hint").show(ui, theme) {
            (one.who, one.name) = (next, String::new());
        }
        gone = widgets::Button::secondary(t("photo.take_away")).hint("photo.take_away_hint").show(ui, theme);
    });
    if gone {
        p.people.remove(p.chosen);
    }
}

pub fn draw(ctx: &Context, theme: &Theme, state: &mut GuiState) {
    use humanity_core::input::bindings::GameAction as A;
    if !state.world.photo.open {
        return;
    }
    let (go, leave, shoot) = (
        [A::MoveForward, A::MoveLeft, A::MoveBack, A::MoveRight].map(|a| keys(state, a)).join(" "),
        keys(state, A::MenuBack),
        keys(state, A::Interact),
    );
    let (up, down) = (keys(state, A::Jump), keys(state, A::Crouch));
    let mut open = true;
    let right = ctx.content_rect().right();
    crate::gui::layers::window(ctx, egui::Id::unique("photo_mode"), t("photo.title"), crate::gui::layers::Layer::PageFloat)
        .open(&mut open)
        .default_pos([(right - 360.0).max(8.0), 60.0])
        .default_width(330.0)
        .resizable(true)
        .show_fitted(ctx, |ui| {
            let small = |ui: &mut egui::Ui, words: String| ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_secondary()));
            small(ui, tf("photo.about", &[("move", &go), ("up", &up), ("down", &down), ("leave", &leave)]));
            ui.add_space(theme.spacing_sm);

            ui.label(RichText::new(t("graphics.picture_look")).size(theme.font_size_small).color(theme.text_secondary()));
            crate::gui::pages::settings::graphics::draw_picture_look(ui, theme, state, None);
            ui.add_space(theme.spacing_sm);

            let blurs = state.prefs.settings.depth_of_field != camera_blur::DEFAULT_CHOICE;
            let p = &mut state.world.photo;
            let stops = crate::renderer::exposure::MAX_STOPS;
            with_hint(ui, "photo.lens_hint", |ui| widgets::labeled_slider(ui, theme, t("photo.lens"), &mut p.lens_mm, p.lens_range.0..=p.lens_range.1));
            with_hint(ui, "photo.brightness_hint", |ui| widgets::labeled_slider(ui, theme, t("photo.brightness"), &mut p.brightness, -stops..=stops));
            with_hint(ui, "photo.tilt_hint", |ui| widgets::labeled_slider(ui, theme, t("photo.tilt"), &mut p.tilt_deg, -p.most_tilt_deg..=p.most_tilt_deg));
            ui.add_space(theme.spacing_sm);

            // The one setting is Settings > Graphics > Depth of field: this switch is that choice.
            let mut blur = blurs;
            if with_hint(ui, "photo.blur_hint", |ui| widgets::toggle(ui, theme, t("photo.blur"), &mut blur)) {
                let now = if blur { "photo" } else { camera_blur::DEFAULT_CHOICE };
                state.prefs.settings.depth_of_field = now.to_string();
                state.prefs.settings_dirty = true;
            }
            if blur {
                let (least, most) = (*camera_blur::F_NUMBERS.start(), *camera_blur::F_NUMBERS.end());
                with_hint(ui, "photo.f_number_hint", |ui| widgets::labeled_slider(ui, theme, t("photo.f_number"), &mut p.f_number, least..=most));
                with_hint(ui, "photo.focus_by_hand_hint", |ui| widgets::toggle(ui, theme, t("photo.focus_by_hand"), &mut p.focus_by_hand));
                if p.focus_by_hand {
                    with_hint(ui, "photo.focus_m_hint", |ui| widgets::labeled_slider(ui, theme, t("photo.focus_m"), &mut p.focus_m, 0.2..=50.0));
                } else {
                    small(ui, t("photo.focus_click").to_string());
                }
                if let Some(m) = p.in_focus_m {
                    small(ui, if m > 1000.0 { t("photo.in_focus_far").to_string() } else { tf("photo.in_focus", &[("metres", &format!("{m:.1}"))]) });
                }
            }
            ui.add_space(theme.spacing_sm);

            draw_people(ui, theme, p);
            ui.add_space(theme.spacing_sm);
            with_hint(ui, "photo.hide_me_hint", |ui| widgets::toggle(ui, theme, t("photo.hide_me"), &mut p.hide_me));
            if p.alone {
                with_hint(ui, "photo.hold_still_hint", |ui| widgets::toggle(ui, theme, t("photo.hold_still"), &mut p.hold_still));
            } else {
                small(ui, t("photo.not_alone").to_string());
            }
            ui.add_space(theme.spacing_sm);
            let words = tf("photo.take", &[("key", &shoot)]);
            if widgets::Button::primary(&words).hint("photo.take_hint").show(ui, theme) {
                p.take = true;
            }
            match &p.said {
                Some(Ok(path)) => {
                    small(ui, tf("photo.saved", &[("path", &path.display().to_string())]));
                    if widgets::Button::secondary(t("photo.show")).hint("photo.show_hint").show(ui, theme) {
                        widgets::file_caution::show_in_folder(path);
                    }
                }
                Some(Err(why)) => {
                    ui.label(RichText::new(tf("photo.not_saved", &[("why", why)])).size(theme.font_size_small).color(theme.danger()));
                }
                None => {}
            }
        });
    if !open {
        state.world.photo.asked = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn somebody() -> PhotoPerson {
        PhotoPerson { who: 1, name: String::new(), pose: String::new(), crew: false, left: 0.0, ahead: 0.0, over_m: 0.0, turned_deg: 0.0 }
    }

    /// Seen red 2026-12-24 with `close` leaving them there.
    #[test]
    fn nobody_added_to_a_picture_stays_when_photo_mode_closes() {
        let mut p = PhotoState { open: true, people: vec![somebody()], ..Default::default() };
        p.close();
        assert!(!p.open && p.people.is_empty());
    }

    /// NOBODY NEW STANDS IN SOMEBODY WHO IS THERE (2026-12-25, seen in the game: the second person added stood in the
    /// first). Six in a row, from any camera: the first in the middle of the picture, each other 1.2 m from the last
    /// on one side or the other, all as far off as the camera aims. And a place left free is taken again.
    #[test]
    fn somebody_new_stands_beside_whoever_is_there() {
        for turned_deg in [0.0, 140.0] {
            let mut p = PhotoState { camera: Camera { left: 0.4, ahead: -1.0, turned_deg, aim_m: 3.0 }, ..Default::default() };
            let mut add = |p: &mut PhotoState| {
                let (mut new, at) = (somebody(), p.a_free_place());
                p.camera.put(&mut new, at);
                p.people.push(new);
                at[0]
            };
            let places: Vec<f32> = (0..6).map(|_| add(&mut p)).collect();
            assert!(places.iter().zip([0.0, 1.2, -1.2, 2.4, -2.4, 3.6]).all(|(a, b)| (a - b).abs() < 1e-3), "{places:?}");
            for (i, a) in p.people.iter().enumerate() {
                assert!(p.people[..i].iter().all(|b| (a.left - b.left).hypot(a.ahead - b.ahead) > 1.1), "{a:?} stands in somebody");
            }
            p.people.remove(1);
            assert!((add(&mut p) - 1.2).abs() < 1e-3, "the place somebody left is free again");
        }
    }

    #[test]
    fn a_pose_somebody_added_is_called_what_they_called_it() {
        assert_eq!(pose_words("walk_on_the_moon"), "walk on the moon");
        assert_eq!(pose_words("wave"), t("photo.pose.wave"));
    }

    /// WHAT THE CAMERA SEES IS WHERE THEY STAND. You face north; the camera is 2 m to your left, looking back east
    /// over your way (a quarter turn to the right). Three metres off and one to the right in that picture is one
    /// metre to your right and one behind you. And the sliders leave anybody where they read them, from any camera.
    /// Seen red 2026-12-24 with one sign of the turn the other way.
    #[test]
    fn a_place_in_the_picture_is_a_place_in_the_world() {
        let east = Camera { left: 2.0, ahead: 0.0, turned_deg: -90.0, aim_m: 3.0 };
        let mut p = somebody();
        east.put(&mut p, [1.0, 3.0, 0.0]);
        assert!((p.left + 1.0).abs() < 1e-5 && (p.ahead + 1.0).abs() < 1e-5, "{p:?}");
        assert!((p.turned_deg - 90.0).abs() < 1e-3, "facing the camera, which is to your left: {p:?}");
        for turned_deg in [-170.0, -30.0, 0.0, 77.0, 180.0] {
            let camera = Camera { left: -1.2, ahead: 0.7, turned_deg, aim_m: 3.0 };
            let seen = camera.sees(&p);
            let mut q = p.clone();
            camera.put(&mut q, seen);
            assert!((q.left - p.left).abs() < 1e-4 && (q.ahead - p.ahead).abs() < 1e-4 && round_once(q.turned_deg - p.turned_deg).abs() < 1e-2, "{q:?} for {p:?}");
        }
    }
}
