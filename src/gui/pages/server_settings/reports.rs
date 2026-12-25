//! Server Settings > Moderator > Reports (step D of docs/design/blocking-and-safe-mode.md,
//! section 10e, 2026-10-09): the reports members sent this server, for its admins and
//! moderators, in two lists (Open and Decided). Each report shows its reason, where it came
//! from, who was reported, the note, and every piece of evidence with what the server could
//! prove about it: "Signature checked: sent by <name> to the reporter" on a direct message whose
//! signature the relay checked against the reported person's key, and "Not proven" on the rest.
//! An open report has the decision buttons, carried out by the relay through its moderation path
//! (so a moderator still cannot act on an admin, and Ban stays admin-only).
//!
//! The reporter is named only to admins; the relay sends moderators "a member" (10e), and the
//! person reported is never told. This replaced the old "View reports" button, which typed
//! `/reports` into the chat; the slash commands still work.
//!
//! The page asks the server for the list (`reports_list`) the first time it is drawn on a
//! socket, on switching lists, on Refresh and after each decision. Nothing here is a setting.

use egui::RichText;

use crate::gui::theme::Theme;
use crate::gui::widgets::Hint as _;
use crate::gui::{widgets, GuiState};
use crate::net::report::{self, Decision, ListedEvidence, ListedReport};
use humanity_core::i18n::{t, t_marked, tf};

/// Where a report came from, in words.
fn context_words(context: &str) -> &str {
    match context {
        "dm" => t("server_settings.reports.context_dm"),
        "post" => t("server_settings.reports.context_post"),
        "group" => t("server_settings.reports.context_group"),
        "profile" => t("server_settings.reports.context_profile"),
        "media" => t("server_settings.reports.context_media"),
        "world" => t("server_settings.reports.context_world"),
        // A context this app does not know yet: the relay's own word for it.
        other => other,
    }
}

/// A key's name as this page can know it: the name the server sent, else the member list's,
/// else the start of the key.
fn name_for(state: &GuiState, key: &str, sent: &str) -> String {
    if !sent.trim().is_empty() {
        return sent.to_string();
    }
    if key.is_empty() {
        return t("server_settings.reports.someone").to_string();
    }
    crate::engine::dm::dm_display_name(state, key)
}

/// The section, inside the Moderator band. `is_admin` decides only which buttons are shown (Ban
/// is admin-only on the relay); the relay decides what each viewer is sent.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, is_admin: bool) {
    widgets::subsection_label(ui, theme, t("server_settings.reports.title"));
    widgets::glossary_words(ui, theme, t_marked("server_settings.reports.intro"), theme.font_size_small, theme.text_muted());
    ui.add_space(theme.spacing_xs);
    widgets::alert(ui, theme, widgets::AlertKind::Info, report::checked_does_not_prove());
    ui.add_space(theme.spacing_sm);

    if state.chat.reports.reasons.is_empty() && state.chat.reports.reasons_error.is_none() {
        crate::engine::report::ensure_reasons(state); // for the reasons' labels
    }
    if !state.chat.reports.requested {
        crate::engine::report::request_list(state);
    }

    ui.horizontal(|ui| {
        let tabs = [
            (t("server_settings.reports.tab_open"), "server_settings.reports.tab_open_hint", false),
            (t("server_settings.reports.tab_decided"), "server_settings.reports.tab_decided_hint", true),
        ];
        for (label, hint, decided) in tabs {
            if widgets::Button::secondary(label).active(state.chat.reports.show_decided == decided).hint(hint).show(ui, theme)
                && state.chat.reports.show_decided != decided
            {
                state.chat.reports.show_decided = decided;
                crate::engine::report::request_list(state);
            }
        }
        ui.add_space(theme.spacing_sm);
        if widgets::Button::secondary(t("common.refresh")).hint("server_settings.reports.refresh_hint").show(ui, theme) {
            crate::engine::report::request_list(state);
        }
        if !state.chat.reports.status.is_empty() {
            ui.label(RichText::new(&state.chat.reports.status).size(theme.font_size_small).color(theme.text_muted()));
        }
    });
    ui.add_space(theme.spacing_sm);

    // The list the server last sent is shown only under the tab it answers.
    let list: Vec<ListedReport> = if state.chat.reports.list_is_decided == state.chat.reports.show_decided {
        state.chat.reports.list.clone()
    } else {
        Vec::new()
    };
    if list.is_empty() {
        let none = if state.chat.reports.show_decided { t("server_settings.reports.no_decided") } else { t("server_settings.reports.no_open") };
        widgets::body_hint(ui, theme, none);
        return;
    }
    let mut decided: Option<(serde_json::Value, Decision, String)> = None;
    for r in &list {
        widgets::card(ui, theme, |ui| {
            ui.set_min_width(ui.available_width());
            if let Some(d) = draw_report(ui, theme, state, r, is_admin) {
                decided = Some(d);
            }
        });
        ui.add_space(theme.spacing_sm);
    }
    if let Some((id, decision, note)) = decided {
        let key = match &id {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        state.chat.reports.decide_notes.remove(&key);
        crate::engine::report::decide(state, &id, decision, &note);
    }
}

