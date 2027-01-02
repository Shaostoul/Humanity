//! The fonts' tests: the configured chains, the bundled writing systems (Chinese, Japanese and
//! Korean included), the computer's fonts on this PC, and right-to-left order
//! (docs/design/typography.md, "Every writing system").

use std::sync::Arc;

use super::*;

/// A context with the configured faces and only the providers given, a box a panic.
fn context_with(providers: Vec<Arc<dyn egui::FontProvider>>) -> egui::Context {
    let ctx = crate::gui::headless::context();
    ctx.set_fonts(build_font_definitions());
    ctx.set_font_providers(providers);
    ctx.set_missing_glyph_policy(egui::MissingGlyphPolicy::Panic);
    let _ = ctx.run_pass(egui::RawInput::default(), |_| {});
    ctx
}

fn repo_fonts_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("fonts")
}

/// The configured faces and the bundle, without the computer's fonts: what every machine has.
fn bundled_only() -> egui::Context {
    context_with(vec![Arc::new(BundledFonts::new(&repo_fonts_dir(), true))])
}

fn galley(ctx: &egui::Context, text: &str) -> Arc<egui::Galley> {
    ctx.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), egui::FontId::proportional(14.0), egui::Color32::WHITE))
}

/// The x of the first glyph drawing `c`.
fn x_of(g: &egui::Galley, c: char) -> f32 {
    g.rows[0].row.glyphs.iter().find(|glyph| glyph.chr == c).map(|glyph| glyph.pos.x).unwrap_or_else(|| panic!("no glyph for {c:?}"))
}

/// The arrow fix is the one fallback that must work on every machine,
/// because it depends on no system font at all. This asserts on the REAL
/// definitions `install_font_fallbacks` installs, and pins the ORDER as
/// well as the presence: Hack must come after Ubuntu-Light, or it would
/// become the proportional face people read.
///
/// Proven red before being trusted: deleting the insert in
/// `build_font_definitions` fails this on the `[1] == "Hack"` assert, and
/// changing the index to 0 fails it on the `[0] == "Ubuntu-Light"` assert.
#[test]
fn hack_backfills_proportional_after_ubuntu() {
    let fonts = build_font_definitions();
    let proportional = fonts.families.get(&FontFamily::Proportional).expect("proportional family exists");
    let idx = |name: &str| proportional.iter().position(|f| f == name).unwrap_or_else(|| panic!("{name} missing from the Proportional chain"));
    assert_eq!(proportional[0], "NotoSans", "Noto Sans must be the face people read");
    assert!(idx("Ubuntu-Light") > idx("NotoSans"), "Ubuntu-Light is a coverage backfill (it carries U+221E), not the primary face");
    assert!(idx("Hack") > idx("Ubuntu-Light"), "Hack must sit behind BOTH text faces, or a monospace glyph would win for a codepoint a text face already has");
    assert!(idx("Hack") < idx("NotoEmoji-Regular"), "Hack must come before the emoji faces so arrows and box drawing resolve from it rather than tofuing");
}

/// The default epaint chain is the premise the fix rests on. If epaint
/// ever ships arrows in Ubuntu-Light or adds Hack to Proportional itself,
/// this fallback becomes redundant and should be removed rather than left
/// to rot.
#[test]
fn epaint_default_still_lacks_hack_in_proportional() {
    let stock = egui::FontDefinitions::default();
    let proportional = stock.families.get(&FontFamily::Proportional).unwrap();
    assert_eq!(proportional.first().map(String::as_str), Some("Ubuntu-Light"), "epaint's default proportional face changed; revisit the insert index");
    assert!(!proportional.iter().any(|f| f == "Hack"), "epaint now ships Hack in Proportional; this fallback is redundant, delete it");
}

/// Every family is a non-empty chain of registered faces, the CJK language families copies of
/// Proportional (so only the Han design differs), and no configured face is a system file: the
/// computer's fonts come only through the provider.
#[test]
fn definitions_are_built_and_every_cjk_family_copies_proportional() {
    let fonts = build_font_definitions();
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        let chain = fonts.families.get(&family).expect("family exists");
        assert!(!chain.is_empty(), "{family:?} chain is empty");
        for name in chain {
            assert!(fonts.font_data.contains_key(name), "{family:?} names {name} but no font data was registered for it");
        }
    }
    let proportional = &fonts.families[&FontFamily::Proportional];
    for (name, _) in CJK_FAMILIES {
        assert_eq!(&fonts.families[&FontFamily::Name(name.into())], proportional, "{name} is a copy of Proportional");
    }
    assert!(fonts.font_data.keys().all(|name| !name.starts_with(system::NAME_PREFIX)), "no system file among the configured faces");
}

/// OpenMoji Black only fills gaps: in both chains it comes after every face egui bundles (so
/// every glyph drawn before it arrived is drawn the same) and last of the configured faces (so a
/// provider's font never wins over it, and the phone and the desktop draw the same glyph for a
/// gap).
#[test]
fn openmoji_black_comes_after_eguis_faces_and_last() {
    let fonts = build_font_definitions();
    let stock = egui::FontDefinitions::default();
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        let chain = &fonts.families[&family];
        let at = chain.iter().position(|f| f == "OpenMojiBlack").unwrap_or_else(|| panic!("{family:?} has no OpenMoji Black"));
        for face in &stock.families[&family] {
            let i = chain.iter().position(|f| f == face).unwrap_or_else(|| panic!("{family:?} lost egui's {face}"));
            assert!(i < at, "{family:?}: egui's {face} must come before OpenMoji Black");
        }
        assert_eq!(at, chain.len() - 1, "{family:?}: OpenMoji Black is the last configured face");
    }
}

