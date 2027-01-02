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
//! then the symbol rows (`Zyyy`). A table row is data, so a new file is a row
//! (docs/design/infinite-of-x.md); scripts/fonts-script-table.js writes the table from the files
//! themselves.
//!
//! CHINESE, JAPANESE AND KOREAN (since 2026-12-13) are the table's `cjk` part: one collection,
//! `data/fonts/noto-cjk/NotoSansCJK-Regular.ttc` (Noto Sans CJK 2.004, 19 MB, SIL OFL 1.1:
//! docs/reference/findings/2026-12-13-noto-sans-cjk.md), ten faces sharing one set of glyphs: the
//! same character in simplified Chinese, traditional Chinese (Taiwan, Hong Kong), Japanese and
//! Korean designs, each also in a monospace design. A character of its scripts (Han, kana, Hangul,
//! Bopomofo), one those scripts share (、。「」), or one of no script in its ranges (full-width
//! forms) is drawn by the face of the family's language (`super::family_language`): the
//! `cjk-ja` family's from the Japanese face, the Proportional family's from the interface
//! language's, the first face (simplified Chinese) for an interface language that is none of
//! them. The rare historic kana a row's `ranges` claims stay that row's. The file is read the
//! first time such a character appears, never at startup.
//!
//! BEFORE THE COLLECTION IS THERE (2027-01-01). A computer's small first download leaves it for later
//! (`updater::world_files`), and the computer's own letters are used until it comes. Where there are none
//! (a Linux without Asian letters), a small file of 4,800 letters that is always there draws them, asked
//! last of all ([`FirstLetters`]): every letter of our own Chinese and Japanese texts, so the app itself
//! never shows empty boxes.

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
    cjk: CjkFile,
    fonts: Vec<RowFile>,
}

/// The table's `cjk` part, as read.
#[derive(serde::Deserialize)]
struct CjkFile {
    folder: String,
    file: String,
    /// The small file of letters that is there from the first second, from the fonts' folder.
    first: String,
    scripts: Vec<String>,
    ranges: Vec<String>,
    faces: Vec<CjkFace>,
}

/// One language's two faces in the CJK collection: the face's name (as the file names it) and its
/// index in the collection, for the proportional families and for the monospace one.
#[derive(serde::Deserialize, Debug, Clone)]
pub(crate) struct CjkFace {
    /// BCP 47: `zh-Hans`, `zh-Hant`, `zh-HK`, `ja`, `ko`.
    pub(crate) language: String,
    pub(crate) name: String,
    pub(crate) face: u32,
    pub(crate) mono_name: String,
    pub(crate) mono_face: u32,
}

/// The CJK collection: where it is, what it is asked for, and its faces by language.
#[derive(Debug, Default)]
pub(crate) struct Cjk {
    pub(crate) path: PathBuf,
    /// The small file asked last ([`FirstLetters`]).
    first: PathBuf,
    scripts: Vec<String>,
    ranges: Vec<std::ops::RangeInclusive<u32>>,
    pub(crate) faces: Vec<CjkFace>,
}

/// `"2E80-33FF"` (hexadecimal code points) as a range; `None` for anything else.
fn parse_range(range: &str) -> Option<std::ops::RangeInclusive<u32>> {
    let (a, b) = range.split_once('-')?;
    Some(u32::from_str_radix(a, 16).ok()?..=u32::from_str_radix(b, 16).ok()?)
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
    pub(crate) cjk: Cjk,
    /// Script code -> indices into `rows`, in the table's order (fallback rows only).
    by_script: HashMap<String, Vec<usize>>,
}

