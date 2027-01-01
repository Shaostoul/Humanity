//! The home as a FIXED outer box + freely-designed INTERIOR WALLS (v0.532, the node/wall redesign).
//!
//! Scope (operator-directed 2026-06-24): while aboard the mothership the player's home is a FIXED
//! allotment -- an outer box (default 55 x 89 x 3 m, steel). The editable design surface is the
//! INTERIOR: walls placed as straight segments between corner nodes in the floor plan. Rooms emerge
//! as the regions those interior walls (plus the box) enclose.
//!
//! AI + human friendly (the operator's north star): the whole structure is ONE small readable file.
//! Add an interior wall by adding one `InteriorWall(a: (x, z), b: (x, z))` line to the body in
//! data/homes/homestead.ron -- no code (since increment 1a of docs/design/ship-homes-and-logistics.md
//! the home is a design file the loader places on the player's plot as ship zone "home"; the
//! shared zones' bodies live in data/blueprints/ship_structure.ron). The construction editor places the SAME
//! segments by dragging corner nodes. One model, edited the same way by an AI and a human. The
//! model is intended for designing ANY structure, not just the player home -- and as of increment A
//! of docs/design/ship-superstructure.md it IS the per-zone primitive for every enclosed space.
//!
//! Stage 1 (this file): the data model + mesh generation for the fixed box + interior walls, in the
//! existing `HomesteadMeshes` form so it renders through the same path. Wiring it into the live world
//! + the node-placement editor + room subdivision are later stages.

use humanity_core::vertex::Vertex;
use crate::fibonacci::{floor_quad, wall_box, HomesteadMeshes, RoomInfo};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Wall thickness (metres) for the box shell + interior walls.
const WALL_THICKNESS: f32 = 0.15;

fn default_wall_height() -> f32 {
    3.0
}
fn default_steel() -> u32 {
    1
}
/// Material id for a clear/glass shell (the default roof: a sealed transparent ceiling you see the
/// stars through, "good in outer space" per the operator).
fn default_glass() -> u32 {
    4
}
fn is_false(b: &bool) -> bool {
    !*b
}
fn default_door_style() -> String {
    "swing".to_string()
}
/// Default door auto-open (interaction) distance, metres. (v0.547)
fn default_open_dist() -> f32 {
    2.6
}

/// A door or a window. (More opening kinds -- hatch, airlock -- can be added.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpeningKind {
    Door,
    Window,
}

/// A corridor-driven aperture through one of the 4 PERIMETER shell edges (ship-superstructure
/// increment B). Edges are indexed in the perimeter build order used by `generate_meshes` and
/// `wall_collision::wall_segments`: 0 = the z=0 edge (from (0,0) to (w,0)), 1 = the x=w edge
/// (from (w,0) to (w,d)), 2 = the z=d edge (from (w,d) to (0,d)), 3 = the x=0 edge (from (0,d)
/// to (0,0)). `at` is metres along the edge FROM ITS START in that winding; the cut spans
/// [at, at+width] along the edge and [base, base + height] vertically, body-local. Produced by
/// `ShipStructure::shell_cuts_for_zone` (one door-sized aperture where each corridor tube meets
/// the box), consumed by `generate_meshes_with_shell_cuts` (mesh) and
/// `wall_collision::wall_segments_with_shell_cuts` (collision) so a corridor is genuinely
/// walkable, not a tube butted against a sealed hull.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShellCut {
    pub edge: usize,
    pub at: f32,
    pub width: f32,
    /// Where the cut's foot is, metres above the body's floor (ship homes increment 7): the deck
    /// of the corridor that makes it, less the body's own floor. 0 for every corridor today (they
    /// run level with the zones they join). The mesh opens the cut from here
    /// (`generate_meshes_with_shell_cuts`); the collider's twin is `wall_collision`'s.
    pub base: f32,
    pub height: f32,
}

/// How thick what stands on an open span's line is, metres: a mowing strip or a kerb is about
/// 0.2 m wide, and a front garden wall one brick, 0.215 m.
pub const OPEN_SPAN_THICKNESS_M: f32 = 0.2;

/// A stretch of a body's PERIMETER where the shell does not stand (2026-11-13, the row houses'
/// open green; docs/design/home-grid.md section 17.6). The operator: "I kinda prefer the open
/// green area and then players that want a wall/fence can add one?" So a terrace's yards are
/// one green to the eye, each plot's line marked on the ground, not walled.
///
/// `a` and `b` are body-local (x, z) points on ONE edge of the box, as a wall's are; `height` is
/// what stands on the line instead of the shell: 0 nothing (a neighbour's plot already marks it),
/// a few centimetres a mowing strip set in the lawn, about 0.15 m a kerb, about 0.9 m a front
/// garden wall; drawn `thickness` thick (None: [`OPEN_SPAN_THICKNESS_M`]) in `material`.
///
/// OPEN TO THE EYE, NOT TO THE WALK: the mesh and the sight blockers leave the shell out over the
/// span, but the walk keeps the line (`wall_collision`'s perimeter is unchanged), because the
/// home beyond is a neighbour's, which only its holder walks into. Where the span faces a SHARED
/// zone that is open there too (the green, an alley, the street), `ShipStructure::
/// shell_cuts_for_zone` cuts the line for the walk as a corridor's mouth is cut, so a household
/// walks from its own yard onto the green and nobody walks onto a neighbour's lawn; but only where
/// what marks the line can be stepped over (`wall_collision::STEP_UP_M`), never through a fence. A
/// street a verge away joins the same way through the front walk (`ship_structure::OpenGround`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpenSpan {
    pub a: (f32, f32),
    pub b: (f32, f32),
    #[serde(default)]
    pub height: f32,
    #[serde(default = "default_concrete")]
    pub material: u32,
    /// How thick what marks the line is drawn, metres; None: [`OPEN_SPAN_THICKNESS_M`]. A front
    /// garden wall a brick and a half thick, 0.33 m (215 + 10 + 102.5 mm), meets a street's kerb
    /// across the gap a gate's corridor runs through (2026-11-14, the row houses' gates on Row
    /// Street, deleted with the draft homes on 2026-12-11: a 5 cm slot down to the deck showed between
    /// the kerb and the wall beside each gate). The mesh and the sight blockers read it; the walk
    /// keeps the line itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thickness: Option<f32>,
    /// Which part of the home what marks the line is: `Fence` for a fence each plot finishes its own
    /// way. Left out of the file while it is `Fixed`.
    #[serde(default, skip_serializing_if = "ShellPart::is_fixed")]
    pub part: ShellPart,
}

fn default_concrete() -> u32 {
    2
}

impl OpenSpan {
    /// How thick what marks this span's line is drawn: `thickness`, else the usual 0.2 m.
    pub fn drawn_thickness(&self) -> f32 {
        self.thickness.unwrap_or(OPEN_SPAN_THICKNESS_M)
    }

    /// The span as (edge, from, to) in the perimeter winding a [`ShellCut`] uses (0: z=0 running
    /// +x, 1: x=w running +z, 2: z=d running -x, 3: x=0 running -z), `from < to`; None when its
    /// two ends are not on one edge of a `w` x `d` box, or it has no length.
    pub fn on_edge(&self, w: f32, d: f32) -> Option<(usize, f32, f32)> {
        const E: f32 = 1e-3;
        let ((ax, az), (bx, bz)) = (self.a, self.b);
        let (edge, p, q) = if az.abs() < E && bz.abs() < E {
            (0, ax, bx)
        } else if (ax - w).abs() < E && (bx - w).abs() < E {
            (1, az, bz)
        } else if (az - d).abs() < E && (bz - d).abs() < E {
            (2, w - ax, w - bx)
        } else if ax.abs() < E && bx.abs() < E {
            (3, d - az, d - bz)
        } else {
            return None;
        };
        let len = if edge % 2 == 0 { w } else { d };
        let (from, to) = (p.min(q).max(0.0), p.max(q).min(len));
        (to - from > E).then_some((edge, from, to))
    }
}

/// The pieces edge `ei` (length `len`) of a box is cut into by its open spans, in order along the
/// edge: (from, to, the open span there or None where the shell stands). With no open span on the
/// edge, the one piece (0, len, None).
pub fn perimeter_pieces(open: &[OpenSpan], w: f32, d: f32, ei: usize, len: f32) -> Vec<(f32, f32, Option<&OpenSpan>)> {
    let mut spans: Vec<(f32, f32, &OpenSpan)> = open.iter().filter_map(|s| s.on_edge(w, d).filter(|e| e.0 == ei).map(|e| (e.1, e.2, s))).collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Vec::new();
    let mut at = 0.0f32;
    for (from, to, s) in spans {
        let from = from.max(at);
        if to <= from {
            continue; // overlapped by the span before it
        }
        if from > at + 1e-4 {
            out.push((at, from, None));
        }
        out.push((from, to, Some(s)));
        at = to;
    }
    if at < len - 1e-4 || out.is_empty() {
        out.push((at, len, None));
    }
    out
}

/// An opening (door or window) cut into a wall face. Defined the operator's way: a door is one point
/// on the wall's bottom edge (here `at` + `width`); a window is a region on the face (`at`/`width` +
/// `sill`/`height`). The aperture is cut out of the wall mesh; left/right piers + a header (+ a sill
/// for a window) fill the rest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Opening {
    pub kind: OpeningKind,
    /// Left edge of the opening along the wall, metres from the wall's corner `a`.
    pub at: f32,
    pub width: f32,
    /// Sill height above the wall's BASE (0 for a door; > 0 for a window). The base is the floor
    /// the wall stands on (`InteriorWall::base`, 0 for a ground-floor wall), so a window upstairs
    /// keeps the same sill as one downstairs (ship homes increment 7).
    #[serde(default)]
    pub sill: f32,
    /// Aperture height (door/window opening height).
    #[serde(default = "default_wall_height")]
    pub height: f32,
    /// How the opening behaves + ANIMATES -- a data-driven STYLE so new door/window kinds
    /// (swing, slide, iris, rotate, energy, nanowall, organic, ...) are added without code; the
    /// animation system reads this string in a later stage. Today it only tags the opening.
    #[serde(default = "default_door_style")]
    pub style: String,
    /// Player interaction (auto-open) distance in metres -- a door opens within this HORIZONTAL
    /// range; shown as an editable ground ring in the editor. (v0.547)
    #[serde(default = "default_open_dist")]
    pub open_dist: f32,
    /// Locked: the door stays shut regardless of approach (v0.554). An ENERGY door glows red while
    /// locked, green while unlocked; other styles simply do not open. Windows ignore it.
    #[serde(default)]
    pub locked: bool,
    /// Open mode (v0.564, the operator's door-state model): true = AUTO-open within `open_dist`;
    /// false = MANUAL -- stays shut until acted on (a push / control panel), honouring `locked`.
    #[serde(default = "default_true")]
    pub auto_open: bool,
    /// A wall-mounted CONTROL PANEL beside the door (v0.567): walk up + press E to open/close it (and
    /// later lock/unlock / emergency power / hack). Makes a MANUAL door usable in-world.
    #[serde(default)]
    pub control_panel: bool,
    /// LOCKS on this door (v0.570): each a `LockInstance` referencing a `lock_types.ron` type. The
    /// door is PASSABLE only when every lock is Unlocked/Broken. An EMPTY list falls back to the
    /// legacy `locked` bool (so every existing home + test is unchanged). Generalizes `locked`.
    #[serde(default)]
    pub locks: Vec<LockInstance>,
}

/// A lock placed on a specific door (or, later, wall). References a `lock_types.ron` type by id; its
/// runtime open/locked state lives in EngineState (mirrors `door_manual_open`), this is the AUTHORED
/// initial state that saves with the home. (v0.570)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LockInstance {
    /// -> `lock_types.ron` id (e.g. "metal_key", "keypad").
    pub type_id: String,
    /// Initial state when the home loads (defaults Locked, so a placed lock starts secured).
    #[serde(default)]
    pub state: crate::lock_types::LockState,
    /// Keypad code / required key id override (None = the type's default). Stage 1 stubs enforcement.
    #[serde(default)]
    pub secret: Option<String>,
    /// Where along the door face this lock mounts (metres from the door's `a` edge); the render
    /// stacks multiple locks if they collide. (v0.570)
    #[serde(default)]
    pub offset: f32,
}

impl Opening {
    /// Is this opening currently locked, per its AUTHORED state? A door with locks is locked iff any
    /// lock's authored state is Locked; with NO locks it falls back to the legacy `locked` bool. The
    /// LIVE runtime check (after the player unlocks one) uses EngineState's per-door lock states; this
    /// is the initial/data view used at load + in tests. (v0.570)
    pub fn is_locked(&self) -> bool {
        if self.locks.is_empty() {
            self.locked
        } else {
            self.locks.iter().any(|l| !l.state.is_open())
        }
    }
}

fn default_true() -> bool {
    true
}

/// The corner-position grid (1/m). Corners are SNAPPED to this grid so two "co-located" corners are
/// BYTE-IDENTICAL, not merely within an epsilon. MUST match the mesh corner-keyer (`ck` in
/// `generate_meshes`), so editor identity == render identity (shared corners drag together; mitres,
/// joins, and columns line up). 20.0 = a 0.05 m (5 cm) grid. (v0.574)
pub const CORNER_GRID: f32 = 20.0;

/// Snap a corner (x, z) to `CORNER_GRID`, so co-located corners become exactly equal. The single
/// source of truth for "what is the same corner" -- the editor snap/drag, on-load normalization, and
/// the mesh keyer all go through this grid. (v0.574)
pub fn quantize_corner(p: (f32, f32)) -> (f32, f32) {
    ((p.0 * CORNER_GRID).round() / CORNER_GRID, (p.1 * CORNER_GRID).round() / CORNER_GRID)
}

/// WHICH PART OF A HOME a piece of its shell is (2026-12-22, docs/design/home-grid.md 13.6 rung 4).
/// Every home of a kind has the same design, and what differs plot to plot is what its parts are
/// finished in (`home_variety::plot_finish`): the house's walls in brick on one plot and in timber on
/// the next. The house and the hens' fence are both wood in the design file, so the file says which
/// is which.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ShellPart {
    /// The same on every plot, drawn in its own material: the greenhouses, the lift's tower, the
    /// walls inside the house, every floor.
    #[default]
    Fixed,
    /// The house's outside walls.
    Walls,
    /// A fence. On the plot's edge its plot may have it a hedge or a wall (home_fence.rs).
    Fence,
    /// A fence inside the plot (the hens' run, a screen, a balcony's rail): what a wall marked `Fence`
    /// is drawn as, so that no hedge stands there.
    Screen,
    /// What is painted: the frames of the outside doors and windows, a roof's edges.
    Trim,
    /// A roof's covering (`home_roof.rs`).
    Roof,
    /// What grows in the boxes under its windows and the tubs beside its doors, in colours of its own
    /// (window_flowers.rs).
    Flowers,
}

impl ShellPart {
    fn is_fixed(&self) -> bool {
        *self == ShellPart::Fixed
    }
}

/// One piece of a baked shell: what part of the home it is, its mesh in the body's own metres, and
/// the design's own colour, which it is drawn in unless its plot finishes that part.
#[derive(Debug, Clone)]
pub struct ShellGroup {
    pub part: ShellPart,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub colour: [f32; 3],
    /// A floor's or a ceiling's pattern, as `HomesteadMeshes::floors` has it: near you it is drawn in that, as your own home's are.
    /// None for all else, and for a roof with no floor in it.
    pub floor: Option<u32>,
}

/// An interior wall: a straight segment in the floor plan, from corner node `a` to `b` (each is
/// (x, z) metres from the box's min corner), rising `height` metres from its `base` (the floor it
/// stands on: 0, the body's floor, unless it is upstairs). Doors and windows are its `openings`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InteriorWall {
    pub a: (f32, f32),
    pub b: (f32, f32),
    /// Where the wall stands, metres above the body's floor (ship homes increment 7,
    /// docs/design/ship-homes-increment-7-plan.md section 2): it rises from `base` to
    /// `base + height`. A wall upstairs stands on the top of the slab under it (3.0). Every wall
    /// written before storeys is on the ground, 0, and is left out of the file while it is 0, so
    /// those files are written exactly as before. The storey a wall belongs to is the one its base
    /// is on (`HomeStructure::storey_of_wall`); an opening's `sill` is measured from here. The mesh
    /// builds the wall, its openings, its mitres and its corner columns from here
    /// (`generate_meshes_with_shell_cuts`), and its door panels hang from here (door_panels.rs).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub base: f32,
    #[serde(default = "default_wall_height")]
    pub height: f32,
    /// Material id (matches RoomConfig.material_type: 0=grid, 1=steel/metal, 2=concrete, 3=wood).
    #[serde(default = "default_steel")]
    pub material: u32,
    /// Doors + windows cut into this wall.
    #[serde(default)]
    pub openings: Vec<Opening>,
    /// Wall thickness in metres. None -> the material's default_thickness_m (sheet metal ~2-4cm,
    /// framed wood ~10cm, poured stone ~15-20cm; the operator can set 1mm for a paper screen). Drives
    /// the rendered mesh, the collider, and (later) the wall's HP. (v0.556)
    #[serde(default)]
    pub thickness: Option<f32>,
    /// SURFACE LAYERS (v0.585): extra materials layered ON the structural wall, ordered top (exposed)
    /// to bottom (against the base). "Rhino-lining on a truck bed": a thin protective coat that changes
    /// the exposed surface + adds resilience without remaking the wall. Empty -> the bare `material`
    /// (every existing wall is unchanged). The FIRST layer is what you see + touch.
    #[serde(default)]
    pub layers: Vec<SurfaceLayer>,
    /// The wall's own FINISH, one choice per side (docs/design/room-finishes.md): the trim on that
    /// face, overriding the room's choice field by field (room_finishes.rs `WallFinish`). Empty for
    /// every wall that takes its rooms' finish, and left out of the file while it is.
    #[serde(default, skip_serializing_if = "crate::room_finishes::WallFinish::is_empty")]
    pub finish: crate::room_finishes::WallFinish,
    /// Which part of the home this wall is: `Walls` for a house's outside walls and `Fence` for a
    /// fence, which each plot finishes its own way. Left out of the file while it is `Fixed`.
    #[serde(default, skip_serializing_if = "ShellPart::is_fixed")]
    pub part: ShellPart,
    /// It parts two rooms however low it is: a strip in the ground between a garden and its grass, which everybody steps over and
    /// each of which is a place of its own. A wall as tall as a person parts them anyway (`wall_divides_storey`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub divides: bool,
}

/// One material layer applied to a surface (v0.585): a `wall_materials.ron` id + its thickness. A
/// stack of these (top-to-bottom) is how a road is "asphalt over base over subgrade" and how a wall
/// gets a protective coat. Pure data; the renderer shows the top layer, the editor sums the stack.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurfaceLayer {
    /// -> `wall_materials.ron` id (shares the material registry so layers teach the same properties).
    pub material: u32,
    /// Layer thickness in metres (a coat is mm-thin; a road base is tens of cm).
    pub thickness_m: f32,
}

impl InteriorWall {
    /// Resolved STRUCTURAL thickness (metres): the wall's explicit override, else its material's
    /// default, else the legacy 0.15 m fallback. (Surface layers are a treatment ON this; they add to
    /// `total_thickness` but do not change the structural mesh in Stage 1.)
    pub fn resolved_thickness(&self) -> f32 {
        self.thickness
            .filter(|t| *t > 0.0)
            .unwrap_or_else(|| wall_material(self.material).map_or(WALL_THICKNESS, |m| m.default_thickness_m))
    }

    /// The EXPOSED material id -- the top surface layer if any, else the bare wall material. Drives the
    /// rendered face colour so a layered wall reads as its coating. (v0.585)
    pub fn exposed_material(&self) -> u32 {
        self.layers.first().map_or(self.material, |l| l.material)
    }

    /// Total thickness including surface layers (metres) -- the structural wall plus every coat. Shown
    /// in the editor so a builder sees what the stack adds up to. (v0.585)
    pub fn total_thickness(&self) -> f32 {
        self.resolved_thickness() + self.layers.iter().map(|l| l.thickness_m.max(0.0)).sum::<f32>()
    }

    /// The wall's top, metres above the body's floor: its base plus its height (a negative height
    /// counts as none).
    pub fn top(&self) -> f32 {
        self.base + self.height.max(0.0)
    }

    /// The heights the wall stands between, (base, top), body-local metres. The one place a wall's
    /// vertical extent is worked out (its collision segment, `wall_collision::segments_impl`, and
    /// the storey it stands in, `wall_in_storey`, both read it).
    pub fn y_range(&self) -> (f32, f32) {
        (self.base, self.top())
    }

    /// The guard (balustrade) this wall is drawn as (ship homes increment 7, plan decision 8): its
    /// material's `form`, when that names a structure_types.ron row of kind Guard with a guard spec
    /// (a wall of "Steel balustrade"). None for every other wall, which is drawn solid. A guard
    /// wall still stands, collides and parts rooms as the wall it is (one 1.0 m tall parts none,
    /// `ROOM_DIVIDER_MIN_M`); only how it is drawn changes.
    pub fn guard(&self) -> Option<&'static crate::structure::GuardSpec> {
        let form = wall_material(self.material)?.form.as_deref()?;
        let ty = crate::structure::structure_type(form)?;
        if ty.kind != crate::structure::StructureKind::Guard {
            return None;
        }
        ty.guard.as_ref()
    }

    /// The greenhouse build (data/homes/greenhouses.ron) this wall is glazed to, by its id: its
    /// material's `form`, when that names no structure type (a wall of "Greenhouse glass"). It is
    /// drawn as panes between posts on a low solid wall (greenhouse.rs) and stands, collides and
    /// parts rooms as the wall it is.
    pub fn greenhouse(&self) -> Option<&'static str> {
        wall_material(self.material)?.form.as_deref().filter(|f| crate::structure::structure_type(f).is_none())
    }

    /// True for a wall drawn between posts, a guard or a greenhouse's: its ends are posts, so it is
    /// mitred and columned with nothing.
    fn stands_on_posts(&self) -> bool {
        self.guard().is_some() || self.greenhouse().is_some()
    }
}

/// True when two heights spans (bottom, top) share more than `STOREY_EPS` of height: two walls
/// that do are joined at a shared corner (mitred, clipped, given a column); two that do not, a
/// wall and the one on the storey above it, are not.
fn spans_overlap(a: (f32, f32), b: (f32, f32)) -> bool {
    a.1.min(b.1) - a.0.max(b.0) > STOREY_EPS
}

/// How far above its walking surface a slab's top is DRAWN, metres: 1 cm. The ground walls rise
/// to the slab's top (through its thickness, as the acre's upper floor laid them, 2026-10-20), so
/// their tops would lie in the floor's plane and flicker through it upstairs (coplanar faces
/// z-fight); a centimetre up, the floor covers them. The corridor floors use the same lift against
/// a zone's floor (`ship_structure::CORRIDOR_SURFACE_EPS`). Walking reads the slab's `top`, never
/// this.
pub const SLAB_DRAW_LIFT_M: f32 = 0.01;

/// How far inside its own edge a house's ceiling slab (`FloorSlab::roof_eaves`) is drawn, metres: its
/// edges would else lie in the faces of the walls it rests on and flicker through them.
const ROOF_SLAB_INSET_M: f32 = 0.02;

/// The opaque ceiling's look, rgba: the roof drawn when it is not glass (engine/home_meshes.rs), a
/// neighbour's roof (`bake_shell_groups`), and a solid slab's underside and edges, the structural
/// slab the room below and a stairwell see.
pub const OPAQUE_CEILING_RGBA: [f32; 4] = [0.60, 0.62, 0.68, 1.0];
/// The opaque ceiling's material type in the shader (2, concrete).
pub const OPAQUE_CEILING_TYPE: u32 = 2;

/// The glass roof's look, rgba (engine/home_meshes.rs draws the roof in it): a GLASS slab is drawn
/// in it too, so a room under a glass lid sees glass like the roof's. The last number is what the glass
/// itself keeps back; what it mirrors the shader adds (80-fragment-shared.wgsl, `pane_mirror`).
pub const GLASS_ROOF_RGBA: [f32; 4] = [0.55, 0.78, 0.92, 0.1];
/// The glass roof's material type in the shader (1, as the roof has always been drawn).
pub const GLASS_ROOF_TYPE: u32 = 1;

/// One face's opacity on a glass slab. A slab is looked through two faces (its top and its
/// underside), and blending the roof's 0.1 twice would read as 0.19, a darker pane than the roof;
/// each face carries 1 - sqrt(1 - 0.1) instead, so the slab blends as one pane of the roof.
pub fn glass_slab_face_alpha() -> f32 {
    1.0 - (1.0 - GLASS_ROOF_RGBA[3]).sqrt()
}

/// How far apart two heights may be and still be one level (metres): two slabs whose tops differ
/// by less than this are one floor, and a wall's base or a zone's floor this close under a
/// storey's floor stands on it (a 2.999 typed for 3.0 is the 3.0 floor). Ship homes increment 7.
pub const STOREY_EPS: f32 = 0.01;

/// A floor slab's thickness when its file does not say (metres): 0.25, which leaves a 3.0 m storey
/// 2.75 m of room under the next floor (docs/design/ship-homes-increment-7-plan.md, decision 2).
fn default_slab_thickness() -> f32 {
    0.25
}

/// Serde's "leave it out" test for a height that defaults to 0 (`InteriorWall::base`): a file that
/// never uses it is written byte for byte as before, so no ship's hash moves.
fn is_zero(v: &f32) -> bool {
    *v == 0.0
}

/// A FLOOR SLAB (ship homes increment 7, docs/design/ship-homes-increment-7-plan.md section 2): a
/// level box from `top - thickness` up to `top`, over the rectangle whose corners are `a` and `b`
/// (body-local (x, z) metres, either way round). `top` is the walking surface, body-local y.
///
/// A storey above the ground is one or more slabs at the same `top`; a stairwell or an elevator
/// shaft is simply where no slab is, so nothing is ever cut out of a floor. One slab is four things
/// at once: the floor the storey above stands on, the ceiling of the room under it, the lid on that
/// room's air and light, and what keeps the sun off the storey below. Storeys are DERIVED from the
/// slabs (`HomeStructure::storeys`), never declared, so there is no list of levels to keep in step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FloorSlab {
    /// One corner of the footprint, (x, z) body-local metres.
    pub a: (f32, f32),
    /// The opposite corner.
    pub b: (f32, f32),
    /// The walking surface, metres above the body's floor.
    pub top: f32,
    /// How thick the slab is, metres down from `top`.
    #[serde(default = "default_slab_thickness")]
    pub thickness: f32,
    /// Solid (the default, left out of the file) or glass: whether sunlight and lamp light pass
    /// through it (`passes_light`). Either kind is a floor and a lid alike.
    #[serde(default, skip_serializing_if = "SlabMaterial::is_solid")]
    pub material: SlabMaterial,
    /// An optional name for the editor ("upper floor", "landing").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Some on a slab that is a house's roof: a roof covering of the plot's own shape stands on it
    /// (`home_roof.rs`), its ridge along the slab's longer side. The numbers are how far the covering
    /// runs out past the slab at its (low x, low z, high x, high z) side, metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roof_eaves: Option<(f32, f32, f32, f32)>,
    /// Some on a roof slab that carries half of a wider roof, whose other half is next door's (joined.rs):
    /// its covering is one slope, whatever shape the plot's roofs are, up to this high over the slab at its
    /// high x side, or at its low x side where the number is under nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub climbs: Option<f32>,
    /// Some on a glass slab that is a greenhouse's: its rectangle is the house's floor, its `top` the
    /// eaves, and a glass roof pitched on bars is drawn over it in place of a flat pane
    /// (greenhouse.rs). It lids the air and the room under it like any slab, starts no storey and is
    /// no floor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub greenhouse: Option<crate::greenhouse::GreenhouseRoof>,
}

impl FloorSlab {
    /// The footprint as (min x, min z, max x, max z), whichever way round its corners were written.
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        (self.a.0.min(self.b.0), self.a.1.min(self.b.1), self.a.0.max(self.b.0), self.a.1.max(self.b.1))
    }

    /// True when the point (x, z) is over the slab, its edges included.
    pub fn contains(&self, x: f32, z: f32) -> bool {
        let (x0, z0, x1, z1) = self.rect();
        x >= x0 && x <= x1 && z >= z0 && z <= z1
    }

    /// The underside: the top less the thickness (a negative thickness counts as none). It is the
    /// ceiling of the room under the slab.
    pub fn underside(&self) -> f32 {
        self.top - self.thickness.max(0.0)
    }

    /// The slab's vertical extent, (underside, top).
    pub fn y_range(&self) -> (f32, f32) {
        (self.underside(), self.top)
    }

    /// True when this slab is the floor of `storey`: its top is that storey's floor. A greenhouse's
    /// roof is nobody's floor.
    pub fn is_floor_of(&self, storey: &Storey) -> bool {
        self.greenhouse.is_none() && (self.top - storey.floor).abs() < STOREY_EPS
    }

    /// True when sunlight and lamp light pass through the slab (a glass slab); a solid one blocks
    /// both. Either kind is still a floor to stand on and a lid on the room under it: it confines
    /// that room's air and its bounced-light probes (`detect_rooms` caps a room at either).
    pub fn passes_light(&self) -> bool {
        self.material == SlabMaterial::Glass
    }
}

/// What a floor slab is made of, as far as light is concerned (ship homes increment 7,
/// docs/design/ship-homes-increment-7-plan.md: on the acre, the power terrace, the orchard court and
/// the fields live on sunlight through the glass roof, and their lids must not shade them).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlabMaterial {
    /// Opaque: blocks sunlight and lamp light. The default, and left out of the file.
    #[default]
    Solid,
    /// Glass: a floor and a lid like a solid slab (it confines its room's air and bounced-light
    /// probes) that lets sunlight and lamp light through.
    Glass,
}

impl SlabMaterial {
    /// Serde's "leave it out" test: a solid slab is written without a material.
    pub fn is_solid(&self) -> bool {
        *self == SlabMaterial::Solid
    }
}

/// One STOREY of a body: the band of height from `floor` up to `top` (body-local metres), derived
/// from the floor slabs by `HomeStructure::storeys`. A body with no slabs has exactly one, from 0
/// to its height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Storey {
    /// Its floor: 0 for the ground storey, else the top of the slabs it stands on.
    pub floor: f32,
    /// Where it ends: the next storey's floor, or the body's height for the top storey.
    pub top: f32,
}

impl Storey {
    /// Floor to the next floor (or to the body's top), metres.
    pub fn height(&self) -> f32 {
        self.top - self.floor
    }
}

/// Which of `storeys` the body-local height `y` is on: the highest whose floor is at or below it
/// (within `STOREY_EPS`). Below the ground is the ground storey and above the top the top one, so
/// every wall and zone belongs to some storey. `storeys` is `HomeStructure::storeys`' answer, passed
/// in so a loop over many walls works it out once.
pub fn storey_index(storeys: &[Storey], y: f32) -> usize {
    storeys.iter().rposition(|s| s.floor <= y + STOREY_EPS).unwrap_or(0)
}

/// True when `wall` stands in storey `k`: the storey its base is on (`storey_index` of its base)
/// and every storey above that it rises into, so a wall from the ground to the roof of a two-storey
/// room parts both storeys. A wall that reaches only to a storey's floor (a ground-floor wall under
/// the slab it holds up) is not in that storey.
pub fn wall_in_storey(storeys: &[Storey], wall: &InteriorWall, k: usize) -> bool {
    let (base, top) = wall.y_range();
    let on = storey_index(storeys, base);
    k == on || (k > on && k < storeys.len() && top > storeys[k].floor + STOREY_EPS)
}

/// How much of a storey a wall must stand through to part it into rooms, metres: 2.0. A lower wall
/// is a guard, a half wall, a counter or a screen. The tallest guard the dated finding records is
/// 1100 mm (England, at a roof edge; docs/reference/findings/2026-10-20-stairs-guards-and-headroom.md),
/// and the acre's upper floor had 1.0 m walls as guards (docs/design/home-and-ship-structure.md 2.4),
/// while 2 m is the headroom England asks over a stair, the height a person stands up in. Air,
/// light and voices go over a wall lower than that, so it is one room on both sides of it, and a
/// guard round a stairwell must not cut the hall it stands in into pieces. Every shipped wall is
/// 2.5 or 3.0 m tall, so no room that exists today changes.
pub const ROOM_DIVIDER_MIN_M: f32 = 2.0;

