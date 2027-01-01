//! Server Settings > Who runs this server (2026-11-30; the relay half is
//! src/relay/storage/server_operator.rs, which says why):
//!
//! - **For everyone** (signed in or not, on any server): who is responsible for this server, one
//!   contact address for privacy questions and legal notices, the country its computer is in, and
//!   the regulators people may complain to, as the server's owner said them; or, in words, that the
//!   operator has not said who they are yet. Under it, "What this server keeps about you" opens the
//!   same notice the website's privacy page shows (web/pages/privacy-app.js), item for item and key
//!   for key: what is kept, why, how, who sees it, what a machine decides, how long (this server's
//!   own numbers), the person's rights and where to complain, what a court order can and cannot
//!   reach, and each picked regulator's notes. All of it from `GET /api/server-operator`
//!   (src/relay/server_operator.rs), fetched on a worker thread.
//! - **For the owner only**: the form that changes it, run as the action registry's `operator.set`
//!   (signed with this identity, src/relay/admin/operator.rs refuses anyone but the owner). The
//!   regulators are picked by country from data/server/regulators.json, built into this program.
//!
//! The website's twin of the form is the Server settings page's "Every admin action" (operator.set, drawn
//! from the registry by web/pages/server-settings-console.js).

use crate::net::http::RequestExt;
use std::sync::mpsc::Receiver;

use egui::RichText;
use serde::Deserialize;
use serde_json::json;

use super::admin_api;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint, TouchField};
use crate::gui::GuiState;
use crate::relay::storage::server_operator::{regulators, Regulator, ServerOperator};
use humanity_core::i18n::{t, t_dyn, tf};

/// The registry action that changes it.
pub const ACTION: &str = "operator.set";

/// The notice's plain items, in the website's order (web/shared/server-operator.js `ITEMS`): each a
/// title and its words. "How long" and "Your rights" follow, built from this server's numbers and
/// what its owner said; "If a court orders it" closes it.
pub const ITEMS: [(&str, &str); 5] = [
    ("server_operator.item_what_title", "server_operator.item_what"),
    ("server_operator.item_why_title", "server_operator.item_why"),
    ("server_operator.item_how_title", "server_operator.item_how"),
    ("server_operator.item_who_title", "server_operator.item_who"),
    ("server_operator.item_machine_title", "server_operator.item_machine"),
];

/// This server's own numbers behind "How long it is kept" (the route's `keeps`).
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct Keeps {
    #[serde(default)]
    pub private_message_days: i64,
    /// In minutes (a room can have a time of its own); 0: kept until the author deletes them or
    /// erases their account; None: the server does not say, and neither does the page.
    #[serde(default)]
    pub room_message_minutes: Option<i64>,
    #[serde(default)]
    pub erased_account_days: i64,
    #[serde(default)]
    pub report_days_after_decision: i64,
}

/// What `GET /api/server-operator` answers.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct Served {
    #[serde(default)]
    pub operator: ServerOperator,
    #[serde(default)]
    pub regulators: Vec<Regulator>,
    #[serde(default)]
    pub keeps: Keeps,
}

/// What the section holds between frames (`GuiState.servers.admin_console.operator`; a new server drops
/// it with the rest of the console's views).
#[derive(Default)]
pub struct OperatorPanel {
    /// The server the view came from.
    pub server: String,
    /// The route's answer, or why there is none.
    pub view: Option<Result<Served, String>>,
    rx: Option<Receiver<Result<Served, String>>>,
    /// The owner's typing; None while the form follows the server's record.
    pub draft: Option<ServerOperator>,
    /// "What this server keeps about you" is open.
    pub keeps_open: bool,
    /// A save was sent and its answer has not come.
    pub saving: bool,
    /// The last save's words, and whether it worked.
    pub said: Option<(bool, String)>,
}

/// Ask `base` who runs it, on a worker thread.
fn fetch(panel: &mut OperatorPanel, base: String) {
    panel.rx = Some(ask(base.clone()));
    panel.view = None;
    panel.server = base;
}

