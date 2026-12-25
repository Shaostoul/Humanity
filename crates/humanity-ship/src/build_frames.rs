//! BUILD FRAMES (increment 5 of docs/design/ship-homes-and-logistics.md, "building only on your
//! own plot", 2026-10-05): the places a piece built in the shared world is kept in, and the one
//! rule for what lies inside one.
//!
//! A piece the server keeps (crates/humanity-systems/src/construction/shared.rs) is stored and sent in a FRAME,
//! with its pose measured from the frame's corner rather than in ship metres. Two kinds:
//! - `plot:<id>`, a household's plot: the box one home stands in (`Plot` in the ship file);
//! - `zone:<id>`, one of the ship's shared spaces: the Commons, a street, Main Street.
//!
//! `site:<id>` is kept for building on planets later; nothing here makes one, and a frame id that
//! starts with it is not a frame of the ship.
//!
//! The frame is also what decides WHO may build: a plot's holder (or someone they gave a household
//! permit) on a plot, someone the server gave the `can_edit_ship` rank in a shared space. The
//! relay reads that from the frame's kind and id alone.
//!
//! ONE LIST ON BOTH SIDES. The relay builds its frames from the ship file
//! (`ShipStructure::ship_for_relay`), the game from the ship it assembled around its own home.
//! [`BuildFrames::of_ship`] gives the same frames from either, because it leaves out the two zones only
//! the assembled ship has: its `home`, as `door_points` does (a local alias for this player's own
//! home, which already stands inside its plot, so the home is part of its plot's frame), and the pod
//! under it (since 2026-12-23 each game makes the pod of its own home alone; nothing is built in one).
//! A guest's home put away is left out the same way. Corridors are no frame: nothing is built in one.
//!
//! WHAT LIES INSIDE ONE. A piece belongs to the frame whose box holds its position (the middle
//! of its footprint, at its base: [`box_holds`], over the floor plan and from a metre under the
//! floor up to the box's top, ship homes increment 7), and all of its turned footprint must lie on
//! that floor, give or take [`EDGE_SLACK_M`]. What the piece itself reaches up to is not bounded
//! by the box (a wall standing on a 6 m plot's upper floor at 3.0 m reaches 6.2 with its roof);
//! only a sanity range is ([`MIN_LOCAL_Y_M`], [`MAX_LOCAL_Y_M`]). The rule moved here from
//! engine/build_place.rs (`outside_own_plot`, increment 1a) so the relay and the game hold one
//! copy of it.
//!
//! Numbers are f32: the ship is about a kilometre long, where an f32 keeps a tenth of a
//! millimetre, ten times finer than the build rules' 1 mm tolerances. A frame's metre grid is laid from its
//! own corner, which lies anywhere on the ring (since 2026-12-23), so a pose moved between ship and frame
//! metres is good to that tenth of a millimetre, and the relay keeps it exact in the frame's.

use humanity_core::ecs::components::Transform;
use humanity_core::round_the_ring::counted_both_ways;
use crate::ring_plots::pod_plot;
use crate::ship_structure::{Plot, ShipStructure, ShipZone, HOME_ZONE_ID};
use crate::zone_finder::Near;
use std::collections::HashMap;
use humanity_core::ecs::components::world_aabb;
use glam::Vec3;
use serde::Serialize;

/// The start of a plot's frame id: `plot:r0-38-0`.
pub const PLOT_PREFIX: &str = "plot:";
/// The start of a shared space's frame id: `zone:commons`.
pub const ZONE_PREFIX: &str = "zone:";
/// The start kept for a build site on a planet, `site:<id>` (later). Never made here.
pub const SITE_PREFIX: &str = "site:";

/// How far a piece may overhang its frame's edge and still count as inside, metres: half the
/// thickest wall piece (a 0.3 m stone wall), so a wall laid ON a plot's line, the way the home's
/// own shell sits on it, is allowed. The 1 m build grid puts a wall's centre on the line, which
/// leaves half its thickness over it. Anything more, a foundation's metre say, is refused. Moved
/// from engine/build_place.rs's `PLOT_EDGE_EPS_M` (increment 1a) so both sides use one number.
pub const EDGE_SLACK_M: f32 = 0.15;

