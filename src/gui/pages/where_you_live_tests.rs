//! Tests of "Choose where you live" (where_you_live.rs; ship homes increment 6, lane 1E): the widget
//! drawn headlessly where the app draws it (Settings > Gameplay's own content, the Home page, the
//! choice, a server's card), its words read back from what was DRAWN, and its household choice
//! clicked. Each was seen failing once on purpose; the break and the failure text are in its comment.

use super::*;
use crate::config::AppConfig;
use crate::gui::screen_surface::find_text_in_shapes;
use humanity_systems::persistence::{SaveSlot, ShipPlace};
use humanity_systems::persistence::live_save::{active_home, set_active_home, ActiveHome};
use humanity_ship::starts::{HeldHome, HomeRefusal, HomeWent, StartOffer};
use std::path::Path;

// ── The data ─────────────────────────────────────────────────────────────────────────────────────

/// The repo's starts file, as the game reads it.
fn the_starts() -> Starts {
    Starts::parse(&std::fs::read(Path::new("data").join(humanity_ship::starts::STARTS_FILE)).expect("data/homes/starts.ron"))
        .expect("the starts file keeps its rules")
}

/// A starts file made for these tests (2026-12-18). The shipped one has one start, the Homestead,
/// with one household, since the seed ship's Cabin and the acre's households went that day; the
/// rules of a choice between starts (a card for every start in the file's order, a start not
/// offered greyed with its reason, the places a start shares aboard, a household to pick) are drawn
/// over this one: a Cottage of one room that eats in the mess hall (the Cabin's place in these
/// tests until then), a Flat not offered yet (the Apartment's), and the shipped Homestead with a
/// second household, a family of three, after its own.
pub(crate) fn made_starts() -> Starts {
    use humanity_ship::starts::{Engagement, Household};
    let shipped = the_starts();
    let household = |id: &str, name: &str, machines: &str| Household { id: id.into(), name: name.into(), machines: machines.into() };
    let mut homestead = shipped.default_start().clone();
    homestead.households.push(household("family", "A family of three", "home.ron"));
    let mut cottage = homestead.clone();
    cottage.id = "cottage".into();
    cottage.name = "Cottage".into();
    cottage.sentence = "One room of your own. You eat free crew meals in the mess hall, and nothing at home can break or die.".into();
    cottage.design = "cottage".into();
    cottage.plot_kind = "cottage".into();
    cottage.households = vec![household("solo", "Just you", "home_cell.ron")];
    cottage.engagement.food = Engagement::Background;
    cottage.engagement.water = Engagement::Background;
    cottage.engagement.energy = Engagement::Background;
    cottage.engagement.fertilizer = Engagement::Background;
    cottage.shared = vec!["mess_hall".into(), "recreation".into()];
    cottage.kit = vec![("water_purified_0".into(), 2)];
    cottage.storage = String::new();
    cottage.opening = None;
    cottage.own_air = false;
    cottage.home_content = Vec::new();
    let mut flat = cottage.clone();
    flat.id = "flat".into();
    flat.name = "Flat".into();
    flat.sentence = "A small home in a block that shares a kitchen and a garden: dinners together, and the garden looked after as a group.".into();
    flat.offered = false;
    flat.not_offered_why = "Flats come with the first block of them, in a later update.".into();
    flat.engagement.food = Engagement::Cooperative;
    flat.engagement.fertilizer = Engagement::Cooperative;
    flat.households.push(household("family", "A family of three", "home.ron"));
    flat.shared = vec!["recreation".into()];
    flat.kit = Vec::new();
    let starts = Starts { default: shipped.default.clone(), guest_opening: None, starts: vec![cottage, flat, homestead] };
    starts.validate().expect("the made starts keep the rules");
    starts
}

/// A server's answer to a guest who holds no home there: every start of `starts`, with 15
/// cottages free (`made_starts`) and every other kind held.
pub(crate) fn guest_answer(starts: &Starts) -> HomeAnswer {
    let free = |id: &str| match id {
        "cottage" => 15,
        _ => 0,
    };
    HomeAnswer {
        plot: None,
        // As a server answers: never a draft for developers (src/relay/handlers/home_plots.rs).
        starts: starts.starts.iter().filter(|s| !s.dev).map(|s| StartOffer::of(s, free(&s.id))).collect(),
        away_days: 30,
        ..Default::default()
    }
}

/// A server's answer to someone who lives in its home of `start` on `plot`.
pub(crate) fn held_answer_of(starts: &Starts, start: &str, plot: &str) -> HomeAnswer {
    let kind = starts.get(start).map(|s| s.plot_kind.clone()).unwrap_or_else(|| start.to_string());
    HomeAnswer {
        plot: Some(HeldHome { id: plot.into(), kind, start: start.into(), number: None }),
        ..guest_answer(starts)
    }
}

