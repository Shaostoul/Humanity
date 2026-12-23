//! Searching in plain words (docs/design/front-door.md, section 7.4; 2026-12-22): a person types what
//! is wrong in their own words ("my basil is dying"), and the guides are written in one spelling.
//! This is the matching the desktop's Library (src/gui/pages/library/search.rs) and How-to page
//! (src/how_to/view.rs) share. The website's copy is `web/shared/plain-words.js`, function by
//! function, and both are held to the same examples, `tests/fixtures/plain-search-cases.json`.
//!
//! The words are `data/front_door/search_words.json`: rows of lines that say a person is in danger,
//! which decide alone, rows of words that mean the same, the small words to drop, and the tables
//! whose names stand for something (a plant's name, from
//! data/plants.csv, stands for "my plant"). A guide's own words for what it answers are its
//! `search` in data/library/catalog.json.
//!
//! The one difference between the two: a language written without spaces is cut into words by the
//! browser on the website; here the small words are cut out of it and what stands between them is
//! looked for whole (`text_find` says why the app carries no word cutter).

use std::path::Path;

/// The words a search reads. The default knows none: it splits at spaces and nothing more.
#[derive(Debug, Default, Clone)]
pub struct PlainWords {
    /// Rows of lines that say a person is in danger: one of them typed, the rest is not looked for.
    dangers: Vec<Danger>,
    /// Rows of words any one of which answers for the others.
    same: Vec<Vec<String>>,
    /// Small words a question is made of, dropped.
    ignore: Vec<String>,
}

/// One danger: its row as the file has it, and its lines ready to be compared.
#[derive(Debug, Clone)]
struct Danger {
    row: Vec<String>,
    lines: Vec<Line>,
}

/// A line of a danger row. `...` stands for any words or none, a/b for either, someone (or
/// someone's) for any of the file's `people`; apostrophes do not count. Where a language has no
/// spaces, a line is the pieces between its `...`; a space at an end of one is where the sentence
/// begins or ends.
#[derive(Debug, Clone)]
enum Line {
    Words(Vec<Word>),
    Pieces(Vec<String>),
}

#[derive(Debug, Clone)]
enum Word {
    Any,
    OneOf(Vec<String>),
}

impl Line {
    fn read(line: &str, anyone: &[String]) -> Line {
        if line.chars().any(unspaced) {
            return Line::Pieces(line.split("...").map(str::to_string).collect());
        }
        let word = |w: &str| match w {
            "..." => Word::Any,
            _ => Word::OneOf(w.split('/').flat_map(|one| if one == "someone" { anyone.to_vec() } else { vec![one.to_string()] }).collect()),
        };
        Line::Words(line.replace('\'', "").split(' ').map(word).collect())
    }

    /// Whether it fits what was typed (`said` is `text` cut into words): its words, or its pieces, in
    /// their order.
    fn fits(&self, text: &str, said: &[&str]) -> bool {
        match self {
            Line::Words(words) => (0..said.len()).any(|i| words_fit(words, &said[i..])),
            Line::Pieces(pieces) => {
                let mut rest = text;
                pieces.iter().all(|p| match rest.split_once(p.as_str()) {
                    Some((_, after)) => {
                        rest = after;
                        true
                    }
                    None => false,
                })
            }
        }
    }
}

/// Whether `words` stand at the start of `said`.
fn words_fit(words: &[Word], said: &[&str]) -> bool {
    match (words.split_first(), said.split_first()) {
        (None, _) => true,
        (Some((Word::Any, rest)), _) => (0..=said.len()).any(|k| words_fit(rest, &said[k..])),
        (Some((Word::OneOf(all), rest)), Some((first, more))) => all.iter().any(|w| w == first) && words_fit(rest, more),
        (Some(_), None) => false,
    }
}

