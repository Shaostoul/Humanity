//! The fonts of the native app: every human writing system, never a box where a font could draw.
//!
//! egui resolves a glyph by walking a family's chain of faces in order: the first face that has
//! the character wins. When none has it, egui asks the context's font PROVIDERS (since egui 0.38)
//! for one, appends what they find to the chain, and asks again only for the next character no
//! face has. Four layers fill the chains (docs/design/typography.md, "Every writing system"):
//!
//! 1. **The configured faces** (`build_font_definitions`), compiled in: Noto Sans, the face people
//!    read (Latin, Cyrillic, Greek); egui's Ubuntu-Light and Hack behind it for the symbols and the
//!    arrows they carry; egui's one-colour emoji faces and OpenMoji Black for every emoji not drawn
//!    as a picture. The same chain in the Monospace family, Hack first.
//!
//! 2. **The bundled Noto fonts** (`bundled.rs`): one file per writing system in `data/fonts/noto/`
//!    (203 files, read only when a character of their script first appears), named by
//!    `data/fonts/scripts.json`. Arabic, Hebrew, the scripts of India and South-East Asia,
//!    Ethiopic, Armenian, Georgian, Cherokee, the historic scripts and over a hundred more; and
//!    Chinese, Japanese and Korean from one collection, `data/fonts/noto-cjk/` (Noto Sans CJK,
//!    since 2026-12-13), in the face of the family's language (`family_language`): a chat message
//!    holding kana or Hangul is drawn in the Japanese or Korean family (`cjk_family_for`). The same
//!    on every computer and phone.
//!
//! 3. **The computer's own fonts** (`system.rs`), found through the operating system's own font
//!    fallback by script and language: anything the two layers above lack (the rarest Han
//!    characters, and the writing systems no Noto font draws yet).
//!
//! 4. **The small file of Chinese and Japanese letters** (`bundled::FirstLetters`), until the collection is
//!    there: a computer's small first download leaves that for later, and a Linux may have no such letters
//!    of its own. Every letter of our own texts is in it.
//!
//! A character none of these can draw is a box, and where people read other people's words
//! the app says so in words (`unshown_scripts`, pages/chat/rows.rs): never a silent box.
//!
//! Right-to-left text (Arabic, Hebrew, Syriac, Thaana, N'Ko ...) is laid out in reading order by
//! the bidi patch carried in vendor/epaint (egui PR #8577, vendor/README.md).

mod bundled;
mod system;

use egui::FontFamily;

pub(crate) use bundled::BundledFonts;
pub(crate) use system::SystemFonts;

/// The named families that draw Chinese, Japanese and Korean in one language's style, and that
/// language (BCP 47). Each is a copy of the Proportional chain (`build_font_definitions`), so
/// everything but the CJK characters looks the same; both providers draw a family's CJK
/// characters in its language's design (`family_language`).
pub(crate) const CJK_FAMILIES: [(&str, &str); 4] = [("cjk-ja", "ja"), ("cjk-zh-Hans", "zh-Hans"), ("cjk-zh-Hant", "zh-Hant"), ("cjk-ko", "ko")];

/// The language a family's CJK characters are drawn in: its own for a [`CJK_FAMILIES`] name, the
/// interface language (`humanity_core::i18n::language()`, read when asked) for every other.
pub(crate) fn family_language(family: &FontFamily) -> &'static str {
    match family {
        FontFamily::Name(name) => CJK_FAMILIES.iter().find(|(n, _)| *n == &**name).map(|(_, language)| *language),
        _ => None,
    }
    .unwrap_or_else(humanity_core::i18n::language)
}

/// Install every font fallback chain on an egui context (re-exported as `crate::gui::install_fonts`).
/// Called for the main UI context at boot AND for every in-world screen surface context, so a
/// screen can never show tofu the main UI does not: the two contexts get identical font stacks by
/// going through one function. (Moved here from gui/mod.rs on 2026-11-10, a wrapper beside what it
/// wraps, to make room under that file's line budget.)
pub fn install_fonts(ctx: &egui::Context) {
    install_font_fallbacks(ctx);
    // The emoji pack's pictures (docs/design/emoji.md, rung 2): every context that gets the fonts
    // gets them too, so a wall screen's chat draws the emoji the main window draws. Without the
    // pack beside the exe it installs nothing and emoji stay the emoji font's glyphs.
    crate::gui::widgets::emoji::install_pack(ctx);
}

