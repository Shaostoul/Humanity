//! Door/window PANEL PLACEMENT (v0.537): the static, world-space geometry of the panel that fills
//! each opening cut into a wall. The renderer animates these via `systems::door_anim` (a PanelMotion
//! in the panel's local frame: x along the wall, y up, z the wall normal), so a panel can swing,
//! slide, iris, dissolve, etc. by its data-driven `style`.
//!
//! Pure geometry, GPU-free + unit-testable: given a HomeStructure it returns one PanelPlacement per
//! opening. The box min corner sits at the world origin, so wall (x, z) == world (x, z). The hinge is
//! the opening's `a`-side vertical edge (for swing/rotate styles); slides/irises ignore it.

use crate::home_structure::{HomeStructure, OpeningKind};
use glam::{Quat, Vec3};

/// Panel thickness (metres) -- a door slab / window pane.
pub const PANEL_THICKNESS: f32 = 0.06;

/// Corridor door-panel thickness (metres, v0.795) -- a chunkier slab than an interior door,
/// because a corridor mouth is a pressure boundary between zones, not a room divider.
pub const CORRIDOR_PANEL_THICKNESS: f32 = 0.10;

/// Corridor doors auto-open within this horizontal range (metres). A touch wider than the
/// interior-door default (2.6) so the halves finish parting before a walking player reaches
/// the aperture instead of face-planting a still-opening panel.
pub const CORRIDOR_DOOR_OPEN_DIST: f32 = 3.0;

/// A lock resolved to world space for the render + the runtime (v0.570): its catalog type, its
/// AUTHORED initial state, and where it mounts on the door face (a small red/green indicator). The
/// LIVE state lives in EngineState (parallel to door_panels); this carries the initial value.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedLock {
    pub type_id: String,
    pub state: crate::lock_types::LockState,
    /// World mount position of the lock indicator (on the door face, stacked by index).
    pub pos: Vec3,
}

/// A door/window panel's CLOSED placement in world space + the metadata the animator needs.
#[derive(Debug, Clone, PartialEq)]
pub struct PanelPlacement {
    /// Panel anchor (world) when closed: the opening's centre along the wall + on the wall line in
    /// x/z, and its BOTTOM (the sill) in y -- the panel mesh (`box_xyz`) extends UP from here, so the
    /// panel fills [sill, sill+height] rather than floating at mid-height. (v0.540)
    pub center: Vec3,
    /// Orientation: maps panel-local (x = along the wall a->b, y = up, z = wall normal) to world.
    /// Pure yaw about Y (walls are vertical), so "up" always stays up.
    pub rotation: Quat,
    /// World pivot for a hinge swing: the opening's `a`-side vertical edge, at the panel bottom.
    pub hinge: Vec3,
    /// Panel size (along-wall width, height, thickness).
    pub size: Vec3,
    /// The opening's data-driven animation style (see systems::door_anim).
    pub style: String,
    /// True for a window (a fixed glass pane); false for an operable door.
    pub is_window: bool,
    /// Auto-open (interaction) distance in metres -- the door opens within this horizontal range, and
    /// the editor draws a ground ring at this radius. (v0.547)
    pub open_dist: f32,
    /// Locked: the panel stays shut; an energy door glows red (vs green unlocked). (v0.554)
    pub locked: bool,
    /// AUTO-open within open_dist, vs MANUAL (stays shut until acted on). (v0.564)
    pub auto_open: bool,
    /// This door has a wall-mounted control panel (v0.567); `control_panel_pos` is its world position
    /// (beside the door at hand height) for the render + the interact raycast.
    pub control_panel: bool,
    pub control_panel_pos: Vec3,
    /// LOCKS on this door (v0.570), resolved to world mount positions + authored initial states. The
    /// door is passable only when every lock is open; the LIVE state is tracked in EngineState.
    pub locks: Vec<ResolvedLock>,
    /// A NEIGHBOUR's corridor door (ship homes increment 2 review, finding 8,
    /// `neighbour_panel_placements`): it opens for the other players, the neighbour walking home,
    /// and never for this one, whose way into a neighbour's corridor the shared zone's wall keeps
    /// shut (that hole is cut for the eye only). `door_actor_distance` picks who counts. False for
    /// an OPEN plot's corridor doors (ship homes 5b): this player holds a permit to walk in.
    pub others_only: bool,
    /// A door from the garden INTO A HOUSE, and which way the house is (indoors.rs): gardens are for everybody, so somebody else
    /// before it opens it only from inside or as they go through (`comes_through`). None for every other door.
    pub into: Option<Vec3>,
    /// A GREENHOUSE'S DOOR (home-grid.md 13.1): glass in a metal frame over a kick board as high as
    /// the low wall beside it. None: a plain leaf.
    pub glazed: Option<Glazed>,
}

/// What a greenhouse's door, or a sliding one in a wall of glass, is glazed with (`PanelPlacement::glazed`): how high its kick board
/// is, metres, its glass, the wall material the panes beside it are, and whether it hangs in front of its wall, where it is still to
/// see once it is open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glazed {
    pub kick_m: f32,
    pub glass: u32,
    pub hangs: bool,
}

/// The rail along the foot of a sliding door in a wall of glass, metres high.
const FOOT_RAIL_M: f32 = 0.1;

/// One piece of a door's leaf (`PanelPlacement::pieces`): the middle of its foot from the leaf's own,
/// along the leaf, up and out; its size; and whether it is glass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LeafPiece {
    pub foot: Vec3,
    pub size: Vec3,
    pub glass: bool,
}

/// How near the middle of a house's shut door somebody stands who goes through it, metres, or a little less: whoever is stopped by it
/// stands a body's radius and half its leaf away.
const GOES_THROUGH_M: f32 = crate::wall_collision::PLAYER_RADIUS;

