//! Server Settings > Members: "Erase their data" (section 10i of
//! docs/design/blocking-and-safe-mode.md, 2026-10-10): the action on a member's page, its confirm,
//! and the server's receipt. The rules (who is offered it, the typed-name check, the frame, the
//! receipt's words) are src/net/admin_erase.rs and are unit tested there; this file draws them and
//! sends the frame over the chat socket, the way the page's other admin actions (`unban`) do.
//!
//! Nothing is sent until the confirm's Erase is pressed with the member's exact name typed. A
//! refusal from the server arrives as a `private` notice, which the app shows in Chat; the receipt
//! (`admin_erase_done`) is shown above the member list.

use egui::RichText;

use crate::engine::member_rows;
use crate::gui::theme::Theme;
use crate::gui::widgets::Hint as _;
use crate::gui::{widgets, GuiState};
use crate::net::admin_erase::{self, EraseConfirm};
use humanity_core::i18n::{t, tf};

/// Whether whoever looks may erase `member`'s data (`may_offer`).
pub(super) fn offered(state: &GuiState, member: &member_rows::Row) -> bool {
    let me = member_rows::id_of(&state.profile.profile_public_key);
    !member.bot && admin_erase::may_offer(&super::current_user_role(state), &me, &member.id, &member.role)
}

/// "Erase their data" on a member's page (members.rs), where it is [`offered`]. It only opens the confirm.
pub(super) fn draw_action(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, member: &member_rows::Row) {
    if widgets::Button::danger(admin_erase::action_label()).hint("server_settings.admin_erase.action_hint").show(ui, theme) {
        // With their whole key, which the server is asked for when this app does not have it.
        member_rows::open(state, member, member_rows::For::Erase);
    }
}

/// The confirm, while it is open: 10i's words on what the erase does and does not do, a field to
/// type their name, and Erase, enabled only when the typed name is exactly theirs. Drawn once per
/// frame by the page (it is a window over the page, not part of a row).
pub(crate) fn draw_confirm(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let Some(mut c) = state.identity.admin_erase.confirm.take() else { return };
    let mut open = true;
    let mut erase = false;
    let mut cancel = false;
    widgets::dialog(ctx, theme, "admin_erase_confirm", admin_erase::action_label(), &mut open, |ui| {
        ui.set_min_width(420.0);
        ui.set_max_width(480.0);
        ui.label(RichText::new(admin_erase::confirm_words(&c.name)).color(theme.text_primary()));
        ui.add_space(theme.spacing_md);
        ui.label(RichText::new(admin_erase::type_label()).size(theme.font_size_small).color(theme.text_secondary()));
        ui.add(egui::TextEdit::singleline(&mut c.typed).hint_text(t("server_settings.admin_erase.their_name")).desired_width(240.0))
            .hint("server_settings.admin_erase.name_hint");
        ui.add_space(theme.spacing_sm);
        // Read after the field, so the button follows what was typed this very frame.
        let ready = admin_erase::name_matches(&c.typed, &c.name);
        ui.horizontal(|ui| {
            let hint = if ready { "server_settings.admin_erase.erase_ready_hint" } else { "server_settings.admin_erase.erase_wait_hint" };
            if widgets::Button::danger(t("server_settings.admin_erase.erase")).disabled(!ready).hint(hint).show(ui, theme) {
                erase = true;
            }
            ui.add_space(theme.spacing_sm);
            if widgets::Button::secondary(t("common.cancel")).hint("server_settings.admin_erase.cancel_hint").show(ui, theme) {
                cancel = true;
            }
        });
    });
    // The name is checked again here, so nothing but an exact match is ever sent.
    if erase && admin_erase::name_matches(&c.typed, &c.name) {
        state.identity.admin_erase.status = if send(state, &c) {
            state.identity.admin_erase.receipt = None;
            // The receipt is taken only for this ask, this member's (the ninth review, M3).
            admin_erase::ask(&mut state.identity.admin_erase, &c.target, &c.name);
            tf("server_settings.admin_erase.asked", &[("name", &c.name)])
        } else {
            t("server_settings.admin_erase.not_connected").to_string()
        };
        return;
    }
    if open && !cancel {
        state.identity.admin_erase.confirm = Some(c);
    }
}

/// Send the erase over the active server's chat socket. False when there is no open socket.
fn send(state: &GuiState, c: &EraseConfirm) -> bool {
    match state.chat.ws_client.as_ref() {
        Some(client) if client.is_connected() => {
            client.send(&admin_erase::erase_frame(&c.target, &c.typed).to_string());
            true
        }
        _ => false,
    }
}

