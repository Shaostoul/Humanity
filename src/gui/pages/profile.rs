//! Profile section content: the editors for your character / identity.
//!
//! This module owns the SECTIONS, not a page. The one profile editor is the
//! Profile page (`GuiPage::Profile`, `pages::profile_page`), whose section_nav renders these
//! through [`draw_section_content`]. Sections are grouped by privacy level:
//! - PRIVATE (red): Body & Measurements, Private Notes: kept on this device, encrypted with the
//!   identity's key, never sent (gui/private_profile.rs, BUG-427, 2026-11-28)
//! - PERSONAL (orange): Identity (your name and key, which everyone on a server you use sees),
//!   Network Profile (the bio, pronouns, location, website and picture, saved with the profile on
//!   the server: own_profile.rs; pronouns, location and website each with a Friends only box,
//!   location ticked by default), Interests, Skills
//! - PUBLIC (green): Social Links, Streaming
//!
//! WHERE EACH BOX GOES (BUG-427, 2026-11-28). Until then the Identity section drew a Display Name
//! box, a second Bio box and Pronouns, Location and Website boxes, the Network Profile a second
//! Display Name box, and Body & Measurements, Private Notes and Interests their boxes, and nothing
//! saved any of them: every word was gone at the next start. Each now says on the page where its
//! words go; Interests is kept with the private sections (on this device only, encrypted, as the
//! website keeps its interests). (Social Links and Streaming are kept in memory only still: their
//! sections' own work, each needing its home decided: the server's links JSON, a stream's URL.)
//!
//! A SECOND full editor over the same GuiState fields (the old `GuiPage::Profile`) drifted
//! against the page (it kept Streaming after the page dropped it), became an alias that forwarded
//! to the page, and was deleted on 2026-11-27 (page audit 2026-11-24, section 4), when the page's
//! own variant, `Real`, took the name Profile that people see.

/// Profile page sidebar sections (moved here from gui/mod.rs on 2026-11-06; `crate::gui::ProfileSection`
/// still names it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileSection {
    // Private (red)
    BodyMeasurements,
    Identity,
    PrivateNotes,
    // Personal (orange)
    NetworkProfile,
    Interests,
    Skills,
    // v0.415.0: Quests section removed — live game quests render on the
    // top-level Quests page beside the learn-by-doing chains (the operator's
    // "one page, two kinds" model), not buried in Profile.
    // Public (green)
    SocialLinks,
    Streaming,
}

use egui::{RichText, CornerRadius, Stroke, Vec2};
use crate::gui::GuiState;
use crate::gui::theme::Theme;
use crate::gui::widgets;

// Privacy-tier dot colors moved to theme tokens at the call site (profile_page.rs uses
// nav_legacy_red / accent / success) so the theme editor can restyle them.

/// Render the currently-selected Profile section's content into `ui`. The
/// Profile page composes these sections alongside Wallet / Market /
/// Organisations in ONE unified section_nav page. The caller supplies the panel + scroll
/// area.
pub fn draw_section_content(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    match state.profile_section {
        ProfileSection::BodyMeasurements => draw_body_measurements(ui, theme, state),
        ProfileSection::Identity => draw_identity(ui, theme, state),
        ProfileSection::PrivateNotes => draw_private_notes(ui, theme, state),
        ProfileSection::NetworkProfile => draw_network_profile(ui, theme, state),
        ProfileSection::Interests => draw_interests(ui, theme, state),
        ProfileSection::Skills => draw_skills(ui, theme, state),
        // v0.415.0: Quests section retired — live game quests render on the
        // top-level Quests page beside the learn-by-doing chains.
        ProfileSection::SocialLinks => draw_social_links(ui, theme, state),
        ProfileSection::Streaming => draw_streaming(ui, theme, state),
    }
}

