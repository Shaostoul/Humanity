// Child of pages/settings.rs: every part of Settings, drawn headless on a computer's screen and on a phone's.

use super::*;
use crate::gui::pages::apps::tests::texts;
use crate::gui::history::Place;
use crate::gui::{GuiPage, HintDisplay, How};
use humanity_core::i18n::t;

/// This thread drawn as a computer again when the test ends, failed or not.
struct Preview;
impl Drop for Preview {
    fn drop(&mut self) {
        humanity_core::platform::device::set_phone_preview_here(None);
    }
}

/// EVERY ? BELONGS TO A SETTING WITH A NAME, and nothing on the page has the id of another: a ? with no name stood on a
/// line of its own, and a screen reader read it as "about this setting", about nothing (2027-01-01; five parts of
/// Settings had them, docs/design/settings-page.md, section 7). Every group is open, an account is here and unlocked, and
/// hints are shown when asked for, as they are for somebody who never chose.
#[test]
fn every_question_mark_belongs_to_a_named_setting() {
    crate::config::keep_saves_off_disk();
    let _p = Preview;
    let mut wrong: Vec<String> = Vec::new();
    for (phone, size) in [(false, Vec2::new(1600.0, 900.0)), (true, Vec2::new(412.0, 915.0))] {
        humanity_core::platform::device::set_phone_preview_here(Some(phone));
        for group in groups::all() {
            let ctx = crate::gui::headless::context();
            crate::gui::install_fonts(&ctx);
            let mut theme = crate::gui::theme::load_theme();
            theme.apply_to_egui(&ctx);
            ctx.all_styles_mut(|s| s.animation_time = 0.0);
            ctx.enable_accesskit();
            widgets::fold::open_all(&ctx, true);
            let mut state = GuiState::default();
            // The computer's own sound devices are not asked for in a test.
            state.prefs.audio_devices_loaded = true;
            state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
            state.profile.profile_public_key = "07".repeat(1952);
            assert_eq!(state.prefs.settings.hint_display, HintDisplay::Asked, "what a fresh app shows");
            state.go(GuiPage::Settings, How::Beside);
            state.go_to(Place::settings(group.sections[0]), How::Beside);
            let mut out = None;
            for _ in 0..4 {
                let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), ..Default::default() };
                out = Some(ctx.run_pass(input, |ctx| draw(ctx, &mut theme, &mut state)));
            }
            let out = out.expect("four passes ran");
            let where_ = format!("{}, {}", group.id, if phone { "phone" } else { "computer" });
            let nodes = &out.platform_output.accesskit_update.as_ref().expect("read out").nodes;
            let said: Vec<&str> = nodes.iter().filter_map(|(_, n)| n.label()).collect();
            let named = t("settings.more.about").split("{{").next().unwrap_or_default();
            assert!(said.iter().any(|w| w.starts_with(named)), "{where_}: its settings have their ?: {said:?}");
            let alone = said.iter().filter(|w| w.starts_with(t("settings.more.about_this"))).count();
            if alone > 0 {
                wrong.push(format!("{where_}: {alone} with no name"));
            }
            wrong.extend(texts(&out).into_iter().filter(|(w, _)| w.contains("use of widget ID")).map(|(w, r)| format!("{where_}: {w} at {:?}", r.min)));
        }
    }
    assert!(wrong.is_empty(), "these ? stand alone, or two things have one id:\n{}", wrong.join("\n"));
}