/// Install the configured faces and the providers. Call once AFTER the egui `Context` exists
/// and BEFORE the first frame. Nothing here reads a font file: the bundled files are read when a
/// character needs one, and the system's font list is read on a background thread.
///
/// In a test build a character nothing can draw PANICS (`MissingGlyphPolicy::Panic`), naming it,
/// instead of drawing a box a snapshot would hide: every test that lays out app text with the
/// app's fonts is also a check that no box appears.
pub fn install_font_fallbacks(ctx: &egui::Context) {
    let reuse = humanity_core::reuse::enabled();
    ctx.set_fonts(font_definitions(reuse));
    ctx.set_font_providers(providers(reuse));
    #[cfg(test)]
    ctx.set_missing_glyph_policy(egui::MissingGlyphPolicy::Panic);
}

/// The family that is always the app's own font, whatever a person chose: Back to the start is written in
/// it, so a font nobody can read is one press from gone.
pub(crate) const STANDARD: &str = "standard";

/// Put `face` in front of every chain people read (not the monospace one, whose 0 and O, l and I must stay
/// apart: docs/design/typography.md, rule 4). What it lacks is drawn by the faces behind it.
fn put_first(fonts: &mut egui::FontDefinitions, face: egui::FontData) {
    const CHOSEN: &str = "chosen";
    fonts.font_data.insert(CHOSEN.to_owned(), std::sync::Arc::new(face));
    for (family, chain) in &mut fonts.families {
        if *family != FontFamily::Monospace && *family != FontFamily::Name(STANDARD.into()) {
            chain.insert(0, CHOSEN.to_owned());
        }
    }
}

/// The fonts installed on this computer, by name, A to Z (Theme > Text).
pub(crate) fn installed() -> Vec<String> {
    SystemFonts::new(humanity_core::reuse::enabled()).names()
}

/// The weights the installed font `name` comes in; the app's own ("") comes in one. Empty when this computer
/// has no such font.
pub(crate) fn weights(name: &str) -> Vec<f32> {
    if name.is_empty() {
        return vec![400.0];
    }
    SystemFonts::new(humanity_core::reuse::enabled()).weights(name)
}

/// The font a context's words are written in, when it is not the app's own.
#[derive(Clone, PartialEq)]
struct Chosen {
    name: String,
    weight: u32,
}

/// Write `ctx`'s words in the installed font `name` ("" for the app's own) from the next frame on. A font
/// that cannot be used here leaves the app's own ([`chosen_works`]).
pub(crate) fn choose(ctx: &egui::Context, name: &str, weight: f32) {
    let id = egui::Id::unique("hos_chosen_font");
    let name = name.trim();
    let wanted = (!name.is_empty()).then(|| Chosen { name: name.to_owned(), weight: weight.round() as u32 });
    if ctx.data(|d| d.get_temp::<Option<Chosen>>(id)).unwrap_or(None) == wanted {
        return;
    }
    let reuse = humanity_core::reuse::enabled();
    let mut fonts = font_definitions(reuse);
    let face = wanted.as_ref().and_then(|w| SystemFonts::new(reuse).face(&w.name, weight));
    let works = wanted.is_none() || face.is_some();
    if let Some(face) = face {
        put_first(&mut fonts, face);
    }
    ctx.set_fonts(fonts);
    ctx.data_mut(|d| {
        d.insert_temp(id, wanted);
        d.insert_temp(works_id(), works);
    });
}

fn works_id() -> egui::Id {
    egui::Id::unique("hos_chosen_font_works")
}

/// Is `ctx` written in the font the person chose? False when this computer does not have it, or it draws
/// pictures where the letters are.
pub(crate) fn chosen_works(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp(works_id())).unwrap_or(true)
}

