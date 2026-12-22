//! Child of gui/pages/orgs.rs (#[path]): the organisation door's two controls (rung 0, D4 and D5 of
//! docs/reference/research/2026-12-08-org-round8/design.md). The accept card's box, ticked by
//! default, says whether this app gives the organisation's members passes at all; the "Updates from
//! members" section (the Me tab) turns the door off for the whole organisation, one member, or a
//! former member who can still send. A change here goes into `door_todo`, which engine/org_door.rs
//! applies (the record at once, the relay's rows over the connection). The website's twin is
//! web/pages/orgs-app.js (`drawDoor`, the accept card's box).

use egui::RichText;
use humanity_core::i18n::{t, tf};
use humanity_protocol::org::{OrgState, Shown};
use humanity_protocol::pq_crypto::ORG_PASS_ALL;

use super::{shown_word, when, OrgsPage};
use crate::gui::org_door;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};

/// A Unix day as the page writes dates.
fn day_word(day: i64) -> String {
    when((day.max(0) as u64) * 86_400_000)
}

/// The accept card's box (D4), and the day the inviter's pass ends when this app holds it.
pub(super) fn accept_box(ui: &mut egui::Ui, theme: &Theme, page: &mut OrgsPage, org_id: &str, inviter_hex: &str, inviter: &str) {
    ui.checkbox(&mut page.door_box, t("orgs.door.box")).hint("orgs.door.box_hint");
    let held = page.door_live.today.and_then(|today| page.door().and_then(|r| r.held_for(org_id, inviter_hex, today)).map(|h| h.until));
    if let Some(until) = held {
        ui.label(RichText::new(tf("orgs.door.box_until", &[("inviter", &inviter.to_string()), ("when", &day_word(until))])).size(theme.font_size_small).color(theme.text_muted()));
    }
}

/// "Updates from members" (D5): the whole organisation's switch, each member's, and the former
/// members whose pass from me still holds with no removal row standing at my server.
pub(super) fn draw_door(ui: &mut egui::Ui, theme: &Theme, st: &OrgState, me: &[u8], page: &mut OrgsPage) {
    let Some(rec) = page.door().cloned() else { return };
    let org = st.org_id.clone();
    let name_of = |key: &[u8]| shown_word(&Shown::Named { did: humanity_protocol::did::did_for_pubkey(key), name: st.member(key).and_then(|m| m.name.clone()), role: None });
    ui.add_space(theme.spacing_md);
    ui.label(RichText::new(t("orgs.door.title")).size(theme.font_size_heading).color(theme.accent()));
    widgets::body_hint(ui, theme, t("orgs.door.intro"));
    let mut whole = !rec.off.contains(&(org.clone(), ORG_PASS_ALL.to_string()));
    if ui.checkbox(&mut whole, t("orgs.door.whole")).hint("orgs.door.whole_hint").changed() {
        page.door_todo.push((org.clone(), ORG_PASS_ALL.to_string(), !whole));
    }
    if whole {
        ui.indent("door_members", |ui| {
            for m in st.members.values().filter(|m| m.key.as_slice() != me) {
                let who = hex::encode(&m.key);
                let mut on = !rec.off.contains(&(org.clone(), who.clone()));
                if ui.checkbox(&mut on, name_of(&m.key)).hint("orgs.door.member_hint").changed() {
                    page.door_todo.push((org.clone(), who, !on));
                }
            }
        });
    }
    let today = page.door_live.today;
    let former: Vec<(String, i64)> = today
        .map(|today| {
            rec.given
                .iter()
                .filter(|((o, w), g)| o == &org && g.until >= today && !rec.is_off(o, w) && !page.door_live.removal_rows.contains(&g.serial))
                .filter(|((_, w), _)| hex::decode(w).is_ok_and(|k| org_door::is_lost(st, &k)))
                .map(|((_, w), g)| (w.clone(), g.until))
                .collect()
        })
        .unwrap_or_default();
    if let Some(latest) = former.iter().map(|(_, u)| *u).max() {
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(tf("orgs.door.former_title", &[("when", &day_word(latest))])).color(theme.text_primary()));
        widgets::body_hint(ui, theme, t("orgs.door.former_intro"));
        for (who, until) in former {
            let key = hex::decode(&who).unwrap_or_default();
            ui.horizontal(|ui| {
                ui.label(RichText::new(humanity_core::i18n::aside(name_of(&key), day_word(until))).color(theme.text_secondary()));
                if widgets::Button::secondary(t("orgs.door.former_off")).hint("orgs.door.former_off_hint").show(ui, theme) {
                    page.door_todo.push((org.clone(), who.clone(), true));
                }
            });
        }
    }
    if page.door_live.full {
        ui.label(RichText::new(t("orgs.door.full")).size(theme.font_size_small).color(theme.warning()));
    }
    if today.is_some() && page.door_live.budget_out == today {
        ui.label(RichText::new(t("orgs.door.budget")).size(theme.font_size_small).color(theme.warning()));
    }
}

/// "Send my pass again" on a member's row (D4, v16, the restored install; BUG-508): my pass for
/// that member goes in its own note at once (engine/org_door.rs `send_pass_again`, through
/// `pass_again_todo`). The website's twin is the Members tab's button in web/pages/orgs-app.js.
pub(super) fn send_again(ui: &mut egui::Ui, theme: &Theme, page: &mut OrgsPage, org: &str, who_hex: &str) {
    if page.door().is_none() {
        return;
    }
    if widgets::Button::secondary(t("orgs.door.send_again")).hint("orgs.door.send_again_hint").show(ui, theme) {
        page.pass_again_todo.push((org.to_string(), who_hex.to_string()));
    }
}

/// The members this device cannot reach yet (no pass of theirs held) and the day by which, at the
/// latest, their renewal reaches it (D4, LV14; BUG-508), named as the directory shows them to me.
pub(super) fn draw_unreached(ui: &mut egui::Ui, theme: &Theme, st: &OrgState, named: &[Shown], page: &OrgsPage) {
    let Some(rec) = page.door() else { return };
    let unreached = rec.unreached_until(&st.org_id);
    if unreached.is_empty() {
        return;
    }
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("orgs.door.unreached_title")).color(theme.text_primary()).strong());
        widgets::body_hint(ui, theme, t("orgs.door.unreached_intro"));
        for (who, day) in unreached {
            let did = hex::decode(&who).map(|k| humanity_protocol::did::did_for_pubkey(&k)).unwrap_or_default();
            let shown = named.iter().find(|s| matches!(s, Shown::Named { did: d, .. } if *d == did)).map_or_else(|| t("orgs.private_person").to_string(), shown_word);
            ui.label(RichText::new(tf("orgs.door.unreached_line", &[("who", &shown), ("when", &day_word(day))])).size(theme.font_size_small).color(theme.text_secondary()));
        }
    });
}
