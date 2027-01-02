//! Server Settings > The server's books (2026-12-22, docs/design/money-page.md): where a server's owner
//! writes down what the server costs, what comes in, and what was paid, and publishes it as the Money
//! part of the Donate page.
//!
//! For the OWNER only: the server takes books from nobody else (src/relay/storage/server_books.rs), and
//! an admin is told so in one line. Everything typed here stays on this device, sealed
//! (src/gui/server_books.rs), until the owner looks at the page as others will see it and presses
//! Publish: there is no way to publish without that look. The rules of each press are
//! humanity_protocol::server_books_edit's, so what an owner holds is always something that could be
//! published, and a published line is only ever marked.
//!
//! The operator, 2026-12-22: "We could show like, what are recurring costs and a history." So a regular
//! item that has come due is offered with "Paid" (or "Received") and its usual amount filled in, and
//! nothing is ever written down by the calendar alone.
//!
//! NO RECEIPTS: there is no place to attach a file, and the page asks for names, addresses, order numbers
//! and card numbers to be left out, because a published line stays for good.
//!
//! The website's twin is web/pages/server-settings-books.js.

use egui::RichText;
use humanity_core::i18n::{self, t, t_dyn, tf};
use humanity_protocol::calendar::{date_string, parse_date};
use humanity_protocol::server_books::{
    self as rules, amount_words, grouped, holdings_of, paid_entry, Book, Books, Entry, Every, Holding, Item, List, Problem, Way,
};
use humanity_protocol::server_books_edit::{apply, Edit};

use crate::gui::pages::money::{self, day_words, entry_amount, entry_mark, held_after_words, item_amount, item_when, kind_words, post_words, trade_words};
use crate::gui::server_books::{self as desk, Published, Said, Shown};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, AlertKind, Hint, TouchField};
use crate::gui::GuiState;

/// How many payments the list shows at a time.
const LINES_AT_A_TIME: usize = 20;

/// The line being written.
#[derive(Debug, Clone, PartialEq)]
pub enum Form {
    Book(Book),
    Item(Item),
    /// `pays`: it is the regular item's next payment.
    Entry(Entry, bool),
    /// An entry that is a trade of the coin its book is about: both sides, and what is held after it.
    Trade(Entry),
    Holding(Holding),
}

/// What the editor holds between frames (`GuiState.servers.admin_console.books`). The books themselves
/// are in `GuiState.governance.books`.
#[derive(Debug, Default)]
pub struct Editor {
    /// The book being looked at.
    pub picked: String,
    pub form: Option<Form>,
    /// Why the last press did nothing, in words.
    pub problem: Option<String>,
    /// The page as others will see it is open, with Publish under it.
    pub preview: bool,
    view: money::View,
    /// "Forget my changes" was pressed once.
    forget: bool,
    lines: usize,
}

/// Why a line is refused, in words.
pub fn problem_words(p: &Problem) -> String {
    t_dyn(&format!("books.problem_{}", p.code)).to_string()
}

/// A line's own id: ten hex digits, which among two thousand lines is one of a kind.
fn new_id() -> String {
    humanity_core::text::prefix(&crate::gui::mine_tasks::new_id(), 10).to_string()
}

/// Draw the panel. `role` is this person's role on the server.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, role: &str) {
    widgets::section_header(ui, theme, t("books_admin.title"));
    line(ui, theme, t("books_admin.explainer"));
    ui.add_space(theme.spacing_sm);
    if !crate::net::roles::is_owner_role(role) {
        line(ui, theme, t("books_admin.owner_only"));
        return;
    }
    if state.identity.identity_keys.is_none() {
        line(ui, theme, t("books.unlock_first"));
        return;
    }
    desk::sync(state);
    desk::poll(state, ui.ctx());
    match &state.governance.books.shown {
        Shown::Waiting => {
            line(ui, theme, t("books_admin.asking"));
            return;
        }
        // The owner's own app does not write over what it could not read.
        Shown::Refused => {
            line(ui, theme, t("books.page_refused"));
            return;
        }
        Shown::Nothing | Shown::Here(_) => {}
    }
    widgets::alert(ui, theme, AlertKind::Warning, t("books_admin.warning"));
    ui.add_space(theme.spacing_sm);
    kept_where(ui, theme, state);

    let today = desk::today();
    let working = state.governance.books.working();
    let mut press = None;
    let busy = state.governance.books.is_publishing();
    ui.add_enabled_ui(!busy, |ui| {
        if state.servers.admin_console.books.preview {
            preview(ui, theme, state, &working, today);
        } else {
            press = edit(ui, theme, state, &working, today);
        }
    });
    if let Some(e) = press {
        do_edit(state, &working, &e, today);
    }
    said(ui, theme, state);
    desk::save_if_changed(state);
}

/// Words that wrap.
fn line(ui: &mut egui::Ui, theme: &Theme, words: &str) {
    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(theme.text_secondary())).wrap());
}

/// Whether this device could read and keep the owner's copy, when it could not.
fn kept_where(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    use humanity_core::sealed_file::Problem as File;
    let b = &state.governance.books;
    let words = match (&b.file_problem, &b.not_saved) {
        (_, Some((_, why))) => tf("books_admin.not_saved", &[("why", why)]),
        (Some(File::KeptAside(path)), _) => tf("books_admin.kept_aside", &[("path", &path.display())]),
        (Some(File::Unreadable(why)), _) => tf("books_admin.unreadable", &[("why", why)]),
        (None, None) => return,
    };
    widgets::alert(ui, theme, AlertKind::Error, &words);
    ui.add_space(theme.spacing_sm);
}