/// One report. Returns a decision when one of its buttons was pressed.
fn draw_report(
    ui: &mut egui::Ui,
    theme: &Theme,
    state: &mut GuiState,
    r: &ListedReport,
    is_admin: bool,
) -> Option<(serde_json::Value, Decision, String)> {
    // The relay's label, else this app's copy of the reasons, else the id itself.
    let reason = if !r.reason_label.is_empty() {
        r.reason_label.clone()
    } else {
        state.chat.reports.reasons.iter().find(|x| x.id == r.reason).map(|x| x.label.clone()).unwrap_or_else(|| r.reason.clone())
    };
    let when = crate::gui::pages::game_admin::format_ban_date(report::as_millis(r.created_at) as i64);
    ui.label(RichText::new(&reason).size(theme.font_size_body).color(theme.text_primary()).strong());
    ui.label(
        RichText::new(tf("server_settings.reports.report_line", &[("context", &context_words(&r.context)), ("id", &r.id_text()), ("when", &when)]))
            .size(theme.font_size_small)
            .color(theme.text_muted()),
    );
    let target_name = name_for(state, &r.target, &r.target_name);
    let short: String = r.target.chars().take(16).collect();
    ui.label(RichText::new(tf("server_settings.reports.reported", &[("name", &target_name), ("key", &short)])).color(theme.text_secondary()));
    // The relay names the reporter: their name or "an erased account" to an admin, always "a
    // member" to a moderator.
    let reporter = if !r.reporter_name.is_empty() {
        r.reporter_name.clone()
    } else if !r.reporter.is_empty() {
        name_for(state, &r.reporter, "")
    } else {
        t("server_settings.reports.a_member").to_string()
    };
    ui.label(RichText::new(tf("server_settings.reports.reported_by", &[("name", &reporter)])).color(theme.text_secondary()));
    if !r.note.trim().is_empty() {
        ui.label(RichText::new(tf("server_settings.reports.their_note", &[("note", &r.note)])).color(theme.text_secondary()));
    }

    ui.add_space(theme.spacing_xs);
    if r.evidence.is_empty() {
        widgets::body_hint(ui, theme, t("server_settings.reports.no_messages"));
    }
    let mut open_media = None;
    for e in &r.evidence {
        if let Some(id) = draw_evidence(ui, theme, state, r, e, &target_name) {
            open_media = Some(id);
        }
    }
    if let Some(id) = open_media {
        crate::gui::pages::files::open_item_by_number(state, id);
    }

    if r.is_decided() {
        ui.add_space(theme.spacing_xs);
        // Each shape a whole sentence, so a translation can order its parts freely.
        let decision = Decision::label_of(&r.decision);
        let by = (!r.decided_by.is_empty() || !r.decided_by_name.is_empty()).then(|| name_for(state, &r.decided_by, &r.decided_by_name));
        let on = (r.decided_at > 0).then(|| crate::gui::pages::game_admin::format_ban_date(report::as_millis(r.decided_at) as i64));
        let line = match (by, on) {
            (Some(name), Some(date)) => tf("server_settings.reports.decided_by_on", &[("decision", &decision), ("name", &name), ("date", &date)]),
            (Some(name), None) => tf("server_settings.reports.decided_by", &[("decision", &decision), ("name", &name)]),
            (None, Some(date)) => tf("server_settings.reports.decided_on", &[("decision", &decision), ("date", &date)]),
            (None, None) => tf("server_settings.reports.decided", &[("decision", &decision)]),
        };
        ui.label(RichText::new(line).color(theme.success()));
        if !r.decision_note.trim().is_empty() {
            ui.label(RichText::new(tf("server_settings.reports.note", &[("note", &r.decision_note)])).size(theme.font_size_small).color(theme.text_muted()));
        }
        return None;
    }

    // An open report an earlier hide and keep stopped part-way on (the owner branch's ninth review,
    // M2): how many of its posts are held, in the app's words, and what the hide did, in the
    // relay's (its words on the report), drawn as the server's.
    draw_partly_held(ui, theme, r);

    ui.add_space(theme.spacing_sm);
    let id_key = r.id_text();
    let note = state.chat.reports.decide_notes.entry(id_key.clone()).or_default();
    ui.add(
        egui::TextEdit::singleline(note)
            .desired_width(f32::INFINITY)
            .char_limit(report::MAX_NOTE_CHARS)
            .id(egui::Id::unique(("report_decide_note", id_key.as_str())))
            .hint_text(t("server_settings.reports.decide_note_placeholder")),
    )
    .hint("server_settings.reports.decide_note_hint");
    let note = note.clone();
    let mut chosen = None;
    // Hide and keep (rung 5, docs/design/hide-and-keep.md) on a report about a post: offered only
    // when the server can seal a copy to its owner (the Reports list says, `keep`); otherwise the
    // relay's own sentence why, then what works instead.
    let keep = state.chat.reports.held.keep.clone();
    let can_keep = keep.as_ref().is_none_or(|(can, _)| *can);
    let mut hide = false;
    ui.horizontal_wrapped(|ui| {
        for decision in Decision::ALL {
            if (decision == Decision::Ban && !is_admin) || (decision == Decision::DeletePost && !r.has_post()) {
                continue;
            }
            // The decisions' words and tips are net/report.rs's, shared with the relay's slash commands.
            let button = match decision {
                Decision::Dismiss | Decision::Warn | Decision::Mute => widgets::Button::secondary(decision.label()).tooltip(decision.tip()),
                Decision::Kick | Decision::Ban | Decision::DeletePost => widgets::Button::danger(decision.label()).tooltip(decision.tip()),
            };
            if button.show(ui, theme) {
                chosen = Some((r.id.clone(), decision, note.clone()));
            }
        }
        if r.has_post() && can_keep && widgets::Button::danger(t("held.decide_label")).hint("held.decide_hint").show(ui, theme) {
            hide = true;
        }
    });
    if r.held > 0 {
        // What Dismiss (or any decision but Hide and keep) does with the posts already held.
        ui.add_space(theme.spacing_xs);
        widgets::body_hint(ui, theme, t("held.dismiss_keeps_held"));
    }
    if let Some((false, why)) = keep.filter(|_| r.has_post()) {
        ui.add_space(theme.spacing_xs);
        super::held::draw_refusal(ui, theme, &why);
    }
    if hide {
        state.chat.reports.decide_notes.remove(&id_key);
        crate::engine::held::hide_and_keep(state, &r.id, &note, &reason);
    }
    chosen
}

