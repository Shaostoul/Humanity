//! THE HOME'S ACTIONS, JUDGED ON THIS COMPUTER (companion play rung 2, 2026-11-29;
//! docs/design/companion-play.md sections 4.3 and 4.4): once a step, before the systems tick, every
//! press the walk-up card, the Mining panel and the Your home page queued (`GuiState.homes.home_acts`) goes
//! to the one judge, `humanity_systems::home_actions::act`, with this computer's host (registered in
//! sim_boot), and its answer goes back to the surface it came from. In rung 6 the server's host judges
//! a phone's press with the same function; on the desktop the host is the person's own.
//!
//! THE MINING PANEL'S KEEP MINING BOX is a box a person ticks; what it sets is the drone's standing
//! order, so ticking and unticking it send `Act::KeepMining` here, on the edge (ticked: the last trip
//! launched again after each delivery; unticked, or Stop: none). The drone ending the order by itself
//! unticks the box without an edge (pages/inventory.rs `sync_keep_mining`), so nothing is sent then.
//!
//! THE PERSON'S SETTINGS are put back on the machines first (`home_actions::enforce`), so a machine
//! spawned from the layout this step is set as the person left it before any system reads it.
//!
//! No GPU, window or `EngineState` in here: the soak runs it in the same step (frame_sim_requests.rs).

use humanity_core::hot_reload::data_store::DataStore;
use humanity_systems::home_actions::{self, Act, Action, Sender};

use crate::gui::home_acts::Surface;
use crate::gui::GuiState;

/// The wall clock, milliseconds, for the host's kept answers and its buckets.
fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Once a step: the Keep mining box's edge, the settings put back, then every queued press judged and
/// answered (frame_sim_requests::carry).
pub(crate) fn carry(gui: &mut GuiState, data: &DataStore, world: &mut hecs::World) {
    keep_mining_edge(gui);
    home_actions::enforce(world, data);
    let pending = std::mem::take(&mut gui.homes.home_acts.queue);
    if pending.is_empty() {
        gui.homes.makers = humanity_systems::home_view::machines(world, data);
        return;
    }
    let version = gui.homes.home_view.as_ref().map(|v| v.version);
    let me = Sender::this_computer();
    let now = now_ms();
    for p in pending {
        let action = Action { id: gui.homes.home_acts.next_id(), seen_v: p.seen_v, act: p.act.clone() };
        let answer = home_actions::act_here(world, data, &me, &action, now, version);
        gui.homes.home_acts.answered(p.from, p.act, answer);
    }
    gui.homes.makers = humanity_systems::home_view::machines(world, data);
}

