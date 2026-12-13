// Child of pages/give_made.rs (#[path]): the Donate page's "Give something you made" (2026-12-12):
// what each step needs before it can go, what is sent, how a chosen file or folder is read, the
// promise's words, the decision after the upload, and that every state of the steps draws.

use super::*;
use humanity_core::credits::SendTo;

fn person(name: &str) -> SendTo {
    SendTo { name: name.into(), key: "ab".repeat(1952) }
}

fn chosen() -> Chosen {
    Chosen { file_name: "aquarium.tar.gz".into(), bytes: vec![1, 2, 3], folder: None }
}

/// The steps filled in, sent to one person.
fn ready() -> Panel {
    Panel {
        open: true,
        setup: GiveSetup { send_to: vec![person("Shaostoul")], ..GiveSetup::default() },
        what: What::Ready(chosen()),
        title: "Live backgrounds".into(),
        agreed: true,
        ..Panel::default()
    }
}

/// Nothing goes until every step is done, and what is still needed is said in step order: the
/// file, its name, the name to show, the promise, and with several receivers which one.
#[test]
fn each_step_says_what_it_still_needs_in_order() {
    let mut p = ready();
    assert_eq!(missing(&p, "Bro"), None, "all done");
    p.agreed = false;
    assert_eq!(missing(&p, "Bro"), Some(t("give_made.need_agree")));
    assert_eq!(missing(&p, ""), Some(t("give_made.need_name")), "My name with no profile name is blank");
    p.title = "  ".into();
    assert_eq!(missing(&p, "Bro"), Some(t("give_made.need_title")));
    p.what = What::Nothing;
    assert_eq!(missing(&p, "Bro"), Some(t("give_made.need_file")), "step 1 comes first");
    let (_tx, rx) = std::sync::mpsc::channel();
    p.what = What::Packing { name: "aquarium".into(), rx };
    assert_eq!(missing(&p, "Bro"), Some(t("give_made.need_packing")));

    let mut p = ready();
    p.name_choice = NameChoice::Other;
    assert_eq!(missing(&p, "Bro"), Some(t("give_made.need_name")), "Another name, left blank");
    p.name_choice = NameChoice::Hidden;
    assert_eq!(missing(&p, ""), None, "Don't show my name needs no name");
    p.setup.send_to.push(person("Someone else"));
    assert_eq!(missing(&p, "Bro"), Some(t("give_made.need_person")), "with two receivers, pick one");
    p.to = Some(1);
    assert_eq!(recipient(&p).map(|s| s.name.as_str()), Some("Someone else"));
    assert_eq!(missing(&p, "Bro"), None);
}

/// WHAT IS NOT YET GIVEN KEEPS THE PHONE'S INSTALL WAITING (src/gui/drafts.rs): words typed, a file
/// chosen, or a gift on its way count; empty steps, and the steps after a finished gift (emptied to
/// the thank-you), do not.
///
/// Seen red 2026-12-12 with `Panel::unsent` answering only for the name: "words about it typed and
/// not sent are something to lose".
#[test]
fn what_is_not_yet_given_counts_as_unsent() {
    assert!(!Panel::default().unsent(), "empty steps hold nothing");
    let thanked = Panel { open: true, sent: Some(person("Shaostoul")), ..Panel::default() };
    assert!(!thanked.unsent(), "a finished gift empties the steps");
    assert!(Panel { about: "Shows the ISS live.".into(), ..Panel::default() }.unsent(), "words about it typed and not sent are something to lose");
    assert!(Panel { other_name: "Bro".into(), ..Panel::default() }.unsent(), "a name typed");
    assert!(Panel { what: What::Ready(chosen()), ..Panel::default() }.unsent(), "a file chosen");
    let (_tx, rx) = std::sync::mpsc::channel();
    let sending = Sending { to: person("Shaostoul"), rx, marker: None, uploaded_at: None };
    assert!(Panel { sending: Some(sending), ..Panel::default() }.unsent(), "a gift on its way");
    assert!(ready().unsent());
}

