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

/// The shortest time between two looks the file may name: an hour (2026-11-29, the critic: a file edited
/// to one second asked GitHub's list every second). GitHub lets one address ask its list 60 times an hour
/// without a token, shared by everything on that network, and the hold on a bad release is read every
/// hour anyway, so looking more often finds nothing sooner that matters.
pub const MIN_CHECK_SECONDS: u64 = 3600;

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
        if c.seconds != 0 && c.seconds < MIN_CHECK_SECONDS {
            return Err(format!("the choice {:?} looks every {} seconds; the least is {MIN_CHECK_SECONDS} (or 0, only at start)", c.id, c.seconds));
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
        if !public_host(&m.url) {
            return Err(format!("the server {:?} is on this computer or a private network ({}); only a public server may serve a release", m.id, m.url));
        }
    }
    Ok(file.mirrors)
}

/// Whether the host of the https address `url` is a public one (2026-11-29, the critic): not this
/// computer (localhost, a loopback address), not a private or link-local network (10/8, 172.16/12,
/// 192.168/16, 169.254/16, 100.64/10, fc00::/7, fe80::/10), not an unspecified address, and not a name only
/// a local network resolves (.local, .lan, .internal, .home, .localhost). A mirror is trusted for
/// nothing byte-wise, but one edited to point inside a network would turn every app into a prober of it.
pub fn public_host(url: &str) -> bool {
    let rest = url.strip_prefix("https://").unwrap_or(url);
    let authority = rest.split(&['/', '?', '#'][..]).next().unwrap_or("");
    let authority = authority.rsplit('@').next().unwrap_or("");
    let host = if let Some(inner) = authority.strip_prefix('[') {
        inner.split(']').next().unwrap_or("").to_string()
    } else {
        authority.split(':').next().unwrap_or("").to_ascii_lowercase()
    };
    if host.is_empty() {
        return false;
    }
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(v4) => {
                let [a, b, ..] = v4.octets();
                !(v4.is_loopback() || v4.is_private() || v4.is_link_local() || v4.is_unspecified() || v4.is_broadcast() || (a == 100 && (64..128).contains(&b)))
            }
            std::net::IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
                // ::ffff:127.0.0.1 is 127.0.0.1.
                Some(v4) => public_host(&format!("https://{v4}/")),
                None => {
                    let first = v6.segments()[0];
                    !(v6.is_loopback() || v6.is_unspecified() || (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80)
                }
            },
        };
    }
    let local_names = ["localhost", ".localhost", ".local", ".lan", ".internal", ".home", ".home.arpa"];
    !(host == "localhost" || local_names.iter().any(|end| host.ends_with(end)) || !host.contains('.'))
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