/// True when `wall` parts storey `k` into rooms (`detect_rooms`): it stands in that storey
/// (`wall_in_storey`) and rises through at least `ROOM_DIVIDER_MIN_M` of it, or through all of it
/// when the storey is lower than that. Only the part inside the storey counts, so a ground wall
/// that rises a metre past the slab is a parapet upstairs, not a partition.
pub fn wall_divides_storey(storeys: &[Storey], wall: &InteriorWall, k: usize) -> bool {
    if !wall_in_storey(storeys, wall, k) {
        return false;
    }
    if wall.divides {
        return true;
    }
    let s = storeys[k];
    let (base, top) = wall.y_range();
    let stands = top.min(s.top) - base.max(s.floor);
    stands >= ROOM_DIVIDER_MIN_M.min(s.height()) - STOREY_EPS
}

/// A home (or any structure): a FIXED outer box + freely-placed interior walls.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeStructure {
    /// Outer box footprint + height (metres): width (X), depth (Z), height (Y). Fixed aboard the ship.
    pub width: f32,
    pub depth: f32,
    pub height: f32,
    /// Shell (floor / outer walls) material id. Steel (1) by default.
    #[serde(default = "default_steel")]
    pub shell_material: u32,
    /// Roof (ceiling) material id. Glass (4) by default -- a sealed CLEAR ceiling you see the stars
    /// through, the operator's "clear wall, like glass, good in outer space." Set to the shell
    /// material (1) for an opaque roof.
    #[serde(default = "default_glass")]
    pub roof_material: u32,
    /// True when the body has NO ROOF OF ITS OWN (2026-12-19), its lid being something else: on a
    /// ring's floor its ship's roof, the glass vaults over the band (master plan 3.21), so the ring's
    /// roof is the only one overhead; under the floor a home pod's ceiling slabs. No ceiling is drawn
    /// at `height`. A room that needs a lid of its own carries it as a slab (`floors`: the
    /// homestead's greenhouses have glass ones, its house a solid one), and room lighting takes the
    /// roof over the rest to be `roof_material`'s, glass for the band's vaults.
    /// The operator saw two layers of glass on 2026-12-19, the ring's and the plots' and streets'
    /// own, and asked "is that intentional?": it was not. False, and left out of the file, for a
    /// body with a roof.
    #[serde(default, skip_serializing_if = "is_false")]
    pub open_roof: bool,
    /// THIS DESIGN'S OWN FINISHES (home-grid.md 13.1, 2026-12-22): an option of data/homes/finishes.ron by
    /// choice ("roof", "walls", "fence", "tint"), as a plot's recipe deals them; and in a person's own home
    /// which house it was made from ("design", `home_variety::house_of`). What a recipe deals a
    /// plot goes before it. Its roof lies on every slab that is one (`FloorSlab::roof_eaves`). Empty,
    /// and left out of the file, for a design drawn in its plain materials.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub finishes: std::collections::BTreeMap<String, String>,
    /// The editable interior walls (segments in the floor plan).
    #[serde(default)]
    pub walls: Vec<InteriorWall>,
    /// FLOOR SLABS (ship homes increment 7): the floors of the storeys above the ground, each a
    /// level box (`FloorSlab`). The storeys come from them (`storeys`). Empty for a one-storey
    /// body, which is every home and ship zone written before storeys, and left out of the file
    /// while it is empty, so those files (and the ship's hash) are exactly as before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub floors: Vec<FloorSlab>,
    /// Shell (perimeter + floor) thickness in metres. None -> the shell material's default. (v0.556)
    #[serde(default)]
    pub shell_thickness: Option<f32>,
    /// Where the perimeter shell does NOT stand (2026-11-13, the row houses' open green,
    /// docs/design/home-grid.md section 17.6): the stretches of the plot's edge along its
    /// gardens, open to the eye so a terrace's yards read as one green, each with what marks the
    /// line instead ([`OpenSpan`]). Empty for every body written before it, and left out of the file
    /// while it is, so those files (and the ship's hash) are exactly as before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub open_shell: Vec<OpenSpan>,
    /// The perimeter shell's own finish, one choice per outer wall's inside face (room finishes
    /// rung 2, docs/design/room-finishes.md): over the rooms' choices along it, as an interior
    /// wall's side is. Left out of the file while empty, so every home saved before is written as
    /// before.
    #[serde(default, skip_serializing_if = "crate::room_finishes::ShellFinish::is_empty")]
    pub shell_finish: crate::room_finishes::ShellFinish,
    /// Its fountains, taps and pools (docs/design/water-effects.md, section 5). Left out of the file while there are none.
    #[serde(default, skip_serializing_if = "crate::home_water::HomeWater::is_empty")]
    pub water: crate::home_water::HomeWater,
    /// PLACED LIGHTS (v0.571): real local lights the home carries, so a room is lit even with the
    /// sun / global illumination turned OFF. Each references a `light_types.ron` type. Empty -> the
    /// renderer falls back to its auto one-light-per-room synthesis (no regression).
    #[serde(default)]
    pub lights: Vec<PlacedLight>,
    /// SPAWN point (v0.582): where the player stands when leaving build mode (x, z in box coords),
    /// set by dragging the build-mode avatar gizmo. Persisted so the moved spawn survives a save/load.
    #[serde(default)]
    pub spawn: Option<(f32, f32)>,
    /// PLACED STRUCTURAL PIECES (v0.583): stairs, ramps, ladders, elevators, teleporters, train
    /// platforms, roads -- each a `structure_types.ron` type at a home-local pose. Empty by default
    /// (every existing home + test is unchanged). The mesh + (v0.584) function resolve from the type.
    /// Every piece has a stable id and pairs name ids (increment 4 of
    /// docs/design/ship-homes-and-logistics.md), settled as the list is read
    /// (`settle_structures`), so a home saved when pairs were list indexes still loads.
    #[serde(default, deserialize_with = "structures_settled")]
    pub structures: Vec<PlacedStructure>,
    /// ROAD GRAPH (v0.586): roads as a NODE + EDGE graph (the operator's "laying the road out being
    /// simple graph like nodes with splines"). Each edge is a ribbon between two nodes, carrying a
    /// FIXED road-class material stack (`road_types.ron`). Empty by default. Straight segments in
    /// Stage 1; curved splines are a later refinement.
    #[serde(default)]
    pub road_nodes: Vec<RoadNode>,
    #[serde(default)]
    pub road_edges: Vec<RoadEdge>,
    /// ZONES (v0.631, superstructure M1 -- docs/design/mothership-superstructure.md): labelled bounded
    /// VOLUMES with a type (residential / industrial / hangar / mech-bay / cargo / storage / civic-mall
    /// / ...), the macro analogue of a room. A mothership is a big structure carved into zones tied by
    /// transit. Empty by default (every existing home + test parses unchanged). The editor places +
    /// resizes them as wireframe boxes; later stages add transit + zone-scoped sub-structures.
    #[serde(default)]
    pub zones: Vec<Zone>,
    /// RAIL GRAPH (v0.635, superstructure M2 -- transit): rail transit as a NODE + EDGE graph (a
    /// multi-stop line), generalising the v0.592 paired-platform link. Mirrors the road graph. Empty by
    /// default. Cars + multi-stop routing are a later stage (M2b); this is the editable topology.
    #[serde(default)]
    pub rail_nodes: Vec<RailNode>,
    #[serde(default)]
    pub rail_edges: Vec<RailEdge>,
}

/// A rail-graph stop/junction (v0.635): a point a rail line routes through. Mirrors RoadNode.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RailNode {
    pub id: u32,
    /// Home-local ground position (x, z).
    pub pos: (f32, f32),
}

/// A rail segment (v0.635): a straight track between two RailNodes (cars run it in M2b).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RailEdge {
    pub from: u32,
    pub to: u32,
}

/// A labelled bounded VOLUME inside a structure (v0.631): the macro building block of a mothership.
/// `origin` is the min corner (home-local metres), `size` the extent. `type_id` -> `zone_types.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Zone {
    pub id: String,
    /// -> `zone_types.ron` id (e.g. "residential", "industrial", "civic_mall").
    pub type_id: String,
    /// Min corner in home-local metres (x, y, z).
    pub origin: (f32, f32, f32),
    /// Extent in metres (width X, height Y, depth Z).
    pub size: (f32, f32, f32),
    /// Optional human label (falls back to the type label).
    #[serde(default)]
    pub label: String,
    /// Optional ROOM TYPE: a `data/rooms.ron` key ("kitchen", "livingroom", ...). When set, the
    /// flood-filled room this zone covers (`detect_rooms`) takes the zone's id AND resolves its
    /// purpose / in-room actions / access from that rooms.ron entry, so a room finally knows what
    /// it is for. None -> the room is named after the zone but has no function. Distinct from
    /// `type_id`: that picks the zone's colour + editor label (zone_types.ron), this picks the
    /// gameplay function (rooms.ron); the homestead's great room sets them to "room_common" and
    /// "livingroom".
    ///
    /// `skip_serializing_if`: the construction editor rewrites the home design and the ship file
    /// (data/homes/<kind>.ron, data/blueprints/ship_structure.ron) from this struct on every save, so a zone with no function must serialize exactly as it was hand-authored
    /// (no `room_type: None` sprayed over every zone in every body). That keeps an editor save a
    /// small diff, which matters in a checkout several sessions share.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room_type: Option<String>,
    /// The FINISH of the room this zone covers (docs/design/room-finishes.md): its skirting, crown
    /// and trim material, each left open to take the room purpose's default
    /// (data/blueprints/room_finishes.ron). Empty, and left out of the file, until someone chooses.
    #[serde(default, skip_serializing_if = "crate::room_finishes::Finish::is_empty")]
    pub finish: crate::room_finishes::Finish,
}

impl Zone {
    /// True when the point (x, z) is inside the zone's footprint, half-open on the max edge so a
    /// point exactly on a shared boundary belongs to one zone only. The one footprint test the room
    /// join (`name_rooms_from_zones`) and the upper storeys' flood (`detect_rooms`) both use.
    pub fn contains_xz(&self, x: f32, z: f32) -> bool {
        x >= self.origin.0 && x < self.origin.0 + self.size.0 && z >= self.origin.2 && z < self.origin.2 + self.size.2
    }
}

/// A road-graph junction (v0.586): a point on the ground the road network routes through.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoadNode {
    pub id: u32,
    /// Home-local ground position (x, z).
    pub pos: (f32, f32),
}

/// A road segment (v0.586): a ribbon between two `RoadNode`s, of a fixed road CLASS + width. The
/// class (`road_types.ron`) supplies the top-to-bottom material stack; the top layer drives colour.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoadEdge {
    pub from: u32,
    pub to: u32,
    /// -> `road_types.ron` id (footpath / residential / highway / runway).
    pub class: String,
    /// Carriageway width in metres.
    #[serde(default = "default_road_width")]
    pub width: f32,
}

fn default_road_width() -> f32 {
    4.0
}

/// A structural piece placed in a home (v0.583): a `structure_types.ron` type at a home-local pose.
/// Pure data -- `structure::structure_mesh` resolves it into geometry, the gameplay layer (v0.584)
/// reads its `kind` for behaviour (ascend / climb / ride / teleport).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlacedStructure {
    /// Its stable id in this home or zone body (increment 4 of
    /// docs/design/ship-homes-and-logistics.md): what a partner's `pair` names and what a transit
    /// link (crates/humanity-ship/src/transit.rs) is told apart by, on the relay as in the game. Never a list
    /// position: a removed piece used to shift every pair after it, and a list index is how the
    /// shipped homestead's west teleporter came to be paired with its LADDER (index 5, where the
    /// east teleporter is index 6). New pieces get "<type_id>-<n>" (`next_structure_id`); a piece
    /// read without one (a home saved before increment 4) gets the same on load.
    #[serde(default)]
    pub id: String,
    /// -> `structure_types.ron` id (e.g. "stairs", "elevator").
    pub type_id: String,
    /// Home-local position (x, y, z); y > 0 places it on an upper level.
    pub pos: (f32, f32, f32),
    /// Yaw orientation in degrees (0 = footprint axis-aligned, +Z is "up the stairs").
    #[serde(default)]
    pub rot_deg: f32,
    /// The partner piece's id (v0.584 teleporter pairing, v0.592 rail lines): a teleporter jumps
    /// you to its partner, a train platform's rail runs to its. None until the player links a
    /// pair in the detail panel; only a partner of the same type counts (`settle_structures`).
    /// A home saved before increment 4 names the partner by its index in the list
    /// (`pair: Some(5)`): that is read as "#5" and turned into that piece's id as the list loads.
    #[serde(default, deserialize_with = "pair_id_or_index")]
    pub pair: Option<String>,
}

/// A pair as a home saved it: the partner's id (increment 4), or its index in the list (before).
#[derive(Deserialize)]
#[serde(untagged)]
enum PairAsSaved {
    Id(String),
    Index(usize),
}

/// Read `pair`: an id stays an id, an index becomes "#<index>", which no id can be (an id is
/// "<type_id>-<n>" or a name an author gave, never starting with '#'), for `settle_structures`
/// to turn into the id of the piece at that index once the whole list is read.
fn pair_id_or_index<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Ok(Option::<PairAsSaved>::deserialize(d)?.map(|p| match p {
        PairAsSaved::Id(id) => id,
        PairAsSaved::Index(i) => format!("#{i}"),
    }))
}

/// Read a body's `structures` and settle them (`settle_structures`).
fn structures_settled<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<PlacedStructure>, D::Error> {
    let mut list = Vec::<PlacedStructure>::deserialize(d)?;
    settle_structures(&mut list);
    Ok(list)
}

/// The kinds whose `pair` means something: a teleporter jumps to its partner, a train platform's
/// rail runs to its.
fn pairable(type_id: &str) -> bool {
    use crate::structure::{structure_type, StructureKind};
    structure_type(type_id).is_some_and(|t| matches!(t.kind, StructureKind::Teleporter | StructureKind::Train))
}

/// Make a list of placed pieces whole (increment 4), however it was saved:
///   1. every piece has an id, and no two share one: a missing or repeated id becomes
///      "<type_id>-<n>", the lowest n not taken, in list order (the ids the editor would give);
///   2. a pair saved as a list index ("#5") becomes the id of the piece at that index;
///   3. a pair that names no piece, the piece itself, a piece of another type, or is set on a
///      piece that does not pair (a ladder) is dropped, with a warning;
///   4. a pairable piece whose saved pair was just dropped (in step 2 or 3) takes the one piece of
///      its type that names it, if exactly one does.
/// Steps 3 and 4 are what repair a home saved with the shipped homestead's index mispairing (its
/// west teleporter paired with index 5, the ladder; the east teleporter with index 3, the west
/// one): the ladder pair is dropped, and the west teleporter takes the east one, which names it.
/// Step 4 never touches a piece that was SAVED unpaired: the editor's pair box sets only the
/// piece being edited, so A linked to B with B left on "(no pair)" is an ordinary one-way pair,
/// and B stays unpaired however often it loads (the review of increment 4, P1: step 4 used to pair
/// every unpaired piece, so "(no pair)" on B could never be kept while A named it).
pub fn settle_structures(list: &mut [PlacedStructure]) {
    let mut taken: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut needs_id = Vec::new();
    for (i, s) in list.iter().enumerate() {
        if s.id.is_empty() || s.id.starts_with('#') || !taken.insert(s.id.clone()) {
            needs_id.push(i);
        }
    }
    for i in needs_id {
        let id = free_structure_id(&taken, &list[i].type_id);
        taken.insert(id.clone());
        list[i].id = id;
    }
    // Which pieces were saved with a pair at all (step 4 repairs only those).
    let saved_paired: Vec<bool> = list.iter().map(|s| s.pair.is_some()).collect();
    let ids: Vec<String> = list.iter().map(|s| s.id.clone()).collect();
    for s in list.iter_mut() {
        if let Some(k) = s.pair.as_deref().and_then(|p| p.strip_prefix('#')).map(|k| k.parse::<usize>().ok()) {
            s.pair = k.and_then(|k| ids.get(k).cloned());
        }
    }
    let types: std::collections::HashMap<String, String> = list.iter().map(|s| (s.id.clone(), s.type_id.clone())).collect();
    for s in list.iter_mut() {
        let Some(p) = s.pair.clone() else { continue };
        let ok = pairable(&s.type_id) && p != s.id && types.get(&p) == Some(&s.type_id);
        if !ok {
            log::warn!("structure {} ({}) was paired with {p:?}, which is not another {}; the pair is dropped", s.id, s.type_id, s.type_id);
            s.pair = None;
        }
    }
    for i in 0..list.len() {
        if list[i].pair.is_some() || !saved_paired[i] || !pairable(&list[i].type_id) {
            continue;
        }
        let me = list[i].id.clone();
        let naming: Vec<String> = list.iter().filter(|o| o.type_id == list[i].type_id && o.pair.as_deref() == Some(me.as_str())).map(|o| o.id.clone()).collect();
        if let [only] = naming.as_slice() {
            list[i].pair = Some(only.clone());
        }
    }
}

/// "<type_id>-<n>" for the lowest n from 1 that `taken` does not hold.
fn free_structure_id(taken: &std::collections::HashSet<String>, type_id: &str) -> String {
    (1..).map(|n| format!("{type_id}-{n}")).find(|id| !taken.contains(id)).expect("an unbounded range always has a free id")
}

/// A light placed in a home (v0.571): a `light_types.ron` type at a world/home-local position, with
/// optional per-instance overrides. Pure data -- the renderer resolves it into a GPU light each frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlacedLight {
    /// -> `light_types.ron` id (e.g. "ceiling_panel").
    pub type_id: String,
    /// Position (home-local; for the box home that equals world).
    pub pos: (f32, f32, f32),
    /// Aim direction for a future spot/bar light (normalized at use). Unused for a point light.
    #[serde(default)]
    pub dir: (f32, f32, f32),
    /// Switched on? A light can be placed but off.
    #[serde(default = "default_true")]
    pub on: bool,
    /// Optional overrides of the type's colour / lumens / range (None = inherit the preset).
    #[serde(default)]
    pub color: Option<(f32, f32, f32)>,
    #[serde(default)]
    pub lumens: Option<f32>,
    #[serde(default)]
    pub range: Option<f32>,
    /// STRIP path (v0.781, Bar lights only): additional home-local points the
    /// strip runs through AFTER `pos` (pos is the strip's start). Empty = the
    /// old straight bar of the type's length_m along `dir`. Edited as a point
    /// list in the build panel; authored like a Blender path, tessellated to a
    /// tube for rendering.
    #[serde(default)]
    pub path: Vec<(f32, f32, f32)>,
    /// Strip corner subdivision (v0.792, replaces the v0.781 `smooth` bool --
    /// operator: "can we add like a subdivision step? Like 1, 2, 3, up to 100?
    /// 0 is sharp corners, everything after that is smooth"): 0 = hard mitered
    /// corners through the raw control polyline; N >= 1 = a Catmull-Rom curve
    /// (like the road centerlines) with N extra samples inserted per span,
    /// clamped to 100 at use. Serde default is 8 -- the old smooth look -- so
    /// a pre-v0.792 save that stored `smooth: true` (a field serde now simply
    /// ignores) reloads still-rounded rather than snapping to sharp corners.
    #[serde(default = "default_strip_subdivision")]
    pub subdivision: u32,
}

/// Serde default for `PlacedLight::subdivision` -- also the value new strips
/// are placed with, so "fresh strip" and "field missing from an old save"
/// agree on one number (8 = the pre-v0.792 smooth sample density).
pub fn default_strip_subdivision() -> u32 {
    8
}

/// A buildable wall material with REAL engineering properties -- the construction picker shows these
/// so a builder learns density / strength / cost / renewability while they build. `id` is what
/// `InteriorWall.material` (and `shell_material`) store. Loaded from data/blueprints/wall_materials.ron.
#[derive(Debug, Clone, Deserialize)]
pub struct WallMaterial {
    pub id: u32,
    pub name: String,
    pub category: String,
    /// rgba; alpha < 1.0 renders in the transparent pass (glass).
    pub color: (f32, f32, f32, f32),
    pub density_kg_m3: f32,
    pub tensile_mpa: f32,
    pub renewable: bool,
    /// Default wall thickness in metres when a wall does not override it (sheet metals are thin,
    /// framed/poured materials are thick). Real-ish figures, so thickness teaches too. (v0.556)
    pub default_thickness_m: f32,
    pub note: String,
    /// What a wall of this material is drawn AS, when it is not a solid wall: a greenhouse's, by the
    /// id of its build in data/homes/greenhouses.ron (`InteriorWall::greenhouse`), or a
    /// data/blueprints/structure_types.ron row (ship homes increment 7). "guard" (the Steel and Oak
    /// balustrades) draws the wall as that row's guard, posts, balusters and a top rail, from the
    /// wall's base to its top (`InteriorWall::guard`). None, every other material: a solid wall.
    /// So a guard is placed with the wall tool and its existing material picker, and it stands,
    /// collides and parts rooms as the wall it is.
    #[serde(default)]
    pub form: Option<String>,
    /// How a ROOF of this material is carried (2026-11-14): glass is laid on glazing bars, so a
    /// glass roof is drawn with its bars under it (`glass_roof_frame`). None for every material a
    /// roof is not laid in panes of.
    #[serde(default)]
    pub glazing: Option<Glazing>,
}

/// The glazing bars a roof of panes is laid on (wall_materials.ron `glazing`).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Glazing {
    /// A pane's size, metres: across the bars (their spacing along x) and along them (the spacing
    /// of the cross bars along z).
    pub pane_m: (f32, f32),
    /// A bar's face width and its depth under the glass, metres.
    pub bar_m: (f32, f32),
    /// The bars' material (a wall-material id), for their colour.
    pub bar_material: u32,
}

/// The glazing bars of the glass roof (the glass material's `glazing`), when it has them.
pub fn glass_roof_glazing() -> Option<Glazing> {
    wall_material(GLASS_MATERIAL_ID).and_then(|m| m.glazing)
}

/// The wall-material id a roof is glass at (`HomeStructure::roof_is_glass`).
pub const GLASS_MATERIAL_ID: u32 = 4;

/// The wall-material registry, parsed once. Embedded at compile time so both the editor and the
/// renderer read the same list with no runtime path dependency. Edit the .ron + rebuild to change it.
pub fn wall_materials() -> &'static [WallMaterial] {
    static REG: humanity_core::data_words::PerLanguage<Vec<WallMaterial>> = humanity_core::data_words::PerLanguage::new();
    REG.get(|| {
        const SRC: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/wall_materials.ron"));
        match ron::from_str::<Vec<WallMaterial>>(&humanity_core::data_words::text("blueprints/wall_materials.ron", SRC)) {
            Ok(v) => v,
            Err(e) => {
                log::error!("wall_materials.ron parse error: {e}");
                Vec::new()
            }
        }
    })
}

/// Look up a wall material by id (None if the id is unknown).
pub fn wall_material(id: u32) -> Option<&'static WallMaterial> {
    wall_materials().iter().find(|m| m.id == id)
}

impl HomeStructure {
    /// The id the next placed piece of `type_id` gets: "<type_id>-<n>", the lowest n no piece of
    /// this body holds (increment 4, `PlacedStructure::id`).
    pub fn next_structure_id(&self, type_id: &str) -> String {
        let taken = self.structures.iter().map(|s| s.id.clone()).collect();
        free_structure_id(&taken, type_id)
    }

    /// Where in the list the partner of piece `i` stands (its `pair` id), if it has one that is
    /// in this body.
    pub fn pair_index(&self, i: usize) -> Option<usize> {
        let pair = self.structures.get(i)?.pair.as_deref()?;
        self.structures.iter().position(|s| s.id == pair)
    }

    /// Take piece `i` out, and with it every pair naming it (the partner is left unpaired).
    /// Pairs name ids, so no other piece's pair changes (increment 4: with list indexes, every
    /// remover had to shift every pair after the hole, and four copies of that did).
    pub fn remove_structure(&mut self, i: usize) -> Option<PlacedStructure> {
        if i >= self.structures.len() {
            return None;
        }
        let gone = self.structures.remove(i);
        for s in &mut self.structures {
            if s.pair.as_deref() == Some(gone.id.as_str()) {
                s.pair = None;
            }
        }
        Some(gone)
    }

    /// Mint a unique zone id (v0.631), e.g. "zone_3".
    pub fn unique_zone_id(&self) -> String {
        let mut n = self.zones.len();
        loop {
            let id = format!("zone_{n}");
            if !self.zones.iter().any(|z| z.id == id) {
                return id;
            }
            n += 1;
        }
    }

    /// Add a zone of `type_id` at `origin` with `size`; returns its new id. (v0.631, superstructure M1)
    pub fn add_zone(&mut self, type_id: &str, origin: (f32, f32, f32), size: (f32, f32, f32)) -> String {
        let id = self.unique_zone_id();
        self.zones.push(Zone { finish: Default::default(), id: id.clone(), type_id: type_id.to_string(), origin, size, label: String::new(), room_type: None });
        id
    }

    /// Remove the zone with this id. Returns true if one was removed. (v0.631)
    pub fn remove_zone(&mut self, id: &str) -> bool {
        let before = self.zones.len();
        self.zones.retain(|z| z.id != id);
        self.zones.len() != before
    }

    /// Duplicate the zone with this id (v0.634): a copy with a fresh id, nudged +2 m in x/z so it's
    /// visible. Returns the new id (None if the source id is unknown).
    pub fn duplicate_zone(&mut self, id: &str) -> Option<String> {
        let mut z = self.zones.iter().find(|z| z.id == id)?.clone();
        let new_id = self.unique_zone_id();
        z.id = new_id.clone();
        z.origin.0 += 2.0;
        z.origin.2 += 2.0;
        self.zones.push(z);
        Some(new_id)
    }

    /// Load from a RON file; None (with a warning) on a missing/invalid file.
    pub fn load(path: &Path) -> Option<Self> {
        let text = std::fs::read_to_string(path).ok()?;
        match ron::from_str::<HomeStructure>(&text) {
            Ok(h) => Some(h),
            Err(e) => {
                log::warn!("home_structure: failed to parse {}: {e}", path.display());
                None
            }
        }
    }

