//! Acting in the world: the requests the frame takes: one area of `GuiState`, the game's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.acting.<field>`. The area's fields, as the design's sort names them: Acting in the world (the pending_* requests the frame takes).

#[allow(unused_imports)]
use crate::gui::*;

/// A creature asked for in front of the player (the Cheats page, or a rig's `spawn_creature`).
#[derive(Debug, Clone, PartialEq)]
pub struct SpawnAsk {
    /// Its data/creatures.csv id.
    pub species: String,
    /// On the attackers' side: it goes after the player (humanity_systems::ai::make_attacker).
    pub attacker: bool,
    /// How far ahead of the player, metres.
    pub ahead_m: f32,
}

pub struct ActingArea {
    /// Dev spawn tool (v0.777, the Dev tab's Dev section): when Some(def_id), lib.rs spawns
    /// that creature/NPC in front of the player next frame and clears it. The
    /// generic "spawn any creature/NPC" the operator asked for; species come
    /// from CreatureRegistry (data/creatures.csv, 92 rows).
    pub pending_cheat_spawn: Option<SpawnAsk>,
    /// Cheats spawn tool: despawn every Creature in the world next frame (cleanup).
    pub pending_cheat_despawn: bool,
    /// The Cheats page's attack buttons, and a rig's `attack` verb (engine/attacks.rs `refresh`).
    pub pending_attack_ask: Option<humanity_systems::attacks::Ask>,
    /// Despawn the edited creature next frame (from the editor's Despawn button).
    pub pending_cheat_edit_despawn: bool,
    /// Dev travel (v0.791.x, the Dev tab's Dev section > Travel): when Some(body_id),
    /// lib.rs teleports the viewpoint next frame -- it moves ship_world_pos
    /// (f64 Earth-centred metres; planets are up to 4.5e12 m away, far past
    /// f32 camera coordinates) to a sunlit vantage ~4 body radii out, aims the
    /// camera, and turns fly mode on. The special id "home" restores the
    /// stashed pre-teleport position. Offline/local world only (lib.rs +
    /// the Dev page both gate on copresence_active).
    pub pending_cheat_teleport: Option<String>,
    /// Dev travel SURFACE landing (2026-07-12): when Some(body_id), lib.rs drops
    /// the viewpoint to LOW altitude over a surface point of that body and
    /// engages surface mode (radial up, gravity settles to standing height, the
    /// planet held STILL), instead of the 4-radii orbit `pending_cheat_teleport`
    /// gives. Reuses the same lat/lon surface path as debug/camera_request.json,
    /// so the GUI "Land" matches the AI dev-tool. Only offered for bodies with a
    /// real heightmap.
    pub pending_cheat_surface: Option<String>,
    pub selected_slot: Option<usize>,
    /// The ship's stores' window is open (pages/ship_stores.rs): the hatch's card or a crew member opened it.
    pub stores_open: bool,
    /// What the stores keep, shelf by shelf, as the window lists it (data/ship/stores.ron).
    pub stores_shelves: Vec<crate::gui::pages::ship_stores::Shelf>,
    /// What the last take or give came to, or why it did not.
    pub stores_status: String,
    /// Seconds until the next cart brings what is taken there (engine/parcels.rs); None where it is handed over at once.
    pub stores_cart_s: Option<f64>,
    /// Pressed there this frame, carried out by engine/frame_settles.rs: an item to take and how many; one to give back, with
    /// its craft grade; a material to give back out of home storage, in grams, by the freight door.
    pub pending_stores_take: Option<(String, u32)>,
    pub pending_stores_give: Option<(String, u32, u8)>,
    pub pending_stores_give_home: Option<(String, u32)>,
    /// Grams of metal to send from home storage to the yard (the Colony page's Give, engine/frame_settles.rs).
    pub pending_yard_gift: Option<u32>,
    /// Equip/unequip intents (v0.750, ladder rung 8): item id to wear / slot
    /// id to clear. The frame bridge moves items between the pack and the
    /// ECS Outfit (slot validated against equipment.csv).
    pub pending_equip: Option<String>,
    pub pending_unequip: Option<String>,
    /// A saved set to put on (pages/avatar/gear.rs), by the same bridge.
    pub pending_wear_set: Option<humanity_systems::saved_sets::SavedSet>,
    /// Last equip action's receipt or refusal, shown in the Equipment section.
    pub equip_status: String,
    /// Pending backpack <-> container transfers (item_id, qty, is_add). The inventory
    /// page pushes these when an item moves into/out of the live backpack; lib.rs drains
    /// them into the InventorySystem channel each frame. is_add => add to the backpack.
    pub pending_inventory_transfers: Vec<humanity_systems::inventory::TransferOp>,
    /// Where each "Take to backpack" came from (2026-09-25), so whatever the
    /// backpack cannot hold goes back to that container instead of
    /// vanishing. Moved to `inflight_take_origins` when the ops are handed to
    /// the InventorySystem, and resolved after its tick.
    pub pending_take_origins: Vec<humanity_systems::inventory::placed::PlacedItem>,
    pub inflight_take_origins: Vec<humanity_systems::inventory::placed::PlacedItem>,
    /// Abilities panel rows (v0.753), rebuilt while the Profile page is open.
    pub abilities: Vec<GuiAbility>,
    /// Cast click -> lib.rs bridges it into the ability_request channel.
    /// (ability id, optional target entity bits - the faced creature, v0.760).
    pub pending_cast: Option<(String, Option<u64>)>,
    /// One-line cast feedback from AbilitySystem ("First Aid restores 35 health").
    pub ability_status: String,
    /// When ability_status was set, in seconds since the app started; lib.rs fades it after a few
    /// seconds so the HUD line does not linger forever. (v0.754)
    pub ability_status_at: f64,
    /// F pressed: swing the held tool (or bare hands) at the faced creature.
    pub pending_swing: bool,
    /// When the next swing is allowed (0.8 s between swings), in seconds since the app started. (v0.765)
    pub swing_ready_at: f64,
    /// Set by the Travel bookmark list; lib.rs teleports to this F6
    /// bookmark id and clears it.
    pub pending_bookmark_teleport: Option<String>,
    /// Bookmark id the Travel list wants DELETED (lib.rs rewrites the file).
    pub pending_bookmark_delete: Option<String>,
    /// Bookmark id + new category from the Travel list's recategorize
    /// control (lib.rs rewrites the file).
    pub pending_bookmark_recat: Option<(String, String)>,
    pub craft_recipes: Vec<GuiRecipe>,
    pub craft_selected: Option<usize>,
    pub craft_selected_category: Option<String>,
    /// The Workshop's part shown, and the bench chosen on it (None: every bench's recipes).
    pub workshop_part: crate::gui::pages::workshop::Part,
    pub craft_bench: Option<String>,
    pub craft_status: String,
    /// Blueprint id the player clicked Build on this frame; engine/build_place.rs
    /// puts it in hand (`build_placing`) for placing in the world.
    pub pending_build: Option<String>,
    /// Recipe id the player clicked "Craft" on this frame; the main loop bridges it
    /// to the ECS CraftingSystem. None = nothing pending.
    pub pending_craft_recipe: Option<String>,
    pub pending_cook_choice: Option<humanity_systems::cooking::Choice>, // a dish's heat and time (pages/cooking_panel.rs)
    /// Item id the player clicked "Eat" on this frame; the main loop bridges it to
    /// FoodSystem's consume channel. None = nothing pending.
    pub pending_consume_item: Option<String>,
    /// Item id the player clicked "Drink" on this frame → FoodSystem (restores hydration).
    pub pending_drink_item: Option<String>,
    /// Medical item id the player clicked "Use" on this frame → FoodSystem
    /// (BUG-162: what it does is its row in data/medical/treatments.ron).
    pub pending_use_item: Option<String>,
    /// True for the frame the player clicked "Short rest" → a ten-minute nap via FoodSystem (systems::sleep::short_rest).
    pub pending_rest: bool,
    /// True for the frame the player clicked "Compost" → waste→fertilizer via FoodSystem.
    pub pending_compost: bool,
    /// Crop entity bits the player clicked "Fertilize" on this frame → FarmingSystem.
    pub pending_fertilize_crop: Option<u64>,
    /// Vehicle KIT item id the player clicked "Deploy" on this frame → bridged
    /// into the "deploy_kit_request" channel for VehicleSystem (economy Phase 2
    /// Stage 1: the kit unpacks into a real Vehicle entity in front of the player).
    pub pending_deploy_kit: Option<String>,
    /// Seed item id the player clicked "Plant" on this frame → FarmingSystem.
    pub pending_plant_seed: Option<String>,
    /// GUI -> ECS: plant a whole aeroponic tower. The Vec is the plant ids (one per
    /// slot) to spawn as CropInstances; drained into the "plant_tower_request"
    /// channel for FarmingSystem (v0.386). Dev-friendly: no seed consumption yet.
    pub pending_plant_tower: Option<(String, Vec<String>)>,
    /// GUI -> ECS: plant a bed/tray/field grow area (v0.738 grain loop).
    /// (machine_id, plant_id, unit count) — one CropInstance per unit, tagged
    /// with the machine id as its grow-area; drained into "plant_bed_request".
    pub pending_plant_bed: Option<(String, String, u32)>,
    /// Seed item ids to grant the player (the Cheats page's Stock seeds starter set);
    /// drained into "stock_seeds_request" for FarmingSystem.
    pub pending_stock_seeds: Option<Vec<String>>,
    /// Crop entity bits the player clicked "Water" on this frame.
    pub pending_water_crop: Option<u64>,
    /// Crop entity bits the player clicked "Harvest" on this frame.
    pub pending_harvest_crop: Option<u64>,
    /// Bulk harvest (v0.739): every mature crop's bits from a Garden group's
    /// "Harvest N ready" button; drained into "harvest_many_request".
    pub pending_harvest_many: Vec<u64>,
    /// The Mining panel's Repair or Cancel this frame, handed to the drone system by
    /// engine::drone::bridge.
    pub pending_drone_request: Option<humanity_systems::mining::DroneRequest>,
    /// GUI -> ECS: summon this vehicle (entity bits) to drive itself to the
    /// player; bridged into the "summon_vehicle" channel.
    pub pending_summon_vehicle: Option<u64>,
    /// Maps -> Inventory jump (unified map slice 2): an asteroid id whose
    /// mining modal should open when the Avatar page next draws.
    pub pending_open_mining_modal: Option<String>,
    /// GUI -> engine: chase-cam this vehicle (entity bits) while it self-drives;
    /// any WASD input or arrival breaks the follow (Stage 3, v0.690).
    pub pending_follow_vehicle: Option<u64>,
    /// Live production status lines (v0.681), one per auto machine, synced from
    /// the crafting tick each frame (`crafting::auto_lines`): which machine, which recipe and what it
    /// is doing. The pages make the words.
    pub factory_status: Vec<humanity_systems::crafting::auto_lines::AutoLine>,
    /// Dev: max all skills next frame (testing affordance under #8b skill-gating).
    pub pending_cheat_max_skills: bool,
    /// Quest id the player clicked Accept on; the frame bridge applies it to
    /// the ECS QuestTracker.
    pub pending_accept_quest: Option<String>,
    /// Quest id the player chose to show on the HUD (P2); applied like Accept.
    pub pending_track_quest: Option<String>,
    /// True while the attack alert is up (gui/attack_alert.rs): a hit, or Settings' test, in the
    /// last 3 real seconds. On a page the screen's edges glow and the UI's lines take the alert's
    /// colour, so the player can tell mid-menu without sound. Raised by `attack_alert::hit`, ended
    /// by `attack_alert::settle`.
    pub attack_pulse_active: bool,
    /// When the last hit came, on the alert's own clock (`attack_alert::clock`: real seconds since
    /// the app started, never the world's game clock; BUG-569).
    pub attack_pulse_last_hit_at: f64,
    /// The death screen's Respawn button; lib.rs performs the respawn
    /// (teleport to spawn, reset vitals, remove Dead) and clears it.
    pub pending_respawn: bool,
}

