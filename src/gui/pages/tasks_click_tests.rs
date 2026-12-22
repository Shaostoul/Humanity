// Child of pages/tasks.rs (#[path]): the page's controls clicked headlessly, the way a person
// clicks them (memory feedback_ui_interactability: a control that is drawn is not yet a control
// that works). No window and no server: my own tasks are kept in memory, the board is a list set
// by the test. Seen red once on purpose; what it saw is at the test.

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;
use crate::gui::mine_tasks::MineTasks;

fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let time = Some(ctx.input(|i| i.time) + 0.5);
    // The window: a computer's, unless a test set its own (`WINDOW`).
    let size = ctx.data(|d| d.get_temp(egui::Id::unique(WINDOW))).unwrap_or(egui::vec2(1400.0, 1100.0));
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), time, events, ..Default::default() };
    ctx.run_pass(input, |ctx| draw(ctx, theme, state))
}

/// Where a test keeps the size of the window it draws the page in.
const WINDOW: &str = "tasks_test_window";

fn settled(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) -> egui::FullOutput {
    frame(ctx, theme, state, Vec::new());
    frame(ctx, theme, state, Vec::new())
}

fn drawn(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, text: &str) -> bool {
    find_text_in_shapes(&settled(ctx, theme, state).shapes, text).is_some_and(|f| f.text == text)
}