    /// Write back to RON, preserving the existing file's leading comment header (the v0.526 lesson)
    /// so an in-editor save does not strip the design documentation.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let config = ron::ser::PrettyConfig::default().struct_names(false);
        let body = ron::ser::to_string_pretty(self, config).map_err(|e| e.to_string())?;
        let preserved = std::fs::read_to_string(path).ok().and_then(|existing| {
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
        });
        let header = preserved.unwrap_or_else(|| {
            "// HumanityOS home structure: a FIXED outer box + freely-placed interior walls. Add a\n\
             // wall by adding an InteriorWall(a: (x, z), b: (x, z)) to `walls`. The construction\n\
             // editor edits the same segments. Design doc: docs/design/home-and-ship-structure.md.\n\n"
                .to_string()
        });
        std::fs::write(path, format!("{header}{body}")).map_err(|e| e.to_string())
    }

    /// A machine-readable introspection snapshot of the live home (v0.576): the full struct as JSON
    /// PLUS a `derived` block (per-wall length + heading + thickness + opening count; corner valence)
    /// that an AI can read to "see" the home without parsing the mesh. Written to a debug file each
    /// rebuild so an agent can inspect what the operator is building. (A read surface for the AI; the
    /// matching ACT surface -- a text-command console -- is the next dev-tool stage.)
    pub fn to_introspection_json(&self) -> String {
        let mut v = serde_json::to_value(self).unwrap_or(serde_json::Value::Null);
        // Per-wall derived geometry.
        let walls: Vec<serde_json::Value> = self
            .walls
            .iter()
            .enumerate()
            .map(|(i, w)| {
                let dx = w.b.0 - w.a.0;
                let dz = w.b.1 - w.a.1;
                serde_json::json!({
                    "index": i,
                    "a": [w.a.0, w.a.1],
                    "b": [w.b.0, w.b.1],
                    "length_m": (dx * dx + dz * dz).sqrt(),
                    "heading_deg": crate::det_math::atan2(dz, dx).to_degrees(),
                    "thickness_m": w.resolved_thickness(),
                    "material": wall_material(w.material).map(|m| m.name.clone()),
                    "openings": w.openings.len(),
                })
            })
            .collect();
        // Corner valence: how many wall ends meet at each grid-snapped corner.
        let mut valence: std::collections::HashMap<(i32, i32), u32> = std::collections::HashMap::new();
        for w in &self.walls {
            for c in [w.a, w.b] {
                let q = quantize_corner(c);
                *valence.entry(((q.0 * CORNER_GRID) as i32, (q.1 * CORNER_GRID) as i32)).or_insert(0) += 1;
            }
        }
        let corners: Vec<serde_json::Value> = valence
            .iter()
            .map(|((kx, kz), n)| serde_json::json!({
                "x": *kx as f32 / CORNER_GRID, "z": *kz as f32 / CORNER_GRID, "walls_meeting": n,
            }))
            .collect();
        if let serde_json::Value::Object(ref mut map) = v {
            map.insert("derived".into(), serde_json::json!({
                "wall_count": self.walls.len(),
                "light_count": self.lights.len(),
                "box_m": [self.width, self.depth, self.height],
                "walls": walls,
                "corners": corners,
            }));
        }
        serde_json::to_string_pretty(&v).unwrap_or_default()
    }

    /// Material color (rgba) for a material id, sourced from the wall-material registry so the picker,
    /// the saved data, and the rendered color stay in lockstep. Grid grey for an unknown id.
    /// pub(crate) so `ship_structure`'s corridor tubes color themselves from the same registry.
    pub fn material_color(m: u32) -> [f32; 4] {
        match wall_material(m) {
            Some(mat) => [mat.color.0, mat.color.1, mat.color.2, mat.color.3],
            None => [0.50, 0.52, 0.56, 1.0],
        }
    }

    /// True when the roof is a clear/glass shell (the renderer draws it transparent in the see-through
    /// pass rather than as an opaque ceiling). (v0.539)
    pub fn roof_is_glass(&self) -> bool {
        self.roof_material == GLASS_MATERIAL_ID
    }

    /// The body's STOREYS, bottom up (ship homes increment 7, plan section 2): the bands between 0,
    /// each distinct slab top, and the body's height. Slab tops within `STOREY_EPS` of each other
    /// are one floor, and a slab at the ground or at the roof, or a greenhouse's, starts no storey. Never empty: with
    /// no slabs it is the one storey from 0 to the height, which is every home and ship zone
    /// written before storeys. The height is the one every mesh and room builder uses, `height`
    /// but never under 1 m.
    pub fn storeys(&self) -> Vec<Storey> {
        let h = self.height.max(1.0);
        let mut tops: Vec<f32> = self.floors.iter().filter(|s| s.greenhouse.is_none()).map(|s| s.top).filter(|t| *t > STOREY_EPS && *t < h - STOREY_EPS).collect();
        tops.sort_by(f32::total_cmp);
        tops.dedup_by(|later, kept| (*later - *kept).abs() < STOREY_EPS);
        let mut out = Vec::with_capacity(tops.len() + 1);
        let mut floor = 0.0;
        for top in tops {
            out.push(Storey { floor, top });
            floor = top;
        }
        out.push(Storey { floor, top: h });
        out
    }

    /// Which storey (an index into `storeys`) the body-local height `y` is on (`storey_index`).
    pub fn storey_of_y(&self, y: f32) -> usize {
        storey_index(&self.storeys(), y)
    }

    /// The storey a wall belongs to: the one its base is on. (A wall that rises through the floor
    /// above stands in that storey too: `wall_in_storey`.)
    pub fn storey_of_wall(&self, wall: &InteriorWall) -> usize {
        self.storey_of_y(wall.base)
    }

    /// The storey a zone belongs to: the one its floor, its origin's y, is on.
    pub fn storey_of_zone(&self, zone: &Zone) -> usize {
        self.storey_of_y(zone.origin.1)
    }

    /// THE CUT-AWAY of this body at storey `k`: a copy with everything above that storey taken
    /// out, so it can be seen from above. Out go the floors of the storeys above (the slabs whose
    /// top is over storey k's floor), the walls standing on them, the pieces, lights and zones up
    /// there; a wall rising through the cut is cut at it, with any opening that would be over the
    /// cut. The shell keeps its full height, so there is no lid at the cut. None when nothing is
    /// above storey `k` (or there is no storey `k`).
    ///
    /// ONE RULE for the build editor's cut-away (ship homes increment 7, engine/editor_storeys.rs
    /// `cut_away_body`, which was this function's home until Maps increment 3) and the Maps page's
    /// levels (ship/levels.rs), so the map and the editor can never cut a home differently.
    pub fn cut_away(&self, k: usize) -> Option<HomeStructure> {
        let storeys = self.storeys();
        if k + 1 >= storeys.len() {
            return None;
        }
        let (floor, cut) = (storeys[k].floor, storeys[k].top);
        let mut out = self.clone();
        out.floors.retain(|s| s.top < floor + STOREY_EPS);
        out.walls.retain(|w| w.base < cut - STOREY_EPS);
        for w in out.walls.iter_mut() {
            let under = cut - w.base;
            if w.height > under {
                w.height = under;
                w.openings.retain(|o| o.sill < under - STOREY_EPS);
                for o in w.openings.iter_mut() {
                    o.height = o.height.min(under - o.sill);
                }
            }
        }
        out.structures.retain(|p| p.pos.1 < cut - STOREY_EPS);
        out.lights.retain(|l| l.pos.1 < cut - STOREY_EPS);
        out.zones.retain(|z| z.origin.1 < cut - STOREY_EPS);
        out.water.pools.retain(|p| p.at.1 < cut - STOREY_EPS);
        out.water.spouts.retain(|s| s.at.1 < cut - STOREY_EPS);
        Some(out)
    }

    /// Resolved shell (perimeter + floor) thickness in metres. (v0.556)
    pub fn shell_resolved_thickness(&self) -> f32 {
        self.shell_thickness
            .filter(|t| *t > 0.0)
            .unwrap_or_else(|| wall_material(self.shell_material).map_or(WALL_THICKNESS, |m| m.default_thickness_m))
    }

    /// Generate the renderable meshes: the fixed box shell (one floor + 4 outer walls + ceiling)
    /// plus each interior wall segment, in the existing `HomesteadMeshes` form so the renderer path
    /// is a drop-in. One room ("home") for now -- room subdivision by interior walls is a later stage.
    pub fn generate_meshes(&self) -> HomesteadMeshes {
        self.generate_meshes_with_shell_cuts(&[])
    }

    /// `generate_meshes` with corridor APERTURES cut through the perimeter shell (ship-superstructure
    /// increment B): each `ShellCut` opens a door-sized hole in one of the 4 outer box walls where a
    /// corridor tube meets it (piers + header fill the rest, exactly like an interior wall's door).
    /// With no cuts this is byte-identical to the pre-B path (`wall_box` per edge).
    pub fn generate_meshes_with_shell_cuts(&self, shell_cuts: &[ShellCut]) -> HomesteadMeshes {
        self.generate_meshes_open(shell_cuts, &[], None)
    }

    /// `generate_meshes_with_shell_cuts` with the body's own floor open over `open` (body-local min
    /// x, min z, max x, max z): where a lift or a stair of the zone below comes up through it
    /// (`lifts::floor_openings`, home-grid.md section 12.3). With none the floor is the one quad it
    /// always was. With `finishing` the body wears the finish it names for itself (`finishes`): the
    /// outside faces of the house's walls, its fences and its painted frames in their looks, and its
    /// roof, all in the trim's groups; a part it names no finish for is drawn as the design is. Beside `finishing`,
    /// where the next homes' houses stand on this one's edges (`home_fence::Lines::taken`): no hedge goes there.
    pub fn generate_meshes_open(&self, shell_cuts: &[ShellCut], open: &[(f32, f32, f32, f32)], finishing: Option<(&crate::home_variety::Finishing, &[crate::home_fence::Stretch])>) -> HomesteadMeshes {
        self.meshes_with_cuts(shell_cuts, open, Some(crate::room_trim::TrimDetail::Full), finishing)
    }

    /// The home's walls, grouped by material and part, in that order: the 4 outer box walls (shell
    /// material), every interior wall in its own picked material, and the corner columns. A material
    /// see-through (glass) is routed to the transparent pass at render time.
    fn wall_groups(&self, shell_cuts: &[ShellCut]) -> std::collections::BTreeMap<(u32, ShellPart), (Vec<Vertex>, Vec<u32>)> {
        let w = self.width.max(1.0);
        let d = self.depth.max(1.0);
        let h = self.height.max(1.0);
        let mut groups: std::collections::BTreeMap<(u32, ShellPart), (Vec<Vertex>, Vec<u32>)> = std::collections::BTreeMap::new();
        let perimeter = [
            (Vec3::new(0.0, 0.0, 0.0), Vec3::new(w, 0.0, 0.0)),
            (Vec3::new(w, 0.0, 0.0), Vec3::new(w, 0.0, d)),
            (Vec3::new(w, 0.0, d), Vec3::new(0.0, 0.0, d)),
            (Vec3::new(0.0, 0.0, d), Vec3::new(0.0, 0.0, 0.0)),
        ];
        let shell_t = self.shell_resolved_thickness();
        for (ei, (a, b)) in perimeter.into_iter().enumerate() {
            let len = if ei % 2 == 0 { w } else { d };
            // OPEN SPANS (2026-11-13, `OpenSpan`): the edge in pieces, the shell standing on each
            // piece no open span holds and what marks the line (nothing, a strip, a kerb, a low
            // wall) on each one it does. With no open span the one piece is the whole edge, drawn
            // from `a` to `b` exactly as before.
            for (s, e, span) in perimeter_pieces(&self.open_shell, w, d, ei, len) {
                let whole = s <= 1e-6 && e >= len - 1e-6;
                let u = (b - a) / len.max(1e-6);
                let (pa, pb) = if whole { (a, b) } else { (a + u * s, a + u * e) };
                let (top, thick, mat, part) = match span {
                    None => (h, shell_t, self.shell_material, ShellPart::Fixed),
                    Some(sp) if sp.height > 1e-3 => (sp.height.min(h), sp.drawn_thickness(), sp.material, sp.part),
                    Some(_) => continue,
                };
                // A board fence stands just inside its own plot's line, so where two homes stand back to back
                // and both have one, they stand side by side and not in the same place.
                let inside = if part == ShellPart::Fence { Vec3::new(-u.z, 0.0, u.x) * (thick / 2.0) } else { Vec3::ZERO };
                let (pa, pb) = (pa + inside, pb + inside);
                let g = groups.entry((mat, part)).or_default();
                // The cuts on this piece, measured from its own start. On an open span, a cut over
                // the whole piece is the walk's join to a shared zone open there too
                // (`ShipStructure::open_span_cuts`), not a hole anyone sees: what marks the line
                // stays drawn (a corridor's gate through a front wall is narrower than its wall).
                let cuts: Vec<ShellCut> = shell_cuts
                    .iter()
                    .filter(|c| c.edge == ei && c.at < e - 1e-3 && c.at + c.width > s + 1e-3)
                    .filter(|c| span.is_none() || c.at > s + 1e-3 || c.at + c.width < e - 1e-3)
                    .map(|c| {
                        let from = c.at.max(s);
                        ShellCut { at: from - s, width: (c.at + c.width).min(e) - from, ..*c }
                    })
                    .collect();
                if cuts.is_empty() {
                    merge(g, wall_box(pa, pb, 0.0, top, thick));
                } else {
                    // A corridor meets this edge: cut its aperture(s) with the SAME pier/header builder
                    // interior doors use. Synthetic Door openings, square (unmitred) edge ends -- the box
                    // corners were never mitred, so the ends stay the plain perpendicular offsets.
                    let openings: Vec<Opening> = cuts
                        .iter()
                        .map(|c| Opening {
                            kind: OpeningKind::Door,
                            at: c.at,
                            width: c.width,
                            // From the cut's own foot (ship homes increment 7): a corridor arriving at
                            // an upper storey opens the shell there, not from the floor.
                            sill: c.base,
                            height: c.height.min(top),
                            // Never animated -- the aperture is just a hole the corridor tube meets; door
                            // PANELS come from real wall openings, not shell cuts.
                            style: "fixed".to_string(),
                            open_dist: 0.0,
                            locked: false,
                            auto_open: false,
                            control_panel: false,
                            locks: Vec::new(),
                        })
                        .collect();
                    let plen = (pb - pa).length().max(1e-6);
                    let (dx, dz) = ((pb.x - pa.x) / plen, (pb.z - pa.z) / plen);
                    let (px, pz) = (-dz, dx);
                    let half = thick * 0.5;
                    let al = (pa.x + px * half, pa.z + pz * half);
                    let ar = (pa.x - px * half, pa.z - pz * half);
                    let bl = (pb.x + px * half, pb.z + pz * half);
                    let br = (pb.x - px * half, pb.z - pz * half);
                    merge(g, wall_with_openings(pa, pb, 0.0, top, thick, 0.0, &openings, al, ar, bl, br));
                }
            }
        }
        // Each interior wall's footprint, its ends mitred, clipped or squared (`wall_feet`, shared
        // with the trim, room_trim.rs, so a skirting runs exactly along the face drawn here). A
        // GUARD (a wall drawn as a balustrade, `InteriorWall::guard`) is mitred and columned with
        // nothing, its ends being posts.
        let guards: Vec<Option<&'static crate::structure::GuardSpec>> = self.walls.iter().map(|wl| wl.guard()).collect();
        let feet = self.wall_feet();
        let builds = self.greenhouse_builds();
        for (i, wseg) in self.walls.iter().enumerate() {
            let f = &feet[i];
            let part = if wseg.part == ShellPart::Fence { ShellPart::Screen } else { wseg.part };
            if let Some(b) = wseg.greenhouse().and_then(|id| builds.of(id)) {
                // A GREENHOUSE'S WALL: panes between posts and bars, on a low solid wall.
                let gaps: Vec<crate::greenhouse::Gap> = wseg
                    .openings
                    .iter()
                    .map(|o| crate::greenhouse::Gap { at: o.at - f.clip_a, width: o.width, sill: o.sill, head: o.sill + o.height, slides: o.kind == OpeningKind::Door && o.style == "slide" })
                    .collect();
                let (frame, low, panes) = crate::greenhouse::wall(b, f.ca, f.cb, wseg.base, wseg.top(), wseg.resolved_thickness(), &gaps);
                merge(groups.entry((b.frame, ShellPart::Trim)).or_default(), frame);
                merge(groups.entry((b.low_wall.0, ShellPart::Walls)).or_default(), low);
                merge(groups.entry((wseg.exposed_material(), part)).or_default(), panes);
                continue;
            }
            if let Some(spec) = guards[i] {
                // A GUARD: posts, balusters and a top rail from the wall's base to its top, with a
                // gap at each opening (a gate in it), in the wall's own colour group, one merged mesh.
                let g = groups.entry((wseg.exposed_material(), part)).or_default();
                merge(g, guard_with_openings(spec, f.ca, f.cb, wseg.base, wseg.top(), f.clip_a, &wseg.openings));
                continue;
            }
            let a = Vec3::new(f.ca.0, 0.0, f.ca.1);
            let b = Vec3::new(f.cb.0, 0.0, f.cb.1);
            let half = wseg.resolved_thickness() * 0.5;
            // Group by the EXPOSED material (the top surface layer if any) so a layered wall renders
            // as its coating -- the "rhino-lining" you see. (v0.585)
            let g = groups.entry((wseg.exposed_material(), part)).or_default();
            merge(g, wall_with_openings(a, b, wseg.base, wseg.height.max(0.1), half * 2.0, f.clip_a, &wseg.openings, f.al, f.ar, f.bl, f.br));
        }
        // Corner columns at the 3+-wall joins (`corner_columns`), each in its meeting walls' most
        // opaque material.
        for c in self.corner_columns() {
            let g = groups.entry((c.material, ShellPart::Fixed)).or_default();
            merge(g, corner_column(c.cx, c.cz, c.radius, c.bottom, c.top - c.bottom, CORNER_COLUMN_SEGMENTS));
        }
        // The greenhouses' roofs: their metal here, their panes with the glass slabs (`meshes_around`).
        for (metal, frame) in self.greenhouse_roofs(&builds).0 {
            merge(groups.entry((metal, ShellPart::Trim)).or_default(), frame);
        }
        groups
    }

    /// How this body's greenhouses are built: the file read afresh when it has any, else nothing.
    pub(crate) fn greenhouse_builds(&self) -> crate::greenhouse::Builds {
        if self.floors.iter().any(|s| s.greenhouse.is_some()) || self.walls.iter().any(|w| w.greenhouse().is_some()) {
            crate::greenhouse::Builds::load(&humanity_core::storage::data_dir())
        } else {
            Default::default()
        }
    }

    /// The build of the greenhouse whose edge `m` is on, a spot of a wall that stands on `base`: what a door there leads into. A
    /// wall that stands out on its floor, as the lift's shaft does, is no edge of it.
    pub(crate) fn greenhouse_beside(&self, m: glam::Vec2, base: f32) -> Option<&str> {
        const BESIDE_M: f32 = 0.3;
        let near = |s: &FloorSlab| {
            let (x0, z0, x1, z1) = s.rect();
            let inside_by = (m.x - x0).min(x1 - m.x).min(m.y - z0).min(z1 - m.y);
            inside_by.abs() < BESIDE_M
        };
        self.floors.iter().filter(|s| base < 0.5 && near(s)).find_map(|s| s.greenhouse.as_ref()).map(|g| g.build.as_str())
    }

    /// This body's greenhouses, slab by slab, whose build `builds` has.
    pub(crate) fn greenhouses<'a>(&self, builds: &'a crate::greenhouse::Builds) -> Vec<crate::greenhouse::House<'a>> {
        self.floors
            .iter()
            .filter(|s| s.passes_light())
            .filter_map(|s| {
                let g = s.greenhouse.as_ref()?;
                Some(crate::greenhouse::House { build: builds.of(&g.build)?, rect: s.rect(), eaves: s.top, ridge: g.ridge })
            })
            .collect()
    }

    /// The greenhouses' roofs over this body's walls (`greenhouse::roofs`): the metal, and the panes.
    #[allow(clippy::type_complexity)]
    fn greenhouse_roofs(&self, builds: &crate::greenhouse::Builds) -> (Vec<(u32, (Vec<Vertex>, Vec<u32>))>, Vec<(u32, (Vec<Vertex>, Vec<u32>))>) {
        let houses = self.greenhouses(builds);
        if houses.is_empty() {
            return Default::default();
        }
        let walls: Vec<crate::greenhouse::WallLine> = self.walls.iter().map(|w| (w.a, w.b, w.top())).collect();
        let lamps: Vec<Vec3> = self.lights.iter().map(|l| Vec3::new(l.pos.0, l.pos.1, l.pos.2)).collect();
        crate::greenhouse::roofs(&houses, &walls, &lamps)
    }

    /// `generate_meshes_with_shell_cuts` with the trim baked at `trim` detail (room_trim.rs), or
    /// left out (None: a neighbour's shell, whose trim `bake_shell` bakes from the whole body). `open`
    /// and `finishing` are `generate_meshes_open`'s.
    fn meshes_with_cuts(
        &self,
        shell_cuts: &[ShellCut],
        open: &[(f32, f32, f32, f32)],
        trim: Option<crate::room_trim::TrimDetail>,
        finishing: Option<(&crate::home_variety::Finishing, &[crate::home_fence::Stretch])>,
    ) -> HomesteadMeshes {
        let mut trims = trim.map_or_else(Vec::new, |detail| crate::room_trim::bake_trim(self, shell_cuts, detail));
        let walled = finishing.map_or(&[][..], |f| f.1);
        let finish = finishing.and_then(|(f, _)| Some((f, f.of_design(self)?)));
        let roofs: Vec<&FloorSlab> = self.floors.iter().filter(|s| s.roof_eaves.is_some()).collect();
        // One group a material, whatever part each piece is, but for the parts the body finishes itself.
        let mut by_mat: std::collections::BTreeMap<u32, (Vec<Vertex>, Vec<u32>)> = std::collections::BTreeMap::new();
        let thick = finish.as_ref().is_some_and(|(f, finish)| f.fence(finish).is_some());
        for ((material, part), g) in self.wall_groups(shell_cuts) {
            // A hedge or a wall stands there instead (`Finishing::own_outside`).
            if part == ShellPart::Fence && thick {
                continue;
            }
            let Some(look) = finish.as_ref().and_then(|(f, finish)| Some(f.look(finish.surface(part)?).as_group())) else {
                merge(by_mat.entry(material).or_default(), g);
                continue;
            };
            let (mut worn, kept) = if part == ShellPart::Walls { crate::home_exterior::outside_faces(&g, &roofs) } else { (g, Default::default()) };
            crate::home_exterior::in_metres(&mut worn.0);
            trims.push(crate::fibonacci::TrimGroup { verts: worn.0, indices: worn.1, look });
            if !kept.1.is_empty() {
                merge(by_mat.entry(material).or_default(), kept);
            }
        }
        if let Some((f, _)) = &finish {
            trims.extend(f.own_outside(self, shell_cuts, walled));
        }
        let fences = finish.as_ref().map_or_else(Vec::new, |(f, finish)| f.fence_runs(finish, self, shell_cuts, walled));
        HomesteadMeshes { fences, ..self.meshes_around(by_mat, open, trims) }
    }

    /// The home's meshes round its walls, `by_mat` (a group a material), and its `trim`: its floors,
    /// slabs, roof, placed pieces, roads and rails.
    fn meshes_around(
        &self,
        by_mat: std::collections::BTreeMap<u32, (Vec<Vertex>, Vec<u32>)>,
        open: &[(f32, f32, f32, f32)],
        trim: Vec<crate::fibonacci::TrimGroup>,
    ) -> HomesteadMeshes {
        let w = self.width.max(1.0);
        let d = self.depth.max(1.0);
        let h = self.height.max(1.0);
        let col = Self::material_color(self.shell_material);

        // Floor + ceiling: one quad each, spanning the box footprint (the floor in the pieces its
        // openings leave).
        let mut floor: (Vec<Vertex>, Vec<u32>) = (Vec::new(), Vec::new());
        for (x0, z0, x1, z1) in rect_without((0.0, 0.0, w, d), open) {
            merge(&mut floor, floor_quad(Vec3::new(x0, 0.0, z0), Vec3::new(x1 - x0, 0.0, z1 - z0)));
        }
        // FLOOR SLABS (ship homes increment 7, plan section 3 "Geometry"): each a box, so it is
        // walked on from above and seen from below. The opaque pipeline culls back faces and the
        // floor quad faces up only, so every face of a slab is drawn facing out: its top in the
        // floor's own material (joined to the floor's entry: an upper storey's floor looks like the
        // ground's), its underside and edges in the opaque ceiling's concrete (the structural slab
        // the room below and a stairwell see), and a glass slab all six faces in the glass roof's
        // look. All of it goes in the FLOORS, never the ceilings: the roof toggle (`show_roof`,
        // off by default) hides the ceilings, and a floor must not vanish with the roof. With no
        // slab nothing is added: the floors are the one quad they always were.
        let mut slab_core: (Vec<Vertex>, Vec<u32>) = (Vec::new(), Vec::new());
        let mut slab_glass: (Vec<Vertex>, Vec<u32>) = (Vec::new(), Vec::new());
        let builds = self.greenhouse_builds();
        for s in &self.floors {
            let (x0, z0, x1, z1) = s.rect();
            if x1 - x0 < 1e-3 || z1 - z0 < 1e-3 {
                continue;
            }
            // A greenhouse's roof is drawn pitched, not as the flat slab that lids its room.
            if s.passes_light() && s.greenhouse.as_ref().is_some_and(|g| builds.of(&g.build).is_some()) {
                continue;
            }
            // A house's own ceiling is drawn stopping inside the walls it lies on.
            let i = if s.roof_eaves.is_some() { ROOF_SLAB_INSET_M } else { 0.0 };
            // Half of a wider roof ends in no wall at its high side: the other half goes on from there.
            let at_line = |low: bool| s.climbs.is_some_and(|up| (up < 0.0) == low);
            let (low, high) = (if at_line(true) { 0.0 } else { i }, if at_line(false) { 0.0 } else { i });
            let (top, rest) = slab_faces(x0 + low, z0 + i, x1 - high, z1 - i, s.underside(), s.top + SLAB_DRAW_LIFT_M);
            if s.passes_light() {
                merge(&mut slab_glass, top);
                merge(&mut slab_glass, rest);
            } else {
                merge(&mut floor, top);
                merge(&mut slab_core, rest);
            }
        }
        let mut floors = vec![(floor.0, floor.1, col, self.shell_material)];
        if !slab_core.0.is_empty() {
            floors.push((slab_core.0, slab_core.1, OPAQUE_CEILING_RGBA, OPAQUE_CEILING_TYPE));
        }
        if !slab_glass.0.is_empty() {
            let g = GLASS_ROOF_RGBA;
            floors.push((slab_glass.0, slab_glass.1, [g[0], g[1], g[2], glass_slab_face_alpha()], GLASS_ROOF_TYPE));
        }
        // The greenhouses' roof panes, each house's in its build's own glass.
        let mut panes = std::collections::BTreeMap::new();
        for (glass, m) in self.greenhouse_roofs(&builds).1 {
            merge(panes.entry(glass).or_default(), m);
        }
        floors.extend(panes.into_iter().map(|(glass, (v, i))| (v, i, Self::material_color(glass), GLASS_ROOF_TYPE)));
        // The roof, unless the body stands open under its ship's roof (`open_roof`).
        let ceilings = if self.open_roof { (Vec::new(), Vec::new()) } else { floor_quad(Vec3::new(0.0, h, 0.0), Vec3::new(w, 0.0, d)) };
        // A glass roof's glazing bars (2026-11-14), hung under it and drawn with it.
        let roof_frame = match (self.roof_is_glass() && !self.open_roof, glass_roof_glazing()) {
            (true, Some(g)) => glass_roof_frame(w, d, h, &g),
            _ => (Vec::new(), Vec::new()),
        };

        // Each material group as (verts, indices, color), in the ids' order (a stable one, so
        // render-slot reuse does not shuffle frame to frame).
        let mut material_walls: Vec<(Vec<Vertex>, Vec<u32>, [f32; 4])> = by_mat
            .into_iter()
            .map(|(mid, (v, i))| (v, i, Self::material_color(mid)))
            .collect();

        // PLACED STRUCTURES (v0.583): stairs/ramps/ladders/elevators/teleporters/platforms/roads
        // render through the SAME material_walls path -- one buffer per distinct piece colour (keyed
        // by an rgb quantization so a dozen identical stairs share a draw). Geometry comes from the
        // type's parametric `shape`; Wall-kind entries are drawn by the wall tool, never placed.
        use crate::structure::{structure_mesh, structure_type, StructureKind};
        let mut by_color: std::collections::HashMap<[i32; 3], (Vec<Vertex>, Vec<u32>, [f32; 3])> =
            std::collections::HashMap::new();
        for ps in &self.structures {
            let Some(ty) = structure_type(&ps.type_id) else { continue };
            if ty.kind == StructureKind::Wall {
                continue;
            }
            let pos = Vec3::new(ps.pos.0, ps.pos.1, ps.pos.2);
            let (mut verts, indices) = structure_mesh(ty, pos, ps.rot_deg.to_radians());
            let key = [(ty.color.0 * 64.0) as i32, (ty.color.1 * 64.0) as i32, (ty.color.2 * 64.0) as i32];
            let g = by_color
                .entry(key)
                .or_insert_with(|| (Vec::new(), Vec::new(), [ty.color.0, ty.color.1, ty.color.2]));
            let base = g.0.len() as u32;
            g.0.append(&mut verts);
            g.1.extend(indices.into_iter().map(|i| i + base));
            // A stair's handrails (ship homes increment 7, `structure::stair_handrails`), in the
            // `handrail` row's colour: a group of their own, every stair's rails in one draw.
            if let Some((mut rv, ri, rc)) = crate::structure::stair_handrails(ty, pos, ps.rot_deg.to_radians()) {
                let key = [(rc.0 * 64.0) as i32, (rc.1 * 64.0) as i32, (rc.2 * 64.0) as i32];
                let g = by_color.entry(key).or_insert_with(|| (Vec::new(), Vec::new(), [rc.0, rc.1, rc.2]));
                let base = g.0.len() as u32;
                g.0.append(&mut rv);
                g.1.extend(ri.into_iter().map(|i| i + base));
            }
        }
        let mut scolor: Vec<_> = by_color.into_iter().collect();
        scolor.sort_by_key(|(k, _)| *k);
        for (_, (v, i, c)) in scolor {
            material_walls.push((v, i, [c[0], c[1], c[2], 1.0]));
        }

        // ROAD GRAPH (v0.586; CURVED v0.591): each edge is a smooth ribbon following its Catmull-Rom
        // centerline (a chain of wall_box sub-segments), sitting on the floor, coloured by its road
        // class's TOP layer (the wearing course). Bends through degree-2 nodes, straight at junctions.
        // Grouped by colour like the structures so identical road classes share a draw.
        use crate::structure::road_type;
        let mut rcolor: std::collections::HashMap<[i32; 3], (Vec<Vertex>, Vec<u32>, [f32; 3])> =
            std::collections::HashMap::new();
        for e in &self.road_edges {
            let center = self.road_edge_centerline(e);
            if center.len() < 2 {
                continue; // a node is missing
            }
            // Colour + slab thickness from the road class's stack (top layer = wearing course).
            let (col, slab) = match road_type(&e.class) {
                Some(rt) => {
                    let top = rt.layers.first().map(|l| l.material).unwrap_or(2);
                    let total: f32 = rt.layers.iter().map(|l| l.thickness_m.max(0.0)).sum();
                    (Self::material_color(top), total.clamp(0.04, 0.2))
                }
                None => ([0.25, 0.25, 0.27, 1.0], 0.1),
            };
            let key = [(col[0] * 64.0) as i32, (col[1] * 64.0) as i32, (col[2] * 64.0) as i32];
            let g = rcolor
                .entry(key)
                .or_insert_with(|| (Vec::new(), Vec::new(), [col[0], col[1], col[2]]));
            // One ribbon box per centerline sub-segment -- approximates the curve.
            for w in center.windows(2) {
                let (a, b) = (w[0], w[1]);
                if (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4 {
                    continue;
                }
                let (mut rv, ri) = wall_box(
                    Vec3::new(a.0, 0.0, a.1),
                    Vec3::new(b.0, 0.0, b.1),
                    0.0,
                    slab,
                    e.width.max(0.2),
                );
                let base = g.0.len() as u32;
                g.0.append(&mut rv);
                g.1.extend(ri.into_iter().map(|i| i + base));
            }
        }
        let mut rlist: Vec<_> = rcolor.into_iter().collect();
        rlist.sort_by_key(|(k, _)| *k);
        for (_, (v, i, c)) in rlist {
            material_walls.push((v, i, [c[0], c[1], c[2], 1.0]));
        }

        // RAIL LINES (v0.592): a track between PAIRED train platforms -- two parallel rails + cross
        // ties (reusing wall_box), on the floor, deduped by sorted index so a mutual pair draws once.
        // Stage 1: the track runs between platform centres (a clear "rail-connected" indicator);
        // platform-beside-track placement is a cosmetic refinement.
        use crate::structure::{structure_type as rail_stype, StructureKind as RailKind};
        let mut seen_rails: std::collections::HashSet<(usize, usize)> = std::collections::HashSet::new();
        let mut rail_geo: (Vec<Vertex>, Vec<u32>) = (Vec::new(), Vec::new());
        let mut tie_geo: (Vec<Vertex>, Vec<u32>) = (Vec::new(), Vec::new());
        const GAUGE: f32 = 1.435; // standard gauge (m)
        for (i, ps) in self.structures.iter().enumerate() {
            let Some(ty) = rail_stype(&ps.type_id) else { continue };
            if ty.kind != RailKind::Train {
                continue;
            }
            let Some(j) = self.pair_index(i) else { continue };
            if j == i {
                continue;
            }
            if !seen_rails.insert((i.min(j), i.max(j))) {
                continue; // already drawn (mutual pair)
            }
            let pj = &self.structures[j];
            match rail_stype(&pj.type_id) {
                Some(t) if t.kind == RailKind::Train => {}
                _ => continue, // partner must be a platform
            }
            let (a, b) = ((ps.pos.0, ps.pos.2), (pj.pos.0, pj.pos.2));
            let len = (crate::det_math::powi(b.0 - a.0, 2) + crate::det_math::powi(b.1 - a.1, 2)).sqrt();
            if len < 0.5 {
                continue;
            }
            let d = ((b.0 - a.0) / len, (b.1 - a.1) / len);
            let perp = (-d.1, d.0);
            let y = ps.pos.1.min(pj.pos.1); // rails at the lower (base) level
            // Two rails, offset +/- half-gauge from the centreline.
            for s in [1.0f32, -1.0] {
                let off = (perp.0 * GAUGE * 0.5 * s, perp.1 * GAUGE * 0.5 * s);
                let ra = Vec3::new(a.0 + off.0, 0.0, a.1 + off.1);
                let rb = Vec3::new(b.0 + off.0, 0.0, b.1 + off.1);
                let (mut v, idx) = wall_box(ra, rb, y, 0.12, 0.08);
                let base = rail_geo.0.len() as u32;
                rail_geo.0.append(&mut v);
                rail_geo.1.extend(idx.into_iter().map(|k| k + base));
            }
            // Cross ties every ~0.6 m.
            let n = (len / 0.6).floor().max(1.0) as usize;
            for k in 0..=n {
                let t = k as f32 / n as f32;
                let (cx, cz) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                let ta = Vec3::new(cx - perp.0 * GAUGE * 0.62, 0.0, cz - perp.1 * GAUGE * 0.62);
                let tb = Vec3::new(cx + perp.0 * GAUGE * 0.62, 0.0, cz + perp.1 * GAUGE * 0.62);
                let (mut v, idx) = wall_box(ta, tb, y, 0.06, 0.2);
                let base = tie_geo.0.len() as u32;
                tie_geo.0.append(&mut v);
                tie_geo.1.extend(idx.into_iter().map(|k| k + base));
            }
        }
        if !rail_geo.0.is_empty() {
            material_walls.push((rail_geo.0, rail_geo.1, Self::material_color(1))); // steel rails
        }
        if !tie_geo.0.is_empty() {
            material_walls.push((tie_geo.0, tie_geo.1, Self::material_color(3))); // oak ties
        }

        // The rims of the round pools, concrete as the town square's.
        let rims = self.water.rims();
        if !rims.1.is_empty() {
            material_walls.push((rims.0, rims.1, Self::material_color(2)));
        }

        // ZONE INTERIOR POPULATION (v0.638, superstructure M2c -- the operator's "so the mothership
        // looks filled out"): every zone type but residential gets a generic box filler from
        // `zone_filler.ron`, tinted by the zone type's own colour so each district reads as visually
        // distinct, merged into `material_walls` (grouped by colour) so this scales the SAME way
        // roads/rails/structures already do: one big CPU-merged vertex/index buffer per distinct
        // colour, one draw call per group, however many instances tile in -- not one mesh per
        // instance. A RESIDENTIAL zone draws nothing: the homes of a residential area are the ship's
        // plots, each drawn as its holder's home or a neighbour's (increment 2 of
        // docs/design/ship-homes-and-logistics.md, crates/humanity-ship/src/neighbours.rs), which replaced the v0.638
        // tiling of clones of the player's own home. See generate_zone_filler for the grouping.
        let mut zcolor: std::collections::HashMap<[i32; 3], (Vec<Vertex>, Vec<u32>, [f32; 3])> =
            std::collections::HashMap::new();
        for z in &self.zones {
            self.generate_zone_filler(z, &mut zcolor);
        }
        let mut zlist: Vec<_> = zcolor.into_iter().collect();
        zlist.sort_by_key(|(k, _)| *k);
        for (_, (v, i, c)) in zlist {
            material_walls.push((v, i, [c[0], c[1], c[2], 1.0]));
        }

        HomesteadMeshes {
            floors,
            walls: (Vec::new(), Vec::new()),
            material_walls,
            // The skirting and crown swept along every room's walls (docs/design/room-finishes.md).
            trim,
            windows: (Vec::new(), Vec::new()),
            mirrors: (Vec::new(), Vec::new()),
            ceilings,
            ceilings_opaque: (Vec::new(), Vec::new()),
            roof_frame,
            room_info: self.detect_rooms(),
            fences: Vec::new(),
        }
    }

    /// Populate ONE zone's interior into `out` (keyed + merged by quantized rgb, same pattern as the
    /// structures/roads groupings above): the generic box filler for every type but residential,
    /// which draws nothing (its homes are the ship's plots). Called once per zone from
    /// `generate_meshes`. (v0.638; residential since increment 2)
    fn generate_zone_filler(
        &self,
        z: &Zone,
        out: &mut std::collections::HashMap<[i32; 3], (Vec<Vertex>, Vec<u32>, [f32; 3])>,
    ) {
        let (zw, _zh, zd) = z.size;
        if zw < 1.0 || zd < 1.0 || z.type_id == "residential" {
            return; // degenerate zone, nothing fits; or homes, which are plots
        }
        // In a body a narrow unit backs onto the wall away from the body's middle.
        box_filler_into(z, Some((0.0, 0.0, self.width, self.depth)), out);
    }

    /// The mothership's DISTRICTS, drawn at ship level (increment 1a of
    /// docs/design/ship-homes-and-logistics.md moved them out of the home body): each
    /// non-residential district's zone_filler.ron contents, grouped by colour exactly as a
    /// body's room fillers are. RESIDENTIAL DISTRICTS DRAW NOTHING: their homes are the ship's
    /// plots, each drawn as its holder's home or a neighbour's (increment 2,
    /// crates/humanity-ship/src/neighbours.rs; the v0.638 clone tiling it replaced put copies on top of the
    /// Commons).
    pub fn district_fillers(districts: &[Zone]) -> Vec<(Vec<Vertex>, Vec<u32>, [f32; 4])> {
        let mut groups: std::collections::HashMap<[i32; 3], (Vec<Vertex>, Vec<u32>, [f32; 3])> =
            std::collections::HashMap::new();
        for z in districts {
            if z.type_id == "residential" || z.size.0 < 1.0 || z.size.2 < 1.0 {
                continue;
            }
            box_filler_into(z, None, &mut groups);
        }
        let mut list: Vec<_> = groups.into_iter().collect();
        list.sort_by_key(|(k, _)| *k);
        list.into_iter().map(|(_, (v, i, c))| (v, i, [c[0], c[1], c[2], 1.0])).collect()
    }
}