/// EVERY CONTEXT SHARES ONE COPY (stutter survey 2, 2026-10-31). With reuse on, two contexts'
/// definitions are the same bytes, and they are the very faces and chains a context built afresh
/// gets (the Dev page's switch off).
#[test]
fn every_context_borrows_one_copy_of_the_font_files() {
    let (a, b) = (font_definitions(true), font_definitions(true));
    for (name, data) in &a.font_data {
        assert_eq!(data.bytes().as_ptr(), b.font_data[name].bytes().as_ptr(), "{name}: two contexts read one copy of its bytes");
    }
    let fresh = font_definitions(false);
    assert_eq!(fresh.families, a.families, "the same fallback chains");
    assert_eq!(fresh.font_data.keys().collect::<Vec<_>>(), a.font_data.keys().collect::<Vec<_>>(), "the same fonts");
}

/// EVERY EMOJI HAS A GLYPH IN THE FONTS THE APP SHIPS (2026-12-05). Android's own emoji font is
/// colour bitmaps egui cannot read, so on a phone the system fonts add nothing, and an emoji the
/// bundled faces lack draws as an empty box wherever it is not a picture. So every character that
/// starts one of the pack's pictures must have a glyph in both chains without the computer's
/// fonts. A real egui `Fonts`, not a reading of the cmaps, so the check is what egui resolves.
///
/// Seen red 2026-12-05 before OpenMoji Black was installed: "Proportional: 896 of the pack's
/// 1872 first characters have no glyph in the bundled fonts".
#[test]
fn bundled_fonts_draw_every_emoji_the_pack_has() {
    let ctx = bundled_only();
    let dir = concat!(env!("HUMANITY_REPO_ROOT"), "/assets/emoji/openmoji");
    let mut firsts: Vec<char> = std::fs::read_dir(dir)
        .expect("the pack's pictures are in the repo")
        .filter_map(|entry| {
            let name = entry.ok()?.file_name().into_string().ok()?;
            let first = name.strip_suffix(".svg")?.split('-').next()?.to_owned();
            char::from_u32(u32::from_str_radix(&first, 16).ok()?)
        })
        .collect();
    firsts.sort_unstable();
    firsts.dedup();
    assert!(firsts.len() > 1_000, "the pack's names were read ({} first characters)", firsts.len());
    for font_id in [egui::FontId::proportional(14.0), egui::FontId::monospace(14.0)] {
        let missing: Vec<String> =
            ctx.fonts_mut(|f| firsts.iter().filter(|c| !f.has_glyph(&font_id, **c)).map(|c| format!("U+{:04X}", *c as u32)).collect());
        assert!(missing.is_empty(), "{:?}: {} of the pack's {} first characters have no glyph in the bundled fonts, e.g. {:?}", font_id.family, missing.len(), firsts.len(), &missing[..missing.len().min(12)]);
    }
}

/// EVERY WRITING SYSTEM THE BUNDLE CARRIES DRAWS, WITH NO BOX, ON ANY MACHINE (2026-12-07).
/// Every character of every script a fallback row is asked for, from that row's own file, is laid
/// out in a context with the configured faces and the bundle only (no computer fonts), in both
/// families, with a box a panic. What this proves is the ROUTING: that `bundled.rs` sends each
/// character to a row whose file has it (the files having the characters is the table's own
/// claim; the routing is the code's).
#[test]
fn every_bundled_writing_system_draws_without_a_box() {
    use skrifa::MetadataProvider as _;
    use unicode_script::UnicodeScript as _;
    let provider = BundledFonts::new(&repo_fonts_dir(), true);
    let ctx = bundled_only();
    let table = provider.table();
    let mut scripts_checked = std::collections::BTreeSet::new();
    let mut chars_checked = 0usize;
    for row in table.rows.iter().filter(|r| r.fallback) {
        let bytes = std::fs::read(table.folder.join(&row.file)).expect("a listed file reads");
        let font = skrifa::FontRef::new(&bytes).expect("a font");
        let text: String = font
            .charmap()
            .mappings()
            .filter_map(|(cp, _)| char::from_u32(cp))
            .filter(|c| row.scripts.iter().any(|s| s == c.script().short_name()) && !table.candidates(*c).is_empty())
            .collect();
        if text.is_empty() {
            continue;
        }
        chars_checked += text.chars().count();
        scripts_checked.extend(row.scripts.iter().cloned());
        for family in [egui::FontId::proportional(14.0), egui::FontId::monospace(14.0)] {
            // Laid out: a character nothing draws panics here, naming it.
            let _ = ctx.fonts_mut(|f| f.layout_no_wrap(text.clone(), family.clone(), egui::Color32::WHITE));
        }
    }
    assert!(scripts_checked.len() > 150, "most of the table's scripts were checked ({})", scripts_checked.len());
    assert!(chars_checked > 30_000, "the scripts' characters were laid out ({chars_checked})");
}