/// A server's answer to someone who lives in its default start's home on r0-30-0 (a Homestead since
/// 2026-12-18; a Cabin on c2 before).
pub(crate) fn held_answer(starts: &Starts) -> HomeAnswer {
    held_answer_of(starts, &starts.default_start().id.clone(), "r0-30-0")
}

/// Your own home, a homestead for one person: the live save until anything sets another.
fn offline_homestead() -> ActiveHome {
    ActiveHome::offline()
}

/// A server's save in which you live in its home of `start` on r0-30-0, just you.
pub(crate) fn server_home(start: &str) -> ActiveHome {
    let server = "https://ship.example".to_string();
    let slot = SaveSlot::Server { server: server.clone(), identity: "ab".repeat(32) };
    let ship = humanity_ship::ship_structure::ShipStructure::load_ship_file(Path::new("data")).expect("the world ship's places");
    ActiveHome {
        path: humanity_systems::persistence::slot_path(&std::env::temp_dir(), &slot),
        slot,
        start: start.into(),
        household: "solo".into(),
        server,
        ship_place: Some(ShipPlace { ship_id: ship.id.clone(), ship_hash: "a-hash".into(), plot: "r0-30-0".into() }),
    }
}

// ── Drawing headlessly ───────────────────────────────────────────────────────────────────────────

fn ctx_and_theme() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

fn screen(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1000.0, 8000.0))), events, ..Default::default() }
}

/// One frame of `draw` in a tall panel (so every row is on screen).
fn frame(ctx: &egui::Context, events: Vec<egui::Event>, draw: &mut dyn FnMut(&mut egui::Ui)) -> egui::FullOutput {
    ctx.run_pass(screen(events), |ctx| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw(ui)));
    })
}

/// One frame of the Home page as the app draws it.
fn home_page(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) -> egui::FullOutput {
    ctx.run_pass(screen(Vec::new()), |ctx| crate::gui::pages::homes::draw(ctx, theme, state))
}

fn visit<'a>(shape: &'a egui::Shape, f: &mut dyn FnMut(&'a egui::epaint::TextShape)) {
    match shape {
        egui::Shape::Text(t) => f(t),
        egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, f)),
        _ => {}
    }
}

/// Every text drawn, whole (a wrapped label is one text).
fn texts(out: &egui::FullOutput) -> Vec<String> {
    let mut all = Vec::new();
    for cs in &out.shapes {
        visit(&cs.shape, &mut |t| all.push(t.galley.text().to_string()));
    }
    all
}

/// The colour `text` is drawn in (its first section's), when it is drawn.
fn color_of(out: &egui::FullOutput, text: &str) -> Option<egui::Color32> {
    let mut found = None;
    for cs in &out.shapes {
        visit(&cs.shape, &mut |t| {
            if found.is_none() && t.galley.text() == text {
                found = t.galley.job.sections.first().map(|s| s.format.color);
            }
        });
    }
    found
}

/// The texts of `want` that `out` does not draw exactly.
fn missing(out: &egui::FullOutput, want: &[&str]) -> Vec<String> {
    let drawn = texts(out);
    want.iter().filter(|w| !drawn.iter().any(|d| d == *w)).map(|w| w.to_string()).collect()
}

/// The texts of `never` that `out` draws (exactly, or as the start of a text).
fn present(out: &egui::FullOutput, never: &[&str]) -> Vec<String> {
    let drawn = texts(out);
    never.iter().filter(|n| drawn.iter().any(|d| d == *n || d.starts_with(*n))).map(|n| n.to_string()).collect()
}

/// Click the text `label` where `draw` draws it (its first time drawn).
fn click(ctx: &egui::Context, label: &str, draw: &mut dyn FnMut(&mut egui::Ui)) {
    let out = frame(ctx, Vec::new(), draw);
    let found = find_text_in_shapes(&out.shapes, label).unwrap_or_else(|| panic!("{label:?} is drawn: {:?}", texts(&out)));
    assert_eq!(found.text, label, "{label:?} is drawn as itself");
    click_at(ctx, found.rect.center(), draw);
}

/// Click at `pos`: the canonical three frames (move, press, release).
fn click_at(ctx: &egui::Context, pos: egui::Pos2, draw: &mut dyn FnMut(&mut egui::Ui)) {
    let m = egui::Modifiers::default();
    frame(ctx, vec![egui::Event::PointerMoved(pos)], draw);
    frame(ctx, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }], draw);
    frame(ctx, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }], draw);
}

/// The centre of the `n`th (from 0) text drawn exactly as `text`.
fn nth_center(out: &egui::FullOutput, text: &str, n: usize) -> egui::Pos2 {
    let mut centres = Vec::new();
    for cs in &out.shapes {
        visit(&cs.shape, &mut |t| {
            if t.galley.text() == text {
                centres.push(egui::Rect::from_min_size(t.pos, t.galley.size()).center());
            }
        });
    }
    *centres.get(n).unwrap_or_else(|| panic!("{text:?} is drawn {} times, not {}", centres.len(), n + 1))
}