/// Map a `ProfileSection` to the stable string id the section-nav widget uses.
pub fn section_id(section: ProfileSection) -> &'static str {
    match section {
        ProfileSection::BodyMeasurements => "body",
        ProfileSection::Identity => "identity",
        ProfileSection::PrivateNotes => "notes",
        ProfileSection::NetworkProfile => "network",
        ProfileSection::Interests => "interests",
        ProfileSection::Skills => "skills",
        ProfileSection::SocialLinks => "social",
        ProfileSection::Streaming => "streaming",
    }
}

/// Inverse of [`section_id`] — unknown ids fall back to BodyMeasurements.
pub fn section_from_id(id: &str) -> ProfileSection {
    match id {
        "identity" => ProfileSection::Identity,
        "notes" => ProfileSection::PrivateNotes,
        "network" => ProfileSection::NetworkProfile,
        "interests" => ProfileSection::Interests,
        "skills" => ProfileSection::Skills,
        "social" => ProfileSection::SocialLinks,
        "streaming" => ProfileSection::Streaming,
        _ => ProfileSection::BodyMeasurements,
    }
}

/// Local helper — delegates to the universal form_row widget so all profile
/// fields share the same label-column alignment as the rest of the app.
fn field_row(ui: &mut egui::Ui, theme: &Theme, label: &str, value: &mut String) {
    // Strip a trailing colon if present — form_row owns the visual style.
    let clean_label = label.trim_end_matches(':');
    widgets::form_row(ui, theme, clean_label, |ui| {
        crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(value).desired_width(220.0));
    });
}

fn draw_body_measurements(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.label(RichText::new("Body & Measurements").size(theme.font_size_title).color(theme.text_primary()));
    ui.add_space(theme.spacing_sm);
    // Kept on this device, encrypted with the identity's key (BUG-427: until 2026-11-28 nothing
    // kept them, and every measurement was gone at the next start).
    private_section(ui, theme, state, |ui, theme, state| {
        // Responsive two-column: General + Hair on the left, the longer Clothing card
        // on the right when wide, so the section uses the width instead of stacking
        // into one tall left-hugging column. Stacked on a narrow window.
        if ui.available_width() >= 760.0 {
            ui.columns(2, |cols| {
                body_general_hair(&mut cols[0], theme, state);
                body_clothing(&mut cols[1], theme, state);
            });
        } else {
            body_general_hair(ui, theme, state);
            ui.add_space(theme.spacing_md);
            body_clothing(ui, theme, state);
        }
    });
}

/// A section kept on this device only (Body & Measurements, Private Notes, Interests): read from
/// this identity's encrypted file before it draws and written after when its words changed
/// (gui/private_profile.rs), under a line saying where its words go. Locked, or with no identity yet, nothing can be read or kept,
/// so the boxes draw read-only under a line saying why; a file that did not open says so too.
fn private_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, body: impl FnOnce(&mut egui::Ui, &Theme, &mut GuiState)) {
    use crate::gui::private_profile::{self, Problem};
    private_profile::sync(state);
    let ready = private_profile::ready(state);
    let small = |ui: &mut egui::Ui, words: &str, c: egui::Color32| {
        ui.add(egui::Label::new(RichText::new(words).color(c).size(theme.font_size_small)).wrap());
    };
    // Where the words go, or, while the last write failed, that they are not saved and why (a
    // failed write said nothing on the page until 2026-11-28, under "Kept only on this device").
    match state.private_profile.write_error() {
        Some(why) => small(ui, &humanity_core::i18n::tf("profile.private_not_saved", &[("why", &why)]), theme.danger()),
        None => small(ui, humanity_core::i18n::t("profile.private_where"), theme.text_muted()),
    }
    if !ready {
        let why = if state.profile_public_key.trim().is_empty() { "profile.private_no_identity" } else { "profile.private_locked" };
        small(ui, humanity_core::i18n::t(why), theme.warning());
    }
    match state.private_profile.problem().cloned() {
        Some(Problem::KeptAside(path)) => {
            small(ui, &humanity_core::i18n::tf("profile.private_kept_aside", &[("path", &path.display())]), theme.warning());
        }
        Some(Problem::Unreadable(why)) => small(ui, &humanity_core::i18n::tf("profile.private_unreadable", &[("why", &why)]), theme.danger()),
        None => {}
    }
    ui.add_space(theme.spacing_md);
    ui.add_enabled_ui(ready, |ui| body(ui, theme, state));
    private_profile::save_if_changed(state);
}