/// Above the member list: the line about an erase sent and not answered yet, and the last receipt
/// with what went, table by table, until it is dismissed. The receipt is the SERVER'S account of
/// what it did, so it is drawn marked as the server's words in plain ink, never as an alert in the
/// app's voice (the owner branch's ninth review, M3), and only for an erase this device asked for
/// (net/admin_erase.rs `on_frame`).
pub(crate) fn draw_receipt(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if !state.identity.admin_erase.status.is_empty() {
        ui.label(
            RichText::new(&state.identity.admin_erase.status)
                .size(theme.font_size_small)
                .color(theme.text_secondary()),
        );
        ui.add_space(theme.spacing_sm);
    }
    let Some(words) = state.identity.admin_erase.receipt.as_ref().map(admin_erase::receipt_shown) else {
        return;
    };
    ui.label(RichText::new(&words).color(theme.text_secondary()));
    if widgets::Button::secondary(t("server_settings.admin_erase.dismiss")).hint("server_settings.admin_erase.dismiss_hint").show(ui, theme) {
        state.identity.admin_erase.receipt = None;
    }
    ui.add_space(theme.spacing_sm);
}

#[cfg(test)]
mod tests {
    use super::super::contents::tests::frames;
    use super::*;
    use crate::gui::screen_surface::find_text_in_shapes;
    use crate::gui::ChatUser;

