//! The effects row: where its stands go, what each row does to an effect, what the signs say.

use super::*;

fn plan() -> Plan {
    let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(FILE)).expect("the shipped file");
    Plan::parse(&text).expect("it reads")
}

fn effects() -> crate::renderer::particles::EffectDefs {
    let mut defs = crate::renderer::particles::EffectDefs::default();
    defs.load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    defs
}

/// Every effect with a stand, from the shipped files.
fn on_the_row() -> Vec<String> {
    let (defs, mut player) = (effects(), EffectPlayer::default());
    let refused = player.read(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"), &|n| defs.get(n).is_some(), &|_| true);
    assert!(refused.is_empty(), "{refused:?}");
    on_stands(&defs, &player)
}

/// EVERY EFFECT IS ON THE ROW ONCE: a file by its own stands, the particles it sends out with it, and
/// particles that no file sends out (rain, snow) by their own.
/// Seen red 2026-12-23 with every particle row given a stand: "fire is on a file's stand already".
#[test]
fn particles_a_file_sends_out_are_seen_on_its_stand() {
    let on = on_the_row();
    for id in ["campfire", "blast", "rain", "snow", "leaf_drift"] {
        assert!(on.iter().any(|o| o == id), "{id} has no stand: {on:?}");
    }
    for id in ["sparks", "smoke", "explosion"] {
        assert!(!on.iter().any(|o| o == id), "{id} is on a file's stand already");
    }
}

/// EVERY STAND IS ON THE STREET, CLEAR OF THE CARS, THE GATE AND EACH OTHER, for the effects there
/// are and for up to a hundred, in every part of the row: inside the walked width of the street the player's own door
/// opens on, off the berth where their cars park and the walk to their gate, no two closer than a
/// person can walk between.
/// Seen red 2026-12-22 with the second stretch starting at 29 m: "a stand 27.1 m along is on the
/// parked cars"; 2026-12-23 with one more to a part than the street has room for: "38 effects stand 0.85 m apart".
#[test]
fn every_stand_is_on_the_street_and_clear_of_the_cars_and_the_gate() {
    let ship = humanity_ship::ring_plots::world_ship(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the ship");
    let ship = {
        let mut ship = ship;
        // The player's own plot is the ship's first, as offline.
        let plot = ship.default_plot.clone().or_else(|| ship.plots.first().map(|p| p.id.clone())).unwrap();
        let p = ship.plots.iter().find(|p| p.id == plot).unwrap();
        ship.home = Some(humanity_ship::ship_structure::HomeAssembly { plot, plot_at: 0, kind: p.kind.clone(), turned: false, door: (0.0, 0.0), trunk: (0.0, 0.0), away: false, berth: None, spots: Vec::new() });
        ship
    };
    let street = Street::of(&ship).expect("the first home's door opens on a street beside it");
    let plot = ship.home_plot().unwrap();
    let zone = ship.zones.iter().find(|z| z.id == plot.door.zone).unwrap();
    let p = plan();
    assert!(p.least_m - p.stand.depth > 0.4, "a person walks between two effects' stands");
    for n in [on_the_row().len(), 1, 37, 38, 41, 72, 73, 100] {
      for part in p.parts(n) {
        let n = part.len() + usize::from(p.parts(n).len() > 1);
        let along = p.along(n);
        assert_eq!(along.len(), n, "every effect has its place");
        for a in &along {
            // Yours, and those of the home across the street, which stands half round (its berth ends 39.1 m along).
            assert!(!(17.0..=39.5).contains(a), "a stand {a:.1} m along is on the parked cars or the gate's walk");
            for r in &p.rows {
                let at = street.at(*a, r.out_m);
                let (x, z) = (at.x - zone.origin.0, at.z - zone.origin.2);
                // The paving has a verge of 1 m along each side, everybody's ground too.
                assert!(x > -0.5 && x < zone.body.width + 0.5 && z > 0.5 && z < zone.body.depth - 0.5, "{at} is off the street");
            }
        }
        let mut sorted = along.clone();
        sorted.sort_by(f32::total_cmp);
        let least = sorted.windows(2).map(|w| w[1] - w[0]).fold(f32::INFINITY, f32::min);
        assert!(least > p.least_m - 1.0e-3, "{n} effects stand {least:.2} m apart");
        for (door, out) in &p.doors {
            assert!(along.iter().all(|a| (a - door).abs() > 1.2), "a stand is in the way of the portal at {door} m");
            let at = street.at(*door, *out);
            let (x, z) = (at.x - zone.origin.0, at.z - zone.origin.2);
            assert!(!(17.0..=39.5).contains(door) && x > 1.0 && x < zone.body.width - 1.0 && z > 1.0 && z < zone.body.depth - 1.0, "the portal at {door} m is off the street or in the gate's way");
        }
      }
    }
    // The flood hall takes the end of it: clear of the last stands and of the portal, with room to walk by on both sides.
    let (along, out) = p.flood.expect("the shipped row has one");
    let half = crate::renderer::moving_water::room::Def::parse(humanity_core::embedded_data::WATER_FLOOD_RON).expect("the hall's file").size() * 0.5;
    for a in p.stretches.iter().flat_map(|s| [s.from, s.to]).chain(p.doors.iter().map(|d| d.0)) {
        assert!((a - along).abs() - half.z > 0.9, "what stands {a} m along is in the way of the hall");
    }
    let (near, far) = (street.at(along, out - half.x).x - zone.origin.0, street.at(along, out + half.x).x - zone.origin.0);
    // Beside the paving there is the verge of 1 m, half of it the lamps': with this much of the paving a person walks by.
    assert!(near.min(far) > 0.6 && near.max(far) < zone.body.width - 0.6, "nobody gets by the hall, {near} to {far} m over a street of {}", zone.body.width);
    for r in &p.rows {
        let half = p.stand.width * 0.5;
        assert!(r.out_m - half > 1.49 && r.out_m + half < 5.51, "a row {} m out stands where the street's lamps do", r.out_m);
    }
    for pair in p.rows.windows(2) {
        assert!((pair[1].out_m - pair[0].out_m).abs() - p.stand.width > 0.9, "a person walks between the rows");
    }
}

/// A ROW TOO LONG FOR THE STREET COMES IN PARTS: every effect is in one of them and in their order, no more parts than
/// it takes, one part as long as the next to within one; and while they all fit there is one line and no parts.
/// Seen red 2026-12-23 with no place kept for the sign, "73 in 2 parts of 37", and with 45 taken to fit, "38 in 1 parts
/// of 38".
#[test]
fn a_row_too_long_for_the_street_comes_in_even_parts() {
    let p = plan();
    let fit = p.room(p.least_m);
    assert!((20..60).contains(&fit), "{fit} fit on the street");
    assert!(p.parts(on_the_row().len()).len() <= 3, "{} effects are in {} parts", on_the_row().len(), p.parts(on_the_row().len()).len());
    for n in 1..=200 {
        let parts = p.parts(n);
        assert_eq!(parts.iter().cloned().flatten().collect::<Vec<_>>(), (0..n).collect::<Vec<_>>(), "each of {n} once, in order");
        let (least, most) = (parts.iter().map(|p| p.len()).min().unwrap(), parts.iter().map(|p| p.len()).max().unwrap());
        assert!(most - least <= 1, "{n} in parts of {least} to {most}");
        if n <= fit {
            assert_eq!(parts.len(), 1, "{n} fit in one line");
        } else {
            assert!(most < fit && (parts.len() - 1) * (fit - 1) < n, "{n} in {} parts of {most}, with a place for the sign", parts.len());
        }
    }
}

/// THE EFFECT SOMEBODY LOOKS AT GOES FIRST, on each of its stands; then those near them; and where none is near, all.
/// In the game 2026-12-23: from the middle of the row each stand's turn came once a minute, those behind the player too.
/// Seen red 2026-12-23 with where somebody looks not asked: "left: [3, 4, 6], right: [6]".
#[test]
fn the_effect_looked_at_takes_its_turn_first() {
    let row = [(3, "blast", 1.0), (4, "blast", 2.0), (6, "shield", 4.0), (9, "drain", 9.0)];
    assert_eq!(whose_turn(&row, Some("shield"), 5.0), [6]);
    assert_eq!(whose_turn(&row, Some("blast"), 1.5), [3, 4], "both, one of them farther off");
    // A steady one is looked at, or nothing: those that are near.
    assert_eq!(whose_turn(&row, Some("hologram"), 5.0), [3, 4, 6]);
    assert_eq!(whose_turn(&row, None, 5.0), [3, 4, 6]);
    assert_eq!(whose_turn(&row, None, 0.5), [3, 4, 6, 9]);
    assert!(whose_turn(&[], Some("blast"), 5.0).is_empty());
}

/// THE STAND SOMEBODY COMES TO GOES OFF BEFORE THE OTHERS, once, and then they go on one after another; one that is
/// not among those waiting (a steady one) changes nothing and is not forgotten either, for a blow may be its turn.
#[test]
fn the_stand_somebody_comes_to_goes_off_first() {
    let mut first = Some(7);
    let went: Vec<usize> = (0..4).map(|n| next_turn(&[6, 7, 8], &mut first, n)).collect();
    assert_eq!((went, first), (vec![7, 7, 8, 6], None));
    let mut first = Some(3);
    assert_eq!((next_turn(&[6, 7], &mut first, 0), first), (6, Some(3)));
}

/// CALM IS LESS AND STRONG IS MORE, AS IT IS IS AS IT IS: every effect the game has, in the shipped
/// rows. The middle row of an effect that fits its stand is the effect itself, exactly.
/// Seen red 2026-12-22 with the row's amount not reaching the bursts: "explosion: calm bursts 300 of
/// 300".
#[test]
fn the_three_rows_go_from_calm_to_strong() {
    let (p, defs) = (plan(), effects());
    assert_eq!(p.rows.len(), 3);
    for id in defs.ids() {
        let live = defs.get(id).unwrap();
        let [calm, as_is, strong] = [0, 1, 2].map(|r| p.on_stand(id, live, &p.rows[r]));
        assert!(calm.spawn_rate <= as_is.spawn_rate && as_is.spawn_rate <= strong.spawn_rate && calm.at_once() < strong.at_once(), "{id}");
        if live.burst > 0 {
            assert!(calm.burst < as_is.burst && as_is.burst < strong.burst, "{id}: calm bursts {} of {}", calm.burst, as_is.burst);
        }
        assert!(calm.size[0] <= strong.size[0] && calm.size.len() == live.size.len(), "{id}");
        assert!(calm.emissive <= as_is.emissive && as_is.emissive <= strong.emissive, "{id}");
        assert!(strong.spawn_radius <= p.widest_m, "{id} spills off its stand");
        if !p.effects.contains_key(id) && live.spawn_radius <= p.widest_m {
            assert_eq!(&as_is, live, "{id} is not as it is");
            assert!(!p.shown_smaller(id, live.spawn_radius));
        }
    }
    let wide = |id: &str| defs.get(id).unwrap().spawn_radius;
    assert!(p.shown_smaller("rain", wide("rain")) && p.shown_smaller("blast", 0.0));
}

/// EVERY EFFECT HAS A NAME A PERSON CAN READ, one nobody has named yet too; and every row in the file
/// about an effect is about one there is.
/// Seen red 2026-12-22 with "leaf_drift" misspelt in the words: "leaf_drift has no name in
/// data/i18n/en.json".
#[test]
fn every_effect_has_a_name() {
    let on = on_the_row();
    for id in effects().ids().map(str::to_string).chain(on.clone()) {
        assert!(i18n::has(&format!("effects_row.name.{id}")), "{id} has no name in data/i18n/en.json");
    }
    assert_eq!(effect_name("leaf_drift"), "Drifting leaves");
    assert_eq!(effect_name("a_mods_blue_flame"), "A mods blue flame");
    for id in plan().effects.keys() {
        assert!(on.contains(id), "data/{FILE} says how {id:?} stands, and it has no stand");
    }
}

/// A FILE THAT WOULD LAY OUT NO ROW IS REFUSED, with what is wrong with it.
/// Seen red 2026-12-22 with the row names not looked up: the misspelt one was taken.
#[test]
fn a_row_file_with_a_mistake_is_refused() {
    let good = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(FILE)).unwrap();
    for (from, to) in [(".row.calm", ".row.clam"), ("spacing_m: 1.95", "spacing_m: 0.0"), ("spacing_m: 1.95", "spacing: 1.95"), ("least_m: 0.9", "least_m: 2.5"), ("least_m: 0.9", "least_m: 0.0")] {
        assert!(good.contains(from));
        assert!(Plan::parse(&good.replace(from, to)).is_err(), "{to} was taken");
    }
}

/// EVERY SIGN'S WORDS STAY ON THEIR OWN SIGN: each effect's name with each row's and both costs, the
/// longest it can say, is laid out inside its own part of the picture, at the size the shipped look
/// gives and at half as much again; and words that fit keep their full size.
/// Seen in the game 2026-12-23: the end of a long sign was painted over the name on another stand's,
/// "Fire" with "Processor under 0.01 ms" across it.
/// Seen red 2026-12-23 with the words kept at their own size: "Graphics under 0.01 ms" of one sign was on the
/// next one down.
#[test]
fn no_signs_words_spill_onto_another_sign() {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let (looks, plan) = (sign_looks(&crate::gui::theme::load_theme()), plan());
    let cost = |key: &'static str| i18n::tf(key, &[("ms", &ms_words(0.0))]);
    let mut seen = 0;
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(4096.0, 816.0))), ..Default::default() };
    let _ = ctx.run_pass(input, |ctx| {
        let painter = ctx.layer_painter(egui::LayerId::background());
        for bigger in [1.0, 1.5] {
            let looks = looks.map(|(size, color)| (size * bigger, color));
            for id in on_the_row() {
                for row in &plan.rows {
                    let words = [effect_name(&id), i18n::t_dyn(&row.name).to_string(), i18n::tf("effects_row.sign_count", &[("n", &999)]), cost("effects_row.sign_gpu")];
                    let cell = sign_rect(20, plan.stand.sign_px());
                    for (at, line, _) in sign_lines(&painter, &words, &looks, cell) {
                        let drawn = line.rect.translate(at.to_vec2());
                        assert!(cell.contains_rect(drawn), "{:?} on the sign of {id} reaches {drawn:?}, off its own part {cell:?}", line.text());
                        seen += 1;
                    }
                }
            }
        }
        // The sign that shows the next part, with the two longest names there are.
        let mut names: Vec<String> = on_the_row().iter().map(|id| effect_name(id)).collect();
        names.sort_by_key(|n| std::cmp::Reverse(n.chars().count()));
        let more = more_words(&More { foot: Vec3::ZERO, part: 1, of: 12, next: [names[0].clone(), names[1].clone()] });
        let cell = sign_rect(20, plan.stand.sign_px());
        assert!(sign_lines(&painter, &more, &looks, cell).iter().all(|(at, line, _)| cell.contains_rect(line.rect.translate(at.to_vec2()))), "{more:?}");
        // Three short words keep their size.
        let short = ["Fire".to_string(), "calm".to_string(), String::new(), String::new()];
        let first = &sign_lines(&painter, &short, &looks, sign_rect(0, plan.stand.sign_px()))[0].1;
        assert_eq!(first.job.sections[0].format.font_id.size, looks[0].0, "a sign that fits is not made smaller");
    });
    assert!(seen >= 15 * 3 * 4 * 2, "every effect in every row was laid out: {seen}");
}