/// One non-residential zone's generic filler (`zone_filler.ron`), tinted by its zone type's
/// colour, merged into `out` by quantized colour. Shared by a body's room zones and the ship's
/// districts, so a district looks the same at ship level as it did inside the home body.
fn box_filler_into(
    z: &Zone,
    within: Option<(f32, f32, f32, f32)>,
    out: &mut std::collections::HashMap<[i32; 3], (Vec<Vertex>, Vec<u32>, [f32; 3])>,
) {
    {
        let (ox, oy, oz) = z.origin;
        let (zw, zh, zd) = z.size;
        let Some(filler) = crate::structure::zone_filler(&z.type_id) else {
            return; // no filler authored for this type yet -- an empty interior, not a guessed default
        };
        let tint = crate::structure::zone_type(&z.type_id).map(|t| t.color).unwrap_or((0.6, 0.6, 0.6));
        let (fw, fd) = filler.footprint_in(zw, zd);
        let cells = filler.cells_within(ox, oz, zw, zd, within);
        if cells.is_empty() {
            return; // the zone is too small to fit even one instance with its inset + spacing
        }
        let h = filler.built_height(zh);
        let key = [(tint.0 * 64.0) as i32, (tint.1 * 64.0) as i32, (tint.2 * 64.0) as i32];
        let g = out.entry(key).or_insert_with(|| (Vec::new(), Vec::new(), [tint.0, tint.1, tint.2]));
        let mut push = |b: (Vec<Vertex>, Vec<u32>)| {
            let base = g.0.len() as u32;
            g.0.extend(b.0);
            g.1.extend(b.1.into_iter().map(|k| k + base));
        };
        for (cx, cz) in cells {
            // Each kind's own shape (2026-09-29, `structure::filler_parts`): open racks
            // (their goods come from engine::stock_piles), market stalls, parking spots for craft,
            // machine arrays.
            let parts = crate::structure::filler_parts(&filler.mesh_kind, cx, cz, fw, fd, h);
            for (i, &[x, z, w, d, y, ph]) in parts.iter().enumerate() {
                push(footprint_box(x, z, w, d, oy + y, ph));
                if needs_underside(&parts, i) {
                    push(underside(x, z, w, d, oy + y));
                }
            }
        }
    }
}

/// A window pane's colour and how much of the view it stops (alpha), linear: the home's own windows
/// (engine/home_meshes.rs).
pub const WINDOW_RGBA: [f32; 4] = [0.50, 0.74, 0.92, 0.1];

/// A neighbour's shell as `HomeStructure::bake_shell` bakes it, in the body's own metres (min corner
/// at the origin).
pub struct ShellBake {
    /// The opaque groups, each a part of the home in its design's colour: the walls and placed
    /// structures, the floor and the solid slabs, an opaque roof, the outside doors' and windows'
    /// frames. A house's roof covering is not one of them: its shape is the plot's own
    /// (`HomeStructure::bake_roof`, home_exterior.rs).
    pub opaque: Vec<ShellGroup>,
    /// Every glass slab's faces, each drawn in the glass roof's look at `glass_slab_face_alpha`
    /// (empty unless the glass is kept).
    pub glass_slabs: (Vec<Vertex>, Vec<u32>),
    /// The see-through walls and the greenhouses' roof panes, (vertices, indices, rgba), one a colour
    /// (empty unless the glass is kept): a glass house without its walls is a lid in the air.
    pub glass_walls: Vec<(Vec<Vertex>, Vec<u32>, [f32; 4])>,
    /// A glass roof, for the transparent ceiling pass a zone's glass roof is drawn in (empty unless
    /// the glass is kept and the roof is glass; an opaque roof is one of `opaque`).
    pub glass_roof: (Vec<Vertex>, Vec<u32>),
    /// The glazing bars that glass roof is carried on (`glass_roof_frame`, BUG-310), drawn with the
    /// home's own bars (`HomesteadMeshes::roof_frame`); empty with no glass roof kept.
    pub glass_roof_frame: (Vec<Vertex>, Vec<u32>),
    /// Its trim at low detail (room_trim.rs `TrimDetail::Coarse`), one group per trim look.
    pub trim: Vec<crate::fibonacci::TrimGroup>,
}

impl HomeStructure {
    /// Bake this home's SHELL into local-space (min corner at the origin) per-colour groups: its
    /// outer box and interior walls, its placed structures, its floors, its ceiling and its trim,
    /// with `cuts` opened through the perimeter (a neighbour's door, increment 2). What a
    /// NEIGHBOUR's home is drawn as (crates/humanity-ship/src/neighbours.rs): its shell alone, so the home's zones,
    /// lights, road and rail graphs and spawn are left out, and so are its machines, which are not
    /// part of the body at all. This is the ALL-OPAQUE bake, the neighbours' drawing before
    /// 2026-11-14 and now its red twin (showcase `neighbour_glass` "0"): its glass roof and glass
    /// slabs drawn solid, its glass walls, windows and mirrors left out. What a neighbour is drawn
    /// as today is `bake_shell` with its glass kept.
    ///
    /// It replaces the v0.638 home-clone tiling (`tile_home_clones`, which stamped the player's own
    /// home into every slot of a residential district and laid walkway connectors between the
    /// slots), and keeps that bake's BUG-045 fix: floors, the ceiling and the trim are part of the
    /// shell, not only the walls (operator, 2026-07-01: "floors for the mirrored homes aren't
    /// rendering").
    pub fn bake_shell_groups(&self, cuts: &[ShellCut]) -> Vec<(Vec<Vertex>, Vec<u32>, [f32; 3])> {
        self.bake_shell(cuts, false).opaque.into_iter().map(|g| (g.vertices, g.indices, g.colour)).collect()
    }

    /// The neighbour's shell (`bake_shell_groups`), with `keep_glass` its glass roof and glass slabs
    /// kept as glass (`ShellBake`), so the frame draws them where it draws the player's own: the
    /// roof in the transparent ceiling pass, the slabs with the glass floors.
    ///
    /// WHY THE GLASS IS KEPT (2026-11-14). The all-opaque bake drew a glass roof as the concrete
    /// ceiling on the reasoning that nothing sees it from outside, an up-facing quad at the top of
    /// the body. Since the near sun view (2026-11-10) draws the homes near you into the sun's shadow
    /// map, that quad shaded everything under it: every neighbour's yard and upper rooms sat in
    /// shade at noon while your own yard, under the same glass, was lit (80 of 255 against 199 at
    /// the r1 yard). Kept as glass, a neighbour's roof dims the sun exactly as yours does (the
    /// partial casters, renderer/shadow_transmit.rs), and its walls, slabs and trim still cast, so a
    /// house's own shadow across its yard at a low sun stays.
    pub fn bake_shell(&self, cuts: &[ShellCut], keep_glass: bool) -> ShellBake {
        let stub = HomeStructure {
            width: self.width,
            depth: self.depth,
            height: self.height,
            shell_material: self.shell_material,
            roof_material: self.shell_material, open_roof: self.open_roof, finishes: Default::default(),
            walls: self.walls.clone(),
            // The slabs are shell too (a neighbour's upper floor is seen through its door). The
            // all-opaque bake draws a glass slab solid; `keep_glass` keeps it glass.
            floors: if keep_glass { self.floors.clone() } else { self.floors.iter().map(|s| FloorSlab { material: SlabMaterial::Solid, ..s.clone() }).collect() },
            shell_thickness: self.shell_thickness,
            open_shell: self.open_shell.clone(),
            lights: Vec::new(),
            spawn: None,
            structures: self.structures.clone(),
            road_nodes: Vec::new(),
            road_edges: Vec::new(),
            zones: Vec::new(),
            rail_nodes: Vec::new(),
            rail_edges: Vec::new(), shell_finish: Default::default(), water: Default::default(),
        };
        // The parts a plot finishes its own way are kept apart, a group a part and material; the rest
        // go with the floors and the placed pieces, a group a material.
        let opaque = |vertices, indices, c: [f32; 4], part| ShellGroup { part, vertices, indices, colour: [c[0], c[1], c[2]], floor: None };
        let mut fixed = std::collections::BTreeMap::new();
        let mut groups: Vec<ShellGroup> = Vec::new();
        let mut glass_walls: Vec<(Vec<Vertex>, Vec<u32>, [f32; 4])> = Vec::new();
        let mut see_through = |v: Vec<Vertex>, i: Vec<u32>, c: [f32; 4]| match glass_walls.iter_mut().find(|g| g.2 == c) {
            _ if !keep_glass => {}
            Some(g) => {
                let mut both = (std::mem::take(&mut g.0), std::mem::take(&mut g.1));
                merge(&mut both, (v, i));
                (g.0, g.1) = both;
            }
            None => glass_walls.push((v, i, c)),
        };
        for ((material, part), (mut v, i)) in stub.wall_groups(cuts) {
            let c = Self::material_color(material);
            if part.is_fixed() {
                fixed.insert(material, (v, i));
            } else if c[3] >= 0.999 {
                crate::home_exterior::in_metres(&mut v);
                groups.push(opaque(v, i, c, part));
            } else {
                see_through(v, i, c);
            }
        }
        let meshes = stub.meshes_around(fixed, &[], Vec::new());
        for (v, i, c) in meshes.material_walls {
            if c[3] >= 0.999 {
                groups.push(opaque(v, i, c, ShellPart::Fixed));
            } else {
                see_through(v, i, c);
            }
        }
        groups.extend(self.outside_frames());
        // Floors: per room (vertices, indices, rgba, material_type). The alpha is dropped; the type is kept beside
        // the group (`ShellGroup::floor`), for who draws a home near enough to see a pattern.
        // A glass slab's faces (the glass roof's type, alpha under 1: `generate_meshes`) are kept
        // apart when the glass is kept; any other see-through floor is left out, as before.
        let mut glass_slabs: (Vec<Vertex>, Vec<u32>) = (Vec::new(), Vec::new());
        for (v, i, c, material_type) in meshes.floors {
            if c[3] >= 0.999 {
                groups.push(ShellGroup { floor: Some(material_type), ..opaque(v, i, c, ShellPart::Fixed) });
            } else if keep_glass && material_type == GLASS_ROOF_TYPE {
                if c[..3] == GLASS_ROOF_RGBA[..3] && c[3] == glass_slab_face_alpha() {
                    merge(&mut glass_slabs, (v, i));
                } else {
                    see_through(v, i, c);
                }
            }
        }
        // The ceiling: a glass roof kept as glass, else the OPAQUE roof colour (src/lib.rs's
        // non-glass ceiling material).
        let mut glass_roof: (Vec<Vertex>, Vec<u32>) = (Vec::new(), Vec::new());
        let mut bars: (Vec<Vertex>, Vec<u32>) = (Vec::new(), Vec::new());
        if !meshes.ceilings.0.is_empty() {
            if keep_glass && self.roof_is_glass() {
                glass_roof = meshes.ceilings;
                // Its glazing bars, as the home's own glass roof has them (BUG-310): without them a
                // neighbour's glass roof reads as no roof at all.
                if let Some(g) = glass_roof_glazing() {
                    bars = glass_roof_frame(self.width.max(1.0), self.depth.max(1.0), self.height.max(1.0), &g);
                }
            } else {
                groups.push(opaque(meshes.ceilings.0, meshes.ceilings.1, OPAQUE_CEILING_RGBA, ShellPart::Fixed));
            }
        }
        // The trim at low detail, from the whole body (its zones say what each room is for, which
        // the stub leaves out): a neighbour's rooms are seen from afar, through a door or a roof.
        let trim = crate::room_trim::bake_trim(self, cuts, crate::room_trim::TrimDetail::Coarse);
        ShellBake { opaque: groups, glass_walls, glass_slabs, glass_roof, glass_roof_frame: bars, trim }
    }

    /// A fresh road-node id (max existing + 1, or 1). (v0.586)
    pub fn unique_road_node_id(&self) -> u32 {
        self.road_nodes.iter().map(|n| n.id).max().unwrap_or(0) + 1
    }

    /// A road node's position by id (None if unknown). (v0.586)
    pub fn road_node_pos(&self, id: u32) -> Option<(f32, f32)> {
        self.road_nodes.iter().find(|n| n.id == id).map(|n| n.pos)
    }

    /// Remove a road node + every edge touching it (v0.586) -- keeps the graph consistent.
    pub fn remove_road_node(&mut self, id: u32) {
        self.road_nodes.retain(|n| n.id != id);
        self.road_edges.retain(|e| e.from != id && e.to != id);
    }

    // --- RAIL graph (v0.635, M2). Mirrors the road graph; straight edges (no spline). ---

    /// A fresh rail-node id (max existing + 1, or 1).
    pub fn unique_rail_node_id(&self) -> u32 {
        self.rail_nodes.iter().map(|n| n.id).max().unwrap_or(0) + 1
    }

    /// A rail node's position by id (None if unknown).
    pub fn rail_node_pos(&self, id: u32) -> Option<(f32, f32)> {
        self.rail_nodes.iter().find(|n| n.id == id).map(|n| n.pos)
    }

    /// Add a rail node at `pos`; returns its new id.
    pub fn add_rail_node(&mut self, pos: (f32, f32)) -> u32 {
        let id = self.unique_rail_node_id();
        self.rail_nodes.push(RailNode { id, pos });
        id
    }

    /// Remove a rail node + every edge touching it -- keeps the graph consistent.
    pub fn remove_rail_node(&mut self, id: u32) {
        self.rail_nodes.retain(|n| n.id != id);
        self.rail_edges.retain(|e| e.from != id && e.to != id);
    }

    /// Add a rail edge between two existing nodes. Refuses a self-loop, an unknown endpoint, or an exact
    /// duplicate (either direction). Returns true if added.
    pub fn add_rail_edge(&mut self, from: u32, to: u32) -> bool {
        if from == to
            || self.rail_node_pos(from).is_none()
            || self.rail_node_pos(to).is_none()
            || self.rail_edges.iter().any(|e| (e.from == from && e.to == to) || (e.from == to && e.to == from))
        {
            return false;
        }
        self.rail_edges.push(RailEdge { from, to });
        true
    }

    /// Remove the rail edge at `idx`. Returns true if removed.
    pub fn remove_rail_edge(&mut self, idx: usize) -> bool {
        if idx < self.rail_edges.len() {
            self.rail_edges.remove(idx);
            true
        } else {
            false
        }
    }

    /// The sampled CENTERLINE (x, z) of a road edge as a smooth CURVE (v0.591). A Catmull-Rom spline
    /// through the edge's two nodes, with the off-curve control points taken from each node's SINGLE
    /// other neighbour -- so a road bends smoothly through a degree-2 "through" node. At a junction
    /// (3+ edges), a dead-end (1 edge), or an isolated edge, the control point mirrors the segment, so
    /// Catmull-Rom degenerates to a STRAIGHT line -- junctions/ends stay sharp automatically. Returns
    /// >= 2 points (empty if a node is missing). generate_meshes ribbons consecutive points; the curve
    /// editor + tests read the same path.
    pub fn road_edge_centerline(&self, e: &RoadEdge) -> Vec<(f32, f32)> {
        let (a, b) = match (self.road_node_pos(e.from), self.road_node_pos(e.to)) {
            (Some(a), Some(b)) => (a, b),
            _ => return Vec::new(),
        };
        // The single OTHER neighbour of `node` (excluding `exclude`), or None if it isn't degree-2.
        let other = |node: u32, exclude: u32| -> Option<(f32, f32)> {
            let mut found = None;
            let mut count = 0usize;
            for ed in &self.road_edges {
                let n = if ed.from == node {
                    Some(ed.to)
                } else if ed.to == node {
                    Some(ed.from)
                } else {
                    None
                };
                if let Some(n) = n {
                    if n != exclude {
                        count += 1;
                        found = self.road_node_pos(n);
                    }
                }
            }
            if count == 1 {
                found
            } else {
                None
            }
        };
        // Control points: a through-node bends toward its other neighbour; else mirror -> straight.
        let p0 = other(e.from, e.to).unwrap_or((2.0 * a.0 - b.0, 2.0 * a.1 - b.1));
        let p3 = other(e.to, e.from).unwrap_or((2.0 * b.0 - a.0, 2.0 * b.1 - a.1));
        const N: usize = 8;
        let cr = |p0: f32, p1: f32, p2: f32, p3: f32, t: f32| -> f32 {
            let (t2, t3) = (t * t, t * t * t);
            0.5 * (2.0 * p1
                + (-p0 + p2) * t
                + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
        };
        (0..=N)
            .map(|k| {
                let t = k as f32 / N as f32;
                (cr(p0.0, a.0, b.0, p3.0, t), cr(p0.1, a.1, b.1, p3.1, t))
            })
            .collect()
    }

    /// Subdivide the box interior into the ROOMS the interior walls enclose (v0.535, the operator's
    /// "rooms emerge as the regions those interior walls enclose"). Rasterizes the floor plan into a
    /// coarse grid, blocks the cells an interior wall passes through, flood-fills the open cells, and
    /// returns one RoomInfo (AABB + centroid) per connected open region. An EMPTY box -> one "home"
    /// room (unchanged); each wall that fully partitions the space splits off another room. Robust to
    /// arbitrary, non-rectangular, L-shaped regions (grid flood-fill, not planar-graph faces).
    ///
    /// STOREY BY STOREY (ship homes increment 7, docs/design/ship-homes-increment-7-plan.md section
    /// 2, and docs/design/home-and-ship-structure.md section 2.4). Each storey (`storeys`) is
    /// flooded on its own:
    /// - Only the walls that DIVIDE it block (`wall_divides_storey`): the walls standing in it
    ///   (`wall_in_storey`: those whose base is on it, and the taller walls rising through it) that
    ///   rise at least `ROOM_DIVIDER_MIN_M` (2.0 m) through it. A 1.0 m guard round a stairwell is
    ///   one room on both sides, so it does not cut the upper hall into pieces.
    /// - The ground storey floods everywhere, exactly as before storeys. A piece of it is OUTSIDE, and
    ///   no room, when no zone names it and the edge it lies along is open with nothing on the line
    ///   (`OpenSpan::height` 0): the ground beside the refuge that stands out from the home pod
    ///   (2026-12-22), which the map drew as two more rooms called "Home pod".
    /// - A storey above floods only where it has a FLOOR (one of its slabs) AND a ZONE of its own
    ///   storey (`storey_of_zone`) says a room is there. Where there is no slab (a stairwell, an
    ///   elevator shaft, the air over the greenhouse) there is nothing to stand on; where there is a
    ///   slab but no zone of that storey, it is a lid nobody uses (the 3,650 m2 between the ground
    ///   rooms' lids and the roof), and as a room it would cost bounced-light probes and air nobody
    ///   breathes. A room is a place you can be in, and every later reader (footing, the HUD, the
    ///   lights, the air) takes a room as real.
    /// Each room gets its storey's floor (the bottom of its box), and its ceiling at the next
    /// storey up that has a slab, solid or glass, over ANY of its cells (zone or no zone: a lid is a
    /// lid); a room with nothing over it anywhere (the greenhouse under the glass roof) rises to the
    /// body's top, so it keeps its full height.
    ///
    /// With no slabs there is one storey, 0 to the height, every shipped wall divides it (all are
    /// 2.5 or 3.0 m), and the output is exactly what it was before storeys
    /// (`no_slab_rooms_are_what_they_were` keeps the old code as its reference and compares every
    /// shipped home and ship zone).
    pub fn detect_rooms(&self) -> Vec<RoomInfo> {
        let w = self.width.max(1.0);
        let d = self.depth.max(1.0);
        let h = self.height.max(1.0);
        let whole_box = || {
            vec![RoomInfo {
                id: "home".to_string(),
                center: Vec3::new(w * 0.5, h * 0.5, d * 0.5),
                dimensions: Vec3::new(w, h, d),
                is_hologram_room: false,
                is_spawn_room: true,
                room_type: None,
                label: String::new(),
                label_is_name: false,
                roofed: 0.0,
            }]
        };
        // No interior walls and no upper floor -> the whole box is one room (keeps the empty-box
        // behavior identical).
        if self.walls.is_empty() && self.floors.is_empty() {
            return whole_box();
        }

        const CELL: f32 = 0.5;
        let nx = (w / CELL).ceil() as usize;
        let nz = (d / CELL).ceil() as usize;
        let storeys = self.storeys();
        // has_floor[k][cell]: storey k has something to stand on over this cell (its centre). The
        // ground storey has the shell's floor everywhere; a storey above has only its slabs.
        let has_floor: Vec<Vec<bool>> = storeys
            .iter()
            .enumerate()
            .map(|(k, storey)| {
                if k == 0 {
                    return vec![true; nx * nz];
                }
                let slabs: Vec<&FloorSlab> = self.floors.iter().filter(|s| s.is_floor_of(storey)).collect();
                (0..nx * nz)
                    .map(|i| {
                        let (px, pz) = (((i % nx) as f32 + 0.5) * CELL, ((i / nx) as f32 + 0.5) * CELL);
                        slabs.iter().any(|s| s.contains(px, pz))
                    })
                    .collect()
            })
            .collect();

        // Whether nothing stands on the edge of the box beside an edge cell; None for a cell inside.
        let open_edge = |x: usize, z: usize| -> Option<bool> {
            let (px, pz) = ((x as f32 + 0.5) * CELL, (z as f32 + 0.5) * CELL);
            let sides = [(z == 0, w, px), (x + 1 == nx, d, pz), (z + 1 == nz, w, w - px), (x == 0, d, d - pz)];
            let bare = |ei: usize, len: f32, t: f32| {
                perimeter_pieces(&self.open_shell, w, d, ei, len).iter().any(|(from, to, s)| *from <= t && t <= *to && s.is_some_and(|s| s.height <= 0.0))
            };
            sides.iter().enumerate().filter(|(_, s)| s.0).map(|(ei, s)| bare(ei, s.1, s.2)).reduce(|a, b| a && b)
        };
        let mut rooms: Vec<RoomInfo> = Vec::new();
        // The storey each room was flooded on, beside `rooms` (the zone join matches on it).
        let mut room_storeys: Vec<usize> = Vec::new();
        let mut stack: Vec<(usize, usize)> = Vec::new();
        for (k, storey) in storeys.iter().enumerate() {
            let walls: Vec<&InteriorWall> = self.walls.iter().filter(|wall| wall_divides_storey(&storeys, wall, k)).collect();
            // Above the ground, a room only where this storey's own zones say so.
            let zones_here: Vec<&Zone> = self.zones.iter().filter(|z| storey_index(&storeys, z.origin.1) == k).collect();
            // A cell with no floor on this storey (or, above the ground, in no zone of it) is
            // closed to its flood. Then block every cell within a wall's half-thickness of a wall
            // dividing this storey. The grid is coarse (0.5 m), so even a 1 mm wall still blocks
            // (the CELL term dominates) and rooms stay separated -- per-wall thickness only widens
            // fat walls. (v0.556)
            let mut blocked: Vec<bool> = (0..nx * nz)
                .map(|i| {
                    if !has_floor[k][i] {
                        return true;
                    }
                    if k == 0 {
                        return false;
                    }
                    let (px, pz) = (((i % nx) as f32 + 0.5) * CELL, ((i / nx) as f32 + 0.5) * CELL);
                    !zones_here.iter().any(|z| z.contains_xz(px, pz))
                })
                .collect();
            for cz in 0..nz {
                for cx in 0..nx {
                    let idx = cz * nx + cx;
                    if blocked[idx] {
                        continue;
                    }
                    let px = (cx as f32 + 0.5) * CELL;
                    let pz = (cz as f32 + 0.5) * CELL;
                    for wall in &walls {
                        let half = wall.resolved_thickness() * 0.5 + CELL * 0.5;
                        if point_seg_dist(px, pz, wall.a, wall.b) < half {
                            blocked[idx] = true;
                            break;
                        }
                    }
                }
            }

            // Flood-fill the open cells into connected components; each is a room.
            let mut comp = vec![usize::MAX; nx * nz];
            let mut next = 0usize;
            for sz in 0..nz {
                for sx in 0..nx {
                    let idx = sz * nx + sx;
                    if blocked[idx] || comp[idx] != usize::MAX {
                        continue;
                    }
                    comp[idx] = next;
                    stack.clear();
                    stack.push((sx, sz));
                    let (mut minx, mut minz, mut maxx, mut maxz) = (sx, sz, sx, sz);
                    let mut count = 0usize;
                    // The first storey above this one whose floor is over any cell of the room:
                    // its ceiling. `storeys.len()` while none is (the room is open to the roof).
                    let mut ceiling = storeys.len();
                    // Its cells under any of those floors (`RoomInfo::roofed`).
                    let mut under = 0usize;
                    // Whether nothing stands on any edge of the box it lies along (None: along none).
                    let mut open = None;
                    while let Some((x, z)) = stack.pop() {
                        count += 1;
                        if let Some(bare) = open_edge(x, z) {
                            open = Some(open.unwrap_or(true) && bare);
                        }
                        minx = minx.min(x);
                        maxx = maxx.max(x);
                        minz = minz.min(z);
                        maxz = maxz.max(z);
                        let ci = z * nx + x;
                        if let Some(j) = (k + 1..storeys.len()).find(|&j| has_floor[j][ci]) {
                            ceiling = ceiling.min(j);
                            under += 1;
                        }
                        let neigh = [(x.wrapping_sub(1), z), (x + 1, z), (x, z.wrapping_sub(1)), (x, z + 1)];
                        for (nxp, nzp) in neigh {
                            if nxp < nx && nzp < nz {
                                let ni = nzp * nx + nxp;
                                if !blocked[ni] && comp[ni] == usize::MAX {
                                    comp[ni] = next;
                                    stack.push((nxp, nzp));
                                }
                            }
                        }
                    }
                    next += 1;
                    // Ignore rasterization slivers (a cell or two pinched off by a wall).
                    if count >= 4 {
                        let (x0, x1) = (minx as f32 * CELL, (maxx + 1) as f32 * CELL);
                        let (z0, z1) = (minz as f32 * CELL, (maxz + 1) as f32 * CELL);
                        // Storeys are contiguous, so the storey under the ceiling ends at its floor.
                        let (y0, y1) = (storey.floor, storeys[ceiling - 1].top);
                        if k == 0 && open == Some(true) && !zones_here.iter().any(|z| z.contains_xz((x0 + x1) * 0.5, (z0 + z1) * 0.5)) {
                            continue;
                        }
                        rooms.push(RoomInfo {
                            // Anonymous until the zone join below names it (a covering zone lends
                            // its id + room_type); rooms no zone covers keep this room_N id.
                            id: format!("room_{}", rooms.len() + 1),
                            center: Vec3::new((x0 + x1) * 0.5, (y0 + y1) * 0.5, (z0 + z1) * 0.5),
                            dimensions: Vec3::new(x1 - x0, y1 - y0, z1 - z0),
                            is_hologram_room: false,
                            is_spawn_room: false,
                            room_type: None,
                            label: String::new(),
                            label_is_name: false,
                            roofed: under as f32 / count as f32,
                        });
                        room_storeys.push(k);
                    }
                }
            }
        }

        if rooms.is_empty() {
            // Fully walled-in / degenerate -> fall back to the whole box as one room.
            return whole_box();
        }
        // Give the rooms their identity: a zone on the same storey that covers a room's centre
        // lends it its id, label and room_type (the rooms.ron join). Rooms no zone covers keep room_N.
        self.name_rooms_from_zones(&mut rooms, &room_storeys, &storeys);
        // Spawn in the largest room on the ground storey (where the front door is), else in the
        // largest room of all. `max_by` keeps the LAST of equal rooms, as it always has.
        let area = |r: &RoomInfo| r.dimensions.x * r.dimensions.z;
        let largest = |ground_only: bool| {
            rooms
                .iter()
                .enumerate()
                .filter(|(i, _)| !ground_only || room_storeys[*i] == 0)
                .max_by(|(_, a), (_, b)| area(a).partial_cmp(&area(b)).unwrap_or(std::cmp::Ordering::Equal))
                .map(|(i, _)| i)
        };
        let best = largest(true).or_else(|| largest(false)).unwrap_or(0);
        rooms[best].is_spawn_room = true;
        rooms
    }

    /// The ROOM IDENTITY join (room-identity increment, closed the acre plan's "room_N" gap): a
    /// flood-filled room whose centre (home-local x/z) lies inside a zone's footprint takes that
    /// zone's id, label and `room_type`. Rules that keep it predictable:
    /// - Containment is by the room's CENTRE, not by overlap, so a district-sized zone that merely
    ///   brushes a room does not rename it, and an L-shaped room picks the zone its centre sits in.
    /// - A zone names only a room on ITS OWN STOREY (ship homes increment 7): the storey its floor,
    ///   its origin's y, is on (`storey_index`), matched against the storey the room was flooded on
    ///   (`room_storeys`, beside `rooms`). So the upstairs bedroom's zone does not name the dining
    ///   room under it, though both are 8 x 8 m on the same x/z (the acre's upper floor), which
    ///   the smallest-footprint rule below would tie. With one storey every zone and room is on
    ///   it, as before.
    /// - When several zones contain a centre (a district zone around a house full of room zones),
    ///   the SMALLEST footprint wins: the most specific label is the useful one.
    /// - A zone names at most ONE room (the largest it covers); any other room whose centre also
    ///   falls in it keeps its room_N, so room ids stay unique for every id-keyed lookup.
    /// Rooms no zone covers are untouched (still "room_N").
    fn name_rooms_from_zones(&self, rooms: &mut [RoomInfo], room_storeys: &[usize], storeys: &[Storey]) {
        if self.zones.is_empty() {
            return;
        }
        let zone_storeys: Vec<usize> = self.zones.iter().map(|z| storey_index(storeys, z.origin.1)).collect();
        // zone index -> index of the room it names (the largest room whose centre it contains).
        let mut claims: Vec<Option<usize>> = vec![None; self.zones.len()];
        let area = |r: &RoomInfo| r.dimensions.x * r.dimensions.z;
        for (ri, room) in rooms.iter().enumerate() {
            let (cx, cz) = (room.center.x, room.center.z);
            // The smallest zone on this room's storey whose x/z footprint contains its centre
            // (half-open on the max edge so a centre exactly on a shared boundary belongs to one
            // zone only).
            let best_zone = self
                .zones
                .iter()
                .enumerate()
                .filter(|(zi, z)| zone_storeys[*zi] == room_storeys[ri] && z.contains_xz(cx, cz))
                .min_by(|(_, a), (_, b)| {
                    (a.size.0 * a.size.2)
                        .partial_cmp(&(b.size.0 * b.size.2))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(zi, _)| zi);
            if let Some(zi) = best_zone {
                match claims[zi] {
                    Some(prev) if area(&rooms[prev]) >= area(room) => {}
                    _ => claims[zi] = Some(ri),
                }
            }
        }
        for (zi, claim) in claims.iter().enumerate() {
            if let Some(ri) = claim {
                let z = &self.zones[zi];
                let room = &mut rooms[*ri];
                room.id = z.id.clone();
                room.label = z.label.clone();
                room.room_type = z.room_type.clone();
            }
        }
    }

    /// GUI entry point for the room-function join: the in-room ACTION ids of the zone `zone_id`,
    /// resolved zone -> `room_type` -> `data/rooms.ron`. An unknown zone, or a zone with no
    /// room_type, yields no actions silently; a room_type that is not a rooms.ron key yields no
    /// actions AND logs a warning (a typo in the data should be loud, not a mystery blank).
    /// Resolve the ids to labels/pages with `RoomTypeRegistry::actions` when drawing them.
    pub fn room_actions_for(&self, zone_id: &str, reg: &crate::room_types::RoomTypeRegistry) -> Vec<String> {
        self.zones
            .iter()
            .find(|z| z.id == zone_id)
            .and_then(|z| z.room_type.as_deref())
            .and_then(|rt| reg.lookup_type(rt))
            .map(|t| t.actions.clone())
            .unwrap_or_default()
    }
}

/// 2D distance from point (px, pz) to the segment a->b (each (x, z)). Used by room flood-fill to mark
/// the cells an interior wall blocks.
/// How many sides a corner column is drawn with (`corner_column`), and so the trim's outline of it
/// (room_trim.rs).
pub(crate) const CORNER_COLUMN_SEGMENTS: u32 = 10;

/// One interior wall's footprint as drawn: its ends after clipping out of any wall it would pass
/// through (`ca`, `cb`, and how far the `a` end moved, `clip_a`, which the openings shift by), and
/// the four footprint corners, `al`/`ar` at `ca` and `bl`/`br` at `cb`, mitred at a two-wall join
/// and square otherwise. `l` is the +perpendicular side, (-dz, dx) of the wall's direction.
#[derive(Debug, Clone, Copy)]
pub(crate) struct WallFoot {
    pub ca: V2,
    pub cb: V2,
    pub clip_a: f32,
    pub al: V2,
    pub ar: V2,
    pub bl: V2,
    pub br: V2,
}

/// A corner column at a 3+-wall join: its centre, radius, the heights it stands between and the
/// material it is drawn in.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CornerColumn {
    pub cx: f32,
    pub cz: f32,
    pub radius: f32,
    pub bottom: f32,
    pub top: f32,
    pub material: u32,
}

impl HomeStructure {
    /// Every interior wall's footprint (`WallFoot`), in wall order. The one place the joins are
    /// worked out: the wall mesh (`generate_meshes_with_shell_cuts`) and the trim swept along the
    /// wall faces (room_trim.rs) both read it, so a skirting meets the face it is drawn against.
    ///
    /// Which walls join which (ship homes increment 7, plan section 3): only walls whose heights
    /// overlap are mitred, clipped or joined by a column, so a wall upstairs does not mitre into the
    /// one under it that ends at the same corner. A GUARD, or a greenhouse's
    /// wall, is mitred with nothing (its ends are posts); it is clipped back to a solid wall's face it ends on, and no wall is clipped to it.
    /// A 2-wall join is mitred (ends cut to meet flush, v0.558); a free end stays square; a 3+ join
    /// keeps the corner column (a single bisector is undefined there). Each end is clipped OUT of
    /// any wall it would pass through (a mid-span T, v0.566) before the corners are worked out.
    pub(crate) fn wall_feet(&self) -> Vec<WallFoot> {
        let guards: Vec<bool> = self.walls.iter().map(|wl| wl.stands_on_posts()).collect();
        let spans: Vec<(f32, f32)> = self.walls.iter().map(|wl| wl.y_range()).collect();
        let joins = |i: usize, j: usize| i != j && !guards[i] && !guards[j] && spans_overlap(spans[i], spans[j]);
        let clips = |i: usize, j: usize| i != j && !guards[j] && spans_overlap(spans[i], spans[j]);
        // Incidence map: corner-key -> the incident walls' (index, dir AWAY from the corner, half-thickness).
        let ck = |p: (f32, f32)| ((p.0 * 20.0).round() as i32, (p.1 * 20.0).round() as i32);
        let mut incidence: std::collections::HashMap<(i32, i32), Vec<(usize, V2, f32)>> = std::collections::HashMap::new();
        for (i, wseg) in self.walls.iter().enumerate() {
            let half = wseg.resolved_thickness() * 0.5;
            let len = (crate::det_math::powi(wseg.b.0 - wseg.a.0, 2) + crate::det_math::powi(wseg.b.1 - wseg.a.1, 2)).sqrt().max(1e-6);
            let dir = ((wseg.b.0 - wseg.a.0) / len, (wseg.b.1 - wseg.a.1) / len);
            incidence.entry(ck(wseg.a)).or_default().push((i, dir, half));
            incidence.entry(ck(wseg.b)).or_default().push((i, (-dir.0, -dir.1), half));
        }
        // Footprint corners (left, right) of wall `wi`'s end at corner `c`: mitred against the single
        // adjacent wall at a 2-wall join, else squared off.
        let end_corners = |wi: usize, c: (f32, f32), fwd: V2, half: f32, is_a: bool| -> (V2, V2) {
            let p = v_perp(fwd);
            let sq_l = v_add(c, v_scale(p, half));
            let sq_r = v_add(c, v_scale(p, -half));
            if let Some(list) = incidence.get(&ck(c)) {
                // The wall ends here this wall joins, its own included (ship homes increment 7).
                let here: Vec<&(usize, V2, f32)> = list.iter().filter(|(j, _, _)| *j == wi || joins(wi, *j)).collect();
                if here.len() == 2 {
                    if let Some(&&(_, adj_dir, adj_half)) = here.iter().find(|(j, _, _)| *j != wi) {
                        if let Some(m) = wall_end_miter(sq_l, sq_r, fwd, c, adj_dir, adj_half, is_a) {
                            return m;
                        }
                    }
                }
            }
            (sq_l, sq_r)
        };
        self.walls
            .iter()
            .enumerate()
            .map(|(i, wseg)| {
                let (ca, clip_a) = clip_end_to_walls(wseg.a, wseg.b, i, &self.walls, |j| clips(i, j));
                let (cb, _clip_b) = clip_end_to_walls(wseg.b, wseg.a, i, &self.walls, |j| clips(i, j));
                let half = wseg.resolved_thickness() * 0.5;
                let len = (crate::det_math::powi(cb.0 - ca.0, 2) + crate::det_math::powi(cb.1 - ca.1, 2)).sqrt().max(1e-6);
                let fwd = ((cb.0 - ca.0) / len, (cb.1 - ca.1) / len);
                let (al, ar) = end_corners(i, ca, fwd, half, true);
                let (bl, br) = end_corners(i, cb, fwd, half, false);
                WallFoot { ca, cb, clip_a, al, ar, bl, br }
            })
            .collect()
    }

