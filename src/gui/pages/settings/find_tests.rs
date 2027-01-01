// Child of pages/settings/find.rs: "Find a setting" on the whole Settings page, drawn headless and
// pressed as a person would.

use super::*;
use egui::Vec2;
use crate::gui::pages::apps::tests::{at, exact, texts};

const DESKTOP: Vec2 = Vec2::new(1600.0, 900.0);
/// A phone held upright: the sections are a list across the top there.
const PHONE: Vec2 = Vec2::new(412.0, 915.0);

struct Page {
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
    size: Vec2,
}

fn page(size: Vec2) -> Page {
    crate::config::keep_saves_off_disk();
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    let mut state = GuiState::default();
    // The computer's own sound devices are not asked for in a test.
    state.prefs.audio_devices_loaded = true;
    state.go(GuiPage::Settings, crate::gui::How::Beside);
    let mut p = Page { ctx, theme, state, size };
    // Past the frames the page holds its first section while it settles.
    p.draw(40, 0.0);
    p
}

impl Page {
    fn frame(&mut self, later: f64, events: Vec<egui::Event>) -> egui::FullOutput {
        let time = Some(self.ctx.input(|i| i.time) + later);
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)), time, events, ..Default::default() };
        let (theme, state) = (&mut self.theme, &mut self.state);
        self.ctx.run_pass(input, |ctx| super::super::draw(ctx, theme, state))
    }

    fn draw(&mut self, frames: usize, later: f64) -> egui::FullOutput {
        (1..frames).for_each(|_| drop(self.frame(later, Vec::new())));
        self.frame(later, Vec::new())
    }

    /// Type `words` in the box, in place of what was there.
    fn look_for(&mut self, words: &str) -> egui::FullOutput {
        self.state.prefs.settings.find.typed.clear();
        self.draw(1, 0.0);
        self.ctx.memory_mut(|m| m.request_focus(box_id()));
        self.frame(0.0, vec![egui::Event::Text(words.to_string())]);
        self.draw(2, 0.0)
    }

    fn found(&self) -> Vec<Found> {
        self.state.prefs.settings.find.found()
    }

    /// The first result that says `name`: the box over the results may say the same words.
    fn result(&self, out: &egui::FullOutput, name: &str) -> egui::Pos2 {
        let typed_in = self.ctx.read_response(box_id()).expect("the box").rect;
        let said = texts(out);
        said.iter().find(|(w, r)| w == name && !typed_in.contains(r.center())).unwrap_or_else(|| panic!("{name:?} is listed at {:?}: {said:?}", self.size)).1.center()
    }

    fn click(&mut self, pos: egui::Pos2) {
        let button = |pressed| vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE }];
        self.frame(0.0, vec![egui::Event::PointerMoved(pos)]);
        self.frame(0.0, button(true));
        self.frame(0.0, button(false));
    }
}

fn size_of_everything() -> Found {
    Found::Setting(SettingsCategory::Basics, t("settings.font_size").to_string())
}

/// THE SIZE IS FOUND BY EVERY WORD PEOPLE HAVE FOR IT (the operator, 2026-12-24: "Where's the GUI
/// scale slider?"), first in the list, and by its own name.
// Seen red 2026-12-25 with the other words left out: "scale" found nothing; and with a name that has the word
// before a setting called exactly that: "scale" found Render scale first.
#[test]
fn the_size_is_found_by_every_word_for_it() {
    let mut p = page(DESKTOP);
    for words in ["scale", "GUI scale", "ui scale", "font", "text size", "bigger", t("settings.font_size")] {
        p.look_for(words);
        assert_eq!(p.found().first(), Some(&size_of_everything()), "{words:?} finds it first: {:?}", p.found());
    }
    p.look_for("zoom");
    assert!(p.found().contains(&size_of_everything()), "zoom finds it too: {:?}", p.found());
}

/// A PRESS GOES TO THE SETTING AND MARKS IT, on a desktop and on a phone: its row stands in sight,
/// ringed for a few seconds and then not, and the way there is a step Back undoes. Enter goes to the
/// first one found.
// Seen red 2026-12-25 with the press landing beside the result, so nothing went there: "the setting is in
// sight", its row 24,043 points down.
#[test]
fn a_press_goes_to_the_setting_and_marks_it() {
    for size in [DESKTOP, PHONE] {
        let mut p = page(size);
        let ring = |p: &Page| p.state.prefs.settings.find.marked.is_some();
        // The last section but two, far down the page.
        let name = t("settings.controls.invert_y");
        let out = p.look_for(name);
        p.click(p.result(&out, name));
        let out = p.draw(10, 0.0);
        let row = p.state.prefs.settings.find.rows.iter().find(|(_, r)| r.name == name).expect("its row").1.rect;
        assert!(row.top() > 0.0 && row.bottom() < size.y, "the setting is in sight at {size:?}: {row:?}");
        assert!(texts(&out).iter().any(|(w, r)| w == name && row.contains(r.center())), "and drawn there");
        assert!(ring(&p), "marked");
        assert_eq!(p.state.prefs.settings.category, SettingsCategory::Controls, "its section is the current one");
        assert!(p.state.back(), "a step of the history");
        p.look_for("scale");
        p.frame(0.0, vec![egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]);
        p.draw(10, 0.0);
        assert_eq!(p.state.prefs.settings.find.marked.as_ref().map(|m| m.name.as_str()), Some(t("settings.font_size")), "Enter goes to the first");
        p.draw(3, finder::MARKED_FOR);
        assert!(!ring(&p), "the mark goes");
    }
}

