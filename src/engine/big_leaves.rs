//! THE BIG LEAVES AND THE SHIP'S OUTSIDE, the engine's half (master plan 1.31 and 1.33 rungs 4 and 5): where the 39 leaves of the
//! world ship, its armor, its still rings and its lamps stand this frame. Their shapes are data/ship/flower.ron, armor_lotus.ron and
//! still_ring.ron (humanity_ship's leaves_and_armor/), their colors data/ship/outside_look.ron, how they are drawn
//! renderer/big_leaves.rs and renderer/ship_outside.rs.
//!
//! HOW THEY STAND: in the everyday position of the file, cupped round the rings; on a camera flight that has them open, as far
//! open as the flight says at that second (data/cinema/, `leaves`); and a rig's {"big_leaves":"0.4"} stands over both. The armor
//! stands open; a rig's {"ship_outside":"0.4"} shuts it so far.
//!
//! Only for the eye: nothing collides with a leaf, nothing is saved, and nothing of them is sent.

use glam::DVec3;
use humanity_core::patterns::Pattern;
use humanity_ship::leaves_and_armor::{LeavesAndArmor, ShipEdges, Stands};

use crate::engine::state::EngineState;
use crate::engine::big_leaves_fill::{fill, Stand};
use crate::engine::ship_outside_fill;
use crate::renderer::big_leaves::OUTSIDE_LEVELS;
use crate::renderer::ship_shade::ShipShadeAsk;

#[derive(Default)]
pub(crate) struct State {
    /// The files as read; None until they are asked for, and again when one was saved.
    parts: Option<LeavesAndArmor>,
    /// What a rig wants of them.
    pub pin: Pin,
    pub outside: Outside,
    /// How finely all of the outside is drawn, a level of `OUTSIDE_LEVELS`; None as Settings has it.
    pub detail: Option<u8>,
    /// The rigs' own paint for the ship (the `ship_paint` showcase), a file of data/patterns/, empty for none; None is the player's.
    pub paint_pin: Option<String>,
    /// That file as read; None until it is asked for, and again when one was saved.
    paint: Option<(String, Option<Pattern>)>,
    /// What the pieces of the ship's outside were made for the last time.
    // reuse: site: with reuse off they are made again every frame
    made: Option<ship_outside_fill::MadeFor>,
}

/// A level's number, the finest for a name that is none.
pub(crate) fn outside_level(id: &str) -> u8 {
    OUTSIDE_LEVELS.iter().position(|l| *l == id).unwrap_or(OUTSIDE_LEVELS.len() - 1) as u8
}

/// What a rig wants of the ship's outside but its leaves.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) enum Outside {
    #[default]
    Free,
    /// The armor shut so far, 0 to 1.
    Shut(f64),
    Off,
}