/// The danger rows, ready to be compared; `people` are the words that `someone` stands for.
fn dangers(rows: Vec<Vec<String>>, people: &str) -> Vec<Danger> {
    let people = if people.is_empty() { "someone" } else { people };
    let anyone: Vec<String> = people.split('/').flat_map(|p| [p.to_string(), format!("{p}s")]).collect();
    rows.into_iter().map(|row| Danger { lines: row.iter().map(|line| Line::read(line, &anyone)).collect(), row }).collect()
}

#[derive(serde::Deserialize)]
struct File {
    #[serde(default)]
    alone: Vec<Vec<String>>,
    #[serde(default)]
    people: String,
    #[serde(default)]
    same: Vec<Vec<String>>,
    #[serde(default)]
    ignore: Vec<String>,
    #[serde(default)]
    names: Vec<Names>,
}

/// A table of data/ whose rows' names stand for something.
#[derive(serde::Deserialize)]
struct Names {
    table: String,
    means: String,
}

/// What was typed: groups of words, any one of which may match, and every group must.
pub type Groups = Vec<Vec<String>>;

/// Chinese and Japanese letters: written without spaces, and one alone can be a word (water, fire).
fn unspaced(c: char) -> bool {
    matches!(c, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}')
}

/// A name and its plural: tomato and tomatoes, strawberry and strawberries, radish and radishes.
fn forms(name: &str) -> Vec<String> {
    let mut last = name.chars().rev();
    let (end, before) = (last.next().unwrap_or(' '), last.next().unwrap_or(' '));
    if !end.is_ascii_lowercase() {
        return vec![name.to_string()];
    }
    if let Some(stem) = name.strip_suffix('y').filter(|_| !"aeiou".contains(before)) {
        return vec![name.to_string(), format!("{stem}ies")];
    }
    let es = matches!(end, 's' | 'x' | 'z' | 'o') || (end == 'h' && matches!(before, 'c' | 's'));
    vec![name.to_string(), format!("{name}{}", if es { "es" } else { "s" })]
}

/// Each row's id and name, from a CSV with those two columns.
fn ids_and_names(text: &str) -> Vec<(String, String)> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut reader = csv::ReaderBuilder::new().comment(Some(b'#')).flexible(true).trim(csv::Trim::All).from_reader(text.as_bytes());
    let col = |headers: &csv::StringRecord, name: &str| headers.iter().position(|h| h == name);
    let Some((id, name)) = reader.headers().ok().and_then(|h| Some((col(h, "id")?, col(h, "name")?))) else { return Vec::new() };
    reader.records().flatten().map(|r| (r.get(id).unwrap_or_default().to_string(), r.get(name).unwrap_or_default().to_string())).collect()
}

/// What each row of `table` is called: its id's words, its name in English and in the person's language.
fn table_names(data_dir: &Path, table: &str) -> Vec<Vec<String>> {
    let english = ids_and_names(&crate::embedded_data::read_data_or_embedded(data_dir, table).unwrap_or_default());
    let theirs = crate::embedded_data::load_data_or_embedded(data_dir, table, |bytes| Ok(ids_and_names(&String::from_utf8_lossy(bytes)))).unwrap_or_default();
    let theirs: std::collections::HashMap<String, String> = theirs.into_iter().collect();
    english
        .into_iter()
        .map(|(id, name)| {
            let mut names: Vec<String> = Vec::new();
            for n in [id.replace('_', " "), name, theirs.get(&id).cloned().unwrap_or_default()] {
                let n = n.trim().to_lowercase();
                if !n.is_empty() && !names.contains(&n) {
                    names.push(n);
                }
            }
            names
        })
        .filter(|names| !names.is_empty())
        .collect()
}

