//! How much of an item there is, said the way a person says it.
//!
//! An item is counted one of two ways, and its id says which (docs/design/ore-to-parts.md,
//! section 3): an id ending in `_g` is a material counted in grams (`steel_beads_g`), every other
//! item is counted each. The ending is the whole rule, so a save, a trade message, a page and a mod
//! all know how to read an amount without looking the item up. Every place that shows an amount
//! uses the words here; the website's copy of them is `web/shared/amount.js`.

/// One kilogram of a material counted in grams: what its price is for, and what one press takes.
pub const KILOGRAM: u32 = 1_000;

/// Whether amounts of this item are grams.
pub fn in_grams(item_id: &str) -> bool {
    item_id.ends_with("_g")
}

/// Grams as people say them: "14 mg", "4.2 g", "850 g", "3.2 kg", "46 kg", "3.1 t".
pub fn mass_words(grams: f64) -> String {
    // One decimal under ten, so 3,240 g reads 3.2 kg; a whole number needs none (3 kg, not 3.0).
    let say = |n: f64, unit: &str| {
        let tenths = (n * 10.0).round() / 10.0;
        if tenths < 10.0 && tenths.fract() != 0.0 {
            format!("{tenths:.1} {unit}")
        } else {
            format!("{} {unit}", grouped(n.round() as u64))
        }
    };
    let g = grams.abs();
    let words = if g == 0.0 {
        "0 g".to_string()
    } else if g < 0.95 {
        say(g * 1e3, "mg")
    } else if g < 999.5 {
        say(g, "g")
    } else if g < 999_500.0 {
        say(g / 1e3, "kg")
    } else {
        say(g / 1e6, "t")
    };
    if grams < 0.0 { format!("-{words}") } else { words }
}

/// An amount of an item on its own: "850 g" or "3". In the desktop app a count is said in the person's
/// language, because some put a word after the number (Chinese: "3 个"), which a weight never takes: so
/// a sentence that holds an amount carries no such word of its own.
pub fn amount(item_id: &str, n: impl Into<u64>) -> String {
    let n = n.into();
    if in_grams(item_id) { mass_words(n as f64) } else { counted(grouped(n)) }
}

#[cfg(feature = "native")]
fn counted(n: String) -> String {
    crate::i18n::tf("common.counted", &[("n", &n)])
}

/// The server cannot know a person's language: what it says stays English.
#[cfg(not(feature = "native"))]
fn counted(n: String) -> String {
    n
}

/// An amount that may hold a part of one, beside its name: "1.4 kg", "0.8 mg", "x1.25" (a batch of the
/// refinery makes a thousandth of a gram of gold).
pub fn badge_part(item_id: &str, n: f64) -> String {
    if in_grams(item_id) {
        return mass_words(n);
    }
    let hundredths = (n.max(0.0) * 100.0).round() / 100.0;
    if hundredths.fract() == 0.0 { badge(item_id, hundredths as u64) } else { format!("x{hundredths}") }
}

/// An amount in a box a person can edit: the same words when they say it exactly, else every gram
/// ("3,540 g", where the words would round it to 3.5 kg), so an amount left alone is unchanged.
pub fn exact(item_id: &str, n: u32) -> String {
    if !in_grams(item_id) {
        return grouped(u64::from(n));
    }
    let words = mass_words(f64::from(n));
    if parse(item_id, &words) == Some(n) { words } else { format!("{} g", grouped(u64::from(n))) }
}

/// An amount beside the item's name, on a tile or a row: "850 g" or "x3".
pub fn badge(item_id: &str, n: impl Into<u64>) -> String {
    let n = n.into();
    if in_grams(item_id) { mass_words(n as f64) } else { format!("x{}", grouped(n)) }
}

/// An amount and the item's name in one phrase: "850 g Steel Beads" or "3 Hammer".
#[cfg(feature = "native")]
pub fn named(item_id: &str, n: impl Into<u64>, name: &str) -> String {
    crate::i18n::tf("common.count_item", &[("n", &amount(item_id, n)), ("item", &name)])
}

#[cfg(not(feature = "native"))]
pub fn named(item_id: &str, n: impl Into<u64>, name: &str) -> String {
    format!("{} {name}", amount(item_id, n))
}

/// An amount as a person types it: "3", "1,250", and for a material "500", "500 g", "3.5 kg", "2,5 kg"
/// or "1.2 t" (a bare number is grams). None when it is not an amount, or is less than one.
pub fn parse(item_id: &str, typed: &str) -> Option<u32> {
    let s = typed.trim().to_lowercase();
    let split = s.find(|c: char| c.is_alphabetic()).unwrap_or(s.len());
    let (number, unit) = (s[..split].trim(), s[split..].trim());
    // A comma marks thousands (1,250) or, in much of the world, the decimals (2,5): thousands when
    // exactly three figures follow it.
    let number = match number.rsplit_once(',') {
        Some((head, tail)) if tail.len() != 3 && !number.contains('.') => format!("{}.{tail}", head.replace(',', "")),
        _ => number.replace(',', ""),
    };
    let n: f64 = number.replace(' ', "").parse().ok()?;
    let grams = match (in_grams(item_id), unit) {
        (true, "" | "g") => n,
        (true, "mg") => n / 1e3,
        (true, "kg") => n * 1e3,
        (true, "t") => n * 1e6,
        (false, "") => n,
        _ => return None,
    };
    let whole = grams.round();
    (whole >= 1.0 && whole <= f64::from(u32::MAX)).then_some(whole as u32)
}