/// Make one change to the owner's copy. The form closes when it was made; the reason shows when not.
pub(crate) fn do_edit(state: &mut GuiState, working: &Books, e: &Edit, today: i64) -> bool {
    let published = state.governance.books.published().map(|p| p.books.clone()).unwrap_or_default();
    let id = new_id();
    let ed = &mut state.servers.admin_console.books;
    match apply(working, &published, e, &id, today) {
        Ok(after) => {
            if matches!(e, Edit::SaveBook { line } if line.id.is_empty()) {
                ed.picked = id;
            }
            if matches!(e, Edit::SaveBook { .. } | Edit::SaveItem { .. } | Edit::SaveEntry { .. } | Edit::SaveHolding { .. }) {
                ed.form = None;
            }
            ed.problem = None;
            if after != *working {
                state.governance.books.edit(after);
            }
            true
        }
        Err(p) => {
            ed.problem = Some(problem_words(&p));
            false
        }
    }
}

/// How the last Publish went.
fn said(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    let b = &state.governance.books;
    let (words, colour) = match (&b.said, b.is_publishing()) {
        (_, true) => (t("books_admin.publishing").to_string(), theme.text_secondary()),
        (Some(Said::Published), _) => (tf("books_admin.published", &[("address", &address(state))]), theme.success()),
        (Some(Said::Failed(why)), _) => (why.clone(), theme.warning()),
        (None, _) => return,
    };
    ui.add_space(theme.spacing_sm);
    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_body).color(colour)).wrap());
}

/// The page's address on this server, for people to share.
fn address(state: &GuiState) -> String {
    format!("{}/money", state.servers.server_url.trim_end_matches('/'))
}

// ── The page as others will see it, and Publish ─────────────────────────────────────────────────

fn preview(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, working: &Books, today: i64) {
    widgets::subsection_label(ui, theme, t("books_admin.preview_title"));
    line(ui, theme, &tf("books_admin.preview_note", &[("address", &address(state))]));
    ui.add_space(theme.spacing_sm);
    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    let page = Published { books: working.clone(), at, author: state.profile.profile_public_key.clone() };
    money::draw(ui, theme, &page, today, &mut state.servers.admin_console.books.view);
    ui.add_space(theme.spacing_md);
    line(ui, theme, t("books_admin.stays"));
    ui.add_space(theme.spacing_xs);
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::primary(t("books_admin.publish")).hint("books_admin.publish_hint").show(ui, theme) {
            match desk::publish(state) {
                Ok(()) => state.servers.admin_console.books.problem = None,
                Err(p) => state.servers.admin_console.books.problem = Some(problem_words(&p)),
            }
            state.servers.admin_console.books.preview = false;
        }
        if widgets::Button::secondary(t("books_admin.back_to_edit")).hint("books_admin.back_to_edit_hint").show(ui, theme) {
            state.servers.admin_console.books.preview = false;
        }
    });
}

// ── The editor ──────────────────────────────────────────────────────────────────────────────────

/// Draw the editor; the one change pressed this frame, if any.
fn edit(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, b: &Books, today: i64) -> Option<Edit> {
    let published = state.governance.books.published().map(|p| p.books.clone()).unwrap_or_default();
    let unpublished = state.governance.books.unpublished();
    // Taken out for the frame, so the drawing below can read the rest of the state.
    let mut ed = std::mem::take(&mut state.servers.admin_console.books);
    let mut press = None;

    if b.books.is_empty() && ed.form.is_none() {
        line(ui, theme, t("books_admin.start"));
        ui.add_space(theme.spacing_xs);
    }
    due_now(ui, theme, b, today, &mut ed, &mut press);
    pick_book(ui, theme, b, &mut ed);
    if let Some(book) = b.books.iter().find(|k| k.id == ed.picked) {
        one_book(ui, theme, b, &published, book, today, &mut ed, &mut press);
    } else if ed.form.is_some() {
        form(ui, theme, b, &published, &mut ed, &mut press);
    }
    if let (None, Some(why)) = (&ed.form, &ed.problem) {
        ui.add(egui::Label::new(RichText::new(why).size(theme.font_size_body).color(theme.warning())).wrap());
    }

    ui.add_space(theme.spacing_md);
    ui.separator();
    ui.add_space(theme.spacing_sm);
    if unpublished {
        line(ui, theme, t("books_admin.unpublished"));
        ui.add_space(theme.spacing_xs);
        ui.horizontal_wrapped(|ui| {
            if widgets::Button::primary(t("books_admin.preview")).hint("books_admin.preview_hint").show(ui, theme) {
                ed.preview = true;
                ed.form = None;
                ed.problem = None;
                ed.view = Default::default();
            }
            if ed.forget {
                if widgets::Button::danger(t("books_admin.forget_yes")).hint("books_admin.forget_yes_hint").show(ui, theme) {
                    ed = Editor { picked: std::mem::take(&mut ed.picked), ..Editor::default() };
                    state.governance.books.discard();
                }
                if widgets::Button::secondary(t("common.cancel")).hint("books_admin.forget_no_hint").show(ui, theme) {
                    ed.forget = false;
                }
            } else if widgets::Button::ghost(t("books_admin.forget")).hint("books_admin.forget_hint").show(ui, theme) {
                ed.forget = true;
            }
        });
    } else if !published.books.is_empty() {
        line(ui, theme, t("books_admin.all_published"));
    }
    state.servers.admin_console.books = ed;
    press
}