/// What is sent names the promise ticked and the name as chosen: the profile name, a typed name,
/// or nothing for Don't show my name.
#[test]
fn what_is_sent_names_the_promise_and_the_chosen_name() {
    let mut p = ready();
    p.about = "  Streams of aquariums.  ".into();
    let g = given_of(&p, name_to_show(&p, " Bro ").unwrap());
    assert_eq!((g.agreed.as_str(), g.title.as_str(), g.about.as_str(), g.name.as_str()), (GIVE_AGREEMENT, "Live backgrounds", "Streams of aquariums.", "Bro"));
    p.name_choice = NameChoice::Other;
    p.other_name = "Big brother".into();
    assert_eq!(name_to_show(&p, "Bro").as_deref(), Some("Big brother"));
    p.name_choice = NameChoice::Hidden;
    assert_eq!(name_to_show(&p, "Bro").as_deref(), Some(""));
}

/// A chosen file is taken as it is up to the limit and refused over it, in words that name it; a
/// chosen folder is packed under its own name; an empty folder is said to hold nothing.
#[test]
fn a_chosen_file_or_folder_is_read_or_packed() {
    let tmp = humanity_core::test_temp::dir("give_chosen");
    let file = tmp.path().join("notes.txt");
    std::fs::write(&file, vec![b'x'; 3000]).unwrap();
    let rules = LeaveOut::default();
    let c = read_chosen(&file, &rules, 6 * 1024 * 1024).expect("a file");
    assert_eq!((c.file_name.as_str(), c.bytes.len(), c.folder.is_none()), ("notes.txt", 3000, true));
    let too_big = read_chosen(&file, &rules, 2048).unwrap_err();
    assert!(too_big.contains("notes.txt") && too_big.contains("2 KB"), "{too_big}");

    let folder = tmp.path().join("aquarium");
    std::fs::create_dir_all(folder.join("src")).unwrap();
    std::fs::write(folder.join("src").join("main.rs"), b"fn main() {}").unwrap();
    let c = read_chosen(&folder, &rules, 6 * 1024 * 1024).expect("a folder");
    let f = c.folder.expect("packed as a folder");
    assert_eq!((c.file_name.as_str(), f.name.as_str(), f.files), ("aquarium.tar.gz", "aquarium", 1));

    let empty = tmp.path().join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let nothing = read_chosen(&empty, &rules, 6 * 1024 * 1024).unwrap_err();
    assert!(nothing.contains("empty"), "{nothing}");
}

/// The promise is the agreement: it names the three licences of the parts of HumanityOS, keeps
/// the giver's ownership, and says the record is public, and each licence is a glossary word.
#[test]
fn the_promise_names_the_licences_and_ownership() {
    let all = [t_marked("give_made.promise_1"), t_marked("give_made.promise_2"), t_marked("give_made.promise_3"), t_marked("give_made.promise_4")].join(" ");
    for must in ["[[AGPL]] 3.0 or later", "[[CC BY-SA]] 4.0", "[[CC0]] 1.0", "still own it", "public record", "right to give it"] {
        assert!(all.contains(must), "the promise lost {must:?}: {all}");
    }
}

/// After the upload: send at once when the receiver's key card is here, wait while it is on its
/// way (but not for ever), and give up with the card's reason when there is none or it changed.
#[test]
fn after_the_upload_it_waits_for_the_key_card_then_gives_up() {
    assert_eq!(next_after_upload(None, Duration::ZERO), Next::Send);
    assert_eq!(next_after_upload(Some(Refusal::Fetching), Duration::from_secs(2)), Next::Wait);
    assert_eq!(next_after_upload(Some(Refusal::Fetching), Duration::from_secs(31)), Next::GiveUp(Refusal::Fetching));
    assert_eq!(next_after_upload(Some(Refusal::NoCard), Duration::ZERO), Next::GiveUp(Refusal::NoCard));
    assert_eq!(next_after_upload(Some(Refusal::Changed), Duration::ZERO), Next::GiveUp(Refusal::Changed));
}

