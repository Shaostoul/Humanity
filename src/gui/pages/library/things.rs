//! The Library's catalog of things: what it knows (docs/design/library-catalog.md, rung 1,
//! 2026-12-08). The operator, the same day: "On the library page we should have categories for all
//! the objects/things/stuff for the game for real life stuff ... so people can learn about all the
//! different plants ... when someone picks up an item they can learn what it truly is."
//!
//! WHAT IT READS. `data/things/categories.csv` names every list (plants, items, materials, ...),
//! the file each lives in and which of its columns hold the name, the sentence, the kind;
//! `data/things/columns.csv` names the columns each list shows, their units, and the ones that are
//! links to other entries. Every list's file is then read as a plain table, the same way whatever
//! it holds, so a new list is one row of data and no code (Infinite-of-X). The website reads the
//! same two files and the same tables (web/pages/library-things.js).
//!
//! WHAT IT WORKS OUT, once per reading: each row as a [`Thing`] (its name, sentence, kinds, and
//! whether it is made up for the game, from the rules in the data); the reverse of every link
//! (what uses this, what drops it, what mounts on it); and nothing else. The order a view shows is
//! [`Things::visible`], one function for the tiles, the detailed list and the spreadsheet, so the
//! three can never disagree.
//!
//! WHAT IT NEVER DOES: write a word of its own about a thing. An entry shows the data's values and
//! the data's sentence; prose with its sources is a later rung (the design's section 5), filled
//! by research agents and a critic, because teaching data needs a refutation pass.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};

use humanity_core::i18n::{has, t, t_dyn, tf};

/// The lists of things (`data/things/categories.csv`): the file both apps read first.
pub const CATEGORIES_FILE: &str = "things/categories.csv";
/// The columns each list shows (`data/things/columns.csv`).
pub const COLUMNS_FILE: &str = "things/columns.csv";

/// A value a list's file writes as an id ("root_fill", "wetland"), as words: `things.value.<column>.<id>`
/// in data/i18n/en.json, else the kind's own (`kinds.<id>`) or a skill's name, else the id with spaces
/// ("Gallus domesticus"). A cell that is no id (a formula, a standard's name, a sentence, which a language's own
/// file translates) is shown as the file writes it. The website's twin: library-things.js valueWord.
pub fn value_word(field: &str, value: &str) -> String {
    let id_shaped = value.starts_with(|c: char| c.is_ascii_lowercase()) && value.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_-".contains(c));
    if !id_shaped {
        return value.to_string();
    }
    let id = value.replace('-', "_");
    let (kind, skill) = (format!("kinds.{id}"), format!("skills.{id}.name"));
    let shared = if field.starts_with("skill") { [skill, kind] } else { [kind, skill] };
    for key in std::iter::once(format!("things.value.{field}.{id}")).chain(shared) {
        if has(&key) {
            return t_dyn(&key).to_string();
        }
    }
    if !value.contains('_') {
        return value.to_string();
    }
    let words = value.replace('_', " ");
    let mut chars = words.chars();
    chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
}

/// A data CSV read as text: its header and its rows, each cell trimmed. The rules are
/// `humanity_core::data_parse::parse_csv`'s, so the catalog reads a file exactly as the game does:
/// a byte-order mark is not part of the first line, `#` lines are notes, blank lines are skipped,
/// and a row shorter than the header is padded with empty cells.
#[derive(Debug, Clone, Default)]
pub struct Table {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    pub fn parse(text: &str) -> Result<Table, String> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let kept: String = text
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
            .collect::<Vec<_>>()
            .join("\n");
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(true)
            .flexible(true)
            .trim(csv::Trim::All)
            .from_reader(kept.as_bytes());
        let headers: Vec<String> = reader
            .headers()
            .map_err(|e| tf("things.problem.header", &[("error", &e)]))?
            .iter()
            .map(str::to_string)
            .collect();
        if headers.is_empty() || headers.iter().all(|h| h.is_empty()) {
            return Err(t("things.problem.no_header").to_string());
        }
        let mut rows = Vec::new();
        for record in reader.records() {
            let record = record.map_err(|e| e.to_string())?;
            let mut row: Vec<String> = record.iter().take(headers.len()).map(str::to_string).collect();
            row.resize(headers.len(), String::new());
            rows.push(row);
        }
        Ok(Table { headers, rows })
    }

    /// The index of a column by its header.
    pub fn col(&self, name: &str) -> Option<usize> {
        self.headers.iter().position(|h| h == name)
    }
}