impl Table {
    /// Read `scripts.json` from `fonts_dir` (`data/fonts/`). A missing or broken table is an empty
    /// one, logged: the app still runs, and a character the bundle would have drawn goes on to the
    /// computer's fonts, then to a box.
    pub(crate) fn load(fonts_dir: &Path) -> Table {
        let path = fonts_dir.join("scripts.json");
        let parsed = std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| serde_json::from_str::<TableFile>(&text).map_err(|e| e.to_string()));
        match parsed {
            Ok(file) => Table::from_file(fonts_dir, file),
            Err(e) => {
                log::warn!("[Fonts] could not read {}: {e}; the bundled writing systems are off", path.display());
                Table { folder: fonts_dir.to_path_buf(), rows: Vec::new(), cjk: Cjk::default(), by_script: HashMap::new() }
            }
        }
    }

    fn from_file(fonts_dir: &Path, file: TableFile) -> Table {
        let rows: Vec<Row> = file
            .fonts
            .into_iter()
            .map(|r| Row {
                fallback: r.usage == "fallback",
                ranges: r.ranges.iter().filter_map(|range| parse_range(range)).collect(),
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
        let cjk = Cjk {
            path: fonts_dir.join(&file.cjk.folder).join(&file.cjk.file),
            first: fonts_dir.join(&file.cjk.first),
            scripts: file.cjk.scripts,
            ranges: file.cjk.ranges.iter().filter_map(|range| parse_range(range)).collect(),
            faces: file.cjk.faces,
        };
        Table { folder: fonts_dir.join(&file.folder), rows, cjk, by_script }
    }

    fn is_cjk_script(&self, code: &str) -> bool {
        self.cjk.scripts.iter().any(|s| s == code)
    }

    /// The rows to ask for `c`, in order: its script's, or for a shared character the rows of
    /// every script that uses it, then the symbol rows. Empty for a character of Chinese, Japanese
    /// or Korean (the CJK collection's, [`Table::asks_cjk`]), unless a row's ranges claim it.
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
            // it belongs with their collection.
            if shared.iter().any(|code| self.is_cjk_script(code)) {
                return Vec::new();
            }
            codes.extend(shared);
            codes.push("Zyyy");
        } else {
            codes.push(script.short_name());
        }
        let mut out = Vec::new();
        for code in codes {
            let cjk = self.is_cjk_script(code);
            for &i in self.by_script.get(code).map(Vec::as_slice).unwrap_or(&[]) {
                let row = &self.rows[i];
                // A CJK script's row answers only for the code points it names.
                if (cjk && row.ranges.is_empty()) || !row.covers(c) || out.contains(&i) {
                    continue;
                }
                out.push(i);
            }
        }
        out
    }

    /// Is `c` the CJK collection's to draw (when no row answers)? A character of its scripts, one
    /// those scripts share (its script extensions name one of them: 、。「」, the kana voicing
    /// marks), or one of no script inside its ranges (full-width forms, CJK symbols), the full-width
    /// Latin letters among them.
    pub(crate) fn asks_cjk(&self, c: char) -> bool {
        let script = c.script();
        let in_ranges = self.cjk.ranges.iter().any(|r| r.contains(&(c as u32)));
        if !matches!(script, Script::Common | Script::Inherited | Script::Unknown) {
            return self.is_cjk_script(script.short_name()) || (script == Script::Latin && in_ranges);
        }
        let extension = c.script_extension();
        let shared = !(extension.is_common() || extension.is_inherited() || extension.is_empty())
            && extension.iter().any(|s| self.is_cjk_script(s.short_name()));
        shared || in_ranges
    }

    /// The collection's face for `family`: its language's (`super::family_language`), the
    /// monospace design in the Monospace family. The name egui knows it by (`bundled:Noto Sans CJK
    /// JP`) and its index in the collection; `None` when the table names no faces.
    pub(crate) fn cjk_face(&self, family: &egui::FontFamily) -> Option<(String, u32)> {
        let face = cjk_face_for_language(&self.cjk.faces, super::family_language(family))?;
        Some(match family {
            egui::FontFamily::Monospace => (format!("{NAME_PREFIX}{}", face.mono_name), face.mono_face),
            _ => (format!("{NAME_PREFIX}{}", face.name), face.face),
        })
    }
}

/// The face for a language (BCP 47): Chinese by its script or region (`zh`, `zh-CN`, `zh-SG`,
/// `zh-Hans`: simplified; `zh-TW`, `zh-Hant`: traditional; `zh-HK`, `zh-MO`: Hong Kong's, or
/// traditional where the table has no Hong Kong face), any other by its first part (`ja-JP`:
/// `ja`), and the first face for a language none of them is.
fn cjk_face_for_language<'a>(faces: &'a [CjkFace], language: &str) -> Option<&'a CjkFace> {
    let mut parts = language.split(['-', '_']).map(str::to_ascii_lowercase);
    let primary = parts.next().unwrap_or_default();
    let rest: Vec<String> = parts.collect();
    let has = |tag: &str| rest.iter().any(|p| p == tag);
    let wanted = if primary != "zh" {
        primary
    } else if has("hans") {
        "zh-Hans".to_owned()
    } else if has("hk") || has("mo") {
        "zh-HK".to_owned()
    } else if has("hant") || has("tw") {
        "zh-Hant".to_owned()
    } else {
        "zh-Hans".to_owned()
    };
    let exact = |code: &str| faces.iter().find(|f| f.language.eq_ignore_ascii_case(code));
    exact(&wanted).or_else(|| if wanted == "zh-HK" { exact("zh-Hant") } else { None }).or_else(|| faces.first())
}