/// What f32 rounding may add to a turned piece's box, metres. A quarter turn is not exact in
/// f32 (sin and cos of 90 degrees come out a few parts in a hundred million off), so a stone
/// wall laid exactly on the line could otherwise poke over [`EDGE_SLACK_M`] by its last bit and be
/// refused. A millimetre, the build rules' own tolerance; no piece size comes near it.
const ROUNDING_M: f32 = 1.0e-3;

/// The lowest a piece may reach in a frame, metres from the frame's floor. A sanity range, not
/// the box's height: it stops a broken or hostile client parking pieces far below the deck.
pub const MIN_LOCAL_Y_M: f32 = -1.0;
/// The highest a piece may reach in a frame, metres from the frame's floor. Well over a roof on
/// walls on a foundation (3.4 m); a stop for absurd poses, not a building height limit.
pub const MAX_LOCAL_Y_M: f32 = 40.0;

/// THE BOX RULE (ship homes increment 7): does the box with min corner `origin` and `size` (a plot's
/// or a zone's, ship metres) hold the ship point `p`? Over its floor plan, x and z, edges included,
/// as before storeys, AND from [`MIN_LOCAL_Y_M`] under its floor up to its top, both included. A
/// figure over a plot but above its top is not on it: when plots stack (a cabin block or an
/// apartment over another home, the gate increment 7 opens), the point is on the plot whose box it
/// is in, never on every plot under it. Every point inside a 3 m box keeps the answer it had, and
/// so does every point inside a homestead plot, now 6 m tall. One rule for a build frame
/// (`BuildFrame::holds_point`) and the relay's plots (relay/handlers/ship_world.rs `plot_at`).
pub fn box_holds(origin: Vec3, size: Vec3, p: Vec3) -> bool {
    let hi = origin + size;
    p.x >= origin.x && p.x <= hi.x && p.z >= origin.z && p.z <= hi.z && p.y >= origin.y + MIN_LOCAL_Y_M && p.y <= hi.y
}

/// Which kind of place a frame is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FrameKind {
    /// A household's plot: its holder builds there.
    Plot,
    /// One of the ship's shared spaces: built only with the server's `can_edit_ship` rank.
    Zone,
}

/// The kind and the place id of a frame id (`"plot:r0-38-0"` is a plot `r0-38-0`), or None for anything
/// that is not a frame of the ship: a planet site (`site:`), an empty id after the prefix, or a
/// string with no known prefix. The relay refuses such a frame as `bad_frame` before looking it
/// up.
pub fn parse_frame_id(id: &str) -> Option<(FrameKind, &str)> {
    let (kind, place) = if let Some(rest) = id.strip_prefix(PLOT_PREFIX) {
        (FrameKind::Plot, rest)
    } else if let Some(rest) = id.strip_prefix(ZONE_PREFIX) {
        (FrameKind::Zone, rest)
    } else {
        return None;
    };
    (!place.is_empty()).then_some((kind, place))
}

/// The frame id of plot `plot_id`: `plot:r0-38-0`.
pub fn plot_frame_id(plot_id: &str) -> String {
    format!("{PLOT_PREFIX}{plot_id}")
}

/// The plot a frame's id names, whether it is aboard or not: `r0-38-0` of `plot:r0-38-0`. None for a shared space's.
pub fn plot_of_frame(frame: &str) -> Option<&str> {
    parse_frame_id(frame).and_then(|(kind, place)| (kind == FrameKind::Plot).then_some(place))
}

/// The frame id of the shared space `zone_id`: `zone:commons`.
pub fn zone_frame_id(zone_id: &str) -> String {
    format!("{ZONE_PREFIX}{zone_id}")
}

/// One place pieces are kept in: a plot or a shared space, its box in ship metres.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BuildFrame {
    /// `"plot:p3"` or `"zone:commons"`: a plot and a zone may share an id in the ship file, the
    /// prefix keeps them apart.
    pub id: String,
    pub kind: FrameKind,
    /// The box's min corner, ship metres (y is the deck).
    pub origin: Vec3,
    /// The box: width (x), height (y), depth (z), metres.
    pub size: Vec3,
}