/// The regular items that have come due, each with its usual amount: Paid, or not this time.
fn due_now(ui: &mut egui::Ui, theme: &Theme, b: &Books, today: i64, ed: &mut Editor, press: &mut Option<Edit>) {
    let due: Vec<&Item> = b.items.iter().filter(|i| i.ended.is_empty() && parse_date(&i.next_due).is_some_and(|d| d <= today)).collect();
    if due.is_empty() {
        return;
    }
    widgets::subsection_label(ui, theme, t("books_admin.due_title"));
    line(ui, theme, t("books_admin.due_note"));
    for i in due {
        ui.push_id(("books_due", &i.id), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&i.paid_to_or_by).size(theme.font_size_body).strong().color(theme.text_primary()));
                ui.label(RichText::new(&i.name).size(theme.font_size_body).color(theme.text_primary()));
                ui.label(RichText::new(amount_words(&i.amount, &i.currency)).size(theme.font_size_body).strong().color(theme.text_primary()));
                let (when, word, hint) = if i.in_or_out == Way::Out {
                    ("books.next_due", "books_admin.paid", "books_admin.paid_hint")
                } else {
                    ("books.next_in", "books_admin.received", "books_admin.received_hint")
                };
                ui.label(RichText::new(tf(when, &[("day", &day_words(&i.next_due))])).size(theme.font_size_body).color(theme.text_secondary()));
                if widgets::Button::primary(t(word)).hint(hint).show(ui, theme) {
                    ed.picked = i.book.clone();
                    ed.form = Some(Form::Entry(paid_entry(i, "", today), true));
                    ed.problem = None;
                }
                if widgets::Button::secondary(t("books_admin.not_this_time")).hint("books_admin.not_this_time_hint").show(ui, theme) {
                    *press = Some(Edit::PassOver { id: i.id.clone() });
                }
            });
            ui.separator(); // On a phone a row's buttons fall below its words, close to the next row's.
        });
    }
    ui.add_space(theme.spacing_md);
}

/// Every book as a button, and a way to add one.
fn pick_book(ui: &mut egui::Ui, theme: &Theme, b: &Books, ed: &mut Editor) {
    if !b.books.iter().any(|k| k.id == ed.picked) {
        ed.picked = b.books.first().map(|k| k.id.clone()).unwrap_or_default();
    }
    if !b.books.is_empty() {
        widgets::subsection_label(ui, theme, t("books_admin.books_title"));
    }
    ui.horizontal_wrapped(|ui| {
        // Straight in the row: inside a scope of its own (push_id) a button sees only what is left of
        // the row and breaks its words letter by letter instead of moving to the next one.
        for k in &b.books {
            if widgets::Button::secondary(&k.title).active(k.id == ed.picked).hint("books_admin.pick_hint").show(ui, theme) {
                ed.picked = k.id.clone();
                ed.form = None;
                ed.problem = None;
                ed.lines = 0;
            }
        }
        if widgets::Button::secondary(t("books_admin.add_book")).hint("books_admin.add_book_hint").show(ui, theme) {
            // The first book is nearly always what running the server costs.
            let first = b.books.is_empty();
            ed.picked = String::new();
            ed.form = Some(Form::Book(Book { title: if first { t("books_admin.first_title").to_string() } else { String::new() }, counts_for_server: first, ..Book::default() }));
            ed.problem = None;
        }
    });
    ui.add_space(theme.spacing_sm);
}