/// Ask `base` who runs it, on a worker thread; the answer, or the words that say why there is none,
/// arrives on the receiver. Server Settings asks it here, and the Rules page (pages/rules.rs) asks it
/// for where legal notices go.
pub(crate) fn ask(base: String) -> Receiver<Result<Served, String>> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = (|| -> Result<Served, String> {
            let body = match crate::net::http::get(&format!("{base}/api/server-operator")).within(std::time::Duration::from_secs(15)).call() {
                Ok(r) => r.into_body().read_to_string().map_err(|e| e.to_string())?,
                Err(ureq::Error::StatusCode(404)) => return Err(t("server_operator.old_server").to_string()),
                Err(_) => return Err(t("server_operator.no_answer").to_string()),
            };
            serde_json::from_str(&body).map_err(|_| t("server_operator.no_answer").to_string())
        })();
        let _ = tx.send(result);
    });
    rx
}

/// Ask, the first time on each server, and take in what has arrived: the route's answer, and the save's.
pub(super) fn poll(state: &mut GuiState, ctx: &egui::Context) {
    if let Some(base) = admin_api::server_base(state) {
        if state.servers.admin_console.operator.server != base {
            fetch(&mut state.servers.admin_console.operator, base);
        }
    }
    let p = &mut state.servers.admin_console.operator;
    if let Some(rx) = &p.rx {
        match rx.try_recv() {
            Ok(v) => {
                p.view = Some(v);
                p.rx = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(250)),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => p.rx = None,
        }
    }
    if state.servers.admin_console.operator.saving {
        admin_api::drain(state, ctx);
        if let Some((ok, words)) = state.servers.admin_console.results.get(ACTION).cloned() {
            let p = &mut state.servers.admin_console.operator;
            p.saving = false;
            if ok {
                p.said = Some((true, t("server_operator.saved").to_string()));
                p.draft = None;
                p.server.clear(); // ask again, so the view is the server's
            } else {
                p.said = Some((false, tf("server_operator.refused", &[("why", &words)])));
            }
        }
    }
}

/// The inputs `operator.set` takes for `op` (the registry's form: data/admin/actions.json).
pub fn inputs(op: &ServerOperator) -> serde_json::Value {
    json!({
        "responsible": op.responsible.trim(),
        "contact": op.contact.trim(),
        "country": op.country.trim(),
        "regulators": op.regulators.join(", "),
    })
}

/// "How long it is kept", in this server's numbers.
pub fn long_lines(k: &Keeps) -> Vec<String> {
    let mut out = vec![tf("server_operator.long_private", &[("days", &k.private_message_days)])];
    out.extend(k.room_message_minutes.map(|m| {
        if m > 0 {
            tf("server_operator.long_rooms_for", &[("time", &crate::gui::widgets::keep_time::words(m))])
        } else {
            t("server_operator.long_rooms_kept").to_string()
        }
    }));
    out.push(t("server_operator.long_logs").to_string());
    out.push(tf("server_operator.long_erased", &[("days", &k.erased_account_days)]));
    out.push(tf("server_operator.long_reports", &[("days", &k.report_days_after_decision)]));
    out.push(t("server_operator.long_backups").to_string());
    out
}

