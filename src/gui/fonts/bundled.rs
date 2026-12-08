//! The bundled Noto fonts for every writing system (2026-12-07, docs/design/typography.md "Every
//! writing system"; the plan in docs/reference/research/2026-12-06-all-scripts/README.md).
//!
//! `data/fonts/noto/` holds one Regular file of each non-CJK Noto family (203 files, 27.7 MB, SIL
//! OFL 1.1: docs/reference/findings/2026-12-07-noto-fonts-every-script.md), and
//! `data/fonts/scripts.json` says which file draws which writing system. None of them is read at
//! startup: egui asks this provider the first time a character no installed face has appears, and
//! the provider reads the one file its script needs, then egui keeps that face in the family's
//! chain, so the next character of the script is found without asking again.
//!
//! HOW A CHARACTER IS MATCHED. Its Unicode script (ISO 15924, `unicode-script`) picks the rows that
//! list that script, in the table's order, and the first whose file has the character draws it.
//! A character shared between scripts (script Common or Inherited: a comma, a digit, a dandā) has
//! a list of the scripts that use it (Unicode's Script_Extensions); those scripts' rows are asked,
//! then the symbol rows (`Zyyy`). Chinese, Japanese and Korean belong to the computer's own fonts
//! (`system_scripts`, see system.rs): their characters pass by here, except the rare historic kana
//! a row's `ranges` claims. A table row is data, so a new file is a row (docs/design/infinite-of-x.md);
//! scripts/fonts-script-table.js writes the table from the files themselves.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use egui::{FallbackRequest, FontData, FontInsert, FontPriority, FontProvider, InsertFontFamily};
use unicode_script::{Script, UnicodeScript as _};

/// The prefix of every face this provider installs (`bundled:NotoSansThai`), so a test or a log
/// can tell a bundled face from a system one (`system:`).
pub(crate) const NAME_PREFIX: &str = "bundled:";

/// `data/fonts/scripts.json`, as read.
#[derive(serde::Deserialize)]
struct TableFile {
    folder: String,
    system_scripts: Vec<String>,
    fonts: Vec<RowFile>,
}

#[derive(serde::Deserialize)]
struct RowFile {
    file: String,
    scripts: Vec<String>,
    #[serde(rename = "use")]
    usage: String,
    #[serde(default)]
    ranges: Vec<String>,
}

/// One row of the table: a file, the scripts it is asked for, and the code points it is kept to.
#[derive(Debug)]
pub(crate) struct Row {
    pub(crate) file: String,
    pub(crate) scripts: Vec<String>,
    /// False for a "style" row: shipped and listed, never asked.
    pub(crate) fallback: bool,
    ranges: Vec<std::ops::RangeInclusive<u32>>,
}

impl Row {
    fn covers(&self, c: char) -> bool {
        self.ranges.is_empty() || self.ranges.iter().any(|r| r.contains(&(c as u32)))
    }

    /// The face name egui knows the file by: `bundled:` and the file's family.
    pub(crate) fn face_name(&self) -> String {
        format!("{NAME_PREFIX}{}", self.file.trim_end_matches(".ttf").trim_end_matches("-Regular"))
    }
}

/// The whole table, with each script's rows found in one lookup.
#[derive(Debug)]
pub(crate) struct Table {
    /// Where the files are: `data/fonts/<folder>/`.
    pub(crate) folder: PathBuf,
    pub(crate) rows: Vec<Row>,
    system_scripts: Vec<String>,
    /// Script code -> indices into `rows`, in the table's order (fallback rows only).
    by_script: HashMap<String, Vec<usize>>,
}