/// The interface language changed (Settings > Language): fresh providers, so a Han character is
/// looked up again in the new language's design. The faces already found are dropped and found
/// again (with reuse on, from the files and the font list already read).
pub fn language_changed(ctx: &egui::Context) {
    ctx.set_font_providers(providers(humanity_core::reuse::enabled()));
}

/// Files of letters came while the app runs (a small first download leaves Chinese, Japanese and Korean and
/// three rare scripts for later; `updater::world_files`): what was not there is looked for again, and `ctx`
/// writes with the app's own letters from the next frame on. A screen in the world that wrote with the
/// computer's letters meanwhile keeps them until the next start.
pub fn letters_came(ctx: &egui::Context) {
    bundled::look_again(&fonts_dir());
    language_changed(ctx);
}

/// `data/fonts/`, where the bundled table and files are.
fn fonts_dir() -> std::path::PathBuf {
    humanity_core::storage::data_dir().join("fonts")
}

/// The providers every context asks, in order: the bundle first (the same design on every
/// machine, Chinese, Japanese and Korean included), then the computer's own fonts, then the small file of
/// Chinese and Japanese letters for a computer that has neither yet (`bundled::FirstLetters`).
fn providers(reuse: bool) -> Vec<std::sync::Arc<dyn egui::FontProvider>> {
    let bundled = BundledFonts::new(&fonts_dir(), reuse);
    let first = bundled.first_letters();
    vec![std::sync::Arc::new(bundled), std::sync::Arc::new(SystemFonts::new(reuse)), std::sync::Arc::new(first)]
}

/// For the pictures and the tests: `ctx` writes as on a computer with no Asian letters of its own that the
/// collection has not come to yet, the worst first start there is. `small_file` off leaves out the small file
/// too, which is how that start looked before there was one; what nothing draws is a box then. Once a context.
#[cfg(test)]
pub(crate) fn as_on_a_bare_computer(ctx: &egui::Context, small_file: bool) {
    if ctx.data_mut(|d| std::mem::replace(d.get_temp_mut_or_default::<bool>(egui::Id::unique("bare_computer")), true)) {
        return;
    }
    if !small_file {
        ctx.set_missing_glyph_policy(egui::MissingGlyphPolicy::Tofu);
    }
    let bundled = BundledFonts::before_the_collection(&fonts_dir());
    let first = bundled.first_letters();
    let mut providers: Vec<std::sync::Arc<dyn egui::FontProvider>> = vec![std::sync::Arc::new(bundled)];
    if small_file {
        providers.push(std::sync::Arc::new(first));
    }
    ctx.set_font_providers(providers);
}

/// The definitions a context installs (stutter survey 2, 2026-10-31: every in-world page screen
/// has an egui context of its own). Every face here is compiled in (`FontData::from_static`), so
/// a copy of the definitions is the same bytes; the definitions themselves are built once a
/// process.
///
/// reuse: site: every egui context's definitions are one copy built at startup; with the switch
/// off each context builds its own.
fn font_definitions(reuse: bool) -> egui::FontDefinitions {
    if !reuse {
        return build_font_definitions();
    }
    static SHARED: std::sync::OnceLock<egui::FontDefinitions> = std::sync::OnceLock::new();
    SHARED.get_or_init(build_font_definitions).clone()
}

