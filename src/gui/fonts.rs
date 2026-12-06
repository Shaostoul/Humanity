//! Font fallback chains for the native app.
//!
//! egui resolves a glyph by walking a family's font list in order, so a
//! "family" here is really a fallback CHAIN: the first font that has the
//! codepoint wins. That property does all the work in this module. We add
//! faces to the tail of a chain to fill in what the primary face lacks, and
//! we never have to ship a font that covers everything.
//!
//! Four fallbacks are installed:
//!
//! 1. **Hack into the Proportional chain.** epaint's default Proportional
//!    chain is `[Ubuntu-Light, NotoEmoji-Regular, emoji-icon-font]`, and
//!    Ubuntu-Light has no arrows and no box drawing. `U+2192` alone appears
//!    111 times across `src/gui`, so on Windows it rendered only because
//!    Segoe UI Emoji happened to supply it, and on Linux and macOS it was
//!    blank or tofu. Hack has 109 of 112 arrows and all 128 box-drawing
//!    characters, and epaint already compiles it in for the Monospace chain,
//!    so putting it SECOND in Proportional (after Ubuntu-Light, so Latin is
//!    untouched) fixes all of them for zero bytes and zero licence work.
//!
//! 2. **OpenMoji Black after egui's own faces (2026-12-05).** The pack's emoji drawings in one
//!    colour, compiled in, so every emoji that is not drawn as a picture (one typed in its text
//!    look, or any while the pack is missing) has a glyph on every platform, Android included,
//!    whose own emoji font egui cannot read. Before it, 74 text-look emoji were boxes on a phone
//!    even with the pack. Why this font: docs/reference/findings/2026-12-05-emoji-fallback-font.md.
//!
//! 3. **The user's system CJK fonts.** `data/i18n/` ships ja.json and zh.json,
//!    and not one of the faces bundled above contains a single CJK
//!    codepoint, so we read the ones already installed on the user's machine:
//!    one per need on Windows (Japanese, simplified Chinese, Korean; since
//!    2026-12-06, when the Chinese translation was found drawing 26 of its
//!    characters as boxes there), one Noto Sans CJK on Linux and Android.
//!
//! 4. **The user's system emoji font.** Since OpenMoji Black (2) covers every
//!    emoji, this only supplies a non-emoji symbol no face above has. Most
//!    emoji are drawn as the pack's pictures anyway (widgets/emoji, text
//!    boxes included since 2026-12-05); the fonts only fill the gaps.
//!
//! For 3 and 4 we READ the user's installed font and redistribute nothing, so
//! Microsoft and Apple proprietary faces stay on their own machines.
//!
//! **`set_fonts` is called unconditionally.** It used to be called inside the
//! emoji-font success branch, which meant that on a machine with no emoji font
//! at a known path it was never called at all, and any other font work would
//! have silently failed to install. See docs/design/typography.md.

use egui::FontFamily;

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

/// Install every font fallback chain. Call once during init AFTER the egui
/// `Context` exists but BEFORE the first frame.
///
/// Each fallback is independent: a machine with no CJK font still gets the
/// arrow fix and whatever emoji it has.
pub fn install_font_fallbacks(ctx: &egui::Context) {
    ctx.set_fonts(font_definitions(humanity_core::reuse::enabled()));
}

/// The definitions a context installs (stutter survey 2, 2026-10-31). Every in-world page screen
/// has an egui context of its own, and each built these afresh: it READ the system CJK and emoji
/// files again (about 15.7 MB on the operator's PC: Yu Gothic and Segoe UI Emoji), and egui copied
/// each file's bytes again on the context's first frame to parse them (`FontData::from_owned`
/// clones its bytes for every context that uses it). That copy, a fresh 15.7 MB allocation, was
/// most of the 5 ms every screen's first frame cost before its page drew anything, and the
/// thirteen screens of the home held thirteen copies, about 200 MB.
///
/// So the definitions are built once a process and every context borrows the same bytes
/// (`share_font_bytes`: egui then parses a borrowed slice in place). The system font files are
/// read at startup, as the main context always read them; nothing derived is kept. With the Dev
/// page's "Turn off all reuse" (`reuse` false) each context builds its own, as before.
/// reuse: site: every egui context's fonts borrow one copy of the font files read at startup; with
/// the switch off each context builds its own.
fn font_definitions(reuse: bool) -> egui::FontDefinitions {
    if !reuse {
        return build_font_definitions();
    }
    static SHARED: std::sync::OnceLock<egui::FontDefinitions> = std::sync::OnceLock::new();
    SHARED.get_or_init(|| share_font_bytes(build_font_definitions())).clone()
}