/// Move the pointer onto the first `text` drawn, press and release there.
fn click(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, text: &str) {
    let out = settled(ctx, theme, state);
    let pos = find_text_in_shapes(&out.shapes, text).unwrap_or_else(|| panic!("{text:?} is drawn")).rect.center();
    let m = egui::Modifiers::default();
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

fn mine_count(state: &GuiState) -> usize {
    state.homes.mine_tasks.as_ref().map_or(0, |m| m.tasks().len())
}

/// Add to my tasks, the switch between My tasks and the board, New task and Create, Hide
/// suggestions, View and Delete, each clicked: each does what it says, and the board shows its
/// own words and no New task. Seen red 2026-11-02 with the Add button's action dropped from `apply_chain_actions`:
/// "Add to my tasks made one of my own" failed (0 tasks).
#[test]
fn the_pages_controls_do_what_they_say() {
    set_for_snapshot(Kind::Mine, None, &[]);
    let mut state = GuiState::default();
    state.profile.profile_public_key = "me".into();
    state.homes.mine_tasks = Some(MineTasks::in_memory("me"));
    state.tools.board_tasks = vec![task_from_server(&serde_json::json!({ "id": 5, "title": "Translate the Library", "status": "todo" }))];
    let (ctx, theme) = crate::gui::pages::apps::tests::ctx_and_theme();

    assert!(drawn(&ctx, &theme, &mut state, t("tasks.kind_mine_who")), "My tasks says who can see them");
    click(&ctx, &theme, &mut state, t("tasks.suggested_add"));
    assert_eq!(mine_count(&state), 1, "Add to my tasks made one of my own");
    assert!(state.homes.mine_tasks.as_ref().unwrap().tasks()[0].chain.is_some(), "linked to its chain");
    assert!(state.tools.board_tasks.len() == 1, "and put nothing on the board");

    click(&ctx, &theme, &mut state, t("tasks.kind_board"));
    assert!(drawn(&ctx, &theme, &mut state, t("tasks.kind_board_who")), "the board says who can see it");
    assert!(drawn(&ctx, &theme, &mut state, "Translate the Library"), "and shows the server's tasks");
    assert!(!drawn(&ctx, &theme, &mut state, t("tasks.new_task")), "the board is read-only here");
    assert!(!drawn(&ctx, &theme, &mut state, t("tasks.suggested_add")), "and has no suggestions");

    click(&ctx, &theme, &mut state, t("tasks.kind_mine"));
    click(&ctx, &theme, &mut state, t("tasks.new_task"));
    assert!(state.tools.task_show_new_form, "New task opens the form");
    state.tools.task_new_title = "Fix the gate".into();
    click(&ctx, &theme, &mut state, t("tasks.create"));
    assert_eq!(mine_count(&state), 2, "Create keeps it as one of mine");
    assert!(!state.tools.task_show_new_form, "and closes the form");

    // The five suggestions left fill the Todo column above my two tasks: hide them first.
    click(&ctx, &theme, &mut state, t("tasks.hide_suggestions"));
    assert!(!drawn(&ctx, &theme, &mut state, t("tasks.suggested_add")), "Hide suggestions hides them");
    click(&ctx, &theme, &mut state, t("tasks.view"));
    click(&ctx, &theme, &mut state, t("common.delete"));
    assert_eq!(mine_count(&state), 1, "Delete takes it away");
    set_for_snapshot(Kind::Mine, None, &[]);
}

/// THE PAGE SAYS WHEN MY SAVED TASKS DID NOT OPEN (the review of rung 1, 2026-11-02): a file kept
/// aside, and one that could not be read, each shows its own words on My tasks. Seen red
/// 2026-11-02 with the notice left out of `draw` (in the same run as the store's keep-aside
/// break): "the page says the file was kept aside" failed.
#[test]
fn the_page_says_when_my_saved_tasks_did_not_open() {
    set_for_snapshot(Kind::Mine, None, &[]);
    let (ctx, theme) = crate::gui::pages::apps::tests::ctx_and_theme();
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let damaged = std::env::temp_dir().join(format!("hum-tasks-test-notice-{nanos}.mine"));
    std::fs::write(&damaged, b"not a sealed file").unwrap();
    let mut state = GuiState::default();
    state.profile.profile_public_key = "me".into();
    state.homes.mine_tasks = Some(MineTasks::at_path_for_test(&crate::net::keys::IdentityKeys::from_seed(&[9u8; 32]).unwrap(), "me", damaged.clone()));
    assert!(drawn(&ctx, &theme, &mut state, t("tasks.mine_kept_aside")), "the page says the file was kept aside");
    if let Some(humanity_core::sealed_file::Problem::KeptAside(aside)) = state.homes.mine_tasks.as_ref().and_then(|m| m.problem()).cloned() {
        let _ = std::fs::remove_file(aside);
    }
    let folder = std::env::temp_dir().join(format!("hum-tasks-test-notice-dir-{nanos}.mine"));
    std::fs::create_dir_all(&folder).unwrap();
    state.homes.mine_tasks = Some(MineTasks::at_path_for_test(&crate::net::keys::IdentityKeys::from_seed(&[9u8; 32]).unwrap(), "me", folder.clone()));
    assert!(drawn(&ctx, &theme, &mut state, t("tasks.mine_unreadable")), "and that it could not be read");
    assert!(!drawn(&ctx, &theme, &mut state, t("tasks.mine_kept_aside")), "each with its own words");
    let _ = std::fs::remove_dir_all(&folder);
}

/// ON A PHONE, ONE THING AT A TIME (BUG-601, found 2026-12-21): at the operator's phone's 412 x 915
/// points the three columns shared the width a task's details left them, so "In Progress" and "Done"
/// were drawn over each other. Now the columns stand one under another at the page's width, and the
/// details take the board's place until X or the phone's own Back ([`close_details`]); in a wide
/// window they still stand side by side. Seen red 2026-12-22 with the page drawn the old way at any
/// width ("one under another on a phone": Todo, In Progress and Done all at the height of 226), and
/// with Back not asking the page ("Back closes the details and stays in Tasks", left Notes).
#[test]
fn bug_601_a_phone_shows_the_columns_or_a_tasks_details() {
    let card = |id: u32, title: &str, status: &str| task_from_server(&serde_json::json!({ "id": id, "title": title, "status": status }));
    let mut state = GuiState::default();
    state.tools.board_tasks = vec![card(1, "Plant the hedge", "todo"), card(2, "Fix the gate", "in_progress"), card(3, "Ship the page", "done")];
    let (ctx, theme) = crate::gui::pages::apps::tests::ctx_and_theme();
    let heads = [t("tasks.status_todo"), t("tasks.status_in_progress"), t("tasks.status_done")];
    let titles = ["Plant the hedge", "Fix the gate", "Ship the page"];
    let at = |state: &mut GuiState, words: [&str; 3]| {
        let out = settled(&ctx, &theme, state);
        words.map(|w| find_text_in_shapes(&out.shapes, w).unwrap_or_else(|| panic!("{w:?} is drawn")).rect)
    };

    set_for_snapshot(Kind::Board, None, &[]);
    let wide = at(&mut state, heads);
    assert!(wide.windows(2).all(|w| w[1].left() > w[0].right()), "side by side in a wide window: {wide:?}");

    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(WINDOW), egui::vec2(412.0, 915.0)));
    let narrow = at(&mut state, heads);
    assert!(narrow.windows(2).all(|w| w[1].top() > w[0].bottom()), "one under another on a phone: {narrow:?}");
    assert!(narrow.iter().all(|r| (r.left() - narrow[0].left()).abs() < 1.0), "from the same edge: {narrow:?}");
    let cards = at(&mut state, titles);
    assert!(cards.iter().all(|r| r.height() < 2.0 * theme.font_size_body), "each title on one line: {cards:?}");

    click(&ctx, &theme, &mut state, t("tasks.view"));
    assert!(drawn(&ctx, &theme, &mut state, t("tasks.detail_title")), "View opens the details");
    assert!(drawn(&ctx, &theme, &mut state, titles[0]), "of that task");
    assert!(!drawn(&ctx, &theme, &mut state, titles[1]), "in the board's place");
    click(&ctx, &theme, &mut state, "X");
    at(&mut state, titles);
    assert!(!drawn(&ctx, &theme, &mut state, t("tasks.detail_title")), "X comes back to the board");

    // The phone's own Back (pages/menu/mod.rs `phone_back`), Tasks having been opened from Notes.
    state.shell.active_page = GuiPage::Notes;
    state.go(GuiPage::Tasks, crate::gui::How::Beside);
    click(&ctx, &theme, &mut state, t("tasks.view"));
    assert!(crate::gui::pages::menu::phone_back(&ctx, &mut state));
    assert_eq!(state.shell.active_page, GuiPage::Tasks, "Back closes the details and stays in Tasks");
    at(&mut state, titles);
    assert!(crate::gui::pages::menu::phone_back(&ctx, &mut state));
    assert_eq!(state.shell.active_page, GuiPage::Notes, "then Back goes back");
    set_for_snapshot(Kind::Mine, None, &[]);
}

