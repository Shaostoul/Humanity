//! The text pinned at a room's top and a short conversation at the list's bottom, on the real Chat
//! page (2026-12-24, docs/design/chat-channels.md section 8).

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;
use crate::gui::{ChatChannel, ChatMessage, ChatPin};
use crate::relay::default_channels;

const SCREEN: egui::Vec2 = egui::vec2(1280.0, 800.0);

struct Page {
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
    screen: egui::Vec2,
}

impl Page {
    /// The chat on #`room` with `text` pinned at its top and `lines` lines from two people.
    fn on(room: &str, text: &str, lines: usize) -> Page {
        crate::config::keep_saves_off_disk();
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        state.go(crate::gui::GuiPage::Chat, crate::gui::How::Replace);
        state.servers.server_url = "https://one.example".into();
        state.chat.chat_channels = vec![ChatChannel { id: room.into(), name: room.into(), pinned_text: text.into(), ..Default::default() }];
        state.chat.chat_active_channel = room.into();
        for i in 0..lines {
            state.chat.chat_messages.push(ChatMessage {
                sender_name: ["Ann", "Ben"][i % 2].into(),
                sender_key: ["ka", "kb"][i % 2].into(),
                content: format!("line number {i}"),
                timestamp_ms: 1_760_000_000_000 + i as u64 * 60_000,
                channel: room.into(),
                ..Default::default()
            });
        }
        let mut page = Page { ctx, theme, state, screen: SCREEN };
        page.settle();
        page
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.screen)), events, ..Default::default() };
        let (theme, state) = (&self.theme, &mut self.state);
        self.ctx.run_pass(input, |ctx| super::super::draw(ctx, theme, state))
    }

    fn settle(&mut self) -> egui::FullOutput {
        for _ in 0..4 {
            self.frame(Vec::new());
        }
        self.frame(Vec::new())
    }

    fn press(&mut self, at: egui::Pos2) -> egui::FullOutput {
        let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
        self.settle()
    }

    /// Where the strip was drawn in the last pass that drew one.
    fn strip(&self) -> egui::Rect {
        self.ctx.data(|d| d.get_temp(egui::Id::unique(RECT_ID))).expect("the strip is drawn")
    }

    fn at(&mut self, words: &str) -> Option<egui::Rect> {
        let out = self.settle();
        find_text_in_shapes(&out.shapes, words).map(|f| f.rect)
    }
}

fn pin(from: &str, words: &str, at: u64) -> ChatPin {
    ChatPin { from_key: from.into(), from_name: from.into(), content: words.into(), original_timestamp: at, pinned_by: "Mod".into(), pinned_at: at }
}

/// WHAT STANDS AT A ROOM'S TOP: its own text; in a room without one, its newest pinned message with
/// who wrote it and how many more there are; nothing in a room with neither, nor in a private
/// conversation. A default channel's text that is still ours is shown by its key (so in the
/// reader's language), an admin's own as they wrote it.
///
/// Seen red 2026-12-24 with the shown one counted among the others: "no text: the newest pinned
/// message / left: (\"newer\", Some(\"Ben\"), 2)".
#[test]
fn what_stands_at_a_rooms_top() {
    let ours = default_channels::get("global").unwrap().pinned_words();
    let mut s = Page::on("global", &ours, 0).state;
    let p = of(&s).expect("the room's text");
    assert!(p.ours && p.by.is_none() && p.more == 0, "ours, from nobody, with nothing more pinned");
    assert_eq!(humanity_core::i18n::plain(&p.words), ours);
    s.chat.chat_channels[0].pinned_text = "Our own words.".into();
    s.chat.chat_pins.insert("global".into(), vec![pin("Ann", "older", 1), pin("Ben", "newer", 2)]);
    let p = of(&s).unwrap();
    assert_eq!((p.words.as_str(), p.ours, p.by.clone(), p.more), ("Our own words.", false, None, 2), "an admin's words, and both pinned messages beside them");
    s.chat.chat_channels[0].pinned_text.clear();
    let p = of(&s).unwrap();
    assert_eq!((p.words.as_str(), p.by.as_deref(), p.more), ("newer", Some("Ben"), 1), "no text: the newest pinned message");
    s.chat.chat_pins.clear();
    assert!(of(&s).is_none(), "nothing pinned, nothing shown");
    s.chat.chat_active_channel = "dm:somebody".into();
    s.chat.chat_pins.insert("dm:somebody".into(), vec![pin("Ann", "private", 1)]);
    assert!(of(&s).is_none(), "a private conversation has none");
}