    /// The corner columns (v0.549): one at each 3+-WALL interior-wall JOIN (T / X), a slim cylinder
    /// of the thickest meeting wall's half-thickness, where a single mitre bisector is undefined.
    /// 2-wall joins are mitred (`wall_feet`) and need none; a free end keeps its square cap. In the
    /// most-OPAQUE meeting wall's exposed material (so a junction with any solid wall reads solid).
    /// Ship homes increment 7: the walls ending at a corner are grouped by height (those whose spans
    /// overlap, directly or through another of the group), so the ground floor's T and the storey
    /// above's are two joins, each with its own column from its lowest base to its highest top; a
    /// guard or a greenhouse's wall joins none. Corners in key order, so the mesh is the same every run.
    pub(crate) fn corner_columns(&self) -> Vec<CornerColumn> {
        let mut corners: std::collections::BTreeMap<(i32, i32), Vec<(f32, f32, u32, f32, (f32, f32))>> = std::collections::BTreeMap::new();
        for wseg in &self.walls {
            if wseg.stands_on_posts() {
                continue;
            }
            let wt = wseg.resolved_thickness();
            let exposed = wseg.exposed_material(); // colour the join to match the visible wall face
            let (bottom, top) = (wseg.base, wseg.base + wseg.height.max(0.1));
            for cp in [wseg.a, wseg.b] {
                let key = ((cp.0 * 20.0).round() as i32, (cp.1 * 20.0).round() as i32);
                corners.entry(key).or_default().push((bottom, top, exposed, wt, cp));
            }
        }
        let mut out = Vec::new();
        for ends in corners.values() {
            for group in height_groups(&ends.iter().map(|e| (e.0, e.1)).collect::<Vec<_>>()) {
                if group.len() < 3 {
                    continue;
                }
                let first = ends[group[0]];
                let (mut bottom, mut top, mut mat, mut th) = (first.0, first.1, first.2, first.3);
                for &k in &group[1..] {
                    let (b0, t0, m0, w0, _) = ends[k];
                    bottom = bottom.min(b0);
                    top = top.max(t0);
                    // Prefer the higher-alpha (more opaque) material; ties keep the first seen, so
                    // the result is deterministic regardless of wall order.
                    if Self::material_color(m0)[3] > Self::material_color(mat)[3] {
                        mat = m0;
                    }
                    th = th.max(w0); // the column must cover the THICKEST wall meeting here
                }
                out.push(CornerColumn { cx: first.4 .0, cz: first.4 .1, radius: th * 0.5, bottom, top, material: mat });
            }
        }
        out
    }
}

pub(crate) fn point_seg_dist(px: f32, pz: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (abx, abz) = (b.0 - a.0, b.1 - a.1);
    let (apx, apz) = (px - a.0, pz - a.1);
    let len2 = abx * abx + abz * abz;
    let t = if len2 < 1e-9 { 0.0 } else { ((apx * abx + apz * abz) / len2).clamp(0.0, 1.0) };
    let (cx, cz) = (a.0 + abx * t, a.1 + abz * t);
    (crate::det_math::powi(px - cx, 2) + crate::det_math::powi(pz - cz, 2)).sqrt()
}

/// The glazing bars under a glass roof over a `w` x `d` box whose roof is at `h` (2026-11-14), in the
/// box's own metres. Bars run along z, a pane apart across x; cross bars run along x, a pane's length
/// apart along z, three quarters as deep, so no two faces lie in one plane where they cross. Each
/// way the box's length is split into whole panes of about the glazing's size, so the panes at the
/// shell are no narrower than the rest; the shell itself carries the outer edge. Seen from inside,
/// the bars are what makes a glass roof read as a roof: until this, the homestead's upper rooms
/// looked straight out at the stars through a pane with nothing to show it was there.
pub fn glass_roof_frame(w: f32, d: f32, h: f32, g: &Glazing) -> (Vec<Vertex>, Vec<u32>) {
    let mut out = (Vec::new(), Vec::new());
    let (bar_w, bar_d) = (g.bar_m.0.max(0.005), g.bar_m.1.max(0.005));
    let panes = |len: f32, pane: f32| (len / pane.max(0.1)).round().max(1.0) as usize;
    let (nx, nz) = (panes(w, g.pane_m.0), panes(d, g.pane_m.1));
    for k in 1..nx {
        let x = w * k as f32 / nx as f32;
        merge(&mut out, wall_box(Vec3::new(x, 0.0, 0.0), Vec3::new(x, 0.0, d), h - bar_d, bar_d, bar_w));
    }
    let cross_d = bar_d * 0.75;
    for k in 1..nz {
        let z = d * k as f32 / nz as f32;
        merge(&mut out, wall_box(Vec3::new(0.0, 0.0, z), Vec3::new(w, 0.0, z), h - cross_d, cross_d, bar_w));
    }
    out
}

/// Append (verts, indices) onto an accumulator, offsetting the appended indices.
pub(crate) fn merge(acc: &mut (Vec<Vertex>, Vec<u32>), add: (Vec<Vertex>, Vec<u32>)) {
    let base = acc.0.len() as u32;
    acc.0.extend(add.0);
    acc.1.extend(add.1.into_iter().map(|i| i + base));
}

/// World-scaled planar UVs (v0.695): 1 UV unit = 1 metre, projected onto the
/// face's dominant plane. The old fixed 0-1-per-quad UVs stretched procedural
/// materials by the face aspect -- an 89 m x 3 m wall smeared isotropic noise
/// 30:1 into the horizontal/vertical STREAKS the operator screenshotted
/// (2026-07-04). With metre-true UVs, `tile_scale` means tiles-per-metre and
/// grain looks the same on every surface size.
pub(crate) fn planar_uv(p: [f32; 3], n: [f32; 3]) -> [f32; 2] {
    let an = [n[0].abs(), n[1].abs(), n[2].abs()];
    if an[1] >= an[0] && an[1] >= an[2] {
        [p[0], p[2]] // floor / ceiling: XZ plane
    } else if an[0] >= an[2] {
        [p[2], p[1]] // X-facing wall: ZY plane
    } else {
        [p[0], p[1]] // Z-facing wall: XY plane
    }
}
/// A solid axis-aligned box SILHOUETTE from a footprint (v0.638): min corner (x0, z0), extent (w, d),
/// rising from `y0` to `y0 + h`. Unlike `wall_box` (which extrudes a THIN wall along a start->end run,
/// centring `thickness` across it), this fills the WHOLE rectangular footprint -- the right primitive
/// for a generic filler "block" (a machine housing, a shop stall, a storage rack) rather than a wall
/// segment. Single-sided (outward normals only): fillers are viewed from outside/above, never entered,
/// so the inside-facing copy `wall_box` needs for room interiors would be wasted geometry here.
fn footprint_box(x0: f32, z0: f32, w: f32, d: f32, y0: f32, h: f32) -> (Vec<Vertex>, Vec<u32>) {
    let (x1, z1, y1) = (x0 + w, z0 + d, y0 + h);
    let mut verts: Vec<Vertex> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    let mut quad = |p0: [f32; 3], p1: [f32; 3], p2: [f32; 3], p3: [f32; 3], n: [f32; 3]| {
        let base = verts.len() as u32;
        for p in [p0, p1, p2, p3] {
            verts.push(Vertex { position: p, normal: n, uv: planar_uv(p, n) });
        }
        // Wound so each face points OUT (2026-09-29). It was inward, which
        // nothing showed while every filler stood taller than an eye: from
        // above, a machine's top and near side were missing.
        idx.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
    };
    // Top + 4 sides (no bottom -- it sits on the floor, never seen; a raised
    // part adds one with `underside`).
    quad([x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1], [0.0, 1.0, 0.0]);
    quad([x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1], [-1.0, 0.0, 0.0]);
    quad([x1, y0, z1], [x1, y1, z1], [x1, y1, z0], [x1, y0, z0], [1.0, 0.0, 0.0]);
    quad([x0, y0, z1], [x0, y1, z1], [x1, y1, z1], [x1, y0, z1], [0.0, 0.0, 1.0]);
    quad([x1, y0, z0], [x1, y1, z0], [x0, y1, z0], [x0, y0, z0], [0.0, 0.0, -1.0]);
    (verts, idx)
}

/// The downward face of a raised box (2026-09-29): a stall's roof, a rack's deck, a duct.
/// Only for parts off the floor (`needs_underside` decides). The zone meshes are opaque
/// and drawn with back faces culled (corrected 2026-10-02: this used to say both sides
/// are drawn, which stopped being true when `footprint_box` was rewound to face out), so
/// this face shows only from below; one lying on the floor or on a part that covers it
/// could never be seen and is left out rather than drawn for nothing.
fn underside(x0: f32, z0: f32, w: f32, d: f32, y0: f32) -> (Vec<Vertex>, Vec<u32>) {
    let (x1, z1, n) = (x0 + w, z0 + d, [0.0, -1.0, 0.0]);
    let verts = [[x0, y0, z1], [x1, y0, z1], [x1, y0, z0], [x0, y0, z0]]
        .map(|p| Vertex { position: p, normal: n, uv: planar_uv(p, n) })
        .to_vec();
    (verts, vec![0, 2, 1, 0, 3, 2])
}

/// Whether filler part `i` (one `filler_parts` box, `[x, z, w, d, y, h]`) gets an
/// `underside` (2026-10-02). A part off the floor does, unless another part's top is at its
/// bottom AND that top COVERS its whole footprint (a machine on its plinth, a chock on its
/// rail): then the underside is hidden. The rule used to skip on height alone, so a stall's
/// roof (its posts end exactly at the roof's bottom) and an array's duct (its riser ends at
/// the duct's bottom) never got one and were see-through from below.
fn needs_underside(parts: &[[f32; 6]], i: usize) -> bool {
    const E: f32 = 1e-3;
    let [x, z, w, d, y, _] = parts[i];
    if y <= 0.01 {
        return false; // on the floor
    }
    !parts.iter().enumerate().any(|(j, q)| {
        j != i
            && (q[4] + q[5] - y).abs() < E
            && q[0] <= x + E
            && q[0] + q[2] >= x + w - E
            && q[1] <= z + E
            && q[1] + q[3] >= z + d - E
    })
}

// ---------------------------------------------------------------------------
// Mitred corners (v0.558): two walls meeting at a shared corner get their END faces cut to the
// angle bisector so they meet FLUSH (the CAD/architecture standard), instead of two square ends
// overlapping + a round filler column that provably can't cover the gap (the apex sits at
// (t/2)/sin(theta/2) > t/2). Zero extra triangles, exact at any angle + any thickness.
// ---------------------------------------------------------------------------

type V2 = (f32, f32);
fn v_perp((x, z): V2) -> V2 { (-z, x) }
fn v_add(a: V2, b: V2) -> V2 { (a.0 + b.0, a.1 + b.1) }
fn v_scale(a: V2, s: f32) -> V2 { (a.0 * s, a.1 * s) }
fn v_cross(a: V2, b: V2) -> f32 { a.0 * b.1 - a.1 * b.0 }

/// Intersect line (p1, dir d1) with line (p2, dir d2). None if (near-)parallel.
fn line_intersect(p1: V2, d1: V2, p2: V2, d2: V2) -> Option<V2> {
    let denom = v_cross(d1, d2);
    if denom.abs() < 1e-5 {
        return None;
    }
    let diff = (p2.0 - p1.0, p2.1 - p1.1);
    let t = v_cross(diff, d2) / denom;
    Some(v_add(p1, v_scale(d1, t)))
}

/// The two footprint corners of wall W's END at shared corner `c`, mitred against an adjacent wall.
/// `w_left`/`w_right` are points on W's left/right edge (c +/- perp(W_dir)*half); `w_dir` is W's
/// FORWARD direction (a->b) so left/right stay consistent along the wall. `adj_dir` is the adjacent
/// wall's direction AWAY from `c`. `is_a_end` selects which adjacent edge each side meets (it flips
/// between W's a-end and b-end). Returns (left_corner, right_corner) in W's consistent left/right, or
/// None on a degenerate (near-parallel / absurdly-acute) join so the caller squares the end off.
fn wall_end_miter(
    w_left: V2,
    w_right: V2,
    w_dir: V2,
    c: V2,
    adj_dir: V2,
    adj_half: f32,
    is_a_end: bool,
) -> Option<(V2, V2)> {
    let pa = v_perp(adj_dir);
    let adj_l = v_add(c, v_scale(pa, adj_half));
    let adj_r = v_add(c, v_scale(pa, -adj_half));
    let (left_adj, right_adj) = if is_a_end { (adj_r, adj_l) } else { (adj_l, adj_r) };
    let l = line_intersect(w_left, w_dir, left_adj, adj_dir)?;
    let r = line_intersect(w_right, w_dir, right_adj, adj_dir)?;
    // Bail on an absurd cutback (very acute angle) so a degenerate join squares off, not spikes.
    let far = |p: V2| (crate::det_math::powi(p.0 - c.0, 2) + crate::det_math::powi(p.1 - c.1, 2)).sqrt() > 6.0 * (adj_half + 0.05);
    if far(l) || far(r) {
        return None;
    }
    Some((l, r))
}

/// If wall `wi`'s end `e` (approached from its other end `from`) lands INSIDE another wall's body -- a
/// mid-span T-junction (a wall ending on another wall's FACE, not at a shared corner), where the miter
/// can't help and the thick wall would PASS THROUGH the other -- pull `e` back to that wall's NEAR
/// face so it butts cleanly. Returns (clipped_end, distance pulled back); (e, 0.0) if the end is free /
/// at a shared corner / not inside anything. (v0.566) Only a wall `can_clip` lets clip it (ship homes
/// increment 7: one at its own height, never a guard).
fn clip_end_to_walls(e: V2, from: V2, wi: usize, walls: &[InteriorWall], can_clip: impl Fn(usize) -> bool) -> (V2, f32) {
    let wd = (e.0 - from.0, e.1 - from.1);
    let wlen = (wd.0 * wd.0 + wd.1 * wd.1).sqrt();
    if wlen < 1e-4 {
        return (e, 0.0);
    }
    let wdir = (wd.0 / wlen, wd.1 / wlen);
    let mut best_t = wlen; // only accept a clip CLOSER to `from` than the original end
    let mut best_e = e;
    let mut clipped = false;
    for (j, m) in walls.iter().enumerate() {
        if j == wi || !can_clip(j) {
            continue;
        }
        let md = (m.b.0 - m.a.0, m.b.1 - m.a.1);
        let mlen = (md.0 * md.0 + md.1 * md.1).sqrt();
        if mlen < 1e-4 {
            continue;
        }
        let mdir = (md.0 / mlen, md.1 / mlen);
        let mperp = (-mdir.1, mdir.0);
        let mh = m.resolved_thickness() * 0.5;
        // Is E inside M's body -- perp distance < half thickness, projecting onto M's INTERIOR (not
        // its endpoints, which would be a shared-corner miter case, handled elsewhere)?
        let rel = (e.0 - m.a.0, e.1 - m.a.1);
        let along_e = rel.0 * mdir.0 + rel.1 * mdir.1;
        let perp_e = rel.0 * mperp.0 + rel.1 * mperp.1;
        if along_e < 0.15 || along_e > mlen - 0.15 || perp_e.abs() >= mh + 0.005 {
            continue;
        }
        // Pull E back to whichever of M's two faces the ray (from -> E) crosses NEAREST `from`.
        for sign in [1.0_f32, -1.0_f32] {
            let fp = (m.a.0 + mperp.0 * mh * sign, m.a.1 + mperp.1 * mh * sign);
            let denom = wdir.0 * mdir.1 - wdir.1 * mdir.0;
            if denom.abs() < 1e-5 {
                continue;
            }
            let diff = (fp.0 - from.0, fp.1 - from.1);
            let t = (diff.0 * mdir.1 - diff.1 * mdir.0) / denom;
            if t > 0.05 && t < best_t {
                let cx = (from.0 + wdir.0 * t, from.1 + wdir.1 * t);
                let along_c = (cx.0 - m.a.0) * mdir.0 + (cx.1 - m.a.1) * mdir.1;
                if along_c > 0.0 && along_c < mlen {
                    best_t = t;
                    best_e = cx;
                    clipped = true;
                }
            }
        }
    }
    if clipped {
        (best_e, (crate::det_math::powi(best_e.0 - e.0, 2) + crate::det_math::powi(best_e.1 - e.1, 2)).sqrt())
    } else {
        (e, 0.0)
    }
}

/// Build a double-sided wall PIECE: a hexahedral prism whose floor footprint is the quad
/// (sl, sr, er, el) extruded from y0 to y1. Generalises wall_box to mitred (non-perpendicular) ends.
fn wall_piece(sl: V2, sr: V2, el: V2, er: V2, y0: f32, y1: f32) -> (Vec<Vertex>, Vec<u32>) {
    let foot = [sl, sr, er, el];
    let mut verts: Vec<Vertex> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    let b = |i: usize| [foot[i].0, y0, foot[i].1];
    let t = |i: usize| [foot[i].0, y1, foot[i].1];
    let mut quad = |p0: [f32; 3], p1: [f32; 3], p2: [f32; 3], p3: [f32; 3]| {
        let u = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let w = [p3[0] - p0[0], p3[1] - p0[1], p3[2] - p0[2]];
        let n = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
        let n = [n[0] / len, n[1] / len, n[2] / len];
        let base = verts.len() as u32;
        for p in [p0, p1, p2, p3] {
            verts.push(Vertex { position: p, normal: n, uv: planar_uv(p, n) });
        }
        idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    };
    // The footprint quad [sl, sr, er, el] is wound CW-from-above, so these per-face normals come out
    // pointing INWARD. That is fine ONLY because the double-side pass below adds the outward copies --
    // do NOT "fix" the winding, and do NOT reuse wall_piece single-sided (it would be inside-out).
    quad(b(0), b(1), t(1), t(0)); // sl-sr cap
    quad(b(1), b(2), t(2), t(1)); // sr-er side
    quad(b(2), b(3), t(3), t(2)); // er-el cap
    quad(b(3), b(0), t(0), t(3)); // el-sl side
    quad(t(0), t(1), t(2), t(3)); // top
    quad(b(3), b(2), b(1), b(0)); // bottom
    // Double-side (the home is viewed from inside): mirror with inverted normals + reversed winding,
    // so every face has both an inward-lit and an outward-lit copy (matches wall_box).
    let n = verts.len() as u32;
    let mirror: Vec<Vertex> = verts
        .iter()
        .map(|v| Vertex { position: v.position, normal: [-v.normal[0], -v.normal[1], -v.normal[2]], uv: v.uv })
        .collect();
    verts.extend(mirror);
    for tri in idx.clone().chunks(3) {
        idx.push(tri[0] + n);
        idx.push(tri[2] + n);
        idx.push(tri[1] + n);
    }
    (verts, idx)
}

/// A vertical cylinder SIDE surface (no caps -- the floor + ceiling hide them) at (cx, cz): the
/// corner column that fills a 3+-WALL interior-wall join (T / X), where a single miter bisector is
/// undefined. 2-wall joins are mitred instead (v0.558). Double-sided + low-poly. (v0.549) It stands
/// from `base` (the walls' floor, ship homes increment 7) up `height` metres.
fn corner_column(cx: f32, cz: f32, radius: f32, base: f32, height: f32, segments: u32) -> (Vec<Vertex>, Vec<u32>) {
    use std::f32::consts::TAU;
    let mut v: Vec<Vertex> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    for i in 0..=segments {
        let ang = (i as f32 / segments as f32) * TAU;
        let (s, c) = crate::det_math::sin_cos(ang);
        let u = i as f32 / segments as f32;
        // Metre-true UVs around the shell (v0.695): u spans the real
        // circumference and v the real height, so grain stays isotropic.
        let u_m = u * radius * std::f32::consts::TAU;
        v.push(Vertex { position: [cx + c * radius, base, cz + s * radius], normal: [c, 0.0, s], uv: [u_m, height] });
        v.push(Vertex { position: [cx + c * radius, base + height, cz + s * radius], normal: [c, 0.0, s], uv: [u_m, 0.0] });
    }
    for i in 0..segments {
        let o = i * 2;
        idx.extend([o, o + 1, o + 2, o + 1, o + 3, o + 2]);
    }
    // Double-side: mirror with inverted normals + reversed winding.
    let n = v.len() as u32;
    let mirror: Vec<Vertex> = v
        .iter()
        .map(|vert| Vertex {
            position: vert.position,
            normal: [-vert.normal[0], -vert.normal[1], -vert.normal[2]],
            uv: vert.uv,
        })
        .collect();
    v.extend(mirror);
    for t in idx.clone().chunks(3) {
        idx.push(t[0] + n);
        idx.push(t[2] + n);
        idx.push(t[1] + n);
    }
    (v, idx)
}

/// The rectangle `whole` (min x, min z, max x, max z) less every one of `holes`, as rectangles that
/// do not overlap: `whole` itself where there is no hole. Each hole splits every piece it touches
/// into at most four: the strips before and after it along x, whole across, and what is left of its
/// own span either side of it.
pub fn rect_without(whole: (f32, f32, f32, f32), holes: &[(f32, f32, f32, f32)]) -> Vec<(f32, f32, f32, f32)> {
    let mut pieces = vec![whole];
    for &(hx0, hz0, hx1, hz1) in holes {
        let mut next = Vec::new();
        for (x0, z0, x1, z1) in pieces {
            if hx1 <= x0 || hx0 >= x1 || hz1 <= z0 || hz0 >= z1 {
                next.push((x0, z0, x1, z1));
                continue;
            }
            let (a, b) = (hx0.max(x0), hx1.min(x1));
            let sides = [(x0, z0, a, z1), (b, z0, x1, z1), (a, z0, b, hz0), (a, hz1, b, z1)];
            next.extend(sides.into_iter().filter(|(sx0, sz0, sx1, sz1)| sx1 - sx0 > 1e-4 && sz1 - sz0 > 1e-4));
        }
        pieces = next;
    }
    pieces
}

/// Build an interior wall as solid pier/sill/header pieces with its DOOR/WINDOW openings cut. The 4
/// footprint corners (al/ar at a, bl/br at b) carry the MITRE at the true wall ENDS only; every
/// opening cut stays PERPENDICULAR to the wall (90 deg jambs + headers), so a mitred corner never
/// skews a door/window frame -- the v0.559 fix for "the door frame is at a weird angle". (v0.559)
/// Every piece stands on `base` (the wall's floor, ship homes increment 7): the piers from it up
/// `h`, an opening's sill and head measured from it.
fn wall_with_openings(
    a: Vec3,
    b: Vec3,
    base: f32,
    h: f32,
    thickness: f32,
    op_shift: f32, // a-end clip distance (v0.566): openings are authored from the ORIGINAL a, so shift
    openings: &[Opening],
    al: V2,
    ar: V2,
    bl: V2,
    br: V2,
) -> (Vec<Vertex>, Vec<u32>) {
    let mut out: (Vec<Vertex>, Vec<u32>) = (Vec::new(), Vec::new());
    let total = (crate::det_math::powi(b.x - a.x, 2) + crate::det_math::powi(b.z - a.z, 2)).sqrt();
    if total < 1e-4 {
        return out;
    }
    let half = thickness * 0.5;
    let (dx, dz) = ((b.x - a.x) / total, (b.z - a.z) / total);
    let (px, pz) = (-dz, dx); // wall left-perpendicular
    // Left/right footprint point at distance s along the wall: the MITRED corner EXACTLY at a wall
    // end, else a square PERPENDICULAR offset from the centreline -- so opening jambs stay at 90 deg
    // and only the corners are mitred.
    let left = |s: f32| -> V2 {
        if s < 1e-3 {
            al
        } else if s > total - 1e-3 {
            bl
        } else {
            (a.x + dx * s + px * half, a.z + dz * s + pz * half)
        }
    };
    let right = |s: f32| -> V2 {
        if s < 1e-3 {
            ar
        } else if s > total - 1e-3 {
            br
        } else {
            (a.x + dx * s - px * half, a.z + dz * s - pz * half)
        }
    };

    let mut ops: Vec<&Opening> = openings.iter().filter(|o| o.width > 0.01).collect();
    ops.sort_by(|x, y| x.at.partial_cmp(&y.at).unwrap_or(std::cmp::Ordering::Equal));

    let mut cursor = 0.0f32;
    for op in ops {
        let raw_start = (op.at - op_shift).clamp(0.0, total);
        let end = (op.at + op.width - op_shift).clamp(0.0, total);
        if end <= cursor || raw_start >= total {
            continue; // overlaps the previous opening or runs off the end
        }
        let start = raw_start.max(cursor);
        // Full-height pier before this opening.
        if start > cursor + 1e-4 {
            merge(&mut out, wall_piece(left(cursor), right(cursor), left(start), right(start), base, base + h));
        }
        // Around the aperture [start, end] x [sill, sill+height]: a sill panel (windows) + a header.
        let sill = op.sill.max(0.0).min(h);
        let top = (sill + op.height).clamp(0.0, h);
        if sill > 0.01 {
            merge(&mut out, wall_piece(left(start), right(start), left(end), right(end), base, base + sill));
        }
        if top < h - 0.01 {
            merge(&mut out, wall_piece(left(start), right(start), left(end), right(end), base + top, base + h));
        }
        cursor = end;
    }
    // Remaining full-height pier after the last opening.
    if cursor < total - 1e-4 {
        merge(&mut out, wall_piece(left(cursor), right(cursor), left(total), right(total), base, base + h));
    }
    out
}

/// A GUARD wall's parts (ship homes increment 7, `InteriorWall::guard`): the guard by `spec`
/// (`structure::balustrade_into`: posts, balusters, a shoe and a top rail) along the centre line
/// a -> b from `base` up to `top`, in one piece between each two openings. An opening in a guard is
/// a gap (a gate's place; its door panel is the gate, door_panels.rs), whatever its kind. `op_shift`
/// is the a-end clip, as in `wall_with_openings`.
fn guard_with_openings(
    spec: &crate::structure::GuardSpec,
    a: V2,
    b: V2,
    base: f32,
    top: f32,
    op_shift: f32,
    openings: &[Opening],
) -> (Vec<Vertex>, Vec<u32>) {
    let mut out: (Vec<Vertex>, Vec<u32>) = (Vec::new(), Vec::new());
    let total = (crate::det_math::powi(b.0 - a.0, 2) + crate::det_math::powi(b.1 - a.1, 2)).sqrt();
    if total < 1e-4 {
        return out;
    }
    let at = |s: f32| (a.0 + (b.0 - a.0) * s / total, a.1 + (b.1 - a.1) * s / total);
    let mut ops: Vec<&Opening> = openings.iter().filter(|o| o.width > 0.01).collect();
    ops.sort_by(|x, y| x.at.partial_cmp(&y.at).unwrap_or(std::cmp::Ordering::Equal));
    let mut cursor = 0.0f32;
    for op in ops {
        let start = (op.at - op_shift).clamp(0.0, total);
        let end = (op.at + op.width - op_shift).clamp(0.0, total);
        if end <= cursor || start >= total {
            continue;
        }
        if start > cursor + 0.02 {
            crate::structure::balustrade_into(spec, at(cursor), at(start), base, top, &mut out);
        }
        cursor = end.max(cursor);
    }
    if total > cursor + 0.02 {
        crate::structure::balustrade_into(spec, at(cursor), at(total), base, top, &mut out);
    }
    out
}

/// A floor slab's faces over (x0, z0)-(x1, z1), from `y0` (its underside) up to `y1` (its drawn
/// top), every face wound to face out (ship homes increment 7): (its top; its underside and four
/// edges). The windings are `footprint_box`'s and `underside`'s.
fn slab_faces(x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) -> ((Vec<Vertex>, Vec<u32>), (Vec<Vertex>, Vec<u32>)) {
    let quad = |out: &mut (Vec<Vertex>, Vec<u32>), p: [[f32; 3]; 4], n: [f32; 3]| {
        let base = out.0.len() as u32;
        for q in p {
            out.0.push(Vertex { position: q, normal: n, uv: planar_uv(q, n) });
        }
        out.1.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
    };
    let mut top = (Vec::new(), Vec::new());
    quad(&mut top, [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]], [0.0, 1.0, 0.0]);
    let mut rest = (Vec::new(), Vec::new());
    quad(&mut rest, [[x0, y0, z1], [x1, y0, z1], [x1, y0, z0], [x0, y0, z0]], [0.0, -1.0, 0.0]);
    quad(&mut rest, [[x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1]], [-1.0, 0.0, 0.0]);
    quad(&mut rest, [[x1, y0, z1], [x1, y1, z1], [x1, y1, z0], [x1, y0, z0]], [1.0, 0.0, 0.0]);
    quad(&mut rest, [[x0, y0, z1], [x0, y1, z1], [x1, y1, z1], [x1, y0, z1]], [0.0, 0.0, 1.0]);
    quad(&mut rest, [[x1, y0, z0], [x1, y1, z0], [x0, y1, z0], [x0, y0, z0]], [0.0, 0.0, -1.0]);
    (top, rest)
}

