//! Third-party attributions, loaded from `data/credits.ron`.
//!
//! Several of these are licence OBLIGATIONS, not courtesies. OpenStreetMap's
//! ODbL is the sharp one: a rendered view of OSM data is a Produced Work and
//! needs a visible notice wherever it is shown, which a credit buried in the
//! repository does not satisfy. That is why [`osm_notice`] exists as a single
//! shared string rather than a literal repeated at each surface - two copies
//! drift, and a drifted attribution is a broken one.
//!
//! Infinite-of-X: sources are data rows. The list only ever grows.
//!
//! Since 2026-12-11 it also carries the project's own contributions log, `data/contributions.json`
//! (docs/design/contributions.md): the work people offered to HumanityOS that is now part of it,
//! each credited as they chose, which Settings > Credits shows as "People who built it".

use std::path::Path;

/// One third-party source.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct CreditSource {
    pub id: String,
    pub name: String,
    /// Plain-language description of what it is used for, written for a player
    /// rather than for a lawyer.
    pub used_for: String,
    pub licence: String,
    /// The exact text that must be shown. Copied from the licence where the
    /// licence specifies wording.
    pub notice: String,
    pub url: String,
    /// True when the licence REQUIRES the notice be shown to users, as opposed
    /// to it being a courtesy.
    #[serde(default)]
    pub attribution_required: bool,
    /// Surfaces where the notice actually appears. Recorded so an audit can
    /// check the obligation is met rather than merely documented.
    #[serde(default)]
    pub shown_in: Vec<String>,
}

/// One piece of work taken into HumanityOS, as `data/contributions.json` logs it
/// (docs/design/contributions.md). Written by `just intake --accept`
/// (scripts/intake-contribution.js) when the work lands; nothing here names a person beyond the
/// credit they chose (no key, no address: the offer's own note stays on the maintainer's computer).
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Contribution {
    /// `YYYY-MM-DD-<short-name>`: the day it was received and a slug of its title.
    pub id: String,
    pub title: String,
    /// The name the contributor chose; empty: they asked not to be named.
    #[serde(default)]
    pub credit: String,
    /// How it came in: `app` (offered from the app, pages/offer_work.rs) or `pull request`.
    pub via: String,
    /// The agreement it came under: an `OFFER_AGREEMENT` name (`offer-v1`) for an offer from
    /// the app; `inbound=outbound` for a pull request (CONTRIBUTING.md).
    pub agreed: String,
    /// BLAKE3 of the file as offered, lowercase hex; empty for a pull request.
    #[serde(default)]
    pub blake3: String,
    /// The day it was received and the day it was taken in, YYYY-MM-DD.
    pub received: String,
    pub taken_in: String,
    /// The commits it landed in (short hashes).
    #[serde(default)]
    pub landed_in: Vec<String>,
    /// The first release that carries it; empty until one does.
    #[serde(default)]
    pub release: String,
}

/// `data/contributions.json`'s shape: the log (its `_comment` is ignored).
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
struct ContributionsFile {
    #[serde(default)]
    contributions: Vec<Contribution>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Credits {
    pub sources: Vec<CreditSource>,
    /// The contributions log, from `data/contributions.json` (not from credits.ron).
    #[serde(skip)]
    pub contributions: Vec<Contribution>,
}

impl Credits {
    /// Load `data/credits.ron`. A missing or broken file yields an empty list
    /// and a warning rather than a panic: a bad data edit must not make the
    /// game unstartable.
    pub fn load(data_dir: &Path) -> Self {
        let p = data_dir.join("credits.ron");
        let mut credits = match std::fs::read_to_string(&p)
            .map_err(|e| e.to_string())
            .and_then(|t| ron::from_str::<Credits>(&t).map_err(|e| e.to_string()))
        {
            Ok(c) => c,
            Err(e) => {
                log::warn!("credits: {} failed to load: {e}", p.display());
                Credits::default()
            }
        };
        credits.contributions = load_contributions(data_dir);
        credits
    }

    pub fn get(&self, id: &str) -> Option<&CreditSource> {
        self.sources.iter().find(|s| s.id == id)
    }
}

/// Load `data/contributions.json`, newest first. Missing or broken: an empty log and a warning.
pub fn load_contributions(data_dir: &Path) -> Vec<Contribution> {
    let p = data_dir.join("contributions.json");
    match std::fs::read_to_string(&p)
        .map_err(|e| e.to_string())
        .and_then(|t| serde_json::from_str::<ContributionsFile>(&t).map_err(|e| e.to_string()))
    {
        Ok(f) => {
            let mut log = f.contributions;
            log.sort_by(|a, b| b.taken_in.cmp(&a.taken_in).then_with(|| b.id.cmp(&a.id)));
            log
        }
        Err(e) => {
            log::warn!("credits: {} failed to load: {e}", p.display());
            Vec::new()
        }
    }
}

/// The OpenStreetMap notice, for the two surfaces that DRAW OSM data: the Maps
/// planet view and the in-world map (the packs' ground, shore and streets).
///
/// A constant rather than a data lookup because it is on the render path and
/// must never be absent - if `credits.ron` were missing or malformed, the
/// obligation would still stand. The data file carries the same string for the
/// Credits page; [`osm_notice_matches_data`] holds the two together.
pub const OSM_NOTICE: &str = "Map data (c) OpenStreetMap contributors (ODbL)";

#[cfg(test)]
mod tests {
    use super::*;

