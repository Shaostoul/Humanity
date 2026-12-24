//! The ready-made looks of the Theme page: a button each, for the icons, the words, the lines and the game's
//! screen. They are files anyone can add to (`data/gui/looks/`), read by the desktop app and the website alike; saving one
//! puts it on the page at once (engine/hot_reload_gates.rs).

use std::any::Any;
use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use humanity_core::i18n::t_dyn;
use humanity_core::reuse;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{Map, Value};

/// The folder of the files, under data/.
pub const FOLDER: &str = "gui/looks";

/// A part of the theme that comes with ready-made looks. Its plain look is its `Default`.
pub trait ReadyMade: Default + Clone + PartialEq + Serialize + DeserializeOwned + Send + Sync + 'static {
    /// The file's name in [`FOLDER`], and the page's part its words are under (`theme_page.<kind>.looks`).
    const KIND: &'static str;

    /// The look with every number in its range, whatever the file says.
    fn sane(&self) -> Self;
}

/// `v` held in `range`; one that is no number is `plain`. A look's file may be written by hand, and a
/// border of 5,000 would take the screen.
pub(super) fn within(v: f32, range: RangeInclusive<f32>, plain: f32) -> f32 {
    if v.is_finite() {
        v.clamp(*range.start(), *range.end())
    } else {
        plain
    }
}

/// The colour with each part in its range.
pub(super) fn color_within(c: super::C, plain: super::C) -> super::C {
    let part = |v: f32, e: f32| within(v, 0.0..=1.0, e);
    (part(c.0, plain.0), part(c.1, plain.1), part(c.2, plain.2), part(c.3, plain.3))
}

/// A colour as the files write it: "#rrggbb", and "#rrggbbaa" for one that is seen through.
pub(super) fn color_of(text: &str) -> Option<super::C> {
    let hex = text.strip_prefix('#').filter(|h| matches!(h.len(), 6 | 8) && h.chars().all(|c| c.is_ascii_hexdigit()))?;
    let read = u32::from_str_radix(hex, 16).ok()?;
    let [red, green, blue, solid] = if hex.len() == 8 { read } else { (read << 8) | 255 }.to_be_bytes().map(|part| f32::from(part) / 255.0);
    Some((red, green, blue, solid))
}

/// The same, written: the colour as the theme draws it (`Theme::c32`).
pub(super) fn hex_of(c: super::C) -> String {
    let byte = |v: f32| (v * 255.0).round() as u8;
    let solid = format!("#{:02x}{:02x}{:02x}", byte(c.0), byte(c.1), byte(c.2));
    if byte(c.3) == 255 { solid } else { format!("{solid}{:02x}", byte(c.3)) }
}

/// `look` with a ready-made one's values over it: each by its name, a colour as "#rrggbb". Err names what
/// does not read.
pub fn with<L: ReadyMade>(look: &L, values: &Map<String, Value>) -> Result<L, String> {
    let Ok(Value::Object(mut mine)) = serde_json::to_value(look) else { return Err("the look is no set of values".into()) };
    for (name, value) in values {
        let Some(old) = mine.get_mut(name) else { return Err(format!("{name:?} is no value of this look")) };
        *old = match value {
            // A colour is the one kind of value kept as a list of numbers.
            Value::String(text) if old.is_array() => {
                let color = color_of(text).ok_or_else(|| format!("{name}: {text:?} is no colour like \"#rrggbb\""))?;
                serde_json::json!([color.0, color.1, color.2, color.3])
            }
            other => other.clone(),
        };
    }
    serde_json::from_value::<L>(Value::Object(mine)).map(|l| l.sane()).map_err(|e| e.to_string())
}

/// The looks of a file by id, each the plain one with its values over it.
pub fn parse<L: ReadyMade>(bytes: &[u8]) -> Result<Vec<(String, L)>, String> {
    #[derive(serde::Deserialize)]
    struct File {
        looks: Vec<Named>,
    }
    #[derive(serde::Deserialize)]
    struct Named {
        id: String,
        #[serde(flatten)]
        values: Map<String, Value>,
    }
    let file: File = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    file.looks
        .into_iter()
        .map(|l| match with(&L::default(), &l.values) {
            Ok(look) => Ok((l.id, look)),
            Err(why) => Err(format!("the look {:?}: {why}", l.id)),
        })
        .collect()
}

/// How many times the folder changed this run.
static VERSION: AtomicU64 = AtomicU64::new(0);

/// A file in the folder was saved: read it again.
pub fn changed() {
    VERSION.fetch_add(1, Ordering::Relaxed);
}

/// The version what is read of the folder is tagged with.
pub fn version() -> u64 {
    VERSION.load(Ordering::Relaxed)
}

/// What was read of each file, and the folder's version and the language it was read at (the names are the
/// language's words).
type Kept = BTreeMap<&'static str, ((u64, &'static str), Arc<dyn Any + Send + Sync>)>;

// reuse: site: what each file of the folder holds, tagged with the folder's version and the language; with
// the switch off the file is read each time.
static KEPT: Mutex<Kept> = Mutex::new(BTreeMap::new());

/// What `read` makes of the file named `key`, kept until the folder changes.
pub(super) fn kept<T: Send + Sync + 'static>(key: &'static str, read: impl FnOnce() -> T) -> Arc<T> {
    let version = (version(), humanity_core::i18n::language());
    if let Some((of, held)) = KEPT.lock().unwrap_or_else(|e| e.into_inner()).get(key) {
        if reuse::keeps(Some(of), &version, reuse::enabled()) {
            if let Ok(held) = held.clone().downcast::<T>() {
                return held;
            }
        }
    }
    // Read without the lock: a file may ask for another of the folder's.
    let made = Arc::new(read());
    KEPT.lock().unwrap_or_else(|e| e.into_inner()).insert(key, (version, made.clone()));
    made
}