// ── The tests ────────────────────────────────────────────────────────────────────────────────────

/// WHERE YOU LIVE, IN WORDS (plan 3.9): every row and line, read back from what is drawn where the
/// app draws it, for your own homestead, a server's home and a guest on a server.
///
/// - Your own homestead, on the shipped starts. Settings > Gameplay (its real content) says "Where
///   you live", "In this world you live in a Homestead (just you).", and how to live somewhere
///   else; the shipped Homestead has one household, so there is no household to pick (and no
///   "Takes effect the next time you enter the world."), and no "Home Design" or its Family/Solo
///   radios. The Home page says the same line; it shows the homestead's section for a household
///   file with loops (the acre's home.ron, and the shipped home_cell.ron since its Food loop,
///   2026-12-20, BUG-568) and none for one without (home_cell.ron with its loops taken away).
/// - The new-home choice, over the made starts (`made_starts`): the title and hint, then every
///   start in the file's order: the Cottage with its sentence, the places it shares aboard and its
///   food and water line; the Flat GREYED (muted, no radio) with its sentence and why it is not
///   offered; "Homestead (most people start here)" with its sentence, its own line and no shared
///   places, and its households.
/// - A server's home, over the made starts. The Settings section says "In this world you live in
///   a Cottage (just you)." with no household choice (a cottage has one). The server's card says
///   "Where you live here: a Cottage, p2." with the cottage's sentence and the note, and no choice.
/// - A guest on a server. The card says "You have no home on this server yet.", the title and
///   hint, "15 free" and Choose for the Cottage, the Flat greyed with the SERVER's reason, "none
///   free" for the Homestead (its Choose does nothing), and the note; Choose on the Cottage chooses
///   the cottage. A refusal shows the server's own sentence. A server that renamed its Cottage is
///   shown in its words, never this game's.
///
/// Until 2026-12-18 the starts were the shipped file's Cabin, Apartment and the acre's Homestead
/// for a family of three; the Cabin's server card read "Where you live here: a Cabin, c2.".
///
/// Seen red 2026-10-12 with "Home Design" kept as the title (the section's heading put back to
/// "Home Design"): "Settings > Gameplay is missing these", left: ["Where you live"].
#[test]
fn where_you_live_in_words() {
    let starts = made_starts();
    let (ctx, theme) = ctx_and_theme();
    let cottage = starts.get("cottage").unwrap().clone();
    let flat = starts.get("flat").unwrap().clone();
    let homestead = starts.get("homestead").unwrap().clone();
    let elsewhere = "Your own home on this computer stays the one you have. To move it to another address on the ship, open the Home page. \
         To live on a server, press the gear on its card on the Game page.";

    // ── Your own homestead, on the shipped starts ──
    set_active_home(offline_homestead());
    let mut gs = GuiState::default();
    // With every setting's words in sight: where else to live is said behind the card's ?.
    gs.prefs.settings.hint_display = crate::gui::HintDisplay::Always;
    let out = frame(&ctx, Vec::new(), &mut |ui| crate::gui::pages::settings::draw_gameplay_content(ui, &theme, &mut gs));
    let want = ["Where you live", "In this world you live in a Homestead (just you).", elsewhere];
    assert_eq!(missing(&out, &want), Vec::<String>::new(), "Settings > Gameplay is missing these");
    assert_eq!(
        present(&out, &["Home Design", "Family (default)", "Solo --", "A family of three", "Just you", "Takes effect the next time you enter the world."]),
        Vec::<String>::new(),
        "and no longer says these (the shipped Homestead has one household, so none to pick)"
    );

    // (file, its loops taken away, the section shown): both shipped households close loops, so the
    // no-loops case is home_cell.ron with them taken away.
    for (file, no_loops, section) in [("home.ron", false, true), ("home_cell.ron", false, true), ("home_cell.ron", true, false)] {
        let mut gs = GuiState::default();
        gs.homes.homestead_design = crate::gui::load_homestead_design(Path::new("data"));
        gs.homes.home_machines = humanity_systems::grow_machines::load_home(&Path::new("data").join("machines").join(file));
        if no_loops {
            gs.homes.home_machines.as_mut().expect("home_cell.ron loads").loops.clear();
        }
        let what = if no_loops { format!("{file} with no loops") } else { file.to_string() };
        let out = home_page(&ctx, &theme, &mut gs);
        assert_eq!(
            missing(&out, &["Where you live", "In this world you live in a Homestead (just you)."]),
            Vec::<String>::new(),
            "the Home page of a homestead, with {what}"
        );
        let shown = present(&out, &["Your Home"]);
        assert_eq!(!shown.is_empty(), section, "{what}: the homestead's section shown is {}", !shown.is_empty());
        if !section {
            assert_eq!(
                present(&out, &["Closed-loop self-sufficiency", "What one home cannot close"]),
                Vec::<String>::new(),
                "{what} has no homestead section"
            );
        }
    }

    // ── The new-home choice, over the made starts ──
    reset_draft();
    // The kinds of home are cards (2026-11-02): each shows its first sentence, and its whole
    // sentence, the places shared aboard and the food and water line open under its row from its
    // "What it is like" fold. Closed, a card has its first sentence only.
    let out = frame(&ctx, Vec::new(), &mut |ui| {
        draw_choice(ui, &theme, &starts, false);
    });
    assert_eq!(missing(&out, &[first_sentence(&cottage.sentence)]), Vec::<String>::new(), "a card shows its first sentence");
    assert_eq!(present(&out, &[cottage.sentence.as_str()]), Vec::<String>::new(), "the whole is behind the fold");
    assert_eq!(texts(&out).iter().filter(|t| t.as_str() == "What it is like").count(), 3, "a fold on every card");
    for s in &starts.starts {
        crate::gui::widgets::cards::set_fold_open(&ctx, fold_salt(Place::Choice, &s.id), true);
        crate::gui::widgets::cards::set_fold_open(&ctx, fold_salt(Place::Server, &s.id), true);
    }
    let out = frame(&ctx, Vec::new(), &mut |ui| {
        draw_choice(ui, &theme, &starts, false);
    });
    let homestead_line = engagement_line(&homestead.engagement);
    let want = [
        "Choose where you live",
        "Where you live sets how much space you hold and how much looking after it needs. \
         It never changes how deep the world runs or how hard it is: that is your play mode.",
        "Cottage",
        cottage.sentence.as_str(),
        "Food: free crew meals in the mess hall. Water and power: the ship's, counted on your meter.",
        "Flat",
        flat.sentence.as_str(),
        flat.not_offered_why.as_str(),
        "Food: shared dinners with your block. Water and power: the ship's, counted on your meter.",
        "Homestead (most people start here)",
        homestead.sentence.as_str(),
        homestead_line.as_str(),
        "A family of three",
        "Just you",
    ];
    assert_eq!(missing(&out, &want), Vec::<String>::new(), "the new-home choice is missing these");
    let drawn = texts(&out);
    let shared: Vec<&String> = drawn.iter().filter(|t| t.starts_with("Shared: ")).collect();
    assert_eq!(shared.len(), 2, "the Cottage and the Flat share places aboard, the Homestead none: {shared:?}");
    assert_eq!(Some(shared[0].clone()), shared_line(&cottage.shared), "the Cottage's");
    assert_eq!(Some(shared[1].clone()), shared_line(&flat.shared), "the Flat's");
    assert!(shared[0].starts_with("Shared: the mess hall"), "a zone type's label, in words: {}", shared[0]);
    assert_eq!(color_of(&out, "Flat"), Some(theme.text_muted()), "the Flat, not offered, is greyed");
    assert_eq!(color_of(&out, flat.not_offered_why.as_str()), Some(theme.text_muted()));
    assert_eq!(color_of(&out, "Cottage"), Some(theme.text_primary()), "an offered start is not");
    let order: Vec<usize> = ["Cottage", "Flat", "Homestead (most people start here)"]
        .iter()
        .map(|n| drawn.iter().position(|t| t == n).unwrap())
        .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "in the file's order: {order:?}");
    // The Flat has no radio: clicking its name picks nothing.
    click(&ctx, "Flat", &mut |ui| {
        draw_choice(ui, &theme, &starts, false);
    });
    assert_eq!(draft_choice(&starts).start, "homestead", "a start not offered cannot be picked");
    click(&ctx, "Cottage", &mut |ui| {
        draw_choice(ui, &theme, &starts, false);
    });
    assert_eq!(draft_choice(&starts), Choice { start: "cottage".into(), household: "solo".into(), starts_on: None }, "an offered one can");

    // ── The date the new world begins on (one calendar per world, docs/design/game-clock.md) ──
    crate::gui::pages::calendar::set_today_for_tests(Some((2026, 12, 24)));
    let begins = |typed: &str| {
        DRAFT.with(|d| d.borrow_mut().begins = typed.to_string());
        let out = frame(&ctx, Vec::new(), &mut |ui| {
            draw_choice(ui, &theme, &starts, false);
        });
        (texts(&out), draft_choice(&starts).starts_on)
    };
    let june = humanity_core::civil_date::day_of_text("2027-06-30");
    for (typed, day, said) in [
        ("", None, "Your world begins today, 24 December 2026, in winter."),
        ("2027-06-30", june, "Your world begins on 30 June 2027, in summer."),
        ("30.6.2027", None, "That is not a date this can use. Write the year, the month and the day like 2026-12-24, from 1800 to 2200. Until then the world begins today."),
        ("9999-01-01", None, "That is not a date this can use. Write the year, the month and the day like 2026-12-24, from 1800 to 2200. Until then the world begins today."),
    ] {
        let (shown, chosen) = begins(typed);
        assert_eq!(chosen, day, "{typed:?}");
        assert!(shown.iter().any(|t| t == said), "{typed:?}: {shown:?}");
    }
    crate::gui::pages::calendar::set_today_for_tests(None);
    reset_draft();

    // ── A server's home, over the made starts ──
    set_active_home(server_home("cottage"));
    let hint = crate::gui::HintDisplay::Always;
    let out = frame(&ctx, Vec::new(), &mut |ui| draw_settings_section_with(ui, &theme, hint, &starts));
    assert_eq!(missing(&out, &["Where you live", "In this world you live in a Cottage (just you)."]), Vec::<String>::new());
    assert_eq!(
        present(&out, &["A family of three", "Just you", "Takes effect the next time you enter the world."]),
        Vec::<String>::new(),
        "a cottage has one household, so no choice of one"
    );
    let held = held_answer_of(&starts, "cottage", "r0-30-0");
    let out = frame(&ctx, Vec::new(), &mut |ui| {
        draw_server(ui, &theme, &starts, Some(&held), false);
    });
    let note = "On a server you start fresh: only your name and look come with you. Your home there is kept on this computer.";
    assert_eq!(missing(&out, &["Where you live here: a Cottage, 1 Street 16.", cottage.sentence.as_str(), note]), Vec::<String>::new());
    assert_eq!(present(&out, &["You have no home on this server yet.", "Choose", "Choose where you live"]), Vec::<String>::new());

    // ── A guest on a server ──
    let guest = guest_answer(&starts);
    let out = frame(&ctx, Vec::new(), &mut |ui| {
        draw_server(ui, &theme, &starts, Some(&guest), false);
    });
    let want = [
        "You have no home on this server yet.",
        "Choose where you live",
        "Cottage",
        cottage.sentence.as_str(),
        "15 free",
        "Flat",
        flat.not_offered_why.as_str(),
        "Homestead (most people start here)",
        "none free",
        note,
    ];
    assert_eq!(missing(&out, &want), Vec::<String>::new(), "a guest's card is missing these");
    assert_eq!(texts(&out).iter().filter(|t| *t == "Choose").count(), 2, "Choose on the Cottage and the Homestead, none on the Flat");
    assert_eq!(color_of(&out, "Flat"), Some(theme.text_muted()), "greyed");
    assert_eq!(
        present(&out, &["Where you live here:", "A family of three", "Just you"]),
        Vec::<String>::new(),
        "no household to pick for a home none of which is free"
    );

    let mut chosen = None;
    click(&ctx, "Choose", &mut |ui| {
        if let Some(Pick::Home(c)) = draw_server(ui, &theme, &starts, Some(&guest), false) {
            chosen = Some(c);
        }
    });
    assert_eq!(chosen, Some(Choice { start: "cottage".into(), household: "solo".into(), starts_on: None }), "Choose on the Cottage chooses it");
    // The Homestead's Choose (the second) is disabled: none is free.
    let out = frame(&ctx, Vec::new(), &mut |ui| {
        draw_server(ui, &theme, &starts, Some(&guest), false);
    });
    let mut chosen = None;
    click_at(&ctx, nth_center(&out, "Choose", 1), &mut |ui| {
        if let Some(Pick::Home(c)) = draw_server(ui, &theme, &starts, Some(&guest), false) {
            chosen = Some(c);
        }
    });
    assert_eq!(chosen, None, "the Homestead's Choose does nothing: none is free");

    // With homesteads free, the Homestead's row offers its households, and Choose takes the one
    // picked (the family, not the first household).
    let mut open = guest_answer(&starts);
    open.starts.iter_mut().find(|o| o.id == "homestead").unwrap().free = 12;
    let draw_open = |ui: &mut egui::Ui, chosen: &mut Option<Choice>| {
        if let Some(Pick::Home(c)) = draw_server(ui, &theme, &starts, Some(&open), false) {
            *chosen = Some(c);
        }
    };
    let mut chosen = None;
    let out = frame(&ctx, Vec::new(), &mut |ui| draw_open(ui, &mut chosen));
    assert_eq!(missing(&out, &["12 free", "A family of three", "Just you"]), Vec::<String>::new());
    click(&ctx, "A family of three", &mut |ui| draw_open(ui, &mut chosen));
    let out = frame(&ctx, Vec::new(), &mut |ui| draw_open(ui, &mut chosen));
    click_at(&ctx, nth_center(&out, "Choose", 1), &mut |ui| draw_open(ui, &mut chosen));
    assert_eq!(chosen, Some(Choice { start: "homestead".into(), household: "family".into(), starts_on: None }), "a homestead for a family");
    reset_draft();

    // A refusal says the server's own sentence.
    let words = humanity_ship::starts::refusal_words(HomeRefusal::Full, &cottage, None, &[]);
    let full = HomeAnswer { refused: Some(HomeRefusal::Full), message: words.clone(), ..guest_answer(&starts) };
    let out = frame(&ctx, Vec::new(), &mut |ui| {
        draw_server(ui, &theme, &starts, Some(&full), false);
    });
    assert!(words.contains("cottage"), "the refusal names the kind: {words}");
    assert_eq!(missing(&out, &[words.as_str()]), Vec::<String>::new());
    assert_eq!(color_of(&out, &words), Some(theme.warning()));

    // Homes there are not open yet: that is said, and not that none is free.
    let mut closed = HomeAnswer { open: Some(false), ..guest_answer(&starts) };
    closed.starts.iter_mut().for_each(|s| s.free = 0);
    let out = frame(&ctx, Vec::new(), &mut |ui| {
        draw_server(ui, &theme, &starts, Some(&closed), false);
    });
    assert_eq!(missing(&out, &[t("where_you_live.refused_not_open")]), Vec::<String>::new());
    // Nothing to choose, so nothing that asks to: the operator's picture of 2026-12-30 had "Choose where you live" big over a Choose
    // that did nothing. Seen red with the heading and the cards drawn all the same.
    assert_eq!(present(&out, &[t("where_you_live.none_free"), t("where_you_live.title"), t("where_you_live.choose"), "Cottage"]), Vec::<String>::new());

    // One held for this person is theirs all the same, and is said in place of that.
    closed.held_for_you = Some("r0-33-0".into());
    closed.starts[0].free = 1;
    let out = texts(&frame(&ctx, Vec::new(), &mut |ui| { draw_server(ui, &theme, &starts, Some(&closed), false); })).join(" ");
    assert!(out.contains("A home is held for you: 2 Street 18.") && !out.contains(t("where_you_live.refused_not_open")), "{out}");

    // How long a home is kept here for somebody who stays away, said to whoever lives here (as soon as they chose: the
    // choosing itself has no room for it), and what became of theirs (2026-12-24). A server that keeps every home for good
    // says nothing of a rule.
    let rule = "the home of somebody away for more than 30 days goes to somebody without one";
    let said = |a: &HomeAnswer| texts(&frame(&ctx, Vec::new(), &mut |ui| { draw_server(ui, &theme, &starts, Some(a), false); })).join(" ");
    assert!(said(&held_answer(&starts)).contains(rule) && !said(&guest_answer(&starts)).contains(rule));
    assert!(!said(&HomeAnswer { away_days: 0, ..held_answer(&starts) }).contains("away for more than"));
    // That homes may still be reset, where the server says so: before one is picked, by whoever can pick one, and once more when they chose.
    let reset = t("home_map.may_reset_short");
    let pick = HomeAnswer { open: Some(true), may_reset: true, ..guest_answer(&starts) };
    assert!(said(&pick).contains(reset) && !said(&HomeAnswer { may_reset: false, ..pick.clone() }).contains(reset));
    let shut = HomeAnswer { open: Some(false), ..pick };
    assert!(!said(&shut).contains(reset) && said(&HomeAnswer { held_for_you: Some("r0-33-0".into()), ..shut }).contains(reset));
    let chose = HomeAnswer { chose: true, may_reset: true, ..held_answer(&starts) };
    assert!(said(&chose).contains(reset) && !said(&HomeAnswer { may_reset: false, ..chose }).contains(reset));
    let went = |a: HomeAnswer, kept: u32| said(&HomeAnswer { went: Some(HomeWent { days: 45, kept }), ..a });
    let none = went(guest_answer(&starts), 3);
    assert!(none.contains("You were away for more than 45 days") && none.contains("Your things are safe and kept for you"), "{none}");
    assert!(went(held_answer(&starts), 0).contains("This home is yours now, and all your things are safe."));
    assert!(went(held_answer(&starts), 2).contains("what does not fit here is kept for you."));

    // The server's words, never this game's.
    let mut renamed = guest_answer(&starts);
    renamed.starts[0].name = "Bunk room".into();
    renamed.starts[0].sentence = "A bunk of your own, by the mess hall.".into();
    let out = frame(&ctx, Vec::new(), &mut |ui| {
        draw_server(ui, &theme, &starts, Some(&renamed), false);
    });
    assert_eq!(missing(&out, &["Bunk room", "A bunk of your own, by the mess hall."]), Vec::<String>::new());
    assert_eq!(present(&out, &["Cottage", cottage.sentence.as_str()]), Vec::<String>::new(), "the server renamed its Cottage");

    // No answer yet.
    let out = frame(&ctx, Vec::new(), &mut |ui| {
        draw_server(ui, &theme, &starts, None, true);
    });
    assert_eq!(missing(&out, &["Asking the server where you live...", note]), Vec::<String>::new());
    set_active_home(ActiveHome::offline());
}