/// The lines of the picked book, and the buttons that write new ones.
#[allow(clippy::too_many_arguments)]
fn one_book(ui: &mut egui::Ui, theme: &Theme, b: &Books, published: &Books, book: &Book, today: i64, ed: &mut Editor, press: &mut Option<Edit>) {
    line(ui, theme, t(if book.counts_for_server { "books_admin.counts" } else { "books_admin.does_not_count" }));
    if !book.coin.is_empty() {
        line(ui, theme, t("books_admin.coin_rules"));
    }
    if !book.note.is_empty() {
        line(ui, theme, &book.note);
    }
    let empty = !b.items.iter().any(|i| i.book == book.id) && !b.entries.iter().any(|e| e.book == book.id) && !b.holdings.iter().any(|h| h.book == book.id);
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::ghost(t("books_admin.change_book")).hint("books_admin.change_book_hint").show(ui, theme) {
            open(ed, Form::Book(book.clone()));
        }
        if b.books.len() > 1 {
            if widgets::Button::ghost(t("books_admin.move_up")).hint("books_admin.move_up_hint").show(ui, theme) {
                *press = Some(Edit::MoveBook { id: book.id.clone(), up: true });
            }
            if widgets::Button::ghost(t("books_admin.move_down")).hint("books_admin.move_down_hint").show(ui, theme) {
                *press = Some(Edit::MoveBook { id: book.id.clone(), up: false });
            }
        }
        if empty && widgets::Button::ghost(t("books_admin.remove")).hint("books_admin.remove_book_hint").show(ui, theme) {
            *press = Some(Edit::TakeOut { list: List::Book, id: book.id.clone() });
        }
    });
    ui.add_space(theme.spacing_sm);
    ui.horizontal_wrapped(|ui| {
        let new_item = |way| {
            Form::Item(Item {
                book: book.id.clone(),
                in_or_out: way,
                currency: "USD".into(),
                ..Item::default()
            })
        };
        let new_entry = |way| Entry { book: book.id.clone(), date: date_string(today), in_or_out: way, currency: "USD".into(), ..Entry::default() };
        // What is paid around a coin is nearly always paid in another one, so no unit is filled in.
        let in_coins = |way| Entry { currency: String::new(), ..new_entry(way) };
        let coin = !book.coin.is_empty();
        if !coin {
            if widgets::Button::secondary(t("books_admin.add_cost")).hint("books_admin.add_cost_hint").show(ui, theme) {
                open(ed, new_item(Way::Out));
            }
            if widgets::Button::secondary(t("books_admin.add_income")).hint("books_admin.add_income_hint").show(ui, theme) {
                open(ed, new_item(Way::In));
            }
        }
        if widgets::Button::secondary(t("books_admin.add_paid")).hint("books_admin.add_paid_hint").show(ui, theme) {
            open(ed, Form::Entry(if coin { in_coins(Way::Out) } else { new_entry(Way::Out) }, false));
        }
        if widgets::Button::secondary(t("books_admin.add_received")).hint("books_admin.add_received_hint").show(ui, theme) {
            open(ed, Form::Entry(if coin { in_coins(Way::In) } else { new_entry(Way::In) }, false));
        }
        if coin {
            if widgets::Button::secondary(t("books_admin.add_promotion")).hint("books_admin.add_promotion_hint").show(ui, theme) {
                open(ed, Form::Entry(Entry { promotion: true, ..in_coins(Way::Out) }, false));
            }
            if widgets::Button::secondary(t("books_admin.add_bought")).hint("books_admin.add_bought_hint").show(ui, theme) {
                open(ed, Form::Trade(in_coins(Way::Out)));
            }
            if widgets::Button::secondary(t("books_admin.add_sold")).hint("books_admin.add_sold_hint").show(ui, theme) {
                open(ed, Form::Trade(in_coins(Way::In)));
            }
        }
        if widgets::Button::secondary(t("books_admin.add_held")).hint("books_admin.add_held_hint").show(ui, theme) {
            open(ed, Form::Holding(Holding { book: book.id.clone(), what: book.coin.clone(), as_of: date_string(today), ..Holding::default() }));
        }
    });
    ui.add_space(theme.spacing_sm);
    if ed.form.is_some() {
        form(ui, theme, b, published, ed, press);
    }

    let items: Vec<&Item> = b.items.iter().filter(|i| i.book == book.id).collect();
    if !items.is_empty() {
        widgets::subsection_label(ui, theme, t("books_admin.regular_title"));
        for i in items {
            let seen = published.items.iter().any(|p| p.id == i.id);
            let marked = published.items.iter().any(|p| p.id == i.id && !p.ended.is_empty());
            let words = format!("{}: {}. {}", i.paid_to_or_by, i.name, side_words(i.in_or_out, &i.kind));
            written(ui, theme, List::Item, &i.id, seen, marked, !i.ended.is_empty(), press, ed, Form::Item(i.clone()), |ui| {
                ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_primary()));
                ui.label(RichText::new(item_amount(i)).size(theme.font_size_body).strong().color(theme.text_primary()));
                ui.label(RichText::new(item_when(i, today)).size(theme.font_size_body).color(theme.text_secondary()));
            });
        }
        ui.add_space(theme.spacing_sm);
    }

    let mut entries: Vec<usize> = (0..b.entries.len()).filter(|&n| b.entries[n].book == book.id).collect();
    entries.sort_by(|&x, &y| b.entries[y].date.cmp(&b.entries[x].date).then(y.cmp(&x)));
    if !entries.is_empty() {
        widgets::subsection_label(ui, theme, t("books_admin.history_title"));
        let shown = LINES_AT_A_TIME + ed.lines;
        for &n in entries.iter().take(shown) {
            let e = &b.entries[n];
            let seen = published.entries.iter().any(|p| p.id == e.id);
            let marked = published.entries.iter().any(|p| p.id == e.id && !p.corrected.is_empty());
            let (words, amount) = if e.is_trade() {
                (t(trade_word(e.in_or_out)).to_string(), format!("{}. {}", trade_words(e, &book.coin), held_after_words(e, &book.coin)))
            } else if e.promotion {
                (format!("{}: {}. {}", e.paid_to_or_by, e.name, t("books_admin.form_promotion")), format!("{}. {}", entry_amount(e), post_words(e)))
            } else {
                (format!("{}: {}. {}", e.paid_to_or_by, e.name, side_words(e.in_or_out, &e.kind)), entry_amount(e))
            };
            let change = if e.is_trade() { Form::Trade(e.clone()) } else { Form::Entry(e.clone(), false) };
            written(ui, theme, List::Entry, &e.id, seen, marked, !e.corrected.is_empty(), press, ed, change, |ui| {
                ui.label(RichText::new(day_words(&e.date)).size(theme.font_size_body).color(theme.text_secondary()));
                ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_primary()));
                ui.label(RichText::new(amount).size(theme.font_size_body).strong().color(theme.text_primary()));
                let mark = entry_mark(e);
                if !mark.is_empty() {
                    ui.label(RichText::new(mark).size(theme.font_size_small).color(theme.text_secondary()));
                }
            });
        }
        if entries.len() > shown {
            let label = tf("books.more", &[("count", &(entries.len() - shown))]);
            if widgets::Button::secondary(&label).hint("books.more_hint").show(ui, theme) {
                ed.lines += LINES_AT_A_TIME;
            }
        }
        ui.add_space(theme.spacing_sm);
    }

    let held = holdings_of(b, &book.id);
    if !held.is_empty() {
        widgets::subsection_label(ui, theme, t("books.held"));
        for n in held {
            let h = &b.holdings[n];
            let seen = published.holdings.iter().any(|p| p.id == h.id);
            let marked = published.holdings.iter().any(|p| p.id == h.id && !p.corrected.is_empty());
            written(ui, theme, List::Holding, &h.id, seen, marked, !h.corrected.is_empty(), press, ed, Form::Holding(h.clone()), |ui| {
                let words = tf("books.held_line", &[("amount", &grouped(&h.amount)), ("what", &h.what), ("day", &day_words(&h.as_of))]);
                ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_primary()));
            });
        }
    }
}

