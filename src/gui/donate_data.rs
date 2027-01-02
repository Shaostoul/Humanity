//! What the Donate page reads from `data/donate/`: its questions, the ways to give money, the charities,
//! its pictures and the ways to help without money. Each file is read by the web page too
//! (web/pages/donate-app.js; tests/page_parity_lint.rs holds the two to the same files). Out of loaders.rs
//! since 2027-01-01.

use std::collections::HashMap;

use humanity_core::embedded_data::load_kept_file_or_embedded;
use humanity_protocol::giving::{Step, Wish};

use super::loaders::read_data_json;
use super::pages::wish_parts::WishParts;

/// One Q&A entry on the Donate page FAQ.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct DonateFaqEntry {
    pub question: String,
    pub answer: String,
}

/// Load donate-page FAQ entries from `data/donate/faq.json`.
pub fn load_donate_faq(data_dir: &std::path::Path) -> Vec<DonateFaqEntry> {
    #[derive(serde::Deserialize)]
    struct File { entries: Vec<DonateFaqEntry> }
    read_data_json::<File>(data_dir, "donate/faq.json")
        .map(|f| f.entries)
        .unwrap_or_default()
}

/// One way to give money on the Donate page (Patreon, GitHub Sponsors, PayPal, Cash App): a tip to the
/// maintainer, not tax-deductible, as the page says once under them all. From
/// `data/donate/methods.json`, so adding a way needs no code change; the
/// same file is read by the web donate page.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct DonateMethod {
    pub network: String,
    #[serde(default)] pub label: String,
    pub value: String,
    /// "url" (external link) or "address". Deserialized from the JSON `type` key.
    #[serde(rename = "type", default)] pub kind: String,
    #[serde(default)] pub abbrev: String,
    /// Badge color as "#rrggbb"; parsed to a Color32 at render time.
    #[serde(default)] pub color: String,
}

/// Load the ways to give money from `data/donate/methods.json`.
pub fn load_donate_methods(data_dir: &std::path::Path) -> Vec<DonateMethod> {
    #[derive(serde::Deserialize)]
    struct File { methods: Vec<DonateMethod> }
    read_data_json::<File>(data_dir, "donate/methods.json")
        .map(|f| f.methods)
        .unwrap_or_default()
}

/// One charity the maintainer personally endorses on the donate page. These are
/// INDEPENDENT nonprofits (not HumanityOS, not the maintainer): a gift goes to
/// that organization directly. Data-driven from `data/donate/charities.json`,
/// shared with the web donate page.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct DonateCharity {
    pub name: String,
    #[serde(default)] pub mission: String,
    #[serde(default)] pub url: String,
    /// Deductibility / relationship disclosure shown under the card.
    #[serde(default)] pub note: String,
    #[serde(default)] pub abbrev: String,
    #[serde(default)] pub color: String,
}

/// Load endorsed charities from `data/donate/charities.json`.
pub fn load_donate_charities(data_dir: &std::path::Path) -> Vec<DonateCharity> {
    #[derive(serde::Deserialize)]
    struct File { charities: Vec<DonateCharity> }
    read_data_json::<File>(data_dir, "donate/charities.json")
        .map(|f| f.charities)
        .unwrap_or_default()
}

/// What the Donate page draws of its own, from `data/donate/page.json`, which the web donate page reads too.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct DonatePage {
    /// What a life needs, as pictures under the page's first words.
    pub needs: Vec<DonateNeed>,
    /// Giving without money: a tile each.
    pub without_money: Vec<DonateFree>,
}

/// A picture (a file in data/gui/icons) and the key of the word under it.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct DonateNeed {
    pub icon: String,
    pub name: String,
}

/// One way to help without money. `name`, `line` and the hints are keys in data/i18n/en.json; `app` is where
/// a press goes in this app (pages/donate.rs `place`).
#[derive(Debug, Clone, serde::Deserialize)]
pub struct DonateFree {
    pub icon: String,
    pub name: String,
    pub line: String,
    pub hint: String,
    /// This app's own hint, where it opens another place than the website.
    #[serde(default)] pub app_hint: String,
    pub app: String,
}

