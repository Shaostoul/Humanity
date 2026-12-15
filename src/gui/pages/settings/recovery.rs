//! Settings > Account > Recovery through trusted people (2026-10-21: finished; the section that
//! said "not finished yet" since 2026-10-20).
//!
//! Three parts, the same on the website (web/pages/recovery.html, web/pages/recovery-app.js):
//! - **Your trusted people.** Choose friends (people you follow who follow you back) and how many
//!   of them must help; the app splits the 32 bytes your recovery phrase writes down into pieces,
//!   locks each to one friend, and sends them. It shows who keeps a piece (read from notes only
//!   you can open), sends new pieces when you change it, and takes them all back.
//! - **Help someone get back in.** Who is asking for your help, the plain guidance to make sure it
//!   is really them outside the app, the code they read you, and your piece sent to their new
//!   device, locked so only that device can open it.
//! - **Lost your device? Ask your trusted people for help.** On a new device: find your account,
//!   open a request, read its code to your trusted people (or let them scan it), and when enough
//!   pieces arrive restore the account through the same path as "Restore from recovery phrase".
//!
//! Every call to the server runs on a thread (`recovery_net.rs`); this file draws and holds the
//! state. The protocol is relay/core/recovery.rs, the design
//! docs/design/recovery-through-trusted-people.md.

use std::collections::{BTreeSet, HashMap};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{Color32, RichText};

use super::recovery_net::{self as net, Asking, CodeLookup, Found, Friend, LiveAsk, MySetup, Poll};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button, Hint};
use crate::gui::GuiState;
use humanity_core::i18n::{t, t_dyn, t_marked, tf};
use humanity_protocol::recovery as proto;

/// The subsection's title, as Settings draws it.
pub fn title() -> &'static str {
    t("settings.recovery.title")
}

/// How often a waiting request is looked at.
const POLL_EVERY: Duration = Duration::from_secs(5);

/// Work on a thread: the answer on its way, and the answer.
pub struct Job<T> {
    pending: Option<Receiver<Result<T, String>>>,
    /// The last answer: the result, or why there is none.
    pub answer: Option<Result<T, String>>,
}

impl<T> Default for Job<T> {
    fn default() -> Self {
        Self { pending: None, answer: None }
    }
}

impl<T: Send + 'static> Job<T> {
    fn start(&mut self, work: impl FnOnce() -> Result<T, String> + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.answer = None;
        std::thread::spawn(move || {
            let _ = tx.send(work());
        });
    }

    fn poll(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.pending else { return };
        match rx.try_recv() {
            Ok(answer) => {
                self.answer = Some(answer);
                self.pending = None;
            }
            Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(200)),
            Err(TryRecvError::Disconnected) => {
                self.answer = Some(Err(t("settings.recovery.work_stopped").to_string()));
                self.pending = None;
            }
        }
    }

}

impl<T> Job<T> {
    /// Whether an answer is on its way.
    pub fn waiting(&self) -> bool {
        self.pending.is_some()
    }

    /// The answer, when it arrived and was a success.
    pub fn ok(&self) -> Option<&T> {
        self.answer.as_ref().and_then(|a| a.as_ref().ok())
    }
}

/// The section's state (`GuiState.identity.recovery`). Nothing here is saved: a request for help lives
/// in memory only, on purpose (closing the app means asking again with a new code).
#[derive(Default)]
pub struct RecoveryState {
    // Your trusted people.
    pub mine: Job<MySetup>,
    /// The account `mine` was read for (read again when it changes).
    mine_for: String,
    pub editor_open: bool,
    /// Friends picked in the editor, by key.
    pub picked: BTreeSet<String>,
    /// How many must help, as chosen in the editor (0 = the suggestion).
    pub needed: usize,
    pub send: Job<String>,
    pub withdraw_armed: bool,
    pub withdraw: Job<String>,
    pub not_me: Job<String>,
    // Help someone get back in.
    pub asking: Job<Vec<Asking>>,
    asking_for: String,
    pub help_code: String,
    pub lookup: Job<CodeLookup>,
    pub help_confirmed: bool,
    pub help_send: Job<String>,
    pub kept: Job<Vec<String>>,
    // Lost your device?
    pub ask_who: String,
    pub find: Job<Vec<Found>>,
    pub open: Job<LiveAsk>,
    pub live: Option<Arc<LiveAsk>>,
    pub poll: Job<Poll>,
    last_poll: Option<Instant>,
    /// What the last look at the request found.
    pub progress: Option<Poll>,
    qr: Option<(String, egui::TextureHandle)>,
    pub restore_note: Option<Result<String, String>>,
}

