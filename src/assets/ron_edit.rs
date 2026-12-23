//! Comment-preserving targeted-field RON value rewriter.
//!
//! WHY this exists (docs/design/artificial-planet.md, "In-game tuning"): the
//! Planet Tuner dev page must write single field values back into
//! data/planets/<id>.ron. Files like earth.ron carry extensive hand-written,
//! load-bearing comments (why the cloud coverage is 0.42, how the relief
//! exaggeration was derived, where the heightmap came from). Reserializing
//! the whole PlanetDef struct through `ron::ser` would destroy every one of
//! those comments, so instead we locate the ONE field's value span in the
//! raw text and splice in the new value, leaving every other byte of the
//! file exactly as the author wrote it.
//!
//! Scope: TOP-LEVEL fields only, meaning fields at depth 1 inside the
//! outermost parens of a RON struct literal. A nested field with the same
//! name (e.g. a `gravity` inside `core: Some((gravity: ...))`) is never
//! matched, because while scanning another field's value we only track
//! delimiter depth and never look for field names.
//!
//! The scanner walks the text byte by byte with explicit string / char /
//! comment states and a delimiter depth counter. It deliberately does NOT
//! use regexes: a regex cannot know whether "gravity:" sits in code, in a
//! comment, or inside a string literal, and earth.ron's comments mention
//! field names all over the place.
//!
//! Appending a MISSING field is out of scope for this increment: a missing
//! field returns a clear error and the caller decides what to do.
//!
//! Corruption safety is layered (review fix, 2026-08-12): the replacement
//! text is checked structurally AND parsed standalone as one RON value, and
//! the fully spliced result is parsed again before it is returned, so no
//! code path can hand back a file that no longer loads.
//!
//! Std plus the `ron` crate (for the validation parses); `ron` is an
//! unconditional dependency of every feature set, so this module still
//! compiles identically under `native` and `relay` (the relay never calls
//! it, but keeping it ungated means `cargo check --features relay
//! --no-default-features` proves it builds everywhere, matching how
//! `terrain` and the other pure-data modules work).

use std::fmt;

/// Everything that can go wrong while locating or replacing a field value.
/// Byte offsets (where present) point into the ORIGINAL text so a caller
/// (or a future in-app editor) can show the user exactly where the problem
/// is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RonEditError {
    /// No outermost `(` struct body was found. The file is not a RON struct
    /// literal (or is empty / all comments).
    NoStructBody,
    /// The requested field does not exist at the top level. Appending is
    /// the caller's decision, not ours (see module docs).
    FieldNotFound(String),
    /// The text stopped making sense as a RON struct at this byte offset.
    /// `what` says what the scanner expected to see.
    Malformed { at: usize, what: &'static str },
    /// A string, char, block comment, or the struct body itself ran off the
    /// end of the file without closing.
    Unterminated { at: usize, what: &'static str },
    /// The field exists but has no value between the `:` and the next
    /// separator (e.g. `gravity: ,`). Nothing sensible to replace.
    EmptyValue(String),
    /// The replacement text handed to `set_top_level_field` would corrupt
    /// the file if spliced in (unbalanced delimiters, a line comment that
    /// would swallow the following comma, several values instead of one).
    /// Rejecting here keeps a buggy tuner UI from destroying a data file.
    InvalidReplacement(&'static str),
    /// The replacement text passed the structural scan but is not exactly
    /// one parseable RON value per ron itself ("1.0 2.0", "not a number",
    /// "x: 1" all land here). Carries ron's own parse message so a tuner
    /// UI can show the user what the parser choked on.
    NotOneRonValue(String),
    /// The fully spliced RESULT no longer parses as RON. The replacement
    /// validation is supposed to make this unreachable, but "supposed to"
    /// is not a guarantee a data file should rest on: this variant exists
    /// so NO code path can ever hand back a corrupt file. Carries ron's
    /// parse message for diagnosis.
    ResultUnparseable(String),
    /// The text begins with a UTF-8 byte order mark (U+FEFF). RON tooling
    /// never writes one; the usual culprit on this project is PowerShell's
    /// Set-Content (a documented incident source, see the CLAUDE.md
    /// gotchas). Named explicitly instead of falling out as the puzzling
    /// generic NoStructBody so the tuner can show an actionable message.
    LeadingBom,
}

impl fmt::Display for RonEditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RonEditError::NoStructBody => {
                write!(f, "no outermost ( ... ) RON struct body found")
            }
            RonEditError::FieldNotFound(name) => {
                write!(f, "top-level field '{name}' not found")
            }
            RonEditError::Malformed { at, what } => {
                write!(f, "malformed RON at byte {at}: {what}")
            }
            RonEditError::Unterminated { at, what } => {
                write!(f, "unterminated {what} starting at byte {at}")
            }
            RonEditError::EmptyValue(name) => {
                write!(f, "field '{name}' has an empty value")
            }
            RonEditError::InvalidReplacement(why) => {
                write!(f, "replacement value rejected: {why}")
            }
            RonEditError::NotOneRonValue(why) => {
                write!(f, "replacement is not exactly one RON value: {why}")
            }
            RonEditError::ResultUnparseable(why) => {
                write!(
                    f,
                    "internal error: the rewritten file would not parse as RON \
                     (nothing was written): {why}"
                )
            }
            RonEditError::LeadingBom => {
                write!(
                    f,
                    "file starts with a UTF-8 BOM (U+FEFF), most likely added by \
                     PowerShell Set-Content; rewrite the file without a BOM"
                )
            }
        }
    }
}

impl std::error::Error for RonEditError {}

/// Byte offsets of one field's VALUE inside the original text: the value
/// starts at `value_start` (the first code byte after the `:`, past any
/// whitespace and comments) and ends at `value_end` (one past the last code
/// byte, so trailing whitespace and same-line comments before the comma stay
/// OUTSIDE the span and therefore survive a rewrite).
///
/// Offsets always land on ASCII delimiters or value characters, so slicing
/// the text with them is UTF-8 safe even when comments contain multibyte
/// characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldSpan {
    pub value_start: usize,
    pub value_end: usize,
}

impl FieldSpan {
    /// The value text itself, for tests and diff displays.
    pub fn slice<'a>(&self, text: &'a str) -> &'a str {
        &text[self.value_start..self.value_end]
    }
}

/// Replace the VALUE of one top-level field, preserving every byte outside
/// the value span: comments, indentation, trailing commas, and same-line
/// comments after the value all survive untouched.
///
/// `new_value` must be exactly one RON value (it is validated before the
/// splice, see `validate_replacement`). Multi-line values are fine.
pub fn set_top_level_field(
    ron_text: &str,
    field: &str,
    new_value: &str,
) -> Result<String, RonEditError> {
    validate_replacement(new_value)?;
    let span = get_top_level_field_span(ron_text, field)?;
    // Splice: prefix + new value + suffix. Nothing else is rebuilt, which is
    // the entire point of this module.
    let mut out = String::with_capacity(
        ron_text.len() - (span.value_end - span.value_start) + new_value.len(),
    );
    out.push_str(&ron_text[..span.value_start]);
    out.push_str(new_value);
    out.push_str(&ron_text[span.value_end..]);
    // Belt and braces: the WHOLE result must still parse as RON before we
    // hand it back. validate_replacement plus the span logic should make a
    // failure here impossible, but this module's one job is "never corrupt
    // a data file", so the promise is enforced at the exit, not assumed.
    // ron::Value accepts every shape the shipped planet files use, bare
    // Some/None included (they deserialize to ron::Value::Option; verified
    // empirically against ron 0.8, still so on 0.12 since 2026-12-07, and
    // locked by the tests below). The parse
    // cost is microseconds on files this size, and this runs only when a
    // human moves a tuner slider, never per frame.
    if let Err(e) = ron::from_str::<ron::Value>(&out) {
        return Err(RonEditError::ResultUnparseable(e.to_string()));
    }
    Ok(out)
}

/// Set a top-level field, APPENDING it when the file does not have it yet
/// (the Planet Tuner case: most planet RONs omit serde-defaulted fields
/// like `breathable` or `gravity_curve`, and flipping those is the whole
/// point of the tuner). Same validation guarantees as the two halves it
/// composes.
pub fn set_or_append_top_level_field(
    ron_text: &str,
    field: &str,
    new_value: &str,
) -> Result<String, RonEditError> {
    match set_top_level_field(ron_text, field, new_value) {
        Err(RonEditError::FieldNotFound(_)) => append_top_level_field(ron_text, field, new_value),
        other => other,
    }
}

