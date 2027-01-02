//! The Avatar page holding all of Play (2026-12-19, the operator: "How about instead of just a menu
//! we actually move all of the data onto the play page?"), drawn headless: the characters and every
//! column's sections at his TV, a section opened from elsewhere showing its column where only one
//! fits, a character chosen becoming who Continue on the Game page goes in as, and the home
//! section's button opening Your home's full dashboard.

use super::*;
use crate::gui::theme::load_theme;
use crate::gui::GuiPage;

/// His TV, 2560x1440 (docs/design/top-menu-and-game-pages.md), made tall enough that every
/// section of every column is in sight at once: egui paints only what is, so on 1440 points a
/// section below a column's first screen would never be drawn.
const TV_WHOLE_PAGE: egui::Vec2 = egui::Vec2::new(2560.0, 6000.0);
/// A phone held upright (a OnePlus 9 Pro), where one column shows at a time.
const PHONE: egui::Vec2 = egui::Vec2::new(412.0, 915.0);

pub(super) fn ctx() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = load_theme();
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

/// One frame of the page on `screen`, with `events`.
fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, screen: egui::Vec2, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, screen)), events, ..Default::default() };
    ctx.run_pass(input, |ctx| draw(ctx, theme, state))
}

/// Every text drawn this frame, with its rectangle.
pub(super) fn texts(out: &egui::FullOutput) -> Vec<(String, egui::Rect)> {
    fn walk(shape: &egui::Shape, found: &mut Vec<(String, egui::Rect)>) {
        match shape {
            egui::Shape::Text(t) => {
                let words = t.galley.text().trim().to_string();
                if !words.is_empty() {
                    found.push((words, t.galley.rect.translate(t.pos.to_vec2())));
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for cs in &out.shapes {
        walk(&cs.shape, &mut found);
    }
    found
}

fn drawn(out: &egui::FullOutput, words: &str) -> Option<egui::Rect> {
    texts(out).into_iter().find(|(s, _)| s == words).map(|(_, r)| r)
}

/// THE PLACES YOU WEAR THINGS STAND LEVEL in their rows (the page's picture of 2027-01-02: with a picture in each, "Head",
/// "Chest", "Legs" and "Feet" went down like stairs, 18 points over the four).
#[test]
fn the_places_you_wear_things_stand_level() {
    let (ctx, theme) = ctx();
    let mut state = state();
    state.prefs.equipment_slots = crate::gui::load_equipment_slots(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")));
    frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, Vec::new());
    let out = frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, Vec::new());
    let tops: Vec<f32> = state.prefs.equipment_slots.iter().take(4).map(|(_, name)| drawn(&out, name).unwrap_or_else(|| panic!("{name} is drawn")).top()).collect();
    assert!(tops.iter().all(|t| (t - tops[0]).abs() < 0.5), "the first four on one line: {tops:?}");
}

/// Every filled or outlined rectangle drawn this frame (a section's frame, a card's), as far as it
/// can be seen: cut to the clip rectangle it was drawn in.
fn frames(out: &egui::FullOutput) -> Vec<egui::Rect> {
    fn walk(shape: &egui::Shape, clip: egui::Rect, found: &mut Vec<egui::Rect>) {
        match shape {
            egui::Shape::Rect(r) if r.fill.a() > 0 || r.stroke.width > 0.0 => {
                let seen = r.rect.intersect(clip);
                if seen.is_positive() {
                    found.push(seen);
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for cs in &out.shapes {
        walk(&cs.shape, cs.clip_rect, &mut found);
    }
    found
}

/// A state whose saves are already read (none), so no frame scans the stand-in saves folder.
fn state() -> GuiState {
    let mut state = GuiState::default();
    state.player.launcher_homes_loaded = true;
    state
}

/// THE CHARACTERS AND EVERY SECTION, AT HIS TV: who you play and the character picker's button, then each column's heading and each section's title (the inventory's, Your
/// home's, the quests' and the recipe book's), all on the one page.
///
/// Seen red 2026-12-19 by leaving `"quests"` out of `section`'s match: "quests.title is drawn".
#[test]
fn the_characters_and_every_section_draw_at_his_tv() {
    let (ctx, theme) = ctx();
    let mut state = state();
    let page = state.shell.active_page;
    frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, Vec::new());
    let out = frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, Vec::new());
    for key in [
        "avatar.characters", "avatar.choose", "avatar.characters_none",
        "avatar.col_you", "avatar.col_quests",
        "inventory.status", "inventory.equipment", "inventory.backpack", "quests.title", "inventory.fleet",
    ] {
        assert!(drawn(&out, t(key)).is_some(), "{key} is drawn: {:?}", texts(&out).iter().map(|(s, _)| s.as_str()).collect::<Vec<_>>());
    }
    // Skills' column heading and its section's title are the same words: both drawn.
    assert_eq!(texts(&out).iter().filter(|(s, _)| s == t("avatar.col_skills")).count(), 2, "Skills' heading and its section");
    // Three columns side by side: You's heading left of Skills'.
    let (you, skills) = (drawn(&out, t("avatar.col_you")).unwrap(), drawn(&out, t("avatar.col_skills")).unwrap());
    assert!(you.left() < skills.left() && (you.top() - skills.top()).abs() < 1.0, "the columns stand side by side: {you:?}, {skills:?}");
    assert_eq!(state.shell.active_page, page, "drawing the page goes nowhere");
}

/// OPENING AVATAR AT A SECTION: where one column fits at a time (a phone held upright), Avatar opened
/// at the quests (the Mission page's Get oriented, `go_avatar_at`) shows the column holding them,
/// not the first.
///
/// Seen red 2026-12-19 with the focus taken but not passed to `one_pane::show_pane`: "the quests'
/// column shows" failed on the You column's Status.
#[test]
fn opening_avatar_at_a_section_shows_its_column_where_one_fits() {
    let (ctx, theme) = ctx();
    let mut state = state();
    frame(&ctx, &theme, &mut state, PHONE, Vec::new());
    let out = frame(&ctx, &theme, &mut state, PHONE, Vec::new());
    assert!(drawn(&out, t("inventory.status")).is_some(), "Avatar opens at the first column: You, Status on top");
    state.go_avatar_at("quests", crate::gui::How::From);
    assert_eq!(state.shell.active_page, GuiPage::Avatar, "go_avatar_at opens Avatar");
    frame(&ctx, &theme, &mut state, PHONE, Vec::new());
    let out = frame(&ctx, &theme, &mut state, PHONE, Vec::new());
    assert!(drawn(&out, t("quests.title")).is_some(), "the quests' column shows");
    assert!(drawn(&out, t("inventory.status")).is_none(), "and not the You column");
    assert_eq!(state.shell.avatar_focus, None, "the focus is used once");
}

/// A picture of somebody twice as high as wide, as the engine hands it over, of the character whose picture is in `file`.
fn pictured(ctx: &egui::Context, file: Option<&str>) -> (picture::Shown, egui::TextureHandle) {
    let dots = ctx.load_texture("you", egui::ColorImage::filled([48, 96], egui::Color32::WHITE), Default::default());
    (picture::Shown { picture: dots.id(), size: egui::vec2(48.0, 96.0), file: file.map(Into::into) }, dots)
}

/// Where the picture `id` is drawn.
fn picture_at(out: &egui::FullOutput, id: egui::TextureId) -> Option<egui::Rect> {
    out.shapes.iter().find_map(|s| match &s.shape {
        egui::Shape::Rect(r) if r.brush.as_ref().is_some_and(|b| b.fill_texture_id == id) => Some(r.rect),
        egui::Shape::Mesh(m) if m.texture_id == id => Some(m.calc_bounds()),
        _ => None,
    })
}

/// YOU ARE AT THE TOP OF THE PAGE ABOUT YOU (docs/design/first-hour-2027-01.md row 39): in the world, the picture the engine
/// made, as high as it is, with your needs beside it on a wide window and under it on a phone; and the page asks for it
/// every frame, which is what the engine goes by.
#[test]
fn you_stand_beside_your_needs() {
    for (screen, side_by_side) in [(TV_WHOLE_PAGE, true), (PHONE, true), (egui::vec2(330.0, 915.0), false)] {
        let (ctx, theme) = ctx();
        let mut state = state();
        let (shown, _dots) = pictured(&ctx, None);
        let id = shown.picture;
        (state.player.portrait.in_world, state.player.portrait.shown) = (true, Some(shown));
        frame(&ctx, &theme, &mut state, screen, Vec::new());
        state.player.portrait.asked = false;
        let out = frame(&ctx, &theme, &mut state, screen, Vec::new());
        assert!(state.player.portrait.asked, "the page asks for the picture");
        let you = picture_at(&out, id).expect("the picture is drawn");
        assert!((you.height() / you.width() - 2.0).abs() < 0.02, "its own shape: {you:?}");
        let needs = drawn(&out, t("inventory.status")).expect("the needs are drawn");
        let edit = drawn(&out, t("avatar.edit_look")).expect("Edit look is drawn");
        assert!(edit.top() >= you.bottom() && edit.left() < you.right(), "Edit look is under you: {edit:?}, {you:?}");
        if side_by_side {
            assert!(needs.left() > you.right() && needs.top() < you.center().y, "on {screen:?} the needs stand beside you: {needs:?}, {you:?}");
        } else {
            assert!(needs.top() > edit.bottom(), "on {screen:?} the needs are under you: {needs:?}, {you:?}");
        }
    }
}

/// EDIT LOOK IS UNDER THE FRAME, AND THE NEEDS END WHERE IT ENDS, before there is a picture as after (the first picture of
/// this page, 2027-01-02: the button stood over the frame, and a strip stayed empty under the needs).
#[test]
fn the_frame_waits_for_you_with_edit_look_under_it() {
    for screen in [TV_WHOLE_PAGE, PHONE] {
        let (ctx, theme) = ctx();
        let mut state = state();
        frame(&ctx, &theme, &mut state, screen, Vec::new());
        let out = frame(&ctx, &theme, &mut state, screen, Vec::new());
        let words = drawn(&out, t("avatar.picture_none")).expect("the words in the frame");
        let edit = drawn(&out, t("avatar.edit_look")).expect("Edit look is drawn");
        let you = frames(&out).into_iter().filter(|r| r.contains_rect(words)).min_by(|a, b| a.area().total_cmp(&b.area())).expect("the frame round the words");
        assert!(edit.top() >= you.bottom(), "on {screen:?} Edit look is under the frame: {edit:?}, {you:?}");
        let needs = drawn(&out, t("inventory.status")).expect("the needs are drawn");
        let ground = frames(&out).into_iter().filter(|r| r.contains_rect(needs) && r.left() > you.right()).max_by(|a, b| a.area().total_cmp(&b.area())).expect("the ground under the needs");
        assert!(ground.bottom() >= edit.bottom(), "on {screen:?} no hole under the needs: {ground:?}, {edit:?}");
    }
}

/// Somebody else's picture is not shown as yours: with no world loaded, the one just made is who would go in only when it is
/// their save's. With none at all the page says when there will be one.
#[test]
fn nobody_else_is_shown_as_you() {
    let (ctx, theme) = ctx();
    let mut state = state();
    let (shown, _dots) = pictured(&ctx, Some("ridge.png"));
    let id = shown.picture;
    let home = |world: &str, picture: &str| crate::gui::LauncherHome { world: world.into(), character: world.into(), design: "homestead".into(), timestamp: 1, picture: Some(picture.into()) };
    state.player.launcher_homes = vec![home("Ridge", "ridge.png"), home("Coast", "there_is_none_here.png")];
    state.player.portrait.shown = Some(shown);
    for (who, in_world, drawn_here) in [("Ridge", false, true), ("Coast", false, false), ("Coast", true, true)] {
        (state.player.launcher_last_character, state.player.portrait.in_world) = (who.into(), in_world);
        frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, Vec::new());
        let out = frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, Vec::new());
        assert_eq!(picture_at(&out, id).is_some(), drawn_here, "{who}, in a world: {in_world}");
        assert_eq!(drawn(&out, t("avatar.picture_none")).is_some(), !drawn_here, "{who}: the words in its place");
    }
}

/// EDIT LOOK UNDER THE PICTURE: in a world the engine is asked to open it; with no world loaded the character picker opens,
/// which has one of its own.
#[test]
fn edit_look_is_under_the_picture() {
    for in_world in [true, false] {
        let (ctx, theme) = ctx();
        let mut state = state();
        state.player.portrait.in_world = in_world;
        frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, Vec::new());
        let at = drawn(&frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, Vec::new()), t("avatar.edit_look")).expect("the button").center();
        frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, vec![egui::Event::PointerMoved(at)]);
        for pressed in [true, false] {
            frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }]);
        }
        assert_eq!((state.player.portrait.edit_look, state.player.launcher_open_select), (in_world, !in_world), "in a world: {in_world}");
    }
}