/// How many THINGS an amount is, for a total over many items ("14 items"): a pile of one material is
/// one thing, however much it weighs.
pub fn things(item_id: &str, n: u32) -> u32 {
    if in_grams(item_id) { n.min(1) } else { n }
}

/// The unit a price is for: a kilogram of a material, one of anything else.
pub fn price_unit(item_id: &str) -> u32 {
    if in_grams(item_id) { KILOGRAM } else { 1 }
}

/// How much one press of a "take some" button moves when there are `have`: a tenth of a pile, rounded
/// to a figure a person would pick (100 g, 500 g, 1 kg, 5 kg, 10 kg ...), never more than there is.
/// One, for things counted each.
pub fn step(item_id: &str, have: u32) -> u32 {
    if !in_grams(item_id) {
        return 1.min(have);
    }
    let want = u64::from(have) / 10;
    let mut pick = 100u64;
    'found: for decade in 0..8u32 {
        for lead in [1u64, 5] {
            let n = lead * 100 * 10u64.pow(decade);
            if n > want {
                break 'found;
            }
            pick = n;
        }
    }
    pick.min(u64::from(have)) as u32
}

/// How many fit one slot when an item's own row is not at hand (a restored save, a starting kit): a
/// tonne of a material, which its weight and room stop long before, or 99 of anything else.
pub fn slot_limit(item_id: &str) -> u32 {
    if in_grams(item_id) { 1_000 * KILOGRAM } else { 99 }
}

/// A whole number with its thousands marked: 1,250.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE ENDING SAYS HOW IT IS COUNTED, and the words follow it: grams grow into kilograms and
    /// tonnes, whole numbers carry no ".0", and nothing reads "1000 g" or "1000 kg".
    #[test]
    fn an_amount_reads_the_way_a_person_says_it() {
        for (g, want) in [
            (0.0, "0 g"), (0.22, "220 mg"), (0.0004, "0.4 mg"), (1.0, "1 g"), (4.2, "4.2 g"), (21.0, "21 g"),
            (850.0, "850 g"), (999.4, "999 g"), (999.6, "1 kg"), (1000.0, "1 kg"), (3240.0, "3.2 kg"),
            (12_400.0, "12 kg"), (850_000.0, "850 kg"), (999_600.0, "1 t"), (3_100_000.0, "3.1 t"),
            (4_294_967_295.0, "4,295 t"),
        ] {
            assert_eq!(mass_words(g), want, "{g} g");
        }
        assert_eq!(badge("steel_beads_g", 850u32), "850 g");
        assert_eq!(badge("hammer_0", 3u32), "x3");
        assert_eq!(amount("arrow_0", 1250u32), "1,250");
        assert_eq!(named("steel_beads_g", 3500u32, "Steel Beads"), "3.5 kg Steel Beads");
        assert!(!in_grams("bag_0") && !in_grams("mug"), "only the ending counts, not the letter");
    }

    /// WHAT A PERSON TYPES IS READ THE WAY THEY MEANT IT, the words above included, so an amount
    /// shown in a box and left alone reads back as itself.
    #[test]
    fn a_typed_amount_is_read_as_meant() {
        let steel = |s: &str| parse("steel_beads_g", s);
        for (typed, want) in [
            ("500", Some(500)), ("500 g", Some(500)), ("3.5kg", Some(3_500)), ("3,5 kg", Some(3_500)), ("1,250 g", Some(1_250)),
            ("1.2 T", Some(1_200_000)), ("0.4 g", None), ("0", None), ("-3 kg", None), ("lots", None), ("", None), ("9000 t", None),
        ] {
            assert_eq!(steel(typed), want, "{typed:?}");
        }
        assert_eq!(parse("arrow_0", "1,250"), Some(1_250));
        assert_eq!(parse("arrow_0", "3 kg"), None, "arrows are not weighed out");
        for g in [1, 21, 850, 999, 3_200, 46_000, 3_100_000] {
            assert_eq!(steel(&mass_words(f64::from(g))), Some(g), "{g} g reads back");
        }
        assert_eq!((exact("steel_beads_g", 3_500).as_str(), exact("steel_beads_g", 3_540).as_str()), ("3.5 kg", "3,540 g"));
        for g in [1, 999, 1_001, 3_540, 123_456, 98_765_432] {
            assert_eq!(steel(&exact("steel_beads_g", g)), Some(g), "{g} g in a box reads back");
        }
        assert_eq!((things("steel_beads_g", 3_500), things("steel_beads_g", 0), things("arrow_0", 30)), (1, 0, 30));
    }

    /// ONE PRESS MOVES A USEFUL AMOUNT: about a tenth of the pile, in round figures, never more than
    /// is there and never nothing.
    #[test]
    fn a_press_takes_a_round_tenth_and_never_more_than_there_is() {
        for (have, want) in [(0, 0), (40, 40), (100, 100), (900, 100), (1_000, 100), (5_000, 500), (12_000, 1_000), (60_000, 5_000), (3_000_000, 100_000)] {
            assert_eq!(step("steel_beads_g", have), want, "of {have} g");
        }
        assert_eq!(step("hammer_0", 40), 1);
        assert_eq!(step("hammer_0", 0), 0);
        assert_eq!(step("steel_beads_g", u32::MAX), 100_000_000, "the largest pile there can be");
    }
}
