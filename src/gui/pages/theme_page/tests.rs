//! The Theme page drawn and pressed without a window, as a person presses it.

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;
use crate::gui::widgets::icons::pictures;
use crate::gui::GuiPage;

const WIDE: egui::Vec2 = egui::vec2(1600.0, 6000.0);

struct Page {
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
    size: egui::Vec2,
    time: f64,
}

impl Page {
    fn new(part: &str, size: egui::Vec2) -> Self {
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        let theme = Theme::as_shipped().clone();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        state.prefs.theme_page.part = part.to_string();
        Page { ctx, theme, state, size, time: 0.0 }
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        self.time += 0.5;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let (theme, state) = (&mut self.theme, &mut self.state);
        self.ctx.run_pass(input, |ctx| draw(ctx, theme, state))
    }

    /// The words are drawn, exactly these.
    fn shows(&mut self, words: &str) -> bool {
        self.frame(Vec::new());
        find_text_in_shapes(&self.frame(Vec::new()).shapes, words).is_some_and(|f| f.text == words)
    }

    /// Press the first of these words drawn.
    fn press(&mut self, words: &str) {
        self.frame(Vec::new());
        let out = self.frame(Vec::new());
        let found = find_text_in_shapes(&out.shapes, words).unwrap_or_else(|| panic!("{words:?} is drawn"));
        assert_eq!(found.text, words, "{words:?} is drawn as its own words");
        self.press_at(found.rect.center());
    }

    fn press_at(&mut self, pos: egui::Pos2) {
        let modifiers = egui::Modifiers::default();
        self.frame(vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.frame(vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers }]);
        }
        self.frame(vec![egui::Event::PointerMoved(egui::pos2(self.size.x - 2.0, self.size.y - 2.0))]);
    }
}

/// EVERY PART IS IN THE LIST, OPENS WHEN PRESSED, AND BACK UNDERSTANDS IT: each by its name, each
/// opening with its own name at its head, and a step of the history naming the part.
#[test]
fn each_part_opens_from_the_list_and_is_a_step_of_the_history() {
    let mut page = Page::new("icons", WIDE);
    for part in PARTS {
        let name = t_dyn(&format!("theme_page.parts.{part}"));
        page.press(name);
        assert_eq!(page.state.prefs.theme_page.part, part, "{name:?} opens its part");
        assert_eq!(page.state.observed_at(GuiPage::Theme), Some(crate::gui::history::At::Section(part.to_string())), "{part} is a step of the history");
    }
    // The corners' colours carry their corner's name (seen red 2026-12-23: "{corner}: the corner itself").
    page.state.prefs.theme_page.part = "corners".to_string();
    for realm in ["realm.life", "realm.system", "realm.play", "realm.society"] {
        assert!(page.shows(&format!("{}: the corner itself", t_dyn(realm))), "{realm} is named on its colour");
    }
    // A name a later version drops, or one mistyped in a link, opens the first look instead of nothing.
    page.state.prefs.theme_page.part = "no_such_part".to_string();
    page.frame(Vec::new());
    assert_eq!(page.state.prefs.theme_page.part, "icons");
}