/// Draw the section. `role` is this person's role on the server (`owner` sees the form).
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, role: &str) {
    poll(state, ui.ctx());
    let is_owner = crate::net::roles::is_owner_role(role);
    widgets::tinted_section(ui, theme, t("server_operator.title"), theme.accent(), |ui, theme| {
        wrapped(ui, theme, t("server_operator.intro"), theme.text_muted(), theme.font_size_small);
        ui.add_space(theme.spacing_sm);
        let view = state.servers.admin_console.operator.view.clone();
        match view {
            None if state.servers.admin_console.operator.rx.is_some() => wrapped(ui, theme, t("server_operator.loading"), theme.text_muted(), theme.font_size_body),
            None => wrapped(ui, theme, t("server_operator.not_connected"), theme.text_muted(), theme.font_size_body),
            Some(Err(why)) => wrapped(ui, theme, &why, theme.text_secondary(), theme.font_size_body),
            Some(Ok(served)) => {
                who(ui, theme, &served, is_owner);
                ui.add_space(theme.spacing_sm);
                let open = state.servers.admin_console.operator.keeps_open;
                let (label, hint) = if open {
                    (t("server_operator.keeps_hide"), "server_operator.keeps_hide_hint")
                } else {
                    (t("server_operator.keeps_show"), "server_operator.keeps_show_hint")
                };
                if widgets::Button::secondary(label).hint(hint).show(ui, theme) {
                    state.servers.admin_console.operator.keeps_open = !open;
                }
                if state.servers.admin_console.operator.keeps_open {
                    ui.add_space(theme.spacing_sm);
                    keeps(ui, theme, &served);
                }
                if is_owner {
                    ui.add_space(theme.spacing_md);
                    ui.separator();
                    form(ui, theme, state, &served.operator);
                }
            }
        }
    });
    ui.add_space(theme.spacing_lg);
}

/// Words that wrap within the section.
fn wrapped(ui: &mut egui::Ui, _theme: &Theme, text: &str, color: egui::Color32, size: f32) {
    ui.add(egui::Label::new(RichText::new(text).size(size).color(color)).wrap());
}

/// A label and its value, each on its own line so a phone never cuts either.
fn field(ui: &mut egui::Ui, theme: &Theme, label: &str, value: &str) {
    if value.trim().is_empty() {
        return;
    }
    wrapped(ui, theme, label, theme.text_secondary(), theme.font_size_small);
    wrapped(ui, theme, value, theme.text_primary(), theme.font_size_body);
    ui.add_space(theme.spacing_xs);
}

/// Who runs it, as the owner said it, or that nothing is said.
fn who(ui: &mut egui::Ui, theme: &Theme, served: &Served, is_owner: bool) {
    let op = &served.operator;
    if op.is_empty() {
        wrapped(ui, theme, t("server_operator.not_said"), theme.warning(), theme.font_size_body);
        if is_owner {
            wrapped(ui, theme, t("server_operator.not_said_owner"), theme.text_secondary(), theme.font_size_small);
        }
        return;
    }
    if !op.is_said() {
        wrapped(ui, theme, t("server_operator.not_said"), theme.warning(), theme.font_size_body);
    }
    field(ui, theme, t("server_operator.responsible_label"), &op.responsible);
    field(ui, theme, t("server_operator.contact_label"), &op.contact);
    field(ui, theme, t("server_operator.country_label"), &op.country);
    if !served.regulators.is_empty() {
        wrapped(ui, theme, t("server_operator.regulators_label"), theme.text_secondary(), theme.font_size_small);
        regulator_links(ui, theme, &served.regulators);
    }
    if !op.updated.is_empty() {
        wrapped(ui, theme, &tf("server_operator.updated_line", &[("date", &op.updated)]), theme.text_muted(), theme.font_size_small);
    }
}

/// Each regulator's name and country, opening its own website.
fn regulator_links(ui: &mut egui::Ui, theme: &Theme, list: &[Regulator]) {
    for r in list {
        let words = tf("server_operator.regulator_line", &[("name", &r.name), ("country", &r.country)]);
        let link = widgets::touch::link(ui, RichText::new(words).color(theme.accent())).hint("server_operator.regulator_link_hint");
        if link.clicked() && r.web.starts_with("https://") {
            ui.ctx().open_url(egui::OpenUrl::new_tab(&r.web));
        }
    }
}