fn open(ed: &mut Editor, f: Form) {
    ed.form = Some(f);
    ed.problem = None;
}

/// "Money out", or "Money in. Tips": the kind of income it is said after it.
fn side_words(way: Way, kind: &str) -> String {
    match way {
        Way::Out => t("books_admin.out").to_string(),
        Way::In => format!("{}. {}", t("books_admin.in"), kind_words(kind).0),
    }
}

/// "The coin bought", or "The coin sold": the form's own title.
fn trade_word(way: Way) -> &'static str {
    if way == Way::Out { "books_admin.form_bought" } else { "books_admin.form_sold" }
}

/// One written line, and what can still be done with it: change it, take it out, or take back a mark.
/// `seen`: it is published. `marked`: so is its mark. `out`: it is marked, published or not. `change` is
/// the form that changes it, `words` draws the line.
#[allow(clippy::too_many_arguments)]
fn written(ui: &mut egui::Ui, theme: &Theme, list: List, id: &str, seen: bool, marked: bool, out: bool, press: &mut Option<Edit>, ed: &mut Editor, change: Form, words: impl FnOnce(&mut egui::Ui)) {
    ui.push_id(("books_line", id), |ui| {
        ui.horizontal_wrapped(|ui| {
            words(ui);
            if !seen {
                ui.label(RichText::new(t("books_admin.not_published")).size(theme.font_size_small).color(theme.warning()));
            }
            if out {
                if !marked && widgets::Button::ghost(t("books_admin.put_back")).hint("books_admin.put_back_hint").show(ui, theme) {
                    *press = Some(Edit::PutBack { list, id: id.to_string() });
                }
                return;
            }
            let hint = if seen { "books_admin.change_published_hint" } else { "books_admin.change_hint" };
            if widgets::Button::ghost(t("books_admin.change")).hint(hint).show(ui, theme) {
                open(ed, change);
            }
            let (word, hint) = match (list, seen) {
                (_, false) => ("books_admin.remove", "books_admin.remove_hint"),
                (List::Item, true) => ("books_admin.end_it", "books_admin.end_it_hint"),
                (_, true) => ("books_admin.take_back", "books_admin.take_back_hint"),
            };
            if widgets::Button::ghost(t(word)).hint(hint).show(ui, theme) {
                *press = Some(Edit::TakeOut { list, id: id.to_string() });
            }
        });
        ui.separator();
    });
}

// ── The form ────────────────────────────────────────────────────────────────────────────────────

/// A label over a text box, each the whole width, so a phone never squeezes either.
fn field(ui: &mut egui::Ui, theme: &Theme, label: &'static str, value: &mut String, max: usize, placeholder: &'static str, hint: &'static str) {
    ui.add(egui::Label::new(RichText::new(t(label)).size(theme.font_size_small).color(theme.text_secondary())).wrap());
    let r = ui.add(egui::TextEdit::singleline(value).touch(ui).desired_width(f32::INFINITY).char_limit(max).hint_text(t(placeholder))).called(t(label)).hint(hint);
    crate::gui::visible_area::keep_in_view(ui, &r);
    ui.add_space(theme.spacing_xs);
}

/// A note's own box, some lines high. `label` is said to a screen reader as well.
fn note_box(ui: &mut egui::Ui, theme: &Theme, label: &str, note: &mut String, hint: &'static str) {
    ui.add(egui::Label::new(RichText::new(label).size(theme.font_size_small).color(theme.text_secondary())).wrap());
    let r = ui.add(egui::TextEdit::multiline(note).desired_width(f32::INFINITY).desired_rows(3).char_limit(rules::BOOK_NOTE_MAX)).called(label).hint(hint);
    crate::gui::visible_area::keep_in_view(ui, &r);
    ui.add_space(theme.spacing_xs);
}