/// The walls ending at one corner, by their (bottom, top) spans, grouped by height (ship homes
/// increment 7): two are in one group when their spans overlap (`spans_overlap`), directly or
/// through another of the group. Each group lists its members' indices in the order given, the
/// groups in the order of their first member.
fn height_groups(spans: &[(f32, f32)]) -> Vec<Vec<usize>> {
    let mut group: Vec<usize> = (0..spans.len()).collect();
    // Merge until nothing changes (a corner has a handful of walls).
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..spans.len() {
            for j in i + 1..spans.len() {
                if group[i] != group[j] && spans_overlap(spans[i], spans[j]) {
                    let (keep, gone) = (group[i].min(group[j]), group[i].max(group[j]));
                    for g in group.iter_mut() {
                        if *g == gone {
                            *g = keep;
                        }
                    }
                    changed = true;
                }
            }
        }
    }
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut ids: Vec<usize> = Vec::new();
    for (i, g) in group.iter().enumerate() {
        match ids.iter().position(|id| id == g) {
            Some(k) => out[k].push(i),
            None => {
                ids.push(*g);
                out.push(vec![i]);
            }
        }
    }
    out
}

/// The storey mesh tests (ship homes increment 7, lane G), in their own file.
#[cfg(test)]
#[path = "home_structure_mesh_tests.rs"]
mod mesh_tests;