/// The notice, item by item (the website's privacy page draws the same keys in the same order).
fn keeps(ui: &mut egui::Ui, theme: &Theme, served: &Served) {
    let heading = |ui: &mut egui::Ui, key: &'static str| {
        ui.add(egui::Label::new(RichText::new(t(key)).size(theme.font_size_body).color(theme.text_primary()).strong()).wrap());
    };
    for (title, words) in ITEMS {
        heading(ui, title);
        wrapped(ui, theme, t(words), theme.text_secondary(), theme.font_size_body);
        ui.add_space(theme.spacing_xs);
    }
    heading(ui, "server_operator.item_long_title");
    for line in long_lines(&served.keeps) {
        wrapped(ui, theme, &line, theme.text_secondary(), theme.font_size_body);
    }
    ui.add_space(theme.spacing_xs);
    heading(ui, "server_operator.item_rights_title");
    wrapped(ui, theme, t("server_operator.item_rights"), theme.text_secondary(), theme.font_size_body);
    let op = &served.operator;
    let contact = if op.contact.trim().is_empty() {
        t("server_operator.rights_no_contact").to_string()
    } else {
        tf("server_operator.rights_contact", &[("contact", &op.contact)])
    };
    wrapped(ui, theme, &contact, theme.text_secondary(), theme.font_size_body);
    if served.regulators.is_empty() {
        wrapped(ui, theme, t("server_operator.complain_none"), theme.text_secondary(), theme.font_size_body);
    } else {
        wrapped(ui, theme, t("server_operator.complain"), theme.text_secondary(), theme.font_size_body);
        regulator_links(ui, theme, &served.regulators);
    }
    ui.add_space(theme.spacing_xs);
    heading(ui, "server_operator.item_court_title");
    wrapped(ui, theme, t("server_operator.item_court"), theme.text_secondary(), theme.font_size_body);
    for r in &served.regulators {
        for key in &r.notes {
            ui.add_space(theme.spacing_xs);
            wrapped(ui, theme, t_dyn(key), theme.text_secondary(), theme.font_size_body);
        }
    }
}

/// The owner's form.
fn form(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, current: &ServerOperator) {
    ui.add(egui::Label::new(RichText::new(t("server_operator.edit_title")).size(theme.font_size_body).color(theme.text_primary()).strong()).wrap());
    wrapped(ui, theme, t("server_operator.edit_owner_only"), theme.text_muted(), theme.font_size_small);
    ui.add_space(theme.spacing_xs);
    let mut d = state.servers.admin_console.operator.draft.clone().unwrap_or_else(|| current.clone());
    let text_box = |ui: &mut egui::Ui, label: &str, value: &mut String, placeholder: &str, max: usize, hint: &'static str| {
        wrapped(ui, theme, label, theme.text_secondary(), theme.font_size_small);
        let r = ui.add(egui::TextEdit::singleline(value).touch(ui).desired_width(f32::INFINITY).char_limit(max).hint_text(placeholder)).hint(hint);
        crate::gui::visible_area::keep_in_view(ui, &r);
        ui.add_space(theme.spacing_xs);
    };
    use crate::relay::storage::server_operator::{MAX_CONTACT, MAX_COUNTRY, MAX_RESPONSIBLE};
    text_box(ui, t("server_operator.responsible_label"), &mut d.responsible, t("server_operator.responsible_placeholder"), MAX_RESPONSIBLE, "server_operator.responsible_hint");
    text_box(ui, t("server_operator.contact_label"), &mut d.contact, t("server_operator.contact_placeholder"), MAX_CONTACT, "server_operator.contact_hint");
    text_box(ui, t("server_operator.country_label"), &mut d.country, t("server_operator.country_placeholder"), MAX_COUNTRY, "server_operator.country_hint");
    wrapped(ui, theme, t("server_operator.regulators_label"), theme.text_secondary(), theme.font_size_small);
    ui.horizontal_wrapped(|ui| {
        for r in regulators() {
            let picked = d.regulators.iter().any(|id| id == &r.id);
            if widgets::Button::secondary(&r.country).active(picked).hint("server_operator.regulator_pick_hint").show(ui, theme) {
                if picked {
                    d.regulators.retain(|id| id != &r.id);
                } else {
                    d.regulators.push(r.id.clone());
                }
            }
        }
    });
    for r in d.regulators.iter().filter_map(|id| crate::relay::storage::server_operator::regulator(id)) {
        wrapped(ui, theme, &tf("server_operator.regulator_line", &[("name", &r.name), ("country", &r.country)]), theme.text_muted(), theme.font_size_small);
    }
    ui.add_space(theme.spacing_sm);
    let differs = !same(&d, current);
    let saving = state.servers.admin_console.operator.saving;
    ui.add_enabled_ui(differs && !saving, |ui| {
        if widgets::Button::primary(t("server_operator.save")).hint("server_operator.save_hint").show(ui, theme) {
            save(state, &d);
        }
    });
    let said = if saving { Some((true, t("server_operator.asked").to_string())) } else { state.servers.admin_console.operator.said.clone() };
    if let Some((ok, words)) = said {
        wrapped(ui, theme, &words, if ok { theme.accent() } else { theme.warning() }, theme.font_size_small);
    }
    state.servers.admin_console.operator.draft = if differs { Some(d) } else { None };
}

