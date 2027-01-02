// Child of pages/settings/find.rs: "Find a setting" on the whole Settings page, drawn headless and
// pressed as a person would.

use super::*;
use egui::Vec2;
use crate::gui::pages::apps::tests::{at, exact, texts};

const DESKTOP: Vec2 = Vec2::new(1600.0, 900.0);
/// A phone held upright: the box stands under the title there.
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
        // Under another picture than the one looked from.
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
    p.look_for("a");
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
    p.look_for("a");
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
    assert!(exact(&out, t("settings.groups.sound")) && !p.state.prefs.settings.find.searching(), "the pictures again");
}

/// EVERY SECTION CAN BE OPENED FROM THE FRONT: its picture is there, a press on it opens its part, and the
/// section stands there under its name. Credits was listed and never drawn from 2026-08-26 to 2026-12-24 (BUG-792).
///
/// Seen red 2027-01-01 with the history not telling the front from a section: "back at the pictures".
#[test]
fn every_section_is_opened_from_the_front() {
    for group in super::super::groups::all() {
        let mut p = page(Vec2::new(1600.0, 40_000.0));
        let out = p.draw(2, 0.0);
        let name = t_dyn(&group.name);
        p.click(at(&out, name).unwrap_or_else(|| panic!("{name} is on the front")).center());
        let out = p.draw(3, 0.0);
        assert!(!p.state.prefs.settings.front && group.sections.contains(&p.state.prefs.settings.category), "{name} opened");
        assert!(exact(&out, name), "its name stands at the top");
        for cat in &group.sections {
            let named = texts(&out).iter().filter(|(w, _)| w == section_name(*cat)).count();
            assert!(group.sections.len() == 1 || named >= 2, "{} stands in the row at the top and over its settings: {named}", section_name(*cat));
        }
        p.click(at(&out, t("settings.front.back")).expect("the way back").center());
        assert!(p.state.prefs.settings.front, "back at the pictures");
    }
}

/// WHAT IS LOOKED FOR IS HEARD FROM EVERY SECTION, and nobody sees or presses what is drawn for that.
///
/// Seen red 2027-01-01 with the searched sections drawn in sight: "only the head and the words that nothing
/// is found", and the whole account section after them.
#[test]
fn the_sections_heard_while_looking_are_not_seen() {
    let mut p = page(DESKTOP);
    let out = p.look_for("qwxz");
    let heard: std::collections::BTreeSet<&str> = p.state.prefs.settings.find.rows.iter().map(|(c, _)| section_name(*c)).collect();
    assert!(heard.len() >= 12, "most sections have settings with names: {heard:?}");
    let seen: Vec<String> = texts(&out).into_iter().map(|(w, _)| w).collect();
    assert!(seen.len() < 12, "only the head and the words that nothing is found: {seen:?}");
}

/// THE DATA FILE NAMES REAL THINGS: every setting in it is a row the page draws, every section has
/// other words and every id is one of ours or the website's, and every key has words.
// Seen red 2026-12-25 with a setting misspelt in the file: "graphics.vsink has words"; and with headings that
// do not say their names (named_rows::heading): "graphics.anti_aliasing is a setting on the page".
#[test]
fn the_other_words_are_for_real_settings() {
    let mut p = page(DESKTOP);
    p.look_for("a");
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

/// A SETTING IN A FOLDED GROUP is found by its name, and a press opens its group: Graphics keeps most of its settings
/// folded (graphics.rs, widgets/fold.rs), and a setting nobody can find is a setting taken away.
///
/// Seen red 2027-01-01 with the found setting's group left folded: "its group is open: {}".
#[test]
fn a_setting_in_a_folded_group_is_found_and_opened() {
    let mut page = page(Vec2::new(1200.0, 900.0));
    page.draw(3, 0.0);
    assert!(page.state.prefs.settings.folds.is_empty(), "every group starts folded");
    page.look_for(t("graphics.grass_far_m"));
    let found = page.found();
    assert!(
        found.iter().any(|f| matches!(f, Found::Setting(SettingsCategory::Graphics, name) if name == t("graphics.grass_far_m"))),
        "the far grass, in the folded Plants and grass, is found: {} others were",
        found.len()
    );
    super::open_first(&mut page.state);
    page.draw(3, 0.0);
    assert!(page.state.prefs.settings.folds.contains("plants"), "its group is open: {:?}", page.state.prefs.settings.folds);
}