impl PlainWords {
    /// The words from the data folder, in the person's language: a language brings its own list
    /// (`i18n_texts::json`). Read once at the start, with the Library.
    pub fn load(data_dir: &Path) -> PlainWords {
        let read = crate::embedded_data::load_data_or_embedded(data_dir, "front_door/search_words.json", |bytes| serde_json::from_slice::<File>(bytes).map_err(|e| e.to_string()));
        let file = match read {
            Ok(file) => file,
            Err(e) => {
                log::warn!("Plain words: {e}; searches read what is typed as it is");
                return PlainWords::default();
            }
        };
        let mut same = file.same;
        for from in &file.names {
            for names in table_names(data_dir, &from.table) {
                let mut row: Vec<String> = names.iter().flat_map(|n| forms(n)).collect();
                row.push(from.means.clone());
                same.push(row);
            }
        }
        PlainWords { dangers: dangers(file.alone, &file.people), same, ignore: file.ignore }
    }

    /// What was typed as groups: "throwing up" becomes the vomit row, "basil" the plant's own; the
    /// small words are dropped. Words that a person is in danger ("wants to die") are the only group,
    /// whatever else was typed.
    pub fn groups(&self, typed: &str) -> Groups {
        if typed.trim().is_empty() {
            return Vec::new();
        }
        // A phone types ’ where the words here have '.
        let kept: String = typed.to_lowercase().chars().map(|c| if c == '\u{2019}' { '\'' } else { c }).map(|c| if c.is_alphanumeric() || c == '\'' || c == '-' { c } else { ' ' }).collect();
        let mut text = format!(" {} ", kept.split_whitespace().collect::<Vec<_>>().join(" "));
        let whole = |p: &String| if p.chars().any(unspaced) { p.clone() } else { format!(" {p} ") };
        let plain = text.replace('\'', "");
        let said: Vec<&str> = plain.split_whitespace().collect();
        if let Some(danger) = self.dangers.iter().find(|d| d.lines.iter().any(|line| line.fits(&text, &said))) {
            return vec![danger.row.clone()];
        }
        let mut groups: Groups = Vec::new();
        let mut phrases: Vec<(&String, &Vec<String>)> = self.same.iter().flat_map(|row| row.iter().map(move |p| (p, row))).filter(|(p, _)| p.contains(' ') || p.chars().any(unspaced)).collect();
        phrases.sort_by_key(|(p, _)| std::cmp::Reverse(p.chars().count()));
        for (p, row) in phrases {
            let at = whole(p);
            if text.contains(&at) {
                groups.push(row.clone());
                text = text.replacen(&at, " ", 1);
            }
        }
        for word in text.split_whitespace().flat_map(|w| self.pieces(w)) {
            let short = word.chars().count() < 2 && !word.chars().any(unspaced);
            if short || self.ignore.contains(&word) {
                continue;
            }
            let mut group = vec![word.clone()];
            group.extend(self.same.iter().filter(|row| row.contains(&word)).flatten().cloned());
            groups.push(group);
        }
        groups
    }

    /// A word as it is; a run of a language without spaces, what stands between its small words.
    fn pieces(&self, word: &str) -> Vec<String> {
        if !word.chars().any(unspaced) {
            return vec![word.to_string()];
        }
        let mut small: Vec<&String> = self.ignore.iter().filter(|w| w.chars().any(unspaced)).collect();
        small.sort_by_key(|w| std::cmp::Reverse(w.chars().count()));
        let cut = small.iter().fold(word.to_string(), |text, w| text.replace(w.as_str(), " "));
        cut.split_whitespace().map(str::to_string).collect()
    }
}

/// Whether `text` (lower case) has `word` where a word begins: "seal" is in "seals", "rice" is not
/// in "price" nor "peas" in "appeases". A language without spaces is looked for anywhere.
fn has_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        word.chars().next().is_some_and(unspaced) || before.is_none_or(|c| unspaced(c) || !c.is_alphanumeric())
    })
}

/// Whether `text` (lower case) holds any word of `group`.
pub fn holds(text: &str, group: &[String]) -> bool {
    group.iter().any(|w| has_word(text, w))
}

/// Whether `text` (lower case) answers every group. Nothing typed is answered by nothing.
pub fn found(text: &str, groups: &Groups) -> bool {
    !groups.is_empty() && groups.iter().all(|g| holds(text, g))
}

