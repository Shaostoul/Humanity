//! A server's row in the chat's left list (left_panel.rs `draw_server_row`), drawn headlessly.

use super::*;

/// The words one row draws in a list this wide.
fn words(name: &str, width: f32, is_current: bool, all_shared: bool) -> Vec<String> {
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let spec = ServerRowSpec {
        name: name.into(),
        url: "https://united-humanity.us".into(),
        is_current,
        link_up: true,
        online_count: None,
        member_count: None,
        all_shared,
        unread: false,
        has_channels: true,
        collapsed: false,
        bridges: Vec::new(),
        can_forget: false,
        muted: None,
    };
    let mut state = GuiState::default();
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 200.0))), ..Default::default() };
    let out = ctx.run_pass(input, |ctx| {
        ctx.root_ui(|root| {
            root.set_width(width);
            draw_server_row(root, &theme, &mut state, &spec);
        });
    });
    fn walk(shape: &egui::Shape, found: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => found.push(t.galley.text().to_string()),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    out.shapes.iter().for_each(|c| walk(&c.shape, &mut found));
    found
}

/// THE NAME COMES BEFORE THE TAG (BUG-773). In the list as wide as it starts (220 points) a server's name is there to
/// read, and "(current)" stands beside it only where the whole name leaves it room; a name is as long with the tag as without.
///
/// Seen red 2026-12-25 on the row as it was: "the name can be read: [\"U...\", \"(current)\"]".
#[test]
fn a_servers_name_comes_before_its_tag() {
    let start = GuiState::default().chat.chat_left_panel_width;
    let long = "United Humanity of the whole Earth";
    for (current, shared) in [(true, false), (false, true), (false, false)] {
        let drawn = words(long, start, current, shared);
        let name = drawn.iter().find(|w| w.starts_with("Un")).unwrap_or_else(|| panic!("the name can be read: {drawn:?}"));
        assert!(name.trim_end_matches('.').chars().count() >= 8, "{drawn:?}");
        assert_eq!(drawn.len(), 1, "no tag beside a name that is cut: {drawn:?}");
        assert_eq!(name, &words(long, start, false, false)[0], "as long with the tag as without");
    }
    assert_eq!(words("Our town", 420.0, true, false), ["Our town", t("chat.left_panel.tag_current")]);
    assert_eq!(words("Our town", 420.0, false, true), ["Our town", t("chat.left_panel.tag_all_shared")]);
}
