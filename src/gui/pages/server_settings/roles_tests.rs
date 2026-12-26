// Child of pages/server_settings/roles.rs: the list of roles and the one shown, drawn headless and pressed as an admin
// would.

use super::*;
use crate::gui::pages::apps::tests::{count, exact};
use crate::gui::pages::server_settings::contents::tests::{connected_as, frames, said, Shown as Page_};

const TALL: Vec2 = Vec2::new(1600.0, 2600.0);

fn role(id: &str, label: &str, built_in: bool) -> RoleDef {
    RoleDef { id: id.into(), label: label.into(), color: "#4FC3F7".into(), built_in, can_upload: true, can_image_share: true, can_voice: true, ..Default::default() }
}

/// Roles, as an admin, on a server with the three it came with and one of its own, called Helper.
fn at_roles() -> (Page_, std::sync::mpsc::Receiver<String>) {
    let (mut p, sent) = connected_as("admin", TALL);
    p.state.chat.chat_roles = vec![role("unverified", "Unverified", true), role("verified", "Verified", true), role("mod", "Moderator", true), role("helper", "Helper", false)];
    if let Some(s) = p.state.servers.server_settings.as_mut() {
        (s.image_sharing_enabled, s.voice_channels_enabled) = (true, true);
    }
    p.state.servers.server_settings_page.topic = "roles".into();
    (p, sent)
}

fn may(key: &str, what: &str) -> &'static str {
    t_dyn(&format!("server_settings.roles.may.{key}.{what}"))
}

/// A SWITCH SAYS IN WORDS WHAT PEOPLE CAN DO, AND SAVE SENDS THE WHOLE ROLE, its upload limits too, so that none falls
/// back; one press puts it back. (The switch the roles table had as an "Edit ship" column until 2026-12-25.)
/// Seen red 2026-12-25 with nothing kept from before the Save.
#[test]
fn a_switch_is_saved_with_the_whole_role_and_put_back() {
    let (mut p, sent) = at_roles();
    p.press(t("server_settings.roles.verified"));
    let out = p.settled();
    assert!(exact(&out, may("ship", "off")) && exact(&out, may("calls", "on")) && exact(&out, t("save_row.all_saved")), "{:?}", said(&out));
    p.press(may("ship", "name"));
    assert!(exact(&p.settled(), may("ship", "on")));
    assert!(frames(&sent, "role_upsert").is_empty(), "nothing is sent before Save");
    p.press(t("common.save"));
    let told = frames(&sent, "role_upsert");
    let was = role("verified", "Verified", true);
    assert_eq!(told, [role_limits::upsert_frame(&RoleDef { can_edit_ship: true, ..was.clone() })]);
    assert_eq!(p.status(), &StatusLine::done(tf("server_settings.roles.saved", &[("name", &t("server_settings.roles.verified"))])));
    p.press(t("save_row.put_back"));
    assert_eq!(frames(&sent, "role_upsert"), [role_limits::upsert_frame(&was)], "as it was before the Save");
}

/// ON SAYS SO WHEN IT DOES NOTHING: a role may send pictures, but the whole server's switch is off, or the role may
/// send nothing at all.
/// Seen red 2026-12-25 with no reason said.
#[test]
fn a_switch_that_does_nothing_says_why() {
    let (mut p, _sent) = at_roles();
    p.press(t("server_settings.roles.verified"));
    assert!(exact(&p.settled(), may("pictures", "on")));
    p.press(may("send", "name"));
    let out = p.settled();
    assert!(exact(&out, t("server_settings.roles.not_sending")) && !exact(&out, may("pictures", "on")), "{:?}", said(&out));
    p.press(may("send", "name"));
    p.state.servers.server_settings.as_mut().expect("set").image_sharing_enabled = false;
    assert!(exact(&p.settled(), t("server_settings.roles.not_here")));
}