/// A CHARACTER CHOSEN HERE is who goes in, in their home, which then stands large on the Game page.
///
/// Seen red 2026-12-19 with `choose` setting the world only.
#[test]
fn a_character_chosen_here_is_who_goes_in() {
    let (ctx, theme) = ctx();
    let mut state = state();
    state.player.launcher_homes = vec![
        crate::gui::LauncherHome { world: "Ridge".into(), character: "Ada".into(), design: "homestead".into(), timestamp: 1, picture: None },
        crate::gui::LauncherHome { world: "Coast".into(), character: "Coast".into(), design: "cabin".into(), timestamp: 2, picture: None },
    ];
    let page = state.shell.active_page;
    frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, Vec::new());
    let out = frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, Vec::new());
    let ada = tf("avatar.character_in", &[("character", &"Ada"), ("home", &"Ridge")]);
    let chip = drawn(&out, &ada).expect("a chip for Ada in Ridge");
    assert!(drawn(&out, "Coast").is_some(), "a character named as their home shows the name once");
    frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, vec![egui::Event::PointerMoved(chip.center())]);
    frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, vec![egui::Event::PointerButton { pos: chip.center(), button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }]);
    frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, vec![egui::Event::PointerButton { pos: chip.center(), button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() }]);
    assert_eq!((state.player.launcher_last_world.as_str(), state.player.launcher_last_character.as_str()), ("home:Ridge", "Ridge"));
    let large = places::large(&state);
    assert_eq!((&large, places::who(&state, &large).as_deref()), (&places::Place::Own("Ridge".into()), Some("Ada")));
    assert_eq!(state.shell.active_page, page, "choosing goes nowhere: Continue does");
}

