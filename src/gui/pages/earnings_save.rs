//! "Save for my tax adviser": a year of your earnings as one .zip in the downloads folder (2027-01-01,
//! docs/design/earnings.md, rung 3). What is in it: `humanity_protocol::earnings::tables`, the same bytes as the
//! website's. The file is not encrypted, since somebody else has to read it, and the page says so.

use std::path::{Path, PathBuf};

use humanity_core::i18n::{fill, has, t_dyn};
use humanity_protocol::earnings::{tables, Entry, MONEY};

/// The words of a key in the person's language. Only a kind of income can be one that nobody here knows.
fn say(key: &str, vars: &[(&str, &str)]) -> String {
    let key = if has(key) { key } else { "books.kind_unknown" };
    fill(t_dyn(key), &vars.iter().map(|(k, v)| (*k, v as &dyn std::fmt::Display)).collect::<Vec<_>>())
}

/// Where the person's downloads go; a folder of its own under a test.
pub fn folder() -> PathBuf {
    if cfg!(test) { std::env::temp_dir().join("hum-earnings-saved") } else { crate::gui::widgets::image_cache::default_downloads_dir() }
}

/// Write `year` into `dir` as `earnings-2027.zip`, or with a number behind it when one is there already, so that nothing
/// is ever written over. Where it is now, or why it is not.
pub fn save(items: &[Entry], year: &str, dir: &Path) -> Result<PathBuf, String> {
    let words = |e: std::io::Error| e.to_string();
    std::fs::create_dir_all(dir).map_err(words)?;
    let (path, file) = (1..1000)
        .map(|n| dir.join(if n == 1 { format!("earnings-{year}.zip") } else { format!("earnings-{year}-{n}.zip") }))
        .find_map(|p| match std::fs::File::create_new(&p) {
            Ok(f) => Some(Ok((p, f))),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => None,
            Err(e) => Some(Err(words(e))),
        })
        .unwrap_or_else(|| Err(words(std::io::ErrorKind::AlreadyExists.into())))?;
    let mut zip = crate::net::held::ZipOut::new(file);
    for (name, text) in tables::files(items, year, MONEY, &say) {
        zip.add(&name, text.as_bytes()).map_err(words)?;
    }
    zip.finish().and_then(|f| f.sync_all()).map_err(words)?;
    Ok(path)
}
