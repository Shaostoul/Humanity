//! Location-aware rules ("Laws") loader (v0.496).
//!
//! Loads `data/laws/laws.json`: a nested tree of jurisdictions (Humanity ->
//! Earth -> Country -> State -> County -> Town) and a flat list of rules
//! attached to a jurisdiction, each in one of its folders. Two kinds: `base` (the HumanityOS base set,
//! distilled from the Humanity Accord) and `real` (plain-language summaries of
//! real-world laws, with a source to verify). The point is a SMALL memorable
//! set, not millions of statutes. Data-driven: add jurisdictions + rules to the
//! JSON and the app picks them up. See `docs/design/laws.md`.

use std::collections::HashMap;

use humanity_core::data_words::PerLanguage;

/// A folder of rules a place has of its own ("No country may do this"). A place without any keeps its
/// rules in a folder for each category.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Folder {
    pub id: String,
    pub name: String,
    /// What the rules in it have in common, and how far they bind.
    #[serde(default)]
    pub about: String,
}

/// One jurisdiction node. `parent` is None only for the root (Humanity).
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Jurisdiction {
    pub id: String,
    pub name: String,
    /// Display level ("Country", "State", "Town", ...). Informational.
    #[serde(default)]
    pub level: String,
    #[serde(default)]
    pub parent: Option<String>,
    /// One sentence at the top of its rules (Earth: that nobody makes laws for the whole planet).
    #[serde(default)]
    pub about: String,
    #[serde(default)]
    pub folders: Vec<Folder>,
}

/// One rule that applies within (and below) its jurisdiction.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Rule {
    pub id: String,
    /// The jurisdiction id this rule attaches to.
    pub jurisdiction: String,
    /// "base" (our framework) or "real" (a real-world law summary).
    pub kind: String,
    #[serde(default)]
    pub category: String,
    /// The id of the folder of its jurisdiction it stands in; empty for the folder of its category.
    #[serde(default)]
    pub folder: String,
    pub title: String,
    pub summary: String,
    /// Citation / Accord article (base) or statute + link (real).
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// "routine" or "liberty_or_life". The dangerous class is the one whose
    /// failure mode is prison, deportation or a death rather than a fine: use of
    /// force, weapons carry and discharge, protection orders, mandatory
    /// reporting, anything immigration-adjacent.
    #[serde(default)]
    pub risk_class: String,
    /// When a human or a tool last checked this entry against its source. None
    /// means nobody ever has. Before 2026-08-25 NO entry carried this, and 53 of
    /// 170 admitted in prose that they were unverified.
    #[serde(default)]
    pub verified: Option<Verified>,
}

/// Provenance for one rule: when it was checked, by what, and whether a person
/// has actually reviewed it.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Verified {
    pub on: String,
    #[serde(default)]
    pub by: String,
    #[serde(default)]
    pub human_reviewed: bool,
}

impl Rule {
    pub fn is_base(&self) -> bool {
        self.kind.eq_ignore_ascii_case("base")
    }

    /// True when this rule must NOT show a summary.
    ///
    /// For the liberty-or-life class a summary IS the defect: compressing the
    /// rule is exactly what drops the condition that would have saved the
    /// reader. The live self-defense entry proved it, stating that Washington
    /// has no general duty to retreat while omitting that the doctrine
    /// collapses if you provoked the fight. So if nobody has checked an entry in
    /// that class, we show the citation and a human to ask, and we do not guess
    /// at the reader.
    pub fn is_gated(&self) -> bool {
        self.risk_class.eq_ignore_ascii_case("liberty_or_life") && self.verified.is_none()
    }

    /// One line saying who checked this and when, shown on every rule. It rides
    /// with the ENTRY rather than the page, because the entry is what travels:
    /// people screenshot a single row or deep-link to it, and a caveat sitting
    /// at the top of the page does not go with it.
    /// The words are the website's own (data/i18n/en.json `laws.checked_*`, `laws.never_checked`).
    pub fn provenance_line(&self) -> String {
        use humanity_core::i18n::{t, tf};
        match &self.verified {
            Some(v) if v.human_reviewed => tf("laws.checked_reviewed", &[("date", &v.on)]),
            Some(v) => tf("laws.checked_not_reviewed", &[("date", &v.on)]),
            None => t("laws.never_checked").to_string(),
        }
    }
}