/// EVERY ICON IS THERE, BY NAME: each file of data/gui/icons/ has its tile; a search leaves the ones it
/// names; a tile opens the icon with its file and closes it again.
#[test]
fn every_icon_file_is_shown_searched_and_opened() {
    let mut page = Page::new("icons", WIDE);
    let files: Vec<String> = std::fs::read_dir(format!("{}/data/gui/icons", env!("HUMANITY_REPO_ROOT")))
        .expect("the icons' folder")
        .flatten()
        .filter_map(|f| f.file_name().to_string_lossy().strip_suffix(".svg").map(str::to_string))
        .collect();
    assert!(files.len() > 100, "the icons were counted: {}", files.len());
    let names = pictures::names();
    for file in &files {
        assert!(names.contains(file), "{file}.svg is among the page's icons");
    }
    page.frame(Vec::new());
    let out = page.frame(Vec::new());
    for file in &files {
        assert!(find_text_in_shapes(&out.shapes, file).is_some(), "{file} has a tile");
    }
    page.state.prefs.theme_page.search = "speaker muted".to_string();
    assert!(page.shows("speaker-muted"), "the search finds every word in any order");
    assert!(!page.shows("backpack") && !page.shows("home"), "and leaves the rest out");
    page.press("speaker-muted");
    assert_eq!(page.state.prefs.theme_page.icon.as_deref(), Some("speaker-muted"));
    // At every size, in one row with the sizes written on one line (seen red 2026-12-23: a staircase).
    page.frame(Vec::new());
    let out = page.frame(Vec::new());
    let feet: Vec<f32> = ["14", "18", "24", "32", "48", "64", "96"].iter().map(|size| find_text_in_shapes(&out.shapes, size).unwrap_or_else(|| panic!("the size {size} shows")).rect.bottom()).collect();
    assert!(feet.iter().all(|y| (y - feet[0]).abs() < 0.5), "the sizes stand on one line: {feet:?}");
    let file = humanity_core::i18n::tf("theme_page.icons.file", &[("file", &pictures::file("speaker-muted").display())]);
    assert!(page.shows(&file), "and says which file it is");
}

/// A LOOK FOR EVERY ICON, OR FOR ONE: a ready-made look is one press and says it is not saved; an icon
/// given a look of its own changes alone from then on; it goes back with the rest; and the part's button
/// puts them all back to the plain drawing.
#[test]
fn the_icons_take_a_look_all_of_them_or_one_alone() {
    let looks = |theme: &Theme| (theme.icons.border, theme.icons_own.get("home").map(|l| l.border));
    let mut page = Page::new("icons", WIDE);
    page.press(t("theme_page.icons.looks.hard_border"));
    assert_eq!(looks(&page.theme), (3.0, None), "the hard border, on every icon");
    assert!(page.theme.icons.sharp && page.theme.icons.one_color, "sharp and white, as he asked");
    assert!(page.shows(t("theme_page.unsaved")));
    assert_eq!(crate::gui::widgets::icons::look::looks(&page.ctx).of("chat").border, 3.0, "and the app draws with it");

    page.state.prefs.theme_page.icon = Some("home".to_string());
    page.press(t("theme_page.icons.look.own_give"));
    assert_eq!(looks(&page.theme), (3.0, Some(3.0)), "home starts from the look it had");
    page.press(t("theme_page.icons.looks.soft_border"));
    assert_eq!(looks(&page.theme), (3.0, Some(9.0)), "and changes alone");
    page.press(t("theme_page.icons.look.own_drop"));
    assert_eq!(looks(&page.theme), (3.0, None), "back with the rest");

    page.press(t("theme_page.start_part"));
    assert_eq!(page.theme.icons, Theme::as_shipped().icons, "this part is back to how the app comes");

    // Icons the colour of the card they are on: said, until a border shows them.
    page.theme.icons.one_color = true;
    page.theme.icons.color = page.theme.bg_card;
    assert!(page.shows(t("theme_page.icons.look.hard_to_see")), "icons nobody can see are said");
    page.theme.icons.border = 2.0;
    page.theme.icons.border_color = (1.0, 1.0, 1.0, 1.0);
    assert!(!page.shows(t("theme_page.icons.look.hard_to_see")), "a border that shows is enough");
}