/// THE HOME'S THINGS ARE YOUR HOME'S, NOT AVATAR'S (2026-12-20, top-menu-and-game-pages.md section
/// 10): Avatar draws no home storage, garden, mining or vehicles, and what opened Avatar at one of
/// them opens Your home there.
///
/// Seen red 2026-12-20 with the Your home column left in data/gui/avatar.ron: "Home storage is
/// drawn on Avatar".
#[test]
fn the_homes_things_are_on_your_home_not_avatar() {
    let (ctx, theme) = ctx();
    let mut state = crate::gui::ui_snapshots::demo_state();
    state.player.launcher_homes_loaded = true;
    frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, Vec::new());
    let out = frame(&ctx, &theme, &mut state, TV_WHOLE_PAGE, Vec::new());
    for key in ["inventory.storage", "inventory.garden", "inventory.mining"] {
        assert!(drawn(&out, t(key)).is_none(), "{} is drawn on Avatar", t(key));
    }
    state.go_your_home_at("things/storage", crate::gui::How::From);
    assert_eq!((state.shell.active_page, state.shell.your_home_focus), (GuiPage::YourHome, Some("things/storage")));
}

/// NOTHING IN A COLUMN RUNS INTO THE NEXT, AT EVERY WIDTH THAT SHOWS TWO OR MORE: his TV and a 1280
/// wall or half a screen (all three columns) and a 900 window (two). On the snapshots' demo state
/// (the places and their containers), with a quest under way (its card, its step count at the
/// card's right edge) and the fleet's ledger under it, every word and every frame drawn below the
/// column headings, as far as it can be seen, ends before the next column begins, and the last
/// column's before the screen's edge.
///
/// The faults it holds:
/// - the quest card called egui's `set_max_width(760)`, which GROWS a narrower ui, so in a column
///   about 620 points wide the card ran on under Crafting and the fleet's words after it wrapped at
///   the card's width (seen in tests/snapshots/avatar.png, 2026-12-19). Seen red the same day with
///   that line back: "The ship's fleet supplies everyone aboard: ..." in column 2 ends at 2050,
///   past 1922".
/// - once a narrower window showed three columns (2026-12-19), the Garden section's frame in the
///   Your home column ran on across the quests' column (tests/snapshots/inventory_transfer.png; the
///   column went to Your home on 2026-12-20).
#[test]
fn nothing_in_a_column_runs_into_the_next() {
    let (ctx, theme) = ctx();
    let mut state = crate::gui::ui_snapshots::demo_state();
    state.player.launcher_homes_loaded = true;
    state.player.quests = vec![crate::gui::GuiQuest {
        id: "first_steps".into(),
        name: "First Steps".into(),
        step_index: 1,
        step_total: 8,
        step_desc: "Eat something".into(),
        chain_name: "First Steps".into(),
        chain_pos: 1,
        ..Default::default()
    }];
    let least = layout::layout().column_width;
    let mut faults = Vec::new();
    for width in [2560.0, 1280.0, 900.0] {
        let screen = egui::vec2(width, 12000.0);
        let shown = across(width, least, 3);
        assert!(shown >= 2, "{width} points show two or more columns");
        frame(&ctx, &theme, &mut state, screen, Vec::new());
        let out = frame(&ctx, &theme, &mut state, screen, Vec::new());
        let mut edges: Vec<f32> = ["avatar.col_you", "avatar.col_quests", "avatar.col_skills"][..shown]
            .iter()
            .map(|k| drawn(&out, t(k)).unwrap_or_else(|| panic!("{k}'s heading is drawn at {width}")).left())
            .collect();
        let below = drawn(&out, t("avatar.col_you")).unwrap().bottom();
        assert!(edges.windows(2).all(|w| w[0] < w[1]), "at {width} the columns stand left to right: {edges:?}");
        edges.push(width);
        assert!(drawn(&out, &tf("quests.step_count", &[("n", &2), ("total", &8)])).is_some(), "the quest's card is drawn at {width}");
        let words = texts(&out);
        let mut check = |what: String, r: egui::Rect| {
            if r.top() < below || r.width() <= 0.0 {
                return;
            }
            let col = edges.iter().rposition(|&x| x <= r.left() + 0.5).unwrap_or(0).min(shown - 1);
            if r.right() > edges[col + 1] + 0.5 {
                faults.push(format!("at {width}: {what} in column {col} ends at {:.0}, past {:.0}", r.right(), edges[col + 1]));
            }
        };
        for (w, r) in &words {
            check(format!("{w:?}"), *r);
        }
        for r in frames(&out) {
            // A frame is named by the first words drawn inside it.
            let inside = words.iter().find(|(_, w)| r.contains_rect(*w)).map(|(w, _)| w.as_str()).unwrap_or("(no words)");
            check(format!("the frame at y {:.0} holding {inside:?}", r.top()), r);
        }
    }
    // Each different thing once (a row of tiles repeats its words), in the order drawn.
    let mut once: Vec<String> = Vec::new();
    for f in &faults {
        if !once.iter().any(|o| o.split(" ends at ").next() == f.split(" ends at ").next()) {
            once.push(f.clone());
        }
    }
    assert!(faults.is_empty(), "{} things run into the next column:\n{}", faults.len(), once.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}

/// A WINDOW SHOWS AS MANY COLUMNS AS FIT, the rest under the first ones (the brief of 2026-12-19:
/// "Narrower windows reflow to fewer columns"): his TV and a wall screen 1280 x 720 (the
/// `wall_screen` def's px) all three, You, the quests and Skills side by side; a 900 window two,
/// Skills' heading under You's. One at a time only where not even two fit.
///
/// The fault it holds: with a column's least width raised to 420, the page showed one column at a
/// time below 1680 points, so a 1280 wall showed only You (seen by the four corners lane on main,
/// 2026-12-19, through the screens rig's Home header, which is on the Home page since 2026-12-20).
#[test]
fn a_window_shows_as_many_columns_as_fit() {
    assert_eq!(across(2560.0, 420.0, 3), 3, "his TV: all three");
    assert_eq!(across(1280.0, 420.0, 3), 3, "a 1280 wall or half a screen: all three");
    assert_eq!(across(900.0, 420.0, 3), 2);
    assert_eq!(across(412.0, 420.0, 3), 0, "a phone held upright: one at a time");
    let (ctx, theme) = ctx();
    let mut state = state();
    // On the wall, all three side by side.
    let wall = egui::vec2(1280.0, 720.0);
    frame(&ctx, &theme, &mut state, wall, Vec::new());
    let out = frame(&ctx, &theme, &mut state, wall, Vec::new());
    let you = drawn(&out, t("avatar.col_you")).expect("You's heading");
    let quests = drawn(&out, t("avatar.col_quests")).expect("the quests' heading");
    let skills = texts(&out).into_iter().filter(|(s, _)| s == t("avatar.col_skills")).map(|(_, r)| r).min_by(|a, b| a.top().total_cmp(&b.top())).expect("Skills' heading");
    assert!(you.left() < quests.left() && quests.left() < skills.left(), "three side by side: {you:?} {quests:?} {skills:?}");
    // In a 900 window made tall enough to see the whole of each column (egui paints only what is
    // in sight), two side by side and Skills under You.
    let tall = egui::vec2(900.0, 6000.0);
    frame(&ctx, &theme, &mut state, tall, Vec::new());
    let out = frame(&ctx, &theme, &mut state, tall, Vec::new());
    let you = drawn(&out, t("avatar.col_you")).expect("You's heading");
    let quests = drawn(&out, t("avatar.col_quests")).expect("the quests' heading");
    assert!(you.left() < quests.left(), "two side by side: {you:?} {quests:?}");
    let skills = texts(&out).into_iter().filter(|(s, _)| s == t("avatar.col_skills")).map(|(_, r)| r).min_by(|a, b| a.top().total_cmp(&b.top())).expect("Skills' heading");
    assert!((skills.left() - you.left()).abs() < 1.0 && skills.top() > you.bottom(), "Skills under You: {skills:?} {you:?}");
}

/// The shipped abilities as a beginner's list: some can be used, some need more skill, some do nothing yet, and
/// one is recharging.
fn with_abilities(state: &mut GuiState) {
    let csv = std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/abilities.csv")).expect("abilities.csv");
    let reg = humanity_systems::abilities::AbilityRegistry::from_csv(&csv).expect("abilities.csv reads");
    let cooling = std::collections::HashMap::from([("fireball".to_string(), 12.0)]);
    state.acting.abilities = crate::gui::GuiAbility::rows(&reg, &humanity_systems::skills::PlayerSkills::new(), &cooling);
}

/// Where a line ends inside a word: the text up to there, or nothing when every line ends between words.
fn broken_word(galley: &egui::Galley) -> Option<String> {
    let words: Vec<char> = galley.text().chars().collect();
    let mut at = 0;
    for row in &galley.rows {
        at += row.char_count_including_newline().0;
        if at > 0 && at < words.len() && words[at - 1].is_alphanumeric() && words[at].is_alphanumeric() {
            return Some(format!("{} / {}", words[..at].iter().collect::<String>(), words[at..].iter().collect::<String>()));
        }
    }
    None
}

/// AN ABILITY'S NAME IS NEVER BROKEN INSIDE A WORD (BUG-695), and no line of the list runs out of its column, in a
/// window of any width: a phone at the largest size of everything (412 points at 200%), a small phone, a phone, a tablet,
/// every way his TV shows it, and twice his TV.
///
/// Seen red 2026-12-23 on the old table ("320 wide: Caute / rize", 1,037 lines), and on rows as wide as a column
/// that another section had stretched: 56 lines ending up to 23 points past a window 320 wide.
#[test]
fn no_ability_breaks_inside_a_word_at_any_width() {
    let mut state = state();
    with_abilities(&mut state);
    let mine: std::collections::HashSet<String> = state.acting.abilities.iter().flat_map(|a| [a.name.clone(), a.locked_reason.clone()]).filter(|w| !w.is_empty()).collect();
    let names = state.acting.abilities.len();
    assert!(names > 100, "{names} abilities");
    let mut wrong = Vec::new();
    for width in [206.0, 320.0, 360.0, 412.0, 600.0, 860.0, 1024.0, 1280.0, 1440.0, 1920.0, 2560.0, 3840.0, 5120.0] {
        let (ctx, theme) = ctx();
        let screen = egui::Vec2::new(width, 16_000.0);
        // A table learns its columns' widths from the frames before.
        for _ in 0..3 {
            state.shell.avatar_focus = Some("skills");
            frame(&ctx, &theme, &mut state, screen, Vec::new());
        }
        state.shell.avatar_focus = Some("skills");
        let out = frame(&ctx, &theme, &mut state, screen, Vec::new());
        let mut seen = std::collections::HashSet::new();
        for s in &out.shapes {
            let egui::Shape::Text(text) = &s.shape else { continue };
            let said = text.galley.text();
            // A line of facts may hold the reason among others.
            if !mine.iter().any(|m| said == m || (m.contains(' ') && said.contains(m.as_str()))) {
                continue;
            }
            seen.insert(said.to_string());
            if let Some(b) = broken_word(&text.galley) {
                wrong.push(format!("{width} wide: {b}"));
            }
            let right = text.galley.rect.translate(text.pos.to_vec2()).right();
            if right > s.clip_rect.right() + 0.5 {
                wrong.push(format!("{width} wide: {said:?} ends at {right:.0}, its column at {:.0}", s.clip_rect.right()));
            }
        }
        let shown = state.acting.abilities.iter().filter(|a| seen.contains(&a.name)).count();
        assert_eq!(shown, names, "at {width} wide the list draws every ability");
    }
    assert!(wrong.is_empty(), "{} lines, the first of them: {:#?}", wrong.len(), &wrong[..wrong.len().min(12)]);
}

/// A person in the middle of a game, for the narrow windows: the pretend player of the pictures (vitals, a pack, a
/// quest, skills) with their abilities, an item of the pack chosen and Can Chili open, the longest recipe card there is,
/// in a shared world beside a fleet store that takes what is in the pack.
fn in_the_middle_of_a_game(state: &mut GuiState) {
    use crate::gui::pages::fleet_ledger as fleet;
    state.world_people.copresence_active = true;
    state.homes.fleet.ledger = Some(fleet::tests::demo_ledger());
    state.homes.fleet.stores = vec![fleet::FleetStore { entity_id: 12, name: "The mess hall's stores".into(), position: [67.0, 1.0, 22.0] }];
    state.homes.fleet.my_position = Some([68.0, 1.7, 22.0]);
    state.player.launcher_homes_loaded = true;
    with_abilities(state);
    state.acting.selected_slot = state.world.inventory_items.iter().position(|i| i.is_some());
    state.acting.craft_selected = state.acting.craft_recipes.iter().position(|r| r.id == "can_chili");
    assert!(state.acting.selected_slot.is_some() && state.acting.craft_selected.is_some(), "an item and a recipe are open");
}

/// Everything drawn past the right edge of a window `width` points wide, in each of the page's three columns, by its
/// words: "320 wide, skills: "Compost" ends at 343".
fn past_the_edge(width: f32) -> Vec<String> {
    fn walk(shape: &egui::Shape, found: &mut Vec<(String, egui::Rect)>) {
        match shape {
            egui::Shape::Text(t) if !t.galley.text().trim().is_empty() => found.push((format!("{:?}", t.galley.text()), t.galley.rect.translate(t.pos.to_vec2()))),
            egui::Shape::Rect(r) if r.fill.a() > 0 || r.stroke.width > 0.0 => found.push(("a box".to_string(), r.rect)),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, found)),
            _ => {}
        }
    }
    let (ctx, theme) = ctx();
    let mut state = crate::gui::ui_snapshots::demo_state();
    in_the_middle_of_a_game(&mut state);
    let mut past = Vec::new();
    for section in ["status", "quests", "skills"] {
        let screen = egui::vec2(width, 16_000.0);
        // The first frames learn the sizes the last one is laid out with.
        let mut out = None;
        for _ in 0..3 {
            state.shell.avatar_focus = Some(section);
            out = Some(frame(&ctx, &theme, &mut state, screen, Vec::new()));
        }
        let mut drawn = Vec::new();
        for s in &out.unwrap().shapes {
            walk(&s.shape, &mut drawn);
        }
        assert!(drawn.len() > 20, "{width} wide, {section}: the column is drawn");
        for (what, r) in drawn.into_iter().filter(|(_, r)| r.left() < width && r.right() > width + 0.5) {
            let line = format!("{width} wide, {section}: {what} ends at {:.0}, from {:.0} (y {:.0})", r.right(), r.left(), r.top());
            if !past.contains(&line) {
                past.push(line);
            }
        }
    }
    past
}

