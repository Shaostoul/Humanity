use super::*;
use crate::gui::GuiState;

fn level(id: &str, does: f64, bytes: u64) -> Level {
    Level { id: id.into(), name: id.to_uppercase(), does, bytes }
}

fn preset() -> GraphicsPreset {
    parse(r#"{"presets":[{"id":"best","name":"Best","kept":true,"together":[["cloud_quality","cloud_res_div"]],"values":{"cloud_quality":"highest","cloud_res_div":1,"effects":"highest"}}]}"#).unwrap().remove(0)
}

/// A program started with `config` as its config.json.
fn started(config: &Value) -> GuiState {
    let mut state = GuiState::default();
    serde_json::from_value::<AppConfig>(config.clone()).unwrap().apply_to_gui_state(&mut state);
    state
}

/// What config.json holds after a save.
fn saved(state: &mut GuiState) -> Value {
    settle(state);
    AppConfig::from_gui_state(state).saved_value().unwrap()
}

/// THE HIGHEST IS BY WHAT A LEVEL DOES, and not by where it stands in its file or what it is called: one that an
/// update adds anywhere in a list is taken by itself. A number is taken as it is written.
///
/// Seen red 2026-12-23 with the levels taken by name: "light" for "full".
#[test]
fn the_highest_level_is_the_one_that_does_the_most() {
    let lists = |more: bool| {
        move |key: &str| match key {
            "effects" => vec![level("full", 2.0, 0), level("light", 1.0, 0)],
            _ if more => vec![level("ultra", 3.0, 0), level("cinema", 9.0, 0), level("low", 1.0, 0)],
            _ => vec![level("ultra", 3.0, 0), level("low", 1.0, 0)],
        }
    };
    let now = worked_out(&preset(), None, lists(false));
    assert_eq!(Value::from(now.values), json!({"cloud_quality": "ultra", "cloud_res_div": 1, "effects": "full"}));
    assert!(now.passed.is_empty());
    assert_eq!(worked_out(&preset(), None, lists(true)).values["cloud_quality"], "cinema", "a level added later");
}

/// A LEVEL THIS COMPUTER CANNOT HOLD IS PASSED OVER for the next one down, and which one is said. When even the least
/// is too much, the least is taken: a setting never goes without a value.
///
/// Seen red 2026-12-23 with the card's memory not looked at: "ultra", nothing passed over.
#[test]
fn a_level_too_big_for_the_card_is_passed_over() {
    let lists = |_: &str| vec![level("low", 1.0, 100), level("high", 2.0, 300), level("ultra", 3.0, 900)];
    let on = |memory: Option<u64>| {
        let best = worked_out(&preset(), memory, lists);
        (best.values["effects"].as_str().unwrap().to_string(), best.passed.iter().find(|p| p.key == "effects").map(|p| (p.name.clone(), p.bytes)))
    };
    assert_eq!(on(None), ("ultra".into(), None), "a card that has not said how much it has");
    assert_eq!(on(Some(3600)), ("ultra".into(), None), "exactly a quarter");
    assert_eq!(on(Some(3500)), ("high".into(), Some(("ULTRA".into(), 900))));
    assert_eq!(on(Some(200)), ("low".into(), Some(("ULTRA".into(), 900))));
}

/// WHAT THE FURNITURE HOLDS IS KNOWN WHEN THE CHOICE IS WORKED OUT, at the start, before there is a home to measure: with no
/// size to weigh, the highest would be taken on a card far too small for it (the critic, 2026-12-23). The clothes' half:
/// engine/look_textures.rs.
///
/// Seen red 2026-12-23 with no figure for the furniture before a home is built: "bytes: 0".
#[test]
fn the_furnitures_size_is_known_at_a_start() {
    let full = levels_of("furniture_detail").into_iter().max_by(|a, b| a.does.total_cmp(&b.does)).unwrap();
    assert!(full.bytes > 100 << 20, "{full:?}");
    let p = GraphicsPreset { values: json!({"furniture_detail": "highest"}).as_object().unwrap().clone(), ..preset() };
    let best = worked_out(&p, Some(1 << 30), levels_of);
    assert_eq!(best.passed.first().map(|p| p.bytes), Some(full.bytes), "a card of 1 GB: {best:?}");
}

/// THE CHOICE IS SAVED AND ITS VALUES NEVER ARE: config.json keeps the person's own value of every setting, whatever is
/// laid over it, so ending the choice gives each of them back.
///
/// Seen red 2026-12-23 with a save that keeps what was laid over: "ultra" where config.json held "medium".
#[test]
fn the_persons_own_settings_stay_beneath_it() {
    let own = json!({"cloud_quality": "medium", "cloud_res_div": 3, "mirror_reflections": "low", "grass_far_m": 30.0, "planet_clouds": false, "graphics_best": true});
    let mut state = started(&own);
    let s = &state.prefs.settings;
    assert_eq!((s.cloud_quality.as_str(), s.mirror_reflections.as_str(), s.grass_far_m, s.planet_clouds), ("ultra", "high", 80.0, true));
    assert_eq!(state.world_dev.cloud_dev_res_div, 1);
    let file = saved(&mut state);
    for (k, v) in own.as_object().unwrap() {
        assert_eq!(&file[k], v, "{k} as config.json keeps it");
    }
    assert_eq!(file["graphics_held"], json!([]));
    // The next start reads that file, and is where this one was.
    let mut again = started(&file);
    assert_eq!(again.prefs.settings.cloud_quality, "ultra");
    assert_eq!(saved(&mut again), file);

    end(&mut state);
    let s = &state.prefs.settings;
    assert_eq!((s.cloud_quality.as_str(), s.mirror_reflections.as_str(), s.grass_far_m, s.planet_clouds), ("medium", "low", 30.0, false));
    assert_eq!(state.world_dev.cloud_dev_res_div, 3);
    assert_eq!(saved(&mut state)["graphics_best"], false);
}

/// WHAT SOMEBODY CHANGES STAYS AS THEY SET IT, with what goes with it, and the choice stays on for all the others; the next
/// start keeps it so, and one press gives it to the best again.
///
/// Seen red 2026-12-23 with the settings that go together not held together: 1 for 2.
#[test]
fn a_setting_changed_while_it_is_chosen_is_held_back() {
    let mut state = started(&json!({"cloud_quality": "low", "cloud_res_div": 2, "graphics_best": true}));
    assert!(held_back(&state).is_empty());
    state.prefs.settings.cloud_quality = "high".into();
    let file = saved(&mut state);
    assert_eq!(state.world_dev.cloud_dev_res_div, 2, "the clouds' picture size goes with their quality");
    assert_eq!((&file["cloud_quality"], &file["cloud_res_div"], &file["graphics_best"]), (&json!("high"), &json!(2), &json!(true)));
    assert_eq!(file["graphics_held"], json!(["cloud_quality", "cloud_res_div"]));

    let mut state = started(&file);
    assert_eq!((state.prefs.settings.cloud_quality.as_str(), state.world_dev.cloud_dev_res_div), ("high", 2));
    assert_eq!(state.prefs.settings.effects, "full", "the others are at their best");
    assert_eq!(held_back(&state), [("cloud_quality".to_string(), json!("high"))], "said once, by the one that was changed");

    give_back(&mut state, "cloud_quality");
    assert_eq!((state.prefs.settings.cloud_quality.as_str(), state.world_dev.cloud_dev_res_div), ("ultra", 1));
    let file = saved(&mut state);
    assert_eq!((&file["cloud_quality"], &file["graphics_held"]), (&json!("high"), &json!([])), "their own is kept beneath");

    // One that goes with nothing: held alone.
    state.prefs.settings.grass_far_m = 40.0;
    assert_eq!(saved(&mut state)["graphics_held"], json!(["grass_far_m"]));
    assert_eq!(state.prefs.settings.cloud_quality, "ultra");
}

/// ANOTHER PRESET ENDS IT, with that preset's own values; choosing it again holds back what was held before.
///
/// Seen red 2026-12-23 with every preset kept: still on, and nothing of Ultra's.
#[test]
fn another_preset_ends_it_and_what_was_held_is_remembered() {
    let all = all();
    let of = |id: &str| all.iter().find(|p| p.id == id).unwrap();
    let mut state = started(&json!({"cloud_quality": "low"}));
    choose(&mut state, &of("best"));
    assert_eq!((state.prefs.settings.best.on, state.prefs.settings.cloud_quality.as_str()), (true, "ultra"));
    state.prefs.settings.film_blur = false;
    saved(&mut state);
    choose(&mut state, &of("ultra"));
    let s = &state.prefs.settings;
    assert_eq!((s.best.on, s.bounced_light_detail.as_str(), s.film_blur, state.world_dev.cloud_dev_res_div), (false, "high", false, 2));
    choose(&mut state, &of("best"));
    let s = &state.prefs.settings;
    assert_eq!((s.best.on, s.bounced_light_detail.as_str(), s.film_blur), (true, "ultra", false));
    assert_eq!(held_back(&state), [("film_blur".to_string(), json!(false))]);
}

/// A RUN THAT IS THERE TO BE LIGHT STAYS LIGHT: nothing is laid over the simplest settings, and what somebody lowers in
/// such a run is held back from then on, since it may be what stopped the game.
///
/// Seen red 2026-12-23 with a light run treated as any other: "ultra" and "full" for "low" and "light".
#[test]
fn nothing_is_laid_over_a_light_run() {
    let best = Best { values: json!({"cloud_quality": "ultra", "cloud_res_div": 1, "effects": "full"}).as_object().unwrap().clone(), passed: Vec::new() };
    let cfg: AppConfig = serde_json::from_value(json!({"cloud_quality": "low", "effects": "light", "graphics_best": true})).unwrap();
    let (kept, run) = laid_over(&cfg, &preset(), best, true);
    let run = serde_json::to_value(run.unwrap()).unwrap();
    assert_eq!((&run["cloud_quality"], &run["effects"], kept.simple), (&json!("low"), &json!("light"), true));
    let mut changed = run.clone();
    changed["effects"] = json!("full");
    let mut out = changed.clone();
    kept.take_out(&changed, &mut out);
    assert_eq!((&out["graphics_held"], &out["effects"], &out["cloud_quality"]), (&json!(["effects"]), &json!("full"), &json!("low")));
}

/// EVERY VALUE OF THE SHIPPED CHOICE IS ONE THE SETTINGS TAKE AS IT IS: a name nobody knows, or a number past its limit,
/// would be changed on the way in. Each setting that has a list takes the highest of it, it asks for no less than Ultra
/// anywhere, and it turns on nothing that blurs what is far away or moving.
///
/// Seen red 2026-12-23 with "2k" for the clothes in the shipped file: "a level added to it must come by itself".
#[test]
fn the_shipped_choice_is_taken_as_it_is_written() {
    let presets = all();
    let best = presets.iter().find(|p| p.kept).expect("one preset stays chosen");
    assert_eq!(presets.iter().filter(|p| p.kept).count(), 1);
    let meant = worked_out(best, None, levels_of).values;
    let state = started(&json!({"graphics_best": true}));
    let now = serde_json::to_value(AppConfig::from_gui_state(&state)).unwrap();
    for (k, v) in &meant {
        assert!(now.get(k).is_some_and(|n| crate::engine::low_impact::same(n, v)), "{k}: {v} was taken as {:?}", now.get(k));
    }
    assert_eq!(meant.len(), best.values.len(), "each list has a highest");
    for (k, v) in &best.values {
        if !levels_of(k).is_empty() {
            assert_eq!(v, HIGHEST, "{k} has a list of levels, so a level added to it must come by itself");
        }
    }
    // The lines drawn on the sky are a choice of taste.
    let ultra = presets.iter().find(|p| p.id == "ultra").unwrap();
    for k in ultra.values.keys().filter(|k| *k != "sky_constellations") {
        assert!(meant.contains_key(k), "Ultra sets {k} and the best does not");
    }
    for k in meant.keys().filter(|k| *k != "film_blur") {
        assert!(!["blur", "depth_of_field", "dof"].iter().any(|w| k.contains(w)), "{k} is left to the person");
    }
}

/// THE CHOICES AT THE TOP OF GRAPHICS: a new install stands at Balanced (what the app comes with); Smooth is known for
/// Smooth after it was pressed, and after a save and a start; one setting changed makes it a mix of one's own.
///
/// Seen red 2027-01-01 with the choices of one's own and the ready ones mixed up: "smooth" for "best".
#[test]
fn a_choice_is_known_by_its_settings() {
    let all = all();
    let named = |state: &GuiState| chosen(state, &all).map(|i| choices(&all)[i].id.clone());
    let pick = |id: &str| choices(&all).into_iter().find(|p| p.id == id).unwrap_or_else(|| panic!("{FILE} has {id}")).clone();
    let mut state = started(&json!({}));
    assert_eq!(named(&state).as_deref(), Some("balanced"), "a new install");
    choose(&mut state, &pick("smooth"));
    assert_eq!(named(&state).as_deref(), Some("smooth"));
    let again = saved(&mut state);
    assert_eq!(named(&started(&again)).as_deref(), Some("smooth"), "after a start");
    assert!(state.prefs.settings.graphics_own.is_empty(), "nobody's own mix was lost, so none is kept");
    state.prefs.settings.grass_density = 2.0;
    assert_eq!(named(&state), None, "a mix of one's own");
    choose(&mut state, &pick("best"));
    assert_eq!(named(&state).as_deref(), Some("best"));
}

/// NOBODY'S OWN MIX IS LOST by a look at another choice: it is put by, through a save and a start too, and My own brings
/// every value back.
///
/// Seen red 2027-01-01 with the mix not kept: "there is a mix to go back to, by way of smooth".
#[test]
fn ones_own_mix_comes_back() {
    let all = all();
    let pick = |id: &str| choices(&all).into_iter().find(|p| p.id == id).unwrap().clone();
    let mut state = started(&json!({ "grass_density": 1.7, "local_shadows": "simplified", "water_clarity": 0.9 }));
    for first in ["smooth", "best"] {
        choose(&mut state, &pick(first));
        choose(&mut state, &pick("balanced"));
        assert_eq!(chosen(&state, &all).map(|i| choices(&all)[i].id.as_str()), Some("balanced"));
        let after_a_start = saved(&mut state);
        state = started(&after_a_start);
        assert!(choose_own(&mut state), "there is a mix to go back to, by way of {first}");
        let s = &state.prefs.settings;
        assert!((s.grass_density - 1.7).abs() < 1e-4 && s.local_shadows == "simplified" && (s.water_clarity - 0.9).abs() < 1e-4, "by way of {first}");
        assert!(s.graphics_own.is_empty(), "from here on the settings are it");
    }
    assert!(!choose_own(&mut started(&json!({}))), "a new install has none");
}
