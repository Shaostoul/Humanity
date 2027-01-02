//! What giving goes to (2027-01-01, docs/design/funding.md): the monthly steps and the wishlist of the
//! Donate page. The shape, its limits, and the arithmetic both apps and the server agree on.
//! `web/shared/giving.js` is the twin; `scripts/tests/fixtures/giving-v1.json` holds the two to the same sums.
//!
//! A STEP is an amount a month and what it makes possible. Nobody types the amount: it is the sum of the
//! step's LINES, one for each thing that is paid, and a step stands on the ones before it, so the second
//! one's amount holds the first one's. Each line says the month its figure is from, and may say what it
//! changes to and on which day, so a price known to rise is right on the day it rises without anybody
//! opening the editor.
//!
//! A WISH is one thing that would help: a need or a want, a price where one is known (with the day it was
//! read), and once it is there, the day it came and a thank-you.
//!
//! Both lists ship as data (`data/donate/steps.json`, `data/donate/wishlist.json`). A server's owner changes
//! them in Server Settings (src/relay/admin/giving.rs); a list nobody changed is the shipped one.
//!
//! MONEY is US dollars as decimal text and is added up in whole cents. What is shown is rounded
//! ([`about`]), because the figures are not exact either.

use serde::{Deserialize, Serialize};

use crate::calendar::parse_date;
use crate::server_books::{cents, is_id, is_link, words, Every};

/// The most steps, lines of a step, and wishes.
pub const STEPS_MAX: usize = 12;
pub const LINES_MAX: usize = 20;
pub const WISHES_MAX: usize = 100;

/// The longest texts, in characters.
pub const NAME_MAX: usize = 60;
pub const TEXT_MAX: usize = 240;

/// One thing a step pays.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    pub id: String,
    pub what: String,
    /// What it costs each time.
    pub usd: String,
    pub every: Every,
    /// The month the figure is from, `YYYY-MM`.
    pub as_of: String,
    /// What it changes to, and the day it does. Both or neither.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub later_usd: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub later_from: String,
}

/// An amount a month, and what it makes possible.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub id: String,
    /// A picture of data/gui/icons, by its name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
    pub name: String,
    /// One line on what it makes possible.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub brings: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<Line>,
    /// What the figures are, in plain words, where they are somebody else's.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// The source's own line, as it asks to be named.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cite: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub link: String,
}

/// Whether the work waits for it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Need,
    Want,
}

/// One thing that would help.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wish {
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
    pub name: String,
    /// Why it helps.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
    pub kind: Kind,
    /// The price, where one is known, and the day it was read.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub usd: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub usd_read: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub link: String,
    /// What it is made of, for a wish of several things: a file of `data/donate/parts/`, whose prices are then its price.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub parts: String,
    /// The day it came, and the thank-you.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub got: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub thanks: String,
}

/// What a server's owner changed: None is the shipped list.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Giving {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<Step>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wishes: Option<Vec<Wish>>,
}

// ── The sums ──

/// What a step comes to on a day, in US cents a month.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Amount {
    /// Its own lines.
    pub own: i64,
    /// With every step before it.
    pub total: i64,
    /// The next day `total` changes, and what it is from then on.
    pub next: Option<(i64, i64)>,
}

/// What `lines` come to on `day`, in cents a month: a line by the year counts a twelfth, and the rounding
/// is done once, at the end.
fn month_cents(lines: &[&Line], day: i64) -> i64 {
    let twelfths: i64 = lines
        .iter()
        .map(|l| {
            let later = parse_date(&l.later_from).is_some_and(|from| day >= from);
            let c = cents(if later { &l.later_usd } else { &l.usd }).unwrap_or(0);
            c * if l.every == Every::Month { 12 } else { 1 }
        })
        .sum();
    (twelfths + 6) / 12
}

/// What each step comes to on `day`.
pub fn amounts(steps: &[Step], day: i64) -> Vec<Amount> {
    let mut so_far: Vec<&Line> = Vec::new();
    steps
        .iter()
        .map(|s| {
            so_far.extend(&s.lines);
            let total = month_cents(&so_far, day);
            let mut days: Vec<i64> = so_far.iter().filter_map(|l| parse_date(&l.later_from)).filter(|d| *d > day).collect();
            days.sort_unstable();
            let next = days.into_iter().map(|d| (d, month_cents(&so_far, d))).find(|(_, c)| *c != total);
            Amount { own: month_cents(&s.lines.iter().collect::<Vec<_>>(), day), total, next }
        })
        .collect()
}

/// An amount as it is shown: whole dollars, and from a hundred dollars on to the nearest ten.
pub fn about(cents: i64) -> i64 {
    let dollars = (cents + 50) / 100;
    if dollars < 100 { dollars } else { (dollars + 5) / 10 * 10 }
}