#[derive(Debug, Clone, serde::Deserialize, Default)]
struct LawsFile {
    #[serde(default)]
    disclaimer: String,
    #[serde(default)]
    jurisdictions: Vec<Jurisdiction>,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    rules: Vec<Rule>,
}

impl LawsFile {
    /// The file as it is `shown`, the `english` with the person's own language laid over it. A rule takes
    /// its category's word from the translated list, so that word is translated once and a law nobody has
    /// translated yet still stands under its button.
    fn read(english: &str, shown: &str) -> serde_json::Result<LawsFile> {
        let mut file: LawsFile = serde_json::from_str(shown)?;
        if shown != english {
            let was: LawsFile = serde_json::from_str(english)?;
            for (rule, e) in file.rules.iter_mut().zip(&was.rules) {
                let at = was.categories.iter().position(|c| *c == e.category);
                if let Some(word) = at.and_then(|i| file.categories.get(i)) {
                    rule.category = word.clone();
                }
            }
        }
        Ok(file)
    }
}

static LAWS: PerLanguage<Laws> = PerLanguage::new();

pub struct Laws {
    pub disclaimer: String,
    pub jurisdictions: Vec<Jurisdiction>,
    pub categories: Vec<String>,
    pub rules: Vec<Rule>,
}

impl Laws {
    /// The chain of jurisdiction ids from `location` up to the root (Humanity),
    /// e.g. ["silverdale", "kitsap", "wa", "usa", "earth", "humanity"]. Guards
    /// against cycles. An unknown id yields an empty path.
    pub fn path_to_root(&self, location: &str) -> Vec<String> {
        let mut chain = Vec::new();
        let mut cur = location.to_string();
        for _ in 0..32 {
            let Some(j) = self.jurisdictions.iter().find(|j| j.id == cur) else { break };
            chain.push(j.id.clone());
            match &j.parent {
                Some(p) if !p.is_empty() => cur = p.clone(),
                _ => break,
            }
        }
        chain
    }

    /// `place` when it is one of the places to choose, else "": a person who chose none, or whose place
    /// has left the file, is told of none.
    pub fn chosen<'a>(&self, place: &'a str) -> &'a str {
        if self.choices().any(|j| j.id == place) { place } else { "" }
    }

    /// The places a person can choose: a country and everything inside it. Everyone shares the root
    /// (Humanity) and Earth, so neither is a choice: Earth is what not choosing shows.
    pub fn choices(&self) -> impl Iterator<Item = &Jurisdiction> {
        self.jurisdictions.iter().filter(|j| self.path_to_root(&j.id).len() > 2)
    }

    /// The root (Humanity): our own base set is its rules, and Earth stands inside it.
    fn root(&self) -> &str {
        self.jurisdictions.iter().find(|j| j.parent.is_none()).map_or("", |j| j.id.as_str())
    }

    /// The real laws `keep` lets through, in the folders the page draws: Earth, the countries in it, the
    /// states in those, down to a town. Nothing here names a place: a country added to the file is a
    /// folder in Earth.
    pub fn nest<'a>(&'a self, keep: impl Fn(&Rule) -> bool) -> Nest<'a> {
        let mut nest = Nest { laws: self, rules: HashMap::new(), inside: HashMap::new(), count: HashMap::new() };
        let mut parent = HashMap::new();
        for j in &self.jurisdictions {
            if let Some(p) = j.parent.as_deref() {
                parent.insert(j.id.as_str(), p);
                nest.inside.entry(p).or_default().push(j);
            }
        }
        for places in nest.inside.values_mut() {
            places.sort_by_key(|j| j.name.to_lowercase());
        }
        for r in self.rules.iter().filter(|r| !r.is_base() && keep(r)) {
            nest.rules.entry(r.jurisdiction.as_str()).or_default().push(r);
            let mut at = Some(r.jurisdiction.as_str());
            for _ in 0..32 {
                let Some(id) = at else { break };
                *nest.count.entry(id).or_default() += 1;
                at = parent.get(id).copied();
            }
        }
        nest
    }

    /// The levels that stand open when the page does: Earth, and every level down to the chosen place.
    pub fn open_levels(&self, place: &str) -> Vec<String> {
        match self.chosen(place) {
            "" => self.jurisdictions.iter().filter(|j| j.parent.as_deref() == Some(self.root())).map(|j| j.id.clone()).collect(),
            place => self.path_to_root(place),
        }
    }

    /// The level whose folders stand open with it, the nearest to the person that has a law written down.
    /// The larger places around it show their folders closed.
    pub fn nearest_with_laws(&self, place: &str) -> String {
        self.open_levels(place).into_iter().find(|id| self.rules.iter().any(|r| &r.jurisdiction == id && !r.is_base())).unwrap_or_default()
    }

    pub fn jurisdiction_name(&self, id: &str) -> String {
        self.jurisdictions
            .iter()
            .find(|j| j.id == id)
            .map(|j| j.name.clone())
            .unwrap_or_else(|| id.to_string())
    }

    /// A readable location breadcrumb, most local first:
    /// "Silverdale, Kitsap County, Washington, United States, Earth, Humanity".
    pub fn location_breadcrumb(&self, location: &str) -> String {
        self.path_to_root(location)
            .iter()
            .map(|id| self.jurisdiction_name(id).to_string())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// One folder of rules, drawn.
pub struct RuleFolder<'a> {
    pub name: &'a str,
    pub about: &'a str,
    pub rules: Vec<&'a Rule>,
}