/// A line of words in each living writing system (data/fonts/samples.json, each language's name
/// for itself), laid out with no box by the app's own fonts alone, on any machine: Chinese,
/// Japanese and Korean too since 2026-12-13 (before, those five lines were laid out on Windows
/// only, with the computer's fonts).
#[test]
fn every_sample_line_draws_without_a_box() {
    #[derive(serde::Deserialize)]
    struct Samples {
        samples: Vec<Sample>,
    }
    #[derive(serde::Deserialize)]
    struct Sample {
        script: String,
        text: String,
    }
    let path = repo_fonts_dir().join("samples.json");
    let samples: Samples = serde_json::from_str(&std::fs::read_to_string(&path).expect("samples.json reads")).expect("samples.json parses");
    assert!(samples.samples.len() >= 40, "the samples were read ({})", samples.samples.len());
    let ctx = bundled_only();
    for sample in &samples.samples {
        let g = galley(&ctx, &sample.text);
        assert_eq!(g.rows.iter().map(|r| r.row.glyphs.len()).sum::<usize>(), sample.text.chars().count(), "{}: one glyph per character", sample.script);
    }
}

/// EVERY CHINESE, JAPANESE AND KOREAN CHARACTER THE COLLECTION HAS DRAWS WITH NO COMPUTER FONT
/// (2026-12-13): every code point its first face maps that it is asked for (over 40,000), in the
/// Proportional family, the monospace one and each language's family, with the bundle alone. Seen
/// red before the collection was bundled: the first kanji asked for had no face.
#[test]
fn every_cjk_character_draws_from_the_bundle() {
    use skrifa::MetadataProvider as _;
    let provider = BundledFonts::new(&repo_fonts_dir(), true);
    let table = provider.table();
    let bytes = std::fs::read(&table.cjk.path).expect("the CJK collection reads");
    let font = skrifa::FontRef::from_index(&bytes, table.cjk.faces[0].face).expect("its first face opens");
    let chars: Vec<char> = font
        .charmap()
        .mappings()
        .filter_map(|(cp, _)| char::from_u32(cp))
        .filter(|c| !c.is_ascii() && !c.is_whitespace() && table.asks_cjk(*c) && provider.row_for(*c).is_none())
        .collect();
    assert!(chars.len() > 40_000, "the collection's characters were read ({})", chars.len());
    let ctx = bundled_only();
    let mut families = vec![FontFamily::Proportional, FontFamily::Monospace];
    families.extend(CJK_FAMILIES.iter().map(|(name, _)| FontFamily::Name((*name).into())));
    for family in families {
        let font_id = egui::FontId::new(14.0, family.clone());
        let missing: String = ctx.fonts_mut(|f| chars.iter().filter(|c| !f.has_glyph(&font_id, **c)).collect());
        assert!(missing.is_empty(), "{family:?}: {} characters have no glyph: {}", missing.chars().count(), missing.chars().take(40).collect::<String>());
    }
}

/// FULL-WIDTH MARKS COME FROM THE FONT THAT DRAWS THE CHARACTERS ROUND THEM (2026-12-22). A Chinese
/// line's brackets, question and exclamation marks take a whole character's width, as its commas
/// do. Seen red before `hide_cjk_forms`: egui's icon font drew （ narrow and heavy. And the icon
/// font still draws its icons.
#[test]
fn full_width_marks_are_as_wide_as_the_characters_round_them() {
    let ctx = bundled_only();
    let width = |s: &str| galley(&ctx, s).size().x;
    let character = width("直直") - width("直");
    for mark in "（）！？，。：；Ａ１".chars() {
        let with = width(&format!("直{mark}直")) - width("直直");
        assert!((with - character).abs() < 1.0, "{mark} is {with} wide, a character {character}");
    }
    let icons_alone = context_with(Vec::new());
    let font_id = egui::FontId::proportional(14.0);
    icons_alone.fonts_mut(|f| {
        assert!("⏴⏵⏶⏷☆♡🗙🗀".chars().all(|c| f.has_glyph(&font_id, c)), "the icon font lost an icon");
        assert!(!f.has_glyph(&font_id, '（'), "the icon font still draws （");
    });
}

/// The characters of `text` that nothing in `ctx` draws, each once.
///
/// ASKED IN THE ORDER THEY STAND IN THE TEXT, never sorted (2026-12-28). A mark that sits on a letter
/// (an accent, a vowel sign) is drawn by the letter's own font, so egui never looks for a font for a
/// mark alone (vendor/epaint font_provider.rs `discover`), and it remembers the answer. Sorted by
/// number, Hindi's ँ and ं (U+0901, U+0902) come before every Hindi letter, so they were asked about
/// before the letters had brought their font, and were called missing. In a text a mark follows its
/// letter, and that is the order the app asks in.
fn undrawn(ctx: &egui::Context, text: &str) -> String {
    let font_id = egui::FontId::proportional(14.0);
    let mut asked = std::collections::HashSet::new();
    ctx.fonts_mut(|f| text.chars().filter(|c| !c.is_control() && asked.insert(*c) && !f.has_glyph(&font_id, *c)).collect())
}

/// THE CHECK BELOW STILL FINDS A MARK NOTHING DRAWS. Without the bundle a Hindi word is all missing,
/// its marks too; and with it, the mark on a letter of a font that lacks the mark (a Latin a) is
/// missing though the letter is there, as it is on the screen.
#[test]
fn a_mark_nothing_draws_is_found_missing() {
    let word = "ह\u{942}\u{901}"; // हूँ, "am"
    assert_eq!(undrawn(&context_with(Vec::new()), word), word, "without the bundle, all of the word is missing");
    assert_eq!(undrawn(&bundled_only(), word), "", "with it, none of the word is");
    assert_eq!(undrawn(&bundled_only(), "a\u{901}"), "\u{901}", "a mark its letter's font lacks is missing");
}