/// THE WORDS TAKE A LOOK, AND A FONT OF THIS COMPUTER: a ready-made look is one press and leaves the font;
/// the list of fonts opens, finds one by part of its name and writes the page in it; this part's button
/// puts all of it back.
#[test]
fn the_words_take_a_look_and_a_font_of_this_computer() {
    let mut page = Page::new("text", WIDE);
    page.press(t("theme_page.text.looks.roomy"));
    assert_eq!((page.theme.text.letters, page.theme.text.lines), (0.12, 0.3));
    assert!(page.ctx.global_style().visuals.text_options.spacing.letters > 0.1, "and the app is laid out with it");
    assert!(page.shows(t("theme_page.text.one_weight")), "the app's own font has one weight, and it says so");
    if let Some(font) = crate::gui::fonts::a_font_of_this_computer() {
        page.press(t("theme_page.text.font_own"));
        page.press(t("theme_page.text.font_search"));
        page.frame(vec![egui::Event::Text(font.to_lowercase())]);
        page.press(font);
        assert_eq!(page.theme.text.font, font);
        page.press(t("theme_page.text.looks.outlined"));
        assert_eq!((page.theme.text.font.as_str(), page.theme.text.border, page.theme.text.letters), (font, 1.0, 0.0), "the look is another, the font is kept");
        assert!(!page.shows(t("theme_page.text.one_weight")), "{font} has more weights than one");
    }
    // A theme file written on another computer, read here.
    page.theme.text.font = "No Such Font".to_string();
    page.theme.apply_to_egui(&page.ctx);
    let said = humanity_core::i18n::tf("theme_page.text.font_not_here", &[("font", &"No Such Font")]);
    assert!(page.shows(&said), "a font this computer lacks is said");
    page.press(t("theme_page.start_part"));
    assert_eq!(page.theme.text, Theme::as_shipped().text);
}

/// THE LINES TAKE A LOOK AND A PATTERN, and this part's button puts them back with their colours.
#[test]
fn the_lines_take_a_look_and_a_pattern() {
    use crate::gui::theme::line_look::Pattern;
    let mut page = Page::new("lines", WIDE);
    page.press(t("theme_page.lines.looks.thick"));
    assert_eq!((page.theme.lines.width, page.theme.lines.pattern), (3.0, Pattern::Solid));
    page.press(t("theme_page.lines.looks.dotted"));
    assert_eq!((page.theme.lines.width, page.theme.lines.pattern), (2.0, Pattern::Dotted));
    page.theme.border = (1.0, 0.0, 0.0, 1.0);
    page.press(t("theme_page.start_part"));
    assert_eq!((&page.theme.lines, page.theme.border), (&Theme::as_shipped().lines, Theme::as_shipped().border));
}

/// THE CHARTS TAKE A SET, AND THE PAGE SAYS WHEN TWO OF THEM LOOK ALIKE: seen by eyes that lack green, the
/// app's own colours are warned of; the set for those eyes is one press and the warning goes; taken off, the
/// colours are the app's again.
#[test]
fn the_charts_take_a_set_for_the_eyes_that_see_them() {
    use crate::gui::theme::eyes::{closest, Eyes};
    let warned = |page: &mut Page| {
        let (a, b, _) = closest(&page.theme.chart_colors(), Eyes::Deutan).expect("some");
        page.shows(&humanity_core::i18n::tf("theme_page.charts.too_close", &[("a", &(a + 1)), ("b", &(b + 1))]))
    };
    let mut page = Page::new("charts", WIDE);
    assert!(!warned(&mut page), "to eyes that see every colour they are apart");
    page.press(t("theme_page.charts.eyes.deutan"));
    assert!(warned(&mut page), "to these they are not");
    page.press(t("theme_page.charts.sets.red_green"));
    assert_eq!(page.theme.color_set().as_deref(), Some("red_green"));
    assert!(!warned(&mut page) && page.shows(t("theme_page.unsaved")));
    page.press(t("theme_page.charts.sets.own"));
    assert_eq!((page.theme.color_set(), page.theme.chart_colors()), (None, Theme::as_shipped().chart_colors()));
}