/// This device's account: the 32 bytes the recovery phrase writes down, and its account id.
fn my_account(state: &GuiState) -> Option<(Vec<u8>, String)> {
    let secret = state.identity.identity_keys.as_ref()?.secret().to_vec();
    // The account id from the key already derived (drawn every frame: no key derivation here).
    let key = hex::decode(state.profile.profile_public_key.trim()).ok().filter(|k| !k.is_empty())?;
    Some((secret, humanity_protocol::did::did_for_pubkey(&key)))
}

/// My friends: people I follow who follow me back, from this device's message store, with the
/// name the app knows them by and their Kyber768 key when one is pinned from their checked key
/// card (engine/key_cards.rs).
pub fn friends(state: &GuiState) -> Vec<Friend> {
    let Some(store) = state.chat.dm_store.as_ref() else { return Vec::new() };
    let mut out: Vec<Friend> = store
        .following()
        .iter()
        .filter(|k| store.is_follower(k))
        .filter_map(|key| {
            let bytes = hex::decode(key).ok().filter(|b| !b.is_empty())?;
            let pinned = crate::engine::key_cards::pinned_for_recovery(state, key);
            Some(Friend {
                key: key.clone(),
                did: humanity_protocol::did::did_for_pubkey(&bytes),
                name: crate::engine::dm::dm_display_name(state, key),
                kyber_b64: pinned.clone().ok().flatten(),
                key_changed: pinned.is_err(),
            })
        })
        .collect();
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.key.cmp(&b.key)));
    out
}

/// The suggested number who must help: more than half of them, never fewer than two.
pub fn suggested_needed(total: usize) -> usize {
    (total / 2 + 1).clamp(proto::MIN_NEEDED, total.max(proto::MIN_NEEDED))
}

fn small(ui: &mut egui::Ui, theme: &Theme, text: &str, color: Color32) {
    ui.label(RichText::new(text).color(color).size(theme.font_size_small));
}

fn heading(ui: &mut egui::Ui, theme: &Theme, text: &str) {
    ui.label(RichText::new(text).color(theme.text_primary()).strong());
    ui.add_space(theme.spacing_xs);
}

fn result_line<T>(ui: &mut egui::Ui, theme: &Theme, job: &Job<T>, ok: impl Fn(&T) -> String) {
    if job.waiting() {
        small(ui, theme, t("settings.recovery.working"), theme.text_muted());
    } else if let Some(answer) = &job.answer {
        match answer {
            Ok(v) => small(ui, theme, &ok(v), theme.success()),
            Err(why) => small(ui, theme, why, theme.warning()),
        }
    }
}

fn day(ms: i64) -> String {
    let days = ms.div_euclid(86_400_000);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    // The month's name in the person's language (calendar.month_1 .. calendar.month_12).
    let month = t_dyn(&format!("calendar.month_{m}"));
    tf("settings.recovery.day", &[("day", &d), ("month", &month), ("year", &y)])
}

