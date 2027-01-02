//! ShipStructure: MANY enclosed zones on one ship (increment A of
//! docs/design/ship-superstructure.md, v0.754).
//!
//! The insight (from the design doc): the proven HomeStructure primitive -- a fixed outer box +
//! freely drawn interior walls + per-structure materials + glass-or-steel roof + placed lights +
//! openings + spawn -- is the right primitive for EVERY pressurized space on the ship. What was
//! missing is PLURALITY: there could be exactly one. This module adds it. A ship is a list of
//! ZONES; each zone carries an id, a label, a purpose tag, a world origin offset, and the ENTIRE
//! existing `HomeStructure` body UNCHANGED as its payload. All zone-body coordinates stay
//! zone-LOCAL (metres from the zone box's min corner); the `origin` places the box in the world.
//!
//! Increment B (this file): GENERATED CORRIDORS. A `corridors: [...]` list beside `zones`;
//! each row names two zones and extrudes a straight, axis-aligned box tube between their facing
//! perimeter planes (floor slab + two side walls + a glass-or-shell lid), cuts a door-sized
//! aperture through each zone's perimeter shell where the tube meets it (mesh AND collision, so
//! the hallway is genuinely walkable, not decoration), and registers a walkable room bound per
//! corridor. The corridor OWNS its door mouths (`lat` + `door_width`/`door_height` on the row);
//! it deliberately does NOT reference authored doors. The first cut of increment B indexed each
//! zone's door list by ordinal, and the operator hit both failure modes: moving/adding/removing
//! ANY door silently retargeted every corridor (positional indices into a filtered,
//! order-dependent list), and the authored door wall sat coplanar with the generated perimeter
//! shell at the mouth (two walls where one belongs: z-fighting + a walk-through-wall seam).
//! Increment C (the Commons authoring) is pure data on top: a big glass-roofed zone + machines +
//! corridor rows -- no schema change needed here.
//!
//! Increment 1a of docs/design/ship-homes-and-logistics.md (2026-10-03): THE SHIP AND THE HOME
//! COME APART, in one frame (ship metres, y up, the world ship's floor lowest at data/ship/drums.ron's
//! `floor_at`):
//! - THE SHIP: the shared zones, the streets, the corridors between them, the `plots` homes go
//!   on and the `default_plot` offline play uses. Since the ship generator's goal 3 (2026-12-18)
//!   it is made by crates/humanity-ship/src/ring_plots.rs from the generated world ship and
//!   data/ship/shared_places.ron, never read from a file of its own (the seed ship's
//!   data/blueprints/ship_structure.ron was deleted on the operator's yes). No home is in it.
//! - `data/homes/<kind>.ron` (a HOME DESIGN): one home's body plus the point on its shell where
//!   a plot's corridor arrives. It carries no position.
//!
//! `ShipStructure::assemble` builds the runtime ship every other module already reads: the ship
//! file, plus the player's home as zone id `home` at their plot's origin, plus that plot's door
//! corridor. So `home` is a LOCAL ALIAS for the viewer's own home, and every caller that looks
//! the home up by that id (the machines' default zone, `PLAYER_HOME`, the editor) keeps working.
//! Saving splits it again (`save_assembled`): the home design is written in every play mode, the
//! ship never (it is generated), and the home's origin never, because it comes from the plot.
//! `validate` refuses overlapping plots, zones and corridor tubes.

use humanity_core::vertex::Vertex;
use humanity_core::words;
use crate::fibonacci::{floor_quad, wall_box, HomesteadMeshes, RoomInfo, TrimGroup};
use crate::home_structure::{HomeStructure, ShellCut, Zone};
use crate::zone_finder::{ZoneIndex, Zones};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The zone id the assembled home always carries: a local alias for "the viewer's own home".
pub const HOME_ZONE_ID: &str = "home";
/// The zone a household's rows name for the HOME POD under its home's plot (2026-12-18,
/// docs/design/home-grid.md section 3): a local alias, like `HOME_ZONE_ID`, for the pod under
/// your plot (`ShipStructure::pod`, zone `pod-<plot>`), so one household file
/// furnishes the pod of whichever plot its home stands on (`ShipStructure::zone_rects`).
pub const HOME_POD_ZONE_ID: &str = "home-pod";
/// The folder home designs live in, relative to the data dir (`homes/<kind>.ron`).
pub const HOME_DESIGNS_DIR: &str = "homes";
/// How far two boxes may poke into each other and still count as touching, not overlapping.
const OVERLAP_EPS: f32 = 1e-3;

fn default_purpose() -> String {
    "residence".to_string()
}

pub(crate) fn default_corridor_width() -> f32 {
    3.0
}

pub(crate) fn default_corridor_door_width() -> f32 {
    2.0
}

pub(crate) fn default_corridor_door_height() -> f32 {
    2.2
}

/// Corridor side-wall thickness (metres) -- matches the legacy interior-wall default (0.15 m).
pub const CORRIDOR_WALL_THICKNESS: f32 = 0.15;
/// Tiny vertical clearance so a tube's floor/lid never sit COPLANAR with a zone's floor/ceiling
/// where the tube overlaps the zone footprint (coplanar quads z-fight). 1 cm: imperceptible, and
/// collision is a 2D XZ push-out so it changes nothing gameplay-side.
pub(crate) const CORRIDOR_SURFACE_EPS: f32 = 0.01;
/// Minimum run length (metres): the clear gap between the two zone boxes must be at least this,
/// or the "corridor" is really a doorway between touching (or overlapping) boxes.
const CORRIDOR_MIN_RUN: f32 = 0.25;
/// The longest front walk whose sides can be open ground (`OpenGround`), metres: the verge between a
/// street and a plot is 1 m; a longer run crosses something that is not theirs.
const OPEN_GROUND_MAX_M: f32 = 2.0;
/// How far from half way round a ring a zone may end and still lie on the line where its numbers start again, metres: that line is a
/// plate's edge, and no plate is longer (`Floor::nearest_z`).
const LINE_REACH_M: f32 = 60.0;
/// Minimum corridor width (metres): narrower than this is not walkable (player radius 0.3).
const CORRIDOR_MIN_WIDTH: f32 = 0.5;
/// Minimum door-mouth height (metres): lower than this reads as a crawl vent, not a doorway.
const CORRIDOR_MIN_DOOR_HEIGHT: f32 = 1.0;

/// One generated corridor (ship-superstructure increment B, reworked): a straight, axis-aligned
/// tube between two zones. The corridor OWNS its door mouths instead of referencing authored
/// doors: `lat` places the tube centreline in WORLD coordinates on the axis across the run, and
/// `door_width`/`door_height` size the aperture it cuts through EACH zone's perimeter shell. The
/// run axis is not stored -- it derives from the clear gap between the two zone boxes, so dragging
/// a zone origin re-resolves honestly instead of desyncing. (The original schema indexed each
/// zone's door list by ordinal; the operator hit both consequences: any door edit silently
/// retargeted every corridor, and the authored door wall z-fought the generated shell at the
/// mouth.) v1 corridors are STRAIGHT: validation rejects zone pairs with no clear axis gap
/// (L-bends are a documented follow-up: two segments + an elbow).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShipCorridor {
    pub from_zone: String,
    pub to_zone: String,
    /// The tube centreline's lateral position in WORLD coordinates: world z for an X-run
    /// corridor, world x for a Z-run. Validation requires the whole door mouth
    /// (`lat` +/- `door_width`/2) to land inside BOTH zones' spans on that axis.
    pub lat: f32,
    /// Tube width in metres (outer, across the run). Side walls sit AT the edges, so the clear
    /// interior is width minus one wall thickness.
    #[serde(default = "default_corridor_width")]
    pub width: f32,
    /// Width of the door mouth this corridor cuts through each zone's perimeter shell.
    #[serde(default = "default_corridor_door_width")]
    pub door_width: f32,
    /// Height of the door mouth (clamped to the tube height at resolve time).
    #[serde(default = "default_corridor_door_height")]
    pub door_height: f32,
    /// Glass lid (rides the transparent always-visible ceiling pass, exactly like a glass zone
    /// roof); false = an opaque lid in the show-roof-gated opaque pass, like a steel zone roof.
    #[serde(default)]
    pub glass_top: bool,
}

/// The world axis a v1 corridor runs along (straight + axis-aligned; the design doc's L-bends are
/// a follow-up).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorridorAxis {
    X,
    Z,
}

impl CorridorAxis {
    fn name(self) -> &'static str {
        match self {
            CorridorAxis::X => "X",
            CorridorAxis::Z => "Z",
        }
    }
}

/// A corridor RESOLVED to world geometry: where the tube actually is. Everything generation and
/// collision need, computed once by `ShipStructure::corridor_geometry` (which doubles as the
/// validator -- an Err is the honest reason this corridor cannot exist).
#[derive(Debug, Clone, PartialEq)]
pub struct CorridorGeom {
    pub axis: CorridorAxis,
    /// World span along the run axis (start < end): the two zones' FACING perimeter planes.
    pub start: f32,
    pub end: f32,
    /// World lateral centreline (z when axis = X; x when axis = Z): the row's own `lat`,
    /// validated to keep the whole door mouth inside both zones' spans on that axis.
    pub lat: f32,
    /// World floor (deck) height: the zones' shared origin y (v1 corridors are level).
    pub floor_y: f32,
    /// Interior tube height: the SHORTER end's ground storey (a zone's first storey, a plot's box
    /// height), so the lid never rises above either roofline or past a ground floor's ceiling, and
    /// the door mouth (clamped to this) always fits.
    pub height: f32,
    pub width: f32,
    pub glass_top: bool,
    /// The two mouth centres at floor level, one on each zone's facing perimeter plane -- the
    /// tube's endpoints.
    pub end_from: Vec3,
    pub end_to: Vec3,
    pub from_zone_idx: usize,
    pub to_zone_idx: usize,
    /// The from/to door apertures' (width, height) -- what the shell cuts open. Both mouths are
    /// the corridor's own door size now (kept as a pair so consumers stay shape-stable).
    pub door_from: (f32, f32),
    pub door_to: (f32, f32),
    /// The open ground it crosses, where both its ends stand on open edges; None: a tube.
    pub ground: Option<OpenGround>,
}

/// OPEN GROUND (2026-12-22, home-grid.md question 14): a front walk between two edges that are both
/// open there (`OpenSpan`, nothing on the line a step cannot clear) crosses a verge and not a wall,
/// so the walk is a path on the ground, with no sides, no lid and no doors of its own, and the whole
/// stretch the two edges share is walked over: from the street onto the garden anywhere along it.
/// It is floor and air as a tube is (`CorridorGeom::sides`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OpenGround {
    /// The stretch across the run, world metres: z for an X run, x for a Z run.
    pub lo: f32,
    pub hi: f32,
    /// Whether the walk is stopped at (`lo`, `hi`): not where another zone lies open there too (the
    /// verge's end on Main Street), which the stretch goes on to, a verge at most (`ShipStructure::open_past`).
    pub held: [bool; 2],
}

impl CorridorGeom {
    /// What its floor covers, world metres: its low and high corner (x, z).
    pub fn footprint(&self) -> ((f32, f32), (f32, f32)) {
        let hw = self.width * 0.5;
        match self.axis {
            CorridorAxis::X => ((self.start, self.lat - hw), (self.end, self.lat + hw)),
            CorridorAxis::Z => ((self.lat - hw, self.start), (self.lat + hw, self.end)),
        }
    }

    /// How far it reaches across its run, world metres (low, high): its tube's sides, or all of the
    /// open ground it crosses.
    pub fn sides(&self) -> (f32, f32) {
        self.ground.map_or((self.lat - self.width * 0.5, self.lat + self.width * 0.5), |g| (g.lo, g.hi))
    }
}

/// The stretches of `body`'s edge `ei` (`ShellCut`'s edges) a person can step across, the body
/// standing at `org`: world metres along the edge, low to high, those that touch as one. (`tram.rs` opens a
/// platform's by them.) An open
/// span whose line is marked by more than a step (a fence, a front wall: `OpenSpan::height`) is not
/// one of them.
pub(crate) fn open_stretches(body: &HomeStructure, org: (f32, f32, f32), ei: usize) -> Vec<(f32, f32)> {
    let (bw, bd) = (body.width, body.depth);
    let mut out: Vec<(f32, f32)> = body
        .open_shell
        .iter()
        .filter(|s| s.height <= crate::wall_collision::STEP_UP_M)
        .filter_map(|s| s.on_edge(bw, bd))
        .filter(|e| e.0 == ei)
        .map(|(_, from, to)| match ei {
            0 => (org.0 + from, org.0 + to),
            1 => (org.2 + from, org.2 + to),
            2 => (org.0 + bw - to, org.0 + bw - from),
            _ => (org.2 + bd - to, org.2 + bd - from),
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.dedup_by(|b, a| {
        let touches = b.0 <= a.1 + 1e-3;
        if touches {
            a.1 = a.1.max(b.1);
        }
        touches
    });
    out
}

/// Where a person steps across from one body to another beside it on the same deck (`OpenSpan`), each standing at its corner: what
/// both are open over of the face they share, as a cut in the one's edge and in the other's, from the one's own floor to the lower
/// roof. Nothing where they do not touch.
pub(crate) fn steps_across((a, o): (&HomeStructure, (f32, f32, f32)), (b, oo): (&HomeStructure, (f32, f32, f32))) -> Vec<(ShellCut, ShellCut)> {
    const E: f32 = 1e-3;
    let (w, d, ow, od) = (a.width, a.depth, b.width, b.depth);
    // Most bodies are nowhere near each other, whatever plane their edges lie in.
    if (oo.1 - o.1).abs() > crate::wall_collision::STEP_UP_M + E || oo.0 > o.0 + w + E || oo.0 + ow < o.0 - E || oo.2 > o.2 + d + E || oo.2 + od < o.2 - E {
        return Vec::new();
    }
    // This one's edge and the other's facing edge, when they lie in one plane.
    let facing = [
        (0usize, 2usize, (o.2 - (oo.2 + od)).abs() < E),
        (2, 0, (o.2 + d - oo.2).abs() < E),
        (1, 3, (o.0 + w - oo.0).abs() < E),
        (3, 1, (o.0 - (oo.0 + ow)).abs() < E),
    ];
    let roof = (o.1 + a.height).min(oo.1 + b.height);
    let mut out = Vec::new();
    for (ei, ej, _) in facing.into_iter().filter(|f| f.2) {
        let theirs = open_stretches(b, oo, ej);
        for (a0, a1) in open_stretches(a, o, ei) {
            for &(b0, b1) in &theirs {
                let (lo, hi) = (a0.max(b0), a1.min(b1));
                if hi - lo > E {
                    let cut = |edge, size, org: (f32, f32, f32)| ShellCut { edge, at: along_edge(edge, size, org, lo, hi), width: hi - lo, base: 0.0, height: roof - org.1 };
                    out.push((cut(ei, (w, d), o), cut(ej, (ow, od), oo)));
                }
            }
        }
    }
    out
}

/// Where the world stretch `lo`..`hi` starts along edge `ei` of a `w` x `d` body at `org`, in the
/// edge's own winding (`ShellCut::at`).
fn along_edge(ei: usize, (w, d): (f32, f32), org: (f32, f32, f32), lo: f32, hi: f32) -> f32 {
    match ei {
        0 => lo - org.0,
        1 => lo - org.2,
        2 => org.0 + w - hi,
        _ => org.2 + d - hi,
    }
}

/// One corridor DOOR MOUTH resolved to world space (corridor door panels, v0.795): a perimeter
/// plane the tube pierces, where a pair of sliding door panels lives. Every valid corridor has two
/// end mouths (one on each zone's facing shell); an INTERVENING zone whose perimeter crosses the
/// run contributes a mouth per crossing plane -- the SAME planes `shell_cuts_for_zone` opens
/// apertures through. The two must stay in lockstep: a mouth without a cut puts a door panel
/// inside solid wall, a cut without a mouth leaves an aperture permanently doorless.
#[derive(Debug, Clone, PartialEq)]
pub struct CorridorMouth {
    pub axis: CorridorAxis,
    /// World coordinate of the mouth plane ALONG the run axis (x for an X-run, z for a Z-run).
    pub plane: f32,
    /// World centre of the aperture ACROSS the run (z for an X-run, x for a Z-run): the row's lat.
    pub lat: f32,
    /// World deck height -- the door panels' sill (v1 corridors are level, so both end zones and
    /// the tube share this y).
    pub floor_y: f32,
    /// Aperture (width, height) at this plane -- the corridor's own door mouth, with the height
    /// re-clamped to an intervening zone's box height exactly like its shell cut is.
    pub door: (f32, f32),
}

/// One pressurized zone of the ship: a labelled, purpose-tagged, world-placed `HomeStructure` box.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShipZone {
    /// Stable id ("home", "commons", "bay", ...). Unique across the ship; machines reference it.
    pub id: String,
    /// Human label shown in the editor ("Player Home", "The Commons").
    #[serde(default)]
    pub label: String,
    /// Purpose tag the GUI + sims read: residence | commons | bay | agriculture | corridor.
    #[serde(default = "default_purpose")]
    pub purpose: String,
    /// World offset of the zone box's MIN corner (x, y, z); y is the deck height. Zone-body
    /// coordinates are local to this corner.
    #[serde(default)]
    pub origin: (f32, f32, f32),
    /// The entire existing home model, unchanged: box dims, interior walls, openings, materials,
    /// roof, lights, spawn, structures, road/rail graphs, intra-zone volumes.
    pub body: HomeStructure,
}

/// The purpose of a PASSAGE (2026-11-13, Row Street's alleys): a zone that is a way through and no
/// place of its own. The characters' map names no such place (quests `ShipPlaces`), and since
/// 2026-11-14 the explore quest asks nobody to visit one (src/relay/handlers/ship_world.rs).
pub const PASSAGE_PURPOSE: &str = "corridor";

impl ShipZone {
    /// This zone's origin as a Vec3 (the world position of its box min corner).
    pub fn origin_vec(&self) -> Vec3 {
        Vec3::new(self.origin.0, self.origin.1, self.origin.2)
    }

    /// True for a passage (`PASSAGE_PURPOSE`): a way through, not a place.
    pub fn is_passage(&self) -> bool {
        self.purpose == PASSAGE_PURPOSE
    }

    /// True for a home pod under a plot (`ring_plots::pod_zone_id`, 2026-12-18): a part of the home
    /// on that plot, the household's and no shared place, so the relay's shared world and the
    /// way-finding's places leave it out as they leave out the homes.
    pub fn is_home_pod(&self) -> bool {
        crate::ring_plots::pod_plot(&self.id).is_some()
    }
}

/// The door of a plot: the shared zone its corridor runs to, and that corridor's own lat and
/// mouth (the same fields a `ShipCorridor` row carries; the plot's home is the other end).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlotDoor {
    /// The shared zone (a street, the Commons) the plot's corridor runs to.
    pub zone: String,
    /// The corridor's centreline in SHIP metres across the run (z for an X run, x for a Z run).
    /// It must meet the home design's door point (`HomeDesign::door_lat`), which assembly checks.
    pub lat: f32,
    #[serde(default = "default_corridor_width")]
    pub width: f32,
    #[serde(default = "default_corridor_door_width")]
    pub door_width: f32,
    #[serde(default = "default_corridor_door_height")]
    pub door_height: f32,
    #[serde(default)]
    pub glass_top: bool,
}

impl PlotDoor {
    /// The corridor row this door makes when the plot's home is the zone `from_zone`.
    pub fn corridor_from(&self, from_zone: &str) -> ShipCorridor {
        ShipCorridor {
            from_zone: from_zone.to_string(),
            to_zone: self.zone.clone(),
            lat: self.lat,
            width: self.width,
            door_width: self.door_width,
            door_height: self.door_height,
            glass_top: self.glass_top,
        }
    }
}

/// A PLOT (docs/design/ship-homes-and-logistics.md section 2.3): where one household's home
/// goes on the ship. Geometry lives here in data, never in the database; a relay only records
/// who holds which plot (increment 1b).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Plot {
    /// Stable id ("p1"), never a list index.
    pub id: String,
    /// The block plot this one sits inside (Cabins and Apartments, later); None for a Homestead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Which home designs fit: the design file `data/homes/<kind>.ron`.
    pub kind: String,
    /// The plot box's min corner in ship metres (y = deck height).
    pub origin: (f32, f32, f32),
    /// The plot box: (width X, height Y, depth Z) metres. The home's body must fit inside it.
    pub size: (f32, f32, f32),
    /// Where the plot's corridor goes.
    pub door: PlotDoor,
    /// Which neighbourhood it belongs to (none are defined yet; empty).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub neighbourhood: String,
    /// Whether what stands here is turned half round (half_turn.rs), so that its front is on its street or its avenue.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub turned: bool,
}

impl Plot {
    /// The plot box (min, max) in ship metres.
    pub fn aabb(&self) -> (Vec3, Vec3) {
        let o = Vec3::new(self.origin.0, self.origin.1, self.origin.2);
        (o, o + Vec3::new(self.size.0, self.size.1, self.size.2))
    }

    fn end_box(&self) -> EndBox {
        EndBox {
            origin: Vec3::new(self.origin.0, self.origin.1, self.origin.2),
            w: self.size.0,
            d: self.size.2,
            h: self.size.1,
            deck_h: self.size.1,
        }
    }
}

/// Where a home's vehicles park (docs/design/home-grid.md section 12.10; BUG-578): a rectangle
/// beside the home, in home-local metres like the rest of the design, so it stands beside the home
/// wherever the home stands (a plot, or put away). The shipped homestead's is the near half of its
/// street, the 5 m path its garden's gate opens onto, until the underside's lanes can be walked and
/// its hangar berth reached (section 15, rung 2: the pod's roller door is locked until then, so a car
/// there could not be driven out, and the open grass is fenced, the hens' forage). Vehicles stand in
/// a row along the rectangle's longer side, from `from` toward `to`, nose to tail with `gap` between,
/// centred across it and facing along the row (`spots`). Whatever stands on it is the home's: it goes
/// with the home when the home moves (engine/home_plot.rs `carry_berth_vehicles`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HomeBerth {
    /// The corner the row starts at, (x, z) home-local metres.
    pub from: (f32, f32),
    /// The opposite corner, the end the row runs toward.
    pub to: (f32, f32),
    /// The space between two vehicles parked one behind the other, metres.
    pub gap: f32,
}

impl HomeBerth {
    /// The rectangle, ((min x, min z), (max x, max z)) home-local metres.
    pub fn rect(&self) -> ((f32, f32), (f32, f32)) {
        (
            (self.from.0.min(self.to.0), self.from.1.min(self.to.1)),
            (self.from.0.max(self.to.0), self.from.1.max(self.to.1)),
        )
    }

    /// True when the row runs along x (the rectangle is longer along x than round z).
    fn along_x(&self) -> bool {
        (self.to.0 - self.from.0).abs() >= (self.to.1 - self.from.1).abs()
    }

    /// How long the row may be, metres: the rectangle's longer side.
    pub fn length(&self) -> f32 {
        let ((x0, z0), (x1, z1)) = self.rect();
        (x1 - x0).max(z1 - z0)
    }

    /// Room on the row for vehicles of these sizes, (length, width) metres each: true when they
    /// fit nose to tail with the gaps between, and each is no wider than the berth. Pure.
    pub fn holds(&self, sizes: &[(f32, f32)]) -> bool {
        let ((x0, z0), (x1, z1)) = self.rect();
        let across = (x1 - x0).min(z1 - z0);
        let row: f32 = sizes.iter().map(|s| s.0).sum::<f32>() + self.gap * sizes.len().saturating_sub(1) as f32;
        row <= self.length() + 1e-3 && sizes.iter().all(|s| s.1 <= across + 1e-3)
    }

    /// Where vehicles of these sizes, (length, width) metres each, stand in order: each centre's
    /// (x, z), home-local, and its yaw (radians about +Y; a vehicle's own forward is +X,
    /// crates/humanity-systems/src/vehicles), facing along the row. A row longer than the berth
    /// carries on past `to` along the same line (`holds` says whether it fits). Pure.
    pub fn spots(&self, sizes: &[(f32, f32)]) -> Vec<(f32, f32, f32)> {
        let along_x = self.along_x();
        let (start, end) = if along_x { (self.from.0, self.to.0) } else { (self.from.1, self.to.1) };
        let sign = if end >= start { 1.0 } else { -1.0 };
        let across = if along_x { (self.from.1 + self.to.1) / 2.0 } else { (self.from.0 + self.to.0) / 2.0 };
        // +X turned by yaw about +Y points to (cos, 0, -sin): yaw 0 faces +x, -90 degrees +z.
        let yaw = match (along_x, sign > 0.0) {
            (true, true) => 0.0,
            (true, false) => std::f32::consts::PI,
            (false, true) => -std::f32::consts::FRAC_PI_2,
            (false, false) => std::f32::consts::FRAC_PI_2,
        };
        let mut at = 0.0;
        sizes
            .iter()
            .map(|&(length, _)| {
                let centre = start + sign * (at + length / 2.0);
                at += length + self.gap;
                if along_x { (centre, across, yaw) } else { (across, centre, yaw) }
            })
            .collect()
    }
}

/// A HOME DESIGN file (`data/homes/<kind>.ron`): one home's body, and the point on its shell
/// where a plot's door corridor arrives. No position: assembly puts it at a plot's origin.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeDesign {
    /// Which plots it fits (a plot's `kind`); also its file name.
    pub kind: String,
    /// The door point (x, z) in home-local metres, on the shell (an east/west wall for a door
    /// an X-run corridor meets, a north/south wall for a Z run).
    pub door: (f32, f32),
    /// The TRUNK (x, z) in home-local metres (minimum-home rung 1, 2026-12-12; the trunk's lines
    /// are docs/design/minimum-home.md section 12): the riser where every line from the ship
    /// enters the home. The home's machine offsets are measured from it
    /// (`machines::ZoneRect::frame`), so the home is laid out around the one point its power,
    /// water, coolant and data come from. (0, 0), the box's min corner, when a design gives none:
    /// a home saved before the trunk, whose machines were measured from the corner.
    #[serde(default)]
    pub trunk: (f32, f32),
    /// Where the home's vehicles park (`HomeBerth`, BUG-578); None for a design with none (a park,
    /// the Commons, a test home), whose vehicles stand wherever they were left.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub berth: Option<HomeBerth>,
    /// Where a household's pieces stand in this house when their usual place is taken
    /// (`house_move`): the tower's bed, upstairs. Empty, and left out of the file, for most.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spots: Vec<crate::house_move::HouseSpot>,
    /// The home itself, in home-local metres. Its `spawn` is where the player arrives.
    pub body: HomeStructure,
}

impl HomeDesign {
    /// Where this design's machine offsets are measured from, in home-local metres: its trunk on
    /// the floor (`machines::ZoneRect::frame` for its zone).
    pub fn machine_frame(&self) -> (f32, f32, f32) {
        (self.trunk.0, 0.0, self.trunk.1)
    }

    /// The corridor lat (ship metres) a plot at `origin` needs to meet this design's door, or
    /// why the door point is not on the shell.
    pub fn door_lat(&self, origin: (f32, f32, f32)) -> Result<f32, String> {
        let (x, z) = self.door;
        let (w, d) = (self.body.width, self.body.depth);
        let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
        if near(x, 0.0) || near(x, w) {
            Ok(origin.2 + z) // an east or west wall: the corridor runs along X, lat is a z
        } else if near(z, 0.0) || near(z, d) {
            Ok(origin.0 + x) // a north or south wall: the corridor runs along Z, lat is an x
        } else {
            Err(format!(
                "the {} design's door point ({x}, {z}) is not on its {w} x {d} m shell",
                self.kind
            ))
        }
    }

    /// Load `data/homes/<kind>.ron`: disk first, else the copy built into the exe (a fresh
    /// install or a throwaway relay). A file that does not parse is moved aside, never
    /// overwritten, exactly like the ship file.
    pub fn load(data_dir: &Path, kind: &str) -> Result<HomeDesign, String> {
        if kind.is_empty() || !kind.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            return Err(format!("'{kind}' is not a home kind (letters, digits, - and _ only)"));
        }
        let rel = format!("{HOME_DESIGNS_DIR}/{kind}.ron");
        let path = data_dir.join(&rel);
        let (text, on_disk) = match std::fs::read_to_string(&path) {
            Ok(t) => (t, true),
            Err(e) => match humanity_core::embedded_data::get_embedded(&rel) {
                Some(t) => {
                    humanity_core::embedded_data::note_builtin_copy(&rel, format_args!("{} could not be read ({e})", path.display()));
                    (t.to_string(), false)
                }
                None => return Err(format!("no home design {} on disk or built in", path.display())),
            },
        };
        let design = match ron::from_str::<HomeDesign>(&text) {
            Ok(d) => d,
            Err(e) => {
                if on_disk {
                    quarantine(&path, &format!("failed to parse: {e}"));
                }
                return Err(format!("{} failed to parse: {e}", path.display()));
            }
        };
        design.of_kind(kind).map_err(|why| format!("{} {why}", path.display()))
    }

    /// A home design's text as `load` reads it, without touching the disk: Err says why it cannot
    /// be used (it does not parse, with the line and column, or it names another kind). The live
    /// rebuild (src/engine/home_reload.rs) reads a save through this, so a file caught half-written
    /// is refused with its words and never moved aside.
    pub fn parse(text: &str, kind: &str) -> Result<HomeDesign, String> {
        ron::from_str::<HomeDesign>(text).map_err(|e| format!("failed to parse: {e}"))?.of_kind(kind)
    }

    /// This design, when it is of `kind`; else why not.
    fn of_kind(self, kind: &str) -> Result<HomeDesign, String> {
        if self.kind == kind {
            Ok(self)
        } else {
            Err(format!("says kind '{}', not '{kind}'", self.kind))
        }
    }

    /// The SHIPPED design `id`, a kind's default when it is the kind: the copy built into the exe,
    /// never the file on disk, which is this player's own home and may be edited. What a NEIGHBOUR's
    /// plot is drawn as (increment 2, crates/humanity-ship/src/neighbours.rs), the one of its kind's
    /// designs its recipe deals it (`home_variety::DESIGN_CHOICE`), until homes are shared. None when
    /// no such design is built in.
    pub fn built_in(id: &str) -> Option<HomeDesign> {
        Self::built_in_ref(id).cloned()
    }

    /// Whether `id` can name a design of `kind`: the kind itself, or it and a word more
    /// ("homestead_tower" is a homestead).
    fn names_kind(id: &str, kind: &str) -> bool {
        id.strip_prefix(kind).is_some_and(|rest| rest.is_empty() || rest.starts_with('_'))
    }

    /// The ids of every shipped design of `kind`, its default first.
    pub fn built_in_of(kind: &str) -> impl Iterator<Item = &'static str> + '_ {
        let files = humanity_core::embedded_data::SHIPPED_HOMES;
        let made = Self::parsed().keys().copied().filter(move |id| files.iter().all(|(f, _)| f != id));
        files.iter().map(|(id, _)| *id).chain(made).filter(move |id| Self::built_in_ref(id).is_some_and(|d| d.kind == kind))
    }

    /// The kind, and the id, of the design `kind` open on its street (`by_its_street`).
    pub fn street_kind(kind: &str) -> String {
        format!("{kind}_street")
    }

    /// What the grid shares, for a cell with no avenue beside it (`ring_plots::shared_cell_faces`): this design with its open
    /// front shut by the low wall its street's side had, and that side open, its way in across the middle of it. None for
    /// a design whose way in is not at its front (its z = depth wall): a home's is on its street already.
    pub fn by_its_street(&self) -> Option<HomeDesign> {
        let depth = self.body.depth;
        if (self.door.1 - depth).abs() > 1e-3 {
            return None;
        }
        let mut d = self.clone();
        d.kind = Self::street_kind(&self.kind);
        d.door = (0.0, depth / 2.0);
        let edges = &self.body.open_shell;
        let front = edges.iter().find(|s| s.a.1 == depth && s.b.1 == depth)?;
        let side = edges.iter().find(|s| s.a.0 == 0.0 && s.b.0 == 0.0)?;
        for s in &mut d.body.open_shell {
            let as_was = if s.a.1 == depth && s.b.1 == depth {
                side
            } else if s.a.0 == 0.0 && s.b.0 == 0.0 {
                front
            } else {
                continue;
            };
            *s = crate::home_structure::OpenSpan { a: s.a, b: s.b, ..as_was.clone() };
        }
        Some(d)
    }

    /// `built_in` without the copy: every shipped design is parsed ONCE per process, the first
    /// time any is asked for, and kept (the embedded text never changes while the game runs).
    /// Increment 2 review, finding 6: the neighbours parsed about 1650 lines of RON twice on every
    /// home rebuild, every frame of an editor drag. A design that does not parse, or whose id names
    /// another kind (`names_kind`), is left out (None), as before.
    pub fn built_in_ref(id: &str) -> Option<&'static HomeDesign> {
        Self::parsed().get(id)
    }

    /// Every shipped design (`built_in_ref`) and its id.
    pub fn shipped() -> impl Iterator<Item = (&'static str, &'static HomeDesign)> {
        Self::parsed().iter().map(|(id, d)| (*id, d))
    }

    fn parsed() -> &'static std::collections::HashMap<&'static str, HomeDesign> {
        static PARSED: std::sync::OnceLock<std::collections::HashMap<&'static str, HomeDesign>> = std::sync::OnceLock::new();
        PARSED.get_or_init(|| {
            let mut all: std::collections::HashMap<&'static str, HomeDesign> = humanity_core::embedded_data::SHIPPED_HOMES
                .iter()
                .filter_map(|(k, text)| ron::from_str::<HomeDesign>(text).ok().filter(|d| Self::names_kind(k, &d.kind)).map(|d| (*k, d)))
                .collect();
            // And what the grid shares, open on its street. A handful of names, kept as long as the process.
            let made: Vec<HomeDesign> = all.values().filter_map(HomeDesign::by_its_street).collect();
            all.extend(made.into_iter().map(|d| (&*d.kind.clone().leak(), d)));
            all
        })
    }

    /// Write back to RON, keeping an existing file's leading comment header (the same
    /// discipline as `ShipStructure::save`). Creates `data/homes/` when it is missing.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let config = ron::ser::PrettyConfig::default().struct_names(false);
        let body = ron::ser::to_string_pretty(self, config).map_err(|e| e.to_string())?;
        let header = preserved_header(path).unwrap_or_else(|| {
            "// HumanityOS home design: one home's body (home-local metres) plus the point on its\n\
             // shell where a plot's door corridor arrives. The loader places it at the player's\n\
             // plot (data/blueprints/ship_structure.ron). docs/design/ship-homes-and-logistics.md.\n\n"
                .to_string()
        });
        std::fs::write(path, format!("{header}{body}")).map_err(|e| e.to_string())
    }
}

