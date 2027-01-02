//! The owner's editor of the goal and the wishlist (giving.rs), pressed as a person presses it, without a window.

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;

fn owner() -> GuiState {
    let mut state = GuiState::default();
    state.governance.donate_giving = crate::gui::load_donate_giving(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    // Connected, with the lists already asked for: nothing here goes out to a network.
    state.servers.server_url = "https://example.org".into();
    state.chat.ws_client = Some(crate::net::ws_client::WsClient::recording().0);
    state.governance.giving.server = state.servers.server_url.clone();
    state.governance.giving.take(&json!({ "steps": null, "wishes": null }));
    state.servers.admin_console.server = state.servers.server_url.clone();
    state.servers.admin_console.asked = Some(Vec::new());
    state
}

/// The part drawn as `role`; `click` is pressed on the last frame, wherever its words are.
fn frame(state: &mut GuiState, role: &str, click: Option<&str>) -> Vec<egui::epaint::ClippedShape> {
    crate::gui::pages::calendar::set_today_for_tests(Some((2027, 1, 20)));
    let theme = crate::gui::theme::load_theme();
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    theme.apply_to_egui(&ctx);
    let mut shapes = Vec::new();
    for i in 0..3 {
        let mut events = Vec::new();
        if let (Some(words), 2) = (click, i) {
            let p = find_text_in_shapes(&shapes, words).unwrap_or_else(|| panic!("nothing says \"{words}\"")).rect.center();
            let button = |pressed| egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
            events = vec![egui::Event::PointerMoved(p), button(true), button(false)];
        }
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 6000.0))),
            time: Some(i as f64 / 60.0),
            events,
            ..Default::default()
        };
        shapes = ctx
            .run_pass(input, |ctx| {
                ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw(ui, &theme, state, role)));
            })
            .shapes;
    }
    shapes
}

fn asked(state: &mut GuiState) -> Vec<(String, Value, Option<String>)> {
    std::mem::take(state.servers.admin_console.asked.as_mut().unwrap())
}

/// For the picture (ui_snapshots.rs): a wish with a price being written down.
pub(crate) fn writing_a_wish(state: &mut GuiState) {
    let ed = &mut state.servers.admin_console.giving;
    if ed.form.is_none() {
        let wish = [("kind", "want"), ("name", "A second screen"), ("why", "To see the game and the code at the same time."), ("icon", "monitor"), ("usd", "180"), ("usd_read", "2027-01-20")];
        ed.form = Some(Form { action: "giving.wish", title: "giving_admin.add_wish", values: values(wish) });
    }
}

/// Only the owner gets the buttons; anybody else reads why not.
#[test]
fn only_the_owner_can_change_it() {
    let mut s = owner();
    assert!(find_text_in_shapes(&frame(&mut s, "admin", None), t("giving_admin.add_wish")).is_none());
    assert!(find_text_in_shapes(&frame(&mut s, "admin", None), t("giving_admin.owner_only")).is_some());
    assert!(find_text_in_shapes(&frame(&mut s, "owner", None), t("giving_admin.add_wish")).is_some());
}

/// A wish is added with two presses and a name. Its price gets today's day, the server is asked for that one
/// wish, and its answer is what the page shows; a refusal is said and keeps what was typed.
#[test]
fn a_wish_is_added_in_a_minute() {
    let mut s = owner();
    frame(&mut s, "owner", Some(t("giving_admin.add_wish")));
    let form = s.servers.admin_console.giving.form.as_mut().expect("the form is open");
    form.values.insert("name", "A second screen".into());
    form.values.insert("usd", "180".into());
    frame(&mut s, "owner", Some(t("giving_admin.save")));
    assert_eq!(asked(&mut s), [("giving.wish".to_string(), json!({ "kind": "need", "name": "A second screen", "usd": "180", "usd_read": "2027-01-20" }), None)]);

    s.servers.admin_console.results.insert("giving.wish".into(), (false, "The link must begin with https://.".into()));
    let refused = frame(&mut s, "owner", None);
    assert!(find_text_in_shapes(&refused, "must begin with https").is_some() && s.servers.admin_console.giving.form.is_some(), "what was typed stays");

    frame(&mut s, "owner", Some(t("giving_admin.save")));
    s.servers.admin_console.results.insert("giving.wish".into(), (true, "Saved.".into()));
    s.servers.admin_console.answers.insert("giving.wish".into(), json!({ "steps": null, "wishes": [{ "id": "a-second-screen", "name": "A second screen", "kind": "need" }] }));
    let saved = frame(&mut s, "owner", None);
    assert!(find_text_in_shapes(&saved, t("giving_admin.saved")).is_some() && s.servers.admin_console.giving.form.is_none());
    assert_eq!(crate::gui::giving::wishes(&s).len(), 1, "the page shows what the server answered");
}

/// Taking something out is in its form, asks first, and names the one thing it takes.
#[test]
fn taking_out_asks_first() {
    let mut s = owner();
    s.governance.giving.take(&json!({ "steps": [], "wishes": [{ "id": "vr", "name": "A VR headset", "kind": "want" }] }));
    assert!(find_text_in_shapes(&frame(&mut s, "owner", None), t("giving_admin.take_out")).is_none(), "no row has a red button of its own");
    frame(&mut s, "owner", Some(t("giving_admin.change")));
    frame(&mut s, "owner", Some(t("giving_admin.take_out")));
    assert!(asked(&mut s).is_empty(), "nothing is sent before the yes");
    frame(&mut s, "owner", Some(t("giving_admin.take_out_yes")));
    assert_eq!(asked(&mut s), [("giving.remove".to_string(), json!({ "list": "wish", "id": "vr" }), None)]);
}

/// Each box fills an input its action takes, each choice and picture is one the action allows, and a row
/// that is opened and saved as it is says all it said.
#[test]
fn every_box_fills_an_input_of_its_action() {
    let s = owner();
    let g = &s.governance.donate_giving;
    for (action, fields) in [("giving.wish", WISH), ("giving.step", STEP), ("giving.line", LINE)] {
        let def = crate::relay::admin::find(action).expect("the action");
        for (name, _, _, ask) in fields {
            let input = def.inputs.iter().find(|i| i.name == *name).unwrap_or_else(|| panic!("{action} takes no {name}"));
            match ask {
                Ask::Words(max) => assert_eq!(input.max_len, Some(*max), "{action} {name}"),
                Ask::Short(_) => assert!(input.max_len.is_some_and(|m| m <= 12), "{action} {name}"),
                Ask::One(choices) => assert_eq!(input.choices, choices.iter().map(|c| c.0).collect::<Vec<_>>(), "{action} {name}"),
                Ask::Picture => assert_eq!(input.choices, g.icons, "{action}: the pictures offered are the ones it takes"),
            }
        }
    }
    let run = |action: &'static str, values: BTreeMap<&'static str, String>| {
        let v = inputs(&Form { action, title: "", values }, 0);
        crate::relay::admin::check_inputs(crate::relay::admin::find(action).unwrap(), &v).unwrap_or_else(|e| panic!("{action}: {e} {v}"));
    };
    g.wishes.iter().for_each(|w| run("giving.wish", wish_values(w)));
    for step in &g.steps {
        run("giving.step", step_values(step));
        step.lines.iter().for_each(|l| run("giving.line", line_values(&step.id, l)));
    }
}
