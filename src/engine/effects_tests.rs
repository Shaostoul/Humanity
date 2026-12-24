//! What starts each effect: the shipped file names only what there is, the ground's frame holds an effect
//! still on a turning planet, and events find their line.

use super::*;

/// EVERYTHING THE SHIPPED FILE NAMES EXISTS: the effect it starts, the blueprint that burns or is built,
/// the machine, the vehicle, the gun; and its `once` names are an ability's, a kind of harm, or one of the plain
/// words an ability falls back to. A misspelt line would start nothing, and nobody would hear why.
/// Seen red 2026-12-23 with the names tried last to first: "drain_life" started "spell".
#[test]
fn the_shipped_file_starts_what_there_is() {
    let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let when = read_when(&data).unwrap();
    let mut player = EffectPlayer::default();
    let mut defs = crate::renderer::particles::EffectDefs::default();
    defs.load(&data);
    let refused = player.read(&data, &|n| defs.get(n).is_some(), &|_| true);
    assert!(refused.is_empty(), "{refused:?}");
    let text = |f: &str| std::fs::read_to_string(data.join(f)).unwrap();
    let (blueprints, machines, kits, abilities) = (text("blueprints/basic.ron"), text("machines/catalog.ron"), text("vehicles/kits.ron"), text("abilities.csv"));
    let quoted = |t: &str, id: &str| t.contains(&format!("\"{id}\""));
    let harm = |id: &str| abilities.lines().filter(|l| !l.starts_with('#')).any(|l| l.split(',').nth(12) == Some(id));
    let ability = |id: &str| abilities.lines().any(|l| l.split(',').next() == Some(id));
    // What it is for, and what it is made of.
    let kind = |id: &str| abilities.lines().filter(|l| !l.starts_with('#')).any(|l| l.split(',').nth(3) == Some(id) || l.split(',').nth(18).is_some_and(|t| t.split('|').any(|t| t == id)));
    let guns = text("attacks/guns.ron");
    let known: [(&str, &Starts, &dyn Fn(&str) -> bool); 8] = [
        ("burning", &when.burning, &|id| quoted(&blueprints, id)),
        ("building", &when.building, &|id| id == BROKEN_DOOR || quoted(&blueprints, id)),
        ("running", &when.running, &|id| quoted(&machines, id)),
        ("working", &when.working, &|id| quoted(&machines, id)),
        ("moving", &when.moving, &|id| quoted(&kits, id)),
        ("open", &when.open, &|id| id == crate::engine::portals::KIND),
        ("firing", &when.firing, &|id| guns.contains(&format!("id: \"{id}\""))),
        ("once", &when.once, &|id| ["heal", "ability", "wake", "leave", "arrive"].contains(&id) || harm(id) || kind(id) || ability(id)),
    ];
    // And every ability finds a line, and every line an ability: one that comes behind another it always has too
    // would never be reached (until 2026-12-22 no gravity spell ever played the gravity well).
    let all = humanity_systems::abilities::AbilityRegistry::from_csv(abilities.as_bytes()).unwrap();
    let plays: BTreeMap<&str, &Start> = all.defs.values().map(|d| (d.id.as_str(), when.once(&d.seen_as()).unwrap_or_else(|| panic!("nothing is seen of {}", d.id)))).collect();
    for (id, effect) in [("drain_life", "drain"), ("gravity_well", "gravity_well"), ("shadow_step", "teleport"), ("levitate", "spell"), ("fireball", "blast"), ("deploy_turret", "summoning")] {
        assert_eq!(plays[id].effect, effect, "{id}");
    }
    for (id, s) in &when.once {
        let reached = ["wake", "leave", "arrive"].contains(&id.as_str()) || plays.values().any(|p| std::ptr::eq(*p, s));
        assert!(reached, "no ability ever comes to the line {id:?}");
    }
    for (group, starts, is) in known {
        assert!(!starts.is_empty(), "nothing in {group}");
        for (id, s) in starts {
            assert!(is(id), "{group}: there is no {id:?}");
            assert!(player.get(&s.effect).is_some(), "{group}, {id}: there is no data/{DIR}/{}.ron", s.effect);
        }
    }
    assert!(!when.hit.is_empty());
    for (what, s) in &when.hit {
        assert!(player.get(&s.effect).is_some(), "hit, {what:?}: there is no data/{DIR}/{}.ron", s.effect);
    }
    assert!(!when.hit_on.is_empty());
    for (family, s) in &when.hit_on {
        assert!(player.get(&s.effect).is_some(), "hit_on, {family:?}: there is no data/{DIR}/{}.ron", s.effect);
        assert!(data.join(format!("species/families/{family}.ron")).is_file(), "hit_on: there is no family {family:?}");
    }
    let say = |t: &str| When::parse(t).unwrap_err();
    let far = "(effect: \"b\", from: (0.0, 900.0, 0.0))";
    let file = |seen_m: &str, burning: &str, hit: &str| format!("(seen_m: {seen_m}, burning: {{{burning}}}, building: {{}}, running: {{}}, working: {{}}, moving: {{}}, open: {{}}, firing: {{}}, hit: {{{hit}}}, hit_on: {{}}, once: {{}})");
    assert!(say(&file("0.0", "", "")).contains("seen_m"));
    assert!(say(&file("9.0", &format!("\"a\": {far}"), "")).contains("100 metres"));
    assert!(say(&file("9.0", "", &format!("died: {far}"))).contains("100 metres"));
    assert!(say(&file("9.0", "", "fainted: (effect: \"b\")")).contains("fainted"), "an event that there is not is refused");
}

