//! THE MARKET CARD of the Colony page (2026-12-21, docs/design/colonies.md rung 3): what things cost
//! in a colony and how much of each is made in a year, from the market file the colony names (Earth:
//! `data/market/earth.json`, real numbers read at their sources by `scripts/market-data.js`). The
//! operator: "we want to present all of that info in a nice clean fashion."
//!
//! WHAT IT SHOWS: a table for each kind of good (building materials, energy, food, metals, vehicles),
//! A to Z, as many side by side as fit, each next one going under the shortest column. A row is a
//! good, its price ("$10.80 a kilogram"), what the world made and what the United States made ("1.9
//! billion tonnes"). "About" marks a number its source calls an estimate, a year stands beside a
//! number only when it is not the file's newest, and a number nobody free to use prints says "not
//! found" rather than standing empty.
//!
//! PRESSING A ROW opens its details right under it (one at a time): for each number, the sentence
//! saying what it counts, the number as the source prints it, the source and the table in it, the day
//! it was read, and a button that opens the source. A finger has no hover, so nothing is only a hint.
//! On a narrow card (a phone) the table leaves out the United States, which the details still give.
//!
//! WHAT IT READS: the file, through `KeptJson`'s sibling for a path data names, read again when saved.
//! The words are `earth_market.*` in data/i18n/en.json. The website draws the same card from the same
//! file (web/pages/colony-market.js); `scripts/tests/fixtures/market/shown.json` holds both to the
//! same way of saying a number.

use std::collections::BTreeMap;

use egui::{RichText, Ui};
use humanity_core::i18n::{fill, t, t_dyn, tf};
use serde::Deserialize;

use crate::gui::kept_json::KeptJsonAt;
use crate::gui::model_view::load::thousands;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, cards, data_table};

/// A market file, as written.
#[derive(Clone, Debug, Deserialize)]
pub struct Market {
    /// The names of the sources its numbers name, by id (their names in data/sources/registry.json).
    pub sources: BTreeMap<String, String>,
    pub goods: Vec<Good>,
}

/// One good and up to three numbers, each left out where no free source has it.
#[derive(Clone, Debug, Deserialize)]
pub struct Good {
    pub id: String,
    /// The key of its name.
    pub name: String,
    /// Which table it is in: `earth_market.kind.<kind>` names it.
    pub kind: String,
    #[serde(default)]
    pub price: Option<Price>,
    /// What the world made in a year.
    #[serde(default)]
    pub world: Option<Amount>,
    /// What the United States made in a year.
    #[serde(default)]
    pub usa: Option<Amount>,
}

/// A price in US dollars per the measure in `per` (`earth_market.per.<per>` names it).
#[derive(Clone, Debug, Deserialize)]
pub struct Price {
    pub usd: f64,
    pub per: String,
    #[serde(flatten)]
    pub from: Origin,
}

/// An amount in `unit` (`earth_market.unit.<unit>` says it).
#[derive(Clone, Debug, Deserialize)]
pub struct Amount {
    pub amount: f64,
    pub unit: String,
    #[serde(flatten)]
    pub from: Origin,
}

/// Where a number comes from and what it counts.
#[derive(Clone, Debug, Deserialize)]
pub struct Origin {
    pub year: u16,
    /// The source calls it an estimate.
    #[serde(default)]
    pub estimate: bool,
    /// How many of the year's months the average is of, when some are missing.
    #[serde(default)]
    pub months: Option<u8>,
    /// The key of the sentence saying which price or which count it is.
    pub what: String,
    /// The number as the source prints it, where it prints one.
    #[serde(default)]
    pub printed: Option<Printed>,
    pub source: String,
    pub url: String,
    pub table: String,
    pub read: String,
}

/// A number and unit as printed (`earth_market.printed.<unit>` says it).
#[derive(Clone, Debug, Deserialize)]
pub struct Printed {
    pub value: f64,
    pub unit: String,
}

// reuse: site: the market file of the colony shown, read again when it is saved or another colony's
// is asked for; with the "turn off all reuse" switch off, read every frame (gui/kept_json.rs).
static MARKET: KeptJsonAt<Market> = KeptJsonAt::new();

/// The narrowest a table with all four columns may be, so that no line of Earth's market is cut in it
/// (`nothing_in_earths_market_is_cut`): as many tables stand side by side as fit at it, and a table
/// with less room (a phone's) leaves out the United States, which its details still give.
const TABLE_WIDTH: f32 = 610.0;