/// Which plot and design the `home` zone was assembled from. Never saved: it is rebuilt on
/// every load, and it is what `save_assembled` uses to split the ship back into its two files.
#[derive(Debug, Clone, PartialEq)]
pub struct HomeAssembly {
    /// The plot the home stands on; empty while the home is put away (`away`).
    pub plot: String,
    /// Where in the ship's list that plot is, to look there first (`ShipStructure::home_plot`): it is asked many times a
    /// frame, of a list 16,600 long with every home of the ring open.
    pub plot_at: usize,
    pub kind: String,
    /// The home is turned half round (half_turn.rs): its plot is in an odd row, or was when it was put
    /// away. Its zone's body and the points below are as it STANDS, turned; `home_design` turns them back.
    pub turned: bool,
    pub door: (f32, f32),
    /// The design's trunk (`HomeDesign::trunk`), home-local: the home zone's machine frame.
    pub trunk: (f32, f32),
    /// The home is PUT AWAY (increment 2, `put_home_away`): its player is a guest on this ship,
    /// with no plot, so their home is on no plot of it. The home zone then stands at
    /// `HOME_AWAY_ORIGIN`, off the ship's plan, and nothing of it is drawn, walked into, lit or
    /// wrapped by the hull; every plot is drawn as a neighbour's.
    pub away: bool,
    /// The design's berth (`HomeDesign::berth`), home-local: where its vehicles park, beside the home
    /// wherever it stands.
    pub berth: Option<HomeBerth>,
    /// The design's `HomeDesign::spots`.
    pub spots: Vec<crate::house_move::HouseSpot>,
}

/// Where a guest's home is kept while it is put away (`ShipStructure::put_home_away`), ship
/// metres: 275 m past the ring's glass end and 200 m below its deck, a footprint nothing of the
/// ship shares (the carry that moves what a home holds tests x and z only, home_plot.rs
/// `over_plot`), and out of every view from aboard. The home and what it holds (its machines,
/// animals, plants, built pieces and parked vehicles) are moved there with the same carry a
/// relay's welcome uses to move a home between plots, so nothing of it is lost or reset, and
/// they come back the same way. It stood at x -1000 until 2026-12-23, when the homes and streets came to
/// fill the ring from x -1191 to 1480 and one of them, Street 3, shared its footprint. 1.5 km from the origin, inside the 2 km where f32 still
/// resolves a tenth of a millimetre (section 2.2 of the design).
pub const HOME_AWAY_ORIGIN: (f32, f32, f32) = (-1500.0, -200.0, 0.0);

/// A box a corridor can end at: a zone, or a plot standing in for the home it will hold.
#[derive(Debug, Clone, Copy)]
struct EndBox {
    origin: Vec3,
    w: f32,
    d: f32,
    h: f32,
    /// How tall a corridor arriving here may be: the box's GROUND storey (ship homes increment 7).
    /// A corridor meets a zone at its deck, so a two-storey homestead (6.0 m) still caps its
    /// corridor at its ground floor's 3.0 m, not at its roof. A plot, which does not know the
    /// storeys of the home it will hold, offers its whole box height.
    deck_h: f32,
}

impl EndBox {
    fn of_zone(z: &ShipZone) -> EndBox {
        EndBox::of_body(z.origin_vec(), &z.body)
    }

    /// The box a home or zone body makes standing at `origin`, its corridors capped at its ground
    /// storey (`deck_h`).
    fn of_body(origin: Vec3, body: &HomeStructure) -> EndBox {
        let deck_h = body.storeys().first().map_or(body.height, |s| s.top);
        EndBox { origin, w: body.width, d: body.depth, h: body.height, deck_h }
    }

    fn aabb(&self) -> (Vec3, Vec3) {
        (self.origin, self.origin + Vec3::new(self.w, self.h, self.d))
    }
}

/// True when two boxes share volume (touching faces do not count).
fn boxes_overlap(a: &(Vec3, Vec3), b: &(Vec3, Vec3)) -> bool {
    (0..3).all(|k| a.0[k] < b.1[k] - OVERLAP_EPS && b.0[k] < a.1[k] - OVERLAP_EPS)
}

/// True when `inner` lies inside `outer` (faces may coincide).
fn box_contains(outer: &(Vec3, Vec3), inner: &(Vec3, Vec3)) -> bool {
    (0..3).all(|k| inner.0[k] >= outer.0[k] - OVERLAP_EPS && inner.1[k] <= outer.1[k] + OVERLAP_EPS)
}

/// The box a resolved corridor tube fills (floor to lid, wall to wall, mouth to mouth).
fn tube_aabb(g: &CorridorGeom) -> (Vec3, Vec3) {
    let hw = g.width * 0.5;
    match g.axis {
        CorridorAxis::X => (
            Vec3::new(g.start, g.floor_y, g.lat - hw),
            Vec3::new(g.end, g.floor_y + g.height, g.lat + hw),
        ),
        CorridorAxis::Z => (
            Vec3::new(g.lat - hw, g.floor_y, g.start),
            Vec3::new(g.lat + hw, g.floor_y + g.height, g.end),
        ),
    }
}

/// The leading comment block of an existing file, to keep across an editor save (the v0.526
/// lesson: a save must never strip the authored design notes).
fn preserved_header(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok().and_then(|existing| {
        let header: String = existing
            .lines()
            .take_while(|l| l.trim_start().starts_with("//") || l.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        if header.contains("//") {
            Some(format!("{}\n\n", header.trim_end()))
        } else {
            None
        }
    })
}

/// Move an unloadable file aside (`<name>.invalid-<unix>.ron`) so the fallback can never
/// overwrite the player's data, and the file stays on disk for hand recovery. Best-effort: a
/// failed rename leaves the file in place (still safe: saves only write what actually loaded).
///
/// NEVER INSIDE A GIT CHECKOUT (BUG-615, 2026-12-20): a test run renamed the repository's own
/// data/homes/homestead.ron while it was mid-edit, since many tests load the home design straight
/// from the checkout's data/. A checkout keeps every version of its files, and tests, other
/// sessions and the operator's dev runs read them meanwhile, so there the file stays where it is,
/// and the log says so. Nothing is saved over it: a design that did not load assembles no home, and
/// `save_assembled` refuses a file that does not load. A player's install folder is no checkout: it
/// quarantines as before.
fn quarantine(path: &Path, why: &str) {
    if let Some(root) = checkout_holding(path) {
        log::error!(
            "{} {why}; LEFT IN PLACE: it is in the git checkout {}, whose files tests and other sessions read (nothing of it is used until it loads, and no Save writes over it)",
            path.display(),
            root.display()
        );
        return;
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let dest = path.with_extension(format!("invalid-{stamp}.ron"));
    match std::fs::rename(path, &dest) {
        Ok(()) => log::error!(
            "{} {why}; QUARANTINED to {} (your build data is preserved there; the shipped default loads instead)",
            path.display(),
            dest.display()
        ),
        Err(re) => log::error!(
            "{} {why}; quarantine rename also failed ({re}) -- file left in place",
            path.display()
        ),
    }
}

/// The git checkout a file is in: the nearest folder above it holding `.git` (a folder in a clone,
/// a file in a worktree), or None. The path is made absolute first, so a relative one (`data/...`
/// from the folder a dev run starts in) finds the checkout above that folder too.
fn checkout_holding(path: &Path) -> Option<PathBuf> {
    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    abs.ancestors().skip(1).find(|dir| dir.join(".git").exists()).map(Path::to_path_buf)
}

/// The whole ship: a list of zones. Always at least one (validation enforces it).
///
/// Field order is the file's order on an editor save, so keep `zones` first.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ShipStructure {
    pub zones: Vec<ShipZone>,
    /// Generated corridors between zones (increment B; each row owns its door mouths -- see
    /// `ShipCorridor`). Serde-defaulted so a ship with no corridors needs no empty list.
    #[serde(default)]
    pub corridors: Vec<ShipCorridor>,
    /// Where homes go (increment 1a). The ship file lists them; the assembled ship keeps them
    /// so the editor and the build bound know whose box is whose.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plots: Vec<Plot>,
    /// The plot offline play uses (the first plot when unset).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_plot: Option<String>,
    /// The mothership's macro districts (residential, hangar, the Concourse, ...) in SHIP metres:
    /// labelled volumes drawn with their zone_filler.ron contents. Until increment 1a they were
    /// sub-zones of the player's home body. Areas, not boxes: overlap rules do not apply.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub districts: Vec<Zone>,
    /// The ship's name for a relay (increment 1b): the world its plots belong to, so a relay
    /// records "who holds p2 on this ship", and a later fleet keeps one record per ship.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// The tram lines between its stops (home-grid.md section 12.6, tram.rs): data/ship/shared_places.ron's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trams: Vec<crate::tram::TramLine>,
    /// The pod under every home's plot, on the underside's floor (home-grid.md section 3):
    /// data/ship/home_pod.ron's. `assemble` builds the one under your own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pod: Option<crate::ring_plots::HomePod>,
    /// How many homes, and how many parks and commons, stand as themselves (data/ship/homes.ron, `standing_plots`); None, for
    /// a ship made by hand: every one. A matter of drawing, so never saved and never in the hash.
    #[serde(skip)]
    pub stand: Option<crate::home_cells::Stand>,
    /// The spot on the floor those are the nearest to, ship metres (x, z): where you are, which the game says as
    /// you walk (engine/surroundings.rs). None until it does (`stands_round`). Drawing too.
    #[serde(skip)]
    pub around: Option<(f32, f32)>,
    /// Each ring's plots in one letter each, nobody living on them (`RingMap`); none for a ship made by hand.
    /// What the plots and the grid already say, so never saved and never in the hash.
    #[serde(skip)]
    pub rings: Vec<crate::home_cells::RingMap>,
    /// Which plot and design the `home` zone came from (None for a ship file on its own).
    #[serde(skip)]
    pub home: Option<HomeAssembly>,
    /// Plots this game may walk into besides its own, and the one it lights (ship homes 5b,
    /// engine/household.rs): never saved, never in the hash, and not in the neighbours' cache key,
    /// so opening one rebakes nothing.
    #[serde(skip)]
    pub open: OpenPlots,
    /// The one home of somebody else that stands here as they built it, while they show it (shown_home.rs): put in place with the
    /// homes round you (engine/surroundings.rs). Never saved, never in the hash.
    #[serde(skip)]
    pub shown: Option<std::sync::Arc<crate::shown_home::ShownHome>>,
    /// Where these metres are in the ring they are the floor of (`ring_plots`, which makes it from the
    /// plan each time; None for a ship made by hand, whose metres are its own).
    #[serde(skip)]
    pub floor: Option<crate::floor::Floor>,
    /// The floor under the halls and the homes' pods (ways/lowest.rs), which the plan makes too: never saved, never in the hash.
    #[serde(skip)]
    pub lowest: Option<std::sync::Arc<crate::ways::lowest::Lowest>>,
}

/// The neighbours' plots this game may walk into (ship homes 5b): those it holds a household
/// permit for that the server says works this session, and one it still stands in after its
/// permit stopped working, so nobody is walled in. The game's own business: no other player is
/// told, and it is never written to a file (`ShipStructure::open` is `serde(skip)`). The
/// derives exist only so the field can sit on a serialisable struct.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenPlots {
    /// The plots by their ship-file id (`r0-38-0`), each walkable: its street or Commons wall open at
    /// its corridor, its corridor and home walls solid to walk against, its doors opening for
    /// this player.
    pub plots: std::collections::BTreeSet<String>,
    /// The one open plot whose shipped design's lights are on: the one this player stands on or
    /// in the corridor of. Charged to nobody's meter.
    pub lit: Option<String>,
}

/// Eye height over the floor, metres: where a player's camera stands, and so where a spawn
/// point puts it (the same 1.7 m the walking camera and `ecs::components::EYE_HEIGHT_M` use).
pub const SPAWN_EYE_HEIGHT_M: f32 = 1.7;

/// A local (x, z) spawn point in a box whose min corner is `origin`, as a ship position at eye
/// height. The one formula for "where a person arrives", so the relay's spawn and the game's
/// camera cannot drift (increment 1b).
fn spawn_at(origin: (f32, f32, f32), local: (f32, f32)) -> Vec3 {
    Vec3::new(origin.0 + local.0, origin.1 + SPAWN_EYE_HEIGHT_M, origin.2 + local.1)
}

/// The middle of a plot of `size` (width, height, depth), as plot-local x and z metres: where
/// someone arrives on a plot when no door is named. ONE formula for the relay
/// (`PlotArrival::arrival` with no door) and the game (`ShipStructure::plot_spawn` for a home
/// design with no authored spawn), each applied to the plot actually handed out, so the two
/// agree on plots of any size (the second review of 1b: the game used to send the middle of the
/// plot it was built on, which the relay then applied to another plot).
fn plot_middle(size: (f32, f32, f32)) -> (f32, f32) {
    (size.0 * 0.5, size.2 * 0.5)
}

/// The one sentence a player reads when a server's ship is not theirs (the design: "one plain
/// sentence: positions only agree when everyone has the same ship"). The relay refuses such a
/// join with it (`game_join_denied`, reason "other_ship") and the game shows it, and keeps
/// showing it under the HUD while it holds (the third review of 1b: a 12 s notice that named
/// no remedy). It says what to do about it.
pub const OTHER_SHIP_SENTENCE: &str =
    "Not joining the shared world yet: this server's ship is not the one your version of HumanityOS has, so look for a newer version in Settings, under Updates, while your own world goes on here; if yours is the newest, it is the server that still has to be updated.";

/// The sentence a player reads when the server they joined has no ship at all: its ship file
/// did not load and neither did the copy built into it (`game_join_denied`, reason
/// "no_ship"). The third review of 1b found such a server told every game "a different ship
/// from yours", which sent the player after an update that could not help.
pub const NO_SHIP_SENTENCE: &str =
    "Not joining the shared world: this server's ship did not load, so there is nowhere aboard to stand; its operator can see why in the server's log, and reconnecting after a fix joins it.";

/// The sentence a player reads when their OWN ship did not load: the game then draws the legacy
/// layout, with nowhere aboard to stand and no ship to name in a join. The game shows it (it
/// never joins without a ship, engine/home_plot.rs `join_step`), and a relay refuses a join
/// naming an empty ship with it (`game_join_denied`, reason "no_ship_named"). Round 4 of the
/// 1b review: both cases used to read "this server has a different ship from yours".
pub const OWN_SHIP_SENTENCE: &str =
    "Not joining the shared world: your own ship did not load, so there is nowhere aboard for you to stand; restart the app, and if it happens again the reason is in logs/game.log.";

/// The sentence a player reads when their account on the server was erased while they stood
/// in its shared world (`game_join_denied`, reason "account_erased", sent privately by the
/// relay's erase, relay/handlers/home_plots.rs `leave_world_for_erase`). Round 5 of the 1b
/// review: the erase took the figure out, and nothing told the erasing game, which went on
/// showing the shared world while the relay dropped every update it sent. BUG-135: it named the
/// way back "reconnect", which no control is called; the app now leaves that server on the
/// erase, and the Chat page's Connect is how a person comes back, signing up again.
pub const ERASED_SENTENCE: &str =
    "Out of the shared world: your account on this server was erased, so your figure and your plot there are gone; to come back, open Chat and press Connect, which signs you up again as a new account, with a free plot or a guest place when the ship is full.";

/// One plot as a relay hands it out (increment 1b): the record's id, kind and box. Where its
/// holder arrives depends on their own home's door, which their game names in `game_join`
/// (`arrival`).
#[derive(Debug, Clone, PartialEq)]
pub struct PlotArrival {
    pub id: String,
    pub kind: String,
    pub origin: (f32, f32, f32),
    pub size: (f32, f32, f32),
    /// `Plot::turned`.
    pub turned: bool,
}

/// What a relay needs to hand out plots (increment 1b of docs/design/ship-homes-and-logistics.md):
/// the ship's id and hash, every plot in the ship file's order, and where a guest arrives when
/// every plot is held. Loaded from the same ship file the game assembles from (disk first, else
/// the copy built into the exe, so a throwaway relay with no data folder hands out the same
/// plots).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShipPlots {
    pub ship_id: String,
    pub ship_hash: String,
    pub plots: Vec<PlotArrival>,
    pub guest_spawn: Option<Vec3>,
    /// The spots newcomers without a home aboard arrive on, each a free one (arrivals.rs). None for a ship built by
    /// hand without its rows (`of_ship`): they arrive at `guest_spawn`.
    pub arrivals: crate::arrivals::Arrivals,
    /// The ship's own respawners (a cabin block's, General Services'), from its machine rows
    /// (data/machines/ship.ron, `respawners::ship_wake`): where the relay stands a waking player
    /// whose join names one, and every waking guest (game-setting-and-intro.md 5.5 and 5.6, rung
    /// 2). Empty for a ship built by hand without them (`of_ship`).
    pub wake: Vec<crate::respawners::ShipWake>,
    /// Each plot's id and the zone its door opens on, in the file's order: whose block a
    /// residence zone's respawner belongs to (`wake_eye`).
    pub door_zones: Vec<(String, String)>,
    /// Where each plot stands in `plots` and `door_zones`, by its id: a ring with every column open has about 17,000.
    by_id: std::collections::HashMap<String, usize>,
    /// Every home of the ship, one nobody can live in yet too: a ring each, in `rings`' order, by their numbers (`RingMap::in_order`).
    homes: Vec<Vec<(u32, crate::home_cells::PlotKey)>>,
    /// The way back: a home's number on its ring's list.
    numbers: std::collections::HashMap<crate::home_cells::PlotKey, u32>,
    /// The order homes are given out in: where each stands in `plots`, ring by ring by its number, home number 1 first, and what has none last. The
    /// file's own order on a ship without its rings' maps.
    nearest_first: Vec<usize>,
    /// `ShipStructure::rings`.
    pub rings: Vec<crate::home_cells::RingMap>,
    /// The rooms under every home. None for a ship built by hand without them.
    pub pod: Option<crate::ring_plots::PodRooms>,
    /// Where the house stands on each of `plots` (`indoors`). Empty for a ship built by hand without its rows (`of_ship`).
    houses: Vec<Option<&'static crate::indoors::Indoors>>,
}

impl ShipPlots {
    /// The ship's plots from `data_dir`: the world ship's, generated from its files
    /// (`ShipStructure::ship_for_relay`). Err when they do not make a ship.
    pub fn load(data_dir: &Path) -> Result<ShipPlots, String> {
        ShipStructure::ship_for_relay(data_dir).map(|ship| {
            let mut plots = Self::of_ship(&ship);
            plots.read_rows(&ship, data_dir);
            plots
        })
    }

    /// Read what the ship's machine rows say, data/machines/ship.ron under `data_dir`, disk first, else the
    /// copy built into the exe (`MachineHome::load_ship`), so a throwaway relay has the same: the ship's own
    /// respawners (`wake`), none when the rows do not load (a waking player then arrives at their door, a guest
    /// in the Commons), and where newcomers find room to stand (`arrivals`). And which home is dealt to each plot, for where its
    /// house stands (`indoors`).
    pub fn read_rows(&mut self, ship: &ShipStructure, data_dir: &Path) {
        self.houses = self.dealt_houses(data_dir);
        let rows = crate::machines::MachineHome::load_ship(data_dir);
        if let Some(rows) = &rows {
            self.wake = crate::respawners::ship_wake(ship, rows);
        }
        match crate::arrivals::Rule::load(data_dir) {
            Ok(rule) => {
                let map = crate::floor_map::FloorMapFile::load(data_dir).map_err(|e| log::error!("newcomers arrive all over the square: {e}")).ok();
                self.arrivals = crate::arrivals::Arrivals::of(ship, rows.as_ref(), data_dir, map.as_ref(), &rule);
            }
            Err(e) => log::error!("newcomers all arrive at one point, since the rule for it did not load: {e}"),
        }
    }

    /// The house of the home dealt to each plot, as everybody sees it there (`neighbours::neighbour_view`). None for a park's.
    fn dealt_houses(&self, data_dir: &Path) -> Vec<Option<&'static crate::indoors::Indoors>> {
        let home = |p: &PlotArrival| crate::ring_plots::shared_cell_plot(&p.id).is_none();
        let looks = crate::home_variety::looks_of_plots(data_dir, &self.ship_id, self.plots.iter().filter(|p| home(p)).map(|p| (p.id.as_str(), p.kind.as_str())));
        let house = |p: &PlotArrival| {
            let (id, _) = crate::home_variety::design_of(&p.kind, looks.get(&p.id))?;
            Some(&crate::indoors::ShippedHouse::on(id, p.turned)?.indoors)
        };
        self.plots.iter().map(|p| house(p).filter(|_| home(p))).collect()
    }

    /// Where the house stands on the plot that is number `i` of `plots`. None where that is not known.
    pub fn indoors(&self, i: usize) -> Option<&'static crate::indoors::Indoors> {
        *self.houses.get(i)?
    }

    /// Where the relay stands a player waking at the ship's respawner `place` (a zone id), who
    /// holds `plot` (None for a guest): a public one for anyone; a residence zone's only for a
    /// plot whose door opens on that zone. None when there is no such place or it is not theirs
    /// (game-setting-and-intro.md 5.6: "the server checks the choice").
    pub fn wake_eye(&self, place: &str, plot: Option<&str>) -> Option<Vec3> {
        let w = self.wake.iter().find(|w| w.zone == place)?;
        if w.residents {
            let door = plot.and_then(|id| self.door_zones.get(*self.by_id.get(id)?)).map(|(_, z)| z.as_str());
            if door != Some(w.zone.as_str()) {
                return None;
            }
        }
        Some(w.eye)
    }

    /// The first public respawner of the ship (General Services): where a guest wakes.
    pub fn public_wake_eye(&self) -> Option<Vec3> {
        self.wake.iter().find(|w| !w.residents).map(|w| w.eye)
    }

    /// The plots of a ship file already loaded (what `load` reads; a test builds one by hand).
    pub fn of_ship(ship: &ShipStructure) -> ShipPlots {
        let plots = ship
            .plots
            .iter()
            .map(|p| PlotArrival { id: p.id.clone(), kind: p.kind.clone(), origin: p.origin, size: p.size, turned: p.turned })
            .collect();
        let door_zones = ship.plots.iter().map(|p| (p.id.clone(), p.door.zone.clone())).collect();
        let by_id = ship.plots.iter().enumerate().map(|(i, p)| (p.id.clone(), i)).collect();
        let mut plots = ShipPlots {
            ship_id: ship.id.clone(),
            ship_hash: ship.ship_hash(),
            plots,
            guest_spawn: ship.guest_spawn(),
            door_zones,
            by_id,
            rings: ship.rings.clone(),
            pod: ship.pod.as_ref().map(crate::ring_plots::PodRooms::of),
            ..Default::default()
        };
        plots.list_homes();
        plots
    }

    /// The lists of homes, from the rings' maps.
    fn list_homes(&mut self) {
        self.homes = self.rings.iter().map(crate::home_cells::RingMap::in_order).collect();
        self.numbers = self.homes.iter().flatten().map(|(n, key)| (*key, *n)).collect();
        let place = |id: &str| {
            let key = crate::home_cells::PlotKey::of(id)?;
            Some((key.ring, *self.numbers.get(&key)?))
        };
        let mut nearest_first: Vec<usize> = (0..self.plots.len()).collect();
        nearest_first.sort_by_cached_key(|&i| place(&self.plots[i].id).unwrap_or((u64::MAX, u32::MAX)));
        self.nearest_first = nearest_first;
    }

    /// Every home of the ship by its number, ring by ring, as the server writes it down on the day its owner opens the homes: plots' ids with a space
    /// between them. What [`ShipPlots::write_down`] reads.
    pub fn numbers_text(&self) -> String {
        self.homes.iter().flatten().map(|(_, key)| key.to_string()).collect::<Vec<_>>().join(" ")
    }

    /// The homes have the numbers they were written down with (`RingMap::write_down`).
    pub fn write_down(&mut self, text: &str) {
        let order: Vec<_> = text.split(' ').filter_map(crate::home_cells::PlotKey::of).collect();
        for map in &mut self.rings {
            map.write_down(&order);
        }
        self.list_homes();
    }

    /// The homes are counted from the ship's files again, as before they were written down.
    pub fn count_anew(&mut self) {
        for map in &mut self.rings {
            (map.fixed, map.written) = (false, Vec::new());
        }
        self.list_homes();
    }

    /// A plot by id.
    pub fn plot(&self, id: &str) -> Option<&PlotArrival> {
        self.plots.get(*self.by_id.get(id)?)
    }

    /// Every plot, by its number on the list of homes: the order homes are given out in.
    pub fn nearest_first(&self) -> impl Iterator<Item = &PlotArrival> {
        self.nearest_first.iter().filter_map(|&i| self.plots.get(i))
    }

    /// A plot's number on its ring's list of homes, 1 for the home nearest the first town hall; None for a park. A home nobody can live in yet has
    /// one too.
    pub fn number(&self, id: &str) -> Option<u32> {
        self.numbers.get(&crate::home_cells::PlotKey::of(id)?).copied()
    }

    fn numbered(&self, ring: usize, n: u32) -> Option<crate::home_cells::PlotKey> {
        let homes = self.homes.get(ring)?;
        homes.binary_search_by_key(&n, |(m, _)| *m).ok().map(|i| homes[i].1)
    }

    /// The home of that number on each ring that has one, by its plot's id.
    pub fn homes_numbered(&self, n: u32) -> impl Iterator<Item = String> + '_ {
        (0..self.homes.len()).filter_map(move |ring| self.numbered(ring, n)).map(|key| key.to_string())
    }

    /// The home a person means, one nobody can live in yet too: the ring as people count them, its number there, and its plot. By its number, "69" or
    /// "home 69", which is on the first ring; with the ring's, "ring 2, home 69" or "2, 69"; or by its address, "2 Street 18". None for a park, and
    /// for a home this ship does not have.
    pub fn home_named(&self, name: &str) -> Option<(usize, u32, crate::home_cells::PlotKey)> {
        if let Some(key) = crate::home_cells::PlotKey::named(name) {
            let ring = self.rings.iter().position(|m| m.ring == key.ring)?;
            return Some((ring + 1, *self.numbers.get(&key)?, key));
        }
        let words = name.split([' ', ',', '/', '\t']).filter(|w| !w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>();
        let (ring, n) = match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
            [n] | ["home", n] => (1, n.parse().ok()?),
            ["ring", ring, "home", n] | [ring, n] => (ring.parse::<usize>().ok()?, n.parse().ok()?),
            _ => return None,
        };
        Some((ring, n, self.numbered(ring.checked_sub(1)?, n)?))
    }
}

impl PlotArrival {
    /// Ship metres of the point `p` of the home here, its metres as its file has them
    /// (`Plot::home_to_ship`).
    pub fn home_to_ship(&self, p: Vec3) -> Vec3 {
        Vec3::from(self.origin) + crate::half_turn::on_plot(self.turned, self.size, p)
    }

    /// Where the holder arrives, at eye height. `local` is their own home's door as their game
    /// names it in `game_join` (the x and z metres of the home's own file, `ShipStructure::home_arrival_local`):
    /// that point on this plot, turned with the home on an odd row's, and kept inside the plot's box. No door named (a home with no
    /// authored door, or a scripted player that draws no home), or one that is not a pair of
    /// finite numbers: the middle of THIS plot, which is where the game's own `plot_spawn` puts
    /// a home with no door on it.
    pub fn arrival(&self, local: Option<(f32, f32)>) -> Vec3 {
        match local {
            Some((x, z)) if x.is_finite() && z.is_finite() => {
                self.home_to_ship(Vec3::new(x.clamp(0.0, self.size.0), SPAWN_EYE_HEIGHT_M, z.clamp(0.0, self.size.2)))
            }
            _ => spawn_at(self.origin, plot_middle(self.size)),
        }
    }
}

/// FNV-1a, 64 bits: a small, fixed, platform-independent hash for "is this the same ship file?"
/// (not a security check: a relay that lied about its ship only fools its own players).
fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The active zone's body, by index -- a FREE function on the Option field (not a GuiState method)
/// so callers can borrow `gui_state.ship_structure` alone while still touching sibling GuiState
/// fields (dirty flags, selections) inside the same block. This is what lets the ~100 existing
/// editor sites keep their shape: `zone_body_mut(&mut g.ship_structure, g.construction_zone)`
/// replaces `g.home_structure.as_mut()` one-for-one.
pub fn zone_body(ship: &Option<ShipStructure>, idx: usize) -> Option<&HomeStructure> {
    ship.as_ref().and_then(|s| s.zones.get(idx)).map(|z| &z.body)
}

/// Mutable twin of `zone_body` (see its doc comment for the free-function rationale).
pub fn zone_body_mut(ship: &mut Option<ShipStructure>, idx: usize) -> Option<&mut HomeStructure> {
    ship.as_mut().and_then(|s| s.zones.get_mut(idx)).map(|z| &mut z.body)
}

/// The active zone's world origin (ZERO when no ship / bad index -- the legacy world position, so
/// every pre-zone code path is unchanged for the home at the origin).
pub fn zone_origin(ship: &Option<ShipStructure>, idx: usize) -> Vec3 {
    ship.as_ref()
        .and_then(|s| s.zones.get(idx))
        .map(|z| z.origin_vec())
        .unwrap_or(Vec3::ZERO)
}

