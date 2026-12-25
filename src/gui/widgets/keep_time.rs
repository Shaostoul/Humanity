//! How long a room's messages are kept (2026-12-24, docs/design/chat-channels.md section 9), in
//! words and as a picker: a number with minutes, hours or days, forever, and, for one room, as the
//! server. Server Settings draws it for the whole server and in each room's row; the chat says the
//! words above the box you type in. The rules are `humanity_protocol::keep_time`; the website's twin
//! of both is `web/shared/keep-time.js`.

use humanity_core::i18n::{t, tf, tn};
use humanity_protocol::keep_time::{self, Unit};

use super::hint::Hint;

/// What a picker is given when its unit is chosen and there was no number yet.
const FIRST_NUMBER: i64 = 30;

/// A time in words: "30 minutes", "one day", "one year"; "forever" for 0.
pub fn words(minutes: i64) -> String {
    if minutes == keep_time::YEAR {
        return t("keep_time.year").to_string();
    }
    match Unit::of(minutes) {
        (_, 0) => t("keep_time.forever").to_string(),
        (Unit::Minutes, n) => tn("keep_time.minutes", n, &[]),
        (Unit::Hours, n) => tn("keep_time.hours", n, &[]),
        (Unit::Days, n) => tn("keep_time.days", n, &[]),
    }
}

/// The line that says it in a room: "Messages here are kept for 30 minutes. Pinned ones stay."
pub fn room_line(minutes: i64) -> String {
    if minutes <= 0 {
        t("chat.kept_always").to_string()
    } else {
        tf("chat.kept_for", &[("time", &words(minutes))])
    }
}

/// Whether going from `now` to `then` deletes messages at once: a shorter time, or any time in place
/// of for ever.
pub fn shortens(now: i64, then: i64) -> bool {
    then > 0 && (now <= 0 || then < now)
}

/// One choice of the picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    AsServer,
    For(Unit),
    Always,
}

impl Choice {
    fn word(self, server: i64) -> String {
        match self {
            Choice::AsServer => tf("keep_time.as_server", &[("time", &words(server))]),
            Choice::For(Unit::Minutes) => t("keep_time.unit_minutes").to_string(),
            Choice::For(Unit::Hours) => t("keep_time.unit_hours").to_string(),
            Choice::For(Unit::Days) => t("keep_time.unit_days").to_string(),
            Choice::Always => t("keep_time.forever").to_string(),
        }
    }
}

/// The picker for `minutes` (0: for ever; None: as the server), `hint` over it. `server` is the
/// server's own time where "as the server" can be chosen (a room), None where it cannot (the server's
/// own). `id` is its own among the pickers on the page.
pub fn picker(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, hint: &'static str, minutes: &mut Option<i64>, server: Option<i64>) {
    let id = egui::Id::unique(("keep_time", id));
    // The unit last chosen here, so that typing 60 on the way to 600 minutes does not become an hour.
    // It gives way once the time is no whole number of it (another room, a Save by someone else).
    let chosen: Option<Unit> = ui.data(|d| d.get_temp(id));
    let unit = |m: i64| chosen.filter(|u| m % u.minutes() == 0).unwrap_or(Unit::of(m).0);
    let now = match *minutes {
        None if server.is_some() => Choice::AsServer,
        None | Some(0) => Choice::Always,
        Some(m) => Choice::For(unit(m)),
    };
    ui.horizontal(|ui| {
        let mut number = None;
        if let (Choice::For(u), Some(m)) = (now, *minutes) {
            let mut n = m / u.minutes();
            let edit = ui.add(egui::DragValue::new(&mut n).range(1..=keep_time::MINUTES_MAX / u.minutes()).speed(0.2)).hint("keep_time.number_hint");
            if edit.changed() {
                *minutes = Some(n * u.minutes());
            }
            number = Some(n);
        }
        let mut then = now;
        let of_server = server.unwrap_or(0);
        egui::ComboBox::from_id_salt(id)
            .selected_text(now.word(of_server))
            .width(0.0)
            .show_ui(ui, |ui| {
                let room = server.map(|_| Choice::AsServer);
                for c in room.into_iter().chain(Unit::ALL.map(Choice::For)).chain([Choice::Always]) {
                    ui.selectable_value(&mut then, c, c.word(of_server)).hint(hint);
                }
            })
            .response
            .hint(hint);
        if then != now {
            *minutes = match then {
                Choice::AsServer => None,
                Choice::Always => Some(0),
                Choice::For(u) => {
                    ui.data_mut(|d| d.insert_temp(id, u));
                    Some(keep_time::server_time(number.unwrap_or(FIRST_NUMBER) * u.minutes()))
                }
            };
        }
    });
}

#[cfg(test)]
#[path = "keep_time_tests.rs"]
mod tests;