/// A STEP'S TICK BOX AND ITS WORDS STAND LEVEL (BUG-601, seen in the phone's pictures 2026-12-22): on
/// a phone the box stands in the middle of a finger's square and its words stood at the square's top,
/// some 14 points above it. Seen red 2026-12-22 without
/// the space above the words: "the nearest box is 14 points off the words at [87.9 428.0]".
#[test]
fn bug_601_a_steps_tick_box_is_level_with_its_words() {
    /// The middles of the squares `side` across that were drawn: the tick boxes.
    fn squares(shape: &egui::Shape, side: f32, found: &mut Vec<egui::Pos2>) {
        match shape {
            egui::Shape::Vec(all) => all.iter().for_each(|s| squares(s, side, found)),
            egui::Shape::Rect(r) if (r.rect.width() - side).abs() < 0.1 && (r.rect.height() - side).abs() < 0.1 => found.push(r.rect.center()),
            _ => {}
        }
    }
    set_for_snapshot(Kind::Mine, None, &[]);
    let mut state = GuiState::default();
    state.profile.profile_public_key = "me".into();
    state.homes.mine_tasks = Some(MineTasks::in_memory("me"));
    let (ctx, theme) = crate::gui::pages::apps::tests::ctx_and_theme();
    let chains = load_chains(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    let step = chains[0].steps[0].title.as_str();
    for (window, finger) in [(egui::vec2(1400.0, 1100.0), None), (egui::vec2(412.0, 915.0), Some(44.0))] {
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique(WINDOW), window));
        widgets::touch::set(&ctx, finger);
        let out = settled(&ctx, &theme, &mut state);
        let words = find_text_in_shapes(&out.shapes, step).unwrap_or_else(|| panic!("{step:?} is drawn")).rect.center();
        let mut boxes = Vec::new();
        out.shapes.iter().for_each(|s| squares(&s.shape, theme.checkbox_size, &mut boxes));
        let off = boxes.iter().map(|b| (b.y - words.y).abs()).fold(f32::INFINITY, f32::min);
        assert!(off < 4.0, "level at {window:?}: the nearest box is {off} points off the words at {words:?}");
    }
    widgets::touch::set(&ctx, None);
}
