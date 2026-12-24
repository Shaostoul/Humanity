//! Visible storage (2026-09-26; the gameplay arc's step 4). The operator,
//! asking for it: "In the game Starmade they had this cool feature where a
//! designated area would fill up with cargo as the ship inventory was
//! filled." Here the home's stored goods (the organize-layer pool) are drawn
//! as crates on the decks of the home's STORAGE racks (the Barn's pallet
//! shelving, `ZoneFiller` mesh_kind "rack"), bottom decks first, so the barn
//! fills as the stock grows and empties as it is used; a storage zone with no
//! racks gets floor stacks instead. And every water tank
//! carries a level bar above it, so a cistern running dry is visible from
//! across the room.
//!
//! Placeholder geometry by design (one box mesh, two flat materials), the
//! same build-once pattern as the parked vehicles; real crate and tank models
//! can replace the boxes without touching the layout, which is the part
//! with rules and tests.

use glam::{Quat, Vec3};

use humanity_systems::inventory::placed::PlacedItem;
use crate::renderer::RenderObject;

/// One storage crate: 0.6 x 0.4 x 0.4 m, 96 L (a common plastic tote size).
pub const CRATE_SIZE: Vec3 = Vec3::new(0.6, 0.4, 0.4);
pub const CRATE_VOLUME_L: f32 = 96.0;
/// A stored item whose volume the item registry does not know (the places
/// spine still holds some free-text labels) counts as this much.
pub const UNKNOWN_ITEM_VOLUME_L: f32 = 5.0;
/// Clear margin kept from the zone's walls, metres.
const INSET_M: f32 = 0.8;
/// Gap between neighbouring crates, metres.
const GAP_M: f32 = 0.06;
/// An aisle is left after every this many crate columns, so the pile reads
/// as racks you could walk between rather than a solid block.
const AISLE_EVERY: u32 = 4;
const AISLE_M: f32 = 1.2;
/// Crates are stacked at most this high.
const MAX_LAYERS: u32 = 4;
/// Height of a tank's level gauge plate, metres.
const GAUGE_H_M: f32 = 0.3;

/// Stock is drawn by kind (2026-09-26): dry goods in sacks, liquids and
/// perishable food in barrels, everything else in crates. Index into the
/// arrays below; the order is also the order they fill the racks in.
pub const CRATE: usize = 0;
pub const SACK: usize = 1;
pub const BARREL: usize = 2;
/// A grain or flour sack: about 40 L (a 25 kg feed sack), lying flat.
pub const SACK_SIZE: Vec3 = Vec3::new(0.58, 0.26, 0.38);
/// A small cask: about 60 L, 0.40 m across, 0.46 m tall.
pub const BARREL_SIZE: Vec3 = Vec3::new(0.40, 0.46, 0.40);
/// Litres one unit of each kind holds: crate, sack, barrel.
pub const UNIT_VOLUME_L: [f32; 3] = [CRATE_VOLUME_L, 40.0, 60.0];

/// Which kind of container an item's content class is stored in.
pub fn kind_for_class(class: &str) -> usize {
    match class {
        "dry_goods" => SACK,
        "water" | "liquid" | "flammable" | "food" => BARREL,
        _ => CRATE,
    }
}

/// The litres of stock of each kind (crate, sack, barrel) in `pool`.
pub fn stored_volumes(
    pool: &[PlacedItem],
    volume_of: impl Fn(&str) -> f32,
    class_of: impl Fn(&str) -> String,
) -> [f32; 3] {
    let mut out = [0.0_f32; 3];
    for p in pool {
        let v = volume_of(&p.key);
        // An unknown material counted in grams is taken for a loose heap twice as dense as water.
        let unknown = if humanity_core::amount::in_grams(&p.key) { 0.0005 } else { UNKNOWN_ITEM_VOLUME_L };
        let v = if v > 0.0 { v } else { unknown };
        out[kind_for_class(&class_of(&p.key))] += v * p.qty as f32;
    }
    out
}

/// How many units of each kind those volumes fill.
pub fn unit_counts(volumes: [f32; 3]) -> [u32; 3] {
    let mut out = [0u32; 3];
    for k in 0..3 {
        out[k] = if volumes[k] <= 0.0 { 0 } else { (volumes[k] / UNIT_VOLUME_L[k]).ceil() as u32 };
    }
    out
}

/// Deal the kinds onto the slots in order (crates, then sacks, then
/// barrels), so each kind stands together on the racks. Each slot keeps its turn (`rack_slots`).
pub fn assign_kinds(slots: Vec<(Vec3, bool)>, counts: [u32; 3]) -> Vec<(Vec3, bool, usize)> {
    let mut kinds = Vec::new();
    for k in 0..3 {
        kinds.extend(std::iter::repeat(k).take(counts[k] as usize));
    }
    slots.into_iter().zip(kinds).map(|((p, turned), k)| (p, turned, k)).collect()
}

/// Crate BASE CENTRES (the unit box mesh is floor-anchored) for `count` crates across `zones` (each a (min corner,
/// size) box in world metres), filling one floor spot to its full stack
/// height before the next, from the back wall forward, zone by zone. Stops
/// when every zone is full, so a stock bigger than the barn caps at a full
/// barn instead of spilling through the walls.
pub fn pile_positions(zones: &[(Vec3, Vec3)], count: u32) -> Vec<Vec3> {
    let mut out = Vec::new();
    let step_x = CRATE_SIZE.x + GAP_M;
    let step_z = CRATE_SIZE.z + GAP_M;
    for &(origin, size) in zones {
        let usable_w = size.x - 2.0 * INSET_M;
        let usable_d = size.z - 2.0 * INSET_M;
        if usable_w < CRATE_SIZE.x || usable_d < CRATE_SIZE.z {
            continue;
        }
        let layers = ((size.y / CRATE_SIZE.y).floor() as u32).clamp(1, MAX_LAYERS);
        // Column x positions, with an aisle after every AISLE_EVERY columns.
        let mut cols = Vec::new();
        let mut x = 0.0_f32;
        let mut in_group = 0;
        while x + CRATE_SIZE.x <= usable_w {
            cols.push(x);
            in_group += 1;
            x += step_x;
            if in_group == AISLE_EVERY {
                in_group = 0;
                x += AISLE_M;
            }
        }
        let rows = ((usable_d + GAP_M) / step_z).floor() as u32;
        for r in 0..rows {
            for &cx in &cols {
                for layer in 0..layers {
                    if out.len() as u32 >= count {
                        return out;
                    }
                    out.push(Vec3::new(
                        origin.x + INSET_M + cx + CRATE_SIZE.x * 0.5,
                        origin.y + CRATE_SIZE.y * layer as f32,
                        origin.z + INSET_M + r as f32 * step_z + CRATE_SIZE.z * 0.5,
                    ));
                }
            }
        }
    }
    out
}