/// One condition of a `skip_when` or `made_up_when` cell: `column=value`, `column=start*`, or
/// `column=*` (any value at all).
#[derive(Debug, Clone, PartialEq)]
struct Cond {
    field: String,
    pattern: String,
}

fn conds(cell: &str) -> Vec<Cond> {
    cell.split('|')
        .filter_map(|c| c.split_once('='))
        .map(|(f, p)| Cond { field: f.trim().to_string(), pattern: p.trim().to_string() })
        .filter(|c| !c.field.is_empty())
        .collect()
}

impl Cond {
    fn holds(&self, value: &str) -> bool {
        if self.pattern == "*" {
            return !value.is_empty();
        }
        match self.pattern.strip_suffix('*') {
            Some(start) => value.starts_with(start),
            None => value == self.pattern,
        }
    }
}

/// What a column holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    /// Sorted as numbers, with its range among others of its kind on the entry.
    Number,
    /// true or false.
    Flag,
    /// Several words in one cell.
    List,
    /// Ids of other entries.
    Link,
}

/// Which half of an entry a column belongs to (the two realities, docs/design/two-realities.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// A fact about the real thing.
    Real,
    /// A rule of the game.
    Game,
    Either,
}

/// One row of `columns.csv`: how a list shows one of its columns.
#[derive(Debug, Clone)]
pub struct Column {
    pub field: String,
    pub unit: String,
    pub kind: Kind,
    /// For a link: the list its ids belong to, and that list's index once read.
    pub link: Option<String>,
    pub link_cat: Option<usize>,
    split: Option<char>,
    part: usize,
    /// One of the list's columns in the spreadsheet and the detailed list.
    pub table: bool,
    pub side: Side,
    inherit: bool,
    /// The list and column whose rows name any of the same ids ("What mounts on it").
    pub pair: Option<(String, String)>,
}

impl Column {
    /// The values a cell holds: its ids for a link (the `part`th piece of each `id:amount` value),
    /// its words for a list, else the cell itself. Empty pieces are left out.
    pub fn values<'a>(&self, cell: &'a str) -> Vec<&'a str> {
        let cell = cell.trim();
        if cell.is_empty() {
            return Vec::new();
        }
        let pieces: Vec<&str> = match self.split {
            Some(c) => cell.split(c).collect(),
            None => vec![cell],
        };
        pieces
            .into_iter()
            .map(|p| if self.kind == Kind::Link && self.split != Some(':') { p.split(':').nth(self.part).unwrap_or("") } else { p })
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect()
    }
}

/// One list of things (a row of `categories.csv`) and what was read of it.
#[derive(Debug, Clone)]
pub struct Category {
    pub id: String,
    pub shelf: String,
    pub file: String,
    pub key: String,
    name: String,
    text: String,
    pub group: String,
    pub sub: String,
    /// A list of its own (false: its rows only add numbers to the same thing's entry elsewhere).
    pub listed: bool,
    /// The list whose ids this file shares (attachments and equipment are items too).
    pub joins: Option<String>,
    skip_when: Vec<Cond>,
    made_up_when: Vec<Cond>,
    pub columns: Vec<Column>,
    pub table: Table,
    pub things: Vec<Thing>,
    /// Why its file could not be read, when it could not (shown, never hidden).
    pub problem: Option<String>,
}

