//! The Report dialog (step D of docs/design/blocking-and-safe-mode.md, section 10e, 2026-10-09)
//! and the buttons that open it: Report in a message's menu (chat.rs, beside Block), in the DM
//! conversation header, on a person's profile (the member list opens it), and in a member row's
//! right-click menu. Opening, sending and the relay's answers are src/engine/report.rs; the
//! signed report and the evidence picker's choice are src/net/report.rs.
//!
//! The dialog: the reasons from `data/safety/report_reasons.json` with the chosen one's help text,
//! the evidence (a DM report's list of that person's messages to tick; a post or group message
//! as it is; none for a person's profile), an optional note, and "Also block them", ticked by
//! default for a DM report. Nothing in it is a setting: it starts fresh each time it opens, except
//! the country of the help outside this server.
//!
//! Help outside this server (10e-ii, 2026-10-10): for the two danger reasons, a block under the
//! reason's help with the emergency number and the official place to report a child being
//! exploited online, for a country picked in the block (rules and words: src/net/outside_help.rs).
//! The pick is kept on this device for the next dialog and never sent.
//!
//! A report about a group message (10j, 2026-10-10): "Send this report to", with "The group's
//! creator" (the default), "This server's admins" and "Both", or only the admins with the sentence
//! saying why (I created the group; they did; who created it could not be found out). While the
//! creator is being found the section says so and Send waits. The first line, the line under the
//! group message and the note's label follow the choice, in the web's words
//! (net/group_report.rs); choosing the creator says "The group's creator will see that you sent
//! this." before anything is sent.
//!
//! Takes `use super::*` like the page's other children.

use super::*;
use crate::net::group_report::{self as gr, Dest, GroupTarget};
use crate::net::outside_help;
use crate::net::report::{files_not_included, ReportContext, MAX_EVIDENCE_ITEMS, MAX_NOTE_CHARS, REASONS_FILE};
use humanity_core::i18n::{t, tf, tn};

/// What a Report button says when hovered, by key (rows.rs's message menu reads it too).
pub(crate) const REPORT_HINT: &str = "chat.report_dialog.report_hint";

/// The DM conversation header's Report button.
pub(super) fn draw_dm_header_report(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, peer: &str) {
    if peer.is_empty() || peer == state.profile.profile_public_key {
        return;
    }
    if widgets::Button::ghost(t("chat.report")).hint(REPORT_HINT).show(ui, theme) {
        crate::engine::report::open_for_dm(state, peer, None);
    }
}

/// A person's profile (opened from the member list, a message or a mention): Report. The
/// profile closes, so only one dialog is on screen.
pub(super) fn draw_profile_report(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, key: &str) {
    if key.is_empty() || key == state.profile.profile_public_key {
        return;
    }
    ui.add_space(theme.spacing_sm);
    if widgets::Button::secondary(t("chat.report")).full_width().hint(REPORT_HINT).show(ui, theme) {
        state.chat.chat_user_modal_open = false;
        crate::engine::report::open_for_person(state, key);
    }
}

/// The Report entry of a member row's right-click menu.
pub(super) fn member_menu(ui: &mut egui::Ui, state: &mut GuiState, key: &str) {
    if key.is_empty() || key == state.profile.profile_public_key {
        return;
    }
    if ui.button(t("chat.report")).hint(REPORT_HINT).clicked() {
        crate::engine::report::open_for_person(state, key);
    }
}

/// At most `max` characters of `text` on one line, with "..." when cut.
fn one_line(text: &str, max: usize) -> String {
    let flat = text.replace(['\n', '\r'], " ");
    if flat.chars().count() <= max {
        return flat;
    }
    format!("{}...", flat.chars().take(max).collect::<String>())
}

