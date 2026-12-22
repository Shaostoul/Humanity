//! Recipe mass lint (2026-12-22, docs/design/ore-to-parts.md rung 1).
//!
//! THE DEFECT CLASS. A recipe that makes more than goes in. When every amount was a count of whole
//! things, 53 of the 393 recipes did (64 kg of parts made a 2,000 kg pickup truck), and others lost nearly
//! everything (a 5 kg gold ingot made one 20 g ring). Nothing noticed, because no check
//! ever put a recipe on a scale. Now a material is counted in grams and every recipe can say what it
//! really takes. Seen red 2026-12-22 on the old files: "53 recipes cannot be weighed or make more than
//! goes in: cut_stone makes 6.000 kg out of 5.000 kg ...".
//!
//! This file weighs every row of data/recipes.csv by data/items.csv's weight_kg:
//!
//!   1. what comes out weighs no more than what goes in. No exceptions: a recipe that draws weight from
//!      somewhere its row does not show (air, tap water) gets that input written in the row;
//!   2. every input is a whole number of at least 1, since a gram is the smallest amount a person can
//!      hold (`RecipeRegistry` reads anything else as 1), and every output is above 0: one with decimals
//!      is kept until it makes a whole one (a load of gold ore holds a sixth of a gram; systems::refining);
//!   3. every item counted in grams (its id ends in `_g`) weighs one gram, stacks by at least a
//!      kilogram, and takes at least the room its solid material does and no more than three times that
//!      (beads and pellets leave air between them).
//!
//!   4. a recipe that loses over a tenth of its weight says where it went, in data/recipe_mass_notes.ron
//!      (steam, smoke, gas, peel, what runs off), or gives it as an output (sawdust, slag). Seen red
//!      2026-12-22 on the recipes as they were: 174 of 378, a T-shirt out of 2 kg of cloth among them. The
//!      file's own list of recipes that still take far too much may only get shorter;
//!   5. each metal balances: beads of a metal come from that metal or its ore, an alloy's from its metals in
//!      the shares data/chemistry/alloys.csv gives, and a thing called after a metal takes more of it than of
//!      any other. Seen red 2026-12-22: three machines called aluminium or titanium were mostly steel, and a
//!      compass, a tap and an oil lamp of brass took copper or iron.
//!
//! Standalone by design: std only, imports nothing from the crate, reads the repo files at runtime.
//! Run it the way `just lints` does:
//!
//!   CARGO_MANIFEST_DIR="$(pwd)" rustc --test --edition 2021 -A warnings \
//!       tests/recipe_mass_lint.rs -o /tmp/rml.exe && /tmp/rml.exe

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

fn read(rel: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A data CSV's rows by column name, its `#` notes left out.
fn rows(text: &str) -> Vec<HashMap<String, String>> {
    let mut lines = text.lines().map(str::trim_end).filter(|l| !l.is_empty() && !l.starts_with('#'));
    let header = split(lines.next().expect("a header row"));
    lines.map(|l| header.iter().cloned().zip(split(l)).collect()).collect()
}

/// One CSV line's cells, a quoted cell's commas kept.
fn split(line: &str) -> Vec<String> {
    let (mut out, mut cell, mut quoted) = (Vec::new(), String::new(), false);
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut cell)),
            c => cell.push(c),
        }
    }
    out.push(cell);
    out
}

/// A recipe side's `id:amount|id:amount`, or what is wrong with it; `made` for the side that comes out,
/// whose amounts may have decimals.
fn side(cell: &str, made: bool) -> Result<Vec<(String, f64)>, String> {
    cell.split('|')
        .filter(|p| !p.trim().is_empty())
        .map(|p| {
            let (id, n) = p.split_once(':').unwrap_or((p, "1"));
            match n.trim().parse::<f64>() {
                Ok(n) if n > 0.0 && (made || n.fract() == 0.0) => Ok((id.trim().to_string(), n)),
                _ if made => Err(format!("\"{p}\" is not an amount above 0")),
                _ => Err(format!("\"{p}\" is not a whole amount of at least 1 (a gram is the smallest there is)")),
            }
        })
        .collect()
}

/// Every fault in a recipe file against an item file, one line each.
fn recipe_faults(recipes: &str, items: &str) -> Vec<String> {
    let weigh: HashMap<String, f64> =
        rows(items).iter().map(|r| (r["id"].clone(), r["weight_kg"].parse().unwrap_or_else(|_| panic!("{}: weight_kg", r["id"])))).collect();
    let mut faults = Vec::new();
    for r in rows(recipes) {
        let id = &r["id"];
        let mass = |cell: &str, made: bool| -> Result<f64, String> {
            side(cell, made)?
                .iter()
                .map(|(item, n)| weigh.get(item).map(|w| w * n).ok_or_else(|| format!("{item} is not an item")))
                .sum()
        };
        match (mass(&r["inputs"], false), mass(&r["outputs"], true)) {
            // A thousandth over is the rounding of the item weights, not a gift.
            (Ok(taken), Ok(made)) if made > taken * 1.001 => {
                faults.push(format!("{id} makes {made:.3} kg out of {taken:.3} kg"));
            }
            (Ok(_), Ok(_)) => {}
            (a, b) => faults.extend([a, b].into_iter().filter_map(Result::err).map(|e| format!("{id}: {e}"))),
        }
    }
    faults
}