impl Category {
    /// The column spec for a field, when columns.csv has one.
    pub fn column(&self, field: &str) -> Option<&Column> {
        self.columns.iter().find(|c| c.field == field)
    }

    /// A row's cell by column name ("" when the file has no such column).
    pub fn cell<'a>(&'a self, t: &Thing, field: &str) -> &'a str {
        self.table.col(field).and_then(|i| self.table.rows.get(t.row)?.get(i)).map(String::as_str).unwrap_or("")
    }

    /// The columns the spreadsheet and the detailed list show, in columns.csv's order.
    pub fn table_columns(&self) -> impl Iterator<Item = &Column> {
        self.columns.iter().filter(|c| c.table)
    }
}

/// One thing: a row of a list's file.
#[derive(Debug, Clone)]
pub struct Thing {
    /// Its row in the list's table.
    pub row: usize,
    pub key: String,
    pub name: String,
    pub text: String,
    pub group: String,
    pub sub: String,
    /// Made up for the game (magic, alien life, monsters): marked wherever it shows.
    pub made_up: bool,
    /// What a search looks in: name, id, kinds (as ids and as words) and sentence, lower case.
    hay: String,
    /// The name as it sorts (lower case, a leading The, A or An set aside, as the Library's rail).
    sort_name: String,
}

/// A thing by its list and its place in that list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ref {
    pub cat: usize,
    pub thing: usize,
}

/// A row that names this thing through one of its link columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackLink {
    pub from: Ref,
    /// The column, an index into the naming list's `columns`.
    pub column: usize,
}

/// A number's place among others of its kind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Range {
    pub value: f64,
    pub min: f64,
    pub max: f64,
    /// How many of its kind have a number here (itself included).
    pub count: usize,
}

/// How a view is ordered.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SortBy {
    /// Best match first while searching, else by name.
    #[default]
    Best,
    Name,
    /// By list (the "All" view), then name.
    List,
    /// By kind (the group column's value, whatever each list calls it), then name.
    Kind,
    /// By one column of the list.
    Field(String),
}

/// What the views show: the search, the list, the kind, real or made up, and the order. The same
/// query gives the same things in the same order in every view ([`Things::visible`]).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Query {
    pub text: String,
    /// One list, or every listed one.
    pub category: Option<usize>,
    /// One kind within the list (its group column's value).
    pub group: Option<String>,
    /// The things made up for the game instead of the real ones.
    pub made_up: bool,
    pub sort: SortBy,
    pub descending: bool,
}

/// Every list, read.
#[derive(Debug, Clone, Default)]
pub struct Things {
    pub categories: Vec<Category>,
    /// Per list, a thing's index by its key.
    index: Vec<HashMap<String, usize>>,
    back: HashMap<Ref, Vec<BackLink>>,
    /// Lines a person or a test can read: a list whose file could not be read, a row missing its
    /// key, a column columns.csv names that the file does not have.
    pub problems: Vec<String>,
    /// Which reading this is (a new number every reading), for the views' kept order.
    pub generation: u64,
    /// Whether anything has been read (an unread catalog draws nothing but a reading).
    pub read: bool,
}

static GENERATION: AtomicU64 = AtomicU64::new(1);

/// A number in a cell, when it is one.
pub fn number(cell: &str) -> Option<f64> {
    let c = cell.trim();
    if c.is_empty() {
        return None;
    }
    c.parse::<f64>().ok().filter(|v| v.is_finite())
}

impl Things {
    /// Read the catalog from a data folder: each file the data folder's copy, else the copy built
    /// into the exe where there is one (the game's own rule, `read_data_or_embedded`).
    pub fn from_dir(dir: &std::path::Path) -> Things {
        Things::load(&|rel| humanity_core::embedded_data::read_data_or_embedded(dir, rel).map(|t| humanity_core::data_words::text(rel, t)))
    }

