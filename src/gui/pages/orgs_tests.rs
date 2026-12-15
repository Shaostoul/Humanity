//! The Organisations page's actions, end to end without drawing (docs/design/organisations.md).

use super::*;
use humanity_protocol::org::Refusal;

fn page_for(seed: &[u8; 32]) -> (OrgsPage, Vec<u8>) {
    let pk = crate::net::keys::IdentityKeys::from_seed(seed).unwrap().public_key();
    (OrgsPage::with_store(OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(seed).unwrap(), None), &hex::encode(&pk)), pk)
}

/// An invitation travels as text and works only when the invitee accepts: the organiser's app
/// makes it, the invitee's app finds it addressed to them, nobody is a member until the invitee
/// signs, and the acceptance text makes them one in the organiser's app.
///
/// Red first, 2026-11-14: with `open_text` looking for invites to anyone (`i.who == me` dropped),
/// a third person's app offered the invitation ("only the invitee is offered it" failed).
#[test]
fn an_invitation_travels_as_text_and_works_only_when_accepted() {
    let (s_owner, s_guest, s_other) = ([1u8; 32], [2u8; 32], [3u8; 32]);
    let (mut a, owner_pk) = page_for(&s_owner);
    let (mut b, guest_pk) = page_for(&s_guest);
    let (mut c, other_pk) = page_for(&s_other);
    let org_id = a.found(&crate::net::keys::IdentityKeys::from_seed(&s_owner).unwrap(), "Cart crew", "Saturdays", Directory::Members).expect("founds");
    let (inv, refused) = a.sign(&crate::net::keys::IdentityKeys::from_seed(&s_owner).unwrap(), &org_id, Act::Invite { who: guest_pk.clone(), role: org::MEMBER.into(), until: now_ms() + 86_400_000 }).unwrap();
    assert_eq!(refused, None);
    let inv_id = inv.object_id().unwrap().to_hex();
    let text = a.invite_text(&org_id, &inv_id).expect("the invitation's text");

    c.open_text(&text, &other_pk).unwrap();
    assert_eq!(c.pending_invite, None, "only the invitee is offered it");
    let (opened, added) = b.open_text(&format!("Join us! {text}"), &guest_pk).unwrap();
    assert_eq!((opened.as_str(), added), (org_id.as_str(), 2), "the founding and the invitation");
    assert_eq!(b.pending_invite, Some((org_id.clone(), inv_id.clone())));
    assert!(a.state_of(&org_id).unwrap().member(&guest_pk).is_none(), "nobody joins by being invited");

    let (forged, refused) = c.sign(&crate::net::keys::IdentityKeys::from_seed(&s_other).unwrap(), &org_id, Act::Accept { invite: inv_id.clone() }).unwrap();
    assert_eq!(refused, Some(Refusal::NotTheInvitee));
    a.open_text(&org::bundle_text(&org_id, &[forged]), &owner_pk).unwrap();
    assert!(a.state_of(&org_id).unwrap().member(&other_pk).is_none());

    let (acc, refused) = b.sign(&crate::net::keys::IdentityKeys::from_seed(&s_guest).unwrap(), &org_id, Act::Accept { invite: inv_id }).unwrap();
    assert_eq!(refused, None);
    a.open_text(&org::bundle_text(&org_id, &[acc]), &owner_pk).unwrap();
    let st = a.state_of(&org_id).unwrap();
    assert!(st.member(&guest_pk).is_some(), "the acceptance makes them a member");
    assert_eq!(st.members.len(), 2);

    // The latest, shared back, brings the new member's app up to date.
    let latest = a.latest_text(&org_id).unwrap();
    b.open_text(&latest, &guest_pk).unwrap();
    assert_eq!(b.state_of(&org_id).unwrap().members.len(), 2);
}

/// Every act and every refusal has its words: no line of the record shows a raw key. Rung 3c,
/// 2026-12-10: an event and an empty announcement (refused as over_limit) added; before their words
/// were in en.json, "a raw key in the record" failed on `orgs.act.event`.
#[test]
fn every_line_of_the_record_has_words() {
    let (s_owner, s_guest) = ([1u8; 32], [2u8; 32]);
    let (mut a, owner_pk) = page_for(&s_owner);
    let guest_pk = crate::net::keys::IdentityKeys::from_seed(&s_guest).unwrap().public_key();
    let org_id = a.found(&crate::net::keys::IdentityKeys::from_seed(&s_owner).unwrap(), "Club", "", Directory::Members).unwrap();
    let acts = [
        Act::Invite { who: guest_pk.clone(), role: org::MEMBER.into(), until: now_ms() + 1000 },
        Act::RoleSet { role: Role { id: "driver".into(), name: "Driver".into(), rank: 20, perms: vec![] } },
        Act::Assign { who: guest_pk.clone(), role: "driver".into() },
        Act::Remove { who: guest_pk.clone() },
        Act::RoleDrop { role: "driver".into() },
        Act::Listing { name: "Me".into(), level: Listing::Members },
        Act::Settings { name: Some("Club two".into()), about: None, directory: None },
        Act::Leave,
        Act::Withdraw { invite: "0".repeat(64) },
        Act::Accept { invite: "0".repeat(64) },
        Act::Event {
            event: org::OrgEvent {
                id: "ca".repeat(16),
                title: "Cart day".into(),
                day: Some("2027-01-30".into()),
                last_day: None,
                at: None,
                until: None,
                repeat: None,
                repeat_until: None,
                place: None,
                details: None,
                color: None,
                cancelled: false,
            },
        },
        Act::Announce { id: "a0".repeat(16), text: String::new(), withdrawn: false },
    ];
    for act in acts {
        a.sign(&crate::net::keys::IdentityKeys::from_seed(&s_owner).unwrap(), &org_id, act).unwrap();
    }
    let st = a.state_of(&org_id).unwrap().clone();
    for (line, actor, subject) in st.audit_log_for(&owner_pk).unwrap() {
        let words = log_words(&st, &line, &actor, subject.as_ref());
        assert!(!words.contains("orgs."), "a raw key in the record: {words}");
    }
    for r in [
        Refusal::Malformed, Refusal::BeforeFounding, Refusal::NotAMember, Refusal::LacksPermission, Refusal::RankTooLow,
        Refusal::NoSuchRole, Refusal::AlreadyMember, Refusal::NoSuchInvite, Refusal::NotTheInvitee, Refusal::InviteUsed,
        Refusal::InviteWithdrawn, Refusal::InviteExpired, Refusal::InviterCannot, Refusal::RemovedSince, Refusal::OwnerStays,
        Refusal::BuiltInRole, Refusal::OverLimit,
    ] {
        assert!(humanity_core::i18n::has(&format!("orgs.refused.{}", r.word())), "no words for {}", r.word());
    }
    let book = a.book().unwrap().clone();
    for p in &book.permissions {
        assert!(humanity_core::i18n::has(&format!("orgs.perm.{}", p.replace('.', "_"))), "no words for the permission {p}");
    }
}

