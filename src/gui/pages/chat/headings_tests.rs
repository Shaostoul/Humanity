//! The headings over rooms (headings.rs): what stands under what, in which order.

use super::*;

fn room(id: &str, heading: &str) -> ChatChannel {
    ChatChannel { id: id.into(), name: id.into(), heading: heading.into(), ..Default::default() }
}

/// ROOMS UNDER ONE HEADING STAND TOGETHER, below the rooms without one, and the heading is drawn once,
/// over the first of them that is shown; a heading all of whose rooms are hidden is not drawn.
///
/// Seen red 2026-12-24 with the heading over each of its rooms ("[The ship] town-1") and with a hidden
/// room counted as shown (left: .., "[Corner] tea").
#[test]
fn rooms_stand_together_under_their_heading() {
    let rooms = [room("global", ""), room("ship", "The ship"), room("tea", "Corner"), room("town-1", "The ship"), room("feedback", "")];
    let drawn = |shown: &dyn Fn(&ChatChannel) -> bool| -> Vec<String> {
        grouped(&rooms, shown).into_iter().map(|(i, h)| format!("{}{}", h.map_or(String::new(), |h| format!("[{h}] ")), rooms[i].id)).collect()
    };
    assert_eq!(drawn(&|_| true), ["global", "feedback", "[The ship] ship", "town-1", "[Corner] tea"]);
    assert_eq!(drawn(&|r| r.id != "ship" && r.id != "tea"), ["global", "feedback", "[The ship] town-1"]);
}

/// A HEADING WE GIVE READS IN THE PERSON'S LANGUAGE, an admin's own as it was written.
///
/// Seen red 2026-12-24 with the word's key not looked up: left: "", right: "The ship".
#[test]
fn a_heading_of_ours_is_translated() {
    let ours = crate::relay::default_channels::all().iter().find_map(|c| c.heading.as_deref()).expect("a default room stands under a heading");
    let english = crate::relay::default_channels::english(ours);
    assert_eq!(crate::relay::default_channels::heading_key(english), Some(ours));
    assert_eq!(words(english), humanity_core::i18n::t_dyn(ours));
    assert_eq!(words("Corner"), "Corner");
}