/// THE TEXT IS ABOVE THE MESSAGES, WHOLE, WITHOUT A PRESS, and a room's few lines stand at the
/// bottom of the list, next to the box you type in, the newest lowest.
///
/// Seen red 2026-12-24 with no room put above the lines: "next to the box: 183 to 205 in 121 to 702".
#[test]
fn the_text_is_on_top_and_a_few_lines_stand_by_the_box() {
    let mut p = Page::on("ship", "Everybody aboard, this room is yours.\nTalk about the whole ship here.", 3);
    let first = p.at("Everybody aboard").expect("its first line is shown");
    let second = p.at("Talk about the whole ship here.").expect("and its second");
    let (oldest, newest) = (p.at("line number 0").expect("the oldest line"), p.at("line number 2").expect("the newest"));
    assert!(first.bottom() <= second.top() + 1.0 && second.bottom() < oldest.top(), "the text, then the lines: {second:?} / {oldest:?}");
    assert!(oldest.top() < newest.top(), "the newest is lowest");
    let list: egui::Rect = p.ctx.data(|d| d.get_temp(egui::Id::unique(super::super::phone::MESSAGES_RECT_ID))).expect("the list");
    assert!(list.bottom() - newest.bottom() < 40.0, "next to the box: {newest:?} in {list:?}");
    assert!(oldest.top() - p.strip().bottom() > 200.0, "and the room is above them: {oldest:?} under {:?}", p.strip());
}

/// A PRESS FOLDS IT TO ONE LINE, ANOTHER OPENS IT, and the fold is kept with these words: when the
/// room's text changes it is shown whole once more.
// A copy that kept the fold whatever the words were went unnoticed until 2026-12-24: the folded line
// holds the new words too, so the strip is measured.
#[test]
fn a_press_folds_it_and_new_words_open_it_again() {
    let mut p = Page::on("ship", "First sentence.\nSecond sentence.", 2);
    let open = p.strip();
    let button = egui::pos2(open.right() - p.theme.spacing_sm - p.theme.font_size_body * 0.5, open.top() + p.theme.spacing_xs + p.theme.font_size_body * 0.5);
    p.press(button);
    assert!(p.strip().height() < open.height() - 10.0, "one line: {:?}, open it was {open:?}", p.strip());
    assert!(p.at("First sentence. Second sentence.").is_some(), "the two lines run on as one");
    assert_eq!(p.state.chat.pinned_folded.keys().collect::<Vec<_>>(), vec!["https://one.example#ship"], "kept for this room of this server");
    // The folded line is a button too.
    let line = p.at("First sentence. Second sentence.").unwrap().center();
    p.press(line);
    assert!((p.strip().height() - open.height()).abs() < 1.0 && p.state.chat.pinned_folded.is_empty(), "open again");
    p.press(button);
    assert!(p.strip().height() < open.height() - 10.0, "folded once more");
    p.state.chat.chat_channels[0].pinned_text = "First sentence.\nA new second sentence.".into();
    assert!(p.at("A new second sentence.").is_some(), "the new words are there");
    assert!((p.strip().height() - open.height()).abs() < 1.0, "and shown whole: {:?}, open it was {open:?}", p.strip());
}

/// A LONG TEXT KEEPS TO A THIRD OF THE ROOM and scrolls there, and in a window too short for both
/// it is one line; the messages have the rest.
///
/// Seen red 2026-12-24 with the whole room allowed ("a third at the most: 61 to 800") and with no
/// window too short ("one line in a short window: 61 to 144.7").
#[test]
fn a_long_text_leaves_the_messages_their_room() {
    let long = (0..60).map(|i| format!("Rule number {i}.")).collect::<Vec<_>>().join("\n");
    let mut p = Page::on("rules", &long, 40);
    let strip = p.strip();
    assert!(strip.height() > 100.0 && strip.height() < SCREEN.y / 3.0 + 40.0, "a third at the most: {strip:?}");
    assert!(p.at("Rule number 0.").is_some() && p.at("Rule number 59.").is_none(), "its start is in sight, its end scrolls");
    assert!(p.at("line number 39").is_some(), "the newest line is in sight");
    p.screen.y = 300.0;
    p.settle();
    p.settle();
    assert!(p.strip().height() < 40.0, "one line in a short window: {:?}", p.strip());
}

/// THE OTHER PINNED MESSAGES are one press away, and a web address in an admin's words is a link.
///
/// Seen red 2026-12-24 with the press opening nothing ("it opens the pinned messages") and with the
/// address drawn as plain words (left: [], right: ["https://example.org/plans"]).
#[test]
fn more_pinned_messages_open_and_an_address_is_a_link() {
    let mut p = Page::on("ship", "The plans: https://example.org/plans for everybody.", 2);
    p.state.chat.chat_pins.insert("ship".into(), vec![pin("Ann", "meet at noon", 1), pin("Ben", "bring boots", 2)]);
    let link = p.at("https://example.org/plans").expect("the address is words of its own");
    let button = p.at(&tn("chat.pinned_text.more", 2, &[])).expect("the button counts them");
    p.press(button.center());
    assert!(p.state.chat.chat_pins_open, "it opens the pinned messages");
    p.state.chat.chat_pins_open = false;
    p.settle();
    let at = link.center();
    let click = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    p.frame(vec![egui::Event::PointerMoved(at)]);
    p.frame(vec![click(true)]);
    let out = p.frame(vec![click(false)]);
    let opened: Vec<String> = out.platform_output.commands.iter().filter_map(|c| match c { egui::OutputCommand::OpenUrl(o) => Some(o.url.clone()), _ => None }).collect();
    assert_eq!(opened, vec!["https://example.org/plans"]);
}