/// Crate BASE CENTRES on the decks of the racks a rack filler builds in one
/// zone (min corner `origin`, extent `size`): the same cells and deck levels
/// the mesh bake uses, lowest deck of every rack first, then the next deck
/// up, each deck filled from its back edge forward. Each with its turn: a crate is longer one
/// way (`CRATE_SIZE`, 0.6 by 0.4 m), so on a rack deeper than wide (a narrow unit turned in a
/// strip running along z, `ZoneFiller::footprint_in`) the crates turn a quarter with it and lie
/// with their long side along the deck, as on a rack along x (2026-12-19: the home pod's stores
/// turned with the house, and held 24 crates square-on where they hold 40 along).
pub fn rack_slots(origin: Vec3, size: Vec3, within: Option<(f32, f32, f32, f32)>, filler: &humanity_ship::structure::ZoneFiller) -> Vec<(Vec3, bool)> {
    use humanity_ship::structure::{rack_deck_levels, RACK_DECK_M, RACK_POST_M};
    let (fw, fd) = filler.footprint_in(size.x, size.z);
    // The racks as the zone's filler draws them (`HomeStructure::generate_zone_filler`): in a
    // home, a narrow strip's shelving backs onto the home's outer wall.
    let cells = filler.cells_within(origin.x, origin.z, size.x, size.z, within);
    let levels = rack_deck_levels(filler.built_height(size.y));
    let turned = fd > fw;
    let (crate_x, crate_z) = crate_footprint(turned);
    let step_x = crate_x + GAP_M;
    let step_z = crate_z + GAP_M;
    let inner_w = fw - 2.0 * RACK_POST_M;
    let inner_d = fd - 2.0 * RACK_POST_M;
    let nx = ((inner_w + GAP_M) / step_x).floor().max(0.0) as u32;
    let nz = ((inner_d + GAP_M) / step_z).floor().max(0.0) as u32;
    // Centre the crate block on the deck.
    let pad_x = (inner_w - (nx as f32 * step_x - GAP_M)) * 0.5;
    let pad_z = (inner_d - (nz as f32 * step_z - GAP_M)) * 0.5;
    let mut out = Vec::new();
    for level in levels {
        for &(cx, cz) in &cells {
            for iz in 0..nz {
                for ix in 0..nx {
                    out.push((
                        Vec3::new(
                            cx + RACK_POST_M + pad_x + ix as f32 * step_x + crate_x * 0.5,
                            origin.y + level + RACK_DECK_M,
                            cz + RACK_POST_M + pad_z + iz as f32 * step_z + crate_z * 0.5,
                        ),
                        turned,
                    ));
                }
            }
        }
    }
    out
}

/// A crate's footprint on the floor, (along x, along z): `CRATE_SIZE`'s, or turned a quarter.
pub fn crate_footprint(turned: bool) -> (f32, f32) {
    if turned {
        (CRATE_SIZE.z, CRATE_SIZE.x)
    } else {
        (CRATE_SIZE.x, CRATE_SIZE.z)
    }
}

/// Labels of the home's storage zones ("Barn"): a place in the organize tree
/// with the same label is where that zone's stock is filed.
fn storage_room_labels(state: &crate::engine::state::EngineState) -> Vec<String> {
    storage_rooms_of(&state.gui_state)
}

/// [`storage_room_labels`] on the GUI's state alone.
fn storage_rooms_of(gui: &crate::gui::GuiState) -> Vec<String> {
    let Some(ship) = gui.build.ship_structure.as_ref() else {
        return Vec::new();
    };
    home_zones(ship)
        .flat_map(|home| home.body.zones.iter())
        .filter(|z| z.type_id == "storage" && !z.label.is_empty())
        .map(|z| z.label.clone())
        .collect()
}

/// The zones the home's stores stand in: the home's own, and the pod under its plot (2026-12-18,
/// docs/design/home-grid.md section 3: the cell's stores are below, in the home pod).
fn home_zones(ship: &humanity_ship::ship_structure::ShipStructure) -> impl Iterator<Item = &humanity_ship::ship_structure::ShipZone> {
    ship.zones.get(ship.home_zone_index()).into_iter().chain(ship.home_pod_index().and_then(|i| ship.zones.get(i)))
}

/// True when an organize-pool container PATH ("1/1", the index scheme the
/// inventory renderer walks) passes through a place labelled as one of
/// `rooms`, or is the loose-in-the-home fallback "Home".
pub fn in_storage_room(places: &[crate::gui::Place], path: &str, rooms: &[String]) -> bool {
    if path == "Home" {
        return true;
    }
    let mut idx = path.split('/').map(|s| s.parse::<usize>().ok());
    let Some(Some(first)) = idx.next() else { return false };
    let Some(mut node) = places.get(first) else { return false };
    loop {
        if rooms.iter().any(|r| r == &node.label) {
            return true;
        }
        match idx.next() {
            Some(Some(j)) => match node.children.get(j) {
                Some(c) => node = c,
                None => return false,
            },
            _ => return false,
        }
    }
}

/// File what automated machines made this tick (the "home_stock_outputs"
/// channel, 2026-09-26) into home storage: the organize-pool place labelled
/// as a storage zone (the Barn), else loose in the home. Merges into an
/// unworn entry of the same item there. The Barn's crates follow.
/// Hand-made goods the backpack could not take (BUG-147, the
/// `crafting::home_store::HAND_MADE_TO_STORAGE` channel) are filed the same
/// way, keeping the grade the crafter gave them.
/// On the sim's parts since the headless sim runner's increment 2 (2026-11-15): the systems
/// slice, engine/frame_sim.rs, runs it with no `EngineState`.
pub(crate) fn receive_machine_outputs(data: &humanity_core::hot_reload::data_store::DataStore, gui: &mut crate::gui::GuiState) {
    let made: Vec<(String, u32)> = data
        .get::<std::sync::Mutex<Vec<(String, u32)>>>("home_stock_outputs")
        .and_then(|m| m.lock().ok().map(|mut v| std::mem::take(&mut *v)))
        .unwrap_or_default();
    let hand_made: Vec<(String, u32, u8)> = data
        .get::<std::sync::Mutex<Vec<(String, u32, u8)>>>(humanity_systems::crafting::home_store::HAND_MADE_TO_STORAGE)
        .and_then(|m| m.lock().ok().map(|mut v| std::mem::take(&mut *v)))
        .unwrap_or_default();
    if made.is_empty() && hand_made.is_empty() {
        return;
    }
    let container = home_store(gui);
    let reg = data.get::<humanity_systems::inventory::ItemRegistry>("item_registry");
    // A machine turns out standard goods (2026-09-26, crafting::quality).
    let standard = data
        .get::<humanity_systems::crafting::quality::QualityLevels>("quality_levels")
        .map_or(0, |l| l.standard());
    let made = made.into_iter().map(|(id, qty)| {
        let quality = if reg.map_or(false, |r| r.durability_for(&id) > 0) { standard } else { 0 };
        (id, qty, quality)
    });
    for (id, qty, quality) in made.chain(hand_made) {
        let pool = &mut gui.build.placed_items;
        if let Some(p) = pool
            .iter_mut()
            .find(|p| p.key == id && p.container == container && p.wear == 0 && p.quality == quality)
        {
            // What was just made is fresh: the entry takes the average age (S6).
            p.age_s = humanity_systems::inventory::blend_age(p.age_s, p.qty, 0.0, qty);
            p.qty += qty;
        } else {
            let name = reg.and_then(|r| r.items.get(&id).map(|d| d.name.clone())).unwrap_or_else(|| id.clone());
            pool.push(PlacedItem { key: id, name, qty, container: container.clone(), quality, ..Default::default() });
        }
    }
}

