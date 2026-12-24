//! The computer's own fonts, found through the operating system's font fallback (2026-12-07).
//!
//! The last layer: any character neither the configured faces nor the bundled Noto files have
//! (since 2026-12-13 the bundle draws Chinese, Japanese and Korean too, so what is left here is
//! the rarest Han characters, past the 65,535 glyphs one font can hold, and the writing systems no
//! Noto font draws yet, on a computer that has a font for them). fontique asks the
//! system's own fallback (DirectWrite on Windows, CoreText on macOS and iOS, fontconfig on Linux,
//! `fonts.xml` on Android) for an installed font by script AND language, so a Han character gets
//! a Japanese design for a Japanese reader and a Chinese one for a Chinese reader. This replaced
//! the per-OS lists of font paths (Yu Gothic, Microsoft YaHei, Malgun Gothic, Noto Sans CJK, Segoe
//! UI Emoji ...), which read about 48 MB of font files at every start on Windows whether or not a
//! CJK character ever appeared, and missed every machine whose fonts sat elsewhere.
//!
//! WHICH LANGUAGE. `super::family_language`: for the Proportional and Monospace families, the
//! interface language (read when the character is first asked for; a change in Settings installs
//! fresh providers, `super::language_changed`); for the named families `super::CJK_FAMILIES`
//! (`cjk-ja`, `cjk-zh-Hans`, `cjk-zh-Hant`, `cjk-ko`), that language: text known to be in one
//! language is laid out in its family (a chat message with kana in it is Japanese,
//! pages/chat/rows.rs), so it is drawn in that language's style whatever the interface's is.
//!
//! The lookup code follows egui_system_font_provider 0.38.0 (MIT OR Apache-2.0, by the egui
//! authors): its Han locale order and the zh-CN workaround, and its generic-family search for
//! characters of no script. Written here rather than used as a crate because that crate takes one
//! language per provider and enumerates the system's fonts again for each one; here one
//! enumeration, on a background thread, serves every family and every context.

use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;

use egui::{FallbackRequest, FontData, FontFamily, FontInsert, FontPriority, FontProvider, InsertFontFamily};
use fontique::{Collection, CollectionOptions, FallbackKey, FontStyle, FontWeight, FontWidth, GenericFamily, Language, QueryFamily, QueryFont, QueryStatus, Script, SourceCache, SourceCacheOptions};

/// The prefix of every face this provider installs (`system:Yu Gothic:0:0`).
pub(crate) const NAME_PREFIX: &str = "system:";

/// The enumerated system fonts.
struct Enumerated {
    collection: Collection,
    /// reuse: site: fontique's open font files, part of the enumeration and shared or not with it
    /// (`SystemFonts::new`): with the Dev page's "Turn off all reuse" each provider opens its own.
    source_cache: SourceCache,
}

/// The enumeration, running on its thread or done.
enum State {
    Running(JoinHandle<Enumerated>),
    Done(Option<Enumerated>),
}

/// The computer's fonts as an egui [`FontProvider`].
pub(crate) struct SystemFonts {
    state: Arc<Mutex<State>>,
}

impl SystemFonts {
    /// Start enumerating the system's fonts on a background thread (a few hundred milliseconds on
    /// some machines), so startup never waits for it; a character that needs a system font before
    /// it is done waits for it then.
    ///
    /// reuse: site: with reuse on, one enumeration serves every egui context for the run (the
    /// fonts installed on the machine are read once, the first time a provider is made); with the
    /// Dev page's "Turn off all reuse" each provider enumerates afresh, so a font installed while
    /// the app runs is found by the next context made.
    pub(crate) fn new(reuse: bool) -> Self {
        if !reuse {
            return Self { state: Arc::new(Mutex::new(start())) };
        }
        // reuse: site: the one shared enumeration (see `new`).
        static SHARED: OnceLock<Arc<Mutex<State>>> = OnceLock::new();
        Self { state: SHARED.get_or_init(|| Arc::new(Mutex::new(start()))).clone() }
    }

    /// The fonts installed on this computer, by name, A to Z.
    pub(crate) fn names(&self) -> Vec<String> {
        self.with_fonts(|fonts| {
            // A name that starts with a dot is the system's own; one with @ is a font on its side.
            let mut names: Vec<String> = fonts.collection.family_names().filter(|n| !n.starts_with(['.', '@'])).map(str::to_owned).collect();
            names.sort_by_cached_key(|n| n.to_lowercase());
            names.dedup();
            Some(names)
        })
        .unwrap_or_default()
    }