fn body_general_hair(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::card_with_header(ui, theme, "General", |ui| {
        field_row(ui, theme, "Height:", &mut state.profile_height);
        field_row(ui, theme, "Weight:", &mut state.profile_weight);
        field_row(ui, theme, "Eye Color:", &mut state.profile_eye_color);
        field_row(ui, theme, "Blood Type:", &mut state.profile_blood_type);
    });

    ui.add_space(theme.spacing_md);

    widgets::card_with_header(ui, theme, "Hair", |ui| {
        field_row(ui, theme, "Color:", &mut state.profile_hair_color);
        field_row(ui, theme, "Length:", &mut state.profile_hair_length);
        field_row(ui, theme, "Style:", &mut state.profile_hair_style);
        field_row(ui, theme, "Texture:", &mut state.profile_hair_texture);
    });
}

fn body_clothing(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::card_with_header(ui, theme, "Clothing Measurements", |ui| {
        field_row(ui, theme, "Neck:", &mut state.profile_neck);
        field_row(ui, theme, "Shoulders:", &mut state.profile_shoulders);
        field_row(ui, theme, "Chest:", &mut state.profile_chest);
        field_row(ui, theme, "Waist:", &mut state.profile_waist);
        field_row(ui, theme, "Hips:", &mut state.profile_hips);
        field_row(ui, theme, "Thighs:", &mut state.profile_thighs);
        field_row(ui, theme, "Inseam:", &mut state.profile_inseam);
        field_row(ui, theme, "Shoe Size:", &mut state.profile_shoe_size);
        field_row(ui, theme, "Shirt Size:", &mut state.profile_shirt_size);
        field_row(ui, theme, "Pants Size:", &mut state.profile_pants_size);
    });
}

fn draw_identity(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.label(RichText::new("Identity").size(theme.font_size_title).color(theme.text_primary()));
    ui.add_space(theme.spacing_md);

    // Who you are to others: your name and your key, both shown to everyone on a server you use.
    // Until 2026-11-28 this card also drew a Display Name box, a Bio box and Pronouns, Location
    // and Website boxes that nothing saved (BUG-427): the name is set in Settings > Account, the
    // bio and the other three are the Network Profile's, saved with the profile on the server.
    widgets::card(ui, theme, |ui| {
        let name = if state.user_name.trim().is_empty() { state.profile_name.clone() } else { state.user_name.clone() };
        widgets::form_row(ui, theme, humanity_core::i18n::t("profile.name_label"), |ui| {
            ui.label(RichText::new(&name).color(theme.text_primary()));
            ui.add_space(theme.spacing_sm);
            if widgets::Button::secondary(humanity_core::i18n::t("profile.change_name")).hint("profile.change_name_hint").show(ui, theme) {
                let account = crate::gui::SettingsCategory::Account;
                state.go_to(crate::gui::history::Place::settings(account), crate::gui::How::From);
            }
        });
        ui.add(egui::Label::new(RichText::new(humanity_core::i18n::t("profile.name_where")).color(theme.text_muted()).size(theme.font_size_small)).wrap());

        ui.add_space(theme.spacing_sm);
        // Public key display
        ui.horizontal(|ui| {
            ui.label(RichText::new("Public Key:").color(theme.text_secondary()));
            let key_display = if state.profile_public_key.is_empty() {
                "No key generated".to_string()
            } else if state.profile_public_key.len() > 16 {
                format!("{}...{}", humanity_core::text::prefix(&state.profile_public_key, 8), humanity_core::text::suffix(&state.profile_public_key, 8))
            } else {
                state.profile_public_key.clone()
            };
            // Monospace: read character by character when verifying an
            // identity against another screen. Matches settings.rs.
            ui.label(RichText::new(&key_display).monospace().color(theme.text_muted()).size(theme.font_size_small));
            if widgets::secondary_button(ui, theme, "Copy") {
                ui.ctx().copy_text(state.profile_public_key.clone());
            }
        });
    });
}