/// The same definitions, every font's bytes borrowed: a font read from a file (owned bytes) is
/// kept for the rest of the process (the font files are a few megabytes, held for as long as any
/// context draws text, which is the whole run) and handed out as a `'static` slice, so a context's
/// first frame parses it where it lies instead of copying it. Built-in fonts are borrowed already.
fn share_font_bytes(mut defs: egui::FontDefinitions) -> egui::FontDefinitions {
    for data in defs.font_data.values_mut() {
        if let std::borrow::Cow::Owned(bytes) = &data.font {
            let kept: &'static [u8] = Box::leak(bytes.clone().into_boxed_slice());
            let mut shared = egui::FontData::from_static(kept);
            shared.index = data.index;
            shared.tweak = data.tweak;
            *data = std::sync::Arc::new(shared);
        }
    }
    defs
}

/// Build the fallback chains. Split out from [`install_font_fallbacks`] so the
/// tests can assert on the REAL definitions this app installs rather than on a
/// copy of the logic, which would be a check that cannot fail.
fn build_font_definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();

    // ── 0. Noto Sans as the face people actually read ──
    // Chosen for global access: 2,965 codepoints against Ubuntu-Light's 1,194,
    // with complete Cyrillic (256/256), Cyrillic Supplement (48/48), Greek
    // Extended (233/256), Latin Extended-B (208/208) and Vietnamese. The
    // project's stated mission is to account for all humans, and this is the
    // only family whose own stated mission is the same shape: no tofu for any
    // human language.
    //
    // Also a weight fix. Nobody ever chose Ubuntu-LIGHT; it arrived with
    // egui's default_fonts feature. Light weights measure worse for legibility
    // with higher oculomotor load (Burmistrov et al. 2016, NordiCHI), and that
    // penalty landed on every user on every platform with nothing toggled.
    //
    // Static, not variable, and that is forced: epaint's FontData exposes only
    // font, index and tweak, and nothing in epaint or egui ever calls
    // ab_glyph's set_variation, so a variable file would render at its default
    // instance forever. Unhinted, because ttf-parser (via ab_glyph) has no
    // hinting interpreter at all, so the ~190 KB of hinting per file cannot
    // change a single rendered pixel here.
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
    // the pack. Pushed here, while the chains hold only egui's faces, so it comes after all of them
    // (every glyph they drew is drawn the same) and before the system fonts pushed below (the phone
    // and the desktop draw the same glyph for a gap). Compiled in, borrowed, never copied: about
    // 1.5 MB in the exe. CC BY-SA 4.0, credited in the `openmoji` row of data/credits.ron; licence
    // and checksums in data/fonts/OpenMoji-LICENSE.md. Finding:
    // docs/reference/findings/2026-12-05-emoji-fallback-font.md.
    fonts.font_data.insert(
        "OpenMojiBlack".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/fonts/OpenMoji-black-glyf.ttf")))),
    );
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts.families.entry(family).or_default().push("OpenMojiBlack".to_owned());
    }

    // ── 3. System CJK fonts, one per need (`platform_cjk_groups`) ──
    for (group, candidates) in platform_cjk_groups() {
        if let Some((name, bytes, path)) = read_first_font(&candidates, group) {
            fonts
                .font_data
                .insert(name.clone(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
            // Append to the TAIL of both chains so it never competes for Latin.
            for family in [FontFamily::Proportional, FontFamily::Monospace] {
                fonts.families.entry(family).or_default().push(name.clone());
            }
            log::info!("fonts: CJK fallback {group} from {:?}", path);
        } else {
            log::warn!("fonts: no system font for {group}; its characters will draw as boxes. Tried {:?}", candidates);
        }
    }

    // ── 4. System emoji font ──
    if let Some((name, bytes, path)) = read_first_font(&platform_emoji_paths(), "system_emoji") {
        fonts
            .font_data
            .insert(name.clone(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts.families.entry(family).or_default().push(name.clone());
        }
        log::info!("fonts: emoji fallback from {:?}", path);
    } else {
        log::warn!(
            "fonts: no system emoji font found (OpenMoji Black still draws every emoji). \
             Tried Windows Segoe UI Emoji / macOS Apple Color Emoji / Linux Noto Color Emoji."
        );
    }

    fonts
}

/// Read the first readable font from a candidate list.
/// Returns `(family_name, bytes, path_it_came_from)`.
fn read_first_font(
    candidates: &[std::path::PathBuf],
    name: &str,
) -> Option<(String, Vec<u8>, std::path::PathBuf)> {
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            return Some((name.to_owned(), bytes, path.clone()));
        }
    }
    None
}