/// A number to three figures, in words from a million up: `1.9 billion`, `843.8 million` as `844
/// million`, `26,000`, `1.8`. Which powers of ten have a word is the language's own
/// (`earth_market.steps`, largest first): English counts in 12, 9 and 6, Chinese in 12, 8 and 4.
pub fn big(n: f64) -> String {
    for step in t("earth_market.steps").split_whitespace().filter_map(|s| s.parse::<i32>().ok()) {
        let at = 10f64.powi(step);
        // From the point where three figures round up to the word, so nothing says "1000 million".
        if n >= at * 0.9995 {
            return worded("step", &step.to_string(), &figures(n / at));
        }
    }
    figures(n)
}

/// `n` to three figures, with commas from a thousand up and no trailing zeros after the point.
fn figures(n: f64) -> String {
    if n >= 999.5 {
        let step = 10f64.powi(n.log10().floor() as i32 - 2);
        return thousands(((n / step).round() * step).round() as usize);
    }
    let after: usize = if n >= 99.95 { 0 } else if n >= 9.995 { 1 } else { 2 };
    let s = format!("{n:.after$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// Dollars as a person writes them: cents under a hundred (`1.09`), none on a whole number (`89`) or
/// from a hundred up (`33,340`), and enough figures to say anything under ten cents (`0.0042`).
pub fn dollars(usd: f64) -> String {
    if usd >= 99.995 || (usd - usd.round()).abs() < 1e-9 {
        thousands(usd.round() as usize)
    } else if usd >= 0.1 {
        format!("{usd:.2}")
    } else {
        format!("{usd:.4}").trim_end_matches('0').to_string()
    }
}

/// `earth_market.<group>.<id>`'s words with `n` in them.
fn worded(group: &str, id: &str, n: &str) -> String {
    fill(t_dyn(&format!("earth_market.{group}.{id}")), &[("n", &n)])
}

/// A number's line: "about" before an estimate, and the year after it when it is not `newest`.
fn said(line: String, from: &Origin, newest: u16) -> String {
    let line = if from.estimate { tf("earth_market.about", &[("line", &line)]) } else { line };
    if from.year == newest { line } else { tf("earth_market.in_year", &[("line", &line), ("year", &from.year)]) }
}

/// "$10.80 a kilogram", as [`said`].
pub fn price_line(p: &Price, newest: u16) -> String {
    let per = t_dyn(&format!("earth_market.per.{}", p.per));
    said(tf("earth_market.price_of", &[("n", &dollars(p.usd)), ("per", &per)]), &p.from, newest)
}

/// "1.9 billion tonnes", as [`said`].
pub fn amount_line(a: &Amount, newest: u16) -> String {
    said(worded("unit", &a.unit, &big(a.amount)), &a.from, newest)
}

/// Where a number comes from, in lines: what it counts, how the source prints it, how many months the
/// average is of when some are missing, and the source, its table and the day it was read.
pub fn origin_lines(from: &Origin, sources: &BTreeMap<String, String>) -> Vec<String> {
    let mut out = vec![t_dyn(&from.what).to_string()];
    if let Some(p) = &from.printed {
        out.push(tf("earth_market.printed_as", &[("printed", &worded("printed", &p.unit, &printed_number(p.value)))]));
    }
    if let Some(n) = from.months {
        out.push(tf("earth_market.months", &[("n", &n)]));
    }
    let source = sources.get(&from.source).map_or(from.source.as_str(), |s| s.as_str());
    out.push(tf("earth_market.from", &[("source", &source), ("table", &from.table), ("read", &from.read)]));
    out
}

/// A printed number as printed, with commas in its whole part from a thousand up.
fn printed_number(n: f64) -> String {
    let s = n.to_string();
    let (whole, after) = s.split_once('.').map_or((s.as_str(), None), |(w, a)| (w, Some(a)));
    let whole = whole.parse::<usize>().map_or(whole.to_string(), thousands);
    after.map_or(whole.clone(), |a| format!("{whole}.{a}"))
}

/// The newest year any of the file's numbers is for: the year the card names once at its top.
pub fn newest(m: &Market) -> u16 {
    m.goods.iter().flat_map(|g| [g.price.as_ref().map(|p| p.from.year), g.world.as_ref().map(|a| a.from.year), g.usa.as_ref().map(|a| a.from.year)]).flatten().max().unwrap_or(0)
}

/// The goods by kind, both A to Z as they read: each kind's id with its goods.
pub fn tables(m: &Market) -> Vec<(&str, Vec<&Good>)> {
    let mut kinds: Vec<&str> = m.goods.iter().map(|g| g.kind.as_str()).collect();
    kinds.sort_by_key(|k| (t_dyn(&format!("earth_market.kind.{k}")).to_lowercase(), *k));
    kinds.dedup();
    kinds
        .into_iter()
        .map(|k| {
            let mut goods: Vec<&Good> = m.goods.iter().filter(|g| g.kind == k).collect();
            goods.sort_by_key(|g| t_dyn(&g.name).to_lowercase());
            (k, goods)
        })
        .collect()
}

/// Which of `across` columns each table goes in: the next under the shortest so far, counted in rows
/// (a heading row and the gap under a table count as two).
fn columns(rows: &[usize], across: usize) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); across.max(1)];
    let mut tall = vec![0usize; across.max(1)];
    for (i, n) in rows.iter().enumerate() {
        let c = (0..tall.len()).min_by_key(|c| (tall[*c], *c)).unwrap_or(0);
        out[c].push(i);
        tall[c] += n + 2;
    }
    out
}