/// The note again in each language it is written in, and a button for each of the app's languages it is
/// not: a person reads a book's note in their own language or, without one, as it was first written.
fn note_languages(ui: &mut egui::Ui, theme: &Theme, k: &mut Book) {
    let languages = i18n::languages();
    for (code, note) in k.note_in.iter_mut() {
        let name = languages.iter().find(|(c, _)| c == code).map_or(code.as_str(), |(_, name)| name);
        ui.push_id(("books_note", code), |ui| note_box(ui, theme, &tf("books_admin.note_in", &[("language", &name)]), note, "books_admin.note_in_hint"));
    }
    line(ui, theme, t("books_admin.note_languages"));
    ui.horizontal_wrapped(|ui| {
        for (code, name) in languages {
            if !k.note_in.contains_key(code) && widgets::Button::ghost(name).hint("books_admin.note_add_hint").show(ui, theme) {
                k.note_in.insert(code.to_string(), String::new());
            }
        }
    });
    ui.add_space(theme.spacing_xs);
}

/// The words of `list` (with commas between them) that `text` holds, whatever their capitals: whole words
/// where a language writes spaces between them, anywhere in the text where it does not.
fn watched<'a>(text: &str, list: &'a str) -> Vec<&'a str> {
    let text = text.to_lowercase();
    // Chinese and Japanese start past here: their words stand side by side.
    let spaced = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() && c < '\u{2e80}');
    let whole = |w: &str, at: usize| {
        let (before, after) = (text[..at].chars().next_back(), text[at + w.len()..].chars().next());
        !(spaced(before) && spaced(w.chars().next())) && !(spaced(after) && spaced(w.chars().next_back()))
    };
    list.split(',').map(str::trim).filter(|w| !w.is_empty() && text.match_indices(&w.to_lowercase()).any(|(at, found)| whole(found, at))).collect()
}

/// Says which words about a coin a reader may take for a promise, while they are being written
/// (docs/reference/findings/2026-12-22-publishing-coin-income-and-a-coin-checker.md, "Words to leave
/// out"). It is said, never enforced: the words are the owner's.
fn watch<'a>(ui: &mut egui::Ui, theme: &Theme, texts: impl Iterator<Item = &'a str>) {
    let mut found: Vec<&str> = Vec::new();
    for text in texts {
        for w in watched(text, t("books_admin.watch_words")) {
            if !found.contains(&w) {
                found.push(w);
            }
        }
    }
    if !found.is_empty() {
        let words = tf("books_admin.watch_found", &[("words", &i18n::list_and(&found))]);
        ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_body).color(theme.warning())).wrap());
        ui.add_space(theme.spacing_xs);
    }
}

/// The amount, its currency, and what it is in US dollars when it is in another.
fn money_fields(ui: &mut egui::Ui, theme: &Theme, amount: &mut String, currency: &mut String, usd: &mut String, usd_label: &'static str) {
    field(ui, theme, "books_admin.amount", amount, 24, "books_admin.amount_example", "books_admin.amount_hint");
    field(ui, theme, "books_admin.currency", currency, 10, "books_admin.currency_example", "books_admin.currency_hint");
    if !matches!(currency.trim().to_ascii_uppercase().as_str(), "USD" | "") {
        field(ui, theme, usd_label, usd, 24, "books_admin.amount_example", "books_admin.usd_hint");
    }
}

/// Who is paid, or how the money comes in, with the names already written down one press away: lines
/// share a bar on the page only when the name is spelled the same. Only the names of the same book: what
/// is paid around a coin never offers its names to the server's costs, or the other way round.
fn who_field(ui: &mut egui::Ui, theme: &Theme, b: &Books, book: &str, way: Way, who: &mut String) {
    let label = if way == Way::Out { "books_admin.who_out" } else { "books_admin.who_in" };
    field(ui, theme, label, who, rules::WHO_MAX, "books_admin.who_example", "books_admin.who_hint");
    let typed = who.trim().to_lowercase();
    let entries = b.entries.iter().filter(|e| e.book == book && !e.promotion && !e.is_trade()).map(|e| e.paid_to_or_by.as_str());
    let mut names: Vec<&str> = b.items.iter().filter(|i| i.book == book).map(|i| i.paid_to_or_by.as_str()).chain(entries).collect();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup();
    names.retain(|n| n.to_lowercase().starts_with(&typed) && *n != who.as_str());
    if names.is_empty() {
        return;
    }
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        for n in names.into_iter().take(8) {
            if widgets::Button::ghost(n).hint("books_admin.who_pick_hint").show(ui, theme) {
                picked = Some(n.to_string());
            }
        }
    });
    if let Some(n) = picked {
        *who = n;
    }
    ui.add_space(theme.spacing_xs);
}

/// The kinds of income an owner chooses from (`data/donate/income_kinds.json`, the website's too): another
/// kind is another id there and its two lines of words, and no code.
fn income_kinds() -> Vec<String> {
    #[derive(serde::Deserialize)]
    struct File {
        kinds: Vec<String>,
    }
    // reuse: site: the parsed list, kept while the file's modified time matches (`reuse::keeps`, in
    // gui/kept_json.rs); with the switch off the file is read again every time.
    static KINDS: crate::gui::kept_json::KeptJson<File> = crate::gui::kept_json::KeptJson::new("donate/income_kinds.json");
    KINDS.get().map(|f| f.kinds.clone()).unwrap_or_default()
}

