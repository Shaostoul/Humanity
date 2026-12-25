// Child of chat/right_panel.rs (#[path]): what the member list draws beside a name.

use super::*;

/// Every text `draw` puts on the screen, with where it is.
fn drawn(state: &mut GuiState, draw: impl Fn(&mut egui::Ui, &Theme, &mut GuiState)) -> Vec<(String, egui::Rect)> {
    fn walk(s: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
        match s {
            egui::Shape::Text(t) => out.push((t.galley.job.text.clone(), t.visual_bounding_rect())),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let (ctx, theme) = (crate::gui::headless::context(), crate::gui::theme::load_theme());
    let mut out = Vec::new();
    // Twice: a window opens at its size in its second frame.
    for _ in 0..2 {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 900.0))), ..Default::default() };
        let full = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw(ui, &theme, state)));
        });
        out.clear();
        full.shapes.iter().for_each(|c| walk(&c.shape, &mut out));
    }
    out
}

/// THE MEMBER LIST AND A PERSON'S CARD SAY WHO OWNS THE SERVER (BUG-766): an O right after their
/// name, on both; a role the server made itself has its first letter; nobody gets a "?".
#[test]
fn the_owner_and_a_role_of_the_servers_own_have_a_badge() {
    let mut state = GuiState::default();
    let person = |name: &str, role: &str| crate::gui::ChatUser { name: name.into(), public_key: format!("key_{name}"), role: role.into(), status: "online".into() };
    state.chat.chat_users = vec![person("Robin", "owner"), person("Wren", "shipwright"), person("Sam", "muted")];
    state.chat.chat_roles = vec![crate::relay::storage::RoleDef { id: "shipwright".into(), label: "Builder".into(), color: "#112233".into(), ..Default::default() }];
    state.chat.chat_members_collapsed = false;
    let beside = |all: &[(String, egui::Rect)], name: &str| -> Option<String> {
        let at = all.iter().find(|(t, _)| t == name).unwrap_or_else(|| panic!("{name} is drawn: {all:?}")).1;
        let near = |r: &egui::Rect| r.left() >= at.right() && r.left() < at.right() + 20.0 && (r.center().y - at.center().y).abs() < 10.0;
        all.iter().find(|(t, r)| t.chars().count() == 1 && near(r)).map(|(t, _)| t.clone())
    };
    let list = drawn(&mut state, draw_right_panel);
    assert_eq!(beside(&list, "Robin").as_deref(), Some("O"), "the owner in the list");
    assert_eq!(beside(&list, "Wren").as_deref(), Some("B"), "a role the server made itself");
    assert_eq!(beside(&list, "Sam"), None, "nobody gets a question mark");
    state.chat.chat_user_modal_open = true;
    state.chat.chat_user_modal_key = "key_Robin".into();
    state.chat.chat_user_modal_name = "Robin".into();
    let card = drawn(&mut state, |ui, theme, state| draw_user_modal(ui.ctx(), theme, state));
    assert_eq!(beside(&card, "Robin").as_deref(), Some("O"), "and on their card");
}