/// The subsection, drawn by Settings > Account right after Security.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, accent: Color32) {
    let ctx = ui.ctx().clone();
    {
        let r = &mut state.identity.recovery;
        // Sending, taking back or stopping a request changes what the server holds: read the
        // setup again the frame each one finishes.
        let changing = r.send.waiting() || r.withdraw.waiting() || r.not_me.waiting();
        r.mine.poll(&ctx);
        r.send.poll(&ctx);
        r.withdraw.poll(&ctx);
        r.not_me.poll(&ctx);
        if changing && !(r.send.waiting() || r.withdraw.waiting() || r.not_me.waiting()) {
            r.mine_for.clear();
        }
        r.asking.poll(&ctx);
        r.lookup.poll(&ctx);
        r.help_send.poll(&ctx);
        r.kept.poll(&ctx);
        r.find.poll(&ctx);
        r.open.poll(&ctx);
        r.poll.poll(&ctx);
    }
    let base = crate::gui::widgets::image_cache::http_base(&state.active_server());
    let account = my_account(state);

    widgets::subsection_header(ui, theme, accent, title(), "");
    draw_intro(ui, theme);
    draw_mine(ui, theme, state, &base, account.as_ref());
    draw_help(ui, theme, state, &base, account.as_ref());
    draw_ask(ui, theme, state, &base, account.as_ref());
    small(ui, theme, t("settings.recovery.website"), theme.text_muted());
}

fn draw_intro(ui: &mut egui::Ui, theme: &Theme) {
    widgets::card(ui, theme, |ui| {
        // The first words a newcomer may not know are marked for their glossary cards.
        widgets::glossary_words(ui, theme, t_marked("settings.recovery.intro"), theme.font_size_small, theme.text_secondary());
        ui.add_space(theme.spacing_xs);
        small(ui, theme, t("settings.recovery.check_people"), theme.text_muted());
        small(ui, theme, t("settings.recovery.phrase_first"), theme.text_muted());
    });
}

fn draw_mine(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, base: &str, account: Option<&(Vec<u8>, String)>) {
    let friends = friends(state);
    widgets::card(ui, theme, |ui| {
        heading(ui, theme, t("settings.recovery.mine_heading"));
        let Some((secret, did)) = account else {
            small(ui, theme, t("settings.recovery.not_signed_in"), theme.text_muted());
            return;
        };
        let r = &mut state.identity.recovery;
        if r.mine_for != *did && !r.mine.waiting() {
            r.mine_for = did.clone();
            let (b, s) = (base.to_string(), secret.clone());
            r.mine.start(move || net::load_my_setup(&b, &s));
        }
        let mut standing = false;
        match (&r.mine.answer, r.mine.waiting()) {
            (_, true) => small(ui, theme, t("settings.recovery.looking_up_keepers"), theme.text_muted()),
            (Some(Ok(m)), _) => {
                if m.keepers.is_empty() {
                    small(ui, theme, t("settings.recovery.no_keepers"), theme.text_secondary());
                } else {
                    standing = true;
                    let short: Vec<String> = m.keepers.iter().map(|k| k.split(" (did:hum:").next().unwrap_or(k).to_string()).collect();
                    small(
                        ui,
                        theme,
                        &tf("settings.recovery.keepers", &[("names", &net::list(&short)), ("needed", &m.needed)]),
                        theme.text_secondary(),
                    );
                    for (i, k) in m.keepers.iter().enumerate() {
                        small(ui, theme, &tf("settings.recovery.piece", &[("n", &(i + 1)), ("keeper", k)]), theme.text_muted());
                    }
                }
                if let Some((have, total)) = m.sending {
                    small(
                        ui,
                        theme,
                        &tf("settings.recovery.sending", &[("have", &have), ("total", &total)]),
                        theme.text_muted(),
                    );
                }
                if let Some(since) = m.asked_since {
                    ui.add_space(theme.spacing_xs);
                    small(
                        ui,
                        theme,
                        &tf("settings.recovery.asked", &[("day", &day(since))]),
                        theme.warning(),
                    );
                    if Button::danger(t("settings.recovery.not_me")).hint("settings.recovery.not_me_hint").disabled(r.not_me.waiting()).show(ui, theme) {
                        let (b, s) = (base.to_string(), secret.clone());
                        r.not_me.start(move || net::not_me(&b, &s));
                        r.mine_for.clear();
                    }
                    result_line(ui, theme, &r.not_me, |m| m.clone());
                }
            }
            (Some(Err(why)), _) => small(ui, theme, &tf("settings.recovery.look_up_failed", &[("why", why)]), theme.warning()),
            (None, _) => {}
        }
        ui.add_space(theme.spacing_sm);
        ui.horizontal_wrapped(|ui| {
            let (label, hint) = if standing {
                (t("settings.recovery.change_keepers"), "settings.recovery.change_keepers_hint")
            } else {
                (t("settings.recovery.choose"), "settings.recovery.choose_hint")
            };
            if Button::primary(label).hint(hint).show(ui, theme) {
                r.editor_open = !r.editor_open;
            }
            if standing && Button::secondary(t("settings.recovery.take_back")).hint("settings.recovery.take_back_hint").show(ui, theme) {
                r.withdraw_armed = true;
            }
            if Button::secondary(t("settings.recovery.look_again")).hint("settings.recovery.look_again_hint").disabled(r.mine.waiting()).show(ui, theme) {
                r.mine_for.clear();
            }
        });
        if r.withdraw_armed {
            small(ui, theme, t("settings.recovery.take_back_warning"), theme.warning());
            ui.horizontal(|ui| {
                if Button::danger(t("settings.recovery.take_back_confirm")).hint("settings.recovery.take_back_confirm_hint").disabled(r.withdraw.waiting()).show(ui, theme) {
                    let (b, s) = (base.to_string(), secret.clone());
                    r.withdraw.start(move || net::withdraw(&b, &s));
                    r.withdraw_armed = false;
                    r.mine_for.clear();
                }
                if Button::secondary(t("settings.recovery.keep_them")).hint("settings.recovery.keep_them_hint").show(ui, theme) {
                    r.withdraw_armed = false;
                }
            });
        }
        result_line(ui, theme, &r.withdraw, |m| m.clone());
        if r.editor_open {
            ui.add_space(theme.spacing_sm);
            draw_editor(ui, theme, r, &friends, base, secret);
        }
        result_line(ui, theme, &r.send, |m| m.clone());
    });
}

