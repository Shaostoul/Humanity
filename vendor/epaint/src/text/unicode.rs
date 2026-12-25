/// Code points that will always be invisible (zero width).
///
/// See also `FontFace::ignore_character`.
#[inline]
pub(super) fn invisible_char(c: char) -> bool {
    if c == '\r' {
        // A character most vile and pernicious. Don't display it.
        return true;
    }

    // See https://github.com/emilk/egui/issues/336

    // From https://www.fileformat.info/info/unicode/category/Cf/list.htm

    // TODO(emilk): heed bidi characters

    matches!(
        c,
        '\u{200B}' // ZERO WIDTH SPACE
            | '\u{200C}' // ZERO WIDTH NON-JOINER
            | '\u{200D}' // ZERO WIDTH JOINER
            | '\u{200E}' // LEFT-TO-RIGHT MARK
            | '\u{200F}' // RIGHT-TO-LEFT MARK
            | '\u{202A}' // LEFT-TO-RIGHT EMBEDDING
            | '\u{202B}' // RIGHT-TO-LEFT EMBEDDING
            | '\u{202C}' // POP DIRECTIONAL FORMATTING
            | '\u{202D}' // LEFT-TO-RIGHT OVERRIDE
            | '\u{202E}' // RIGHT-TO-LEFT OVERRIDE
            | '\u{2060}' // WORD JOINER
            | '\u{2061}' // FUNCTION APPLICATION
            | '\u{2062}' // INVISIBLE TIMES
            | '\u{2063}' // INVISIBLE SEPARATOR
            | '\u{2064}' // INVISIBLE PLUS
            | '\u{2066}' // LEFT-TO-RIGHT ISOLATE
            | '\u{2067}' // RIGHT-TO-LEFT ISOLATE
            | '\u{2068}' // FIRST STRONG ISOLATE
            | '\u{2069}' // POP DIRECTIONAL ISOLATE
            | '\u{206A}' // INHIBIT SYMMETRIC SWAPPING
            | '\u{206B}' // ACTIVATE SYMMETRIC SWAPPING
            | '\u{206C}' // INHIBIT ARABIC FORM SHAPING
            | '\u{206D}' // ACTIVATE ARABIC FORM SHAPING
            | '\u{206E}' // NATIONAL DIGIT SHAPES
            | '\u{206F}' // NOMINAL DIGIT SHAPES
            | '\u{FEFF}' // ZERO WIDTH NO-BREAK SPACE
    )
}

/// Whitespace where a line may be broken.
///
/// Excludes the no-break spaces, which are used e.g. as thousands separators (`1\u{202F}234`).
#[inline]
pub(super) fn is_breaking_space(c: char) -> bool {
    c.is_whitespace()
        && !matches!(
            c,
            '\u{00A0}' // NO-BREAK SPACE
            | '\u{2007}' // FIGURE SPACE
            | '\u{202F}' // NARROW NO-BREAK SPACE
        )
}

#[inline]
pub(super) fn is_cjk_ideograph(c: char) -> bool {
    ('\u{4E00}' <= c && c <= '\u{9FFF}')
        || ('\u{3400}' <= c && c <= '\u{4DBF}')
        || ('\u{2B740}' <= c && c <= '\u{2B81F}')
}

#[inline]
pub(super) fn is_kana(c: char) -> bool {
    ('\u{3040}' <= c && c <= '\u{309F}') // Hiragana block
        || ('\u{30A0}' <= c && c <= '\u{30FF}') // Katakana block
}

#[inline]
pub(super) fn is_cjk(c: char) -> bool {
    // TODO(bigfarts): Add support for Korean Hangul.
    is_cjk_ideograph(c) || is_kana(c)
}

#[inline]
pub(super) fn is_cjk_break_allowed(c: char) -> bool {
    // See: https://en.wikipedia.org/wiki/Line_breaking_rules_in_East_Asian_languages#Characters_not_permitted_on_the_start_of_a_line.
    !")]｝〕〉》」』】〙〗〟'\"｠»ヽヾーァィゥェォッャュョヮヵヶぁぃぅぇぉっゃゅょゎゕゖㇰㇱㇲㇳㇴㇵㇶㇷㇸㇹㇺㇻㇼㇽㇾㇿ々〻‐゠–〜?!‼⁇⁈⁉・、:;,。.！％），．：；？］”’…".contains(c)
        // HumanityOS patch (Chinese row ends, vendor/README.md): the interpunct inside a foreign name
        // and the slash belong to what stands before them (W3C, Requirements for Chinese Text Layout).
        && !"·/／".contains(c)
}

/// HumanityOS patch (Chinese row ends, vendor/README.md): an opening quotation mark or bracket, which
/// belongs to what follows it, so a row never ends with one.
#[inline]
pub(super) fn is_opening_mark(c: char) -> bool {
    "“‘（《〈「『【〔〖〘〚［｛｟".contains(c)
}

/// Returns `true` if the character is a Unicode combining mark (categories Mn, Mc, Me).
///
/// These characters modify the preceding base character and should not be
/// rendered as standalone replacement glyphs when the shaper can't handle them.
#[inline]
pub(super) fn is_combining_mark(c: char) -> bool {
    use unicode_general_category::{GeneralCategory, get_general_category};
    matches!(
        get_general_category(c),
        GeneralCategory::NonspacingMark
            | GeneralCategory::SpacingMark
            | GeneralCategory::EnclosingMark
    )
}

/// HumanityOS patch (text spacing, vendor/README.md): a script whose letters are joined, so room put
/// between them would tear the word apart (CSS Text 3, 8.2.1: "cursive scripts").
pub(super) fn is_cursive(c: char) -> bool {
    matches!(c,
        '\u{0600}'..='\u{077F}' // Arabic, Syriac, Arabic Supplement
        | '\u{07C0}'..='\u{07FF}' // N'Ko
        | '\u{0840}'..='\u{08FF}' // Mandaic, Syriac Supplement, Arabic Extended
        | '\u{1800}'..='\u{18AF}' // Mongolian
        | '\u{A840}'..='\u{A87F}' // Phags-pa
        | '\u{FB50}'..='\u{FDFF}' // Arabic Presentation Forms-A
        | '\u{FE70}'..='\u{FEFE}' // Arabic Presentation Forms-B
        | '\u{10D00}'..='\u{10D3F}' // Hanifi Rohingya
        | '\u{10F30}'..='\u{10FAF}' // Sogdian, Old Uyghur
        | '\u{1E900}'..='\u{1E95F}' // Adlam
    )
}