    /// The weights the font called `name` comes in, lightest first (100 to 900). Empty: there is none here.
    pub(crate) fn weights(&self, name: &str) -> Vec<f32> {
        self.with_fonts(|fonts| {
            let family = fonts.collection.family_by_name(name)?;
            let mut all: Vec<f32> = Vec::new();
            for font in family.fonts().iter().filter(|f| f.style() == FontStyle::Normal) {
                match weight_axis(font) {
                    Some(axis) => all.extend((1..=9).map(|w| w as f32 * 100.0).filter(|w| (axis.min..=axis.max).contains(w))),
                    None => all.push(font.weight().value()),
                }
            }
            all.sort_by(f32::total_cmp);
            all.dedup();
            Some(all)
        })
        .unwrap_or_default()
    }

    /// The upright face of the font called `name` nearest `weight`, ready to draw with. None when it is not
    /// installed here, or draws pictures where the letters are (Wingdings), which nobody could read.
    pub(crate) fn face(&self, name: &str, weight: f32) -> Option<FontData> {
        use skrifa::MetadataProvider as _;
        self.with_fonts(|fonts| {
            let family = fonts.collection.family_by_name(name)?;
            let font = family.match_font(FontWidth::NORMAL, FontStyle::Normal, FontWeight::new(weight), false)?;
            let blob = font.load(Some(&mut fonts.source_cache))?;
            if skrifa::FontRef::from_index(blob.as_ref(), font.index()).ok()?.charmap().is_symbol() {
                log::warn!("[Fonts] {name:?} draws pictures, not letters: the words keep the app's own font");
                return None;
            }
            let mut tweak = egui::FontTweak::default();
            if let Some(axis) = weight_axis(font) {
                tweak.coords.push(b"wght", weight.clamp(axis.min, axis.max));
            }
            let index = font.index();
            let (bytes, _id) = blob.into_raw_parts();
            Some(FontData::from_blob(bytes, index).tweak(tweak))
        })
    }

    /// Run `f` with the enumerated fonts, waiting for the enumeration if it is still running.
    /// `None` when it failed (its thread panicked): logged once, and nothing is found.
    fn with_fonts<R>(&self, f: impl FnOnce(&mut Enumerated) -> Option<R>) -> Option<R> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let State::Running(_) = &*state {
            let State::Running(handle) = std::mem::replace(&mut *state, State::Done(None)) else { unreachable!() };
            let waited = std::time::Instant::now();
            let joined = handle.join().ok();
            if joined.is_none() {
                log::warn!("[Fonts] reading the system's font list failed; characters only the system's fonts have will draw as boxes");
            }
            log::info!("[Fonts] waited {:.1} ms for the system's font list", waited.elapsed().as_secs_f64() * 1000.0);
            *state = State::Done(joined);
        }
        match &mut *state {
            State::Done(Some(fonts)) => f(fonts),
            _ => None,
        }
    }
}

/// Where a font that holds every weight in one file keeps them.
fn weight_axis(font: &fontique::FontInfo) -> Option<&fontique::AxisInfo> {
    font.axes().iter().find(|a| a.tag.to_be_bytes() == *b"wght")
}

fn start() -> State {
    let spawned = std::thread::Builder::new().name("hos-system-fonts".to_owned()).spawn(|| {
        let started = std::time::Instant::now();
        let collection = Collection::new(CollectionOptions { shared: false, system_fonts: true });
        log::info!("[Fonts] listed the system's fonts in {:.1} ms (a background thread)", started.elapsed().as_secs_f64() * 1000.0);
        Enumerated { collection, source_cache: SourceCache::new(SourceCacheOptions::default()) }
    });
    match spawned {
        Ok(handle) => State::Running(handle),
        Err(e) => {
            log::warn!("[Fonts] could not start the thread that lists the system's fonts: {e}");
            State::Done(None)
        }
    }
}

/// The language a family asks the system for (`super::family_language`), as fontique takes it.
fn language_for(family: &FontFamily) -> Option<Language> {
    Language::parse(super::family_language(family)).ok()
}