#[cfg(test)]
mod tests {
    /// THE FILLER BOX FACES OUT (2026-09-29). Every triangle's front (its
    /// counter-clockwise side) agrees with the normal it is lit by, for the box
    /// and for a raised part's underside. Red check, run: the old inward winding
    /// fails on the first triangle.
    ///
    /// And (2026-10-02) each face really points AWAY from the box's centre:
    /// agreeing with a hand-written normal proves nothing when the normal is
    /// wrong too. Red check, run: the box's -X face given a +X normal with its
    /// corners reversed to match passed the old check and failed this one.
    #[test]
    fn filler_box_faces_point_out() {
        let check = |(v, i): (Vec<super::Vertex>, Vec<u32>), centre: glam::Vec3| {
            for tri in i.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|k| glam::Vec3::from(v[tri[k] as usize].position));
                let facing = (b - a).cross(c - a);
                let n = glam::Vec3::from(v[tri[0] as usize].normal);
                assert!(facing.dot(n) > 0.0, "a face points in: facing {facing}, normal {n}");
                let out = (a + b + c) / 3.0 - centre;
                assert!(facing.dot(out) > 0.0 && n.dot(out) > 0.0, "a face points at the centre: facing {facing}, normal {n}");
            }
        };
        // The box (1..4, 0.5..2.5, 2..6) has its centre at (2.5, 1.5, 4); an
        // underside at 0.5 belongs to a part above it.
        check(super::footprint_box(1.0, 2.0, 3.0, 4.0, 0.5, 2.0), glam::Vec3::new(2.5, 1.5, 4.0));
        check(super::underside(1.0, 2.0, 3.0, 4.0, 0.5), glam::Vec3::new(2.5, 1.5, 4.0));
    }

    /// A RAISED FILLER PART SHOWS ITS UNDERSIDE UNLESS SOMETHING COVERS IT
    /// (2026-10-02). A stall's roof and an array's duct get a downward face in
    /// the built zone mesh; a machine on its plinth and a chock on its rail do
    /// not. The old rule skipped any part whose bottom met ANY part's top, and a
    /// stall's posts end at the roof and an array's riser at the duct, so both
    /// were see-through from below. Red check, run: putting the old height-only
    /// rule back in `needs_underside` failed the roof assertion. The hangar's
    /// shape was renamed "cradle" -> "parking_spot" on 2026-11-07 (a cradle read as
    /// a way of reviving people); with this assertion renamed first and the data
    /// not yet, it failed (left "cradle", right "parking_spot").
    #[test]
    fn raised_filler_parts_get_an_underside_unless_covered() {
        use crate::structure::{filler_parts, zone_filler};
        let oy = 2.0;
        // Downward vertices the real zone bake puts at a part's bottom, in its footprint.
        let undersides = |type_id: &str, pick: fn(&[[f32; 6]]) -> usize| -> usize {
            let mut hs = box_only();
            hs.add_zone(type_id, (0.0, oy, 0.0), (30.0, 6.0, 30.0));
            let mut out = std::collections::HashMap::new();
            hs.generate_zone_filler(&hs.zones[0], &mut out);
            let f = zone_filler(type_id).unwrap();
            let (cx, cz) = f.cells(0.0, 0.0, 30.0, 30.0)[0];
            let parts = filler_parts(&f.mesh_kind, cx, cz, f.footprint.0, f.footprint.1, f.built_height(6.0));
            let [x, z, w, d, y, _] = parts[pick(&parts)];
            let e = 1e-3;
            out.values()
                .flat_map(|(v, _, _)| v.iter())
                .filter(|v| v.normal == [0.0, -1.0, 0.0] && (v.position[1] - (oy + y)).abs() < e)
                .filter(|v| v.position[0] >= x - e && v.position[0] <= x + w + e)
                .filter(|v| v.position[2] >= z - e && v.position[2] <= z + d + e)
                .count()
        };
        let highest = |p: &[[f32; 6]]| (0..p.len()).max_by(|&a, &b| p[a][4].total_cmp(&p[b][4])).unwrap();
        let lowest_raised = |p: &[[f32; 6]]| {
            (0..p.len()).filter(|&k| p[k][4] > 0.01).min_by(|&a, &b| p[a][4].total_cmp(&p[b][4])).unwrap()
        };
        assert_eq!(zone_filler("civic_mall").unwrap().mesh_kind, "stall");
        assert_eq!(zone_filler("industrial").unwrap().mesh_kind, "array");
        assert_eq!(zone_filler("hangar").unwrap().mesh_kind, "parking_spot");
        assert_eq!(undersides("civic_mall", highest), 4, "a stall's roof has an underside");
        assert_eq!(undersides("industrial", highest), 4, "an array's duct has an underside");
        assert_eq!(undersides("industrial", lowest_raised), 0, "a machine on its plinth has none");
        assert_eq!(undersides("hangar", lowest_raised), 0, "a chock on its rail has none");
    }

    use super::*;

    fn box_only() -> HomeStructure {
        HomeStructure { width: 55.0, depth: 89.0, height: 3.0, shell_material: 1, roof_material: 4, open_roof: false, finishes: Default::default(), walls: Vec::new(), shell_thickness: None, open_shell: Vec::new(), floors: Vec::new(), lights: Vec::new(), spawn: None, structures: Vec::new(), road_nodes: Vec::new(), road_edges: Vec::new(), zones: Vec::new(), rail_nodes: Vec::new(), rail_edges: Vec::new(), shell_finish: Default::default(), water: Default::default() }
    }

    /// v0.631 superstructure M1: zones add/remove with unique ids, the zone_types registry parses, and a
    /// home with zones survives a RON round-trip (the macro layout persists with the structure).
    #[test]
    fn zones_add_remove_and_round_trip() {
        // The registry parses + carries the operator's named districts.
        let zt = crate::structure::zone_types();
        assert!(zt.len() >= 8, "zone_types.ron parses the district registry");
        assert!(zt.iter().any(|t| t.id == "civic_mall"), "the public mall/meeting zone is a type");
        assert!(crate::structure::zone_type("hangar").is_some());

        let mut hs = box_only();
        let a = hs.add_zone("residential", (1.0, 0.0, 2.0), (20.0, 4.0, 20.0));
        let b = hs.add_zone("industrial", (30.0, 0.0, 2.0), (40.0, 8.0, 30.0));
        assert_ne!(a, b, "minted ids are unique");
        assert_eq!(hs.zones.len(), 2);
        // RON round-trip preserves the zones.
        let ron = ron::ser::to_string(&hs).expect("serialize");
        let back: HomeStructure = ron::from_str(&ron).expect("deserialize");
        assert_eq!(back.zones.len(), 2, "zones survive the round-trip");
        assert_eq!(back.zones[1].type_id, "industrial");
        assert_eq!(back.zones[1].size, (40.0, 8.0, 30.0));
        // Duplicate a zone -> a fresh id, same type, nudged +2 m so it's visible (v0.634).
        let c = hs.duplicate_zone(&b).expect("duplicate an existing zone");
        assert_ne!(c, b);
        assert_eq!(hs.zones.len(), 3);
        let dup = hs.zones.iter().find(|z| z.id == c).unwrap();
        let orig = hs.zones.iter().find(|z| z.id == b).unwrap();
        assert_eq!(dup.type_id, orig.type_id);
        assert!((dup.origin.0 - orig.origin.0 - 2.0).abs() < 1e-6, "duplicate is nudged +2 m in x");
        assert!(hs.duplicate_zone("nope").is_none(), "duplicating an unknown id is None");
        // Remove by id.
        assert!(hs.remove_zone(&a));
        assert!(!hs.remove_zone("nope"));
        assert_eq!(hs.zones.len(), 2);
        assert!(hs.zones.iter().any(|z| z.id == b));
    }

    /// v0.638: the operator's two new district kinds parse with the shape every other entry has.
    #[test]
    fn armory_and_arena_zone_types_present() {
        let armory = crate::structure::zone_type("armory").expect("armory zone type parses");
        assert!(armory.purpose.to_lowercase().contains("weapon") || armory.purpose.to_lowercase().contains("firing"));
        let arena = crate::structure::zone_type("arena").expect("arena zone type parses");
        assert!(arena.purpose.to_lowercase().contains("pvp") || arena.purpose.to_lowercase().contains("spar"));
    }

    /// v0.638 superstructure M2c: zone interior population. Every zone type but residential (here:
    /// industrial) gets the generic box filler from zone_filler.ron, tinted by its zone type's own
    /// colour. A RESIDENTIAL zone draws nothing since increment 2: the homes of a residential area
    /// are the ship's plots (crates/humanity-ship/src/neighbours.rs), which replaced the v0.638 tiling of clones of
    /// the player's own home. Seen red 2026-10-04 with a residential branch put back that stamps a
    /// clone of the home's shell into the zone, as the old tiling did: "a residential zone draws no
    /// home clones: 1 groups (192 vertices) became 3 (392)".
    #[test]
    fn zone_filler_populates_interiors() {
        // A tiny box home (12x12): a residential zone of 30 x 30 m would have held four clones.
        let mut hs = HomeStructure {
            width: 12.0,
            depth: 12.0,
            height: 3.0,
            shell_material: 1,
            roof_material: 4, open_roof: false, finishes: Default::default(),
            walls: Vec::new(),
            shell_thickness: None, floors: Vec::new(),
            open_shell: Vec::new(),
            lights: Vec::new(),
            spawn: None,
            structures: Vec::new(),
            road_nodes: Vec::new(),
            road_edges: Vec::new(),
            zones: Vec::new(),
            rail_nodes: Vec::new(),
            rail_edges: Vec::new(), shell_finish: Default::default(), water: Default::default(),
        };
        // Baseline: no zones -> generate_meshes still works (existing behavior unchanged).
        let base = hs.generate_meshes();
        let base_material_group_count = base.material_walls.len();
        let verts = |m: &HomesteadMeshes| m.material_walls.iter().map(|(v, _, _)| v.len()).sum::<usize>();

        // Residential zones, one with room for four 12 x 12 homes and one with room for none: both
        // draw nothing.
        hs.add_zone("residential", (0.0, 0.0, 0.0), (30.0, 4.0, 30.0));
        hs.add_zone("residential", (100.0, 0.0, 0.0), (5.0, 4.0, 5.0));
        let homes = hs.generate_meshes();
        assert_eq!(
            (homes.material_walls.len(), verts(&homes)),
            (base_material_group_count, verts(&base)),
            "a residential zone draws no home clones: {} groups ({} vertices) became {} ({})",
            base_material_group_count,
            verts(&base),
            homes.material_walls.len(),
            verts(&homes)
        );
        // An industrial zone big enough for the generic filler (industrial footprint 5x5 + 2m spacing +
        // 2m inset per zone_filler.ron).
        hs.add_zone("industrial", (200.0, 0.0, 0.0), (30.0, 8.0, 30.0));

        let m = hs.generate_meshes();
        assert!(
            m.material_walls.len() > base_material_group_count,
            "zones with room to populate add new colour-grouped geometry"
        );
        let total_verts: usize = m.material_walls.iter().map(|(v, _, _)| v.len()).sum();
        let base_verts: usize = base.material_walls.iter().map(|(v, _, _)| v.len()).sum();
        assert!(total_verts > base_verts, "populated zones add real vertex geometry, not empty wireframe");

        // The industrial filler's colour bucket should carry the industrial zone type's own colour
        // (0.85, 0.55, 0.25) -- proves the generic filler is tinted per zone type, not a flat default.
        let industrial_color = crate::structure::zone_type("industrial").unwrap().color;
        let key = [
            (industrial_color.0 * 64.0) as i32,
            (industrial_color.1 * 64.0) as i32,
            (industrial_color.2 * 64.0) as i32,
        ];
        let has_industrial_bucket = m.material_walls.iter().any(|(_, _, c)| {
            [(c[0] * 64.0) as i32, (c[1] * 64.0) as i32, (c[2] * 64.0) as i32] == key
        });
        assert!(has_industrial_bucket, "the industrial filler renders tinted with its zone type's colour");
    }

    /// BUG FIX regression (2026-07-01, operator: "floors for the mirrored homes aren't rendering and
    /// some of the other stuff") -- the home-clone bake (`ClonableHomeDesign::bake_local_groups`,
    /// since increment 2 the neighbour-shell bake `HomeStructure::bake_shell_groups`) used to return
    /// ONLY `material_walls`, silently dropping the floor and ceiling of every copy. This pins that a
    /// design with a floor (every home has one -- even zero interior walls still yields one whole-box
    /// floor quad) and a ceiling (unconditional, per `generate_meshes`) produces colour groups for
    /// BOTH, not just the walls.
    #[test]
    fn a_neighbour_shell_includes_floor_and_ceiling_not_just_walls() {
        let design = HomeStructure { width: 12.0, depth: 12.0, ..box_only() };
        let groups = design.bake_shell_groups(&[]);
        assert!(!groups.is_empty(), "a box with a shell must bake at least the outer walls");

        let floor_rgb = {
            let c = HomeStructure::material_color(1);
            [c[0], c[1], c[2]]
        };
        let has_floor = groups.iter().any(|(v, _, c)| !v.is_empty() && color_close(c, &floor_rgb));
        assert!(has_floor, "expected a floor-coloured group ({floor_rgb:?}) in {groups:?}", groups = groups.iter().map(|(_, _, c)| c).collect::<Vec<_>>());

        const OPAQUE_CEILING_RGB: [f32; 3] = [0.60, 0.62, 0.68];
        let has_ceiling = groups.iter().any(|(v, _, c)| !v.is_empty() && color_close(c, &OPAQUE_CEILING_RGB));
        assert!(has_ceiling, "expected the opaque ceiling colour ({OPAQUE_CEILING_RGB:?}) in {groups:?}", groups = groups.iter().map(|(_, _, c)| c).collect::<Vec<_>>());
    }

    fn color_close(a: &[f32; 3], b: &[f32; 3]) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() < 1e-4)
    }

    /// v0.638: a zone type with no entry in zone_filler.ron (and that isn't "residential") renders with
    /// NO filler geometry -- an honest empty interior rather than a guessed default. transit_hub through
    /// arena all HAVE entries; this locks the "no silent fallback" contract by checking an id that is
    /// not in the registry at all.
    #[test]
    fn unlisted_zone_type_gets_no_filler() {
        assert!(crate::structure::zone_filler("no_such_zone_type").is_none());
        let mut hs = box_only();
        hs.add_zone("no_such_zone_type", (1.0, 0.0, 1.0), (20.0, 4.0, 20.0));
        // generate_meshes must not panic on an unknown type_id, and adds nothing for it.
        let before = box_only().generate_meshes().material_walls.len();
        let after = hs.generate_meshes().material_walls.len();
        assert_eq!(before, after, "an unlisted zone type contributes no filler geometry");
    }

    /// v0.638: every zone_filler.ron entry's type_id resolves to a real zone_types.ron entry (catches a
    /// typo'd type_id the moment it's added, rather than silently never rendering).
    #[test]
    fn every_zone_filler_entry_matches_a_real_zone_type() {
        for f in crate::structure::zone_fillers() {
            assert!(
                crate::structure::zone_type(&f.type_id).is_some(),
                "zone_filler.ron entry '{}' has no matching zone_types.ron entry",
                f.type_id
            );
            assert!(f.footprint.0 > 0.0 && f.footprint.1 > 0.0, "{} has a positive footprint", f.type_id);
            assert!(f.height > 0.0, "{} has a positive height", f.type_id);
        }
        // residential is deliberately absent: its homes are the ship's plots (increment 2).
        assert!(
            crate::structure::zone_filler("residential").is_none(),
            "residential must NOT have a generic filler entry -- its homes are the ship's plots"
        );
    }

    /// v0.635 superstructure M2: the RAIL graph -- unique node ids, edge validation (self-loop / unknown /
    /// duplicate refused), node removal prunes its edges, and the graph survives a RON round-trip.
    #[test]
    fn rail_graph_nodes_edges_and_round_trip() {
        let mut hs = box_only();
        let a = hs.add_rail_node((1.0, 2.0));
        let b = hs.add_rail_node((10.0, 2.0));
        let c = hs.add_rail_node((20.0, 2.0));
        assert!(a != b && b != c, "minted ids are unique");
        assert!(hs.add_rail_edge(a, b), "valid edge added");
        assert!(hs.add_rail_edge(b, c), "valid multi-stop edge added");
        assert!(!hs.add_rail_edge(a, b), "exact duplicate refused");
        assert!(!hs.add_rail_edge(b, a), "reverse duplicate refused");
        assert!(!hs.add_rail_edge(a, a), "self-loop refused");
        assert!(!hs.add_rail_edge(a, 999), "unknown endpoint refused");
        assert_eq!(hs.rail_edges.len(), 2);
        // RON round-trip preserves the rail graph.
        let ron = ron::ser::to_string(&hs).expect("serialize");
        let back: HomeStructure = ron::from_str(&ron).expect("deserialize");
        assert_eq!(back.rail_nodes.len(), 3);
        assert_eq!(back.rail_edges.len(), 2);
        // Removing a node prunes its edges.
        hs.remove_rail_node(b);
        assert_eq!(hs.rail_nodes.len(), 2);
        assert!(hs.rail_edges.is_empty(), "both edges touched b -> pruned");
        assert!(hs.remove_rail_edge(0) == false, "no edges left to remove by index");
    }

    /// Total wall vertices across BOTH the legacy `walls` family and the per-material `material_walls`
    /// groups -- the home path now emits per-material groups (v0.552) instead of one merged family.
    fn wall_vcount(m: &HomesteadMeshes) -> usize {
        m.walls.0.len() + m.material_walls.iter().map(|w| w.0.len()).sum::<usize>()
    }

    #[test]
    fn wall_material_registry_parses() {
        // Locks the embedded wall_materials.ron against a syntax break (which would otherwise
        // silently degrade every wall to grid-grey). Update the count if you add/remove a material.
        let mats = wall_materials();
        assert_eq!(mats.len(), 11, "all 11 wall materials parse");
        // The two guards (ship homes increment 7) name the guard row, the greenhouse's glass a build
        // of data/homes/greenhouses.ron; every other material none.
        let forms: Vec<&str> = mats.iter().filter_map(|m| m.form.as_deref()).collect();
        assert_eq!(forms, ["guard", "guard", "venlo"]);
        let builds = crate::greenhouse::Builds::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
        assert!(builds.of("venlo").is_some(), "the greenhouse's glass names a build that is there");
        let steel = wall_material(1).expect("steel id 1 present");
        assert_eq!(steel.name, "Steel");
        assert_eq!(steel.color.3, 1.0, "steel is opaque");
        assert!(wall_material(4).expect("glass id 4").color.3 < 1.0, "tempered glass is transparent");
    }

    /// A RECTANGLE LESS ITS HOLES: the pieces never overlap, cover everything but the holes, and are
    /// the one rectangle where there is no hole. Two holes that overlap each other are taken out once.
    #[test]
    fn a_floor_less_its_holes_covers_the_rest_once() {
        let whole = (0.0, 0.0, 10.0, 8.0);
        assert_eq!(rect_without(whole, &[]), vec![whole]);
        let area = |r: &(f32, f32, f32, f32)| (r.2 - r.0) * (r.3 - r.1);
        for (holes, open) in [
            (vec![(4.0, 3.0, 6.0, 5.0)], 4.0),                         // in the middle
            (vec![(-1.0, 3.0, 2.0, 9.0)], 10.0),                       // over the edge
            (vec![(1.0, 1.0, 4.0, 4.0), (3.0, 3.0, 5.0, 5.0)], 12.0),  // overlapping
            (vec![(0.0, 0.0, 10.0, 8.0)], 80.0),                       // all of it
            (vec![(12.0, 1.0, 14.0, 2.0)], 0.0),                       // beside it
        ] {
            let pieces = rect_without(whole, &holes);
            let sum: f32 = pieces.iter().map(area).sum();
            assert!((sum - (80.0 - open)).abs() < 1e-3, "{holes:?}: {sum} m2 of floor in {pieces:?}");
            for (i, a) in pieces.iter().enumerate() {
                let hit = |b: &(f32, f32, f32, f32)| a.0 < b.2 - 1e-4 && b.0 < a.2 - 1e-4 && a.1 < b.3 - 1e-4 && b.1 < a.3 - 1e-4;
                assert!(!pieces[i + 1..].iter().any(hit), "{holes:?}: two pieces overlap in {pieces:?}");
                assert!(!holes.iter().any(hit), "{holes:?}: a piece lies in a hole in {pieces:?}");
            }
        }
    }

    #[test]
    fn box_generates_floor_ceiling_and_outer_walls() {
        let m = box_only().generate_meshes();
        assert_eq!(m.floors.len(), 1, "one floor for the box");
        assert!(!m.ceilings.0.is_empty(), "ceiling generated");
        assert!(wall_vcount(&m) > 0, "outer walls generated");
        assert_eq!(m.room_info.len(), 1, "one 'home' room for now");
        assert_eq!(m.room_info[0].id, "home");
        assert_eq!(m.room_info[0].dimensions, Vec3::new(55.0, 3.0, 89.0));
        assert_eq!(m.room_info[0].center, Vec3::new(27.5, 1.5, 44.5));
    }

    fn wall(a: (f32, f32), b: (f32, f32), openings: Vec<Opening>) -> InteriorWall {
        InteriorWall { divides: false, part: Default::default(), finish: Default::default(), a, b, base: 0.0, height: 3.0, material: 1, openings, thickness: None, layers: Vec::new() }
    }

    #[test]
    fn road_centerline_curves_through_a_through_node_but_stays_straight_when_isolated() {
        let mut h = HomeStructure {
            width: 30.0, depth: 30.0, height: 3.0, shell_material: 1, roof_material: 4, open_roof: false, finishes: Default::default(),
            walls: Vec::new(), shell_thickness: None, open_shell: Vec::new(), floors: Vec::new(), lights: Vec::new(), spawn: None,
            structures: Vec::new(), road_nodes: Vec::new(), road_edges: Vec::new(), zones: Vec::new(), rail_nodes: Vec::new(), rail_edges: Vec::new(), shell_finish: Default::default(), water: Default::default(),
        };
        // A right-angle chain A(0,0) - B(10,0) - C(10,10): B is a degree-2 through-node.
        h.road_nodes.push(RoadNode { id: 1, pos: (0.0, 0.0) });
        h.road_nodes.push(RoadNode { id: 2, pos: (10.0, 0.0) });
        h.road_nodes.push(RoadNode { id: 3, pos: (10.0, 10.0) });
        h.road_edges.push(RoadEdge { from: 1, to: 2, class: "residential".into(), width: 4.0 });
        h.road_edges.push(RoadEdge { from: 2, to: 3, class: "residential".into(), width: 4.0 });
        // The A-B edge should BEND toward C near B (some sample leaves the z=0 line).
        let ab = h.road_edge_centerline(&h.road_edges[0]);
        assert!(ab.len() >= 3, "centerline is sampled");
        assert_eq!(ab.first().copied(), Some((0.0, 0.0)), "starts at A");
        assert!((ab.last().unwrap().0 - 10.0).abs() < 1e-3 && ab.last().unwrap().1.abs() < 1e-3, "ends at B");
        assert!(ab.iter().any(|p| p.1.abs() > 0.05), "the A-B edge curves off the straight z=0 line");

        // An ISOLATED straight edge stays straight (all samples on the z=0 line).
        let mut h2 = h.clone();
        h2.road_edges.clear();
        h2.road_nodes = vec![RoadNode { id: 1, pos: (0.0, 0.0) }, RoadNode { id: 2, pos: (10.0, 0.0) }];
        h2.road_edges.push(RoadEdge { from: 1, to: 2, class: "residential".into(), width: 4.0 });
        let iso = h2.road_edge_centerline(&h2.road_edges[0]);
        assert!(iso.iter().all(|p| p.1.abs() < 1e-3), "an isolated edge is a straight line");
    }

    #[test]
    fn paired_train_platforms_render_a_rail_track_once() {
        let mut h = HomeStructure {
            width: 40.0, depth: 40.0, height: 3.0, shell_material: 1, roof_material: 4, open_roof: false, finishes: Default::default(),
            walls: Vec::new(), shell_thickness: None, open_shell: Vec::new(), floors: Vec::new(), lights: Vec::new(), spawn: None,
            structures: Vec::new(), road_nodes: Vec::new(), road_edges: Vec::new(), zones: Vec::new(), rail_nodes: Vec::new(), rail_edges: Vec::new(), shell_finish: Default::default(), water: Default::default(),
        };
        let base = wall_vcount(&h.generate_meshes());
        // Two train platforms; unpaired -> no track yet.
        h.structures.push(PlacedStructure { id: "train-1".into(), type_id: "train".into(), pos: (5.0, 0.0, 5.0), rot_deg: 0.0, pair: None });
        h.structures.push(PlacedStructure { id: "train-2".into(), type_id: "train".into(), pos: (25.0, 0.0, 5.0), rot_deg: 0.0, pair: None });
        let unpaired = wall_vcount(&h.generate_meshes());
        // Pair them BOTH ways -> a rail track appears, and it is drawn only ONCE (dedup).
        h.structures[0].pair = Some("train-2".into());
        let one_way = wall_vcount(&h.generate_meshes());
        assert!(one_way > unpaired, "pairing two platforms renders a rail track");
        h.structures[1].pair = Some("train-1".into());
        let both_ways = wall_vcount(&h.generate_meshes());
        assert_eq!(both_ways, one_way, "a mutual pair draws the track once (deduped)");
        let _ = base;
    }

    #[test]
    fn road_graph_meshes_edges_and_node_removal_prunes() {
        let mut h = HomeStructure {
            width: 20.0, depth: 20.0, height: 3.0, shell_material: 1, roof_material: 4, open_roof: false, finishes: Default::default(),
            walls: Vec::new(), shell_thickness: None, open_shell: Vec::new(), floors: Vec::new(), lights: Vec::new(), spawn: None,
            structures: Vec::new(), road_nodes: Vec::new(), road_edges: Vec::new(), zones: Vec::new(), rail_nodes: Vec::new(), rail_edges: Vec::new(), shell_finish: Default::default(), water: Default::default(),
        };
        let n1 = h.unique_road_node_id();
        h.road_nodes.push(RoadNode { id: n1, pos: (2.0, 2.0) });
        let n2 = h.unique_road_node_id();
        assert_ne!(n1, n2, "fresh ids are unique");
        h.road_nodes.push(RoadNode { id: n2, pos: (18.0, 2.0) });
        h.road_edges.push(RoadEdge { from: n1, to: n2, class: "residential".into(), width: 5.0 });
        // The edge contributes ribbon geometry: a home with the edge has more wall verts than without.
        let with_edge = wall_vcount(&h.generate_meshes());
        let mut bare = h.clone();
        bare.road_edges.clear();
        assert!(with_edge > wall_vcount(&bare.generate_meshes()), "the road edge added ribbon geometry");
        // Removing a node prunes the edge that touched it.
        h.remove_road_node(n1);
        assert!(h.road_edges.is_empty(), "removing a node drops edges touching it");
        assert_eq!(h.road_nodes.len(), 1);
    }

    #[test]
    fn surface_layers_drive_exposed_material_and_total_thickness() {
        let mut w = wall((0.0, 0.0), (4.0, 0.0), vec![]);
        w.thickness = Some(0.10);
        assert_eq!(w.exposed_material(), 1, "bare wall exposes its base material");
        assert!((w.total_thickness() - 0.10).abs() < 1e-4, "no layers -> just the wall");
        // Coat it: aluminum (5) on top, then HDPE (8) added on top of THAT -> 8 is exposed.
        w.layers.push(SurfaceLayer { material: 5, thickness_m: 0.02 });
        w.layers.insert(0, SurfaceLayer { material: 8, thickness_m: 0.01 });
        assert_eq!(w.exposed_material(), 8, "the top (first) layer is the exposed face");
        assert!((w.total_thickness() - 0.13).abs() < 1e-4, "wall + both coats = 13 cm");
    }

    #[test]
    fn clip_pulls_a_mid_span_t_back_to_the_face() {
        // M runs along +X at z=0, 0.4 m thick (half 0.2). W comes up from (5,-3) and its end (5,0.1)
        // lands INSIDE M's body; it should clip back to M's NEAR face at z = -0.2.
        let m = InteriorWall { divides: false, part: Default::default(), finish: Default::default(), a: (0.0, 0.0), b: (10.0, 0.0), base: 0.0, height: 3.0, material: 1, openings: vec![], thickness: Some(0.4), layers: Vec::new() };
        let w = InteriorWall { divides: false, part: Default::default(), finish: Default::default(), a: (5.0, -3.0), b: (5.0, 0.1), base: 0.0, height: 3.0, material: 1, openings: vec![], thickness: Some(0.1), layers: Vec::new() };
        let walls = vec![m, w];
        let (clipped, dist) = clip_end_to_walls((5.0, 0.1), (5.0, -3.0), 1, &walls, |_| true);
        assert!((clipped.1 + 0.2).abs() < 1e-3, "clipped to M near face z=-0.2, got {clipped:?}");
        assert!(dist > 0.0, "end was pulled back, dist {dist}");
    }

    #[test]
    fn clip_leaves_a_free_end_alone() {
        let m = InteriorWall { divides: false, part: Default::default(), finish: Default::default(), a: (0.0, 0.0), b: (10.0, 0.0), base: 0.0, height: 3.0, material: 1, openings: vec![], thickness: Some(0.4), layers: Vec::new() };
        let walls = vec![m];
        let (clipped, dist) = clip_end_to_walls((5.0, 5.0), (5.0, 3.0), 99, &walls, |_| true);
        assert_eq!(dist, 0.0, "a free end in open space is unchanged");
        assert!((clipped.0 - 5.0).abs() < 1e-6 && (clipped.1 - 5.0).abs() < 1e-6);
    }

    #[test]
    fn miter_a_end_is_inner_and_outer_corner() {
        // Wall going +X from a=(0,0), half 0.5; adjacent wall going +Z away from a, half 0.5 (a 90 deg
        // L). The wall's left (z=+0.5) face meets the adjacent's near face at the INNER corner (0.5,0.5);
        // the right (z=-0.5) face at the OUTER corner (-0.5,-0.5).
        let (l, r) =
            wall_end_miter((0.0, 0.5), (0.0, -0.5), (1.0, 0.0), (0.0, 0.0), (0.0, 1.0), 0.5, true).unwrap();
        assert!((l.0 - 0.5).abs() < 1e-4 && (l.1 - 0.5).abs() < 1e-4, "a-end left, got {l:?}");
        assert!((r.0 + 0.5).abs() < 1e-4 && (r.1 + 0.5).abs() < 1e-4, "a-end right, got {r:?}");
    }

    #[test]
    fn miter_b_end_flips_the_adjacent_side() {
        // Same wall east, but its b-end at (10,0) with the adjacent going +Z away from b. The flush
        // miter sits at the INNER (9.5,0.5) + OUTER (10.5,-0.5) corners -- proving the a/b-end side flip.
        let (l, r) = wall_end_miter((0.0, 0.5), (0.0, -0.5), (1.0, 0.0), (10.0, 0.0), (0.0, 1.0), 0.5, false)
            .unwrap();
        assert!((l.0 - 9.5).abs() < 1e-4 && (l.1 - 0.5).abs() < 1e-4, "b-end left, got {l:?}");
        assert!((r.0 - 10.5).abs() < 1e-4 && (r.1 + 0.5).abs() < 1e-4, "b-end right, got {r:?}");
    }

    #[test]
    fn miter_corner_is_shared_flush_by_both_walls() {
        // The two walls of an L must produce the SAME touching corner at their shared node (a flush
        // miter -- no gap, no overlap). Compute each wall's end corners at the shared node and assert
        // their touching corners coincide.
        let half = 0.5;
        let c = (20.0, 10.0);
        // Wall 1 east: a=(10,10) b=(20,10); its b-end is at c, fwd=(1,0). Adjacent (wall 2) goes +Z.
        let w1l = v_add(c, v_scale(v_perp((1.0, 0.0)), half));
        let w1r = v_add(c, v_scale(v_perp((1.0, 0.0)), -half));
        let (w1_l, w1_r) = wall_end_miter(w1l, w1r, (1.0, 0.0), c, (0.0, 1.0), half, false).unwrap();
        // Wall 2 north: a=(20,10) b=(20,20); its a-end is at c, fwd=(0,1). Adjacent (wall 1) dir away
        // from c is -X = (-1,0).
        let w2l = v_add(c, v_scale(v_perp((0.0, 1.0)), half));
        let w2r = v_add(c, v_scale(v_perp((0.0, 1.0)), -half));
        let (w2_l, w2_r) = wall_end_miter(w2l, w2r, (0.0, 1.0), c, (-1.0, 0.0), half, true).unwrap();
        // The walls share the join edge: w1's left == w2's right and w1's right == w2's left (they
        // approach the shared edge from opposite sides), so the set of corners must match.
        let near = |a: V2, b: V2| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3;
        let w1 = [w1_l, w1_r];
        assert!(
            w1.iter().any(|p| near(*p, w2_l)) && w1.iter().any(|p| near(*p, w2_r)),
            "walls share their miter corners: w1 {w1_l:?}/{w1_r:?} vs w2 {w2_l:?}/{w2_r:?}"
        );
    }

    #[test]
    fn an_interior_wall_adds_geometry() {
        let four_walls = wall_vcount(&box_only().generate_meshes());
        let mut h = box_only();
        h.walls.push(wall((10.0, 0.0), (10.0, 40.0), Vec::new()));
        let with_wall = wall_vcount(&h.generate_meshes());
        assert!(with_wall > four_walls, "an interior wall segment adds wall vertices");
    }

    #[test]
    fn openings_cut_the_wall() {
        let empty_box = wall_vcount(&box_only().generate_meshes());
        // A door spanning the wall's full width + height -> the whole wall is the opening -> the
        // interior wall contributes NO geometry (only the box's outer walls remain).
        let mut full = box_only();
        full.walls.push(wall(
            (10.0, 0.0),
            (10.0, 40.0),
            vec![Opening { kind: OpeningKind::Door, at: 0.0, width: 40.0, sill: 0.0, height: 3.0, style: "swing".into(), open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: Vec::new() }],
        ));
        assert_eq!(wall_vcount(&full.generate_meshes()), empty_box, "a full-size door leaves no wall");
        // A small centered door -> piers on both sides + a header -> more than the empty box.
        let mut partial = box_only();
        partial.walls.push(wall(
            (10.0, 0.0),
            (10.0, 40.0),
            vec![Opening { kind: OpeningKind::Door, at: 18.0, width: 1.0, sill: 0.0, height: 2.1, style: "slide".into(), open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: Vec::new() }],
        ));
        assert!(wall_vcount(&partial.generate_meshes()) > empty_box, "a partial door leaves piers + a header");
    }

    #[test]
    fn save_round_trips_with_openings() {
        let h = HomeStructure {
            width: 55.0,
            depth: 89.0,
            height: 3.0,
            shell_material: 1,
            roof_material: 4, open_roof: false, finishes: Default::default(),
            walls: vec![wall(
                (5.0, 5.0),
                (5.0, 30.0),
                vec![
                    Opening { kind: OpeningKind::Door, at: 2.0, width: 1.0, sill: 0.0, height: 2.1, style: "iris".into(), open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: Vec::new() },
                    Opening { kind: OpeningKind::Window, at: 10.0, width: 1.5, sill: 1.0, height: 1.2, style: "fixed".into(), open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: Vec::new() },
                ],
            )],
            shell_thickness: None, open_shell: Vec::new(), floors: Vec::new(), lights: Vec::new(), spawn: None, structures: Vec::new(), road_nodes: Vec::new(), road_edges: Vec::new(), zones: Vec::new(), rail_nodes: Vec::new(), rail_edges: Vec::new(), shell_finish: Default::default(), water: Default::default(),
        };
        let tmp = std::env::temp_dir().join(format!("humanity_home_structure_rt_{}.ron", std::process::id()));
        h.save(&tmp).expect("save");
        let back = HomeStructure::load(&tmp).expect("reload");
        assert_eq!(back.width, 55.0);
        assert_eq!(back.walls.len(), 1);
        assert_eq!(back.walls[0].a, (5.0, 5.0));
        assert_eq!(back.walls[0].openings.len(), 2);
        assert_eq!(back.walls[0].openings[0].kind, OpeningKind::Door);
        assert_eq!(back.walls[0].openings[0].style, "iris");
        assert_eq!(back.walls[0].openings[1].kind, OpeningKind::Window);
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn is_locked_generalizes_the_legacy_bool() {
        use crate::lock_types::LockState;
        // No locks -> falls back to the legacy `locked` bool (zero behaviour change).
        let mut op = Opening { kind: OpeningKind::Door, at: 1.0, width: 1.0, sill: 0.0, height: 2.1, style: "swing".into(), open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: Vec::new() };
        assert!(!op.is_locked());
        op.locked = true;
        assert!(op.is_locked(), "empty locks -> legacy bool");
        // With locks, the bool is ignored: locked iff any lock is not open.
        op.locked = false;
        op.locks = vec![
            LockInstance { type_id: "metal_key".into(), state: LockState::Unlocked, secret: None, offset: 0.0 },
            LockInstance { type_id: "keypad".into(), state: LockState::Locked, secret: None, offset: 0.0 },
        ];
        assert!(op.is_locked(), "one Locked lock secures the door");
        op.locks[1].state = LockState::Broken;
        assert!(!op.is_locked(), "all locks open/broken -> passable");
    }

    #[test]
    fn locks_round_trip_through_save() {
        use crate::lock_types::LockState;
        let h = HomeStructure {
            width: 20.0, depth: 20.0, height: 3.0, shell_material: 1, roof_material: 4, open_roof: false, finishes: Default::default(), shell_thickness: None, open_shell: Vec::new(), floors: Vec::new(), lights: Vec::new(), spawn: None, structures: Vec::new(), road_nodes: Vec::new(), road_edges: Vec::new(), zones: Vec::new(), rail_nodes: Vec::new(), rail_edges: Vec::new(), shell_finish: Default::default(), water: Default::default(),
            walls: vec![wall((2.0, 2.0), (2.0, 12.0), vec![
                Opening { kind: OpeningKind::Door, at: 2.0, width: 1.0, sill: 0.0, height: 2.1, style: "swing".into(), open_dist: 2.6, locked: false, auto_open: false, control_panel: true,
                    locks: vec![
                        LockInstance { type_id: "keypad".into(), state: LockState::Locked, secret: Some("1234".into()), offset: 0.0 },
                        LockInstance { type_id: "crank".into(), state: LockState::Unlocked, secret: None, offset: 0.1 },
                    ] },
            ])],
        };
        let tmp = std::env::temp_dir().join(format!("humanity_locks_rt_{}.ron", std::process::id()));
        h.save(&tmp).expect("save");
        let back = HomeStructure::load(&tmp).expect("reload");
        let locks = &back.walls[0].openings[0].locks;
        assert_eq!(locks.len(), 2);
        assert_eq!(locks[0].type_id, "keypad");
        assert_eq!(locks[0].state, LockState::Locked);
        assert_eq!(locks[0].secret.as_deref(), Some("1234"));
        assert_eq!(locks[1].type_id, "crank");
        assert_eq!(locks[1].state, LockState::Unlocked);
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn placed_lights_round_trip_through_save() {
        let mut h = box_only();
        h.lights = vec![
            PlacedLight { type_id: "ceiling_panel".into(), pos: (27.5, 2.7, 44.5), dir: (0.0, -1.0, 0.0), on: true, color: None, lumens: Some(1200.0), range: None, path: vec![(30.0, 2.7, 44.5), (30.0, 2.7, 48.0)], subdivision: 8 },
            PlacedLight { type_id: "warm_lamp".into(), pos: (5.0, 1.0, 5.0), dir: (0.0, 0.0, 0.0), on: false, color: Some((1.0, 0.5, 0.2)), lumens: None, range: Some(3.0), path: Vec::new(), subdivision: 0 },
        ];
        let tmp = std::env::temp_dir().join(format!("humanity_lights_rt_{}.ron", std::process::id()));
        h.save(&tmp).expect("save");
        let back = HomeStructure::load(&tmp).expect("reload");
        assert_eq!(back.lights.len(), 2);
        assert_eq!(back.lights[0].type_id, "ceiling_panel");
        assert!((back.lights[0].pos.1 - 2.7).abs() < 1e-4);
        assert_eq!(back.lights[0].lumens, Some(1200.0));
        assert_eq!(back.lights[0].subdivision, 8, "corner subdivision survives the round trip");
        assert!(!back.lights[1].on, "a placed-but-off light survives");
        assert_eq!(back.lights[1].color, Some((1.0, 0.5, 0.2)));
        assert_eq!(back.lights[1].subdivision, 0, "an explicit sharp (0) strip stays sharp");
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn introspection_json_is_valid_with_a_derived_block() {
        let mut h = box_only();
        h.walls = vec![InteriorWall { divides: false, part: Default::default(), finish: Default::default(), a: (5.0, 5.0), b: (10.0, 5.0), base: 0.0, height: 3.0, material: 1, openings: vec![], thickness: None, layers: Vec::new() }];
        let s = h.to_introspection_json();
        let v: serde_json::Value = serde_json::from_str(&s).expect("valid JSON");
        let d = &v["derived"];
        assert_eq!(d["wall_count"], 1);
        assert!((d["walls"][0]["length_m"].as_f64().unwrap() - 5.0).abs() < 1e-4);
        assert!(d["corners"].as_array().unwrap().len() >= 2, "two wall ends -> two corners");
    }

    #[test]
    fn co_located_corners_quantize_to_one_point() {
        // Two corners a hair apart (sub-grid residue) snap to the SAME grid point -> byte-identical,
        // so they read as one orb and drag together (the v0.574 overlapping-node fix).
        let a = quantize_corner((5.021, 12.013));
        let b = quantize_corner((5.018, 12.009));
        assert_eq!(a, b, "near-co-located corners quantize to one point: {a:?} vs {b:?}");
        // On-grid corners are unchanged (idempotent), and a full grid step apart stays distinct.
        assert_eq!(quantize_corner((5.05, 12.0)), (5.05, 12.0));
        assert_ne!(quantize_corner((5.0, 0.0)), quantize_corner((5.05, 0.0)));
    }

    #[test]
    fn empty_box_is_one_home_room() {
        let rooms = box_only().detect_rooms();
        assert_eq!(rooms.len(), 1, "an empty box is one room");
        assert_eq!(rooms[0].id, "home");
        assert!(rooms[0].is_spawn_room);
    }

    #[test]
    fn a_full_partition_wall_splits_into_two_rooms() {
        let mut h = box_only();
        // A wall spanning the full depth at x=27 reaches both perimeter walls -> left + right rooms.
        h.walls.push(wall((27.0, 0.0), (27.0, 89.0), Vec::new()));
        let rooms = h.detect_rooms();
        assert_eq!(rooms.len(), 2, "a full-depth wall splits the box into two rooms, got {}", rooms.len());
        assert_eq!(rooms.iter().filter(|r| r.is_spawn_room).count(), 1, "exactly one spawn room");
    }

    #[test]
    fn a_partial_wall_does_not_enclose_a_room() {
        let mut h = box_only();
        // A stub wall that does not reach the far side leaves the interior one open region.
        h.walls.push(wall((27.0, 0.0), (27.0, 40.0), Vec::new()));
        assert_eq!(h.detect_rooms().len(), 1, "a partial wall does not partition the box");
    }

    /// Room identity (room-identity increment): a flood-filled room whose CENTRE lies inside a zone's
    /// footprint takes that zone's id + room_type; a room no zone covers keeps its anonymous room_N.
    /// Written before the join existed: it failed then with ids "room_1" / "room_2" and no room_type.
    #[test]
    fn a_covering_zone_names_the_room_it_covers_and_uncovered_rooms_stay_room_n() {
        let mut h = HomeStructure { width: 20.0, depth: 20.0, ..box_only() };
        // One full partition at x=10 -> a west room (centre ~(5,10)) and an east room (centre ~(15,10)).
        h.walls.push(wall((10.0, 0.0), (10.0, 20.0), Vec::new()));
        // A zone over the WEST half only, naming a rooms.ron key.
        h.zones.push(Zone { finish: Default::default(),
            id: "west-lab".to_string(),
            type_id: "room_study".to_string(),
            origin: (0.0, 0.0, 0.0),
            size: (10.0, 3.0, 20.0),
            label: "West lab".to_string(),
            room_type: Some("computer".to_string()),
        });
        let rooms = h.detect_rooms();
        assert_eq!(rooms.len(), 2, "the partition still yields exactly two rooms");
        let west = rooms.iter().find(|r| r.center.x < 10.0).expect("a room west of the wall");
        let east = rooms.iter().find(|r| r.center.x > 10.0).expect("a room east of the wall");
        assert_eq!(west.id, "west-lab", "the covered room takes the zone's id, got {}", west.id);
        assert_eq!(west.room_type.as_deref(), Some("computer"), "and the zone's room_type");
        assert_eq!(west.label, "West lab", "and the zone's label");
        assert!(east.id.starts_with("room_"), "the uncovered room keeps room_N, got {}", east.id);
        assert!(east.room_type.is_none(), "an uncovered room has no room_type");
        // The join is by CENTRE, not by any overlap: a zone that merely touches the west room's edge
        // (x 8..12 straddles the wall, centre of neither room inside it) names nothing.
        h.zones[0].origin = (8.0, 0.0, 0.0);
        h.zones[0].size = (4.0, 3.0, 20.0);
        let rooms = h.detect_rooms();
        assert!(rooms.iter().all(|r| r.id.starts_with("room_")), "a non-covering zone names no room: {:?}",
            rooms.iter().map(|r| r.id.as_str()).collect::<Vec<_>>());
    }

    /// Data integrity for the shipped files (room-identity increment): every zone_types.ron row
    /// parses with a unique id, a label, a purpose and a positive size; the great room's type is one
    /// of them; every zone in the assembled ship (the ship file plus data/homes/shipped/homestead.ron) names a real zone type; every `room_type` any zone
    /// sets is a data/rooms.ron key; and no two zones on one storey of the home body overlap in plan (touching
    /// edges are fine, shared interior is not), which is the reviewer's "overlapping rect" trap.
    #[test]
    fn shipped_zone_types_parse_and_every_ship_structure_room_type_is_a_rooms_ron_key() {
        let zt = crate::structure::zone_types();
        assert!(!zt.is_empty(), "zone_types.ron parses (an empty registry means a parse error was logged)");
        let mut seen = std::collections::HashSet::new();
        for t in zt {
            assert!(seen.insert(t.id.as_str()), "zone type id '{}' is listed twice", t.id);
            assert!(!t.label.trim().is_empty() && !t.purpose.trim().is_empty(), "'{}' has a label + purpose", t.id);
            assert!(t.default_size.0 > 0.0 && t.default_size.1 > 0.0 && t.default_size.2 > 0.0, "'{}' size", t.id);
        }
        let common = crate::structure::zone_type("room_common").expect("the great room's zone type is a zone type");
        assert_eq!(common.label, "Common room");

        let reg = crate::room_types::RoomTypeRegistry::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
        assert!(reg.types.contains_key("livingroom"), "rooms.ron has the livingroom entry");
        // The assembled ship (ship file + the homestead on its default plot), and the districts
        // that moved up to ship level in increment 1a.
        let data_dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = crate::ship_structure::ShipStructure::load_and_assemble_shipped(&data_dir, None)
            .expect("the shipped ship assembles");
        for d in &ship.districts {
            assert!(
                crate::structure::zone_type(&d.type_id).is_some(),
                "district '{}' names unknown zone type '{}'", d.id, d.type_id
            );
        }
        let mut room_typed = 0usize;
        for sz in &ship.zones {
            for z in &sz.body.zones {
                assert!(
                    crate::structure::zone_type(&z.type_id).is_some(),
                    "zone '{}' in body '{}' names unknown zone type '{}'", z.id, sz.id, z.type_id
                );
                if let Some(rt) = &z.room_type {
                    room_typed += 1;
                    assert!(reg.types.contains_key(rt), "zone '{}' names room_type '{}', not a rooms.ron key", z.id, rt);
                }
            }
        }
        assert!(room_typed >= 9, "the house zones carry room types (got {room_typed})");

        // The great room of the two-storey homestead (the test fixture since 2026-12-18) sits in
        // the home body with its function wired, and overlaps nothing. Since 2026-11-13 the screens
        // den is its east end (the 2026-11-13 room program; docs/design/home-grid.md section 17):
        // its zone runs to the
        // house's east wall, the shell at x 55, and the living room's actions carry the den's
        // workstation ones beside its own.
        let two_storey = crate::test_homes::two_storey_homestead().body;
        let home = &two_storey;
        let gr = home.zones.iter().find(|z| z.id == "room-common").expect("the great room's zone is placed");
        assert_eq!(gr.type_id, "room_common");
        assert_eq!(gr.room_type.as_deref(), Some("livingroom"));
        assert!((gr.origin.0 + gr.size.0 - home.width).abs() < 1e-3, "the great room runs to the east wall, the screens den in it: {gr:?}");
        let actions = home.room_actions_for("room-common", &reg);
        for a in ["gather", "use_terminal", "open_chat"] {
            assert!(actions.contains(&a.to_string()), "the great room's actions resolve, the den's among them ({a}): {actions:?}");
        }
        // On one storey (ship homes increment 7): the upstairs bedroom stands over the dining room,
        // the same rectangle a storey up, and that is no overlap. A zone wholly inside another is a
        // room inside it, which the room finder names by the smaller (the shipped homestead's lift
        // tower in its warm glass, its trunk's shaft in its command center, 2026-12-18).
        let shipped = ship.zones[ship.home_zone_index()].body.clone();
        for home in [&two_storey, &shipped] {
            for (i, a) in home.zones.iter().enumerate() {
                for b in home.zones.iter().skip(i + 1) {
                    if home.storey_of_zone(a) != home.storey_of_zone(b) {
                        continue;
                    }
                    let overlap_x = a.origin.0 < b.origin.0 + b.size.0 && b.origin.0 < a.origin.0 + a.size.0;
                    let overlap_z = a.origin.2 < b.origin.2 + b.size.2 && b.origin.2 < a.origin.2 + a.size.2;
                    let within = |p: &Zone, q: &Zone| {
                        p.origin.0 >= q.origin.0 - 1e-3 && p.origin.2 >= q.origin.2 - 1e-3 && p.origin.0 + p.size.0 <= q.origin.0 + q.size.0 + 1e-3 && p.origin.2 + p.size.2 <= q.origin.2 + q.size.2 + 1e-3
                    };
                    assert!(!(overlap_x && overlap_z) || within(a, b) || within(b, a), "zones '{}' and '{}' overlap in plan", a.id, b.id);
                }
            }
        }
    }

    /// The shipped home's walls really enclose the rooms its zones name, and the join lands:
    /// `detect_rooms` on the real home (data/homes/shipped/homestead.ron) yields one room per authored room zone, each
    /// carrying that zone's id and room_type, each sitting inside the rect the zone declares.
    ///
    /// The great room and the kitchen are checked by name because other things point at them
    /// (the screens rig parks in the great room's screens den; the kitchen is the cooking station). Their
    /// COORDINATES come from the authored zone rather than being written here again, so moving a
    /// room in the data file is a data change, not a code change. What this test is really for is
    /// the failure where a wall stops short and two rooms merge into one: that shows up as a
    /// missing id, a centre outside its rect, or a footprint much larger than the zone.
    ///
    /// Since the 2026-09-19 redesign every flood-filled room in the acre is covered by a zone, so
    /// the anonymous `room_N` fallback should no longer appear at all. That is asserted here
    /// because losing it silently would mean a room stopped being named, which is exactly the
    /// regression this test exists to catch.
    #[test]
    fn the_shipped_home_detects_every_room_its_zones_name() {
        // The shipped homestead (a cell of the ring since 2026-12-18) and the two-storey homestead
        // these checks were first written for (the test fixture), each with its least room count.
        for (name, h, least) in [("the shipped homestead", shipped_home_body(), 9), ("the two-storey homestead", crate::test_homes::two_storey_homestead().body, 20)] {
            detects_every_room_its_zones_name(name, &h, least);
        }
        // The great room is detected as ONE room from its west wall (x 42) to the shell (x 55): the
        // screens den at its east end has no wall of its own since 2026-11-13.
        let rooms = crate::test_homes::two_storey_homestead().body.detect_rooms();
        let gr = rooms.iter().find(|r| r.id == "room-common").expect("the great room is detected");
        assert_eq!(gr.room_type.as_deref(), Some("livingroom"));
        assert!(gr.center.x - gr.dimensions.x * 0.5 < 43.0 && gr.center.x + gr.dimensions.x * 0.5 > 54.5, "the great room spans the den too: {:?} {:?}", gr.center, gr.dimensions);
        let kitchen = rooms.iter().find(|r| r.id == "room-kitchen").expect("the kitchen zone names its room");
        assert_eq!(kitchen.room_type.as_deref(), Some("kitchen"));
    }

    fn detects_every_room_its_zones_name(name: &str, h: &HomeStructure, least: usize) {
        let rooms = h.detect_rooms();
        let ids: Vec<&str> = rooms.iter().map(|r| r.id.as_str()).collect();

        // Only zones that sit INSIDE the home's box are room zones. (The mothership's macro
        // districts used to sit in this body outside the 55 x 89 box; since increment 1a they are
        // at ship level, so this filter keeps every zone, and stays as the guard it always was.)
        // And only those at least 1.5 m across: the room finder blocks a wall's half thickness and
        // half its 0.5 m cell either side of every wall, so a narrower space (the trunk's 1.0 x
        // 0.7 m shaft, a zone so its access door has a room on each side) holds no room.
        let room_zones: Vec<&Zone> = h
            .zones
            .iter()
            .filter(|z| z.origin.0 >= 0.0 && z.origin.2 >= 0.0 && z.origin.0 + z.size.0 <= h.width && z.origin.2 + z.size.2 <= h.depth)
            .filter(|z| z.size.0 >= 1.5 && z.size.2 >= 1.5)
            .collect();
        assert!(room_zones.len() >= least, "{name}: the home is partitioned into rooms, got {}", room_zones.len());

        for z in &room_zones {
            let r = rooms
                .iter()
                .find(|r| r.id == z.id)
                .unwrap_or_else(|| panic!("{name}: zone '{}' names no room; rooms are {ids:?}", z.id));
            assert_eq!(r.room_type.as_deref(), z.room_type.as_deref(), "{name}: room '{}' takes its zone's room type", z.id);
            assert!(
                r.center.x > z.origin.0 && r.center.x < z.origin.0 + z.size.0
                    && r.center.z > z.origin.2 && r.center.z < z.origin.2 + z.size.2,
                "{name}: room '{}' centre {:?} is outside its zone rect", z.id, r.center
            );
            // The flood-filled cell is the zone minus its wall thickness, never a merged pair of
            // rooms: allow half a metre of slack for the 0.5 m rasterisation grid.
            assert!(
                r.dimensions.x <= z.size.0 + 0.5 && r.dimensions.z <= z.size.2 + 0.5,
                "{name}: room '{}' footprint {:?} is bigger than its zone {:?}: a wall probably does not close",
                z.id, r.dimensions, z.size
            );
        }
        assert!(
            !rooms.iter().any(|r| r.id.starts_with("room_")),
            "{name}: every room in the home is named by a zone, but these are anonymous: {:?}",
            rooms.iter().filter(|r| r.id.starts_with("room_")).map(|r| r.id.as_str()).collect::<Vec<_>>()
        );
        let mut sorted = ids.clone();
        let n = sorted.len();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), n, "{name}: room ids stay unique after the zone join");
    }

    /// A zone's `room_type` round-trips through the editor's save format, and a zone WITHOUT one
    /// serializes with no `room_type` line at all (so an editor save leaves hand-authored zones
    /// textually untouched). Fails if the `skip_serializing_if` on `Zone::room_type` is dropped
    /// (the None line reappears) or if the field stops round-tripping.
    #[test]
    fn room_type_round_trips_and_is_omitted_when_none() {
        let mut h: HomeStructure = ron::from_str("(width: 20.0, depth: 20.0, height: 3.0)").expect("parses");
        h.add_zone("room_kitchen", (0.0, 0.0, 0.0), (4.0, 3.0, 4.0));
        h.add_zone("room_hall", (4.0, 0.0, 0.0), (4.0, 3.0, 4.0));
        h.zones[0].room_type = Some("kitchen".to_string());
        let config = ron::ser::PrettyConfig::default().struct_names(false);
        let text = ron::ser::to_string_pretty(&h, config).expect("serializes");
        assert!(text.contains("room_type: Some(\"kitchen\")"), "the set room type is written: {text}");
        assert_eq!(text.matches("room_type").count(), 1, "a zone with no room type writes no room_type line: {text}");
        let back: HomeStructure = ron::from_str(&text).expect("parses back");
        assert_eq!(back.zones[0].room_type.as_deref(), Some("kitchen"));
        assert_eq!(back.zones[1].room_type, None);
    }

    #[test]
    fn roof_defaults_to_glass_when_absent() {
        // A RON without roof_material gets the glass default (serde default = 4).
        let h: HomeStructure = ron::from_str("(width: 10.0, depth: 10.0, height: 3.0)").expect("parses");
        assert_eq!(h.roof_material, 4);
        assert!(h.roof_is_glass(), "the default roof is clear glass");
        // An explicit opaque roof reads back as not-glass.
        let opaque: HomeStructure =
            ron::from_str("(width: 10.0, depth: 10.0, height: 3.0, roof_material: 1)").expect("parses");
        assert!(!opaque.roof_is_glass());
    }

    /// The shipped home body: the SHIPPED homestead (data/homes/shipped/, never the checkout's
    /// data/homes/homestead.ron, the developer's own home), as the game sees it once assembled on the
    /// ship's default plot (increment 1a of docs/design/ship-homes-and-logistics.md).
    fn shipped_home_body() -> HomeStructure {
        let data_dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = crate::ship_structure::ShipStructure::load_and_assemble_shipped(&data_dir, None)
            .expect("the shipped ship assembles");
        ship.zones[ship.home_zone_index()].body.clone()
    }

    #[test]
    fn parses_the_shipped_home_structure() {
        let h = shipped_home_body();
        assert!(h.width > 0.0 && h.depth > 0.0 && h.height > 0.0);
    }

    /// Increment 2: a REAL home (its interior walls, doors and structures, not a test box) bakes
    /// into a neighbour's shell, and the door its corridor arrives at is cut through the shell: the
    /// east wall at the design's door point (local z 40), 2 m wide, as a plot's corridor makes it.
    /// The cut changes the shell's own wall geometry, and nothing else of the bake is lost. On the
    /// two-storey homestead (the test fixture since 2026-12-18): the shipped homestead stands in
    /// no shell (`open_shell` round its whole edge), so there is no shell wall to cut.
    #[test]
    fn the_shipped_home_bakes_into_a_shell_with_its_door_cut() {
        let h = crate::test_homes::two_storey_homestead().body;
        let door = ShellCut { edge: 1, at: 39.0, width: 2.0, base: 0.0, height: 2.2 };
        let shut = h.bake_shell_groups(&[]);
        let open = h.bake_shell_groups(&[door]);
        let verts = |g: &[(Vec<Vertex>, Vec<u32>, [f32; 3])]| g.iter().map(|(v, _, _)| v.len()).sum::<usize>();
        assert!(verts(&shut) > 0 && shut.iter().all(|(v, i, _)| !v.is_empty() && i.len() % 3 == 0), "the real home bakes real, triangulated geometry");
        assert_eq!(open.len(), shut.len(), "the door cut keeps every colour group");
        assert_ne!(verts(&open), verts(&shut), "the door is cut through the shell ({} vertices shut, {} open)", verts(&shut), verts(&open));
    }
}