impl PanelPlacement {
    /// Whether somebody else with their feet at `feet` opens this door, as near as they are: one into a house (`into`) opens to
    /// whoever is in it or in the doorway, and stays shut before whoever stands outside. Who is let in where is told to nobody.
    pub fn comes_through(&self, feet: Vec3) -> bool {
        self.into.is_none_or(|into| (feet - self.center).dot(into) > -GOES_THROUGH_M)
    }

    /// What a glazed leaf is made of: a stile down each side, a rail across the top, the kick board, a
    /// handle on the side it is pulled open from, and the pane. None for a plain leaf, drawn whole.
    pub fn pieces(&self) -> Option<[LeafPiece; 6]> {
        const STILE: f32 = 0.07;
        let kick = self.glazed?.kick_m;
        let (w, h, d) = (self.size.x, self.size.y, self.size.z);
        let piece = |x: f32, y: f32, size: (f32, f32, f32), glass: bool| LeafPiece { foot: Vec3::new(x, y, 0.0), size: Vec3::new(size.0, size.1, size.2), glass };
        let (inner, side) = (w - 2.0 * STILE, (w - STILE) * 0.5);
        Some([
            piece(-side, 0.0, (STILE, h, d), false),
            piece(side, 0.0, (STILE, h, d), false),
            piece(0.0, h - STILE, (inner, STILE, d), false),
            piece(0.0, 0.0, (inner, kick, d), false),
            piece(-side, 0.95, (0.03, 0.3, d + 0.08), false),
            piece(0.0, kick, (inner, h - STILE - kick, 0.01), true),
        ])
    }
}

/// Compute a PanelPlacement for every opening in EVERY zone of the ship (v0.754, ship-superstructure
/// increment A): each zone's placements (from the unchanged per-body `panel_placements`) with every
/// world position translated by that zone's origin, concatenated in zone order. Doors in a second
/// zone therefore open/collide exactly like the home's. Corridor mouths append their sliding door
/// pairs at the END of the list (v0.795, `corridor_panel_placements`) so zone-opening indices stay
/// stable relative to each other.
pub fn ship_panel_placements(ship: &crate::ship_structure::ShipStructure) -> Vec<PanelPlacement> {
    let mut out = Vec::new();
    for zone in &ship.zones {
        let o = zone.origin_vec();
        let mut panels = panels_at(&zone.body, o);
        if zone.id == crate::ship_structure::HOME_ZONE_ID {
            mark_ways_in(&mut panels, &crate::indoors::Indoors::of(&zone.body), o);
        }
        out.extend(panels);
    }
    // Corridor mouths get their own sliding door pair (v0.795). These are built in WORLD space
    // already (corridor geometry is world-resolved), so no zone-origin offset applies.
    out.extend(corridor_panel_placements(ship));
    // The neighbours' corridor mouths last (ship homes increment 2 review, finding 8), so no
    // index above moves when a plot changes hands.
    out.extend(neighbour_panel_placements(ship));
    // And after those the doors of the homes that stand, which come and go as you walk.
    out.extend(panels_of_homes_round(ship));
    out
}

/// The doors of the neighbours' homes that stand as themselves, which come and go as you walk: those into each house, shut to this
/// player unless the home is open to them, and the garden gates, open to everybody; then every door and window of the one home that
/// is shown as its owner built it.
pub fn panels_of_homes_round(ship: &crate::ship_structure::ShipStructure) -> Vec<PanelPlacement> {
    let open = ship.plots_open_to_me();
    let mut out = crate::neighbours::neighbour_view(ship).house_doors(&open);
    if let Some(s) = &ship.shown {
        let mut panels = s.panels(ship);
        if let Some(plot) = ship.plots.iter().find(|p| p.id == s.plot) {
            mark_ways_in(&mut panels, &s.indoors, plot.origin.into());
        }
        out.extend(panels);
    }
    out
}

/// Say of `panels`, those of a home whose corner is at `o`, which lead into its house (`PanelPlacement::into`).
fn mark_ways_in(panels: &mut [PanelPlacement], indoors: &crate::indoors::Indoors, o: Vec3) {
    for p in panels.iter_mut().filter(|p| !p.is_window) {
        p.into = match indoors.way(p, o) {
            crate::indoors::Way::In(way) => Some(way),
            _ => None,
        };
    }
}

/// `panel_placements` of a body that stands at `o`.
pub(crate) fn panels_at(body: &HomeStructure, o: Vec3) -> Vec<PanelPlacement> {
    let moved = |mut p: PanelPlacement| {
        p.center += o;
        p.hinge += o;
        p.control_panel_pos += o;
        for l in p.locks.iter_mut() {
            l.pos += o;
        }
        p
    };
    panel_placements(body).into_iter().map(moved).collect()
}

/// A sliding door pair at each NEIGHBOUR corridor mouth, both ends (crates/humanity-ship/src/neighbours.rs
/// `neighbour_mouths`): each a `corridor_panel_placements` pair that opens only for the other
/// players (`others_only`). Increment 2 review, finding 8: First Street showed an open hole into
/// a neighbour's corridor where this player's own corridor mouths have doors, a walk at it met an
/// invisible wall, and a neighbour standing in their corridor had their nameplate hidden by that
/// unseen wall. Now the hole has a door, shut to this player, which opens for the neighbour
/// walking through it (in the neighbour's own game it is their corridor's door, and opens for
/// them), and the HUD's sight check agrees with it (`wall_collision::ship_sight_segments`).
///
/// An OPEN plot's doors (ship homes increment 5b, `ShipStructure::open`: a plot this game holds a
/// working household permit for) open for this player too, as their own corridor's do: its way in
/// is a walking gap then (`wall_collision::ship_wall_segments`). So do a park's, which is everyone's
/// (`ShipStructure::plots_open_to_me`). The list is the same length and
/// order whatever is open, so opening a plot moves no door's index or open fraction.
pub fn neighbour_panel_placements(ship: &crate::ship_structure::ShipStructure) -> Vec<PanelPlacement> {
    let view = crate::neighbours::neighbour_view(ship);
    let mouths = view.mouths_by_plot(ship);
    let open = ship.plots_open_to_me();
    mouths.iter().flat_map(|(plot, m)| mouth_pair(m, !open.contains(*plot))).collect()
}

