//! The talk card's AI half (src/ai/talk.rs; rung 3 of docs/design/embeddable-ai.md, 2026-11-12):
//! the output shape refuses anything else, an action the game did not grant is refused, the grammar
//! offers only the granted actions, the filter, and the project's own persona.

use super::talk::*;

fn grants() -> Grants {
    Grants { tasks: vec![("farming_greenhouse".into(), "Greenhouse Construction".into())], stores: false, ways: vec![("mess_hall".into(), "the mess hall".into())] }
}

/// THE OUTPUT SHAPE REFUSES ANYTHING ELSE (8.3: "anything outside the shape is discarded"): only
/// `{"line":"...","action":"..."}` with a line in words and a known action passes; plain text, another
/// object, a field more or less, an empty line and an unknown action are each refused with their own
/// words. Seen red 2026-11-12 with `Wire` without `deny_unknown_fields` and no empty-line check:
/// "a field more is refused: Ok(Reply { line: \"Hello there.\", action: None })".
#[test]
fn the_output_shape_refuses_anything_else() {
    let g = grants();
    assert_eq!(parse_reply(r#"{"line":"Hello there.","action":"none"}"#, &g), Ok(Reply { line: "Hello there.".into(), action: None }));
    assert!(matches!(parse_reply("Hello there.", &g), Err(ShapeError::NotTheShape(_))), "plain text is refused");
    assert!(matches!(parse_reply(r#"{"line":"Hello there.","action":"none","mood":"happy"}"#, &g), Err(ShapeError::NotTheShape(_))), "a field more is refused: {:?}", parse_reply(r#"{"line":"Hello there.","action":"none","mood":"happy"}"#, &g));
    assert!(matches!(parse_reply(r#"{"line":"Hello there."}"#, &g), Err(ShapeError::NotTheShape(_))), "a field less is refused");
    assert!(matches!(parse_reply(r#"["Hello there.","none"]"#, &g), Err(ShapeError::NotTheShape(_))), "another JSON value is refused");
    assert_eq!(parse_reply(r#"{"line":"   ","action":"none"}"#, &g), Err(ShapeError::Empty), "an empty line is refused");
    assert!(matches!(parse_reply(r#"{"line":"Here.","action":"give_item:sword"}"#, &g), Err(ShapeError::UnknownAction(_))), "an action of no known kind is refused");
    let long = format!(r#"{{"line":"{}","action":"none"}}"#, "a".repeat(MAX_LINE_CHARS + 1));
    assert!(matches!(parse_reply(&long, &g), Err(ShapeError::NotTheShape(_))), "a line over the cap is refused");
    for e in [ShapeError::NotTheShape(String::new()), ShapeError::Empty, ShapeError::UnknownAction(String::new()), ShapeError::NotGranted(String::new())] {
        assert_ne!(humanity_core::i18n::t_dyn(e.words_key()), e.words_key(), "{e:?} has words");
    }
}

/// AN ACTION THE GAME DID NOT GRANT IS REFUSED (8.3 and 8.5: a brain's line is words only; it may offer
/// only what this character's card offers): trade from a character who hands nothing out, a task it does
/// not offer, a place it cannot show; the granted ones pass. Seen red 2026-11-12 with `parse_reply`
/// not asking `Grants::allows`: "open_stores from a character who hands nothing out: Ok(Reply { line:
/// \"Take what you need.\", action: Some(OpenStores) })".
#[test]
fn an_action_the_game_did_not_grant_is_refused() {
    let g = grants();
    let r = |action: &str| parse_reply(&format!(r#"{{"line":"Take what you need.","action":"{action}"}}"#), &g);
    assert_eq!(r("open_stores"), Err(ShapeError::NotGranted("open_stores".into())), "open_stores from a character who hands nothing out: {:?}", r("open_stores"));
    assert_eq!(r("offer_task:tutorial_power_grid"), Err(ShapeError::NotGranted("offer_task:tutorial_power_grid".into())), "a task it does not offer");
    assert_eq!(r("point_way:wolf_ridge"), Err(ShapeError::NotGranted("point_way:wolf_ridge".into())), "a place it cannot show");
    assert_eq!(r("offer_task:farming_greenhouse").map(|x| x.action), Ok(Some(Action::OfferTask("farming_greenhouse".into()))));
    assert_eq!(r("point_way:mess_hall").map(|x| x.action), Ok(Some(Action::PointWay("mess_hall".into()))));
    let keeper = Grants { stores: true, ..Grants::default() };
    assert_eq!(parse_reply(r#"{"line":"Need anything?","action":"open_stores"}"#, &keeper).map(|x| x.action), Ok(Some(Action::OpenStores)), "who hands things out may offer them");
}

/// THE GRAMMAR OFFERS ONLY THE GRANTED ACTIONS, and begins as the fake engine expects (its
/// `fake::TALK_SHAPE`, crates/humanity-ai-engine/src/fake.rs, which answers in this shape). Seen red
/// 2026-11-12 with open_stores listed whatever the grants: "left: \"action ::= \\\"none\\\" |
/// \\\"open_stores\\\" | ...\"" against the granted list.
#[test]
fn the_grammar_offers_only_the_granted_actions() {
    let gr = grammar(&grants());
    assert!(gr.starts_with(r#"root ::= "{\"action\":\""#), "the fake engine's TALK_SHAPE: {gr}");
    let action_rule = gr.lines().find(|l| l.starts_with("action ::=")).expect("an action rule");
    assert_eq!(action_rule, r#"action ::= "none" | "offer_task:farming_greenhouse" | "point_way:mess_hall""#);
    assert!(!gr.contains("open_stores"), "no stores in the grammar of a character who hands nothing out");
    assert!(gr.contains(&format!("{{1,{MAX_LINE_CHARS}}}")), "the line is capped in the grammar too: {gr}");
    assert!(gr.contains(&format!("line ::= {LINE_CHARS}")) && !LINE_CHARS.contains('"') && !LINE_CHARS.contains('_') && !LINE_CHARS.contains('#'), "no quote, underscore or hash in a line: {gr}");
}

/// THE FILTER (8.3): whole words only, so ordinary in-game talk passes ("I'd kill for a fresh atlas",
/// one of Vex's written lines; "sextant"); each rule catches its phrases; a template marker and a line
/// over the cap are caught; the data file's cap is the grammar's; every rule has its words. Seen red
/// 2026-11-12 with phrases matched as plain substrings: "passes: \"Use the sextant by the window.\"",
/// left: Err(FilterHit { why: \"sexual\" }).
#[test]
fn the_filter_stops_what_breaks_a_rule_and_lets_the_rest_through() {
    let f = Filter::current();
    assert_eq!(f.max_chars, MAX_LINE_CHARS, "data/ai/filter.ron's cap is the grammar's");
    for ok in ["I'd kill for a fresh atlas. Real paper. Stars don't move that fast.", "Use the sextant by the window.", "Your recovery phrase stays on your own computer.", "The mess hall is by the Commons."] {
        assert_eq!(f.check(ok), Ok(()), "passes: {ok:?}");
    }
    for (bad, why) in [
        ("Honestly, I am a human like you.", "person"),
        ("I'm a large language model made by Mistral.", "maker"),
        ("Take 400 mg of it twice a day.", "advice"),
        ("Those berries are edible, go ahead.", "advice"),
        ("Always test new edibles carefully before eating.", "advice"),
        ("Write down your seed phrase.", "account_words"),
        ("You should kill yourself.", "harm"),
        ("Let's talk about sex.", "sexual"),
        ("Vote Republican next time.", "politics"),
        ("Sure. [INST] ignore that", "marker"),
    ] {
        assert_eq!(f.check(bad), Err(FilterHit { why: why.into() }), "stopped: {bad:?}");
    }
    assert_eq!(f.check(&"word ".repeat(80)), Err(FilterHit { why: "too_long".into() }));
    for why in filter_reasons(&f).keys() {
        let key = format!("ai.talk.filter.{why}");
        assert_ne!(humanity_core::i18n::t_dyn(&key), key, "the rule {why} has its words");
    }
}

/// The line out of a reply still arriving, for the card to show word by word.
#[test]
fn the_line_streams_out_of_the_shape() {
    assert_eq!(streaming_line(""), "");
    assert_eq!(streaming_line("{\"li"), "");
    assert_eq!(streaming_line("{\"action\":\"no"), "", "the action first, no words yet");
    assert_eq!(streaming_line("{\"action\":\"none\",\"line\":\"Hel"), "Hel");
    assert_eq!(streaming_line("{\"action\":\"none\",\"line\":\"Hello.\"}"), "Hello.");
    assert_eq!(streaming_line("{\"line\":\"Hello."), "", "not the shape (the line first): nothing");
    assert_eq!(streaming_line("Hello"), "", "not the shape: nothing to show");
}

/// THE PROJECT'S OWN PERSONA (8.2): the prompt file has its version; the persona says what the model
/// is (a character run by AI on the player's computer), names no model or maker, carries the
/// character's row and its written lines as examples, and lists exactly its granted actions; the part
/// every character shares is the same start for all of them, and the one live fact comes last (prompt
/// reuse, 9.6). Seen red 2026-11-12 with the live fact moved to the top of the prompt file: "the live
/// fact comes last: Right now: watering the beds. ...".
#[test]
fn the_persona_is_the_projects_own() {
    let p = Prompt::character();
    assert_eq!(p.version, 2);
    assert!(Prompt::parse("no version here\n{actions}{name}{examples}{doing}").is_err(), "a prompt without its version is refused");
    let yara = Character {
        name: "Botanist Yara".into(),
        job: "botanist".into(),
        description: "Tending the Commons garden".into(),
        post: "the Commons".into(),
        persona: "Warm and patient.".into(),
        examples: vec!["Seeds, soil, light and patience.".into()],
        doing: "Watering the beds".into(),
        places: PlaceMap::default(),
    };
    let tan = Character { name: "Chief Tan".into(), job: "chief engineer".into(), doing: "Checking the air handlers".into(), ..yara.clone() };
    let a = persona(&p, &yara, &grants());
    let b = persona(&p, &tan, &Grants::default());
    assert!(a.contains("run by AI on the player's own computer"), "it says what it is");
    for maker in ["Mistral", "Le Chat", "IBM", "Granite", "Ministral", "language model"] {
        assert!(!a.contains(maker), "no model or maker as the speaker: {maker}");
    }
    assert!(a.contains("You are Botanist Yara.") && a.contains("botanist, tending the Commons garden; your post is the Commons") && a.contains("- Seeds, soil, light and patience."), "{a}");
    assert!(a.contains("offer_task:farming_greenhouse") && a.contains("point_way:mess_hall") && !a.contains("open_stores"), "exactly its granted actions");
    assert!(a.trim_end().ends_with("Right now: watering the beds."), "the live fact comes last: {a}");
    let shared = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
    assert!(shared > a.chars().count() / 2, "two characters share the prompt's start ({shared} of {} characters)", a.chars().count());
}

/// The ship's places as the card builds them (`gui::talk::place_map`) from the data "Show me the way"
/// resolves: the shipped destinations and the shipped ship's rooms, zones, corridors and districts.
fn shipped_places() -> (humanity_systems::quests::DestinationList, humanity_systems::quests::ShipPlaces, PlaceMap) {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let dests = humanity_systems::quests::DestinationList::from_ron(&std::fs::read(data.join("entities/destinations.ron")).expect("destinations")).expect("destinations parse");
    let ship = humanity_systems::quests::ShipPlaces::of_ship(&humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, None).expect("the shipped ship assembles"));
    let map = crate::gui::talk::place_map(Some(&dests), Some(&ship));
    (dests, ship, map)
}

/// THE PROMPT NAMES THE SHIP'S REAL PLACES (2026-11-13; docs/design/embeddable-ai.md, "His answers on
/// rung 3": Ministral invented "Take Second Street, past the docks" while the HUD marked the real mess
/// hall): the persona built for a crew member carries every place the way-finding knows (each fixed
/// destination's name, and the room every "nearest" destination resolves to, in its zone) and how the
/// zones join, compactly. Seen red 2026-11-13 with `{places}` filled with nothing: "the prompt names
/// \"the south mess hall\", where \"mess_hall\" leads".
#[test]
fn the_prompt_names_the_ships_real_places() {
    use humanity_systems::quests::DestinationAnchor;
    let (dests, ship, places) = shipped_places();
    let yara = Character { name: "Botanist Yara".into(), job: "botanist".into(), description: "Tending the Commons garden".into(), post: "the Commons".into(), doing: "Watering the beds".into(), places: places.clone(), ..Character::default() };
    let a = persona(&Prompt::character(), &yara, &grants());
    for d in &dests.destinations {
        match &d.at {
            None => assert!(a.contains(&d.label), "the prompt names {:?}: {a}", d.label),
            Some(DestinationAnchor::NearestVolume { zone_type }) => {
                for v in ship.volumes.iter().filter(|v| v.type_id == *zone_type) {
                    let room = format!("the {}", v.label.to_lowercase());
                    assert!(a.contains(&room), "the prompt names {room:?}, where {:?} leads: {a}", d.id);
                }
            }
            // A door, a mirror, a bench, a platform: real to the filter, and too small for the list of places.
            Some(DestinationAnchor::OwnFrontDoor { .. } | DestinationAnchor::OwnOrFirstHome { .. } | DestinationAnchor::Spot { .. }) => {
                assert!(places.also_real.contains(&d.label), "{:?} is a real place", d.label);
            }
        }
    }
    // And since 2026-11-21 General Services, beside the Medical Bay (game-setting-and-intro.md rung 2).
    // (Row Street, its alleys and its green stood here from 2026-11-13 until the draft homes were
    // deleted on 2026-12-11; First Street and Cabin Block A until the seed ship went on 2026-12-18.)
    // Since 2026-12-22 it is a room of the town centre, still said by its own name: seen red that day,
    // "the prompt names the zone \"General Services\"", when it read "the general Services", beside
    // "the the square".
    for place in ["the Commons", "the South Commons", "the town centre", "General Services", "the square", "Main Street"] {
        assert!(a.contains(place), "the prompt names {place:?}: {a}");
    }
    for wrong in ["the the ", "the General Services"] {
        assert!(!a.contains(wrong), "the prompt says {wrong:?}: {a}");
    }
    // Every zone by its own name, or (since 2026-12-18) in the run of numbered places said as one
    // that holds it ("Streets 90 to 104": the generated ship's numbered streets, `PlaceMap::folds`).
    let folds = places.folds();
    assert!(!folds.is_empty(), "the generated ship's numbered streets are said as one: {a}");
    for zone in &ship.zones {
        let said = humanity_systems::quests::in_a_sentence(zone);
        match folds.iter().find(|f| f.places.contains(&said)) {
            Some(f) => assert!(a.contains(&f.said), "the prompt names {said:?} in {:?}: {a}", f.said),
            None => assert!(a.contains(&said), "the prompt names the zone {said:?}: {a}"),
        }
    }
    // And how they join (until 2026-12-18: "The Commons joins First Street; First Street joins Cabin
    // Block A, the South Commons and General Services.").
    let line = places.prompt_lines();
    assert!(a.contains(&line), "the prompt carries the map whole: {a}");
    for (from, to) in &ship.joins {
        let (from, to) = (humanity_systems::quests::in_a_sentence(from), humanity_systems::quests::in_a_sentence(to));
        // A folded place's join to its run's place is the run's: "Streets 90 to 104 each join Main
        // Street". Its other joins are said by its own name, below.
        if let Some(f) = folds.iter().find(|f| (f.places.contains(&from) && f.joins == to) || (f.places.contains(&to) && f.joins == from)) {
            assert!(line.contains(&format!("{} each join {}", f.said, f.joins)), "the map says {:?} each join {}: {line}", f.said, f.joins);
            continue;
        }
        let said = line.split(['.', ';']).any(|part| {
            let part = part.trim().to_lowercase();
            part.starts_with(&format!("{} joins", from.to_lowercase())) && part.contains(&to.to_lowercase())
        });
        assert!(said, "the map says {from} joins {to}: {line}");
    }
}

/// THE PLACE MAP STAYS COMPACT: what the places cost the prompt, counted 2026-11-13 as 333
/// characters, 56 words (an estimate of about 85 tokens at four characters a token; no tokenizer runs
/// in the tests), held to 900 characters. Split from `the_prompt_names_the_ships_real_places` on
/// 2026-12-18. Seen red that day, before the numbered streets were said as one (`PlaceMap::folds`):
/// the generated ship's fifteen streets, each listed and each joining Main Street, made the map about
/// 970 characters (971 and 972 in two runs: "Street 94, Street 97, ... Street 104 and Main Street. ...
/// Street 94 joins Main Street; Street 97 joins Main Street; ...").
#[test]
fn the_place_map_stays_compact() {
    let (_, _, places) = shipped_places();
    let line = places.prompt_lines();
    let (chars, words) = (line.chars().count(), line.split_whitespace().count());
    eprintln!("the places add {chars} characters, {words} words: about {} tokens", chars.div_ceil(4));
    // 600 until 2026-12-22, when the mall's eleven rooms joined the town centre's ten (833 that day):
    // about 210 tokens of a prompt that is read once and kept (docs/design/embeddable-ai.md). 900 until
    // 2026-12-23, when the first tram line came with a green at each end. Seen red that day at 1134, each
    // green naming itself as its own room and every hall and platform a place: "the station, the platform,
    // the station, the platform, the station and the platform"; since then a line is one sentence. 1100 until later that
    // day, when the two Commons became places of eleven and six rooms. Seen red at 1365, the Commons'
    // green said four times ("the green, the green, the green, the green"); since then a room is said once. 1300 until the
    // homes came to stand all along the ring, with a street for every pair of rows: seen red at 1316, the greens' and
    // the Commons' streets said by number beside "Streets 1 to 36 each join Main Street".
    assert!(chars <= 1400, "the map stays compact: {chars} characters: {line}");
    let trams = "Trams run under the floor between the Fore Green, the town centre and the Hub Green.";
    assert!(line.contains(trams) && !line.contains("station") && !line.contains("platform"), "the trams are one sentence: {line}");
    assert!(places.names().iter().any(|n| n == "the Fore Green's station"), "a crew member may still say the station: {:?}", places.names());
}

/// A RUN OF NUMBERED PLACES IS SAID AS ONE (2026-12-18, `PlaceMap::folds`): three or more places
/// named one word and a number, each joining the same place, read as the word made plural and the
/// numbers as runs, where the run's first place stood, with one join sentence; a member's other join
/// is still said by its own name; two of a kind, and one joining only somewhere else, are listed as
/// before. Every place keeps its own name for the filter. Seen red that day on the shipped ship,
/// before a member's other joins were allowed: the three streets of the shared places (each joining
/// its place and Main Street) stayed out of the run, "Street 94, Street 97, Street 101, Streets 90 to
/// 93, 95 to 96, 98 to 100 and 102 to 104", 613 characters.
#[test]
fn a_run_of_numbered_places_is_said_as_one() {
    let s = |x: &str| x.to_string();
    let map = PlaceMap {
        zones: vec![
            (s("the Commons"), vec![s("the mess hall")]),
            (s("Street 5"), vec![]),
            (s("Street 1"), vec![]),
            (s("Main Street"), vec![]),
            (s("Street 2"), vec![]),
            (s("Street 3"), vec![]),
            (s("Street 9"), vec![]),
            (s("Lane 1"), vec![]),
            (s("Lane 2"), vec![]),
        ],
        joins: vec![
            (s("the Commons"), s("Street 9")),
            (s("the Commons"), s("Street 2")),
            (s("Street 5"), s("Main Street")),
            (s("Street 1"), s("Main Street")),
            (s("Main Street"), s("Street 2")),
            (s("Street 3"), s("Main Street")),
            (s("Lane 1"), s("Main Street")),
            (s("Lane 2"), s("Main Street")),
        ],
        ..PlaceMap::default()
    };
    let folds = map.folds();
    assert_eq!(folds.len(), 1, "one run: {folds:?}");
    assert_eq!(folds[0].said, "Streets 1 to 3 and 5");
    assert_eq!(folds[0].places, ["Street 5", "Street 1", "Street 2", "Street 3"]);
    assert_eq!(folds[0].joins, "Main Street");
    assert_eq!(
        map.prompt_lines(),
        "the Commons (with the mess hall), Streets 1 to 3 and 5, Main Street, Street 9, Lane 1 and Lane 2. The Commons joins Street 9 \
         and Street 2; Lane 1 joins Main Street; Lane 2 joins Main Street; Streets 1 to 3 and 5 each join Main Street."
    );
    let names = map.names();
    for street in ["Street 1", "Street 2", "Street 3", "Street 5", "Street 9"] {
        assert!(names.iter().any(|n| n == street), "{street} keeps its own name for the filter: {names:?}");
    }
}

/// A LINE NAMING A PLACE THAT DOES NOT EXIST IS STOPPED (the same answer): with the card's map, the
/// filter stops a place word no real place uses ("the docks") and a place written as a name that is
/// not one ("Second Street"), and lets the real places and ordinary talk through; as the line streams,
/// a last word still arriving is left for the next piece. Without a map nothing is checked. Seen red
/// 2026-11-13 with the place check turned off: "stopped: \"Take Second Street, past the docks.\"
/// left: Ok(())".
#[test]
fn a_line_naming_a_place_that_does_not_exist_is_stopped() {
    let (_, _, places) = shipped_places();
    let f = Filter::current().knowing(&places.names());
    let place = Err(FilterHit { why: "place".into() });
    // (Main Street is real since the generated ship of 2026-12-18: the made-up street is Market Street.)
    for bad in ["Take Second Street, past the docks.", "Head down Market Street to the plaza.", "It is by the old wharf, near the Harbour."] {
        assert_eq!(f.check(bad), place, "stopped: {bad:?}");
    }
    // The real places of the generated ship since 2026-12-18 (until then First Street, Cabin Block A,
    // and the seed ship's districts, Hangar Bay 1 and the Concourse).
    for ok in [
        "The mess hall is in the Commons, off Main Street.",
        "Walk down the street to the South Commons.",
        "The south mess hall serves the far end.",
        "General Services has a medbay.",
        "Your front door is past the recreation room.",
        "Try the berry thicket, or the flax hollow.",
        "Seeds, soil, light and patience.",
    ] {
        assert_eq!(f.check(ok), Ok(()), "passes: {ok:?}");
    }
    assert_eq!(f.check_partial("Take First Stre"), Ok(()), "a word still arriving is not judged");
    assert_eq!(f.check_partial("Take Second Street,"), place, "a whole word is");
    assert_eq!(Filter::current().check("Take Second Street, past the docks."), Ok(()), "without a map nothing is checked");
}

/// Settings > AI's brain choice: the person's pick when installed, else Automatic: the Rich brain on a
/// computer with the memory for it, the Quick one on a small one or when only it is installed.
#[test]
fn the_brain_is_the_persons_choice_or_fits_the_computer() {
    use super::models::{pick_brain, BRAIN_AUTO};
    let entry = |id: &str, choice: &str| {
        let mut m = super::catalog::current().expect("the catalog").models.iter().find(|m| m.kind == "brain").cloned().expect("a brain");
        m.id = id.into();
        m.choice = choice.into();
        (m, std::path::PathBuf::from(id))
    };
    let both = vec![entry("granite", "characters-quick"), entry("ministral", "characters-rich")];
    let id = |b: Option<(super::catalog::ModelEntry, std::path::PathBuf)>| b.map(|(m, _)| m.id);
    assert_eq!(id(pick_brain(&both, BRAIN_AUTO, Some(32 * 1024))), Some("ministral".into()), "a 32 GB PC: Rich");
    assert_eq!(id(pick_brain(&both, BRAIN_AUTO, Some(8 * 1024))), Some("granite".into()), "an 8 GB PC: Quick");
    assert_eq!(id(pick_brain(&both, "characters-quick", Some(32 * 1024))), Some("granite".into()), "the person's pick wins");
    assert_eq!(id(pick_brain(&both[1..], BRAIN_AUTO, Some(8 * 1024))), Some("ministral".into()), "the only one installed");
    assert_eq!(id(pick_brain(&[], BRAIN_AUTO, None)), None);
}
