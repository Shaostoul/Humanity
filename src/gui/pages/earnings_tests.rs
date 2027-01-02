//! The Earnings page, drawn without a window over the made-up list both apps are held to.

use super::*;
use crate::gui::earnings_store::Keep;
use crate::gui::screen_surface::find_text_in_shapes;

const SAVED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/earnings-v1.json"));

struct Page {
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
    width: f32,
}

impl Page {
    fn with(items: Vec<Entry>, width: f32) -> Page {
        let (ctx, theme) = (crate::gui::headless::context(), crate::gui::theme::load_theme());
        crate::gui::install_fonts(&ctx);
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
        state.profile.profile_public_key = "ab12cd34".into();
        state.tools.earnings = Keep::in_memory_for("ab12cd34", items);
        open_for_test(None, None);
        Page { ctx, theme, state, width }
    }

    fn saved(width: f32) -> Page {
        let saved: serde_json::Value = serde_json::from_str(SAVED).unwrap();
        Page::with(serde_json::from_value(saved["items"].clone()).unwrap(), width)
    }

    /// The coins over two wallets and a year.
    fn coins(width: f32) -> Page {
        let saved: serde_json::Value = serde_json::from_str(SAVED).unwrap();
        Page::with(serde_json::from_value(saved["coins"]["items"].clone()).unwrap(), width)
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> Vec<egui::epaint::ClippedShape> {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(self.width, 4000.0))), events, ..Default::default() };
        let (theme, state) = (&self.theme, &mut self.state);
        self.ctx.run_pass(input, |ctx| draw(ctx, theme, state)).shapes
    }

    fn says(&mut self, words: &str) -> bool {
        self.frame(vec![]);
        let shapes = self.frame(vec![]);
        find_text_in_shapes(&shapes, words).is_some()
    }

    fn press(&mut self, words: &str) {
        self.frame(vec![]);
        let shapes = self.frame(vec![]);
        let at = find_text_in_shapes(&shapes, words).unwrap_or_else(|| panic!("no {words:?}")).rect.center();
        let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
    }
}

#[test]
fn each_button_starts_an_entry_of_today_and_opens_it() {
    for (word, kind, unit, who) in [
        ("earnings.add_in", Kind::In, MONEY, "earnings.who_in"),
        ("earnings.add_cost", Kind::Cost, MONEY, "earnings.who_cost"),
        ("earnings.add_coins", Kind::Sold, "", "earnings.who_sold"),
    ] {
        let mut page = Page::with(Vec::new(), 1280.0);
        assert!(page.says(t("earnings.empty")));
        page.press(t_dyn(word));
        let e = page.state.tools.earnings.items[0].clone();
        assert_eq!((e.kind, e.unit.as_str(), e.day), (kind, unit, date_string(today_day())));
        assert!(page.says(t_dyn(who)) && page.says(t(if kind == Kind::Sold { "earnings.lacks_coins" } else { "earnings.lacks_amount" })), "{word}: open, and it says what it lacks");
    }
}

#[test]
fn a_year_shows_its_sums_and_its_entries_on_a_computer_and_a_phone() {
    for width in [1280.0, 390.0] {
        let mut page = Page::saved(width);
        open_for_test(None, Some("2027"));
        for words in ["$170.01", "$20", "$34.59", "$21", "Example Launcher", "$50.01 (0.25 SOL)", t("earnings.lacks_worth")] {
            assert!(page.says(words), "{width}: {words}");
        }
        assert!(page.says(&tn("earnings.unfinished", 6, &[])), "{width}");
        open_for_test(None, Some("2026"));
        assert!(page.says("$110.50") && !page.says("Example Launcher"), "{width}: another year");
    }
}