/// THE SECTION NAMED AS CURRENT IS THE SETTING'S OWN, on a phone's own layout, for the first setting of
/// every section: those stand closest under their titles, so too much room kept over a setting
/// (`ROOM_OVER`) names the section before it.
// Seen red 2026-12-25 with that room at 200: at "Size of everything" the section was Account, not Basics.
#[test]
fn a_setting_gone_to_names_its_own_section() {
    humanity_core::platform::device::set_phone_preview_here(Some(true));
    let mut p = page(PHONE);
    let mut firsts: Vec<(SettingsCategory, String)> = Vec::new();
    for (section, row) in &p.state.prefs.settings.find.rows {
        if !firsts.iter().any(|(s, _)| s == section) {
            firsts.push((*section, row.name.clone()));
        }
    }
    let mut looked_at = 0;
    for (section, name) in firsts {
        open(&mut p.state, Found::Setting(section, name.clone()));
        p.draw(6, 0.0);
        let row = p.state.prefs.settings.find.place_of(section, &name).expect("its row");
        // At the page's end a section cannot come up to the top.
        if row.bottom() < PHONE.y / 2.0 {
            assert_eq!(p.state.prefs.settings.category, section, "at {name:?}, which stands at {row:?}");
            looked_at += 1;
        }
    }
    humanity_core::platform::device::set_phone_preview_here(None);
    assert!(looked_at >= 8, "most sections come up to the top: {looked_at}");
}

/// EVERYTHING ON THE PAGE CAN BE FOUND BY ITS NAME: each setting it draws, each section, and the
/// Theme page, where how the app looks went. Words nothing has say so, and "All sections" gives the
/// list back.
// Seen red 2026-12-25 with the names' capitals left in: "Size of everything" is found by its name.
#[test]
fn every_setting_and_section_is_found_by_its_name() {
    let mut p = page(DESKTOP);
    let rows: Vec<_> = p.state.prefs.settings.find.rows.iter().map(|(c, r)| Found::Setting(*c, r.name.clone())).collect();
    assert!(rows.len() > 80, "the page's settings are heard: {}", rows.len());
    for row in rows {
        let Found::Setting(_, name) = &row else { unreachable!() };
        p.state.prefs.settings.find.typed = name.clone();
        assert!(p.found().contains(&row), "{name:?} is found by its name");
    }
    for (_, cat) in SECTIONS {
        p.state.prefs.settings.find.typed = section_name(*cat).to_string();
        assert_eq!(p.found().first(), Some(&Found::Section(*cat)), "{}", section_name(*cat));
    }
    p.look_for("dark mode");
    assert_eq!(p.found(), [Found::ThemePage]);
    let out = p.look_for("qwxz");
    assert!(exact(&out, t("settings.find.none")), "it says so: {:?}", texts(&out));
    p.click(at(&out, t("settings.find.all")).expect("the way back").center());
    let out = p.draw(2, 0.0);
    assert!(exact(&out, section_name(SettingsCategory::Wallet)) && !p.state.prefs.settings.find.searching(), "the sections again");
}

/// EVERY SECTION LISTED IS ON THE PAGE: pressed in the list, its title comes into sight. Credits was
/// listed and never drawn from 2026-08-26 to 2026-12-24 (BUG-792).
// Seen red 2026-12-25 with the last section left out of the scroll, as it was: "Credits is drawn beside the
// list, not only in it: [16.0]".
#[test]
fn every_section_listed_is_on_the_page() {
    let mut p = page(Vec2::new(1600.0, 90_000.0));
    let out = p.draw(2, 0.0);
    for (id, cat) in SECTIONS {
        let name = section_name(*cat);
        let at: Vec<f32> = texts(&out).iter().filter(|(w, _)| w == name).map(|(_, r)| r.left()).collect();
        let list = at.iter().copied().fold(f32::INFINITY, f32::min);
        assert!(at.iter().any(|x| *x > list + 100.0), "{id} is drawn beside the list, not only in it: {at:?}");
    }
}

/// THE DATA FILE NAMES REAL THINGS: every setting in it is a row the page draws, every section has
/// other words and every id is one of ours or the website's, and every key has words.
// Seen red 2026-12-25 with a setting misspelt in the file: "graphics.vsink has words"; and with headings that
// do not say their names (named_rows::heading): "graphics.anti_aliasing is a setting on the page".
#[test]
fn the_other_words_are_for_real_settings() {
    let p = page(DESKTOP);
    let other = read();
    let said = |key: &str| assert!(!t_dyn(key).is_empty() && t_dyn(key) != key, "{key} has words");
    assert!(!other.settings.is_empty());
    for (name, words) in &other.settings {
        said(name);
        said(words);
        // A cap shows only while the frame rate has one.
        if name != "graphics.fps_foreground" {
            assert!(p.state.prefs.settings.find.rows.iter().any(|(_, r)| r.name == t_dyn(name)), "{name} is a setting on the page");
        }
    }
    let website = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/web/pages/settings.html")).expect("the website's page");
    for (id, words) in &other.sections {
        said(words);
        assert!(SECTIONS.iter().any(|(s, _)| s.to_lowercase() == *id) || website.contains(&format!("id=\"sec-{id}\"")), "{id} is a section");
    }
    for (id, _) in SECTIONS {
        assert!(other.sections.contains_key(&id.to_lowercase()), "{id} has other words");
    }
    said(&other.theme_page);
}