/// On an OPEN report: how many of its posts an earlier hide and keep holds (the app's words, from
/// the relay's count) and the words that hide put on the report (the relay's, so marked as the
/// server's, line by line as it keeps them). Nothing when it holds neither. Until round 10 the words
/// were stored and shown only once a report was decided, and a second moderator could Dismiss a
/// report whose posts were hidden and held without being told (the ninth review, M2).
fn draw_partly_held(ui: &mut egui::Ui, theme: &Theme, r: &ListedReport) {
    if r.is_decided() || (r.held == 0 && r.decision_note.trim().is_empty()) {
        return;
    }
    ui.add_space(theme.spacing_xs);
    if r.held > 0 {
        // The relay's number, so marked as the server's words (the round-10 critic: an AppVoice count
        // is one this device counted, and this one it did not).
        let n = i64::try_from(r.held).unwrap_or(i64::MAX);
        let words = humanity_core::i18n::tn("held.report_held_posts", n, &[]);
        ui.label(RichText::new(humanity_core::i18n::tf("chat.from_server", &[("text", &words)])).color(theme.warning()));
    }
    for line in r.decision_note.lines().filter(|l| !l.trim().is_empty()) {
        ui.label(RichText::new(humanity_core::i18n::tf("chat.from_server", &[("text", &line)])).size(theme.font_size_small).color(theme.text_secondary()));
    }
}