impl ShipStructure {
    /// The middle of the ship's first town hall, along the ring and round it in ship metres: the rooms of that type in the first zone that
    /// has any. The town centres stand in the ship file's order, Main Street's first.
    pub(crate) fn first_town_hall(&self) -> Option<(f64, f64)> {
        let middle = |z: &ShipZone| {
            let halls: Vec<_> = z.body.zones.iter().filter(|r| r.room_type.as_deref() == Some("town_hall")).collect();
            let ends = |lo: fn(&crate::home_structure::Zone) -> f32, wide: fn(&crate::home_structure::Zone) -> f32| {
                let (a, b) = halls.iter().fold((f32::MAX, f32::MIN), |(a, b), r| (a.min(lo(r)), b.max(lo(r) + wide(r))));
                f64::from((a + b) / 2.0)
            };
            (!halls.is_empty()).then(|| (f64::from(z.origin.0) + ends(|r| r.origin.0, |r| r.size.0), f64::from(z.origin.2) + ends(|r| r.origin.2, |r| r.size.2)))
        };
        self.zones.iter().find_map(middle)
    }

    /// Total electrical draw of the HOUSEHOLD's switched-ON placed lights, in watts
    /// (v0.967, homestead increment 5): the home's and its own pod's (BUG-663). The lamps of the
    /// streets and the shared places are the ship's, whose reactor feeds its
    /// own machines (`humanity_systems::ship_power::SHIP_MACHINES`), and are on no home's meter;
    /// no ledger counts them yet. `watts_of` maps a light type id to
    /// its draw (the caller passes the light_types.ron lookup; taking a
    /// closure keeps this module renderer-free and unit-testable). Lights
    /// with `on: false` cost nothing - flipping a switch changes the bill.
    pub fn lighting_watts(&self, watts_of: impl Fn(&str) -> f32) -> f32 {
        let (home, pod) = (self.zone_index(HOME_ZONE_ID).filter(|&i| !self.is_away_home(i)), self.home_pod_index());
        [home, pod]
            .into_iter()
            .flatten()
            .flat_map(|i| self.zones[i].body.lights.iter())
            .filter(|l| l.on)
            .map(|l| watts_of(&l.type_id))
            .sum()
    }

    /// Structural sanity: at least one zone, every id non-empty and unique, every corridor
    /// resolvable (zones exist, from != to, a clear axis gap between the boxes, the door mouth
    /// inside both zones' shared lateral span). Run on every load so a hand-edited file fails
    /// loudly instead of machines clamping into the wrong box or a hallway floating unattached.
    /// (The in-editor SAVE path prunes broken corridor rows first -- `prune_invalid_corridors` --
    /// so a file written by the editor always re-loads.)
    pub fn validate(&self) -> Result<(), String> {
        if self.zones.is_empty() {
            return Err("ship_structure has no zones (at least one is required)".to_string());
        }
        let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
        for z in &self.zones {
            if z.id.trim().is_empty() {
                return Err("a ship zone has an empty id".to_string());
            }
            if !seen.insert(z.id.as_str()) {
                return Err(format!("duplicate ship zone id '{}'", z.id));
            }
        }
        let index = ZoneIndex::of(self);
        let at = index.on(self);
        for (i, c) in self.corridors.iter().enumerate() {
            self.corridor_geometry_by(&at, c)
                .map_err(|e| format!("corridor {i} ({} -> {}): {e}", c.from_zone, c.to_zone))?;
        }
        self.validate_plots(&at)?;
        self.validate_overlaps(&at)
    }

    /// Plot records: ids non-empty and unique, a size, a parent that exists and contains its
    /// child, a door corridor that resolves from the plot box to a shared zone, a default plot
    /// that exists, and (when assembled) a home that fits inside the plot it was put on.
    fn validate_plots(&self, at: &Zones) -> Result<(), String> {
        let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
        for p in &self.plots {
            if p.id.trim().is_empty() {
                return Err("a plot has an empty id".to_string());
            }
            if !seen.insert(p.id.as_str()) {
                return Err(format!("duplicate plot id '{}'", p.id));
            }
            if !(p.size.0 > 0.0 && p.size.1 > 0.0 && p.size.2 > 0.0) {
                return Err(format!("plot '{}' has no size: {:?}", p.id, p.size));
            }
            if let Some(parent) = &p.parent {
                let outer = self
                    .plots
                    .iter()
                    .find(|q| &q.id == parent && q.id != p.id)
                    .ok_or_else(|| format!("plot '{}' names parent '{parent}', which is not a plot", p.id))?;
                if !box_contains(&outer.aabb(), &p.aabb()) {
                    return Err(format!("plot '{}' is not inside its parent '{parent}'", p.id));
                }
            }
            if p.door.zone == HOME_ZONE_ID {
                return Err(format!("plot '{}' has its door on the home zone; a door goes to a shared zone", p.id));
            }
            self.plot_door_geometry(at, p).map_err(|e| format!("plot '{}' door: {e}", p.id))?;
        }
        if let Some(d) = &self.default_plot {
            if !self.plots.iter().any(|p| &p.id == d) {
                return Err(format!("default_plot '{d}' is not a plot"));
            }
        }
        // (A home put away stands on no plot: `put_home_away`.)
        if let Some(a) = self.home.as_ref().filter(|a| !a.away) {
            let plot = self
                .plots
                .iter()
                .find(|p| p.id == a.plot)
                .ok_or_else(|| format!("the home was assembled at plot '{}', which is not a plot", a.plot))?;
            let home = self
                .zones
                .iter()
                .find(|z| z.id == HOME_ZONE_ID)
                .ok_or_else(|| "an assembled ship has no home zone".to_string())?;
            if !box_contains(&plot.aabb(), &EndBox::of_zone(home).aabb()) {
                return Err(format!("the home does not fit inside its plot '{}'", plot.id));
            }
        }
        Ok(())
    }

    /// No two of these share volume: plots, zones (the assembled home stands for its plot, so it
    /// is not listed twice) and corridor tubes, including the tube every plot's door WOULD make
    /// when its home is not the one assembled. Touching faces are fine (a tube's mouth sits on
    /// a zone's wall). Exempt: a child plot inside its parent, and the assembled home's own
    /// corridor against the home's own plot. Districts are areas and are not checked.
    fn validate_overlaps(&self, at: &Zones) -> Result<(), String> {
        let assembled_plot = self.home.as_ref().map(|a| a.plot.as_str());
        // (label, box, plot id it belongs to, is a tube from that plot's home)
        let mut items: Vec<(String, (Vec3, Vec3), Option<&str>, bool)> = Vec::new();
        for p in &self.plots {
            items.push((format!("plot '{}'", p.id), p.aabb(), Some(p.id.as_str()), false));
        }
        for z in &self.zones {
            if assembled_plot.is_some() && z.id == HOME_ZONE_ID {
                continue;
            }
            items.push((format!("zone '{}'", z.id), EndBox::of_zone(z).aabb(), None, false));
        }
        for c in &self.corridors {
            let Ok(g) = self.corridor_geometry_by(at, c) else { continue };
            let home_end = c.from_zone == HOME_ZONE_ID || c.to_zone == HOME_ZONE_ID;
            let owner = if home_end { assembled_plot } else { None };
            items.push((format!("the corridor {} -> {}", c.from_zone, c.to_zone), tube_aabb(&g), owner, owner.is_some()));
        }
        for p in &self.plots {
            if Some(p.id.as_str()) == assembled_plot {
                continue; // its tube is the real home corridor above
            }
            if let Ok(g) = self.plot_door_geometry(at, p) {
                items.push((format!("the corridor from plot '{}' to {}", p.id, p.door.zone), tube_aabb(&g), Some(p.id.as_str()), true));
            }
        }
        // Compared along the ship, each with those that begin before it ends: a ring's homes stand in rows, so a column
        // more costs a look at its own row's, not at every place there is.
        let mut order: Vec<usize> = (0..items.len()).collect();
        order.sort_by(|&i, &j| items[i].1 .0.x.total_cmp(&items[j].1 .0.x));
        let mut first: Option<(usize, usize)> = None;
        for (n, &i) in order.iter().enumerate() {
            let end = items[i].1 .1.x;
            for &j in order[n + 1..].iter().take_while(|&&j| items[j].1 .0.x < end) {
                let (i, j) = (i.min(j), i.max(j));
                let (a, b) = (&items[i], &items[j]);
                if !boxes_overlap(&a.1, &b.1) {
                    continue;
                }
                // A plot's own door tube against that plot (the home's face is inside a larger
                // plot), or against a block plot it sits in (a cabin's corridor runs through its
                // block), is not an overlap.
                let tube_in_own = |tube: &(String, (Vec3, Vec3), Option<&str>, bool), other: &(String, (Vec3, Vec3), Option<&str>, bool)| {
                    tube.3 && !other.3 && matches!((tube.2, other.2), (Some(t), Some(o)) if self.is_self_or_ancestor(o, t))
                };
                // Nor are one home's two front walks, at the corner of the verge they share (`main_street_walk`).
                let own_walks = a.3 && b.3 && a.2.is_some() && a.2 == b.2;
                let own_tube = tube_in_own(a, b) || tube_in_own(b, a) || own_walks;
                // A child plot inside its parent.
                let nested = match (a.2, b.2, a.3 || b.3) {
                    (Some(x), Some(y), false) => self.plots.iter().any(|p| {
                        (p.id == x && p.parent.as_deref() == Some(y)) || (p.id == y && p.parent.as_deref() == Some(x))
                    }),
                    _ => false,
                };
                // Said of the two that come first in the ship's own order.
                if !own_tube && !nested && first.is_none_or(|f| (i, j) < f) {
                    first = Some((i, j));
                }
            }
        }
        first.map_or(Ok(()), |(i, j)| Err(format!("{} overlaps {}", items[i].0, items[j].0)))
    }

    /// True when plot `outer` is plot `inner` or one of its parents (a bounded walk, so a
    /// parent loop in hand-edited data cannot hang it).
    fn is_self_or_ancestor(&self, outer: &str, inner: &str) -> bool {
        let mut cur = Some(inner);
        for _ in 0..=self.plots.len() {
            match cur {
                Some(id) if id == outer => return true,
                Some(id) => cur = self.plots.iter().find(|p| p.id == id).and_then(|p| p.parent.as_deref()),
                None => return false,
            }
        }
        false
    }

    /// The tube a plot's door corridor makes from the plot box to its door zone.
    fn plot_door_geometry(&self, at: &Zones, p: &Plot) -> Result<CorridorGeom, String> {
        let to_idx = at
            .index_of(&p.door.zone)
            .ok_or_else(|| format!("unknown zone '{}'", p.door.zone))?;
        let row = p.door.corridor_from(&p.id);
        tube_between(p.end_box(), EndBox::of_zone(&self.zones[to_idx]), &row, usize::MAX, to_idx)
    }

    /// Resolve a corridor row to world geometry, or the honest reason it cannot exist. This IS the
    /// corridor validator: `validate` (load), the editor's Create button, mesh generation, and
    /// collision all go through it, so they can never disagree about what a corridor is.
    ///
    /// The resolve is PURELY box-vs-box: run axis = the axis with the larger clear gap between the
    /// two zone footprints, start/end = the facing perimeter planes, centreline = the row's own
    /// `lat`. Authored doors never enter the computation -- that independence is the whole point
    /// of the rework (the operator's desync bug: door-list indices shifted under every door edit).
    pub fn corridor_geometry(&self, c: &ShipCorridor) -> Result<CorridorGeom, String> {
        self.corridor_geometry_by(&self.into(), c)
    }

    /// `corridor_geometry`, for whoever asks it of many (`ZoneIndex`).
    pub fn corridor_geometry_by(&self, at: &Zones, c: &ShipCorridor) -> Result<CorridorGeom, String> {
        let from_idx = at
            .index_of(&c.from_zone)
            .ok_or_else(|| format!("unknown zone '{}'", c.from_zone))?;
        let to_idx = at
            .index_of(&c.to_zone)
            .ok_or_else(|| format!("unknown zone '{}'", c.to_zone))?;
        if from_idx == to_idx {
            return Err(format!("connects zone '{}' to itself", c.from_zone));
        }
        let (from, to) = (&self.zones[from_idx], &self.zones[to_idx]);
        let mut g = tube_between(EndBox::of_zone(from), EndBox::of_zone(to), c, from_idx, to_idx)?;
        g.ground = self.open_ground(at, &g, (&from.body, from.origin), (&to.body, to.origin));
        Ok(g)
    }

    /// The open ground (`OpenGround`) front walk `g` crosses between the bodies at its `from` and
    /// `to` ends, each standing at its origin: None where either edge is closed, or marked by more
    /// than a step, at the walk's door, or the run is longer than a verge.
    fn open_ground(&self, zones: &Zones, g: &CorridorGeom, from: (&HomeStructure, (f32, f32, f32)), to: (&HomeStructure, (f32, f32, f32))) -> Option<OpenGround> {
        const E: f32 = 1e-3;
        if g.end - g.start > OPEN_GROUND_MAX_M || from.0.open_shell.is_empty() || to.0.open_shell.is_empty() {
            return None;
        }
        let (run_from, start_edge, end_edge) = match g.axis {
            CorridorAxis::X => (g.end_from.x, 1, 3),
            CorridorAxis::Z => (g.end_from.z, 2, 0),
        };
        let (first, last) = if (run_from - g.start).abs() < E { (from, to) } else { (to, from) };
        let half = g.door_from.0 * 0.5;
        let at_door = |(body, org): (&HomeStructure, (f32, f32, f32)), ei: usize| {
            open_stretches(body, org, ei).into_iter().find(|&(lo, hi)| lo <= g.lat - half + E && hi >= g.lat + half - E)
        };
        let (a, b) = (at_door(first, start_edge)?, at_door(last, end_edge)?);
        let (lo, hi) = (a.0.max(b.0), a.1.min(b.1));
        // An end goes on to a zone that lies open a verge past it: at the corner of a garden with its street on one side
        // and Main Street on the other, the metre between the two is walked over from either.
        let past = [(0usize, lo), (1, hi)].map(|(end, at)| {
            let (from, to) = if end == 0 { (at - OPEN_GROUND_MAX_M, at) } else { (at, at + OPEN_GROUND_MAX_M) };
            let here = match g.axis {
                CorridorAxis::X => [g.start, from, g.end, to],
                CorridorAxis::Z => [from, g.start, to, g.end],
            };
            let near = zones.near(here).into_iter().filter_map(|zi| self.open_past(zi, g, end, at, OPEN_GROUND_MAX_M));
            near.map(|(_, plane)| plane).min_by(|p, q| (p - at).abs().total_cmp(&(q - at).abs()))
        });
        Some(OpenGround { lo: past[0].unwrap_or(lo), hi: past[1].unwrap_or(hi), held: past.map(|p| p.is_none()) })
    }

    /// The edge and the plane (world metres across the run) in which zone `zi` lies open to an end of the open ground walk
    /// `g` crosses (0 the low end, 1 the high one), at `at` or up to `reach` past it.
    fn open_past(&self, zi: usize, g: &CorridorGeom, end: usize, at: f32, reach: f32) -> Option<(usize, f32)> {
        const E: f32 = 1e-3;
        let z = &self.zones[zi];
        let (o, w, d) = (z.origin, z.body.width, z.body.depth);
        let (edge, plane) = match (g.axis, end) {
            (CorridorAxis::X, 0) => (2usize, o.2 + d),
            (CorridorAxis::X, _) => (0, o.2),
            (CorridorAxis::Z, 0) => (1, o.0 + w),
            (CorridorAxis::Z, _) => (3, o.0),
        };
        let past = if end == 0 { at - plane } else { plane - at };
        if past < -E || past > reach + E || z.body.open_shell.is_empty() || z.id == HOME_ZONE_ID || (o.1 - g.floor_y).abs() > crate::wall_collision::STEP_UP_M + E {
            return None;
        }
        open_stretches(&z.body, o, edge).iter().any(|&(lo, hi)| lo <= g.start + E && hi >= g.end - E).then_some((edge, plane))
    }

    /// Where zone `zi` lies open against an end of the open ground walk `g` crosses (0 the low one, 1 the high): the cut
    /// through its own perimeter there, the run's width.
    fn ground_side_cut(&self, zi: usize, g: &CorridorGeom, end: usize) -> Option<ShellCut> {
        let gr = g.ground?;
        let (edge, _) = self.open_past(zi, g, end, [gr.lo, gr.hi][end], 0.0)?;
        let z = &self.zones[zi];
        Some(ShellCut { edge, at: along_edge(edge, (z.body.width, z.body.depth), z.origin, g.start, g.end), width: g.end - g.start, base: 0.0, height: z.body.height })
    }
}

/// Whether a home `design` fits `plot`'s box (its width, height and depth, each within the
/// overlap tolerance), with the reason when not. One rule for the player's own home (`assemble`
/// refuses such a pairing) and a neighbour's (crates/humanity-ship/src/neighbours.rs leaves such a plot undrawn,
/// increment 2 review, finding 7: it was drawn anyway, spilling into the next plot or zone).
pub(crate) fn design_fits_plot(design: &HomeDesign, plot: &Plot) -> Result<(), String> {
    let b = &design.body;
    if b.width > plot.size.0 + OVERLAP_EPS || b.height > plot.size.1 + OVERLAP_EPS || b.depth > plot.size.2 + OVERLAP_EPS {
        return Err(format!(
            "the {} design ({} x {} x {} m) does not fit plot '{}' ({:?})",
            design.kind, b.width, b.depth, b.height, plot.id, plot.size
        ));
    }
    // A home of an odd row is turned about its plot's middle, so it must fill the plot to stand in its corner.
    if plot.half_turn() && (b.width < plot.size.0 - OVERLAP_EPS || b.depth < plot.size.2 - OVERLAP_EPS) {
        return Err(format!(
            "the {} design is {} x {} m, smaller than plot '{}' ({} x {} m): in an odd row a home fills its plot",
            design.kind, b.width, b.depth, plot.id, plot.size.0, plot.size.2
        ));
    }
    Ok(())
}

/// The door-sized APERTURE a corridor tube makes where one of its ends meets a box (min corner
/// `o`, `w` x `d` footprint, `h` tall): `end` is the tube's mouth on that box, `other` the mouth
/// at its far end. The tube leaves the box through the perimeter face in the run direction toward
/// the other end. `at` converts the world `lat` centreline to edge-local metres, honouring each
/// edge's WINDING (verified against `generate_meshes_with_shell_cuts`'s perimeter build order,
/// documented on `ShellCut`): 0 runs +x along z=0, 1 runs +z along x=w, 2 runs -x along z=d, 3
/// runs -z along x=0. Shared by a zone's own cuts (`shell_cuts_for_zone`) and the render-only
/// cuts a neighbour's corridor makes (crates/humanity-ship/src/neighbours.rs), so the two open the same hole.
/// A walk over open ground (`OpenGround`) opens the whole stretch, from the box's floor to its top.
pub(crate) fn end_mouth_cut(o: Vec3, w: f32, d: f32, h: f32, g: &CorridorGeom, end: Vec3, other: Vec3) -> ShellCut {
    let (dw, dh) = g.door_from;
    let edge = match g.axis {
        CorridorAxis::X if other.x > end.x => 1usize,
        CorridorAxis::X => 3,
        CorridorAxis::Z if other.z > end.z => 2,
        CorridorAxis::Z => 0,
    };
    let along = |lo: f32, hi: f32| along_edge(edge, (w, d), (o.x, o.y, o.z), lo, hi);
    if let Some(gr) = g.ground {
        // As far as this box goes: the ground may reach a verge past its corner.
        let (from, long) = if matches!(g.axis, CorridorAxis::X) { (o.z, d) } else { (o.x, w) };
        let (lo, hi) = (gr.lo.max(from), gr.hi.min(from + long));
        return ShellCut { edge, at: along(lo, hi), width: hi - lo, base: 0.0, height: h };
    }
    let at = along(g.lat - dw * 0.5, g.lat + dw * 0.5);
    // The cut's foot is the corridor's deck, body-local (0 while corridors run level with the
    // boxes they join, which every shipped one does).
    ShellCut { edge, at, width: dw, base: g.floor_y - o.y, height: dh.min(h) }
}

/// The corridor resolve on two BOXES (zones, or a plot standing in for its home): the
/// validator body of `ShipStructure::corridor_geometry`, shared with the plot-door check so a
/// plot's would-be corridor obeys exactly the rules a real one does.
fn tube_between(
    from: EndBox,
    to: EndBox,
    c: &ShipCorridor,
    from_idx: usize,
    to_idx: usize,
) -> Result<CorridorGeom, String> {
    {
        if c.width < CORRIDOR_MIN_WIDTH {
            return Err(format!(
                "width {:.2} m is below the {CORRIDOR_MIN_WIDTH} m minimum",
                c.width
            ));
        }
        if c.door_width < CORRIDOR_MIN_WIDTH {
            return Err(format!(
                "door width {:.2} m is below the {CORRIDOR_MIN_WIDTH} m minimum",
                c.door_width
            ));
        }
        if c.door_width > c.width + 1e-4 {
            return Err(format!(
                "door width {:.2} m exceeds the tube width {:.2} m; the tube must enclose its own mouth",
                c.door_width, c.width
            ));
        }
        if c.door_height < CORRIDOR_MIN_DOOR_HEIGHT {
            return Err(format!(
                "door height {:.2} m is below the {CORRIDOR_MIN_DOOR_HEIGHT} m minimum",
                c.door_height
            ));
        }
        let of = from.origin;
        let ot = to.origin;
        if (of.y - ot.y).abs() > 0.01 {
            return Err(format!(
                "zones are at different deck heights ({:.2} vs {:.2} m); v1 corridors are level",
                of.y, ot.y
            ));
        }
        // World-XZ footprints (min, max) of both zone boxes -- the ONLY inputs to the run.
        let (f_min, f_max) = ((of.x, of.z), (of.x + from.w, of.z + from.d));
        let (t_min, t_max) = ((ot.x, ot.z), (ot.x + to.w, ot.z + to.d));
        // Clear gap per axis: positive when the boxes have open air between them on that axis
        // (whichever side the other zone is on), negative when their spans overlap.
        let gap_x = (t_min.0 - f_max.0).max(f_min.0 - t_max.0);
        let gap_z = (t_min.1 - f_max.1).max(f_min.1 - t_max.1);
        let axis = if gap_x >= gap_z { CorridorAxis::X } else { CorridorAxis::Z };
        if gap_x.max(gap_z) < CORRIDOR_MIN_RUN {
            return Err(format!(
                "zones '{}' and '{}' overlap or touch -- no corridor run (a straight tube needs a \
                 clear gap of at least {CORRIDOR_MIN_RUN} m on one world axis)",
                c.from_zone, c.to_zone
            ));
        }
        // start/end = the two FACING perimeter planes on the run axis (start < end always);
        // remember which plane belongs to the from zone so end_from lands on ITS shell.
        let (start, end, from_at_start) = match axis {
            CorridorAxis::X if t_min.0 - f_max.0 >= f_min.0 - t_max.0 => (f_max.0, t_min.0, true),
            CorridorAxis::X => (t_max.0, f_min.0, false),
            CorridorAxis::Z if t_min.1 - f_max.1 >= f_min.1 - t_max.1 => (f_max.1, t_min.1, true),
            CorridorAxis::Z => (t_max.1, f_min.1, false),
        };
        // The centreline must land the WHOLE door mouth inside both zones' spans on the axis
        // across the run, or a cut would run off the end of a perimeter wall.
        let (f_lo, f_hi, t_lo, t_hi, perp) = match axis {
            CorridorAxis::X => (f_min.1, f_max.1, t_min.1, t_max.1, "z"),
            CorridorAxis::Z => (f_min.0, f_max.0, t_min.0, t_max.0, "x"),
        };
        let (lo, hi) = (f_lo.max(t_lo), f_hi.min(t_hi));
        if hi <= lo {
            return Err(format!(
                "the zones do not overlap on the {perp} axis; a straight {} corridor cannot \
                 connect them (L-bends are a follow-up)",
                axis.name()
            ));
        }
        let half_door = c.door_width * 0.5;
        let (lat_lo, lat_hi) = (lo + half_door, hi - half_door);
        if lat_hi < lat_lo {
            return Err(format!(
                "the zones share only {:.2} m of {perp} span; too narrow for a {:.2} m door",
                hi - lo,
                c.door_width
            ));
        }
        if c.lat < lat_lo - 1e-4 || c.lat > lat_hi + 1e-4 {
            return Err(format!(
                "lat {:.2} m puts the door mouth outside the zones' shared {perp} span; valid: \
                 {:.2} to {:.2} m",
                c.lat, lat_lo, lat_hi
            ));
        }
        let floor_y = of.y;
        let height = from.deck_h.min(to.deck_h).max(1.0);
        // Both mouths are the corridor's OWN door, clamped so the header never pokes above the lid.
        let door = (c.door_width, c.door_height.min(height));
        let (fa, ta) = if from_at_start { (start, end) } else { (end, start) };
        let (end_from, end_to) = match axis {
            CorridorAxis::X => (
                Vec3::new(fa, floor_y, c.lat),
                Vec3::new(ta, floor_y, c.lat),
            ),
            CorridorAxis::Z => (
                Vec3::new(c.lat, floor_y, fa),
                Vec3::new(c.lat, floor_y, ta),
            ),
        };
        Ok(CorridorGeom {
            axis,
            start,
            end,
            lat: c.lat,
            floor_y,
            height,
            width: c.width,
            glass_top: c.glass_top,
            end_from,
            end_to,
            from_zone_idx: from_idx,
            to_zone_idx: to_idx,
            door_from: door,
            door_to: door,
            ground: None,
        })
    }
}

impl ShipStructure {
    /// The valid `lat` range for a corridor row -- the centreline positions that keep the whole
    /// door mouth inside both zones' shared span across the run -- or None when the pair cannot
    /// host a corridor at all (unknown zone, no clear axis gap, shared span too narrow for the
    /// door). Mirrors `corridor_geometry`'s box math WITHOUT the error strings so the viewport
    /// mouth-drag (v0.790) can CLAMP a drag to legal positions instead of writing a lat the
    /// resolver would reject. `corridor_geometry` stays the single validator for everything
    /// else: a dragged row still re-resolves through it on every rebuild, so even a disagreement
    /// here would only skip that corridor's mesh (the Corridors panel shows why), never crash.
    pub fn corridor_lat_limits(&self, c: &ShipCorridor) -> Option<(f32, f32)> {
        let zf = &self.zones[self.zone_index(&c.from_zone)?];
        let zt = &self.zones[self.zone_index(&c.to_zone)?];
        let of = zf.origin_vec();
        let ot = zt.origin_vec();
        // World-XZ footprints (min, max) of both zone boxes -- the same inputs the resolver uses.
        let (f_min, f_max) = ((of.x, of.z), (of.x + zf.body.width, of.z + zf.body.depth));
        let (t_min, t_max) = ((ot.x, ot.z), (ot.x + zt.body.width, ot.z + zt.body.depth));
        let gap_x = (t_min.0 - f_max.0).max(f_min.0 - t_max.0);
        let gap_z = (t_min.1 - f_max.1).max(f_min.1 - t_max.1);
        if gap_x.max(gap_z) < CORRIDOR_MIN_RUN {
            return None; // boxes overlap/touch (also covers from == to) -- no run, no lat range
        }
        let axis = if gap_x >= gap_z { CorridorAxis::X } else { CorridorAxis::Z };
        // The zones' spans on the axis ACROSS the run; the mouth must fit inside the overlap.
        let (f_lo, f_hi, t_lo, t_hi) = match axis {
            CorridorAxis::X => (f_min.1, f_max.1, t_min.1, t_max.1),
            CorridorAxis::Z => (f_min.0, f_max.0, t_min.0, t_max.0),
        };
        let (lo, hi) = (f_lo.max(t_lo), f_hi.min(t_hi));
        let half_door = c.door_width * 0.5;
        let (lat_lo, lat_hi) = (lo + half_door, hi - half_door);
        if lat_hi < lat_lo {
            return None; // shared span narrower than the door
        }
        Some((lat_lo, lat_hi))
    }

    /// The corridor APERTURES through zone `zi`'s perimeter shell: for each valid corridor ending
    /// in this zone, one door-sized cut through the perimeter face its tube leaves by (the face in
    /// the run direction toward the other zone). The cut is the corridor's OWN door mouth
    /// (`door_width` centred on `lat`) -- since the rework, the generated shell aperture IS the
    /// only wall at the mouth (the coincident authored door walls were deleted with it, killing
    /// the operator's z-fighting + walk-through-wall bug). The tube (which may be wider) encloses
    /// the cut from outside. Fed to `generate_meshes_with_shell_cuts` (mesh) and
    /// `wall_segments_with_shell_cuts` (collision).
    pub fn shell_cuts_for_zone(&self, zi: usize) -> Vec<ShellCut> {
        self.shell_cuts_by(&self.into(), zi, &self.corridor_runs())
    }

    /// The ship's corridors resolved, a broken row left out (the corridors panel shows why). For whoever asks room by
    /// room (`shell_cuts_by`): a corridor over open ground looks at every room, so resolving it again for each room of a
    /// ring with many columns of homes open is that many rooms squared.
    pub fn corridor_runs(&self) -> Vec<CorridorGeom> {
        let index = ZoneIndex::of(self);
        let at = index.on(self);
        self.corridors.iter().filter_map(|c| self.corridor_geometry_by(&at, c).ok()).collect()
    }

    /// `shell_cuts_for_zone`, by the ship's `corridor_runs`, for whoever asks it of every room.
    pub fn shell_cuts_by(&self, at: &Zones, zi: usize, runs: &[CorridorGeom]) -> Vec<ShellCut> {
        let Some(zone) = self.zones.get(zi) else {
            return Vec::new();
        };
        let (w, d) = (zone.body.width, zone.body.depth);
        let o = zone.origin_vec();
        let mut cuts = Vec::new();
        for g in runs {
            // Which end of this corridor (if either) lands in zone `zi`. Both mouths share the
            // corridor-owned door size (door_from == door_to since the rework).
            let (end, other) = if g.from_zone_idx == zi {
                (g.end_from, g.end_to)
            } else if g.to_zone_idx == zi {
                (g.end_to, g.end_from)
            } else {
                // NOT an end zone -- but the tube may still CROSS this zone's
                // perimeter (v0.789, operator: "there's still a wall in the
                // corridor"). Zones legitimately overlap in this ship design
                // (his 120x200 m Residential region contains both corridor
                // ends), so any perimeter plane an intervening zone puts across
                // the tube's path gets the same door-sized cut the end mouths
                // get. Collision uses these same cuts, so the passage is
                // walkable too.
                // Open ground beside the walk is entered from a zone open at its end too.
                if g.ground.is_some() {
                    cuts.extend([0, 1].into_iter().filter_map(|end| self.ground_side_cut(zi, g, end)));
                }
                let (dw, dh) = g.door_from;
                // `start`/`end` are the run-axis coordinates of the two mouths.
                let (lo, hi) = (g.start.min(g.end), g.start.max(g.end));
                match g.axis {
                    CorridorAxis::X => {
                        // The door must fit inside this zone's z-span at lat.
                        if g.lat - dw * 0.5 >= o.z && g.lat + dw * 0.5 <= o.z + d {
                            // West face (x = o.x) is edge 3; east face (x = o.x + w) is edge 1.
                            for (plane, edge, at) in [
                                (o.x, 3usize, d - ((g.lat - o.z) + dw * 0.5)),
                                (o.x + w, 1, (g.lat - o.z) - dw * 0.5),
                            ] {
                                if plane > lo + 0.01 && plane < hi - 0.01 {
                                    cuts.push(ShellCut {
                                        edge,
                                        at,
                                        width: dw,
                                        base: g.floor_y - o.y,
                                        height: dh.min(zone.body.height),
                                    });
                                }
                            }
                        }
                    }
                    CorridorAxis::Z => {
                        if g.lat - dw * 0.5 >= o.x && g.lat + dw * 0.5 <= o.x + w {
                            // North face (z = o.z) is edge 0; south face (z = o.z + d) is edge 2.
                            for (plane, edge, at) in [
                                (o.z, 0usize, (g.lat - o.x) - dw * 0.5),
                                (o.z + d, 2, w - ((g.lat - o.x) + dw * 0.5)),
                            ] {
                                if plane > lo + 0.01 && plane < hi - 0.01 {
                                    cuts.push(ShellCut {
                                        edge,
                                        at,
                                        width: dw,
                                        base: g.floor_y - o.y,
                                        height: dh.min(zone.body.height),
                                    });
                                }
                            }
                        }
                    }
                }
                continue;
            };
            cuts.push(end_mouth_cut(o, w, d, zone.body.height, g, end, other));
        }
        let joins: Vec<ShellCut> = self.open_span_joins_by(at, zi).into_iter().map(|(_, c)| c).collect();
        cuts.extend(self.way_onward_cuts(zi, &joins));
        cuts.extend(joins);
        // Through the room the home shares with the one behind it, which is no zone (joined.rs).
        cuts.extend((zone.id == HOME_ZONE_ID).then(|| crate::joined::line_cut(&zone.body)).flatten());
        cuts.extend(self.platform_edge_cuts(zi));
        cuts.extend(self.lowest_floor_cuts(zi));
        cuts
    }