fn draw_private_notes(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.label(RichText::new("Private Notes").size(theme.font_size_title).color(theme.text_primary()));
    ui.add_space(theme.spacing_sm);
    // Kept on this device, encrypted with the identity's key (BUG-427: until 2026-11-28 the line here
    // said "stored locally" while nothing stored them, and every note was gone at the next start).
    private_section(ui, theme, state, |ui, _theme, state| {
        crate::gui::visible_area::add_kept(ui, egui::TextEdit::multiline(&mut state.profile_private_notes)
            .desired_width(ui.available_width().min(600.0))
            .desired_rows(16)
            .hint_text("Write private notes here..."));
    });
}

/// Why the network bio cannot be saved yet, or None: past the server's limit (counted in
/// characters, as the server counts them) it is never cut and never sent (2026-10-24).
pub(crate) fn bio_refusal(bio: &str) -> Option<String> {
    let n = bio.trim().chars().count();
    let max = humanity_protocol::profile_copy::BIO_MAX_CHARS;
    (n > max).then(|| humanity_core::i18n::tf("profile.bio_over_limit", &[("n", &n), ("limit", &max)]))
}

/// Under a Network Profile box: why the server would refuse what it holds (`own_profile::field_problem`),
/// in the danger colour, so the person sees it before and after a save sends the profile without it.
fn problem_line(ui: &mut egui::Ui, theme: &Theme, field: &str, value: &str) {
    if let Some(why) = crate::gui::pages::own_profile::field_problem(field, value) {
        ui.add(egui::Label::new(RichText::new(why).color(theme.danger()).size(theme.font_size_small)).wrap());
    }
}