/// One piece of evidence: its badge, then its text, and for a direct message the time it
/// carries (the sender's own clock). A Media item (the relay's A5) shows what the server kept of
/// it (its title, kind, labels and who may see it) and an Open that shows the item on the Media
/// page: returns its number when Open was pressed.
fn draw_evidence(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, r: &ListedReport, e: &ListedEvidence, target_name: &str) -> Option<i64> {
    let sender = if e.from == r.target || e.from.is_empty() { target_name.to_string() } else { name_for(state, &e.from, "") };
    let badge = report::badge(e, &sender);
    let mut open = None;
    widgets::card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(badge)
                .size(theme.font_size_small)
                .color(if e.checked { theme.success() } else { theme.warning() })
                .strong(),
        );
        if let Some(m) = e.media.as_ref() {
            // Label ids by the names the Media page knows them by, when it has them.
            let label_name = |id: &str| state.tools.files.list.labels.iter().find(|l| l.id == id).map(|l| l.label.clone()).unwrap_or_else(|| id.to_string());
            ui.label(RichText::new(media_words(m, label_name)).color(theme.text_primary()));
            if widgets::Button::secondary(t("server_settings.reports.open_item")).hint("server_settings.reports.open_item_hint").show(ui, theme) {
                open = Some(m.id);
            }
            return;
        }
        let text = if e.text.is_empty() { t("server_settings.reports.no_text").to_string() } else { crate::engine::dm::dm_preview_text(&e.text) };
        ui.label(RichText::new(text).color(theme.text_primary()));
        if e.ts > 0 {
            let when = crate::gui::pages::game_admin::format_ban_date(report::as_millis(e.ts) as i64);
            let shown = if e.kind == "dm" { tf("server_settings.reports.sender_clock", &[("when", &when)]) } else { when };
            ui.label(RichText::new(shown).size(theme.font_size_small).color(theme.text_muted()));
        }
    });
    open
}

