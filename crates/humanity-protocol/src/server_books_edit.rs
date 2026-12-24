//! What an owner's editor does to their copy of the server's books (2026-12-22,
//! docs/design/money-page.md; the books themselves are `server_books`). Each press of a button is one
//! [`Edit`], and [`apply`] answers the books after it, or why not: the copy an owner holds is always one
//! that could be published. `web/shared/server-books-edit.js` is its twin, and
//! `scripts/tests/fixtures/server-books-edit-v1.json` walks both through the same edits.
//!
//! THE ONE RULE BEHIND ALL OF IT. A line nobody has seen yet is changed and removed freely. A published
//! line stays as it was: saving a change to one marks it with today's date and writes the change as a new
//! line beside it, and taking one out marks it. Only two facts of a published line change where they
//! stand, since they are about what comes next and not about what happened: when a regular item is next
//! due, and its link.

use serde::Deserialize;

use crate::calendar::{date_string, parse_date};
use crate::server_books::{due_after_paid, encode, holds_lines, problem, Book, Books, Entry, Holding, Item, List, Problem, PAYLOAD_MAX};

/// One change.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Edit {
    /// A new line has an empty id; a changed one keeps its own.
    SaveBook { line: Book },
    SaveItem { line: Item },
    /// `pays`: the payment is the regular item's next one, so the item moves on to the one after.
    SaveEntry {
        line: Entry,
        #[serde(default)]
        pays: bool,
    },
    SaveHolding { line: Holding },
    /// Remove a line nobody has seen, or mark a published one.
    TakeOut { list: List, id: String },
    /// Take back a mark that is not published yet.
    PutBack { list: List, id: String },
    MoveBook { id: String, up: bool },
    /// The regular item did not happen this time: on to the next one, with nothing written down.
    PassOver { id: String },
}

fn no(code: &'static str, list: List, id: &str) -> Problem {
    Problem { code, list, id: id.to_string() }
}

/// An amount as people type it: "$1,234.50 " is 1234.50.
fn plain_amount(text: &str) -> String {
    text.chars().filter(|c| !matches!(c, '$' | ',') && !c.is_whitespace()).collect()
}

/// A currency as it is written, and what a line in it was worth: nothing beside a line in US dollars. A
/// currency left empty is refused, never taken for dollars.
fn money(amount: &mut String, currency: &mut String, usd: &mut String) {
    *amount = plain_amount(amount);
    *currency = currency.trim().to_ascii_uppercase();
    *usd = if currency == "USD" { String::new() } else { plain_amount(usd) };
}

fn trim(text: &mut String) {
    *text = text.trim().to_string();
}

