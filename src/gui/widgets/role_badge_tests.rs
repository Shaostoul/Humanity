// Child of widgets/role_badge.rs (#[path]): what each role's badge says. That the chat's member list
// and a person's card draw it: gui/pages/chat/right_panel_tests.rs.

use super::*;

fn made(id: &str, label: &str, color: &str) -> RoleDef {
    RoleDef { id: id.into(), label: label.into(), color: color.into(), ..Default::default() }
}

/// THE OWNER HAS A BADGE OF THEIR OWN (BUG-766), and so has a role the server made itself: its first
/// letter in its own colour. Whoever has no role has none, and nothing is ever a "?".
#[test]
fn every_role_says_what_it_is() {
    let theme = crate::gui::theme::load_theme();
    let words = |k: &str| humanity_core::i18n::t_dyn(k).to_string();
    let owner = of(&theme, &[], "owner").expect("the owner has a badge");
    assert_eq!((owner.letter.as_str(), owner.color, owner.words.clone()), ("O", theme.badge_owner(), words("chat.role_badge.owner")));
    for (role, letter) in [("admin", "A"), ("mod", "M"), ("moderator", "M"), ("verified", "V"), ("donor", "D"), (" Owner", "O")] {
        assert_eq!(of(&theme, &[], role).map(|b| b.letter), Some(letter.to_string()), "{role}");
    }
    let roles = [made("admin", "Admin", "#E57373"), made("donor", "Supporter", "#FFD54F"), made("shipwright", "Shipwright", "#112233")];
    let admin = of(&theme, &roles, "admin").unwrap();
    assert_eq!((admin.color, admin.words), (color("#E57373").unwrap(), words("chat.role_badge.admin")), "the server's own colour for it");
    assert_eq!(of(&theme, &roles, "donor").unwrap().letter, "S", "a role given another name goes by it");
    let own = of(&theme, &roles, "shipwright").expect("a role the server made itself has a badge");
    assert_eq!((own.letter.as_str(), own.color), ("S", color("#112233").unwrap()));
    assert!(own.words.contains("Shipwright"), "{}", own.words);
    for none in ["", "member", "unverified", "muted", "gone"] {
        assert_eq!(of(&theme, &roles, none), None, "{none:?}");
    }
    assert_eq!(color("#12345é"), None, "a colour that is none is nobody's");
}
