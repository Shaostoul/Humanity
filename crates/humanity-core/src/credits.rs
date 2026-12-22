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
//! (docs/design/contributions.md): the things people gave to HumanityOS that are now part of it,
//! each with the name they chose, which Settings > Credits shows as "People who built it". The same
//! file says who receives what is given from the app and what a packed folder leaves out
//! ([`load_give_setup`], read by the Donate page's "Give something you made").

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
/// name they chose (no key, no address: the giver's own note stays on the maintainer's computer).
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Contribution {
    /// `YYYY-MM-DD-<short-name>`: the day it was received and a slug of its title.
    pub id: String,
    pub title: String,
    /// The name the giver chose to show; empty: they asked not to be named.
    #[serde(default)]
    pub name: String,
    /// How it came in: `app` (given from the app, pages/give_made.rs) or `github` (a pull request).
    pub via: String,
    /// The agreement it came under: a `GIVE_AGREEMENT` name (`give-v1`) for something given from
    /// the app; `inbound=outbound` for a pull request (CONTRIBUTING.md).
    pub agreed: String,
    /// BLAKE3 of the file as given, lowercase hex; empty for a pull request.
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

/// `data/contributions.json`'s shape: who receives, what is left out, and the log (its `_comment`
/// is ignored).
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
struct ContributionsFile {
    #[serde(default)]
    send_to: Vec<SendTo>,
    #[serde(default)]
    leave_out: LeaveOut,
    #[serde(default)]
    contributions: Vec<Contribution>,
}

/// A person something given from the app goes to: their name and their identity public key
/// (Dilithium3, hex), the key their direct messages are sealed to once their key card checks out
/// against it. Shipped in the data file rather than asked of a server, so a server cannot point
/// a gift at someone else.
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct SendTo {
    pub name: String,
    pub key: String,
}

/// The names a packed folder never takes: `made_by_computer`, build and editor leftovers nobody
/// needs, and `private`, files that usually hold passwords or keys, left out to protect the giver.
/// A pattern is an exact name, `*.ext` (ends with) or `name*` (starts with), any case.
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct LeaveOut {
    #[serde(default)]
    pub made_by_computer: Vec<String>,
    #[serde(default)]
    pub private: Vec<String>,
}

/// What "Give something you made" reads from `data/contributions.json`: who it goes to and what a
/// packed folder leaves out.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GiveSetup {
    pub send_to: Vec<SendTo>,
    pub leave_out: LeaveOut,
}

/// Load the giving setup from `data/contributions.json`, read fresh each time the steps open (so an
/// edit in Notepad applies at once). A person without a name or with a key that is not hex is
/// skipped. Missing or broken: nobody to send to, nothing left out, and a warning.
pub fn load_give_setup(data_dir: &Path) -> GiveSetup {
    let p = data_dir.join("contributions.json");
    match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| parse_give_setup(&t)) {
        Ok(setup) => setup,
        Err(e) => {
            log::warn!("credits: {} failed to load: {e}", p.display());
            GiveSetup::default()
        }
    }
}

/// What the text of a contributions.json says about giving: its receivers (one with a blank name or
/// a key that is not hex is skipped) and what a packed folder leaves out. The relay reads its gift
/// receivers through this too (relay/handlers/reach.rs `gift_receivers`), from disk or its built-in copy.
pub fn parse_give_setup(text: &str) -> Result<GiveSetup, String> {
    let f = serde_json::from_str::<ContributionsFile>(text).map_err(|e| e.to_string())?;
    let send_to = f
        .send_to
        .into_iter()
        .filter(|s| !s.name.trim().is_empty() && !s.key.is_empty() && s.key.bytes().all(|b| b.is_ascii_hexdigit()))
        .collect();
    Ok(GiveSetup { send_to, leave_out: f.leave_out })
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
            .and_then(|t| ron::from_str::<Credits>(&crate::data_words::text("credits.ron", t)).map_err(|e| e.to_string()))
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
            assert!(c.via == "app" || c.via == "github", "{}: via must be app or github, got {:?}", c.id, c.via);
            assert!(!c.agreed.is_empty(), "{}: names no agreement", c.id);
            assert!(c.via != "app" || c.blake3.len() == 64, "{}: something given from the app carries its file's BLAKE3", c.id);
        }
    }

    /// The shipped file names someone to receive what is given, each with a whole Dilithium3 public
    /// key (1,952 bytes, so 3,904 hex), and leaves out both build leftovers and password files: the
    /// Give steps have someone to send to and protect the giver from the start.
    #[test]
    fn shipped_give_setup_names_a_receiver_and_protects_the_giver() {
        let setup = load_give_setup(&data_dir());
        assert!(!setup.send_to.is_empty(), "data/contributions.json names nobody under send_to");
        for s in &setup.send_to {
            assert_eq!(s.key.len(), 3904, "{}: not a whole Dilithium3 public key in hex", s.name);
        }
        for must in ["node_modules", ".git", "target"] {
            assert!(setup.leave_out.made_by_computer.iter().any(|p| p == must), "made_by_computer lost {must}");
        }
        assert!(setup.leave_out.private.iter().any(|p| p == ".env"), "private lost .env");
    }

    /// A receiver with no name or a key that is not hex is skipped, and a broken file gives nobody.
    #[test]
    fn give_setup_skips_bad_receivers_and_survives_a_broken_file() {
        let dir = crate::test_temp::dir("give-setup");
        std::fs::write(dir.path().join("contributions.json"), "{ not json").unwrap();
        assert_eq!(load_give_setup(dir.path()), GiveSetup::default());
        std::fs::write(
            dir.path().join("contributions.json"),
            r#"{"send_to":[{"name":"","key":"ab"},{"name":"Bad","key":"not hex"},{"name":"Good","key":"0aF9"}]}"#,
        )
        .unwrap();
        let names: Vec<String> = load_give_setup(dir.path()).send_to.into_iter().map(|s| s.name).collect();
        assert_eq!(names, vec!["Good".to_string()]);
    }

    /// A broken log is an empty one, not a crash, and the newest comes first.
    #[test]
    fn contributions_load_newest_first_and_survive_a_broken_file() {
        let dir = std::env::temp_dir().join(format!("hos-contrib-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("contributions.json"), "{ not json").unwrap();
        assert!(load_contributions(&dir).is_empty());
        let entry = |id: &str, day: &str| format!(r#"{{"id":"{id}","title":"t","via":"app","agreed":"give-v1","blake3":"{}","received":"{day}","taken_in":"{day}"}}"#, "a".repeat(64));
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