/// The real laws a page shows, by place ([`Laws::nest`]).
pub struct Nest<'a> {
    laws: &'a Laws,
    rules: HashMap<&'a str, Vec<&'a Rule>>,
    inside: HashMap<&'a str, Vec<&'a Jurisdiction>>,
    count: HashMap<&'a str, usize>,
}

impl<'a> Nest<'a> {
    /// The places directly inside `place`, A to Z.
    pub fn inside(&self, place: &str) -> &[&'a Jurisdiction] {
        self.inside.get(place).map(Vec::as_slice).unwrap_or(&[])
    }

    /// The outermost folders: Earth.
    pub fn top(&self) -> &[&'a Jurisdiction] {
        self.inside(self.laws.root())
    }

    /// How many rules `place` holds, its own and those of every place inside it.
    pub fn count(&self, place: &str) -> usize {
        self.count.get(place).copied().unwrap_or(0)
    }

    /// The folders of `place` that hold a rule: its own in the file's order, then one for each category
    /// in the file's order. No rule is left out: one whose category is not in the list has its folder last.
    pub fn folders(&self, place: &'a Jurisdiction) -> Vec<RuleFolder<'a>> {
        let own = place.folders.iter().map(|f| RuleFolder { name: &f.name, about: &f.about, rules: Vec::new() });
        let categories = self.laws.categories.iter().map(|c| RuleFolder { name: c, about: "", rules: Vec::new() });
        let mut out: Vec<RuleFolder> = own.chain(categories).collect();
        for r in self.rules.get(place.id.as_str()).into_iter().flatten().copied() {
            let at = place.folders.iter().position(|f| f.id == r.folder).or_else(|| out.iter().skip(place.folders.len()).position(|f| f.name == r.category).map(|i| i + place.folders.len()));
            match at {
                Some(i) => out[i].rules.push(r),
                None => out.push(RuleFolder { name: &r.category, about: "", rules: vec![r] }),
            }
        }
        out.retain(|f| !f.rules.is_empty());
        out
    }
}

/// Load + cache the laws data. Missing/malformed file yields an empty set
/// (the page shows a friendly note) so the app still works.
pub fn install() -> &'static Laws {
    LAWS.get(|| {
        let path = humanity_core::storage::data_dir().join("laws").join("laws.json");
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                log::warn!("Laws not loaded ({}): {}", path.display(), e);
                return Laws { disclaimer: String::new(), jurisdictions: Vec::new(), categories: Vec::new(), rules: Vec::new() };
            }
        };
        let shown = humanity_core::data_words::text("laws/laws.json", text.as_str());
        let parsed = match LawsFile::read(&text, &shown) {
            Ok(p) => p,
            Err(e) => {
                log::warn!("Laws parse failed: {e}");
                // Not built into the exe (173 KB of law nobody should read a stale copy of): the
                // screen and Settings say the file is unread, and the page that it has none.
                humanity_core::embedded_data::note_refused("laws/laws.json", &format!("{} does not parse ({e})", path.display()));
                return Laws { disclaimer: String::new(), jurisdictions: Vec::new(), categories: Vec::new(), rules: Vec::new() };
            }
        };
        log::info!(
            "Laws loaded: {} rules across {} jurisdictions.",
            parsed.rules.len(),
            parsed.jurisdictions.len()
        );
        Laws {
            disclaimer: parsed.disclaimer,
            jurisdictions: parsed.jurisdictions,
            categories: parsed.categories,
            rules: parsed.rules,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gate is the only thing standing between a reader and an unchecked
    /// summary of deadly-force law, so it gets a test that fails on purpose if
    /// someone deletes it.
    #[test]
    fn deadly_rules_nobody_checked_are_gated() {
        let unchecked: Rule = serde_json::from_str(
            r#"{"id":"a","jurisdiction":"wa","kind":"real","title":"t","summary":"s",
                "risk_class":"liberty_or_life"}"#,
        )
        .expect("fixture parses");
        assert!(unchecked.is_gated(), "an unchecked deadly rule must not show a summary");
        assert_eq!(unchecked.provenance_line(), "Never checked by anyone. Treat as a draft.");

        let checked: Rule = serde_json::from_str(
            r#"{"id":"b","jurisdiction":"wa","kind":"real","title":"t","summary":"s",
                "risk_class":"liberty_or_life",
                "verified":{"on":"2026-08-25","by":"x","human_reviewed":false}}"#,
        )
        .expect("fixture parses");
        assert!(!checked.is_gated(), "a checked rule should render normally");
        assert!(checked.provenance_line().contains("not yet reviewed by a person"));