fn draw_network_profile(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.label(RichText::new("Network Profile").size(theme.font_size_title).color(theme.text_primary()));
    ui.add_space(theme.spacing_sm);
    // Who sees it, in the website's Profile page's words (BUG-239, 2026-11-03): everyone on a server
    // the person uses, and the linked servers' copy while they are listed.
    ui.label(RichText::new(humanity_core::i18n::t("profile.network_seen_by")).color(theme.text_muted()).size(theme.font_size_small));
    ui.add_space(theme.spacing_md);

    widgets::card(ui, theme, |ui| {
        // The one bio (BUG-427, 2026-11-28: the Identity section had a second Bio box that saved
        // nowhere). Public: Save sends it with the profile, and the server asks this app to sign
        // the copy other servers keep (own_profile.rs).
        ui.label(RichText::new(humanity_core::i18n::t("profile.bio_label")).color(theme.text_secondary()));
        // A soft limit (2026-10-24): what is past the server's limit shows in red on dark red with
        // its count, and Save says to shorten it, where char_limit cut a longer paste without a
        // word (widgets/over_limit.rs; the website's Profile page does the same).
        let bio_max = humanity_protocol::profile_copy::BIO_MAX_CHARS;
        let mut bio_layout = widgets::over_limit::layouter(theme, bio_max, false);
        crate::gui::visible_area::add_kept(ui, egui::TextEdit::multiline(&mut state.profile_network_bio)
            .layouter(&mut bio_layout)
            .desired_width(ui.available_width().min(400.0))
            .desired_rows(3)
            .hint_text("Public bio..."));
        let bio_len = state.profile_network_bio.trim().chars().count();
        let (count, count_color) = widgets::over_limit::count(bio_len, bio_max, 40, theme);
        ui.label(RichText::new(count).color(count_color).size(theme.font_size_small));
        ui.add(egui::Label::new(RichText::new(humanity_core::i18n::t("profile.bio_where")).color(theme.text_muted()).size(theme.font_size_small)).wrap());

        problem_line(ui, theme, "bio", &state.profile_network_bio);

        // Pronouns, location and website (moved here from the Identity section on 2026-11-28,
        // BUG-427, where nothing saved them): sent with every save, each with its Friends only
        // box, the website's lock on the same privacy map keys (own_profile.rs `FriendsOnly`).
        ui.add_space(theme.spacing_sm);
        for words in [humanity_core::i18n::t("profile.fields_where"), humanity_core::i18n::t("profile.lock_defaults")] {
            ui.add(egui::Label::new(RichText::new(words).color(theme.text_muted()).size(theme.font_size_small)).wrap());
        }
        // Who a friends-only field is kept for, in the website's words (one key, BUG-239).
        widgets::glossary_words(ui, theme, humanity_core::i18n::t_marked("privacy.kept_for_friends"), theme.font_size_small, theme.text_muted());
        let fields = [
            ("pronouns", "profile.pronouns_label", &mut state.profile_pronouns),
            ("location", "profile.location_label", &mut state.profile_location),
            ("website", "profile.website_label", &mut state.profile_website),
        ];
        for (i, (field, label, value)) in fields.into_iter().enumerate() {
            widgets::form_row(ui, theme, humanity_core::i18n::t(label), |ui| {
                use crate::gui::widgets::Hint;
                crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut *value).desired_width(220.0))
                    .hint("profile.public_field_hint");
                ui.checkbox(&mut state.own_profile.friends_only.0[i], humanity_core::i18n::t("profile.friends_only"))
                    .hint("profile.friends_only_hint");
            });
            problem_line(ui, theme, field, value);
        }

        ui.add_space(theme.spacing_sm);
        field_row(ui, theme, humanity_core::i18n::t("profile.avatar_label"), &mut state.profile_network_avatar);
        problem_line(ui, theme, "avatar", &state.profile_network_avatar);

        // Member-directory choice (audit 2026-06-12; opt-in since BUG-241, 2026-11-03: unticked
        // until the person ticks it). On sends profile privacy directory:"listed", the only word
        // that lists you in this server's public member directory; off sends
        // directory:"unlisted", so the relay leaves you out of /api/members (you stay a full
        // member, just unlisted),
        // and the copy of your profile other servers keep is withdrawn: the server asks
        // this app to sign a blank copy that replaces it on every linked server (BUG-191,
        // own_profile.rs `take_own_copy`).
        // The words are Settings > Privacy's for the same switch (one source, BUG-235's fix,
        // 2026-11-03). This line used to say "left out of this server's member list", and the
        // chat's people list still names an unlisted person (storage/pins.rs
        // `list_all_users_with_keys` reads no privacy map): only the member directory leaves
        // them out.
        ui.add_space(theme.spacing_sm);
        {
            use crate::gui::widgets::Hint;
            ui.checkbox(&mut state.profile_directory_listed, humanity_core::i18n::t("privacy.directory_label"))
                .hint("privacy.directory_hint");
        }
        widgets::glossary_words(
            ui,
            theme,
            humanity_core::i18n::t_marked("privacy.directory_does"),
            theme.font_size_small,
            theme.text_muted(),
        );

        // Online status
        ui.add_space(theme.spacing_sm);
        let status_color = if state.server_connected { theme.success() } else { theme.text_muted() };
        let status_text = if state.server_connected { "Online" } else { "Offline" };
        ui.horizontal(|ui| {
            ui.label(RichText::new("Status:").color(theme.text_secondary()));
            let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
            ui.painter().circle_filled(dot_rect.center(), 5.0, status_color);
            ui.label(RichText::new(status_text).color(status_color));
        });

        // Save to server. Sends a `profile_update` over the chat WS (same shape the web
        // client sends + the relay's RelayMessage::ProfileUpdate). Gated on being
        // connected. This page edits the bio, pronouns, location, website, picture, who sees
        // the three, and the directory choice; the server saves a profile update whole, so the
        // rest (links, banner) goes as the server holds it (own_profile.rs, BUG-194: it used to
        // be sent empty). A field the server would refuse goes as the server holds it too, and
        // the note says so (`checked_mine`), so it never takes the rest of the save down with it.
        ui.add_space(theme.spacing_md);
        ui.horizontal(|ui| {
            let can_save = state.server_connected && state.ws_client.is_some();
            let saved = can_save && widgets::Button::primary("Save to server").show(ui, theme);
            // A bio past the limit is never cut and never sent: the page says why.
            let saved = match (saved, bio_refusal(&state.profile_network_bio)) {
                (true, Some(why)) => {
                    state.profile_network_saved_note = why;
                    false
                }
                (saved, _) => saved,
            };
            if !can_save {
                ui.label(
                    RichText::new("Connect to a server to save")
                        .color(theme.text_muted())
                        .size(theme.font_size_small),
                );
            }
            // The whole profile goes once this server's own copy is here and its limit of one
            // update per 30 seconds allows (own_profile.rs `pump`, which also holds Step F's
            // recovery-phrase guard: holding the phrase, nothing leaves and the text stays).
            if saved {
                crate::gui::pages::own_profile::want_save(state);
                state.profile_network_saved_note = if crate::gui::pages::own_profile::current_copy(state).is_some() {
                    "Saving to the server...".to_string()
                } else {
                    "Getting your profile from this server first...".to_string()
                };
            }
        });
        draw_save_note(ui, theme, state);
    });
}