impl Table {
    /// Read `scripts.json` from `fonts_dir` (`data/fonts/`). A missing or broken table is an empty
    /// one, logged: the app still runs, and a character the bundle would have drawn goes on to the
    /// system fonts, then to a box.
    pub(crate) fn load(fonts_dir: &Path) -> Table {
        let path = fonts_dir.join("scripts.json");
        let parsed = std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| serde_json::from_str::<TableFile>(&text).map_err(|e| e.to_string()));
        match parsed {
            Ok(file) => Table::from_file(fonts_dir, file),
            Err(e) => {
                log::warn!("[Fonts] could not read {}: {e}; the bundled writing systems are off", path.display());
                Table { folder: fonts_dir.to_path_buf(), rows: Vec::new(), system_scripts: Vec::new(), by_script: HashMap::new() }
            }
        }
    }

    fn from_file(fonts_dir: &Path, file: TableFile) -> Table {
        let rows: Vec<Row> = file
            .fonts
            .into_iter()
            .map(|r| Row {
                fallback: r.usage == "fallback",
                ranges: r
                    .ranges
                    .iter()
                    .filter_map(|range| {
                        let (a, b) = range.split_once('-')?;
                        Some(u32::from_str_radix(a, 16).ok()?..=u32::from_str_radix(b, 16).ok()?)
                    })
                    .collect(),
                file: r.file,
                scripts: r.scripts,
            })
            .collect();
        let mut by_script: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, row) in rows.iter().enumerate().filter(|(_, r)| r.fallback) {
            for script in &row.scripts {
                by_script.entry(script.clone()).or_default().push(i);
            }
        }
        Table { folder: fonts_dir.join(&file.folder), rows, system_scripts: file.system_scripts, by_script }
    }

    fn is_system_script(&self, code: &str) -> bool {
        self.system_scripts.iter().any(|s| s == code)
    }

    /// The rows to ask for `c`, in order: its script's, or for a shared character the rows of
    /// every script that uses it, then the symbol rows. Empty for a character the computer's own
    /// fonts answer (Chinese, Japanese and Korean), unless a row's ranges claim it.
    pub(crate) fn candidates(&self, c: char) -> Vec<usize> {
        let script = c.script();
        let mut codes: Vec<&'static str> = Vec::new();
        if matches!(script, Script::Common | Script::Inherited | Script::Unknown) {
            let extension = c.script_extension();
            let shared: Vec<&'static str> = if extension.is_common() || extension.is_inherited() || extension.is_empty() {
                Vec::new()
            } else {
                extension.iter().map(Script::short_name).collect()
            };
            // Punctuation of Chinese, Japanese and Korean (、。「」) is shared between those scripts:
            // it belongs with their fonts, which the computer has.
            if shared.iter().any(|code| self.is_system_script(code)) {
                return Vec::new();
            }
            codes.extend(shared);
            codes.push("Zyyy");
        } else {
            codes.push(script.short_name());
        }
        let mut out = Vec::new();
        for code in codes {
            let system = self.is_system_script(code);
            for &i in self.by_script.get(code).map(Vec::as_slice).unwrap_or(&[]) {
                let row = &self.rows[i];
                // A system script's row answers only for the code points it names.
                if (system && row.ranges.is_empty()) || !row.covers(c) || out.contains(&i) {
                    continue;
                }
                out.push(i);
            }
        }
        out
    }
}

/// The files read so far, by row: their bytes, or `None` for a file that would not read or parse
/// (asked once, logged once).
type Loaded = HashMap<usize, Option<Arc<Vec<u8>>>>;

/// The bundled fonts as an egui [`FontProvider`].
pub(crate) struct BundledFonts {
    table: Arc<Table>,
    files: Arc<Mutex<Loaded>>,
}

impl BundledFonts {
    /// A provider reading the table and the files under `fonts_dir` (`data/fonts/`).
    ///
    /// reuse: site: with reuse on, every egui context (the main window and each in-world screen)
    /// shares one table and one copy of each file read, the first time any context needs it, for
    /// the rest of the run; with the Dev page's "Turn off all reuse" each provider reads the table
    /// and its files afresh. A font file does not change while the app runs (only data/ ships the
    /// files, and nothing writes them), so the shared copy cannot go stale.
    pub(crate) fn new(fonts_dir: &Path, reuse: bool) -> Self {
        if !reuse {
            return Self { table: Arc::new(Table::load(fonts_dir)), files: Arc::default() };
        }
        // reuse: site: the process-wide table and files (see `new`), keyed by the folder so a test
        // reading another folder gets its own.
        static SHARED: OnceLock<Mutex<HashMap<PathBuf, (Arc<Table>, Arc<Mutex<Loaded>>)>>> = OnceLock::new();
        let mut shared = SHARED.get_or_init(Mutex::default).lock().unwrap_or_else(|e| e.into_inner());
        let (table, files) = shared
            .entry(fonts_dir.to_path_buf())
            .or_insert_with(|| (Arc::new(Table::load(fonts_dir)), Arc::default()))
            .clone();
        Self { table, files }
    }