/// A HINDI READER SEES THE MARKS OVER THE LETTERS (2026-12-28). The dot (anusvara, U+0902) and the
/// moon with a dot (candrabindu, U+0901) stand in very common words, and a mark nothing draws is
/// left out with no box to show it, so what is compared is the ink: each word has more of it with
/// its mark than without. By the font's outlines the dot is about 17 pixels at 40 points and the
/// moon about 67. Each word has a context of its own, so nothing asked before it helps.
#[test]
fn hindi_marks_are_drawn_over_their_letters() {
    let ink = |word: &str| -> f32 {
        let ctx = bundled_only();
        ctx.fonts_mut(|f| {
            let g = f.layout_no_wrap(word.to_owned(), egui::FontId::proportional(40.0), egui::Color32::WHITE);
            let atlas = f.image();
            let mut ink = 0.0;
            for glyph in g.rows.iter().flat_map(|r| r.row.glyphs.iter()) {
                let uv = glyph.uv_rect;
                for y in uv.min[1]..uv.max[1] {
                    for x in uv.min[0]..uv.max[0] {
                        ink += f32::from(atlas[(usize::from(x), usize::from(y))].a()) / 255.0;
                    }
                }
            }
            ink
        })
    };
    // में "in", हैं "are", हूँ "am", पाँच "five": each with its mark, and without.
    for (with, without) in [
        ("म\u{947}\u{902}", "म\u{947}"),
        ("ह\u{948}\u{902}", "ह\u{948}"),
        ("ह\u{942}\u{901}", "ह\u{942}"),
        ("प\u{93E}\u{901}च", "प\u{93E}च"),
    ] {
        let (marked, bare) = (ink(with), ink(without));
        assert!(bare > 50.0, "{without} is drawn ({bare} pixels of ink)");
        assert!(marked > bare + 8.0, "{with} has {marked} pixels of ink and {without} {bare}: the mark is not drawn");
    }
}

/// EVERY WORD THE APP SHIPS DRAWS WITH THE APP'S OWN FONTS (2026-12-06, on any machine since
/// 2026-12-13). The configured faces and the bundle, no computer font, draw every character of
/// every translation in data/i18n/. Seen red 2026-12-06 with the old single-face reading (Yu
/// Gothic alone left 26 of zh.json's 76 distinct hanzi as boxes), and on CI's Linux runner on
/// 2026-12-12, which had no CJK font, before the collection was bundled.
/// Each language in a context of its own (2026-12-28), as a person has it who uses the app in it:
/// one file's letters never bring a font another file's marks need, whatever order they are read in.
#[test]
fn every_translation_draws_with_the_apps_own_fonts() {
    let dir = concat!(env!("HUMANITY_REPO_ROOT"), "/data/i18n");
    let mut checked = 0;
    for entry in std::fs::read_dir(dir).expect("data/i18n is in the repo") {
        let path = entry.expect("a readable entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a translation reads");
        let missing = undrawn(&bundled_only(), &text);
        assert!(missing.is_empty(), "{}: {} characters have no glyph in the app's own fonts: {missing}", path.display(), missing.chars().count());
        checked += 1;
    }
    assert!(checked >= 2, "the translations were read ({checked})");
}

/// NOBODY'S FIRST START SHOWS EMPTY BOXES (2027-01-01). A computer's small first download leaves the collection
/// of Chinese, Japanese and Korean for later; on a Linux with no such letters of its own and no internet, the
/// small file (scripts/first-letters.js) draws every language's name and the whole app in Chinese and Japanese.
/// A few letters of a new sentence may lack until the script runs again, as its own check says.
/// The first half is that start as it was without the file: the names of two languages are boxes.
#[test]
fn a_bare_computers_first_start_has_no_empty_boxes() {
    let bare = |small_file: bool| {
        let ctx = crate::gui::headless::context();
        ctx.set_fonts(build_font_definitions());
        as_on_a_bare_computer(&ctx, small_file);
        let _ = ctx.run_pass(egui::RawInput::default(), |_| {});
        ctx
    };
    let names: String = humanity_core::i18n::languages().iter().map(|(_, name)| *name).collect();
    assert!(undrawn(&bare(false), &names).contains('中'), "without the file the list of languages has boxes");
    assert_eq!(undrawn(&bare(true), &names), "", "every language's own name is drawn");
    for code in ["zh", "ja"] {
        let text = std::fs::read_to_string(format!("{}/data/i18n/{code}.json", env!("HUMANITY_REPO_ROOT"))).expect("a translation reads");
        let missing = undrawn(&bare(true), &text);
        assert!(missing.chars().count() <= 10, "{code}: run node scripts/first-letters.js, these are boxes: {missing}");
    }
}

