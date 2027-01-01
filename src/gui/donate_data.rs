//! What the Donate page reads from `data/donate/`: its questions, the ways to give money, the charities,
//! its pictures and the ways to help without money. Each file is read by the web page too
//! (web/pages/donate-app.js; tests/page_parity_lint.rs holds the two to the same files). Out of loaders.rs
//! since 2027-01-01.

use super::loaders::read_data_json;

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