/// The Report dialog, while one is open (the chat page draws it every frame, and the world one about somebody met there).
pub(crate) fn draw_report_dialog(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let Some(mut d) = state.chat.reports.dialog.take() else { return };
    let reasons = state.chat.reports.reasons.clone();
    let outside = state.chat.reports.outside_help.as_ref();
    let mut open = true;
    let mut send = false;
    let mut cancel = false;
    let mut picked = false;
    let name = if d.target_name.is_empty() { d.target.chars().take(8).collect() } else { d.target_name.clone() };
    let me = state.profile.profile_public_key.clone();

    // The two danger reasons add the help outside this server (10e-ii), which can make the dialog
    // taller than a small window, so the whole dialog scrolls (`dialog_scrolling`) and Send is
    // reached by scrolling. An inner ScrollArea was tried first and hid everything after it,
    // Send included, because a window does not grow to fit one (seen in the snapshot, 2026-10-10).
    widgets::dialog_scrolling(ctx, theme, "report_dialog", t("chat.report"), &mut open, |ui| {
        ui.set_min_width(440.0);
        ui.set_max_width(520.0);
        ui.vertical(|ui| {
            crate::gui::widgets::emoji::label(ui, RichText::new(tf("chat.report_dialog.title", &[("name", &name)])).size(theme.font_size_heading).color(theme.text_primary()).strong());
            // Who reads it: the admins (step D's line), or for a group message the group's
            // creator too, as chosen under "Send this report to" (10j).
            let lead = gr::lead_line(destination(&d, &me), &name).unwrap_or_else(|| {
                tf("chat.report_dialog.lead", &[("name", &name)])
            });
            widgets::body_hint(ui, theme, &lead);
            if let Some(g) = d.group.as_mut() {
                draw_send_to(ui, theme, g, &me, &d.target);
            }
            ui.add_space(theme.spacing_sm);

            // ── Reason ──
            widgets::subsection_label(ui, theme, t("chat.report_dialog.what_happening"));
            if reasons.is_empty() {
                ui.label(
                    RichText::new(tf("chat.report_dialog.no_reasons", &[("file", &REASONS_FILE)]))
                    .size(theme.font_size_small)
                    .color(theme.warning()),
                );
            }
            for r in &reasons {
                ui.radio_value(&mut d.reason, r.id.clone(), RichText::new(&r.label).color(theme.text_primary()))
                    .hint("chat.report_dialog.reason_hint");
            }
            if let Some(help) = reasons.iter().find(|r| r.id == d.reason).map(|r| r.help.as_str()).filter(|h| !h.is_empty()) {
                ui.add_space(theme.spacing_xs);
                widgets::alert(ui, theme, widgets::AlertKind::Info, help);
            }
            // Under that help, for the two danger reasons only (10e-ii).
            if let Some(view) = outside.and_then(|help| outside_help::view(help, &d.reason, &d.country)) {
                ui.add_space(theme.spacing_xs);
                picked |= draw_outside_help(ui, theme, &view, &mut d.country);
            }
            ui.add_space(theme.spacing_sm);

            // ── Evidence ──
            match d.context {
                Some(ReportContext::Dm) => draw_dm_picker(ui, theme, &mut d.candidates),
                Some(ReportContext::Post) => {
                    widgets::subsection_label(ui, theme, t("chat.report_dialog.the_post"));
                    widgets::card(ui, theme, |ui| {
                        ui.label(RichText::new(one_line(&d.fixed_text, 300)).color(theme.text_secondary()));
                    });
                    widgets::body_hint(ui, theme, t("chat.report_dialog.post_evidence"));
                }
                Some(ReportContext::Media) => {
                    widgets::subsection_label(ui, theme, t("chat.report_dialog.the_item"));
                    widgets::card(ui, theme, |ui| {
                        ui.label(RichText::new(one_line(&d.fixed_text, 300)).color(theme.text_secondary()));
                    });
                    widgets::body_hint(ui, theme, t("chat.report_dialog.media_evidence"));
                }
                Some(ReportContext::Group) if d.fixed.is_none() => {
                    widgets::subsection_label(ui, theme, t("chat.report_dialog.the_message"));
                    widgets::body_hint(ui, theme, &tf("chat.report_dialog.goes_without", &[("files", &files_not_included())]));
                }
                Some(ReportContext::Group) => {
                    widgets::subsection_label(ui, theme, t("chat.report_dialog.the_message"));
                    widgets::card(ui, theme, |ui| {
                        ui.label(RichText::new(one_line(&d.fixed_text, 300)).color(theme.text_secondary()));
                    });
                    // The admins cannot check a group's words (step D); the creator can (10j).
                    let dest = destination(&d, &me);
                    if dest.is_none_or(Dest::to_admins) {
                        widgets::body_hint(ui, theme, t("chat.report_dialog.group_not_proven"));
                    }
                    if dest.is_some_and(Dest::to_creator) {
                        widgets::body_hint(ui, theme, gr::creator_checks());
                    }
                }
                Some(ReportContext::World) => widgets::body_hint(ui, theme, t("chat.report_dialog.met_in_world")),
                _ => widgets::body_hint(ui, theme, t("chat.report_dialog.no_messages_attached")),
            }
            ui.add_space(theme.spacing_sm);

            // ── Note ── (addressed to whoever reads it, 10j)
            let note_label = match destination(&d, &me) {
                Some(Dest::Creator) => t("chat.report_dialog.note_creator"),
                Some(Dest::Both) => t("chat.report_dialog.note_both"),
                _ => t("chat.report_dialog.note_admins"),
            };
            widgets::subsection_label(ui, theme, note_label);
            widgets::emoji::text_box::show(
                egui::TextEdit::multiline(&mut d.note)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY)
                    .char_limit(MAX_NOTE_CHARS)
                    .hint_text(t("chat.report_dialog.note_placeholder"))
                    .layouter(&mut widgets::emoji::text_box::lines),
                ui,
            )
            .response
            .response
            .hint("chat.report_dialog.note_hint");
            ui.add_space(theme.spacing_sm);

            // ── Also block them ──
            ui.checkbox(&mut d.also_block, RichText::new(t("chat.report_dialog.also_block")).color(theme.text_primary()))
                .hint(super::blocking::BLOCK_HINT);
            widgets::body_hint(ui, theme, t("chat.report_dialog.also_block_body"));
        });

        if !d.problem.is_empty() {
            ui.add_space(theme.spacing_xs);
            ui.label(RichText::new(&d.problem).size(theme.font_size_small).color(theme.warning()));
        }
        ui.add_space(theme.spacing_md);
        ui.horizontal(|ui| {
            // A group message's report waits while its creator is being found (10j).
            let finding = d.group.as_ref().is_some_and(|g| g.finding);
            let ready = !reasons.is_empty() && !d.reason.is_empty() && !finding;
            // While the creator is being found, its line (net/group_report.rs) says why Send waits.
            let send_button = widgets::Button::danger(t("chat.report_dialog.send")).disabled(!ready);
            let send_button = if finding {
                send_button.tooltip(gr::finding_creator())
            } else if ready {
                send_button.hint(REPORT_HINT)
            } else {
                send_button.hint("chat.report_dialog.choose_first_hint")
            };
            if send_button.show(ui, theme) {
                send = true;
            }
            if widgets::Button::secondary(t("common.cancel")).hint("chat.report_dialog.cancel_hint").show(ui, theme) {
                cancel = true;
            }
        });
    });

    if picked {
        remember_country(state, &d.country);
    }
    if send {
        state.chat.reports.dialog = Some(d);
        crate::engine::report::send(state); // closes the dialog when it went, says why when not
    } else if open && !cancel {
        state.chat.reports.dialog = Some(d);
    }
}

