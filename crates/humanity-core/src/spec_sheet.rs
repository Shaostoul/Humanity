//! SPEC SHEETS (docs/design/spec-sheets.md): the rows of one kind of thing's sheet, as data. One file a kind in
//! `data/sheets/` lists its groups and rows in order; each row names its label, its hint, and WHERE its number comes
//! from. It never holds a number: the thing's own data and the game's own sums do (`facts`), so a sheet can't say
//! anything the game doesn't do.
//!
//! The facts are one JSON object, made by whoever knows the thing (a ship's are
//! `humanity_systems::ship_sheet::facts`). A row's `from` is the way into it: "figures.turn_s".
//!
//! Plain data and words, no drawing: the app's sheet is `src/gui/widgets/spec_sheet.rs`, the website's
//! `web/shared/spec-sheet.js`, which says a number the same way (`words` below is its twin).

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One kind's sheet (`data/sheets/<kind>.ron`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sheet {
    /// What such a thing is, in a line or two, a key of data/i18n/en.json.
    pub about: String,
    pub groups: Vec<Group>,
}

/// Rows that belong together, under a heading.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub title: String,
    pub rows: Vec<Row>,
}

/// One line of the sheet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub label: String,
    pub hint: String,
    /// The way to its value in the facts, its steps parted by dots.
    pub from: String,
    /// The way to a second value beside the first, for a thing measured two ways ("34 by 55 m"). Empty for one value.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub by: String,
    pub unit: Unit,
    /// Under "More numbers", not in the short list.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub more: bool,
}

/// How a value is said.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unit {
    /// How many: 33,154.
    Count,
    /// 4,612 m, and 722 mm under a metre.
    Metres,
    /// 6.31 km.
    Kilometres,
    SquareMetres,
    /// 906 million tonnes.
    Tonnes,
    /// 96 seconds.
    Seconds,
    /// 150 m a second (539 km an hour).
    Speed,
    /// In g, the weight people have on Earth: 1.0 g.
    Gravity,
    /// A share of one, said as a percentage: 1.9%.
    Percent,
    /// Watts: 302 MW.
    Watts,
    /// How hard a material is pulled, in megapascals.
    Megapascals,
    /// Months: 5.2 months.
    Months,
    /// A name: the value is a key of data/i18n/en.json.
    Name,
}

/// What the facts say to a row.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer<'a> {
    Number(f64),
    Two(f64, f64),
    Name(&'a str),
    /// This thing has none (a ship without a mast has no mast's length): the row is left out.
    None,
    /// Nobody knows it: the row asks for something the facts don't hold, which is a mistake in the file.
    Unknown,
}

impl Sheet {
    pub fn from_ron(text: &str) -> Result<Sheet, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }

    pub fn rows(&self) -> impl Iterator<Item = &Row> {
        self.groups.iter().flat_map(|g| &g.rows)
    }
}

impl Row {
    pub fn answer<'a>(&self, facts: &'a Value) -> Answer<'a> {
        let find = |way: &str| way.split('.').try_fold(facts, |at, step| match at {
            // Past something the thing doesn't have, there is nothing either.
            Value::Null => Some(at),
            Value::Array(list) => list.get(step.parse::<usize>().ok()?),
            _ => at.get(step),
        });
        let Some(value) = find(&self.from) else { return Answer::Unknown };
        let second = match self.by.as_str() {
            "" => None,
            way => match find(way) {
                Some(v) => Some(v),
                None => return Answer::Unknown,
            },
        };
        match (value, second, self.unit) {
            (Value::Null, _, _) | (_, Some(Value::Null), _) => Answer::None,
            (Value::String(key), None, Unit::Name) => Answer::Name(key),
            (_, _, Unit::Name) => Answer::Unknown,
            (v, None, _) => v.as_f64().map_or(Answer::Unknown, Answer::Number),
            (v, Some(w), _) => match (v.as_f64(), w.as_f64()) {
                (Some(a), Some(b)) => Answer::Two(a, b),
                _ => Answer::Unknown,
            },
        }
    }
}

/// `n` with so many decimals and its thousands marked: 4,612 or 6.31.
pub fn number(n: f64, decimals: usize) -> String {
    let plain = format!("{:.*}", decimals, n.abs());
    let (whole, part) = plain.split_once('.').map_or((plain.as_str(), None), |(w, p)| (w, Some(p)));
    let mut out = String::new();
    if n < 0.0 && plain.bytes().any(|b| (b'1'..=b'9').contains(&b)) {
        out.push('-');
    }
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if let Some(p) = part {
        out.push('.');
        out.push_str(p);
    }
    out
}

/// A number in its unit's words, and which key of data/i18n/en.json says it: the figure to fill in, the key, and a
/// second figure where the words take one. LOCKSTEP with `words` in web/shared/spec-sheet.js.
pub fn said(unit: Unit, n: f64) -> (&'static str, String, Option<String>) {
    let one = |key: &'static str, decimals: usize, n: f64| (key, number(n, decimals), None);
    match unit {
        Unit::Count | Unit::Name => one("spec_sheet.units.count", 0, n),
        Unit::Metres if n.abs() < 1.0 => one("spec_sheet.units.millimetres", 0, n * 1000.0),
        Unit::Metres => one("spec_sheet.units.metres", 0, n),
        Unit::Kilometres => one("spec_sheet.units.kilometres", 2, n / 1000.0),
        Unit::SquareMetres => one("spec_sheet.units.square_metres", 0, n),
        Unit::Tonnes if n.abs() >= 1e6 => one("spec_sheet.units.million_tonnes", if n.abs() < 1e7 { 1 } else { 0 }, n / 1e6),
        Unit::Tonnes => one("spec_sheet.units.tonnes", 0, n),
        Unit::Seconds => one("spec_sheet.units.seconds", 0, n),
        Unit::Speed => ("spec_sheet.units.speed", number(n, 0), Some(number(n * 3.6, 0))),
        Unit::Gravity => one("spec_sheet.units.gravity", 1, n),
        Unit::Percent => one("spec_sheet.units.percent", 1, n * 100.0),
        Unit::Watts if n.abs() >= 1e9 => one("spec_sheet.units.gigawatts", 1, n / 1e9),
        Unit::Watts => one("spec_sheet.units.megawatts", 0, n / 1e6),
        Unit::Megapascals => one("spec_sheet.units.megapascals", 0, n),
        Unit::Months => one("spec_sheet.units.months", 1, n),
    }
}

