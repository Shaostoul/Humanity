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
//! A recipe that LOSES weight is not a fault: offcuts, steam, smoke and slag are real.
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