/// Every piece of text a frame drew.
fn texts(out: &egui::FullOutput) -> String {
    fn walk(s: &egui::Shape, t: &mut Vec<String>) {
        match s {
            egui::Shape::Text(x) => t.push(x.galley.job.text.clone()),
            egui::Shape::Vec(v) => v.iter().for_each(|y| walk(y, t)),
            _ => {}
        }
    }
    let mut t = Vec::new();
    out.shapes.iter().for_each(|c| walk(&c.shape, &mut t));
    t.join("\n")
}

/// One frame of the section for `p` on a phone-width screen: what was pressed and what it said.
fn frame(p: &mut Panel, view: &View) -> (Option<Asked>, String) {
    let ctx = crate::gui::headless::context();
    let theme = crate::gui::theme::load_theme();
    let mut asked = None;
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(380.0, 2400.0))), ..Default::default() };
    let out = ctx.run_pass(input, |ctx| {
        ctx.root_ui(|root| {
            egui::CentralPanel::default().show(root, |ui| {
                asked = draw(ui, &theme, p, view);
            });
        });
    });
    (asked, texts(&out))
}

fn view() -> View {
    View { signed_in: true, limit: 6 * 1024 * 1024, profile_name: "Bro".into(), own_key: "cd".repeat(1952) }
}

/// Every state of the steps draws with nothing pressed: closed (Start), open with every step and
/// the button naming who it goes to, packing, on its way, and the thank-you.
#[test]
fn every_state_of_the_steps_draws() {
    let (asked, said) = frame(&mut Panel::default(), &view());
    assert!(asked.is_none() && said.contains(t("give_made.start")), "{said}");

    let (asked, said) = frame(&mut ready(), &view());
    assert!(asked.is_none(), "nothing pressed");
    for key in ["give_made.step_what", "give_made.step_about", "give_made.step_name", "give_made.step_promise", "give_made.step_send", "give_made.agree"] {
        assert!(said.contains(t_dyn_test(key)), "{key} not drawn: {said}");
    }
    assert!(said.contains(&tf("give_made.send", &[("name", &"Shaostoul")])), "the button says who it goes to: {said}");
    assert!(said.contains("Shaostoul looks after HumanityOS"), "the intro names the receiver: {said}");

    let mut packing = ready();
    let (_tx, rx) = std::sync::mpsc::channel();
    packing.what = What::Packing { name: "aquarium".into(), rx };
    let (_, said) = frame(&mut packing, &view());
    assert!(said.contains(&tf("give_made.packing", &[("name", &"aquarium")])), "{said}");

    let mut sending = ready();
    let (_tx2, rx2) = std::sync::mpsc::channel();
    sending.sending = Some(Sending { to: person("Shaostoul"), rx: rx2, marker: None, uploaded_at: None });
    let (_, said) = frame(&mut sending, &view());
    assert!(said.contains(&tf("give_made.sending", &[("name", &"Shaostoul")])), "{said}");

    let mut sent = ready();
    sent.sent = Some(person("Shaostoul"));
    let (_, said) = frame(&mut sent, &view());
    assert!(said.contains(t("give_made.thanks_heading")) && said.contains(&tf("give_made.open_chat", &[("name", &"Shaostoul")])), "{said}");
}

/// The receiver giving to themself, or anyone not connected, is told so and Send stays off.
#[test]
fn sending_to_yourself_or_unconnected_is_said() {
    let mut own = view();
    own.own_key = "ab".repeat(1952);
    let (_, said) = frame(&mut ready(), &own);
    assert!(said.contains(t("give_made.yourself")), "{said}");
    let mut offline = view();
    offline.signed_in = false;
    let (_, said) = frame(&mut ready(), &offline);
    assert!(said.contains(t("give_made.not_connected")), "{said}");
}

/// The words of a key, for a list of keys in a test.
fn t_dyn_test(key: &str) -> &'static str {
    humanity_core::i18n::t_dyn(key)
}
