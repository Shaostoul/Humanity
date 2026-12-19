//! The desktop Wallet page never shows money as sent that it did not send (BUG-541, GitHub issue
//! 24). Until 2026-12-17 its send form's Send button wrote a "Sent" line into the history and took
//! the amount off the balance shown, while nothing was built, signed or sent over the Solana
//! network. The desktop cannot send yet, so the card now says so and names the website's Wallet
//! page, which can (web/shared/wallet.js sendSOL; docs/design/wallet.md).

use super::wallet::draw;
use crate::gui::theme::Theme;
use crate::gui::GuiState;
use humanity_core::i18n::tf;

fn ctx_and_theme() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    (ctx, theme)
}

/// One frame of the page, wide enough for its two columns.
fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 1200.0))), events, ..Default::default() };
    ctx.run_pass(input, |ctx| draw(ctx, theme, state))
}

fn settled(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) -> egui::FullOutput {
    for _ in 0..3 {
        frame(ctx, theme, state, Vec::new());
    }
    frame(ctx, theme, state, Vec::new())
}

/// Every text drawn, with where.
fn texts(out: &egui::FullOutput) -> Vec<(String, egui::Rect)> {
    fn visit(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<(String, egui::Rect)>) {
        match shape {
            egui::Shape::Text(t) => {
                let rect = t.galley.rect.translate(t.pos.to_vec2()).intersect(clip);
                if rect.is_positive() {
                    out.push((t.galley.text().to_string(), rect));
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, clip, out)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for cs in &out.shapes {
        visit(&cs.shape, cs.clip_rect, &mut found);
    }
    found
}

/// Where exactly `text` is drawn (the first).
fn at(out: &egui::FullOutput, text: &str) -> Option<egui::Rect> {
    texts(out).into_iter().find(|(t, _)| t == text).map(|(_, r)| r)
}

/// Move the pointer to `pos`, press and let go there.
fn press(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, pos: egui::Pos2) {
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
    let m = egui::Modifiers::default();
    frame(ctx, theme, state, vec![
        egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m },
        egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m },
    ]);
}

/// Everything a person could do to send from this page, then nothing recorded as sent: the old
/// form's steps (type an address into "Recipient address", an amount into the "0.0" field, press
/// Send), each taken where the page draws it. The form is gone since BUG-541; the steps stay, so a
/// send form that comes back without really sending fails here, as the old one did (red first,
/// 2026-12-17: "the page recorded a payment it never sent: 1 line in the history, 4 SOL shown").
#[test]
fn the_wallet_never_shows_a_payment_as_sent_that_it_did_not_send() {
    let (ctx, theme) = ctx_and_theme();
    let mut state = GuiState::default();
    state.market.wallet_balance = 5.0;
    let out = settled(&ctx, &theme, &mut state);
    for (field, words) in [("Recipient address", "7xKQ9fAbTheTestRecipient3mNp"), ("0.0", "1")] {
        if let Some(r) = at(&out, field) {
            press(&ctx, &theme, &mut state, r.center());
            frame(&ctx, &theme, &mut state, vec![egui::Event::Text(words.into())]);
        }
    }
    let out = settled(&ctx, &theme, &mut state);
    if let Some(send) = at(&out, "Send") {
        press(&ctx, &theme, &mut state, send.center());
        settled(&ctx, &theme, &mut state);
    }
    assert!(
        state.market.wallet_transactions.is_empty() && state.market.wallet_balance == 5.0,
        "the page recorded a payment it never sent: {} line(s) in the history, {} SOL shown",
        state.market.wallet_transactions.len(),
        state.market.wallet_balance,
    );
}

/// The send card says sending is not built here and names the website's Wallet page on this
/// app's server (the official server's when none is set), where it is.
#[test]
fn the_send_card_says_where_sending_works() {
    let (ctx, theme) = ctx_and_theme();
    let mut state = GuiState::default();
    let out = settled(&ctx, &theme, &mut state);
    let words = tf("wallet.send_not_built", &[("website", &"https://united-humanity.us/wallet")]);
    assert!(at(&out, &words).is_some(), "the send card does not say {words:?}; it draws {:?}", texts(&out).into_iter().map(|(t, _)| t).collect::<Vec<_>>());
}