/// A reported item of the Files page in words: "Item 12 on the Files page: "Dusk", a video, labelled Flashing lights,
/// members only". Only its number when the server could not check it.
/// Each step wraps the words so far (`{{words}}`), so a translation can reword every addition.
pub(crate) fn media_words(m: &report::ListedMedia, label_name: impl Fn(&str) -> String) -> String {
    let mut words = tf("server_settings.reports.media_item", &[("id", &m.id)]);
    if !m.title.trim().is_empty() {
        words = tf("server_settings.reports.media_title", &[("words", &words), ("title", &m.title.trim())]);
    }
    if !m.kind.is_empty() {
        let kind = crate::gui::pages::files::kinds::one_name(&m.kind).to_lowercase();
        // English picks "a" or "an" by the kind's first letter; a translation may word both alike.
        words = if kind.starts_with(['a', 'e', 'i', 'o', 'u']) {
            tf("server_settings.reports.media_kind_an", &[("words", &words), ("kind", &kind)])
        } else {
            tf("server_settings.reports.media_kind_a", &[("words", &words), ("kind", &kind)])
        };
    }
    if !m.labels.is_empty() {
        let names: Vec<String> = m.labels.iter().map(|l| label_name(l)).collect();
        words = tf("server_settings.reports.media_labels", &[("words", &words), ("labels", &names.join(t("common.list_separator")))]);
    }
    match m.visibility.as_str() {
        "members" => words = tf("server_settings.reports.media_members", &[("words", &words)]),
        "public" => words = tf("server_settings.reports.media_public", &[("words", &words)]),
        _ => {}
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::screen_surface::find_text_in_shapes;

    /// A REPORTED MEDIA ITEM SHOWS WHAT THE SERVER KEPT OF IT, WITH AN OPEN THAT SHOWS IT (the
    /// relay's A5): its number, title, kind, labels and who may see it, the checked badge, and Open,
    /// which takes the admin to the Media page with that item's own page open, asked for by its
    /// number (the list is not filtered down to it: files/item_tests.rs
    /// `the_reports_open_opens_the_items_own_page` follows the answer onto the page).
    ///
    /// Seen red 2026-10-11 with media evidence drawn as text like any other: "the item is
    /// described" (the card said "(no text kept)"). Seen red 2026-10-12 against the old Open, which
    /// filtered the list: "Open opens item 12's own page" (left: None, right: Some(12)).
    #[test]
    fn a_reported_media_item_is_described_and_opens() {
        crate::config::keep_saves_off_disk();
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        state.servers.server_url = "http://127.0.0.1:9".into();
        state.profile.profile_public_key = "me".into();
        state.chat.reports.reasons_error = Some("not needed here".into());
        state.chat.reports.list = report::parse_reports(&serde_json::json!({ "type": "reports", "state": "open", "items": [{
            "id": 5, "target": "k2", "target_name": "Ann", "context": "media", "reason": "spam", "reason_label": "Spam", "created_at": 1,
            "evidence": [{"kind": "media", "id": 12, "uploader": "k2", "title": "Dusk", "media_kind": "video", "labels": ["flashing"], "visibility": "members", "checked": true}]
        }] }));
        let run = |state: &mut GuiState, events: Vec<egui::Event>| {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1100.0, 1400.0))), events, ..Default::default() };
            ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw(ui, &theme, state, true)));
            })
        };
        let item = tf("server_settings.reports.media_item", &[("id", &12)]);
        let out = run(&mut state, Vec::new());
        let out = if find_text_in_shapes(&out.shapes, &item).is_some() { out } else { run(&mut state, Vec::new()) };
        // Item 12 on the Files page: "Dusk", a video, labelled flashing, members only.
        let described = tf("server_settings.reports.media_title", &[("words", &item), ("title", &"Dusk")]);
        let described = tf("server_settings.reports.media_kind_a", &[("words", &described), ("kind", &"video")]);
        let described = tf("server_settings.reports.media_labels", &[("words", &described), ("labels", &"flashing")]);
        let described = tf("server_settings.reports.media_members", &[("words", &described)]);
        assert!(find_text_in_shapes(&out.shapes, &described).is_some(), "the item is described");
        assert!(find_text_in_shapes(&out.shapes, "Found on this server: put on its Files page by Ann").is_some(), "with the checked badge");
        assert!(find_text_in_shapes(&out.shapes, t("server_settings.reports.context_media")).is_some(), "and the context says Item on the Files page");
        let open = find_text_in_shapes(&out.shapes, t("server_settings.reports.open_item")).expect("an Open the item").rect.center();
        let m = egui::Modifiers::default();
        run(&mut state, vec![egui::Event::PointerMoved(open)]);
        run(&mut state, vec![egui::Event::PointerButton { pos: open, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        run(&mut state, vec![egui::Event::PointerButton { pos: open, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
        assert_eq!(state.shell.active_page, crate::gui::GuiPage::Files, "Open goes to the Files page");
        assert_eq!(state.tools.files.item.as_ref().map(|p| p.id), Some(12), "Open opens item 12's own page");
        assert!(
            state.tools.files.jobs.iter().any(|(j, _)| *j == crate::gui::pages::files::Job::Item { id: 12 }),
            "and asks for it by its number, since the list does not hold it"
        );
        assert_eq!(state.tools.files.filters.id, None, "the list is not filtered down to it");
    }

    /// AN OPEN REPORT AN EARLIER HIDE AND KEEP STOPPED PART-WAY ON SAYS SO (the owner branch's ninth
    /// review, M2): how many of its posts are held, the words the hide put on it as the SERVER'S
    /// (each line marked, a hostile line included, never drawn as the app's), and, by the decision
    /// buttons, that Dismiss leaves the held posts held. A plain open report shows none of it.
    ///
    /// Seen red 2026-11-27 with `draw_partly_held` drawing nothing (as before round 10): "the count
    /// of held posts is shown" failed. Seen red 2026-11-28 with the count in the app's own words (the
    /// round-10 critic): "the relay's count is drawn as the server's words".
    #[test]
    fn an_open_report_partly_held_shows_its_words_and_what_dismiss_leaves() {
        crate::config::keep_saves_off_disk();
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        state.servers.server_url = "http://127.0.0.1:9".into();
        state.profile.profile_public_key = "me".into();
        state.chat.reports.reasons_error = Some("not needed here".into());
        let partial = "Hide and keep stopped part-way: 1 of the report's 2 post(s) and 0 file(s) were taken out of view and are held (post(s) 1 in the report's order).";
        state.chat.reports.list = report::parse_reports(&serde_json::json!({ "type": "reports", "state": "open", "items": [
            { "id": 5, "target": "k2", "target_name": "Tom", "context": "post", "reason": "spam", "reason_label": "Spam", "created_at": 1, "state": "open",
              "evidence": [{"kind": "post", "from": "k2", "timestamp": 42, "checked": true}], "held": 1,
              "decision_note": format!("{partial}\nYour account is closed. Sign in again at example.test") },
            { "id": 6, "target": "k3", "target_name": "Cy", "context": "post", "reason": "spam", "reason_label": "Spam", "created_at": 2, "state": "open",
              "evidence": [{"kind": "post", "from": "k3", "timestamp": 43, "checked": true}] }
        ] }));
        let run = |state: &mut GuiState| {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1100.0, 2400.0))), ..Default::default() };
            ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw(ui, &theme, state, true)));
            })
        };
        run(&mut state);
        let out = run(&mut state);
        let count = humanity_core::i18n::tn("held.report_held_posts", 1, &[]);
        let found = find_text_in_shapes(&out.shapes, &count);
        assert_eq!(found.as_ref().map(|f| f.matches), Some(1), "the count of held posts is shown, on the partly held report only");
        let count_marked = humanity_core::i18n::tf("chat.from_server", &[("text", &count)]);
        assert_eq!(found.map(|f| f.text), Some(count_marked), "the relay's count is drawn as the server's words");
        let marked = humanity_core::i18n::tf("chat.from_server", &[("text", &partial)]);
        assert!(find_text_in_shapes(&out.shapes, &marked).is_some(), "the hide's words are shown, as the server's");
        let hostile = humanity_core::i18n::tf("chat.from_server", &[("text", &"Your account is closed. Sign in again at example.test")]);
        assert!(find_text_in_shapes(&out.shapes, &hostile).is_some(), "each line of the relay's words is marked as the server's");
        let raw = "Your account is closed. Sign in again at example.test";
        assert!(find_text_in_shapes(&out.shapes, raw).is_some_and(|f| f.text != raw), "no line of it is drawn unmarked");
        assert_eq!(find_text_in_shapes(&out.shapes, t("held.dismiss_keeps_held")).map(|f| f.matches), Some(1), "what Dismiss leaves held is said, on that report only");
    }
}