/// THE HOUSEHOLD CHOICE IS THE SAVE'S (plan 3.9): choosing "A family of three" where you live is
/// chosen sets the live save's household (`ActiveHome::household`), which the household file the
/// world loads follows (`machines::home_ron_path` gives that household's file), and NEVER
/// AppConfig: nothing that AppConfig would write changes, and Settings is not marked to be saved.
/// Choosing "Just you" again puts it back.
///
/// Since 2026-12-18 the shipped Homestead has one household, so Settings > Gameplay shows no
/// choice; the choice is clicked in the same section over the made starts (`made_starts`, the
/// Homestead with a family household after its own), and the household's file read from a data
/// folder holding them. (Until then: "Just you" and "A family of three" in Settings itself, the
/// files home_solo.ron and home.ron.)
///
/// Seen red 2026-10-12 with the AppConfig write kept (settings.rs also setting
/// `settings.home_variant` and `settings_dirty` when the household changed): "Settings is not
/// marked to be saved: the household is the save's" failed.
#[test]
fn the_household_choice_is_the_saves() {
    let (ctx, theme) = ctx_and_theme();
    let starts = made_starts();
    let data = humanity_core::test_temp::dir("household_choice");
    let file = data.join(humanity_ship::starts::STARTS_FILE);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, ron::ser::to_string_pretty(&starts, ron::ser::PrettyConfig::default()).unwrap()).unwrap();
    let hint = crate::gui::HintDisplay::Always;
    set_active_home(offline_homestead());
    let mut gs = GuiState::default();
    let config_before = serde_json::to_value(AppConfig::from_gui_state(&gs)).expect("AppConfig serializes");
    let path = || humanity_systems::persistence::live_save::active_home_machines_path(&data);
    assert_eq!(path(), data.join("machines").join("home_cell.ron"));

    click(&ctx, "A family of three", &mut |ui| draw_settings_section_with(ui, &theme, hint, &starts));
    assert_eq!(active_home().household, "family", "the live save's household is now the family");
    assert_eq!(path(), data.join("machines").join("home.ron"), "and the household file follows it");
    let out = frame(&ctx, Vec::new(), &mut |ui| crate::gui::pages::settings::draw_gameplay_content(ui, &theme, &mut gs));
    assert!(!gs.prefs.settings_dirty, "Settings is not marked to be saved: the household is the save's");
    assert_eq!(serde_json::to_value(AppConfig::from_gui_state(&gs)).unwrap(), config_before, "nothing AppConfig writes changed");
    assert!(!out.shapes.is_empty());
    let out = frame(&ctx, Vec::new(), &mut |ui| draw_settings_section_with(ui, &theme, hint, &starts));
    assert_eq!(missing(&out, &["In this world you live in a Homestead (a family of three)."]), Vec::<String>::new(), "the section says so");

    click(&ctx, "Just you", &mut |ui| draw_settings_section_with(ui, &theme, hint, &starts));
    assert_eq!(active_home().household, "solo");
    assert_eq!(path(), data.join("machines").join("home_cell.ron"));
    assert!(!gs.prefs.settings_dirty);
    assert_eq!(serde_json::to_value(AppConfig::from_gui_state(&gs)).unwrap(), config_before);
    set_active_home(ActiveHome::offline());
}

