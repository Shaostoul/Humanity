//! The theme's values by the part of the Theme page that changes them (pages/theme_page/), so a part can
//! be put back to how the app comes, or to how it was last saved, without touching the others.

use serde_json::Value;

use super::Theme;

/// The theme's values by name, as serde holds them: a colour is a list, a look of its own a set.
pub(super) fn named(theme: &Theme) -> serde_json::Map<String, Value> {
    match serde_json::to_value(theme) {
        Ok(Value::Object(values)) => values,
        _ => serde_json::Map::new(),
    }
}

/// The parts that change the theme's values, by their ids on the Theme page.
pub const PARTS: [&str; 10] = ["charts", "colors", "controls", "corners", "game", "icons", "lines", "movement", "panels", "text"];

/// The part a value belongs to, by its name in data/gui/theme.ron and whether it is a colour. None: not a
/// look (the cheats and Developer mode switches, the order things are drawn in, how many messages are
/// kept), so no button of the page puts it back.
pub fn part_of(name: &str, color: bool) -> Option<&'static str> {
    let starts = |p: &[&str]| p.iter().any(|p| name.starts_with(p));
    if starts(&["z_", "cheats_", "nav_dev_visible", "max_messages"]) {
        None
    } else if starts(&["attack_", "animations_"]) || name.contains("_animation") {
        Some("movement")
    } else if starts(&["chart_", "map_"]) {
        Some("charts")
    } else if name == "game" {
        Some("game")
    } else if name == "ground" {
        Some("panels")
    } else if matches!(name, "icons" | "icons_own") {
        Some("icons")
    } else if matches!(name, "lines" | "border" | "border_focus") || name.starts_with("border_radius") || name.ends_with("_radius") && !name.starts_with("slider") {
        Some("lines")
    } else if matches!(name, "text" | "small_size" | "body_size" | "name_size" | "heading_size" | "title_size") || name.starts_with("font_size_") {
        Some("text")
    } else if starts(&["realm_", "nav_cat_"]) || (!color && name.starts_with("nav_")) {
        Some("corners")
    } else if !starts(&["hover_", "pressed_"]) && (color || name == "emoji_outline_width" || name.starts_with("person_")) {
        Some("colors")
    } else {
        Some("controls")
    }
}