    /// Read the catalog through `read` (a path under data/ to its text).
    pub fn load(read: &dyn Fn(&str) -> Option<String>) -> Things {
        let mut out = Things { generation: GENERATION.fetch_add(1, Ordering::Relaxed), read: true, ..Things::default() };
        let cats = match read(CATEGORIES_FILE).map(|t| Table::parse(&t)) {
            Some(Ok(t)) => t,
            Some(Err(e)) => {
                out.problems.push(tf("things.problem.file", &[("file", &CATEGORIES_FILE), ("error", &e)]));
                return out;
            }
            None => {
                out.problems.push(tf("things.problem.unread", &[("file", &CATEGORIES_FILE)]));
                return out;
            }
        };
        let cols = match read(COLUMNS_FILE).map(|t| Table::parse(&t)) {
            Some(Ok(t)) => t,
            Some(Err(e)) => {
                out.problems.push(tf("things.problem.file", &[("file", &COLUMNS_FILE), ("error", &e)]));
                Table::default()
            }
            None => Table::default(),
        };
        let get = |t: &Table, row: &[String], name: &str| t.col(name).and_then(|i| row.get(i)).cloned().unwrap_or_default();
        for row in &cats.rows {
            let id = get(&cats, row, "id");
            if id.is_empty() || out.categories.iter().any(|c| c.id == id) {
                continue;
            }
            let file = get(&cats, row, "file");
            let (table, problem) = match read(&file).map(|t| Table::parse(&t)) {
                Some(Ok(t)) => (t, None),
                Some(Err(e)) => (Table::default(), Some(tf("things.problem.file", &[("file", &file), ("error", &e)]))),
                None => (Table::default(), Some(tf("things.problem.unread", &[("file", &file)]))),
            };
            if let Some(p) = &problem {
                out.problems.push(p.clone());
            }
            let columns: Vec<Column> = cols
                .rows
                .iter()
                .filter(|r| get(&cols, r, "category") == id)
                .map(|r| {
                    let kind = match get(&cols, r, "kind").as_str() {
                        "number" => Kind::Number,
                        "flag" => Kind::Flag,
                        "list" => Kind::List,
                        "link" => Kind::Link,
                        _ => Kind::Text,
                    };
                    let link = Some(get(&cols, r, "link")).filter(|l| !l.is_empty());
                    let pair = get(&cols, r, "pair").split_once('.').map(|(a, b)| (a.to_string(), b.to_string()));
                    Column {
                        field: get(&cols, r, "field"),
                        unit: get(&cols, r, "unit"),
                        kind,
                        link,
                        link_cat: None,
                        split: get(&cols, r, "split").chars().next(),
                        part: get(&cols, r, "part").parse().unwrap_or(0),
                        table: get(&cols, r, "table") == "y",
                        side: match get(&cols, r, "side").as_str() {
                            "real" => Side::Real,
                            "game" => Side::Game,
                            _ => Side::Either,
                        },
                        inherit: get(&cols, r, "inherit") == "y",
                        pair,
                    }
                })
                .collect();
            for c in &columns {
                if problem.is_none() && table.col(&c.field).is_none() {
                    out.problems.push(tf("things.problem.no_column", &[("columns", &COLUMNS_FILE), ("list", &id), ("field", &c.field), ("file", &file)]));
                }
            }
            out.categories.push(Category {
                id: id.clone(),
                shelf: get(&cats, row, "shelf"),
                file,
                key: Some(get(&cats, row, "key")).filter(|k| !k.is_empty()).unwrap_or_else(|| "id".to_string()),
                name: get(&cats, row, "name"),
                text: get(&cats, row, "text"),
                group: get(&cats, row, "group"),
                sub: get(&cats, row, "sub"),
                listed: get(&cats, row, "listed") != "no",
                joins: Some(get(&cats, row, "joins")).filter(|j| !j.is_empty()),
                skip_when: conds(&get(&cats, row, "skip_when")),
                made_up_when: conds(&get(&cats, row, "made_up_when")),
                columns,
                table,
                things: Vec::new(),
                problem,
            });
        }
        out.build_things();
        out.resolve_links();
        out.mark_made_up();
        out.build_back_links();
        out
    }