impl FontProvider for SystemFonts {
    fn font_for(&self, request: &FallbackRequest<'_>) -> Option<FontInsert> {
        let c = request.cluster.chars().next()?;
        let generic = match request.family {
            FontFamily::Monospace => GenericFamily::Monospace,
            _ => GenericFamily::SansSerif,
        };
        let language = language_for(request.family);
        let (font, family_name) = self.with_fonts(|fonts| {
            let Enumerated { collection, source_cache } = fonts;
            let font = match script_of(c) {
                Some(script) => find_font_for_script(collection, source_cache, generic, script, language.as_ref(), c),
                None => {
                    // Punctuation, symbols and emoji belong to no script, so the system has no
                    // fallback list for them: the generic families are asked instead.
                    let mut query = collection.query(source_cache);
                    query.set_families(
                        [generic, GenericFamily::SystemUi, GenericFamily::Emoji, GenericFamily::Math, GenericFamily::Serif, GenericFamily::Monospace]
                            .map(QueryFamily::Generic),
                    );
                    let found = find_font(&mut query, c);
                    drop(query);
                    // Full-width forms (＂：｜) and CJK punctuation (、。「」) belong to no script
                    // either, and only the CJK fonts have them.
                    found.or_else(|| find_font_for_script(collection, source_cache, generic, HAN, language.as_ref(), c))
                }
            }?;
            let name = collection.family_name(font.family.0).unwrap_or("unknown").to_owned();
            Some((font, name))
        })?;
        let name = format!("{NAME_PREFIX}{family_name}:{}:{}", font.family.1, font.index);
        log::info!("[Fonts] the system's {name:?} draws {c:?} (U+{:04X}) in {:?}", c as u32, request.family);
        let (blob, _id) = font.blob.into_raw_parts();
        Some(FontInsert {
            name,
            data: FontData::from_blob(blob, font.index),
            families: vec![InsertFontFamily { family: request.family.clone(), priority: FontPriority::Lowest }],
        })
    }
}

/// The first font of `generic` or of the system's fallback list for `script` that draws `c`.
///
/// The fallback for Han is a font per language, and one language's font lacks characters another
/// has (a Japanese font lacks many simplified Chinese forms), so when the preferred language's font
/// lacks `c` the other Han languages are tried in turn.
fn find_font_for_script(
    collection: &mut Collection,
    source_cache: &mut SourceCache,
    generic: GenericFamily,
    script: Script,
    language: Option<&Language>,
    c: char,
) -> Option<QueryFont> {
    let others: &[Language] = if script == HAN { &HAN_LANGUAGES } else { &[] };
    std::iter::once(language).chain(others.iter().map(Some)).find_map(|language| {
        let mut query = collection.query(source_cache);
        query.set_families([QueryFamily::Generic(generic)]);
        query.set_fallbacks(fallback_key(script, language));
        find_font(&mut query, c)
    })
}

/// The first font of the query that draws `c`.
fn find_font(query: &mut fontique::Query<'_>, c: char) -> Option<QueryFont> {
    let mut found = None;
    query.matches_with(|font| {
        if can_draw(font, c) {
            found = Some(font.clone());
            QueryStatus::Stop
        } else {
            QueryStatus::Continue
        }
    });
    found
}

const HAN: Script = Script::from_bytes(*b"Hani");

/// The Han languages, simplified Chinese first. Simplified Chinese is asked as `zh-SG`, not
/// `zh-CN`: fontique treats `zh-CN` as Han's default, whose font is whatever the first Han lookup
/// with no language returned, often the Japanese one (egui_system_font_provider's finding).
static HAN_LANGUAGES: std::sync::LazyLock<Vec<Language>> =
    std::sync::LazyLock::new(|| ["zh-SG", "zh-TW", "ja", "ko"].iter().filter_map(|l| Language::parse(l).ok()).collect());

fn fallback_key(script: Script, language: Option<&Language>) -> FallbackKey {
    let language = match language {
        Some(l) if script == HAN && is_simplified_chinese(l) => HAN_LANGUAGES.first(),
        l => l,
    };
    FallbackKey::new(script, language)
}

/// `zh`, `zh-CN`, `zh-Hans`, `zh-SG`: simplified Chinese, the way fontique decides it.
fn is_simplified_chinese(language: &Language) -> bool {
    language.language() == "zh" && language.script() != Some("Hant") && !matches!(language.region(), Some("HK" | "TW" | "MO"))
}