impl From<&ShipZone> for BuildFrame {
    fn from(z: &ShipZone) -> Self {
        Self { id: zone_frame_id(&z.id), kind: FrameKind::Zone, origin: z.origin_vec(), size: Vec3::new(z.body.width, z.body.height, z.body.depth) }
    }
}

impl From<&Plot> for BuildFrame {
    fn from(p: &Plot) -> Self {
        Self { id: plot_frame_id(&p.id), kind: FrameKind::Plot, origin: Vec3::from(p.origin), size: Vec3::from(p.size) }
    }
}

/// The zones of `ship` that are a frame: every one but `home` and its pod (see the top of this file).
fn shared_zones(ship: &ShipStructure) -> impl Iterator<Item = &ShipZone> {
    ship.zones.iter().filter(|z| z.id != HOME_ZONE_ID && pod_plot(&z.id).is_none())
}

/// The one frame of `ship` that holds the ship point `p`, as [`BuildFrames::frame_at`] of its whole list finds it: for the game,
/// which asks once in a while and keeps no list.
pub fn frame_at(ship: &ShipStructure, p: Vec3) -> Option<BuildFrame> {
    let zone = shared_zones(ship).find(|z| box_holds(z.origin_vec(), Vec3::new(z.body.width, z.body.height, z.body.depth), p));
    zone.map(BuildFrame::from).or_else(|| ship.plots.iter().find(|q| box_holds(Vec3::from(q.origin), Vec3::from(q.size), p)).map(BuildFrame::from))
}

/// The frame `id` of `ship`, likewise.
pub fn frame_of(ship: &ShipStructure, id: &str) -> Option<BuildFrame> {
    match parse_frame_id(id)? {
        (FrameKind::Zone, place) => shared_zones(ship).find(|z| z.id == place).map(BuildFrame::from),
        (FrameKind::Plot, place) => ship.plots.iter().find(|p| p.id == place).map(BuildFrame::from),
    }
}

impl BuildFrame {
    /// The place's own id, without the prefix: `r0-38-0` for `plot:r0-38-0`.
    pub fn place_id(&self) -> &str {
        parse_frame_id(&self.id).map_or("", |(_, place)| place)
    }

    /// The plot's id when this frame is a plot (`r0-38-0`), else None.
    pub fn plot_id(&self) -> Option<&str> {
        (self.kind == FrameKind::Plot).then(|| self.place_id())
    }

    /// `ship` (a pose in ship metres) as measured from this frame's corner. Turn and size are
    /// the same in both.
    pub fn to_local(&self, ship: &Transform) -> Transform {
        Transform { position: ship.position - self.origin, rotation: ship.rotation, scale: ship.scale }
    }

    /// `local` (a pose measured from this frame's corner) in ship metres.
    pub fn to_ship(&self, local: &Transform) -> Transform {
        Transform { position: local.position + self.origin, rotation: local.rotation, scale: local.scale }
    }

    /// Does this frame hold the ship point `p`: over its floor plan (x and z, edges included) and
    /// between a metre under its floor and its top ([`box_holds`], ship homes increment 7)?
    pub fn holds_point(&self, p: Vec3) -> bool {
        box_holds(self.origin, self.size, p)
    }

    /// How far the ship point `p` is from this frame's floor, metres along the deck (x and z): 0
    /// over it. What the relay judges "in view" by (increment 4's 250 and 300 m,
    /// data/ship/shared_world.ron).
    pub fn floor_distance(&self, p: Vec3) -> f32 {
        let (lo, hi) = (self.origin, self.origin + self.size);
        let dx = (lo.x - p.x).max(p.x - hi.x).max(0.0);
        let dz = (lo.z - p.z).max(p.z - hi.z).max(0.0);
        (dx * dx + dz * dz).sqrt()
    }