/// Build the configured chains. Split out from [`install_font_fallbacks`] so the tests can assert
/// on the REAL definitions this app installs rather than on a copy of the logic, which would be a
/// check that cannot fail.
fn build_font_definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();

    // ── 0. Noto Sans as the face people actually read ──
    // Chosen for global access: 2,965 codepoints against Ubuntu-Light's 1,194,
    // with complete Cyrillic (256/256), Cyrillic Supplement (48/48), Greek
    // Extended (233/256), Latin Extended-B (208/208) and Vietnamese. The
    // project's stated mission is to account for all humans, and this is the
    // only family whose own stated mission is the same shape: no tofu for any
    // human language. Its sister files in data/fonts/noto/ carry that mission
    // to every other writing system (bundled.rs).
    //
    // Also a weight fix. Nobody ever chose Ubuntu-LIGHT; it arrived with
    // egui's default_fonts feature. Light weights measure worse for legibility
    // with higher oculomotor load (Burmistrov et al. 2016, NordiCHI), and that
    // penalty landed on every user on every platform with nothing toggled.
    //
    // Static, not variable, and unhinted: chosen when epaint drew text with
    // ab_glyph, which could set no variation and had no hinting interpreter.
    // Since egui 0.34 epaint draws with skrifa, which hints (the font's own
    // instructions, or its automatic hinter for a file without them, which is
    // what this one gets), and since 0.37 a variable file's axes can be set
    // (`FontTweak::coords`). Whether a hinted or a variable Noto Sans would
    // read better is a choice those open, not made here (the 2026-12-07 egui
    // upgrade).
    //
    // Ubuntu-Light stays in the chain below rather than being removed: it
    // carries U+221E and a few other symbols Noto Sans does not, and it is
    // already compiled in, so keeping it costs nothing.
    //
    // OFL-1.1, and its copyright statement declares no Reserved Font Name, so
    // unlike most alternatives this face may be modified and still shipped
    // under its own name. Licence text ships at data/fonts/OFL.txt.
    // See docs/design/typography.md.
    fonts.font_data.insert(
        "NotoSans".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/fonts/NotoSans-Regular.ttf")))),
    );
    if let Some(proportional) = fonts.families.get_mut(&FontFamily::Proportional) {
        proportional.insert(0, "NotoSans".to_owned());
    }

    // ── 1. Hack into the Proportional chain ──
    // Behind BOTH text faces, so it only ever supplies codepoints neither of
    // them has: arrows, box drawing, most of Math Operators. Noto Sans carries
    // 0 of the 112 codepoints in the Arrows block and Ubuntu-Light carries 0
    // as well, while Hack carries 109, and epaint puts Hack in Monospace only.
    // That is why U+2192, which appears 111 times across src/gui, was blank or
    // tofu on Linux and macOS and rendered on Windows purely because Segoe UI
    // Emoji happened to cover it.
    //
    // The position is computed rather than hardcoded, so adding or reordering
    // a text face above cannot silently push Hack in front of one of them.
    // "Hack" is already in `font_data` because epaint bundles it for
    // Monospace, so this costs zero bytes.
    if let Some(proportional) = fonts.families.get_mut(&FontFamily::Proportional) {
        if !proportional.iter().any(|f| f == "Hack") {
            let after_text_faces = proportional
                .iter()
                .position(|f| f == "Ubuntu-Light")
                .map(|i| i + 1)
                .unwrap_or_else(|| usize::min(1, proportional.len()));
            proportional.insert(after_text_faces, "Hack".to_owned());
        }
    }

    // ── 2. OpenMoji Black after every face egui bundles ──
    // OpenMoji's one-colour emoji font, the same drawings as the pack's pictures (operator's yes,
    // 2026-12-05: "I'd rather have a full set instead of seeing boxes everywhere."). It covers all
    // of Unicode 17.0's emoji and every picture the pack has; egui's NotoEmoji-Regular covers 848
    // of 1,426, and Android's own emoji font is colour bitmaps egui cannot read, so before this a
    // text-look emoji (U+26F0, U+270D, 72 more) was an empty box on a phone, and 504 were without
    // the pack. Last in the configured chains, so it comes after all of egui's faces (every glyph
    // they drew is drawn the same) and before anything a provider finds (the phone and the desktop
    // draw the same glyph for a gap). Compiled in, borrowed, never copied: about 1.5 MB in the exe.
    // CC BY-SA 4.0, credited in the `openmoji` row of data/credits.ron; licence and checksums in
    // data/fonts/OpenMoji-LICENSE.md. Finding: docs/reference/findings/2026-12-05-emoji-fallback-font.md.
    fonts.font_data.insert(
        "OpenMojiBlack".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/fonts/OpenMoji-black-glyf.ttf")))),
    );
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts.families.entry(family).or_default().push("OpenMojiBlack".to_owned());
    }

    // ── 3. Full-width marks belong to the Chinese, Japanese and Korean fonts ──
    // egui's icon font also draws the full-width letters, digits and some marks （）！？ (and two Han
    // characters), narrow and heavy, and comes before the font that draws the characters round
    // them: every bracket in a Chinese line looked like a stray icon (seen 2026-12-22). They are
    // taken out of its character map, so they are asked of the providers like the rest.
    if let Some(icons) = fonts.font_data.get_mut("emoji-icon-font") {
        let mut bytes = icons.bytes().to_vec();
        hide_cjk_forms(&mut bytes);
        *icons = std::sync::Arc::new(egui::FontData { font: std::sync::Arc::new(bytes), ..(**icons).clone() });
    }

    // ── 4. One family per CJK language, each a copy of Proportional ──
    // Text known to be Japanese, Korean or one form of Chinese is laid out in that language's
    // family, and the providers draw its Han characters in that language's design: the bundled
    // collection's face for the language (bundled.rs), or the computer's font for it (system.rs).
    // Everything else in the text is drawn by the same faces as anywhere.
    let proportional = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    for (name, _) in CJK_FAMILIES {
        fonts.families.insert(FontFamily::Name(name.into()), proportional.clone());
    }
    fonts.families.insert(FontFamily::Name(STANDARD.into()), proportional);

    fonts
}