/// EACH SIGN READS LEFT TO RIGHT FROM ITS OWN SIDE OF THE STAND, and each stand has its own part of
/// the picture: the two faces look opposite ways along the street, the picture's left is on the
/// reader's left, its top is up, and no part reaches into another's or off the picture.
/// Seen red 2026-12-22 with the far face given the near one's corners: "sign 0 faces into its own
/// stand".
#[test]
fn the_signs_read_the_right_way_round() {
    let feet: Vec<Vec3> = (0..45).map(|i| Vec3::new(1.0, 0.0, i as f32 * 2.0)).collect();
    let px = plan().stand.sign_px();
    let size = signs_size(45, px);
    let [_, faces] = meshes(&feet, &plan().stand, size);
    assert_eq!(faces.0.len(), 45 * 8);
    for (q, quad) in faces.0.chunks(4).enumerate() {
        let n = Vec3::from_array(quad[0].normal);
        assert!(n.x.abs() < 1e-4 && n.z.abs() > 0.7 && n.y > 0.3, "faces along the street and leans back, toward the eyes over it: {n}");
        let at = |v: &Vertex| Vec3::from_array(v.position);
        assert!((at(&quad[0]) - feet[q / 2]).dot(n) > 0.0, "sign {} faces into its own stand", q / 2);
        // Standing in front of the face, looking back at it: the reader's right.
        let right = (-n).cross(Vec3::Y);
        assert!((at(&quad[1]) - at(&quad[0])).dot(right) > 0.0 && quad[1].uv[0] > quad[0].uv[0], "the sign at {}Z reads backwards", if n.z > 0.0 { "+" } else { "-" });
        assert!(at(&quad[2]).y > at(&quad[1]).y && quad[2].uv[1] < quad[1].uv[1], "upside down");
        let cell = sign_rect(q / 2, px);
        for v in quad {
            let px = egui::pos2(v.uv[0] * size.0 as f32, v.uv[1] * size.1 as f32);
            assert!(cell.expand(0.01).contains(px) && v.uv.iter().all(|u| (0.0..=1.0).contains(u)), "sign {} is off its part", q / 2);
        }
    }
    let below = 3 + SIGNS_ACROSS as usize;
    assert!(sign_rect(0, px).intersect(sign_rect(1, px)).area() <= 0.0 && sign_rect(3, px).intersect(sign_rect(below, px)).area() <= 0.0);
}