/// A character's script for the system's fallback, or `None` for one shared between scripts.
fn script_of(c: char) -> Option<Script> {
    use unicode_script::UnicodeScript as _;
    match c.script() {
        unicode_script::Script::Common | unicode_script::Script::Inherited | unicode_script::Script::Unknown => None,
        script => Script::parse(script.short_name()).ok(),
    }
}

/// Does the font have an OUTLINE for `c`? epaint draws outlines (colour glyphs only with its
/// `color_fonts` feature, which the app leaves off: the emoji pack draws emoji as pictures), so a
/// font with only a bitmap or colour layer for `c` would draw nothing, not even a box: it is passed
/// over, and the next font or a box says plainly that nothing here has the character.
fn can_draw(font: &QueryFont, c: char) -> bool {
    use skrifa::MetadataProvider as _;
    let Some(glyph) = font.charmap().and_then(|charmap| charmap.map(c)) else {
        return false;
    };
    let glyph = skrifa::GlyphId::new(glyph);
    glyph != skrifa::GlyphId::NOTDEF
        && skrifa::FontRef::from_index(font.blob.as_ref(), font.index).is_ok_and(|f| f.outline_glyphs().get(glyph).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_fonts_scripts() {
        assert_eq!(script_of('a'), Some(Script::from_bytes(*b"Latn")));
        assert_eq!(script_of('日'), Some(HAN));
        assert_eq!(script_of('1'), None);
        assert_eq!(script_of('、'), None, "CJK punctuation belongs to no script");
        assert_eq!(script_of('ｱ'), Some(Script::from_bytes(*b"Kana")));
    }

    #[test]
    fn system_fonts_simplified_chinese_languages() {
        let simplified = |l: &str| is_simplified_chinese(&Language::parse(l).unwrap());
        for l in ["zh", "zh-CN", "zh-Hans", "zh-SG"] {
            assert!(simplified(l), "{l}");
        }
        for l in ["zh-TW", "zh-HK", "zh-Hant", "ja", "ko", "en"] {
            assert!(!simplified(l), "{l}");
        }
    }

    #[test]
    fn system_fonts_family_languages() {
        let lang = |f: FontFamily| language_for(&f).map(|l| l.language().to_owned());
        assert_eq!(lang(FontFamily::Name("cjk-ja".into())).as_deref(), Some("ja"));
        assert_eq!(lang(FontFamily::Name("cjk-ko".into())).as_deref(), Some("ko"));
        assert_eq!(lang(FontFamily::Proportional).as_deref(), Some(humanity_core::i18n::language()));
    }

    /// With reuse on, one list of the system's fonts serves every context; with the switch off a
    /// provider lists them afresh.
    #[test]
    fn system_fonts_one_list_with_reuse_on() {
        let (a, b) = (SystemFonts::new(true), SystemFonts::new(true));
        assert!(Arc::ptr_eq(&a.state, &b.state), "one list");
        assert!(!Arc::ptr_eq(&a.state, &SystemFonts::new(false).state), "the switch off lists afresh");
    }

    /// THIS PC'S FONTS DRAW CHINESE, JAPANESE AND KOREAN, EACH IN ITS OWN DESIGN (Windows only:
    /// the fonts are the machine's own). A shared ideograph asked for in the Japanese family comes
    /// from a different font than in the simplified Chinese one, which is the point of asking by
    /// language. (The bundle answers these first since 2026-12-13; this layer still has to find
    /// the right design for the rare Han characters the bundle lacks.)
    #[cfg(target_os = "windows")]
    #[test]
    fn system_fonts_draw_cjk_by_language_on_this_windows_pc() {
        let provider = SystemFonts::new(true);
        let name = |family: &str, c: char| {
            let cluster = c.to_string();
            let family = FontFamily::Name(family.into());
            provider.font_for(&FallbackRequest { cluster: &cluster, family: &family }).map(|f| f.name)
        };
        for (family, c) in [("cjk-ja", 'あ'), ("cjk-ko", '한'), ("cjk-zh-Hans", '简'), ("cjk-zh-Hant", '說'), ("cjk-ja", '、')] {
            let found = name(family, c);
            assert!(found.as_deref().is_some_and(|n| n.starts_with(NAME_PREFIX)), "{family} {c:?}: {found:?}");
        }
        let (ja, zh) = (name("cjk-ja", '直'), name("cjk-zh-Hans", '直'));
        assert!(ja.is_some() && zh.is_some() && ja != zh, "one ideograph, two designs: {ja:?} and {zh:?}");
    }
}