    /// Where zone `zi`'s OPEN SPANS meet another zone's (2026-11-13, `home_structure::OpenSpan`):
    /// two boxes touching face to face on one deck, each open over the same stretch of that face,
    /// are joined there for the walk, the stretch cut through both shells' walking line from the
    /// floor to the lower roof. So the row houses' green, its alleys and its street join one
    /// another with no corridor, and a household's own yard (its home is the zone "home" here)
    /// joins the green behind it. A neighbour's plot is not a zone, so nothing is ever cut into
    /// it: its lawn is seen across the line and never walked onto. "One deck" is floors a step apart
    /// or nearer (`wall_collision::STEP_UP_M`, 2026-12-18): on the generated ring the floor curves
    /// up between cells, so the street of a shared place two cells round stands 0.24 m over the
    /// spine it meets, and a person steps up onto it (crates/humanity-ship/src/ring_plots.rs). A span
    /// whose line is marked by more than a step (a fence, a front wall: `OpenSpan::height`) joins
    /// nothing: the walk keeps its line and goes round (BUG-687).
    pub fn open_span_cuts(&self, zi: usize) -> Vec<ShellCut> {
        let mut joins: Vec<ShellCut> = self.open_span_joins(zi).into_iter().map(|(_, c)| c).collect();
        joins.extend(self.way_onward_cuts(zi, &joins));
        joins
    }

    /// A street of the ring ends where its last open home does, and the ring's own paving goes on past it, all the
    /// way round (`floor`): both ends of every street and of Main Street are open to the walk. Until 2026-12-23 a
    /// wall nobody could see stood there. And so is the long side of a cross path that no open street comes to (`joins`:
    /// where other zones open this one): the streets come to the last one from the homes' side alone, and go on past it
    /// on the paving (BUG-797).
    fn way_onward_cuts(&self, zi: usize, joins: &[ShellCut]) -> Vec<ShellCut> {
        let Some(b) = self.floor.and(self.zones.get(zi)).filter(|z| z.purpose == crate::ring_plots::STREET_PURPOSE).map(|z| &z.body) else { return Vec::new() };
        let (ends, width) = if b.depth > b.width { ([0, 2], b.width) } else { ([1, 3], b.depth) };
        let sides = [0, 2].into_iter().filter(|e| b.width >= b.depth && joins.iter().all(|j| j.edge != *e));
        ends.into_iter().map(|e| (e, width)).chain(sides.map(|e| (e, b.width))).map(|(edge, width)| ShellCut { edge, at: 0.0, width, base: 0.0, height: b.height }).collect()
    }

    /// How far it is right round the ring's floor, metres; None on a ship with no such floor.
    pub fn round_m(&self) -> Option<f32> {
        self.floor.map(|f| f.round_m() as f32)
    }

    /// `open_span_cuts` with the zone on the far side of each cut (its index), for what lists the
    /// ship's ways through (crates/humanity-ship/src/door_points.rs).
    pub fn open_span_joins(&self, zi: usize) -> Vec<(usize, ShellCut)> {
        self.open_span_joins_by(&self.into(), zi)
    }

    /// `open_span_joins`, for whoever asks it of every room (`ZoneIndex`).
    pub fn open_span_joins_by(&self, at: &Zones, zi: usize) -> Vec<(usize, ShellCut)> {
        let Some(z) = self.zones.get(zi) else { return Vec::new() };
        if z.body.open_shell.is_empty() || self.is_away_home(zi) {
            return Vec::new();
        }
        let (o, w, d) = (z.origin, z.body.width, z.body.depth);
        let mut out = Vec::new();
        for (zj, less) in self.zones_beside(at, o, (w, d)) {
            let other = &self.zones[zj];
            if zj == zi || other.body.open_shell.is_empty() || self.is_away_home(zj) {
                continue;
            }
            let oo = (other.origin.0, other.origin.1, other.origin.2 + less);
            out.extend(steps_across((&z.body, o), (&other.body, oo)).into_iter().map(|(mine, _)| (zj, mine)));
        }
        out
    }

    /// How much less the z of what stands beside `o`, `d` metres deep, may be than it is counted from there: 0, and near the line half way
    /// round a ring, where its numbers start again (`Floor::nearest_z`; at a plate's edge no more than one plate from there), the whole
    /// way round too.
    pub(crate) fn round_less(&self, o: (f32, f32, f32), d: f32) -> impl Iterator<Item = f32> {
        let round = self.round_m().filter(|r| (o.2 + d).max(-o.2) > r / 2.0 - LINE_REACH_M);
        [Some(0.0), round.map(|r| r.copysign(o.2))].into_iter().flatten()
    }

    /// The zones at or beside the box at `o`, `size` metres (x, z), each with `round_less`.
    pub(crate) fn zones_beside(&self, at: &Zones, o: (f32, f32, f32), (w, d): (f32, f32)) -> Vec<(usize, f32)> {
        self.round_less(o, d).flat_map(|less| at.near([o.0, o.2 - less, o.0 + w, o.2 + d - less]).into_iter().map(move |zj| (zj, less))).collect()
    }

    /// Every corridor door-mouth plane in world space (corridor door panels, v0.795): both tube
    /// ends + any intervening-zone perimeter crossings -- exactly the planes `shell_cuts_for_zone`
    /// opens apertures through, with the same predicates and clamps (keep the two in lockstep; see
    /// `CorridorMouth`). `ship::door_panels::corridor_panel_placements` builds the sliding door
    /// pair from each mouth; mesh + collision keep consuming the per-zone cuts unchanged.
    pub fn corridor_mouths(&self) -> Vec<CorridorMouth> {
        let mut out = Vec::new();
        for c in &self.corridors {
            let Ok(g) = self.corridor_geometry(c) else {
                continue; // a broken row gets no doors (mesh + collision skip it too)
            };
            out.extend(self.tube_mouths(&g));
        }
        out
    }

    /// One resolved tube's door mouths (`corridor_mouths`, for each of the ship's corridors; and
    /// a neighbour's corridor, crates/humanity-ship/src/neighbours.rs `neighbour_mouths`, whose doors open only
    /// for the other players): its two end mouths and any intervening-zone crossings. A walk over
    /// open ground (`OpenGround`) has none: a door standing alone on a lawn shuts nothing.
    pub fn tube_mouths(&self, g: &CorridorGeom) -> Vec<CorridorMouth> {
        let mut out = Vec::new();
        if g.ground.is_some() {
            return out;
        }
        {
            // Where THIS corridor's mouths start, for the coincident-plane dedup below (two
            // separate corridors may legitimately share a plane at different lats).
            let first = out.len();
            let (dw, dh) = g.door_from;
            // The two end mouths, on the zones' facing perimeter planes.
            for plane in [g.start, g.end] {
                out.push(CorridorMouth {
                    axis: g.axis,
                    plane,
                    lat: g.lat,
                    floor_y: g.floor_y,
                    door: (dw, dh),
                });
            }
            // Intervening-zone crossings (the v0.789 shell-cut case: a big region zone overlapping
            // the run puts its own perimeter across the tube): a perimeter plane STRICTLY between
            // the two end mouths, with the whole door inside that zone's span across the run.
            for (zi, zone) in self.zones.iter().enumerate() {
                if zi == g.from_zone_idx || zi == g.to_zone_idx {
                    continue;
                }
                let o = zone.origin_vec();
                let (w, d) = (zone.body.width, zone.body.depth);
                let (lo, hi) = (g.start.min(g.end), g.start.max(g.end));
                // The zone's two candidate perimeter planes on the run axis + whether the door
                // mouth fits inside its span on the axis ACROSS the run (same test the cut does).
                let (planes, fits) = match g.axis {
                    CorridorAxis::X => (
                        [o.x, o.x + w],
                        g.lat - dw * 0.5 >= o.z && g.lat + dw * 0.5 <= o.z + d,
                    ),
                    CorridorAxis::Z => (
                        [o.z, o.z + d],
                        g.lat - dw * 0.5 >= o.x && g.lat + dw * 0.5 <= o.x + w,
                    ),
                };
                if !fits {
                    continue;
                }
                for plane in planes {
                    // Strictly inside the run (an end-coincident plane already has its end mouth),
                    // and deduped against this corridor's other mouths: two intervening zones with
                    // COPLANAR faces across the tube must not stack two door pairs in one aperture
                    // (z-fighting panels). The shell cuts don't dedup -- each zone cuts its OWN
                    // shell -- but the doors live in the shared world aperture, so one pair serves.
                    if plane > lo + 0.01
                        && plane < hi - 0.01
                        && !out[first..].iter().any(|m| (m.plane - plane).abs() < 0.01)
                    {
                        out.push(CorridorMouth {
                            axis: g.axis,
                            plane,
                            lat: g.lat,
                            floor_y: g.floor_y,
                            door: (dw, dh.min(zone.body.height)),
                        });
                    }
                }
            }
        }
        out
    }

    /// Drop corridor rows that no longer resolve (a referenced zone was deleted/renamed, or an
    /// edit dragged the boxes to overlap / the mouth out of the shared span). Returns how many
    /// were dropped. Called by the engine's
    /// SAVE path so a written ship_structure.ron ALWAYS re-loads (`validate` rejects the whole file
    /// on a bad corridor); LIVE editing deliberately keeps invalid rows (mesh + collision skip
    /// them, the corridors panel shows the error) so a transient misalignment while dragging a
    /// zone origin does not silently destroy the row.
    pub fn prune_invalid_corridors(&mut self) -> usize {
        let bad: Vec<usize> = self
            .corridors
            .iter()
            .enumerate()
            .filter_map(|(i, c)| {
                self.corridor_geometry(c).err().map(|e| {
                    log::warn!(
                        "ship_structure: dropping corridor {i} ({} -> {}): {e}",
                        c.from_zone,
                        c.to_zone
                    );
                    i
                })
            })
            .collect();
        for i in bad.iter().rev() {
            self.corridors.remove(*i);
        }
        bad.len()
    }

    /// Index of the "home" zone (the player's own allotment): the zone with id "home", else zone 0.
    /// Deterministic fallback so a hand-renamed file still resolves somewhere stable.
    pub fn home_zone_index(&self) -> usize {
        self.zones.iter().position(|z| z.id == "home").unwrap_or(0)
    }

    /// Where the player stands on world entry: the home zone's authored spawn point at eye
    /// height (1.7 m), in ship metres. The authored point is home-local, so it rides the home's
    /// origin, which is its plot's (before increment 1a it was used as a ship position as it
    /// stood, which only worked because the one home sat at the origin). None when the home
    /// declares no spawn.
    pub fn home_spawn_world(&self) -> Option<Vec3> {
        let home = self.zones.get(self.home_zone_index())?;
        Some(spawn_at(home.origin, home.body.spawn?))
    }

    /// The plot the home was assembled at (None for a ship file on its own).
    pub fn home_plot(&self) -> Option<&Plot> {
        // A home put away stands on no plot (`put_home_away`).
        let a = self.home.as_ref().filter(|a| !a.away)?;
        let here = |p: &&Plot| p.id == a.plot;
        self.plots.get(a.plot_at).filter(here).or_else(|| self.plots.iter().find(here))
    }

    /// Where the holder of `plot` arrives with `design` on it (increment 1b): the design's spawn
    /// at the plot's origin, exactly what `home_spawn_world` gives once that design is assembled
    /// there; the middle of the plot at eye height when the design declares no spawn. The relay
    /// spawns the player here and the game puts its camera here, from this one function.
    pub fn plot_spawn(plot: &Plot, design: &HomeDesign) -> Vec3 {
        let (x, z) = design.body.spawn.unwrap_or_else(|| plot_middle(plot.size));
        plot.home_to_ship(Vec3::new(x, SPAWN_EYE_HEIGHT_M, z))
    }

    /// Where this player's own home is entered, in the x and z metres of its own file: what the game
    /// sends in `game_join` (`home_spawn`) so the relay spawns them at their OWN door
    /// (`PlotArrival::arrival`, which turns it on an odd row's plot). The home's own metres because the game does not know its plot until the
    /// welcome, and the home design is the same on any plot. None for a ship that was not
    /// assembled with a home, AND for a home with no authored door: then no door is named and
    /// each side takes the middle of the plot actually handed out (the second review of 1b:
    /// this used to send the middle of the plot the home was built on, which agreed with the
    /// relay only while every plot was the same size).
    pub fn home_arrival_local(&self) -> Option<(f32, f32)> {
        // A home put away names its door as well (increment 2): the door is the design's, and a relay
        // may hand a returning guest a plot.
        let a = self.home.as_ref()?;
        let b = &self.zones.get(self.home_zone_index())?.body;
        b.spawn.map(|at| if a.turned { crate::half_turn::point((b.width, b.depth), at) } else { at })
    }

    /// Where a guest arrives when every plot is held (increment 1b): the Commons (the first
    /// zone whose purpose is "commons"), at its spawn or its middle, at eye height. None for a
    /// ship with no Commons.
    pub fn guest_spawn(&self) -> Option<Vec3> {
        let c = self.zones.iter().find(|z| z.purpose == "commons")?;
        Some(spawn_at(c.origin, c.body.spawn.unwrap_or_else(|| plot_middle((c.body.width, 0.0, c.body.depth)))))
    }

    /// A short fingerprint of the ship FILE (the shared ship, never anyone's home): 16 hex digits
    /// of FNV-1a over its compact RON. The relay sends it in `game_welcome` and the game compares
    /// its own, because positions only agree when everyone has the same ship (increment 1b). It
    /// is taken from the parsed file, so comments and number formatting do not change it, and
    /// from `ship_file()`, so an assembled ship and the file it came from give the same value.
    pub fn ship_hash(&self) -> String {
        let text = ron::ser::to_string(&self.ship_file()).unwrap_or_default();
        format!("{:016x}", fnv1a64(text.as_bytes()))
    }

    /// The zone a machine row of zone `zone_id` stands in, as the placer finds it
    /// (`machines::resolve_zone_rect`: the named zone, else "home", else the first zone): the editor
    /// shows a machine by its `to_ship` and writes one back by its `offset_of`. None on a ship with no
    /// zone.
    pub fn machine_zone(&self, zone_id: &str) -> Option<crate::machines::ZoneRect> {
        self.machine_zone_by(&self.into(), zone_id)
    }

    /// `machine_zone` asked through `by`, which has the zones by their ids: what a frame asks (engine/home_meshes.rs).
    pub fn machine_zone_by(&self, by: &crate::zone_finder::Zones, zone_id: &str) -> Option<crate::machines::ZoneRect> {
        let named = |id: &str| by.index_of(id).map(|zi| self.zone_rect(&self.zones[zi]));
        named(zone_id)
            .or_else(|| self.pod_rect().filter(|p| p.id == zone_id))
            .or_else(|| named("home"))
            .or_else(|| self.zones.first().map(|z| self.zone_rect(z)))
    }

    /// The plot offline play uses: `default_plot`, else the first plot.
    pub fn default_plot_id(&self) -> Option<String> {
        self.default_plot.clone().or_else(|| self.plots.first().map(|p| p.id.clone()))
    }

    /// The plot a home of `kind` goes on when nothing names one (ship homes increment 6: a cabin
    /// save with no place yet): `default_plot` when it is of that kind, else the first plot of that
    /// kind in the file. None when the ship has no plot of that kind.
    pub fn default_plot_of_kind(&self, kind: &str) -> Option<String> {
        let of_kind = |id: &str| self.plots.iter().any(|p| p.id == id && p.kind == kind);
        self.default_plot
            .clone()
            .filter(|d| of_kind(d))
            .or_else(|| self.plots.iter().find(|p| p.kind == kind).map(|p| p.id.clone()))
    }

    /// Index of a zone by id.
    pub fn zone_index(&self, id: &str) -> Option<usize> {
        self.zones.iter().position(|z| z.id == id)
    }

    /// True when ANY zone has a clear/glass roof, or a neighbour's home drawn on a plot does: since
    /// 2026-11-14 a neighbour's glass roof rides the same transparent ceiling buffer
    /// (crates/humanity-ship/src/neighbours.rs `GLASS_DRAWN`). Drives the transparent ceiling pass.
    pub fn any_glass_roof(&self) -> bool {
        self.zones.iter().any(|z| z.body.roof_is_glass())
            || (crate::neighbours::glass_drawn() && self.neighbour_plots().any(|p| HomeDesign::built_in_ref(&p.kind).is_some_and(|d| d.body.roof_is_glass())))
    }

    /// Mint a unique ship-zone id from a base ("zone" -> "zone_2", "zone_3", ...).
    pub fn unique_ship_zone_id(&self, base: &str) -> String {
        if self.zone_index(base).is_none() {
            return base.to_string();
        }
        let mut n = 2usize;
        loop {
            let id = format!("{base}_{n}");
            if self.zone_index(&id).is_none() {
                return id;
            }
            n += 1;
        }
    }

    /// An origin for a NEW zone that is clear of every existing zone: past the furthest +X extent,
    /// with a walking gap, on the ground plane. Deliberately simple (a row of boxes) -- corridor
    /// generation (increment B) is what ties them together.
    pub fn next_free_origin(&self, gap: f32) -> (f32, f32, f32) {
        // Plots count too: a new zone must not land on someone's home.
        let max_x = self
            .zones
            .iter()
            .map(|z| z.origin.0 + z.body.width)
            .chain(self.plots.iter().map(|p| p.origin.0 + p.size.0))
            .fold(0.0_f32, f32::max);
        (max_x + gap.max(0.0), 0.0, 0.0)
    }

    /// Add a new zone: a modest default box (10 x 10 x 3 m, steel shell, the default glass roof)
    /// placed clear of every existing zone. Returns its index.
    pub fn add_zone(&mut self, label: &str, purpose: &str) -> usize {
        let id = self.unique_ship_zone_id("zone");
        let origin = self.next_free_origin(10.0);
        let body: HomeStructure = ron::from_str("(width: 10.0, depth: 10.0, height: 3.0)")
            .expect("the default zone body literal parses");
        self.zones.push(ShipZone {
            id,
            label: label.to_string(),
            purpose: purpose.to_string(),
            origin,
            body,
        });
        self.zones.len() - 1
    }

    /// Remove the zone at `idx`. Refuses the home zone and the last remaining zone (the ship must
    /// always keep the player's home). Corridors referencing the removed zone are dangling, so
    /// they go with it. Returns true if removed.
    pub fn remove_zone(&mut self, idx: usize) -> bool {
        if self.zones.len() <= 1 || idx >= self.zones.len() || idx == self.home_zone_index() {
            return false;
        }
        let removed_id = self.zones[idx].id.clone();
        self.zones.remove(idx);
        self.corridors
            .retain(|c| c.from_zone != removed_id && c.to_zone != removed_id);
        true
    }

    /// Per-zone footprints for machine placement clamping: (zone id, world origin, (w, d, h)), and where
    /// each zone's rows are measured from (`machines::ZoneRect::frame`): the home's trunk, a zone's corner,
    /// and under a home turned half round (half_turn.rs) the pod's far corner, which is its own turned.
    /// Ordered as declared, so `machines::resolve_zone_rect`'s first-zone fallback is deterministic.
    pub fn zone_rects(&self) -> Vec<crate::machines::ZoneRect> {
        self.zones.iter().map(|z| self.zone_rect(z)).chain(self.pod_rect()).collect()
    }

    fn zone_rect(&self, z: &ShipZone) -> crate::machines::ZoneRect {
        let (frame, half_turn) = match &self.home {
            Some(a) if z.id == HOME_ZONE_ID => (a.trunk, a.turned),
            _ => ((0.0, 0.0), false),
        };
        // A shared room lies as far on the plot behind as on the home's own, and its furniture stands in the home's
        // rows (joined.rs): so far over the line, which is at the low x side of a home turned half round.
        let over = if z.id == HOME_ZONE_ID { crate::joined::over_the_line(&z.body) } else { 0.0 };
        let low = if half_turn { over } else { 0.0 };
        crate::machines::ZoneRect {
            id: z.id.clone(),
            origin: (z.origin.0 - low, z.origin.1, z.origin.2),
            size: (z.body.width + over, z.body.depth, z.body.height),
            frame: (frame.0 + low, 0.0, frame.1),
            half_turn,
        }
    }

    /// The household's own pod, by its alias (`HOME_POD_ZONE_ID`). With the home put away there is
    /// none, and its rows clamp into the home, which keeps them while it is away.
    fn pod_rect(&self) -> Option<crate::machines::ZoneRect> {
        let pod = &self.zones[self.home_pod_index()?];
        let half_turn = self.home.as_ref().is_some_and(|a| a.turned);
        let frame = if half_turn { (pod.body.width, 0.0, pod.body.depth) } else { (0.0, 0.0, 0.0) };
        Some(crate::machines::ZoneRect { id: HOME_POD_ZONE_ID.to_string(), frame, half_turn, ..self.zone_rect(pod) })
    }

    /// The index of the pod under the home's plot (`HOME_POD_ZONE_ID`, `ring_plots::pod_zone_id`):
    /// None for a ship with no home on a plot (a ship file on its own, or its home put away) or with
    /// no pods.
    pub fn home_pod_index(&self) -> Option<usize> {
        let a = self.home.as_ref().filter(|a| !a.away)?;
        // Looked for from the end, where `assemble` puts it: it is asked every frame.
        let id = crate::ring_plots::pod_zone_id(&a.plot);
        self.zones.iter().rposition(|z| z.id == id)
    }

    /// World AABB of all zone boxes (min, max) -- the conduit-node clamp bounds. A home put away
    /// is no part of the ship (`put_home_away`).
    pub fn world_bounds(&self) -> (Vec3, Vec3) {
        let mut mn = Vec3::splat(f32::INFINITY);
        let mut mx = Vec3::splat(f32::NEG_INFINITY);
        for (_, z) in self.zones.iter().enumerate().filter(|(zi, _)| !self.is_away_home(*zi)) {
            let o = z.origin_vec();
            mn = mn.min(o);
            mx = mx.max(o + Vec3::new(z.body.width, z.body.height, z.body.depth));
        }
        if self.zones.is_empty() {
            (Vec3::ZERO, Vec3::ZERO)
        } else {
            (mn, mx)
        }
    }

    /// Load from RON. None (with a loud warning + quarantine) only when the file is truly
    /// unusable -- the caller falls back exactly as it did for a broken home_structure.ron.
    ///
    /// RESILIENCE (v0.791, the v0.788-migration lesson): a rejected load silently reverts the
    /// player's ENTIRE ship to the shipped default, which reads as "all my saves are gone".
    /// So a validate failure no longer costs the whole file: unresolvable corridors are
    /// pruned (same rule as save) and every zone is kept. Only a parse error or zone-level
    /// invalidity (duplicate/empty ids -- unreachable through the editor) still falls back,
    /// and then the bad file is QUARANTINED (renamed, never overwritten) so the player's
    /// data stays recoverable instead of being clobbered by the next Save.
    pub fn load(path: &Path) -> Option<Self> {
        let text = std::fs::read_to_string(path).ok()?;
        match Self::parse_ship_file(&text) {
            Ok((s, pruned)) => {
                if let Some(note) = pruned {
                    log::warn!("ship_structure: {} {note}", path.display());
                }
                Some(s)
            }
            Err(why) => {
                quarantine(path, &why);
                None
            }
        }
    }

    /// The ship file's text as `load` reads it, without touching the disk: parsed, validated, and
    /// with unresolvable corridors dropped (then the second value says how many and why). Err says
    /// why the file cannot be used. The live rebuild (src/engine/home_reload.rs) reads a save through
    /// this, so a file caught half-written is refused with its words and never moved aside.
    pub fn parse_ship_file(text: &str) -> Result<(ShipStructure, Option<String>), String> {
        let mut s = ron::from_str::<ShipStructure>(text).map_err(|e| format!("failed to parse: {e}"))?;
        match s.validate() {
            Ok(()) => Ok((s, None)),
            Err(e) => {
                let pruned = s.prune_invalid_corridors();
                s.validate().map_err(|e2| format!("invalid beyond corridor pruning: {e2}"))?;
                Ok((s, Some(format!("had {pruned} unresolvable corridor(s) ({e}); dropped them and kept every zone"))))
            }
        }
    }

    /// The world's ship from a data dir: the generated world ship's places
    /// (`ring_plots::world_ship`, from data/ship/), the same on every computer that has the same
    /// files. Err says why there is no ship.
    pub fn load_ship_file(data_dir: &Path) -> Result<ShipStructure, String> {
        crate::ring_plots::world_ship(data_dir)
    }

    /// The ship a RELAY builds its world from (increment 3 of
    /// docs/design/ship-homes-and-logistics.md: its plots, rooms, crew and stores): the same
    /// generated ship the game stands its home in, so a join names the same ship.
    pub fn ship_for_relay(data_dir: &Path) -> Result<ShipStructure, String> {
        Self::load_ship_file(data_dir)
    }

    /// Put a home design on a plot of this ship file: the design's body becomes zone `home` at
    /// the plot's origin (first in the zone list, as the home always was), the plot's door
    /// becomes the home's corridor (first in the corridor list, so it keeps the id
    /// `corridor_0`), the ship's home pod stands under it (last in the zone list), and the result is validated. Refused, with the reason: a ship file that
    /// already holds a home, an unknown plot, a design of another kind, a body bigger than the
    /// plot, or a plot door that does not meet the design's door point. The design is as its file has it;
    /// on an odd row's plot it is turned half round here (half_turn.rs).
    pub fn assemble(mut self, design: HomeDesign, plot_id: &str) -> Result<ShipStructure, String> {
        if self.zone_index(HOME_ZONE_ID).is_some() {
            return Err(format!(
                "the ship file has a zone named '{HOME_ZONE_ID}'; homes live in {HOME_DESIGNS_DIR}/ and go on plots (increment 1a)"
            ));
        }
        if self.corridors.iter().any(|c| c.from_zone == HOME_ZONE_ID || c.to_zone == HOME_ZONE_ID) {
            return Err(format!("the ship file has a corridor to '{HOME_ZONE_ID}'; a plot's door makes that corridor"));
        }
        let plot_at = self.plots.iter().position(|p| p.id == plot_id).ok_or_else(|| format!("the ship has no plot '{plot_id}'"))?;
        let plot = self.plots[plot_at].clone();
        if plot.kind != design.kind {
            return Err(format!("plot '{}' takes a {} home, not a {}", plot.id, plot.kind, design.kind));
        }
        design_fits_plot(&design, &plot)?;
        let turned = plot.half_turn();
        let design = if turned { design.half_turned() } else { design };
        let b = &design.body;
        let lat = design.door_lat(plot.origin)?;
        if (lat - plot.door.lat).abs() > OVERLAP_EPS {
            return Err(format!(
                "plot '{}' door lat {} does not meet the {} design's door at local {:?}, which needs lat {lat}",
                plot.id, plot.door.lat, design.kind, design.door
            ));
        }
        // The corridor must leave the home THROUGH the design's door, not through another wall
        // that happens to share its lat: a plot east of its street, with the door in the home's
        // east wall, gives the right lat but a corridor that cuts the west wall, into whatever
        // room is there, while the real door opens onto nothing (the critic's review of 1a).
        // So the tube's home-end mouth must be the door point itself, in ship metres.
        if let Some(to_idx) = self.zone_index(&plot.door.zone) {
            let home_box = EndBox::of_body(Vec3::new(plot.origin.0, plot.origin.1, plot.origin.2), b);
            let row = plot.door.corridor_from(HOME_ZONE_ID);
            if let Ok(g) = tube_between(home_box, EndBox::of_zone(&self.zones[to_idx]), &row, 0, to_idx) {
                let door = (plot.origin.0 + design.door.0, plot.origin.2 + design.door.1);
                if (g.end_from.x - door.0).abs() > OVERLAP_EPS || (g.end_from.z - door.1).abs() > OVERLAP_EPS {
                    return Err(format!(
                        "plot '{}' door corridor to '{}' leaves the home at ({:.1}, {:.1}), not through the {} design's door at ({:.1}, {:.1})",
                        plot.id, plot.door.zone, g.end_from.x, g.end_from.z, design.kind, door.0, door.1
                    ));
                }
            }
        }
        self.zones.insert(
            0,
            ShipZone {
                id: HOME_ZONE_ID.to_string(),
                label: "Player Home".to_string(),
                purpose: "residence".to_string(),
                origin: plot.origin,
                body: design.body,
            },
        );
        self.corridors.insert(0, plot.door.corridor_from(HOME_ZONE_ID));
        let onto_the_garden = self.main_street_walk();
        self.corridors.extend(onto_the_garden);
        // The pod under it, after the shared places, so a guest still arrives in the first of them.
        self.zones.extend(self.pod.as_ref().map(|pod| pod.under(&plot)));
        self.home = Some(HomeAssembly { plot: plot.id.clone(), plot_at, kind: design.kind, turned, door: design.door, trunk: design.trunk, away: false, berth: design.berth, spots: design.spots });
        self.validate()?;
        Ok(self)
    }

    /// This assembled ship with its home PUT AWAY (increment 2): the player is a guest here, with
    /// no plot of this ship, so their home stands on none. The ship file, plus the home design as
    /// zone `home` at `HOME_AWAY_ORIGIN`, with no door corridor. Every other system keeps the home
    /// it knows (the machines' zone, the save's frame, the editor's zone index): it is moved, not
    /// taken away, and comes back onto a plot through `assemble`. None for a ship that was not
    /// assembled with a home, or whose home is already away.
    pub fn put_home_away(&self) -> Option<ShipStructure> {
        let a = self.home.as_ref().filter(|a| !a.away)?;
        let body = self.zones.iter().find(|z| z.id == HOME_ZONE_ID)?.body.clone();
        let mut ship = self.ship_file();
        ship.zones.insert(
            0,
            ShipZone {
                id: HOME_ZONE_ID.to_string(),
                label: "Player Home".to_string(),
                purpose: "residence".to_string(),
                origin: HOME_AWAY_ORIGIN,
                body,
            },
        );
        ship.home = Some(HomeAssembly { plot: String::new(), plot_at: 0, kind: a.kind.clone(), turned: a.turned, door: a.door, trunk: a.trunk, away: true, berth: a.berth, spots: a.spots.clone() });
        ship.validate().ok()?;
        Some(ship)
    }

    /// True while the home is put away (`put_home_away`).
    pub fn home_is_away(&self) -> bool {
        self.home.as_ref().is_some_and(|a| a.away)
    }

    /// True for the zone at `zi` when it is a home put away: not drawn, walked into, lit or
    /// wrapped by the hull (`put_home_away`).
    pub fn is_away_home(&self, zi: usize) -> bool {
        self.home_is_away() && self.zones.get(zi).is_some_and(|z| z.id == HOME_ZONE_ID)
    }

    /// The plots this game draws as its NEIGHBOURS' (increment 2): every plot but the one its home
    /// stands on (all of them while the home is away, or for a ship file on its own), and never a
    /// plot that one sits inside (its block) or that sits inside it: a neighbour drawn there would
    /// put a default shell over the home, or one inside it (increment 2 review, finding 7; plots
    /// may nest, `Plot::parent`, which `validate` allows).
    pub fn neighbour_plots(&self) -> impl Iterator<Item = &Plot> {
        let own = self.home.as_ref().filter(|a| !a.away).map(|a| a.plot.as_str());
        // Your own plot and every one it stands in; hardly a plot stands in another, so the rest are asked little.
        let parent = |id: &str| self.plots.iter().find(|p| p.id == id).and_then(|p| p.parent.as_deref());
        let holds: Vec<&str> = std::iter::successors(own, |id| parent(*id)).take(self.plots.len() + 1).collect();
        self.plots.iter().filter(move |p| match own {
            None => true,
            Some(o) => !holds.contains(&p.id.as_str()) && (p.parent.is_none() || !self.is_self_or_ancestor(o, &p.id)),
        })
    }