/// How far under a door's sill a body's feet may stand and the door still count it, metres
/// (`feet_reach_door`): 0.6, the step up a body takes onto a raised floor (engine/footing.rs
/// `STEP_UP_M`, which a test in engine/home_meshes_tests.rs holds this to). So a body on a
/// stair's last three risers opens the door at its landing, and one a storey below (3 m) never
/// does. Beside `feet_reach_door`, its one reader, since the crate split's rung 0 (it was
/// `systems::door_anim`'s).
pub const DOOR_STOREY_TOLERANCE_M: f32 = 0.6;

/// True when a body whose feet are at `feet_y` is on the storey of a door whose opening runs from
/// its sill at `sill_y` up to `top_y` (world metres), so the door auto-opens for it (ship homes
/// increment 7, plan section 3: a door opens only for a body on its storey). The feet count from
/// `DOOR_STOREY_TOLERANCE_M` under the sill (a stair step below it) up to the door's head less a
/// knee (`wall_collision::KNEE_M`): the band in which the shut door would stop the body
/// (`WallSegment::stops_body`, a panel stops a body whose knee is under its head), so a door
/// opens for anyone it would stand in the way of, a body on a step over its sill or in the middle
/// of a jump in its doorway included, and for nobody over it.
///
/// The top used to reach `DOOR_STOREY_TOLERANCE_M` OVER the door's head, which for a 2.4 m ground
/// door is the 3.0 m floor upstairs, so the homestead's five 2.4 m ground doors opened (with their
/// sound) for someone walking on the floor over them (the increment's review, 2026-10-21). Before
/// storeys every body counted at any height.
///
/// Here beside the door panels that ask it (it was `systems::door_anim`'s until the crate split's
/// rung 0, and the ship reached up into the simulation for it); the door animation asks it too.
pub fn feet_reach_door(feet_y: f32, sill_y: f32, top_y: f32) -> bool {
    feet_y >= sill_y - DOOR_STOREY_TOLERANCE_M && feet_y < top_y - crate::wall_collision::KNEE_M
}

/// How far door `p` is from the nearest actor that opens it, across the floor (eye height never
/// counts, or a tall camera would never trigger a short door). An ordinary door opens for anyone
/// near it: the local player (`camera`, None while away from the ship), the other players
/// (`others`) and the animals; a neighbour's door (`others_only`) for the other players only.
/// `f32::MAX` with nobody to count. Pure (engine/home_meshes.rs `render_door_panels` gathers the
/// actors once per frame).
///
/// Every actor is given by its FEET, and only one whose feet are on the door's storey counts (ship
/// homes increment 7, `door_panels::feet_reach_door`: from a step under the door's sill up to a knee
/// under its head), so a door upstairs does not open for a body walking under it, nor a ground door
/// for one on the floor over it. The horizontal reach is the same as ever.
pub fn door_actor_distance(p: &PanelPlacement, camera: Option<Vec3>, others: &[Vec3], animals: &[Vec3]) -> f32 {
    let (sill, head) = (p.center.y, p.center.y + p.size.y);
    let across = |a: &Vec3| {
        if feet_reach_door(a.y, sill, head) {
            (crate::det_math::powi(a.x - p.center.x, 2) + crate::det_math::powi(a.z - p.center.z, 2)).sqrt()
        } else {
            f32::MAX
        }
    };
    let nearest_other = others.iter().filter(|a| p.comes_through(**a)).map(across).fold(f32::MAX, f32::min);
    if p.others_only {
        return nearest_other;
    }
    camera.iter().chain(animals.iter()).map(across).fold(nearest_other, f32::min)
}

/// Two pocket-door HALF-PANELS per corridor mouth (v0.795, the operator's corridor doors): each
/// aperture a corridor cuts through a zone shell -- both tube ends plus any intervening-zone
/// crossings (`ShipStructure::corridor_mouths`) -- gets a pair of half-width slabs that SLIDE
/// APART into the wall on approach and close behind you. Implemented entirely on the existing
/// panel pipeline: each half is an ordinary `PanelPlacement` with the "slide" style, and the two
/// halves face OPPOSITE ways (yaw flipped a half turn), so the one shared style translates each
/// along its own local +X -- away from the centre -- by exactly its own width (dw/2). Closed they
/// tile the aperture seamlessly; fully open both have vanished into the flanking shell. Animation,
/// live collision (a closed door blocks the mouth), hysteresis, and rendering all come from the
/// same code interior doors use -- zero new mechanisms to maintain.
pub fn corridor_panel_placements(
    ship: &crate::ship_structure::ShipStructure,
) -> Vec<PanelPlacement> {
    ship.corridor_mouths().iter().flat_map(|m| mouth_pair(m, false)).collect()
}

