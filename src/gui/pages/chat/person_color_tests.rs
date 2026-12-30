// Child of chat/person_color.rs (#[path]): whose colour a name is drawn in, and the badge after it. All five seen
// red 2026-12-25 with the color taken from the name and not the key, the words around a name in its color too, and
// no room kept for the badge.

use super::*;
use crate::gui::pages::chat::{right_panel, rows};
use crate::gui::theme::{load_theme, Theme};
use crate::gui::{ChatUser, GuiState, LineOrigin, ReplyContext};

const ANN: &str = "a1a1";
const OTHER: &str = "b2b2";

fn line_of(key: &str, name: &str, words: &str) -> ChatMessage {
    ChatMessage { sender_key: key.into(), sender_name: name.into(), content: words.into(), timestamp: "12:00".into(), timestamp_ms: 1_000, channel: "global".into(), ..Default::default() }
}

/// Every run of one colour in every text `draw` puts on the screen, with where the text stands and its galley's size.
fn drawn(state: &mut GuiState, draw: impl Fn(&mut egui::Ui, &Theme, &mut GuiState)) -> Vec<(String, Color32, egui::Rect)> {
    fn walk(s: &egui::Shape, out: &mut Vec<(String, Color32, egui::Rect)>) {
        match s {
            egui::Shape::Text(t) => {
                let job = &t.galley.job;
                for section in &job.sections {
                    let (from, to) = (section.byte_range.start.0, section.byte_range.end.0);
                    out.push((job.text[from..to].to_string(), section.format.color, t.visual_bounding_rect()));
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let (ctx, theme) = (crate::gui::headless::context(), load_theme());
    let mut out = Vec::new();
    for _ in 0..2 {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 900.0))), ..Default::default() };
        let full = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| draw(ui, &theme, state));
            })
        });
        out.clear();
        full.shapes.iter().for_each(|c| walk(&c.shape, &mut out));
    }
    out
}

fn room(state: &mut GuiState, lines: Vec<ChatMessage>) -> Vec<(String, Color32, egui::Rect)> {
    state.chat.chat_active_channel = "global".into();
    state.chat.chat_messages = lines;
    drawn(state, |ui, theme, state| rows::draw(ui, theme, state, "global", None))
}

fn ink(all: &[(String, Color32, egui::Rect)], words: &str) -> Color32 {
    all.iter().find(|(t, ..)| t == words).unwrap_or_else(|| panic!("{words:?} is drawn: {all:?}")).1
}

/// A NAME IS IN ITS PERSON'S COLOUR, BY THEIR KEY: another name keeps it, the same name under another key has
/// another; a bot's is the words' own; and somebody quoted has theirs there too.
#[test]
fn a_name_keeps_its_persons_colour() {
    let (theme, mut gs) = (load_theme(), GuiState::default());
    let own = |key: &str| theme.people().name(did::hue_of_key(key));
    assert_ne!(own(ANN), own(OTHER), "two people of two colours");
    let mut answer = line_of(OTHER, "Ann", "no, I am");
    answer.reply_to = Some(ReplyContext { sender_key: ANN.into(), sender_name: "Robin".into(), preview: "I am Ann".into(), ..Default::default() });
    let all = room(&mut gs, vec![line_of(ANN, "Ann", "I am Ann"), answer, line_of(ANN, "Robin the new", "so I took another name"), line_of("bot_weather", "Weather", "rain")]);
    let anns: Vec<Color32> = all.iter().filter(|(t, ..)| t == "Ann").map(|l| l.1).collect();
    assert_eq!(anns, [own(ANN), own(OTHER)], "one name, two people");
    assert_eq!(ink(&all, "Robin the new"), own(ANN), "a new name keeps the colour");
    assert_eq!(ink(&all, "Robin"), own(ANN), "and so does somebody quoted");
    assert_eq!(ink(&all, "Weather"), theme.text_strong(), "a bot is no one person");
    assert_ne!(ink(&all, "I am Ann"), own(ANN), "the words keep their own ink");
}

/// Lines from another server go by that server and the name on them, as one key stands for everybody there; the
/// app's own words and the server's have no colour.
#[test]
fn a_line_from_another_server_goes_by_its_name_there() {
    let mut there = line_of("fed:9f9f", "Ann (Far away)", "hello");
    there.origin_server = "9f9f".into();
    let (one, two) = (hue_of_line(&there), hue_of_line(&ChatMessage { sender_name: "Ben (Far away)".into(), ..there.clone() }));
    assert_eq!(one, Some(did::hue_of("fed:9f9f:Ann (Far away)")));
    assert_ne!(one, two);
    let server = ChatMessage { origin: LineOrigin::Server, ..line_of("", "", "welcome") };
    assert_eq!((hue_of_line(&server), hue_of_line(&line_of("", "Nobody", "hm")), hue_of_key("bot_x")), (None, None, None));
}