/// Append `field: value,` as a new line after the LAST existing top-level
/// field (or right after the opening paren when the struct is empty).
/// Refuses a field that already exists (use set for that), validates the
/// value the same way set does, and re-parses the whole result before
/// returning, so this can no more corrupt a file than the rewriter can.
pub fn append_top_level_field(
    ron_text: &str,
    field: &str,
    new_value: &str,
) -> Result<String, RonEditError> {
    validate_replacement(new_value)?;
    if get_top_level_field_span(ron_text, field).is_ok() {
        // Appending a duplicate would leave two definitions; RON would even
        // parse it (last wins), which makes it exactly the kind of silent
        // near-miss this module exists to refuse.
        return Err(RonEditError::InvalidReplacement(
            "field already exists; use set_top_level_field",
        ));
    }
    let fields = top_level_fields(ron_text)?;
    // Insert point: end of the line containing the last field's value
    // (skipping its trailing comma and any same-line comment). For an
    // empty struct, right after the opening paren's line instead.
    let after = match fields.last() {
        Some((_, span)) => span.value_end,
        None => {
            // walk_top_level_fields already proved an outer '(' exists;
            // find it the same way (first non-ws, non-comment byte).
            let bytes = ron_text.as_bytes();
            let mut i = 0;
            let mut in_line_comment = false;
            while i < bytes.len() {
                let b = bytes[i];
                if in_line_comment {
                    if b == b'\n' {
                        in_line_comment = false;
                    }
                } else if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
                    in_line_comment = true;
                } else if b == b'(' {
                    break;
                }
                i += 1;
            }
            i + 1
        }
    };
    // Advance to just past the end of that line, so the new field starts on
    // a fresh line and never disturbs a same-line trailing comment.
    let rest = &ron_text[after..];
    let line_end = rest.find('\n').map(|p| after + p + 1).unwrap_or(ron_text.len());
    // Match the file's field indentation (the shipped planet files use 4
    // spaces); derive it from the last field's line when there is one.
    let indent = fields
        .last()
        .map(|(_, span)| {
            let line_start = ron_text[..span.value_start]
                .rfind('\n')
                .map(|p| p + 1)
                .unwrap_or(0);
            ron_text[line_start..]
                .chars()
                .take_while(|c| *c == ' ')
                .count()
        })
        .unwrap_or(4);
    let mut out = String::with_capacity(ron_text.len() + field.len() + new_value.len() + 8);
    out.push_str(&ron_text[..line_end]);
    out.push_str(&" ".repeat(indent));
    out.push_str(field);
    out.push_str(": ");
    out.push_str(new_value);
    out.push_str(",\n");
    out.push_str(&ron_text[line_end..]);
    if let Err(e) = ron::from_str::<ron::Value>(&out) {
        return Err(RonEditError::ResultUnparseable(e.to_string()));
    }
    Ok(out)
}

/// Set fields of ONE entry of a file that is a map of structs,
/// `{ "fire": ( ... ), "smoke": ( ... ) }` (data/particles.ron, 2026-12-22: an effect saved from its
/// stand on the street). Every byte outside the values written stays as it was: the other entries, the
/// notes, the entry's own notes. A field the entry does not have yet is added at its end, as
/// `set_or_append_top_level_field` does, and the whole result has to parse before it is handed back.
pub fn set_map_entry_fields(
    ron_text: &str,
    key: &str,
    fields: &[(&str, String)],
) -> Result<String, RonEditError> {
    let span = map_entry_span(ron_text, key)?;
    let mut entry = span.slice(ron_text).to_string();
    for (field, value) in fields {
        entry = set_or_append_top_level_field(&entry, field, value)?;
    }
    let mut out = String::with_capacity(ron_text.len() + entry.len());
    out.push_str(&ron_text[..span.value_start]);
    out.push_str(&entry);
    out.push_str(&ron_text[span.value_end..]);
    if let Err(e) = ron::from_str::<ron::Value>(&out) {
        return Err(RonEditError::ResultUnparseable(e.to_string()));
    }
    Ok(out)
}

/// Set fields of the `n`th item of a list of structs at the top of the file,
/// `( layers: [ Light( ... ), Sound( ... ) ] )` (data/effects/*.ron, 2026-12-22: an effect saved from
/// its stand on the street). The other items and every note stay as they were. A field the item does
/// not have yet is added at its end: on a line of its own, or behind the last one where the item is
/// written on one line. The whole result has to parse before it is handed back.
pub fn set_list_item_fields(
    ron_text: &str,
    list: &str,
    n: usize,
    fields: &[(&str, String)],
) -> Result<String, RonEditError> {
    let span = list_item_span(ron_text, list, n)?;
    let mut item = span.slice(ron_text).to_string();
    for (field, value) in fields {
        item = match set_top_level_field(&item, field, value) {
            Err(RonEditError::FieldNotFound(_)) => {
                let last = top_level_fields(&item)?.last().map(|(_, s)| s.value_end);
                match last {
                    Some(end) if !item[end..].contains('\n') => {
                        validate_replacement(value)?;
                        format!("{}, {field}: {value}{}", &item[..end], &item[end..])
                    }
                    _ => append_top_level_field(&item, field, value)?,
                }
            }
            other => other?,
        };
    }
    let out = format!("{}{item}{}", &ron_text[..span.value_start], &ron_text[span.value_end..]);
    if let Err(e) = ron::from_str::<ron::Value>(&out) {
        return Err(RonEditError::ResultUnparseable(e.to_string()));
    }
    Ok(out)
}

/// Where the `n`th item of the top-level list `list` stands. The list may be in a name's brackets,
/// `still: Instead([ ... ])`.
fn list_item_span(ron_text: &str, list: &str, n: usize) -> Result<FieldSpan, RonEditError> {
    let whole = get_top_level_field_span(ron_text, list)?;
    // The scanner reads from the list's start to the file's end; the list's own ']' stops it.
    let mut s = Scanner::new(ron_text);
    s.pos = whole.value_start;
    if s.peek().is_some_and(|b| b.is_ascii_alphabetic()) {
        while s.peek().is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_') {
            s.pos += 1;
        }
        s.skip_trivia()?;
        if s.peek() == Some(b'(') {
            s.pos += 1;
            s.skip_trivia()?;
        }
    }
    if s.peek() != Some(b'[') {
        return Err(RonEditError::Malformed { at: s.pos, what: "expected a list, [ ... ]" });
    }
    s.pos += 1;
    for i in 0.. {
        s.skip_trivia()?;
        if s.peek() == Some(b']') {
            break;
        }
        let value_start = s.pos;
        let value_end = s.scan_value_end(b']')?;
        if i == n {
            return Ok(FieldSpan { value_start, value_end });
        }
        if s.peek() == Some(b',') {
            s.pos += 1;
        }
    }
    Err(RonEditError::FieldNotFound(format!("{list}, item {}", n + 1)))
}

/// Where the value of the entry `"key"` stands in a file that is one map.
fn map_entry_span(ron_text: &str, key: &str) -> Result<FieldSpan, RonEditError> {
    if ron_text.starts_with('\u{feff}') {
        return Err(RonEditError::LeadingBom);
    }
    let mut s = Scanner::new(ron_text);
    s.skip_trivia()?;
    if s.peek() != Some(b'{') {
        return Err(RonEditError::Malformed { at: s.pos, what: "expected a map, { ... }" });
    }
    s.pos += 1;
    let quoted = format!("{key:?}");
    loop {
        s.skip_trivia()?;
        match s.peek() {
            None => return Err(RonEditError::Unterminated { at: s.pos, what: "map" }),
            Some(b'}') => return Err(RonEditError::FieldNotFound(key.to_string())),
            Some(b'"') => {}
            Some(_) => return Err(RonEditError::Malformed { at: s.pos, what: "expected a quoted entry name" }),
        }
        let name_at = s.pos;
        s.skip_string()?;
        let name = &ron_text[name_at..s.pos];
        s.skip_trivia()?;
        if s.peek() != Some(b':') {
            return Err(RonEditError::Malformed { at: s.pos, what: "expected ':' after the entry's name" });
        }
        s.pos += 1;
        s.skip_trivia()?;
        let value_start = s.pos;
        let value_end = s.scan_value_end(b'}')?;
        if name == quoted {
            return Ok(FieldSpan { value_start, value_end });
        }
        if s.peek() == Some(b',') {
            s.pos += 1;
        }
    }
}

