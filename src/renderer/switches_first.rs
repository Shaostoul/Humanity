//! The big shader's switches asked first and alone, so that what is switched off never reaches the compiler (BUG-982, 2027-01-02).
//!
//! WHY. Each pipeline compiles the big shader with its own switches (`HAS_FINISHES` and the others, 05-overrides.wgsl). A plain
//! `if (HAS_FINISHES) { ... }` that is off costs nothing: the compiler never looks inside. But `if (HAS_FINISHES && g_finish) { ... }` reaches
//! it as a variable that is worked out first, and it finds out only at the end that the whole block can go. Until then it writes out every
//! function called in there, and every one those call. In the ground's shader that was a third of everything: eyes, hair and skin.
//!
//! HOW. `switches_first` turns the second into the first while the shader is put together: `if (HAS_FINISHES) { if (g_finish) { ... } }`. An
//! `else` belongs to both, so it is written out twice, and one of the two always goes. The files themselves stay as they read best.
//! No line moves, so a fault the compiler names stands where it says.

use std::borrow::Cow;

/// `text` with every switch in an `if` asked before whatever it was joined with by `&&`.
pub fn switches_first(text: &str) -> Cow<'_, str> {
    if !text.contains("HAS_") {
        return Cow::Borrowed(text);
    }
    Cow::Owned(nest(text))
}

/// `text` without its comments, each as many spaces: a brace in one is no brace, and every place stays where it was.
fn without_comments(text: &str) -> Vec<u8> {
    let mut out = text.as_bytes().to_vec();
    let mut at = 0;
    while let Some(from) = text[at..].find("//").map(|i| at + i) {
        let to = text[from..].find('\n').map_or(text.len(), |i| from + i);
        out[from..to].fill(b' ');
        at = to;
    }
    out
}