/// The two pocket-door half panels of one corridor mouth (`corridor_panel_placements`), none for a
/// degenerate aperture (clamped to nothing). `others_only`: a neighbour's corridor door
/// (`neighbour_panel_placements`).
fn mouth_pair(m: &crate::ship_structure::CorridorMouth, others_only: bool) -> Vec<PanelPlacement> {
    use crate::ship_structure::CorridorAxis;
    use std::f32::consts::{FRAC_PI_2, PI};
    let mut out = Vec::new();
    {
        let (dw, dh) = m.door;
        if dw <= 0.01 || dh <= 0.01 {
            return out;
        }
        // side = -1 is the low-coordinate half, +1 the high half, along the axis ACROSS the run.
        for side in [-1.0f32, 1.0] {
            // Each half's yaw points panel-local +X INTO its pocket (the "slide" style translates
            // +local-X), so the pair parts outward from the aperture centre.
            let (center, hinge, yaw) = match m.axis {
                // X-run: the mouth plane is x = plane and the wall runs along Z.
                // from_rotation_y(-PI/2) maps local +X to world +Z (the panel_placements
                // convention for a wall heading +Z); +PI/2 maps it to world -Z.
                CorridorAxis::X => (
                    Vec3::new(m.plane, m.floor_y, m.lat + side * dw * 0.25),
                    Vec3::new(m.plane, m.floor_y, m.lat + side * dw * 0.5),
                    if side > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 },
                ),
                // Z-run: the mouth plane is z = plane and the wall runs along X. Yaw 0 keeps
                // local +X on world +X; the low half flips a half turn to slide the other way.
                CorridorAxis::Z => (
                    Vec3::new(m.lat + side * dw * 0.25, m.floor_y, m.plane),
                    Vec3::new(m.lat + side * dw * 0.5, m.floor_y, m.plane),
                    if side > 0.0 { 0.0 } else { PI },
                ),
            };
            out.push(PanelPlacement {
                center,
                rotation: Quat::from_rotation_y(yaw),
                // The hinge (unused by "slide") sits at the half's OUTER aperture edge, so a
                // future style swap to swing/rotate would pivot plausibly instead of at a corner.
                hinge,
                size: Vec3::new(dw * 0.5, dh, CORRIDOR_PANEL_THICKNESS),
                style: "slide".to_string(),
                is_window: false,
                open_dist: CORRIDOR_DOOR_OPEN_DIST,
                locked: false,
                // Corridor doors are always automatic: they exist to seal the mouth behind
                // traffic, not to gate access (locks/manual control stay an authored-door thing).
                auto_open: true,
                control_panel: false,
                // Unused while control_panel is false; kept sane (hand height at the door) so a
                // future "add a panel to this door" toggle needs no re-derivation.
                control_panel_pos: Vec3::new(center.x, m.floor_y + 1.2, center.z),
                locks: Vec::new(),
                others_only,
                into: None,
                glazed: None,
            });
        }
    }
    out
}

/// How near somebody stands to a door they open at its leaf, and how squarely they look at it: metres, and the cosine of about 35
/// degrees. Nearer and straighter than at a panel or a lock, which are small things to be looked for.
pub const AT_LEAF: (f32, f32) = (1.6, 0.82);
/// And at its panel or its first lock.
pub const AT_PANEL: (f32, f32) = (2.5, 0.55);

impl PanelPlacement {
    /// Where somebody looks to open or shut this door with E, whether it is `locked` now and their eye at `eye`: at its panel, at
    /// its first lock, or, for a door that waits for a hand and has neither, at the leaf itself; with how near and how squarely.
    /// None for a door that opens by itself and for one that is not theirs to open.
    pub fn opened_at(&self, locked: bool, eye: Vec3) -> Option<(Vec3, (f32, f32))> {
        if self.is_window || self.others_only {
            return None;
        }
        if self.control_panel && !self.auto_open {
            return Some((self.control_panel_pos, AT_PANEL));
        }
        if let Some(lock) = self.locks.first() {
            return (locked || !self.auto_open).then_some((lock.pos, AT_PANEL));
        }
        let low = 0.3_f32.min(self.size.y * 0.5);
        let height = (eye.y - self.center.y).clamp(low, self.size.y - low);
        (!self.auto_open && !locked).then_some((self.center + Vec3::Y * height, AT_LEAF))
    }
}

