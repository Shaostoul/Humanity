// Child of pages/offer_work.rs (#[path]): the "Offer your work to the project" panel (2026-12-11,
// docs/design/contributions.md).

use super::*;

fn ready() -> Panel {
    Panel {
        open: true,
        title: "  Live backgrounds ".into(),
        about: "Aquarium and ISS streams as the desktop background.".into(),
        credit: "Big brother".into(),
        credit_filled: true,
        agreed: true,
        file: Some(Chosen { path: PathBuf::from("live-backgrounds.zip"), name: "live-backgrounds.zip".into(), size: 1234 }),
        ..Panel::default()
    }
}

/// Nothing goes without a name for the work, the file, a credit or "Do not name me", and the
/// ticked agreement; each says what is missing, in that order.
#[test]
fn nothing_goes_without_the_agreement_and_the_parts() {
    assert_eq!(missing(&ready()), None);
    assert_eq!(missing(&Panel { title: " ".into(), ..ready() }), Some(t("offer_work.need_title")));
    assert_eq!(missing(&Panel { file: None, ..ready() }), Some(t("offer_work.need_file")));
    assert_eq!(missing(&Panel { credit: String::new(), ..ready() }), Some(t("offer_work.need_credit")));
    assert_eq!(missing(&Panel { credit: String::new(), unnamed: true, ..ready() }), None, "Do not name me needs no name");
    assert_eq!(missing(&Panel { agreed: false, ..ready() }), Some(t("offer_work.need_agree")));
}

/// The offer names the agreement this build's words are, trims what was typed, and carries no
/// name at all when the person asked not to be named, whatever is still in the box.
#[test]
fn the_offer_says_the_agreement_and_credits_as_chosen() {
    let o = offer_of(&ready());
    assert_eq!(o.agreed, OFFER_AGREEMENT);
    assert_eq!(o.title, "Live backgrounds");
    assert_eq!(o.credit, "Big brother");
    assert!(o.blake3.is_empty(), "the fingerprint is taken on the worker, over the bytes sent");
    assert_eq!(offer_of(&Panel { unnamed: true, ..ready() }).credit, "", "not named means no name goes");
}

/// A file over the person's private limit is not taken, and the panel says its size and the limit.
#[test]
fn a_file_over_the_limit_is_not_taken() {
    let path = humanity_core::test_temp::file("offer_too_big", "zip");
    std::fs::write(&path, vec![0u8; 2048]).unwrap();
    let mut p = Panel::default();
    choose(&mut p, path.to_path_buf(), 1024);
    assert!(p.file.is_none());
    assert!(p.note.contains("2.0 KB") || p.note.contains("2 KB"), "the size is said: {}", p.note);
    choose(&mut p, path.to_path_buf(), 4096);
    assert_eq!(p.file.as_ref().map(|f| f.size), Some(2048));
    assert!(p.note.is_empty());
}

/// The agreement's words name the three folder licences LICENSING.md gives and say the record is
/// public, so the box a person ticks says what the project's own documents say.
#[test]
fn the_agreement_names_the_folder_licences() {
    let words = humanity_core::i18n::t_marked("offer_work.agreement");
    for must in ["AGPL", "3.0 or later", "CC BY-SA", "4.0", "CC0", "1.0", "keep my copyright", "public record"] {
        assert!(words.contains(must), "the agreement lacks {must:?}: {words}");
    }
}

/// The panel draws closed and open, ready to send, at a phone's width, without a panic.
#[test]
fn the_panel_draws_closed_and_open() {
    let ctx = crate::gui::headless::context();
    let theme = crate::gui::theme::load_theme();
    let people = vec![("b".repeat(64), "Shaostoul".to_string())];
    for mut p in [Panel::default(), Panel { picking: true, to: Some("b".repeat(64)), ..ready() }] {
        let mut asked = None;
        let _ = ctx.run_pass(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(380.0, 900.0))), ..Default::default() }, |ctx| {
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| {
                    asked = draw(ui, &theme, &mut p, &people, true, 6 * 1024 * 1024);
                });
            });
        });
        assert!(asked.is_none(), "nothing pressed");
    }
}