/// THE SMALL FILE'S LETTERS ARE THE COLLECTION'S OWN, stroke for stroke: its script copies each drawing out of
/// the collection with every shared piece written out in its place, and one wrong piece would bend a letter.
#[test]
fn first_letters_are_the_collections_own() {
    use skrifa::MetadataProvider as _;
    /// A drawing as its steps.
    #[derive(Default, PartialEq, Debug)]
    struct Steps(Vec<(char, [f32; 6])>);
    impl skrifa::outline::OutlinePen for Steps {
        fn move_to(&mut self, x: f32, y: f32) {
            self.0.push(('M', [x, y, 0.0, 0.0, 0.0, 0.0]));
        }
        fn line_to(&mut self, x: f32, y: f32) {
            self.0.push(('L', [x, y, 0.0, 0.0, 0.0, 0.0]));
        }
        fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
            self.0.push(('Q', [a, b, x, y, 0.0, 0.0]));
        }
        fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
            self.0.push(('C', [a, b, c, d, x, y]));
        }
        fn close(&mut self) {
            self.0.push(('Z', [0.0; 6]));
        }
    }
    let read = |file: &str| std::fs::read(repo_fonts_dir().join(file)).expect("it is in the repo");
    let (small, whole) = (read("noto-cjk-first/NotoSansCJK-First.otf"), read("noto-cjk/NotoSansCJK-Regular.ttc"));
    let small = skrifa::FontRef::new(&small).expect("a font");
    let whole = skrifa::FontRef::from_index(&whole, 2).expect("the simplified Chinese face");
    let size = skrifa::instance::Size::unscaled();
    let drawn = |font: &skrifa::FontRef<'_>, glyph: skrifa::GlyphId| {
        let mut steps = Steps::default();
        font.outline_glyphs().get(glyph).expect("an outline").draw(size, &mut steps).expect("it draws");
        let wide = font.glyph_metrics(size, skrifa::instance::LocationRef::default()).advance_width(glyph);
        (steps, wide)
    };
    let mut letters = 0;
    for (code, glyph) in small.charmap().mappings() {
        let c = char::from_u32(code).expect("a letter");
        let own = whole.charmap().map(c).unwrap_or_else(|| panic!("{c} is not the collection's"));
        assert_eq!(drawn(&small, glyph), drawn(&whole, own), "{c} (U+{code:04X}) is drawn otherwise");
        letters += 1;
    }
    assert!(letters > 4000, "the file was read ({letters} letters)");
}

/// RIGHT-TO-LEFT LINES READ IN ORDER (2026-12-07, egui PR #8577 carried in vendor/epaint). In a
/// right-to-left line the first word stands at the RIGHT; a number inside it still reads left to
/// right; a Hebrew word inside an English line is mirrored and the line is not. Real Hebrew and
/// Arabic faces (the bundle's), so the shaper's joining and the runs split at each space are the
/// app's own.
///
/// Seen red 2026-12-07 on main (vendor with PR #8698 only): "שלום עולם" put its first word on the
/// left, each word's letters right to left but the words in reading order from the left
/// ("the first word stands right of the second").
#[test]
fn right_to_left_lines_read_from_the_right() {
    let ctx = bundled_only();
    for (text, first, second) in [("שלום עולם", 'ש', 'ע'), ("مرحبا بالعالم", 'م', 'ب')] {
        let g = galley(&ctx, text);
        assert_eq!(g.rows[0].row.glyphs.len(), text.chars().count(), "{text}: one glyph per character");
        assert!(x_of(&g, first) > x_of(&g, second), "{text}: the first word stands right of the second");
        // Within a word: the first letter rightmost.
        let word: Vec<char> = text.split(' ').next().unwrap().chars().collect();
        assert!(x_of(&g, word[0]) > x_of(&g, word[1]), "{text}: the first letter stands right of the second");
    }
    // A number in a right-to-left line: the line reads from the right, the number from the left.
    let g = galley(&ctx, "אב 12");
    let xs = ['1', '2', 'ב', 'א'].map(|c| x_of(&g, c));
    assert!(xs.is_sorted(), "\"אב 12\" is drawn as \"12 בא\": {xs:?}");
    // A Hebrew word in an English line: the word mirrored, the line not.
    let g = galley(&ctx, "ab אב cd");
    let xs = ['a', 'b', 'ב', 'א', 'c', 'd'].map(|c| x_of(&g, c));
    assert!(xs.is_sorted(), "\"ab אב cd\": {xs:?}");
}

/// A CARET NEVER DRIFTS IN SPLIT VOWELS (2026-12-07). Bengali কো, Tamil கொ and Malayalam കൊ are
/// one consonant and one vowel sign that the font draws as two pieces around it, so the shaper
/// returns more glyphs than characters; egui PR #8577's cluster bitmap keeps one glyph per
/// character (PR #8990's fix for the same thing is not carried: vendor/README.md). The carets
/// stand left to right in order; a tap where a caret is drawn puts the caret back at that very
/// place, never between a letter and its vowel sign (the rest of a cluster is a zero-width glyph,
/// and the "caret never inside a cluster" patch steps past it); and the end of the text is the end
/// of the line. Seen red 2026-12-07 without that patch: a tap between কো and থ put the caret at
/// index 1, between ক and its vowel sign, where typing would split the letter.
#[test]
fn a_caret_never_drifts_in_split_vowels() {
    let ctx = bundled_only();
    for text in ["কোথায়", "தொடர்பு", "കൊച്ചി", "a কো b"] {
        let g = galley(&ctx, text);
        let n = text.chars().count();
        let glyphs: Vec<_> = g.rows.iter().flat_map(|r| r.row.glyphs.iter()).collect();
        assert_eq!(glyphs.len(), n, "{text}: one glyph per character");
        let x = |i: usize| g.pos_from_cursor(egui::text::CCursor::new(i)).center().x;
        for i in 0..=n {
            if i > 0 {
                assert!(x(i - 1) <= x(i), "{text}: the caret at {i} stands right of the one before it ({} and {})", x(i - 1), x(i));
            }
            let tapped = g.cursor_from_pos(g.pos_from_cursor(egui::text::CCursor::new(i)).center().to_vec2()).index.0;
            assert!((x(tapped) - x(i)).abs() < 0.5, "{text}: a tap on the caret at {i} put it at {tapped}, drawn elsewhere");
            assert!(tapped == n || glyphs[tapped].advance_width > 0.0, "{text}: a tap on the caret at {i} put it at {tapped}, inside a cluster");
        }
        let end = g.pos_from_cursor(egui::text::CCursor::new(n));
        assert!((end.min.x - g.rows[0].row.size.x).abs() < 1.0, "{text}: the end of the text is the end of the line ({} and {})", end.min.x, g.rows[0].row.size.x);
    }
}