    /// The spot on the floor the homes that stand are the nearest to, ship metres (x, z): where the game last said you
    /// are (`around`); else the middle of your own plot, or, with no home, of the ship's first.
    pub fn stands_round(&self) -> (f32, f32) {
        let middle = |p: &Plot| (p.origin.0 + p.size.0 / 2.0, p.origin.2 + p.size.2 / 2.0);
        self.around.or_else(|| self.home_plot().or(self.plots.first()).map(middle)).unwrap_or_default()
    }

    /// How far `at`, a spot on the floor (x, z), is from a plot's own ground, squared, round the ring whichever way is
    /// the shorter: nothing on it.
    pub fn off_plot(&self, p: &Plot, at: (f32, f32)) -> f32 {
        let past = |lo: f32, size: f32, v: f32| (lo - v).max(v - lo - size).max(0.0);
        let round = self.floor.map_or(0.0, |f| f.round_m() as f32);
        let x = past(p.origin.0, p.size.0, at.0);
        let z = [-round, 0.0, round].map(|way| past(p.origin.2, p.size.2, at.1 + way)).into_iter().fold(f32::MAX, f32::min);
        x * x + z * z
    }

    /// The neighbours' plots that stand as themselves (`stand`, home_cells.rs), in the ship's order: every open plot (`open`),
    /// and the few homes and the few parks and commons nearest to where you are (`stands_round`). Everything else on the ring
    /// is a copy (plot_copies.rs). All of them on a ship that says no number.
    pub fn standing_neighbours(&self) -> Vec<&Plot> {
        self.standing_from(self.stands_round())
    }

    /// `standing_neighbours` for somebody at `at`, a spot on the floor, ship metres (x, z).
    pub fn standing_from(&self, at: (f32, f32)) -> Vec<&Plot> {
        let all: Vec<&Plot> = self.neighbour_plots().collect();
        let Some(few) = self.stand else { return all };
        // Nearest first, two as near by the ship's order. Which kind a plot is stands in its name alone, and every picture asks this
        // (engine/plot_copies.rs): so only the names of the nearest are read, as many as it takes, not those of the whole ring.
        let mut near: Vec<(f32, usize)> = all.iter().enumerate().map(|(i, p)| (self.off_plot(p, at), i)).collect();
        let order = |a: &(f32, usize), b: &(f32, usize)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
        let (mut homes, mut shared) = (few.homes, few.shared);
        let (mut from, mut some) = (0, 4 * (few.homes + few.shared) + 1);
        let mut stands: Vec<usize> = Vec::new();
        while homes + shared > 0 && from < near.len() {
            let to = (from + some).min(near.len());
            if to < near.len() {
                near[from..].select_nth_unstable_by(to - from, order);
            }
            near[from..to].sort_unstable_by(order);
            for &(_, i) in &near[from..to] {
                let left = if crate::ring_plots::shared_cell_plot(&all[i].id).is_some() { &mut shared } else { &mut homes };
                if *left > 0 {
                    *left -= 1;
                    stands.push(i);
                }
            }
            (from, some) = (to, some * 4);
        }
        // An open one stands however far, and one of the few does not stand for two.
        if !self.open.plots.is_empty() {
            stands.extend(all.iter().enumerate().filter(|(_, p)| self.open.plots.contains(&p.id)).map(|(i, _)| i));
        }
        stands.sort_unstable();
        stands.dedup();
        stands.into_iter().map(|i| all[i]).collect()
    }

    /// The plots something stands on in this game: your own home's, and `standing_neighbours`.
    pub fn standing_plots(&self) -> Vec<&Plot> {
        self.home_plot().into_iter().chain(self.standing_neighbours()).collect()
    }

    /// The plots besides their own whose houses let this player in: the open ones (`open`, a household permit's) and every park and
    /// commons (`ring_plots::shared_cell_plot`), which is everyone's.
    pub fn plots_open_to_me(&self) -> std::collections::BTreeSet<String> {
        let shared = self.plots.iter().filter(|p| crate::ring_plots::shared_cell_plot(&p.id).is_some());
        self.open.plots.iter().cloned().chain(shared.map(|p| p.id.clone())).collect()
    }

    /// The plots this player walks onto besides their own: those (`plots_open_to_me`), and every home that stands as itself
    /// (`standing_neighbours`), whose garden is for everybody to walk through (docs/design/who-may-come-in.md, section 4). A home
    /// farther off is a copy, and stands by the time anybody is there.
    pub fn plots_walked_onto(&self) -> std::collections::BTreeSet<String> {
        self.plots_open_to_me().into_iter().chain(self.standing_neighbours().into_iter().map(|p| p.id.clone())).collect()
    }

    /// TESTS ONLY: this ship with a wall along every zone's open edges, so every front walk is a tube
    /// with doors again: on the shipped ship each one crosses open ground (`OpenGround`).
    #[cfg(any(test, feature = "test-support"))]
    pub fn with_walled_streets(mut self) -> ShipStructure {
        for z in self.zones.iter_mut().filter(|z| z.id != HOME_ZONE_ID) {
            z.body.open_shell.clear();
        }
        self
    }

    /// The tube a plot's door corridor makes from a home of `design` (as its file has it) standing on it (the home's
    /// box at the plot's origin, turned on an odd row's, as `assemble` puts it), or from the plot's own box when no design
    /// is given. A neighbour's corridor is drawn from this (crates/humanity-ship/src/neighbours.rs), and the rig's
    /// door points are read off it (crates/humanity-ship/src/door_points.rs), so neither re-does the corridor
    /// rules.
    pub fn plot_door_tube(&self, plot: &Plot, design: Option<&HomeDesign>) -> Result<CorridorGeom, String> {
        self.plot_door_tube_by(&self.into(), plot, design)
    }

    /// `plot_door_tube`, for whoever asks it of every plot (`ZoneIndex`).
    pub fn plot_door_tube_by(&self, at: &Zones, plot: &Plot, design: Option<&HomeDesign>) -> Result<CorridorGeom, String> {
        let to_idx = at.index_of(&plot.door.zone).ok_or_else(|| format!("unknown zone '{}'", plot.door.zone))?;
        let design = design.map(|d| d.on(plot));
        let from = match &design {
            Some(d) => EndBox::of_body(Vec3::new(plot.origin.0, plot.origin.1, plot.origin.2), &d.body),
            None => plot.end_box(),
        };
        let to = &self.zones[to_idx];
        let mut g = tube_between(from, EndBox::of_zone(to), &plot.door.corridor_from(&plot.id), usize::MAX, to_idx)?;
        if let Some(d) = &design {
            g.ground = self.open_ground(at, &g, (&d.body, plot.origin), (&to.body, to.origin));
        }
        Ok(g)
    }

    /// The ship file plus the home design of `plot`'s kind on `plot` (the ship's default plot
    /// when None), the home read from `data_dir` disk first: this player's OWN home. The world
    /// load does not call this: it builds on the plot remembered for the server, offline play
    /// included (engine/home_plot.rs `assemble_for_boot`, which calls `assemble_from`). A test
    /// that means the SHIPPED ship calls `load_and_assemble_shipped`: in a repo checkout
    /// data/homes/<kind>.ron is the developer's own home, which an editor Save rewrites.
    pub fn load_and_assemble(data_dir: &Path, plot: Option<&str>) -> Result<ShipStructure, String> {
        Self::assemble_from(Self::load_ship_file(data_dir)?, data_dir, plot)
    }

    /// TESTS ONLY: the ship file from `data_dir` with the SHIPPED design of `plot`'s kind on
    /// `plot` (`HomeDesign::built_in`, data/homes/shipped/), the ship as a newcomer boots it.
    /// Never data/homes/<kind>.ron, which in a repo checkout is the developer's own home: tests
    /// that read it as the default turned red after an editor Save there (the final review of
    /// ship homes increment 2).
    #[cfg(any(test, feature = "test-support"))]
    pub fn load_and_assemble_shipped(data_dir: &Path, plot: Option<&str>) -> Result<ShipStructure, String> {
        let ship = Self::load_ship_file(data_dir)?;
        let (plot_id, kind) = ship.plot_and_kind(plot)?;
        let design = HomeDesign::built_in(&kind).ok_or_else(|| format!("no {kind} home design is built in"))?;
        ship.assemble(design, &plot_id)
    }

    /// `load_and_assemble` on a ship file already loaded: the home design of `plot`'s kind (from
    /// `data_dir`, disk first) on `plot`, the default plot when None. The world load falls back to
    /// it when the live save's own home cannot be built (engine/home_plot.rs `assemble_for_boot`).
    pub fn assemble_from(ship: ShipStructure, data_dir: &Path, plot: Option<&str>) -> Result<ShipStructure, String> {
        let (plot_id, kind) = ship.plot_and_kind(plot)?;
        let design = HomeDesign::load(data_dir, &kind)?;
        ship.assemble(design, &plot_id)
    }

    /// `assemble_from` with the player's OWN design (2026-10-04, engine/own_home.rs: a home built
    /// outside the Dev mode is kept in the character's save, not in data/homes/): when `own` is of
    /// the plot's kind and goes on the plot, it is the home; otherwise, or without one, the design
    /// file's is, with a log line saying why the own one was passed over.
    pub fn assemble_from_own(
        ship: ShipStructure,
        data_dir: &Path,
        plot: Option<&str>,
        own: Option<&HomeDesign>,
    ) -> Result<ShipStructure, String> {
        if let Some(design) = own {
            let (plot_id, kind) = ship.plot_and_kind(plot)?;
            if design.kind == kind {
                match ship.clone().assemble(design.clone(), &plot_id) {
                    Ok(assembled) => return Ok(assembled),
                    Err(e) => log::warn!(
                        "your own {kind} home does not go on plot {plot_id} ({e}); the {kind} design file is used instead"
                    ),
                }
            } else {
                log::warn!("your own home is a {} and plot {plot_id} takes a {kind}; the {kind} design file is used", design.kind);
            }
        }
        Self::assemble_from(ship, data_dir, plot)
    }

    /// `plot` (the default plot when None) and the kind of home it takes.
    fn plot_and_kind(&self, plot: Option<&str>) -> Result<(String, String), String> {
        let plot_id = match plot {
            Some(p) => p.to_string(),
            None => self.default_plot_id().ok_or_else(|| "the ship file lists no plots".to_string())?,
        };
        let kind = self
            .plots
            .iter()
            .find(|p| p.id == plot_id)
            .map(|p| p.kind.clone())
            .ok_or_else(|| format!("the ship has no plot '{plot_id}'"))?;
        Ok((plot_id, kind))
    }

    /// The home design this assembled ship carries, as its file has it: the `home` zone's body with the
    /// kind and door point it was assembled from, turned back when it stands turned half round. None for a
    /// ship that was not assembled.
    pub fn home_design(&self) -> Option<HomeDesign> {
        let a = self.home.as_ref()?;
        let z = self.zones.iter().find(|z| z.id == HOME_ZONE_ID)?;
        let stands = HomeDesign { kind: a.kind.clone(), door: a.door, trunk: a.trunk, berth: a.berth, spots: a.spots.clone(), body: z.body.clone() };
        Some(if a.turned { stands.half_turned() } else { stands })
    }

    /// The assembled home's berth (`HomeDesign::berth`, BUG-578), home-local; None for a ship with
    /// no home or a design with none.
    pub fn home_berth(&self) -> Option<HomeBerth> {
        let (home, b) = self.home.as_ref().and_then(|h| Some((h, h.berth?)))?;
        if !home.turned {
            return Some(b);
        }
        // As it stands, turned back.
        let body = &self.zones.get(self.home_zone_index())?.body;
        let at = |p| crate::half_turn::point((body.width, body.depth), p);
        Some(HomeBerth { from: at(b.from), to: at(b.to), ..b })
    }

    /// Where vehicles of these sizes, (length, width) metres each, park at the home's berth: each
    /// centre in ship metres on the home's floor, and its yaw (`HomeBerth::spots`), wherever the home
    /// stands, on a plot or put away. Empty with no berth.
    pub fn home_berth_spots(&self, sizes: &[(f32, f32)]) -> Vec<(Vec3, f32)> {
        // As it stands beside the home: turned with it.
        let Some(berth) = self.home.as_ref().and_then(|h| h.berth) else { return Vec::new() };
        let Some(home) = self.zones.iter().find(|z| z.id == HOME_ZONE_ID) else { return Vec::new() };
        let o = home.origin_vec();
        berth.spots(sizes).into_iter().map(|(x, z, yaw)| (o + Vec3::new(x, 0.0, z), yaw)).collect()
    }

    /// True when corridor `c` is the assembled home's own corridor: the one its plot's door makes.
    /// It is rebuilt from the plot on every load, so the editor offers no delete, no create and
    /// no mouth handle for it; Dev changes it through the plot (`move_plot`, `set_plot_door_zone`).
    pub fn is_plot_door(&self, c: &ShipCorridor) -> bool {
        self.home.is_some() && (c.from_zone == HOME_ZONE_ID || c.to_zone == HOME_ZONE_ID)
    }

    /// After a Dev edit of the plot the home was assembled at, put the home back on it: the home
    /// zone stands at the plot's origin and its corridor is the plot's door again, first in the
    /// list as `assemble` puts it. A no-op on a ship that was not assembled.
    pub fn sync_home_to_plot(&mut self) {
        let Some(plot) = self.home_plot().cloned() else { return };
        if let Some(z) = self.zones.iter_mut().find(|z| z.id == HOME_ZONE_ID) {
            z.origin = plot.origin;
        }
        self.corridors.retain(|c| c.from_zone != HOME_ZONE_ID && c.to_zone != HOME_ZONE_ID);
        self.corridors.insert(0, plot.door.corridor_from(HOME_ZONE_ID));
        let onto_the_garden = self.main_street_walk();
        self.corridors.extend(onto_the_garden);
    }

    /// The home's second front walk, last in the list: on an odd row before Main Street or another cross path the garden's end is
    /// on that path (half_turn.rs), a verge away, and it is walked onto from there as from its own (`OpenGround`). None where that end
    /// is not open its whole width (the far end of the home is a fence and the warm glass's own wall: until 2026-12-24 that glass, on a
    /// line the design leaves open, was taken for a way in from Main Street), or touches the paving (the even rows past it,
    /// `open_span_joins`), or is nowhere near.
    fn main_street_walk(&self) -> Option<ShipCorridor> {
        let home = self.zones.iter().find(|z| z.id == HOME_ZONE_ID)?;
        // The path beside it: no more than a verge past one end of the home.
        let beside = |z: &ShipZone| {
            let apart = (z.origin.2 - home.origin.2 - home.body.depth).max(home.origin.2 - z.origin.2 - z.body.depth);
            (z.id == crate::ring_plots::SPINE_ID || crate::ring_plots::avenue_number(&z.id).is_some()) && apart < 2.0
        };
        let spine = self.zones.iter().find(|z| beside(z))?;
        let walk = ShipCorridor {
            from_zone: HOME_ZONE_ID.to_string(),
            to_zone: spine.id.clone(),
            lat: home.origin.0 + home.body.width * 0.5,
            width: default_corridor_width(),
            door_width: default_corridor_door_width(),
            door_height: default_corridor_door_height(),
            glass_top: false,
        };
        let g = tube_between(EndBox::of_zone(home), EndBox::of_zone(spine), &walk, 0, 0).ok().filter(|g| g.axis == CorridorAxis::Z)?;
        let ground = self.open_ground(&self.into(), &g, (&home.body, home.origin), (&spine.body, spine.origin))?;
        (ground.hi - ground.lo > home.body.width - OVERLAP_EPS).then_some(walk)
    }

    /// Move plot `id` to `origin` (the Dev Plots panel). Its door moves with it: the door point is
    /// fixed in the home design, so the corridor's lat shifts by the move along the axis across
    /// the run (z for a door in an east or west wall, x for a north or south one). Moving the plot
    /// the home stands on moves the home, its corridor, its machines and its spawn
    /// (`sync_home_to_plot`; machine offsets are zone-local). False for an unknown plot. The
    /// result may not validate (an overlap, a door that no longer reaches its zone); the panel
    /// shows why and the save refuses to write such a ship.
    pub fn move_plot(&mut self, id: &str, origin: (f32, f32, f32)) -> bool {
        let Some(i) = self.plots.iter().position(|p| p.id == id) else { return false };
        let old = self.plots[i].origin;
        // Which axis the lat lives on: from this ship's home design when the plot takes it (the
        // door point says which wall), else from the corridor the plot's door makes now.
        let lat_on_z = match &self.home {
            Some(a) if a.kind == self.plots[i].kind => {
                let w = self.zones.iter().find(|z| z.id == HOME_ZONE_ID).map_or(0.0, |z| z.body.width);
                Some(a.door.0.abs() < 1e-3 || (a.door.0 - w).abs() < 1e-3)
            }
            _ => self.plot_door_geometry(&Zones::from(&*self), &self.plots[i]).ok().map(|g| g.axis == CorridorAxis::X),
        };
        let p = &mut self.plots[i];
        match lat_on_z {
            Some(true) => p.door.lat += origin.2 - old.2,
            Some(false) => p.door.lat += origin.0 - old.0,
            None => {}
        }
        p.origin = origin;
        if self.home.as_ref().is_some_and(|a| a.plot == id) {
            self.sync_home_to_plot();
        }
        true
    }

    /// Point plot `id`'s door at another shared zone (the Dev Plots panel). The lat is kept, so
    /// the new zone must span it; the panel shows why when it does not. Refuses the home zone and
    /// an unknown zone or plot.
    pub fn set_plot_door_zone(&mut self, id: &str, zone: &str) -> bool {
        if zone == HOME_ZONE_ID || self.zone_index(zone).is_none() {
            return false;
        }
        let Some(p) = self.plots.iter_mut().find(|p| p.id == id) else { return false };
        p.door.zone = zone.to_string();
        if self.home.as_ref().is_some_and(|a| a.plot == id) {
            self.sync_home_to_plot();
        }
        true
    }

    /// Whether plot `id` would take this ship's home design on the next load, with the reason
    /// when it would not: exactly the refusal `assemble` would give (a door that misses the
    /// design's door, a body that does not fit, an overlap). Ok for a plot of another kind,
    /// which this ship has no design to try. None for an unknown plot or a ship that was not
    /// assembled. For the Plots panel and the save.
    pub fn plot_check(&self, id: &str) -> Option<Result<(), String>> {
        let design = self.home_design()?;
        let plot = self.plots.iter().find(|p| p.id == id)?;
        if plot.kind != design.kind {
            return Some(Ok(()));
        }
        Some(self.ship_file().assemble(design, id).map(|_| ()))
    }

    /// A plot id not yet in use ("p1", "p2", ... the first free number).
    pub fn unique_plot_id(&self) -> String {
        (1..).map(|n| format!("p{n}")).find(|id| !self.plots.iter().any(|p| &p.id == id)).unwrap_or_default()
    }

    /// Add a plot (the Dev Plots panel): a copy of plot `like` with a fresh id, moved past it in
    /// +z by its depth plus `gap` (the way r0-30-0 sits beyond r0-32-0), its door lat moving with it. The
    /// copy may not validate where it lands (its street may end first); the panel says why.
    /// Returns the new id, or None for an unknown `like`.
    pub fn add_plot_like(&mut self, like: &str, gap: f32) -> Option<String> {
        let mut p = self.plots.iter().find(|p| p.id == like)?.clone();
        let id = self.unique_plot_id();
        p.id = id.clone();
        self.plots.push(p.clone());
        let origin = (p.origin.0, p.origin.1, p.origin.2 + p.size.2 + gap.max(0.0));
        self.move_plot(&id, origin);
        Some(id)
    }

    /// Remove plot `id` (the Dev Plots panel). Refuses the plot the home stands on. Clears
    /// `default_plot` when it named this plot (offline play then uses the first plot), and a
    /// child plot's `parent` link to it. True when removed.
    pub fn remove_plot(&mut self, id: &str) -> bool {
        if self.home.as_ref().is_some_and(|a| a.plot == id) || !self.plots.iter().any(|p| p.id == id) {
            return false;
        }
        self.plots.retain(|p| p.id != id);
        if self.default_plot.as_deref() == Some(id) {
            self.default_plot = None;
        }
        for p in &mut self.plots {
            if p.parent.as_deref() == Some(id) {
                p.parent = None;
            }
        }
        true
    }

    /// Add a district of `type_id` (a zone_types.ron id) at `origin` (ship metres) with `size`;
    /// returns its id, "<type>-<n>" with the first free number, like the shipped "res-1".
    pub fn add_district(&mut self, type_id: &str, origin: (f32, f32, f32), size: (f32, f32, f32)) -> String {
        let id = (1..)
            .map(|n| format!("{type_id}-{n}"))
            .find(|id| !self.districts.iter().any(|d| &d.id == id))
            .unwrap_or_default();
        self.districts.push(Zone { finish: Default::default(), id: id.clone(), type_id: type_id.to_string(), origin, size, label: String::new(), room_type: None });
        id
    }

    /// Remove the district with this id; true when one was removed.
    pub fn remove_district(&mut self, id: &str) -> bool {
        let before = self.districts.len();
        self.districts.retain(|d| d.id != id);
        self.districts.len() != before
    }

    /// The ship file inside this assembled ship: everything but the home zone and its door
    /// corridor. The plot's door record is not rewritten from that corridor: it is the other way
    /// round (`sync_home_to_plot`), and the editor never edits the home's corridor directly
    /// (`is_plot_door`).
    pub fn ship_file(&self) -> ShipStructure {
        let mut s = self.clone();
        if s.home.take().is_some() {
            // The home and its pod (`assemble`).
            s.zones.retain(|z| z.id != HOME_ZONE_ID && !z.is_home_pod());
            s.corridors.retain(|c| c.from_zone != HOME_ZONE_ID && c.to_zone != HOME_ZONE_ID);
        }
        s
    }

    /// Save an assembled ship's home design under `data_dir` (every play mode builds its own
    /// home). The ship is never written: it is generated from data/ship/ (`load_ship_file`), so a
    /// change to its places is a change to those files. The home's origin never, because it comes
    /// from the plot. Ok is a one-line note for the editor; Err says what was not written.
    pub fn save_assembled(&self, data_dir: &Path) -> Result<String, String> {
        let design = self
            .home_design()
            .ok_or_else(|| words::t("construction.keep.no_home_file").to_string())?;
        let home_path: PathBuf = data_dir.join(HOME_DESIGNS_DIR).join(format!("{}.ron", design.kind));
        // A file someone is halfway through editing (it does not load) is theirs, never written over
        // (BUG-615): the home stays in the game, and the next Save after the file loads writes it.
        if let Some(why) = std::fs::read_to_string(&home_path).ok().and_then(|text| HomeDesign::parse(&text, &design.kind).err()) {
            return Err(words::tf("construction.keep.home_failed", &[("error", &format!("{} {why}", home_path.display()))]));
        }
        design.save(&home_path).map_err(|e| words::tf("construction.keep.home_failed", &[("error", &e)]))?;
        Ok(words::t("construction.keep.home").to_string())
    }

    /// Write this struct to RON as it stands (the ship-file writer), keeping an existing file's
    /// leading comment header (the v0.526 lesson). `save_assembled` is what the editor calls.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let config = ron::ser::PrettyConfig::default().struct_names(false);
        let body = ron::ser::to_string_pretty(self, config).map_err(|e| e.to_string())?;
        let header = preserved_header(path).unwrap_or_else(|| {
            "// HumanityOS ship structure: the mothership's shared zones (each a fixed outer box +\n\
             // freely placed interior walls, in zone-local metres at a ship `origin`), the corridors\n\
             // between them (each row owns its door mouths: lat = the tube centreline's ship\n\
             // coordinate across the run), the `plots` homes go on, the `default_plot`, and the\n\
             // macro `districts`. Homes are not here: they are data/homes/<kind>.ron designs the\n\
             // loader places on plots. Design doc: docs/design/ship-homes-and-logistics.md.\n\n"
                .to_string()
        });
        std::fs::write(path, format!("{header}{body}")).map_err(|e| e.to_string())
    }

    /// Generate the renderable meshes for the WHOLE ship: each zone's body generates through the
    /// unchanged `HomeStructure::generate_meshes`, then its vertices (and room metadata) translate
    /// by the zone origin, and everything merges into ONE `HomesteadMeshes` so the existing
    /// `apply_homestead_meshes` upload path is a drop-in (chosen over per-zone RenderObjects: the
    /// apply path reuses mesh/material SLOTS by index across per-frame rebuilds, and a merged
    /// result keeps that reuse logic untouched -- the least-churn option the design doc allows).
    ///
    /// Roofs are per-zone (the task's "glass-or-steel roof" per zone): GLASS-roof zones' ceilings
    /// merge into `ceilings` (the transparent always-visible pass), OPAQUE-roof zones' ceilings
    /// merge into `ceilings_opaque` (rendered with the opaque ceiling material, gated by the
    /// show-roof toggle exactly like the old single opaque roof).
    ///
    /// Room ids: the home zone keeps its raw ids ("home", "room_N") so every existing id-keyed
    /// lookup (room_types display names, the v0.706 spawn-room fallback) is unchanged; other
    /// zones prefix "<zone_id>:" so ids stay unique across the ship. Only the home zone keeps a
    /// spawn room (the camera spawns there on world load).
    pub fn generate_meshes(&self) -> HomesteadMeshes {
        self.generate_meshes_at(None)
    }

    /// `generate_meshes` with the neighbours' homes cut away at the ship level whose floor is
    /// `level` (ship metres; Maps increment 3, crates/humanity-ship/src/levels.rs `level_meshes`, which cuts the
    /// zones themselves first). None draws them whole, as `generate_meshes` does.
    pub fn generate_meshes_at(&self, level: Option<f32>) -> HomesteadMeshes {
        self.meshes_in_two(level).whole()
    }

    /// `generate_meshes_at`, the ship with your home on it apart from the homes round you: as you walk only those
    /// change (engine/surroundings.rs).
    pub fn meshes_in_two(&self, level: Option<f32>) -> ShipMeshes {
        let home_idx = self.home_zone_index();
        let mut out = HomesteadMeshes {
            floors: Vec::new(),
            walls: (Vec::new(), Vec::new()),
            material_walls: Vec::new(),
            trim: Vec::new(),
            windows: (Vec::new(), Vec::new()),
            mirrors: (Vec::new(), Vec::new()),
            ceilings: (Vec::new(), Vec::new()),
            ceilings_opaque: (Vec::new(), Vec::new()),
            roof_frame: (Vec::new(), Vec::new()),
            room_info: Vec::new(),
            fences: Vec::new(),
        };
        // NEIGHBOURS (increment 2): every other plot drawn as its kind's default design, with its
        // door corridor. Their corridors also open a hole in the shared zone they
        // run to (the street's wall where a neighbour's corridor arrives), for the walk as for the eye:
        // a garden is everybody's to walk through, and the house's own doors are shut.
        let neighbours = crate::neighbours::neighbour_view_at(self, level);
        // What the zones with a finish of their own are finished from (`HomeStructure::finishes`), read once.
        let finishing = self.zones.iter().any(|z| !z.body.finishes.is_empty()).then(|| crate::home_variety::Finishing::load(&humanity_core::storage::data_dir(), &self.id, std::iter::empty())).flatten();
        // Where the homes round your own stand on its plot's edges: no hedge of yours goes there.
        let walled = finishing.as_ref().and_then(|_| self.home_plot()).map_or_else(Vec::new, |_| {
            let z = &self.zones[home_idx];
            crate::home_fence::Lines::of(self).taken(z.origin, &z.body)
        });
        let (runs, index) = (self.corridor_runs(), ZoneIndex::of(self));
        let at = index.on(self);
        for (zi, z) in self.zones.iter().enumerate() {
            // A home put away is drawn nowhere (`put_home_away`).
            if self.is_away_home(zi) {
                continue;
            }
            let o = z.origin_vec();
            // Corridor apertures cut through this zone's perimeter shell (increment B): the body
            // generates with door-sized holes where corridor tubes meet its box, so a hallway is
            // walkable INTO, not butted against sealed hull. Empty for most zones = the exact
            // pre-B path.
            let mut cuts = self.shell_cuts_by(&at, zi, &runs);
            cuts.extend(neighbours.zone_cuts(zi));
            // Its floor open where a lift or a stair of the zone below comes up through it.
            let m = z.body.generate_meshes_open(&cuts, &crate::lifts::floor_openings(at, zi), finishing.as_ref().map(|f| (f, if zi == home_idx { &walled[..] } else { &[] })));
            for (v, i, c, mt) in m.floors {
                out.floors.push((shift_verts(v, o), i, c, mt));
            }
            for (v, i, c) in m.material_walls {
                out.material_walls.push((shift_verts(v, o), i, c));
            }
            merge_shifted(&mut out.walls, m.walls, o);
            TrimGroup::merge_into(&mut out.trim, m.trim, o);
            out.fences.extend(crate::home_fence::moved(m.fences, o));
            merge_shifted(&mut out.windows, m.windows, o);
            merge_shifted(&mut out.mirrors, m.mirrors, o);
            if z.body.roof_is_glass() {
                merge_shifted(&mut out.ceilings, m.ceilings, o);
            } else {
                merge_shifted(&mut out.ceilings_opaque, m.ceilings, o);
            }
            // The glass roof's glazing bars (empty under an opaque roof), drawn with the glass.
            merge_shifted(&mut out.roof_frame, m.roof_frame, o);
            // A body never fills ceilings_opaque itself today, but merge it anyway so a future
            // body-level split cannot silently drop geometry here.
            merge_shifted(&mut out.ceilings_opaque, m.ceilings_opaque, o);
            for mut r in m.room_info {
                r.center += o;
                if zi != home_idx {
                    // The zone's own floor (2026-11-21): a room none of this zone's own rooms
                    // names (General Services' hall, the Commons' floor, a street) is the zone
                    // itself, so it reads as the zone, by key (`zone_words`). Until then it kept
                    // the anonymous id and the HUD said "general-services-1:room_3".
                    if r.label.is_empty() {
                        r.label = crate::room_types::zone_words(&z.id, &z.label);
                    } else {
                        // A room this zone's builder named (its inner zone's label: General
                        // Services' medbay and barracks, the cabin block's washroom) reads that
                        // name, by key (`room_words`), over its room type's: the medbay read
                        // "Medical Bay", the district next door, the barracks "Crew Quarters".
                        r.label = crate::room_types::room_words(&z.id, &r.id, &r.label);
                        r.label_is_name = true;
                    }
                    r.id = format!("{}:{}", z.id, r.id);
                    r.is_spawn_room = false;
                }
                out.room_info.push(r);
            }
        }
        // GENERATED CORRIDORS (increment B): each valid corridor extrudes a straight box tube
        // between the two zones' facing perimeter planes -- a floor slab, two side walls, and a
        // lid. The pieces
        // merge into the SAME mesh families as zone geometry (floors / material_walls / ceilings
        // or ceilings_opaque), so the apply path, the render slots, and the transparent-glass pass
        // are all untouched. Each corridor also registers a RoomInfo ("corridor_<i>") so room
        // bounds, the sealed-atmosphere fold, and the "you are in <room>" HUD treat mid-hallway as
        // INSIDE the ship (design point D: the shared pressurized volume spans the tubes).
        // Geometry-invalid rows are skipped WITHOUT logging here -- this runs every editor drag
        // frame; validate() (load), prune_invalid_corridors() (save), and the corridors panel own
        // the reporting.
        for (ci, c) in self.corridors.iter().enumerate() {
            let Ok(g) = self.corridor_geometry_by(&at, c) else {
                continue;
            };
            // The tube inherits the FROM zone's shell material (the zone it was built from); a
            // per-corridor material override is a follow-up.
            push_corridor_tube(&mut out, &g, self.zones[g.from_zone_idx].body.shell_material);
            // Walkable bound: the tube, or the open ground beside a walk, registers as a "room" so
            // the player mid-hallway is inside.
            let (lo, hi) = crate::ship_space::tube_box(&g);
            let (center, dims) = ((lo + hi) * 0.5, hi - lo);
            out.room_info.push(RoomInfo {
                id: format!("corridor_{ci}"),
                center,
                dimensions: dims,
                is_hologram_room: false,
                is_spawn_room: false,
                // A corridor is a generated tube, not a zone-named room: no function to join.
                room_type: None,
                // Named by the two zones it joins, by key (2026-11-21; it read "corridor_4").
                label: {
                    let words = |zi: usize| {
                        let z = &self.zones[zi];
                        crate::room_types::zone_words(&z.id, &z.label)
                    };
                    crate::room_types::corridor_words(&words(g.from_zone_idx), &words(g.to_zone_idx), g.ground.is_some())
                },
                label_is_name: false,
                roofed: if g.ground.is_some() { 0.0 } else { 1.0 },
            });
        }
        // THE DISTRICTS (ship level since increment 1a; they were sub-zones of the home body):
        // each one's zone_filler.ron contents, in ship metres. Residential districts draw
        // nothing: the homes in them are the plots, each drawn above as its holder's own home or
        // a neighbour's (`HomeStructure::district_fillers`).
        out.material_walls.extend(HomeStructure::district_fillers(&self.districts));
        // The neighbours' homes and corridors (see above): drawn, never a room, never walked into.
        ShipMeshes { own: out, near: neighbours }
    }
}