impl Default for ActingArea {
    fn default() -> Self {
        Self {
            pending_cheat_spawn: None,
            pending_cheat_despawn: false,
            pending_attack_ask: None,
            pending_cheat_edit_despawn: false,
            pending_cheat_teleport: None,
            pending_cheat_surface: None,
            selected_slot: None,
            stores_open: false,
            stores_shelves: Vec::new(),
            stores_status: String::new(),
            stores_cart_s: None,
            pending_stores_take: None,
            pending_stores_give: None,
            pending_stores_give_home: None,
            pending_yard_gift: None,
            pending_equip: None,
            pending_unequip: None,
            pending_wear_set: None,
            equip_status: String::new(),
            pending_inventory_transfers: Vec::new(),
            pending_take_origins: Vec::new(),
            inflight_take_origins: Vec::new(),
            abilities: Vec::new(),
            pending_cast: None,
            ability_status: String::new(),
            ability_status_at: 0.0,
            pending_swing: false,
            swing_ready_at: 0.0,
            pending_bookmark_teleport: None,
            pending_bookmark_delete: None,
            pending_bookmark_recat: None,
            craft_recipes: Vec::new(),
            craft_selected: None,
            craft_selected_category: None,
            workshop_part: Default::default(),
            craft_bench: None,
            pending_craft_recipe: None,
            pending_cook_choice: None,
            craft_status: String::new(),
            pending_build: None,
            pending_consume_item: None,
            pending_drink_item: None,
            pending_use_item: None,
            pending_rest: false,
            pending_compost: false,
            pending_fertilize_crop: None,
            pending_deploy_kit: None,
            pending_plant_seed: None,
            pending_plant_tower: None,
            pending_plant_bed: None,
            pending_stock_seeds: None,
            pending_water_crop: None,
            pending_harvest_crop: None,
            pending_harvest_many: Vec::new(),
            pending_drone_request: None,
            pending_summon_vehicle: None,
            pending_open_mining_modal: None,
            pending_follow_vehicle: None,
            factory_status: Vec::new(),
            pending_cheat_max_skills: false,
            pending_accept_quest: None,
            pending_track_quest: None,
            attack_pulse_active: false,
            attack_pulse_last_hit_at: 0.0,
            pending_respawn: false,
        }
    }
}
