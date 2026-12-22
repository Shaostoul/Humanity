//! People > Look someone up (moved in from the Identity page on 2026-12-19, when People took in
//! the Directory; docs/design/navigation.md section 8): your own DID, and a look-up of any DID on
//! the server you are on (its key, its trust score, the credentials issued to it, its AI status).
//! The website's twin is the same part of web/pages/people.html (people-app.js), with the same
//! words by key (`identity.*`: the words name an identity's look-up, which is what this part is).
//!
//! A read-only viewer: credentials are issued elsewhere (Profile for self-issued ones, Settings for
//! recovery). Since 2026-12-17 (BUG-435) Look up asks the server, through identity_lookup.rs, and
//! shows what came back or why nothing did. A directory row's Look up (people.rs) puts that
//! person's DID in the box and asks at once, through [`ask`].

use egui::RichText;
use humanity_core::i18n::{t, t_marked, tf};

use crate::gui::pages::identity_lookup::{self, Found, Lookup, Part};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button, Hint};
use crate::gui::GuiState;

/// Put `did` in the box and ask the server about it (Look up, or a directory row's Look up).
pub(crate) fn ask(state: &mut GuiState, did: &str) {
    let people = &mut state.governance.people;
    people.look_up_did = did.to_string();
    people.look_up = identity_lookup::start(&state.servers.server_url, did);
}

/// The part: its heading and intro, your DID, the box and Look up, and what came back.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    identity_lookup::poll(&mut state.governance.people.look_up, ui.ctx());
    super::part(ui, theme, t("people.look_up_title"), |ui| {
        // The intro marks its jargon for the glossary cards, so it is drawn with its marks.
        widgets::glossary_words(ui, theme, t_marked("identity.intro"), theme.font_size_small, theme.text_muted());
        ui.add_space(theme.spacing_sm);

        draw_your_did(ui, theme, state);

        // The look-up row: Enter in the box or the button asks.
        let mut asked = false;
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("identity.did_label")).color(theme.text_secondary()));
            let field = ui
                .add_sized(
                    [(ui.available_width() - 120.0).max(120.0), theme.input_height],
                    egui::TextEdit::singleline(&mut state.governance.people.look_up_did).hint_text("did:hum:..."), // i18n-exempt: the shape of every DID, the same in every language
                )
                .hint("identity.did_field_hint");
            asked |= field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            asked |= Button::primary(t("identity.look_up")).hint("identity.look_up_hint").show(ui, theme);
        });
        if asked {
            let did = state.governance.people.look_up_did.clone();
            ask(state, &did);
        }
        ui.add_space(theme.spacing_sm);

        match &state.governance.people.look_up {
            Lookup::Idle => {
                ui.label(RichText::new(t("identity.enter_did")).color(theme.text_muted()));
            }
            Lookup::Refused(why) => widgets::alert(ui, theme, widgets::AlertKind::Warning, why),
            Lookup::Asking { .. } => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new(tf("identity.asking", &[("server", &state.servers.server_url)])).color(theme.text_muted()));
                });
            }
            Lookup::Done(found) => draw_found(ui, theme, found),
        }
    });
}

/// Your own DID, derived here from your key: a DID is base58 of the first 16 bytes of BLAKE3 over
/// your Dilithium public key, so showing it sends nothing anywhere and works offline. (This page was
/// look-up only at first, so you had to know your DID already to use the page that explains DIDs.)
fn draw_your_did(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if state.profile.profile_public_key.is_empty() {
        return;
    }
    let Ok(pk) = hex::decode(&state.profile.profile_public_key) else { return };
    let did = humanity_protocol::did::did_for_pubkey(&pk);
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("identity.your_did")).color(theme.text_muted()).size(theme.font_size_small));
        ui.horizontal(|ui| {
            ui.label(RichText::new(&did).color(theme.text_primary()).monospace());
            if Button::secondary(t("identity.copy")).hint("identity.copy_hint").show(ui, theme) {
                ui.ctx().copy_text(did.clone());
                state.chat.ws_status = t("identity.copied").to_string();
            }
        });
        widgets::body_hint(ui, theme, t("identity.your_did_note"));
    });
    ui.add_space(theme.spacing_md);
}