/// An answer in the person's language: "4,612 m". None for a row to leave out.
#[cfg(feature = "native")]
pub fn words(unit: Unit, answer: &Answer) -> Option<String> {
    let say = |n: f64| {
        let (key, a, b) = said(unit, n);
        match &b {
            Some(b) => crate::i18n::tf(key, &[("n", &a), ("m", b)]),
            None => crate::i18n::tf(key, &[("n", &a)]),
        }
    };
    match *answer {
        Answer::Number(n) => Some(say(n)),
        Answer::Two(a, b) => Some(crate::i18n::tf("spec_sheet.units.by", &[("a", &said(unit, a).1), ("b", &say(b))])),
        Answer::Name(key) => Some(crate::i18n::t_dyn(key).to_string()),
        Answer::None | Answer::Unknown => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn row(from: &str, by: Option<&str>, unit: Unit) -> Row {
        Row { label: "l".into(), hint: "h".into(), from: from.into(), by: by.unwrap_or_default().into(), unit, more: false }
    }

    /// WHAT THE THING HAS, WHAT IT HASN'T, AND WHAT NOBODY KNOWS are three answers: a ship with no mast leaves its
    /// mast's rows out in silence, and a row that names nothing real is told apart, so the sheet can say so.
    #[test]
    fn a_row_tells_what_the_thing_has_not_from_what_nobody_knows() {
        let facts = json!({ "sums": { "turn_s": 96.0, "mast": null, "name": "a.key" }, "rings": [{ "x": 3 }] });
        assert_eq!(row("sums.turn_s", None, Unit::Seconds).answer(&facts), Answer::Number(96.0));
        assert_eq!(row("rings.0.x", Some("sums.turn_s"), Unit::Metres).answer(&facts), Answer::Two(3.0, 96.0));
        assert_eq!(row("sums.name", None, Unit::Name).answer(&facts), Answer::Name("a.key"));
        assert_eq!(row("sums.mast", None, Unit::Metres).answer(&facts), Answer::None);
        assert_eq!(row("sums.mast.long", None, Unit::Metres).answer(&facts), Answer::None, "nothing past what it hasn't");
        assert_eq!(row("sums.turns", None, Unit::Seconds).answer(&facts), Answer::Unknown, "a word misspelt");
        assert_eq!(row("sums.name", None, Unit::Metres).answer(&facts), Answer::Unknown, "a name is no length");
        assert_eq!(row("sums.turn_s", None, Unit::Name).answer(&facts), Answer::Unknown, "a number is no name");
    }

    /// A VALUE TYPED INTO THE FILE IS REFUSED: a row has no place for one.
    #[test]
    fn a_number_cannot_be_typed_into_a_sheet() {
        let sheet = |row: &str| Sheet::from_ron(&format!("(about: \"a\", groups: [(title: \"t\", rows: [({row})])])"));
        assert!(sheet("label: \"l\", hint: \"h\", from: \"sums.turn_s\", unit: Seconds").is_ok());
        assert!(sheet("label: \"l\", hint: \"h\", from: \"sums.turn_s\", unit: Seconds, value: 96").is_err());
        assert!(sheet("label: \"l\", hint: \"h\", from: 96, unit: Seconds").is_err());
    }

    /// Numbers as people read them.
    #[test]
    fn a_number_is_said_the_way_people_read_it() {
        let say = |unit, n| said(unit, n).1;
        assert_eq!(say(Unit::Count, 33154.0), "33,154");
        assert_eq!(say(Unit::Metres, 4612.4), "4,612");
        assert_eq!(said(Unit::Metres, 0.722), ("spec_sheet.units.millimetres", "722".into(), None));
        assert_eq!(say(Unit::Kilometres, 6312.0), "6.31");
        assert_eq!(said(Unit::Tonnes, 9.06e8), ("spec_sheet.units.million_tonnes", "906".into(), None));
        assert_eq!(said(Unit::Tonnes, 1234567.0).1, "1.2");
        assert_eq!(said(Unit::Tonnes, 12345.0), ("spec_sheet.units.tonnes", "12,345".into(), None));
        assert_eq!(said(Unit::Speed, 149.6), ("spec_sheet.units.speed", "150".into(), Some("539".into())));
        assert_eq!(say(Unit::Percent, 0.0187), "1.9");
        assert_eq!(said(Unit::Watts, 3.02e8), ("spec_sheet.units.megawatts", "302".into(), None));
        assert_eq!(said(Unit::Watts, 2.0536e10), ("spec_sheet.units.gigawatts", "20.5".into(), None));
        assert_eq!(number(-0.2, 0), "0");
        assert_eq!(number(-1234.5, 1), "-1,234.5");
    }
}