/// The Keep mining box's edges as the standing order to set: ticked, the last trip launched; unticked
/// (or Stop), none.
fn keep_mining_edge(gui: &mut GuiState) {
    if gui.homes.auto_mine_enabled != gui.homes.prev_auto_mine_enabled {
        let target = if gui.homes.auto_mine_enabled { gui.homes.last_drone_order.clone() } else { None };
        // Ticked before any trip was launched: nothing to keep mining yet (the launch carries it).
        if !gui.homes.auto_mine_enabled || target.is_some() {
            gui.homes.home_acts.send(Surface::Mining, Act::KeepMining { target }, None);
        }
    }
    gui.homes.prev_auto_mine_enabled = gui.homes.auto_mine_enabled;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::home_acts::Surface;
    use humanity_core::ecs::components::{AutoRefine, MachineInstanceId, MachineType, PowerConsumer};
    use humanity_systems::home_actions::{Answer, Machines, Reason};
    use std::sync::Mutex;

    /// A home with two smelters on the grid, the recipes and the drone's channels, and its host.
    fn home() -> (hecs::World, DataStore) {
        let mut world = hecs::World::new();
        for id in ["smelter_1", "smelter_2"] {
            world.spawn((
                AutoRefine { recipe_id: "smelt_iron".into(), keep: Some(20) },
                humanity_core::ecs::components::AutoDefault("smelt_iron".into()),
                PowerConsumer { draw_watts: 2000.0, priority: 3, enabled: true },
                MachineInstanceId(id.into()),
                MachineType("smelter".into()),
            ));
        }
        let mut data = DataStore::new();
        let csv = "id,name,category,inputs,outputs,craft_time_sec,station_required,skill_required,skill_level,description\n\
                   smelt_iron,Smelt Iron,smelting,iron_ore_0:2,iron_beads_g:5000,10,smelter_0,,0,x\n\
                   smelt_copper,Smelt Copper,smelting,copper_ore_0:2,copper_beads_g:2800,10,smelter_0,,0,x\n\
                   grind_flour,Grind Flour,refining,wheat_0:2,flour_0:1,10,grain_mill_0,,0,x\n";
        data.insert("recipe_registry", humanity_systems::crafting::RecipeRegistry::from_csv(csv.as_bytes()).unwrap());
        data.insert("commission_drone", Mutex::new(Option::<String>::None));
        data.insert("auto_mine_order", Mutex::new(Option::<String>::None));
        home_actions::register(&mut data);
        (world, data)
    }

    /// The machine's state as the judge left it: its recipe, its keep, switched off or not.
    fn state_of(world: &hecs::World, id: &str) -> (String, Option<u32>, bool) {
        let e = home_actions::machine(world, id).unwrap();
        let a = world.get::<&AutoRefine>(e).unwrap();
        (a.recipe_id.clone(), a.keep, world.get::<&humanity_core::ecs::components::SwitchedOff>(e).is_ok())
    }

    /// THE SAME ACTION FROM THE CARD AND FROM THE PAGE, THROUGH THE ENGINE (the plan's first proof, end
    /// to end): the walk-up card's press (its one machine, on the machine itself) and Your home's (on
    /// the view it shows) are queued on the GUI, judged by this step, and leave the same machine, and a
    /// recipe of another station is refused with the same words key on both. Seen red 2026-11-29 with
    /// `carry` judging only the page's presses: "the card's presses applied", left ("smelt_iron",
    /// Some(20), false).
    #[test]
    fn the_card_and_the_page_send_through_the_one_judge() {
        let mut results = Vec::new();
        for (from, seen_v) in [(Surface::Card, None), (Surface::Page, Some(1))] {
            let (mut world, data) = home();
            let mut gui = GuiState::default();
            let one = || Machines::Ids(vec!["smelter_1".into()]);
            gui.homes.home_acts.send(from, Act::Makes { machines: one(), recipe: "smelt_copper".into(), keep: Some(12) }, seen_v);
            gui.homes.home_acts.send(from, Act::Power { machines: one(), on: false }, seen_v);
            carry(&mut gui, &data, &mut world);
            let after = state_of(&world, "smelter_1");
            gui.homes.home_acts.send(from, Act::Makes { machines: one(), recipe: "grind_flour".into(), keep: None }, seen_v);
            carry(&mut gui, &data, &mut world);
            let refusal = gui.homes.home_acts.refusal(from).cloned();
            results.push((after, refusal, state_of(&world, "smelter_2")));
        }
        assert_eq!(results[0].0, ("smelt_copper".to_string(), Some(12), true), "the card's presses applied");
        assert_eq!(results[0], results[1], "the card and the page leave the same state and the same refusal");
        assert_eq!(results[0].1, Some(Reason::NotItsRecipe { recipe: "grind_flour".into() }));
        assert_eq!(results[0].2, ("smelt_iron".to_string(), Some(20), false), "the other smelter untouched");
    }

    /// KEEP MINING THROUGH THE JUDGE: ticking the box after a launch sets the standing order to that
    /// trip, Stop (unticking) clears it, and ticking before any launch sends nothing. Seen red
    /// 2026-11-29 with the edge sent on every frame the box is ticked: "a second press was queued".
    #[test]
    fn the_keep_mining_box_sends_its_edges() {
        let (mut world, data) = home();
        world.spawn((humanity_core::ecs::components::AsteroidBody { id: "a3".into(), name: "A-3".into(), kind: "metallic".into(), diameter_m: 10.0, rock_t: 2_200.0, position: [1.0, 0.0, 0.0] },));
        let mut gui = GuiState::default();
        gui.homes.auto_mine_enabled = true;
        carry(&mut gui, &data, &mut world);
        assert!(gui.homes.home_acts.answers.is_empty(), "ticked before any launch: nothing to keep mining");
        gui.homes.last_drone_order = Some("a3".into());
        gui.homes.auto_mine_enabled = false;
        carry(&mut gui, &data, &mut world);
        gui.homes.auto_mine_enabled = true;
        carry(&mut gui, &data, &mut world);
        assert_eq!(humanity_systems::mining::standing_order(&data), Some("a3".to_string()), "ticked again: the last trip");
        let sent = gui.homes.home_acts.sent;
        carry(&mut gui, &data, &mut world);
        assert_eq!(gui.homes.home_acts.sent, sent, "a second press was queued");
        gui.homes.auto_mine_enabled = false;
        carry(&mut gui, &data, &mut world);
        assert_eq!(humanity_systems::mining::standing_order(&data), None, "unticked: none");
        assert_eq!(gui.homes.home_acts.answers.last().map(|(_, _, a)| a.clone()), Some(Answer::Done { changed: true }));
    }
}
