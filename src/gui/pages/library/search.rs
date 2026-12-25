//! The Library's document search (2026-12-22): what was typed, in plain words, against each
//! document's title, its own words for what it answers, its headings, its tags and its text
//! (humanity_core::plain_words). Until then the words typed had to stand in a document exactly as
//! typed, so "basil dying" found nothing. The website's twin is `searchDocs` in
//! web/pages/library-app.js.

use crate::gui::widgets::markdown;
use crate::gui::LibrarySection;
use humanity_core::plain_words::{best_passage, rank, Doc, Groups, PlainWords};

/// How many results the rail shows.
pub(super) const SHOWN: usize = 40;

/// What a search found.
#[derive(Default, Clone)]
pub(super) struct Found {
    /// How many documents answer.
    pub total: usize,
    /// The best of them, best first.
    pub shown: Vec<Hit>,
}

#[derive(Clone)]
pub(super) struct Hit {
    /// Section, category and entry.
    pub at: (usize, usize, usize),
    /// The section of the document that answers the most of what was typed, so opening a result
    /// lands the reader on the passage instead of at the top of a long file.
    pub heading: Option<markdown::Heading>,
}

/// Every document that answers `typed`, the best first, in the catalog's order between equals.
pub(super) fn find(library: &[LibrarySection], words: &PlainWords, typed: &str) -> Found {
    let groups = words.groups(typed);
    let mut ranked = Vec::new();
    for (si, section) in library.iter().enumerate() {
        for (ci, category) in section.categories.iter().enumerate() {
            for (ei, e) in category.entries.iter().enumerate() {
                let headings: Vec<String> = markdown::headings(&e.body).into_iter().map(|h| h.text).collect();
                let score = rank(&Doc { title: &e.title, search: &e.search, headings: &headings.join("\n"), tags: &e.tags.join("\n"), text: &e.body }, &groups);
                if score > 0 {
                    ranked.push((score, (si, ci, ei)));
                }
            }
        }
    }
    ranked.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    let shown = ranked.iter().take(SHOWN).map(|&(_, at)| Hit { at, heading: heading_for(&library[at.0].categories[at.1].entries[at.2].body, &groups) }).collect();
    Found { total: ranked.len(), shown }
}

/// The heading of the section of `body` that answers the most of `groups`; None above the first
/// heading, or where the text answers none (its own words for what it answers did).
///
/// The headings come from `markdown::headings`, the call the Contents outline and the renderer's
/// anchors use, so all three agree about which there are and what each one's slug is.
fn heading_for(body: &str, groups: &Groups) -> Option<markdown::Heading> {
    let heads = markdown::headings(body);
    let lines: Vec<&str> = body.lines().collect();
    let starts: Vec<usize> = std::iter::once(0).chain(heads.iter().map(|h| h.line)).collect();
    let passages: Vec<String> = starts.iter().enumerate().map(|(i, &from)| lines[from.min(lines.len())..starts.get(i + 1).copied().unwrap_or(lines.len()).max(from)].join("\n")).collect();
    let best = best_passage(passages.iter().map(String::as_str), groups)?;
    best.checked_sub(1).map(|i| heads[i].clone())
}

/// Type `words` into the page's search: for a page that hands its own search over (How-to's), and for a
/// test or a page picture.
pub(crate) fn type_words(words: &str) {
    super::lib_state(|s| s.search = words.to_string());
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