/// Take the Han characters and the full-width forms out of a font's character map: the groups of its
/// 32-bit map (OpenType `cmap` format 12, sorted by character, the one skrifa reads) that hold them
/// are closed up. A font laid out any other way is left as it is.
fn hide_cjk_forms(font: &mut [u8]) {
    let be16 = |b: &[u8], at: usize| b.get(at..at + 2).map(|s| u16::from_be_bytes([s[0], s[1]]) as usize);
    let be32 = |b: &[u8], at: usize| b.get(at..at + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]) as usize);
    let map_of = |b: &[u8]| -> Option<usize> {
        let cmap = (0..be16(b, 4)?).map(|i| 12 + i * 16).find(|&at| b.get(at..at + 4) == Some(b"cmap".as_slice()))?;
        let cmap = be32(b, cmap + 8)?;
        (0..be16(b, cmap + 2)?).filter_map(|i| Some(cmap + be32(b, cmap + 8 + i * 8)?)).find(|&at| be16(b, at) == Some(12))
    };
    let Some(map) = map_of(font) else { return };
    let Some(groups) = be32(font, map + 12).filter(|n| map + 16 + n * 12 <= font.len()) else { return };
    let mut kept = 0;
    for i in 0..groups {
        let from = map + 16 + i * 12;
        let first = be32(font, from).unwrap_or(0);
        if matches!(first, 0x4E00..=0x9FFF | 0xFF00..=0xFFEF) {
            continue;
        }
        font.copy_within(from..from + 12, map + 16 + kept * 12);
        kept += 1;
    }
    font[map + 4..map + 8].copy_from_slice(&((16 + kept * 12) as u32).to_be_bytes());
    font[map + 12..map + 16].copy_from_slice(&(kept as u32).to_be_bytes());
}

/// The font family to draw a message in, so its Chinese characters come in the style of its own
/// language (docs/design/typography.md, "Chinese, Japanese and Korean in each language's own
/// style"): a text holding kana is Japanese, one holding Hangul is Korean, and either is drawn in
/// that language's family (`CJK_FAMILIES`) unless it is the interface language already. `None`,
/// the proportional family in the interface language's style, for anything else: a text in Han
/// characters alone says nothing about which language it is.
pub(crate) fn cjk_family_for(text: &str) -> Option<FontFamily> {
    cjk_family_for_language(text, humanity_core::i18n::language())
}