/// What a ship is drawn from, in two (`ShipStructure::meshes_in_two`): the ship itself with your home on it, every room
/// among it, and the homes standing round you.
pub struct ShipMeshes {
    pub own: HomesteadMeshes,
    pub near: std::sync::Arc<crate::neighbours::NeighbourView>,
}

impl ShipMeshes {
    /// The two as one.
    pub fn whole(self) -> HomesteadMeshes {
        let mut out = self.own;
        self.near.draw_into(&mut out);
        out
    }
}

/// One corridor TUBE into `out` (increment B): a floor slab, two side walls the full run and the
/// full tube height, and a lid, in the mesh families zone geometry uses (floors /
/// material_walls / ceilings or ceilings_opaque), so the apply path, the render slots and the
/// transparent-glass pass are untouched. `mat` is the shell material it is drawn in. No room and
/// no collision: those are the caller's (`ShipStructure::generate_meshes` registers a ship
/// corridor's walkable bound; a neighbour's corridor gets none, crates/humanity-ship/src/neighbours.rs).
/// A walk over open ground (`OpenGround`) is its floor alone, a path across the verge.
pub(crate) fn push_corridor_tube(out: &mut HomesteadMeshes, g: &CorridorGeom, mat: u32) {
    let col = HomeStructure::material_color(mat);
    let hw = g.width * 0.5;
    // Min corner + span of the tube footprint.
    let ((fx, fz), (x1, z1)) = g.footprint();
    let (sx, sz) = (x1 - fx, z1 - fz);
    // Floor slab: lifted 1 cm (CORRIDOR_SURFACE_EPS) so it never sits coplanar with a zone
    // floor where the tube overlaps the box footprint (coplanar quads z-fight).
    let (fv, fi) = floor_quad(Vec3::new(fx, g.floor_y + CORRIDOR_SURFACE_EPS, fz), Vec3::new(sx, 0.0, sz));
    out.floors.push((fv, fi, col, mat));
    if g.ground.is_some() {
        return;
    }
    // Two side walls, the full run, the full tube height (the SHORTER zone's box height --
    // see CorridorGeom::height). Both merge into one material_walls entry.
    let mut sides: (Vec<Vertex>, Vec<u32>) = (Vec::new(), Vec::new());
    for s in [-1.0f32, 1.0] {
        let (a, b) = match g.axis {
            CorridorAxis::X => (Vec3::new(g.start, 0.0, g.lat + hw * s), Vec3::new(g.end, 0.0, g.lat + hw * s)),
            CorridorAxis::Z => (Vec3::new(g.lat + hw * s, 0.0, g.start), Vec3::new(g.lat + hw * s, 0.0, g.end)),
        };
        merge_shifted(&mut sides, wall_box(a, b, g.floor_y, g.height, CORRIDOR_WALL_THICKNESS), Vec3::ZERO);
    }
    out.material_walls.push((sides.0, sides.1, col));
    // Lid: same span as the floor, dropped 1 cm below the tube top (the same z-fight guard
    // against a zone ceiling at an equal height). A GLASS lid rides the transparent
    // always-visible ceiling pass EXACTLY like a glass zone roof; an opaque lid joins the
    // show-roof-gated opaque pass like a steel zone roof.
    let lid = floor_quad(Vec3::new(fx, g.floor_y + g.height - CORRIDOR_SURFACE_EPS, fz), Vec3::new(sx, 0.0, sz));
    if g.glass_top {
        merge_shifted(&mut out.ceilings, lid, Vec3::ZERO);
    } else {
        merge_shifted(&mut out.ceilings_opaque, lid, Vec3::ZERO);
    }
}

/// Translate a vertex buffer by a zone origin.
fn shift_verts(mut verts: Vec<Vertex>, o: Vec3) -> Vec<Vertex> {
    for v in verts.iter_mut() {
        v.position[0] += o.x;
        v.position[1] += o.y;
        v.position[2] += o.z;
    }
    verts
}