/// Platform-specific candidate paths for an emoji-capable font.
fn platform_emoji_paths() -> Vec<std::path::PathBuf> {
    use std::path::PathBuf;
    let mut out = Vec::new();
    if cfg!(target_os = "windows") {
        if let Ok(windir) = std::env::var("WINDIR") {
            out.push(PathBuf::from(format!("{}\\Fonts\\seguiemj.ttf", windir)));
        }
        out.push(PathBuf::from(r"C:\Windows\Fonts\seguiemj.ttf"));
    } else if cfg!(target_os = "macos") {
        out.push(PathBuf::from("/System/Library/Fonts/Apple Color Emoji.ttc"));
        out.push(PathBuf::from("/Library/Fonts/Apple Color Emoji.ttc"));
    } else {
        // Linux + others, try common Noto Emoji install paths.
        out.push(PathBuf::from("/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf"));
        out.push(PathBuf::from("/usr/share/fonts/google-noto-emoji/NotoColorEmoji.ttf"));
        out.push(PathBuf::from("/usr/share/fonts/noto/NotoColorEmoji.ttf"));
        out.push(PathBuf::from("/usr/share/fonts/truetype/noto/NotoEmoji-Regular.ttf"));
    }
    out
}

/// Platform-specific CJK faces: one group per need, each the candidates for that need in order.
/// The first readable file of EVERY group is installed, in group order.
///
/// Several groups because no single Windows face covers all three (2026-12-06, measured from the
/// cmaps): Yu Gothic has kana and the Japanese kanji but not 26 of the 76 distinct characters in
/// data/i18n/zh.json (simplified forms such as 简, 设, 编, 问, 题) and no Hangul at all. The old
/// code took only the first readable file, so the Chinese translation drew those characters as
/// boxes on Windows and every Korean letter was a box. Microsoft YaHei fills the simplified
/// Chinese and Malgun Gothic the Hangul, both installed with every Windows 10 and 11.
///
/// Japanese first, then Chinese, then Korean: a character two faces share (most kanji/hanzi) is
/// drawn as it was before, and the later faces only fill gaps. egui 0.31 picks a glyph by
/// character, not by language, so a Chinese sentence may mix Yu Gothic's forms for shared hanzi
/// with YaHei's for the simplified ones; choosing the face by the reader's language needs a text
/// engine that knows languages (docs/reference/research/2026-12-06-all-scripts/).
///
/// Linux and Android need one group: Noto Sans CJK covers Japanese, Chinese and Korean in one
/// file. On Windows this reads about 33 MB more than before (YaHei 19.7 MB, Malgun 13.5 MB), held
/// once for the whole run (`share_font_bytes`).
fn platform_cjk_groups() -> Vec<(&'static str, Vec<std::path::PathBuf>)> {
    use std::path::PathBuf;
    if cfg!(target_os = "windows") {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".to_owned());
        let at = |files: &[&str]| files.iter().map(|f| PathBuf::from(format!("{}\\Fonts\\{}", windir, f))).collect::<Vec<_>>();
        vec![
            // Kana and Japanese kanji; MS Gothic is the older fallback on almost every install.
            ("system_cjk_ja", at(&["YuGothR.ttc", "YuGothM.ttc", "msgothic.ttc"])),
            // Simplified Chinese.
            ("system_cjk_zh", at(&["msyh.ttc", "simsun.ttc"])),
            // Hangul.
            ("system_cjk_ko", at(&["malgun.ttf", "gulim.ttc"])),
        ]
    } else if cfg!(target_os = "macos") {
        vec![
            ("system_cjk_zh", vec![
                PathBuf::from("/System/Library/Fonts/PingFang.ttc"),
                PathBuf::from("/System/Library/Fonts/Hiragino Sans GB.ttc"),
                PathBuf::from("/Library/Fonts/Arial Unicode.ttf"),
            ]),
            ("system_cjk_ko", vec![PathBuf::from("/System/Library/Fonts/AppleSDGothicNeo.ttc")]),
        ]
    } else {
        // Linux and Android: Noto CJK is the near-universal answer, and Android ships it in
        // /system/fonts.
        let paths = [
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/opentype/noto/NotoSansCJKjp-Regular.otf",
            "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
            "/system/fonts/NotoSansCJK-Regular.ttc",
            "/system/fonts/DroidSansFallback.ttf",
        ];
        vec![("system_cjk", paths.iter().map(PathBuf::from).collect())]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let proportional = fonts
            .families
            .get(&FontFamily::Proportional)
            .expect("proportional family exists");

        let idx = |name: &str| {
            proportional
                .iter()
                .position(|f| f == name)
                .unwrap_or_else(|| panic!("{name} missing from the Proportional chain"))
        };

        assert_eq!(
            proportional[0], "NotoSans",
            "Noto Sans must be the face people read"
        );
        assert!(
            idx("Ubuntu-Light") > idx("NotoSans"),
            "Ubuntu-Light is a coverage backfill (it carries U+221E), not the primary face"
        );
        assert!(
            idx("Hack") > idx("Ubuntu-Light"),
            "Hack must sit behind BOTH text faces, or a monospace glyph would win \
             for a codepoint a text face already has"
        );
        assert!(
            idx("Hack") < idx("NotoEmoji-Regular"),
            "Hack must come before the emoji faces so arrows and box drawing \
             resolve from it rather than tofuing"
        );
    }

    /// The default epaint chain is the premise the fix rests on. If epaint
    /// ever ships arrows in Ubuntu-Light or adds Hack to Proportional itself,
    /// this fallback becomes redundant and should be removed rather than left
    /// to rot.
    #[test]
    fn epaint_default_still_lacks_hack_in_proportional() {
        let stock = egui::FontDefinitions::default();
        let proportional = stock.families.get(&FontFamily::Proportional).unwrap();
        assert_eq!(
            proportional.first().map(String::as_str),
            Some("Ubuntu-Light"),
            "epaint's default proportional face changed; revisit the insert index"
        );
        assert!(
            !proportional.iter().any(|f| f == "Hack"),
            "epaint now ships Hack in Proportional; this fallback is redundant, delete it"
        );
    }

    /// Whatever the machine has or lacks, the chains are built and the
    /// proportional family is never empty. This is the regression guard for
    /// the bug where `set_fonts` lived inside the emoji success branch and was
    /// skipped entirely when no emoji font was found.
    #[test]
    fn definitions_are_built_regardless_of_system_fonts() {
        let fonts = build_font_definitions();
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            let chain = fonts.families.get(&family).expect("family exists");
            assert!(!chain.is_empty(), "{family:?} chain is empty");
            for name in chain {
                assert!(
                    fonts.font_data.contains_key(name),
                    "{family:?} names {name} but no font data was registered for it"
                );
            }
        }
    }

    /// A missing system font must not stop the chain being installed. This is
    /// the regression guard for the bug where set_fonts lived inside the emoji
    /// success branch and was skipped entirely when no emoji font was found.
    #[test]
    fn read_first_font_is_none_for_missing_paths_and_does_not_panic() {
        let nowhere = vec![
            std::path::PathBuf::from("/definitely/not/a/font/one.ttf"),
            std::path::PathBuf::from("/definitely/not/a/font/two.ttc"),
        ];
        assert!(read_first_font(&nowhere, "system_cjk").is_none());
    }

    /// Both probes must offer candidates on whatever platform the tests run
    /// on, or the fallback silently cannot fire there.
    #[test]
    fn both_probes_offer_candidates_on_this_platform() {
        assert!(!platform_emoji_paths().is_empty(), "no emoji candidates for this platform");
        let groups = platform_cjk_groups();
        assert!(!groups.is_empty(), "no CJK candidates for this platform");
        for (group, candidates) in &groups {
            assert!(group.starts_with("system_"), "{group}: system faces are named system_* (the bundled-only test drops them by that)");
            assert!(!candidates.is_empty(), "{group} has no candidates");
        }
    }

    /// EVERY WORD THE APP SHIPS DRAWS ON WINDOWS (2026-12-06). The real chains this PC builds draw
    /// every character of every translation in data/i18n/: Yu Gothic alone left 26 of zh.json's 76
    /// distinct hanzi as boxes (简, 设, 编, 问, 题 ...), so Windows installs a face per need
    /// (`platform_cjk_groups`). Windows only: the faces are the machine's own, and Linux CI has no
    /// CJK font to read.
    ///
    /// Seen red 2026-12-06 with the old single-face reading.
    #[cfg(target_os = "windows")]
    #[test]
    fn every_translation_draws_with_this_windows_pcs_fonts() {
        let ctx = egui::Context::default();
        ctx.set_fonts(build_font_definitions());
        let _ = ctx.run(egui::RawInput::default(), |_| {});
        let dir = concat!(env!("HUMANITY_REPO_ROOT"), "/data/i18n");
        let mut checked = 0;
        for entry in std::fs::read_dir(dir).expect("data/i18n is in the repo") {
            let path = entry.expect("a readable entry").path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("a translation reads");
            let mut chars: Vec<char> = text.chars().filter(|c| !c.is_control() && *c != '\u{25FB}').collect();
            chars.sort_unstable();
            chars.dedup();
            let missing: String = ctx.fonts(|f| chars.iter().filter(|c| !f.has_glyph(&egui::FontId::proportional(14.0), **c)).collect());
            assert!(missing.is_empty(), "{}: {} characters have no glyph on this PC: {missing}", path.display(), missing.chars().count());
            checked += 1;
        }
        assert!(checked >= 2, "the translations were read ({checked})");
    }

    /// EVERY CONTEXT BORROWS ONE COPY OF THE FONT FILES (stutter survey 2, 2026-10-31). Each wall
    /// screen's context copied the system CJK and emoji files (owned bytes, which egui copies again
    /// on a context's first frame to parse them), the bulk of every screen's first-frame cost
    /// before its page drew anything. With reuse on, two contexts' definitions are the same
    /// borrowed bytes, and they are the very fonts and chains a context built afresh gets (the Dev
    /// page's switch off), byte for byte.
    ///
    /// Seen red 2026-10-31 with `font_definitions` building afresh whatever the switch said (as
    /// before): "system_cjk is a copy of its own".
    #[test]
    fn every_context_borrows_one_copy_of_the_font_files() {
        let (a, b) = (font_definitions(true), font_definitions(true));
        for (name, data) in &a.font_data {
            assert!(matches!(data.font, std::borrow::Cow::Borrowed(_)), "{name} is a copy of its own");
            assert_eq!(data.font.as_ptr(), b.font_data[name].font.as_ptr(), "{name}: two contexts read one copy of its bytes");
        }
        let fresh = font_definitions(false);
        assert_eq!(fresh.families, a.families, "the same fallback chains");
        assert_eq!(fresh.font_data.keys().collect::<Vec<_>>(), a.font_data.keys().collect::<Vec<_>>(), "the same fonts");
        for (name, data) in &fresh.font_data {
            let shared = &a.font_data[name];
            assert!(*data.font == *shared.font, "{name}: the same bytes");
            assert_eq!((data.index, data.tweak), (shared.index, shared.tweak), "{name}: the same face and tweak");
        }
    }

    /// EVERY EMOJI HAS A GLYPH IN THE FONTS THE APP SHIPS (2026-12-05). Android's own emoji font is
    /// colour bitmaps egui cannot read, so on a phone the system fonts add nothing, and an emoji the
    /// bundled faces lack draws as an empty box wherever it is not a picture (a character typed in
    /// its text look, or any emoji while the pack is missing). So every character that starts one of
    /// the pack's pictures (all of Unicode 17.0's emoji, and OpenMoji's extras) must have a glyph in
    /// both chains with the system fonts taken out. A real egui `Fonts`, not a reading of the cmaps,
    /// so the check is what egui itself resolves.
    ///
    /// Seen red 2026-12-05 before OpenMoji Black was installed: "Proportional: 896 of the pack's
    /// 1872 first characters have no glyph in the bundled fonts".
    #[test]
    fn bundled_fonts_draw_every_emoji_the_pack_has() {
        let mut defs = build_font_definitions();
        for chain in defs.families.values_mut() {
            chain.retain(|name| !name.starts_with("system_"));
        }
        let ctx = egui::Context::default();
        ctx.set_fonts(defs);
        let _ = ctx.run(egui::RawInput::default(), |_| {});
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
        // U+25FB (white medium square) is egui's own replacement glyph, and `has_glyph` compares
        // against that glyph, so it answers false for U+25FB whatever the fonts hold (epaint
        // 0.31.1 text/font.rs, its own TODO). A bundled face does draw it: egui found it there
        // to use as the replacement.
        firsts.retain(|c| *c != '\u{25FB}');
        assert!(firsts.len() > 1_000, "the pack's names were read ({} first characters)", firsts.len());
        for font_id in [egui::FontId::proportional(14.0), egui::FontId::monospace(14.0)] {
            let missing: Vec<String> = ctx.fonts(|f| {
                firsts.iter().filter(|c| !f.has_glyph(&font_id, **c)).map(|c| format!("U+{:04X}", *c as u32)).collect()
            });
            assert!(
                missing.is_empty(),
                "{:?}: {} of the pack's {} first characters have no glyph in the bundled fonts, e.g. {:?}",
                font_id.family,
                missing.len(),
                firsts.len(),
                &missing[..missing.len().min(12)]
            );
        }
    }

    /// OpenMoji Black only fills gaps: in both chains it comes after every face egui bundles (so
    /// every glyph drawn before it arrived is drawn the same) and before the system fonts (so the
    /// phone and the desktop draw the same glyph for a gap, instead of the desktop using Segoe UI
    /// Emoji).
    #[test]
    fn openmoji_black_comes_after_eguis_faces_and_before_the_system_fonts() {
        let fonts = build_font_definitions();
        let stock = egui::FontDefinitions::default();
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            let chain = &fonts.families[&family];
            let at = chain
                .iter()
                .position(|f| f == "OpenMojiBlack")
                .unwrap_or_else(|| panic!("{family:?} has no OpenMoji Black"));
            for face in &stock.families[&family] {
                let i = chain.iter().position(|f| f == face).unwrap_or_else(|| panic!("{family:?} lost egui's {face}"));
                assert!(i < at, "{family:?}: egui's {face} must come before OpenMoji Black");
            }
            for (i, name) in chain.iter().enumerate() {
                if name.starts_with("system_") {
                    assert!(i > at, "{family:?}: {name} must come after OpenMoji Black");
                }
            }
        }
    }
}