/// A HIT IS SEEN ON WHOEVER WAS STRUCK: at the middle of their body, facing back to where the blow came from, and more
/// of it on a bigger body and from a harder blow. One who dies is seen falling at their feet, and a door is
/// struck where it stands.
///
/// RED 2026-12-23 twice: with the dust at their feet, and with it on the far side of them.
#[test]
fn a_hit_is_seen_on_who_was_struck() {
    let mut world = hecs::World::new();
    let creature = |side: f32| Creature { def_id: "0".into(), anchor: Vec3::ZERO, range: 0.0, phase: 0.0, speed: 0.0, tint: [0.0; 3], body_side: side };
    let tall = Shape { leg: 1.0, high: 1.0, ..Shape::ANIMAL };
    let (small, big, person) = (world.spawn((creature(0.4),)), world.spawn((creature(1.5), tall)), world.spawn(()));
    let at = Vec3::new(3.0, 0.2, -4.0);
    let seen = |what: What, struck: Option<hecs::Entity>, share: f32| {
        let from = Some(at + Vec3::new(2.0, 1.5, 0.0));
        landed(&world, &Hit { struck, share, from, ..Hit::new(what, at) })
    };
    for (who, up) in [(small, 0.4 * Shape::ANIMAL.middle()), (big, 1.5 * 1.5), (person, PERSON_MIDDLE_M)] {
        let (stand, _) = seen(What::Given, Some(who), 0.1);
        assert!(stand.foot.distance(at + Vec3::Y * up) < 1e-5, "{stand:?}, {up} m up");
        assert!((stand.turn * Vec3::Z).distance(Vec3::X) < 1e-5 && (stand.turn * Vec3::Y).distance(Vec3::Y) < 1e-5, "{stand:?}");
    }
    let much = |who, share| seen(What::Shot, Some(who), share).1;
    assert!(much(big, 0.1).size > much(small, 0.1).size && much(big, 0.1).amount > much(small, 0.1).amount);
    assert!(much(small, 0.4).amount > much(small, 0.1).amount && much(small, 0.4).size == much(small, 0.1).size);
    assert_eq!(seen(What::Died, Some(big), 1.0).0.foot, at);
    assert_eq!(seen(What::DoorHit, None, 0.0).0.foot, at);
    assert_eq!(landed(&world, &Hit::new(What::DoorGave, at)).0.turn, Quat::IDENTITY);
}