    /// Does all of `local`'s turned footprint (`ecs::components::world_aabb`, x and z) lie on this
    /// frame's floor, give or take [`EDGE_SLACK_M`]? `local` is measured from the frame's corner,
    /// so the floor is 0 to `size`. Only x and z are looked at; a NaN in either, or in the turn,
    /// reads as outside.
    pub fn footprint_inside(&self, local: &Transform) -> bool {
        let (a, b) = world_aabb(local);
        let s = EDGE_SLACK_M + ROUNDING_M;
        a.x >= -s && a.z >= -s && b.x <= self.size.x + s && b.z <= self.size.z + s
    }

    /// Does `local`'s box stay within the sanity range of heights ([`MIN_LOCAL_Y_M`] to
    /// [`MAX_LOCAL_Y_M`] over the frame's floor)? Only the heights are looked at (the footprint
    /// is `footprint_inside`'s); a NaN in one reads as outside.
    pub fn height_inside(&self, local: &Transform) -> bool {
        let (a, b) = world_aabb(local);
        a.y >= MIN_LOCAL_Y_M && b.y <= MAX_LOCAL_Y_M
    }
}

/// Every frame of one ship, in a fixed order: the shared spaces in the ship file's order, then
/// the plots in theirs (the order `door_points` lists its places in).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct BuildFrames {
    pub frames: Vec<BuildFrame>,
    /// Which stand where, and each one's place in the list by its id.
    #[serde(skip)]
    near: Near,
    #[serde(skip)]
    by_id: HashMap<String, usize>,
    /// How far it is right round the ship's floor (`moves::floor_distance`).
    #[serde(skip)]
    round_m: Option<f32>,
}

impl BuildFrames {
    /// The frames of `ship`: every zone but `home` and its pod (see the top of this file), then every plot.
    /// The same list from the relay's ship file and from any game's assembled ship. Pure.
    pub fn of_ship(ship: &ShipStructure) -> BuildFrames {
        let frames: Vec<BuildFrame> = shared_zones(ship).map(BuildFrame::from).chain(ship.plots.iter().map(BuildFrame::from)).collect();
        let near = Near::of(frames.iter().map(|f| [f.origin.x, f.origin.z, f.origin.x + f.size.x, f.origin.z + f.size.z]));
        let mut by_id = HashMap::with_capacity(frames.len());
        for (i, f) in frames.iter().enumerate() {
            by_id.entry(f.id.clone()).or_insert(i);
        }
        BuildFrames { frames, near, by_id, round_m: ship.round_m() }
    }

