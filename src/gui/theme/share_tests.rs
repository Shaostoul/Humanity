//! A theme kept, sent and put on (share.rs), and what someone else's may not do.

use super::*;
use crate::gui::theme::parts::{tests::changed, PARTS};
use serde_json::json;

fn values(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(values) => values,
        other => panic!("a set of values: {other:?}"),
    }
}

/// THE WHOLE LOOK GOES INTO A THEME AND COMES OUT OF IT THE SAME: every value of every part changed, written,
/// read by an app with the shipped look, put on: the same look. What a person set for themselves is not in
/// it, and theirs is left alone.
#[test]
fn a_whole_look_goes_into_a_theme_and_comes_out_the_same() {
    let mut mine = changed();
    mine.lines.width = 3.0;
    (mine.icons, mine.text, mine.lines) = (mine.icons.sane(), mine.text.sane(), mine.lines.sane());
    (mine.game, mine.ground) = (mine.game.sane(), mine.ground.sane());
    mine.icons_own.insert("home".to_string(), IconLook { border: 3.0, ..Default::default() });
    for name in ["row_height", "attack_indicator_style"] {
        assert_ne!(named(&mine)[name], named(Theme::as_shipped())[name]);
    }
    let sent = ThemeFile::of(values_of(&mine), " Night\u{202e} garden\n", "Ada");
    let text = sent.text();
    let read = ThemeFile::read(&text).expect("it reads");
    assert_eq!((read.name.as_str(), read.by.as_str()), ("Night garden", "Ada"), "a name is one plain line");

    let mut theirs = Theme::as_shipped().clone();
    theirs.touch_target = 60.0;
    theirs.font_size_body = 20.0;
    theirs.text.letters = 0.12;
    theirs.cheats_enabled = !theirs.cheats_enabled;
    let before = theirs.clone();
    assert_eq!(theirs.wear(&read.values), Vec::<String>::new(), "everything of it was used");
    let (now, sent) = (named(&theirs), named(&mine));
    let mut held = 0;
    for (name, value) in &now {
        let part = part_of(name, value.is_array());
        if part.is_none() || own(name) {
            assert_eq!(value, &named(&before)[name], "{name} is the person's own");
        } else if name != "text" {
            // A number past the end of its slider is held there.
            let limit = |v: &Value| ready::range(name).and_then(|r| Some(json!((v.as_f64()? as f32).clamp(*r.start(), *r.end())))).unwrap_or_else(|| v.clone());
            match value {
                Value::Number(n) => assert!((n.as_f64().unwrap_or(0.0) - limit(&sent[name]).as_f64().unwrap_or(9e9)).abs() < 1e-3, "{name}: {value} for {}", sent[name]),
                Value::Object(_) if name == "icons_own" => {} // below
                Value::Object(_) => assert_eq!(differing(value, &sent[name], &[]), Map::new(), "{name} arrived"),
                _ => assert_eq!(written(value), written(&sent[name]), "{name} arrived"),
            }
            held += 1;
        }
    }
    assert!(held > 150, "the values were compared: {held}");
    assert_eq!((theirs.text.letters, theirs.text.border), (0.12, mine.text.border), "their room between letters, the theme's border");
    assert_eq!(values_of(&theirs)["icons_own"], json!({ "home": { "border": 3.0 } }), "an icon's own look says only what differs");
}

/// THE FONT IS THE PERSON'S UNLESS THE THEME NAMES ONE, and a theme takes the place of the one before it.
#[test]
fn a_theme_replaces_the_one_before_and_leaves_the_font() {
    let mut theme = Theme::as_shipped().clone();
    theme.text.font = "OpenDyslexic".to_string();
    theme.wear(&values(json!({ "accent": "#112233", "lines": { "glow": 4 } })));
    theme.wear(&values(json!({ "danger": "#445566" })));
    assert_eq!(values_of(&theme), values(json!({ "danger": "#445566", "text": { "font": "OpenDyslexic" } })), "nothing of the first is left, but the font");
    assert!(is_on(&values(json!({ "danger": "#445566" })), &theme), "and it is seen to be on, whatever font the person has");
    assert!(!is_on(&Map::new(), &theme));
    theme.wear(&values(json!({ "text": { "font": "Georgia" } })));
    assert_eq!(theme.text.font, "Georgia");
}

