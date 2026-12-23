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

/// EVERY STAND IS ON THE STREET, CLEAR OF THE CARS, THE GATE AND EACH OTHER, for the 15 effects there
/// are and for the 45 there will be: inside the walked width of the street the player's own door
/// opens on, off the berth where their cars park and the walk to their gate, no two closer than a
/// person can walk between.
/// Seen red 2026-12-22 with the second stretch starting at 29 m: "a stand 29.0 m along is on the
/// parked cars or the gate's walk".
#[test]
fn every_stand_is_on_the_street_and_clear_of_the_cars_and_the_gate() {
    let ship = humanity_ship::ring_plots::world_ship(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the ship");
    let ship = {
        let mut ship = ship;
        // The player's own plot is the ship's first, as offline.
        let plot = ship.default_plot.clone().or_else(|| ship.plots.first().map(|p| p.id.clone())).unwrap();
        let p = ship.plots.iter().find(|p| p.id == plot).unwrap();
        ship.home = Some(humanity_ship::ship_structure::HomeAssembly { plot, kind: p.kind.clone(), door: (0.0, 0.0), trunk: (0.0, 0.0), away: false, berth: None });
        ship
    };
    let street = Street::of(&ship).expect("the first home's door opens on a street beside it");
    let plot = ship.home_plot().unwrap();
    let zone = ship.zones.iter().find(|z| z.id == plot.door.zone).unwrap();
    let p = plan();
    for n in [15, 45] {
        let along = p.along(n);
        assert_eq!(along.len(), n, "every effect has its place");
        for a in &along {
            assert!(!(17.0..=33.0).contains(a), "a stand {a:.1} m along is on the parked cars or the gate's walk");
            for r in &p.rows {
                let at = street.at(*a, r.out_m);
                let (x, z) = (at.x - zone.origin.0, at.z - zone.origin.2);
                assert!(x > 0.5 && x < zone.body.width - 0.5 && z > 0.5 && z < zone.body.depth - 0.5, "{at} is off the street");
            }
        }
        let mut sorted = along.clone();
        sorted.sort_by(f32::total_cmp);
        let least = sorted.windows(2).map(|w| w[1] - w[0]).fold(f32::INFINITY, f32::min);
        assert!(least > if n == 15 { 1.8 } else { p.stand.depth + 0.4 }, "{n} effects stand {least:.2} m apart");
    }
    for r in &p.rows {
        let half = p.stand.width * 0.5;
        assert!(r.out_m - half > 1.49 && r.out_m + half < 5.51, "a row {} m out stands where the street's lamps do", r.out_m);
    }
    for pair in p.rows.windows(2) {
        assert!((pair[1].out_m - pair[0].out_m).abs() - p.stand.width > 0.9, "a person walks between the rows");
    }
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
        assert!(calm.spawn_rate <= as_is.spawn_rate && as_is.spawn_rate <= strong.spawn_rate && calm.max_particles < strong.max_particles, "{id}");
        if live.burst > 0 {
            assert!(calm.burst < as_is.burst && as_is.burst < strong.burst, "{id}: calm bursts {} of {}", calm.burst, as_is.burst);
            assert!(strong.max_particles >= strong.burst, "{id}: room for all of it");
        }
        assert!(calm.emissive <= as_is.emissive && as_is.emissive <= strong.emissive, "{id}");
        assert!(strong.spawn_radius <= p.widest_m, "{id} spills off its stand");
        if !p.effects.contains_key(id) && live.spawn_radius <= p.widest_m {
            assert_eq!(&as_is, live, "{id} is not as it is");
            assert!(!p.shown_smaller(id, live));
        }
    }
    assert!(p.shown_smaller("rain", defs.get("rain").unwrap()) && p.shown_smaller("explosion", defs.get("explosion").unwrap()));
}

/// EVERY EFFECT HAS A NAME A PERSON CAN READ, one nobody has named yet too; and every row in the file
/// about an effect is about one there is.
/// Seen red 2026-12-22 with "leaf_drift" misspelt in the words: "leaf_drift has no name in
/// data/i18n/en.json".
#[test]
fn every_effect_has_a_name() {
    for id in effects().ids() {
        assert!(i18n::has(&format!("effects_row.name.{id}")), "{id} has no name in data/i18n/en.json");
    }
    assert_eq!(effect_name("leaf_drift"), "Drifting leaves");
    assert_eq!(effect_name("a_mods_blue_flame"), "A mods blue flame");
    let defs = effects();
    for id in plan().effects.keys() {
        assert!(defs.get(id).is_some(), "data/{FILE} says how {id:?} stands, and there is no such effect");
    }
}