/// Every fault in the items counted in grams, one line each.
fn material_faults(items: &str, materials: &str) -> Vec<String> {
    let density: HashMap<String, f64> =
        rows(materials).iter().map(|r| (r["id"].clone(), r["density_kg_m3"].parse().unwrap_or_else(|_| panic!("{}: density", r["id"])))).collect();
    let mut faults = Vec::new();
    for r in rows(items).iter().filter(|r| r["id"].ends_with("_g")) {
        let (id, num) = (&r["id"], |k: &str| r[k].parse::<f64>().unwrap_or(f64::NAN));
        if num("weight_kg") != 0.001 {
            faults.push(format!("{id} is counted in grams, so it weighs 0.001 kg, not {}", r["weight_kg"]));
        }
        if !(num("stack_size") >= 1_000.0) {
            faults.push(format!("{id} stacks {} g to a slot: less than a kilogram", r["stack_size"]));
        }
        match density.get(&r["base_material"]) {
            // A gram of solid is 1 / density (g per litre) litres, and kg per cubic metre IS g per litre.
            // Beads and powder settle to under three times that; broken pieces lie looser.
            Some(d) if (1.0..=if r["subcategory"] == "scrap" { 5.0 } else { 3.0 }).contains(&(num("volume_l") * d)) => {}
            Some(d) => faults.push(format!("{id} takes {} L a gram; solid {} takes {:.6}", r["volume_l"], r["base_material"], 1.0 / d)),
            None => faults.push(format!("{id}: no material {}", r["base_material"])),
        }
    }
    faults
}

#[test]
fn no_recipe_makes_more_than_goes_in() {
    let faults = recipe_faults(&read("data/recipes.csv"), &read("data/items.csv"));
    assert!(faults.is_empty(), "{} recipes cannot be weighed or make more than goes in:\n  {}", faults.len(), faults.join("\n  "));
}

/// Everything quoted between `from` and the first `to` after it, notes left out.
fn quoted<'a>(text: &'a str, from: &str, to: &str) -> Vec<&'a str> {
    let start = text.find(from).unwrap_or_else(|| panic!("no {from}")) + from.len();
    let end = start + text[start..].find(to).unwrap_or_else(|| panic!("no {to} after {from}"));
    let lines = text[start..end].lines().filter(|l| !l.trim_start().starts_with("//"));
    lines.flat_map(|l| l.split('"').skip(1).step_by(2)).collect()
}

/// Every recipe that loses over a tenth and is in no list of data/recipe_mass_notes.ron, and every one in a
/// list that loses no such thing. `worked_out` are the ids the refinery's own table gives.
fn loss_faults(recipes: &str, items: &str, notes: &str, worked_out: &[&str]) -> Vec<String> {
    let weigh: HashMap<String, f64> = rows(items).iter().map(|r| (r["id"].clone(), r["weight_kg"].parse().unwrap())).collect();
    let mut said: Vec<&str> = Vec::new();
    for (at, _) in notes.match_indices("recipes: [") {
        said.extend(quoted(&notes[at..], "recipes: [", "]"));
    }
    said.extend(quoted(notes, "too_much: [", "]"));
    let mut faults = Vec::new();
    for r in rows(recipes) {
        let id = r["id"].as_str();
        let mass = |cell: &str, made: bool| side(cell, made).unwrap_or_default().iter().map(|(i, n)| weigh.get(i).unwrap_or(&0.0) * n).sum::<f64>();
        let (taken, made) = (mass(&r["inputs"], false), mass(&r["outputs"], true));
        let loses = made < taken * 0.9;
        if loses && !said.contains(&id) {
            faults.push(format!("{id} makes {made:.2} kg out of {taken:.2} kg and does not say where the rest went"));
        } else if !loses && said.contains(&id) {
            faults.push(format!("{id} loses under a tenth and needs no line"));
        }
        said.retain(|s| *s != id);
    }
    faults.extend(said.iter().filter(|s| !worked_out.contains(s)).map(|s| format!("{s} is not a recipe")));
    faults
}

