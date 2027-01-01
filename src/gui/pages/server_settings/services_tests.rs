// Child of server_settings.rs: the Services panel says when this server does not have a helper
// program and offers nothing to start (BUG-555, GitHub issue 6). Seen red once on purpose, recorded
// at the test.

use super::*;

/// One context with the app's fonts and theme, the way the page is drawn.
fn page() -> (egui::Context, Theme) {
    crate::config::keep_saves_off_disk();
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

/// One headless frame of the Services panel in a plain panel wide enough for its five columns.
fn frame(ctx: &egui::Context, state: &mut GuiState, theme: &Theme) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(2400.0, 1600.0))),
        ..Default::default()
    };
    ctx.run_pass(input, |ctx| {
        ctx.root_ui(|root| {
            egui::CentralPanel::default().show(root, |ui| draw_services_admin(ui, theme, state));
        });
    })
}

/// Whether a frame painted exactly these words as one text (the intro says "Start and Stop" too, so
/// a substring would find a button that is not there).
fn has(drawn: &[String], words: &str) -> bool {
    drawn.iter().any(|s| s == words)
}

/// Every text a frame painted, to say what was there when a lookup fails.
fn texts(out: &egui::FullOutput) -> Vec<String> {
    fn walk(shape: &egui::Shape, into: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => into.push(t.galley.text().to_string()),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, into)),
            _ => {}
        }
    }
    let mut all = Vec::new();
    out.shapes.iter().for_each(|cs| walk(&cs.shape, &mut all));
    all
}

/// The release seeder's row as the relay sends it.
fn seeder(installed: bool) -> crate::relay::services::ServiceInfo {
    crate::relay::services::ServiceInfo {
        id: "p2p".into(),
        label: "Release seeding (transmission)".into(),
        soft_enabled: false,
        daemon_installed: installed,
        daemon_active: false,
        daemon_enabled: false,
    }
}

/// A PROGRAM THIS SERVER DOES NOT HAVE IS SAID IN WORDS, WITH NOTHING TO START: the release seeder
/// on our servers since the August 2026 rebuild. Before BUG-555 the row read "stopped" with Start
/// and Stop, and Start answered with systemctl's "Unit ... not found". Installed, the row offers
/// both as before.
///
/// Seen red 2026-12-19 with the panel's not-installed branch taken out: "not installed is said",
/// the row drawn as "Release seeding (transmission)", "-", "stopped (boots: no)", "Start", "Stop".
#[test]
fn a_program_the_server_lacks_is_said_and_offers_no_start() {
    let (ctx, theme) = page();
    let mut state = GuiState::default();
    state.servers.service_state = vec![seeder(false)];
    // Two frames: the grid sizes its columns from the frame before.
    frame(&ctx, &mut state, &theme);
    let out = frame(&ctx, &mut state, &theme);
    let drawn = texts(&out);
    assert!(has(&drawn, t("server_settings.page.svc_p2p_name")), "the row is named in our words; drawn: {drawn:?}");
    assert!(has(&drawn, t("server_settings.page.svc_not_installed")), "not installed is said; drawn: {drawn:?}");
    for control in ["server_settings.page.svc_start", "server_settings.page.svc_stop"] {
        assert!(!has(&drawn, t(control)), "{} is not offered for a program the server lacks; drawn: {drawn:?}", t(control));
    }
    assert!(!drawn.iter().any(|s| s.contains("coturn") || s.contains("TURN")), "no voice daemon row; drawn: {drawn:?}");

    state.servers.service_state = vec![seeder(true)];
    frame(&ctx, &mut state, &theme);
    let out = frame(&ctx, &mut state, &theme);
    let drawn = texts(&out);
    assert!(!has(&drawn, t("server_settings.page.svc_not_installed")), "installed, it is not called missing; drawn: {drawn:?}");
    assert!(has(&drawn, t("server_settings.page.svc_start")), "it can be started once it is installed; drawn: {drawn:?}");
    assert!(!has(&drawn, t("server_settings.page.svc_stop")), "what does not run has no Stop; drawn: {drawn:?}");
    state.servers.service_state[0].daemon_active = true;
    frame(&ctx, &mut state, &theme);
    let out = frame(&ctx, &mut state, &theme);
    let drawn = texts(&out);
    assert!(has(&drawn, t("server_settings.page.svc_stop")) && !has(&drawn, t("server_settings.page.svc_start")), "running, it can be stopped; drawn: {drawn:?}");
}