/// NOTHING ON THE PAGE RUNS OFF A NARROW WINDOW (BUG-697), in any of its three columns: a phone at the largest Font
/// Size (412 points at 200%), a small phone, phones, and widths between where a row has just no room for its last thing.
///
/// Seen red 2026-12-23 on the page as it was, at 206, 320, 360 and 412 points: "544 things run off the window".
#[test]
fn nothing_runs_off_a_narrow_window() {
    let past: Vec<String> = [206.0, 230.0, 260.0, 290.0, 320.0, 360.0, 385.0, 412.0].into_iter().flat_map(past_the_edge).collect();
    assert!(past.is_empty(), "{} things run off the window:\n{}", past.len(), past.join("\n"));
}

/// The page's three columns on a small phone, 320 points wide.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_avatar_narrow() {
    for section in ["status", "quests", "skills"] {
        crate::gui::ui_snapshots::render_page_png_at(&format!("avatar_narrow_{section}"), 640, 3600, 200.0, |ctx, theme, state| {
            in_the_middle_of_a_game(state);
            state.shell.avatar_focus = Some(section);
            draw(ctx, theme, state);
        });
    }
}

/// The abilities list in a column of his TV, and on a phone.
fn abilities_page(name: &str, w: u32, h: u32) {
    crate::gui::ui_snapshots::render_page_png(name, w, h, |ctx, theme, state| {
        with_abilities(state);
        ctx.root_ui(|root| {
            egui::CentralPanel::default().frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding)).show(root, |ui| skills::abilities(ui, theme, state))
        });
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_avatar_abilities() {
    abilities_page("avatar_abilities", 860, 1000);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_avatar_abilities_phone() {
    abilities_page("avatar_abilities_phone", 412, 915);
}