/// Every recipe whose metals do not balance, one line each.
fn metal_faults(recipes: &str, items: &str, alloys: &str) -> Vec<String> {
    let item: HashMap<String, (String, f64)> =
        rows(items).iter().map(|r| (r["id"].clone(), (r["base_material"].clone(), r["weight_kg"].parse().unwrap()))).collect();
    let family = |m: &str| match m {
        "steel" | "cast_iron" | "enameled_steel" | "aluminized_steel" => "iron".to_string(),
        m => m.to_string(),
    };
    let metals = ["iron", "stainless_steel", "aluminum", "copper", "bronze", "brass", "titanium", "nickel", "gold", "silver", "platinum", "tin", "zinc", "lead", "chromium"];
    // The alloys poured as beads, each by the row of alloys.csv it is; and the metals their shares name.
    let poured = [("brass", "brass_c260"), ("bronze", "tin_bronze"), ("stainless_steel", "stainless_304")];
    let named = |e: &str| [("Cu", "copper"), ("Zn", "zinc"), ("Sn", "tin"), ("Fe", "iron"), ("Cr", "chromium"), ("Ni", "nickel")].iter().find(|(s, _)| *s == e).map(|(_, m)| *m);
    let mut faults = Vec::new();
    for r in rows(recipes) {
        let id = &r["id"];
        let (Ok(taken), Ok(made)) = (side(&r["inputs"], false), side(&r["outputs"], true)) else { continue };
        let mut metal: HashMap<String, f64> = HashMap::new();
        for (i, n) in &taken {
            if let Some((m, kg)) = item.get(i).map(|(m, kg)| (family(m), kg)).filter(|(m, _)| metals.contains(&m.as_str())) {
                *metal.entry(m).or_insert(0.0) += kg * n;
            }
        }
        let has = |m: &str| metal.get(m).copied().unwrap_or(0.0);
        for (n_out, (i, n)) in made.iter().enumerate() {
            let Some((m, kg)) = item.get(i).map(|(m, kg)| (family(m), kg)) else { continue };
            if !metals.contains(&m.as_str()) {
                continue;
            }
            if i.ends_with("_g") {
                let made_kg = kg * n;
                let alloy = poured.iter().find(|(a, _)| *a == m).map(|(_, row)| *row).filter(|_| has(&m) < made_kg);
                if let Some(row) = alloy {
                    let mix = rows(alloys).into_iter().find(|a| a["id"] == row).unwrap_or_else(|| panic!("alloys.csv has {row}"));
                    for part in mix["composition"].split('|') {
                        let (e, share) = part.split_once(':').unwrap();
                        let (share, all) = (share.parse::<f64>().unwrap() / 100.0, metal.values().sum::<f64>());
                        if let Some(p) = named(e).filter(|p| (has(p) / all - share).abs() > 0.05) {
                            faults.push(format!("{id}: {i} is {:.0}% {p}, and {:.0}% of what goes in is", share * 100.0, has(p) / all * 100.0));
                        }
                    }
                } else if has(&m) < made_kg * 0.999 {
                    faults.push(format!("{id} makes {made_kg:.3} kg of {m} out of {:.3} kg of it", has(&m)));
                }
            } else if n_out == 0 {
                let most = metals.iter().map(|x| (*x, has(x))).fold(("", 0.0), |a, b| if b.1 > a.1 { b } else { a });
                if has(&m) < most.1 * 0.999 || most.1 == 0.0 {
                    faults.push(format!("{id}: {i} is called {m}, and what it takes most of is {}", if most.1 > 0.0 { most.0 } else { "no metal" }));
                }
            }
        }
    }
    faults
}

/// How many recipes still take far more than they should: only ever fewer (data/recipe_mass_notes.ron).
const TOO_MUCH: usize = 15;

#[test]
fn a_recipe_that_loses_weight_says_where_it_went() {
    let (notes, rock) = (read("data/recipe_mass_notes.ron"), read("data/asteroids/rock.ron"));
    let worked_out: Vec<&str> = rock.split('"').skip(1).step_by(2).filter(|s| s.starts_with("refine_")).collect();
    let faults = loss_faults(&read("data/recipes.csv"), &read("data/items.csv"), &notes, &worked_out);
    assert!(faults.is_empty(), "{} recipes:\n  {}", faults.len(), faults.join("\n  "));
    let n = quoted(&notes, "too_much: [", "]").len();
    assert_eq!(n, TOO_MUCH, "{n} recipes still take far too much: put the new one right, or lower TOO_MUCH when one is");
}

#[test]
fn every_metal_balances() {
    let faults = metal_faults(&read("data/recipes.csv"), &read("data/items.csv"), &read("data/chemistry/alloys.csv"));
    assert!(faults.is_empty(), "{} metals from nowhere:\n  {}", faults.len(), faults.join("\n  "));
}

