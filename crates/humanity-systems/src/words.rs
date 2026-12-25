//! The simulation's words by key: `humanity_core::words` (the app's language, or the server's
//! English), with the names a notice gives a machine or a garden bed.

pub use humanity_core::words::{add_sentence, aside, clauses, known, labelled, list_and, list_or, sentences, sentences_of, t, t_dyn, tf, tn};

/// What a notice calls a machine or a garden bed it knows only by its id. English makes words of the
/// id ("grow_bed_2" is "grow bed 2"). Another language takes the machine's own name from the catalog,
/// which holds it in that language, and keeps the number; an id no shipped home or catalog knows
/// stays the id's words.
pub fn placed(id: &str) -> String {
    let plain = id.replace('_', " ");
    if humanity_core::data_words::language() == "en" {
        return plain;
    }
    static NAMES: humanity_core::data_words::PerLanguage<std::collections::HashMap<String, String>> = humanity_core::data_words::PerLanguage::new();
    let names = NAMES.get(|| {
        let dir = humanity_core::storage::data_dir().join("machines");
        let labels: std::collections::HashMap<String, String> = humanity_ship::machines::catalog::MachineCatalog::load(Some(&dir))
            .defs()
            .into_iter()
            .filter(|(_, d)| !d.label.is_empty())
            .map(|(kind, d)| (kind, d.label))
            .collect();
        // The shipped homes give some machines short ids ("courtbed_3" is a grow bed).
        let mut named = labels.clone();
        for file in ["home.ron", "home_solo.ron", "home_cell.ron", "ship.ron"] {
            let Some(home) = humanity_ship::machines::MachineHome::load_file(&dir.join(file)) else { continue };
            for m in &home.instances {
                let stem = m.id.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_');
                if let Some(label) = labels.get(&m.machine) {
                    named.entry(stem.to_string()).or_insert_with(|| label.clone());
                }
            }
        }
        named
    });
    // One in a further town centre goes by its name beside Main Street.
    let id = humanity_ship::ring_plots::centre_of(id).0;
    let stem = id.trim_end_matches(|c: char| c.is_ascii_digit());
    let number = &id[stem.len()..];
    let stem = stem.trim_end_matches('_');
    match names.get(stem).or_else(|| names.get(&format!("aeroponic_tower_{stem}"))) {
        Some(name) if number.is_empty() => name.clone(),
        Some(name) => format!("{name} {number}"),
        None => plain,
    }
}

#[cfg(all(test, feature = "native"))]
mod tests {
    use super::*;

    /// A notice names a garden bed in the person's language, and English keeps the id's words.
    #[test]
    fn a_bed_is_named_in_the_persons_language() {
        assert_eq!(placed("grow_bed_2"), "grow bed 2");
        assert!(humanity_core::i18n::set_language("zh"));
        let said = [placed("grow_bed_2"), placed("courtbed_3"), placed("grow_bed"), placed("no_such_thing_4")];
        humanity_core::i18n::set_language("en");
        let latin = |s: &str| s.chars().any(|c| c.is_ascii_alphabetic());
        assert!(!latin(&said[0]) && said[0].ends_with(" 2"), "{said:?}");
        assert_eq!(said[1], format!("{} 3", said[2]), "a shipped home's short id takes its machine's name: {said:?}");
        assert_eq!(said[3], "no such thing 4", "an id nothing knows keeps its words: {said:?}");
    }
}