/// A THEME WITH A LIGHT PAGE STARTS FROM THE LIGHT LOOK, so one that names a pale page and nothing else can
/// be read; it says it is light even where it is just that look, and a dark one after it is dark again.
#[test]
fn a_light_page_starts_from_the_light_look() {
    let mut theme = Theme::as_shipped().clone();
    theme.wear(&values(json!({ "bg_primary": "#fff4c2" })));
    assert!(theme.is_light());
    for (what, ink, on) in [("words", theme.text_primary(), theme.bg_primary()), ("quiet words", theme.text_muted(), theme.bg_primary()), ("words on a card", theme.text_primary(), theme.bg_card())] {
        assert!(Theme::contrast(ink, on) >= 4.5, "{what} can be read");
    }
    assert_eq!(values_of(&theme), values(json!({ "bg_primary": "#fff4c2" })), "it names what it changes of the light look");
    let light = all();
    let light = light.iter().find(|made| made.id == "light").expect("the light theme");
    assert_eq!(light.worn.values, values(json!({ "bg_primary": "#f4f4f4" })), "the light look itself still says it is light");
    theme.wear(&light.worn.values);
    assert_eq!(named(&theme)["text_primary"], named(&light.worn.look)["text_primary"]);
    theme.wear(&Map::new());
    assert_eq!(values_of(&theme), Map::new(), "and back to the look the app comes with");
}

/// WHAT DOES NOT FIT IS LEFT OUT AND NAMED, AND THE REST IS USED: names of nothing, of what is no look, of
/// what is the person's own; a value of another kind; a number past its range, held to it.
#[test]
fn a_bad_value_is_left_out_and_a_large_one_is_held() {
    let mut theme = Theme::as_shipped().clone();
    let was = named(&theme);
    let left = theme.wear(&values(json!({
        "accent": "#00ff00", "border_radius": 5000, "hover_outline_width": -3, "nav_active_border_animation": 250,
        "cheats_enabled": true, "z_tooltip": 1, "nav_dev_visible": false, "max_messages": 9, "touch_target": 24, "font_size_body": 8, "animations_enabled": false,
        "danger": "red", "success": [1, 2, 3], "warning": "#12", "row_height": "tall", "icon_size": null, "no_such": 4, "__proto__": {},
        "text": { "letters": 0.2, "border": 400, "shadow_x": "far", "evil": 1 }, "lines": "dashed", "icons": { "border_color": "#0000007f" },
    })));
    let of = |name: &str| named(&theme)[name].clone();
    assert_eq!(theme.accent, (0.0, 1.0, 0.0, 1.0));
    assert_eq!((theme.border_radius, theme.hover_outline_width, theme.nav_active_border_animation), (16.0, 1.0, 3), "held to their ranges");
    assert_eq!((theme.text.border, theme.text.letters, written(&json!(theme.icons.border_color))), (3.0, 0.0, json!("#0000007f")));
    for name in ["cheats_enabled", "z_tooltip", "nav_dev_visible", "max_messages", "touch_target", "font_size_body", "animations_enabled", "danger", "success", "warning", "row_height", "icon_size", "lines"] {
        assert_eq!(of(name), was[name], "{name} is as it was");
        assert!(left.iter().any(|l| l == name), "{name} is named: {left:?}");
    }
    for name in ["no_such", "__proto__", "text.letters", "text.shadow_x", "text.evil"] {
        assert!(left.iter().any(|l| l == name), "{name} is named: {left:?}");
    }
    assert_eq!(left.len(), 18, "and nothing else is: {left:?}");
}