/// Append a (verts, indices) family onto an accumulator, translated by a zone origin.
fn merge_shifted(acc: &mut (Vec<Vertex>, Vec<u32>), add: (Vec<Vertex>, Vec<u32>), o: Vec3) {
    let base = acc.0.len() as u32;
    acc.0.extend(shift_verts(add.0, o));
    acc.1.extend(add.1.into_iter().map(|i| i + base));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(w: f32, d: f32, h: f32) -> HomeStructure {
        ron::from_str::<HomeStructure>(&format!("(width: {w}, depth: {d}, height: {h})"))
            .expect("body literal parses")
    }

    fn zone(id: &str, origin: (f32, f32, f32), w: f32, d: f32, h: f32) -> ShipZone {
        ShipZone {
            id: id.to_string(),
            label: id.to_string(),
            purpose: "residence".to_string(),
            origin,
            body: body(w, d, h),
        }
    }

    fn two_zone_ship() -> ShipStructure {
        ShipStructure {
            zones: vec![
                zone("home", (0.0, 0.0, 0.0), 55.0, 89.0, 3.0),
                zone("commons", (70.0, 0.0, 0.0), 20.0, 30.0, 6.0),
            ],
            corridors: Vec::new(),
            ..Default::default()
        }
    }

    /// An interior wall carrying one door -- for the desync REGRESSION tests (authored doors must
    /// never influence corridor geometry since the rework).
    fn door_wall(x1: f32, z1: f32, x2: f32, z2: f32) -> crate::home_structure::InteriorWall {
        ron::from_str(&format!(
            "(a: ({x1}, {z1}), b: ({x2}, {z2}), height: 3.0, material: 1, openings: [\
             (kind: Door, at: 1.0, width: 1.5, sill: 0.0, height: 2.1, style: \"swing\", \
             open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: [])])"
        ))
        .expect("door wall literal parses")
    }

    /// Two plain zone boxes, 10 m apart along +X, joined by a corridor at world z = 5. No authored
    /// doors anywhere -- since the rework the corridor OWNS its mouths (1 m wide, 2.1 m tall),
    /// so the fixture needs nothing but the boxes. Home spans z 0..10, commons z 2..10, so the
    /// shared z span is 2..10 and lat 5 sits comfortably inside it.
    fn corridor_ship() -> ShipStructure {
        ShipStructure {
            zones: vec![
                ShipZone {
                    id: "home".to_string(),
                    label: "Player Home".to_string(),
                    purpose: "residence".to_string(),
                    origin: (0.0, 0.0, 0.0),
                    body: body(10.0, 10.0, 3.0),
                },
                ShipZone {
                    id: "commons".to_string(),
                    label: "The Commons".to_string(),
                    purpose: "commons".to_string(),
                    origin: (20.0, 0.0, 2.0),
                    body: body(8.0, 8.0, 6.0),
                },
            ],
            corridors: vec![ShipCorridor {
                from_zone: "home".to_string(),
                to_zone: "commons".to_string(),
                lat: 5.0,
                width: 3.0,
                door_width: 1.0,
                door_height: 2.1,
                glass_top: false,
            }],
            ..Default::default()
        }
    }

    /// A unique temp path for a round-trip test, deleted with whatever the test made there
    /// when the guard is dropped (BUG-159). Nothing is created.
    fn temp_path(name: &str) -> humanity_core::test_temp::TempPath {
        humanity_core::test_temp::path(&format!("ship_structure_{name}"))
    }

    #[test]
    fn ship_structure_round_trip_preserves_zones() {
        let ship = two_zone_ship();
        let dir = temp_path("roundtrip");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ship_structure.ron");
        ship.save(&path).expect("saves");
        let back = ShipStructure::load(&path).expect("loads back");
        assert_eq!(back.zones.len(), 2);
        assert_eq!(back.zones[0].id, "home");
        assert_eq!(back.zones[1].id, "commons");
        assert_eq!(back.zones[1].origin, (70.0, 0.0, 0.0));
        assert_eq!(back.zones[1].body.width, 20.0);
        assert_eq!(back.zones[1].body.height, 6.0);
        // The saved file leads with a comment header (the header-preserving save discipline).
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("//"), "save writes a comment header");
    }

    #[test]
    fn duplicate_zone_ids_fail_validation() {
        let mut ship = two_zone_ship();
        ship.zones[1].id = "home".to_string();
        assert!(ship.validate().is_err(), "duplicate ids must be rejected");
        // And a load of such a file returns None (falls back like a broken file).
        let dir = temp_path("dupe");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ship_structure.ron");
        // Serialize WITHOUT validating (save doesn't validate; load does).
        ship.save(&path).unwrap();
        assert!(ShipStructure::load(&path).is_none(), "an invalid file must not load");
    }

    #[test]
    fn empty_and_blank_ids_fail_validation() {
        let none = ShipStructure { zones: Vec::new(), corridors: Vec::new(), ..Default::default() };
        assert!(none.validate().is_err(), "no zones");
        let mut ship = two_zone_ship();
        ship.zones[1].id = "  ".to_string();
        assert!(ship.validate().is_err(), "blank id");
    }

    #[test]
    fn generate_meshes_offsets_each_zone_by_its_origin() {
        let ship = two_zone_ship();
        let m = ship.generate_meshes();
        // Two zones, one floor each.
        assert_eq!(m.floors.len(), 2);
        // The commons floor (index 1, zone order preserved) spans x = 70..90.
        let xs: Vec<f32> = m.floors[1].0.iter().map(|v| v.position[0]).collect();
        let min_x = xs.iter().cloned().fold(f32::MAX, f32::min);
        let max_x = xs.iter().cloned().fold(f32::MIN, f32::max);
        assert!((min_x - 70.0).abs() < 1e-3, "commons floor min x at its origin, got {min_x}");
        assert!((max_x - 90.0).abs() < 1e-3, "commons floor max x at origin + width, got {max_x}");
        // Room metadata offsets too: the commons room centre sits inside 70..90.
        let commons_room = m.room_info.iter().find(|r| r.id.starts_with("commons:"))
            .expect("the commons zone's room id is prefixed with its zone id");
        assert!(commons_room.center.x > 70.0 && commons_room.center.x < 90.0);
        assert!(!commons_room.is_spawn_room, "only the home zone keeps a spawn room");
        // The home zone keeps its raw id + the spawn flag.
        let home_room = m.room_info.iter().find(|r| r.id == "home").expect("home room id unprefixed");
        assert!(home_room.is_spawn_room);
    }

    #[test]
    fn per_zone_roofs_split_glass_from_opaque() {
        let mut ship = two_zone_ship();
        ship.zones[1].body.roof_material = 1; // commons: opaque steel roof
        let m = ship.generate_meshes();
        assert!(!m.ceilings.0.is_empty(), "the glass-roof home fills the transparent ceiling buffer");
        assert!(!m.ceilings_opaque.0.is_empty(), "the opaque-roof commons fills the opaque buffer");
        // The opaque buffer's geometry sits at the commons origin (x >= 70).
        let min_x = m.ceilings_opaque.0.iter().map(|v| v.position[0]).fold(f32::MAX, f32::min);
        assert!(min_x >= 70.0 - 1e-3, "opaque ceilings belong to the commons zone, got min x {min_x}");
        assert!(ship.any_glass_roof());
        ship.zones[0].body.roof_material = 1;
        assert!(!ship.any_glass_roof());
    }

    #[test]
    fn add_zone_lands_clear_of_existing_zones_and_remove_protects_home() {
        let mut ship = two_zone_ship();
        let idx = ship.add_zone("New Zone", "bay");
        assert_eq!(ship.zones.len(), 3);
        let z = &ship.zones[idx];
        assert_eq!(z.body.width, 10.0);
        assert_eq!(z.body.depth, 10.0);
        assert_eq!(z.body.height, 3.0);
        // Past the commons' far edge (70 + 20) plus the gap.
        assert!(z.origin.0 >= 90.0 + 10.0 - 1e-3, "new zone clear of existing ones, got {}", z.origin.0);
        assert!(ship.validate().is_ok(), "minted id is unique");
        // Deleting the home zone is refused; deleting the new zone works.
        let home = ship.home_zone_index();
        assert!(!ship.remove_zone(home), "the home zone cannot be deleted");
        assert!(ship.remove_zone(idx), "a non-home zone deletes");
        assert_eq!(ship.zones.len(), 2);
        // The last remaining zone can never be deleted.
        assert!(ship.remove_zone(1));
        assert!(!ship.remove_zone(0), "the last zone cannot be deleted");
    }

    #[test]
    fn zone_body_accessors_resolve_the_indexed_zone() {
        let mut ship = Some(two_zone_ship());
        assert_eq!(zone_body(&ship, 1).map(|b| b.width), Some(20.0));
        assert_eq!(zone_origin(&ship, 1), Vec3::new(70.0, 0.0, 0.0));
        assert_eq!(zone_origin(&ship, 99), Vec3::ZERO, "bad index -> ZERO origin");
        zone_body_mut(&mut ship, 1).unwrap().height = 8.0;
        assert_eq!(zone_body(&ship, 1).map(|b| b.height), Some(8.0));
        let none: Option<ShipStructure> = None;
        assert!(zone_body(&none, 0).is_none());
    }

    #[test]
    fn parses_the_shipped_ship_structure() {
        // The world ship (the generated ring since 2026-12-18), the homestead design, and the two
        // assembled on the default plot, whose corner is the world's origin.
        let (file, _) = shipped_files();
        assert!(file.zone_index("home").is_none(), "no home lives in the ship file");
        let ship = shipped_ship();
        let home = &ship.zones[ship.home_zone_index()];
        assert_eq!(home.id, "home");
        assert_eq!(ship.home_plot().map(|p| p.id.as_str()), Some("r0-32-0"));
        assert_eq!(home.origin, (0.0, 0.0, 0.0), "the home on r0-32-0 stands at the world's origin");
        assert!(home.body.width > 0.0 && home.body.depth > 0.0 && home.body.height > 0.0);
        assert!(!home.body.walls.is_empty(), "the home has its interior walls");
    }

    // ── Increment B: generated corridors ──────────────────────────────────────────────────────

    #[test]
    fn a_corridors_less_ron_loads_with_the_serde_default() {
        // A pre-B file (no `corridors` field at all) must keep loading -- empty corridor list.
        let ship: ShipStructure = ron::from_str(
            "(zones: [(id: \"home\", body: (width: 10.0, depth: 10.0, height: 3.0))])",
        )
        .expect("a corridors-less RON parses");
        assert!(ship.corridors.is_empty(), "serde default fills an empty corridor list");
        assert!(ship.validate().is_ok());
    }

    #[test]
    fn corridors_round_trip_through_ron() {
        // Required by the rework: every corridor-owned field (lat + door mouth dims) survives a
        // save/load cycle byte-faithfully.
        let ship = corridor_ship();
        let dir = temp_path("corridor_roundtrip");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ship_structure.ron");
        ship.save(&path).expect("saves");
        let back = ShipStructure::load(&path).expect("loads back (corridors validate)");
        assert_eq!(back.corridors.len(), 1);
        assert_eq!(back.corridors[0].from_zone, "home");
        assert_eq!(back.corridors[0].to_zone, "commons");
        assert!((back.corridors[0].lat - 5.0).abs() < 1e-6);
        assert!((back.corridors[0].width - 3.0).abs() < 1e-6);
        assert!((back.corridors[0].door_width - 1.0).abs() < 1e-6);
        assert!((back.corridors[0].door_height - 2.1).abs() < 1e-6);
        assert!(!back.corridors[0].glass_top);
    }

    #[test]
    fn a_bad_corridor_no_longer_costs_the_whole_ship_on_load() {
        // The v0.788-migration lesson: validate() rejecting one unresolvable corridor used to
        // return None -> the caller silently reverted the player's ENTIRE ship to the shipped
        // default ("all my saves are gone"). Load now prunes the bad row and keeps every zone.
        let mut ship = two_zone_ship();
        ship.corridors.push(ShipCorridor {
            from_zone: "home".to_string(),
            to_zone: "nonexistent".to_string(),
            lat: 5.0,
            width: 3.0,
            door_width: 2.0,
            door_height: 2.2,
            glass_top: false,
        });
        let dir = temp_path("bad_corridor_load");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ship_structure.ron");
        // Write WITHOUT save()'s pruning (raw serialize) to simulate a stale/migrated file.
        let body = ron::ser::to_string_pretty(
            &ship,
            ron::ser::PrettyConfig::default().struct_names(false),
        )
        .unwrap();
        std::fs::write(&path, body).unwrap();
        let back = ShipStructure::load(&path).expect("zones survive a bad corridor row");
        assert_eq!(back.zones.len(), 2, "every zone kept");
        assert!(back.corridors.is_empty(), "the unresolvable corridor was pruned");
        assert!(path.exists(), "a recoverable file is never quarantined");
    }

    #[test]
    fn an_unparseable_file_is_quarantined_not_left_to_be_clobbered() {
        // Parse garbage -> load falls back, but the file must be MOVED ASIDE so a later Save
        // (writing the fallback default) can never overwrite the player's only copy.
        let dir = temp_path("quarantine_load");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ship_structure.ron");
        std::fs::write(&path, "(zones: [this is not valid RON").unwrap();
        assert!(ShipStructure::load(&path).is_none(), "garbage does not load");
        assert!(!path.exists(), "the bad file was renamed away");
        let quarantined = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| e.file_name().to_string_lossy().starts_with("ship_structure.invalid-"));
        assert!(quarantined, "the bad file is preserved under ship_structure.invalid-<ts>.ron");
    }

    /// A broken file in a git checkout stays where it is (BUG-615, 2026-12-20). A test run in the
    /// homestead lane's worktree renamed the repository's own data/homes/homestead.ron to
    /// homestead.invalid-<time>.ron while the file was mid-edit: many tests load the home design
    /// straight from the checkout's data/, and the quarantine renamed whatever failed to parse. A
    /// checkout keeps every version of its files, and tests and other sessions read them while a
    /// test or a dev run goes, so there the file is left in place, and no Save writes over it. A scratch folder holding `.git` stands in for the checkout,
    /// as a clone (a folder) and as a worktree (a file), so the repository's data/ is never touched.
    /// Red first, 2026-12-20, against the quarantine that renamed wherever it was:
    ///   the checkout's broken home design was renamed (clone)
    #[test]
    fn bug_615_a_broken_file_in_a_checkout_is_left_where_it_is() {
        for (kind, dot_git_is_a_file) in [("clone", false), ("worktree", true)] {
            let root = temp_path(&format!("quarantine_checkout_{kind}"));
            std::fs::create_dir_all(&root).unwrap();
            if dot_git_is_a_file {
                std::fs::write(root.join(".git"), "gitdir: ../main/.git/worktrees/lane\n").unwrap();
            } else {
                std::fs::create_dir_all(root.join(".git")).unwrap();
            }
            let data = root.join("data");
            let designs = data.join(HOME_DESIGNS_DIR);
            std::fs::create_dir_all(&designs).unwrap();
            let design = designs.join("broken.ron");
            std::fs::write(&design, "(this is not a home design").unwrap();
            assert!(HomeDesign::load(&data, "broken").is_err(), "a broken design does not load ({kind})");
            assert!(design.exists(), "the checkout's broken home design was renamed ({kind})");
            let ship = data.join("ship_structure.ron");
            std::fs::write(&ship, "(zones: [this is not valid RON").unwrap();
            assert!(ShipStructure::load(&ship).is_none(), "a broken ship file does not load ({kind})");
            assert!(ship.exists(), "the checkout's broken ship file was renamed ({kind})");
            let aside: Vec<String> = std::fs::read_dir(&designs)
                .unwrap()
                .chain(std::fs::read_dir(&data).unwrap())
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.contains(".invalid-"))
                .collect();
            assert!(aside.is_empty(), "moved aside in the checkout ({kind}): {aside:?}");
        }
        // The repository's own home designs are in a checkout, so the rule covers the real data/.
        let own = Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(HOME_DESIGNS_DIR).join("homestead.ron");
        assert!(checkout_holding(&own).is_some(), "{} is not seen as in a checkout", own.display());
        // A scratch folder is no checkout: the quarantine still moves a broken file there
        // (an_unparseable_file_is_quarantined_not_left_to_be_clobbered).
        assert!(checkout_holding(&temp_path("quarantine_no_checkout").join("x.ron")).is_none());
    }

    #[test]
    fn corridor_door_fields_default_when_omitted() {
        // A row without door_width/door_height gets the serde defaults (2.0 x 2.2 m mouth).
        let ship: ShipStructure = ron::from_str(
            "(zones: [\
             (id: \"home\", body: (width: 10.0, depth: 10.0, height: 3.0)),\
             (id: \"commons\", origin: (20.0, 0.0, 0.0), body: (width: 8.0, depth: 8.0, height: 6.0))],\
             corridors: [(from_zone: \"home\", to_zone: \"commons\", lat: 5.0)])",
        )
        .expect("a defaults-only corridor row parses");
        assert!((ship.corridors[0].width - 3.0).abs() < 1e-6);
        assert!((ship.corridors[0].door_width - 2.0).abs() < 1e-6);
        assert!((ship.corridors[0].door_height - 2.2).abs() < 1e-6);
        assert!(ship.validate().is_ok());
    }

    #[test]
    fn corridor_validation_rejects_bad_references() {
        // Unknown zone.
        let mut ship = corridor_ship();
        ship.corridors[0].to_zone = "nowhere".to_string();
        let e = ship.validate().unwrap_err();
        assert!(e.contains("unknown zone 'nowhere'"), "got: {e}");
        // Same zone on both ends.
        let mut ship = corridor_ship();
        ship.corridors[0].to_zone = "home".to_string();
        let e = ship.validate().unwrap_err();
        assert!(e.contains("itself"), "got: {e}");
        // A door mouth wider than the tube (the tube must enclose its own cut).
        let mut ship = corridor_ship();
        ship.corridors[0].door_width = 5.0;
        let e = ship.validate().unwrap_err();
        assert!(e.contains("exceeds the tube width"), "got: {e}");
    }

    #[test]
    fn corridor_validation_rejects_unbridgeable_zone_pairs() {
        // Overlapping boxes: slide the commons INTO the home footprint -- no clear gap, no run.
        let mut ship = corridor_ship();
        ship.zones[1].origin = (5.0, 0.0, 2.0);
        let e = ship.validate().unwrap_err();
        assert!(e.contains("overlap or touch"), "got: {e}");
        // Diagonal zones: gaps on both axes, but no shared span on the cross axis -- the larger
        // gap picks the run (z here), and the x spans (0..10 vs 20..28) never overlap.
        let mut ship = corridor_ship();
        ship.zones[1].origin = (20.0, 0.0, 40.0);
        let e = ship.validate().unwrap_err();
        assert!(e.contains("do not overlap on the x axis"), "got: {e}");
        // Different deck heights (v1 corridors are level).
        let mut ship = corridor_ship();
        ship.zones[1].origin.1 = 2.5;
        let e = ship.validate().unwrap_err();
        assert!(e.contains("deck heights"), "got: {e}");
    }

    #[test]
    fn a_lat_outside_the_shared_span_errors() {
        // The shared z span is 2..10; a 1 m door needs lat in 2.5..9.5. Just past the top:
        let mut ship = corridor_ship();
        ship.corridors[0].lat = 9.8;
        let e = ship.validate().unwrap_err();
        assert!(e.contains("outside the zones' shared z span"), "got: {e}");
        assert!(e.contains("2.50 to 9.50"), "the error names the valid range, got: {e}");
        // Below the bottom margin too.
        ship.corridors[0].lat = 2.2;
        assert!(ship.validate().is_err());
        // And exactly at the margin is fine.
        ship.corridors[0].lat = 2.5;
        assert!(ship.validate().is_ok(), "lat at the margin boundary is accepted");
    }

    #[test]
    fn corridor_lat_limits_agree_with_the_validator() {
        let mut ship = corridor_ship();
        // Shared z span is 2..10 (home z 0..10, commons z 2..10); the 1 m door needs half a
        // metre of margin each side -> legal lat 2.5..9.5 (the range the validator's error
        // message names in corridor_rejects_a_lat_outside_the_shared_span).
        let (lo, hi) = ship.corridor_lat_limits(&ship.corridors[0]).expect("resolvable pair");
        assert!((lo - 2.5).abs() < 1e-4 && (hi - 9.5).abs() < 1e-4, "got {lo}..{hi}");
        // Both clamp endpoints resolve through the REAL validator -- the whole point of the
        // helper: a viewport drag clamped to [lo, hi] can never strand the row broken.
        ship.corridors[0].lat = lo;
        assert!(ship.corridor_geometry(&ship.corridors[0]).is_ok(), "lat at lo resolves");
        ship.corridors[0].lat = hi;
        assert!(ship.corridor_geometry(&ship.corridors[0]).is_ok(), "lat at hi resolves");
        // Just past either end is rejected -- limits and validator agree on the boundary.
        ship.corridors[0].lat = hi + 0.01;
        assert!(ship.corridor_geometry(&ship.corridors[0]).is_err(), "past hi is rejected");
        ship.corridors[0].lat = lo - 0.01;
        assert!(ship.corridor_geometry(&ship.corridors[0]).is_err(), "past lo is rejected");
        // An unresolvable pair (overlapping boxes) yields no range at all.
        let mut overlapped = corridor_ship();
        overlapped.zones[1].origin = (1.0, 0.0, 1.0);
        assert!(overlapped.corridor_lat_limits(&overlapped.corridors[0]).is_none());
    }

    #[test]
    fn corridor_geometry_spans_the_facing_perimeter_planes() {
        let ship = corridor_ship();
        let g = ship.corridor_geometry(&ship.corridors[0]).expect("valid corridor resolves");
        // Home's facing plane: x = 10 (its +x face); commons' facing plane: x = 20 (its origin).
        assert_eq!(g.end_from, Vec3::new(10.0, 0.0, 5.0));
        assert_eq!(g.end_to, Vec3::new(20.0, 0.0, 5.0));
        assert_eq!(g.axis, CorridorAxis::X);
        assert!((g.start - 10.0).abs() < 1e-4 && (g.end - 20.0).abs() < 1e-4);
        assert!((g.lat - 5.0).abs() < 1e-4);
        assert!((g.height - 3.0).abs() < 1e-4, "the SHORTER zone's height (3 vs 6), got {}", g.height);
        assert_eq!(g.door_from, g.door_to, "both mouths are the corridor's own door");
        assert_eq!(g.door_from, (1.0, 2.1));
    }

    #[test]
    fn authored_door_edits_never_move_the_corridor() {
        // THE desync regression (operator bug 1): the old schema referenced doors by ordinal index
        // into a filtered wall/opening walk, so moving/adding/removing ANY door retargeted every
        // corridor. Since the rework, corridor geometry must be bit-identical no matter what
        // happens to authored doors.
        let ship = corridor_ship();
        let before = ship.corridor_geometry(&ship.corridors[0]).expect("resolves");
        // Add a door-carrying wall at the FRONT of the home's wall list (the exact edit that used
        // to shift every door index) and another at the back of the commons.
        let mut edited = corridor_ship();
        edited.zones[0].body.walls.insert(0, door_wall(2.0, 2.0, 2.0, 8.0));
        edited.zones[1].body.walls.push(door_wall(1.0, 1.0, 7.0, 1.0));
        let after = edited.corridor_geometry(&edited.corridors[0]).expect("still resolves");
        assert_eq!(before, after, "adding doors must not change corridor geometry");
        // Removing every wall (doors and all) changes nothing either.
        let mut stripped = edited;
        stripped.zones[0].body.walls.clear();
        stripped.zones[1].body.walls.clear();
        let after = stripped.corridor_geometry(&stripped.corridors[0]).expect("resolves");
        assert_eq!(before, after, "removing doors must not change corridor geometry");
    }

    #[test]
    fn corridor_tube_meshes_span_between_the_zones() {
        let ship = corridor_ship();
        let m = ship.generate_meshes();
        // 2 zone floors + 1 corridor floor slab.
        assert_eq!(m.floors.len(), 3, "each corridor adds one floor slab");
        let (cv, _, _, _) = &m.floors[2];
        let xs: Vec<f32> = cv.iter().map(|v| v.position[0]).collect();
        let zs: Vec<f32> = cv.iter().map(|v| v.position[2]).collect();
        let (min_x, max_x) = (xs.iter().cloned().fold(f32::MAX, f32::min), xs.iter().cloned().fold(f32::MIN, f32::max));
        let (min_z, max_z) = (zs.iter().cloned().fold(f32::MAX, f32::min), zs.iter().cloned().fold(f32::MIN, f32::max));
        assert!((min_x - 10.0).abs() < 1e-3 && (max_x - 20.0).abs() < 1e-3, "floor spans opening to opening, got x {min_x}..{max_x}");
        assert!((min_z - 3.5).abs() < 1e-3 && (max_z - 6.5).abs() < 1e-3, "floor spans the 3 m width about z = 5, got z {min_z}..{max_z}");
        // The walkable bound registers, centred mid-tube.
        let cr = m.room_info.iter().find(|r| r.id == "corridor_0").expect("corridor room bound");
        assert!((cr.center.x - 15.0).abs() < 1e-3 && (cr.center.z - 5.0).abs() < 1e-3);
        assert_eq!(cr.dimensions, Vec3::new(10.0, 3.0, 3.0));
        assert!(!cr.is_spawn_room);
    }

    #[test]
    fn corridor_glass_top_picks_the_transparent_ceiling_pass() {
        // Opaque lid (glass_top: false) -> ceilings_opaque gains the lid quad.
        let ship = corridor_ship();
        let opaque_before = ship.generate_meshes();
        // Both test zones have GLASS roofs (default), so all ceilings_opaque geometry is the lid.
        assert_eq!(opaque_before.ceilings_opaque.0.len(), 4, "the opaque lid is one quad");
        // Glass lid -> it moves to the transparent `ceilings` family instead.
        let mut ship = corridor_ship();
        ship.corridors[0].glass_top = true;
        let m = ship.generate_meshes();
        assert!(m.ceilings_opaque.0.is_empty(), "no opaque lid when glass_top");
        assert_eq!(
            m.ceilings.0.len(),
            opaque_before.ceilings.0.len() + 4,
            "the glass lid joins the zone glass roofs' transparent pass"
        );
        // The lid quad sits at the tube top (the shorter zone's height, minus the z-fight guard),
        // spanning the run -- the ceilings family also holds the ZONE glass roofs, so look for the
        // lid's verts specifically (x inside the 10..20 run at y = 3.0 - 0.01).
        let lid_verts = m
            .ceilings
            .0
            .iter()
            .filter(|v| v.position[0] > 10.0 - 1e-3 && v.position[0] < 20.0 + 1e-3 && (v.position[1] - 2.99).abs() < 1e-3)
            .count();
        assert_eq!(lid_verts, 4, "the glass lid quad sits at height 3.0 - 0.01 over the run");
    }

    #[test]
    fn shell_cuts_open_the_perimeter_where_the_tube_meets_each_zone() {
        let ship = corridor_ship();
        // Home (zone 0): the tube leaves through its x = w (edge 1) face; the cut is the
        // corridor's own 1 m mouth about lat = 5 -> at = 4.5, door-height 2.1.
        let cuts = ship.shell_cuts_for_zone(0);
        assert_eq!(cuts.len(), 1);
        assert_eq!(cuts[0].edge, 1);
        assert!((cuts[0].at - 4.5).abs() < 1e-4, "got {}", cuts[0].at);
        assert!((cuts[0].width - 1.0).abs() < 1e-4);
        assert!((cuts[0].height - 2.1).abs() < 1e-4);
        // Commons (zone 1): the tube enters through its x = 0 (edge 3) face. Edge 3 runs from
        // (0, d) to (0, 0), so at = d - (local lat + w/2) = 8 - 3.5 = 4.5.
        let cuts = ship.shell_cuts_for_zone(1);
        assert_eq!(cuts.len(), 1);
        assert_eq!(cuts[0].edge, 3);
        assert!((cuts[0].at - 4.5).abs() < 1e-4, "got {}", cuts[0].at);
        // A zone the corridor never touches gets no cuts.
        let mut ship3 = corridor_ship();
        ship3.zones.push(zone("bay", (0.0, 0.0, 40.0), 10.0, 10.0, 3.0));
        assert!(ship3.shell_cuts_for_zone(2).is_empty());
    }

    #[test]
    fn removing_a_zone_drops_its_corridors_and_prune_drops_broken_rows() {
        let mut ship = corridor_ship();
        // remove_zone("commons") takes its corridor with it.
        let commons = ship.zone_index("commons").unwrap();
        assert!(ship.remove_zone(commons));
        assert!(ship.corridors.is_empty(), "the dangling corridor went with its zone");
        // prune_invalid_corridors drops a row whose mouth was dragged out of the shared span,
        // keeps the valid shape.
        let mut ship = corridor_ship();
        assert_eq!(ship.prune_invalid_corridors(), 0, "a valid corridor is kept");
        ship.corridors[0].lat = 100.0; // far outside the shared z span (2..10)
        assert_eq!(ship.prune_invalid_corridors(), 1, "the broken row is dropped");
        assert!(ship.corridors.is_empty());
        assert!(ship.validate().is_ok(), "post-prune the ship always validates");
    }

    // ── Shipped-data migration locks (the corridor rework, world coords from the old system) ──

    fn data_dir() -> std::path::PathBuf {
        std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The ship the game runs: the ship file plus the SHIPPED homestead on its default plot, r0-32-0
    /// (never data/homes/homestead.ron, the developer's own home in a checkout).
    fn shipped_ship() -> ShipStructure {
        ShipStructure::load_and_assemble_shipped(&data_dir(), None).expect("the shipped ship assembles at its default plot")
    }

    /// The ship file and the shipped homestead design on their own, as written (no assembly).
    fn shipped_files() -> (ShipStructure, HomeDesign) {
        let ship = ShipStructure::load_ship_file(&data_dir()).expect("the ship file loads");
        let design = HomeDesign::built_in("homestead").expect("the homestead design is built in");
        (ship, design)
    }

    /// v0.789 regression (operator: "there's still a wall in the corridor"):
    /// an INTERVENING zone whose perimeter crosses the tube's path gets the
    /// same door-sized cut the end mouths get. Fixture mirrors the live ship:
    /// a big region zone (his 120x200 Residential) overlapping the run between
    /// home and commons, its west face at x = 7 crossing the 10..20 gap...
    /// here the region spans x 12..40 so only its WEST face (x = 12) sits
    /// inside the tube span (10..20) -- exactly one cut, on edge 3, at lat.
    #[test]
    fn an_intervening_zone_shell_gets_cut_where_the_tube_crosses_it() {
        let mut ship = corridor_ship();
        ship.zones.push(ShipZone {
            id: "region".to_string(),
            label: "Residential".to_string(),
            purpose: "residential".to_string(),
            origin: (12.0, 0.0, 0.0),
            body: body(28.0, 30.0, 4.0),
        });
        let region = ship.zone_index("region").expect("region zone exists");
        let cuts = ship.shell_cuts_for_zone(region);
        assert_eq!(cuts.len(), 1, "exactly the west-face crossing is cut");
        assert_eq!(cuts[0].edge, 3, "west face (x = origin.x) is edge 3");
        // Edge 3 winds -z from z = d: at = d - (local lat + door/2) = 30 - (5 + 0.5).
        assert!((cuts[0].at - 24.5).abs() < 1e-4, "got {}", cuts[0].at);
        assert!((cuts[0].width - 1.0).abs() < 1e-4, "door-sized, not tube-sized");

        // A zone the tube never touches (lat outside its span) cuts nothing.
        ship.zones.push(ShipZone {
            id: "aside".to_string(),
            label: "Aside".to_string(),
            purpose: "storage".to_string(),
            origin: (12.0, 0.0, 20.0),
            body: body(6.0, 6.0, 3.0),
        });
        let aside = ship.zone_index("aside").expect("aside zone exists");
        assert!(ship.shell_cuts_for_zone(aside).is_empty());
    }

    /// Corridor door panels (v0.795): every valid corridor exposes its two END mouths, in world
    /// space, on the zones' facing perimeter planes -- where `corridor_geometry` puts end_from /
    /// end_to and where `shell_cuts_for_zone` opens the apertures.
    #[test]
    fn corridor_mouths_cover_both_tube_ends() {
        let ship = corridor_ship();
        let mouths = ship.corridor_mouths();
        assert_eq!(mouths.len(), 2, "one mouth per tube end");
        for (m, plane) in mouths.iter().zip([10.0f32, 20.0]) {
            assert_eq!(m.axis, CorridorAxis::X);
            assert!((m.plane - plane).abs() < 1e-4, "mouth on the facing shell, got {}", m.plane);
            assert!((m.lat - 5.0).abs() < 1e-4, "aperture centred on the row's lat");
            assert!(m.floor_y.abs() < 1e-4, "sill on the shared deck");
            assert_eq!(m.door, (1.0, 2.1), "the corridor's own door size");
        }
    }

    /// An INTERVENING zone's perimeter crossing (the v0.789 shell-cut case) gets a mouth too, with
    /// its height clamped to that zone's box exactly like the cut; a coplanar second crossing is
    /// deduped (one door pair per world aperture); a zone the tube misses adds nothing.
    #[test]
    fn corridor_mouths_include_intervening_crossings_clamped_and_deduped() {
        let mut ship = corridor_ship();
        // A SHORT region zone whose west face (x = 12) crosses the 10..20 run: its mouth's door
        // height clamps to the 1.8 m box (the 2.1 m door would poke above its shell cut).
        ship.zones.push(zone("region", (12.0, 0.0, 0.0), 28.0, 30.0, 1.8));
        let mouths = ship.corridor_mouths();
        assert_eq!(mouths.len(), 3, "two ends + one crossing");
        let crossing = &mouths[2];
        assert!((crossing.plane - 12.0).abs() < 1e-4, "west face crossing, got {}", crossing.plane);
        assert!((crossing.door.1 - 1.8).abs() < 1e-4, "height clamped to the crossing zone's box");
        assert!((crossing.door.0 - 1.0).abs() < 1e-4, "width stays the corridor's own door");
        // A second zone with a COPLANAR west face at x = 12: still one crossing mouth there
        // (dedup), or two door pairs would z-fight in the same aperture. Its east face lands at
        // x = 20 -- the commons end-mouth plane -- which the strictly-inside test excludes (that
        // aperture already has its end doors).
        ship.zones.push(zone("annex", (12.0, 0.0, 0.0), 8.0, 30.0, 3.0));
        assert_eq!(ship.corridor_mouths().len(), 3, "coplanar + end-coincident planes add nothing");
        // A zone whose span never reaches the tube's lat adds nothing.
        ship.zones.push(zone("aside", (12.0, 0.0, 20.0), 6.0, 6.0, 3.0));
        assert_eq!(ship.corridor_mouths().len(), 3, "an untouched zone contributes no mouth");
    }

    /// A broken corridor row (mouth dragged out of the shared span) gets NO mouths -- exactly the
    /// rows mesh + collision skip, so a door can never float where no tube resolves.
    #[test]
    fn a_broken_corridor_row_gets_no_mouths() {
        let mut ship = corridor_ship();
        ship.corridors[0].lat = 100.0; // far outside the zones' shared z span
        assert!(ship.corridor_mouths().is_empty());
    }

    /// Everything that belongs to the home, in ship metres: its rooms (id, centre, size), its
    /// collision segments, its machines (the home rows of data/machines/home.ron, placed the way
    /// the engine places them) and the spawn point. The moved-plot test compares two of these.
    struct HomeParts {
        rooms: Vec<(String, Vec3, Vec3)>,
        segments: Vec<((f32, f32), (f32, f32))>,
        machines: Vec<(String, (f32, f32, f32))>,
        spawn: Option<Vec3>,
    }

    fn home_parts(ship: &ShipStructure) -> HomeParts {
        let hi = ship.home_zone_index();
        let home = &ship.zones[hi];
        let o = home.origin_vec();
        // The home zone keeps its raw room ids; other zones prefix "<zone>:" and corridors are
        // "corridor_<n>", so the home's rooms are the ones with neither.
        let rooms = ship
            .generate_meshes()
            .room_info
            .into_iter()
            .filter(|r| !r.id.contains(':') && !r.id.starts_with("corridor_"))
            .map(|r| (r.id, r.center, r.dimensions))
            .collect();
        let segments = crate::wall_collision::wall_segments_with_shell_cuts(
            &home.body,
            &ship.shell_cuts_for_zone(hi),
        )
        .into_iter()
        .map(|s| ((s.a.0 + o.x, s.a.1 + o.z), (s.b.0 + o.x, s.b.1 + o.z)))
        .collect();
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let machines_file = crate::machines::MachineHome::load(&root.join("data").join("machines").join("home_cell.ron"))
            .expect("home_cell.ron parses");
        let home_ids: std::collections::HashSet<String> = machines_file
            .all_instances()
            .into_iter()
            .filter(|i| i.zone == "home")
            .map(|i| i.id)
            .collect();
        let machines = machines_file
            .placements(&std::collections::HashMap::new(), Some(&ship.zone_rects()))
            .into_iter()
            .filter(|p| home_ids.contains(&p.id))
            .map(|p| (p.id, p.pos))
            .collect();
        HomeParts { rooms, segments, machines, spawn: ship.home_spawn_world() }
    }

    /// Every way `after` fails to be `before` moved by (dx, 0, dz), as plain sentences (empty when
    /// the whole home moved with its plot).
    fn not_moved_by(before: &HomeParts, after: &HomeParts, dx: f32, dz: f32) -> Vec<String> {
        let d = Vec3::new(dx, 0.0, dz);
        let near = |a: Vec3, b: Vec3| (a - b).abs().max_element() < 1e-3;
        let mut out = Vec::new();
        if before.rooms.len() != after.rooms.len() {
            out.push(format!("room count changed: {} -> {}", before.rooms.len(), after.rooms.len()));
        }
        let rooms_off = before
            .rooms
            .iter()
            .filter(|(id, c, s)| !after.rooms.iter().any(|(i2, c2, s2)| i2 == id && near(*c + d, *c2) && near(*s, *s2)))
            .count();
        if rooms_off > 0 {
            out.push(format!("{rooms_off} of {} rooms did not move with the plot", before.rooms.len()));
        }
        if before.segments.len() != after.segments.len() {
            out.push(format!("segment count changed: {} -> {}", before.segments.len(), after.segments.len()));
        }
        let segs_off: Vec<_> = before
            .segments
            .iter()
            .zip(&after.segments)
            .filter(|((a, b), (a2, b2))| {
                (a.0 + dx - a2.0).abs() > 1e-3
                    || (a.1 + dz - a2.1).abs() > 1e-3
                    || (b.0 + dx - b2.0).abs() > 1e-3
                    || (b.1 + dz - b2.1).abs() > 1e-3
            })
            .collect();
        if !segs_off.is_empty() {
            out.push(format!("{} of {} collision segments did not move with the plot (first, before and after: {:?})", segs_off.len(), before.segments.len(), &segs_off[..segs_off.len().min(3)]));
        }
        let machines_off: Vec<&str> = before
            .machines
            .iter()
            .filter(|(id, p)| {
                !after.machines.iter().any(|(i2, p2)| {
                    i2 == id && near(Vec3::new(p.0, p.1, p.2) + d, Vec3::new(p2.0, p2.1, p2.2))
                })
            })
            .map(|(id, _)| id.as_str())
            .collect();
        if !machines_off.is_empty() {
            out.push(format!(
                "{} of {} home machines did not move with the plot (first: {:?})",
                machines_off.len(),
                before.machines.len(),
                &machines_off[..machines_off.len().min(3)]
            ));
        }
        match (before.spawn, after.spawn) {
            (Some(a), Some(b)) if near(a + d, b) => {}
            (a, b) => out.push(format!("the spawn did not move with the plot: {a:?} -> {b:?}")),
        }
        out
    }

    /// Moving a home's plot by (dx, 0, dz) moves every room, collision segment, machine and the
    /// spawn by exactly that, and nothing of the home stays behind (increment 1a,
    /// docs/design/ship-homes-and-logistics.md section 7). Two moves, on the ring (2026-12-18): the
    /// next plot along the axis, r0-30-0, and the one at the glass end, r0-4-0, each a cell of its own pair with its own
    /// street.
    ///
    /// Seen red 2026-12-24 at r0-32-1, whose far end is a verge from Main Street, with that end taken for an open garden's:
    /// "1 of 56 collision segments did not move with the plot (first, before and after: [(((34.0, 55.0), (0.0, 55.0)), ((13.0, -8.0),
    /// (0.0, -8.0)))])".
    ///
    /// SEEN RED FIRST, on the code and data from before the split, with "move the plot" meaning
    /// the home zone's origin plus its corridor's lat moved by (0, 0, 10):
    ///   259 of 259 home machines did not move with the plot (first: ["shelf_1", "side_table_2", "rug_3"])
    ///   the spawn did not move with the plot: Some(Vec3(53.5, 1.7, 40.5)) -> Some(Vec3(53.5, 1.7, 40.5))
    /// (the 23 rooms and 69 collision segments already moved). Machine offsets were absolute
    /// ship positions clamped into the zone, and the spawn ignored the zone's origin.
    #[test]
    fn moving_the_plot_moves_everything_in_the_home() {
        let before = home_parts(&shipped_ship());
        // Every row of the cell home's household (data/machines/home_cell.ron, 2026-12-18) and
        // every bed and tower of its arrays.
        let household = crate::machines::MachineHome::load(&data_dir().join("machines").join("home_cell.ron")).expect("home_cell.ron parses");
        let home_rows = household.all_instances().iter().filter(|i| i.zone == HOME_ZONE_ID).count();
        assert_eq!(before.machines.len(), home_rows, "every home machine is placed");
        assert!(before.machines.len() > 20, "the household is furnished: {}", before.machines.len());
        // On the ring every home is a cell along the axis from r0-32-0, on this side of Main Street or across it,
        // all at one height.
        let (file, _) = shipped_files();
        for id in ["r0-30-0", "r0-4-0", "r0-32-1"] {
            let (p1, p) = (file.plots[0].origin, file.plots.iter().find(|p| p.id == id).expect("the plot").origin);
            let there = ShipStructure::load_and_assemble_shipped(&data_dir(), Some(id)).unwrap_or_else(|e| panic!("the homestead assembles at {id}: {e}"));
            let (mut was, mut is) = (home_parts(&shipped_ship()), home_parts(&there));
            // Its garden's end or its grass's lies open onto Main Street where that is beside it: the walls on those two lines are left out.
            if p.2 != p1.2 {
                for (h, z) in [(&mut was, p1.2), (&mut is, p.2)] {
                    h.segments.retain(|(a, b)| [z, z + 55.0].iter().all(|z| (a.1 - z).abs().max((b.1 - z).abs()) > 0.3));
                }
                assert!(was.segments.len() > 40, "{} walls left to compare", was.segments.len());
            }
            let failures = not_moved_by(&was, &is, p.0 - p1.0, p.2 - p1.2);
            assert!(failures.is_empty(), "moving the plot to {id} left things behind:\n  {}", failures.join("\n  "));
        }
    }

    /// A tiny ship for the overlap table: a 10 x 100 m Commons at x 20..30, and plots west of
    /// it whose doors run east to it.
    fn plot(id: &str, z: f32, depth: f32, lat: f32) -> Plot {
        Plot {
            id: id.to_string(),
            parent: None,
            kind: "test".to_string(),
            origin: (0.0, 0.0, z),
            size: (10.0, 3.0, depth),
            door: PlotDoor {
                zone: "commons".to_string(),
                lat,
                width: 3.0,
                door_width: 2.0,
                door_height: 2.2,
                glass_top: true,
            },
            neighbourhood: String::new(),
            turned: false,
        }
    }

    fn overlap_fixture(plots: Vec<Plot>, extra_zones: Vec<ShipZone>) -> ShipStructure {
        let mut zones = vec![zone("commons", (20.0, 0.0, 0.0), 10.0, 100.0, 4.0)];
        zones.extend(extra_zones);
        ShipStructure { zones, plots, ..Default::default() }
    }

    /// NESTED PLOTS are never each other's neighbours (increment 2 review, finding 7). `validate`
    /// lets a child plot sit inside its parent (a cabin in its block, "Cabins and Apartments,
    /// later"): with the home on the child, the block drawn as a neighbour put its default shell
    /// over the home; with the home on the block, every child was drawn inside it. A plot beside
    /// them stays a neighbour either way, and while the home is put away every plot is one. Seen
    /// red 2026-10-04 on c98c5465b (only the own plot left out): "on the cabin c1, its block is
    /// drawn as a neighbour: [\"block\", \"g1\", \"r0-46-0\"]".
    #[test]
    fn a_child_plots_parent_is_not_drawn_over_the_home() {
        let child = Plot { parent: Some("block".into()), ..plot("c1", 30.0, 5.0, 32.5) };
        let grandchild = Plot { parent: Some("c1".into()), ..plot("g1", 31.0, 2.0, 32.0) };
        let mut ship = overlap_fixture(vec![plot("block", 30.0, 20.0, 40.0), child, grandchild, plot("r0-46-0", 60.0, 10.0, 65.0)], vec![]);
        let on = |ship: &mut ShipStructure, id: &str| {
            ship.home = Some(HomeAssembly { plot: id.into(), plot_at: 0, kind: "test".into(), turned: false, door: (10.0, 2.5), trunk: (0.0, 0.0), away: false, berth: None, spots: Vec::new() });
            ship.neighbour_plots().map(|p| p.id.clone()).collect::<Vec<_>>()
        };
        assert_eq!(on(&mut ship, "c1"), ["r0-46-0"], "on the cabin c1, its block is drawn as a neighbour: {:?}", on(&mut ship, "c1"));
        assert_eq!(on(&mut ship, "block"), ["r0-46-0"], "on the block, its cabins are drawn inside it");
        assert_eq!(on(&mut ship, "g1"), ["r0-46-0"], "every ancestor, not only the parent");
        assert_eq!(on(&mut ship, "r0-46-0"), ["block", "c1", "g1"], "a plot beside them sees them all");
        ship.home.as_mut().unwrap().away = true;
        assert_eq!(ship.neighbour_plots().count(), 4, "a home put away: every plot is a neighbour's");
    }

    /// validate() refuses overlapping plots, zones and corridor tubes, and lets touching ones,
    /// a child plot inside its parent, and districts through. Each row names what must be
    /// refused (a fragment of the error) or None for a ship that must validate.
    /// Red check, run: making `validate_overlaps` return Ok(()) fails every refusing row.
    #[test]
    fn overlapping_plots_zones_and_tubes_are_refused() {
        let child = |id: &str, parent: &str, z: f32, depth: f32, lat: f32| Plot { parent: Some(parent.to_string()), ..plot(id, z, depth, lat) };
        let mut district_ship = overlap_fixture(vec![plot("r0-32-0", 0.0, 10.0, 5.0)], vec![]);
        district_ship.districts.push(Zone { finish: Default::default(),
            id: "res".into(),
            type_id: "residential".into(),
            origin: (-50.0, 0.0, -50.0),
            size: (200.0, 4.0, 200.0),
            label: String::new(),
            room_type: None,
        });
        let cases: Vec<(&str, ShipStructure, Option<&str>)> = vec![
            ("two plots that touch", overlap_fixture(vec![plot("r0-32-0", 0.0, 10.0, 5.0), plot("r0-30-0", 10.0, 10.0, 15.0)], vec![]), None),
            ("two plots that overlap", overlap_fixture(vec![plot("r0-32-0", 0.0, 10.0, 5.0), plot("r0-30-0", 5.0, 10.0, 12.0)], vec![]), Some("plot 'r0-32-0' overlaps plot 'r0-30-0'")),
            ("a plot on a zone", overlap_fixture(vec![plot("r0-32-0", 50.0, 10.0, 55.0)], vec![zone("bay", (0.0, 0.0, 45.0), 10.0, 10.0, 3.0)]), Some("plot 'r0-32-0' overlaps zone 'bay'")),
            ("two zones that overlap", overlap_fixture(vec![], vec![zone("bay", (0.0, 0.0, 0.0), 22.0, 10.0, 3.0)]), Some("zone 'commons' overlaps zone 'bay'")),
            ("two zones that touch", overlap_fixture(vec![], vec![zone("bay", (10.0, 0.0, 0.0), 10.0, 10.0, 3.0)]), None),
            ("a zone across a plot's corridor", overlap_fixture(vec![plot("r0-32-0", 0.0, 10.0, 5.0)], vec![zone("kiosk", (12.0, 0.0, 4.0), 4.0, 2.0, 3.0)]), Some("zone 'kiosk' overlaps the corridor from plot 'r0-32-0' to commons")),
            ("two corridors that overlap", overlap_fixture(vec![plot("r0-32-0", 0.0, 10.0, 9.0), plot("r0-30-0", 10.0, 10.0, 11.0)], vec![]), Some("the corridor from plot 'r0-32-0' to commons overlaps the corridor from plot 'r0-30-0' to commons")),
            ("a child plot inside its parent", overlap_fixture(vec![plot("block", 30.0, 20.0, 40.0), child("c1", "block", 30.0, 5.0, 32.5)], vec![]), None),
            ("a child plot sticking out of its parent", overlap_fixture(vec![plot("block", 30.0, 20.0, 40.0), child("c1", "block", 48.0, 5.0, 50.5)], vec![]), Some("plot 'c1' is not inside its parent 'block'")),
            ("a district over everything", district_ship, None),
        ];
        let mut wrong = Vec::new();
        for (name, ship, want) in &cases {
            match (ship.validate(), want) {
                (Ok(()), None) => {}
                (Err(e), Some(frag)) if e.contains(frag) => {}
                (got, want) => wrong.push(format!("{name}: wanted {want:?}, got {got:?}")),
            }
        }
        assert!(wrong.is_empty(), "overlap table:\n  {}", wrong.join("\n  "));
    }

    /// Assembly refuses what does not fit, and splitting an assembled ship gives back exactly
    /// the two files it came from (so a save writes nothing it did not read).
    #[test]
    fn assembly_refuses_what_does_not_fit_and_splits_back_into_its_files() {
        let (ship, design) = shipped_files();
        assert!(ship.zone_index(HOME_ZONE_ID).is_none(), "the ship file holds no home");
        // Every home's cell on both sides of Main Street (2026-12-23, home_cells.rs), and what the grid shares among
        // them: four parks and two commons, and twelve cells of meadow with nothing built on them yet (more of all with more
        // columns open).
        let homes: Vec<&str> = ship.plots.iter().filter(|p| crate::ring_plots::shared_cell_plot(&p.id).is_none()).map(|p| p.id.as_str()).collect();
        assert!(homes.len() >= 106, "{} homes", homes.len());
        assert_eq!(ship.plots.iter().filter_map(|p| crate::ring_plots::shared_cell_plot(&p.id)).filter(|(_, cell)| cell.out < 2).count(), 18, "four parks, two commons and twelve meadows");
        assert_eq!(ship.default_plot_id().as_deref(), Some("r0-32-0"));
        let refuse = |s: ShipStructure, d: HomeDesign, plot: &str, frag: &str| {
            let e = s.assemble(d, plot).expect_err(frag);
            assert!(e.contains(frag), "wanted '{frag}', got: {e}");
        };
        refuse(ship.clone(), design.clone(), "p99", "no plot 'p99'");
        let mut cabin = design.clone();
        cabin.kind = "cabin".to_string();
        refuse(ship.clone(), cabin, "r0-32-0", "takes a homestead home, not a cabin");
        // The design's door is in its x = 0 wall, the one facing the street (ring_plots.rs).
        let mut moved_door = design.clone();
        moved_door.door = (0.0, 5.0);
        refuse(ship.clone(), moved_door, "r0-30-0", "does not meet");
        let mut inner_door = design.clone();
        inner_door.door = (8.0, design.door.1);
        refuse(ship.clone(), inner_door, "r0-32-0", "is not on its");
        let mut big = design.clone();
        big.body.width = 60.0;
        refuse(ship.clone(), big, "r0-32-0", "does not fit plot 'r0-32-0'");
        // The right lat through the wrong wall (the critic's case): a plot ACROSS r0-30-0's street, on
        // its fore side a metre off it, its door lat r0-30-0's. The lat meets the design's door, but the
        // door is in the home's x = 0 wall, facing away from the street, and the corridor would cut
        // the far one. Red check, run: without the door-face check this plot assembles, and this
        // refusal fails.
        let mut across_ship = ship.clone();
        let mut across = across_ship.plots.iter().find(|p| p.id == "r0-30-0").cloned().expect("r0-30-0");
        let street = across_ship.zones.iter().find(|z| z.id == across.door.zone).expect("r0-30-0's street").origin;
        across.id = "across".to_string();
        across.origin.0 = street.0 - design.body.width - 1.0;
        across_ship.plots.push(across);
        refuse(across_ship, design.clone(), "across", "not through the homestead design's door at");
        let assembled = ship.clone().assemble(design.clone(), "r0-32-0").expect("assembles");
        refuse(assembled.clone(), design.clone(), "r0-30-0", "zone named 'home'");

        assert_eq!(ron_of(&assembled.ship_file()), ron_of(&ship), "the ship file comes back unchanged");
        assert_eq!(ron_of(&assembled.home_design().expect("assembled")), ron_of(&design), "the home design comes back unchanged");
        assert_eq!(assembled.home_plot().map(|p| p.id.as_str()), Some("r0-32-0"));
        let home = &assembled.zones[assembled.home_zone_index()];
        assert_eq!((home.id.as_str(), home.origin), ("home", (0.0, 0.0, 0.0)), "the home sits at r0-32-0's origin");
    }

    /// RON text of either file type, for the round-trip comparisons above.
    fn ron_of<T: Serialize>(v: &T) -> String {
        ron::ser::to_string(v).expect("serializes")
    }

    /// A copy of the shipped data files in a temp dir, for the save tests: the generated ship's files, and the
    /// player's own home as a fresh install starts it (the shipped design under the own-home
    /// header, `get_embedded`), never the checkout's data/homes/homestead.ron, the developer's
    /// own home (with one wall added there by an editor Save, `save_assembled_never_writes_the_
    /// shipped_home_default` failed "the player's own home has the new wall: left 29, right 28").
    fn temp_data_dir(name: &str) -> humanity_core::test_temp::TempPath {
        let dir = temp_path(name);
        crate::ring_plots::copy_world_ship_files(&data_dir(), &dir).expect("copy the generated ship's files");
        let own = dir.join(HOME_DESIGNS_DIR).join("homestead.ron");
        std::fs::create_dir_all(own.parent().unwrap()).unwrap();
        std::fs::write(&own, humanity_core::embedded_data::get_embedded("homes/homestead.ron").expect("the own home is built in")).unwrap();
        dir
    }

    /// THE SHIPPED DEFAULT IS NEVER SAVED OVER (ship homes increment 2 review, finding 5). The
    /// editor's Save writes this player's own home (data/homes/<kind>.ron); the shipped default a
    /// neighbour is drawn as (`HomeDesign::built_in`) is a file of its own
    /// (`embedded_data::SHIPPED_HOMES_DIR`), which a Save leaves byte for byte, and which is the
    /// very file the exe embeds. Before, the two were one file: a Save in a repo checkout became
    /// every neighbour's home at the next build, and every rig refused the exe as stale until
    /// then. Seen red 2026-10-04 with the shipped default at data/homes/homestead.ron (the
    /// c98c5465b layout): "the editor's Save wrote over the shipped default
    /// homes/homestead.ron".
    #[test]
    fn save_assembled_never_writes_the_shipped_home_default() {
        use humanity_core::embedded_data::{shipped_home_design, SHIPPED_HOMES_DIR};
        let dir = temp_data_dir("shipped_home_untouched");
        let shipped_rel = format!("{SHIPPED_HOMES_DIR}/homestead.ron");
        let shipped = dir.join(&shipped_rel);
        std::fs::create_dir_all(shipped.parent().unwrap()).unwrap();
        std::fs::copy(data_dir().join(&shipped_rel), &shipped).unwrap();
        let before = std::fs::read(&shipped).unwrap();
        let walls = HomeDesign::built_in("homestead").unwrap().body.walls.len();
        let mut ship = ShipStructure::load_and_assemble(&dir, None).expect("assembles");
        let hi = ship.home_zone_index();
        ship.zones[hi].body.walls.push(ron::from_str("(a: (1.0, 1.0), b: (3.0, 1.0))").unwrap());
        ship.save_assembled(&dir).expect("a Save writes the home");
        assert!(std::fs::read(&shipped).unwrap() == before, "the editor's Save wrote over the shipped default {shipped_rel}");
        let own = HomeDesign::load(&dir, "homestead").expect("the saved home loads");
        assert_eq!(own.body.walls.len(), walls + 1, "the player's own home has the new wall");
        assert_eq!(HomeDesign::built_in("homestead").unwrap().body.walls.len(), walls, "the neighbours' default does not");
        // The file under data/ that a person edits to change the default is the one the exe embeds.
        let repo = std::fs::read_to_string(data_dir().join(&shipped_rel)).unwrap().replace("\r\n", "\n");
        assert_eq!(repo, shipped_home_design("homestead").unwrap().replace("\r\n", "\n"), "data/{shipped_rel} is not what the exe embeds");
    }

    /// A Save never writes over a design file someone is halfway through editing (BUG-615,
    /// 2026-12-21): the home was loaded, the file on disk then stopped loading, and the Save is
    /// refused with the file and the line until it loads again.
    /// Seen red 2026-12-22 without the check in `save_assembled`: "a Save over a half-written file is
    /// refused" (it answered "Saved your home.").
    #[test]
    fn bug_615_a_save_never_writes_over_a_design_that_does_not_load() {
        let dir = temp_data_dir("save_over_a_broken_design");
        let ship = ShipStructure::load_and_assemble(&dir, None).expect("assembles");
        ship.save_assembled(&dir).expect("a Save writes the home");
        let file = dir.join(HOME_DESIGNS_DIR).join("homestead.ron");
        let whole = std::fs::read_to_string(&file).unwrap();
        let half: String = whole.chars().take(whole.chars().count() / 2).collect();
        std::fs::write(&file, &half).unwrap();
        let why = ship.save_assembled(&dir).expect_err("a Save over a half-written file is refused");
        assert!(why.starts_with("your home was not saved: ") && why.contains("homestead.ron"), "{why}");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), half, "the half-written file is as it was");
        std::fs::write(&file, &whole).unwrap();
        ship.save_assembled(&dir).expect("and once it loads again, the Save goes through");
    }

    /// The plot a home of a kind goes on when nothing names one: the default plot when it is of
    /// that kind, else the first plot of that kind, else none.
    ///
    /// Seen red 2026-10-12 with the default plot skipped (always the first of the kind): "the
    /// default plot, when it is a cabin" failed (r0-38-0 for r0-40-0).
    #[test]
    fn the_default_plot_of_a_kind_is_the_default_when_it_is_that_kind() {
        let mut ship = ShipStructure::load_ship_file(&data_dir()).expect("the ship file loads");
        assert_eq!(ship.default_plot_of_kind("homestead").as_deref(), Some("r0-32-0"), "the shipped default plot");
        assert_eq!(ship.default_plot_of_kind("palace"), None, "no plot of that kind");
        for id in ["r0-38-0", "r0-40-0"] {
            ship.plots.iter_mut().find(|p| p.id == id).expect("the plot").kind = "cabin".into();
        }
        assert_eq!(ship.default_plot_of_kind("cabin").as_deref(), Some("r0-38-0"), "the first cabin plot");
        ship.default_plot = Some("r0-40-0".into());
        assert_eq!(ship.default_plot_of_kind("cabin").as_deref(), Some("r0-40-0"), "the default plot, when it is a cabin");
        assert_eq!(ship.default_plot_of_kind("homestead").as_deref(), Some("r0-32-0"), "the first homestead, the default being a cabin");
    }

    /// Saving writes the home design, and never the home's origin: a home moved in the editor is
    /// back on its plot after a reload. The ship itself is made from the generator's files
    /// (`ring_plots`) and is never written by a save.
    #[test]
    fn saving_writes_the_home_and_never_its_origin() {
        let dir = temp_data_dir("save_split");
        let mut ship = ShipStructure::load_and_assemble(&dir, None).expect("assembles");
        let hi = ship.home_zone_index();
        let on_plot = ship.zones[hi].origin;
        ship.zones[hi].body.walls.push(ron::from_str("(a: (1.0, 1.0), b: (3.0, 1.0))").unwrap());
        ship.zones[hi].origin = (500.0, 0.0, 500.0); // moved in the editor: never saved
        let note = ship.save_assembled(&dir).expect("a save writes the home");
        assert_eq!(note, "Saved your home.");
        let back = ShipStructure::load_and_assemble(&dir, None).expect("reassembles");
        let bh = &back.zones[back.home_zone_index()];
        assert_eq!(bh.body.walls.len(), ship.zones[hi].body.walls.len(), "the new wall was saved");
        assert_eq!(bh.origin, on_plot, "the home is back on its plot");
        assert!(!dir.join("blueprints").exists(), "no ship file is written");
    }

    #[test]
    fn the_shipped_ron_has_no_wall_coplanar_with_a_corridor_mouth() {
        // Guards the other half of the migration: the two authored door walls that used to sit ON
        // the perimeter at the corridor mouths (home (55,38)-(55,42), commons (0,18)-(0,22)) are
        // gone. If someone re-authors a wall flush with a mouth, the z-fight comes back. Every
        // corridor is checked (the street's runs along Z, so its mouth planes are z planes).
        let ship = shipped_ship();
        for c in &ship.corridors {
            let g = ship.corridor_geometry(c).expect("resolves");
            // (along the run, across the run) for a point (x, z).
            let split = |x: f32, z: f32| match g.axis {
                CorridorAxis::X => (x, z),
                CorridorAxis::Z => (z, x),
            };
            for zi in [g.from_zone_idx, g.to_zone_idx] {
                let z = &ship.zones[zi];
                let o = z.origin_vec();
                for wall in &z.body.walls {
                    let (a_run, a_lat) = split(o.x + wall.a.0, o.z + wall.a.1);
                    let (b_run, b_lat) = split(o.x + wall.b.0, o.z + wall.b.1);
                    for plane in [g.start, g.end] {
                        let on_plane = (a_run - plane).abs() < 1e-3 && (b_run - plane).abs() < 1e-3;
                        let overlaps_mouth = a_lat.min(b_lat) < g.lat + g.door_from.0 * 0.5
                            && a_lat.max(b_lat) > g.lat - g.door_from.0 * 0.5;
                        assert!(
                            !(on_plane && overlaps_mouth),
                            "zone '{}' has an authored wall coplanar with the {} -> {} mouth at {plane}",
                            z.id,
                            c.from_zone,
                            c.to_zone
                        );
                    }
                }
            }
        }
    }
}