/// A WRITING SYSTEM NOTHING DRAWS IS NAMED, NEVER A SILENT BOX. With the bundle and no computer
/// fonts, Tulu-Tigalari (Unicode 16, no Noto font yet) has no face; `unshown_scripts` names its
/// script, once, and says nothing for text that draws, Japanese included since the bundle has it.
#[test]
fn unshown_scripts_names_what_nothing_draws() {
    let ctx = bundled_only();
    ctx.set_missing_glyph_policy(egui::MissingGlyphPolicy::Tofu);
    let _ = ctx.run_pass(egui::RawInput::default(), |_| {});
    assert!(unshown_scripts(&ctx, &FontFamily::Proportional, "Hello, שלום, ก, →").is_empty());
    assert_eq!(unshown_scripts(&ctx, &FontFamily::Proportional, "\u{11380}\u{11381} \u{11380}"), vec!["Tulu Tigalari"]);
    assert!(unshown_scripts(&ctx, &FontFamily::Proportional, "こんにちは、世界").is_empty(), "the bundle draws Japanese");
    assert!(unshown_scripts(&ctx, &FontFamily::Proportional, "plain ascii").is_empty());
}

/// THAI, LAO AND KHMER WRAP WHERE A WORD ENDS (2026-12-07, the "word ends" patch in
/// vendor/epaint, vendor/README.md). They are written without spaces between words, so before the
/// patch a long line wrapped wherever its row ran out, inside a word. At every width from the
/// widest word to the whole line, every row ends where a word ends ("I love the Thai / Lao /
/// Khmer language", split into its words as Unicode's word lists split it). Seen red without the
/// patch: ฉันรักภาษาไทย 43 points wide ended its first row after 5 characters, inside รัก.
#[test]
fn spaceless_scripts_wrap_at_word_ends() {
    let ctx = bundled_only();
    let font_id = egui::FontId::proportional(20.0);
    let width_of = |s: &str| ctx.fonts_mut(|f| f.layout_no_wrap(s.to_owned(), font_id.clone(), egui::Color32::WHITE)).size().x;
    for words in [
        &["\u{0E09}\u{0E31}\u{0E19}", "\u{0E23}\u{0E31}\u{0E01}", "\u{0E20}\u{0E32}\u{0E29}\u{0E32}", "\u{0E44}\u{0E17}\u{0E22}"][..],
        &["\u{0E82}\u{0EC9}\u{0EAD}\u{0E8D}", "\u{0EAE}\u{0EB1}\u{0E81}", "\u{0E9E}\u{0EB2}\u{0EAA}\u{0EB2}", "\u{0EA5}\u{0EB2}\u{0EA7}"][..],
        &["\u{1781}\u{17D2}\u{1789}\u{17BB}\u{17C6}", "\u{179F}\u{17D2}\u{179A}\u{17A1}\u{17B6}\u{1789}\u{17CB}", "\u{1797}\u{17B6}\u{179F}\u{17B6}", "\u{1781}\u{17D2}\u{1798}\u{17C2}\u{179A}"][..],
    ] {
        let text: String = words.concat();
        let mut ends = std::collections::BTreeSet::new();
        let mut at = 0;
        for w in words {
            at += w.chars().count();
            ends.insert(at);
        }
        let widest = words.iter().map(|w| width_of(w)).fold(0.0_f32, f32::max);
        let whole = width_of(&text);
        let mut wrapped = 0;
        let mut w = widest.ceil() + 1.0;
        while w < whole {
            let g = ctx.fonts_mut(|f| f.layout(text.clone(), font_id.clone(), egui::Color32::WHITE, w));
            let mut at = 0;
            for row in &g.rows {
                at += row.row.glyphs.len();
                assert!(ends.contains(&at), "{text} at {w} points wide: a row ends inside a word, after {at} characters (the words end at {ends:?})");
            }
            wrapped += usize::from(g.rows.len() > 1);
            w += 3.0;
        }
        assert!(wrapped > 0, "{text}: some width wrapped it");
    }
}