/// THE WHOLE SERVER'S SWITCHES are the first thing shown, and are sent as the server's settings.
/// Seen red 2026-12-25 with "off for everybody" said as "on".
#[test]
fn the_whole_server_has_switches_of_its_own() {
    let (mut p, sent) = at_roles();
    assert!(exact(&p.settled(), may("calls", "server_on")), "{:?}", said(&p.settled()));
    p.press(may("calls", "name"));
    assert!(exact(&p.settled(), may("calls", "server_off")));
    p.press(t("common.save"));
    let told = frames(&sent, "server_settings_update");
    assert_eq!((told.len(), told[0]["settings"]["voice_channels_enabled"].as_bool().or(told[0]["voice_channels_enabled"].as_bool())), (1, Some(false)), "{told:?}");
}

/// A NEW ROLE starts from one that is there, under a name of its own that no other has, and is shown once the server
/// has made it.
/// Seen red 2026-12-25 with a new role made as one of the server's first five.
#[test]
fn a_new_role_is_made_and_shown() {
    let (mut p, sent) = at_roles();
    p.press(t("server_settings.roles.new"));
    p.press(t("server_settings.roles.make"));
    assert!(frames(&sent, "role_upsert").is_empty(), "not without a name");
    p.state.chat.new_role_draft.label = " Helper ".into();
    p.press(t("server_settings.roles.make"));
    let told = frames(&sent, "role_upsert");
    let got = |k: &str| told[0]["role"][k].clone();
    assert_eq!((told.len(), got("id"), got("label"), got("built_in"), got("can_voice")), (1, "helper-2".into(), "Helper".into(), false.into(), true.into()), "{told:?}");
    p.state.chat.chat_roles.push(role("helper-2", "Helper two", false));
    assert_eq!(count(&p.settled(), "Helper two"), 3, "in the list, and open: over its page, and in the box for its name");

    for (name, id) in [("Garden Friends!", "garden-friends"), ("老师", "role"), ("  Admin ", "admin-2"), ("member", "member-2")] {
        assert_eq!(new_id(name, &p.state.chat.chat_roles), id, "{name:?}");
    }
}

/// DELETE ASKS FIRST, and a role the server came with has none. A role without a name is not saved, and what was typed
/// stays.
/// Seen red 2026-12-25 with the first press doing it.
#[test]
fn a_role_of_ones_own_is_deleted_after_a_yes() {
    let (mut p, sent) = at_roles();
    let delete = |name: &str| tf("server_settings.roles.delete", &[("name", &name)]);
    p.press(t("server_settings.roles.verified"));
    assert!(!exact(&p.settled(), &delete(t("server_settings.roles.verified"))));
    p.press("Helper");
    p.state.chat.roles_drafts.insert("helper".into(), RoleDef { label: "  ".into(), ..role("helper", "Helper", false) });
    p.press(t("common.save"));
    assert_eq!(p.status(), &StatusLine::problem(t("server_settings.roles.no_name")));
    assert!(p.state.chat.roles_drafts.contains_key("helper") && frames(&sent, "role_upsert").is_empty());
    p.press(t("save_row.put_back"));

    p.press(&delete("Helper"));
    assert!(exact(&p.settled(), &tf("server_settings.roles.delete_sure", &[("name", &"Helper")])) && frames(&sent, "role_delete").is_empty());
    p.press(t("server_settings.roles.delete_yes"));
    let told = frames(&sent, "role_delete");
    assert_eq!((told.len(), told[0]["id"].as_str()), (1, Some("helper")));
}

/// A ROLE IS CALLED WHAT THE ADMINS CALL IT; the ones a server came with have this app's word until they are renamed.
/// Seen red 2026-12-25 with a first role's new name not used.
#[test]
fn a_role_has_the_name_its_admins_gave_it() {
    let mut roles = vec![role("unverified", "Unverified", true), role("mod", "Gardener", true), role("helper", "Helper", false)];
    assert_eq!(name_of(&roles, "mod"), "Gardener");
    assert_eq!(name_of(&roles, "helper"), "Helper");
    for none in ["", "member", "user", "muted", "unverified"] {
        assert_eq!(name_of(&roles, none), t("server_settings.page.role_member"), "{none:?}");
    }
    roles[1].label = "Moderator".into();
    assert_eq!(name_of(&roles, "moderator"), t("server_settings.page.role_moderator"));
}