/// The oldest and the newest month the lines' figures are from.
pub fn months(lines: &[Line]) -> Option<(&str, &str)> {
    let all = || lines.iter().map(|l| l.as_of.as_str()).filter(|m| !m.is_empty());
    Some((all().min()?, all().max()?))
}

// ── What is refused ──

/// Is `text` a month, `YYYY-MM`?
pub fn is_month(text: &str) -> bool {
    text.len() == 7 && parse_date(&format!("{text}-01")).is_some()
}

fn text_ok(what: &str, text: &str, max: usize, needed: bool) -> Result<(), String> {
    if text.is_empty() {
        return if needed { Err(format!("{what} is needed.")) } else { Ok(()) };
    }
    if words(text, max, false) { Ok(()) } else { Err(format!("{what} is too long (at most {max} characters), or holds marks that cannot be shown.")) }
}

fn day_ok(what: &str, text: &str) -> Result<(), String> {
    if text.is_empty() || parse_date(text).is_some() { Ok(()) } else { Err(format!("{what} must be a day, written like 2027-04-01.")) }
}

fn usd_ok(what: &str, text: &str, needed: bool) -> Result<(), String> {
    if (text.is_empty() && !needed) || cents(text).is_some() { Ok(()) } else { Err(format!("{what} must be an amount in US dollars, written like 41 or 41.50.")) }
}

fn link_ok(text: &str) -> Result<(), String> {
    if text.is_empty() || is_link(text) { Ok(()) } else { Err("The link must begin with https://.".into()) }
}

fn ids_ok<'a>(ids: impl Iterator<Item = &'a str>) -> Result<(), String> {
    let mut seen = std::collections::HashSet::new();
    for id in ids {
        if !is_id(id) {
            return Err(format!("\"{id}\" is not an id: use small letters, digits and -."));
        }
        if !seen.insert(id) {
            return Err(format!("Two of them are called \"{id}\"."));
        }
    }
    Ok(())
}

/// Why these steps cannot be published, in words their owner reads.
pub fn check_steps(steps: &[Step]) -> Result<(), String> {
    if steps.len() > STEPS_MAX {
        return Err(format!("At most {STEPS_MAX} steps."));
    }
    ids_ok(steps.iter().map(|s| s.id.as_str()))?;
    for s in steps {
        if s.lines.len() > LINES_MAX {
            return Err(format!("At most {LINES_MAX} lines in a step."));
        }
        if !s.icon.is_empty() && !is_id(&s.icon) {
            return Err("The picture is not one of the app's.".into());
        }
        text_ok("The name", &s.name, NAME_MAX, true)?;
        text_ok("What it makes possible", &s.brings, TEXT_MAX, false)?;
        text_ok("The note", &s.note, TEXT_MAX, false)?;
        text_ok("The source", &s.cite, TEXT_MAX, false)?;
        link_ok(&s.link)?;
        ids_ok(s.lines.iter().map(|l| l.id.as_str()))?;
        for l in &s.lines {
            text_ok("What is paid", &l.what, NAME_MAX, true)?;
            usd_ok("The amount", &l.usd, true)?;
            if !is_month(&l.as_of) {
                return Err("The month of the figure must be written like 2027-01.".into());
            }
            if l.later_usd.is_empty() != l.later_from.is_empty() {
                return Err("A later amount needs its day, and the day its amount.".into());
            }
            usd_ok("The later amount", &l.later_usd, false)?;
            day_ok("The day it changes", &l.later_from)?;
        }
    }
    Ok(())
}

/// Why this wishlist cannot be published, in words its owner reads.
pub fn check_wishes(wishes: &[Wish]) -> Result<(), String> {
    if wishes.len() > WISHES_MAX {
        return Err(format!("At most {WISHES_MAX} wishes."));
    }
    ids_ok(wishes.iter().map(|w| w.id.as_str()))?;
    for w in wishes {
        if !w.icon.is_empty() && !is_id(&w.icon) {
            return Err("The picture is not one of the app's.".into());
        }
        if !w.parts.is_empty() && !is_id(&w.parts) {
            return Err("The list of parts is not one of the app's.".into());
        }
        text_ok("The name", &w.name, NAME_MAX, true)?;
        text_ok("Why it helps", &w.why, TEXT_MAX, false)?;
        usd_ok("The price", &w.usd, false)?;
        day_ok("The day the price was read", &w.usd_read)?;
        if w.usd.is_empty() != w.usd_read.is_empty() {
            return Err("A price needs the day it was read, and the day its price.".into());
        }
        link_ok(&w.link)?;
        day_ok("The day it came", &w.got)?;
        text_ok("The thank-you", &w.thanks, TEXT_MAX, false)?;
        if !w.thanks.is_empty() && w.got.is_empty() {
            return Err("A thank-you needs the day it came.".into());
        }
    }
    Ok(())
}