/// In a row nothing lies on top of anything, also where no amount is known yet (seen in the app's pictures, 2027-01-01).
#[test]
fn an_entry_without_an_amount_has_its_words_beside_each_other() {
    for width in [1280.0, 390.0] {
        let mut page = Page::saved(width);
        open_for_test(None, Some("2027"));
        page.frame(vec![]);
        let shapes = page.frame(vec![]);
        let at = |words: &str| find_text_in_shapes(&shapes, words).unwrap_or_else(|| panic!("no {words:?}")).rect;
        let (name, day) = (at("Worth what?"), at("1 April 2027"));
        assert!(!name.intersects(day), "{width}: {name:?} {day:?}");
    }
}

/// The entries nobody named stand as "No name yet", so the sales are told by what they brought.
#[test]
fn coins_sold_tell_their_gain_and_the_open_one_where_they_came_from() {
    for width in [1280.0, 390.0] {
        let mut page = Page::coins(width);
        open_for_test(None, Some("2027"));
        let (sum, long) = (gain_words(7567), gain_words(5000));
        for words in ["gain $75.67", "gain $53.33", "loss $10", t("earnings.gift_gain"), "Launcher to Exchange"] {
            assert!(page.says(words), "{width}: {words}");
        }
        assert!(page.says(&tf("earnings.gain_year", &[("sum", &sum), ("long", &long)])), "{width}");
        let id = page.state.tools.earnings.items[6].id.clone();
        open_for_test(Some(&id), Some("2027"));
        assert!(page.says("0.2 SOL came from") && page.says(&tf("earnings.missing", &[("coins", &"0.05 SOL")])), "{width}: open");
    }
}

#[test]
fn a_coin_entry_changes_its_kind_and_asks_only_what_that_kind_needs() {
    let mut page = Page::with(Vec::new(), 1280.0);
    page.press(t("earnings.add_coins"));
    assert!(page.says(t("earnings.worth_sold")) && page.says(t("earnings.cut")));
    page.press(t("earnings.kind_moved"));
    assert_eq!(page.state.tools.earnings.items[0].kind, Kind::Moved);
    assert!(page.says(t("earnings.wallet_into")) && !page.says(t("earnings.cut")) && !page.says(t("earnings.who_sold")));
    page.press(t("earnings.kind_waiting"));
    assert!(page.says(t("earnings.who_waiting")) && !page.says(t("earnings.wallet")));
}

/// The last year brought a fee in coins: the page asks until an entry says what was left on its last day.
#[test]
fn the_end_of_a_year_asks_what_was_left_unclaimed_until_it_is_written_down() {
    let last = humanity_core::text::prefix(&date_string(today_day()), 4).parse::<i32>().unwrap() - 1;
    let end = if date_string(today_day()).ends_with("-12-31") { last + 1 } else { last };
    let fee = Entry { id: "a".repeat(32), what: "commission".into(), day: format!("{end}-03-01"), amount: "1".into(), unit: "SOL".into(), worth: "100".into(), ..Entry::default() };
    for (word, amount) in [("earnings.year_end_none", "0"), ("earnings.year_end_add", "")] {
        let mut page = Page::with(vec![fee.clone()], 1280.0);
        page.press(t_dyn(word));
        let e = page.state.tools.earnings.items[1].clone();
        assert_eq!((e.kind, e.day, e.unit.as_str(), e.amount.as_str()), (Kind::Waiting, format!("{end}-12-31"), "SOL", amount));
        assert!(!page.says(t_dyn(word)), "{word}: asked once");
    }
}

