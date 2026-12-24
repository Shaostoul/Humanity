//! The owner's editor (books.rs), pressed as a person presses it, without a window. The books are the
//! invented ones of scripts/tests/fixtures/server-books-v1.json; the rules of each press are held to the
//! website's by crates/humanity-protocol/src/server_books_edit_tests.rs.

use super::*;
use crate::gui::pages::money::tests::{sample, show_sample};

/// An owner whose server publishes the sample, with one payment written down since.
pub(crate) fn owner_with_sample(state: &mut GuiState) {
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[1; 32]);
    state.profile.profile_public_key = "ab".repeat(32);
    show_sample(state);
    if state.governance.books.own.is_none() {
        let mut b = sample();
        b.entries.push(Entry { id: "e-draft".into(), date: "2026-12-01".into(), name: "A longer cable".into(), amount: "19.50".into(), ..b.entries[5].clone() });
        state.governance.books.edit(b);
    }
}

/// The panel drawn as `role`; `click` is pressed on the last frame, wherever its words are.
fn frame(state: &mut GuiState, role: &str, click: Option<&str>) -> egui::FullOutput {
    frame_at(1100.0, state, role, click)
}

fn frame_at(width: f32, state: &mut GuiState, role: &str, click: Option<&str>) -> egui::FullOutput {
    // The day the sample was made for, so what is due does not change with the calendar.
    crate::gui::pages::calendar::set_today_for_tests(Some((2026, 12, 22)));
    let theme = crate::gui::theme::load_theme();
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    theme.apply_to_egui(&ctx);
    let mut out: Option<egui::FullOutput> = None;
    for i in 0..3 {
        let mut events = Vec::new();
        if let (Some(words), 2) = (click, i) {
            let p = crate::gui::screen_surface::find_text_in_shapes(&out.as_ref().unwrap().shapes, words).unwrap_or_else(|| panic!("nothing says \"{words}\"")).rect.center();
            let button = |pressed| egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
            events = vec![egui::Event::PointerMoved(p), button(true), button(false)];
        }
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 9000.0))), time: Some(i as f64 / 60.0), events, ..Default::default() };
        out = Some(ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw(ui, &theme, state, role)));
        }));
    }
    out.unwrap()
}

fn shows(state: &mut GuiState, role: &str, words: &str) -> bool {
    crate::gui::screen_surface::find_text_in_shapes(&frame(state, role, None).shapes, words).is_some()
}

/// ON A PHONE every button and line of the editor is whole and inside the screen: a book's button that does
/// not fit beside the others moves to the next row, and never breaks its title letter by letter
/// (2026-12-23, seen in the picture of the page).
#[test]
fn on_a_phone_the_editor_fits_and_no_button_is_broken_up() {
    let mut s = GuiState::default();
    owner_with_sample(&mut s);
    for book in ["running", "coin"] {
        s.servers.admin_console.books.picked = book.into();
        let out = frame_at(412.0, &mut s, "owner", None);
        for k in &sample().books {
            let at = widgets::tint_section::texts_at(&out, &k.title);
            assert!(!at.is_empty() && at.iter().all(|r| r.height() < 60.0), "{}: {at:?}", k.title);
        }
        for c in &out.shapes {
            let r = c.shape.visual_bounding_rect();
            assert!(!r.is_finite() || r.max.x <= 413.0, "{book}: something runs past the edge, to {}: {:?}", r.max.x, c.shape);
        }
    }
}

/// THE WORDS A READER MAY TAKE FOR A PROMISE ABOUT A COIN are found whole, whatever their capitals, and
/// never inside another word; Chinese writes no spaces, so its words are found anywhere.
#[test]
fn a_promise_is_noticed_and_other_words_are_not() {
    let list = "funds, going to, will, safe, 支持";
    assert_eq!(watched("It Funds the work and is going\nto grow", list), ["funds"]);
    assert_eq!(watched("I am going to sell. WILL you?", list), ["going to", "will"]);
    assert!(watched("William refunds a willing friend, safely", list).is_empty());
    assert_eq!(watched("这个代币支持项目", list), ["支持"]);
    assert!(watched("", list).is_empty() && watched("a, b", " , ").is_empty());
}

/// ONLY THE OWNER IS GIVEN THE EDITOR. An admin reads one line saying whose it is, and nothing to press.
#[test]
fn an_admin_is_told_it_is_the_owners() {
    let mut s = GuiState::default();
    owner_with_sample(&mut s);
    assert!(shows(&mut s, "admin", t("books_admin.owner_only")));
    assert!(!shows(&mut s, "admin", t("books_admin.add_cost")));
    assert!(shows(&mut s, "owner", t("books_admin.add_cost")));
    assert!(shows(&mut s, "owner", t("books_admin.warning")), "what to leave out is said before anything is typed");
}