/// The files read so far, by row: their bytes, or `None` for a file that would not read or parse
/// (asked once, logged once).
type Loaded = HashMap<usize, Option<Arc<Vec<u8>>>>;

/// What a provider has read: each row's file, and the CJK collection (`None` inside once it would
/// not read or open, asked once, logged once).
#[derive(Default)]
struct Read {
    rows: Mutex<Loaded>,
    cjk: OnceLock<Option<Arc<Vec<u8>>>>,
    first: OnceLock<Option<Arc<Vec<u8>>>>,
}

/// Each folder's table and the files read from it, for every context ([`BundledFonts::new`]).
static SHARED: OnceLock<Mutex<HashMap<PathBuf, (Arc<Table>, Arc<Read>)>>> = OnceLock::new();

/// Forget what was read and what was missing under `fonts_dir`: the providers made from now on look at the
/// files again.
pub(crate) fn look_again(fonts_dir: &Path) {
    if let Some(shared) = SHARED.get() {
        shared.lock().unwrap_or_else(|e| e.into_inner()).remove(fonts_dir);
    }
}

/// The bundled fonts as an egui [`FontProvider`].
pub(crate) struct BundledFonts {
    table: Arc<Table>,
    read: Arc<Read>,
}

impl BundledFonts {
    /// A provider reading the table and the files under `fonts_dir` (`data/fonts/`).
    ///
    /// reuse: site: with reuse on, every egui context (the main window and each in-world screen)
    /// shares one table and one copy of each file read (the CJK collection included), the first
    /// time any context needs it, for the rest of the run; with the Dev page's "Turn off all reuse" each provider reads the table
    /// and its files afresh. A font file does not change while the app runs; one that was missing can
    /// come (a small first download fetches some, `updater::world_files`), and [`look_again`] drops the
    /// shared copy then, so it cannot go stale.
    pub(crate) fn new(fonts_dir: &Path, reuse: bool) -> Self {
        if !reuse {
            return Self { table: Arc::new(Table::load(fonts_dir)), read: Arc::default() };
        }
        // reuse: site: the process-wide table and files (see `new`), keyed by the folder so a test
        // reading another folder gets its own.
        let mut shared = SHARED.get_or_init(Mutex::default).lock().unwrap_or_else(|e| e.into_inner());
        let (table, read) = shared
            .entry(fonts_dir.to_path_buf())
            .or_insert_with(|| (Arc::new(Table::load(fonts_dir)), Arc::default()))
            .clone();
        Self { table, read }
    }

    /// The same table with its first download only: as on a computer the collection has not come to yet.
    #[cfg(test)]
    pub(crate) fn before_the_collection(fonts_dir: &Path) -> Self {
        let mut table = Table::load(fonts_dir);
        table.cjk.path = fonts_dir.join("not-there-yet.ttc");
        Self { table: Arc::new(table), read: Arc::default() }
    }

    /// The small file of Chinese and Japanese letters, to be asked after the computer's own fonts.
    pub(crate) fn first_letters(&self) -> FirstLetters {
        FirstLetters { table: self.table.clone(), read: self.read.clone() }
    }

    #[cfg(test)]
    pub(crate) fn table(&self) -> &Table {
        &self.table
    }

    /// Row `i`'s bytes, read on first use.
    fn file(&self, i: usize) -> Option<Arc<Vec<u8>>> {
        let mut files = self.read.rows.lock().unwrap_or_else(|e| e.into_inner());
        files
            .entry(i)
            .or_insert_with(|| {
                let row = &self.table.rows[i];
                read_font(&self.table.folder.join(&row.file), &row.scripts.join(", "), |bytes| skrifa::FontRef::new(bytes).is_ok())
            })
            .clone()
    }

    /// The CJK collection's bytes, read on first use; `None` when the table names no faces, or the
    /// file would not read, or one of its named faces would not open.
    fn cjk_file(&self) -> Option<Arc<Vec<u8>>> {
        let cjk = &self.table.cjk;
        if cjk.faces.is_empty() {
            return None;
        }
        self.read
            .cjk
            .get_or_init(|| {
                read_font(&cjk.path, "Chinese, Japanese and Korean", |bytes| {
                    cjk.faces.iter().all(|f| skrifa::FontRef::from_index(bytes, f.face).is_ok() && skrifa::FontRef::from_index(bytes, f.mono_face).is_ok())
                })
            })
            .clone()
    }