/// The button writes the year as one file that holds the tables, tells where, and never writes over the one before.
#[test]
fn a_year_is_saved_as_one_file_for_a_tax_adviser() {
    let dir = super::super::earnings_save::folder();
    let _ = std::fs::remove_dir_all(&dir);
    let mut page = Page::saved(1280.0);
    open_for_test(None, Some("2027"));
    page.press(t("earnings.save"));
    page.press(t("earnings.save"));
    let (first, second) = (dir.join("earnings-2027.zip"), dir.join("earnings-2027-2.zip"));
    assert!(page.says("earnings-2027-2.zip"));
    assert!(page.says("2027-02-01 transfer"), "the list names files that are not on this device");
    let raw = std::fs::read(&first).unwrap();
    assert_eq!(raw, std::fs::read(&second).unwrap());
    // Every file in it is stored as it is, so its words can be read in the raw bytes.
    let holds = |words: &str| raw.windows(words.len()).any(|w| w == words.as_bytes());
    for words in ["Everything.csv", "Example Launcher", "Commission", "Coins sold or spent.csv", "Earnings of 2027", "50.01"] {
        assert!(holds(words), "{words}");
    }
    open_for_test(None, None);
    page.state.tools.earnings.items.clear();
    assert!(!page.says(t("earnings.save")), "nothing to save in an empty year");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A file chosen is kept with the open entry, a copy of it can be saved, it goes into the year's file, and it leaves the
/// entry only after a yes. One that cannot be read is told.
#[test]
fn a_file_is_kept_with_its_entry_and_leaves_it_only_after_a_yes() {
    let dir = super::super::earnings_save::folder();
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("bill.pdf"), b"a bill of 24.99").unwrap();
    let bill = Entry { who: "Example Hosting".into(), amount: "24.99".into(), ..new_entry(Kind::Cost, "2027-02-03".into(), 0, 1) };
    let id = bill.id.clone();
    let mut page = Page::with(vec![bill], 1280.0);
    open_for_test(Some(&id), Some("2027"));
    assert!(page.says(t("earnings.file_add")) && !page.says(t("earnings.files")));
    keep_files(&mut page.state, &[dir.join("bill.pdf"), dir.join("not there.pdf")]);
    assert!(page.says(t("earnings.files")) && page.says("bill.pdf") && page.says("not there.pdf was not kept"));
    page.press(t("earnings.file_save"));
    assert_eq!(std::fs::read(dir.join("bill-2.pdf")).unwrap(), b"a bill of 24.99", "nothing is written over");
    page.press(t("earnings.save"));
    let raw = std::fs::read(dir.join("earnings-2027.zip")).unwrap();
    let holds = |words: &str| raw.windows(words.len()).any(|w| w == words.as_bytes());
    assert!(holds("Proofs/2027-02-03 bill.pdf") && holds("a bill of 24.99") && !page.says("2027-02-03 bill.pdf"));
    let files = |page: &Page| page.state.tools.earnings.items[0].files.len();
    for (answer, left) in [("earnings.keep", 1), ("earnings.delete_yes", 0)] {
        page.press(t("earnings.file_remove"));
        assert_eq!(files(&page), 1, "asked first");
        assert!(page.says(&tf("earnings.file_ask", &[("name", &"bill.pdf")])));
        page.press(t_dyn(answer));
        assert_eq!(files(&page), left, "{answer}");
    }
    page.state.tools.earnings.items[0].files = (0..FILES_MAX).map(|n| humanity_protocol::earnings::Proof { id: format!("{n:032}"), name: format!("{n}.pdf") }).collect();
    assert!(page.says(&tf("earnings.files_full", &[("max", &FILES_MAX)])) && !page.says(t("earnings.file_add")));
    page.press(t("earnings.delete"));
    assert!(page.says(t("earnings.files_go_too")));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_deletion_is_asked_about_first() {
    let mut page = Page::saved(1280.0);
    let id = page.state.tools.earnings.items[1].id.clone();
    open_for_test(Some(&id), Some("2027"));
    page.press(t("earnings.delete"));
    assert_eq!(page.state.tools.earnings.items.len(), 12);
    page.press(t("earnings.keep"));
    page.press(t("earnings.delete"));
    page.press(t("earnings.delete_yes"));
    assert_eq!(page.state.tools.earnings.items.len(), 11);
    assert!(page.state.tools.earnings.items.iter().all(|e| e.id != id));
}

#[test]
fn locked_it_shows_nothing_of_the_list() {
    let mut page = Page::saved(1280.0);
    page.state.identity.identity_keys = None;
    assert!(page.says(t("earnings.locked")) && !page.says(t("earnings.add_in")) && !page.says("$170.01"));
}