/// PUBLISH IS ONLY UNDER THE PAGE AS OTHERS WILL SEE IT: the editor itself has no Publish, its preview
/// shows the Money part with the line written since, and with nothing new there is nothing to preview.
#[test]
fn publish_is_only_under_the_page_as_others_will_see_it() {
    let mut s = GuiState::default();
    owner_with_sample(&mut s);
    assert!(widgets::tint_section::texts_at(&frame(&mut s, "owner", None), t("books_admin.publish")).is_empty(), "no Publish beside the editor");
    frame(&mut s, "owner", Some(t("books_admin.preview")));
    assert!(s.servers.admin_console.books.preview);
    let out = frame(&mut s, "owner", None);
    for words in [t("books.title"), "Running the example server", t("books_admin.stays")] {
        assert!(crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).is_some(), "{words}");
    }
    assert_eq!(widgets::tint_section::texts_at(&out, t("books_admin.publish")).len(), 1);
    frame(&mut s, "owner", Some(t("books_admin.back_to_edit")));
    assert!(!s.servers.admin_console.books.preview);

    s.governance.books.discard();
    assert!(!shows(&mut s, "owner", t("books_admin.unpublished")));
    assert!(widgets::tint_section::texts_at(&frame(&mut s, "owner", None), t("books_admin.preview")).is_empty(), "nothing new, nothing to publish");
}

/// WHAT FALLS DUE IS OFFERED, NEVER WRITTEN BY ITSELF: the overdue email is offered with its usual
/// amount; drawing the page writes nothing; Paid fills the form in and writes nothing either; the form's
/// own button writes the payment and moves the item on a month.
#[test]
fn what_falls_due_is_offered_and_written_only_when_the_owner_says_so() {
    let mut s = GuiState::default();
    owner_with_sample(&mut s);
    s.governance.books.discard();
    let before = s.governance.books.working();
    assert!(shows(&mut s, "owner", t("books_admin.due_title")));
    assert_eq!(s.governance.books.working(), before, "nothing is written by the calendar");

    frame(&mut s, "owner", Some(t("books_admin.paid")));
    let Some(Form::Entry(e, true)) = s.servers.admin_console.books.form.clone() else { panic!("the form is open") };
    assert_eq!((e.name.as_str(), e.amount.as_str(), e.date.as_str()), ("Email", "3.5", "2026-11-30"), "with its usual amount and its day");
    assert_eq!(s.governance.books.working(), before, "still nothing written");

    let out = frame(&mut s, "owner", None);
    let add = widgets::tint_section::texts_at(&out, t("books_admin.add"));
    assert_eq!(add.len(), 1);
    frame(&mut s, "owner", Some(t("books_admin.add")));
    let after = s.governance.books.working();
    assert_eq!(after.entries.len(), before.entries.len() + 1);
    assert_eq!(after.items.iter().find(|i| i.id == "i-mail").unwrap().next_due, "2026-12-30");
    assert!(s.servers.admin_console.books.form.is_none());
}

/// A line that is not right stays open with the reason in plain words, and nothing is written; every
/// reason the rules can give has its words.
#[test]
fn a_line_that_is_not_right_says_why_and_is_not_written() {
    let mut s = GuiState::default();
    owner_with_sample(&mut s);
    let before = s.governance.books.working();
    let line = Entry { id: String::new(), amount: "ten".into(), ..before.entries[5].clone() };
    s.servers.admin_console.books.form = Some(Form::Entry(line.clone(), false));
    s.servers.admin_console.books.picked = "running".into();
    assert!(!do_edit(&mut s, &before, &Edit::SaveEntry { line, pays: false }, desk::today()));
    assert!(shows(&mut s, "owner", t("books.problem_amount")));
    assert!(s.servers.admin_console.books.form.is_some(), "what was typed is still there");
    assert_eq!(s.governance.books.working(), before);
    for code in ["too_many", "too_big", "shape", "id", "words", "amount", "date", "link", "no_book", "no_item", "kind", "replaced", "missing", "changed", "mark", "not_empty", "coin_book", "coin_note", "coin_line"] {
        let key = format!("books.problem_{code}");
        assert_ne!(t_dyn(&key), key, "{code} has no words");
    }
}

