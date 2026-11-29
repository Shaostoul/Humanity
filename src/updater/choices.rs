//! The updater's choices that are lists, kept as data (2026-11-29; docs/design/platforms.md, "The rest
//! of the approved list"): how often it looks for a new version (`data/updater/check_every.json`,
//! Settings > Updates "How often") and the servers it may also download a release's big files from
//! (`data/updater/mirrors.json`). Each is read once per run (a change takes effect at the next start),
//! from the data folder first and the copy built into the exe otherwise (embedded_data.rs), so a bare
//! exe offers the same choices.

use serde::Deserialize;

/// How often the app looks, one choice of `data/updater/check_every.json`.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Every {
    /// Kept in config.json `update_check_every`.
    pub id: String,
    /// Seconds between looks while the app runs; 0: only when it starts.
    pub seconds: u64,
    /// The keys of the choice's words and its hint (data/i18n/en.json).
    pub words: String,
    pub hint: String,
}

/// The whole file: the choices and the one a fresh install starts with.
#[derive(Debug, Clone, Deserialize)]
pub struct CheckEvery {
    pub default: String,
    pub choices: Vec<Every>,
}

/// One server a release's big files may also come from, of `data/updater/mirrors.json`.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Mirror {
    pub id: String,
    /// Its name as people read it (the log says where a download came from).
    pub name: String,
    /// Its address, `{tag}` and `{name}` filled in ([`Mirror::url_of`]).
    pub url: String,
}

impl Mirror {
    /// The address of the release file `name` of release `tag` on this server.
    pub fn url_of(&self, tag: &str, name: &str) -> String {
        self.url.replace("{tag}", tag).replace("{name}", name)
    }
}

#[derive(Debug, Clone, Deserialize)]
struct Mirrors {
    mirrors: Vec<Mirror>,
}

/// Read `check_every.json`'s text: every choice with an id and both keys, ids unique, the default one
/// of them.
pub fn parse_check_every(text: &str) -> Result<CheckEvery, String> {
    let file: CheckEvery = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if file.choices.is_empty() {
        return Err("it lists no choice".into());
    }
    for (i, c) in file.choices.iter().enumerate() {
        if c.id.is_empty() || c.words.is_empty() || c.hint.is_empty() {
            return Err(format!("choice {i} lacks an id, its words or its hint"));
        }
        if file.choices[..i].iter().any(|o| o.id == c.id) {
            return Err(format!("the id {:?} is listed twice", c.id));
        }
    }
    if !file.choices.iter().any(|c| c.id == file.default) {
        return Err(format!("the default {:?} is not one of its choices", file.default));
    }
    Ok(file)
}

/// Read `mirrors.json`'s text: each server with an id, a name and an https address naming `{name}`.
pub fn parse_mirrors(text: &str) -> Result<Vec<Mirror>, String> {
    let file: Mirrors = serde_json::from_str(text).map_err(|e| e.to_string())?;
    for m in &file.mirrors {
        if m.id.is_empty() || m.name.is_empty() || !m.url.starts_with("https://") || !m.url.contains("{name}") {
            return Err(format!("the server {:?} needs an id, a name, and an https address with {{name}} in it", m.id));
        }
    }
    Ok(file.mirrors)
}

/// How often the app may look, read once this run.
pub fn check_every() -> &'static CheckEvery {
    static FILE: std::sync::OnceLock<CheckEvery> = std::sync::OnceLock::new();
    FILE.get_or_init(|| {
        humanity_core::embedded_data::load_text_or_embedded(&humanity_core::storage::data_dir(), "updater/check_every.json", parse_check_every).unwrap_or_else(|e| {
            log::warn!("Updater: {e}; looking every hour");
            CheckEvery { default: "hourly".into(), choices: vec![Every { id: "hourly".into(), seconds: 3600, words: "app_update.every_hour".into(), hint: "app_update.every_hour_hint".into() }] }
        })
    })
}

/// The choice `id` names, or the default's for an id the file does not list (a config from a build
/// that had another choice).
pub fn every(id: &str) -> &'static Every {
    let file = check_every();
    file.choices.iter().find(|c| c.id == id).or_else(|| file.choices.iter().find(|c| c.id == file.default)).unwrap_or(&file.choices[0])
}

/// The servers a release's big files may also come from, in order, read once this run.
pub fn mirrors() -> &'static [Mirror] {
    static LIST: std::sync::OnceLock<Vec<Mirror>> = std::sync::OnceLock::new();
    LIST.get_or_init(|| {
        humanity_core::embedded_data::load_text_or_embedded(&humanity_core::storage::data_dir(), "updater/mirrors.json", parse_mirrors).unwrap_or_else(|e| {
            log::warn!("Updater: {e}; downloads come from GitHub alone");
            Vec::new()
        })
    })
}
