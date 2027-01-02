//! The app's one first window and the one after it, drawn and pressed (2027-01-01).

use super::super::language::tests::{exactly, first_run, frame, headless, tap_text};
use super::*;
use crate::gui::pages::own_name::first_run::answered;
use crate::gui::GuiPage;

/// JOIN WITH NO NAME SAYS TO TYPE ONE, and makes nothing; the box begins empty, with nothing in red.
///
/// Seen red 2027-01-02 with the press going on without a name: "an account was made for nobody".
#[test]
fn join_without_a_name_asks_for_one() {
    let mut state = first_run();
    let (ctx, theme) = headless();
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    assert!(state.profile.user_name.is_empty(), "the name box does not begin empty: {:?}", state.profile.user_name);
    assert!(exactly(&out.shapes, t("onboarding.begin.name_first")).is_none(), "a name is asked for before Join was pressed");
    tap_text(&ctx, &theme, &mut state, t("front_door.welcome_join"));
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    assert!(exactly(&out.shapes, t("onboarding.begin.name_first")).is_some(), "nothing says that a name is missing");
    assert!(!state.identity.has_account() && state.shell.onboarding_step == language::STEP, "an account was made for nobody");
}

/// ONE NAME AND ONE PRESS: the account is there, and the next window asks where to go first, by three pictures.
/// (A test never writes this computer's key store, so the passphrase window is what keeps the account here.)
///
/// Seen red 2027-01-02 with the step left where it was: "Join does not go on to the second window".
#[test]
fn join_makes_the_account_and_asks_where_to_go_first() {
    let mut state = first_run();
    let (ctx, theme) = headless();
    state.profile.user_name = "Ada".into();
    answered(&mut state, serde_json::json!({ "refused": null }));
    tap_text(&ctx, &theme, &mut state, t("front_door.welcome_join"));
    assert!(state.identity.identity_keys.is_some(), "Join did not make the account");
    assert!(state.identity.passphrase_needed, "an account this computer cannot keep asks for a passphrase");
    assert_eq!(state.shell.onboarding_step, WHERE, "Join does not go on to the second window");
    state.identity.passphrase_needed = false;
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    assert!(exactly(&out.shapes, &tf("onboarding.ready.welcome", &[("name", &"Ada")])).is_some(), "nobody is greeted by name");
    for key in ["onboarding.begin.talk", "onboarding.begin.walk", "onboarding.begin.look"] {
        assert!(exactly(&out.shapes, humanity_core::i18n::t_dyn(key)).is_some(), "{key} is no card");
    }
    // The words are a press away, never in the way.
    assert!(exactly(&out.shapes, t(FIRST_RUN_DONE)).is_none(), "the 24 words are open by themselves");
    tap_text(&ctx, &theme, &mut state, t("onboarding.begin.words_show"));
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    assert!(exactly(&out.shapes, t(FIRST_RUN_DONE)).is_some(), "the 24 words do not open");
    // Not before they were seen: a press on it does nothing while they are covered.
    tap_text(&ctx, &theme, &mut state, t(FIRST_RUN_DONE));
    assert!(!state.shell.first_minutes.phrase_written, "the words count as written down though nobody saw them");
}

/// A name somebody has is refused before an account is made: Join cannot be pressed.
///
/// Seen red 2027-01-02 with Join ready whatever the name: "Join went on with a taken name".
#[test]
fn a_taken_name_holds_join() {
    let mut state = first_run();
    let (ctx, theme) = headless();
    state.profile.user_name = "Maria".into();
    answered(&mut state, serde_json::json!({ "refused": "taken" }));
    tap_text(&ctx, &theme, &mut state, t("front_door.welcome_join"));
    assert!(!state.identity.has_account() && state.shell.onboarding_step == language::STEP, "Join went on with a taken name");
}

/// Each picture leads where it says, and the person is called by their name there.
///
/// Seen red 2027-01-02 with the plain name for everybody: "Wanderer", not "Ada".
#[test]
fn each_picture_leads_where_it_says() {
    for (first, page) in [(First::Talk, GuiPage::Chat), (First::Walk, GuiPage::None), (First::Look, GuiPage::Title)] {
        let mut state = first_run();
        state.shell.active_page = GuiPage::Title;
        state.profile.user_name = "Ada".into();
        state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
        super::super::finish_onboarding(&mut state, first);
        assert!(state.shell.onboarding_complete);
        assert_eq!(state.shell.active_page, page, "{first:?}");
        assert_eq!(state.player.character_name, "Ada", "{first:?}");
        assert!(state.shell.first_minutes.showing(), "{first:?}: the guide begins");
    }
}

/// LOOKING ROUND MAKES NOTHING: nobody signed up, no talking without a name, a way back to the first window, and no guide
/// about 24 words that do not exist.
///
/// Seen red 2027-01-02 with every place offered to everybody: "the chat is offered to nobody".
#[test]
fn looking_round_makes_no_account() {
    let mut state = first_run();
    let (ctx, theme) = headless();
    tap_text(&ctx, &theme, &mut state, t("onboarding.begin.look_only"));
    assert!(!state.identity.has_account(), "an account was made");
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    assert!(exactly(&out.shapes, t("onboarding.begin.talk")).is_none(), "the chat is offered to nobody");
    assert!(exactly(&out.shapes, t("onboarding.begin.words_show")).is_none(), "24 words are offered where there are none");
    tap_text(&ctx, &theme, &mut state, t("onboarding.back"));
    assert_eq!(state.shell.onboarding_step, language::STEP, "Back does not go to the first window");
    super::super::finish_onboarding(&mut state, First::Look);
    assert!(!state.shell.first_minutes.showing(), "the guide asks for words that do not exist");
}