/// THE LIST OF PEOPLE HAS THE SAME COLOUR AS THE MESSAGES, whether a row has the key or only the id; somebody
/// blocked has none, and a bot keeps the words' ink.
#[test]
fn the_list_of_people_agrees_with_the_messages() {
    let id = did::code_of(&did::fingerprint_of_text(ANN));
    assert_eq!(hue_of_row(&id, "", false), hue_of_key(ANN));
    assert_eq!(hue_of_row("", ANN, false), hue_of_key(ANN));
    assert_eq!(hue_of_row(&id, "bot_x", true), None);

    let (theme, mut gs) = (load_theme(), GuiState::default());
    let person = |name: &str, key: &str, status: &str| ChatUser { name: name.into(), public_key: key.into(), role: String::new(), status: status.into() };
    gs.chat.chat_users = vec![person("Ann", ANN, "online"), person("Sleeping", OTHER, "offline")];
    gs.chat.chat_members_collapsed = false;
    let all = drawn(&mut gs, right_panel::draw_right_panel);
    assert_eq!(ink(&all, "Ann"), theme.people().name(did::hue_of_key(ANN)));
    assert_eq!(ink(&all, "Sleeping"), theme.people().away(did::hue_of_key(OTHER)), "nearly grey while offline");
}

/// WHAT SOMEBODY IS ON THIS SERVER STANDS RIGHT AFTER THEIR NAME ON THEIR WORDS, as in the list (a verified
/// person's own badge, not the sent mark): between the name and the time, on neither. Not on lines from another
/// server, whose roles are its own, nor on the rows that go on from one before.
#[test]
fn a_role_has_its_badge_after_the_name() {
    let mut gs = GuiState::default();
    gs.chat.chat_users = vec![ChatUser { name: "Ann".into(), public_key: ANN.into(), role: "verified".into(), status: "online".into() }];
    let theme = load_theme();
    let letter = crate::gui::widgets::role_badge::of(&theme, &[], "verified").expect("a verified person has a badge").letter;
    let mut far = line_of(ANN, "Ann (Far away)", "from afar");
    far.origin_server = "9f9f".into();
    let all = room(&mut gs, vec![line_of(ANN, "Ann", "one"), line_of(ANN, "Ann", "two"), line_of(OTHER, "Ben", "three"), far]);
    let badges: Vec<egui::Rect> = all.iter().filter(|(t, ..)| *t == letter).map(|l| l.2).collect();
    assert_eq!(badges.len(), 1, "one, on Ann's first row: {all:?}");
    let name = all.iter().find(|(t, ..)| t == "Ann").expect("her name").2;
    let time = all.iter().find(|(t, _, r)| t == "12:00" && (r.center().y - badges[0].center().y).abs() < 10.0).expect("her time").2;
    assert!((badges[0].center().y - name.top()).abs() < theme.name_size * 1.5, "level with her name: {badges:?} {name:?}");
    assert!(badges[0].right() < time.left(), "before the time: {badges:?} {time:?}");
    // Without the badge her time stands further left by its room.
    gs.chat.chat_users.clear();
    let plain = room(&mut gs, vec![line_of(ANN, "Ann", "one")]);
    let at = plain.iter().find(|(t, ..)| t == "12:00").expect("the time").2;
    assert!(time.left() - at.left() >= badges[0].width(), "the badge has room of its own: {time:?} and {at:?}");
}

/// The words round a name keep their order in every language's own sentence, and the name alone is in colour.
#[test]
fn a_sentence_colours_the_name_alone() {
    let (own, ink) = (Color32::from_rgb(1, 2, 3), Color32::from_rgb(4, 5, 6)); // theme-exempt: two colours to tell apart
    let job = sentence("chat_find.from", "Ann", &[], 12.0, own, ink);
    assert_eq!(job.text, humanity_core::i18n::tf("chat_find.from", &[("name", &"Ann")]));
    let named: Vec<&str> = job.sections.iter().filter(|s| s.format.color == own).map(|s| &job.text[s.byte_range.start.0..s.byte_range.end.0]).collect();
    assert_eq!(named, ["Ann"]);
}