/// Locate the value span of one top-level field. Errors if the field is
/// missing (the caller decides whether to append; we never guess).
pub fn get_top_level_field_span(
    ron_text: &str,
    field: &str,
) -> Result<FieldSpan, RonEditError> {
    let mut found: Option<FieldSpan> = None;
    let stopped_early = walk_top_level_fields(ron_text, |name, span| {
        if name == field {
            found = Some(span);
            true // stop walking
        } else {
            false
        }
    })?;
    match found {
        Some(span) => {
            // The walker only stops early when the visitor said so, and the
            // visitor only says so after recording the span.
            debug_assert!(stopped_early);
            Ok(span)
        }
        None => Err(RonEditError::FieldNotFound(field.to_string())),
    }
}

/// Every top-level field in document order, with its value span. Falls out
/// of the same walker; the future Planet Tuner uses it to enumerate what is
/// tunable, and the tests use it to prove untouched fields stay byte
/// identical after a rewrite.
pub fn top_level_fields(ron_text: &str) -> Result<Vec<(String, FieldSpan)>, RonEditError> {
    let mut fields = Vec::new();
    walk_top_level_fields(ron_text, |name, span| {
        fields.push((name.to_string(), span));
        false // keep walking
    })?;
    Ok(fields)
}

// ---------------------------------------------------------------------------
// The walker
// ---------------------------------------------------------------------------

/// Core walk: find the outermost struct parens, then visit each depth-1
/// `name: value` pair in order. The visitor returns true to stop early
/// (found what it wanted). Returns Ok(true) when stopped early, Ok(false)
/// when the whole body was walked.
fn walk_top_level_fields(
    ron_text: &str,
    mut visit: impl FnMut(&str, FieldSpan) -> bool,
) -> Result<bool, RonEditError> {
    // A UTF-8 BOM is invisible in most editors but is NOT whitespace to the
    // scanner, so it used to fall out as the generic (and puzzling)
    // NoStructBody. PowerShell's Set-Content adds one silently, and that is
    // a documented incident source on this repo, so name the real problem
    // up front. Every public entry point funnels through this walk, so one
    // check covers them all.
    if ron_text.starts_with('\u{feff}') {
        return Err(RonEditError::LeadingBom);
    }
    let mut s = Scanner::new(ron_text);
    s.skip_trivia()?;
    // RON allows an optional struct name before the parens
    // (`PlanetDef( ... )`); none of our data files use one, but skipping an
    // identifier here costs nothing and keeps the walker general.
    let _ = s.read_identifier();
    s.skip_trivia()?;
    if s.peek() != Some(b'(') {
        return Err(RonEditError::NoStructBody);
    }
    s.pos += 1; // now inside the struct body: depth 1, where fields live

    loop {
        s.skip_trivia()?;
        match s.peek() {
            None => {
                return Err(RonEditError::Unterminated { at: s.pos, what: "struct body" })
            }
            Some(b')') => return Ok(false), // body closed, walk complete
            _ => {}
        }
        let name_at = s.pos;
        let name = s.read_identifier().ok_or(RonEditError::Malformed {
            at: name_at,
            what: "expected a field name",
        })?;
        s.skip_trivia()?;
        if s.peek() != Some(b':') {
            return Err(RonEditError::Malformed {
                at: s.pos,
                what: "expected ':' after field name",
            });
        }
        s.pos += 1; // consume ':'
        s.skip_trivia()?; // value_start lands PAST comments, so `x: /* c */ 5`
                          // keeps its comment on a rewrite
        let value_start = s.pos;
        let value_end = s.scan_value_end(b')')?;
        if value_end == value_start {
            return Err(RonEditError::EmptyValue(name.to_string()));
        }
        if visit(name, FieldSpan { value_start, value_end }) {
            return Ok(true);
        }
        // scan_value_end leaves pos ON the terminator: a ',' (consume it and
        // continue) or the body's ')' (leave it; the next loop iteration
        // sees it and finishes the walk).
        if s.peek() == Some(b',') {
            s.pos += 1;
        }
    }
}