/// How small and how large the theme's number `name` may be (`ranges.json`): its slider's two ends on the
/// Theme page, and what someone else's theme is held to. None: `name` is no number of a look.
pub fn range(name: &str) -> Option<RangeInclusive<f32>> {
    #[derive(serde::Deserialize)]
    struct File {
        ranges: BTreeMap<String, (f32, f32)>,
    }
    let read = |bytes: &[u8]| serde_json::from_slice::<File>(bytes).map(|f| f.ranges).map_err(|e| e.to_string());
    let ranges = kept("ranges", || humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), &format!("{FOLDER}/ranges.json"), read).unwrap_or_default());
    ranges.get(name).filter(|(least, most)| least < most).map(|(least, most)| *least..=*most)
}

/// The ready-made accents (`accents.json`), each with its name, in the file's order.
pub fn accents() -> Arc<Vec<(String, super::C)>> {
    #[derive(serde::Deserialize)]
    struct File {
        accents: Vec<Named>,
    }
    #[derive(serde::Deserialize)]
    struct Named {
        id: String,
        color: String,
    }
    let read = |bytes: &[u8]| serde_json::from_slice::<File>(bytes).map(|f| f.accents).map_err(|e| e.to_string());
    kept("accents", || {
        let all = humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), &format!("{FOLDER}/accents.json"), read).unwrap_or_default();
        all.iter().filter_map(|a| Some((words(&format!("theme_page.accents.names.{}", a.id), &a.id), color_of(&a.color)?))).collect()
    })
}

/// The words of a ready-made look: those kept under `key`, or its id while it has none.
pub(super) fn words(key: &str, id: &str) -> String {
    let words = t_dyn(key);
    if words == key { id.to_string() } else { words.to_string() }
}

/// The ready-made looks by the names shown, the plain one first and the rest A to Z.
pub fn all<L: ReadyMade>() -> Arc<Vec<(String, L)>> {
    kept(L::KIND, read_all::<L>)
}

fn read_all<L: ReadyMade>() -> Vec<(String, L)> {
    // A file that does not read is said in the log and on the screen by the loader; the plain look is left.
    let read = humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), &format!("{FOLDER}/{}.json", L::KIND), parse::<L>);
    let mut all: Vec<(String, L)> = read
        .unwrap_or_else(|_| vec![("plain".to_string(), L::default())])
        .into_iter()
        .map(|(id, look)| (words(&format!("theme_page.{}.looks.{id}", L::KIND), &id), look))
        .collect();
    let plain = L::default();
    all.sort_by_cached_key(|(name, look)| (*look != plain, name.to_lowercase()));
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::theme::{game_look::GameLook, icon_look::IconLook, line_look::LineLook, text_look::TextLook};

    fn file<L: ReadyMade>() -> Vec<(String, L)> {
        let path = format!("{}/data/{FOLDER}/{}.json", env!("HUMANITY_REPO_ROOT"), L::KIND);
        let looks = parse::<L>(&std::fs::read(&path).expect("the ready-made looks")).expect("they read");
        assert!(looks.iter().any(|(id, look)| id == "plain" && *look == L::default()), "{path}: the plain one is there");
        for (at, (id, look)) in looks.iter().enumerate() {
            let key = format!("theme_page.{}.looks.{id}", L::KIND);
            assert_ne!(t_dyn(&key), key, "{id} has its words");
            assert!(looks[..at].iter().all(|(_, other)| other != look), "{path}: {id} looks like none before it");
        }
        looks
    }

    /// EVERY READY-MADE LOOK READS, HAS ITS WORDS, AND IS NOT ANOTHER'S TWIN; the operator's two icons are
    /// among them, and a value misspelt or a colour that is none refuses the file with its name.
    #[test]
    fn the_ready_made_looks_read_and_his_two_are_there() {
        let icons = file::<IconLook>();
        file::<TextLook>();
        file::<LineLook>();
        file::<GameLook>();
        let of = |id: &str| icons.iter().find(|(i, _)| i == id).map(|(_, l)| l.clone()).unwrap_or_else(|| panic!("{id} is there"));
        let hard = of("hard_border");
        assert_eq!((hard.border, hard.border_fade, hard.border_color, hard.sharp, hard.one_color, hard.color), (3.0, 0.0, (0.0, 0.0, 0.0, 1.0), true, true, (1.0, 1.0, 1.0, 1.0)));
        let soft = of("soft_border");
        assert_eq!((soft.border, soft.border_fade), (9.0, 1.0));
        for (bad, why) in [
            (r##"{"looks":[{"id":"a","boarder":3}]}"##, "\"boarder\" is no value"),
            (r##"{"looks":[{"id":"a","color":"white"}]}"##, "\"white\" is no colour"),
        ] {
            let said = parse::<IconLook>(bad.as_bytes()).expect_err("refused");
            assert!(said.contains(why) && said.contains("\"a\""), "{said}");
        }
        for byte in 0..255u8 {
            let written = format!("#{byte:02x}{:02x}7f{byte:02x}", 255 - byte);
            assert_eq!(color_of(&written).map(hex_of), Some(written), "a colour is written as it was read");
        }
        assert_eq!(color_of("#ED8C24").map(hex_of).as_deref(), Some("#ed8c24"));
        assert!(["ed8c24", "#ed8c2", "#ed8c2g", "#+d8c24", "#éd8c2"].iter().all(|bad| color_of(bad).is_none()));
        let said = parse::<LineLook>(br##"{"looks":[{"id":"a","pattern":"zigzag"}]}"##).expect_err("refused");
        assert!(said.contains("zigzag"), "{said}");
    }
}