impl Theme {
    /// The look the app comes with: the theme file built into it, whatever the one on disk holds now.
    pub fn as_shipped() -> &'static Theme {
        static SHIPPED: std::sync::OnceLock<Theme> = std::sync::OnceLock::new();
        SHIPPED.get_or_init(|| ron::from_str(humanity_core::embedded_data::THEME_RON).unwrap_or_else(|_| super::default_theme()))
    }

    /// Take one part's values from `other` (`None`: every part's), leaving the rest as they are.
    pub fn take_part(&mut self, other: &Theme, part: Option<&str>) {
        self.take(other, |name, color| {
            let of = part_of(name, color);
            of.is_some() && part.is_none_or(|p| of == Some(p))
        });
    }

    /// Take the values `which` says from `other`; it is asked with a value's name and whether it is a colour.
    pub(super) fn take(&mut self, other: &Theme, which: impl Fn(&str, bool) -> bool) {
        let mut mine = named(self);
        for (name, value) in named(other) {
            if which(&name, value.is_array()) {
                mine.insert(name, value);
            }
        }
        match serde_json::from_value(Value::Object(mine)) {
            // The alert's line colour is no part of the file (theme.rs): it stays as this frame has it.
            Ok(theme) => *self = Theme { alert_edges: self.alert_edges, ..theme },
            Err(e) => log::warn!("Theme: a part could not be put back: {e}"),
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use super::named as values;

    /// A theme with every value changed.
    pub(crate) fn changed() -> Theme {
        fn other(v: &Value) -> Value {
            match v {
                Value::Bool(b) => Value::Bool(!b),
                Value::Array(_) => serde_json::json!([0.25, 0.5, 0.75, 0.5]),
                Value::Number(n) if n.is_f64() => serde_json::json!(n.as_f64().unwrap_or(0.0) + 0.5),
                Value::Number(n) => serde_json::json!(n.as_u64().unwrap_or(0) + 1),
                Value::String(s) if s == "solid" => Value::from("dotted"), // the lines' pattern
                Value::String(s) if s == "dot" => Value::from("cross"),     // the crosshair
                Value::String(_) => Value::from("Courier New"),              // the words' font, the ground's file
                Value::Object(none) if none.is_empty() => serde_json::json!({ "home": {} }), // the icons' own looks
                Value::Object(some) => Value::Object(some.iter().map(|(name, v)| (name.clone(), other(v))).collect()),
                other => panic!("a value of a kind this test does not know: {other:?}"),
            }
        }
        let all = other(&Value::Object(values(Theme::as_shipped())));
        serde_json::from_value(all).expect("a changed theme is a theme")
    }

    /// How many values a part has at least: six, or `held` for one whose look is a set of its own (the icons
    /// have a second, each icon's own). tests/theme_editor_coverage.rs counts the rows of those.
    fn least(part: &str, held: usize) -> usize {
        match part {
            "icons" => held,
            "game" | "panels" => held.min(1),
            _ => 6,
        }
    }

    /// A PART PUT BACK IS AS THE APP COMES, AND NOTHING ELSE MOVES: for each part, every value of it is
    /// the shipped one again and every other value is still the person's; all parts together leave only
    /// the switches and the drawing order as they were.
    #[test]
    fn a_part_put_back_touches_only_its_own_values() {
        let (shipped, mine) = (values(Theme::as_shipped()), values(&changed()));
        for (name, v) in &mine {
            assert_ne!(v, &shipped[name], "{name} was changed first");
        }
        for part in PARTS {
            let mut theme = changed();
            theme.take_part(Theme::as_shipped(), Some(part));
            let now = values(&theme);
            let mut back = 0;
            for (name, v) in &now {
                if part_of(name, v.is_array()) == Some(part) {
                    assert_eq!(v, &shipped[name], "{part}: {name} is as the app comes");
                    back += 1;
                } else {
                    assert_eq!(v, &mine[name], "{part}: {name} is not this part's");
                }
            }
            assert!(back >= least(part, 2), "{part} has values of its own: {back}");
        }
        let mut theme = changed();
        theme.take_part(Theme::as_shipped(), None);
        assert!(theme.cheats_enabled != Theme::as_shipped().cheats_enabled && theme.nav_dev_visible != Theme::as_shipped().nav_dev_visible, "the switches stay the person's");
        assert_eq!(theme.accent, Theme::as_shipped().accent);
        assert_eq!(theme.realm_life_deep, Theme::as_shipped().realm_life_deep);
        assert_eq!(theme.row_height, Theme::as_shipped().row_height);
    }

    /// EACH VALUE IS PUT BACK FROM THE PART THAT CHANGES IT: every row of a part's file names a value that
    /// part's button puts back, so "Put this part back" never leaves one of its own rows behind.
    #[test]
    fn every_row_is_put_back_by_its_own_part() {
        let shipped = values(Theme::as_shipped());
        for part in PARTS {
            let path = format!("{}/src/gui/pages/theme_page/{part}.rs", env!("HUMANITY_REPO_ROOT"));
            let src = std::fs::read_to_string(&path).expect("the part's file");
            let mut rows = 0;
            for piece in src.split("&mut theme.").skip(1) {
                let name: String = piece.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                let color = shipped.get(&name).unwrap_or_else(|| panic!("{part}.rs: theme.ron has {name}")).is_array();
                assert_eq!(part_of(&name, color), Some(part), "{name} is changed in {part}.rs");
                rows += 1;
            }
            assert!(rows >= least(part, 0), "{part}.rs has rows: {rows}");
        }
    }
}