/// Where the open report goes now: None while a group's creator is being found, and for any
/// report that is not about a group message (both read as the admins, step D's only way).
fn destination(d: &crate::net::report::ReportDialog, me: &str) -> Option<Dest> {
    d.group.as_ref().and_then(|g| g.destination(me, &d.target))
}

/// "Send this report to" (10j): the destinations offered, with the creator ticked by default; or,
/// when only the admins remain, why; and before anything goes to the creator, that they will see
/// who sent it. While the creator is being found it says so (the answer arrives off the frame,
/// engine/group_report.rs `pump`, so the dialog repaints until then).
fn draw_send_to(ui: &mut egui::Ui, theme: &Theme, g: &mut GroupTarget, me: &str, target: &str) {
    ui.add_space(theme.spacing_sm);
    widgets::subsection_label(ui, theme, gr::send_to());
    let c = g.choices(me, target);
    if c.finding {
        widgets::body_hint(ui, theme, gr::finding_creator());
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        return;
    }
    let mut pick = g.destination(me, target);
    for dest in &c.choices {
        ui.radio_value(&mut pick, Some(*dest), RichText::new(dest.label()).color(theme.text_primary()))
            .hint("chat.report_dialog.send_to_hint");
    }
    if pick != g.destination(me, target) {
        g.send_to = pick;
    }
    if let Some(line) = c.line {
        widgets::body_hint(ui, theme, line);
    }
    if pick.is_some_and(Dest::to_creator) {
        ui.add_space(theme.spacing_xs);
        widgets::alert(ui, theme, widgets::AlertKind::Info, gr::creator_sees());
    }
}