/// What kind of income a line is: a button for each kind, whose hint is the sentence that says what it
/// means, and that sentence again under them for the one chosen. Nothing is chosen beforehand: a commission
/// taken for a tip would be a wrong thing said in public.
pub(crate) fn kind_field(ui: &mut egui::Ui, theme: &Theme, kind: &mut String) {
    let kinds = income_kinds();
    line(ui, theme, t("books_admin.kind"));
    // A line may have a kind this app's list lacks: shown as chosen, so opening it to change its amount
    // does not lose it.
    let other = (!kind.is_empty() && !kinds.contains(kind)).then(|| kind.clone());
    ui.horizontal_wrapped(|ui| {
        for k in kinds.iter().chain(&other) {
            let (name, what) = kind_words(k);
            if widgets::Button::secondary(name).active(k == kind).hint_dyn(&what).show(ui, theme) {
                *kind = k.clone();
            }
        }
    });
    if !kind.is_empty() {
        line(ui, theme, t_dyn(&kind_words(kind).1));
    }
    ui.add_space(theme.spacing_xs);
}

/// The line being written, and Save. It stays open, with the reason, when the line is not right.
fn form(ui: &mut egui::Ui, theme: &Theme, b: &Books, published: &Books, ed: &mut Editor, press: &mut Option<Edit>) {
    let Some(mut f) = ed.form.take() else { return };
    let mut close = false;
    widgets::card(ui, theme, |ui| {
        ui.set_width(ui.available_width());
        let (id, title, seen) = match &f {
            Form::Book(k) => (k.id.clone(), if k.id.is_empty() { "books_admin.form_new_book" } else { "books_admin.form_book" }, false),
            Form::Item(i) => (i.id.clone(), if i.in_or_out == Way::Out { "books_admin.form_cost" } else { "books_admin.form_income" }, published.items.iter().any(|p| p.id == i.id)),
            Form::Entry(e, _) | Form::Trade(e) => {
                let title = match (&f, e.promotion, e.in_or_out) {
                    (Form::Trade(_), _, way) => trade_word(way),
                    (_, true, _) => "books_admin.form_promotion",
                    (_, _, Way::Out) => "books_admin.form_paid",
                    (_, _, Way::In) => "books_admin.form_received",
                };
                (e.id.clone(), title, published.entries.iter().any(|p| p.id == e.id))
            }
            Form::Holding(h) => (h.id.clone(), "books_admin.form_held", published.holdings.iter().any(|p| p.id == h.id)),
        };
        widgets::subsection_label(ui, theme, t(title));
        if seen {
            // What Save does to a line people have already seen, said before it is pressed.
            line(ui, theme, t(if matches!(f, Form::Item(_)) { "books_admin.seen_item" } else { "books_admin.seen_line" }));
            ui.add_space(theme.spacing_xs);
        }
        match &mut f {
            Form::Book(k) => {
                field(ui, theme, "books_admin.book_title", &mut k.title, rules::TITLE_MAX, "books_admin.first_title", "books_admin.book_title_hint");
                note_box(ui, theme, t("books_admin.book_note"), &mut k.note, "books_admin.book_note_hint");
                note_languages(ui, theme, k);
                widgets::with_hint(ui, "books_admin.counts_hint", |ui| widgets::toggle(ui, theme, t("books_admin.counts_label"), &mut k.counts_for_server));
                ui.add_space(theme.spacing_xs);
                // The server's own book is never a coin's, so there is nothing to ask.
                if !k.counts_for_server || !k.coin.is_empty() {
                    field(ui, theme, "books_admin.coin", &mut k.coin, 10, "books_admin.coin_example", "books_admin.coin_hint");
                }
                if !k.coin.trim().is_empty() {
                    line(ui, theme, t("books_admin.coin_rules"));
                    line(ui, theme, t("books_admin.coin_words"));
                    let texts = [k.title.as_str(), &k.note, &k.covers];
                    watch(ui, theme, texts.into_iter().chain(k.note_in.values().map(String::as_str)));
                    ui.add_space(theme.spacing_xs);
                    field(ui, theme, "books_admin.covers", &mut k.covers, rules::COVERS_MAX, "books_admin.covers_example", "books_admin.covers_hint");
                    field(ui, theme, "books_admin.complete_since", &mut k.complete_since, 10, "books_admin.day_example", "books_admin.complete_since_hint");
                }
            }
            Form::Item(i) => {
                who_field(ui, theme, b, &i.book, i.in_or_out, &mut i.paid_to_or_by);
                field(ui, theme, "books_admin.what_for", &mut i.name, rules::NAME_MAX, "books_admin.what_for_example", "books_admin.what_for_hint");
                if i.in_or_out == Way::In {
                    kind_field(ui, theme, &mut i.kind);
                }
                money_fields(ui, theme, &mut i.amount, &mut i.currency, &mut i.usd_about, "books_admin.usd_about");
                ui.horizontal_wrapped(|ui| {
                    if widgets::Button::secondary(t("books_admin.every_month")).active(i.every == Every::Month).hint("books_admin.every_month_hint").show(ui, theme) {
                        i.every = Every::Month;
                    }
                    if widgets::Button::secondary(t("books_admin.every_year")).active(i.every == Every::Year).hint("books_admin.every_year_hint").show(ui, theme) {
                        i.every = Every::Year;
                    }
                });
                ui.add_space(theme.spacing_xs);
                field(ui, theme, "books_admin.next_day", &mut i.next_due, 10, "books_admin.day_example", "books_admin.next_day_hint");
                field(ui, theme, "books_admin.link", &mut i.link, rules::LINK_MAX, "books_admin.link_example", "books_admin.link_hint");
            }
            Form::Entry(e, _) => {
                let in_coin = b.books.iter().any(|k| k.id == e.book && !k.coin.is_empty());
                field(ui, theme, "books_admin.day", &mut e.date, 10, "books_admin.day_example", "books_admin.day_hint");
                if e.promotion {
                    field(ui, theme, "books_admin.promoted_in", &mut e.paid_to_or_by, rules::WHO_MAX, "books_admin.promoted_in_example", "books_admin.promoted_in_hint");
                    // Said beside the box, not only when pointed at: once published, a name stays.
                    line(ui, theme, t("books_admin.promoted_in_hint"));
                    ui.add_space(theme.spacing_xs);
                    field(ui, theme, "books_admin.promotion_what", &mut e.name, rules::NAME_MAX, "books_admin.promotion_what_example", "books_admin.promotion_what_hint");
                    money_fields(ui, theme, &mut e.amount, &mut e.currency, &mut e.usd_then, "books_admin.usd_maybe");
                    field(ui, theme, "books_admin.post_link", &mut e.link, rules::LINK_MAX, "books_admin.link_example", "books_admin.post_link_hint");
                    widgets::with_hint(ui, "books_admin.post_says_hint", |ui| widgets::toggle(ui, theme, t("books_admin.post_says"), &mut e.post_says_paid));
                    line(ui, theme, t("books_admin.post_must_say"));
                    ui.add_space(theme.spacing_xs);
                } else {
                    let usd_label = if in_coin { "books_admin.usd_maybe" } else { "books_admin.usd_then" };
                    who_field(ui, theme, b, &e.book, e.in_or_out, &mut e.paid_to_or_by);
                    field(ui, theme, "books_admin.what_for", &mut e.name, rules::NAME_MAX, "books_admin.what_for_example", "books_admin.what_for_hint");
                    if e.in_or_out == Way::In {
                        kind_field(ui, theme, &mut e.kind);
                    }
                    money_fields(ui, theme, &mut e.amount, &mut e.currency, &mut e.usd_then, usd_label);
                }
                field(ui, theme, "books_admin.entry_note", &mut e.note, rules::ENTRY_NOTE_MAX, "books_admin.entry_note_example", "books_admin.entry_note_hint");
                if in_coin {
                    watch(ui, theme, [e.name.as_str(), &e.note].into_iter());
                }
            }
            Form::Trade(e) => {
                field(ui, theme, "books_admin.day", &mut e.date, 10, "books_admin.day_example", "books_admin.day_hint");
                field(ui, theme, "books_admin.coin_amount", &mut e.coin_amount, 28, "books_admin.held_amount_example", "books_admin.coin_amount_hint");
                money_fields(ui, theme, &mut e.amount, &mut e.currency, &mut e.usd_then, "books_admin.usd_maybe");
                field(ui, theme, "books_admin.held_after", &mut e.held_after, 28, "books_admin.held_amount_example", "books_admin.held_after_hint");
                field(ui, theme, "books_admin.entry_note", &mut e.note, rules::ENTRY_NOTE_MAX, "books_admin.entry_note_example", "books_admin.entry_note_hint");
                watch(ui, theme, [e.note.as_str()].into_iter());
            }
            Form::Holding(h) => {
                field(ui, theme, "books_admin.held_what", &mut h.what, rules::NAME_MAX, "books_admin.held_what_example", "books_admin.held_what_hint");
                field(ui, theme, "books_admin.held_amount", &mut h.amount, 28, "books_admin.held_amount_example", "books_admin.held_amount_hint");
                field(ui, theme, "books_admin.day", &mut h.as_of, 10, "books_admin.day_example", "books_admin.held_day_hint");
            }
        }
        if let Some(why) = &ed.problem {
            ui.add(egui::Label::new(RichText::new(why).size(theme.font_size_body).color(theme.warning())).wrap());
        }
        ui.add_space(theme.spacing_xs);
        ui.horizontal_wrapped(|ui| {
            let word = if id.is_empty() { "books_admin.add" } else { "books_admin.save" };
            if widgets::Button::primary(t(word)).hint("books_admin.save_hint").show(ui, theme) {
                *press = Some(match &f {
                    Form::Book(k) => Edit::SaveBook { line: k.clone() },
                    Form::Item(i) => Edit::SaveItem { line: i.clone() },
                    Form::Entry(e, pays) => Edit::SaveEntry { line: e.clone(), pays: *pays },
                    Form::Trade(e) => Edit::SaveEntry { line: e.clone(), pays: false },
                    Form::Holding(h) => Edit::SaveHolding { line: h.clone() },
                });
            }
            if widgets::Button::secondary(t("common.cancel")).hint("books_admin.cancel_hint").show(ui, theme) {
                close = true;
            }
        });
    });
    ui.add_space(theme.spacing_sm);
    if close {
        ed.problem = None;
    } else {
        ed.form = Some(f);
    }
}

#[cfg(test)]
#[path = "books_tests.rs"]
pub(crate) mod tests;
