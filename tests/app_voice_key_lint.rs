//! The app's own voice is built only from i18n keys WRITTEN IN THE CODE (the owner branch's ninth
//! review, 2026-11-22; round 10 and its critic, 2026-11-28).
//!
//! `AppVoice::say(key, args)` (src/gui/state_types/app_voice.rs) is the one way to a chat line with
//! the app's mark, and `Arg::Words(key)` puts more of the app's words into one. Their key is a
//! `VoiceKey`, a TYPE with a private field that only the macro `voice_key!` builds, through one
//! hidden constructor, and the macro matches a string literal (`$k:literal`) and nothing else. So
//! `t_dyn(&text_a_relay_sent)`, a variable, `concat!`, an alias of the type (`type V = AppVoice`,
//! `use ...Arg as A`), a macro taking the type as an ident and an inherent `impl AppVoice` elsewhere
//! are all type errors: the critic of round 10 got past the earlier lint over call sites with each
//! of those, and chasing them one at a time could not end. What the types cannot check, this lint
//! does, reading each file as Rust TOKENS (strings, raw strings, C strings, chars, lifetimes and
//! comments told apart):
//!
//! - the hidden constructor `VoiceKey::__literal` appears nowhere but its definition and the
//!   macro's one use, both in app_voice.rs;
//! - `voice_key!` is defined once, there, as `($k:literal)`;
//! - every `voice_key!(...)` holds exactly one string literal, and that key is in
//!   `data/i18n/en.json` (a typo is a failing build, not a key shown).
//!
//! The website's twin is scripts/tests/app-line-key-web.test.js (`appLine(key)` and
//! `appArg.words(key)`).
//!
//! Std-only, compiled standalone like the other lints (no native bin link):
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/app_voice_key_lint.rs
//!
//! Seen red 2026-11-27 (round 10's call-site lint): with `AppVoice::say(t_dyn(reason), &[])` in
//! src/gui/pages/chat/key_change.rs, "AppVoice::say's key is not a string literal". Seen red
//! 2026-11-28 (this lint, scratchpad ownfix12-red-avlint3.log): with
//! `VoiceKey::__literal(humanity_core::i18n::t_dyn(reason))` written into key_change.rs,
//! `every_app_voice_key_is_a_literal_in_english` failed naming that line; and the scanner's own
//! test fails if any of its hostile samples passes (the C raw string case passed the round-10
//! tokenizer).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

// ── en.json, flattened to its dotted keys (strings only, as i18n.rs reads it) ──

fn keys_of(json: &str) -> BTreeSet<String> {
    let c: Vec<char> = json.chars().collect();
    let mut i = 0;
    let mut out = BTreeSet::new();
    value(&c, &mut i, "", &mut out);
    out
}

fn ws(c: &[char], i: &mut usize) {
    while *i < c.len() && c[*i].is_whitespace() {
        *i += 1;
    }
}

fn json_string(c: &[char], i: &mut usize) -> String {
    let mut s = String::new();
    *i += 1;
    while *i < c.len() && c[*i] != '"' {
        if c[*i] == '\\' {
            *i += 1;
        }
        s.push(c[*i]);
        *i += 1;
    }
    *i += 1;
    s
}

fn value(c: &[char], i: &mut usize, prefix: &str, out: &mut BTreeSet<String>) {
    ws(c, i);
    match c.get(*i) {
        Some('{') => {
            *i += 1;
            loop {
                ws(c, i);
                match c.get(*i) {
                    Some('}') => {
                        *i += 1;
                        return;
                    }
                    Some(',') => *i += 1,
                    Some('"') => {
                        let k = json_string(c, i);
                        ws(c, i);
                        *i += 1; // ':'
                        let key = if prefix.is_empty() { k } else { format!("{prefix}.{k}") };
                        value(c, i, &key, out);
                    }
                    _ => return,
                }
            }
        }
        Some('[') => {
            let mut depth = 0;
            while *i < c.len() {
                match c[*i] {
                    '"' => {
                        json_string(c, i);
                        continue;
                    }
                    '[' => depth += 1,
                    ']' => {
                        depth -= 1;
                        if depth == 0 {
                            *i += 1;
                            return;
                        }
                    }
                    _ => {}
                }
                *i += 1;
            }
        }
        Some('"') => {
            json_string(c, i);
            out.insert(prefix.to_string());
        }
        _ => {
            while *i < c.len() && !",}]".contains(c[*i]) {
                *i += 1;
            }
        }
    }
}

