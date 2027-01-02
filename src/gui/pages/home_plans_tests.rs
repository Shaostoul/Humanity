//! Tests of Home plans (home_plans.rs): its data whole and its pictures there, all that matters on one screen of a computer
//! and inside a phone's edges, and every press doing what it says, drawn and clicked headlessly.

use super::*;
use crate::gui::pages::test_clicks::Kit;
use crate::gui::screen_surface::find_text_in_shapes;

fn data() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// Every plan is a house the game builds in a garden the game grows, has its picture, its words and its four tanks, and the
/// built-in list is the file's.
#[test]
fn every_plan_is_a_house_with_a_picture_and_words() {
    let data = data();
    let (plans, figures) = (load(&data).plans, figures(&data));
    assert!(plans.len() >= 5, "{}", plans.len());
    let nowhere = std::path::Path::new("no such folder");
    assert_eq!(load(nowhere).plans.len(), plans.len(), "the built-in copy");
    assert_eq!(super::figures(nowhere), figures, "the built-in copy of the figures");
    let ctx = egui::Context::default();
    for p in &plans {
        assert!(data.join(format!("homes/shipped/{}.ron", p.design)).is_file(), "{}", p.design);
        assert!(data.join(format!("homes/gardens/{}.ron", p.garden)).is_file(), "{}", p.garden);
        assert!(drawing::drawn(&ctx, &format!("home_{}", p.design), Vec2::new(330.0, 217.0)).is_some(), "{}", p.design);
        assert!(!p.street || data.join(format!("gui/pictures/home_{}_street.webp", p.design)).is_file(), "{} from the street", p.design);
        assert!(p.people > 0, "{} is for somebody", p.design);
        for key in [&p.name, &p.line] {
            assert_ne!(t_dyn(key), key.as_str(), "{key} has words");
        }
        for (tank, ..) in TANKS {
            assert!(figures[&p.design][tank].needs > 0.0, "{}'s {tank}", p.design);
        }
    }
}

/// Every book about building one for real is a page of the Library the app ships.
#[test]
fn every_book_is_in_the_library() {
    let mut state = GuiState::default();
    state.tools.library = crate::gui::load_library(&data()).sections;
    let books = load(&data()).build;
    assert!(books.len() >= 5, "{books:?}");
    for slug in &books {
        assert!(crate::gui::pages::library::show_doc(&state, slug), "the Library has no {slug}");
    }
}

fn kit(width: f32, height: f32) -> Kit {
    let mut kit = Kit::new(crate::gui::pages::homes::draw);
    kit.size = egui::vec2(width, height);
    kit
}

/// ONE SCREEN OF A COMPUTER HOLDS IT: the house, its four tanks, the two buttons, the other houses and the two folds under
/// them, at 1280 by 720 as on a television; and on a phone nothing runs past the edge.
#[test]
fn a_home_its_tanks_and_its_buttons_fit_on_one_screen() {
    let plans = load(&data()).plans;
    for (width, height, one_screen) in [(1280.0, 720.0, true), (2560.0, 1440.0, true), (412.0, 2400.0, false)] {
        let kit = kit(width, height);
        let mut state = GuiState::default();
        state.homes.homestead_design = crate::gui::load_homestead_design(&data());
        let out = kit.settled(&mut state);
        let mut want: Vec<&str> = ["home_plans.food", "home_plans.water", "home_plans.power", "home_plans.air", "home_plans.walk", "home_plans.real", "home_plans.worksheet", "home_plans.old"].map(t_dyn).to_vec();
        want.extend(plans.iter().map(|p| t_dyn(&p.name)));
        for words in want {
            let found = find_text_in_shapes(&out.shapes, words).unwrap_or_else(|| panic!("{words:?} is drawn at {width} by {height}"));
            assert!(found.rect.right() <= width, "{words:?} ends at {} of {width}", found.rect.right());
            assert!(!one_screen || found.rect.bottom() <= height, "{words:?} ends at {} of {height}", found.rect.bottom());
        }
    }
}

/// A press on a small picture shows that house large, with its own line; Walk through it asks for that very house and goes
/// into the world; Build it for real lists the books, and a press on one opens it in the Library.
#[test]
fn every_press_does_what_it_says() {
    let kit = kit(1400.0, 2400.0);
    let mut state = GuiState::default();
    state.tools.library = crate::gui::load_library(&data()).sections;
    state.world.world_entered = true; // so Walk through it only closes the page
    let all = load(&data());
    let barn = all.plans.iter().find(|p| p.design == "homestead_barn").expect("the barn house");
    assert!(!kit.shows(&mut state, t_dyn(&barn.line)), "the first house is large");
    kit.click(&mut state, t_dyn(&barn.name));
    assert!(kit.shows(&mut state, t_dyn(&barn.line)), "the barn house is large");

    let first = "1. ";
    assert!(!kit.shows(&mut state, first), "the books are closed");
    kit.click(&mut state, t("home_plans.real"));
    assert!(kit.shows(&mut state, first), "the books are open");

    kit.click(&mut state, t("home_plans.walk"));
    match &state.homes.look.ask {
        Some(crate::gui::home_look::Ask::Plan(design)) => assert_eq!(design, &barn.design),
        _ => panic!("Walk through it asked for no house"),
    }

    kit.click(&mut state, first);
    assert_eq!(crate::gui::pages::library::shown_doc(&state).as_deref(), all.build.first().map(String::as_str), "the first book is open");
}

/// The middle of a photograph is kept and its shape is never stretched, whichever way it is too large.
#[test]
fn a_photograph_is_cut_never_stretched() {
    for (size, into) in [(Vec2::new(1600.0, 900.0), Vec2::new(660.0, 434.0)), (Vec2::new(900.0, 900.0), Vec2::new(660.0, 434.0))] {
        let part = cut(size, into);
        assert!((part.center() - egui::pos2(0.5, 0.5)).length() < 1e-5, "{part:?}");
        let shape = (part.width() * size.x) / (part.height() * size.y);
        assert!((shape - into.x / into.y).abs() < 1e-3, "{shape}");
        assert!(part.width() <= 1.0 && part.height() <= 1.0, "{part:?}");
    }
}