/// Food in home storage ages (2026-10-04, first-hour audit S6): the FoodSystem counts the
/// time the home's air has given it since the last frame into `food::STORAGE_AGING_KEY`
/// (game seconds at room temperature, the home air's temperature zone applied), and this
/// puts it on every food item in the pool: the Barn, the home's other places, a built chest.
/// Before this only a backpack aged, so stored food never spoiled. Once a frame, after the
/// tick; the first call registers the slot (nothing is owed before it exists).
///
/// KNOWN GAP: a chest built on a planet is aged by the home's air too; what the planet's
/// own air does to it is not modelled per chest yet.
/// On the sim's parts (the systems slice, engine/frame_sim.rs).
pub(crate) fn age_home_storage(
    world: &mut hecs::World,
    data: &mut humanity_core::hot_reload::data_store::DataStore,
    placed: &mut [humanity_systems::inventory::placed::PlacedItem],
) {
    use std::sync::Mutex;
    let key = humanity_systems::food::STORAGE_AGING_KEY;
    if data.get::<Mutex<f64>>(key).is_none() {
        data.insert(key, Mutex::new(0.0_f64));
        return;
    }
    let secs = data
        .get::<Mutex<f64>>(key)
        .and_then(|m| m.lock().ok().map(|mut owed| std::mem::take(&mut *owed)))
        .unwrap_or(0.0);
    let food = humanity_systems::food::consume_kinds();
    humanity_systems::inventory::placed::age_food(placed, secs, |k| food.contains_key(k));
    // And in a pack left where the player fell (2026-10-04, systems::death_pack), at the same
    // rate: aboard that is the ship's air; on a planet, the planet chest's known gap above.
    humanity_systems::death_pack::age_food(world, secs, |k| food.contains_key(k));
    // And in what somebody put down (2026-12-23, systems::giving).
    humanity_systems::giving::age_food(world, secs, |k| food.contains_key(k));
}

/// Home storage for this tick (v0.737 for the automated machines; the build
/// menu and, since BUG-147, hand crafts count it too): the organize-layer
/// pool's counts by item, published as "home_stock" for the systems to count
/// and draw on, and kept on the GUI for the Crafting page. A chest built on a
/// planet is left out: it is the player's, but what it holds is on that
/// planet, not in the home. Returns the snapshot, for
/// [`take_consumed_home_stock`] after the tick. On the sim's parts (engine/frame_sim.rs).
pub(crate) fn publish_home_stock(
    world: &hecs::World,
    data: &mut humanity_core::hot_reload::data_store::DataStore,
    gui: &mut crate::gui::GuiState,
) -> std::collections::HashMap<String, u32> {
    let stock = publish_stock(world, data, &gui.build.placed_items);
    gui.homes.home_stock = stock.clone();
    stock
}

/// [`publish_home_stock`] on its parts: the counts of `placed` (less the planet chests) put in the
/// DataStore as "home_stock" for the systems to draw on, and returned.
pub(crate) fn publish_stock(
    world: &hecs::World,
    data: &mut humanity_core::hot_reload::data_store::DataStore,
    placed: &[humanity_systems::inventory::placed::PlacedItem],
) -> std::collections::HashMap<String, u32> {
    let away = humanity_systems::construction::uses::planet_store_paths(world);
    let stock = humanity_systems::inventory::placed::stock_counts(placed, &away);
    data.insert("home_stock", std::sync::Mutex::new(stock.clone()));
    stock
}

/// After the tick: what the systems drew from home storage (the drop in the
/// "home_stock" map from `before`) comes out of the placed containers, so the
/// two layers agree. First-found first; emptied stacks disappear.
pub(crate) fn take_consumed_home_stock(
    world: &hecs::World,
    data: &humanity_core::hot_reload::data_store::DataStore,
    gui: &mut crate::gui::GuiState,
    before: &std::collections::HashMap<String, u32>,
) {
    take_stock(world, data, &mut gui.build.placed_items, before);
}

/// [`take_consumed_home_stock`] on its parts.
pub(crate) fn take_stock(
    world: &hecs::World,
    data: &humanity_core::hot_reload::data_store::DataStore,
    placed: &mut Vec<humanity_systems::inventory::placed::PlacedItem>,
    before: &std::collections::HashMap<String, u32>,
) {
    let after = match data
        .get::<std::sync::Mutex<std::collections::HashMap<String, u32>>>("home_stock")
        .and_then(|m| m.lock().ok().map(|s| s.clone()))
    {
        Some(a) => a,
        None => return,
    };
    let away = humanity_systems::construction::uses::planet_store_paths(world);
    humanity_systems::inventory::placed::take_consumed(placed, before, &after, &away);
}

/// Send `grams` of metal from home storage to the ship's yard (`systems::yard`): the same grams come out of the
/// containers, in a home-storage window of its own, as a sale's do.
pub(crate) fn give_to_the_yard(
    world: &hecs::World,
    data: &mut humanity_core::hot_reload::data_store::DataStore,
    placed: &mut Vec<humanity_systems::inventory::placed::PlacedItem>,
    grams: u32,
) -> Result<String, String> {
    let before = publish_stock(world, data, placed);
    let said = humanity_systems::yard::give(data, &humanity_systems::crafting::home_store::HomeStore::here(data), grams);
    take_stock(world, data, placed, &before);
    said
}

/// Sell `qty` of the material `id` out of home storage at the trading post: the post pays into the player's
/// wallet and the same grams come out of the containers, in a home-storage window of its own (as
/// [`settle_farm`]'s, and for its reason: a sale runs outside the systems tick).
pub(crate) fn sell_from_storage(
    world: &hecs::World,
    data: &mut humanity_core::hot_reload::data_store::DataStore,
    placed: &mut Vec<humanity_systems::inventory::placed::PlacedItem>,
    id: &str,
    qty: u32,
) -> Result<String, String> {
    use humanity_core::ecs::components::{Controllable, Wallet};
    use humanity_systems::economy;
    let before = publish_stock(world, data, placed);
    let sold = (|| {
        let no_wallet = || humanity_core::i18n::t("inventory.wear.no_wallet").to_string();
        let player = world.query::<(hecs::Entity, &Controllable)>().iter().map(|(e, _)| e).next().ok_or_else(no_wallet)?;
        let mut wallet = world.get::<&mut Wallet>(player).map_err(|_| no_wallet())?;
        let goods = data.get::<economy::TradeGoodsRegistry>("trade_goods_registry").ok_or_else(|| humanity_core::i18n::t("vendor.no_stock").to_string())?;
        economy::vendor_sell_from_home(&humanity_systems::crafting::home_store::HomeStore::here(data), &mut wallet.credits, goods, id, qty)
    })();
    take_stock(world, data, placed, &before);
    if sold.is_ok() {
        humanity_systems::skills::practice(data, "vendor_trade", None);
    }
    sold
}