// ── A Rust tokenizer: enough to tell code from strings, chars, lifetimes and comments ──

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Ident(String),
    /// A string literal's contents (plain, raw or byte), escapes left as written.
    Str(String),
    /// A char literal, a lifetime or a number: never a key.
    Other,
    Punct(char),
}

#[derive(Debug, Clone)]
struct Token {
    tok: Tok,
    line: usize,
}

fn tokenize(src: &str) -> Vec<Token> {
    let c: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let mut line = 1;
    let count_lines = |from: usize, to: usize, c: &[char]| c[from..to.min(c.len())].iter().filter(|&&x| x == '\n').count();
    while i < c.len() {
        let ch = c[i];
        if ch == '\n' {
            line += 1;
            i += 1;
        } else if ch.is_whitespace() {
            i += 1;
        } else if ch == '/' && c.get(i + 1) == Some(&'/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if ch == '/' && c.get(i + 1) == Some(&'*') {
            let (start, mut depth) = (i, 0);
            while i < c.len() {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            line += count_lines(start, i, &c);
        } else if ch == '"' || ((ch == 'r' || ch == 'b' || ch == 'c') && raw_or_byte_string_at(&c, i)) {
            // b"..", r"..", r#".."#, br#".."#, "..".
            let start = i;
            let mut j = i;
            if c[j] == 'b' || c[j] == 'c' {
                j += 1;
            }
            let raw = c.get(j) == Some(&'r');
            if raw {
                j += 1;
            }
            let mut hashes = 0;
            while raw && c.get(j) == Some(&'#') {
                hashes += 1;
                j += 1;
            }
            j += 1; // the opening quote
            let body_start = j;
            loop {
                if j >= c.len() {
                    break;
                }
                if !raw && c[j] == '\\' {
                    j += 2;
                    continue;
                }
                if c[j] == '"' && (0..hashes).all(|h| c.get(j + 1 + h) == Some(&'#')) {
                    break;
                }
                j += 1;
            }
            let body: String = c[body_start..j.min(c.len())].iter().collect();
            i = (j + 1 + hashes).min(c.len());
            out.push(Token { tok: Tok::Str(body), line });
            line += count_lines(start, i, &c);
        } else if ch == '\'' {
            // A char literal ('x', '\n', '\u{1F600}') or a lifetime ('a, 'static).
            if c.get(i + 1) == Some(&'\\') {
                let mut j = i + 2;
                while j < c.len() && c[j] != '\'' {
                    j += 1;
                }
                i = j + 1;
            } else if c.get(i + 2) == Some(&'\'') {
                i += 3;
            } else {
                i += 1;
                while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                    i += 1;
                }
            }
            out.push(Token { tok: Tok::Other, line });
        } else if ch.is_alphabetic() || ch == '_' {
            let start = i;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            out.push(Token { tok: Tok::Ident(c[start..i].iter().collect()), line });
        } else if ch.is_ascii_digit() {
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_' || c[i] == '.') {
                i += 1;
            }
            out.push(Token { tok: Tok::Other, line });
        } else {
            out.push(Token { tok: Tok::Punct(ch), line });
            i += 1;
        }
    }
    out
}

/// Does a string literal with a `b` / `c` / `r` / `br` / `cr` prefix start at `i` (not an identifier
/// like `bar`)? The C strings (`c".."`, `cr#".."#`) since the round-10 critic: a `cr#""#` was read as code.
fn raw_or_byte_string_at(c: &[char], i: usize) -> bool {
    if i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_') {
        return false;
    }
    let mut j = i;
    if c.get(j) == Some(&'b') || c.get(j) == Some(&'c') {
        j += 1;
    }
    if c.get(j) == Some(&'r') {
        j += 1;
        while c.get(j) == Some(&'#') {
            j += 1;
        }
    }
    j > i && c.get(j) == Some(&'"')
}