/// A ROW OF CHINESE NEVER ENDS WITH AN OPENING MARK, NOR STARTS WITH A CLOSING ONE, A NAME'S DOT OR A
/// SLASH (2026-12-22, the "Chinese row ends" patch in vendor/epaint, vendor/README.md; the rules are
/// W3C's, docs/reference/research/2026-12-22-chinese-localisation/). At every width from
/// four characters to the whole line. Seen red without the patch: 请先打开“设置” ended its first row
/// with “ at five characters, and 约翰·史密斯 started a row with the dot.
#[test]
fn a_row_of_chinese_keeps_its_marks_with_their_words() {
    let ctx = bundled_only();
    let font_id = egui::FontId::proportional(20.0);
    let one = ctx.fonts_mut(|f| f.layout_no_wrap("\u{4E00}".to_owned(), font_id.clone(), egui::Color32::WHITE)).size().x;
    for text in ["请先打开“设置”，再选“账号”，最后按“保存”就好", "读一读《人类公约》，再读《食物保存》，都在资料库里", "作者是约翰·史密斯和玛丽·居里还有安妮·弗兰克", "可以用米和/或面粉（没有就用玉米）来做这一顿晚饭"] {
        let mut wrapped = 0;
        for quarters in 16..text.chars().count() * 4 {
            let g = ctx.fonts_mut(|f| f.layout(text.to_owned(), font_id.clone(), egui::Color32::WHITE, one * quarters as f32 / 4.0));
            let rows: Vec<String> = g.rows.iter().map(|r| r.row.glyphs.iter().map(|g| g.chr).collect()).collect();
            wrapped += usize::from(rows.len() > 1);
            for (i, row) in rows.iter().enumerate() {
                assert!(i == 0 || !row.starts_with(['”', '》', '）', '，', '·', '/']), "a row starts with a mark that belongs to the row before: {}", rows.join(" | "));
                assert!(i + 1 == rows.len() || !row.ends_with(['“', '《', '（']), "a row ends with a mark that belongs to the next: {}", rows.join(" | "));
            }
        }
        assert!(wrapped > 0, "{text}: some width wrapped it");
    }
}

/// A ROW NEVER STARTS WITH A VOWEL SIGN OR A MARK (2026-12-07, the "word ends" patch): even where
/// a row must break inside a word (a row narrower than one letter, breaking anywhere), a letter
/// and the signs drawn with it stay together, in every script. Counted in characters per row (a
/// glyph's `chr` is its cluster's first character, so the rows' text cannot be read back).
/// Seen red without the patch: Thai กี่ที่ came out as rows of 1, 2, 1 and 2 characters, each
/// tone mark and vowel sign split from its letter.
#[test]
fn a_row_never_starts_inside_a_cluster() {
    let ctx = bundled_only();
    for (text, per_row) in [
        // ก with its vowel sign and tone mark, then ท with the same two.
        ("\u{0E01}\u{0E35}\u{0E48}\u{0E17}\u{0E35}\u{0E48}", &[3, 3][..]),
        // কো, থা and য় (য with its nukta).
        ("\u{0995}\u{09CB}\u{09A5}\u{09BE}\u{09AF}\u{09BC}", &[2, 2, 2][..]),
        // e with a combining acute, twice, then a.
        ("e\u{0301}e\u{0301}a", &[2, 2, 1][..]),
    ] {
        let mut job = egui::text::LayoutJob::simple(text.to_owned(), egui::FontId::proportional(20.0), egui::Color32::WHITE, 1.0);
        job.wrap.break_anywhere = true;
        let g = ctx.fonts_mut(|f| f.layout_job(job));
        let rows: Vec<usize> = g.rows.iter().map(|r| r.row.glyphs.len()).collect();
        assert_eq!(rows, per_row, "{text}: one row per letter with its signs");
    }
}

/// CHINESE CHARACTERS IN EACH MESSAGE'S OWN LANGUAGE STYLE (2026-12-07, step 5): kana make a
/// message Japanese and Hangul Korean, drawn in that language's family unless the interface is
/// in that language already; Han characters alone, Latin or any other script keep the interface
/// language's style (the proportional family). Every family it names is one the definitions
/// every context installs carry.
#[test]
fn cjk_family_for_a_message_follows_its_kana_or_hangul() {
    let ja = Some(FontFamily::Name("cjk-ja".into()));
    let ko = Some(FontFamily::Name("cjk-ko".into()));
    assert_eq!(cjk_family_for_language("\u{3053}\u{3093}\u{306B}\u{3061}\u{306F}\u{3001}\u{4E16}\u{754C}", "en"), ja, "kana: Japanese");
    assert_eq!(cjk_family_for_language("\u{C548}\u{B155} \u{76F4}", "en"), ko, "Hangul: Korean");
    assert_eq!(cjk_family_for_language("\u{FF7A}\u{FF9D}", "zh-Hans"), ja, "half-width katakana: Japanese, in a Chinese interface too");
    assert_eq!(cjk_family_for_language("\u{4F60}\u{597D}\u{FF0C}\u{4E16}\u{754C}", "en"), None, "Han alone says no language");
    assert_eq!(cjk_family_for_language("plain words", "en"), None);
    assert_eq!(cjk_family_for_language("\u{05E9}\u{05DC}\u{05D5}\u{05DD}", "en"), None);
    assert_eq!(cjk_family_for_language("\u{3053}\u{3093}\u{306B}\u{3061}\u{306F}", "ja"), None, "Japanese in a Japanese interface: the proportional family is already Japanese");
    assert_eq!(cjk_family_for_language("\u{C548}\u{B155}", "ko"), None);
    let defs = build_font_definitions();
    for family in [ja, ko].into_iter().flatten() {
        assert!(defs.families.contains_key(&family), "{family:?} is installed in every context");
    }
}