    /// Each list's rows as things: kept rows, their keys indexed, their names and sentences
    /// (borrowed from another list where categories.csv says `<list>.<column>`).
    fn build_things(&mut self) {
        // First pass: keys and the list's own columns.
        for ci in 0..self.categories.len() {
            let cat = &self.categories[ci];
            let key_col = cat.table.col(&cat.key);
            let mut things = Vec::new();
            let mut index = HashMap::new();
            if key_col.is_none() && cat.problem.is_none() {
                self.problems.push(tf("things.problem.no_key", &[("file", &cat.file), ("key", &cat.key)]));
            }
            for (ri, row) in cat.table.rows.iter().enumerate() {
                let cell = |name: &str| cat.table.col(name).and_then(|i| row.get(i)).map(String::as_str).unwrap_or("");
                if cat.skip_when.iter().any(|c| c.holds(cell(&c.field))) {
                    continue;
                }
                let Some(key) = key_col.and_then(|i| row.get(i)).filter(|k| !k.is_empty()) else { continue };
                if index.contains_key(key) {
                    self.problems.push(tf("things.problem.twice", &[("file", &cat.file), ("id", key)]));
                    continue;
                }
                let made_up = cat.made_up_when.iter().any(|c| c.holds(cell(&c.field)));
                index.insert(key.clone(), things.len());
                things.push(Thing {
                    row: ri,
                    key: key.clone(),
                    name: if cat.name.contains('.') { String::new() } else { cell(&cat.name).to_string() },
                    text: if cat.text.contains('.') { String::new() } else { cell(&cat.text).to_string() },
                    group: cell(&cat.group).to_string(),
                    sub: cell(&cat.sub).to_string(),
                    made_up,
                    hay: String::new(),
                    sort_name: String::new(),
                });
            }
            self.categories[ci].things = things;
            self.index.push(index);
        }
        // Second pass: borrowed names and sentences, then what a search looks in.
        for ci in 0..self.categories.len() {
            for spec_is_name in [true, false] {
                let spec = if spec_is_name { self.categories[ci].name.clone() } else { self.categories[ci].text.clone() };
                let Some((list, field)) = spec.split_once('.') else { continue };
                let Some(src) = self.category(list) else { continue };
                let values: Vec<String> = self.categories[ci]
                    .things
                    .iter()
                    .map(|t| self.index[src].get(&t.key).map(|&i| self.categories[src].cell(&self.categories[src].things[i], field).to_string()).unwrap_or_default())
                    .collect();
                for (t, v) in self.categories[ci].things.iter_mut().zip(values) {
                    if spec_is_name {
                        t.name = v;
                    } else {
                        t.text = v;
                    }
                }
            }
            let (group, sub) = (self.categories[ci].group.clone(), self.categories[ci].sub.clone());
            for t in self.categories[ci].things.iter_mut() {
                if t.name.is_empty() {
                    t.name = t.key.clone();
                }
                let kinds = [value_word(&group, &t.group), value_word(&sub, &t.sub)].join(" ");
                t.hay = format!("{} {} {} {} {kinds} {}", t.name, t.key, t.group, t.sub, t.text).to_lowercase();
                t.sort_name = super::title_sort_key(&t.name);
            }
        }
    }

    fn resolve_links(&mut self) {
        let ids: Vec<String> = self.categories.iter().map(|c| c.id.clone()).collect();
        for cat in self.categories.iter_mut() {
            for col in cat.columns.iter_mut() {
                col.link_cat = col.link.as_ref().and_then(|l| ids.iter().position(|i| i == l));
                if col.kind == Kind::Link && col.link_cat.is_none() {
                    self.problems.push(tf("things.problem.no_list", &[("columns", &COLUMNS_FILE), ("list", &cat.id), ("field", &col.field), ("categories", &CATEGORIES_FILE)]));
                }
            }
        }
    }

