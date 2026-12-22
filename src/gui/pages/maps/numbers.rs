//! How the Maps page writes its numbers and names: distances in km, thousands with commas, a body's
//! name with its first letter capitalised. Moved out of `maps/mod.rs` on 2026-12-17 (the file-size
//! ratchet), unchanged, when the Compare ships view joined the page.

use humanity_core::i18n::{has, t_dyn, tf};

pub(super) fn format_km(km: f64) -> String {
    if km >= 1.0e6 { tf("maps.million_km", &[("n", &format!("{:.2}", km / 1.0e6))]) }
    else if km >= 1.0e3 { format!("{} km", format_with_commas(km as i64)) }
    else { format!("{:.1} km", km) }
}

pub(super) fn titlecase(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(c) => c.to_uppercase().chain(chars).collect(),
    }
}

/// What a body is ("Gas giant"), from the star system file's `type`. A type a mod adds shows as it is written.
pub(super) fn body_type_word(body_type: &str) -> String {
    let key = format!("maps.body_type.{body_type}");
    if has(&key) { t_dyn(&key).to_string() } else { titlecase(&body_type.replace('_', " ")) }
}

/// A body's name in the person's language ("Earth"), from its id; the id with a capital where the star
/// system file holds no such body.
pub(super) fn body_name(id: &str) -> String {
    humanity_core::cosmos::find_body(id).map_or_else(|| titlecase(id), |b| b.shown.clone())
}

pub(super) fn format_with_commas(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 { out.push(','); }
        out.push(ch);
    }
    if n < 0 { out.push('-'); }
    out.chars().rev().collect()
}