/// Bring the farm within `within_s` game seconds of now from OUTSIDE the systems tick (2026-10-31,
/// the seam review's finding A): the readers that show the garden (the Garden page's data,
/// engine/garden_mirror.rs; the plant meshes, home_meshes.rs) call this, never `farming::settle`
/// by itself. A settle that advances an area runs the farm's body, and its feeder draws fertilizer
/// from the "home_stock" map. The frame publishes that map from the containers before the systems
/// tick and takes out of the containers only what dropped between that publish and the take after
/// it; a draw made anywhere else lands in a map the next publish throws away, so the crop was fed
/// and the bag never left the containers (and a save wrote both). So the settle runs inside a
/// window of its own: home storage published, the settle, what it drew taken out, exactly once,
/// and `home_stock` (the GUI's copy) left as the containers now stand. A settle with nothing to
/// advance (`farming::settle_needed`: the usual frame, the turns keeping the garden fresh) only
/// renews the reader's look and publishes nothing. What a settle's run makes for home storage
/// ("home_stock_outputs": only a harvest, which only the tick's commands run does) waits in its
/// channel for the frame's `receive_machine_outputs`, which takes it once.
pub(crate) fn settle_farm(
    world: &mut hecs::World,
    data: &mut humanity_core::hot_reload::data_store::DataStore,
    placed: &mut Vec<humanity_systems::inventory::placed::PlacedItem>,
    home_stock: &mut std::collections::HashMap<String, u32>,
    within_s: f64,
) {
    settle_farm_of(world, data, placed, home_stock, None, within_s);
}

/// `settle_farm` for some grow areas only (`farming::settle_areas`: the plant meshes' areas in
/// sight, 2026-10-31), in the same home-storage window.
pub(crate) fn settle_farm_areas(
    world: &mut hecs::World,
    data: &mut humanity_core::hot_reload::data_store::DataStore,
    placed: &mut Vec<humanity_systems::inventory::placed::PlacedItem>,
    home_stock: &mut std::collections::HashMap<String, u32>,
    areas: &[String],
    within_s: f64,
) {
    settle_farm_of(world, data, placed, home_stock, Some(areas), within_s);
}

fn settle_farm_of(
    world: &mut hecs::World,
    data: &mut humanity_core::hot_reload::data_store::DataStore,
    placed: &mut Vec<humanity_systems::inventory::placed::PlacedItem>,
    home_stock: &mut std::collections::HashMap<String, u32>,
    areas: Option<&[String]>,
    within_s: f64,
) {
    use humanity_systems::farming;
    let settle = |world: &mut hecs::World, data: &humanity_core::hot_reload::data_store::DataStore| match areas {
        None => farming::settle(world, data, within_s),
        Some(a) => farming::settle_areas(world, data, a, within_s),
    };
    let needed = match areas {
        None => farming::settle_needed(data, within_s),
        Some(a) => farming::settle_areas_needed(data, a, within_s),
    };
    if !needed {
        settle(world, data);
        return;
    }
    let before = publish_stock(world, data, placed);
    settle(world, data);
    take_stock(world, data, placed, &before);
    if let Some(now) = data
        .get::<std::sync::Mutex<std::collections::HashMap<String, u32>>>("home_stock")
        .and_then(|m| m.lock().ok().map(|s| s.clone()))
    {
        *home_stock = now;
    }
}

/// The organize-pool container path of the first place labelled as one of
/// `rooms` (depth-first, the renderer's index scheme), e.g. the Barn.
pub fn store_path(places: &[crate::gui::Place], rooms: &[String]) -> Option<String> {
    fn walk(p: &crate::gui::Place, path: String, rooms: &[String]) -> Option<String> {
        if rooms.iter().any(|r| r == &p.label) {
            return Some(path);
        }
        for (j, c) in p.children.iter().enumerate() {
            if c.kind != "item" {
                if let Some(found) = walk(c, format!("{path}/{j}"), rooms) {
                    return Some(found);
                }
            }
        }
        None
    }
    places.iter().enumerate().find_map(|(i, p)| walk(p, i.to_string(), rooms))
}

/// The home's storage zones in world metres, with their crate slots: rack
/// decks where the zone's filler builds racks, floor stacks otherwise.
fn home_storage_slots(state: &crate::engine::state::EngineState, count: u32) -> Vec<(Vec3, bool)> {
    let Some(ship) = state.gui_state.build.ship_structure.as_ref() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (base, (bw, bd), z) in home_zones(ship).flat_map(|home| home.body.zones.iter().map(move |z| (home.origin_vec(), (home.body.width, home.body.depth), z))).filter(|(_, _, z)| z.type_id == "storage") {
        let origin = base + Vec3::new(z.origin.0, z.origin.1, z.origin.2);
        let size = Vec3::new(z.size.0, z.size.1, z.size.2);
        let left = count.saturating_sub(out.len() as u32);
        if left == 0 {
            break;
        }
        match humanity_ship::structure::zone_filler(&z.type_id).filter(|f| f.mesh_kind == "rack") {
            Some(f) => out.extend(rack_slots(origin, size, Some((base.x, base.z, base.x + bw, base.z + bd)), f).into_iter().take(left as usize)),
            None => out.extend(pile_positions(&[(origin, size)], left).into_iter().map(|p| (p, false))),
        }
    }
    out
}

/// Where goods that come home are filed: a storage room, else loose in the home.
pub(crate) fn home_store(gui: &crate::gui::GuiState) -> String {
    store_path(&gui.homes.places, &storage_rooms_of(gui)).unwrap_or_else(|| "Home".to_string())
}

/// The meshes and materials the stores are drawn with, made the first time: [box, barrel] and [crate, gauge back, water,
/// burlap, cask, vessel gauge]. What somebody puts down is drawn with them too (engine/giving.rs).
pub(crate) fn kit(state: &mut crate::engine::state::EngineState) -> ([usize; 2], [usize; 6]) {
    use crate::renderer::mesh::Mesh;
    if state.stock_pile_mesh.is_none() {
        let gpu = gpu!(state);
        let unit_box = gpu.renderer.add_mesh(Mesh::box_xyz(&gpu.renderer.device, 1.0, 1.0, 1.0));
        let gpu = gpu!(state);
        let unit_barrel = gpu.renderer.add_mesh(Mesh::cylinder_capped(&gpu.renderer.device, 0.5, 1.0, 16));
        state.stock_pile_mesh = Some([unit_box, unit_barrel]);
    }
    if state.stock_pile_mats.is_none() {
        // theme-exempt: placeholder crate wood, gauge back, water blue, sack burlap, cask oak; world props, not UI colours.
        let wood = gpu!(state).renderer.add_material_typed([0.55, 0.42, 0.26, 1.0], 0.05, 0.8, 0.0);
        let back = gpu!(state).renderer.add_material_typed([0.08, 0.08, 0.09, 1.0], 0.0, 0.9, 0.0);
        // The water level glows a little so the gauge reads in a dim plant room.
        let water = gpu!(state).renderer.add_material_full([0.20, 0.45, 0.85, 1.0], 0.1, 0.4, 0.0, 0.8);
        // theme-exempt: burlap and cask colours for the sacks and barrels.
        let burlap = gpu!(state).renderer.add_material_typed([0.72, 0.62, 0.44, 1.0], 0.0, 0.95, 0.0);
        let cask = gpu!(state).renderer.add_material_typed([0.40, 0.26, 0.15, 1.0], 0.1, 0.7, 0.0);
        // theme-exempt: the lit amber band of a vessel's level gauge.
        let goods = gpu!(state).renderer.add_material_full([0.90, 0.62, 0.20, 1.0], 0.1, 0.4, 0.0, 0.8);
        state.stock_pile_mats = Some([wood, back, water, burlap, cask, goods]);
    }
    (state.stock_pile_mesh.unwrap(), state.stock_pile_mats.unwrap())
}