fn draw_editor(ui: &mut egui::Ui, theme: &Theme, r: &mut RecoveryState, friends: &[Friend], base: &str, secret: &[u8]) {
    small(ui, theme, &tf("settings.recovery.editor_intro", &[("min", &proto::MIN_PEOPLE), ("max", &proto::MAX_PEOPLE)]), theme.text_secondary());
    if friends.is_empty() {
        small(ui, theme, t("settings.recovery.no_friends"), theme.text_muted());
        return;
    }
    for f in friends {
        let mut on = r.picked.contains(&f.key);
        let label = if f.key_changed {
            tf("settings.recovery.friend_key_changed", &[("name", &f.name)])
        } else if f.kyber_b64.is_some() {
            f.name.clone()
        } else {
            tf("settings.recovery.friend_card_fetched", &[("name", &f.name)])
        };
        if ui.checkbox(&mut on, RichText::new(label).size(theme.font_size_small)).hint("settings.recovery.friend_hint").changed() {
            if on {
                r.picked.insert(f.key.clone());
            } else {
                r.picked.remove(&f.key);
            }
        }
    }
    r.picked.retain(|k| friends.iter().any(|f| &f.key == k));
    let total = r.picked.len();
    if r.needed < proto::MIN_NEEDED || r.needed > total {
        r.needed = suggested_needed(total);
    }
    ui.horizontal(|ui| {
        small(ui, theme, t("settings.recovery.how_many"), theme.text_secondary());
        let most = total.max(proto::MIN_NEEDED);
        egui::ComboBox::from_id_salt("recovery_needed")
            .selected_text(tf("settings.recovery.needed_of", &[("needed", &r.needed), ("total", &most)]))
            .show_ui(ui, |ui| {
                for k in proto::MIN_NEEDED..=most {
                    ui.selectable_value(&mut r.needed, k, tf("settings.recovery.needed_of", &[("needed", &k), ("total", &most)]))
                        .hint("settings.recovery.needed_hint");
                }
            })
            .response
            .hint("settings.recovery.needed_hint");
    });
    small(ui, theme, t("settings.recovery.needed_note"), theme.text_muted());
    let ok = (proto::MIN_PEOPLE..=proto::MAX_PEOPLE).contains(&total);
    if !ok {
        small(ui, theme, &tf("settings.recovery.choose_between", &[("min", &proto::MIN_PEOPLE), ("max", &proto::MAX_PEOPLE)]), theme.text_muted());
    }
    ui.horizontal(|ui| {
        if Button::primary(t("settings.recovery.send")).hint("settings.recovery.send_hint").disabled(!ok || r.send.waiting()).show(ui, theme) {
            let people: Vec<Friend> = friends.iter().filter(|f| r.picked.contains(&f.key)).cloned().collect();
            let (b, s, n) = (base.to_string(), secret.to_vec(), r.needed);
            r.send.start(move || net::send_setup(&b, &s, people, n));
            r.editor_open = false;
            r.mine_for.clear();
        }
        if Button::secondary(t("common.cancel")).hint("settings.recovery.editor_cancel_hint").show(ui, theme) {
            r.editor_open = false;
        }
    });
}