fn ident(t: &Token) -> Option<&str> {
    match &t.tok {
        Tok::Ident(s) => Some(s),
        _ => None,
    }
}

fn punct(t: Option<&Token>, p: char) -> bool {
    matches!(t, Some(Token { tok: Tok::Punct(x), .. }) if *x == p)
}

/// Is `toks[i..]` the path separator `::`?
fn path_sep(toks: &[Token], i: usize) -> bool {
    punct(toks.get(i), ':') && punct(toks.get(i + 1), ':')
}

// ── The rules ──

/// Every problem in `src` (one file's text; `defines` when it is app_voice.rs itself): (line, what).
fn problems(src: &str, english: &BTreeSet<String>, defines: bool) -> Vec<(usize, String)> {
    let toks = tokenize(src);
    let mut out = Vec::new();
    let (mut fn_defs, mut macro_uses, mut macro_defs) = (0, 0, 0);
    for i in 0..toks.len() {
        let line = toks[i].line;
        match ident(&toks[i]) {
            // The hidden constructor: in app_voice.rs, its definition and the macro's one use, and
            // nowhere else at all.
            Some("__literal") => {
                let is_def = defines && toks.get(i.wrapping_sub(1)).and_then(ident) == Some("fn");
                let in_macro = defines
                    && i >= 3
                    && ident(&toks[i - 3]) == Some("VoiceKey")
                    && path_sep(&toks, i - 2)
                    && punct(toks.get(i + 1), '(')
                    && punct(toks.get(i + 2), '$')
                    && toks.get(i + 3).and_then(ident) == Some("k")
                    && punct(toks.get(i + 4), ')');
                if is_def {
                    fn_defs += 1;
                } else if in_macro {
                    macro_uses += 1;
                } else {
                    out.push((line, "VoiceKey::__literal is voice_key!'s alone: it would make a key of any text".into()));
                }
            }
            Some("voice_key") if i >= 2 && punct(toks.get(i - 1), '!') && ident(&toks[i - 2]) == Some("macro_rules") => {
                // The one definition, in app_voice.rs, matching a literal and nothing else.
                macro_defs += 1;
                let matcher = punct(toks.get(i + 1), '{')
                    && punct(toks.get(i + 2), '(')
                    && punct(toks.get(i + 3), '$')
                    && toks.get(i + 4).and_then(ident) == Some("k")
                    && punct(toks.get(i + 5), ':')
                    && toks.get(i + 6).and_then(ident) == Some("literal")
                    && punct(toks.get(i + 7), ')');
                if !defines || !matcher {
                    out.push((line, "voice_key! is defined once, in app_voice.rs, as ($k:literal)".into()));
                }
            }
            Some("voice_key") if punct(toks.get(i + 1), '!') => {
                match (toks.get(i + 2), toks.get(i + 3).map(|t| &t.tok), toks.get(i + 4)) {
                    (open, Some(Tok::Str(key)), close) if punct(open, '(') && punct(close, ')') => {
                        if !english.contains(key.as_str()) {
                            out.push((line, format!("voice_key!(\"{key}\"): no such key in data/i18n/en.json")));
                        }
                    }
                    _ => out.push((line, "voice_key!'s key is not exactly one string literal".into())),
                }
            }
            _ => {}
        }
    }
    if defines && (fn_defs, macro_uses, macro_defs) != (1, 1, 1) {
        out.push((0, format!("app_voice.rs defines VoiceKey::__literal once, voice_key! once, and the macro uses the constructor once (found {fn_defs}, {macro_defs} and {macro_uses})")));
    }
    out
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn every_app_voice_key_is_a_literal_in_english() {
    let root = repo();
    let english = keys_of(&fs::read_to_string(root.join("data/i18n/en.json")).expect("data/i18n/en.json"));
    assert!(english.contains("owner.claim_help"), "the reader found en.json's keys");
    let mut files = Vec::new();
    walk(&root.join("src"), &mut files);
    walk(&root.join("crates"), &mut files);
    let mut bad = Vec::new();
    let (mut keys, mut defining) = (0, 0);
    for f in &files {
        let src = fs::read_to_string(f).unwrap_or_default();
        let defines = f.ends_with(Path::new("src/gui/state_types/app_voice.rs"));
        defining += usize::from(defines);
        let toks = tokenize(&src);
        keys += toks.windows(3).filter(|w| ident(&w[0]) == Some("voice_key") && punct(Some(&w[1]), '!') && punct(Some(&w[2]), '(')).count();
        for (line, why) in problems(&src, &english, defines) {
            bad.push(format!("{}:{line}: {why}", f.strip_prefix(&root).unwrap_or(f).display()));
        }
    }
    assert_eq!(defining, 1, "src/gui/state_types/app_voice.rs is where the app's voice is defined");
    assert!(keys >= 5, "the scan found the app's own keys ({keys})");
    assert!(
        bad.is_empty(),
        "The app's own voice takes only keys voice_key! makes from a literal that is in \
         data/i18n/en.json, and nothing else builds a VoiceKey:\n{}",
        bad.join("\n")
    );
}

/// The scanner itself: the definition, literal keys in English (a key inside a C raw string, a
/// comment or a raw string is no call) pass; every way to make a key of other text fails.
#[test]
fn the_scanner_refuses_a_key_that_is_not_a_literal_in_english() {
    let english: BTreeSet<String> = ["owner.claim_help".to_string()].into_iter().collect();
    let def = "pub struct VoiceKey(&'static str);\nimpl VoiceKey { pub const fn __literal(key: &'static str) -> Self { Self(key) } }\n#[macro_export]\nmacro_rules! voice_key {\n    ($k:literal) => {\n        $crate::gui::VoiceKey::__literal($k)\n    };\n}\n";
    assert_eq!(problems(def, &english, true), vec![], "app_voice.rs's own definition");
    let good = "let u = \"https://x\"; let v = AppVoice::say(crate::voice_key!(\n    \"owner.claim_help\"), &[(\"x\", Arg::Words(voice_key!(r\"owner.claim_help\")))]);\n// voice_key!(t_dyn(x)) and VoiceKey::__literal(x) in a comment\nlet s = cr#\"voice_key!(t_dyn(x)) \"quoted\" VoiceKey::__literal(x)\"#; let c = c\"__literal\"; let q = '\"';\n";
    assert_eq!(problems(good, &english, false), vec![], "literal keys in English");
    for hostile in [
        "let k = VoiceKey::__literal(t_dyn(&x));",
        "let k = crate::gui::VoiceKey::__literal(\"owner.claim_help\");",
        "let k = voice_key!(x);",
        "let k = voice_key!(\"no.such.key\");",
        "let k = voice_key!(concat!(\"owner.\", \"claim_help\"));",
        "macro_rules! v { ($k:literal) => { crate::voice_key!($k) } }",
        "macro_rules! voice_key { ($k:expr) => { VoiceKey::__literal($k) } }",
        // A C raw string must not swallow the code after it (the round-10 critic).
        "let s = cr#\"a\"b\"#; let k = VoiceKey::__literal(t_dyn(&x));",
    ] {
        assert!(!problems(hostile, &english, false).is_empty(), "passed: {hostile}");
    }
    let widened = def.replace("($k:literal)", "($k:expr)");
    assert!(!problems(&widened, &english, true).is_empty(), "a matcher widened to $k:expr passed");
    let second = format!("{def}fn x(r: &str) -> VoiceKey {{ VoiceKey::__literal(t_dyn(r)) }}\n");
    assert!(!problems(&second, &english, true).is_empty(), "a second use of the constructor inside app_voice.rs passed");
}