/// Ship homes increment 7, Wave 0 (docs/design/ship-homes-increment-7-plan.md sections 2 and 5):
/// the storey shapes, and the proof that a body using none of them is exactly what it was.
#[cfg(test)]
mod storey_tests {
    use super::*;

    fn body(text: &str) -> HomeStructure {
        ron::from_str(text).expect("the test body parses")
    }

    fn slab(a: (f32, f32), b: (f32, f32), top: f32) -> FloorSlab {
        FloorSlab { a, b, top, thickness: 0.25, material: SlabMaterial::Solid, label: None, roof_eaves: None, climbs: None, greenhouse: None }
    }

    fn zone(id: &str, origin: (f32, f32, f32), size: (f32, f32, f32)) -> Zone {
        Zone { finish: Default::default(), id: id.into(), type_id: "residential".into(), origin, size, label: String::new(), room_type: None }
    }

    /// Where a room's floor is: the bottom of its box.
    fn floor_of(r: &RoomInfo) -> f32 {
        r.center.y - r.dimensions.y * 0.5
    }

    /// The two-storey test body: 10 x 10 x 6 m, a slab over the north half (z 0..5) at 3.0, a
    /// ground-floor wall along z 5 under the slab's edge, an upstairs wall along x 5 on the slab,
    /// which parts the upper floor in two and must not part the ground floor, and an upstairs zone
    /// on each side of it (above the ground a room exists only where a zone of its storey says).
    fn two_storeys() -> HomeStructure {
        body(
            "(width: 10.0, depth: 10.0, height: 6.0, \
             walls: [(a: (0.0, 5.0), b: (10.0, 5.0)), (a: (5.0, 0.0), b: (5.0, 5.0), base: 3.0)], \
             floors: [(a: (0.0, 0.0), b: (10.0, 5.0), top: 3.0)], \
             zones: [(id: \"up-west\", type_id: \"residential\", origin: (0.0, 3.0, 0.0), size: (5.0, 3.0, 5.0)), \
                     (id: \"up-east\", type_id: \"residential\", origin: (5.0, 3.0, 0.0), size: (5.0, 3.0, 5.0))])",
        )
    }

    /// STOREYS COME FROM THE SLABS: with none there is one storey, the ground to the roof; slab
    /// tops a few mm apart are one floor; a slab at the ground or the roof starts no storey; a
    /// height, a wall and a zone each belong to a storey (within `STOREY_EPS`, clamped at both
    /// ends); a wall stands in its base's storey and every storey it rises into; and a slab reads
    /// its default thickness, its corners either way round, its edges inside.
    ///
    /// Seen red 2026-10-20 with the de-duplication of slab tops removed from `storeys`: "two slabs
    /// 4 mm apart are one floor, and a slab at the ground or the roof starts no storey", left
    /// [Storey { floor: 0.0, top: 3.0 }, Storey { floor: 3.0, top: 3.004 }, Storey { floor: 3.004, top: 6.0 }].
    #[test]
    fn storeys_come_from_the_slabs() {
        let mut b = body("(width: 10.0, depth: 10.0, height: 6.0)");
        assert_eq!(b.storeys(), vec![Storey { floor: 0.0, top: 6.0 }], "with no slabs there is one storey, the ground to the roof");
        b.floors = vec![
            slab((0.0, 0.0), (10.0, 5.0), 3.0),
            slab((10.0, 10.0), (6.0, 5.0), 3.004),
            slab((0.0, 0.0), (2.0, 2.0), 0.0),
            slab((0.0, 0.0), (2.0, 2.0), 6.0),
        ];
        assert_eq!(
            b.storeys(),
            vec![Storey { floor: 0.0, top: 3.0 }, Storey { floor: 3.0, top: 6.0 }],
            "two slabs 4 mm apart are one floor, and a slab at the ground or the roof starts no storey"
        );
        for (y, k) in [(-1.0, 0), (0.0, 0), (2.9, 0), (2.995, 1), (3.0, 1), (5.0, 1), (9.0, 1)] {
            assert_eq!(b.storey_of_y(y), k, "the height {y} is on storey {k}");
        }
        let ground: InteriorWall = ron::from_str("(a: (0.0, 1.0), b: (4.0, 1.0))").unwrap();
        let upstairs: InteriorWall = ron::from_str("(a: (0.0, 1.0), b: (4.0, 1.0), base: 3.0)").unwrap();
        let tall: InteriorWall = ron::from_str("(a: (0.0, 1.0), b: (4.0, 1.0), height: 6.0)").unwrap();
        assert_eq!((b.storey_of_wall(&ground), b.storey_of_wall(&upstairs), b.storey_of_wall(&tall)), (0, 1, 0), "a wall is on the storey its base is on");
        assert_eq!((ground.y_range(), upstairs.y_range(), tall.y_range()), ((0.0, 3.0), (3.0, 6.0), (0.0, 6.0)));
        let st = b.storeys();
        let stands = |w: &InteriorWall| [wall_in_storey(&st, w, 0), wall_in_storey(&st, w, 1)];
        assert_eq!(stands(&ground), [true, false], "a ground wall up to the slab is not upstairs");
        assert_eq!(stands(&upstairs), [false, true], "an upstairs wall is not downstairs");
        assert_eq!(stands(&tall), [true, true], "a wall from the ground to the roof parts both storeys");
        assert_eq!((b.storey_of_zone(&zone("a", (0.0, 0.0, 0.0), (1.0, 3.0, 1.0))), b.storey_of_zone(&zone("b", (0.0, 3.0, 0.0), (1.0, 3.0, 1.0)))), (0, 1));
        let read: FloorSlab = ron::from_str("(a: (0.0, 0.0), b: (10.0, 5.0), top: 3.0)").unwrap();
        assert_eq!((read.thickness, read.label.as_deref()), (0.25, None), "a slab's file may leave out its thickness and label");
        assert_eq!((read.underside(), read.y_range()), (2.75, (2.75, 3.0)));
        assert!(read.contains(5.0, 2.5) && read.contains(10.0, 5.0) && !read.contains(5.0, 5.1), "the edges are inside, past them is not");
        assert!(b.floors[1].contains(8.0, 7.0) && !b.floors[1].contains(5.0, 7.0), "corners written the other way round");
        assert!(read.is_floor_of(&st[1]) && !read.is_floor_of(&st[0]));
    }

    /// EACH STOREY FLOODS WITH ITS OWN WALLS, ONLY WHERE IT HAS A FLOOR (`detect_rooms`). In the
    /// two-storey body the upstairs wall parts the upper floor and not the hall under it; the
    /// ground room under the slab has its ceiling at the slab, the one beside it (no floor over it)
    /// rises to the roof; upstairs there is a room only over the slab, none over the open half; and
    /// you arrive on the ground storey.
    ///
    /// Seen red 2026-10-20 with `wall_in_storey` putting a wall in its base's storey and every storey
    /// BELOW it: "two rooms on each storey", left 5, the upstairs wall parting the ground floor's
    /// north room into two 4.5 m halves. Seen red again, the same output, after the upstairs zones
    /// were added to the fixture.
    #[test]
    fn each_storey_floods_with_its_own_walls() {
        let rooms = two_storeys().detect_rooms();
        let summary: Vec<_> = rooms.iter().map(|r| (floor_of(r), r.dimensions.y, r.center.x, r.center.z, r.dimensions.x)).collect();
        assert_eq!(rooms.len(), 4, "two rooms on each storey, got (floor, height, x, z, width) {summary:?}");
        let ground: Vec<&RoomInfo> = rooms.iter().filter(|r| floor_of(r) == 0.0).collect();
        let upstairs: Vec<&RoomInfo> = rooms.iter().filter(|r| floor_of(r) == 3.0).collect();
        assert_eq!((ground.len(), upstairs.len()), (2, 2), "{summary:?}");
        let north = ground.iter().find(|r| r.center.z < 5.0).expect("a ground room under the slab");
        let south = ground.iter().find(|r| r.center.z > 5.0).expect("a ground room beside it");
        assert_eq!(north.dimensions.x, 10.0, "the upstairs wall does not part the ground floor: {summary:?}");
        assert_eq!(north.dimensions.y, 3.0, "a room under the slab has its ceiling at the slab");
        assert_eq!(south.dimensions.y, 6.0, "a room with no floor over it rises to the roof");
        for r in &upstairs {
            assert!(r.center.z < 5.0, "an upstairs room is only over the slab, never over the open half: {summary:?}");
            assert_eq!((r.dimensions.x, r.dimensions.y), (4.5, 3.0), "the upstairs wall parts the upper floor in two: {summary:?}");
        }
        let spawns: Vec<&RoomInfo> = rooms.iter().filter(|r| r.is_spawn_room).collect();
        assert!(spawns.len() == 1 && floor_of(spawns[0]) == 0.0, "you arrive on the ground storey: {summary:?}");
    }

    /// A WALL FROM THE GROUND TO THE ROOF PARTS BOTH STOREYS (`wall_in_storey`): the plan's "a wall
    /// belongs to the band its base is in" is `storey_of_wall`, but a 6 m wall through the slab
    /// must part the upper floor too, or upstairs would flood through it.
    ///
    /// Seen red 2026-10-20 with the same fault (a wall never stands in a storey above its base, the
    /// plan's rule taken literally for the flood): "the tall wall parts each storey in two", left (2, 1).
    /// Seen red again, the same output, after the upstairs zone was added to the fixture.
    #[test]
    fn a_wall_from_the_ground_to_the_roof_parts_both_storeys() {
        let rooms = body(
            "(width: 10.0, depth: 10.0, height: 6.0, \
             walls: [(a: (5.0, 0.0), b: (5.0, 10.0), height: 6.0)], \
             floors: [(a: (0.0, 0.0), b: (10.0, 10.0), top: 3.0)], \
             zones: [(id: \"upstairs\", type_id: \"residential\", origin: (0.0, 3.0, 0.0), size: (10.0, 3.0, 10.0))])",
        )
        .detect_rooms();
        let per_floor = |y: f32| rooms.iter().filter(|r| floor_of(r) == y).count();
        assert_eq!((per_floor(0.0), per_floor(3.0)), (2, 2), "the tall wall parts each storey in two");
    }

    /// A ZONE NAMES ONLY A ROOM ON ITS OWN STOREY (`name_rooms_from_zones`), the homestead's own
    /// case (the acre's upper floor, docs/design/ship-homes-increment-7-plan.md): the dining room and the
    /// bedroom above it are both 8 x 8 m on the same x/z, so the smallest-footprint rule ties, and
    /// without the storey rule the first of the two in the list would name the ground room and the
    /// other would name nothing. Each names the room on its own storey.
    ///
    /// Seen red 2026-10-20 with the storey test dropped from the zone filter: "the ground room is
    /// the dining room, not the bedroom over it", left ["room-bedroom"].
    #[test]
    fn a_zone_names_only_a_room_on_its_own_storey() {
        let mut b = body("(width: 8.0, depth: 8.0, height: 6.0, floors: [(a: (0.0, 0.0), b: (8.0, 8.0), top: 3.0)])");
        b.zones = vec![zone("room-bedroom", (0.0, 3.0, 0.0), (8.0, 3.0, 8.0)), zone("room-dining", (0.0, 0.0, 0.0), (8.0, 3.0, 8.0))];
        let rooms = b.detect_rooms();
        let on = |floor: f32| rooms.iter().filter(|r| floor_of(r) == floor).map(|r| r.id.as_str()).collect::<Vec<_>>();
        assert_eq!(on(0.0), ["room-dining"], "the ground room is the dining room, not the bedroom over it");
        assert_eq!(on(3.0), ["room-bedroom"], "the room upstairs is the bedroom");
    }

    /// A GUARD DOES NOT DIVIDE A ROOM (`wall_divides_storey`, `ROOM_DIVIDER_MIN_M`). The upper
    /// floor's guards are 1.0 m walls standing on the slab (home-and-ship-structure.md 2.4): one
    /// across the middle of an upstairs room leaves it one room, where a 3 m wall on the same line
    /// makes two. A ground wall rising a metre past the slab parts the ground floor and is only a
    /// parapet upstairs; and a wall the whole height of a space lower than 2 m still divides it.
    ///
    /// Seen red 2026-10-20 with every wall standing in a storey dividing it, whatever its height: "a
    /// 1.0 m guard across the loft leaves it one room", left 2.
    #[test]
    fn a_guard_does_not_divide_a_room() {
        let with = |wall: &str| {
            body(&format!(
                "(width: 10.0, depth: 10.0, height: 6.0, walls: [{wall}], \
                 floors: [(a: (0.0, 0.0), b: (10.0, 10.0), top: 3.0)], \
                 zones: [(id: \"loft\", type_id: \"residential\", origin: (0.0, 3.0, 0.0), size: (10.0, 3.0, 10.0))])"
            ))
            .detect_rooms()
        };
        let on = |rooms: &[RoomInfo], floor: f32| rooms.iter().filter(|r| floor_of(r) == floor).count();
        let guard = with("(a: (5.0, 0.0), b: (5.0, 10.0), base: 3.0, height: 1.0)");
        assert_eq!(on(&guard, 3.0), 1, "a 1.0 m guard across the loft leaves it one room");
        let wall = with("(a: (5.0, 0.0), b: (5.0, 10.0), base: 3.0, height: 3.0)");
        assert_eq!(on(&wall, 3.0), 2, "a 3.0 m wall on the same line makes two");
        let parapet = with("(a: (5.0, 0.0), b: (5.0, 10.0), height: 4.0)");
        assert_eq!((on(&parapet, 0.0), on(&parapet, 3.0)), (2, 1), "a ground wall rising 1 m past the slab parts the ground floor, not the loft");
        let low = body("(width: 10.0, depth: 10.0, height: 1.5, walls: [(a: (5.0, 0.0), b: (5.0, 10.0), height: 1.5)])").detect_rooms();
        assert_eq!(low.len(), 2, "a wall the whole height of a 1.5 m space divides it");
    }

    /// AN UPSTAIRS ZONE MAKES A ROOM THERE, AND ONLY THERE (home-and-ship-structure.md section
    /// 2.5): over a lid that covers the whole body, a zone of the upper storey 4 m wide makes
    /// one upstairs room exactly its footprint, named after it, and the ground zone under the lid
    /// names the 3 m room below.
    ///
    /// Seen red 2026-10-20 with every floored cell above the ground open, zone or not: "the room
    /// upstairs is the loft's footprint, not the whole lid", left ("room_2", 10.0, 10.0).
    #[test]
    fn an_upstairs_zone_makes_a_room_there_and_only_there() {
        let mut b = body("(width: 10.0, depth: 10.0, height: 6.0, floors: [(a: (0.0, 0.0), b: (10.0, 10.0), top: 3.0)])");
        b.zones = vec![zone("hall", (0.0, 0.0, 0.0), (10.0, 3.0, 10.0)), zone("loft", (0.0, 3.0, 0.0), (4.0, 3.0, 10.0))];
        let rooms = b.detect_rooms();
        let upstairs: Vec<&RoomInfo> = rooms.iter().filter(|r| floor_of(r) == 3.0).collect();
        assert_eq!(upstairs.len(), 1, "one room upstairs");
        assert_eq!(
            (upstairs[0].id.as_str(), upstairs[0].dimensions.x, upstairs[0].dimensions.z),
            ("loft", 4.0, 10.0),
            "the room upstairs is the loft's footprint, not the whole lid"
        );
        let ground: Vec<&RoomInfo> = rooms.iter().filter(|r| floor_of(r) == 0.0).collect();
        assert!(ground.len() == 1 && ground[0].id == "hall" && ground[0].dimensions.y == 3.0, "the ground room under the lid is the hall, 3 m tall");
    }

    /// THE EMPTY SPACE OVER A LID IS NOT A ROOM (home-and-ship-structure.md section 2.5). Over
    /// the ground rooms' lids, where no zone of the upper storey is, there is no room, not even
    /// where a ground zone rises 6 m through the lid (a zone belongs to the storey its floor is
    /// on). In the homestead that space is about 3,650 m2, which as a room would carry
    /// bounced-light probes and air nobody breathes. The rooms under the lid keep their 3 m.
    ///
    /// Seen red 2026-10-20 with the same fault: "a room over the lid: (id, floor, height) [("tall",
    /// 0.0, 3.0), ("room_2", 0.0, 3.0), ("room_3", 3.0, 3.0)]".
    #[test]
    fn the_empty_space_over_a_lid_is_not_a_room() {
        let mut b = body(
            "(width: 10.0, depth: 10.0, height: 6.0, walls: [(a: (5.0, 0.0), b: (5.0, 10.0))], \
             floors: [(a: (0.0, 0.0), b: (10.0, 10.0), top: 3.0)])",
        );
        b.zones = vec![zone("tall", (0.0, 0.0, 0.0), (5.0, 6.0, 10.0))];
        let rooms = b.detect_rooms();
        let summary: Vec<_> = rooms.iter().map(|r| (r.id.clone(), floor_of(r), r.dimensions.y)).collect();
        assert!(rooms.iter().all(|r| floor_of(r) == 0.0), "a room over the lid: (id, floor, height) {summary:?}");
        assert_eq!(rooms.len(), 2, "{summary:?}");
        assert!(rooms.iter().all(|r| r.dimensions.y == 3.0), "the rooms under the lid are 3 m tall: {summary:?}");
    }

    /// A GLASS SLAB LETS LIGHT THROUGH AND IS STILL A LID (`SlabMaterial`, home-and-ship-structure.md
    /// section 2.4): a slab is solid unless it says glass, a solid one is written without a
    /// material, a glass one survives a save, only glass passes light, and a glass lid caps the
    /// room under it at 3 m just as a solid one does.
    ///
    /// Seen red 2026-10-20 with `material` written even when solid: "a solid slab is written without a
    /// material: (a:(0.0,0.0),b:(10.0,10.0),top:3.0,thickness:0.25,material:Solid)".
    #[test]
    fn a_glass_slab_lets_light_through_and_is_still_a_lid() {
        let solid: FloorSlab = ron::from_str("(a: (0.0, 0.0), b: (10.0, 10.0), top: 3.0)").unwrap();
        let glass: FloorSlab = ron::from_str("(a: (0.0, 0.0), b: (10.0, 10.0), top: 3.0, material: Glass)").unwrap();
        assert_eq!((solid.material, glass.material), (SlabMaterial::Solid, SlabMaterial::Glass));
        let solid_text = ron::ser::to_string(&solid).unwrap();
        assert!(!solid_text.contains("material"), "a solid slab is written without a material: {solid_text}");
        let glass_text = ron::ser::to_string(&glass).unwrap();
        let back: FloorSlab = ron::from_str(&glass_text).unwrap();
        assert_eq!(back, glass, "a glass slab survives a save: {glass_text}");
        assert!(!solid.passes_light() && glass.passes_light(), "only glass lets light through");
        let mut b = body("(width: 10.0, depth: 10.0, height: 6.0)");
        b.floors = vec![glass];
        let rooms = b.detect_rooms();
        let ground: Vec<f32> = rooms.iter().filter(|r| floor_of(r) == 0.0).map(|r| r.dimensions.y).collect();
        assert_eq!(ground, [3.0], "a glass lid caps the room under it at 3 m");
    }

    /// A BODY THAT USES NO STOREYS IS WRITTEN AS BEFORE: no `floors` and no `base` in its file (so
    /// an editor Save is a small diff and the ship's hash does not move), and when they are used
    /// they are written and read back, a slab's missing label left out.
    ///
    /// Seen red 2026-10-20 with `floors` written even when empty (`#[serde(default)]` alone): "unused
    /// storey fields are written: (width:10.0,depth:10.0,height:3.0,...,floors:[],...)".
    #[test]
    fn a_body_that_uses_no_storeys_is_written_as_before() {
        let plain = body("(width: 10.0, depth: 10.0, height: 3.0, walls: [(a: (0.0, 5.0), b: (10.0, 5.0))])");
        let text = ron::ser::to_string(&plain).unwrap();
        assert!(!text.contains("floors:") && !text.contains("base:"), "unused storey fields are written: {text}");
        let mut used = plain.clone();
        used.walls[0].base = 3.0;
        used.floors.push(FloorSlab { label: Some("landing".into()), ..slab((0.0, 0.0), (10.0, 5.0), 3.0) });
        used.floors.push(slab((0.0, 5.0), (10.0, 10.0), 3.0));
        let text = ron::ser::to_string(&used).unwrap();
        let back: HomeStructure = ron::from_str(&text).unwrap();
        assert_eq!(back.walls[0].base, 3.0, "a wall's base survives a save: {text}");
        assert_eq!(back.floors, used.floors, "slabs survive a save: {text}");
        assert_eq!(text.matches("label:").count(), 1, "a slab with no label is written without one: {text}");
    }

    /// WITH NO SLABS, THE ROOMS ARE WHAT THEY WERE. Every shipped home (the designs built into the
    /// exe and this checkout's own copies) and every zone of the ship (the file, and the ship
    /// assembled with the homestead on its default plot) gives exactly, field for field and bit
    /// for bit, the rooms `detect_rooms` gave before storeys: `reference_detect_rooms` below IS
    /// that code (commit 510d91c8f, `self` renamed `home`), kept here only as the reference. A body
    /// with slabs is not the old shape and is skipped; the test insists it still compared homes
    /// with walls and homes without (the two paths the old code had), so it cannot pass empty.
    /// Cross-check on the day: the 13 bodies' rooms hashed d62e115f673df379 (FNV-1a of their Debug
    /// text) on the code before Wave 0 and on the code after it.
    ///
    /// Seen red 2026-10-20 with the no-walls early return dropped (as if the flood "handles" a bare
    /// box): "shipped cabin: the rooms are not what they were", now id "room-cabin" 3.5 m wide (the
    /// 0.5 m grid's rounding of the 3.15 m box, then named by its zone), then id "home" 3.15 m wide.
    #[test]
    fn no_slab_rooms_are_what_they_were() {
        use crate::ship_structure::{HomeDesign, ShipStructure};
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let mut bodies: Vec<(String, HomeStructure)> = Vec::new();
        for kind in ["homestead"] {
            bodies.push((format!("shipped {kind}"), HomeDesign::built_in(kind).expect("the shipped design is built in").body));
            bodies.push((format!("own {kind}"), HomeDesign::load(&data, kind).expect("the own design loads").body));
        }
        bodies.push(("two-storey homestead".to_string(), crate::test_homes::two_storey_homestead().body));
        for z in crate::test_homes::two_storey_ship_unassembled().zones {
            bodies.push((format!("two-storey ship {}", z.id), z.body));
        }
        for z in ShipStructure::load_ship_file(&data).expect("the ship file loads").zones {
            bodies.push((format!("ship {}", z.id), z.body));
        }
        for z in ShipStructure::load_and_assemble_shipped(&data, None).expect("the shipped ship assembles").zones {
            bodies.push((format!("assembled {}", z.id), z.body));
        }
        let (mut walled, mut bare) = (0, 0);
        for (name, b) in &bodies {
            if !b.floors.is_empty() {
                continue;
            }
            let (now, then) = (format!("{:?}", b.detect_rooms()), format!("{:?}", reference_detect_rooms(b)));
            assert!(now == then, "{name}: the rooms are not what they were\n now: {now}\nthen: {then}");
            if b.walls.is_empty() {
                bare += 1;
            } else {
                walled += 1;
            }
        }
        assert!(walled > 0 && bare > 0, "compared {walled} bodies with walls and {bare} without: both paths must be seen");
    }

    // ---- The reference: `detect_rooms` and `name_rooms_from_zones` as they were before storeys
    // ---- (commit 510d91c8f), verbatim but for `self` -> `home`. Do not edit; see above.

    fn reference_detect_rooms(home: &HomeStructure) -> Vec<RoomInfo> {
        let w = home.width.max(1.0);
        let d = home.depth.max(1.0);
        let h = home.height.max(1.0);
        // No interior walls -> the whole box is one room (keeps the empty-box behavior identical).
        if home.walls.is_empty() {
            return vec![RoomInfo {
                id: "home".to_string(),
                center: Vec3::new(w * 0.5, h * 0.5, d * 0.5),
                dimensions: Vec3::new(w, h, d),
                is_hologram_room: false,
                is_spawn_room: true,
                room_type: None,
                label: String::new(),
                label_is_name: false,
                roofed: 0.0,
            }];
        }

        const CELL: f32 = 0.5;
        let nx = (w / CELL).ceil() as usize;
        let nz = (d / CELL).ceil() as usize;
        // Block every cell within a wall's half-thickness of any interior wall segment. The grid is
        // coarse (0.5 m), so even a 1 mm wall still blocks (the CELL term dominates) and rooms stay
        // separated -- per-wall thickness only widens fat walls. (v0.556)
        let mut blocked = vec![false; nx * nz];
        for cz in 0..nz {
            for cx in 0..nx {
                let px = (cx as f32 + 0.5) * CELL;
                let pz = (cz as f32 + 0.5) * CELL;
                for wall in &home.walls {
                    let half = wall.resolved_thickness() * 0.5 + CELL * 0.5;
                    if point_seg_dist(px, pz, wall.a, wall.b) < half {
                        blocked[cz * nx + cx] = true;
                        break;
                    }
                }
            }
        }

        // Flood-fill the open cells into connected components; each is a room.
        let mut comp = vec![usize::MAX; nx * nz];
        let mut rooms: Vec<RoomInfo> = Vec::new();
        let mut stack: Vec<(usize, usize)> = Vec::new();
        let mut next = 0usize;
        for sz in 0..nz {
            for sx in 0..nx {
                let idx = sz * nx + sx;
                if blocked[idx] || comp[idx] != usize::MAX {
                    continue;
                }
                comp[idx] = next;
                stack.clear();
                stack.push((sx, sz));
                let (mut minx, mut minz, mut maxx, mut maxz) = (sx, sz, sx, sz);
                let mut count = 0usize;
                while let Some((x, z)) = stack.pop() {
                    count += 1;
                    minx = minx.min(x);
                    maxx = maxx.max(x);
                    minz = minz.min(z);
                    maxz = maxz.max(z);
                    let neigh = [(x.wrapping_sub(1), z), (x + 1, z), (x, z.wrapping_sub(1)), (x, z + 1)];
                    for (nxp, nzp) in neigh {
                        if nxp < nx && nzp < nz {
                            let ni = nzp * nx + nxp;
                            if !blocked[ni] && comp[ni] == usize::MAX {
                                comp[ni] = next;
                                stack.push((nxp, nzp));
                            }
                        }
                    }
                }
                next += 1;
                // Ignore rasterization slivers (a cell or two pinched off by a wall).
                if count >= 4 {
                    let (x0, x1) = (minx as f32 * CELL, (maxx + 1) as f32 * CELL);
                    let (z0, z1) = (minz as f32 * CELL, (maxz + 1) as f32 * CELL);
                    rooms.push(RoomInfo {
                        // Anonymous until the zone join below names it (a covering zone lends
                        // its id + room_type); rooms no zone covers keep this room_N id.
                        id: format!("room_{}", rooms.len() + 1),
                        center: Vec3::new((x0 + x1) * 0.5, h * 0.5, (z0 + z1) * 0.5),
                        dimensions: Vec3::new(x1 - x0, h, z1 - z0),
                        is_hologram_room: false,
                        is_spawn_room: false,
                        room_type: None,
                        label: String::new(),
                        label_is_name: false,
                        roofed: 0.0,
                    });
                }
            }
        }

        if rooms.is_empty() {
            // Fully walled-in / degenerate -> fall back to the whole box as one room.
            return vec![RoomInfo {
                id: "home".to_string(),
                center: Vec3::new(w * 0.5, h * 0.5, d * 0.5),
                dimensions: Vec3::new(w, h, d),
                is_hologram_room: false,
                is_spawn_room: true,
                room_type: None,
                label: String::new(),
                label_is_name: false,
                roofed: 0.0,
            }];
        }
        // Give the rooms their identity: a zone that covers a room's centre lends it its id,
        // label and room_type (the rooms.ron join). Rooms no zone covers keep room_N.
        reference_name_rooms(home, &mut rooms);
        // Spawn in the largest room.
        let best = rooms
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| {
                (a.dimensions.x * a.dimensions.z)
                    .partial_cmp(&(b.dimensions.x * b.dimensions.z))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(i, _)| i)
            .unwrap_or(0);
        rooms[best].is_spawn_room = true;
        rooms
    }

    fn reference_name_rooms(home: &HomeStructure, rooms: &mut [RoomInfo]) {
        if home.zones.is_empty() {
            return;
        }
        // zone index -> index of the room it names (the largest room whose centre it contains).
        let mut claims: Vec<Option<usize>> = vec![None; home.zones.len()];
        let area = |r: &RoomInfo| r.dimensions.x * r.dimensions.z;
        for (ri, room) in rooms.iter().enumerate() {
            let (cx, cz) = (room.center.x, room.center.z);
            // The smallest zone whose x/z footprint contains this room's centre (half-open on
            // the max edge so a centre exactly on a shared boundary belongs to one zone only).
            let best_zone = home
                .zones
                .iter()
                .enumerate()
                .filter(|(_, z)| {
                    cx >= z.origin.0
                        && cx < z.origin.0 + z.size.0
                        && cz >= z.origin.2
                        && cz < z.origin.2 + z.size.2
                })
                .min_by(|(_, a), (_, b)| {
                    (a.size.0 * a.size.2)
                        .partial_cmp(&(b.size.0 * b.size.2))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(zi, _)| zi);
            if let Some(zi) = best_zone {
                match claims[zi] {
                    Some(prev) if area(&rooms[prev]) >= area(room) => {}
                    _ => claims[zi] = Some(ri),
                }
            }
        }
        for (zi, claim) in claims.iter().enumerate() {
            if let Some(ri) = claim {
                let z = &home.zones[zi];
                let room = &mut rooms[*ri];
                room.id = z.id.clone();
                room.label = z.label.clone();
                room.room_type = z.room_type.clone();
            }
        }
    }
}