/// THE GAME'S SCREEN TAKES A LOOK AND A SHAPE, and this part's button puts it back.
#[test]
fn the_games_screen_takes_a_look_and_a_shape() {
    use crate::gui::theme::game_look::Crosshair;
    let mut page = Page::new("game", WIDE);
    page.press(t("theme_page.game.looks.easy"));
    assert_eq!((page.theme.game.crosshair, page.theme.game.bar_length), (Crosshair::CrossDot, 300.0));
    page.press(t("theme_page.game.shapes.dot"));
    assert_eq!((page.theme.game.crosshair, page.theme.game.bar_length), (Crosshair::Dot, 300.0), "the shape alone");
    assert!(page.theme.game.size <= 10.0, "a dot, and no ball over the view: {}", page.theme.game.size);
    page.press(t("theme_page.start_part"));
    assert_eq!(page.theme.game, Theme::as_shipped().game);
}

/// A PATTERN GOES BEHIND THE PAGES IN ONE PRESS, its own rows come with it, a file that is gone is said, and
/// Nothing takes it off.
#[test]
fn a_pattern_goes_behind_the_pages_in_one_press() {
    let mut page = Page::new("panels", WIDE);
    assert!(!page.shows(t("theme_page.panels.size")), "nothing to size yet");
    page.press(t("theme_page.panels.names.waves"));
    assert_eq!(page.theme.ground.file, "waves.svg");
    assert!(page.shows(t("theme_page.panels.size")) && page.shows(t("theme_page.unsaved")));
    page.press(t("theme_page.panels.names.galaxy"));
    assert_eq!((page.theme.ground.file.as_str(), page.theme.ground.strength), ("galaxy.jpg", 0.5), "a picture shows more than a pattern does");
    assert!(!page.shows(t("theme_page.panels.size")), "a picture covers the window");
    page.theme.ground.file = "gone.png".to_string();
    assert!(page.shows(&humanity_core::i18n::tf("theme_page.panels.missing", &[("file", &"gone.png")])));
    page.press(t("theme_page.panels.nothing"));
    assert!(page.theme.ground.is_plain());
    page.theme.ground.tint = (1.0, 0.0, 0.0, 0.5);
    page.press(t("theme_page.start_part"));
    assert_eq!(page.theme.ground, Theme::as_shipped().ground);
}