/// THE READER'S ROOM (vendor/README.md, "Text spacing"): every letter is set apart by the share asked for, a
/// word by more, a joined script not at all, and text in columns keeps them; letters set apart are no longer
/// joined into one drawing (ffi). Rows stand apart, and so do paragraphs, by the same, while a text of one
/// row is as tall as it was.
#[test]
fn the_readers_room_sets_letters_words_and_lines_apart() {
    let ctx = bundled_only();
    let mono = |ctx: &egui::Context, text: &str| ctx.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), egui::FontId::monospace(14.0), egui::Color32::WHITE));
    let wrapped = |ctx: &egui::Context, text: &str| ctx.fonts_mut(|f| f.layout(text.to_owned(), egui::FontId::proportional(14.0), egui::Color32::WHITE, 60.0));
    let texts = ["letter", "a b", "\u{0633}\u{0644}\u{0627}\u{0645}"];
    let before = texts.map(|t| galley(&ctx, t).size());
    let (rows, paragraphs) = (wrapped(&ctx, "one two three four five"), galley(&ctx, "one\ntwo\nthree"));
    ctx.all_styles_mut(|s| s.visuals.text_options.spacing = egui::epaint::text::TextSpacing { letters: 0.1, words: 0.2, lines: 0.5 });
    let _ = ctx.run_pass(egui::RawInput::default(), |_| {});
    let [letters, words, joined] = texts.map(|t| galley(&ctx, t).size());
    let share = |of: f32| of * 14.0;
    let wider = letters.x - before[0].x;
    assert!((share(0.5) - 1.0..=share(0.6) + 1.0).contains(&wider), "six letters, a tenth of the size each: {wider}");
    let wider = words.x - before[1].x;
    assert!((share(0.4) - 1.0..=share(0.5) + 1.0).contains(&wider), "two letters, a space and a word: {wider}");
    assert!((joined.x - before[2].x).abs() < 1.0, "joined letters stay joined");
    assert_eq!(letters.y, before[0].y, "one row is as tall as it was");
    let office = galley(&ctx, "office");
    assert!(office.rows[0].row.glyphs.iter().all(|g| g.advance_width > 1.0), "each letter of ffi stands by itself");
    assert_eq!(x_of(&mono(&ctx, "a c"), 'c'), x_of(&mono(&ctx, "abc"), 'c'), "columns line up");

    let high = rows.rows[0].row.size.y;
    let spaced = wrapped(&ctx, "one two three four five");
    for (at, row) in spaced.rows.iter().enumerate() {
        assert!((row.pos.y - at as f32 * high * 1.5).abs() <= 1.0 + at as f32, "row {at} is half a row further on than it was: {}", row.pos.y);
    }
    let last = spaced.rows.last().expect("rows");
    assert_eq!(spaced.size().y, last.pos.y + last.row.size.y, "nothing after the last");
    let spaced = galley(&ctx, "one\ntwo\nthree");
    assert_eq!(spaced.rows.len(), 3);
    assert!((spaced.size().y - (paragraphs.size().y + high)).abs() <= 2.0, "two gaps of half a row: {} from {}", spaced.size().y, paragraphs.size().y);
}

/// A font of this computer's own that comes in more than one weight: Arial comes with Windows, one of the
/// others with nearly every Linux. None on a computer without any.
pub(crate) fn a_font_of_this_computer() -> Option<&'static str> {
    let here = installed();
    let found = ["Arial", "DejaVu Sans", "Liberation Sans", "Noto Sans Mono"].into_iter().find(|n| here.iter().any(|h| h == n) && weights(n).len() > 1);
    assert!(found.is_some() || !cfg!(windows), "Arial comes with Windows: {here:?}");
    found
}

/// A FONT CHOSEN DRAWS THE WORDS, AND NOT THE CODES. The app's own is back when it is dropped; a font this
/// computer does not have, or one that draws pictures for letters, leaves the app's own and is said to.
#[test]
fn a_font_chosen_draws_the_words_and_leaves_the_codes() {
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let wide = |family: FontFamily| {
        let _ = ctx.run_pass(egui::RawInput::default(), |_| {});
        ctx.fonts_mut(|f| f.layout_no_wrap("The quick brown fox".to_owned(), egui::FontId::new(40.0, family), egui::Color32::WHITE)).size().x
    };
    let standard = || FontFamily::Name(STANDARD.into());
    let (own, codes) = (wide(FontFamily::Proportional), wide(FontFamily::Monospace));
    assert_eq!(wide(standard()), own);
    if let Some(font) = a_font_of_this_computer() {
        println!("tried with {font}, in {:?}", weights(font));
        choose(&ctx, font, 400.0);
        let regular = wide(FontFamily::Proportional);
        assert!(chosen_works(&ctx) && regular != own, "{font}: {regular} wide, not {own}");
        choose(&ctx, font, 700.0);
        assert!(wide(FontFamily::Proportional) > regular, "{font}: bold is wider");
        assert_eq!((wide(FontFamily::Monospace), wide(standard())), (codes, own), "codes and the way back keep theirs");
    }
    for not_here in ["No Such Font At All", "Wingdings"] {
        choose(&ctx, not_here, 400.0);
        assert!(!chosen_works(&ctx) && wide(FontFamily::Proportional) == own, "{not_here}: the app's own stays");
    }
    choose(&ctx, "", 400.0);
    assert!(chosen_works(&ctx) && wide(FontFamily::Proportional) == own);
}