#[test]
fn role_ids_and_times() {
    assert_eq!(role_id_from("Treasurer"), "treasurer");
    assert_eq!(role_id_from("Cart Driver 2"), "cart_driver_2");
    assert_eq!(role_id_from("  !! "), "");
    assert_eq!(when(0), "1970-01-01 00:00");
    assert_eq!(when(1_800_000_000_000), "2027-01-15 08:00");
}

/// COMING UP (rung 3d): an organisation's page lists its next three events, a called-off one struck
/// through, and "Open in the Calendar" opens the one Calendar on that event's day with this
/// organisation ticked on. Seen red with `draw` dropping the click (`open_in_calendar` never taken):
/// "in the Calendar" found the page the test began on (Title). And with `open_day` not ticking the
/// organisation: "with the Choir ticked on" failed.
#[test]
fn coming_up_opens_the_calendar_on_that_day_with_the_organisation_shown() {
    use crate::gui::calendar_orgs::tests::{all_day, org_of_two, person, seed, share};
    let (mut me, mut bo) = (person(91), person(92));
    let choir = org_of_two(&mut bo, &mut me, "Choir");
    // Days from today on the computer's own clock (the card's), so the test never goes stale.
    let today = humanity_protocol::calendar::local_day(now_ms() as i64, &crate::gui::pages::calendar::zone_offset);
    let date = |n: i64| humanity_protocol::calendar::date_string(today + n);
    let mut off = all_day('2', "Called off", &date(3));
    off.cancelled = true;
    for ev in [all_day('1', "Rehearsal", &date(2)), off, all_day('3', "Concert", &date(9)), all_day('4', "Party", &date(20))] {
        bo.chat.orgs_page.sign(&seed(&bo), &choir, Act::Event { event: ev }).unwrap();
    }
    share(&bo, &mut me, &choir);
    me.tools.calendar.set_shown(&choir, false);
    me.chat.orgs_page.view = View::Org;
    me.chat.orgs_page.selected = Some(choir.clone());

    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let size = egui::vec2(1280.0, 1600.0);
    let frame = |me: &mut GuiState, events: Vec<egui::Event>| {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), events, ..Default::default() };
        ctx.run_pass(input, |ctx| draw(ctx, &theme, me))
    };
    let texts = |out: &egui::FullOutput| {
        let mut found: Vec<(String, egui::Rect)> = Vec::new();
        fn visit(shape: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
            match shape {
                egui::Shape::Text(t) => out.push((t.galley.text().to_string(), t.galley.rect.translate(t.pos.to_vec2()))),
                egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, out)),
                _ => {}
            }
        }
        for cs in &out.shapes {
            visit(&cs.shape, &mut found);
        }
        found
    };
    for _ in 0..3 {
        frame(&mut me, Vec::new());
    }
    let out = frame(&mut me, Vec::new());
    let shown = texts(&out);
    let has = |s: &str| shown.iter().any(|(w, _)| w == s);
    assert!(has(t("orgs.coming_up")) && has("Rehearsal") && has("Called off") && has("Concert"), "the next three");
    assert!(!has("Party"), "and no more");
    let opens: Vec<egui::Rect> = shown.iter().filter(|(w, _)| w == t("orgs.open_in_calendar")).map(|(_, r)| *r).collect();
    assert_eq!(opens.len(), 3, "one Open in the Calendar for each");
    let pos = opens.into_iter().min_by(|a, b| a.top().total_cmp(&b.top())).unwrap().center();
    let m = egui::Modifiers::default();
    frame(&mut me, vec![egui::Event::PointerMoved(pos)]);
    frame(&mut me, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(&mut me, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    assert_eq!(me.shell.active_page, crate::gui::GuiPage::Calendar, "in the Calendar");
    let (y, mo, d) = humanity_protocol::calendar::civil_from_days(today + 2);
    assert_eq!((me.tools.cal_year, me.tools.cal_month, me.tools.cal_selected_day), (y as i32, mo, d), "on the rehearsal's day");
    assert!(me.tools.calendar.shows(&choir), "with the Choir ticked on");
}