/// Load the Donate page's pictures and its ways to help without money from `data/donate/page.json`.
pub fn load_donate_page(data_dir: &std::path::Path) -> DonatePage {
    read_data_json::<DonatePage>(data_dir, "donate/page.json")
        .unwrap_or_default()
}

/// What a server for the shared world costs a month in one place, and how many people it holds at the same
/// moment (`data/donate/servers.json`, whose comment says what each figure is and where it was read).
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize)]
pub struct ServerPrice {
    /// Its words are `donate_goal.region_<region>`, with _ for -.
    pub region: String,
    pub city: String,
    pub host: String,
    /// "middle", enough for today, or "strong".
    pub size: String,
    /// Measured.
    pub people_today: u32,
    /// With the traffic of that many people day and night. None: the host does not say.
    pub full_today_usd: Option<f64>,
    /// An estimate that waits for building and measuring: never shown without saying so.
    pub people_planned: Option<u32>,
    pub full_planned_usd: Option<f64>,
    /// False: the host says what its traffic costs "from".
    pub planned_price_sure: Option<bool>,
    /// The day it was read.
    pub read: String,
    /// The host's own page.
    pub source: String,
}

/// What giving goes to, as this app ships it (docs/design/funding.md): the monthly steps, the wishlist and
/// what a server costs in each part of the world. In English, with the translated texts beside it, because
/// a server's owner may have changed some rows and sends them in English (gui/giving.rs).
#[derive(Debug, Clone, Default)]
pub struct DonateGiving {
    pub steps: Vec<Step>,
    pub wishes: Vec<Wish>,
    /// The pictures the owner's editor offers for a wish or a step.
    pub icons: Vec<String>,
    pub servers: Vec<ServerPrice>,
    /// What a wish of several things is made of, by the wish's `parts`.
    pub parts: HashMap<String, WishParts>,
    /// The person's language for each English text above that has one.
    pub words: HashMap<String, String>,
}

/// Load `data/donate/steps.json`, `wishlist.json`, `servers.json` and the lists of parts the wishes name.
pub fn load_donate_giving(data_dir: &std::path::Path) -> DonateGiving {
    #[derive(serde::Deserialize)]
    struct Steps { steps: Vec<Step> }
    #[derive(serde::Deserialize)]
    struct Wishes { icons: Vec<String>, wishes: Vec<Wish> }
    #[derive(serde::Deserialize)]
    struct Servers { servers: Vec<ServerPrice> }
    fn read<T: serde::de::DeserializeOwned>(data_dir: &std::path::Path, file: &str) -> Option<(T, HashMap<String, String>)> {
        load_kept_file_or_embedded(&data_dir.join(file), file, |bytes| {
            let value = humanity_core::data_parse::parse_json::<T>(bytes)?;
            Ok((value, humanity_core::i18n_texts::pairs(file, bytes)))
        })
        .map_err(|e| log::warn!("{e}"))
        .ok()
    }
    let mut out = DonateGiving::default();
    if let Some((f, words)) = read::<Steps>(data_dir, "donate/steps.json") {
        out.steps = f.steps;
        out.words.extend(words);
    }
    if let Some((f, words)) = read::<Wishes>(data_dir, "donate/wishlist.json") {
        (out.wishes, out.icons) = (f.wishes, f.icons);
        out.words.extend(words);
    }
    if let Some((f, words)) = read::<Servers>(data_dir, "donate/servers.json") {
        out.servers = f.servers;
        out.words.extend(words);
    }
    let lists: Vec<String> = out.wishes.iter().filter(|w| !w.parts.is_empty()).map(|w| w.parts.clone()).collect();
    let shelf = super::pages::real_products::load(data_dir);
    for id in lists {
        if let Some((mut list, words)) = read::<WishParts>(data_dir, &format!("donate/parts/{id}.json")) {
            // A case is a product of the Market's shelf: one that is not there is not shown.
            list.cases.retain_mut(|c| shelf.product(&c.product).map(|p| c.of = p.clone()).is_some());
            out.parts.insert(id, list);
            out.words.extend(words);
        }
    }
    out
}