/// AN EVENT STARTS THE FIRST OF ITS NAMES THAT HAS A LINE: an ability with a line of its own has that
/// one, any other fire ability the fire's, and one with neither the plain one.
/// Seen red 2026-12-23 with the names tried last to first: "spell" for "big".
#[test]
fn an_event_starts_the_first_of_its_names_that_has_a_line() {
    let line = |e: &str| Start { effect: e.into(), ..Default::default() };
    let when = When { once: [("fireball", "big"), ("fire", "blast"), ("ability", "spell")].map(|(k, e)| (k.to_string(), line(e))).into(), ..Default::default() };
    let starts = |what: &[&str]| when.once(&what.iter().map(|w| w.to_string()).collect::<Vec<_>>()).map(|s| s.effect.clone());
    assert_eq!(starts(&["fireball", "fire", "ability"]).as_deref(), Some("big"));
    assert_eq!(starts(&["ember_shot", "fire", "ability"]).as_deref(), Some("blast"));
    assert_eq!(starts(&["ice_lance", "ice", "ability"]).as_deref(), Some("spell"));
    assert_eq!(starts(&["knock"]), None);
}

/// A CAMPFIRE'S EFFECT STANDS ON THE CAMPFIRE, ON A TURNING PLANET: placed in the ground's metres and
/// drawn with the planet's own placement, its place in the scene is the one the built piece itself is
/// drawn at (`PlanetSite::render_pose`), to a millimetre, 6,371 km from the planet's middle and after a
/// quarter of a turn; and its up is the ground's up there. A thing on another planet has no place here.
/// Seen red 2026-12-23 with the way to it a hundredth too long: drawn at x -2.298, the campfire at -2.246.
#[test]
fn a_campfires_effect_stands_on_the_campfire() {
    let r = 6_371_000.0;
    let eye = DVec3::new(0.5, 0.6, 0.62).normalize() * r;
    let origin = eye + DVec3::new(12.0, -7.0, 3.0);
    let site = PlanetSite { body: "earth".into(), origin };
    let tf = Transform { position: Vec3::new(6.0, 0.2, -9.0), rotation: Quat::from_rotation_y(0.7), ..Default::default() };
    let ground = ("earth".to_string(), eye);
    let s = Stand::of(&tf, Some(&site), Some(&ground)).unwrap();
    assert_eq!(s.space, Space::Ground);
    let turn = DQuat::from_rotation_y(1.6);
    // Render space's middle is beside the player.
    let centre = -(turn * eye) + DVec3::new(3.0, 1.7, -2.0);
    let frame = (turn.as_quat(), (centre + turn * eye).as_vec3());
    let (want, way) = site.render_pose(&tf, centre, turn);
    let drawn = frame.0 * s.foot + frame.1;
    assert!(drawn.distance(want) < 1e-3, "drawn at {drawn}, the campfire is at {want}");
    let up = frame.0 * s.place(&Start::default()).up;
    assert!(up.distance(way * Vec3::Y) < 1e-4);
    assert!(up.distance((turn * origin.normalize()).as_vec3()) < 1e-4, "up is away from the planet's middle");
    assert!(Stand::of(&tf, Some(&PlanetSite { body: "moon".into(), origin }), Some(&ground)).is_none());
    assert_eq!(Stand::of(&tf, None, None).unwrap().space, Space::Home);
}

/// THE WELDER GOES ROUND THE PIECE AND UP IT: always on its outside, never inside it, from its foot to
/// its top, facing away from it.
/// Seen red 2026-12-23 with the torch held at half the height.
#[test]
fn the_welder_goes_round_the_piece_and_up_it() {
    let size = Vec3::new(1.2, 0.9, 0.6);
    let at = |i: usize| welding_at(size, i as f32 / 200.0);
    let (mut seen, mut last) = ([false; 4], -1.0);
    for (p, out) in (0..=200).map(at) {
        let (x, z) = (p.x / (size.x * 0.5), p.z / (size.z * 0.5));
        assert!(x * x + z * z > 1.0, "{p} is inside the piece");
        assert!(p.y >= last && p.y <= size.y && (out.length() - 1.0).abs() < 1e-5 && out.dot(p) > 0.0);
        last = p.y;
        seen[usize::from(p.x > 0.0) * 2 + usize::from(p.z > 0.0)] = true;
    }
    assert!(seen.iter().all(|s| *s) && last == size.y);
    assert_eq!(welding_at(size, 7.0).0.y, size.y, "a piece past its time is welded at its top");
}