/// Increment 1b of docs/design/ship-homes-and-logistics.md: what a relay hands out (plots, their
/// arrival points, the Commons for guests) and the ship fingerprint both sides compare.
#[cfg(test)]
mod plot_handout_tests {
    use super::*;

    fn data_dir() -> std::path::PathBuf {
        std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The shipped home design names its door, and the relay's arrival for that door on every
    /// plot is exactly where the game's camera lands once the home is assembled there (the game's
    /// own path, `assemble` then `home_spawn_world`), inside that plot's box.
    ///
    /// Since ship homes increment 6 (lane 1A) the ship holds cabins too: each plot is checked
    /// with the door of its own kind's shipped design, which is what that plot's holder's game
    /// names.
    #[test]
    fn every_plot_spawn_is_where_the_game_stands_on_it() {
        let plots = ShipPlots::load(&data_dir()).expect("the shipped plots load");
        assert!(plots.plots.len() >= 2, "two plots at least: {:?}", plots.plots);
        let door = ShipStructure::load_and_assemble_shipped(&data_dir(), None).unwrap().home_arrival_local();
        assert!(door.is_some(), "the shipped home design names its door");
        // The homes: the plots a start offers (nobody is handed a park).
        let starts = crate::starts::Starts::load(&data_dir());
        let file = ShipStructure::load_ship_file(&data_dir()).expect("the generated ship");
        let of_each = crate::test_homes::one_of_each_kind(&file);
        for p in plots.plots.iter().filter(|p| starts.for_plot_kind(&p.kind).is_some() && of_each.contains(&p.id)) {
            let ship = file.clone().assemble(HomeDesign::built_in(&p.kind).expect("the shipped design"), &p.id).expect("assembles");
            let cam = ship.home_spawn_world().expect("the design has a spawn");
            let door = HomeDesign::built_in(&p.kind).and_then(|d| d.body.spawn);
            assert!(door.is_some(), "the shipped {} design names its door", p.kind);
            let relay = p.arrival(door);
            assert!((cam - relay).length() < 1e-4, "{}: relay {relay:?}, game {cam:?}", p.id);
            // And it is inside the plot's own box.
            let (lo, hi) = ship.plots.iter().find(|q| q.id == p.id).unwrap().aabb();
            assert!(cam.cmpge(lo).all() && cam.cmple(hi).all(), "{}'s spawn {cam:?} is outside its box", p.id);
        }
        // A guest arrives in the Commons, inside its box on the ring (since 2026-12-18 the generated
        // world ship's, data/ship/shared_places.ron).
        let g = plots.guest_spawn.expect("the ship has a Commons");
        let ship = ShipStructure::load_ship_file(&data_dir()).expect("the generated ship");
        let commons = &ship.zones[ship.zone_index("commons").expect("the Commons is a zone")];
        let o = commons.origin_vec();
        let (lo, hi) = (o, o + Vec3::new(commons.body.width, commons.body.height, commons.body.depth));
        assert!(g.cmpge(lo).all() && g.cmple(hi).all(), "guest spawn {g:?} is outside the Commons {lo:?}..{hi:?}");
        assert_eq!(plots.ship_id, "steel_ship", "the world ship drums.ron names");
    }

    /// The player's own door, as the game sends it (`home_arrival_local`), arrives on any plot
    /// exactly where the game's camera lands when its home is assembled there, and a door with
    /// a moved spawn (the build-mode avatar) arrives at the moved point, not the default
    /// design's. A door off the plot is kept on it; one that is not a number is ignored. Seen
    /// red 2026-10-03 with `arrival` ignoring the door (the first 1b relay, which always used
    /// the default design's spawn): "p1: relay Vec3(53.5, 1.7, 40.5), game Vec3(12.5, 1.7, 30.0)".
    /// No door named now arrives in the middle of the plot (the second review); with `arrival`
    /// put back to the default design's door for that: "no door named: the middle of the plot".
    /// (The homestead goes on the homestead plots only: since increment 6 the ship holds cabins,
    /// which `assemble` refuses it.)
    #[test]
    fn the_players_own_door_arrives_where_their_home_is_entered() {
        let plots = ShipPlots::load(&data_dir()).expect("the shipped plots load");
        let mut ship = ShipStructure::load_and_assemble_shipped(&data_dir(), None).expect("assembles on r0-32-0");
        let home = ship.home_zone_index();
        ship.zones[home].body.spawn = Some((12.5, 30.0)); // the player moved their door
        let door = ship.home_arrival_local().expect("an assembled home has a door");
        assert_eq!(door, (12.5, 30.0));
        let of_each = crate::test_homes::one_of_each_kind(&ship);
        for p in plots.plots.iter().filter(|p| of_each.contains(&p.id)) {
            let there = ship.ship_file().assemble(ship.home_design().unwrap(), &p.id).expect("fits");
            let cam = there.home_spawn_world().unwrap();
            assert!((p.arrival(Some(door)) - cam).length() < 1e-4, "{}: relay {:?}, game {cam:?}", p.id, p.arrival(Some(door)));
            assert_eq!(there.home_arrival_local(), Some(door), "plot-local, so the same on every plot");
        }
        let p1 = plots.plot("r0-32-0").unwrap();
        let middle = Vec3::new(p1.origin.0 + p1.size.0 * 0.5, 1.7, p1.origin.2 + p1.size.2 * 0.5);
        assert!((p1.arrival(None) - middle).length() < 1e-4, "no door named: the middle of the plot");
        assert!((p1.arrival(Some((f32::NAN, 3.0))) - middle).length() < 1e-4, "not a number: ignored");
        let edge = p1.arrival(Some((1000.0, -5.0)));
        assert!((edge - Vec3::new(p1.origin.0 + p1.size.0, 1.7, p1.origin.2)).length() < 1e-4, "kept on the plot: {edge:?}");
    }

    /// A home with NO authored door names none in its join, and the relay and the game then both
    /// take the middle of the plot actually handed out, on plots of any size. Here the last plot
    /// this side of Main Street is made larger than the first (planned apartment plots will
    /// differ in size), the home is built on the first, and the relay hands out the larger one.
    ///
    /// Seen red 2026-10-03 with `home_arrival_local` put back to sending the middle of the plot
    /// the home was built on (the 65b3e2c0c game): "a doorless home on the larger p2: the relay
    /// spawns at Vec3(27.5, 1.7, 143.5), the game stands at Vec3(31.5, 1.7, 159.0)".
    #[test]
    fn a_home_with_no_door_arrives_in_the_middle_of_the_plot_it_is_given() {
        let mut file = ShipStructure::load_ship_file(&data_dir()).unwrap();
        // The last homestead on this side of Main Street with its door on the even rows' side. The one behind it, across
        // the back fence, and the column past it give it the ground to grow over.
        let last = file.plots.iter().filter_map(|p| crate::home_cells::PlotKey::of(&p.id)).filter(|k| k.out == 0 && k.row % 2 == 0).last().expect("a homestead plot");
        let (id, behind) = (last.to_string(), crate::home_cells::PlotKey { row: last.row + 1, ..last }.to_string());
        file.plots.retain(|p| p.id != behind && crate::home_cells::PlotKey::of(&p.id).is_none_or(|k| k.from_main_street() != 1));
        let big = file.plots.iter().position(|p| p.id == id).expect("the plot");
        // Wider up to the street (x 65) and deeper: 63 x 120 m against r0-32-0's 55 x 89.
        file.plots[big].size.0 += 8.0;
        file.plots[big].size.2 += 31.0;
        let mut design = ShipStructure::load_and_assemble_shipped(&data_dir(), None).unwrap().home_design().unwrap();
        design.body.spawn = None;
        let ship = file.clone().assemble(design.clone(), "r0-32-0").expect("the doorless home stands on r0-32-0");
        // The relay's side: what it spawns at on the plot it hands out, from what the join says.
        let relay = ShipPlots::of_ship(&file).plot(&id).unwrap().arrival(ship.home_arrival_local());
        // The game's side: where its home's arrival point stands on that plot.
        let game = ShipStructure::plot_spawn(&file.plots[big], &design);
        assert!(
            (relay - game).length() < 1e-4,
            "a doorless home on the larger {id}: the relay spawns at {relay:?}, the game stands at {game:?}"
        );
        assert_eq!(ship.home_arrival_local(), None, "a home with no door names none");
    }

    /// A HOME WITHOUT A KITCHEN REACHES A MESS HALL WITHIN FIVE MINUTES, AND EVERY HOME WITHIN THIRTEEN
    /// (docs/design/ship-homes-and-logistics.md section 2.9, the rule that a household without a kitchen of
    /// its own still eats; plan 3.3). Every home aboard cooks for itself since the cabins went (2026-12-18),
    /// and since 2026-12-23 the homes stand all along the ring, whose mess halls are near its middle: the
    /// twelve homes until then were all within five minutes. Held for the homes beside Main Street: the ones further round the ring
    /// are as far from it as they are, until the ring's other town centres stand (ship-generator.md section 11). From every plot's door, along the
    /// ship's corridors, to the middle of the nearest `mess_hall` volume, at 1.4 m/s, an adult's walking pace. The walk is the corridor graph:
    /// each plot's door corridor (with the plot's own shipped design on it), the ship's corridors
    /// between zones, and a straight line between any two points of one zone (interior walls are
    /// not walked around: the Commons' room block adds about 10 m to a walk to its mess hall).
    ///
    /// Seen red 2026-10-12 on the ship without the South Commons (its zone and corridor taken out
    /// of the loaded file): "over five minutes from the nearest mess hall: p5 5.0 min (423 m), p6
    /// 6.2 min (522 m), p7 7.4 min (621 m), p8 8.6 min (720 m), p9 9.7 min (819 m), p10 10.9 min
    /// (918 m), p11 12.1 min (1017 m), p12 13.3 min (1116 m)". With it the farthest was r0-40-0, 4.6
    /// minutes (386 m) from the South Commons.
    #[test]
    fn every_home_reaches_a_mess_hall_in_time() {
        let file = crate::test_homes::ship_with_columns(2);
        let walks = minutes_to_a_mess_hall(&file);
        assert_eq!(walks.len(), file.plots.len(), "every plot's door is on the corridor graph: {walks:?}");
        let cooks = |id: &str| file.plots.iter().any(|p| p.id == id && p.kind == crate::ring_plots::PLOT_KIND);
        let within = |id: &str| if cooks(id) { 13.0 } else { 5.0 };
        let far = |w: &&(String, f32, f32)| w.1 > within(&w.0) && crate::ring_plots::shared_cell_plot(&w.0).is_none();
        let over: Vec<String> = walks.iter().filter(far).map(|(id, minutes, metres)| format!("{id} {minutes:.1} min ({metres:.0} m)")).collect();
        assert!(over.is_empty(), "too far from the nearest mess hall: {}", over.join(", "));
    }

    /// Each plot's walk from its door to the middle of the nearest mess hall: (plot id, minutes
    /// at 1.4 m/s, metres), along the corridor graph `every_home_reaches_a_mess_hall_in_time` describes.
    /// A plot whose door does not reach a mess hall is left out.
    fn minutes_to_a_mess_hall(ship: &ShipStructure) -> Vec<(String, f32, f32)> {
        const WALK_M_PER_S: f32 = 1.4;
        let xz = |v: Vec3| glam::Vec2::new(v.x, v.z);
        // Points on the floor and the zone each stands in (None: a plot's door, inside a home).
        let mut nodes: Vec<(glam::Vec2, Option<usize>)> = Vec::new();
        let mut edges: Vec<(usize, usize, f32)> = Vec::new();
        let add = |nodes: &mut Vec<(glam::Vec2, Option<usize>)>, p: glam::Vec2, zone: Option<usize>| {
            nodes.push((p, zone));
            nodes.len() - 1
        };
        for c in &ship.corridors {
            let Ok(g) = ship.corridor_geometry(c) else { continue };
            let a = add(&mut nodes, xz(g.end_from), Some(g.from_zone_idx));
            let b = add(&mut nodes, xz(g.end_to), Some(g.to_zone_idx));
            edges.push((a, b, g.end_from.distance(g.end_to)));
        }
        // Ways that meet edge to edge (the ring's streets and its spine, open all round, 2026-12-18)
        // join where they touch: a point in each, no walk between.
        for i in 0..ship.zones.len() {
            for j in i + 1..ship.zones.len() {
                let (a, b) = (&ship.zones[i], &ship.zones[j]);
                if a.body.open_shell.is_empty() || b.body.open_shell.is_empty() {
                    continue;
                }
                let lo = (a.origin.0.max(b.origin.0), a.origin.2.max(b.origin.2));
                let hi = ((a.origin.0 + a.body.width).min(b.origin.0 + b.body.width), (a.origin.2 + a.body.depth).min(b.origin.2 + b.body.depth));
                if hi.0 >= lo.0 - 1e-3 && hi.1 >= lo.1 - 1e-3 {
                    let p = glam::Vec2::new((lo.0 + hi.0) * 0.5, (lo.1 + hi.1) * 0.5);
                    let x = add(&mut nodes, p, Some(i));
                    let y = add(&mut nodes, p, Some(j));
                    edges.push((x, y, 0.0));
                }
            }
        }
        let mut doors: Vec<(String, usize)> = Vec::new();
        for p in &ship.plots {
            let Ok(g) = ship.plot_door_tube(p, HomeDesign::built_in_ref(&p.kind)) else { continue };
            let a = add(&mut nodes, xz(g.end_from), None);
            let b = add(&mut nodes, xz(g.end_to), Some(g.to_zone_idx));
            edges.push((a, b, g.end_from.distance(g.end_to)));
            doors.push((p.id.clone(), a));
        }
        let mut halls: Vec<usize> = Vec::new();
        for (zi, z) in ship.zones.iter().enumerate() {
            for v in z.body.zones.iter().filter(|v| v.type_id == "mess_hall") {
                let centre = glam::Vec2::new(z.origin.0 + v.origin.0 + v.size.0 * 0.5, z.origin.2 + v.origin.2 + v.size.2 * 0.5);
                halls.push(add(&mut nodes, centre, Some(zi)));
            }
        }
        for i in 0..nodes.len() {
            for j in i + 1..nodes.len() {
                if nodes[i].1.is_some() && nodes[i].1 == nodes[j].1 {
                    edges.push((i, j, nodes[i].0.distance(nodes[j].0)));
                }
            }
        }
        let mut out = Vec::new();
        for (id, start) in doors {
            // Dijkstra on a graph of a few dozen points.
            let mut dist = vec![f32::INFINITY; nodes.len()];
            let mut done = vec![false; nodes.len()];
            dist[start] = 0.0;
            while let Some(u) = (0..nodes.len()).filter(|&i| !done[i] && dist[i].is_finite()).min_by(|&a, &b| dist[a].total_cmp(&dist[b])) {
                done[u] = true;
                for &(a, b, w) in &edges {
                    let v = if a == u { b } else if b == u { a } else { continue };
                    if dist[u] + w < dist[v] {
                        dist[v] = dist[u] + w;
                    }
                }
            }
            let metres = halls.iter().map(|&h| dist[h]).fold(f32::INFINITY, f32::min);
            if metres.is_finite() {
                out.push((id, metres / WALK_M_PER_S / 60.0, metres));
            }
        }
        out
    }

    /// The fingerprint: the same for the ship file and any ship assembled from it (whichever
    /// plot the home stands on), unchanged by comments, number formatting or the rebuild's corner
    /// normalisation, and changed by a moved plot.
    #[test]
    fn the_ship_hash_names_the_ship_file_and_nothing_else() {
        let file = ShipStructure::load_ship_file(&data_dir()).unwrap();
        let h = file.ship_hash();
        assert_eq!(h.len(), 16);
        for plot in ["r0-32-0", "r0-30-0"] {
            let ship = ShipStructure::load_and_assemble_shipped(&data_dir(), Some(plot)).unwrap();
            assert_eq!(ship.ship_hash(), h, "assembled on {plot}, the ship is the same ship");
        }
        // Reformatting the text (comments gone, pretty printing) is the same ship.
        let reprinted = ron::ser::to_string_pretty(&file, ron::ser::PrettyConfig::default()).unwrap();
        let reparsed: ShipStructure = ron::from_str(&reprinted).unwrap();
        assert_eq!(reparsed.ship_hash(), h);
        // The game's rebuild normalises every corner (engine/home_meshes.rs rebuild_homestead),
        // and a rejoin's welcome is checked against the ship after that: the shipped corners are
        // already on the grid, so the hash survives it.
        let mut rebuilt = ShipStructure::load_and_assemble_shipped(&data_dir(), Some("r0-30-0")).unwrap();
        for z in rebuilt.zones.iter_mut() {
            for w in z.body.walls.iter_mut() {
                w.a = crate::home_structure::quantize_corner(w.a);
                w.b = crate::home_structure::quantize_corner(w.b);
            }
        }
        assert_eq!(rebuilt.ship_hash(), h, "the rebuild's corner normalisation changed the ship");
        // A moved plot is a different ship: positions would no longer agree.
        let mut moved = file.clone();
        moved.plots[1].origin.2 += 1.0;
        assert_ne!(moved.ship_hash(), h);
    }

    /// THE OPEN PLOTS ARE NEVER PART OF THE SHIP (ship homes 5b, plan section 3.7). Which
    /// neighbours' plots this game may walk into, and which one it lights, is its own business:
    /// with r0-32-0 open and lit on a ship assembled on r0-30-0, the hash a relay compares and the ship file
    /// an editor writes are exactly those of the same ship with nothing open, and the assembled
    /// ship's own text never mentions them either.
    /// Seen red 2026-10-12 with `#[serde(skip)]` on `open` replaced by `#[serde(default)]`:
    /// "opening p1 changed the ship's hash", left "d7af1b57e32972e2", right "a0ef8a6b2a12dd81" (the
    /// hashes of that run).
    #[test]
    fn the_open_plots_are_never_part_of_the_ship() {
        let closed = ShipStructure::load_and_assemble_shipped(&data_dir(), Some("r0-30-0")).unwrap();
        let mut open = closed.clone();
        open.open = OpenPlots { plots: ["r0-32-0".to_string()].into_iter().collect(), lit: Some("r0-32-0".into()) };
        assert_ne!(open.open, closed.open, "r0-32-0 really is open on one of them");
        assert_eq!(open.ship_hash(), closed.ship_hash(), "opening r0-32-0 changed the ship's hash");
        let text = |s: &ShipStructure| ron::ser::to_string_pretty(s, ron::ser::PrettyConfig::default()).unwrap();
        assert_eq!(text(&open.ship_file()), text(&closed.ship_file()), "the ship file is the same");
        assert_eq!(text(&open), text(&closed), "the assembled ship's own text is the same");
    }
}

/// Ship homes increment 7, Wave 0 (docs/design/ship-homes-increment-7-plan.md section 2): the
/// storey fields leave every shipped file, and so the ship's hash, exactly as they were.
#[cfg(test)]
mod storey_fields_tests {
    use super::*;

    /// THE STOREY FIELDS MOVE NO SHIPPED FILE. `HomeStructure::floors` and `InteriorWall::base`
    /// are left out of a file while unused, so the ship file and every shipped home design
    /// re-serialize byte for byte as they did, and the ship hashes as it did: a game built before
    /// storeys still meets this ship as the same ship.
    ///
    /// The values are PINNED, computed on the code before Wave 0 (commit 510d91c8f, 2026-10-20) by
    /// a throwaway capture over the same calls, to prove the new fields do not move them. They are
    /// FNV-1a 64 of the RON text: compact (`ron::ser::to_string`, what `ship_hash` hashes) and
    /// pretty with struct names off (what an editor Save writes). When a shipped file changes ON
    /// PURPOSE (lane R grows the homestead plots in the ship file, lane C1 gives the homestead its
    /// upper floor), replace that file's pins with the values this test prints and say why in the
    /// commit; a pin that moves when nobody meant to change the file is the bug it is here for.
    ///
    /// Seen red 2026-10-20 with `floors` written even when empty: all seven moved, among them
    /// "ship_hash, data/blueprints/ship_structure.ron: pinned effbdfbec3360115, now a327f9b37c384935"
    /// and "homes/shipped/homestead.ron, compact: pinned 7f2c00ab2c30e0ce, now 2272e8546b075515".
    ///
    /// MOVED ON PURPOSE 2026-10-20 (lane R of increment 7): the twelve homestead plots grew from
    /// 3.0 to 6.0 m in the ship file, so its three pins changed: "ship_hash, ...ship_structure.ron:
    /// pinned effbdfbec3360115, now 507bc93bce4f4dbf", the same for the ship built into the exe, and
    /// "ship file, pretty: pinned 2f24b7a1c04beedd, now f25a9d8398e84427". The home designs' four
    /// pins did not move. effbdfbec3360115 is now an older game's ship
    /// (`an_older_game_is_refused_as_another_ship`).
    ///
    /// MOVED ON PURPOSE 2026-11-13 (the room program, approved that day; docs/design/home-grid.md
    /// section 17): the ship
    /// file gained the room program's two homestead plots, h1 and o1, and the residential district
    /// grew to hold them, so its three pins changed: "ship_hash, ...ship_structure.ron: pinned
    /// 507bc93bce4f4dbf, now fbdcd7525835df6b", the same for the built-in ship, and "ship file,
    /// pretty: pinned f25a9d8398e84427, now 64dd9eaa4aeec3b1"; and the console room joined the
    /// homestead's great room, so the homestead's two moved: compact 2cc6884c34f201cf to
    /// 395ca90c0b7aea56, pretty cdbe1eb1e7b9cdb4 to e8477b1870a5c5ca. The cabin's did not move.
    ///
    /// MOVED ON PURPOSE again 2026-11-13 (the same doc, section 10, the operator's "a street of their
    /// own for now"): the ship file gained Row Street (its street, five alleys, green, the lane from
    /// First Street and the twenty row house plots r1 to r20), so its three pins changed: "pinned
    /// fbdcd7525835df6b, now 92f6b6a8296ea952" for the file and the built-in ship, and "ship file,
    /// pretty: pinned 64dd9eaa4aeec3b1, now f6e8760010cf92d6". The new `open_shell` field is left out
    /// of a body's file while empty, so the homestead's and the cabin's pins did not move.
    ///
    /// MOVED ON PURPOSE 2026-12-11 (the operator deleted the room program's draft homes: "Let's go
    /// through and delete the old stuff. Since the design is just placeholder."): the ship file lost
    /// h1, o1, Row Street and r1 to r20, and the residential district went back to x 100, so its
    /// three pins changed: "pinned 680c871f1a6cafb7, now 9b501964ff0dc07c" for the file and the
    /// built-in ship, and "ship file, pretty: pinned 712b772bc61ea77d, now 445658235879f2a8". The
    /// homestead's and the cabin's pins did not move.
    #[test]
    fn the_storey_fields_move_no_shipped_file() {
        // ron's PrettyConfig::default() ends lines with "\r\n" on Windows and "\n" everywhere else,
        // so the pretty pins only held on Windows: the first Linux CI run of this battery
        // (2026-11-28, the arm64 server build) failed on all three pretty lines. One line ending
        // for every platform, so the pins mean the same bytes on Windows, Linux and arm64.
        let pretty = || ron::ser::PrettyConfig::default().struct_names(false).new_line("\n".to_string());
        let fnv = |text: String| format!("{:016x}", fnv1a64(text.as_bytes()));
        // The ship's three pins went with the seed ship's file (2026-12-18): the ship is generated
        // now (`ring_plots`), the same on every computer from the same files.
        let mut now: Vec<(String, String)> = Vec::new();
        for kind in ["homestead"] {
            let design = HomeDesign::built_in(kind).expect("the shipped design is built in");
            now.push((format!("homes/shipped/{kind}.ron, compact"), fnv(ron::ser::to_string(&design).unwrap())));
            now.push((format!("homes/shipped/{kind}.ron, pretty"), fnv(ron::ser::to_string_pretty(&design, pretty()).unwrap())));
        }
        const PINNED: [&str; 2] = [
            // The homestead's upper floor (increment 7, lane C1, 2026-10-20) moved these two on
            // purpose; before it they were 7f2c00ab2c30e0ce and d015569462471165. Then ramp-1
            // became the train platform's 1:17 boarding ramp (2026-10-21; it was 069cc7d553362752
            // and 6d0d37b140c4343b). Then the ladder hatch's guards G4 and G5 moved apart to leave
            // a 0.8 m gap over the ladder, and the greenhouse's zone rose to the 6 m roof with its
            // room (the increment's review, 2026-10-21, ship-homes-increment-7-plan.md section 8; it was
            // 3c5231aeb7eda208 and 747cdf9e8cf1d567). Then the shower room's high window moved
            // 0.1 m east so its casing and stool clear the shower under it (room finishes rung 2,
            // 2026-11-15; it was 395ca90c0b7aea56 and e8477b1870a5c5ca). Then each design named
            // its trunk point, `trunk` (minimum-home rung 1, 2026-12-12), which moved all four on
            // purpose: they were c919258cd1e60407, a83eb974d89707dd, and the cabin's
            // da22405ff5cb9a36 and a358c8f276e75c1e. Then the homestead became the one-person home
            // on a cell of the generated ring (the ship generator's goal 3, 2026-12-18; they were
            // b6ba6c571a944998 and 376a32e02900f3b2). Then its spawn moved just inside the front
            // door, clear of the bed and the table's chair (the headless walk's route check, the
            // home pod's landing, 2026-12-18; they were 9f13e77401d62d90 and aacfc3326f60caa8).
            // Then it turned a quarter onto the 34 x 55 m plot with a garden, its spawn inside the
            // front door at the plot's back (master plan 1.12, 2026-12-19; they were 07f80c685b5581ce
            // and 79bcbaa64f4dd7d6). Then it stood open under the ring's band roof, its own glass
            // roof gone and a glass lid over each greenhouse (the operator's two layers of glass,
            // 2026-12-19; they were 32add6e83c65a62c and ea3c786c00fef9b8). Then it named its
            // vehicles' berth on its street, `berth` (BUG-578, 2026-12-20; they were
            // 2b57fd0667470945 and 222baeb8b83352c5). Then its fence on the streets came down, a strip
            // in the ground on the line instead (home-grid.md question 14, 2026-12-22; they were
            // 47c13d82e8732566 and 147f5930c05cd3dc). Then it said which of its walls and fences each
            // plot finishes its own way, and which slab is its house's roof (home-grid.md 13.6 rung 4,
            // 2026-12-22; they were 496088fa4c054a17 and a0455ea2846262c3). Then its four glass boxes
            // became greenhouses under pitched roofs (home-grid.md 13.1, 2026-12-22; they were
            // 1a26e07484c8d4db and 3a3258dfc7f99249). Then its vehicles' berth moved short of the plot's
            // middle, so that the homes facing it across the street park clear of them (the odd rows' homes,
            // 2026-12-23; they were 37e68f8b0b75726f and 989f885efea7fbad). Then each lamp said its own
            // strength in `lumens`, no longer `intensity` (lighting.md 2.2, 2026-12-22; they were 53b1764f6d1d428f
            // and 69b36635f1747589). Then its four garden lamps stood on posts (BUG-791, 2026-12-25; they were
            // 7eab6266b044637d and dae1ec2a6e661815). Then the second of them moved out of the middle of the brick
            // walk (2026-12-27; they were 760b331c039eabaf and d53be522f0c00a8d). Then its last fences came down, strips in
            // the ground on the plot's line and between garden and grass (no fences between homes, 2026-12-31; they were
            // dcc8a520ffd2946a and eb1c1f110b4bdbc4). Then its side door onto the greenhouse became a sliding one (the doors plan,
            // 2026-12-31; they were 0afef8b06e6b4cd1 and 7ebe6de28b862c1d). Then the hens' run had a garden gate and its fences
            // were of boards, and a home no longer wrote its two empty lists of rails, which are roads of a kind now
            // (ship-network.md step 1a, both 2027-01-01; they were df65c352e4b5ee48 and 2d51f7a18d5e88cc). Then the doorway of its
            // command center stood open, where a door nobody could open had been (2027-01-01; they were a2bbc9078055fdd4 and
            // e6f551b934c060a2).
            "f5c5afd252939f6b",
            "ba4887b2b575b0f7",
        ];
        let moved: Vec<String> = now
            .iter()
            .zip(PINNED)
            .filter(|((_, got), pin)| got != pin)
            .map(|((what, got), pin)| format!("  {what}: pinned {pin}, now {got}"))
            .collect();
        assert!(moved.is_empty(), "a shipped file no longer serializes as it did:\n{}", moved.join("\n"));
    }

}