/// The four answers, each in its own card; one that failed says why there.
fn draw_found(ui: &mut egui::Ui, theme: &Theme, found: &Found) {
    let heading = |ui: &mut egui::Ui, words: &str| {
        ui.label(RichText::new(words).color(theme.accent()).strong().size(theme.font_size_heading));
        ui.add_space(theme.spacing_xs);
    };
    let failed = |ui: &mut egui::Ui, why: &str| widgets::alert(ui, theme, widgets::AlertKind::Warning, why);

    widgets::card(ui, theme, |ui| {
        heading(ui, &t("identity.resolution"));
        widgets::detail_row(ui, theme, "DID", &found.did); // i18n-exempt: the name of the identifier, the same in every language
        match &found.resolution {
            Part::Found(r) => {
                widgets::detail_row(ui, theme, &t("identity.suite"), &r.crypto_suite);
                widgets::detail_row(ui, theme, &t("identity.key_start"), &format!("{}\u{2026}", r.key_head));
                let how = if r.source == "membership" { t("identity.found_by_membership") } else { t("identity.found_by_objects") };
                widgets::detail_row(ui, theme, &t("identity.found_by"), &how);
                for (key, ms) in [("identity.first_seen", r.first_seen), ("identity.last_seen", r.last_seen)] {
                    if let Some(ms) = ms {
                        widgets::detail_row(ui, theme, &t(key), &crate::gui::pages::files::item_view::day_words(ms));
                    }
                }
                if let Some(n) = r.object_count {
                    widgets::detail_row(ui, theme, &t("identity.object_count"), &n.to_string());
                }
            }
            Part::Nothing => {
                ui.label(RichText::new(t("identity.not_known")).color(theme.text_muted()));
            }
            Part::Failed(why) => failed(ui, why),
        }
    });
    ui.add_space(theme.spacing_sm);

    widgets::card(ui, theme, |ui| {
        heading(ui, &t("identity.trust"));
        match &found.trust {
            Part::Found(trust) => {
                ui.label(RichText::new(format!("{:.2}", trust.total)).color(theme.accent()).size(theme.font_size_heading * 1.5).strong());
                for (name, value) in &trust.parts {
                    let key = format!("identity.trust_part.{name}");
                    let said = if humanity_core::i18n::has(&key) { humanity_core::i18n::t_dyn(&key).to_string() } else { name.replace('_', " ") };
                    widgets::detail_row(ui, theme, &said, &format!("{value:.2}"));
                }
                widgets::body_hint(ui, theme, t("identity.trust_parts"));
            }
            Part::Nothing => {
                ui.label(RichText::new(t("identity.nothing_said")).color(theme.text_muted()));
            }
            Part::Failed(why) => failed(ui, why),
        }
    });
    ui.add_space(theme.spacing_sm);

    widgets::card(ui, theme, |ui| {
        heading(ui, &t("identity.ai"));
        match &found.ai {
            Part::Found(ai) => {
                ui.label(RichText::new(&ai.subject_class).color(theme.text_primary()).strong());
                match (&ai.operator_did, ai.subject_class == "ai_agent") {
                    (Some(op), _) => widgets::detail_row(ui, theme, &t("identity.ai_operator"), op),
                    (None, true) => widgets::alert(ui, theme, widgets::AlertKind::Warning, &t("identity.ai_no_operator")),
                    (None, false) => {
                        ui.label(RichText::new(t("identity.ai_unbound")).color(theme.text_muted()));
                    }
                }
            }
            Part::Nothing => {
                ui.label(RichText::new(t("identity.nothing_said")).color(theme.text_muted()));
            }
            Part::Failed(why) => failed(ui, why),
        }
    });
    ui.add_space(theme.spacing_sm);

    widgets::card(ui, theme, |ui| {
        match &found.credentials {
            Part::Found(list) => {
                heading(ui, &tf("identity.credentials", &[("count", &list.len().to_string())]));
                if list.is_empty() {
                    ui.label(RichText::new(t("identity.no_credentials")).color(theme.text_muted()));
                }
                for c in list {
                    let colour = if c.ended { theme.text_muted() } else { theme.text_primary() };
                    ui.label(RichText::new(&c.schema_id).color(colour).strong());
                    ui.label(RichText::new(tf("identity.credential_from", &[("issuer", &c.issuer_did)])).color(theme.text_muted()).size(theme.font_size_small));
                    if c.ended {
                        ui.label(RichText::new(t("identity.credential_ended")).color(theme.warning()).size(theme.font_size_small));
                    }
                    ui.add_space(theme.spacing_xs);
                }
            }
            Part::Nothing => {
                heading(ui, &tf("identity.credentials", &[("count", &"0")]));
                ui.label(RichText::new(t("identity.no_credentials")).color(theme.text_muted()));
            }
            Part::Failed(why) => {
                heading(ui, &tf("identity.credentials", &[("count", &"?")]));
                failed(ui, why);
            }
        }
    });
}