    /// Made up by the data's rules, then by inheritance: a thing every naming row of an inherit
    /// link is made up is made up too (until nothing changes), and a joined row is what its base is.
    fn mark_made_up(&mut self) {
        for _ in 0..4 {
            let mut namers: BTreeMap<Ref, bool> = BTreeMap::new();
            for cat in &self.categories {
                for col in cat.columns.iter().filter(|c| c.inherit && c.kind == Kind::Link) {
                    let Some(target) = col.link_cat else { continue };
                    for t in &cat.things {
                        for id in col.values(cat.cell(t, &col.field)) {
                            if let Some(&ti) = self.index[target].get(id) {
                                let all = namers.entry(Ref { cat: target, thing: ti }).or_insert(true);
                                *all &= t.made_up;
                            }
                        }
                    }
                }
            }
            let mut changed = false;
            for (r, all) in namers {
                if all && !self.categories[r.cat].things[r.thing].made_up {
                    self.categories[r.cat].things[r.thing].made_up = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        for ci in 0..self.categories.len() {
            let Some(base) = self.categories[ci].joins.clone().and_then(|j| self.category(&j)) else { continue };
            for ti in 0..self.categories[ci].things.len() {
                let key = &self.categories[ci].things[ti].key;
                if let Some(&bi) = self.index[base].get(key) {
                    let m = self.categories[base].things[bi].made_up;
                    self.categories[ci].things[ti].made_up = m;
                }
            }
        }
    }

    fn build_back_links(&mut self) {
        let mut back: HashMap<Ref, Vec<BackLink>> = HashMap::new();
        for (ci, cat) in self.categories.iter().enumerate() {
            for (k, col) in cat.columns.iter().enumerate() {
                let Some(target) = col.link_cat else { continue };
                for (ti, t) in cat.things.iter().enumerate() {
                    let mut seen = HashSet::new();
                    for id in col.values(cat.cell(t, &col.field)) {
                        if let Some(&to) = self.index[target].get(id) {
                            if seen.insert(to) {
                                back.entry(Ref { cat: target, thing: to }).or_default().push(BackLink { from: Ref { cat: ci, thing: ti }, column: k });
                            }
                        }
                    }
                }
            }
        }
        self.back = back;
    }

    /// A list's index by its id.
    pub fn category(&self, id: &str) -> Option<usize> {
        self.categories.iter().position(|c| c.id == id)
    }

    pub fn thing(&self, r: Ref) -> &Thing {
        &self.categories[r.cat].things[r.thing]
    }

    /// A thing by its list's id and its key.
    pub fn find(&self, cat: &str, key: &str) -> Option<Ref> {
        let c = self.category(cat)?;
        self.index.get(c)?.get(key).map(|&t| Ref { cat: c, thing: t })
    }

    /// A row's cell by column name.
    pub fn cell(&self, r: Ref, field: &str) -> &str {
        let cat = &self.categories[r.cat];
        cat.cell(&cat.things[r.thing], field)
    }

    /// The ids a link cell names, each with the entry it opens (None: the data names an id no
    /// list holds, shown as plain words, never as a link that goes nowhere).
    pub fn links(&self, r: Ref, col: &Column) -> Vec<(String, Option<Ref>)> {
        col.values(self.cell(r, &col.field))
            .into_iter()
            .map(|id| (id.to_string(), col.link_cat.and_then(|c| self.index[c].get(id).map(|&t| Ref { cat: c, thing: t }))))
            .collect()
    }

    /// The same thing in every list that shares its ids, itself first (an attachment is also an
    /// item and may have equipment numbers).
    pub fn same_thing(&self, r: Ref) -> Vec<Ref> {
        let key = &self.thing(r).key;
        let base = self.categories[r.cat].joins.as_deref().and_then(|j| self.category(j)).unwrap_or(r.cat);
        let mut out = vec![r];
        for (ci, cat) in self.categories.iter().enumerate() {
            if ci == r.cat {
                continue;
            }
            let shares = ci == base || cat.joins.as_deref().and_then(|j| self.category(j)) == Some(base);
            if shares {
                if let Some(&t) = self.index[ci].get(key) {
                    out.push(Ref { cat: ci, thing: t });
                }
            }
        }
        out
    }

    /// The rows that name this thing (or the same thing in a list sharing its ids) through a link.
    pub fn back_links(&self, r: Ref) -> Vec<BackLink> {
        let mut out = Vec::new();
        for s in self.same_thing(r) {
            if let Some(b) = self.back.get(&s) {
                out.extend(b.iter().copied());
            }
        }
        out
    }

    /// For a column with a pair: the rows of the paired list whose paired column names any id this
    /// row's column names (an item offering a Picatinny rail, and every attachment that fits one).
    pub fn pairs(&self, r: Ref, col: &Column) -> Vec<Ref> {
        let Some((list, field)) = &col.pair else { return Vec::new() };
        let Some(pc) = self.category(list) else { return Vec::new() };
        let Some(pcol) = self.categories[pc].column(field) else { return Vec::new() };
        let mine: HashSet<&str> = col.values(self.cell(r, &col.field)).into_iter().collect();
        if mine.is_empty() {
            return Vec::new();
        }
        let cat = &self.categories[pc];
        let mut out: Vec<Ref> = cat
            .things
            .iter()
            .enumerate()
            .filter(|(ti, t)| Ref { cat: pc, thing: *ti } != r && pcol.values(cat.cell(t, field)).iter().any(|v| mine.contains(v)))
            .map(|(ti, _)| Ref { cat: pc, thing: ti })
            .collect();
        out.sort_by(|a, b| self.thing(*a).sort_name.cmp(&self.thing(*b).sort_name));
        out
    }

    /// A number's place among others of its kind: the same list, and the same kind within it when
    /// the list has kinds and this thing names one. None when fewer than two have a number, or when
    /// they all hold the same one (a range of "0 to 0" teaches nothing).
    pub fn range(&self, r: Ref, field: &str) -> Option<Range> {
        let value = number(self.cell(r, field))?;
        let cat = &self.categories[r.cat];
        let group = &self.thing(r).group;
        let (mut min, mut max, mut count) = (f64::INFINITY, f64::NEG_INFINITY, 0usize);
        for t in &cat.things {
            if !group.is_empty() && &t.group != group {
                continue;
            }
            if let Some(v) = number(cat.cell(t, field)) {
                min = min.min(v);
                max = max.max(v);
                count += 1;
            }
        }
        (count >= 2 && max > min).then_some(Range { value, min, max, count })
    }

    /// The kinds within a list (its group column's values) and how many of the query's things are
    /// each, in the order they first appear in the file.
    pub fn groups(&self, cat: usize, made_up: bool) -> Vec<(String, usize)> {
        let mut out: Vec<(String, usize)> = Vec::new();
        for t in self.categories[cat].things.iter().filter(|t| t.made_up == made_up && !t.group.is_empty()) {
            match out.iter_mut().find(|(g, _)| *g == t.group) {
                Some((_, n)) => *n += 1,
                None => out.push((t.group.clone(), 1)),
            }
        }
        out
    }

    /// How many things a list shows, real or made up.
    pub fn count(&self, cat: usize, made_up: bool) -> usize {
        self.categories[cat].things.iter().filter(|t| t.made_up == made_up).count()
    }

    /// How many things "All" shows, real or made up: every listed list, a joined row once.
    pub fn count_all(&self, made_up: bool) -> usize {
        self.categories
            .iter()
            .enumerate()
            .filter(|(_, c)| c.listed)
            .map(|(ci, c)| c.things.iter().filter(|t| t.made_up == made_up && !self.shown_with_base(ci, t)).count())
            .sum()
    }

    /// Whether the "All" view leaves this joined row out because its base row is listed (one
    /// thing, one place in "All").
    fn shown_with_base(&self, ci: usize, t: &Thing) -> bool {
        let Some(base) = self.categories[ci].joins.as_deref().and_then(|j| self.category(j)) else { return false };
        self.categories[base].listed && self.index[base].contains_key(&t.key)
    }

    /// THE ORDER EVERY VIEW SHOWS: the things the query asks for, in the query's order. The tiles,
    /// the detailed list and the spreadsheet all draw this list and nothing else.
    ///
    /// A search's words must all appear in a thing's name, id, kinds or sentence. Best order, while
    /// searching: the name equal to the search, then starting with it, then containing it, then
    /// holding all its words, then the rest; ties (and no search) by name, A to Z.
    pub fn visible(&self, q: &Query) -> Vec<Ref> {
        let full = q.text.trim().to_lowercase();
        let words: Vec<&str> = full.split_whitespace().collect();
        let mut out = Vec::new();
        for (ci, cat) in self.categories.iter().enumerate() {
            match q.category {
                Some(c) if c != ci => continue,
                None if !cat.listed => continue,
                _ => {}
            }
            for (ti, t) in cat.things.iter().enumerate() {
                if t.made_up != q.made_up {
                    continue;
                }
                if q.category.is_none() && self.shown_with_base(ci, t) {
                    continue;
                }
                if q.category.is_some() && q.group.as_ref().is_some_and(|g| &t.group != g) {
                    continue;
                }
                if !words.iter().all(|w| t.hay.contains(w)) {
                    continue;
                }
                out.push(Ref { cat: ci, thing: ti });
            }
        }
        let score = |r: &Ref| -> u8 {
            if full.is_empty() {
                return 0;
            }
            let n = self.thing(*r).name.to_lowercase();
            if n == full {
                0
            } else if n.starts_with(&full) {
                1
            } else if n.contains(&full) {
                2
            } else if words.iter().all(|w| n.contains(w)) {
                3
            } else {
                4
            }
        };
        let by_name = |a: &Ref, b: &Ref| self.thing(*a).sort_name.cmp(&self.thing(*b).sort_name).then(a.cmp(b));
        match &q.sort {
            SortBy::Best => out.sort_by_cached_key(|r| (score(r), self.thing(*r).sort_name.clone(), *r)),
            SortBy::Name => out.sort_by(by_name),
            SortBy::List => out.sort_by(|a, b| a.cat.cmp(&b.cat).then_with(|| by_name(a, b))),
            SortBy::Kind => out.sort_by_cached_key(|r| {
                let t = self.thing(*r);
                (t.group.is_empty(), t.group.to_lowercase(), t.sort_name.clone(), *r)
            }),
            SortBy::Field(f) => {
                let numeric = q.category.and_then(|c| self.categories[c].column(f)).is_some_and(|c| c.kind == Kind::Number);
                if numeric {
                    out.sort_by(|a, b| match (number(self.cell(*a, f)), number(self.cell(*b, f))) {
                        (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal).then_with(|| by_name(a, b)),
                        (Some(_), None) => std::cmp::Ordering::Less,
                        (None, Some(_)) => std::cmp::Ordering::Greater,
                        (None, None) => by_name(a, b),
                    });
                } else {
                    out.sort_by_cached_key(|r| {
                        let v = self.cell(*r, f).to_lowercase();
                        (v.is_empty(), v, self.thing(*r).sort_name.clone(), *r)
                    });
                }
            }
        }
        if q.descending {
            // Reversed, except that a thing with no value stays at the end either way.
            let keep_last = |r: &Ref| match &q.sort {
                SortBy::Field(f) => self.cell(*r, f).trim().is_empty(),
                SortBy::Kind => self.thing(*r).group.is_empty(),
                _ => false,
            };
            let (mut have, none): (Vec<Ref>, Vec<Ref>) = out.into_iter().partition(|r| !keep_last(r));
            have.reverse();
            have.extend(none);
            out = have;
        }
        out
    }
}

#[cfg(test)]
#[path = "things_tests.rs"]
mod tests;