/// A NEAR STAND DOES NOT HIDE THE NAME ON THE NEXT ONE: walking up the street, a person of 1.75 m sees the
/// upper third of every sign, where the name is, over the stand before it, up to 8 m ahead of them and
/// with the stands as close together as they ever are.
/// The operator's pictures of 2026-12-23: only the first two stands of a row could be read.
/// Seen red 2026-12-23 with stands 0.74 m high: "4 m ahead, a stand hides the next 0.95 m on up to 0.53 of its
/// 0.74 m".
#[test]
fn a_near_stand_does_not_hide_the_next_ones_name() {
    let p = plan();
    // As close together as they ever stand.
    let mut along = p.along(p.room(p.least_m));
    along.sort_by(f32::total_cmp);
    let least = along.windows(2).map(|w| w[1] - w[0]).fold(f32::INFINITY, f32::min);
    const EYE: f32 = 1.63;
    for near in [2.0_f32, 4.0, 8.0] {
        // The line from the eye over the top of the stand `near` away, where it comes to the next one.
        let seen_from = EYE - (EYE - p.stand.height) * (near + least) / near;
        assert!(seen_from < p.stand.height * 0.67, "{near} m ahead, a stand hides the next {least:.2} m on up to {seen_from:.2} of its {:.2} m", p.stand.height);
    }
}