    fn data_dir() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    #[test]
    fn shipped_credits_file_parses() {
        let c = Credits::load(&data_dir());
        assert!(
            !c.sources.is_empty(),
            "data/credits.ron must ship and parse; an empty list means it silently failed to load"
        );
    }

    /// The render-path constant and the data file must agree, or the Credits
    /// page and the map footer would show different attributions for the same
    /// obligation.
    #[test]
    fn osm_notice_matches_data() {
        let c = Credits::load(&data_dir());
        let osm = c
            .get("openstreetmap")
            .expect("credits.ron must carry the openstreetmap row");
        assert_eq!(
            osm.notice, OSM_NOTICE,
            "the OSM notice in data/credits.ron and credits::OSM_NOTICE have drifted"
        );
    }

    /// Every source whose licence REQUIRES attribution must name at least one
    /// surface where the notice actually appears. This is the check that stops
    /// an obligation from being quietly recorded and never honoured.
    #[test]
    fn every_required_attribution_names_a_surface() {
        let c = Credits::load(&data_dir());
        for s in c.sources.iter().filter(|s| s.attribution_required) {
            assert!(
                !s.shown_in.is_empty(),
                "{} requires attribution but names no surface that shows it",
                s.name
            );
            assert!(
                !s.notice.trim().is_empty(),
                "{} requires attribution but has no notice text",
                s.name
            );
        }
    }

    /// Each shipped third-party height or map file names its source's row. The attribution audit
    /// (2026-09-06, item 14) found the largest shipped file, earth_heightmap.bin, with no row at
    /// all, and LICENSES.md filing the region DEMs under OpenStreetMap (item 10). Rung 2 of the
    /// whole-Earth maps retired the region files for the map packs, each of which must find all
    /// five of its sources' rows. Seen red
    /// 2026-11-09 with the noaa_etopo row removed: "planets/earth_heightmap.bin ships but
    /// credits.ron has no noaa_etopo row".
    #[test]
    fn shipped_heights_and_maps_name_their_sources() {
        let c = Credits::load(&data_dir());
        for (file, id) in [
            ("planets/earth_heightmap.bin", "noaa_etopo"),
            ("planets/earth_ocean_mask.bin", "noaa_etopo"),
        ] {
            assert!(
                data_dir().join(file).exists(),
                "{file} no longer ships: drop its pair here (and its row, if nothing else uses the source)"
            );
            assert!(c.get(id).is_some(), "{file} ships but credits.ron has no {id} row");
        }
        // Every shipped whole-Earth map pack (rung 2) carries five sources' layers.
        let packs: Vec<_> = std::fs::read_dir(data_dir().join("maps/packs")).map(|r| r.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "hmpack")).collect()).unwrap_or_default();
        assert!(!packs.is_empty(), "the home map packs ship in data/maps/packs");
        for p in &packs {
            for id in ["openstreetmap", "gedtm30", "copernicus_dem", "esa_worldcover", "noaa_etopo"] {
                assert!(c.get(id).is_some(), "{} ships but credits.ron has no {id} row", p.display());
            }
        }
    }

    /// The contributions log ships and parses, and every entry says how it came in and under which
    /// agreement, so the log can always answer "on what terms is this here?".
    #[test]
    fn shipped_contributions_log_parses() {
        let text = std::fs::read_to_string(data_dir().join("contributions.json")).expect("data/contributions.json ships");
        let file: ContributionsFile = serde_json::from_str(&text).expect("data/contributions.json parses");
        for c in &file.contributions {
            assert!(!c.id.is_empty() && !c.title.trim().is_empty(), "a contribution needs an id and a title: {c:?}");
            assert!(c.via == "app" || c.via == "pull request", "{}: via must be app or pull request, got {:?}", c.id, c.via);
            assert!(!c.agreed.is_empty(), "{}: names no agreement", c.id);
            assert!(c.via != "app" || c.blake3.len() == 64, "{}: an offer from the app carries its file's BLAKE3", c.id);
        }
    }

    /// A broken log is an empty one, not a crash, and the newest comes first.
    #[test]
    fn contributions_load_newest_first_and_survive_a_broken_file() {
        let dir = std::env::temp_dir().join(format!("hos-contrib-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("contributions.json"), "{ not json").unwrap();
        assert!(load_contributions(&dir).is_empty());
        let entry = |id: &str, day: &str| format!(r#"{{"id":"{id}","title":"t","via":"app","agreed":"offer-v1","blake3":"{}","received":"{day}","taken_in":"{day}"}}"#, "a".repeat(64));
        std::fs::write(dir.join("contributions.json"), format!(r#"{{"contributions":[{},{}]}}"#, entry("old", "2026-01-01"), entry("new", "2026-12-11"))).unwrap();
        let got: Vec<String> = load_contributions(&dir).into_iter().map(|c| c.id).collect();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(got, vec!["new".to_string(), "old".to_string()]);
    }

    /// OSM is the one with two distinct obligations, and the rendered-view half
    /// is the one that is easy to forget. Both drawing surfaces must be listed.
    #[test]
    fn osm_names_both_drawing_surfaces() {
        let c = Credits::load(&data_dir());
        let osm = c.get("openstreetmap").expect("openstreetmap row");
        let joined = osm.shown_in.join(" | ").to_lowercase();
        assert!(
            joined.contains("maps"),
            "OSM must credit the Maps planet view, got {:?}",
            osm.shown_in
        );
        assert!(
            joined.contains("in-world"),
            "OSM must credit the in-world map view - a rendered Produced Work \
             needs a visible notice, got {:?}",
            osm.shown_in
        );
    }
}