impl Outside {
    /// "off"; how far the armor is shut, 0 to 1; or "auto" for free.
    pub(crate) fn of(word: &str) -> Self {
        match word.trim() {
            "off" => Outside::Off,
            w => w.parse::<f64>().ok().filter(|p| p.is_finite()).map_or(Outside::Free, |p| Outside::Shut(p.clamp(0.0, 1.0))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) enum Pin {
    #[default]
    Free,
    /// So far open on the way to the everyday position.
    Open(f64),
    /// In the position of this name.
    At(String),
    Off,
}

impl Pin {
    /// "off"; how far they are open, 0 to 1; a position's name in data/ship/flower.ron; or "auto" for free.
    pub(crate) fn of(word: &str) -> Self {
        match word.trim() {
            "off" => Pin::Off,
            "auto" | "" => Pin::Free,
            w => w.parse::<f64>().ok().filter(|p| p.is_finite()).map_or_else(|| Pin::At(w.into()), |p| Pin::Open(p.clamp(0.0, 1.0))),
        }
    }
}

impl State {
    /// One of their files was saved: read them again.
    pub(crate) fn reread(&mut self) {
        (self.parts, self.made, self.paint) = (None, None, None);
    }

    /// The paint the ship wears, read once: the rig's, or else `chosen`, the player's; empty for the bare metal.
    fn paint(&mut self, data_dir: &std::path::Path, chosen: &str) -> Option<&Pattern> {
        let wears = self.paint_pin.as_deref().unwrap_or(chosen);
        if self.paint.as_ref().is_none_or(|(name, _)| name != wears) {
            let read = (!wears.is_empty()).then(|| Pattern::named(data_dir, wears).map(|p| p.dyed(&[])).map_err(|e| log::error!("the ship's paint: {e}")).ok()).flatten();
            self.paint = Some((wears.to_string(), read));
        }
        self.paint.as_ref().and_then(|(_, p)| p.as_ref())
    }
}

/// How far aft the middle of the leaves' still ring is.
fn ring_x(ship: &ShipEdges, parts: &LeavesAndArmor) -> Option<f64> {
    ship.still_rings(parts.ring.gap_m).last().copied()
}

/// How far aft the middle of all that throws shade is, and how far from there the farthest of it, metres.
pub(crate) fn all_of_it(ship: &ShipEdges, parts: &LeavesAndArmor, ring_x: f64, crowns: &[Stands]) -> (f64, f64) {
    let petals = parts.armor.rows.iter().map(|r| r.long_m + r.out_m + r.ahead_m).fold(0.0, f64::max);
    let bow = ship.drums.first().map_or(0.0, |d| d.0);
    let stern = ship.disc.map_or_else(|| ship.drums.last().map_or(0.0, |d| d.1), |d| d.1);
    let mut all = (bow - petals, stern, ship.hull_r + petals);
    for (crown, stands) in crowns.iter().enumerate().take(parts.flower.crowns.len()) {
        for row in parts.flower.rows(crown, *stands, 8) {
            let curl = row.half_m + row.curl_m;
            all = (all.0.min(ring_x + row.on.x - row.curl_m), all.1.max(ring_x + row.on.x + row.curl_m), all.2.max(row.on.r.hypot(curl)));
        }
    }
    ((all.0 + all.1) / 2.0, ((all.1 - all.0) / 2.0).hypot(all.2))
}

/// The leaves and the rest of the ship's outside for this frame's picture. Called once a frame, before its shadows are drawn; `shut_in`:
/// in a closed room nothing of the outside is.
pub(crate) fn before_shadows(state: &mut EngineState, shut_in: bool) {
    if state.big_leaves.parts.is_none() {
        let (parts, wrong) = LeavesAndArmor::load(&state.data_dir);
        wrong.iter().for_each(|w| log::error!("the ship's leaves and armor: {w}"));
        state.big_leaves.parts = Some(parts);
    }
    let Some(parts) = state.big_leaves.parts.take() else { return };
    let ship = state.zone_view.edges();
    // The plan in render space: of what stands still, and of each drum.
    let to_render: Vec<_> = (0..ship.as_ref().map_or(0, |s| s.drums.len()) + 1).filter_map(|n| crate::engine::zone_view::plan_to_render(state, n.checked_sub(1))).collect();
    let stands = ship.as_ref().and_then(|s| ring_x(s, &parts)).zip(to_render.first().copied());
    let flower = &parts.flower;
    let every_day = (1.0, flower.every_day.as_str());
    let (open, to) = match &state.big_leaves.pin {
        Pin::Open(open) => (*open, flower.every_day.as_str()),
        Pin::At(to) => (1.0, to.as_str()),
        _ => state.flying.as_ref().and_then(|f| f.leaves_at()).unwrap_or(every_day),
    };
    // A name that is none of the file's positions leaves them as they are every day.
    let to = flower.position(to).or_else(|| flower.position(&flower.every_day)).unwrap_or(0.0);
    let crowns = flower.opened(open, to);
    let hidden = shut_in || state.big_leaves.pin == Pin::Off;
    let lit = crate::engine::frame_lock::sun_occlusion_factor(state);
    let layers = state.big_leaves.detail.unwrap_or_else(|| outside_level(&state.gui_state.prefs.settings.outside_detail));
    let clock_s = if state.gui_state.prefs.settings.reduce_motion { 0.0 } else { crate::engine::eye_plate::ring_seconds(state) };
    let paint = state.big_leaves.paint(&state.data_dir, &state.gui_state.prefs.settings.ship_paint).map(|p| crate::engine::ship_paint::told(p, layers, clock_s));
    // How many metres half a pixel is for each metre of distance.
    let half_pixel = 0.5 / crate::engine::zone_view::px_per_rad(state).max(1.0);
    if let Some(gpu) = state.gpu.as_mut() {
        match stands {
            Some((ring_x, to_render)) if !hidden => {
                fill(&mut gpu.renderer.big_leaves, &state.camera, half_pixel, &Stand { parts: &parts, ring_x, to_render, crowns: &crowns, lit, clock_s, layers, paint: paint.as_ref() })
            }
            _ => gpu.renderer.big_leaves.none(),
        }
        if !humanity_core::reuse::enabled() {
            state.big_leaves.made = None;
        }
        let star = gpu.renderer.toward_the_sun();
        match (&ship, state.big_leaves.outside) {
            (Some(ship), how) if !shut_in && how != Outside::Off => {
                let shut = if let Outside::Shut(shut) = how { shut } else { 0.0 };
                let stand = ship_outside_fill::Stand { parts: &parts, ship, to_render: &to_render, leaves: &crowns, shut, lit, star, clock_s, steady: state.gui_state.prefs.settings.reduce_motion, layers, paint: paint.as_ref(), name: &state.station_def.name };
                ship_outside_fill::fill(&mut gpu.renderer.ship_outside, &mut state.big_leaves.made, &state.camera, half_pixel, &stand);
                // The star's view over all of it, for the shade it throws on itself.
                if let Some(still) = to_render.first().filter(|_| lit > 0.0) {
                    let (middle, half_m) = all_of_it(ship, &parts, ring_x(ship, &parts).unwrap_or(0.0), if hidden { &[] } else { &crowns });
                    let middle = still.point(DVec3::X * middle).as_vec3();
                    gpu.renderer.ship_shade.ask = Some(ShipShadeAsk { middle, toward_star: star, half_m: half_m as f32 });
                    gpu.renderer.send_ship_outside();
                }
            }
            _ => gpu.renderer.ship_outside.none(),
        }
    }
    state.big_leaves.parts = Some(parts);
}

/// How far from the eye the farthest end of a leaf can be, metres: the far plane goes past it (zone_view.rs). None while none stand.
pub(crate) fn reach_m(state: &EngineState) -> Option<f64> {
    let parts = state.big_leaves.parts.as_ref().filter(|_| state.big_leaves.pin != Pin::Off)?;
    let foot = crate::engine::zone_view::plan_to_render(state, None)?.point(DVec3::X * ring_x(&state.zone_view.edges()?, parts)?);
    let long = parts.flower.crowns.iter().map(|c| c.long_m).fold(0.0, f64::max);
    Some(foot.distance(state.camera.position.as_dvec3()) + parts.flower.hinge.out_m + long)
}

/// What a rig reads of them (the dev IPC's `zone_view`).
pub(crate) fn json(state: &EngineState) -> serde_json::Value {
    let (leaves, triangles) = state.gpu.as_ref().map_or((0, 0), |g| g.renderer.big_leaves.drawn());
    let ([hoops, bars, petals, lamps], outside) = state.gpu.as_ref().map_or(([0; 4], 0), |g| g.renderer.ship_outside.drawn());
    serde_json::json!({ "leaves": leaves, "triangles": triangles, "hoops": hoops, "bars": bars, "petals": petals, "lamps": lamps, "outside_triangles": outside })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rigs_word_for_the_leaves() {
        assert_eq!([Pin::of("off"), Pin::of("0.4"), Pin::of("auto"), Pin::of("out")], [Pin::Off, Pin::Open(0.4), Pin::Free, Pin::At("out".into())]);
        assert_eq!([Outside::of("off"), Outside::of("1.4"), Outside::of("auto")], [Outside::Off, Outside::Shut(1.0), Outside::Free]);
    }
}