/// The last profile save's note ("Saving...", "Saved", what it went without, or that the server
/// turned it down), on the Profile page and on the Privacy page beside the directory switch: a
/// save asked for on either page says how it went where it was asked for (2026-11-28, the review
/// of BUG-427: a refused save showed on the Profile page only). Warning-coloured when the save
/// went without a field or was turned down.
pub(crate) fn draw_save_note(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    let note = &state.profile_network_saved_note;
    if note.is_empty() {
        return;
    }
    let trouble = !state.own_profile.left_out.is_empty() || note.starts_with("Not saved");
    let colour = if trouble { theme.warning() } else { theme.success() };
    ui.add(egui::Label::new(RichText::new(note).color(colour).size(theme.font_size_small)).wrap());
}

fn draw_interests(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.label(RichText::new("Interests").size(theme.font_size_title).color(theme.text_primary()));
    ui.add_space(theme.spacing_sm);
    // Kept on this device only, encrypted, as the website keeps its interests on the device
    // (BUG-427, 2026-11-28: until then the tags lived in memory only).
    private_section(ui, theme, state, interests_card);
}

fn interests_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::card(ui, theme, |ui| {
        widgets::form_row(ui, theme, "New interest", |ui| {
            crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut state.profile_interest_input)
                .desired_width(200.0)
                .hint_text("Add interest..."));
            ui.add_space(theme.spacing_sm);
            if widgets::Button::primary("Add").show(ui, theme)
                && !state.profile_interest_input.trim().is_empty()
            {
                let interest = state.profile_interest_input.trim().to_string();
                if !state.profile_interests.contains(&interest) {
                    state.profile_interests.push(interest);
                }
                state.profile_interest_input.clear();
            }
        });

        ui.add_space(theme.spacing_sm);

        // Display interests as tags
        let mut to_remove = None;
        ui.horizontal_wrapped(|ui| {
            for (i, interest) in state.profile_interests.iter().enumerate() {
                let tag = egui::Frame::NONE
                    .fill(theme.bg_card())
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Vec2::new(8.0, 4.0))
                    .stroke(Stroke::new(1.0_f32, theme.border()));
                tag.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.label(RichText::new(interest).color(theme.text_primary()).size(theme.font_size_small));
                        if crate::gui::widgets::touch::small_button(ui, "x").clicked() {
                            to_remove = Some(i);
                        }
                    });
                });
            }
        });
        if let Some(idx) = to_remove {
            state.profile_interests.remove(idx);
        }
    });
}