/// [`cjk_family_for`] with the interface language given, for the tests.
fn cjk_family_for_language(text: &str, interface: &str) -> Option<FontFamily> {
    if text.is_ascii() {
        return None;
    }
    let (mut kana, mut hangul) = (false, false);
    for c in text.chars() {
        match c as u32 {
            // Hiragana, Katakana, their phonetic extensions, half-width katakana, kana supplements.
            0x3040..=0x30FF | 0x31F0..=0x31FF | 0xFF66..=0xFF9F | 0x1AFF0..=0x1B16F => kana = true,
            // Hangul syllables, jamo and compatibility jamo.
            0x1100..=0x11FF | 0x3130..=0x318F | 0xA960..=0xA97F | 0xAC00..=0xD7FF | 0xFFA0..=0xFFDC => hangul = true,
            _ => {}
        }
    }
    // Kana first: Japanese text may quote a Korean word, Korean text rarely holds kana.
    let language = match (kana, hangul) {
        (true, _) => "ja",
        (false, true) => "ko",
        _ => return None,
    };
    if interface.split(['-', '_']).next() == Some(language) {
        return None;
    }
    CJK_FAMILIES.iter().find(|(_, l)| *l == language).map(|(name, _)| FontFamily::Name((*name).into()))
}

/// Under a chat message (pages/chat/rows.rs): when nothing on this computer can draw some of its
/// letters, one muted line names their writing systems, so a box is never silent where people read
/// other people's words (docs/design/typography.md, "Saying when a script cannot be shown").
/// Nothing at all when every letter draws.
pub(crate) fn say_unshown_scripts(ui: &mut egui::Ui, theme: &crate::gui::theme::Theme, text: &str, row_bg: egui::Color32) {
    // Asked in the family the message is drawn in (`cjk_family_for`, as widgets/row.rs draws it).
    let family = cjk_family_for(text).unwrap_or(FontFamily::Proportional);
    let unshown = unshown_scripts(ui.ctx(), &family, text);
    if unshown.is_empty() {
        return;
    }
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 20.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, row_bg);
    ui.painter().text(
        egui::pos2(rect.left() + 40.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        humanity_core::i18n::tf("chat.script_unshown", &[("scripts", &unshown.join(humanity_core::i18n::t("common.list_separator")))]),
        egui::FontId::proportional(theme.font_size_small),
        theme.text_muted(),
    );
}

/// The writing systems of the characters in `text` that nothing on this computer can draw in
/// `family`, each once, for a line that says so in words: by their Unicode names ("Tangut",
/// "Tulu Tigalari"; the standard names, in English in every language for now), and characters of
/// no one script (signs, symbols) as one word from the word file. Empty when every character
/// draws (always so for plain ASCII, asked about first). Asking resolves each character's face the
/// way laying it out would, so the cost is the layout's own, paid once per character for the
/// context's life.
pub(crate) fn unshown_scripts(ctx: &egui::Context, family: &FontFamily, text: &str) -> Vec<String> {
    use unicode_script::UnicodeScript as _;
    if text.is_ascii() {
        return Vec::new();
    }
    let font_id = egui::FontId::new(14.0, family.clone());
    let mut out: Vec<String> = Vec::new();
    ctx.fonts_mut(|fonts| {
        for c in text.chars().filter(|c| !c.is_ascii() && !invisible(*c)) {
            if !fonts.has_glyph(&font_id, c) {
                let name = match c.script() {
                    unicode_script::Script::Common | unicode_script::Script::Inherited | unicode_script::Script::Unknown => {
                        humanity_core::i18n::t("chat.script_symbols").to_string()
                    }
                    script => script.full_name().replace('_', " "),
                };
                if !out.contains(&name) {
                    out.push(name);
                }
            }
        }
    });
    out
}

/// Characters that are never drawn as a glyph of their own, so their lack of one is no loss: the
/// joiners and direction marks, variation selectors and tags (they select or modify the character
/// before them), the soft hyphen and the byte-order mark.
fn invisible(c: char) -> bool {
    c.is_control()
        || c.is_whitespace()
        || matches!(c as u32,
            0x00AD | 0x034F | 0x061C | 0x180B..=0x180F | 0x200B..=0x200F | 0x2028..=0x202E | 0x2060..=0x206F
            | 0xFE00..=0xFE0F | 0xFEFF | 0x1F3FB..=0x1F3FF | 0xE0000..=0xE007F | 0xE0100..=0xE01EF)
}

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::a_font_of_this_computer;