/// THE SERVER'S OWNER TAKES A HOME WITH ONE PRESS AND CAN GIVE IT BACK (the operator, 2026-12-31: "I don't technically have a home in the MMO so
/// I can't visit my home."): the card names the home and what the press does, in place of "not open yet"; the home they have asks once more
/// before it goes. Nobody else is offered either. The server's side: src/relay/handlers/owner_home_tests.rs.
#[test]
fn the_servers_owner_takes_a_home_and_gives_it_back() {
    let starts = made_starts();
    let (ctx, theme) = ctx_and_theme();
    reset_draft();
    let home = HeldHome { id: "r0-33-0".into(), kind: "homestead".into(), start: "homestead".into(), number: Some(2) };
    let closed = HomeAnswer { open: Some(false), ..guest_answer(&starts) };
    let offered = HomeAnswer { owner: true, own_home: Some(home.clone()), ..closed.clone() };
    let said = |a: &HomeAnswer| texts(&frame(&ctx, Vec::new(), &mut |ui| { draw_server(ui, &theme, &starts, Some(a), false); }));
    let press = |label: &str, a: &HomeAnswer, asking: bool| {
        let mut pick = None;
        click(&ctx, label, &mut |ui| pick = pick.take().or(draw_server(ui, &theme, &starts, Some(a), asking)));
        pick
    };
    let words = said(&offered).join(" ");
    assert!(words.contains("This server is yours") && words.contains("2 Street 18, home 2") && words.contains("For everybody else, homes stay closed."), "{words}");
    assert!(!words.contains(t("where_you_live.refused_not_open")) && !words.contains(t("where_you_live.title")), "{words}");
    assert_eq!(press(t("where_you_live.own_take"), &offered, true), None, "not while it is being asked");
    assert_eq!(press(t("where_you_live.own_take"), &offered, false), Some(Pick::Own));

    let has = HomeAnswer { plot: Some(home), owner: true, ..closed.clone() };
    assert_eq!(press(t("where_you_live.own_give_back"), &has, false), None, "asked once more first");
    assert!(said(&has).join(" ").contains("Give 2 Street 18, home 2 back?"));
    assert_eq!(press(t("common.cancel"), &has, false), None);
    assert!(!said(&has).join(" ").contains("Give 2 Street 18"), "kept");
    press(t("where_you_live.own_give_back"), &has, false);
    assert_eq!(press(t("where_you_live.own_give_back_yes"), &has, false), Some(Pick::GiveBack));
    assert!(said(&HomeAnswer { gave_back: true, ..offered }).iter().any(|l| l == t("where_you_live.own_gave_back")));

    for other in [closed, HomeAnswer { owner: false, ..has }] {
        let words = said(&other);
        assert!(!words.iter().any(|l| l == t("where_you_live.own_take") || l == t("where_you_live.own_give_back")), "{words:?}");
    }
    reset_draft();
}