    /// The first candidate row whose file has a glyph for `c`, and that file's bytes.
    pub(crate) fn row_for(&self, c: char) -> Option<(usize, Arc<Vec<u8>>)> {
        self.table.candidates(c).into_iter().find_map(|i| {
            let bytes = self.file(i)?;
            has_glyph(&bytes, 0, c).then_some((i, bytes))
        })
    }

    /// The CJK collection's face for `c` in `family` ([`Table::cjk_face`]) when `c` is the
    /// collection's to draw and that face has it: the face's name, its index, the file's bytes.
    pub(crate) fn cjk_for(&self, c: char, family: &egui::FontFamily) -> Option<(String, u32, Arc<Vec<u8>>)> {
        if !self.table.asks_cjk(c) {
            return None;
        }
        let (name, index) = self.table.cjk_face(family)?;
        let bytes = self.cjk_file()?;
        has_glyph(&bytes, index, c).then_some((name, index, bytes))
    }
}

/// The small file of Chinese and Japanese letters (scripts/first-letters.js), as an egui [`FontProvider`]
/// that is asked LAST: the collection draws better where it is there, and a computer's own letters cover
/// more. Shares the table and what was read with the [`BundledFonts`] it was made from.
pub(crate) struct FirstLetters {
    table: Arc<Table>,
    read: Arc<Read>,
}

impl FontProvider for FirstLetters {
    fn font_for(&self, request: &FallbackRequest<'_>) -> Option<FontInsert> {
        let c = request.cluster.chars().next()?;
        if c.is_ascii() || !self.table.asks_cjk(c) {
            return None;
        }
        let opens = |bytes: &[u8]| skrifa::FontRef::new(bytes).is_ok();
        let bytes = self.read.first.get_or_init(|| read_font(&self.table.cjk.first, "Chinese and Japanese, until the rest is here", opens)).clone()?;
        if !has_glyph(&bytes, 0, c) {
            return None;
        }
        let blob: egui::epaint::text::Blob = bytes;
        Some(FontInsert {
            name: format!("{NAME_PREFIX}Noto Sans CJK First"),
            data: FontData::from_blob(blob, 0),
            families: vec![InsertFontFamily { family: request.family.clone(), priority: FontPriority::Lowest }],
        })
    }
}

/// Read a font file whole, logging what it took (`[Fonts] read NotoSansThai-Regular.ttf (...)`);
/// `None`, logged, when it will not read or `opens` refuses it, and then what it would have
/// drawn (`for_what`) goes on to the computer's fonts.
fn read_font(path: &Path, for_what: &str, opens: impl FnOnce(&[u8]) -> bool) -> Option<Arc<Vec<u8>>> {
    let started = std::time::Instant::now();
    let name = path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned());
    match std::fs::read(path) {
        Ok(bytes) if opens(&bytes) => {
            log::info!("[Fonts] read {name} ({} KB, {:.1} ms) for {for_what}", bytes.len() / 1024, started.elapsed().as_secs_f64() * 1000.0);
            Some(Arc::new(bytes))
        }
        Ok(_) => {
            log::warn!("[Fonts] {} is not a font; {for_what} goes to the computer's fonts", path.display());
            None
        }
        Err(e) => {
            log::warn!("[Fonts] could not read {}: {e}; {for_what} goes to the computer's fonts", path.display());
            None
        }
    }
}

/// Does face `index` of the font in `bytes` (0 for a single font) map `c` to a glyph?
pub(crate) fn has_glyph(bytes: &[u8], index: u32, c: char) -> bool {
    use skrifa::MetadataProvider as _;
    skrifa::FontRef::from_index(bytes, index).is_ok_and(|font| font.charmap().map(c).is_some_and(|g| g != skrifa::GlyphId::NOTDEF))
}