/// Where egui's memory keeps the id of the good whose details are open, while the app runs.
fn open_id() -> egui::Id {
    egui::Id::unique("colony_market_open")
}

/// Open the good `id`'s details, as pressing its row does.
#[cfg(test)]
pub(crate) fn open(ctx: &egui::Context, id: &str) {
    ctx.data_mut(|d| d.insert_temp(open_id(), id.to_string()));
}

/// The card's body, from the market file `rel` under `data/`.
pub fn draw(ui: &mut Ui, theme: &Theme, rel: &str) {
    let Some(m) = MARKET.get(rel) else {
        widgets::alert(ui, theme, widgets::AlertKind::Error, &tf("earth_market.unread", &[("file", &format!("data/{rel}"))]));
        return;
    };
    let newest = newest(&m);
    cards::prose(ui, theme, &tf("earth_market.lead", &[("year", &newest)]), theme.text_secondary());
    ui.add_space(theme.spacing_sm);
    let tables = tables(&m);
    if tables.is_empty() {
        return;
    }
    let open: Option<String> = ui.ctx().data(|d| d.get_temp(open_id()));
    let mut pressed: Option<&str> = None;
    let gap = theme.spacing_lg;
    let across = cards::columns_for(ui.available_width().max(1.0), TABLE_WIDTH, gap, tables.len()).clamp(1, tables.len());
    let placed = columns(&tables.iter().map(|(_, g)| g.len()).collect::<Vec<_>>(), across);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.columns(across, |cols| {
            for (c, held) in placed.iter().enumerate() {
                let ui = &mut cols[c];
                ui.spacing_mut().item_spacing.x = theme.spacing_sm;
                for i in held {
                    let (kind, goods) = &tables[*i];
                    if let Some(id) = table(ui, theme, kind, goods, &m, newest, open.as_deref()) {
                        pressed = Some(id);
                    }
                    ui.add_space(gap);
                }
            }
        });
    });
    if let Some(id) = pressed {
        ui.ctx().data_mut(|d| {
            if open.as_deref() == Some(id) {
                d.remove::<String>(open_id());
            } else {
                d.insert_temp(open_id(), id.to_string());
            }
        });
    }
}