/// Push the crates and tank level bars into this frame's render list.
pub(crate) fn push_render_objects(state: &mut crate::engine::state::EngineState, out: &mut Vec<RenderObject>) {
    let ([mesh, barrel_mesh], [wood, back, water, burlap, cask, goods]) = kit(state);

    // Crates: what is filed in a storage room (the Barn) or loose in the
    // home, recomputed only when that volume changes. Things in named bags,
    // the garage or a car trunk are elsewhere and are not drawn here.
    let rooms = storage_room_labels(state);
    if rooms.is_empty() {
        return; // the world (and its storage zones) has not loaded yet
    }
    let volumes = {
        let reg = state
            .data_store
            .get::<humanity_systems::inventory::ItemRegistry>("item_registry");
        let stock: Vec<PlacedItem> = state
            .gui_state
            .build.placed_items
            .iter()
            .filter(|p| in_storage_room(&state.gui_state.homes.places, &p.container, &rooms))
            .cloned()
            .collect();
        stored_volumes(
            &stock,
            |id| reg.map(|r| r.volume_for(id)).unwrap_or(0.0),
            |id| reg.map(|r| r.class_for(id).to_string()).unwrap_or_default(),
        )
    };
    // Kept while the volume and the home are as they were, and only with reuse on (2026-11-13:
    // the home's edits are in the key, since the piles stand in the storage zones' floor).
    let key = crate::engine::home_reuse::StockKey { volumes, edits: state.home_draw.edits };
    if !crate::engine::home_reuse::stock_layout_kept(&state.stock_pile_cache.0, &key, humanity_core::reuse::enabled()) {
        let counts = unit_counts(volumes);
        let want: u32 = counts.iter().sum();
        let slots = home_storage_slots(state, want);
        // Said when it changed, not on every layout the reuse switch asks for.
        if state.stock_pile_cache.0.volumes != key.volumes || state.stock_pile_cache.1.len() != slots.len() {
            log::info!(
                "Stock piles: {:.0} L stored = {} crates, {} sacks, {} barrels; {} shown in the storage zones",
                volumes.iter().sum::<f32>(),
                counts[CRATE],
                counts[SACK],
                counts[BARREL],
                slots.len()
            );
        }
        state.stock_pile_cache = (key, assign_kinds(slots, counts));
    }
    for (p, turned, kind) in &state.stock_pile_cache.1 {
        let (scale, mesh, material) = match *kind {
            SACK => (SACK_SIZE, mesh, burlap),
            BARREL => (BARREL_SIZE, barrel_mesh, cask),
            _ => (CRATE_SIZE, mesh, wood),
        };
        // A slot on a rack deeper than wide holds its crate (or sack) turned a quarter.
        let rotation = if *turned { Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) } else { Quat::IDENTITY };
        out.push(RenderObject { fade: 0.0, position: *p, rotation, scale, mesh, material });
    }

    // Level gauges: an upright dark plate above each water tank and each
    // vessel machine (grain silo, fuel drum, dairy tank; 2026-09-26), turned
    // with it, with the level as a lit band that grows from its left end:
    // blue for water, amber for what a vessel holds. As long as the machine
    // is wide (at least 1 m).
    let heights: std::collections::HashMap<String, (f32, f32, bool)> = state
        .gui_state
        .homes.home_machines
        .as_ref()
        .map(|h| {
            h.all_instances()
                .into_iter()
                .filter_map(|i| {
                    // size is (w, h, d) for a box, (radius, h, _) for a
                    // cylinder, (radius, _, _) for a sphere.
                    h.catalog.get(&i.machine).map(|d| {
                        let hw = match d.shape.as_str() {
                            "cylinder" => (d.size.1, d.size.0 * 2.0),
                            "sphere" => (d.size.0 * 2.0, d.size.0 * 2.0),
                            _ => (d.size.1, d.size.0),
                        };
                        (i.id, (hw.0, hw.1, d.level_gauge))
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let gauges: Vec<(String, humanity_core::ecs::components::Transform, f32, bool)> = {
        use humanity_core::ecs::components::{MachineInstanceId, Transform, WaterTank};
        use humanity_systems::inventory::containers::Container;
        let w = &state.game_world.world;
        let level = |have: f32, cap: f32| if cap > 0.0 { (have / cap).clamp(0.0, 1.0) } else { 0.0 };
        let mut v: Vec<(String, Transform, f32, bool)> = w
            .query::<(&WaterTank, &Transform, &MachineInstanceId)>()
            .iter()
            .map(|(t, tf, id)| (id.0.clone(), tf.clone(), level(t.liters, t.capacity_l), true))
            .collect();
        // Bulk vessels only: machines marked level_gauge (the silo, the fuel
        // drums). Shelves, drawers and cabinets hold goods and get no gauge.
        v.extend(
            w.query::<(&Container, &Transform, &MachineInstanceId)>()
                .iter()
                .filter(|(_, _, id)| heights.get(&id.0).map_or(false, |x| x.2))
                .map(|(c, tf, id)| (id.0.clone(), tf.clone(), level(c.used_liters, c.capacity_liters), false)),
        );
        v
    };
    for (id, tf, frac, is_water) in gauges {
        let (h, w, _) = heights.get(&id).copied().unwrap_or((2.0, 1.0, false));
        let len = w.max(1.0);
        let top = tf.position + Vec3::new(0.0, h + 0.3, 0.0);
        // Two crossed plates, so the level reads from any side (one plate is
        // a thin line seen end-on).
        for turn in [0.0_f32, std::f32::consts::FRAC_PI_2] {
            let rot = tf.rotation * Quat::from_rotation_y(turn);
            out.push(RenderObject {
                fade: 0.0,
                position: top,
                rotation: rot,
                scale: Vec3::new(len + 0.06, GAUGE_H_M, 0.04),
                mesh,
                material: back,
            });
            if frac > 0.0 {
                // Proud of the plate on both faces, so it reads from either side.
                let fill_len = len * frac;
                out.push(RenderObject {
                    fade: 0.0,
                    position: top + rot * Vec3::new(-(len - fill_len) * 0.5, 0.03, 0.0),
                    rotation: rot,
                    scale: Vec3::new(fill_len, GAUGE_H_M - 0.06, 0.07),
                    mesh,
                    material: if is_water { water } else { goods },
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(key: &str, qty: u32) -> PlacedItem {
        PlacedItem { key: key.into(), name: key.into(), qty, container: "Home".into(), ..Default::default() }
    }

    #[test]
    fn stock_volume_uses_item_volumes_and_a_default_for_labels() {
        let pool = vec![item("wood_plank_0", 10), item("a free-text label", 3)];
        let v = stored_volumes(&pool, |id| if id == "wood_plank_0" { 4.0 } else { 0.0 }, |_| "solid".into());
        assert!((v[CRATE] - (40.0 + 3.0 * UNKNOWN_ITEM_VOLUME_L)).abs() < 1e-4, "{v:?}");
        assert_eq!(unit_counts([0.0, 0.0, 0.0]), [0, 0, 0]);
        assert_eq!(unit_counts([1.0, 1.0, 1.0]), [1, 1, 1]);
        assert_eq!(unit_counts([CRATE_VOLUME_L * 3.0, 0.0, 0.0])[CRATE], 3);
    }

    /// A TONNE SOLD FROM HOME LEAVES ONCE AND IS PAID ONCE (the freight door, 2026-12-22): the grams come out
    /// of the containers themselves, so the next frame's count of them does not bring them back; a chest on
    /// a planet is not at home.
    ///
    /// Seen red 2026-12-22 without the take: "out of the containers for good".
    #[test]
    fn a_tonne_sold_from_home_storage_leaves_the_containers() {
        use humanity_core::ecs::components::{Controllable, Wallet};
        let mut data = humanity_core::hot_reload::data_store::DataStore::new();
        let ron = r#"[(id: "steel_beads_g", name: "Steel Beads", base_value: 8)]"#;
        data.insert("trade_goods_registry", humanity_systems::economy::TradeGoodsRegistry::from_ron(ron.as_bytes()).unwrap());
        let mut world = hecs::World::new();
        let me = world.spawn((Controllable, Wallet { credits: 5 }));
        let mut placed = vec![item("steel_beads_g", 700_000), item("steel_beads_g", 600_000)];
        assert!(sell_from_storage(&world, &mut data, &mut placed, "steel_beads_g", 2_000_000).is_err(), "more than there is");
        let said = sell_from_storage(&world, &mut data, &mut placed, "steel_beads_g", 1_000_000).unwrap();
        assert_eq!(world.get::<&Wallet>(me).unwrap().credits, 4_005, "4 CR a kilogram, once: {said}");
        let left = publish_stock(&world, &mut data, &placed);
        assert_eq!(left.get("steel_beads_g"), Some(&300_000), "out of the containers for good");

        // Metal given to the yard leaves the same way, and is counted as the home's.
        humanity_systems::yard::register(&mut data);
        assert!(give_to_the_yard(&world, &mut data, &mut placed, 300_001).is_err(), "more than there is");
        give_to_the_yard(&world, &mut data, &mut placed, 200_000).unwrap();
        assert_eq!(publish_stock(&world, &mut data, &placed).get("steel_beads_g"), Some(&100_000), "given for good");
        assert!((humanity_systems::yard::given_t(&data) - 0.2).abs() < 1e-9);
    }

    /// Stock is drawn by kind (2026-09-26): grain and flour in sacks, milk
    /// and water in barrels, tools and lumber in crates, each kind together.
    #[test]
    fn dry_goods_go_in_sacks_liquids_in_barrels_the_rest_in_crates() {
        assert_eq!(kind_for_class("dry_goods"), SACK);
        assert_eq!(kind_for_class("water"), BARREL);
        assert_eq!(kind_for_class("food"), BARREL);
        assert_eq!(kind_for_class("solid"), CRATE);
        let pool = vec![item("grain_wheat_0", 100), item("milk_0", 30), item("wood_plank_0", 12)];
        let class = |id: &str| match id {
            "grain_wheat_0" => "dry_goods".to_string(),
            "milk_0" => "food".to_string(),
            _ => "solid".to_string(),
        };
        let v = stored_volumes(&pool, |id| if id == "wood_plank_0" { 8.0 } else { 1.0 }, class);
        assert_eq!(v, [96.0, 100.0, 30.0]);
        let counts = unit_counts(v);
        assert_eq!(counts, [1, 3, 1], "one crate of planks, three sacks of grain, one barrel of milk");
        let slots: Vec<(Vec3, bool)> = (0..5).map(|i| (Vec3::new(i as f32, 0.0, 0.0), i == 4)).collect();
        let dealt = assign_kinds(slots, counts);
        assert!(dealt[4].1 && !dealt[0].1, "each slot keeps its turn");
        let kinds: Vec<usize> = dealt.into_iter().map(|(_, _, k)| k).collect();
        assert_eq!(kinds, [CRATE, SACK, SACK, SACK, BARREL], "each kind stands together");
    }

    /// The barn fills with the stock: more stock, more crates; stacks go up
    /// before the pile moves on; nothing leaves the zone; a stock bigger than
    /// the barn caps at a full barn.
    #[test]
    fn crates_fill_the_zone_in_stacks_and_stay_inside_it() {
        let zone = (Vec3::new(40.0, 0.0, 73.0), Vec3::new(15.0, 3.0, 16.0));
        let few = pile_positions(&[zone], 6);
        assert_eq!(few.len(), 6);
        // The first MAX_LAYERS crates share one floor spot (a stack).
        assert!(few[1].x == few[0].x && few[1].z == few[0].z && few[1].y > few[0].y);
        let all = pile_positions(&[zone], 100_000);
        assert!(all.len() < 100_000, "capped at a full barn: {}", all.len());
        for p in &all {
            assert!(p.x > zone.0.x && p.x < zone.0.x + zone.1.x, "x {p}");
            assert!(p.z > zone.0.z && p.z < zone.0.z + zone.1.z, "z {p}");
            assert!(p.y >= zone.0.y && p.y + CRATE_SIZE.y <= zone.0.y + zone.1.y, "y {p}");
        }
        // Aisles: the x positions are not one continuous run.
        let mut xs: Vec<f32> = all.iter().map(|p| p.x).collect();
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        xs.dedup();
        let biggest_gap = xs.windows(2).map(|w| w[1] - w[0]).fold(0.0_f32, f32::max);
        assert!(biggest_gap > CRATE_SIZE.x + 1.0, "an aisle every few columns ({biggest_gap})");
        assert!(pile_positions(&[], 10).is_empty(), "no storage zone, no crates");
    }

    /// Only what is filed in the Barn (or loose in the home) is barn stock:
    /// the garage bags and the car trunk in the seeded places tree are not,
    /// and the seeded Barn is (so the default home's barn has crates).
    #[test]
    fn only_the_barn_stock_fills_the_barn() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let places = crate::gui::load_places(&root);
        let pool = crate::gui::flatten_placed_items(&places);
        let rooms = vec!["Barn".to_string()];
        let barn: Vec<&PlacedItem> = pool.iter().filter(|p| in_storage_room(&places, &p.container, &rooms)).collect();
        assert!(!barn.is_empty(), "the seeded barn holds stock");
        assert!(barn.iter().all(|p| !p.key.contains(' ')), "barn stock names real item ids: {:?}", barn.iter().map(|p| &p.key).collect::<Vec<_>>());
        let wheat = barn.iter().find(|p| p.key == "grain_wheat_0").expect("wheat in the barn");
        assert_eq!(wheat.qty, 400);
        assert_eq!(wheat.name, "Wheat grain");
        let elsewhere = pool.len() - barn.len();
        assert!(elsewhere > 0, "the garage and trunk items are not barn stock");
        assert!(in_storage_room(&places, "Home", &rooms), "loose home stock goes to the barn");
        assert!(!in_storage_room(&places, "9/9", &rooms));
        assert!(!in_storage_room(&places, "", &rooms));
        // Machine output is filed where the barn stock lives.
        let barn = store_path(&places, &rooms).expect("the seeded barn");
        assert!(in_storage_room(&places, &barn, &rooms));
        assert!(pool.iter().any(|p| p.key == "grain_wheat_0" && p.container == barn));
    }

    /// THE STARTING BARN HOLDS COAL FOR A FIRST SMELT, AND FIRST STEPS' IRON NEEDS NONE (first-hour
    /// audit 2026-10-04, Friction 4, and docs/design/ore-to-parts.md since 2026-12-22). A new home had
    /// neither coal nor graphite and its smelter just waited, with nothing in the game saying where fuel
    /// comes from. The iron the first quest asks for comes out of asteroid rock now, in the refinery,
    /// with electricity; the coal is for the smith's way, ore dug from the ground. Both are worked out
    /// from the data: every recipe that burns coal at the smelter can be run once from the barn, and
    /// the quest's iron comes from a recipe of the refinery that burns none.
    #[test]
    fn the_starting_barn_holds_coal_for_a_first_smelt() {
        use humanity_systems::quests::objectives::QuestObjective;
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let recipes = humanity_systems::crafting::RecipeRegistry::from_csv(&std::fs::read(root.join("recipes.csv")).unwrap()).unwrap();
        let burns = |r: &humanity_systems::crafting::Recipe| r.inputs.iter().find(|(id, _)| id == "coal_0").map_or(0, |(_, q)| *q);
        let need = recipes.recipes.values().filter(|r| r.required_station.as_deref() == Some("smelter_0")).map(burns).max().unwrap_or(0);
        assert!(need > 0, "some recipe of the smelter burns coal");

        let places = crate::gui::load_places(&root);
        let pool = crate::gui::flatten_placed_items(&places);
        let rooms = vec!["Barn".to_string()];
        let coal: u32 = pool
            .iter()
            .filter(|p| p.key == "coal_0" && in_storage_room(&places, &p.container, &rooms))
            .map(|p| p.qty)
            .sum();
        assert!(coal >= need, "the barn's {coal} coal runs any one smelt ({need})");

        // First Steps' iron: rock in, iron out, and nothing burned.
        let quests = humanity_systems::quests::QuestRegistry::from_ron_dir(&root.join("quests"));
        let first_steps = quests.get("gs_first_steps").expect("First Steps");
        let asked = |want: &str, make: bool| {
            first_steps.steps.iter().find_map(|s| match &s.objective {
                QuestObjective::Make { item_id, quantity } if make && item_id == want => Some(*quantity),
                QuestObjective::Gather { item_id, quantity } if !make && item_id == want => Some(*quantity),
                _ => None,
            })
        };
        let iron = asked("iron_beads_g", true).expect("First Steps makes iron");
        let rock = asked("rock_metal_g", false).expect("First Steps gathers the rock it comes from");
        let mut data = humanity_core::hot_reload::data_store::DataStore::new();
        data.insert("item_registry", humanity_systems::inventory::ItemRegistry::from_csv(&std::fs::read(root.join("items.csv")).unwrap()).unwrap());
        data.insert("recipe_registry", recipes);
        humanity_systems::refining::load_into(&mut data, &root);
        let (_, made) = humanity_systems::refining::makes_of(&data, "metallic", f64::from(rock)).expect("metallic rock");
        let gives = made.iter().find(|(id, _)| id == "iron_beads_g").map_or(0.0, |(_, g)| *g);
        assert!(gives >= f64::from(iron), "the {rock} g of rock it asks for holds {gives} g of iron, and it asks for {iron}");
    }

    /// The Barn's crates sit ON the rack decks the mesh bake builds: every
    /// slot is inside a rack's footprint, resting on a deck's top surface,
    /// under the ceiling, and no two crates overlap. The bottom decks fill
    /// first. Both in a ship's big store (its pallet racks) and in the home pod's
    /// 1.8 m strip of stores (its shelves, the filler's `narrow` unit, 2026-12-18): along x, as
    /// the pod stood until 2026-12-19, and along z at the turned pod's near wall since
    /// (data/ship/home_pod.ron, the pod at (26, -18, 38)), each inside its pod's box.
    #[test]
    fn crates_sit_on_the_racks_that_were_built() {
        let big = (Vec3::new(40.0, 0.0, 73.0), Vec3::new(15.0, 3.0, 16.0), None, 200);
        let along_x = (Vec3::new(6.0, -18.0, 26.0), Vec3::new(5.8, 3.0, 1.8), Some((4.0, 20.0, 12.0, 28.0)), 40);
        let pod_stores = (Vec3::new(26.2, -18.0, 40.0), Vec3::new(1.8, 3.0, 5.8), Some((26.0, 38.0, 34.0, 46.0)), 40);
        for (origin, size, within, least) in [big, along_x, pod_stores] {
            crates_sit_on_the_racks_in(origin, size, within, least);
        }
    }

    fn crates_sit_on_the_racks_in(origin: Vec3, size: Vec3, within: Option<(f32, f32, f32, f32)>, least: usize) {
        use humanity_ship::structure::{rack_deck_levels, zone_filler, RACK_DECK_M};
        let f = zone_filler("storage").expect("storage filler in zone_filler.ron");
        assert_eq!(f.mesh_kind, "rack");
        let slots = rack_slots(origin, size, within, f);
        let cells = f.cells_within(origin.x, origin.z, size.x, size.z, within);
        let levels = rack_deck_levels(f.built_height(size.y));
        assert!(!cells.is_empty() && levels.len() >= 3, "{} racks, {} decks", cells.len(), levels.len());
        assert!(slots.len() >= least, "a store {size} holds at least {least} crates: {}", slots.len());
        let (fw, fd) = f.footprint_in(size.x, size.z);
        // A rack deeper than wide turns its crates, their long side along it.
        assert!(slots.iter().all(|&(_, t)| t == (fd > fw)), "every crate on a {fw} x {fd} m rack turned {}", fd > fw);
        for &(p, turned) in &slots {
            let (cx_m, cz_m) = crate_footprint(turned);
            let on_rack = cells.iter().any(|&(cx, cz)| {
                p.x - cx_m * 0.5 >= cx && p.x + cx_m * 0.5 <= cx + fw
                    && p.z - cz_m * 0.5 >= cz && p.z + cz_m * 0.5 <= cz + fd
            });
            assert!(on_rack, "crate at {p} is not on a rack");
            let on_deck = levels.iter().any(|l| (p.y - (origin.y + l + RACK_DECK_M)).abs() < 1e-4);
            assert!(on_deck, "crate at {p} does not rest on a deck");
            assert!(p.y + CRATE_SIZE.y < origin.y + size.y, "crate at {p} goes through the ceiling");
        }
        for (i, &(a, turned)) in slots.iter().enumerate() {
            let (cx_m, cz_m) = crate_footprint(turned);
            for &(b, _) in &slots[i + 1..] {
                let apart = (a.x - b.x).abs() >= cx_m - 1e-4
                    || (a.z - b.z).abs() >= cz_m - 1e-4
                    || (a.y - b.y).abs() >= CRATE_SIZE.y - 1e-4;
                assert!(apart, "crates overlap at {a} and {b}");
            }
        }
        // Bottom decks first: the first deck's worth of crates all share the lowest deck.
        let per_deck = slots.len() / levels.len();
        assert!(slots[..per_deck].iter().all(|&(p, _)| (p.y - slots[0].0.y).abs() < 1e-4));
        // The racks never poke through the roof.
        assert!(f.built_height(size.y) < size.y);
    }
}

#[cfg(test)]
mod settle_farm_tests {
    //! A SETTLE OUTSIDE THE TICK TAKES ITS DRAWS OUT OF THE CONTAINERS, ONCE (2026-10-31, the seam
    //! review's finding A; `settle_farm`). The frame publishes home storage as the "home_stock"
    //! map before the systems tick and takes out of the containers what dropped in it by the take
    //! after; a settle of the farm anywhere else drew from a map the next publish replaced, so the
    //! crop was fed and the fertilizer never left the containers. The existing farm tests could
    //! not see it: their store holds a home_stock of a million of each item, published once.
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use super::{publish_stock, settle_farm, take_stock};
    use humanity_core::ecs::systems::System;
    use humanity_core::hot_reload::data_store::DataStore;
    use humanity_systems::farming::{self, FarmingSystem};
    use humanity_systems::inventory::placed::PlacedItem;

    /// The garden, the game's shared farm at an hour's interval, nothing fed yet, and 500 of each
    /// fertilizer in a container.
    fn home() -> (DataStore, hecs::World, farming::Shared, Vec<String>, Vec<PlacedItem>) {
        let (mut data, world) = farming::fixtures::step::garden(false);
        data.insert(farming::clock::INTERVAL_KEY, Mutex::new(3600.0_f64));
        data.insert("garden_nutrient", Mutex::new(HashMap::<String, f32>::new()));
        let mut sys = FarmingSystem::new();
        sys.reuse_override = Some(true);
        let shared: farming::Shared = Arc::new(Mutex::new(sys));
        data.insert(farming::SHARED_KEY, shared.clone());
        let fert: Vec<String> = farming::soil::NutrientData::parse(farming::soil::NUTRIENTS_RON)
            .expect("nutrients.ron")
            .fertilizers
            .iter()
            .map(|f| f.item.clone())
            .collect();
        let placed = fert
            .iter()
            .map(|k| PlacedItem { key: k.clone(), name: k.clone(), qty: 500, container: "Home".into(), ..Default::default() })
            .collect();
        (data, world, shared, fert, placed)
    }

    /// One frame as lib.rs runs it: the clock on by `dt`, home storage published, the systems
    /// tick, what they drew taken out of the containers.
    fn frame(data: &mut DataStore, world: &mut hecs::World, shared: &farming::Shared, placed: &mut Vec<PlacedItem>, dt: f32) {
        {
            let gt = data.get::<Mutex<humanity_systems::time::GameTime>>("game_time").unwrap();
            let mut g = gt.lock().unwrap();
            let t = g.elapsed_seconds + f64::from(dt) * f64::from(g.time_scale);
            g.set_elapsed(t);
        }
        let before = publish_stock(world, data, placed);
        shared.lock().unwrap().tick(world, dt, data);
        take_stock(world, data, placed, &before);
    }

    fn held(placed: &[PlacedItem], fert: &[String]) -> u64 {
        placed.iter().filter(|p| fert.contains(&p.key)).map(|p| u64::from(p.qty)).sum()
    }

    fn in_map(data: &DataStore, fert: &[String]) -> u64 {
        data.get::<Mutex<HashMap<String, u32>>>("home_stock")
            .map(|m| m.lock().unwrap().iter().filter(|(k, _)| fert.contains(k)).map(|(_, v)| u64::from(*v)).sum())
            .unwrap_or(0)
    }

    /// The bed's first feeding happens in a settle outside the tick (the Garden page's data and
    /// the plant meshes ask from outside it): what the feeder opened leaves the containers then,
    /// and the next frame neither takes it again nor puts it back. Seen red 2026-10-31 with
    /// `settle_farm` settling with no window of its own (as every reader did): "what the settle
    /// drew left the containers".
    #[test]
    fn a_settle_outside_the_tick_takes_its_draws_out_of_the_containers_once() {
        let (mut data, mut world, shared, fert, mut placed) = home();
        // A second to start every area, then four minutes: the bed's turn of the hour (its slot
        // starts at 450 s) has not come, so it owes them.
        frame(&mut data, &mut world, &shared, &mut placed, 1.0);
        for _ in 0..4 {
            frame(&mut data, &mut world, &shared, &mut placed, 60.0);
        }
        assert_eq!(held(&placed, &fert), 500 * fert.len() as u64, "nothing fed yet: no area has a feeder setting");
        // The player sets bed_a's feeder; the Garden page then asks for the garden now.
        data.get::<Mutex<HashMap<String, f32>>>("garden_nutrient").unwrap().lock().unwrap().insert("bed_a".into(), 0.25);
        let base = held(&placed, &fert);
        assert_eq!(in_map(&data, &fert), base, "after the frame's take the map stands as the containers do");
        let mut gui_stock = HashMap::new();
        settle_farm(&mut world, &mut data, &mut placed, &mut gui_stock, 0.0);
        let drawn = base - in_map(&data, &fert);
        assert!(drawn > 0, "the settle fed bed_a from home storage (it opened fertilizer)");
        assert_eq!(held(&placed, &fert), base - drawn, "what the settle drew left the containers");
        assert_eq!(gui_stock.values().map(|v| u64::from(*v)).sum::<u64>(), held(&placed, &fert), "and the GUI's copy says so");
        // A frame with no time: nothing is fed in it, and nothing comes back or goes twice.
        frame(&mut data, &mut world, &shared, &mut placed, 0.0);
        assert_eq!(held(&placed, &fert), base - drawn, "the next frame neither takes it again nor puts it back");
    }
}