/// Keep the country picked in the outside help block for the next dialog (10e-ii): in AppConfig,
/// written through `settings_dirty` like every other local setting. It stays on this device and
/// is never part of a report.
fn remember_country(state: &mut GuiState, code: &str) {
    state.prefs.settings.outside_help_country = code.to_string();
    state.prefs.settings_dirty = true;
}

/// Help outside this server (10e-ii), under a danger reason's help: the country picker, then for
/// the chosen entry the emergency number (large), its other numbers, the child report line
/// (smaller for someone in danger), its note, and the date the numbers were checked, in the web
/// dialog's order so both apps read the same. True when another country was picked.
fn draw_outside_help(ui: &mut egui::Ui, theme: &Theme, v: &outside_help::HelpView, country: &mut String) -> bool {
    let before = country.clone();
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(outside_help::title()).size(theme.font_size_body).color(theme.text_primary()).strong());
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("chat.report_dialog.country")).color(theme.text_secondary()));
            egui::ComboBox::from_id_salt("report_outside_help_country").selected_text(v.name.as_str()).show_ui(ui, |ui| {
                for (code, name) in &v.choices {
                    ui.selectable_value(country, code.clone(), name.as_str()).hint("chat.report_dialog.country_pick_hint");
                }
            })
            .response
            .hint("chat.report_dialog.country_hint");
        });
        ui.add_space(theme.spacing_xs);
        // The number is what someone in danger needs first, so it is the largest line; Another
        // country's sentence stands in its place at body size.
        let size = if v.emergency.is_some() { theme.font_size_heading } else { theme.font_size_body };
        ui.label(RichText::new(v.emergency_line()).size(size).color(theme.text_primary()).strong());
        for also in &v.also {
            ui.label(RichText::new(also.line()).color(theme.text_primary()));
        }
        if let Some(child) = &v.child {
            ui.add_space(theme.spacing_xs);
            let size = if v.child_small { theme.font_size_small } else { theme.font_size_body };
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(outside_help::child_lead()).size(size).color(theme.text_secondary()));
                let text = RichText::new(child.name.as_str()).size(size).color(theme.accent());
                // Opens in the browser. On hover: the INHOPE directory's own name when it stands
                // in for a country's body, otherwise the address, so the person sees where it goes.
                ui.add(egui::Hyperlink::from_label_and_url(text, child.url.as_str()).open_in_new_tab(true))
                    .on_hover_text(child.hover.as_deref().unwrap_or(child.url.as_str()));
            });
        }
        if !v.note.is_empty() {
            widgets::body_hint(ui, theme, &v.note);
        }
        if !v.date_line.is_empty() {
            widgets::body_hint(ui, theme, &v.date_line);
        }
    });
    *country != before
}

/// A DM report's evidence: that person's messages to us, newest first, to tick.
fn draw_dm_picker(ui: &mut egui::Ui, theme: &Theme, candidates: &mut [crate::net::report::DmCandidate]) {
    widgets::subsection_label(ui, theme, t("chat.report_dialog.messages_to_include"));
    widgets::body_hint(ui, theme, &tf("chat.report_dialog.tick_messages", &[("max", &MAX_EVIDENCE_ITEMS)]));
    widgets::body_hint(ui, theme, files_not_included());
    if candidates.is_empty() {
        widgets::body_hint(ui, theme, t("chat.report_dialog.no_candidates"));
        return;
    }
    let ticked = candidates.iter().filter(|c| c.ticked).count();
    egui::ScrollArea::vertical().id_salt("report_dm_picker").max_height(200.0).auto_shrink([false, true]).show(ui, |ui| {
        for c in candidates.iter_mut() {
            let text = one_line(&crate::engine::dm::dm_preview_text(&c.text), 120);
            let when = crate::gui::pages::game_admin::format_ban_date(c.ts as i64);
            let full = !c.ticked && ticked >= MAX_EVIDENCE_ITEMS;
            ui.horizontal(|ui| {
                ui.add_enabled(!full, egui::Checkbox::new(&mut c.ticked, RichText::new(text).color(theme.text_primary())))
                    .hint(if full { "chat.report_dialog.tick_full_hint" } else { "chat.report_dialog.tick_hint" });
                ui.label(RichText::new(when).size(theme.font_size_small).color(theme.text_muted()));
            });
        }
    });
    ui.label(RichText::new(tn("chat.report_dialog.ticked", ticked as i64, &[])).size(theme.font_size_small).color(theme.text_muted()));
}