/// A free id for something called `name`: its letters and digits with - between, and a number when that
/// is taken. A name with none of them ("手机") is called `or`.
pub fn id_for<'a>(name: &str, or: &str, taken: impl Iterator<Item = &'a str> + Clone) -> String {
    let mut id = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            id.push(c);
        } else if !id.is_empty() && !id.ends_with('-') {
            id.push('-');
        }
    }
    id.truncate(28);
    let id = id.trim_matches('-');
    let id = if id.is_empty() { or } else { id };
    let free = |x: &str| !taken.clone().any(|t| t == x);
    if free(id) { id.to_string() } else { (2..).map(|n| format!("{id}-{n}")).find(|x| free(x)).unwrap_or_default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(file: &str) -> serde_json::Value {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join(file);
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    /// Both apps make the same sums (scripts/tests/giving-web.test.js runs the same file).
    #[test]
    fn the_sums_are_the_fixtures() {
        let f = read("scripts/tests/fixtures/giving-v1.json");
        for case in f["cases"].as_array().unwrap() {
            let steps: Vec<Step> = serde_json::from_value(case["steps"].clone()).unwrap();
            let day = parse_date(case["day"].as_str().unwrap()).unwrap();
            let got: Vec<serde_json::Value> = amounts(&steps, day)
                .into_iter()
                .map(|a| serde_json::json!([a.own, a.total, a.next.map(|n| n.0), a.next.map(|n| n.1)]))
                .collect();
            assert_eq!(serde_json::Value::from(got), case["amounts"], "{}", case["name"]);
        }
        for pair in f["about"].as_array().unwrap() {
            assert_eq!(about(pair[0].as_i64().unwrap()), pair[1].as_i64().unwrap(), "{pair}");
        }
    }

    /// The shipped lists may be published, and say what the page promises: the bills are about $400 a
    /// month in January 2027 and $440 from April, and with one person about $5,010 and $5,050.
    #[test]
    fn the_shipped_lists_are_right() {
        let steps: Vec<Step> = serde_json::from_value(read("data/donate/steps.json")["steps"].clone()).unwrap();
        let wishes: Vec<Wish> = serde_json::from_value(read("data/donate/wishlist.json")["wishes"].clone()).unwrap();
        check_steps(&steps).unwrap();
        check_wishes(&wishes).unwrap();
        let shown = |a: &Amount| (about(a.total), a.next.map(|n| about(n.1)));
        let a = amounts(&steps, parse_date("2027-01-01").unwrap());
        assert_eq!(a.iter().map(shown).collect::<Vec<_>>(), [(400, Some(440)), (5010, Some(5050))]);
    }

    #[test]
    fn what_cannot_be_published_is_refused() {
        let line = Line { id: "a".into(), what: "A".into(), usd: "5".into(), as_of: "2027-01".into(), ..Default::default() };
        let step = |l: Line| vec![Step { id: "s".into(), name: "S".into(), lines: vec![l], ..Default::default() }];
        assert_eq!(check_steps(&step(line.clone())), Ok(()));
        for (bad, why) in [
            (Line { usd: "5 dollars".into(), ..line.clone() }, "amount"),
            (Line { as_of: "January".into(), ..line.clone() }, "month"),
            (Line { later_usd: "6".into(), ..line.clone() }, "later"),
            (Line { what: String::new(), ..line.clone() }, "needed"),
        ] {
            assert!(check_steps(&step(bad.clone())).unwrap_err().contains(why), "{bad:?}");
        }
        let wish = Wish { id: "w".into(), name: "W".into(), ..Default::default() };
        assert_eq!(check_wishes(&[wish.clone()]), Ok(()));
        assert!(check_wishes(&[wish.clone(), wish.clone()]).unwrap_err().contains("Two"));
        assert!(check_wishes(&[Wish { usd: "9".into(), ..wish.clone() }]).unwrap_err().contains("day"));
        assert!(check_wishes(&[Wish { thanks: "Thank you".into(), ..wish.clone() }]).unwrap_err().contains("day"));
        assert!(check_wishes(&[Wish { parts: "../steps".into(), ..wish.clone() }]).unwrap_err().contains("parts"));
        assert!(check_wishes(&[Wish { link: "http://x.org".into(), ..wish }]).unwrap_err().contains("https"));
    }

    #[test]
    fn a_name_gives_a_free_id() {
        let taken = ["a-vr-headset", "wish"];
        assert_eq!(id_for("Old, cheap phones!", "wish", taken.iter().copied()), "old-cheap-phones");
        assert_eq!(id_for("A VR headset", "wish", taken.iter().copied()), "a-vr-headset-2");
        assert_eq!(id_for("手机", "wish", taken.iter().copied()), "wish-2");
    }
}