/// The two new scales on recipes made to fail them.
#[test]
fn the_scales_catch_a_lost_kilogram_and_a_metal_from_nowhere() {
    let items = "id,base_material,weight_kg\ncopper_beads_g,copper,0.001\nzinc_beads_g,zinc,0.001\nbrass_beads_g,brass,0.001\ntap_0,brass,0.6\nlog_0,pine,8\ncoal_0,charcoal,1\n";
    let recipes = "id,inputs,outputs\nburn,log_0:1,coal_0:1\nsaw,log_0:1,coal_0:2\ntap,copper_beads_g:600,tap_0:1\npoor,copper_beads_g:900|zinc_beads_g:100,brass_beads_g:1000\n\
                   good,copper_beads_g:700|zinc_beads_g:300,brass_beads_g:1000\nfrom_air,log_0:1,zinc_beads_g:5\nwhole,copper_beads_g:5,copper_beads_g:5\n";
    let notes = "(lost: [(words: \"w\", recipes: [\"burn\", \"whole\",\n// \"saw\"\n\"refine_x\", \"gone\"])], too_much: [\"from_air\"])";
    assert_eq!(
        loss_faults(recipes, items, notes, &["refine_x"]),
        vec!["saw makes 2.00 kg out of 8.00 kg and does not say where the rest went", "whole loses under a tenth and needs no line", "gone is not a recipe"]
    );
    let alloys = "id,composition\nbrass_c260,Cu:70|Zn:30\n";
    assert_eq!(
        metal_faults(recipes, items, alloys),
        vec![
            "tap: tap_0 is called brass, and what it takes most of is copper",
            "poor: brass_beads_g is 70% copper, and 90% of what goes in is",
            "poor: brass_beads_g is 30% zinc, and 10% of what goes in is",
            "from_air makes 0.005 kg of zinc out of 0.000 kg of it",
        ]
    );
}

#[test]
fn every_material_in_grams_is_a_gram() {
    let items = read("data/items.csv");
    let n = rows(&items).iter().filter(|r| r["id"].ends_with("_g")).count();
    assert!(n >= 10, "the metals, plastic, rubber, glass and wire are counted in grams: found {n}");
    let faults = material_faults(&items, &read("data/materials.csv"));
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The scale itself: a gold ring (four of 5 g out of 21 g, and out of 20 g exactly, both pass), the old
/// forge (3 kg into 45 kg), half a gram, an unknown item, and the four ways a gram item can be wrong.
#[test]
fn the_scale_catches_what_it_is_for() {
    let items = "id,name,category,subcategory,base_material,weight_kg,stack_size,durability,description,content_class,volume_l\n\
                 gold_beads_g,Gold,m,f,gold,0.001,1000000,0,\"small, round\",solid,0.00009\n\
                 bar_0,Bar,m,f,gold,3,10,0,x,solid,0.2\n\
                 ring_0,Ring,m,f,gold,0.005,10,0,x,solid,0.001\n\
                 forge_0,Forge,m,f,gold,45,1,0,x,solid,30\n\
                 lead_g,Lead,m,f,lead,0.01,99,0,x,solid,0.9\n\
                 odd_g,Odd,m,f,unobtainium,0.001,5000,0,x,solid,0.1\n";
    let recipes = "id,name,category,inputs,outputs\n\
                   # a note, not a row\n\
                   ring,Ring,c,gold_beads_g:21,ring_0:4\n\
                   exact,Exact,c,gold_beads_g:20,ring_0:4\n\
                   forge,Forge,c,bar_0:1,forge_0:1\n\
                   half,Half,c,gold_beads_g:0.5,ring_0:1\n\
                   trace,Trace,c,bar_0:1,gold_beads_g:0.16\n\
                   less,Less,c,bar_0:1,gold_beads_g:-1\n\
                   none,None,c,bar_0:0,ring_0:1\n\
                   ghost,Ghost,c,ghost_0:1,ring_0:1\n";
    assert_eq!(
        recipe_faults(recipes, items),
        vec![
            "forge makes 45.000 kg out of 3.000 kg",
            "half: \"gold_beads_g:0.5\" is not a whole amount of at least 1 (a gram is the smallest there is)",
            "less: \"gold_beads_g:-1\" is not an amount above 0",
            "none: \"bar_0:0\" is not a whole amount of at least 1 (a gram is the smallest there is)",
            "ghost: ghost_0 is not an item",
        ]
    );
    let materials = "id,name,category,density_kg_m3\ngold,Gold,metal,19300\nlead,Lead,metal,11340\n";
    assert_eq!(
        material_faults(items, materials),
        vec![
            "lead_g is counted in grams, so it weighs 0.001 kg, not 0.01",
            "lead_g stacks 99 g to a slot: less than a kilogram",
            "lead_g takes 0.9 L a gram; solid lead takes 0.000088",
            "odd_g: no material unobtainium",
        ]
    );
}