/// Where the bracket that opens at `from` closes.
fn closes(code: &[u8], from: usize) -> Option<usize> {
    let (open, shut) = if code[from] == b'(' { (b'(', b')') } else { (b'{', b'}') };
    let mut depth = 0;
    for (i, c) in code.iter().enumerate().skip(from) {
        if *c == open {
            depth += 1;
        } else if *c == shut {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

/// What `&&` joins in `asked`, or None when an `||` stands beside it.
fn joined(asked: &str) -> Option<Vec<&str>> {
    let code = without_comments(asked);
    let (mut parts, mut depth, mut from, mut i) = (Vec::new(), 0, 0, 0);
    while i < code.len() {
        match code[i] {
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth -= 1,
            b'|' if depth == 0 && code.get(i + 1) == Some(&b'|') => return None,
            b'&' if depth == 0 && code.get(i + 1) == Some(&b'&') => {
                parts.push(asked[from..i].trim());
                from = i + 2;
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    parts.push(asked[from..].trim());
    Some(parts)
}

fn is_switch(part: &str) -> bool {
    let name = part.trim_start_matches('!');
    name.starts_with("HAS_") && name.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

/// Where the `else` that follows a block ending before `from` ends, with every `else if` after it; `from` itself when there is none.
fn else_ends(code: &[u8], mut from: usize) -> Option<usize> {
    loop {
        let next = from + code[from..].iter().take_while(|b| b.is_ascii_whitespace()).count();
        if !code[next..].starts_with(b"else") || code.get(next + 4).is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_') {
            return Some(from);
        }
        let opens = next + code[next..].iter().position(|b| *b == b'{')?;
        from = closes(code, opens)? + 1;
    }
}

/// `text` on one line, without its comments.
fn on_one_line(text: &str) -> String {
    String::from_utf8_lossy(&without_comments(text)).split_ascii_whitespace().collect::<Vec<_>>().join(" ")
}

fn nest(text: &str) -> String {
    let code = without_comments(text);
    let (mut out, mut done, mut at) = (String::with_capacity(text.len() + 8192), 0, 0);
    while let Some(i) = code[at..].windows(4).position(|w| w == b"if (").map(|i| at + i) {
        at = i + 4;
        if i > 0 && (code[i - 1].is_ascii_alphanumeric() || code[i - 1] == b'_') {
            continue;
        }
        let Some((start, end, ends, asked)) = (|| {
            let shut = closes(&code, i + 3)?;
            let start = shut + 1 + code[shut + 1..].iter().position(|b| *b == b'{')?;
            let end = closes(&code, start)? + 1;
            Some((start, end, else_ends(&code, end)?, &text[i + 4..shut]))
        })() else {
            continue;
        };
        let Some(parts) = joined(asked).filter(|p| p.len() > 1 && p.iter().any(|p| is_switch(p))) else { continue };
        let (mut switches, rest): (Vec<&str>, Vec<&str>) = parts.into_iter().partition(|p| is_switch(p));
        let last = if rest.is_empty() { switches.pop().unwrap_or("true").to_string() } else { rest.join(" && ") };
        let (then, other) = (nest(&text[start..end]), nest(&text[end..ends]));
        let again = if other.is_empty() { String::new() } else { format!(" {}", on_one_line(&other)) };
        let mut made = format!("if ({last}) {then}{other}");
        for switch in switches.iter().rev() {
            made = format!("if ({switch}) {{ {made} }}{again}");
        }
        out.push_str(&text[done..i]);
        out.push_str(&made);
        (done, at) = (ends, ends);
    }
    out.push_str(&text[done..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The forms our guards have, each by hand.
    #[test]
    fn a_switch_is_asked_first_and_alone() {
        for (from, to) in [
            ("if (HAS_A && x > 1.0) { f(); }", "if (HAS_A) { if (x > 1.0) { f(); } }"),
            ("if (HAS_A && HAS_B) { f(); }", "if (HAS_A) { if (HAS_B) { f(); } }"),
            ("if (x && HAS_A && y(1, 2)) { f(); } else { g(); }", "if (HAS_A) { if (x && y(1, 2)) { f(); } else { g(); } } else { g(); }"),
            ("if (q) { a(); } else if (HAS_A && x) { f(); } else { g(); }", "if (q) { a(); } else if (HAS_A) { if (x) { f(); } else { g(); } } else { g(); }"),
            ("if (HAS_A && (x || y)) { if (HAS_B && z) { f(); } }", "if (HAS_A) { if ((x || y)) { if (HAS_B) { if (z) { f(); } } } }"),
            ("if (HAS_A && x) { // one } more\n f(); }", "if (HAS_A) { if (x) { // one } more\n f(); } }"),
        ] {
            assert_eq!(switches_first(from), to);
        }
        for same in ["if (HAS_A) { f(); }", "if (HAS_A && x || y) { f(); }", "if (x && y) { f(); }", "let a = HAS_A && x; if (a) { f(); }"] {
            assert_eq!(switches_first(same), same, "nothing to do here");
        }
    }

    /// In the big shader none is left behind something else, it is still a shader, and its lines stand where they stood.
    #[test]
    fn the_big_shader_asks_every_switch_first() {
        let before = crate::renderer::shader_loader::assembled_pbr_source();
        let after = switches_first(before);
        assert!(crate::renderer::shader_loader::validate_wgsl(&after).is_ok(), "no shader any more");
        assert_eq!(before.lines().count(), after.lines().count(), "its lines moved");
        let code = String::from_utf8(without_comments(&after)).unwrap();
        let late: Vec<&str> = code
            .match_indices("if (")
            .filter_map(|(i, _)| Some(&code[i + 4..closes(code.as_bytes(), i + 3)?]))
            .filter(|asked| asked.contains("HAS_") && !is_switch(asked.trim()))
            .collect();
        // A block that may be switched off belongs in an `if` of its own. These hold no block worth that.
        assert!(late.len() <= LATE, "a switch that is not asked first: {late:#?}");
        assert!(before.contains("if (HAS_FINISHES && g_finish) {"), "the test would see nothing");
    }

    /// How many ask a switch among other things and have no block behind it that only the switch opens.
    const LATE: usize = 1;
}