/// One kind's table; the id of the good whose row was pressed.
fn table<'a>(ui: &mut Ui, theme: &Theme, kind: &str, goods: &[&'a Good], m: &Market, newest: u16, open: Option<&str>) -> Option<&'a str> {
    // A point of slack: the columns' own widths are rounded.
    let narrow = ui.available_width() < TABLE_WIDTH - 1.0;
    // The kind's name heads the first column, so no heading stands over a table that has one.
    let mut columns = vec![
        data_table::Column::new(t_dyn(&format!("earth_market.kind.{kind}")), 2.0, 96.0),
        data_table::Column::new(t("earth_market.price"), 1.5, 104.0),
        data_table::Column::new(t("earth_market.world"), 1.0, 130.0),
    ];
    if !narrow {
        columns.push(data_table::Column::new(t("earth_market.usa"), 1.0, 130.0));
    }
    let open_row = goods.iter().position(|g| open == Some(g.id.as_str()));
    let mut detail = |ui: &mut Ui, row: usize| details(ui, theme, goods[row], m, newest);
    let opening = data_table::Opening { open: open_row, name: &|row| t_dyn(&goods[row].name).to_string(), hint: "earth_market.row_hint", detail: &mut detail };
    let pressed = data_table::show_with_details(ui, theme, ("colony_market", kind), &columns, goods.len(), opening, |ui, row, col| {
        let g = goods[row];
        let line = match col {
            1 => g.price.as_ref().map(|p| price_line(p, newest)),
            2 => g.world.as_ref().map(|a| amount_line(a, newest)),
            _ => g.usa.as_ref().map(|a| amount_line(a, newest)),
        };
        match line {
            Some(line) => data_table::row_words(ui, theme, &line, theme.text_primary(), false),
            None => data_table::row_words(ui, theme, t("earth_market.none"), theme.text_muted(), false),
        }
    });
    pressed.map(|row| goods[row].id.as_str())
}

