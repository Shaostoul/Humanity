//! Recalled products, found by the number on their label (2027-01-01, rung 2 of docs/design/real-products.md).
//!
//! The US Consumer Product Safety Commission gives its whole list of recalls to programs, without a key
//! (docs/reference/findings/2027-01-01-real-makers-products-in-the-app.md, section 5). The server reads it
//! once a day (`src/relay/recalls.rs`) and hands every device the same short form of it, so each device
//! compares at home and **nobody learns what a person owns**, the server included.
//!
//! **By number, never by name.** The agency's own field for the model is empty in every recall, so the
//! numbers come out of its sentences. The word "Corsair" stands in two old ones, of a ceiling fan and of a toy
//! airplane: a name says nothing, and a wrong match harms a maker. A match is a reason to compare, and no
//! match is never "safe".
//!
//! The website's twin of [`key`] and [`List`] is web/shared/recalls.js, held to the same cases by
//! scripts/tests/fixtures/recalls-v1.json.

use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

/// A number that stands in more recalls than this is a year, a size or a price, not one product's.
const STANDS_IN_AT_MOST: usize = 5;
/// How long a number is, its letters and digits alone.
const SHORTEST: usize = 4;
const LONGEST: usize = 24;

/// One recall: its day (`2026-12-31`), the agency's own title and page, and the numbers that name the product.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recall {
    pub day: String,
    pub title: String,
    pub link: String,
    pub numbers: Vec<String>,
}

/// The list as a server hands it on, the newest recall first, and the day it was read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recalls {
    pub read: String,
    pub recalls: Vec<Recall>,
}

/// A number as it is compared: its letters and digits alone, in capitals, so "CC-9011273-WW" and
/// "cc 9011273 ww" are one. None where it is too short, too long or has no digit, and nothing can be compared.
pub fn key(number: &str) -> Option<String> {
    let plain: String = number.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_uppercase()).collect();
    ((SHORTEST..=LONGEST).contains(&plain.len()) && plain.bytes().any(|b| b.is_ascii_digit())).then_some(plain)
}

/// The agency's form of a recall, as far as it is read here.
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Theirs {
    #[serde(default)]
    recall_date: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default, rename = "URL")]
    url: Option<String>,
    #[serde(default)]
    products: Option<Vec<Product>>,
    #[serde(default)]
    images: Option<Vec<Image>>,
    #[serde(default, rename = "ProductUPCs")]
    barcodes: Option<Vec<Barcode>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Product {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    model: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Image {
    #[serde(default)]
    caption: Option<String>,
}

#[derive(Deserialize)]
struct Barcode {
    #[serde(default, rename = "UPC")]
    number: Option<String>,
}

/// The numbers in one of the agency's sentences. "MC-3010/MC-3020" is both of them, and the whole.
fn numbers_in(text: &str, into: &mut BTreeSet<String>) {
    let apart = |c: char| c.is_whitespace() || ",;:|()[]\"'“”‘’\u{2013}\u{2014}".contains(c);
    for word in text.split(apart) {
        let price = word.starts_with(['$', '£', '€']);
        let address = word.contains("://") || word.contains('@') || word.starts_with("www.");
        if price || address {
            continue;
        }
        into.extend(key(word));
        into.extend(word.split('/').filter_map(key));
    }
}

impl Theirs {
    fn numbers(&self) -> BTreeSet<String> {
        let mut found = BTreeSet::new();
        let products = self.products.iter().flatten().flat_map(|p| [&p.name, &p.description, &p.model]);
        let captions = self.images.iter().flatten().map(|i| &i.caption);
        for text in [&self.title, &self.description].into_iter().chain(products).chain(captions).flatten() {
            numbers_in(text, &mut found);
        }
        // A barcode is one number, whatever stands between its digits.
        found.extend(self.barcodes.iter().flatten().filter_map(|b| key(b.number.as_deref()?)));
        found
    }
}

impl Recalls {
    /// The agency's whole list (an array in its own form), read on the day `read`. A recall without an address
    /// of the agency's own, a day or a title is left out, and one that names no number: no label could find it.
    pub fn from_agency(list: &[u8], read: &str) -> serde_json::Result<Recalls> {
        let theirs: Vec<Theirs> = serde_json::from_slice(list)?;
        let found: Vec<BTreeSet<String>> = theirs.iter().map(Theirs::numbers).collect();
        let mut stands_in: HashMap<&str, usize> = HashMap::new();
        for number in found.iter().flatten() {
            *stands_in.entry(number).or_default() += 1;
        }
        let mut recalls: Vec<Recall> = theirs
            .iter()
            .zip(&found)
            .filter_map(|(r, numbers)| {
                let numbers: Vec<String> = numbers.iter().filter(|n| stands_in[n.as_str()] <= STANDS_IN_AT_MOST).cloned().collect();
                let (day, title, link) = (r.recall_date.as_deref()?.get(..10)?, r.title.as_deref()?.trim(), r.url.as_deref()?);
                let theirs = link.starts_with("https://www.cpsc.gov/") || link.starts_with("https://cpsc.gov/");
                (theirs && !title.is_empty() && !numbers.is_empty()).then(|| Recall { day: day.into(), title: title.into(), link: link.into(), numbers })
            })
            .collect();
        recalls.sort_by(|a, b| b.day.cmp(&a.day).then_with(|| a.link.cmp(&b.link)));
        Ok(Recalls { read: read.into(), recalls })
    }
}

/// The list on a device, ready to be asked.
#[derive(Debug, Default, Deserialize)]
#[serde(from = "Recalls")]
pub struct List {
    /// The day the server read it.
    pub read: String,
    recalls: Vec<Recall>,
    by_number: HashMap<String, Vec<usize>>,
}

impl From<Recalls> for List {
    fn from(all: Recalls) -> List {
        let mut by_number: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, r) in all.recalls.iter().enumerate() {
            for n in &r.numbers {
                by_number.entry(n.clone()).or_default().push(i);
            }
        }
        List { read: all.read, recalls: all.recalls, by_number }
    }
}

impl List {
    /// The recalls that name this number, the newest first.
    pub fn naming(&self, number: &str) -> Vec<&Recall> {
        let found = key(number).and_then(|k| self.by_number.get(&k));
        found.into_iter().flatten().map(|&i| &self.recalls[i]).collect()
    }
}

#[cfg(test)]
#[path = "recalls_tests.rs"]
mod tests;