    #[cfg(test)]
    pub(crate) fn table(&self) -> &Table {
        &self.table
    }

    /// Row `i`'s bytes, read on first use.
    fn file(&self, i: usize) -> Option<Arc<Vec<u8>>> {
        let mut files = self.files.lock().unwrap_or_else(|e| e.into_inner());
        files
            .entry(i)
            .or_insert_with(|| {
                let row = &self.table.rows[i];
                let path = self.table.folder.join(&row.file);
                let started = std::time::Instant::now();
                match std::fs::read(&path) {
                    Ok(bytes) if skrifa::FontRef::new(&bytes).is_ok() => {
                        log::info!(
                            "[Fonts] read {} ({} KB, {:.1} ms) for {}",
                            row.file,
                            bytes.len() / 1024,
                            started.elapsed().as_secs_f64() * 1000.0,
                            row.scripts.join(", ")
                        );
                        Some(Arc::new(bytes))
                    }
                    Ok(_) => {
                        log::warn!("[Fonts] {} is not a font; its writing system goes to the system fonts", path.display());
                        None
                    }
                    Err(e) => {
                        log::warn!("[Fonts] could not read {}: {e}; its writing system goes to the system fonts", path.display());
                        None
                    }
                }
            })
            .clone()
    }

    /// The first candidate row whose file has a glyph for `c`, and that file's bytes.
    pub(crate) fn row_for(&self, c: char) -> Option<(usize, Arc<Vec<u8>>)> {
        self.table.candidates(c).into_iter().find_map(|i| {
            let bytes = self.file(i)?;
            has_glyph(&bytes, c).then_some((i, bytes))
        })
    }
}

/// Does the font in `bytes` map `c` to a glyph?
pub(crate) fn has_glyph(bytes: &[u8], c: char) -> bool {
    use skrifa::MetadataProvider as _;
    skrifa::FontRef::new(bytes).is_ok_and(|font| font.charmap().map(c).is_some_and(|g| g != skrifa::GlyphId::NOTDEF))
}