/// The books after `edit`, or why it cannot be. `published` is what the server shows now (empty when
/// nothing is published), `new_id` the id a new line takes, `today` the owner's day.
pub fn apply(draft: &Books, published: &Books, edit: &Edit, new_id: &str, today: i64) -> Result<Books, Problem> {
    let mut b = draft.clone();
    let day = date_string(today);
    match edit {
        Edit::SaveBook { line } => {
            let mut line = line.clone();
            for text in [&mut line.title, &mut line.note, &mut line.coin, &mut line.covers, &mut line.complete_since] {
                trim(text);
            }
            line.coin = line.coin.to_ascii_uppercase();
            line.note_in.values_mut().for_each(trim);
            line.note_in.retain(|_, note| !note.is_empty());
            if line.id.is_empty() {
                line.id = new_id.to_string();
                b.books.push(line);
            } else {
                let was = b.books.iter_mut().find(|k| k.id == line.id).ok_or_else(|| no("no_book", List::Book, &line.id))?;
                if published.books.iter().any(|k| k.id == line.id && k.coin != line.coin) && holds_lines(published, &line.id) {
                    return Err(no("changed", List::Book, &line.id));
                }
                *was = line;
            }
        }
        Edit::MoveBook { id, up } => {
            let at = b.books.iter().position(|k| k.id == *id).ok_or_else(|| no("no_book", List::Book, id))?;
            let to = if *up { at.checked_sub(1) } else { Some(at + 1).filter(|t| *t < b.books.len()) };
            if let Some(to) = to {
                b.books.swap(at, to);
            }
        }
        Edit::SaveItem { line } => {
            let mut line = line.clone();
            money(&mut line.amount, &mut line.currency, &mut line.usd_about);
            for text in [&mut line.name, &mut line.paid_to_or_by, &mut line.next_due, &mut line.link] {
                trim(text);
            }
            if line.id.is_empty() {
                line.id = new_id.to_string();
                b.items.push(line);
            } else {
                let was = b.items.iter_mut().find(|i| i.id == line.id).ok_or_else(|| no("no_item", List::Item, &line.id))?;
                let seen = published.items.iter().any(|i| i.id == line.id);
                let what_comes_next = Item { next_due: line.next_due.clone(), link: line.link.clone(), ..was.clone() };
                if !seen || what_comes_next == line {
                    *was = line;
                } else {
                    was.ended = day;
                    was.replaced_by = new_id.to_string();
                    b.items.push(Item { id: new_id.to_string(), ended: String::new(), replaced_by: String::new(), ..line });
                }
            }
        }
        Edit::SaveEntry { line, pays } => {
            let mut line = line.clone();
            money(&mut line.amount, &mut line.currency, &mut line.usd_then);
            for text in [&mut line.name, &mut line.paid_to_or_by, &mut line.date, &mut line.note, &mut line.link] {
                trim(text);
            }
            line.coin_amount = plain_amount(&line.coin_amount);
            line.held_after = plain_amount(&line.held_after);
            if *pays {
                let item = b.items.iter_mut().find(|i| i.id == line.regular_item).ok_or_else(|| no("no_item", List::Entry, &line.id))?;
                item.next_due = due_after_paid(item);
            }
            if line.id.is_empty() {
                line.id = new_id.to_string();
                b.entries.push(line);
            } else {
                let was = b.entries.iter_mut().find(|e| e.id == line.id).ok_or_else(|| no("missing", List::Entry, &line.id))?;
                if !published.entries.iter().any(|e| e.id == line.id) || *was == line {
                    *was = line;
                } else {
                    was.corrected = day;
                    was.replaced_by = new_id.to_string();
                    b.entries.push(Entry { id: new_id.to_string(), corrected: String::new(), replaced_by: String::new(), ..line });
                }
            }
        }
        Edit::SaveHolding { line } => {
            let mut line = line.clone();
            line.amount = plain_amount(&line.amount);
            trim(&mut line.what);
            trim(&mut line.as_of);
            if line.id.is_empty() {
                line.id = new_id.to_string();
                b.holdings.push(line);
            } else {
                let was = b.holdings.iter_mut().find(|h| h.id == line.id).ok_or_else(|| no("missing", List::Holding, &line.id))?;
                if !published.holdings.iter().any(|h| h.id == line.id) || *was == line {
                    *was = line;
                } else {
                    was.corrected = day;
                    b.holdings.push(Holding { id: new_id.to_string(), corrected: String::new(), ..line });
                }
            }
        }
        Edit::TakeOut { list, id } => take_out(&mut b, published, *list, id, &day)?,
        Edit::PutBack { list, id } => match list {
            List::Item => {
                if let Some(i) = b.items.iter_mut().find(|i| i.id == *id) {
                    if !published.items.iter().any(|p| p.id == *id && !p.ended.is_empty()) {
                        (i.ended, i.replaced_by) = Default::default();
                    }
                }
            }
            List::Entry => {
                if let Some(e) = b.entries.iter_mut().find(|e| e.id == *id) {
                    if !published.entries.iter().any(|p| p.id == *id && !p.corrected.is_empty()) {
                        (e.corrected, e.replaced_by) = Default::default();
                    }
                }
            }
            List::Holding => {
                if let Some(h) = b.holdings.iter_mut().find(|h| h.id == *id) {
                    if !published.holdings.iter().any(|p| p.id == *id && !p.corrected.is_empty()) {
                        h.corrected = String::new();
                    }
                }
            }
            List::Book | List::Whole => {}
        },
        Edit::PassOver { id } => {
            let item = b.items.iter_mut().find(|i| i.id == *id).ok_or_else(|| no("no_item", List::Item, id))?;
            if parse_date(&item.next_due).is_some() {
                item.next_due = due_after_paid(item);
            }
        }
    }
    if let Some(p) = problem(&b, today) {
        return Err(p);
    }
    if encode(&b).map_or(true, |bytes| bytes.len() > PAYLOAD_MAX) {
        return Err(no("too_big", List::Whole, ""));
    }
    Ok(b)
}

/// Mark a published line, or remove one nobody has seen. Removing a line that was to take a published
/// one's place puts the published one back as it stands.
fn take_out(b: &mut Books, published: &Books, list: List, id: &str, day: &str) -> Result<(), Problem> {
    match list {
        List::Book => {
            if holds_lines(b, id) {
                return Err(no("not_empty", List::Book, id));
            }
            b.books.retain(|k| k.id != id);
        }
        List::Item => {
            if published.items.iter().any(|i| i.id == id) {
                if let Some(i) = b.items.iter_mut().find(|i| i.id == id && i.ended.is_empty()) {
                    i.ended = day.to_string();
                }
                return Ok(());
            }
            b.items.retain(|i| i.id != id);
            for i in b.items.iter_mut().filter(|i| i.replaced_by == id) {
                (i.ended, i.replaced_by) = Default::default();
            }
            for e in b.entries.iter_mut().filter(|e| e.regular_item == id) {
                e.regular_item = String::new();
            }
        }
        List::Entry => {
            if published.entries.iter().any(|e| e.id == id) {
                if let Some(e) = b.entries.iter_mut().find(|e| e.id == id && e.corrected.is_empty()) {
                    e.corrected = day.to_string();
                }
                return Ok(());
            }
            b.entries.retain(|e| e.id != id);
            for e in b.entries.iter_mut().filter(|e| e.replaced_by == id) {
                (e.corrected, e.replaced_by) = Default::default();
            }
        }
        List::Holding => {
            if published.holdings.iter().any(|h| h.id == id) {
                if let Some(h) = b.holdings.iter_mut().find(|h| h.id == id && h.corrected.is_empty()) {
                    h.corrected = day.to_string();
                }
                return Ok(());
            }
            b.holdings.retain(|h| h.id != id);
        }
        List::Whole => {}
    }
    Ok(())
}

#[cfg(test)]
#[path = "server_books_edit_tests.rs"]
mod tests;