fn draw_help(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, base: &str, account: Option<&(Vec<u8>, String)>) {
    let friends = friends(state);
    let names: HashMap<String, String> = friends.iter().map(|f| (f.did.clone(), f.name.clone())).collect();
    widgets::card(ui, theme, |ui| {
        heading(ui, theme, t("settings.recovery.help_heading"));
        let Some((secret, did)) = account else {
            small(ui, theme, t("settings.recovery.help_not_signed_in"), theme.text_muted());
            return;
        };
        let r = &mut state.identity.recovery;
        if r.asking_for != *did && !r.asking.waiting() {
            r.asking_for = did.clone();
            let (b, s, n) = (base.to_string(), secret.clone(), names.clone());
            r.asking.start(move || net::who_is_asking(&b, &s, &n));
        }
        match (&r.asking.answer, r.asking.waiting()) {
            (_, true) => small(ui, theme, t("settings.recovery.checking_asking"), theme.text_muted()),
            (Some(Ok(list)), _) if list.is_empty() => {
                small(ui, theme, t("settings.recovery.nobody_asking"), theme.text_muted())
            }
            (Some(Ok(list)), _) => {
                for a in list {
                    small(
                        ui,
                        theme,
                        &tf("settings.recovery.is_asking_since", &[("name", &a.name), ("day", &day(a.since))]),
                        theme.text_primary(),
                    );
                }
            }
            (Some(Err(why)), _) => small(ui, theme, &tf("settings.recovery.check_failed", &[("why", why)]), theme.warning()),
            (None, _) => {}
        }
        ui.add_space(theme.spacing_xs);
        small(ui, theme, t("settings.recovery.verify_warning"), theme.warning());
        let looked = ui
            .horizontal(|ui| {
                ui.add_sized(
                    [(ui.available_width() - 130.0).max(160.0), theme.input_height],
                    egui::TextEdit::singleline(&mut r.help_code).hint_text(t("settings.recovery.code_box")),
                )
                .hint("settings.recovery.code_box_hint");
                Button::secondary(t("settings.recovery.look_it_up")).hint("settings.recovery.look_it_up_hint").disabled(r.lookup.waiting()).show(ui, theme)
            })
            .inner;
        if looked {
            let (b, s, n, code) = (base.to_string(), secret.clone(), names.clone(), r.help_code.clone());
            r.help_confirmed = false;
            r.help_send = Job::default();
            r.lookup.start(move || net::look_up_code(&b, &s, &code, &n));
        }
        if r.lookup.waiting() {
            small(ui, theme, t("settings.recovery.looking_up_request"), theme.text_muted());
        }
        match &r.lookup.answer {
            Some(Ok(l)) => {
                small(ui, theme, &tf("settings.recovery.is_asking", &[("name", &l.name)]), theme.text_primary());
                ui.checkbox(&mut r.help_confirmed, RichText::new(tf("settings.recovery.spoke_to", &[("name", &l.name)])).size(theme.font_size_small))
                    .hint("settings.recovery.spoke_to_hint");
                if Button::primary(t("settings.recovery.send_piece")).hint("settings.recovery.send_piece_hint").disabled(!r.help_confirmed || r.help_send.waiting()).show(ui, theme) {
                    let (b, l) = (base.to_string(), l.clone());
                    r.help_send.start(move || net::send_piece(&b, &l));
                }
                small(ui, theme, t("settings.recovery.piece_goes_only"), theme.text_muted());
            }
            Some(Err(why)) => small(ui, theme, why, theme.warning()),
            None => {}
        }
        result_line(ui, theme, &r.help_send, |m| m.clone());
        ui.add_space(theme.spacing_xs);
        ui.horizontal_wrapped(|ui| {
            if Button::secondary(t("settings.recovery.check_asking")).hint("settings.recovery.check_asking_hint").disabled(r.asking.waiting()).show(ui, theme) {
                r.asking_for.clear();
            }
            if Button::secondary(t("settings.recovery.whose_pieces")).hint("settings.recovery.whose_pieces_hint").disabled(r.kept.waiting()).show(ui, theme) {
                let list: Vec<(String, String)> = friends.iter().map(|f| (f.did.clone(), f.name.clone())).collect();
                let (b, s) = (base.to_string(), secret.clone());
                r.kept.start(move || net::pieces_i_keep(&b, &s, &list));
            }
        });
        result_line(ui, theme, &r.kept, |names| {
            if names.is_empty() {
                t("settings.recovery.keep_none").to_string()
            } else {
                tf("settings.recovery.keep_for", &[("names", &net::list(names))])
            }
        });
    });
}