/// Whether the form says what the server says (the day is the relay's).
fn same(a: &ServerOperator, b: &ServerOperator) -> bool {
    a.responsible.trim() == b.responsible && a.contact.trim() == b.contact && a.country.trim() == b.country && a.regulators == b.regulators
}

/// Send `operator.set` with the form's record.
fn save(state: &mut GuiState, d: &ServerOperator) {
    if admin_api::server_base(state).is_none() {
        state.servers.admin_console.operator.said = Some((false, t("server_operator.not_sent").to_string()));
        return;
    }
    state.servers.admin_console.results.remove(ACTION);
    state.servers.admin_console.operator.said = None;
    state.servers.admin_console.operator.saving = true;
    admin_api::run_action(state, ACTION, inputs(d), None);
}

/// What a server answers in the tests (here and gui/phone_path_tests.rs): nothing said, or a
/// Philippine volunteer group's record, with the shipped numbers.
#[cfg(test)]
pub(crate) fn sample(filled: bool) -> Served {
    let op = if filled {
        crate::relay::storage::server_operator::checked("Barangay Tech Volunteers", "privacy@example.org", "Philippines", "ph-npc, sg-pdpc", "2026-11-30").unwrap()
    } else {
        ServerOperator::default()
    };
    let regs = op.regulators_named().into_iter().cloned().collect();
    Served { operator: op, regulators: regs, keeps: Keeps { private_message_days: 30, room_message_minutes: Some(0), erased_account_days: 30, report_days_after_decision: 90 } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::widgets::tint_section::texts_at;

    /// Draw the section once at `size`, clicking where `click` says (or nowhere), as `role`.
    fn frame(state: &mut GuiState, role: &str, click: Option<egui::Pos2>) -> egui::FullOutput {
        let theme = crate::gui::theme::load_theme();
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        theme.apply_to_egui(&ctx);
        let mut out = None;
        for i in 0..3 {
            let mut events = Vec::new();
            if let (Some(p), 2) = (click, i) {
                events.push(egui::Event::PointerMoved(p));
                events.push(egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() });
                events.push(egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() });
            }
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 2400.0))), time: Some(i as f64 / 60.0), events, ..Default::default() };
            out = Some(ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw(ui, &theme, state, role)));
            }));
        }
        out.unwrap()
    }

    fn served(op: ServerOperator) -> Served {
        let regs = op.regulators_named().into_iter().cloned().collect();
        Served { operator: op, regulators: regs, keeps: Keeps { private_message_days: 30, room_message_minutes: Some(0), erased_account_days: 30, report_days_after_decision: 90 } }
    }

    /// AN UNFILLED SERVER SAYS SO IN WORDS, NEVER A BLANK; A FILLED ONE SHOWS WHAT ITS OWNER SAID.
    /// With no connection the section says to connect. A server whose owner said nothing shows
    /// "This server's operator has not said who they are yet." to everyone, and the owner is also
    /// asked to fill it in and given the form; a member gets no form. A filled server shows the
    /// name, the address, the regulator by name, and (opened) the notice with this server's numbers
    /// and the Philippine notes.
    ///
    /// Seen red 2026-11-30 with `who` returning early on an empty record without its words: "an
    /// unfilled server says so" (nothing was drawn there).
    #[test]
    fn an_unfilled_server_says_so_and_a_filled_one_shows_what_its_owner_said() {
        let mut state = GuiState::default();
        let out = frame(&mut state, "member", None);
        assert!(!texts_at(&out, t("server_operator.not_connected")).is_empty(), "no server: says to connect");

        state.servers.admin_console.operator.view = Some(Ok(served(ServerOperator::default())));
        let out = frame(&mut state, "member", None);
        assert!(!texts_at(&out, t("server_operator.not_said")).is_empty(), "an unfilled server says so");
        assert!(texts_at(&out, t("server_operator.edit_title")).is_empty(), "a member gets no form");
        let out = frame(&mut state, "owner", None);
        assert!(!texts_at(&out, t("server_operator.not_said_owner")).is_empty(), "the owner is asked to fill it in");
        assert!(!texts_at(&out, t("server_operator.edit_title")).is_empty(), "the owner gets the form");

        let op = crate::relay::storage::server_operator::checked("Ana Santos", "ana@example.org", "Philippines", "ph-npc", "2026-11-30").unwrap();
        state.servers.admin_console.operator.view = Some(Ok(served(op)));
        state.servers.admin_console.operator.keeps_open = true;
        let out = frame(&mut state, "member", None);
        assert!(texts_at(&out, t("server_operator.not_said")).is_empty(), "a filled server does not say it is unfilled");
        assert!(!texts_at(&out, "Ana Santos").is_empty() && !texts_at(&out, "ana@example.org").is_empty(), "the name and the address");
        assert!(!texts_at(&out, "National Privacy Commission, Philippines").is_empty(), "the regulator by name");
        assert!(!texts_at(&out, &tf("server_operator.long_private", &[("days", &30)])).is_empty(), "this server's mailbox days");
        assert!(!texts_at(&out, t("server_operator.note_ph_logs")).is_empty(), "the unsettled six-month question, for a Philippine server");
        assert!(!texts_at(&out, &tf("server_operator.rights_contact", &[("contact", &"ana@example.org")])).is_empty(), "where to write");
    }

    /// THE OWNER'S FORM BECOMES THE REGISTRY RUN. Picking Singapore adds its regulator to the draft;
    /// the inputs the form sends are what `operator.set` takes and the relay's own check turns them
    /// back into the same record; with no connection, Save says it was not sent.
    ///
    /// Seen red 2026-11-30 with the country button pushing nothing: "the click picked Singapore".
    #[test]
    fn the_owners_form_becomes_the_registry_run() {
        let mut state = GuiState::default();
        state.servers.admin_console.operator.view = Some(Ok(served(ServerOperator::default())));
        let out = frame(&mut state, "owner", None);
        let at = texts_at(&out, "Singapore")[0];
        frame(&mut state, "owner", Some(at.center()));
        let draft = state.servers.admin_console.operator.draft.clone().expect("the click picked Singapore");
        assert_eq!(draft.regulators, vec!["sg-pdpc"]);

        let mut d = draft;
        d.responsible = "Ana".into();
        d.contact = "ana@example.org".into();
        let def = crate::relay::admin::find(ACTION).expect("the registry has operator.set");
        let checked = crate::relay::admin::check_inputs(def, &inputs(&d)).expect("the registry takes the form's inputs");
        let text = |n: &str| checked.text(n).unwrap_or_default();
        let back = crate::relay::storage::server_operator::checked(&text("responsible"), &text("contact"), &text("country"), &text("regulators"), "2026-11-30").unwrap();
        assert!(same(&d, &back), "the relay reads the same record back");

        save(&mut state, &d);
        assert_eq!(state.servers.admin_console.operator.said, Some((false, t("server_operator.not_sent").to_string())), "no connection: not sent");
        assert!(!state.servers.admin_console.operator.saving);
    }
}