/// Reject replacement text that would corrupt the file when spliced into a
/// value span. TWO layers (the second added by review fix 2026-08-12: the
/// scan alone accepted "1.0 2.0", "not a number", and "x: 1", all of which
/// produced files that no longer parsed).
///
/// Layer 1, structural scan: catches the shapes whose danger is CONTEXTUAL,
/// meaning they can be fine standalone yet still break the file at the
/// splice point, and gives each a precise message:
/// - unbalanced delimiters (half a tuple): the file stops parsing;
/// - a depth-0 comma (two values): silently injects an extra field slot;
/// - a line comment: the splice puts the file's own ',' AFTER the '//', so
///   the comment swallows the comma and the file stops parsing. Block
///   comments are fine because they self-terminate.
/// - empty / all-whitespace: nothing to write.
///
/// Layer 2, real parse: the text must be exactly ONE RON value per
/// `ron::from_str::<ron::Value>`. The scan cannot know that "1.0 2.0" is
/// two numbers or that "x: 1" is a field pair; the real parser can. ron 0.8
/// (and 0.12, since 2026-12-07) parses every legitimate shape the tuner writes, including bare `None`
/// and `Some(...)` (they deserialize to `ron::Value::Option` directly, no
/// wrapping needed; verified empirically and locked by tests). Note this
/// validates PARSEABILITY only, not the field's expected type: a wrong
/// type still leaves a loadable file and surfaces as a clear deserialize
/// error at the next reload, which is the caller's problem to present.
fn validate_replacement(new_value: &str) -> Result<(), RonEditError> {
    let mut s = Scanner::new(new_value);
    let mut depth: usize = 0;
    let mut saw_code = false;
    loop {
        match s.peek() {
            None => break,
            Some(b) if b.is_ascii_whitespace() => s.pos += 1,
            Some(b'/') if s.peek_at(1) == Some(b'/') => {
                return Err(RonEditError::InvalidReplacement(
                    "line comments in a replacement value would comment out the \
                     following separator; use /* ... */ instead",
                ));
            }
            Some(b'/') if s.peek_at(1) == Some(b'*') => {
                s.skip_block_comment().map_err(|_| {
                    RonEditError::InvalidReplacement("unterminated block comment")
                })?;
            }
            Some(b'"') => {
                s.skip_string().map_err(|_| {
                    RonEditError::InvalidReplacement("unterminated string literal")
                })?;
                saw_code = true;
            }
            Some(b'\'') => {
                s.skip_char_literal().map_err(|_| {
                    RonEditError::InvalidReplacement("unterminated char literal")
                })?;
                saw_code = true;
            }
            Some(b'r') if s.raw_string_hashes().is_some() => {
                let hashes = s.raw_string_hashes().unwrap();
                s.skip_raw_string(hashes).map_err(|_| {
                    RonEditError::InvalidReplacement("unterminated raw string")
                })?;
                saw_code = true;
            }
            Some(b'(') | Some(b'[') | Some(b'{') => {
                depth += 1;
                s.pos += 1;
                saw_code = true;
            }
            Some(b')') | Some(b']') | Some(b'}') => {
                if depth == 0 {
                    return Err(RonEditError::InvalidReplacement(
                        "unbalanced closing delimiter",
                    ));
                }
                depth -= 1;
                s.pos += 1;
                saw_code = true;
            }
            Some(b',') if depth == 0 => {
                return Err(RonEditError::InvalidReplacement(
                    "top-level comma: a replacement must be exactly one value",
                ));
            }
            Some(_) => {
                s.pos += 1;
                saw_code = true;
            }
        }
    }
    if depth != 0 {
        return Err(RonEditError::InvalidReplacement("unclosed opening delimiter"));
    }
    if !saw_code {
        return Err(RonEditError::InvalidReplacement("empty replacement value"));
    }
    // Layer 2: the text must actually BE one RON value (see the doc above).
    if let Err(e) = ron::from_str::<ron::Value>(new_value) {
        return Err(RonEditError::NotOneRonValue(e.to_string()));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// The byte scanner
// ---------------------------------------------------------------------------

/// Byte-wise scanner. Working on bytes (not chars) is deliberate and safe:
/// every character the scanner REACTS to (quotes, slashes, brackets, comma,
/// colon) is ASCII, and UTF-8 guarantees no multibyte sequence contains an
/// ASCII byte, so multibyte text inside comments and strings just streams
/// through the `Some(_)` arms untouched. All produced offsets therefore sit
/// on character boundaries.
struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(text: &'a str) -> Self {
        Scanner { bytes: text.as_bytes(), pos: 0 }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.pos + offset).copied()
    }

    /// Skip whitespace, line comments, and (nested) block comments. This is
    /// what makes field-name text inside comments invisible to the walker.
    fn skip_trivia(&mut self) -> Result<(), RonEditError> {
        loop {
            match self.peek() {
                Some(b) if b.is_ascii_whitespace() => self.pos += 1,
                Some(b'/') if self.peek_at(1) == Some(b'/') => self.skip_line_comment(),
                Some(b'/') if self.peek_at(1) == Some(b'*') => self.skip_block_comment()?,
                _ => return Ok(()),
            }
        }
    }

    /// Skip `// ...` to (not past) the newline; the newline is whitespace
    /// and the caller's loop picks it up. Reaching EOF is fine for a line
    /// comment.
    fn skip_line_comment(&mut self) {
        while let Some(b) = self.peek() {
            if b == b'\n' {
                return;
            }
            self.pos += 1;
        }
    }

    /// Skip `/* ... */`. RON block comments NEST (same rule as Rust), so a
    /// depth counter, not a substring search.
    fn skip_block_comment(&mut self) -> Result<(), RonEditError> {
        let start = self.pos;
        self.pos += 2; // consume the opening "/*"
        let mut depth = 1usize;
        while depth > 0 {
            match (self.peek(), self.peek_at(1)) {
                (Some(b'/'), Some(b'*')) => {
                    depth += 1;
                    self.pos += 2;
                }
                (Some(b'*'), Some(b'/')) => {
                    depth -= 1;
                    self.pos += 2;
                }
                (Some(_), _) => self.pos += 1,
                (None, _) => {
                    return Err(RonEditError::Unterminated { at: start, what: "block comment" })
                }
            }
        }
        Ok(())
    }

    /// Skip a `"..."` string, honoring backslash escapes so an embedded
    /// `\"` cannot fake the closing quote.
    fn skip_string(&mut self) -> Result<(), RonEditError> {
        let start = self.pos;
        self.pos += 1; // opening quote
        loop {
            match self.peek() {
                Some(b'\\') => self.pos += 2, // escape: skip the pair
                Some(b'"') => {
                    self.pos += 1;
                    return Ok(());
                }
                Some(_) => self.pos += 1,
                None => {
                    return Err(RonEditError::Unterminated { at: start, what: "string literal" })
                }
            }
        }
    }

    /// Skip a `'x'` char literal (RON has them; no lifetimes exist in RON so
    /// a single quote is always a char). Escapes handled like strings.
    fn skip_char_literal(&mut self) -> Result<(), RonEditError> {
        let start = self.pos;
        self.pos += 1; // opening quote
        loop {
            match self.peek() {
                Some(b'\\') => self.pos += 2,
                Some(b'\'') => {
                    self.pos += 1;
                    return Ok(());
                }
                Some(_) => self.pos += 1,
                None => {
                    return Err(RonEditError::Unterminated { at: start, what: "char literal" })
                }
            }
        }
    }

    /// If the scanner sits at the start of a raw string (`r"..."` or
    /// `r#"..."#` with any number of hashes), return the hash count.
    /// The previous byte must not be an identifier character, otherwise the
    /// 'r' is just the tail of a word like `color`.
    fn raw_string_hashes(&self) -> Option<usize> {
        if self.peek() != Some(b'r') {
            return None;
        }
        if self.pos > 0 {
            let prev = self.bytes[self.pos - 1];
            if prev == b'_' || prev.is_ascii_alphanumeric() {
                return None;
            }
        }
        let mut hashes = 0;
        while self.peek_at(1 + hashes) == Some(b'#') {
            hashes += 1;
        }
        if self.peek_at(1 + hashes) == Some(b'"') {
            Some(hashes)
        } else {
            None
        }
    }

    /// Skip a raw string whose hash count `raw_string_hashes` already
    /// measured. The closer is a quote followed by exactly that many hashes.
    fn skip_raw_string(&mut self, hashes: usize) -> Result<(), RonEditError> {
        let start = self.pos;
        self.pos += 1 + hashes + 1; // r + hashes + opening quote
        loop {
            match self.peek() {
                Some(b'"') => {
                    let mut closes = true;
                    for i in 0..hashes {
                        if self.peek_at(1 + i) != Some(b'#') {
                            closes = false;
                            break;
                        }
                    }
                    self.pos += 1;
                    if closes {
                        self.pos += hashes;
                        return Ok(());
                    }
                }
                Some(_) => self.pos += 1,
                None => {
                    return Err(RonEditError::Unterminated { at: start, what: "raw string" })
                }
            }
        }
    }

    /// Read `[A-Za-z_][A-Za-z0-9_]*` and return it, or None if the current
    /// byte cannot start an identifier. Reading the WHOLE identifier is what
    /// makes prefix names safe: matching `noise` can never fire on
    /// `noise_frequency` because the comparison sees the full word.
    fn read_identifier(&mut self) -> Option<&'a str> {
        let start = self.pos;
        match self.peek() {
            Some(b) if b == b'_' || b.is_ascii_alphabetic() => self.pos += 1,
            _ => return None,
        }
        while let Some(b) = self.peek() {
            if b == b'_' || b.is_ascii_alphanumeric() {
                self.pos += 1;
            } else {
                break;
            }
        }
        // Identifier bytes are pure ASCII by construction, so this cannot
        // fail; expect() documents the invariant.
        Some(std::str::from_utf8(&self.bytes[start..self.pos]).expect("ASCII identifier"))
    }

    /// Scan one field VALUE starting at the current position. Returns the
    /// end of the value (one past its last code byte) and leaves `pos` ON
    /// the terminator: the ',' after the value, or the ')' that closes the
    /// struct body (for the last field of a struct without a trailing
    /// comma).
    ///
    /// Depth is RELATIVE to the value: tuples, arrays, Some(...) wrappers,
    /// and maps nest freely; commas and parens inside them never terminate
    /// the value. `last_code_end` only advances on CODE bytes, so trailing
    /// whitespace and same-line comments between the value and its comma
    /// stay outside the span (and therefore survive a rewrite).
    ///
    /// `closer` is what ends the body the value stands in: ')' for a struct, '}' for a map
    /// (`set_map_entry_fields`).
    fn scan_value_end(&mut self, closer: u8) -> Result<usize, RonEditError> {
        let mut depth = 0usize;
        let mut last_code_end = self.pos;
        loop {
            self.skip_trivia()?;
            match self.peek() {
                None => {
                    return Err(RonEditError::Unterminated { at: self.pos, what: "field value" })
                }
                Some(b'"') => {
                    self.skip_string()?;
                    last_code_end = self.pos;
                }
                Some(b'\'') => {
                    self.skip_char_literal()?;
                    last_code_end = self.pos;
                }
                Some(b'r') if self.raw_string_hashes().is_some() => {
                    let hashes = self.raw_string_hashes().unwrap();
                    self.skip_raw_string(hashes)?;
                    last_code_end = self.pos;
                }
                Some(b'(') | Some(b'[') | Some(b'{') => {
                    depth += 1;
                    self.pos += 1;
                    last_code_end = self.pos;
                }
                Some(b) if b == closer && depth == 0 => {
                    // The body's own closer: the value ended just before it
                    // (last field, no trailing comma).
                    return Ok(last_code_end);
                }
                Some(b')') | Some(b']') | Some(b'}') => {
                    if depth == 0 {
                        return Err(RonEditError::Malformed {
                            at: self.pos,
                            what: "unbalanced closing bracket in field value",
                        });
                    }
                    depth -= 1;
                    self.pos += 1;
                    last_code_end = self.pos;
                }
                Some(b',') => {
                    if depth == 0 {
                        return Ok(last_code_end);
                    }
                    self.pos += 1;
                    last_code_end = self.pos;
                }
                Some(_) => {
                    self.pos += 1;
                    last_code_end = self.pos;
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_terrain::planet::PlanetDef;

    /// The REAL shipped Earth definition, read off disk so these tests
    /// exercise exactly the file the Planet Tuner will rewrite, comments and
    /// all. Panics loudly rather than skipping: a checkout without it cannot
    /// verify anything this module claims (same posture as
    /// renderer::ground_textures' earth_def test helper).
    fn earth_text() -> String {
        let p = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/planets/earth.ron");
        std::fs::read_to_string(&p)
            .unwrap_or_else(|e| panic!("{} must be readable ({e})", p.display()))
    }

    fn parse_planet(text: &str) -> PlanetDef {
        ron::from_str(text).expect("rewritten RON must still parse as a PlanetDef")
    }

    /// Every pure comment line of `original`, trimmed. Used to assert (c):
    /// a rewrite may only touch value spans, so the whole-line comment
    /// sequence must survive exactly.
    fn comment_lines(text: &str) -> Vec<&str> {
        text.lines()
            .map(|l| l.trim())
            .filter(|l| l.starts_with("//"))
            .collect()
    }

    /// Assert (c), strictly (review fix 2026-08-12: the old version only
    /// checked membership via Vec::contains, so duplication, reordering, or
    /// count changes passed, and trailing same-line comments were never
    /// checked at all). `replaced` is the set of value spans the rewrite was
    /// allowed to touch, in ORIGINAL-text byte offsets.
    ///
    /// 1. The SEQUENCE of whole-line comments must be exactly equal: order,
    ///    count, and duplicates all matter.
    /// 2. Every same-line `//` comment whose `//` sits OUTSIDE all replaced
    ///    spans must reappear verbatim. The comparison is the comment text
    ///    from `//` to end of line, NOT the whole line, because the line's
    ///    value part legally changes when the comment trails the rewritten
    ///    field (`gravity: 9.81, // baseline` becomes
    ///    `gravity: 3.71, // baseline`). A `//` inside a string literal is
    ///    treated as a comment start here, which is harmless for an
    ///    assertion: untouched fields are byte-identical anyway (proven by
    ///    assert_other_fields_identical), so that text reappears too.
    fn assert_comments_preserved(original: &str, rewritten: &str, replaced: &[FieldSpan]) {
        assert_eq!(
            comment_lines(original),
            comment_lines(rewritten),
            "whole-line comment sequence changed"
        );
        for (at, _) in original.match_indices("//") {
            let inside_replaced = replaced
                .iter()
                .any(|s| at >= s.value_start && at < s.value_end);
            if inside_replaced {
                // Comments inside a replaced value go WITH the value; they
                // documented data that no longer exists.
                continue;
            }
            let line_end = original[at..].find('\n').map_or(original.len(), |n| at + n);
            let comment = &original[at..line_end];
            assert!(
                rewritten.contains(comment),
                "same-line comment lost by rewrite: {comment:?}"
            );
        }
    }

    /// Assert (d): every top-level field EXCEPT `changed` has a byte
    /// identical value text before and after. Walks both texts
    /// independently, so this also proves the walker still parses the
    /// rewritten file.
    fn assert_other_fields_identical(original: &str, rewritten: &str, changed: &str) {
        let before = top_level_fields(original).expect("original must walk");
        let after = top_level_fields(rewritten).expect("rewritten must walk");
        assert_eq!(
            before.len(),
            after.len(),
            "rewrite changed the top-level field count"
        );
        for ((name_a, span_a), (name_b, span_b)) in before.iter().zip(after.iter()) {
            assert_eq!(name_a, name_b, "field order changed");
            if name_a != changed {
                assert_eq!(
                    span_a.slice(original),
                    span_b.slice(rewritten),
                    "untouched field '{name_a}' changed"
                );
            }
        }
    }

    /// One rewrite against the real earth.ron, checking all four contract
    /// points: (a) parses as PlanetDef, (b) the new value round-trips,
    /// (c) comments preserved, (d) other fields byte identical.
    fn rewrite_earth_and_check(field: &str, new_value: &str) -> PlanetDef {
        let original = earth_text();
        // The ORIGINAL span of the field being replaced: the comment
        // invariant needs it to know which `//` occurrences were allowed to
        // disappear (only those inside the replaced value).
        let orig_span =
            get_top_level_field_span(&original, field).expect("field must exist in earth.ron");
        let rewritten =
            set_top_level_field(&original, field, new_value).expect("rewrite must succeed");
        // (b) round-trip: locating the field in the REWRITTEN text yields
        // exactly the replacement we spliced in.
        let span = get_top_level_field_span(&rewritten, field).expect("field must still exist");
        assert_eq!(span.slice(&rewritten), new_value, "value did not round-trip");
        // (c) + (d)
        assert_comments_preserved(&original, &rewritten, &[orig_span]);
        assert_other_fields_identical(&original, &rewritten, field);
        // (a)
        parse_planet(&rewritten)
    }

    // ── The five contract fields against the real earth.ron ──

    #[test]
    fn earth_gravity_rewrites_as_bare_scalar() {
        let def = rewrite_earth_and_check("gravity", "3.71");
        assert!((def.gravity - 3.71).abs() < 1e-6, "gravity: {}", def.gravity);
    }

    #[test]
    fn earth_sea_level_rewrites_as_bare_scalar() {
        let def = rewrite_earth_and_check("sea_level", "0.62");
        assert!((def.sea_level - 0.62).abs() < 1e-6, "sea_level: {}", def.sea_level);
    }

    #[test]
    fn earth_cloud_coverage_rewrites_inside_option() {
        let def = rewrite_earth_and_check("cloud_coverage", "Some(0.77)");
        assert_eq!(def.cloud_coverage, Some(0.77));
    }

    #[test]
    fn earth_cloud_coverage_rewrites_to_none() {
        let def = rewrite_earth_and_check("cloud_coverage", "None");
        assert_eq!(def.cloud_coverage, None);
    }

    #[test]
    fn earth_atmosphere_color_rewrites_as_option_tuple() {
        let def = rewrite_earth_and_check("atmosphere_color", "Some((0.2, 0.3, 0.9, 0.6))");
        assert_eq!(def.atmosphere_color, Some([0.2, 0.3, 0.9, 0.6]));
    }

    #[test]
    fn earth_heightmap_rewrites_as_option_string() {
        let def = rewrite_earth_and_check("heightmap", "Some(\"planets/test_heightmap.bin\")");
        assert_eq!(def.heightmap.as_deref(), Some("planets/test_heightmap.bin"));
    }

    #[test]
    fn earth_heightmap_rewrites_to_none() {
        let def = rewrite_earth_and_check("heightmap", "None");
        assert_eq!(def.heightmap, None);
    }

    /// Chain all five tuner fields in sequence, then verify once: the
    /// realistic Planet Tuner flow is several slider changes before a save.
    #[test]
    fn earth_chained_rewrites_accumulate() {
        let original = earth_text();
        let changed = ["gravity", "sea_level", "cloud_coverage", "atmosphere_color", "heightmap"];
        // All five spans measured against the ORIGINAL text: value spans of
        // later fields shift during the chain, but comment text outside all
        // ORIGINAL spans is never rewritten (only displaced), so original
        // coordinates are the right frame for the comment invariant.
        let spans: Vec<FieldSpan> = changed
            .iter()
            .map(|f| get_top_level_field_span(&original, f).expect("field must exist"))
            .collect();
        let mut text = original.clone();
        text = set_top_level_field(&text, "gravity", "19.62").unwrap();
        text = set_top_level_field(&text, "sea_level", "0.7").unwrap();
        text = set_top_level_field(&text, "cloud_coverage", "Some(0.9)").unwrap();
        text = set_top_level_field(&text, "atmosphere_color", "Some((1.0, 0.5, 0.2, 0.8))").unwrap();
        text = set_top_level_field(&text, "heightmap", "None").unwrap();
        let def = parse_planet(&text);
        assert!((def.gravity - 19.62).abs() < 1e-5);
        assert!((def.sea_level - 0.7).abs() < 1e-6);
        assert_eq!(def.cloud_coverage, Some(0.9));
        assert_eq!(def.atmosphere_color, Some([1.0, 0.5, 0.2, 0.8]));
        assert_eq!(def.heightmap, None);
        assert_comments_preserved(&original, &text, &spans);
    }

    /// Structural (not value-brittle) span checks on the live file, so the
    /// operator hand-tuning earth.ron cannot spuriously break this test:
    /// gravity must be a bare number, the two Option fields must look like
    /// Option syntax, and the walker must see the whole field roster.
    #[test]
    fn earth_spans_have_the_expected_shapes() {
        let text = earth_text();
        let gravity = get_top_level_field_span(&text, "gravity").unwrap();
        assert!(
            gravity.slice(&text).parse::<f64>().is_ok(),
            "gravity span is not a bare number: {:?}",
            gravity.slice(&text)
        );
        let atmos = get_top_level_field_span(&text, "atmosphere_color").unwrap();
        let atmos_text = atmos.slice(&text);
        assert!(
            atmos_text == "None" || (atmos_text.starts_with("Some((") && atmos_text.ends_with("))")),
            "atmosphere_color span shape: {atmos_text:?}"
        );
        let hm = get_top_level_field_span(&text, "heightmap").unwrap();
        let hm_text = hm.slice(&text);
        assert!(
            hm_text == "None" || (hm_text.starts_with("Some(\"") && hm_text.ends_with("\")")),
            "heightmap span shape: {hm_text:?}"
        );
        // The walker must enumerate the real roster, not stop early. 20 is a
        // floor, not an exact count, so adding fields to earth.ron is free.
        let fields = top_level_fields(&text).unwrap();
        assert!(fields.len() >= 20, "only {} top-level fields walked", fields.len());
        // Sanity: the roster contains no duplicates (each name once).
        let mut names: Vec<&str> = fields.iter().map(|(n, _)| n.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), fields.len(), "duplicate field names walked");
    }

    // ── Adversarial cases on synthetic text ──

    /// A field name that is a strict prefix of another: matching must be on
    /// the WHOLE identifier. earth.ron has noise_frequency; here we add the
    /// hypothetical bare `noise` next to it. The LONGER name is declared
    /// FIRST on purpose (review fix 2026-08-12): that is the real earth.ron
    /// layout, and it is the ordering that catches a prefix-matching bug. A
    /// `starts_with` mutant walking a shorter-name-first fixture happens to
    /// reach the right field before the trap and passes by luck; with the
    /// longer name first, matching "noise" via starts_with fires on
    /// noise_frequency and the assertions below fail.
    #[test]
    fn prefix_field_names_never_cross_match() {
        let text = "(\n    noise_frequency: 2.2,\n    noise: 1.0,\n)\n";

        // Direction 1: rewriting the SHORT name must not touch the longer
        // field that precedes it.
        let set_noise = set_top_level_field(text, "noise", "5.5").unwrap();
        assert!(set_noise.contains("noise: 5.5,"), "{set_noise}");
        assert!(set_noise.contains("noise_frequency: 2.2,"), "{set_noise}");

        // Direction 2: rewriting the LONGER name must not touch the short one.
        let set_freq = set_top_level_field(text, "noise_frequency", "7.25").unwrap();
        assert!(set_freq.contains("noise: 1.0,"), "{set_freq}");
        assert!(set_freq.contains("noise_frequency: 7.25,"), "{set_freq}");

        // A name that only exists as a SUFFIX of a real field must not match.
        assert_eq!(
            get_top_level_field_span(text, "frequency"),
            Err(RonEditError::FieldNotFound("frequency".into()))
        );
    }

    /// The gravity_curve shape from docs/design/artificial-planet.md: a
    /// multi-line Some([...]) with nested tuples, negative numbers, and
    /// comments INSIDE the value. Rewriting a sibling must keep all of it;
    /// rewriting the curve itself must replace all of it.
    #[test]
    fn multi_line_option_array_value() {
        let text = concat!(
            "// Agartha: manufactured gravity (see the artificial-planet doc).\n",
            "(\n",
            "    gravity: 9.81, // outer-surface baseline\n",
            "    gravity_curve: Some([\n",
            "        // inner surface: machine-supplied 1 g\n",
            "        (-400000.0, 9.81),\n",
            "        (-250000.0, 0.0), // mid-shell transit band: weightless\n",
            "        (0.0, 9.81),\n",
            "    ]),\n",
            "    label: \"shell\",\n",
            ")\n",
        );

        #[derive(serde::Deserialize)]
        struct Probe {
            gravity: f32,
            gravity_curve: Option<Vec<(f64, f32)>>,
            label: String,
        }

        // The whole multi-line literal is one span.
        let span = get_top_level_field_span(text, "gravity_curve").unwrap();
        let span_text = span.slice(text);
        assert!(span_text.starts_with("Some(["), "{span_text}");
        assert!(span_text.ends_with("])"), "{span_text}");
        assert!(span_text.contains("(-400000.0, 9.81)"), "{span_text}");

        // Rewriting the SIBLING keeps the curve and every comment.
        let sib = set_top_level_field(text, "gravity", "3.71").unwrap();
        let p: Probe = ron::from_str(&sib).unwrap();
        assert!((p.gravity - 3.71).abs() < 1e-6);
        assert_eq!(p.gravity_curve.as_ref().map(|c| c.len()), Some(3));
        assert!(sib.contains("// outer-surface baseline"));
        assert!(sib.contains("// mid-shell transit band: weightless"));

        // Rewriting the curve itself: new multi-line value round-trips.
        let new_curve = "Some([\n        (0.0, 4.9),\n        (100000.0, 2.0),\n    ])";
        let cur = set_top_level_field(text, "gravity_curve", new_curve).unwrap();
        let p: Probe = ron::from_str(&cur).unwrap();
        assert_eq!(p.gravity_curve, Some(vec![(0.0, 4.9), (100000.0, 2.0)]));
        assert_eq!(p.label, "shell");
        let round = get_top_level_field_span(&cur, "gravity_curve").unwrap();
        assert_eq!(round.slice(&cur), new_curve);
        // The comment before the struct survives; comments INSIDE the old
        // value are gone WITH the old value, which is correct: they
        // documented data that no longer exists.
        assert!(cur.contains("// Agartha: manufactured gravity"));
    }

    /// Same-line comment after the value must stay; comment between the
    /// colon and the value must stay too (value_start lands past it).
    #[test]
    fn same_line_comments_around_the_value_survive() {
        let text = "(\n    gravity: /* tuned live */ 9.81, // baseline, do not bump\n)\n";
        let span = get_top_level_field_span(text, "gravity").unwrap();
        assert_eq!(span.slice(text), "9.81");
        let out = set_top_level_field(text, "gravity", "1.62").unwrap();
        assert_eq!(
            out,
            "(\n    gravity: /* tuned live */ 1.62, // baseline, do not bump\n)\n"
        );
    }

    /// A trailing comment BETWEEN the value and its comma (comma on the next
    /// line): the span must end at the value, not swallow the comment.
    #[test]
    fn comment_between_value_and_comma_survives() {
        let text = "(\n    gravity: 9.81 // why: measured\n    ,\n    sea_level: 0.5,\n)\n";
        let out = set_top_level_field(text, "gravity", "2.0").unwrap();
        assert_eq!(
            out,
            "(\n    gravity: 2.0 // why: measured\n    ,\n    sea_level: 0.5,\n)\n"
        );
    }

    /// Field names inside comments and inside string values must never
    /// match: only real depth-1 `name:` positions count.
    #[test]
    fn names_inside_comments_and_strings_do_not_match() {
        let text = concat!(
            "// gravity: 999.0 (this is prose, not a field)\n",
            "(\n",
            "    name: \"gravity: 5 inside a string\",\n",
            "    /* block comment gravity: 777 */\n",
            "    gravity: 9.81,\n",
            ")\n",
        );
        let out = set_top_level_field(text, "gravity", "1.0").unwrap();
        assert!(out.contains("// gravity: 999.0 (this is prose, not a field)"));
        assert!(out.contains("\"gravity: 5 inside a string\""));
        assert!(out.contains("/* block comment gravity: 777 */"));
        assert!(out.contains("gravity: 1.0,"));
        // And the string value is still exactly what it was.
        let name_span = get_top_level_field_span(&out, "name").unwrap();
        assert_eq!(name_span.slice(&out), "\"gravity: 5 inside a string\"");
    }

    /// A nested struct field with the SAME name, appearing BEFORE the real
    /// top-level field, must be skipped: depth-1 only.
    #[test]
    fn nested_field_of_same_name_is_never_matched() {
        let text = concat!(
            "(\n",
            "    core: Some((gravity: 99.0, label: \"inner machine\")),\n",
            "    gravity: 9.81,\n",
            ")\n",
        );

        #[derive(serde::Deserialize)]
        struct Core {
            gravity: f32,
            #[allow(dead_code)]
            label: String,
        }
        #[derive(serde::Deserialize)]
        struct Outer {
            core: Option<Core>,
            gravity: f32,
        }

        let out = set_top_level_field(text, "gravity", "1.62").unwrap();
        let p: Outer = ron::from_str(&out).unwrap();
        assert!((p.gravity - 1.62).abs() < 1e-6, "top-level gravity not rewritten");
        assert!(
            (p.core.unwrap().gravity - 99.0).abs() < 1e-6,
            "nested gravity was wrongly touched"
        );
    }

    /// Missing field is a clear error, never a silent no-op: the caller
    /// (the tuner) decides whether to append.
    #[test]
    fn missing_field_is_a_clear_error() {
        let text = earth_text();
        assert_eq!(
            set_top_level_field(&text, "magnetic_field_t", "31.0e-6"),
            Err(RonEditError::FieldNotFound("magnetic_field_t".into()))
        );
    }

    /// Last field of a struct WITHOUT a trailing comma: the value terminates
    /// at the body's closing paren.
    #[test]
    fn last_field_without_trailing_comma() {
        let text = "(gravity: 9.81)";
        let span = get_top_level_field_span(text, "gravity").unwrap();
        assert_eq!(span.slice(text), "9.81");
        assert_eq!(set_top_level_field(text, "gravity", "1.0").unwrap(), "(gravity: 1.0)");
    }

    /// None to Some and back: Option values are just text spans like any
    /// other, but this is THE tuner flow for optional planet features.
    #[test]
    fn none_to_some_and_back() {
        let text = "(\n    cloud_coverage: None,\n)\n";
        let some = set_top_level_field(text, "cloud_coverage", "Some(0.5)").unwrap();
        assert!(some.contains("cloud_coverage: Some(0.5),"));
        let back = set_top_level_field(&some, "cloud_coverage", "None").unwrap();
        assert_eq!(back, text);
    }

    /// An empty value (nothing between ':' and ',') cannot be located
    /// meaningfully; the error names the field.
    #[test]
    fn empty_value_is_reported() {
        let text = "(\n    gravity: ,\n)\n";
        assert_eq!(
            get_top_level_field_span(text, "gravity"),
            Err(RonEditError::EmptyValue("gravity".into()))
        );
    }

    /// Files that are not struct literals fail fast instead of scanning
    /// garbage.
    #[test]
    fn non_struct_text_is_rejected() {
        assert_eq!(
            get_top_level_field_span("[1, 2, 3]", "gravity"),
            Err(RonEditError::NoStructBody)
        );
        assert_eq!(
            get_top_level_field_span("// only comments\n", "gravity"),
            Err(RonEditError::NoStructBody)
        );
    }

    /// The replacement validator: shapes that would corrupt the file are
    /// rejected BEFORE any splice happens.
    #[test]
    fn corrupting_replacements_are_rejected() {
        let text = "(\n    gravity: 9.81,\n)\n";
        // Unbalanced delimiters
        assert!(matches!(
            set_top_level_field(text, "gravity", "Some((1.0, 2.0)"),
            Err(RonEditError::InvalidReplacement(_))
        ));
        // Two values via a top-level comma
        assert!(matches!(
            set_top_level_field(text, "gravity", "1.0, extra: 2.0"),
            Err(RonEditError::InvalidReplacement(_))
        ));
        // A line comment would swallow the file's own comma after the splice
        assert!(matches!(
            set_top_level_field(text, "gravity", "1.0 // tuned"),
            Err(RonEditError::InvalidReplacement(_))
        ));
        // Empty / whitespace-only
        assert!(matches!(
            set_top_level_field(text, "gravity", "   "),
            Err(RonEditError::InvalidReplacement(_))
        ));
        // A block comment inside the replacement is fine (self-terminating).
        let ok = set_top_level_field(text, "gravity", "/* 2x earth radius, 1 g */ 9.81").unwrap();
        assert!(ok.contains("gravity: /* 2x earth radius, 1 g */ 9.81,"));
    }

    /// The three review counterexamples (2026-08-12): each passed the
    /// structural scan (balanced, no depth-0 comma, no line comment) yet
    /// produced a file that no longer parsed. The standalone ron::Value
    /// parse of the replacement must reject all three.
    #[test]
    fn non_value_replacements_are_rejected() {
        let text = "(\n    gravity: 9.81,\n)\n";
        for bad in ["1.0 2.0", "not a number", "x: 1"] {
            match set_top_level_field(text, "gravity", bad) {
                Err(RonEditError::NotOneRonValue(_)) => {}
                other => panic!("{bad:?} must be rejected as NotOneRonValue, got {other:?}"),
            }
        }
    }

    /// Every legitimate value shape the tuner writes must still pass BOTH
    /// new validation layers (parse-the-value and parse-the-result). This
    /// is the acceptance half of the review fix: rejecting garbage is easy;
    /// the risk of adding a real parser to the validator is false rejects.
    #[test]
    fn legitimate_value_shapes_are_accepted() {
        let text = "(\n    field_a: 1.0,\n)\n";
        for good in [
            "3.71",                                 // bare scalar
            "-400000.0",                            // negative scalar
            "true",                                 // bool
            "\"planets/test_heightmap.bin\"",       // string
            "(0.2, 0.3, 0.9, 0.6)",                 // bare tuple
            "Some(0.77)",                           // Option scalar
            "Some((0.2, 0.3, 0.9, 0.6))",           // Option tuple
            "Some(\"planets/test_heightmap.bin\")", // Option string
            "None",                                 // bare None
            // multi-line Some([...]) array of tuples, the gravity_curve shape
            "Some([\n        (0.0, 4.9),\n        (100000.0, 2.0),\n    ])",
        ] {
            let out = set_top_level_field(text, "field_a", good)
                .unwrap_or_else(|e| panic!("{good:?} must be accepted, got: {e}"));
            // And the accepted value round-trips exactly.
            let span = get_top_level_field_span(&out, "field_a").unwrap();
            assert_eq!(span.slice(&out), good);
        }
        // A block comment riding along with the value is also accepted, but
        // it cannot round-trip through the SPAN: the walker deliberately
        // lands value_start PAST leading trivia (that is how `x: /* c */ 5`
        // keeps its comment across rewrites), so relocating the field sees
        // only the code part. Assert the splice itself and the span shape.
        let good = "/* why: tuned live */ 9.81";
        let out = set_top_level_field(text, "field_a", good)
            .unwrap_or_else(|e| panic!("{good:?} must be accepted, got: {e}"));
        assert!(out.contains("field_a: /* why: tuned live */ 9.81"), "{out}");
        let span = get_top_level_field_span(&out, "field_a").unwrap();
        assert_eq!(span.slice(&out), "9.81");
    }

    /// The post-splice whole-file parse is the last-resort guard. A file
    /// with garbage AFTER the struct body walks fine (the walker never
    /// looks past the closing paren), so a valid replacement splices
    /// "successfully" into a file that still does not parse; the guard must
    /// refuse to return it. This is the one honest way to reach the guard
    /// today, which is exactly what belt-and-braces means: the layers in
    /// front are supposed to make it unreachable, and this proves the
    /// backstop fires anyway when they miss.
    #[test]
    fn post_splice_guard_refuses_an_unparseable_result() {
        let text = "(gravity: 9.81) trailing garbage";
        match set_top_level_field(text, "gravity", "1.0") {
            Err(RonEditError::ResultUnparseable(_)) => {}
            other => panic!("expected ResultUnparseable, got {other:?}"),
        }
    }

    /// A UTF-8 BOM (PowerShell Set-Content's signature, a documented
    /// incident source on this repo) must surface as its own named error
    /// with an actionable message, not the generic NoStructBody.
    #[test]
    fn utf8_bom_is_named_explicitly() {
        let text = "\u{feff}(\n    gravity: 9.81,\n)\n";
        assert_eq!(
            get_top_level_field_span(text, "gravity"),
            Err(RonEditError::LeadingBom)
        );
        assert_eq!(
            set_top_level_field(text, "gravity", "1.0"),
            Err(RonEditError::LeadingBom)
        );
        assert_eq!(top_level_fields(text), Err(RonEditError::LeadingBom));
        // The message names both the BOM and the likely culprit, so the
        // eventual tuner surfaces something a person can act on.
        let msg = RonEditError::LeadingBom.to_string();
        assert!(msg.contains("BOM"), "{msg}");
        assert!(msg.contains("Set-Content"), "{msg}");
        // Without the BOM the same text works, proving the BOM is the only
        // thing being rejected.
        let clean = text.strip_prefix('\u{feff}').unwrap();
        assert!(set_top_level_field(clean, "gravity", "1.0").is_ok());
    }

    /// Escaped quotes inside strings must not end the string early: the
    /// text after a `\"` is still string content, so a `,` there cannot
    /// terminate the value.
    #[test]
    fn escaped_quotes_inside_strings() {
        let text = "(\n    name: \"the \\\"blue\\\" marble, isn't it\",\n    gravity: 9.81,\n)\n";
        let span = get_top_level_field_span(text, "name").unwrap();
        assert_eq!(span.slice(text), "\"the \\\"blue\\\" marble, isn't it\"");
        let out = set_top_level_field(text, "gravity", "1.0").unwrap();
        assert!(out.contains("gravity: 1.0,"));
        assert!(out.contains("\"the \\\"blue\\\" marble, isn't it\""));
    }

    /// The other shipped planet files must walk cleanly too: the tuner will
    /// open whichever body is frame-locked, not just Earth. The roster is
    /// enumerated OFF DISK, never hardcoded (review fix 2026-08-12 plus the
    /// infinite-of-x rule): a fifth planet file gets coverage the moment it
    /// ships, with no test edit to remember.
    #[test]
    fn all_shipped_planet_files_walk() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/planets");
        let entries = std::fs::read_dir(&dir)
            .unwrap_or_else(|e| panic!("{} must be listable ({e})", dir.display()));
        let mut planet_count = 0usize;
        for entry in entries {
            let path = entry.expect("dir entry must be readable").path();
            // Only the .ron planet defs count; the folder also carries .bin
            // heightmap/albedo payloads and tooltips.json.
            if path.extension().and_then(|e| e.to_str()) != Some("ron") {
                continue;
            }
            planet_count += 1;
            let id = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("<non-utf8 name>")
                .to_string();
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{} must be readable ({e})", path.display()));
            let fields = top_level_fields(&text)
                .unwrap_or_else(|e| panic!("{id}.ron did not walk: {e}"));
            assert!(!fields.is_empty(), "{id}.ron walked to zero fields");
            // Every shipped def declares at least these two.
            let names: Vec<&str> = fields.iter().map(|(n, _)| n.as_str()).collect();
            assert!(names.contains(&"radius"), "{id}.ron has no radius field");
            assert!(names.contains(&"gravity"), "{id}.ron has no gravity field");
        }
        // Guard the guard: a missing or emptied directory must FAIL, not
        // vacuously pass with zero files walked. Four bodies ship today
        // (earth, moon, mars, pluto); planets only ever get added.
        assert!(
            planet_count >= 4,
            "only {planet_count} planet .ron files found in {}",
            dir.display()
        );
    }

    #[test]
    fn append_adds_a_missing_field_and_refuses_a_duplicate() {
        let text = "(\n    name: \"T\",\n    gravity: 9.81, // keep me\n)\n";
        // Missing field: appended after the last field's line, comma and
        // trailing comment untouched, result parses.
        let out = append_top_level_field(text, "breathable", "true").expect("appends");
        assert!(out.contains("// keep me"), "trailing comment survived");
        assert!(out.contains("    breathable: true,\n"), "got: {out}");
        ron::from_str::<ron::Value>(&out).expect("result parses");
        // Existing field: refused, so the file can never carry two
        // definitions (RON would silently let the last one win).
        assert!(append_top_level_field(text, "gravity", "1.0").is_err());
        // And the set-or-append front door picks the right half each time.
        let set = set_or_append_top_level_field(text, "gravity", "3.5").expect("sets");
        assert!(set.contains("gravity: 3.5"));
        let appended =
            set_or_append_top_level_field(text, "has_water", "false").expect("appends");
        assert!(appended.contains("has_water: false"));
    }

    /// ONE ITEM OF A LIST CHANGES AND NOTHING ELSE DOES (data/effects/*.ron, an effect saved from its
    /// stand): the item asked for takes the new values, on its one line or its many, and the items
    /// beside it and every note stay byte for byte; an item past the end and a field that is no list are
    /// refused.
    /// Seen red 2026-12-23 with each item read as the one after it: "FieldNotFound("layers, item 1")".
    #[test]
    fn a_list_item_is_edited_in_place() {
        let text = "(\n    still: AsItIs, // a ] in a note\n    layers: [\n        Dust(name: \"a\"),\n        // its glow, [really]\n        Light(\n            power: 5.0, // a lamp is 6\n        ),\n        Dust(name: \"b\", power: 1.0),\n    ],\n)\n";
        let set = |n| set_list_item_fields(text, "layers", n, &[("power", "7.5".into())]);
        assert_eq!(set(0).unwrap(), text.replace("(name: \"a\")", "(name: \"a\", power: 7.5)"));
        assert_eq!(set(1).unwrap(), text.replace("power: 5.0", "power: 7.5"));
        assert_eq!(set(2).unwrap(), text.replace("power: 1.0", "power: 7.5"));
        assert!(matches!(set(3), Err(RonEditError::FieldNotFound(_))));
        assert!(set_list_item_fields(text, "still", 0, &[]).is_err());
        // The list may stand in a name's brackets.
        let calm = "(\n    // calm\n    still: Instead([ // only\n        Light(power: 1.0), // dim\n    ]),\n    layers: [],\n)\n";
        let brighter = set_list_item_fields(calm, "still", 0, &[("power", "2.0".into())]).unwrap();
        assert_eq!(brighter, calm.replace("1.0", "2.0"));
        assert!(set_list_item_fields(text, "layers", 0, &[("power", "1.0 2.0".into())]).is_err());
    }

    /// ONE ENTRY OF A MAP CHANGES AND NOTHING ELSE DOES (data/particles.ron, an effect saved from its
    /// stand): the entry named takes the new values, a field it did not have is added inside it, and
    /// its neighbours and every note stay byte for byte, whichever entry it is; a name the file does
    /// not have, a value that is no value and a file that is no map are refused.
    /// Seen red 2026-12-22 with the closing brace of the map read as the closer of a struct: the last
    /// entry was "unbalanced closing bracket in field value".
    #[test]
    fn a_map_entry_is_edited_in_place() {
        let text = "// notes with a \"b\": ( in them\n{\n    \"a\": (\n        x: 1.0, // keep a\n        y: 2.0,\n    ),\n    // about b\n    \"b\": (\n        x: 1.0, // keep b\n        note: \"}, \\\"a\\\": (\",\n    )\n}\n";
        for (key, other) in [("a", "x: 1.0, // keep b"), ("b", "x: 1.0, // keep a")] {
            let out = set_map_entry_fields(text, key, &[("x", "5.5".into()), ("z", "(1.0, 0.0)".into())]).expect("edits");
            assert!(out.contains(&format!("x: 5.5, // keep {key}")) && out.contains(other), "{out}");
            assert_eq!(out.matches("z: (1.0, 0.0),").count(), 1, "{out}");
            assert!(out.contains("// about b") && out.starts_with("// notes with a \"b\": ( in them\n{"), "{out}");
            let back = out.replace("5.5", "1.0").replace("        z: (1.0, 0.0),\n", "");
            assert_eq!(back, text, "only the values asked for changed");
        }
        assert!(matches!(set_map_entry_fields(text, "c", &[]), Err(RonEditError::FieldNotFound(_))));
        assert!(set_map_entry_fields(text, "a", &[("x", "1.0 2.0".into())]).is_err());
        assert!(set_map_entry_fields("(x: 1.0)", "x", &[]).is_err());
    }
}