fn draw_ask(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, base: &str, account: Option<&(Vec<u8>, String)>) {
    let ctx = ui.ctx().clone();
    // A rebuilt account is restored through the very path "Restore from recovery phrase" takes.
    let mut restore: Option<[u8; proto::SECRET_LEN]> = None;
    widgets::card(ui, theme, |ui| {
        heading(ui, theme, t("settings.recovery.ask_heading"));
        let r = &mut state.identity.recovery;
        if let Some(live) = r.live.clone() {
            // Look at the request every few seconds while it waits.
            let due = r.last_poll.is_none_or(|t| t.elapsed() >= POLL_EVERY);
            let done = matches!(r.progress, Some(Poll::Rebuilt(_)) | Some(Poll::Ended));
            if due && !done && !r.poll.waiting() {
                r.last_poll = Some(Instant::now());
                let (b, l) = (base.to_string(), live.clone());
                r.poll.start(move || net::poll_ask(&b, &l));
            }
            if let Some(Ok(p)) = &r.poll.answer {
                r.progress = Some(p.clone());
            }
            if !done {
                ctx.request_repaint_after(POLL_EVERY);
            }
            match &r.progress {
                Some(Poll::Rebuilt(secret)) => {
                    small(ui, theme, t("settings.recovery.back_together"), theme.success());
                    if account.is_some_and(|(_, did)| *did != live.found.did) {
                        small(ui, theme, t("settings.recovery.other_account_open"), theme.warning());
                    }
                    if Button::primary(t("settings.recovery.restore")).hint("settings.recovery.restore_hint").show(ui, theme) {
                        restore = Some(*secret);
                    }
                    small(ui, theme, t("settings.recovery.write_down_again"), theme.text_muted());
                }
                other => {
                    small(ui, theme, t("settings.recovery.read_code"), theme.text_secondary());
                    ui.label(RichText::new(proto::show_code(&live.code)).monospace().size(theme.font_size_heading).color(theme.accent()).strong());
                    let link = format!("{base}/recovery#help={}", live.code);
                    if r.qr.as_ref().is_none_or(|(c, _)| *c != live.code) {
                        r.qr = crate::gui::pages::settings::build_link_qr_texture(&ctx, &link).map(|t| (live.code.clone(), t));
                    }
                    if let Some((_, tex)) = &r.qr {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(egui::vec2(180.0, 180.0)));
                        small(ui, theme, t("settings.recovery.scan"), theme.text_muted());
                    }
                    let words = match other {
                        Some(Poll::Waiting { arrived, needed }) => tf("settings.recovery.arrived", &[("arrived", arrived), ("needed", needed)]),
                        Some(Poll::DoNotFit { arrived }) => tf("settings.recovery.do_not_fit", &[("arrived", arrived)]),
                        Some(Poll::Ended) => tf("settings.recovery.ended", &[("days", &proto::ASK_DAYS)]),
                        _ => t("settings.recovery.waiting_first").to_string(),
                    };
                    small(ui, theme, &words, theme.text_muted());
                    if let Some(Err(why)) = &r.poll.answer {
                        small(ui, theme, &tf("settings.recovery.poll_failed", &[("why", why)]), theme.warning());
                    }
                    small(ui, theme, t("settings.recovery.keep_open"), theme.text_muted());
                }
            }
            if Button::secondary(t("settings.recovery.stop_asking")).hint("settings.recovery.stop_asking_hint").show(ui, theme) {
                let b = base.to_string();
                std::thread::spawn(move || net::close_ask(&b, &live));
                r.live = None;
                r.progress = None;
                r.poll = Job::default();
                r.last_poll = None;
            }
            return;
        }
        small(ui, theme, &tf("settings.recovery.ask_intro", &[("days", &proto::ASK_DAYS)]), theme.text_secondary());
        let find = ui
            .horizontal(|ui| {
                ui.add_sized(
                    [(ui.available_width() - 150.0).max(160.0), theme.input_height],
                    egui::TextEdit::singleline(&mut r.ask_who).hint_text(t("settings.recovery.who_box")),
                )
                .hint("settings.recovery.who_box_hint");
                Button::secondary(t("settings.recovery.find")).hint("settings.recovery.find_hint").disabled(r.find.waiting()).show(ui, theme)
            })
            .inner;
        if find {
            let (b, who) = (base.to_string(), r.ask_who.clone());
            r.find.start(move || net::find_account(&b, &who));
        }
        if r.find.waiting() {
            small(ui, theme, t("settings.recovery.looking_for"), theme.text_muted());
        }
        let mut chosen: Option<Found> = None;
        match &r.find.answer {
            Some(Ok(found)) => {
                for f in found {
                    small(
                        ui,
                        theme,
                        &tf("settings.recovery.found", &[("name", &f.name), ("did", &f.did), ("needed", &f.needed), ("total", &f.total)]),
                        theme.text_secondary(),
                    );
                    if Button::primary(t("settings.recovery.ask_help")).hint("settings.recovery.ask_help_hint").disabled(r.open.waiting()).show(ui, theme) {
                        chosen = Some(f.clone());
                    }
                }
            }
            Some(Err(why)) => small(ui, theme, why, theme.warning()),
            None => {}
        }
        if let Some(f) = chosen {
            let b = base.to_string();
            r.open.start(move || net::open_ask(&b, f));
        }
        if r.open.waiting() {
            small(ui, theme, t("settings.recovery.opening"), theme.text_muted());
        }
        if let Some(answer) = r.open.answer.take() {
            match answer {
                Ok(live) => {
                    r.live = Some(Arc::new(live));
                    r.progress = None;
                    r.last_poll = None;
                }
                Err(why) => r.open.answer = Some(Err(why)),
            }
        }
        if let Some(Err(why)) = &r.open.answer {
            small(ui, theme, why, theme.warning());
        }
        if let Some(note) = &r.restore_note {
            match note {
                Ok(n) => small(ui, theme, n, theme.success()),
                Err(why) => small(ui, theme, why, theme.warning()),
            }
        }
    });
    if let Some(secret) = restore {
        let note = match crate::net::identity::mnemonic_from_seed(&secret) {
            Some(phrase) => crate::gui::pages::settings::restore_from_phrase(state, &phrase)
                .map(|()| t("settings.recovery.restored").to_string()),
            None => Err(t("settings.recovery.not_a_phrase").to_string()),
        };
        if note.is_ok() {
            if let Some(live) = state.identity.recovery.live.take() {
                let b = base.to_string();
                std::thread::spawn(move || net::close_ask(&b, &live));
            }
            state.identity.recovery.progress = None;
            state.identity.recovery.find = Job::default();
            state.identity.recovery.mine_for.clear();
            state.identity.recovery.asking_for.clear();
        }
        state.identity.recovery.restore_note = Some(note);
    }
}

#[cfg(test)]
#[path = "recovery_tests.rs"]
mod tests;