    /// One headless frame of the Members topic with the confirm over it, as the page draws them.
    fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1200.0, 900.0))),
            events,
            ..Default::default()
        };
        ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| super::super::members::draw(ui, theme, state)));
            draw_confirm(ctx, theme, state);
        })
    }

    /// Two quiet frames (a window sizes itself on the first), returning the second's output.
    fn settled(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) -> egui::FullOutput {
        frame(ctx, theme, state, Vec::new());
        frame(ctx, theme, state, Vec::new())
    }

    /// Click at `pos` the way a person does (move, press, release: egui's three frames).
    fn click_at(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, pos: egui::Pos2) {
        let m = egui::Modifiers::default();
        frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
        frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    }

    /// Click the drawn text that is exactly `label` (a button's label).
    fn click(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, label: &str) {
        let out = settled(ctx, theme, state);
        let at = find_text_in_shapes(&out.shapes, label).unwrap_or_else(|| panic!("{label} is drawn")).rect.center();
        click_at(ctx, theme, state, at);
    }

    fn headless() -> (egui::Context, Theme) {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        ctx.all_styles_mut(|s| s.animation_time = 0.0);
        (ctx, theme)
    }

    /// This app ("me", with `my_role`) on a server whose roster holds a member, an admin, a
    /// moderator and the owner.
    fn roster(my_role: &str) -> GuiState {
        let mut state = GuiState::default();
        state.profile.profile_public_key = "me".to_string();
        let user = |name: &str, key: &str, role: &str| ChatUser { name: name.into(), public_key: key.into(), role: role.into(), status: "online".into() };
        state.chat.chat_users = vec![
            user("Me", "me", my_role),
            user("Ann", "ann", "member"),
            user("Bob", "bob", "admin"),
            user("Cy", "cy", "mod"),
            user("Zed", "zed", "owner"),
        ];
        state
    }

    /// Whether whoever looks is offered the erase on the page of `name`.
    fn offered_on(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, name: &str) -> bool {
        click(ctx, theme, state, name);
        find_text_in_shapes(&settled(ctx, theme, state).shapes, admin_erase::action_label()).is_some()
    }

    /// 10i's "who", as drawn: an admin or the owner is offered "Erase their data" on the member's and
    /// the moderator's pages only (never on their own, an admin's or the owner's), and a moderator or
    /// a member is offered it nowhere.
    ///
    /// Seen red 2026-10-10 with `may_offer` also accepting a "mod" or "moderator" viewer: "a
    /// \"mod\" is offered the erase".
    #[test]
    fn it_is_offered_only_to_an_admin_and_never_on_an_admins_page() {
        let (ctx, theme) = headless();
        for viewer in ["admin", "owner"] {
            let mut state = roster(viewer);
            for (who, offered) in [("Ann", true), ("Cy", true), ("Bob", false), ("Zed", false), ("Me", false)] {
                assert_eq!(offered_on(&ctx, &theme, &mut state, who), offered, "the {viewer} at {who}");
            }
        }
        for viewer in ["mod", "moderator", "member", ""] {
            let mut state = roster(viewer);
            for who in ["Ann", "Cy"] {
                assert!(!offered_on(&ctx, &theme, &mut state, who), "a {viewer:?} is offered the erase at {who}");
            }
        }
    }

    /// The confirm, driven the way an admin does: the row's action opens it and sends nothing;
    /// their name typed in the wrong case leaves Erase dead; their exact name (spaces around it
    /// trimmed) enables it, and Erase sends exactly 10i's frame, once, and closes the confirm.
    ///
    /// Seen red 2026-10-10 twice: with the name check made case-blind (`eq_ignore_ascii_case` in
    /// `name_matches`), "a wrong name sent a frame"; and with the frame's `confirm_name` renamed
    /// `name`, the frames assertion (left: `"name": "Ann"`).
    #[test]
    fn erase_needs_their_exact_name_and_sends_the_protocols_frame() {
        let (ctx, theme) = headless();
        let mut state = roster("admin");
        let (client, sent) = crate::net::ws_client::WsClient::recording();
        state.chat.ws_client = Some(client);

        click(&ctx, &theme, &mut state, "Ann");
        click(&ctx, &theme, &mut state, admin_erase::action_label());
        let open = state.identity.admin_erase.confirm.clone().expect("the action opens the confirm");
        assert_eq!((open.target.as_str(), open.name.as_str()), ("ann", "Ann"), "the confirm is for the one picked");
        // The page asks for its lists meanwhile; of an erase, nothing.
        let erases = || frames(&sent, "admin_erase");
        assert!(erases().is_empty(), "opening the confirm sent something");
        let out = settled(&ctx, &theme, &mut state);
        assert!(find_text_in_shapes(&out.shapes, &admin_erase::confirm_words("Ann")).is_some(), "10i's words are not shown");

        // The field, found by its hint while it is empty, and clicked again later by where it is.
        let field = find_text_in_shapes(&out.shapes, t("server_settings.admin_erase.their_name")).expect("the name field").rect.center();
        click_at(&ctx, &theme, &mut state, field);
        frame(&ctx, &theme, &mut state, vec![egui::Event::Text("ann".into())]);
        assert_eq!(state.identity.admin_erase.confirm.as_ref().map(|c| c.typed.as_str()), Some("ann"), "typing did not reach the field");
        click(&ctx, &theme, &mut state, t("server_settings.admin_erase.erase"));
        assert!(erases().is_empty(), "a wrong name sent a frame");
        assert!(state.identity.admin_erase.confirm.is_some(), "a wrong name closed the confirm");

        click_at(&ctx, &theme, &mut state, field);
        let select_all = egui::Event::Key { key: egui::Key::A, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND };
        frame(&ctx, &theme, &mut state, vec![select_all]);
        frame(&ctx, &theme, &mut state, vec![egui::Event::Text(" Ann ".into())]);
        click(&ctx, &theme, &mut state, t("server_settings.admin_erase.erase"));
        assert_eq!(erases(), vec![serde_json::json!({ "type": "admin_erase", "target": "ann", "confirm_name": "Ann" })]);
        assert!(state.identity.admin_erase.confirm.is_none(), "the confirm stayed open after Erase");
        assert_eq!(state.identity.admin_erase.status, tf("server_settings.admin_erase.asked", &[("name", &"Ann")]), "the status says what was asked");
        let asks: Vec<(&str, &str)> = state.identity.admin_erase.asked.iter().map(|a| (a.target.as_str(), a.name.as_str())).collect();
        assert_eq!(asks, [("ann", "Ann")], "the ask is noted, for Ann, so her receipt alone is taken");
    }

    /// The server's `admin_erase_done`, handed over by the message pump's catch-all, shows its
    /// receipt above the member list, and the pump really does hand it over (read from the source,
    /// as engine/account_erase.rs reads its dispatch lines: the pump needs the whole engine, which
    /// no unit test can build).
    ///
    /// Seen red 2026-10-10 twice: with `draw_receipt` not called by the list of members, "the receipt
    /// is not shown"; and with the pump's `admin_erase::on_frame` call deleted, "the message pump
    /// does not hand admin_erase_done over". Since round 10 (the owner branch's ninth review, M3) an
    /// unasked receipt draws nothing and an asked one is drawn as the server's words: seen red
    /// 2026-11-27 with `on_frame` keeping every receipt, "an unasked receipt is drawn".
    #[test]
    fn the_receipt_is_shown_to_the_admin() {
        let (ctx, theme) = headless();
        let mut state = roster("admin");
        let done = serde_json::json!({
            "type": "admin_erase_done", "name": "Ann",
            "receipt": [["messages", 4], ["profile", 1], ["server_members", 1]], "partial": false
        });
        // Unasked, nothing is drawn (the ninth review, M3).
        assert!(admin_erase::on_frame(&mut state.identity.admin_erase, &done));
        let out = settled(&ctx, &theme, &mut state);
        assert!(find_text_in_shapes(&out.shapes, "Erased Ann's data").is_none(), "an unasked receipt is drawn");
        admin_erase::ask(&mut state.identity.admin_erase, "ann", "Ann");
        assert!(admin_erase::on_frame(&mut state.identity.admin_erase, &done));
        let out = settled(&ctx, &theme, &mut state);
        let words = "Erased Ann's data from this server (messages: 4, profile: 1, server_members: 1). Anything on their own devices is untouched.";
        let shown = humanity_core::i18n::tf("chat.from_server", &[("text", &words)]);
        let drawn = find_text_in_shapes(&out.shapes, words).expect("the receipt is not shown");
        assert_eq!(drawn.text, shown, "the receipt is drawn as the server's words");
        click(&ctx, &theme, &mut state, t("server_settings.admin_erase.dismiss"));
        assert!(state.identity.admin_erase.receipt.is_none(), "Dismiss kept the receipt");

        let pump = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("src/engine/frame_ws_poll.rs"))
            .expect("read the message pump");
        assert!(
            pump.contains("crate::net::admin_erase::on_frame(&mut gs.identity.admin_erase, &val)"),
            "the message pump does not hand admin_erase_done over"
        );
    }
}
