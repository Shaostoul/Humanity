//! A PERSON'S OWN SHIPS (docs/design/spec-sheets.md, rung 2): orders like the ones in data/ship/orders/, saved from a
//! ship's spec sheet into the person's own folder of designs. That folder is laid out as data/ is, so a file from it can
//! be copied there, or sent to somebody else. The orders HumanityOS comes with are never written.
//!
//! One file a ship, `mine-<number>.ron`, a text file like theirs. Its `name_key` holds the name the person gave it, in
//! their own words: words no language has as a key are shown as they stand.

use std::path::Path;

use super::{order_path, Order, ORDERS_DIR};

/// What the ids of a person's own begin with: no order of data/ship/orders/ may.
const ID: &str = "mine-";

/// A new file, before the order's lines are written into it.
const FRESH: &str = "// A SHIP YOU MADE, on its spec sheet in HumanityOS. Edit it in any text editor: the sheet and Compare ships read it
// again. What each line takes is said in data/ship/orders/steel_ship.ron, in HumanityOS's own folder.
(
    name_key: \"\",
    size: 0,
    rings_per_car: 0,
    cars: 0,
    shape: 0,
    gravity_g: 0,
    shield: 0,
    hull_material: 0,
    head: 0,
    tail: 0,
)
";

/// Every ship the person made, by id. A folder that isn't there yet holds none; a file that doesn't read is said in the
/// log and left out, so one mistake in Notepad never hides the rest.
pub fn load(designs: &Path) -> Vec<(String, Order)> {
    let Ok(entries) = std::fs::read_dir(designs.join(ORDERS_DIR)) else { return Vec::new() };
    let id = |e: std::fs::DirEntry| e.path().file_name()?.to_str()?.strip_suffix(".ron").filter(|id| own(id)).map(str::to_string);
    let mut out: Vec<(String, Order)> = entries
        .flatten()
        .filter_map(id)
        .filter_map(|id| {
            let read = std::fs::read_to_string(order_path(designs, &id)).map_err(|e| e.to_string()).and_then(|t| Order::from_ron(&t));
            read.map_err(|why| log::warn!("Ship designs: {} does not read: {why}", order_path(designs, &id).display())).ok().map(|o| (id, o))
        })
        .collect();
    out.sort_by_key(|(id, _)| number(id));
    out
}

/// Keep `order` under `name`: over the person's ship of that name if they have one (its file's own comments stay), or as
/// a new one. Its id.
pub fn save(designs: &Path, name: &str, order: &Order) -> Result<String, String> {
    let have = load(designs);
    let order = Order { name_key: name.to_string(), ..order.clone() };
    let same = have.iter().find(|(_, o)| o.name_key == name).map(|(id, _)| id.clone());
    // The first number with no file, readable or not, so nothing is ever written over by a new one.
    let next = || (1..).map(|n| format!("{ID}{n}")).find(|id| !order_path(designs, id).exists());
    let id = same.clone().or_else(next).ok_or("no number is free")?;
    let path = order_path(designs, &id);
    let text = match same {
        Some(_) => std::fs::read_to_string(&path).map_err(|e| e.to_string())?,
        None => FRESH.to_string(),
    };
    // A file laid out by hand some other way is written afresh.
    let text = order.written_into(&text).or_else(|_| order.written_into(FRESH))?;
    std::fs::create_dir_all(designs.join(ORDERS_DIR)).map_err(|e| e.to_string())?;
    humanity_core::atomic_write::write_atomic(&path, text.as_bytes())?;
    Ok(id)
}

/// Delete the person's ship `id`. One HumanityOS comes with is not theirs to delete here.
pub fn delete(designs: &Path, id: &str) -> Result<(), String> {
    if !own(id) {
        return Err(format!("{id} is not one of your own"));
    }
    std::fs::remove_file(order_path(designs, id)).map_err(|e| e.to_string())
}

/// Whether `id` is one of a person's own: `mine-` and a number, so it is never a way out of the folder.
fn own(id: &str) -> bool {
    number(id).is_some()
}

fn number(id: &str) -> Option<u32> {
    id.strip_prefix(ID)?.parse().ok()
}

#[cfg(test)]
#[path = "mine_tests.rs"]
mod tests;