/// Compute a PanelPlacement for every opening in the home that has something hung in it (world space).
pub fn panel_placements(home: &HomeStructure) -> Vec<PanelPlacement> {
    let mut out = Vec::new();
    let builds = home.greenhouse_builds();
    for wall in &home.walls {
        let greenhouse = wall.greenhouse().and_then(|id| builds.of(id));
        let a = glam::Vec2::new(wall.a.0, wall.a.1);
        let b = glam::Vec2::new(wall.b.0, wall.b.1);
        let span = b - a;
        let len = span.length();
        if len < 1e-4 {
            continue;
        }
        let dir = span / len; // 2D unit along the wall
        // Pure yaw that maps panel-local +X (1,0,0) onto the wall direction (dir.x, 0, dir.y).
        let rotation = Quat::from_rotation_y(crate::det_math::atan2(-dir.y, dir.x));
        for op in &wall.openings {
            if op.width <= 0.01 || !op.has_leaf() {
                continue;
            }
            let s_center = (op.at + op.width * 0.5).clamp(0.0, len);
            let s_a = op.at.clamp(0.0, len);
            // box_xyz is y-bottom-origin (spans [0, h]), so anchor the panel at the SILL; it extends
            // up by `height` to fill [sill, sill+height]. (v0.540 -- fixes the panel floating ~h/2
            // too high and clipping the roof.) The sill is measured from the wall's base, the floor
            // it stands on (ship homes increment 7), so a door upstairs hangs on the upper floor.
            let cy = wall.base + op.sill;
            let c_xz = a + dir * s_center;
            let h_xz = a + dir * s_a;
            // A WINDOW's glass pane is INSET (v0.564) so its edges don't sit exactly on the wall frame
            // around it (which z-fights); a DOOR fills its aperture so it seals.
            let is_window = op.kind == OpeningKind::Window;
            let inset = if is_window { 0.05 } else { 0.0 };
            // Control panel beside the door at hand height (v0.567): prefer just past the door's FAR
            // edge, but if that falls off the wall end, place it past the NEAR edge instead; if the
            // door spans (almost) the whole wall, centre it. Always lands on the wall span, never
            // floating in the void past a corner.
            let far = (op.at + op.width).clamp(0.0, len);
            let near = op.at.clamp(0.0, len);
            let s_cp = if far + 0.25 <= len {
                far + 0.25
            } else if near - 0.25 >= 0.0 {
                near - 0.25
            } else {
                (far + near) * 0.5
            };
            let cp_xz = a + dir * s_cp;
            let control_panel_pos = Vec3::new(cp_xz.x, wall.base + 1.2, cp_xz.y);
            // Resolve each lock to a world mount on the door face (v0.570): along the wall at the
            // door centre + the lock's offset, stacked UP by index so multiple locks form a column.
            let locks: Vec<ResolvedLock> = op
                .locks
                .iter()
                .enumerate()
                .map(|(li, lock)| {
                    let s = (op.at + op.width * 0.5 + lock.offset).clamp(0.0, len);
                    let m = a + dir * s;
                    ResolvedLock {
                        type_id: lock.type_id.clone(),
                        state: lock.state,
                        pos: Vec3::new(m.x, wall.base + (1.0 + 0.28 * li as f32), m.y),
                    }
                })
                .collect();
            // A greenhouse's sliding door hangs from a rail in front of its opening, and laps over it.
            // One in the house's wall is of the same glass (the doors plan, 2026-12-29: "Greenhouses: sliding glass, keeps the
            // damp in") and slides into that wall.
            let m = a + dir * (op.at + op.width * 0.5);
            let into = || if op.style == "slide" { home.greenhouse_beside(m, wall.base).and_then(|id| builds.of(id)) } else { None };
            let of_glass = || (op.style == "slide" && crate::home_structure::wall_material(wall.material).is_some_and(|m| m.category == "glass")).then_some(Glazed { kick_m: FOOT_RAIL_M, glass: wall.material, hangs: false });
            let of_a_house = greenhouse.or_else(into).map(|b| Glazed { kick_m: b.low_wall.1, glass: b.glass, hangs: true });
            let glazed = of_a_house.or_else(of_glass).filter(|_| !is_window);
            let (off, lap) = if greenhouse.is_some() && glazed.is_some() && op.style == "slide" { (crate::greenhouse::DOOR_OFF_M, crate::greenhouse::DOOR_LAP_M) } else { (0.0, 0.0) };
            out.push(PanelPlacement {
                center: Vec3::new(c_xz.x, cy + inset * 0.5, c_xz.y) + rotation * Vec3::new(0.0, 0.0, off),
                rotation,
                hinge: Vec3::new(h_xz.x, cy, h_xz.y),
                size: Vec3::new((op.width - inset + 2.0 * lap).max(0.05), (op.height - inset + lap).max(0.05), PANEL_THICKNESS),
                style: op.style.clone(),
                is_window,
                open_dist: op.open_dist,
                locked: op.locked,
                auto_open: op.auto_open,
                control_panel: op.control_panel,
                control_panel_pos,
                locks,
                others_only: false,
                into: None,
                glazed,
            });
        }
    }
    out
}

#[cfg(any(test, feature = "test-support"))]
pub mod fixtures {
    //! The corridor ship the wall-collision tests walk, which the simulation's tests use too: apart
    //! from the tests so that the crate split can put it behind its `test-support` feature (rung 2).
    use super::*;
    use crate::ship_structure::{ShipCorridor, ShipStructure, ShipZone};

    pub fn plain_body(w: f32, d: f32, h: f32) -> HomeStructure {
        ron::from_str(&format!("(width: {w}, depth: {d}, height: {h})"))
            .expect("corridor test body parses")
    }