/// A FILE THAT WOULD LAY OUT NO ROW IS REFUSED, with what is wrong with it.
/// Seen red 2026-12-22 with the row names not looked up: ".row.clam was taken".
#[test]
fn a_row_file_with_a_mistake_is_refused() {
    let good = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(FILE)).unwrap();
    for (from, to) in [(".row.calm", ".row.clam"), ("spacing_m: 1.95", "spacing_m: 0.0"), ("spacing_m: 1.95", "spacing: 1.95")] {
        assert!(good.contains(from));
        assert!(Plan::parse(&good.replace(from, to)).is_err(), "{to} was taken");
    }
}

/// EVERY SIGN'S WORDS STAY ON THEIR OWN SIGN: each effect's name with each row's and both costs, the
/// longest it can say, is laid out inside its own part of the picture, at the size the shipped look
/// gives and at half as much again; and words that fit keep their full size.
/// Seen in the game 2026-12-23: the end of a long sign was painted over the name on another stand's,
/// "Fire" with "Processor under 0.01 ms" across it.
#[test]
fn no_signs_words_spill_onto_another_sign() {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let (looks, plan, defs) = (sign_looks(&crate::gui::theme::load_theme()), plan(), effects());
    let cost = |key: &'static str| i18n::tf(key, &[("ms", &ms_words(0.0))]);
    let mut seen = 0;
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(4096.0, 816.0))), ..Default::default() };
    let _ = ctx.run_pass(input, |ctx| {
        let painter = ctx.layer_painter(egui::LayerId::background());
        for bigger in [1.0, 1.5] {
            let looks = looks.map(|(size, color)| (size * bigger, color));
            for id in defs.ids() {
                for row in &plan.rows {
                    let words = [effect_name(id), i18n::t_dyn(&row.name).to_string(), cost("effects_row.sign_gpu"), cost("effects_row.sign_cpu")];
                    let cell = sign_rect(20);
                    for (at, line, _) in sign_lines(&painter, &words, &looks, cell) {
                        let drawn = line.rect.translate(at.to_vec2());
                        assert!(cell.contains_rect(drawn), "{:?} on the sign of {id} reaches {drawn:?}, off its own part {cell:?}", line.text());
                        seen += 1;
                    }
                }
            }
        }
        // Three short words keep their size.
        let short = ["Fire".to_string(), "calm".to_string(), String::new(), String::new()];
        let first = &sign_lines(&painter, &short, &looks, sign_rect(0))[0].1;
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
    let size = (SIGNS_ACROSS * SIGN_PX.0, 45_u32.div_ceil(SIGNS_ACROSS) * SIGN_PX.1);
    let [_, faces] = meshes(&feet, &plan().stand, size);
    assert_eq!(faces.0.len(), 45 * 8);
    for (q, quad) in faces.0.chunks(4).enumerate() {
        let n = Vec3::from_array(quad[0].normal);
        assert!((n.z.abs() - 1.0).abs() < 1e-4, "faces along the street: {n}");
        let at = |v: &Vertex| Vec3::from_array(v.position);
        assert!((at(&quad[0]) - feet[q / 2]).dot(n) > 0.0, "sign {} faces into its own stand", q / 2);
        // Standing in front of the face, looking back at it: the reader's right.
        let right = (-n).cross(Vec3::Y);
        assert!((at(&quad[1]) - at(&quad[0])).dot(right) > 0.0 && quad[1].uv[0] > quad[0].uv[0], "the sign at {}Z reads backwards", if n.z > 0.0 { "+" } else { "-" });
        assert!(at(&quad[2]).y > at(&quad[1]).y && quad[2].uv[1] < quad[1].uv[1], "upside down");
        let cell = sign_rect(q / 2);
        for v in quad {
            let px = egui::pos2(v.uv[0] * size.0 as f32, v.uv[1] * size.1 as f32);
            assert!(cell.expand(0.01).contains(px) && v.uv.iter().all(|u| (0.0..=1.0).contains(u)), "sign {} is off its part", q / 2);
        }
    }
    assert!(sign_rect(0).intersect(sign_rect(1)).area() <= 0.0 && sign_rect(3).intersect(sign_rect(19)).area() <= 0.0);
}
