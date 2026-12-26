//! What a step in the shared world is judged by, the same for everybody: the ship, the rules and the doors of the homes. It hardly
//! ever changes, so every connection's task reads it beside the others, without the world.

use std::collections::HashMap;
use std::sync::Arc;

use glam::Vec3;
use humanity_ship::moves::SharedWorldRules;
use humanity_ship::ship_structure::ShipPlots;
use humanity_ship::tram::KeptTrack;
use humanity_ship::transit::TransitLink;

use super::walker::Now;
use super::Cut;
use crate::relay::handlers::game_state::{GameWorld, ShipRoom};
use crate::relay::handlers::home_doors::Doors;
use crate::relay::handlers::move_check::on_plot;
use crate::relay::handlers::ship_world::{is_way, room_at, spawn_of, RoomFinder};

#[derive(Clone)]
pub struct Ground {
    pub rules: SharedWorldRules,
    /// The stretches the ring is cut into.
    pub cut: Cut,
    pub round_m: Option<f32>,
    pub ship_plots: Arc<ShipPlots>,
    pub rooms: Arc<Vec<ShipRoom>>,
    pub room_finder: Arc<RoomFinder>,
    pub tracks: Arc<Vec<KeptTrack>>,
    pub transit: Arc<Vec<TransitLink>>,
    pub vehicle_speeds: Arc<HashMap<String, f32>>,
    /// Shared with the world: a door shut there is shut here.
    pub home_doors: Doors,
}

/// Where somebody is, as far as a quest may ask for it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Somewhere {
    Nowhere,
    /// The ship's room of this number.
    Room(usize),
    OwnPlot,
}

impl GameWorld {
    /// What a step in this world is judged by.
    pub fn ground(&self) -> Ground {
        Ground {
            rules: self.rules.clone(),
            cut: Cut::of(self.round_m, self.rules.delivery.stretch_m),
            round_m: self.round_m,
            ship_plots: self.ship_plots.clone(),
            rooms: self.rooms.clone(),
            room_finder: self.room_finder.clone(),
            tracks: self.tracks.clone(),
            transit: self.transit.clone(),
            vehicle_speeds: self.vehicle_speeds.clone(),
            home_doors: self.home_doors.clone(),
        }
    }
}

impl Ground {
    /// As long as there is no ship: these rules, and nothing to walk on.
    pub fn bare(rules: SharedWorldRules) -> Self {
        Ground {
            cut: Cut::of(None, rules.delivery.stretch_m),
            rules,
            round_m: None,
            ship_plots: Default::default(),
            rooms: Default::default(),
            room_finder: Default::default(),
            tracks: Default::default(),
            transit: Default::default(),
            vehicle_speeds: Default::default(),
            home_doors: Default::default(),
        }
    }

    /// Whether this is still what `world` goes by.
    pub fn is_of(&self, world: &GameWorld) -> bool {
        Arc::ptr_eq(&self.ship_plots, &world.ship_plots)
            && Arc::ptr_eq(&self.rooms, &world.rooms)
            && Arc::ptr_eq(&self.room_finder, &world.room_finder)
            && Arc::ptr_eq(&self.tracks, &world.tracks)
            && Arc::ptr_eq(&self.transit, &world.transit)
            && Arc::ptr_eq(&self.vehicle_speeds, &world.vehicle_speeds)
            && self.home_doors.is(&world.home_doors)
            && self.round_m == world.round_m
            && self.rules == world.rules
    }

    /// Where a guest arrives.
    pub fn default_spawn_position(&self) -> [f32; 3] {
        spawn_of(&self.ship_plots, &self.rooms)
    }

    /// Where `now` is: a passage or a street is a way through and no place, and their own plot counts only outside every room.
    pub(super) fn somewhere(&self, now: &Now) -> Somewhere {
        if let Some(i) = room_at(&self.room_finder, &self.rooms, now.at) {
            return if is_way(&self.rooms[i]) { Somewhere::Nowhere } else { Somewhere::Room(i) };
        }
        match &now.own_plot {
            Some((_, plot)) if on_plot(plot, Vec3::from(now.at)) => Somewhere::OwnPlot,
            _ => Somewhere::Nowhere,
        }
    }
}
