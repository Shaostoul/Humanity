//! "Save for my tax adviser": a year of your earnings as one .zip in the downloads folder (2027-01-01,
//! docs/design/earnings.md, rung 3). What is in it: `humanity_protocol::earnings::tables`, the same bytes as the
//! website's. The file is not encrypted, since somebody else has to read it, and the page says so.

use std::path::{Path, PathBuf};

use humanity_core::i18n::{fill, has, t_dyn};
use humanity_protocol::earnings::{tables, Entry, MONEY};

use crate::gui::earnings_store::Proofs;

/// The words of a key in the person's language. Only a kind of income can be one that nobody here knows.
fn say(key: &str, vars: &[(&str, &str)]) -> String {
    let key = if has(key) { key } else { "books.kind_unknown" };
    fill(t_dyn(key), &vars.iter().map(|(k, v)| (*k, v as &dyn std::fmt::Display)).collect::<Vec<_>>())
}

/// Where the person's downloads go; a folder of its own under a test.
pub fn folder() -> PathBuf {
    if cfg!(test) { std::env::temp_dir().join(format!("hum-earnings-saved-{:?}", std::thread::current().id())) } else { crate::gui::widgets::image_cache::default_downloads_dir() }
}

fn words(e: std::io::Error) -> String {
    e.to_string()
}

/// A new file `name` in `dir`, with a number behind its name when one is there already, so that nothing is ever written
/// over. Signs that no file name can hold become `_`.
fn free(dir: &Path, name: &str) -> Result<(PathBuf, std::fs::File), String> {
    let name = name.replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "_");
    let (stem, end) = name.rfind('.').map_or((name.as_str(), ""), |at| name.split_at(at));
    std::fs::create_dir_all(dir).map_err(words)?;
    (1..1000)
        .map(|n| dir.join(if n == 1 { name.clone() } else { format!("{stem}-{n}{end}") }))
        .find_map(|p| match std::fs::File::create_new(&p) {
            Ok(f) => Some(Ok((p, f))),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => None,
            Err(e) => Some(Err(words(e))),
        })
        .unwrap_or_else(|| Err(words(std::io::ErrorKind::AlreadyExists.into())))
}

/// A copy of one kept file in `dir`. Where it is now, or why it is not.
pub fn copy(name: &str, bytes: &[u8], dir: &Path) -> Result<PathBuf, String> {
    let (path, mut file) = free(dir, name)?;
    std::io::Write::write_all(&mut file, bytes).map_err(words)?;
    Ok(path)
}

/// Write `year` into `dir` as `earnings-2027.zip`, its kept files in a folder of their own in it. Where it is now and
/// which kept files did not open, or why there is none.
pub fn save(items: &[Entry], year: &str, proofs: &Proofs, dir: &Path) -> Result<(PathBuf, Vec<String>), String> {
    let (path, file) = free(dir, &format!("earnings-{year}.zip"))?;
    let mut zip = crate::net::held::ZipOut::new(file);
    for (name, text) in tables::files(items, year, MONEY, &say) {
        zip.add(&name, text.as_bytes()).map_err(words)?;
    }
    let mut without = Vec::new();
    for (i, k, name) in tables::proofs(items, year) {
        match proofs.open(&items[i].files[k].id) {
            Some(bytes) => {
                zip.add(&format!("{}/{name}", t_dyn("earnings.save_proofs")), bytes.as_slice()).map_err(words)?;
            }
            None => without.push(name),
        }
    }
    zip.finish().and_then(|f| f.sync_all()).map_err(words)?;
    Ok((path, without))
}