impl FontProvider for BundledFonts {
    fn font_for(&self, request: &FallbackRequest<'_>) -> Option<FontInsert> {
        let c = request.cluster.chars().next()?;
        if c.is_ascii() {
            return None;
        }
        let (name, index, bytes) = match self.row_for(c) {
            Some((i, bytes)) => (self.table.rows[i].face_name(), 0, bytes),
            None => self.cjk_for(c, request.family)?,
        };
        let blob: egui::epaint::text::Blob = bytes;
        Some(FontInsert {
            name,
            data: FontData::from_blob(blob, index),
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
    /// files in data/fonts/noto/ and the CJK collection's face names: a file added, removed or
    /// updated without the table written again fails here (the script's own `--check`, run by node).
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
    /// to no row (the CJK collection's), a historic hentaigana to the row whose range claims it.
    #[test]
    fn bundled_scripts_route_characters_to_their_rows() {
        let provider = BundledFonts::new(&fonts_dir(), false);
        let file_of = |c: char| provider.row_for(c).map(|(i, _)| provider.table().rows[i].file.clone());
        assert_eq!(file_of('ب').as_deref(), Some("NotoNaskhArabicUI-Regular.ttf"));
        assert_eq!(file_of('ก').as_deref(), Some("NotoSansThai-Regular.ttf"));
        assert_eq!(file_of('א').as_deref(), Some("NotoSansHebrew-Regular.ttf"));
        let danda = file_of('\u{0964}').expect("the danda is drawn by a bundled file");
        assert!(danda.starts_with("NotoSans") || danda.starts_with("NotoSerif"), "{danda}");
        assert_eq!(file_of('日'), None, "a kanji is the CJK collection's to draw");
        assert_eq!(file_of('あ'), None, "a kana is the CJK collection's to draw");
        assert_eq!(file_of('、'), None, "Chinese and Japanese punctuation is the CJK collection's to draw");
        assert_eq!(file_of('\u{1B002}').as_deref(), Some("NotoSerifHentaigana-Regular.ttf"));
        assert_eq!(file_of('a'), None, "Latin is the main face's");
    }

    /// With reuse on, every context shares one table and one copy of each file read; with the
    /// Dev page's switch off, a provider reads its own.
    #[test]
    fn bundled_scripts_share_one_copy_with_reuse_on() {
        let (a, b) = (BundledFonts::new(&fonts_dir(), true), BundledFonts::new(&fonts_dir(), true));
        assert!(Arc::ptr_eq(&a.table, &b.table) && Arc::ptr_eq(&a.read, &b.read), "one table and one set of files");
        let fresh = BundledFonts::new(&fonts_dir(), false);
        assert!(!Arc::ptr_eq(&a.table, &fresh.table) && !Arc::ptr_eq(&a.read, &fresh.read), "the switch off reads afresh");
    }

    /// CHINESE, JAPANESE AND KOREAN FROM THE BUNDLE, EACH IN ITS LANGUAGE'S DESIGN (2026-12-13).
    /// One ideograph asked for in each language's family comes from that language's face of the
    /// collection, and the faces map ideographs to different glyphs (that is what a face is for:
    /// 直 differs between Japanese and simplified Chinese, 骨 between simplified and traditional,
    /// as the file's own character maps say); the
    /// monospace family gets the monospace design; kana, Hangul, Bopomofo, shared CJK punctuation
    /// and a full-width sign are drawn too; a Latin letter, a Thai one and a stray symbol outside
    /// the collection's blocks never touch it. Seen red before the collection existed: every one
    /// of these was `None` (the computer's fonts were the only way).
    #[test]
    fn bundled_cjk_draws_each_language_in_its_own_face() {
        use skrifa::MetadataProvider as _;
        let provider = BundledFonts::new(&fonts_dir(), false);
        let face_of = |c: char, family: egui::FontFamily| provider.cjk_for(c, &family).map(|(name, index, _)| (name, index));
        let named = |n: &str| egui::FontFamily::Name(n.into());
        let mut glyphs = Vec::new();
        for (family, face) in [("cjk-ja", "Noto Sans CJK JP"), ("cjk-zh-Hans", "Noto Sans CJK SC"), ("cjk-zh-Hant", "Noto Sans CJK TC"), ("cjk-ko", "Noto Sans CJK KR")] {
            let (name, index, bytes) = provider.cjk_for('直', &named(family)).unwrap_or_else(|| panic!("{family}: no face for 直"));
            assert_eq!(name, format!("{NAME_PREFIX}{face}"), "{family}");
            let font = skrifa::FontRef::from_index(&bytes, index).expect("the face opens");
            glyphs.push(['直', '骨'].map(|c| font.charmap().map(c).expect("the face maps it")));
        }
        assert_ne!(glyphs[0][0], glyphs[1][0], "Japanese and simplified Chinese draw 直 differently");
        assert_ne!(glyphs[1][1], glyphs[2][1], "simplified and traditional Chinese draw 骨 differently");
        let mono = face_of('直', egui::FontFamily::Monospace).expect("the monospace family has a face").0;
        assert!(mono.starts_with(&format!("{NAME_PREFIX}Noto Sans Mono CJK ")), "{mono}");
        for c in ['あ', 'カ', '한', 'ㄅ', '、', '「', '！', '\u{3099}', '㎡'] {
            assert!(face_of(c, egui::FontFamily::Proportional).is_some(), "{c:?} (U+{:04X}) is drawn by the collection", c as u32);
        }
        for c in ['a', 'ก', '\u{2603}'] {
            assert!(face_of(c, egui::FontFamily::Proportional).is_none(), "{c:?} is not the collection's to draw");
        }
    }

    /// WHICH FACE A LANGUAGE GETS: Chinese by its script or its region, Japanese and Korean by
    /// their first part, every other language the first face (simplified Chinese, the table's
    /// order). Hong Kong's face for Hong Kong and Macau, traditional for Taiwan.
    #[test]
    fn bundled_cjk_face_for_each_language() {
        let table = Table::load(&fonts_dir());
        let face = |language: &str| cjk_face_for_language(&table.cjk.faces, language).map(|f| f.name.clone()).unwrap_or_default();
        for (language, expected) in [
            ("zh", "SC"), ("zh-CN", "SC"), ("zh-SG", "SC"), ("zh-Hans", "SC"), ("zh_Hans_HK", "SC"),
            ("zh-TW", "TC"), ("zh-Hant", "TC"), ("zh-Hant-TW", "TC"),
            ("zh-HK", "HK"), ("zh-MO", "HK"), ("zh-Hant-HK", "HK"),
            ("ja", "JP"), ("ja-JP", "JP"), ("ko", "KR"), ("ko-KR", "KR"),
            ("en", "SC"), ("fr", "SC"), ("", "SC"),
        ] {
            assert_eq!(face(language), format!("Noto Sans CJK {expected}"), "{language:?}");
        }
        // A table without a Hong Kong face gives Hong Kong the traditional one.
        let without_hk: Vec<CjkFace> = table.cjk.faces.iter().filter(|f| f.language != "zh-HK").cloned().collect();
        assert_eq!(cjk_face_for_language(&without_hk, "zh-HK").map(|f| f.name.as_str()), Some("Noto Sans CJK TC"));
    }

    /// A MISSING COLLECTION IS NO CRASH. A table whose collection file is not there reads, the
    /// rows still answer, and a kanji goes on to the computer's fonts (asked once, logged once).
    #[test]
    fn bundled_cjk_missing_file_falls_through() {
        let mut table = Table::load(&fonts_dir());
        table.cjk.path = std::path::PathBuf::from("/definitely/not/NotoSansCJK-Regular.ttc");
        let provider = BundledFonts { table: Arc::new(table), read: Arc::default() };
        assert!(provider.cjk_for('日', &egui::FontFamily::Proportional).is_none());
        assert!(provider.row_for('ก').is_some(), "the rows still answer");
    }

    /// LETTERS THAT COME WHILE THE APP RUNS ARE DRAWN WITHOUT A RESTART (a small first download leaves the
    /// collection for later): missing, a kanji goes to the computer's fonts; once the file is there and the
    /// folder is looked at again, the bundle draws it. Without `look_again` the shared copy keeps "missing".
    #[test]
    fn bundled_cjk_that_arrives_later_is_drawn() {
        let dir = humanity_core::test_temp::dir("fonts_that_arrive");
        let (from, to) = (fonts_dir(), dir.path().to_path_buf());
        std::fs::copy(from.join("scripts.json"), to.join("scripts.json")).unwrap();
        let draws = || BundledFonts::new(&to, true).cjk_for('日', &egui::FontFamily::Proportional).is_some();
        assert!(!draws(), "the file is not there yet");
        let file = "noto-cjk/NotoSansCJK-Regular.ttc";
        std::fs::create_dir_all(to.join("noto-cjk")).unwrap();
        std::fs::copy(from.join(file), to.join(file)).unwrap();
        assert!(!draws(), "the shared copy is kept until somebody looks again");
        look_again(&to);
        assert!(draws(), "the file came and is not used");
    }

    /// A broken table is an empty one, never a panic: the app still starts.
    #[test]
    fn bundled_scripts_missing_table_is_empty() {
        let table = Table::load(Path::new("/definitely/not/a/fonts/dir"));
        assert!(table.rows.is_empty());
        assert!(table.candidates('ب').is_empty());
    }
}