/// A WHOLE LOOK IN ONE PRESS, KEPT UNDER A NAME, SENT AND TAKEN BACK: a ready-made one shows at once and is
/// not saved yet; the look kept under a name is there to press again and says it replaces one by the same
/// name; a pasted one is put on with its maker's name; and what is no theme changes nothing and says so.
#[test]
fn a_theme_is_put_on_kept_and_pasted() {
    use crate::gui::theme::share::{values_of, ThemeFile};
    let folder = std::env::temp_dir().join(format!("hos-own-themes-{}", std::process::id()));
    let mut page = Page::new("themes", WIDE);
    page.state.prefs.theme_page.themes.folder = Some(folder.clone());
    page.press(t("theme_page.themes.names.light"));
    assert!(page.theme.is_light() && !page.ctx.global_style().visuals.dark_mode, "the light one is on, everywhere");
    assert!(page.shows(t("theme_page.unsaved")));

    page.press(t("theme_page.themes.keep"));
    assert!(!folder.exists(), "nothing is kept without a name");
    page.state.prefs.theme_page.themes.name = "My day".to_string();
    page.press(t("theme_page.themes.keep"));
    assert!(folder.join("My day.json").is_file(), "it is a file of its own");
    assert!(page.shows("My day") && page.shows(t("theme_page.themes.replace")), "it has a tile, and keeping again replaces it");
    page.press(t("theme_page.themes.names.midnight"));
    assert!(!page.theme.is_light());
    page.state.prefs.theme_page.themes.name.clear();
    page.press("My day");
    assert!(page.theme.is_light(), "back to the person's own");

    let sent = ThemeFile::read(r##"{"humanityos_theme":1,"name":"Garden","by":"Ada","values":{"accent":"#44cc66","ground":{"file":"mine-1.png","strength":1},"no_such":1}}"##).expect("it reads");
    page.state.prefs.theme_page.themes.pasted = sent.text();
    page.press(t("theme_page.themes.use_pasted"));
    assert_eq!(values_of(&page.theme).keys().collect::<Vec<_>>(), ["accent"], "only what it names, and not their own picture, differs from the look the app comes with");
    let said = page.state.prefs.theme_page.themes.said.clone().expect("it says what it did").0;
    assert!(["Garden", "Ada", "no_such", "ground.file"].iter().all(|w| said.contains(w)), "{said}");
    page.state.prefs.theme_page.themes.pasted = "hello".to_string();
    page.press(t("theme_page.themes.use_pasted"));
    assert!(page.shows(t("theme_page.themes.not_a_theme")));
    assert_eq!(values_of(&page.theme).len(), 1, "and nothing changed");
    let _ = std::fs::remove_dir_all(&folder);
}

/// A CHANGE SHOWS AT ONCE, SAYS IT IS NOT SAVED, AND EACH WAY BACK GOES AS FAR AS IT SAYS: this part's
/// button leaves the others' changes; Back to the start puts everything back.
#[test]
fn a_part_or_the_whole_look_goes_back_to_the_start() {
    let shipped = Theme::as_shipped();
    let mut page = Page::new("controls", WIDE);
    assert!(!page.shows(t("theme_page.unsaved")), "nothing is changed yet");
    page.theme.row_height = shipped.row_height + 9.0;
    page.theme.accent = (0.1, 0.9, 0.2, 1.0);
    page.press(t("theme_page.start_part"));
    assert_eq!(page.theme.row_height, shipped.row_height, "this part is back");
    assert_eq!(page.theme.accent, (0.1, 0.9, 0.2, 1.0), "the colours are another part's");
    assert!(page.shows(t("theme_page.unsaved")), "and the page says it is not saved");
    page.press(t("theme_page.start"));
    assert_eq!(page.theme.accent, shipped.accent, "everything is back");
}

/// WORDS NOBODY COULD READ ARE SAID, AND THE WAY BACK STAYS IN SIGHT: with every colour the same, the
/// warning and Back to the start are still drawn in colours that differ from what is behind them.
#[test]
fn a_look_nobody_can_read_is_said_and_can_be_put_back() {
    let mut page = Page::new("colors", WIDE);
    assert!(!page.shows(t("theme_page.hard_to_read")), "the shipped look is readable");
    let one = (0.02, 0.02, 0.02, 1.0);
    for color in [&mut page.theme.text_primary, &mut page.theme.text_secondary, &mut page.theme.bg_card, &mut page.theme.bg_panel] {
        *color = one;
    }
    assert!(page.shows(t("theme_page.hard_to_read")), "it says the words cannot be read");
    page.press(t("theme_page.start"));
    assert_eq!(page.theme.text_primary, Theme::as_shipped().text_primary);
    assert!(!page.shows(t("theme_page.hard_to_read")));
}

/// A PHONE'S WINDOW HOLDS IT: every part draws, its words inside the window, and the ways to save and go
/// back are there.
#[test]
fn every_part_fits_a_phone() {
    for part in PARTS {
        let mut page = Page::new(part, egui::vec2(412.0, 6000.0));
        page.frame(Vec::new());
        page.frame(Vec::new());
        let out = page.frame(Vec::new());
        for words in [t("theme_page.save"), t("theme_page.undo"), t("theme_page.start"), t_dyn(&format!("theme_page.parts.{part}"))] {
            let found = find_text_in_shapes(&out.shapes, words).unwrap_or_else(|| panic!("{part}: {words:?} is drawn"));
            assert!(found.rect.left() >= 0.0 && found.rect.right() <= 412.0, "{part}: {words:?} is inside the window: {:?}", found.rect);
        }
    }
}