impl FontProvider for BundledFonts {
    fn font_for(&self, request: &FallbackRequest<'_>) -> Option<FontInsert> {
        let c = request.cluster.chars().next()?;
        if c.is_ascii() {
            return None;
        }
        let (i, bytes) = self.row_for(c)?;
        let blob: egui::epaint::text::Blob = bytes;
        Some(FontInsert {
            name: self.table.rows[i].face_name(),
            data: FontData::from_blob(blob, 0),
            families: vec![InsertFontFamily { family: request.family.clone(), priority: FontPriority::Lowest }],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fonts_dir() -> PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("fonts")
    }

    /// THE TABLE IS CURRENT. scripts.json is what scripts/fonts-script-table.js writes from the
    /// files in data/fonts/noto/: a file added, removed or updated without the table written again
    /// fails here (the script's own `--check`, run by node).
    #[test]
    fn bundled_scripts_table_is_what_the_generator_writes() {
        let out = std::process::Command::new("node")
            .arg(Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts").join("fonts-script-table.js"))
            .arg("--check")
            .output()
            .expect("node runs (it runs every other generator check)");
        assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    }

    /// EVERY FILE IS A ROW AND EVERY ROW A FILE THAT DRAWS ITS SCRIPTS. Each .ttf in
    /// data/fonts/noto/ is listed once, each listed file parses, and each fallback row's file has
    /// at least one character of every script it is asked for (by this crate's Unicode tables, not
    /// the generator's), so no row is asked for a script it cannot draw.
    #[test]
    fn bundled_scripts_rows_and_files_agree() {
        use skrifa::MetadataProvider as _;
        let table = Table::load(&fonts_dir());
        assert!(table.rows.len() > 150, "the table was read ({} rows)", table.rows.len());
        let mut on_disk: Vec<String> = std::fs::read_dir(&table.folder)
            .expect("data/fonts/noto is in the repo")
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.ends_with(".ttf"))
            .collect();
        on_disk.sort();
        let mut listed: Vec<String> = table.rows.iter().map(|r| r.file.clone()).collect();
        listed.sort();
        assert_eq!(listed, on_disk, "every file a row, every row a file");
        let mut problems = Vec::new();
        for row in table.rows.iter().filter(|r| r.fallback) {
            let bytes = std::fs::read(table.folder.join(&row.file)).expect("a listed file reads");
            let font = skrifa::FontRef::new(&bytes).expect("a listed file is a font");
            let mut scripts: std::collections::HashSet<&'static str> = Default::default();
            for (cp, _) in font.charmap().mappings() {
                if let Some(c) = char::from_u32(cp) {
                    if row.covers(c) {
                        scripts.insert(c.script().short_name());
                    }
                }
            }
            for s in &row.scripts {
                if s != "Zyyy" && !scripts.contains(s.as_str()) {
                    problems.push(format!("{} is asked for {s} but has none of it", row.file));
                }
            }
        }
        assert!(problems.is_empty(), "{problems:#?}");
    }

    /// The table's own examples: Arabic goes to the Naskh UI design first, a Thai letter to Noto
    /// Sans Thai, a shared Devanagari danda to a row of a script that uses it, a kanji and a kana
    /// to nobody (the computer's fonts), a historic hentaigana to the row whose range claims it.
    #[test]
    fn bundled_scripts_route_characters_to_their_rows() {
        let provider = BundledFonts::new(&fonts_dir(), false);
        let file_of = |c: char| provider.row_for(c).map(|(i, _)| provider.table().rows[i].file.clone());
        assert_eq!(file_of('ب').as_deref(), Some("NotoNaskhArabicUI-Regular.ttf"));
        assert_eq!(file_of('ก').as_deref(), Some("NotoSansThai-Regular.ttf"));
        assert_eq!(file_of('א').as_deref(), Some("NotoSansHebrew-Regular.ttf"));
        let danda = file_of('\u{0964}').expect("the danda is drawn by a bundled file");
        assert!(danda.starts_with("NotoSans") || danda.starts_with("NotoSerif"), "{danda}");
        assert_eq!(file_of('日'), None, "a kanji is the computer's to draw");
        assert_eq!(file_of('あ'), None, "a kana is the computer's to draw");
        assert_eq!(file_of('、'), None, "Chinese and Japanese punctuation is the computer's to draw");
        assert_eq!(file_of('\u{1B002}').as_deref(), Some("NotoSerifHentaigana-Regular.ttf"));
        assert_eq!(file_of('a'), None, "Latin is the main face's");
    }

    /// With reuse on, every context shares one table and one copy of each file read; with the
    /// Dev page's switch off, a provider reads its own.
    #[test]
    fn bundled_scripts_share_one_copy_with_reuse_on() {
        let (a, b) = (BundledFonts::new(&fonts_dir(), true), BundledFonts::new(&fonts_dir(), true));
        assert!(Arc::ptr_eq(&a.table, &b.table) && Arc::ptr_eq(&a.files, &b.files), "one table and one set of files");
        let fresh = BundledFonts::new(&fonts_dir(), false);
        assert!(!Arc::ptr_eq(&a.table, &fresh.table) && !Arc::ptr_eq(&a.files, &fresh.files), "the switch off reads afresh");
    }

    /// A broken table is an empty one, never a panic: the app still starts.
    #[test]
    fn bundled_scripts_missing_table_is_empty() {
        let table = Table::load(Path::new("/definitely/not/a/fonts/dir"));
        assert!(table.rows.is_empty());
        assert!(table.candidates('ب').is_empty());
    }
}