/// What a document is searched by.
pub struct Doc<'a> {
    pub title: &'a str,
    /// What it says it answers (catalog.json `search`), lines apart by `;`.
    pub search: &'a str,
    pub headings: &'a str,
    pub tags: &'a str,
    pub text: &'a str,
}

/// How well a document answers, 0 when a group is nowhere in it. Its title counts most, then its own
/// words for what it answers (more when one line of them says it all: "basil dying" is "my plant is
/// dying", not "my plants from seed; seedlings dying"), its headings, its tags, and its text least:
/// someone typing "botulism" wants the guide about it, not one that names it once.
pub fn rank(doc: &Doc, groups: &Groups) -> u32 {
    if groups.is_empty() {
        return 0;
    }
    let search = doc.search.to_lowercase();
    let parts = [(doc.title.to_lowercase(), 10), (search.clone(), 8), (doc.headings.to_lowercase(), 5), (doc.tags.to_lowercase(), 3), (doc.text.to_lowercase(), 1)];
    let mut score = if search.split(';').any(|line| found(line, groups)) { 8 } else { 0 };
    for group in groups {
        let here: u32 = parts.iter().filter(|(text, _)| holds(text, group)).map(|(_, worth)| worth).sum();
        if here == 0 {
            return 0;
        }
        score += here;
    }
    score
}