/// A HOME TAKEN WAITS FOR YOU (BUG-917): with a page open you stay a guest until you are back in the world, and the line says your
/// home is ready there; until then it said that the server had none free for you.
#[test]
fn a_home_taken_waits_for_you() {
    let (ctx, theme) = ctx_and_theme();
    let starts = made_starts();
    let home = HeldHome { id: "r0-33-0".into(), kind: "homestead".into(), start: "homestead".into(), number: Some(2) };
    let mut state = GuiState::default();
    let said = |state: &GuiState| texts(&frame(&ctx, Vec::new(), &mut |ui| guest_lines(ui, &theme, state))).join(" ");
    state.homes.home_answer = Some(guest_answer(&starts));
    assert!(said(&state).contains(t("where_you_live.guest")), "{}", said(&state));
    state.homes.home_answer = Some(HomeAnswer { plot: Some(home), ..guest_answer(&starts) });
    let words = said(&state);
    assert!(words.contains(t("where_you_live.guest_home_waits")) && !words.contains(t("where_you_live.guest")), "{words}");
}

/// NO TIER WORD ON THE CHOICE (plan 3.9 "Never written"): wherever the widget is drawn (the
/// choice, a server's card held, as a guest, refused, with no answer, Settings for a homestead
/// and a cottage, the Home page's line; over the made starts since 2026-12-18, so every kind's
/// words are read), no word drawn is tier, rank, level or berth, or their
/// plurals. Where you live is how much space you hold, never a step on a ladder.
///
/// Seen red 2026-10-12 with "tier" added to the hint ("...that is your play mode, not a tier."):
/// "the choice says \"tier\"" failed.
#[test]
fn no_tier_word_on_the_choice() {
    let starts = made_starts();
    let (ctx, theme) = ctx_and_theme();
    let hint = crate::gui::HintDisplay::Always;
    let guest = guest_answer(&starts);
    let held = held_answer(&starts);
    let refused = HomeAnswer {
        refused: Some(HomeRefusal::HoldsOne),
        message: humanity_ship::starts::refusal_words(
            HomeRefusal::HoldsOne,
            starts.get("homestead").unwrap(),
            held.plot.as_ref(),
            &[],
        ),
        ..held_answer(&starts)
    };
    let mut drawn = Vec::new();
    reset_draft();
    // Every card's fold open too, so the words under each row are read as well.
    for s in &starts.starts {
        crate::gui::widgets::cards::set_fold_open(&ctx, fold_salt(Place::Choice, &s.id), true);
        crate::gui::widgets::cards::set_fold_open(&ctx, fold_salt(Place::Server, &s.id), true);
    }
    drawn.extend(texts(&frame(&ctx, Vec::new(), &mut |ui| {
        draw_choice(ui, &theme, &starts, false);
    })));
    for answer in [Some(&guest), Some(&held), Some(&refused), None] {
        for asking in [false, true] {
            drawn.extend(texts(&frame(&ctx, Vec::new(), &mut |ui| {
                draw_server(ui, &theme, &starts, answer, asking);
            })));
        }
    }
    for active in [offline_homestead(), server_home("cottage")] {
        set_active_home(active);
        drawn.extend(texts(&frame(&ctx, Vec::new(), &mut |ui| {
            draw_settings_section_with(ui, &theme, hint, &starts);
            draw_home_line_with(ui, &theme, &starts, &GuiState::default());
        })));
    }
    set_active_home(ActiveHome::offline());
    assert!(drawn.len() > 40, "the widget drew its words: {}", drawn.len());
    for text in &drawn {
        for word in text.to_lowercase().split(|c: char| !c.is_ascii_alphabetic()) {
            assert!(
                !["tier", "tiers", "rank", "ranks", "level", "levels", "berth", "berths"].contains(&word),
                "the choice says {word:?}: {text:?}"
            );
        }
    }
}
