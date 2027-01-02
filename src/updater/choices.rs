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
/// computer (localhost, a loopback address), not a private, shared or link-local network (10/8,
/// 172.16/12, 192.168/16, 100.64/10, 169.254/16, fc00::/7, fe80::/10), not an unspecified or broadcast
/// address, and not a name only a local network resolves (.local, .lan, .internal, .home, .localhost,
/// or a name with no dot). A mirror is trusted for nothing byte-wise, but one edited to point inside a
/// network would turn every app into a prober of it.
///
/// The host is the one the WHATWG URL parser reads (the `url` crate; ureq 3 sends by `http::Uri`,
/// which refuses the spellings the two would read as different servers, src/net/http.rs's tests), never
/// the address as it is spelled (the critic's fourth look, 2026-11-29: `127.1`, `0x7f.1`, `0177.0.0.1`,
/// `10.1` and `192.168.1` are loopback and private addresses to that parser, and passed a check of the
/// spelling); a name's trailing dot (`localhost.`) is dropped before the names are checked.
///
/// WHAT IT DOES NOT CHECK, said plainly: where a NAME leads. A public-looking name whose DNS answer is
/// this computer or a private address (`localtest.me` answers 127.0.0.1) passes, since the answer is
/// only known when the app connects. That is no hole in what is installed (every byte is checked
/// against the release's signed record, whatever host served it); this only limits what a hostile local
/// edit of mirrors.json can make the app contact.
pub fn public_host(url: &str) -> bool {
    let Ok(parsed) = url::Url::parse(url) else { return false };
    match parsed.host() {
        Some(url::Host::Ipv4(v4)) => public_v4(v4),
        Some(url::Host::Ipv6(v6)) => public_v6(v6),
        Some(url::Host::Domain(name)) => {
            let name = name.trim_end_matches('.').to_ascii_lowercase();
            let local_names = [".localhost", ".local", ".lan", ".internal", ".home", ".home.arpa"];
            !(name.is_empty() || name == "localhost" || local_names.iter().any(|end| name.ends_with(end)) || !name.contains('.'))
        }
        None => false,
    }
}

/// [`public_host`] for an IPv4 address: none of this computer (127/8), "this network" (0/8), private
/// (10/8, 172.16/12, 192.168/16), shared (100.64/10), link-local (169.254/16), the protocol assignments
/// (192.0.0/24), the documentation blocks (192.0.2/24, 198.51.100/24, 203.0.113/24), benchmarking
/// (198.18/15), multicast (224/4), or reserved and broadcast (240/4) (the critic's fifth look added the
/// last seven).
fn public_v4(v4: std::net::Ipv4Addr) -> bool {
    let [a, b, c, _] = v4.octets();
    let special = a == 0
        || a == 127
        || a == 10
        || (a == 172 && (16..32).contains(&b))
        || (a == 192 && b == 168)
        || (a == 100 && (64..128).contains(&b))
        || (a == 169 && b == 254)
        || (a == 192 && b == 0 && (c == 0 || c == 2))
        || (a == 198 && b == 51 && c == 100)
        || (a == 203 && b == 0 && c == 113)
        || (a == 198 && (18..20).contains(&b))
        || a >= 224;
    !special
}

/// [`public_host`] for an IPv6 address: an IPv4 address written as IPv6 (mapped `::ffff:a.b.c.d`, or the
/// old compatible `::a.b.c.d`) is judged as that address; refused are loopback and unspecified, unique
/// local (fc00::/7), link-local (fe80::/10) and site-local (fec0::/10), multicast (ff00::/8), the
/// translation and tunnel prefixes that lead to IPv4 addresses (NAT64 64:ff9b::/96 and 64:ff9b:1::/48,
/// 6to4 2002::/16, Teredo 2001::/32), documentation (2001:db8::/32), and discard-only (100::/64) (the
/// critic's fifth and sixth looks; IPv4-translated `::ffff:0:a.b.c.d` is judged as its IPv4 address).
fn public_v6(v6: std::net::Ipv6Addr) -> bool {
    if let Some(v4) = v6.to_ipv4_mapped() {
        return public_v4(v4);
    }
    let s = v6.segments();
    // ::ffff:0:a.b.c.d (IPv4-translated) and ::a.b.c.d (IPv4-compatible) are that IPv4 address.
    if s[..4] == [0, 0, 0, 0] && s[4] == 0xffff && s[5] == 0 {
        return public_v4(std::net::Ipv4Addr::new((s[6] >> 8) as u8, s[6] as u8, (s[7] >> 8) as u8, s[7] as u8));
    }
    if s[..6] == [0, 0, 0, 0, 0, 0] && !(v6.is_loopback() || v6.is_unspecified()) {
        return public_v4(std::net::Ipv4Addr::new((s[6] >> 8) as u8, s[6] as u8, (s[7] >> 8) as u8, s[7] as u8));
    }
    let special = v6.is_loopback()
        || v6.is_unspecified()
        || (s[0] & 0xfe00) == 0xfc00
        || (s[0] & 0xffc0) == 0xfe80
        || (s[0] & 0xffc0) == 0xfec0
        || (s[0] & 0xff00) == 0xff00
        || (s[0] == 0x0064 && s[1] == 0xff9b)
        || s[0] == 0x2002
        || (s[0] == 0x2001 && s[1] == 0x0000)
        || (s[0] == 0x2001 && s[1] == 0x0db8)
        || (s[0] == 0x0100 && s[1] == 0 && s[2] == 0 && s[3] == 0);
    !special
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

/// How many bytes of files its install never had come with a desktop's update (data/updater/
/// large_download.json). More than that is the game's world, which comes by itself beside the updates
/// (world_files.rs, 2027-01-01), and the rules it comes by.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LargeDownload {
    pub with_an_update_bytes: u64,
    /// The files that come before all others, by the beginnings of their paths, in this order.
    pub first_to_come: Vec<String>,
    /// So much of the disk stays free.
    pub keep_free_gb: f64,
    /// While somebody plays or talks: this share of the line, and so much as long as its speed is not known.
    pub while_busy_share: f64,
    pub while_busy_start_kb_s: f64,
    /// After so many tries in a row that brought nothing from GitHub, the project's own server is asked too.
    pub own_server_after_tries: usize,
}

/// Read `large_download.json`'s text.
pub fn parse_large_download(text: &str) -> Result<LargeDownload, String> {
    let rules: LargeDownload = serde_json::from_str(text).map_err(|e| format!("large_download.json does not read: {e}"))?;
    if !(rules.while_busy_share > 0.0 && rules.while_busy_share <= 1.0) {
        return Err(format!("large_download.json: while_busy_share is {}, not above 0 and up to 1", rules.while_busy_share));
    }
    Ok(rules)
}

/// [`LargeDownload`], read once this run (100 MiB when the file cannot be read).
pub fn large_download() -> &'static LargeDownload {
    static FILE: std::sync::OnceLock<LargeDownload> = std::sync::OnceLock::new();
    FILE.get_or_init(|| {
        humanity_core::embedded_data::load_text_or_embedded(&humanity_core::storage::data_dir(), "updater/large_download.json", parse_large_download).unwrap_or_else(|e| {
            log::warn!("Updater: {e}; 100 MiB stand");
            LargeDownload { with_an_update_bytes: 100 * 1024 * 1024, first_to_come: Vec::new(), keep_free_gb: 2.0, while_busy_share: 0.25, while_busy_start_kb_s: 250.0, own_server_after_tries: 4 }
        })
    })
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