/// THE OWNER SAYS WHAT KIND OF INCOME A LINE IS, chosen from data/donate/income_kinds.json, with none chosen
/// beforehand; without one it is not written. A cost, a trade and a promotion are not asked.
#[test]
fn the_owner_says_what_kind_of_income_a_line_is() {
    let mut s = GuiState::default();
    owner_with_sample(&mut s);
    let kinds = income_kinds();
    assert!(kinds.len() >= 4, "the file is read: {kinds:?}");
    let word = |k: &str| t_dyn(&format!("books_admin.{k}")).to_string();
    let asked = |s: &mut GuiState| shows(s, "owner", t("books_admin.kind"));
    let shut = |s: &mut GuiState| s.servers.admin_console.books.form = None;
    s.servers.admin_console.books.picked = "running".into();
    frame(&mut s, "owner", Some(&word("add_cost")));
    assert!(!asked(&mut s), "a cost has none");
    shut(&mut s);
    frame(&mut s, "owner", Some(&word("add_income")));
    assert!(asked(&mut s));
    let out = frame(&mut s, "owner", None);
    for k in &kinds {
        assert!(!widgets::tint_section::texts_at(&out, kind_words(k).0).is_empty(), "{k} is offered");
        assert!(widgets::tint_section::texts_at(&out, t_dyn(&kind_words(k).1)).is_empty(), "{k} is not chosen for the owner");
    }
    let Some(Form::Item(i)) = s.servers.admin_console.books.form.clone() else { panic!("the form is open") };
    let i = Item { name: "Its part of a sale".into(), paid_to_or_by: "Sample Shop".into(), amount: "1".into(), ..i };
    let before = s.governance.books.working();
    assert!(!do_edit(&mut s, &before, &Edit::SaveItem { line: i.clone() }, desk::today()));
    assert!(shows(&mut s, "owner", t("books.problem_kind")));

    s.servers.admin_console.books.form = Some(Form::Item(i));
    frame(&mut s, "owner", Some(kind_words("commission").0));
    let Some(Form::Item(i)) = s.servers.admin_console.books.form.clone() else { panic!("the form is open") };
    assert_eq!(i.kind, "commission");
    assert!(shows(&mut s, "owner", t("books.kind_commission_what")), "what it means, under the buttons");
    assert!(do_edit(&mut s, &before, &Edit::SaveItem { line: i }, desk::today()));
    assert!(shows(&mut s, "owner", &format!("Sample Shop: Its part of a sale. {}. {}", t("books_admin.in"), kind_words("commission").0)));

    // A payment of a coin's fee is asked the same; what is not income there is not.
    s.servers.admin_console.books.picked = "coin".into();
    for (press, is) in [("add_received", true), ("add_paid", false), ("add_sold", false), ("add_promotion", false)] {
        frame(&mut s, "owner", Some(&word(press)));
        assert_eq!(asked(&mut s), is, "{press}");
        shut(&mut s);
    }

    // A kind this app's list lacks stays on the line, shown as chosen.
    let mut line = s.governance.books.working().items.iter().find(|i| i.id == "i-tips").unwrap().clone();
    line.kind = "raffle".into();
    s.servers.admin_console.books.form = Some(Form::Item(line));
    let out = frame(&mut s, "owner", None);
    assert_eq!(widgets::tint_section::texts_at(&out, t("books.kind_unknown")).len(), 1);
    assert_eq!(widgets::tint_section::texts_at(&out, t("books.kind_unknown_what")).len(), 1);
}

/// A COIN'S BOOK IS WRITTEN APART: it is offered trades and paid promotions and no regular lines, and the
/// server's own book is offered neither. The promotion's form asks for the account it appeared in, says
/// not to name a private person without asking, and says the list does not stand in for the post's own
/// words. Its currency is never taken for dollars.
#[test]
fn a_coins_book_is_offered_its_own_lines() {
    let mut s = GuiState::default();
    owner_with_sample(&mut s);
    let (only_coin, never_coin) = (["add_promotion", "add_bought", "add_sold"], ["add_cost", "add_income"]);
    let word = |k: &str| t_dyn(&format!("books_admin.{k}")).to_string();
    for (book, there, not) in [("coin", &only_coin[..], &never_coin[..]), ("running", &never_coin[..], &only_coin[..])] {
        s.servers.admin_console.books.picked = book.into();
        assert!(there.iter().all(|k| shows(&mut s, "owner", &word(k))), "{book}: {there:?}");
        assert!(!not.iter().any(|k| shows(&mut s, "owner", &word(k))), "{book}: {not:?}");
    }
    s.servers.admin_console.books.picked = "coin".into();
    frame(&mut s, "owner", Some(&word("add_promotion")));
    let Some(Form::Entry(e, false)) = s.servers.admin_console.books.form.clone() else { panic!("the form is open") };
    assert!(e.promotion && e.currency.is_empty(), "no currency is chosen for the owner");
    assert!(shows(&mut s, "owner", &word("promoted_in")) && shows(&mut s, "owner", &word("post_must_say")));
    assert_eq!(t("books_admin.promoted_in_hint"), "Use the name of the account or group where it appeared. Ask a private person before naming them.");

    let before = s.governance.books.working();
    let line = Entry { name: "A video".into(), paid_to_or_by: "Sample Channel".into(), amount: "0.5".into(), ..e };
    assert!(!do_edit(&mut s, &before, &Edit::SaveEntry { line: line.clone(), pays: false }, desk::today()), "an amount of nothing in particular");
    assert!(do_edit(&mut s, &before, &Edit::SaveEntry { line: Entry { currency: "sol".into(), ..line }, pays: false }, desk::today()));
    assert_eq!(s.governance.books.working().entries.last().unwrap().currency, "SOL");
}