        let routine: Rule = serde_json::from_str(
            r#"{"id":"c","jurisdiction":"wa","kind":"real","title":"t","summary":"s"}"#,
        )
        .expect("fixture parses");
        assert!(!routine.is_gated(), "an ordinary rule is never gated");
    }

    /// Guards the SHIPPED corpus, not a fixture. If someone adds a use-of-force
    /// or weapons entry and forgets to classify it, this catches it, because an
    /// unclassified deadly rule renders its summary like any other.
    #[test]
    fn shipped_dangerous_topics_are_all_classified() {
        // Read the shipped file directly rather than through install(), which
        // keeps what it read and resolves data_dir() at runtime.
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
            .join("data")
            .join("laws")
            .join("laws.json");
        let bytes = std::fs::read(&path).expect("shipped laws.json is readable");
        let laws: LawsFile = serde_json::from_slice(&bytes).expect("shipped laws.json parses");
        assert!(!laws.rules.is_empty(), "shipped laws.json should have rules");

        let dangerous = |r: &Rule| {
            let hay = format!("{} {}", r.title, r.tags.join(" ")).to_lowercase();
            ["firearm", "weapon", "self-defense", "use of force", "protection order"]
                .iter()
                .any(|k| hay.contains(k))
        };
        let missed: Vec<&str> = laws
            .rules
            .iter()
            .filter(|r| dangerous(r) && !r.risk_class.eq_ignore_ascii_case("liberty_or_life"))
            .map(|r| r.id.as_str())
            .collect();
        assert!(missed.is_empty(), "dangerous topics not marked liberty_or_life: {missed:?}");

        // And every rule must be able to say where it came from.
        assert!(
            laws.rules.iter().all(|r| !r.provenance_line().is_empty()),
            "every rule needs a provenance line"
        );
    }

    fn fixture() -> Laws {
        let json = r#"{
            "disclaimer":"d",
            "jurisdictions":[
                {"id":"humanity","name":"Humanity","parent":null},
                {"id":"earth","name":"Earth","parent":"humanity","folders":[{"id":"signed","name":"Signed"},{"id":"empty","name":"Empty"}]},
                {"id":"usa","name":"United States","parent":"earth"},
                {"id":"wa","name":"Washington","parent":"usa"},
                {"id":"silverdale","name":"Silverdale","parent":"wa"},
                {"id":"albania","name":"Albania","parent":"earth"}
            ],
            "categories":["Rights"],
            "rules":[
                {"id":"h1","jurisdiction":"humanity","kind":"base","title":"H","summary":"s"},
                {"id":"e1","jurisdiction":"earth","kind":"real","category":"Rights","title":"E1","summary":"s"},
                {"id":"e2","jurisdiction":"earth","kind":"real","category":"Rights","folder":"signed","title":"E2","summary":"s"},
                {"id":"u1","jurisdiction":"usa","kind":"real","category":"Unlisted","title":"U","summary":"s"},
                {"id":"w1","jurisdiction":"wa","kind":"real","title":"W","summary":"s"},
                {"id":"x1","jurisdiction":"other","kind":"real","title":"X","summary":"s"}
            ]
        }"#;
        let f: LawsFile = serde_json::from_str(json).unwrap();
        Laws { disclaimer: f.disclaimer, jurisdictions: f.jurisdictions, categories: f.categories, rules: f.rules }
    }

    #[test]
    fn path_walks_to_root() {
        let l = fixture();
        assert_eq!(l.path_to_root("silverdale"), vec!["silverdale", "wa", "usa", "earth", "humanity"]);
        assert!(l.path_to_root("nonexistent").is_empty());
    }

    /// Folders in folders: Earth, the countries in it A to Z, down to a town, each saying how many laws it
    /// holds with everything inside it. Our own base set is no law, so it is in none of them.
    /// Twelve new rules stood under no button of the Chinese page (2026-12-25): their category was still in
    /// English, and the list was not.
    #[test]
    fn a_rule_nobody_has_translated_stands_under_its_translated_category() {
        let english = r#"{"categories":["Rights","Privacy"],"rules":[
            {"id":"a","jurisdiction":"earth","kind":"real","category":"Privacy","title":"A","summary":"s"},
            {"id":"b","jurisdiction":"earth","kind":"real","category":"Not listed","title":"B","summary":"s"}]}"#;
        let shown = english.replacen("Rights", "Derechos", 1).replacen("Privacy", "Privacidad", 1);
        let of = |file: LawsFile| file.rules.into_iter().map(|r| r.category).collect::<Vec<_>>();
        assert_eq!(of(LawsFile::read(english, &shown).unwrap()), ["Privacidad", "Not listed"]);
        assert_eq!(of(LawsFile::read(english, english).unwrap()), ["Privacy", "Not listed"]);
    }

    #[test]
    fn real_laws_nest_from_earth_down() {
        let l = fixture();
        let nest = l.nest(|_| true);
        let names = |v: &[&Jurisdiction]| v.iter().map(|j| j.id.clone()).collect::<Vec<_>>();
        assert_eq!(names(nest.top()), ["earth"]);
        assert_eq!(names(nest.inside("earth")), ["albania", "usa"], "A to Z, whatever the order in the file");
        assert_eq!(["earth", "albania", "usa", "wa", "silverdale"].map(|p| nest.count(p)), [4, 0, 2, 1, 0]);
        assert_eq!(l.nest(|r| r.title == "W").count("earth"), 1, "what the page's filters let through");

        let folders = |id: &str| nest.folders(l.jurisdictions.iter().find(|j| j.id == id).unwrap()).into_iter().map(|f| (f.name.to_string(), f.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>().join(" "))).collect::<Vec<_>>();
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(folders("earth"), [pair("Signed", "e2"), pair("Rights", "e1")], "its own folders first, then the categories; an empty one is not shown");
        assert_eq!(folders("usa"), [pair("Unlisted", "u1")], "a rule whose category is not in the list still has a folder");
    }

    /// Nobody is in a place they did not choose (BUG-NEW): without one the page opens on Earth. Earth is
    /// no choice, for everyone is on it.
    #[test]
    fn it_opens_on_earth_until_a_place_is_chosen() {
        let l = fixture();
        assert_eq!(l.choices().map(|j| j.id.as_str()).collect::<Vec<_>>(), ["usa", "wa", "silverdale", "albania"]);
        for none in ["", "earth", "humanity", "atlantis"] {
            assert_eq!(l.chosen(none), "", "{none}");
            assert_eq!(l.open_levels(none), ["earth"], "{none}");
            assert_eq!(l.nearest_with_laws(none), "earth", "{none}");
        }
        assert_eq!(l.open_levels("silverdale"), ["silverdale", "wa", "usa", "earth", "humanity"]);
        assert_eq!(l.nearest_with_laws("silverdale"), "wa", "the town has none of its own written down");
        assert_eq!(l.nearest_with_laws("albania"), "earth");
    }

    /// EARTH, AS SHIPPED (docs/reference/findings/2026-12-25-what-earth-law-is.md): three folders, because
    /// what no country may do, what countries signed and what the world declared weigh differently. Every
    /// rule names its source and the day it was read, and every treaty how many joined and when.
    #[test]
    fn earth_says_what_it_is_and_where_each_rule_comes_from() {
        let bytes = std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/laws/laws.json")).expect("shipped laws.json is readable");
        let f: LawsFile = serde_json::from_slice(&bytes).expect("shipped laws.json parses");
        let l = Laws { disclaimer: f.disclaimer, jurisdictions: f.jurisdictions, categories: f.categories, rules: f.rules };
        let nest = l.nest(|_| true);
        let earth = nest.top()[0];
        assert!(earth.about.contains("Nobody makes laws for the whole planet") && earth.about.contains("governments"), "{}", earth.about);
        let folders = nest.folders(earth);
        assert_eq!(folders.iter().map(|f| (f.name, f.rules.len())).collect::<Vec<_>>(), [("No country may do this", 8), ("Almost every country has signed this", 3), ("The world has declared this", 1)]);
        for f in &folders {
            assert!(!f.about.is_empty(), "{} says how far it binds", f.name);
            for r in &f.rules {
                assert!(r.source.contains("https://"), "{} names a source to open", r.id);
                assert!(r.verified.as_ref().is_some_and(|v| v.on.len() == 10), "{} says when it was read", r.id);
            }
        }
        for r in &folders[1].rules {
            assert!(r.summary.contains(" have joined") && r.summary.contains("(counted on ") && r.summary.contains(" 2026)"), "{}: how many joined, and when: {}", r.id, r.summary);
        }
        assert!(folders[2].rules[0].summary.contains("It isn't a treaty, but parts of it bind"), "{}", folders[2].rules[0].summary);
        // And the file is whole: every place stands in another, every rule in a place, every folder is one of its place's.
        for j in l.jurisdictions.iter().filter(|j| j.id != l.root()) {
            assert_eq!(l.path_to_root(&j.id).last().map(String::as_str), Some(l.root()), "{} stands in nothing", j.id);
        }
        for r in &l.rules {
            let place = l.jurisdictions.iter().find(|j| j.id == r.jurisdiction).unwrap_or_else(|| panic!("{} is in no place", r.id));
            assert!(r.folder.is_empty() || place.folders.iter().any(|f| f.id == r.folder), "{} is in a folder {} does not have", r.id, place.id);
            assert!(l.categories.contains(&r.category), "{} has a category that is not in the list", r.id);
        }
    }

    #[test]
    fn breadcrumb_is_local_first() {
        let l = fixture();
        assert_eq!(l.location_breadcrumb("silverdale"), "Silverdale, Washington, United States, Earth, Humanity");
    }
}