/// WHAT IS NO THEME IS REFUSED WITH THE WORDS THAT SAY WHY.
#[test]
fn what_is_no_theme_is_refused() {
    let big = format!("{{\"humanityos_theme\":1,\"name\":\"{}\",\"values\":{{}}}}", "a".repeat(MOST_BYTES as usize));
    for (text, why) in [
        ("", "not_a_theme"),
        ("hello", "not_a_theme"),
        ("{\"accent\":\"#ffffff\"}", "not_a_theme"),
        ("{\"humanityos_theme\":1,\"values\":[1]}", "not_a_theme"),
        ("{\"humanityos_theme\":2,\"values\":{}}", "newer"),
        (big.as_str(), "too_big"),
    ] {
        let key = format!("theme_page.themes.{why}");
        assert_eq!(ThemeFile::read(text), Err(key.as_str()), "{:.60}", text);
        assert_ne!(humanity_core::i18n::t_dyn(&key), key, "{why} has its words");
    }
    assert_eq!(ThemeFile::open(Path::new("no_such_theme.json")), Err("theme_page.themes.unreadable"));
    // Pasted out of a message, with a line round it.
    assert!(ThemeFile::read("\n  {\"humanityos_theme\":1,\"values\":{}}  \n").is_ok());
}

/// EVERY NUMBER OF A LOOK HAS ITS RANGE, the look the app comes with is inside it, and the ranges name
/// nothing else, so no number of someone's theme goes unchecked and no slider is without its ends.
#[test]
fn every_number_has_a_range_and_the_shipped_one_is_inside() {
    #[derive(Deserialize)]
    struct File {
        own: Vec<String>,
        ranges: std::collections::BTreeMap<String, (f32, f32)>,
    }
    let file: File = serde_json::from_str(humanity_core::embedded_data::THEME_RANGES_JSON).expect("the ranges read");
    let shipped = named(Theme::as_shipped());
    let numbers: Vec<&String> = shipped.iter().filter(|(name, v)| v.is_number() && part_of(name, false).is_some()).map(|(name, _)| name).collect();
    assert_eq!(numbers, file.ranges.keys().collect::<Vec<_>>(), "a range for each, and for nothing else");
    for name in numbers {
        let (range, now) = (ready::range(name).expect("a range"), shipped[name].as_f64().unwrap_or(f64::NAN) as f32);
        assert!(range.contains(&now), "{name}: {now} is inside {range:?}");
    }
    // What is the person's own is named there too, for the website.
    assert_eq!(file.own.iter().collect::<Vec<_>>(), shipped.keys().filter(|name| own(name)).collect::<Vec<_>>());
    // Each slider asks for its own value's range.
    let mut asked = 0;
    for part in PARTS {
        let src = std::fs::read_to_string(format!("{}/src/gui/pages/theme_page/{part}.rs", env!("HUMANITY_REPO_ROOT"))).expect("the part's file");
        for piece in src.split("&mut theme.").skip(1).filter(|p| p.contains(", size(\"")) {
            let Some((name, rest)) = piece.split_once(", size(\"").filter(|(name, _)| name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')) else { continue };
            assert!(rest.starts_with(&format!("{name}\")")), "{part}.rs: {name}'s slider has its own range");
            asked += 1;
        }
    }
    assert!(asked > 60, "the sliders were read: {asked}");
}

/// EVERY READY-MADE THEME IS USED WHOLE, HAS ITS WORDS, LOOKS LIKE NO OTHER, AND CAN BE READ: its words on
/// each ground they are written on by WCAG's 4.5 to 1, and its accent's ink on it.
#[test]
fn the_ready_made_themes_are_whole_and_can_be_read() {
    let bytes = std::fs::read(format!("{}/data/{FILE}", env!("HUMANITY_REPO_ROOT"))).expect("the themes");
    let file: Value = serde_json::from_slice(&bytes).expect("they read");
    let made = parse(&bytes).expect("they read");
    assert!(made.len() >= 6 && made.iter().any(|m| m.id == "light" && m.worn.look.is_light()) && made.iter().any(|m| m.id == "plain" && m.worn.values.is_empty()));
    for (at, one) in made.iter().enumerate() {
        let id = &one.id;
        let mut look = Theme::as_shipped().clone();
        assert_eq!(look.wear(&values(file["themes"][at]["values"].clone())), Vec::<String>::new(), "{id} is used whole");
        assert!(made[..at].iter().all(|other| other.worn.values != one.worn.values), "{id} looks like none before it");
        assert_ne!(one.name, *id, "{id} has its words");
        for (words, ink) in [("text", look.text_primary()), ("quieter text", look.text_secondary()), ("quiet text", look.text_muted()), ("strong text", look.text_strong())] {
            for (ground, on) in [("the page", look.bg_primary()), ("a panel", look.bg_panel()), ("a card", look.bg_card()), ("a window", look.bg_secondary()), ("the side", look.bg_sidebar()), ("a striped row", look.row_stripe())] {
                let seen = Theme::contrast(ink, on);
                assert!(seen >= 4.5, "{id}: {words} on {ground} is {seen:.1} to 1");
            }
        }
        let seen = Theme::contrast(look.text_on_accent(), look.accent());
        assert!(seen >= 4.5, "{id}: the words on its buttons are {seen:.1} to 1");
    }
}

/// KEPT IN A FOLDER, FOUND AGAIN BY NAME, IN PLACE OF ONE BY THE SAME NAME; a name no file can have still
/// makes one, and a file that is no theme is passed over.
#[test]
fn a_theme_is_kept_in_its_folder_and_found_again() {
    let folder = std::env::temp_dir().join(format!("hos-themes-{}", std::process::id()));
    let of = |accent: &str, name: &str| ThemeFile::of(values(json!({ "accent": accent })), name, "");
    assert!(own_in(&folder).is_empty(), "no folder yet");
    for (accent, name) in [("#0000ff", "Sea"), ("#112233", "../../autumn: 50%?"), ("#ff0000", "Sea")] {
        let theme = of(accent, name);
        assert!(theme.path(&folder).parent() == Some(folder.as_path()), "{name:?} stays in the folder");
        assert!(theme.keep(&folder), "{name:?} is kept");
    }
    std::fs::write(folder.join("notes.json"), "{}").expect("another file");
    let own = own_in(&folder);
    assert_eq!(own.iter().map(|o| o.file.name.as_str()).collect::<Vec<_>>(), ["../../autumn: 50%?", "Sea"]);
    assert_eq!(own[1].worn.values, values(json!({ "accent": "#ff0000" })), "the later one took its place");
    let _ = std::fs::remove_dir_all(&folder);
}

/// Choosing the accent the look comes with puts back its own shades, so nothing is left to keep; another
/// brings shades of its own, on either ground.
#[test]
fn an_accent_brings_its_shades_and_the_shipped_one_its_own() {
    for light in [false, true] {
        let mut theme = start(light);
        let was = values_of(&theme);
        theme.accent = (0.2, 0.4, 0.9, 1.0);
        theme.shade_accent();
        let now = values_of(&theme);
        assert!(["accent", "accent_hover"].iter().all(|name| now.contains_key(*name)), "{now:?}");
        theme.accent = color_of(&hex_of(start(light).accent)).unwrap(); // as a button names it, in 255 steps
        theme.shade_accent();
        assert_eq!(values_of(&theme), was);
    }
    // One of the ready-made ones is the app's own, so it is the one shown as chosen from the start.
    assert_eq!(ready::accents().iter().filter(|(_, color)| Theme::c32(color) == Theme::as_shipped().accent()).count(), 1);
}