/// A good's details: its three numbers side by side where there is room, each with what it counts and
/// where it comes from.
fn details(ui: &mut Ui, theme: &Theme, g: &Good, m: &Market, newest: u16) {
    let parts: [(&'static str, Option<(String, &Origin)>); 3] = [
        ("earth_market.price", g.price.as_ref().map(|p| (price_line(p, newest), &p.from))),
        ("earth_market.world", g.world.as_ref().map(|a| (amount_line(a, newest), &a.from))),
        ("earth_market.usa", g.usa.as_ref().map(|a| (amount_line(a, newest), &a.from))),
    ];
    let small = |ui: &mut Ui, words: &str, color| {
        ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(color)).wrap());
    };
    cards::Grid::new(("colony_market_details", &g.id)).min_width(180.0).gap(theme.spacing_md).plain().top_aligned().show(ui, theme, parts.len(), |ui, i| {
        let (head, part) = &parts[i];
        ui.label(RichText::new(t(*head)).size(theme.font_size_small).strong().color(theme.text_secondary()));
        let Some((line, from)) = part else {
            small(ui, t("earth_market.none_why"), theme.text_muted());
            return;
        };
        ui.add(egui::Label::new(RichText::new(line).size(theme.font_size_body).strong().color(theme.text_primary())).wrap());
        for words in origin_lines(from, &m.sources) {
            small(ui, &words, theme.text_secondary());
        }
        ui.add_space(theme.spacing_xs);
        if widgets::Button::secondary(t("earth_market.open_source")).size(widgets::ButtonSize::Small).hint("earth_market.open_source_hint").show(ui, theme) {
            ui.ctx().open_url(egui::OpenUrl::new_tab(&from.url));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(rel: &str) -> String {
        std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
    }

    fn earth() -> Market {
        serde_json::from_str(&repo("data/market/earth.json")).expect("data/market/earth.json reads")
    }

    /// The app and the website say a number the same way: both are held to one list of cases
    /// (scripts/tests/market-data.test.js reads it for web/pages/colony-market.js).
    #[test]
    fn a_number_is_said_as_the_website_says_it() {
        let cases: serde_json::Value = serde_json::from_str(&repo("scripts/tests/fixtures/market/shown.json")).expect("shown.json reads");
        let pairs = |k: &str| cases[k].as_array().expect("cases").iter().map(|c| (c[0].as_f64().expect("a number"), c[1].as_str().expect("words").to_string())).collect::<Vec<_>>();
        for (n, want) in pairs("amounts") {
            assert_eq!(big(n), want, "{n}");
        }
        assert!(humanity_core::i18n::set_language("zh"));
        for (n, want) in pairs("amounts_zh") {
            assert_eq!(big(n), want, "{n}");
        }
        humanity_core::i18n::set_language("en");
        for (n, want) in pairs("dollars") {
            assert_eq!(dollars(n), want, "{n}");
        }
        for (n, want) in pairs("printed") {
            assert_eq!(printed_number(n), want, "{n}");
        }
    }

    /// Every good of the shipped file is in a table once, every line of it and its details has its
    /// words filled, and every source it names has a name.
    #[test]
    fn every_good_of_earths_market_reads_in_words() {
        let m = earth();
        let year = newest(&m);
        assert!(year >= 2025, "the newest year is {year}");
        let shown: Vec<&str> = tables(&m).iter().flat_map(|(_, g)| g.iter().map(|g| g.id.as_str())).collect();
        assert_eq!(shown.len(), m.goods.len(), "each good once");
        assert!(m.goods.len() >= 30, "a broad starter set: {}", m.goods.len());
        for g in &m.goods {
            let mut lines = vec![t_dyn(&g.name).to_string(), t_dyn(&format!("earth_market.kind.{}", g.kind)).to_string()];
            let mut origins: Vec<&Origin> = Vec::new();
            if let Some(p) = &g.price {
                lines.push(price_line(p, year));
                origins.push(&p.from);
            }
            for a in [&g.world, &g.usa].into_iter().flatten() {
                lines.push(amount_line(a, year));
                origins.push(&a.from);
            }
            for o in origins {
                assert!(m.sources.contains_key(&o.source), "{}: the source {} has a name", g.id, o.source);
                lines.extend(origin_lines(o, &m.sources));
            }
            for l in lines {
                assert!(!l.contains("earth_market.") && !l.contains("{{") && !l.is_empty(), "{}: {l:?} is not in words", g.id);
            }
        }
    }

    /// Three lines a person can check against the operator's three examples: steel, milk, a car.
    #[test]
    fn steel_milk_and_a_car_read_plainly() {
        let m = earth();
        let year = newest(&m);
        let good = |id: &str| m.goods.iter().find(|g| g.id == id).unwrap_or_else(|| panic!("{id} is in the file"));
        let world = amount_line(good("steel").world.as_ref().expect("the world's steel"), year);
        assert!(world.starts_with("about ") && world.ends_with(" billion tonnes"), "{world}");
        let milk = price_line(good("milk").price.as_ref().expect("milk's price"), year);
        assert!(milk.starts_with('$') && milk.ends_with(" a liter"), "{milk}");
        let car = good("car").price.as_ref().expect("a car's price");
        assert!(price_line(car, car.from.year).ends_with(" each"));
        assert!(price_line(car, car.from.year + 1).ends_with(&format!("({})", car.from.year)), "an older year is said");
    }

    /// NOTHING IS CUT SHORT: the card drawn for real with the app's own fonts, two tables across as in
    /// a 1280-point window and at a phone's width with its touch sizes, a good open, has no words
    /// ending in "..." (2026-12-22: the first pictures cut "Building materials" and "a kilogram").
    #[test]
    fn nothing_in_earths_market_is_cut() {
        fn cut(shape: &egui::Shape, out: &mut Vec<String>, seen: &mut usize) {
            match shape {
                egui::Shape::Text(t) => {
                    *seen += 1;
                    if t.galley.elided {
                        out.push(t.galley.job.text.clone());
                    }
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| cut(s, out, seen)),
                _ => {}
            }
        }
        let theme = crate::gui::theme::load_theme();
        for (width, phone) in [(1254.0, false), (386.0, true)] {
            let ctx = crate::gui::headless::context();
            crate::gui::fonts::install_font_fallbacks(&ctx);
            theme.apply_to_egui(&ctx);
            if phone {
                theme.touch_style(&ctx);
            }
            open(&ctx, "milk");
            let (mut short, mut seen) = (Vec::new(), 0);
            for _ in 0..3 {
                short.clear();
                seen = 0;
                let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(width, 6000.0));
                let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
                let shown = ctx.run_pass(input, |ctx| {
                    ctx.root_ui(|root| {
                        egui::CentralPanel::default().frame(egui::Frame::NONE).show(root, |ui| draw(ui, &theme, "market/earth.json"));
                    });
                });
                shown.shapes.iter().for_each(|s| cut(&s.shape, &mut short, &mut seen));
            }
            assert!(seen > 100, "the tables were drawn at {width}: {seen} words");
            assert!(short.is_empty(), "cut short at {width} points: {short:?}");
        }
    }

    /// The next table goes under the shortest column, so the columns end near one height.
    #[test]
    fn tables_go_under_the_shortest_column() {
        assert_eq!(columns(&[4, 7, 11, 14, 2], 1), vec![vec![0, 1, 2, 3, 4]]);
        assert_eq!(columns(&[4, 7, 11, 14, 2], 2), vec![vec![0, 2, 4], vec![1, 3]]);
        assert_eq!(columns(&[4, 7, 11, 14, 2], 3), vec![vec![0, 3], vec![1, 4], vec![2]]);
    }
}