fn draw_skills(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.label(RichText::new(humanity_core::i18n::t("skills_page.title")).size(theme.font_size_title).color(theme.text_primary()));
    ui.add_space(theme.spacing_md);

    // The skill sheet (skills rung 1, 2026-11-14): every skill of the base set by family, its
    // named stage in words, its "I can" list and the bar to the next stage (pages/profile_skills.rs).
    let mut open_guide = None;
    widgets::card(ui, theme, |ui| open_guide = super::profile_skills::draw(ui, theme, state));
    // A skill's "Open the guide" (skills rung 2): the Library, on the guide for that stage.
    if let Some(slug) = open_guide {
        if !super::library::show_doc(state, &slug) {
            log::warn!("Skills: the Library has no {slug:?} document; opening the Library as it is");
        }
        state.go(crate::gui::GuiPage::Library, crate::gui::How::From);
    }

    // ── Abilities (v0.753, ladder rung 8) ── the activation layer: castable
    // actions with an energy cost and a cooldown, gated by skills you level
    // by doing. Healing abilities cast on yourself; offensive ones (since
    // v0.760) cast at a creature you face within range, and say so when
    // there is none (crates/humanity-systems/src/abilities.rs, `cast`).
    ui.add_space(theme.spacing_md);
    ui.label(RichText::new("Abilities").size(theme.font_size_title).color(theme.text_primary()));
    ui.add_space(theme.spacing_xs);
    if !state.ability_status.is_empty() {
        ui.label(
            RichText::new(&state.ability_status)
                .color(theme.text_secondary())
                .size(theme.font_size_small),
        );
        ui.add_space(theme.spacing_xs);
    }
    widgets::card(ui, theme, |ui| {
        if state.abilities.is_empty() {
            ui.label(
                RichText::new("Enter the world to see your abilities.")
                    .size(theme.font_size_body)
                    .color(theme.text_muted()),
            );
        } else {
            let mut cast_id: Option<String> = None;
            egui::Grid::new("abilities_grid")
                .num_columns(4)
                .spacing([16.0, theme.row_gap])
                .show(ui, |ui| {
                    for ab in state.abilities.iter() {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(&ab.name)
                                    .color(theme.text_primary())
                                    .size(theme.font_size_body),
                            )
                            .on_hover_text(&ab.description);
                            ui.label(
                                RichText::new(format!("{} | {}", ab.school, ab.flavor))
                                    .color(theme.text_muted())
                                    .size(theme.font_size_small),
                            );
                        });
                        let effect = if ab.heals > 0.0 {
                            format!("heals {:.0}", ab.heals)
                        } else {
                            String::new()
                        };
                        ui.label(
                            RichText::new(effect)
                                .color(theme.text_secondary())
                                .size(theme.font_size_small),
                        );
                        ui.label(
                            RichText::new(format!("{:.0} energy", ab.cost))
                                .color(theme.text_muted())
                                .size(theme.font_size_small),
                        );
                        if !ab.castable_now {
                            ui.label(
                                RichText::new(&ab.locked_reason)
                                    .color(theme.text_muted())
                                    .size(theme.font_size_small),
                            );
                        } else if ab.cooldown_remaining > 0.0 {
                            ui.label(
                                RichText::new(format!("recharging {:.0}s", ab.cooldown_remaining.max(1.0)))
                                    .color(theme.text_muted())
                                    .size(theme.font_size_small),
                            );
                        } else if widgets::Button::secondary("Cast").show(ui, theme) {
                            cast_id = Some(ab.id.clone());
                        }
                        ui.end_row();
                    }
                });
            if let Some(id) = cast_id {
                // Panel casts carry no world target (pages hide the
                // crosshair); offensive rows say "face a creature".
                state.pending_cast = Some((id, None));
            }
        }
    });

    // Dev: every skill to Master (testing affordance; there is no top level since skills rung 1 — unlocks every #8b skill-gated
    // recipe in one click, mirroring "Dev: stock materials" for inventory).
    // Dev play mode + the dev-cheats toggle, both required (task #50 gate).
    if state.dev_cheats_active(theme) {
        ui.add_space(theme.spacing_sm);
        if widgets::Button::secondary(humanity_core::i18n::t("skills_page.dev_master")).hint("skills_page.dev_master_hint").show(ui, theme) {
            state.pending_dev_max_skills = true;
        }
    }
}