    /// A frame's place in the list, by its id.
    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.by_id.get(id).copied()
    }

    /// A frame by id (`"plot:p3"`).
    pub fn get(&self, id: &str) -> Option<&BuildFrame> {
        self.index_of(id).map(|i| &self.frames[i])
    }

    /// The frames that may stand within `m` metres of the ship point `p`, across the floor, by their places in the list and in its
    /// order: each has still to be looked at.
    pub fn around(&self, p: Vec3, m: f32) -> Vec<usize> {
        let mut out: Vec<usize> = counted_both_ways(p, m, self.round_m).flat_map(|p| self.near.around([p.x - m, p.z - m, p.x + m, p.z + m])).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// `BuildFrame::floor_distance`, the shorter way round the ring.
    pub fn floor_distance(&self, frame: &BuildFrame, p: Vec3) -> f32 {
        counted_both_ways(p, f32::MAX, self.round_m).map(|p| frame.floor_distance(p)).fold(f32::MAX, f32::min)
    }

    /// The frame whose box holds the ship point `p` (a piece's position, which is the middle
    /// of its footprint at its base; [`box_holds`]), or None: a corridor, the gap between two
    /// plots, off the ship, over a frame's top. The
    /// ship file's validation refuses overlapping plots and zones, so at most one frame holds a
    /// point, unless two frames share an edge and `p` lies on it, when the first in the list
    /// does.
    pub fn frame_at(&self, p: Vec3) -> Option<&BuildFrame> {
        self.around(p, 0.0).into_iter().map(|i| &self.frames[i]).find(|f| f.holds_point(p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data_dir() -> std::path::PathBuf {
        std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// WHAT IS NEAR HALF WAY ROUND THE RING, where its numbers start again: with two plots 10 m off that line, one on each side of
    /// it, someone on the line is 10 m from both, and 60 m of looking finds both from either side's numbers.
    #[test]
    fn the_frames_across_the_line_half_way_round_are_near() {
        let mut ship = ShipStructure::load_ship_file(&data_dir()).unwrap();
        let round = ship.floor.expect("the shipped ship has a floor").round_m() as f32;
        ship.plots.truncate(2);
        ship.plots[0].origin.2 = round / 2.0 - 10.0 - ship.plots[0].size.2;
        ship.plots[1].origin = (ship.plots[0].origin.0, 0.0, 10.0 - round / 2.0);
        let (x, frames) = (ship.plots[0].origin.0 + 1.0, BuildFrames::of_ship(&ship));
        for z in [round / 2.0 - 0.1, 0.1 - round / 2.0] {
            let at = Vec3::new(x, 1.7, z);
            let near = frames.around(at, 60.0);
            for p in &ship.plots {
                let i = frames.index_of(&format!("plot:{}", p.id)).unwrap();
                assert!(near.contains(&i), "{} from {z}", p.id);
                let d = frames.floor_distance(&frames.frames[i], Vec3::new(p.origin.0 + 1.0, 1.7, z));
                assert!((d - 10.0).abs() < 0.2, "{} is {d:.1} m from {z}", p.id);
            }
        }
    }

    /// A FIGURE ABOVE A PLOT'S TOP IS NOT ON IT (ship homes increment 7): a frame holds a point
    /// over its floor plan only from a metre under its floor up to its top. Over r0-32-0, a 6 m
    /// homestead plot on the ring at the world's origin (21 x 34 m, 2026-12-18), a point at 6.5 m
    /// is on no frame, one at 5.9 m (a person jumping on a roof) and one at its floor are r0-32-0's;
    /// 1.5 m under a floor is on none. Every point inside the boxes keeps its answer. And every home's plot is whole metres
    /// both ways, so a home turned half round (half_turn.rs), whose own corner is the far one, stands on the same metre grid as
    /// the one laid from the plot's corner here.
    ///
    /// Seen red 2026-10-20 with the rule before storeys (across the floor only): "a point 6.5 m
    /// over p1 is on Some(\"plot:r0-32-0\")".
    #[test]
    fn a_figure_above_a_plots_top_is_not_on_it() {
        let frames = BuildFrames::of_ship(&ShipStructure::ship_for_relay(&data_dir()).unwrap());
        let at = |x: f32, y: f32, z: f32| frames.frame_at(Vec3::new(x, y, z)).map(|f| f.id.clone());
        assert_eq!(frames.get("plot:r0-32-0").unwrap().size.y, 6.0, "r0-32-0's box is 6 m tall");
        let v = at(10.0, 6.5, 17.0);
        assert_eq!(v, None, "a point 6.5 m over r0-32-0 is on {v:?}");
        assert_eq!(at(10.0, 5.9, 17.0).as_deref(), Some("plot:r0-32-0"), "jumping on a roof of r0-32-0");
        assert_eq!(at(10.0, 6.0, 17.0).as_deref(), Some("plot:r0-32-0"), "its top is its own");
        assert_eq!(at(10.0, 0.0, 17.0).as_deref(), Some("plot:r0-32-0"), "its floor");
        assert_eq!(at(10.0, -1.5, 17.0), None, "under its floor");
        // One question on its own answers as the list does.
        let ship = ShipStructure::ship_for_relay(&data_dir()).unwrap();
        for f in &frames.frames {
            assert!(f.kind != FrameKind::Plot || (f.size.x.fract() == 0.0 && f.size.z.fract() == 0.0), "{} is {} m", f.id, f.size);
            let mid = f.origin + f.size * 0.5;
            assert_eq!((frame_at(&ship, mid).as_ref(), frame_of(&ship, &f.id).as_ref()), (frames.frame_at(mid), frames.get(&f.id)), "{}", f.id);
        }
        assert_eq!((frame_of(&ship, "plot:nowhere"), frame_at(&ship, Vec3::new(1.0e7, 0.0, 0.0))), (None, None));
        assert!(box_holds(Vec3::ZERO, Vec3::new(21.0, 6.0, 34.0), Vec3::new(21.0, 6.0, 34.0)), "the box's far corner is inside it");
    }

}