    /// The wall_collision test fixture: home 10x10x3 at the origin, commons 8x8x6 at (20, 0, 2),
    /// one X-run corridor at world z = 5 with a 1 m x 2.1 m door mouth on each end.
    pub fn corridor_ship() -> ShipStructure {
        ShipStructure {
            zones: vec![
                ShipZone {
                    id: "home".into(),
                    label: String::new(),
                    purpose: "residence".into(),
                    origin: (0.0, 0.0, 0.0),
                    body: plain_body(10.0, 10.0, 3.0),
                },
                ShipZone {
                    id: "commons".into(),
                    label: String::new(),
                    purpose: "commons".into(),
                    origin: (20.0, 0.0, 2.0),
                    body: plain_body(8.0, 8.0, 6.0),
                },
            ],
            corridors: vec![ShipCorridor {
                from_zone: "home".into(),
                to_zone: "commons".into(),
                lat: 5.0,
                width: 3.0,
                door_width: 1.0,
                door_height: 2.1,
                glass_top: false,
            }],
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::*;
    use super::*;
    use crate::home_structure::{InteriorWall, Opening};

    fn home_with(openings: Vec<Opening>) -> HomeStructure {
        HomeStructure {
            width: 20.0,
            depth: 20.0,
            height: 3.0,
            shell_material: 1,
            roof_material: 4, open_roof: false, finishes: Default::default(),
            walls: vec![InteriorWall { divides: false, part: Default::default(), finish: Default::default(),
                a: (0.0, 0.0),
                b: (10.0, 0.0), // along +X
                base: 0.0,
                height: 3.0,
                material: 1,
                openings,
                thickness: None,
                layers: Vec::new(),
            }],
            shell_thickness: None, open_shell: Vec::new(), floors: Vec::new(), lights: Vec::new(), spawn: None, structures: Vec::new(), road_nodes: Vec::new(), road_edges: Vec::new(), zones: Vec::new(), shell_finish: Default::default(), water: Default::default(),
        }
    }

    #[test]
    fn a_door_centers_in_its_aperture_with_an_a_side_hinge() {
        let p = panel_placements(&home_with(vec![Opening {
            kind: OpeningKind::Door,
            at: 4.0,
            width: 2.0,
            sill: 0.0,
            height: 2.1,
            style: "swing".into(), open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: Vec::new()
        }]));
        assert_eq!(p.len(), 1);
        // Centre at s = 4 + 1 = 5 along +X; bottom-anchored at the sill (y = 0 for a door).
        assert!((p[0].center.x - 5.0).abs() < 1e-4 && (p[0].center.z - 0.0).abs() < 1e-4);
        assert!(p[0].center.y.abs() < 1e-4, "panel bottom sits at the sill (floor)");
        // Hinge at the a-side edge, s = 4.
        assert!((p[0].hinge.x - 4.0).abs() < 1e-4);
        assert_eq!(p[0].size, Vec3::new(2.0, 2.1, PANEL_THICKNESS));
        assert!(!p[0].is_window);
    }

    /// A DOORWAY THAT STANDS OPEN has nothing hung in it, and no door is ever a wall somebody called fixed; a window so called keeps
    /// its pane. A door that waits for a hand, with no panel and no lock, is opened at its leaf: not through a locked one.
    #[test]
    fn an_open_doorway_has_no_leaf_and_a_waiting_door_is_opened_at_its_own() {
        let door = |style: &str, auto_open: bool| Opening {
            kind: OpeningKind::Door, at: 4.0, width: 1.0, sill: 0.0, height: 2.1,
            style: style.into(), open_dist: 2.6, locked: false, auto_open, control_panel: false, locks: Vec::new(),
        };
        let window = Opening { kind: OpeningKind::Window, ..door("fixed", true) };
        let hung = panel_placements(&home_with(vec![door("open", true), door("fixed", true), window]));
        assert_eq!(hung.iter().map(|p| p.is_window).collect::<Vec<_>>(), [true]);

        let waits = &panel_placements(&home_with(vec![door("swing", false)]))[0];
        let eye = waits.center + Vec3::new(0.0, 1.6, 1.0);
        assert_eq!(waits.opened_at(false, eye), Some((waits.center + Vec3::Y * 1.6, AT_LEAF)), "level with their eye");
        assert_eq!(waits.opened_at(true, eye), None, "locked, with no lock to open");
        let by_itself = &panel_placements(&home_with(vec![door("swing", true)]))[0];
        assert_eq!(by_itself.opened_at(false, eye), None);
    }

    #[test]
    fn a_window_is_flagged_and_sits_at_its_sill() {
        let p = panel_placements(&home_with(vec![Opening {
            kind: OpeningKind::Window,
            at: 2.0,
            width: 1.5,
            sill: 1.0,
            height: 1.2,
            style: "fixed".into(), open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: Vec::new()
        }]));
        assert_eq!(p.len(), 1);
        assert!(p[0].is_window);
        // Anchored just above the sill (1.0) -- the glass is inset 0.05 m so it does not z-fight the
        // wall frame, so the pane bottom sits at sill + inset/2 = 1.025. (v0.564)
        assert!((p[0].center.y - 1.025).abs() < 1e-4, "got {}", p[0].center.y);
        assert!(p[0].size.y < 1.2, "window pane height is inset below the aperture, got {}", p[0].size.y);
    }

    #[test]
    fn a_wall_along_z_yaws_the_panel_ninety_degrees() {
        let mut home = home_with(vec![Opening {
            kind: OpeningKind::Door,
            at: 1.0,
            width: 1.0,
            sill: 0.0,
            height: 2.1,
            style: "slide".into(), open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: Vec::new()
        }]);
        home.walls[0].a = (5.0, 0.0);
        home.walls[0].b = (5.0, 10.0); // along +Z
        let p = panel_placements(&home);
        assert_eq!(p.len(), 1);
        // Panel-local +X should map to world +Z. Rotate (1,0,0) by the panel rotation.
        let mapped = p[0].rotation * Vec3::X;
        assert!((mapped.z - 1.0).abs() < 1e-4, "wall along +Z yaws local X to world +Z");
        assert!(mapped.y.abs() < 1e-4, "up stays up");
    }

    #[test]
    fn a_control_panel_sits_beside_the_door_at_hand_height() {
        // Door spans s = 4..6 along the +X wall; the panel goes just past the far edge (6) + 0.25 m,
        // on the wall line, at hand height 1.2 m. (v0.567)
        let p = panel_placements(&home_with(vec![Opening {
            kind: OpeningKind::Door,
            at: 4.0,
            width: 2.0,
            sill: 0.0,
            height: 2.1,
            style: "swing".into(), open_dist: 2.6, locked: false, auto_open: false, control_panel: true, locks: Vec::new()
        }]));
        assert_eq!(p.len(), 1);
        assert!(p[0].control_panel, "panel flag carried through");
        let cp = p[0].control_panel_pos;
        assert!((cp.x - 6.25).abs() < 1e-4, "panel past the far door edge, got x={}", cp.x);
        assert!((cp.z - 0.0).abs() < 1e-4, "panel on the wall line, got z={}", cp.z);
        assert!((cp.y - 1.2).abs() < 1e-4, "panel at hand height, got y={}", cp.y);
    }

    #[test]
    fn a_control_panel_at_the_wall_end_falls_back_to_the_near_side() {
        // Door at s = 8..10 -- its far edge IS the wall end (len 10), so far+0.25 would float past the
        // corner; the panel must fall back to the near edge (8) - 0.25 = 7.75, still on the wall. (v0.567)
        let p = panel_placements(&home_with(vec![Opening {
            kind: OpeningKind::Door,
            at: 8.0,
            width: 2.0,
            sill: 0.0,
            height: 2.1,
            style: "swing".into(), open_dist: 2.6, locked: false, auto_open: false, control_panel: true, locks: Vec::new()
        }]));
        let cp = p[0].control_panel_pos;
        assert!((cp.x - 7.75).abs() < 1e-4, "panel falls back inside the wall, got x={}", cp.x);
        assert!(cp.x <= 10.0, "panel never floats past the wall end, got x={}", cp.x);
    }

    #[test]
    fn no_control_panel_by_default() {
        let p = panel_placements(&home_with(vec![Opening {
            kind: OpeningKind::Door,
            at: 4.0, width: 2.0, sill: 0.0, height: 2.1,
            style: "swing".into(), open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: Vec::new()
        }]));
        assert!(!p[0].control_panel, "no panel unless requested");
    }

    /// A DOOR UPSTAIRS OPENS ONLY FOR A BODY ON ITS STOREY (ship homes increment 7, plan section 3:
    /// door panels, the control panel and the locks from the wall's base; a door auto-opens for a
    /// body on its storey). A door in a wall standing on the upper floor (base 3.0) hangs from 3.0,
    /// its control panel at 4.2 and its lock at 4.0. A body standing right under it on the ground
    /// (feet at 0) does not open it, nor does another player or an animal there; one beside it
    /// upstairs (feet at 3.0) does, and so does one a step below the landing (feet at 2.6, on the
    /// stair's last risers). On the ground floor the same door opens for the body at 0 and not for
    /// one upstairs, over it.
    ///
    /// Seen red 2026-10-20 with main's doors put back (every door hung from the floor, any actor counted): "the upstairs door hangs from
    /// y 0".
    #[test]
    fn a_door_upstairs_opens_only_for_a_body_on_its_storey() {
        use crate::home_structure::LockInstance;
        let mut home = home_with(vec![Opening {
            kind: OpeningKind::Door,
            at: 4.0,
            width: 1.0,
            sill: 0.0,
            height: 2.1,
            style: "swing".into(),
            open_dist: 2.6,
            locked: false,
            auto_open: true,
            control_panel: true,
            locks: vec![LockInstance { type_id: "metal_key".into(), state: Default::default(), secret: None, offset: 0.0 }],
        }]);
        home.height = 6.0;
        home.walls[0].base = 3.0;
        let p = panel_placements(&home).remove(0);
        assert!((p.center.y - 3.0).abs() < 1e-5, "the upstairs door hangs from y {}", p.center.y);
        assert!((p.hinge.y - 3.0).abs() < 1e-5, "its hinge at y {}", p.hinge.y);
        assert!((p.control_panel_pos.y - 4.2).abs() < 1e-5, "its control panel at y {}", p.control_panel_pos.y);
        assert!((p.locks[0].pos.y - 4.0).abs() < 1e-5, "its lock at y {}", p.locks[0].pos.y);
        // Feet half a metre off the door's centre, across the floor.
        let feet = |y: f32| Vec3::new(4.5, y, 0.5);
        assert_eq!(door_actor_distance(&p, Some(feet(0.0)), &[], &[]), f32::MAX, "a body under the upstairs door opens it");
        assert_eq!(door_actor_distance(&p, None, &[feet(0.0)], &[feet(0.0)]), f32::MAX, "another player or an animal under it opens it");
        assert!(door_actor_distance(&p, Some(feet(3.0)), &[], &[]) < 1.0, "a body beside it upstairs does not open it");
        assert!(door_actor_distance(&p, Some(feet(2.6)), &[], &[]) < 1.0, "a body a step below its landing does not open it");
        home.walls[0].base = 0.0;
        let p = panel_placements(&home).remove(0);
        assert!(door_actor_distance(&p, Some(feet(0.0)), &[], &[]) < 1.0, "a body beside a ground door does not open it");
        assert_eq!(door_actor_distance(&p, Some(feet(3.0)), &[], &[]), f32::MAX, "a body upstairs opens the door under it");
    }

    #[test]
    fn no_walls_no_panels() {
        let home = HomeStructure { width: 10.0, depth: 10.0, height: 3.0, shell_material: 1, roof_material: 4, open_roof: false, finishes: Default::default(), walls: vec![], shell_thickness: None, open_shell: Vec::new(), floors: Vec::new(), lights: Vec::new(), spawn: None, structures: Vec::new(), road_nodes: Vec::new(), road_edges: Vec::new(), zones: Vec::new(), shell_finish: Default::default(), water: Default::default() };
        assert!(panel_placements(&home).is_empty());
    }

    // ── Corridor door panels (v0.795) ────────────────────────────────────────

    use crate::ship_structure::ShipStructure;

    #[test]
    fn a_z_run_corridor_yaws_its_halves_along_x() {
        // Stack the zones along +Z instead: the run flips axes, so the halves flank lat on X and
        // slide along X.
        let mut ship = corridor_ship();
        ship.zones[1].origin = (2.0, 0.0, 20.0);
        let panels = corridor_panel_placements(&ship);
        assert_eq!(panels.len(), 4);
        let (lo, hi) = (&panels[0], &panels[1]);
        assert!((lo.center - Vec3::new(4.75, 0.0, 10.0)).length() < 1e-4, "got {:?}", lo.center);
        assert!((hi.center - Vec3::new(5.25, 0.0, 10.0)).length() < 1e-4, "got {:?}", hi.center);
        let lo_x = lo.rotation * Vec3::X;
        let hi_x = hi.rotation * Vec3::X;
        assert!((lo_x.x + 1.0).abs() < 1e-4, "low half slides toward -x, got {lo_x:?}");
        assert!((hi_x.x - 1.0).abs() < 1e-4, "high half slides toward +x, got {hi_x:?}");
        // Up stays up under both yaws (pure rotation about Y).
        assert!((lo.rotation * Vec3::Y - Vec3::Y).length() < 1e-4);
    }

    #[test]
    fn ship_panel_placements_appends_corridor_doors_after_zone_openings() {
        // A zone door + a corridor: the authored opening keeps index 0 (offset by its zone origin)
        // and the 4 corridor halves follow, in world space with NO zone offset applied to them.
        let mut ship = corridor_ship();
        ship.zones[1].body.walls = home_with(vec![Opening {
            kind: OpeningKind::Door,
            at: 4.0, width: 2.0, sill: 0.0, height: 2.1,
            style: "swing".into(), open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: Vec::new()
        }]).walls;
        let all = ship_panel_placements(&ship);
        assert_eq!(all.len(), 1 + 4, "one authored door + two corridor door pairs");
        // The authored door: local centre (5, 0) on the commons wall, offset by origin (20, 0, 2).
        assert!((all[0].center - Vec3::new(25.0, 0.0, 2.0)).length() < 1e-4, "got {:?}", all[0].center);
        // The first corridor half sits at the home-shell mouth -- world coordinates, un-offset.
        assert!((all[1].center - Vec3::new(10.0, 0.0, 4.75)).length() < 1e-4, "got {:?}", all[1].center);
    }

    /// AN OPEN PLOT'S CORRIDOR DOORS OPEN FOR THIS PLAYER (ship homes increment 5b, plan section 5
    /// lane 1B; section 3.7's table, "Corridor doors (both ends)"). The home on r0-30-0, so r0-32-0 is a
    /// neighbour's: its corridor's two door pairs (r0-32-0's end in its street wall, the street's a
    /// front walk away, both at its door's lat; on the ring since 2026-12-18) open for the others
    /// only. With r0-32-0 OPEN those four halves, and only those, open for this player as well. On a
    /// ship whose streets are walled: on the shipped one every front walk crosses open ground since
    /// 2026-12-22 and has no doors (`ship_structure::OpenGround`); the list keeps its length, order and every door's place, so the
    /// engine swaps it in without moving an open fraction. Seen red 2026-10-12 with the flag left
    /// `true` for every neighbour (`mouth_pair(m, true || ..)` in `neighbour_panel_placements`):
    /// "with p1 open, 0 door halves flipped, want p1's two pairs" failed. Since 2026-12-31 the doors into its house are in the list as
    /// well, as its garden is everybody's: they open for this player with it, and no other house's do.
    #[test]
    fn an_open_plots_corridor_doors_open_for_this_player() {
        use crate::ship_structure::OpenPlots;
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let shipped = ShipStructure::load_and_assemble_shipped(&data, Some("r0-30-0")).expect("the shipped ship assembles");
        assert!(ship_panel_placements(&shipped).iter().all(|p| !p.others_only || p.into.is_some()), "a neighbour's front walk has a gate standing on open ground");
        let closed = shipped.with_walled_streets();
        let mut open = closed.clone();
        open.open = OpenPlots { plots: ["r0-32-0".to_string()].into_iter().collect(), lit: None };
        let (before, after) = (ship_panel_placements(&closed), ship_panel_placements(&open));
        assert_eq!(before.len(), after.len(), "opening a plot changed the door count");
        let flipped: Vec<&PanelPlacement> = before
            .iter()
            .zip(&after)
            .filter(|(b, a)| {
                assert_eq!((b.center, b.rotation, b.size), (a.center, a.rotation, a.size), "a door moved when r0-32-0 opened");
                b.others_only != a.others_only
            })
            .map(|(_, a)| a)
            .collect();
        let p1 = closed.plots.iter().find(|p| p.id == "r0-32-0").expect("the ship has r0-32-0");
        let (ways_in, flipped): (Vec<_>, Vec<_>) = flipped.into_iter().partition(|p| p.into.is_some());
        let (lo, hi) = p1.aabb();
        assert!(!ways_in.is_empty() && ways_in.iter().all(|p| p.center.x > lo.x && p.center.x < hi.x && p.center.z > lo.z && p.center.z < hi.z), "the doors into r0-32-0's house: {ways_in:?}");
        assert_eq!(flipped.len(), 4, "with r0-32-0 open, {} door halves flipped, want r0-32-0's two pairs", flipped.len());
        for d in &flipped {
            let at_p1 = (d.center.z - p1.door.lat).abs() < 1.0 && d.center.x <= p1.origin.0 + 0.01 && d.center.x >= p1.origin.0 - 1.5;
            assert!(at_p1 && !d.others_only, "a door that flipped is not r0-32-0's, or shut to this player: {:?}", d.center);
            // This player opens it now, as they open their own (feet on the door's floor).
            let beside = d.center + Vec3::new(1.0, 0.0, 0.0);
            assert!(door_actor_distance(d, Some(beside), &[], &[]) < 1.5, "r0-32-0's open door does not open for this player");
        }
        // Every other neighbour's doors are still the others' only.
        let others_only = after.iter().filter(|p| p.others_only).count();
        assert_eq!(others_only, before.iter().filter(|p| p.others_only).count() - 4 - ways_in.len());
        assert!(others_only > 0, "the other neighbours' doors opened too");
    }
}