// v0.415.0: draw_quests moved to pages/quests.rs (draw_game_quests) — the
// top-level Quests page is the single quest surface (game quests + chains).

fn draw_social_links(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.label(RichText::new("Social Links").size(theme.font_size_title).color(theme.text_primary()));
    ui.add_space(theme.spacing_md);

    widgets::card(ui, theme, |ui| {
        widgets::form_row(ui, theme, "Platform", |ui| {
            crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut state.profile_social_platform)
                .desired_width(120.0)
                .hint_text("e.g. Mastodon"));
        });
        widgets::form_row(ui, theme, "URL", |ui| {
            crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut state.profile_social_url)
                .desired_width(220.0)
                .hint_text("https://..."));
            ui.add_space(theme.spacing_sm);
            if widgets::Button::primary("Add").show(ui, theme)
                && !state.profile_social_platform.trim().is_empty()
                && !state.profile_social_url.trim().is_empty()
            {
                state.profile_social_links.push((
                    state.profile_social_platform.trim().to_string(),
                    state.profile_social_url.trim().to_string(),
                ));
                state.profile_social_platform.clear();
                state.profile_social_url.clear();
            }
        });

        ui.add_space(theme.spacing_sm);

        // Display existing links
        let mut to_remove = None;
        for (i, (platform, url)) in state.profile_social_links.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{}:", platform)).color(theme.text_secondary()).strong());
                ui.label(RichText::new(url).color(theme.accent()).size(theme.font_size_small));
                if crate::gui::widgets::touch::small_button(ui, "Remove").clicked() {
                    to_remove = Some(i);
                }
            });
        }
        if let Some(idx) = to_remove {
            state.profile_social_links.remove(idx);
        }

        if state.profile_social_links.is_empty() {
            ui.label(RichText::new("No social links added yet.").color(theme.text_muted()));
        }
    });
}

fn draw_streaming(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.label(RichText::new("Streaming").size(theme.font_size_title).color(theme.text_primary()));
    ui.add_space(theme.spacing_md);

    widgets::card(ui, theme, |ui| {
        field_row(ui, theme, "Streaming URL:", &mut state.profile_streaming_url);

        ui.add_space(theme.spacing_sm);
        widgets::toggle(ui, theme, "Live Status", &mut state.profile_streaming_live);

        if state.profile_streaming_live {
            ui.add_space(theme.spacing_xs);
            ui.horizontal(|ui| {
                let live_color = theme.danger();
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 5.0, live_color);
                ui.label(RichText::new("LIVE").color(live_color).strong());
            });
        }
    });
}

#[cfg(test)]
mod tests {
    /// A bio past the server's limit is refused with the reason, counted in characters (an emoji
    /// is one), and one at the limit is saved (2026-10-24, the soft limit that replaced char_limit).
    #[test]
    fn a_bio_past_the_limit_is_refused_with_why_and_one_at_it_saves() {
        let max = humanity_protocol::profile_copy::BIO_MAX_CHARS;
        let at_limit: String = "\u{1F600}".repeat(max);
        assert_eq!(super::bio_refusal(&at_limit), None, "{max} emoji are {max} characters");
        let why = super::bio_refusal(&format!("{at_limit}x")).expect("one past the limit is refused");
        assert!(why.contains(&(max + 1).to_string()) && why.contains(&max.to_string()), "{why}");
        assert_eq!(super::bio_refusal(&format!("  {at_limit}  ")), None, "the spaces round it are not counted");
    }
}

#[cfg(test)]
#[path = "profile_tests.rs"]
mod section_tests;