/// Which of `passages`, in order, answers the most groups, the first of equals; None when none
/// answers any.
pub fn best_passage<'a>(passages: impl Iterator<Item = &'a str>, groups: &Groups) -> Option<usize> {
    let mut best = None;
    let mut most = 0;
    for (i, text) in passages.enumerate() {
        let low = text.to_lowercase();
        let n = groups.iter().filter(|g| holds(&low, g)).count();
        if n > most {
            (best, most) = (Some(i), n);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(same: &[&[&str]], ignore: &[&str]) -> PlainWords {
        let own = |list: &[&str]| list.iter().map(|w| w.to_string()).collect::<Vec<_>>();
        PlainWords { dangers: Vec::new(), same: same.iter().map(|row| own(row)).collect(), ignore: own(ignore) }
    }

    /// Every word group must match, any one word of a group does, and a phrase goes first.
    #[test]
    fn what_was_typed_becomes_groups_of_words() {
        let w = words(&[&["vomit", "throwing up"], &["leaf", "leaves"]], &["my", "is", "up"]);
        assert_eq!(w.groups("Throwing up!"), vec![vec!["vomit".to_string(), "throwing up".into()]]);
        assert_eq!(w.groups("is my LEAF b"), vec![vec!["leaf".to_string(), "leaf".into(), "leaves".into()]]);
        assert!(w.groups("is my").is_empty(), "only small words: nothing was asked");
        assert!(!found("anything", &Vec::new()));
    }

    /// Words that a person is in danger are looked for alone: the rest of the sentence would hide the
    /// guide that helps. Apostrophes do not count, a phone's ’ neither.
    #[test]
    fn words_of_danger_decide_alone() {
        let danger = vec!["wants to die".to_string(), "don't want to live".into()];
        let w = PlainWords { dangers: dangers(vec![danger.clone()], ""), ..words(&[&["leaf", "leaves"]], &["my"]) };
        for typed in ["My husband wants to die", "I don’t want to live like this", "wants to die, leaf"] {
            assert_eq!(w.groups(typed), vec![danger.clone()], "{typed}");
        }
        assert_eq!(w.groups("my leaf died").len(), 2, "every other word is still looked for");
    }

    /// A line says a sentence in few words: `...` for any words or none, a/b for either, someone for
    /// a person. Without spaces its pieces stand in their order.
    #[test]
    fn a_line_of_danger_fits_many_sentences() {
        let fits = |line: &str, typed: &str| {
            let w = PlainWords { dangers: dangers(vec![vec![line.to_string()]], "someone/nan/he"), ..PlainWords::default() };
            w.groups(typed) == vec![vec![line.to_string()]]
        };
        assert!(fits("someone ... collapsed", "my nan has collapsed in the kitchen") && fits("someone ... collapsed", "hes collapsed"));
        assert!(!fits("someone ... collapsed", "the greenhouse roof collapsed"), "a roof is nobody");
        assert!(fits("took ... pills/tablets", "He took my blood pressure tablets") && !fits("took ... pills/tablets", "tablets he took"));
        assert!(fits("can't wake", "cant wake her") && fits("can't wake", "can’t wake her"));
        assert!(fits("吃了...药", "他吃了很多药") && !fits("吃了...药", "药吃了"));
        assert!(fits("想不开 ", "他想不开") && !fits("想不开 ", "想不开门"), "a space ends the sentence");
    }

    /// WHAT PEOPLE WRITE WHEN SOMEONE IS IN DANGER: each sentence of the shared list is decided by a
    /// danger, and the everyday ones beside it by none (the website's twin: front-door-web.test.js 7d).
    #[test]
    fn a_person_in_danger_is_understood_in_many_words() {
        #[derive(serde::Deserialize)]
        struct Cases {
            danger: std::collections::BTreeMap<String, Vec<String>>,
            everyday: Vec<String>,
        }
        let cases: Cases = serde_json::from_str(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/danger-search-cases.json"))).unwrap();
        let w = PlainWords::load(&crate::storage::data_dir());
        let decided = |q: &String| {
            let got = w.groups(q);
            w.dangers.iter().any(|d| got.len() == 1 && got[0] == d.row)
        };
        let missed: Vec<&String> = cases.danger.values().flatten().filter(|q| !decided(q)).collect();
        let caught: Vec<&String> = cases.everyday.iter().filter(|q| decided(q)).collect();
        assert!(cases.danger.len() > 5 && missed.is_empty() && caught.is_empty(), "missed: {missed:#?}\ncaught: {caught:#?}");
    }

    /// Chinese is written without spaces: a row's phrase is found anywhere in it, the small words are
    /// cut out, and what stands between them is looked for whole.
    #[test]
    fn a_language_without_spaces_is_read_too() {
        let w = words(&[&["番茄", "西红柿", "tomato"]], &["怎么办", "了", "的"]);
        assert_eq!(w.groups("我的西红柿黄了怎么办"), vec![vec!["番茄".to_string(), "西红柿".into(), "tomato".into()], vec!["我".into()], vec!["黄".into()]]);
        assert!(holds("叶子黄了", &["黄".to_string()]));
    }

    /// A word is found where one begins, so a short name is not found inside another word.
    #[test]
    fn a_word_is_found_where_one_begins() {
        let group = |w: &str| vec![w.to_string()];
        assert!(holds("test the seals", &group("seal")) && holds("(tea)", &group("tea")));
        assert!(!holds("a price card", &group("rice")) && !holds("it appears", &group("pea")));
    }

    #[test]
    fn a_name_brings_its_plural() {
        for (one, many) in [("tomato", "tomatoes"), ("strawberry", "strawberries"), ("radish", "radishes"), ("bay", "bays"), ("bean", "beans")] {
            assert_eq!(forms(one), vec![one.to_string(), many.to_string()]);
        }
        assert_eq!(forms("番茄"), vec!["番茄".to_string()]);
    }

    /// The shipped words: every plant of data/plants.csv, by its id, its name and its plural, stands
    /// for "my plant".
    #[test]
    fn every_plants_name_stands_for_my_plant() {
        let w = PlainWords::load(&crate::storage::data_dir());
        for typed in ["basil", "pepper", "Bell Peppers", "aloe vera", "strawberries"] {
            let groups = w.groups(typed);
            assert!(groups.len() == 1 && groups[0].contains(&"my plant".to_string()), "{typed}: {groups:?}");
        }
        assert!(!w.groups("phone")[0].contains(&"my plant".to_string()));
    }
}
