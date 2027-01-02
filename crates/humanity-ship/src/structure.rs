//! Structural building pieces (v0.583): the data-driven registry for every NON-machine, NON-wall
//! buildable element -- stairs, ramps, ladders, elevators, teleporters, train platforms, roads, ...
//!
//! Why a registry (infinite-of-X): the operator wants "stairs, ladders, elevators, teleporters,
//! trains, roads, etc." and "pretty much anything you can think of." Rather than a hand-written mesh
//! + placement path per type, every structural element is ONE entry in
//! `data/blueprints/structure_types.ron`: an id, a label, a palette category, a semantic `kind`
//! (which drives future behaviour -- climbing a ladder, riding an elevator), a parametric `shape`
//! (which drives the placeholder geometry built here), a footprint size, and a colour. Add a new
//! buildable by adding one line to the .ron -- no code. The construction palette renders the same
//! list an AI can enumerate.
//!
//! Stage 1 (this file + v0.583): the registry + a parametric mesh builder so each piece is
//! PLACEABLE and VISIBLE with distinguishable geometry, plus a bounds gizmo. FUNCTION (walking up
//! the stairs, riding the elevator, teleporting) is wired in v0.584 -- the `kind` tag is the hook.

use humanity_core::vertex::Vertex;
use glam::Vec3;
use serde::Deserialize;

/// What a structural piece DOES -- the semantic tag the gameplay layer reads (v0.584+). Geometry is
/// the separate `shape`; two pieces can share a shape but differ in kind (a ramp and stairs both let
/// you ascend, a teleporter and an elevator both use the Frame shape).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum StructureKind {
    /// Interior wall -- special-cased: selecting it in the palette enters the wall-DRAW tool rather
    /// than dropping a placed piece (walls are segment chains, not point placements).
    Wall,
    /// Ascend on foot -- stairs or a ramp. The ground-height sampler (v0.584) walks the player up it.
    Stairs,
    /// Climb vertically -- a ladder.
    Ladder,
    /// Ride between levels -- an elevator car/shaft.
    Elevator,
    /// Step in to jump to a paired pad.
    Teleporter,
    /// Board a rail vehicle -- a platform (the line itself is a later stage).
    Train,
    /// A drive/walk surface -- a road or path segment (gets a layered material stack in v0.585).
    Road,
    /// A flat walkable FLOOR placed at a height -- an upper-level landing the stairs lead onto. (v0.588)
    Deck,
    /// A GUARD (balustrade) along a floor edge that drops (ship homes increment 7, plan decision 8;
    /// docs/reference/findings/2026-10-20-stairs-guards-and-headroom.md, "Guards"): posts, vertical
    /// balusters and a top rail. It is drawn along a WALL whose material names this row as its
    /// `form` (a wall of "Steel balustrade", data/blueprints/wall_materials.ron), from the wall's base
    /// to its top, so it stands, collides and parts rooms exactly as that wall does (a 1.0 m wall
    /// parts none, `home_structure::ROOM_DIVIDER_MIN_M`). Placed on its own it is a free-standing
    /// section of its row's length, which stops a walk as a guard drawn with the wall tool does
    /// (`wall_collision::guard_piece_segment`).
    Guard,
    /// A HANDRAIL: a round rail on wall brackets, its ends returned to the wall. Every stair (the
    /// Steps shape) carries the `handrail` row's rails (`stair_handrails`); placed on its own it is a
    /// straight wall rail of its row's length.
    Handrail,
}

/// The parametric placeholder GEOMETRY for a piece. Each maps to a builder below so a new shape is a
/// new match arm, not a new bespoke module. `size` is interpreted (w = X span, h = Y height, d = Z
/// depth) per shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum MeshShape {
    /// A solid box filling the footprint.
    Box,
    /// A staircase of `steps` discrete columns climbing in +Z (each a full-height column from the
    /// floor, so it is solid and walkable once vertical collision lands).
    Steps,
    /// A smooth inclined wedge rising from y=0 at the near (-Z) edge to y=h at the far (+Z) edge.
    Ramp,
    /// Two vertical rails + horizontal rungs (a ladder), spanning the X width, rising in Y.
    Ladder,
    /// A hollow doorway frame: two side posts + a top lintel (an elevator shaft / teleporter arch).
    Frame,
    /// A thin flat slab on the floor (a road / pad surface), height clamped thin.
    Slab,
    /// A guard along the X width: posts, balusters and a top rail, by the row's `guard` spec
    /// (`balustrade_into`).
    Balustrade,
    /// A round wall rail along the X width at the row's height, standing `clearance_m` off the wall
    /// at the -Z edge, by the row's `handrail` spec.
    Handrail,
}

/// How much narrower than the guard's sphere (`GuardSpec::opening_m`) every clear gap between two
/// members of a guard is built, metres: 5 mm, so a gap is under the limit by the margin a builder's
/// tolerance would leave, not by a rounding error.
pub const GUARD_GAP_MARGIN_M: f32 = 0.005;

/// What a GUARD (balustrade) is built from (ship homes increment 7; the dated finding
/// docs/reference/findings/2026-10-20-stairs-guards-and-headroom.md, "Guards"). The guard's height
/// is the wall's it is drawn along (or the row's `size.1` when placed on its own).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct GuardSpec {
    /// A post's square section, metres.
    pub post_m: f32,
    /// The furthest apart two posts stand, metres: one at each end of the guard and as many
    /// between as this asks for.
    pub post_spacing_m: f32,
    /// A baluster's square section, metres.
    pub baluster_m: f32,
    /// The sphere no opening may let through, metres: the finding's 100 mm (England's Approved
    /// Document K 3.3; the IRC's R312.1.3 asks 4 in, 102 mm). The balusters are vertical, as the
    /// finding asks wherever children under five may live (no climbable horizontal rails), and
    /// spaced so every clear gap is under this by `GUARD_GAP_MARGIN_M`.
    pub opening_m: f32,
    /// The top rail's (width across the run, depth down from the guard's top), metres.
    pub rail: (f32, f32),
    /// The shoe the balusters stand in, on the floor, metres tall.
    pub shoe_m: f32,
}

/// What a HANDRAIL is built from (ship homes increment 7; the finding's "Handrail" row). The
/// `handrail` row's `size.1` is the height of the rail's top above the line through the treads'
/// nosings (on a stair) or above the floor (placed on its own).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct HandrailSpec {
    /// The rail's diameter, metres: a round rail a hand closes round (the IRC's Type I handrail,
    /// 1 1/4 to 2 in, 32 to 51 mm).
    pub diameter_m: f32,
    /// The clear space between the rail and the wall it is fixed to, metres (the IRC's
    /// R311.7.8.2: at least 1 1/2 in, 38 mm).
    pub clearance_m: f32,
    /// The furthest apart two brackets stand along the rail, metres.
    pub bracket_spacing_m: f32,
    /// A stair with fewer risers than this has no handrail (the IRC's R311.7.8: four or more).
    pub min_risers: u32,
    /// A stair at least this wide has a handrail on both sides, else on one (England's Approved
    /// Document K 1.34: 1000 mm).
    pub both_sides_from_m: f32,
}

/// One structural piece TYPE. `id` is what a `PlacedStructure.type_id` stores.
#[derive(Debug, Clone, Deserialize)]
pub struct StructureType {
    pub id: String,
    pub label: String,
    /// Palette category -- "Structure" today; sub-grouping (Transport, Surfaces, ...) is free later.
    pub category: String,
    pub kind: StructureKind,
    pub shape: MeshShape,
    /// Footprint: (width X, height Y, depth Z) in metres.
    pub size: (f32, f32, f32),
    /// rgb base colour (alpha is 1.0 -- structural pieces are opaque in Stage 1).
    pub color: (f32, f32, f32),
    /// Step / rung count for Steps + Ladder shapes (ignored otherwise).
    #[serde(default)]
    pub steps: u32,
    pub note: String,
    /// A Guard row's balustrade: what its posts, balusters and rails are (ship homes increment 7).
    #[serde(default)]
    pub guard: Option<GuardSpec>,
    /// A Handrail row's rail (ship homes increment 7).
    #[serde(default)]
    pub handrail: Option<HandrailSpec>,
    /// The interaction anchors this piece offers (character animation rung 2b, 2026-11-10): ids of
    /// `data/characters/interactions.ron`'s rows. A ladder names its climb (hands and feet on its
    /// rungs, from this row's height and `steps`). Stairs and elevators name none yet: walking
    /// them is the feet's (rung 2a), riding an elevator is standing.
    #[serde(default)]
    pub anchors: Vec<String>,
    /// How fast an Elevator's car travels, metres a second; None for the game's default
    /// (lifts.rs `ELEVATOR_SPEED_M_S`). The home's lift names its own, 1.0, the 1,600 kg
    /// lift's (docs/design/home-grid.md section 4; 2026-12-18).
    #[serde(default)]
    pub speed_m_s: Option<f32>,
}

/// The structural-type registry, parsed once + embedded at compile time (same pattern as
/// wall_materials / light_types / lock_types).
pub fn structure_types() -> &'static [StructureType] {
    static REG: humanity_core::data_words::PerLanguage<Vec<StructureType>> = humanity_core::data_words::PerLanguage::new();
    REG.get(|| {
        const SRC: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/structure_types.ron"));
        match ron::from_str::<Vec<StructureType>>(&humanity_core::data_words::text("blueprints/structure_types.ron", SRC)) {
            Ok(v) => v,
            Err(e) => {
                log::error!("structure_types.ron parse error: {e}");
                Vec::new()
            }
        }
    })
}

/// Look up a structural type by id (None if unknown).
pub fn structure_type(id: &str) -> Option<&'static StructureType> {
    structure_types().iter().find(|t| t.id == id)
}

/// A ZONE TYPE (v0.631, superstructure M1): a labelled kind of macro VOLUME a mothership is carved into
/// -- residential, industrial, hangar, mech bay, cargo, storage, the civic mall, ... Data-driven
/// (infinite-of-X): add a kind by adding one line to `zone_types.ron`, no code. `default_size` seeds a
/// freshly-placed zone's extent.
#[derive(Debug, Clone, Deserialize)]
pub struct ZoneType {
    pub id: String,
    pub label: String,
    /// rgb tint for the zone's wireframe + label.
    pub color: (f32, f32, f32),
    /// What happens in this zone (shown in the editor; teaches what each district is for).
    pub purpose: String,
    /// Default (width X, height Y, depth Z) metres for a newly placed zone of this type.
    pub default_size: (f32, f32, f32),
    /// What its floor is laid in out of doors, a material of data/ship/looks.ron; None: its shell's. Only the
    /// streets' is read so far (`paved_ways::street_look`).
    #[serde(default)]
    pub floor: Option<String>,
}

/// The zone-type registry, parsed once + embedded (same pattern as structure_types).
pub fn zone_types() -> &'static [ZoneType] {
    static REG: humanity_core::data_words::PerLanguage<Vec<ZoneType>> = humanity_core::data_words::PerLanguage::new();
    REG.get(|| {
        const SRC: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/zone_types.ron"));
        match ron::from_str::<Vec<ZoneType>>(&humanity_core::data_words::text("blueprints/zone_types.ron", SRC)) {
            Ok(v) => v,
            Err(e) => {
                log::error!("zone_types.ron parse error: {e}");
                Vec::new()
            }
        }
    })
}

/// Look up a zone type by id (None if unknown).
pub fn zone_type(id: &str) -> Option<&'static ZoneType> {
    zone_types().iter().find(|t| t.id == id)
}

/// A ZONE FILLER spec (v0.638, superstructure M2c): the generic, data-driven interior-population
/// recipe for one zone `type_id` -- "so the mothership looks filled out" without hand-authored per-zone
/// content. `home_structure::generate_zone_filler` tiles a repeated primitive box across a zone's
/// footprint using these dimensions. `residential` deliberately has NO entry here: it uses its own
/// home-cloning path instead (see `generate_zone_filler`'s residential branch). Infinite-of-X: add a
/// district's filler by adding one entry to `zone_filler.ron`, no code. `mesh_kind` picks the shape
/// (`filler_parts`: rack, stall, parking_spot, array; anything else is a solid box silhouette).
#[derive(Debug, Clone, Deserialize)]
pub struct ZoneFiller {
    /// -> zone_types.ron id.
    pub type_id: String,
    /// (width X, depth Z) metres of one filler instance's footprint.
    pub footprint: (f32, f32),
    /// Height (Y) metres of one filler instance.
    pub height: f32,
    /// Metres of gap between adjacent instance footprints (an aisle).
    pub spacing: f32,
    /// Metres kept clear from the zone's own walls on every side (a walkway margin).
    pub inset: f32,
    /// Shape tag ("rack" / "stall" / "parking_spot" / "array"), built by `filler_parts`. A rack's decks
    /// hold the home's stored goods as crates (`engine::stock_piles`, 2026-09-26); an unknown
    /// tag is a solid box.
    pub mesh_kind: String,
    /// If true, tint filler instances with the zone TYPE's own `color` (zone_types.ron) so each
    /// district reads as visually distinct. (No override field yet -- always true in the data; the
    /// flag exists so a future entry can opt out without a struct change.)
    #[serde(default = "default_true_filler")]
    pub color_from_zone_type: bool,
    /// A smaller unit for a zone too small for one `footprint` with its `inset` (2026-12-18: the
    /// home pod's stores are a 1.8 m strip, the ship's pallet racks 4 m deep with a 1.5 m walkway
    /// round them). Tiled the same way but from the zone's FAR corner (its greatest x and z), so a
    /// strip's units stand against its far wall and leave their aisle on its near side. None: a
    /// zone too small for the footprint stays empty.
    #[serde(default)]
    pub narrow: Option<NarrowFiller>,
}

/// [`ZoneFiller::narrow`]: the unit a zone too small for the filler's own footprint gets, its
/// fields meaning what the filler's do.
#[derive(Debug, Clone, Deserialize)]
pub struct NarrowFiller {
    pub footprint: (f32, f32),
    pub spacing: f32,
    pub inset: f32,
}

/// How many units (fw, fd) metres, `spacing` apart and `inset` from the walls, tile a zone floor
/// zw x zd metres: (across x, deep z), and the step between neighbours (x, z).
fn filler_grid(fw: f32, fd: f32, spacing: f32, inset: f32, zw: f32, zd: f32) -> (u32, u32, f32, f32) {
    let step_x = (fw + spacing).max(0.5);
    let step_z = (fd + spacing).max(0.5);
    let usable_w = (zw - 2.0 * inset).max(0.0);
    let usable_d = (zd - 2.0 * inset).max(0.0);
    ((usable_w / step_x).floor() as u32, (usable_d / step_z).floor() as u32, step_x, step_z)
}

fn default_true_filler() -> bool {
    true
}

/// The zone-filler registry, parsed once + embedded (same pattern as zone_types).
pub fn zone_fillers() -> &'static [ZoneFiller] {
    static REG: std::sync::OnceLock<Vec<ZoneFiller>> = std::sync::OnceLock::new();
    REG.get_or_init(|| {
        const SRC: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/zone_filler.ron"));
        match ron::from_str::<Vec<ZoneFiller>>(SRC) {
            Ok(v) => v,
            Err(e) => {
                log::error!("zone_filler.ron parse error: {e}");
                Vec::new()
            }
        }
    })
}

impl ZoneFiller {
    /// Height one instance is built to inside a zone `zone_h` metres tall: its authored height,
    /// clamped 0.1 m under the ceiling so it never pokes through the roof (the storage rack is
    /// authored 3.5 m and the home's barn is 3 m).
    pub fn built_height(&self, zone_h: f32) -> f32 {
        self.height.min(zone_h - 0.1).max(0.2)
    }

    /// The (x, z) MIN CORNERS of every instance this filler tiles into a zone floor whose min
    /// corner is (ox, oz) and whose extent is (zw, zd): a grid kept `inset` from the walls with
    /// `spacing` between instances. Shared by the mesh bake and the stock piles, so the crates sit
    /// on the racks that were actually built. Each is [`Self::footprint_in`] the zone.
    pub fn cells(&self, ox: f32, oz: f32, zw: f32, zd: f32) -> Vec<(f32, f32)> {
        self.cells_within(ox, oz, zw, zd, None)
    }

    /// [`Self::cells`] for a zone inside a room or a home `within` ((min x, min z, max x, max z) in
    /// the zone's own metres): a narrow unit stands against the strip's long side FARTHER from the
    /// middle of `within`, its outer wall, its aisle toward the middle the open floor reaches it
    /// from (2026-12-19: the home pod turned a quarter under the turned homestead, and its stores,
    /// a strip along x against the pod's far wall until then, ran along z against its near one).
    /// Without `within`, or for a unit that is not narrow, as `cells`: from the far corner.
    pub fn cells_within(&self, ox: f32, oz: f32, zw: f32, zd: f32, within: Option<(f32, f32, f32, f32)>) -> Vec<(f32, f32)> {
        let ((fw, fd), spacing, inset, far) = self.unit_in(zw, zd);
        let (nx, nz, step_x, step_z) = filler_grid(fw, fd, spacing, inset, zw, zd);
        // Which side of the strip is its back: the low x (or z) side when the strip's middle lies
        // on the low side of the middle of what it stands in. A strip along x backs onto z.
        let along_x = zw >= zd;
        let back_low = match within {
            Some((x0, z0, x1, z1)) if far => {
                if along_x {
                    oz + zd * 0.5 < (z0 + z1) * 0.5
                } else {
                    ox + zw * 0.5 < (x0 + x1) * 0.5
                }
            }
            _ => false,
        };
        let mut out = Vec::with_capacity((nx * nz) as usize);
        for iz in 0..nz {
            for ix in 0..nx {
                let (dx, dz) = (ix as f32 * step_x, iz as f32 * step_z);
                out.push(if far {
                    let x = if !along_x && back_low { ox + inset + dx } else { ox + zw - inset - fw - dx };
                    let z = if along_x && back_low { oz + inset + dz } else { oz + zd - inset - fd - dz };
                    (x, z)
                } else {
                    (ox + inset + dx, oz + inset + dz)
                });
            }
        }
        out
    }

    /// The (width X, depth Z) of each unit [`Self::cells`] tiles into a zone zw x zd metres: the
    /// filler's `footprint` where one fits, else its `narrow` unit's.
    pub fn footprint_in(&self, zw: f32, zd: f32) -> (f32, f32) {
        self.unit_in(zw, zd).0
    }

    /// The unit a zone zw x zd metres gets: (footprint, spacing, inset, tiled from the far corner).
    /// A narrow unit is authored for a strip along x (its width along the strip, its depth across
    /// it); in a strip deeper than wide it turns a quarter, its width along z (2026-12-19).
    fn unit_in(&self, zw: f32, zd: f32) -> ((f32, f32), f32, f32, bool) {
        let (fw, fd) = self.footprint;
        let (nx, nz, _, _) = filler_grid(fw, fd, self.spacing, self.inset, zw, zd);
        match &self.narrow {
            Some(n) if nx == 0 || nz == 0 => {
                let (w, d) = n.footprint;
                (if zd > zw { (d, w) } else { (w, d) }, n.spacing, n.inset, true)
            }
            _ => (self.footprint, self.spacing, self.inset, false),
        }
    }
}

/// Pallet racking (mesh_kind "rack"): the upright post section, deck thickness and the
/// vertical pitch between decks, metres. 0.7 m leaves room for a 0.4 m crate and a hand.
pub const RACK_POST_M: f32 = 0.08;
pub const RACK_DECK_M: f32 = 0.04;
pub const RACK_PITCH_M: f32 = 0.7;
/// Clear height a deck needs above it to be worth building (a crate plus a hand).
const RACK_CLEAR_M: f32 = 0.5;

/// The boxes one zone-filler instance is built from (2026-09-29), each
/// `[x, z, width, depth, y above the floor, height]`, inside the instance's cell
/// (min corner `(cx, cz)`, `fw` x `fd` metres) and under its height `h`:
/// - "rack": open pallet shelving, six uprights and a deck at each level;
/// - "stall": a market stall, a front counter, a back shelf, four corner posts
///   and a roof;
/// - "parking_spot": where one craft (or a mech, in a mech bay) is parked, two
///   floor rails down its length with paired chocks standing on them at a fifth,
///   a half and four fifths of the way along, where a hull rests. (Called a
///   "cradle" until 2026-11-07, when the operator read that word as a way of
///   reviving people: mothership-master-plan.md 1.2);
/// - "array": a machine on a plinth, a riser pipe at a back corner and a duct
///   along the back under the ceiling;
/// - anything else: one solid box, the silhouette every filler started as.
pub fn filler_parts(kind: &str, cx: f32, cz: f32, fw: f32, fd: f32, h: f32) -> Vec<[f32; 6]> {
    // `f32::clamp` panics when its floor is over its ceiling, which a narrow footprint
    // makes happen (a 0.5 m parking spot: a 0.3 m floor, a 0.125 m ceiling). `.max(lo).min(hi)`
    // is the same clamp when lo <= hi and lets the ceiling win when not, keeping the part
    // inside its cell instead of crashing the bake (2026-10-02).
    let fit = |x: f32, lo: f32, hi: f32| x.max(lo).min(hi);
    let mut v = Vec::new();
    match kind {
        "rack" => {
            let p = RACK_POST_M;
            for px in [cx, cx + fw - p] {
                for pz in [cz, cz + (fd - p) * 0.5, cz + fd - p] {
                    v.push([px, pz, p, p, 0.0, h]);
                }
            }
            for level in rack_deck_levels(h) {
                v.push([cx, cz, fw, fd, level, RACK_DECK_M]);
            }
        }
        "stall" => {
            let (post, roof) = (0.1, 0.08);
            v.push([cx, cz, fw, fit(fd * 0.2, 0.4, fd), 0.0, (h * 0.35).min(1.0)]); // counter
            let shelf_d = fit(fd * 0.15, 0.3, fd);
            v.push([cx, cz + fd - shelf_d, fw, shelf_d, 0.0, h * 0.6]); // back shelf
            for px in [cx, cx + fw - post] {
                for pz in [cz, cz + fd - post] {
                    v.push([px, pz, post, post, 0.0, h - roof]);
                }
            }
            v.push([cx, cz, fw, fd, h - roof, roof]); // roof
        }
        "parking_spot" => {
            let rail_w = fit(fw * 0.08, 0.3, fw * 0.25);
            let rail_h = (h * 0.1).max(0.2).min(h * 0.5);
            let rails = [cx + fw * 0.25 - rail_w * 0.5, cx + fw * 0.75 - rail_w * 0.5];
            for rx in rails {
                v.push([rx, cz, rail_w, fd, 0.0, rail_h]);
            }
            let chock_h = (h * 0.35).min(h - rail_h);
            // A chock is as long as the rail is wide, but never more than 0.3 of the
            // parking spot, so the end ones stay inside a short cell (2026-10-02).
            let chock_d = rail_w.min(fd * 0.3);
            for f in [0.2, 0.5, 0.8] {
                let pz = cz + fd * f - chock_d * 0.5;
                for rx in rails {
                    v.push([rx, pz, rail_w, chock_d, rail_h, chock_h]);
                }
            }
        }
        "array" => {
            let plinth = 0.15_f32.min(h * 0.1);
            v.push([cx, cz, fw, fd, 0.0, plinth]);
            let m = fit(fw.min(fd) * 0.12, 0.2, fw.min(fd) * 0.25); // under 0.8 m the 0.2 floor left no machine
            v.push([cx + m, cz + m, fw - 2.0 * m, fd - 2.0 * m, plinth, h * 0.55]); // the machine
            let pipe = 0.25_f32.min(m);
            let duct = 0.3_f32.min(h * 0.1);
            v.push([cx + fw - pipe, cz + fd - pipe, pipe, pipe, 0.0, h - duct]); // riser
            v.push([cx, cz + fd - pipe, fw - pipe, pipe, h - duct, duct]); // duct
        }
        _ => v.push([cx, cz, fw, fd, 0.0, h]),
    }
    v
}

/// The floor-relative BOTTOM of every deck in a rack `h` metres tall, lowest first: one just
/// off the floor, then one every `RACK_PITCH_M` while a crate still fits under the top.
pub fn rack_deck_levels(h: f32) -> Vec<f32> {
    let mut out = Vec::new();
    let mut y = 0.1_f32;
    while y + RACK_DECK_M + RACK_CLEAR_M <= h {
        out.push(y);
        y += RACK_PITCH_M;
    }
    out
}

/// Look up a zone filler spec by zone `type_id` (None if unknown / unlisted -- e.g. "residential",
/// which uses the home-cloning path instead, or a type nobody has authored filler content for yet).
pub fn zone_filler(type_id: &str) -> Option<&'static ZoneFiller> {
    zone_fillers().iter().find(|f| f.type_id == type_id)
}

/// A STRUCTURAL EXTRUSION PROFILE (v0.640): a closed 2D cross-section (out, up metres) that
/// `crate::fibonacci::sweep_profile` (already proven for interior trim: baseboard, crown,
/// casing) extrudes along ANY run length at placement time. The right model for a constant-
/// cross-section member (aluminum T-slot framing, steel angle, PVC conduit, ...), no 3D model or
/// fixed-length asset needed, only the outline. Infinite-of-X: add a profile by adding one entry
/// to `data/blueprints/extrusion_profiles.ron`, no code.
#[derive(Debug, Clone, Deserialize)]
pub struct ExtrusionProfile {
    pub id: String,
    pub name: String,
    /// Closed polygon, (out, up) metres, traced once around (sweep_profile wraps with (i+1) % n,
    /// do not repeat the first point at the end).
    pub points: Vec<(f32, f32)>,
    /// -> wall_materials.ron id (real density/tensile/cost teaching data).
    pub material: u32,
    /// Real mass per metre of length (from a published spec, may differ from what the visual
    /// `points` polygon's own cross-sectional area would compute, see the .ron file's own notes
    /// on any profile that simplifies away a hollow/internal cavity nobody sees from outside).
    pub mass_kg_per_m: f32,
}

/// The extrusion-profile registry, parsed once + embedded (same pattern as zone_fillers).
pub fn extrusion_profiles() -> &'static [ExtrusionProfile] {
    static REG: std::sync::OnceLock<Vec<ExtrusionProfile>> = std::sync::OnceLock::new();
    REG.get_or_init(|| {
        const SRC: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/extrusion_profiles.ron"));
        match ron::from_str::<Vec<ExtrusionProfile>>(SRC) {
            Ok(v) => v,
            Err(e) => {
                log::error!("extrusion_profiles.ron parse error: {e}");
                Vec::new()
            }
        }
    })
}

/// Look up an extrusion profile spec by id (None if unknown).
pub fn extrusion_profile(id: &str) -> Option<&'static ExtrusionProfile> {
    extrusion_profiles().iter().find(|p| p.id == id)
}

/// Extrude an `ExtrusionProfile` along a straight run `a` -> `b` (home-local metres), reusing the
/// same swept-solid geometry `sweep_profile` already builds for trim. `out_dir`/`up_dir` are the
/// two axes the profile's (out, up) coordinates are measured against, perpendicular to the run
/// (e.g. world +X and +Y for a horizontal beam running along Z). Returns `None` for an unknown
/// profile id or a degenerate (near-zero-length) run.
pub fn extrude_profile(
    id: &str,
    a: Vec3,
    b: Vec3,
    out_dir: Vec3,
    up_dir: Vec3,
) -> Option<(Vec<Vertex>, Vec<u32>)> {
    let profile = extrusion_profile(id)?;
    if (b - a).length() < 0.001 {
        return None;
    }
    Some(crate::fibonacci::sweep_profile(&profile.points, a, b, out_dir, up_dir))
}

/// A ROAD CLASS (v0.585): a named, FIXED top-to-bottom material stack -- "an airplane runway has
/// different needs than a residential side road" (operator). The stack reuses `SurfaceLayer` (the
/// same model walls layer with), so road materials teach the same density/strength/cost. Used when a
/// road piece (or, v0.586, a road graph edge) is placed: it carries this class's layers.
#[derive(Debug, Clone, Deserialize)]
pub struct RoadType {
    pub id: String,
    pub label: String,
    /// Layers from the wearing course (top) down to the subgrade (bottom).
    pub layers: Vec<crate::home_structure::SurfaceLayer>,
    /// The rail track that lies on them; none on a road.
    #[serde(default)]
    pub track: Option<Track>,
    pub note: String,
}

/// A rail track: how far apart its rails are, and how far one tie is from the next, metres.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Track {
    pub gauge_m: f32,
    pub ties_every_m: f32,
}

impl RoadType {
    /// How high it lies over the floor, metres: its layers, of which 20 cm at most show.
    pub fn slab_m(&self) -> f32 {
        self.layers.iter().map(|l| l.thickness_m.max(0.0)).sum::<f32>().clamp(0.04, 0.2)
    }
}

/// The road-class registry, parsed once + embedded (same pattern as the others).
pub fn road_types() -> &'static [RoadType] {
    static REG: humanity_core::data_words::PerLanguage<Vec<RoadType>> = humanity_core::data_words::PerLanguage::new();
    REG.get(|| {
        const SRC: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/road_types.ron"));
        match ron::from_str::<Vec<RoadType>>(&humanity_core::data_words::text("blueprints/road_types.ron", SRC)) {
            Ok(v) => v,
            Err(e) => {
                log::error!("road_types.ron parse error: {e}");
                Vec::new()
            }
        }
    })
}

/// Look up a road class by id (None if unknown).
pub fn road_type(id: &str) -> Option<&'static RoadType> {
    road_types().iter().find(|t| t.id == id)
}

/// Palette items grouped by category, sorted by label -- mirrors `MachineHome::palette_categories`
/// so the construction palette renders structural pieces with the same widget. Wall sorts FIRST in
/// its category (a leading space) since it is the most-used tool.
pub fn palette_categories() -> Vec<(String, Vec<(String, String)>)> {
    use std::collections::BTreeMap;
    let mut by_cat: BTreeMap<String, Vec<(String, String, bool)>> = BTreeMap::new();
    for t in structure_types() {
        by_cat
            .entry(t.category.clone())
            .or_default()
            .push((t.id.clone(), t.label.clone(), t.kind == StructureKind::Wall));
    }
    by_cat
        .into_iter()
        .map(|(cat, mut items)| {
            // Wall first, then alphabetical by label.
            items.sort_by(|a, b| b.2.cmp(&a.2).then(a.1.cmp(&b.1)));
            (cat, items.into_iter().map(|(id, label, _)| (id, label)).collect())
        })
        .collect()
}

// ── Parametric mesh builders ──────────────────────────────────────────────────────────────────

/// An axis-aligned box between two corners, with correct outward face normals. Local space.
fn aabb_box(min: Vec3, max: Vec3, out: &mut (Vec<Vertex>, Vec<u32>)) {
    aabb_faces(min, max, true, out);
}

/// `aabb_box`, its top and bottom faces left out unless `caps`: a guard's baluster stands in the
/// shoe and under the top rail, so its ends could never be seen and are not drawn.
fn aabb_faces(min: Vec3, max: Vec3, caps: bool, out: &mut (Vec<Vertex>, Vec<u32>)) {
    let (x0, y0, z0) = (min.x, min.y, min.z);
    let (x1, y1, z1) = (max.x, max.y, max.z);
    // 6 faces, each its own 4 verts so normals are flat. (pos, normal) per face.
    let faces: [([Vec3; 4], [f32; 3]); 6] = [
        // +X
        ([Vec3::new(x1, y0, z0), Vec3::new(x1, y0, z1), Vec3::new(x1, y1, z1), Vec3::new(x1, y1, z0)], [1.0, 0.0, 0.0]),
        // -X
        ([Vec3::new(x0, y0, z1), Vec3::new(x0, y0, z0), Vec3::new(x0, y1, z0), Vec3::new(x0, y1, z1)], [-1.0, 0.0, 0.0]),
        // +Y (top)
        ([Vec3::new(x0, y1, z0), Vec3::new(x1, y1, z0), Vec3::new(x1, y1, z1), Vec3::new(x0, y1, z1)], [0.0, 1.0, 0.0]),
        // -Y (bottom)
        ([Vec3::new(x0, y0, z1), Vec3::new(x1, y0, z1), Vec3::new(x1, y0, z0), Vec3::new(x0, y0, z0)], [0.0, -1.0, 0.0]),
        // +Z
        ([Vec3::new(x1, y0, z1), Vec3::new(x0, y0, z1), Vec3::new(x0, y1, z1), Vec3::new(x1, y1, z1)], [0.0, 0.0, 1.0]),
        // -Z
        ([Vec3::new(x0, y0, z0), Vec3::new(x1, y0, z0), Vec3::new(x1, y1, z0), Vec3::new(x0, y1, z0)], [0.0, 0.0, -1.0]),
    ];
    for (quad, n) in faces {
        if !caps && n[1] != 0.0 {
            continue;
        }
        let base = out.0.len() as u32;
        for (i, p) in quad.iter().enumerate() {
            let uv = [(i == 1 || i == 2) as i32 as f32, (i >= 2) as i32 as f32];
            out.0.push(Vertex { position: [p.x, p.y, p.z], normal: n, uv });
        }
        // The pipeline is CCW-front + back-cull (renderer/pipeline.rs), so the winding must make the
        // geometric normal point OUTWARD (agreeing with `n`). For these face corner orders that is the
        // REVERSED diagonal -- emitting the forward diagonal renders every box inside-out. (v0.583 fix)
        out.1.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
    }
}

/// How wide each POST of a frame is (a Frame row: the elevator, the teleporter), metres across the
/// piece's width: 12% of the width, held between 6 and 25 cm. The posts stand at the two sides of
/// its width, the whole depth deep and the whole height tall, a lintel over them; it is drawn so
/// (`local_mesh`) and walked into so (`wall_collision::wall_segments`, the increment 7 follow-ups
/// of 2026-10-22: a frame was hollow to the walk, posts and all).
pub fn frame_post_width(ty: &StructureType) -> f32 {
    (ty.size.0 * 0.12).clamp(0.06, 0.25)
}

/// Build a piece's LOCAL-space geometry (footprint centred on X/Z origin, base at y=0).
fn local_mesh(ty: &StructureType) -> (Vec<Vertex>, Vec<u32>) {
    let (w, h, d) = ty.size;
    let (hw, hd) = (w * 0.5, d * 0.5);
    let mut out = (Vec::new(), Vec::new());
    match ty.shape {
        MeshShape::Box | MeshShape::Slab => {
            let t = solid_box_height(ty).unwrap_or(h);
            aabb_box(Vec3::new(-hw, 0.0, -hd), Vec3::new(hw, t, hd), &mut out);
        }
        MeshShape::Steps => {
            let n = ty.steps.max(1);
            let tread = d / n as f32;
            let riser = h / n as f32;
            for i in 0..n {
                let z0 = -hd + i as f32 * tread;
                // Each step a full-height column from the floor -> solid, walkable silhouette.
                aabb_box(
                    Vec3::new(-hw, 0.0, z0),
                    Vec3::new(hw, (i + 1) as f32 * riser, z0 + tread),
                    &mut out,
                );
            }
        }
        MeshShape::Ramp => {
            // Triangular prism: cross-section (in Z-Y) rises from (z=-hd,y=0) to (z=hd,y=h),
            // extruded across X. Two side triangles + the inclined top + bottom + far end.
            let p = |x: f32, y: f32, z: f32| Vertex { position: [x, y, z], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0] };
            // Bottom quad
            push_quad(&mut out, p(-hw, 0.0, -hd), p(hw, 0.0, -hd), p(hw, 0.0, hd), p(-hw, 0.0, hd), [0.0, -1.0, 0.0]);
            // Inclined top quad (the walking surface)
            push_quad(&mut out, p(-hw, 0.0, -hd), p(-hw, h, hd), p(hw, h, hd), p(hw, 0.0, -hd), [0.0, 1.0, 0.0]);
            // Far end (vertical face at +Z) -- corners ordered so the winding faces OUTWARD (+Z),
            // matching the other ramp faces (push_quad's convention is the reverse of aabb_box's).
            push_quad(&mut out, p(hw, 0.0, hd), p(hw, h, hd), p(-hw, h, hd), p(-hw, 0.0, hd), [0.0, 0.0, 1.0]);
            // Two side triangles (-X and +X)
            push_tri(&mut out, p(-hw, 0.0, -hd), p(-hw, 0.0, hd), p(-hw, h, hd), [-1.0, 0.0, 0.0]);
            push_tri(&mut out, p(hw, 0.0, -hd), p(hw, h, hd), p(hw, 0.0, hd), [1.0, 0.0, 0.0]);
        }
        MeshShape::Ladder => {
            let rail = 0.04_f32;
            // Two side rails.
            aabb_box(Vec3::new(-hw, 0.0, -rail), Vec3::new(-hw + rail * 2.0, h, rail), &mut out);
            aabb_box(Vec3::new(hw - rail * 2.0, 0.0, -rail), Vec3::new(hw, h, rail), &mut out);
            // Rungs.
            let n = ty.steps.max(2);
            for i in 0..n {
                let y = (i as f32 + 0.5) * (h / n as f32);
                aabb_box(Vec3::new(-hw, y - rail, -rail), Vec3::new(hw, y + rail, rail), &mut out);
            }
        }
        MeshShape::Frame => {
            let t = frame_post_width(ty);
            // Left + right posts.
            aabb_box(Vec3::new(-hw, 0.0, -hd), Vec3::new(-hw + t, h, hd), &mut out);
            aabb_box(Vec3::new(hw - t, 0.0, -hd), Vec3::new(hw, h, hd), &mut out);
            // Top lintel.
            aabb_box(Vec3::new(-hw, h - t, -hd), Vec3::new(hw, h, hd), &mut out);
        }
        MeshShape::Balustrade => match &ty.guard {
            Some(spec) => balustrade_local(spec, -hw, w, h, &mut out),
            None => aabb_box(Vec3::new(-hw, 0.0, -hd), Vec3::new(hw, h.max(0.05), hd), &mut out),
        },
        MeshShape::Handrail => match &ty.handrail {
            // Along X, its top at the row's height, standing `clearance_m` off a wall at -Z.
            Some(spec) => {
                let r = spec.diameter_m * 0.5;
                let z = -hd + spec.clearance_m + r;
                wall_rail(spec, Vec3::new(-hw, h - r, z), Vec3::new(hw, h - r, z), -hd, &mut out);
            }
            None => aabb_box(Vec3::new(-hw, 0.0, -hd), Vec3::new(hw, h.max(0.05), hd), &mut out),
        },
    }
    out
}

/// A guard (balustrade) by `spec` in its own frame, into `out`: along X from `x0` for `len`
/// metres, centred on Z, from y 0 to its top `h`. A post at each end and between them at most
/// `post_spacing_m` apart, a shoe on the floor and the top rail over everything, both the whole
/// length, and between each two posts the fewest vertical balusters that leave every clear gap under
/// `opening_m - GUARD_GAP_MARGIN_M`, evenly spaced. Every part is a box wound to face out; the
/// balusters have no end faces (the shoe and the rail cover them).
fn balustrade_local(spec: &GuardSpec, x0: f32, len: f32, h: f32, out: &mut (Vec<Vertex>, Vec<u32>)) {
    if len < 0.01 || h < 0.05 {
        return;
    }
    let rail_w = spec.rail.0.max(0.01);
    let rail_d = spec.rail.1.clamp(0.01, h * 0.3);
    let under_rail = h - rail_d;
    let shoe = spec.shoe_m.clamp(0.0, h * 0.2);
    let post = spec.post_m.max(0.01).min(len);
    let bal = spec.baluster_m.max(0.005);
    // The top rail and the shoe, end to end.
    aabb_box(Vec3::new(x0, under_rail, -rail_w * 0.5), Vec3::new(x0 + len, h, rail_w * 0.5), out);
    if shoe > 0.005 {
        let sw = (bal * 2.0).min(rail_w);
        aabb_box(Vec3::new(x0, 0.0, -sw * 0.5), Vec3::new(x0 + len, shoe, sw * 0.5), out);
    }
    // The posts: one flush with each end, the rest evenly between.
    let spans = ((len - post) / spec.post_spacing_m.max(0.1)).ceil().max(1.0) as usize;
    let pitch = (len - post) / spans as f32;
    let centres: Vec<f32> = (0..=spans).map(|k| x0 + post * 0.5 + k as f32 * pitch).collect();
    for &c in &centres {
        aabb_box(Vec3::new(c - post * 0.5, 0.0, -post * 0.5), Vec3::new(c + post * 0.5, under_rail, post * 0.5), out);
    }
    // The balusters, standing in the shoe, between each two posts' faces.
    let gap_max = (spec.opening_m - GUARD_GAP_MARGIN_M).max(0.01);
    for pair in centres.windows(2) {
        let (from, to) = (pair[0] + post * 0.5, pair[1] - post * 0.5);
        let clear = to - from;
        if clear < gap_max {
            continue; // the posts alone leave no gap the sphere fits
        }
        // The fewest n with (clear - n * bal) / (n + 1) < gap_max.
        let n = ((clear - gap_max) / (bal + gap_max)).floor() as usize + 1;
        let gap = (clear - n as f32 * bal) / (n + 1) as f32;
        for k in 0..n {
            let x = from + gap * (k + 1) as f32 + bal * k as f32;
            aabb_faces(Vec3::new(x, shoe, -bal * 0.5), Vec3::new(x + bal, under_rail, bal * 0.5), false, out);
        }
    }
}

/// A guard by `spec` along the straight run `a` -> `b` ((x, z) metres) from the floor at `y0` up to
/// its top at `y1`, into `out` in the same metres: `balustrade_local` turned to face the run (the
/// yaw `structure_mesh` uses: local +X along it) and moved there.
pub fn balustrade_into(spec: &GuardSpec, a: (f32, f32), b: (f32, f32), y0: f32, y1: f32, out: &mut (Vec<Vertex>, Vec<u32>)) {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dz * dz).sqrt();
    if len < 0.01 || y1 - y0 < 0.05 {
        return;
    }
    let mut local = (Vec::new(), Vec::new());
    balustrade_local(spec, 0.0, len, y1 - y0, &mut local);
    yawed_into(local, Vec3::new(a.0, y0, a.1), crate::det_math::atan2(-dz, dx), out);
}

/// A straight wall rail by `spec` from `p0` to `p1` (its centre line), on the wall at `wall_z` (a
/// plane of constant z, the rail running along X): the round rail, each end returned to the wall
/// (the IRC's R311.7.8.3: handrail ends "shall be returned or shall terminate in newel posts or
/// safety terminals"), and a bracket under it at least every `bracket_spacing_m`.
fn wall_rail(spec: &HandrailSpec, p0: Vec3, p1: Vec3, wall_z: f32, out: &mut (Vec<Vertex>, Vec<u32>)) {
    let r = spec.diameter_m * 0.5;
    tube_into(p0, p1, r, RAIL_SIDES, out);
    for p in [p0, p1] {
        tube_into(p, Vec3::new(p.x, p.y, wall_z), r, RAIL_SIDES, out);
    }
    let gaps = (p0.distance(p1) / spec.bracket_spacing_m.max(0.3)).ceil() as usize;
    for k in 1..gaps {
        let c = p0.lerp(p1, k as f32 / gaps as f32);
        rail_bracket(c, r, RailWall::AlongZ(wall_z), out);
    }
}

/// How many sides a rail's round section is drawn with.
const RAIL_SIDES: u32 = 8;

/// Where the wall a rail is fixed to stands, off the rail: a plane of constant z (a wall rail
/// along X) or of constant x (a stair's side, the rail running along Z).
#[derive(Clone, Copy)]
enum RailWall {
    AlongZ(f32),
    AlongX(f32),
}

/// A rail bracket under the rail at `c` (a point of its centre line, radius `r`): a flat arm from
/// the rail's underside across to the wall.
fn rail_bracket(c: Vec3, r: f32, wall: RailWall, out: &mut (Vec<Vertex>, Vec<u32>)) {
    const ARM_W: f32 = 0.025;
    const ARM_H: f32 = 0.03;
    let (y0, y1) = (c.y - r - ARM_H, c.y - r);
    match wall {
        RailWall::AlongZ(z) => {
            aabb_box(Vec3::new(c.x - ARM_W * 0.5, y0, z.min(c.z)), Vec3::new(c.x + ARM_W * 0.5, y1, z.max(c.z)), out)
        }
        RailWall::AlongX(x) => {
            aabb_box(Vec3::new(x.min(c.x), y0, c.z - ARM_W * 0.5), Vec3::new(x.max(c.x), y1, c.z + ARM_W * 0.5), out)
        }
    }
}

/// A round tube of radius `r` and `sides` sides from `p0` to `p1`, capped at both ends, every face
/// wound to face out, into `out`.
fn tube_into(p0: Vec3, p1: Vec3, r: f32, sides: u32, out: &mut (Vec<Vertex>, Vec<u32>)) {
    let axis = p1 - p0;
    let len = axis.length();
    if len < 1e-5 || r <= 0.0 {
        return;
    }
    let a = axis / len;
    // Two unit vectors across the axis with e1 x e2 = a, so the ring's order winds outward.
    let helper = if a.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let e1 = a.cross(helper).normalize();
    let e2 = a.cross(e1);
    let ring = |k: u32| {
        let t = k as f32 / sides as f32 * std::f32::consts::TAU;
        e1 * crate::det_math::cos(t) + e2 * crate::det_math::sin(t)
    };
    let base = out.0.len() as u32;
    for k in 0..=sides {
        let n = ring(k);
        let u = k as f32 / sides as f32 * std::f32::consts::TAU * r;
        for (p, v) in [(p0, 0.0), (p1, len)] {
            let q = p + n * r;
            out.0.push(Vertex { position: [q.x, q.y, q.z], normal: [n.x, n.y, n.z], uv: [u, v] });
        }
    }
    for k in 0..sides {
        let (s0, e0, s1, e1i) = (base + 2 * k, base + 2 * k + 1, base + 2 * k + 2, base + 2 * k + 3);
        out.1.extend_from_slice(&[s0, s1, e1i, s0, e1i, e0]);
    }
    // The caps: a fan round each end's centre, facing along the axis.
    for (p, n, outward) in [(p0, -a, false), (p1, a, true)] {
        let c = out.0.len() as u32;
        out.0.push(Vertex { position: [p.x, p.y, p.z], normal: [n.x, n.y, n.z], uv: [0.0, 0.0] });
        for k in 0..sides {
            let q = p + ring(k) * r;
            out.0.push(Vertex { position: [q.x, q.y, q.z], normal: [n.x, n.y, n.z], uv: [0.0, 0.0] });
        }
        for k in 0..sides {
            let (i0, i1) = (c + 1 + k, c + 1 + (k + 1) % sides);
            if outward {
                out.1.extend_from_slice(&[c, i0, i1]);
            } else {
                out.1.extend_from_slice(&[c, i1, i0]);
            }
        }
    }
}

/// Local-frame geometry turned by `yaw_rad` about Y and moved to `pos`, appended to `out`: the
/// transform `structure_mesh` uses (local +X maps to (cos yaw, -sin yaw)), normals turned too.
fn yawed_into(local: (Vec<Vertex>, Vec<u32>), pos: Vec3, yaw_rad: f32, out: &mut (Vec<Vertex>, Vec<u32>)) {
    let (s, c) = crate::det_math::sin_cos(yaw_rad);
    let rot = |x: f32, z: f32| (x * c + z * s, -x * s + z * c);
    let base = out.0.len() as u32;
    out.0.extend(local.0.into_iter().map(|mut v| {
        let (px, pz) = rot(v.position[0], v.position[2]);
        v.position = [px + pos.x, v.position[1] + pos.y, pz + pos.z];
        let (nx, nz) = rot(v.normal[0], v.normal[2]);
        v.normal = [nx, v.normal[1], nz];
        v
    }));
    out.1.extend(local.1.into_iter().map(|i| i + base));
}

/// The `handrail` row: the house rule for a stair's handrails (ship homes increment 7). None
/// while the row or its spec is missing, and then no stair has rails.
pub fn handrail_type() -> Option<(&'static StructureType, &'static HandrailSpec)> {
    let t = structure_type("handrail")?;
    Some((t, t.handrail.as_ref()?))
}

/// A stair's HANDRAILS (ship homes increment 7, plan decision 8; the finding's "Handrail": on a
/// flight of `min_risers` or more risers, on both sides when the stair is `both_sides_from_m` or
/// wider, the rail's top the `handrail` row's height above the line through the treads' nosings),
/// for a Steps piece of `ty` at `pos` and `yaw_rad`: the vertices, indices and the rails' colour
/// (the `handrail` row's). Each rail runs over the flight from directly above its lowest riser to
/// directly above its top one, `clearance_m` in from the stair's side (where the wall the stair
/// runs beside stands), returned to that side at both ends, on brackets between. None for any
/// other shape, a short flight, or no `handrail` row.
///
/// The top of a sloped round rail seen in a vertical line is its radius over cos(pitch) above its
/// centre line (the vertical section through a sloped cylinder is an ellipse), so the centre line
/// stands that much under the height the rule names.
pub fn stair_handrails(ty: &StructureType, pos: Vec3, yaw_rad: f32) -> Option<(Vec<Vertex>, Vec<u32>, (f32, f32, f32))> {
    if ty.shape != MeshShape::Steps {
        return None;
    }
    let (rail, spec) = handrail_type()?;
    let n = ty.steps.max(1);
    if n < spec.min_risers.max(2) {
        return None;
    }
    let (w, h, d) = ty.size;
    let (hw, hd) = (w * 0.5, d * 0.5);
    let (tread, riser) = (d / n as f32, h / n as f32);
    let r = spec.diameter_m * 0.5;
    let cos_pitch = tread / (tread * tread + riser * riser).sqrt();
    let above = rail.size.1 - r / cos_pitch;
    let sides: &[f32] = if w >= spec.both_sides_from_m { &[-1.0, 1.0] } else { &[-1.0] };
    let mut local = (Vec::new(), Vec::new());
    for &side in sides {
        let x = side * (hw - spec.clearance_m - r);
        let wall_x = side * hw;
        // The nosing line: the first tread's front edge (z -hd, y one riser) to the last's.
        let p0 = Vec3::new(x, riser + above, -hd);
        let p1 = Vec3::new(x, n as f32 * riser + above, -hd + (n - 1) as f32 * tread);
        tube_into(p0, p1, r, RAIL_SIDES, &mut local);
        for p in [p0, p1] {
            tube_into(p, Vec3::new(wall_x, p.y, p.z), r, RAIL_SIDES, &mut local);
        }
        let gaps = (p0.distance(p1) / spec.bracket_spacing_m.max(0.3)).ceil() as usize;
        for k in 1..gaps {
            let c = p0.lerp(p1, k as f32 / gaps as f32);
            rail_bracket(c, r, RailWall::AlongX(wall_x), &mut local);
        }
    }
    let mut out = (Vec::new(), Vec::new());
    yawed_into(local, pos, yaw_rad, &mut out);
    Some((out.0, out.1, rail.color))
}

fn push_quad(out: &mut (Vec<Vertex>, Vec<u32>), a: Vertex, b: Vertex, c: Vertex, d: Vertex, n: [f32; 3]) {
    let base = out.0.len() as u32;
    for (i, mut v) in [a, b, c, d].into_iter().enumerate() {
        v.normal = n;
        v.uv = [(i == 1 || i == 2) as i32 as f32, (i >= 2) as i32 as f32];
        out.0.push(v);
    }
    out.1.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

fn push_tri(out: &mut (Vec<Vertex>, Vec<u32>), a: Vertex, b: Vertex, c: Vertex, n: [f32; 3]) {
    let base = out.0.len() as u32;
    for mut v in [a, b, c] {
        v.normal = n;
        out.0.push(v);
    }
    out.1.extend_from_slice(&[base, base + 1, base + 2]);
}

/// Build a placed piece's WORLD/home-local geometry: the local mesh yaw-rotated by `yaw_rad` (around
/// Y) and translated to `pos`. Normals are rotated too so lighting is correct.
pub fn structure_mesh(ty: &StructureType, pos: Vec3, yaw_rad: f32) -> (Vec<Vertex>, Vec<u32>) {
    let (mut verts, indices) = local_mesh(ty);
    let (s, c) = crate::det_math::sin_cos(yaw_rad);
    let rot = |x: f32, z: f32| (x * c + z * s, -x * s + z * c);
    for v in &mut verts {
        let (px, pz) = rot(v.position[0], v.position[2]);
        v.position = [px + pos.x, v.position[1] + pos.y, pz + pos.z];
        let (nx, nz) = rot(v.normal[0], v.normal[2]);
        v.normal = [nx, v.normal[1], nz];
    }
    (verts, indices)
}

/// World (px,pz) -> the piece's LOCAL (x,z) coordinates (inverse of `structure_mesh`'s yaw): used
/// by the footing + footprint tests so they agree exactly with the rendered geometry (v0.584), and
/// by an elevator's reach (ship/lifts.rs `Lift::reaches`).
pub fn world_to_local_xz(pos: (f32, f32, f32), yaw_rad: f32, px: f32, pz: f32) -> (f32, f32) {
    let (s, c) = crate::det_math::sin_cos(yaw_rad);
    let (dx, dz) = (px - pos.0, pz - pos.2);
    // structure_mesh maps local->world by (x*c + z*s, -x*s + z*c); this is the inverse rotation.
    (dx * c - dz * s, dx * s + dz * c)
}

/// How far from its own place, along X or along Z, any piece of any type can be stood on, however it is turned: a foot farther off
/// than this is over none of it, and need not look up what type it is (every foot of every person asked that of every stair and
/// lift of the ship in every picture, 1 ms on the busy square, 2027-01-02).
pub fn farthest_reach() -> f32 {
    // Half of both sides together is never less than half the diagonal, and the edges' tolerance of 0.05 m turned is under 0.1.
    structure_types().iter().map(|t| (t.size.0 + t.size.2) * 0.5 + 0.1).fold(0.0, f32::max)
}

/// Is world (px,pz) within this piece's footprint (a small tolerance so edges count)? (v0.584)
pub fn in_footprint(ty: &StructureType, pos: (f32, f32, f32), yaw_rad: f32, px: f32, pz: f32) -> bool {
    let (w, _, d) = ty.size;
    let (lx, lz) = world_to_local_xz(pos, yaw_rad, px, pz);
    lx.abs() <= w * 0.5 + 0.05 && lz.abs() <= d * 0.5 + 0.05
}

/// How tall a SOLID BOX piece is over its foot, metres, as it is drawn (`local_mesh`), stood on
/// (`walk_surface`) and walked into (`wall_collision`'s box faces, the increment 7 follow-ups of
/// 2026-10-21): a Box its row's height (at least 0.05), a Slab its row's height held between 0.02
/// and 0.3. None for every other shape: a flight or a ramp is solid by its steps, and a frame, a
/// ladder, a guard or a handrail is no box.
pub fn solid_box_height(ty: &StructureType) -> Option<f32> {
    let h = ty.size.1;
    match ty.shape {
        MeshShape::Box => Some(h.max(0.05)),
        MeshShape::Slab => Some(h.clamp(0.02, 0.3)),
        _ => None,
    }
}

/// The WALKABLE-surface world height at (px,pz) for a piece placed at `pos`/`yaw_rad`, or None if
/// (px,pz) is outside the footprint or the piece has no standable top (a hollow Frame -- elevator /
/// teleporter -- or a Ladder, which you climb). For Steps it's the top of the step under you; for a
/// Ramp the interpolated slope; for a Box / Slab the flat top. Lets the player WALK UP stairs/ramps
/// and ONTO platforms (the ground-floor sampler reads this each frame). (v0.584)
pub fn walk_surface(ty: &StructureType, pos: (f32, f32, f32), yaw_rad: f32, px: f32, pz: f32) -> Option<f32> {
    let (w, h, d) = ty.size;
    let (lx, lz) = world_to_local_xz(pos, yaw_rad, px, pz);
    if lx.abs() > w * 0.5 + 0.05 || lz.abs() > d * 0.5 + 0.05 {
        return None;
    }
    let surf = match ty.shape {
        // Nobody stands on a ladder (it is climbed), in a frame, on a guard or on a handrail.
        MeshShape::Frame | MeshShape::Ladder | MeshShape::Balustrade | MeshShape::Handrail => return None,
        MeshShape::Box | MeshShape::Slab => solid_box_height(ty)?,
        MeshShape::Steps => {
            let n = ty.steps.max(1);
            let tread = d / n as f32;
            let riser = h / n as f32;
            let idx = (((lz + d * 0.5) / tread).floor() as i32).clamp(0, n as i32 - 1);
            (idx as f32 + 1.0) * riser
        }
        MeshShape::Ramp => h * ((lz + d * 0.5) / d).clamp(0.0, 1.0),
    };
    Some(pos.1 + surf)
}

/// The footprint half-extents (X, Z) of a piece AFTER a yaw rotation -- used to draw its bounds
/// gizmo + (v0.584) test the player's footing. Returns (half_w_world, height, half_d_world) of the
/// axis-aligned bounding box enclosing the rotated footprint.
pub fn rotated_half_extents(ty: &StructureType, yaw_rad: f32) -> (f32, f32, f32) {
    let (w, h, d) = ty.size;
    let (s, c) = crate::det_math::sin_cos(yaw_rad);
    let hw = (w * 0.5 * c.abs()) + (d * 0.5 * s.abs());
    let hd = (w * 0.5 * s.abs()) + (d * 0.5 * c.abs());
    (hw, h, hd)
}

#[cfg(test)]
mod tests {
    /// EACH FILLER KIND HAS ITS OWN SHAPE (2026-09-29). Every kind the data names
    /// builds more than one box, and every box stays inside its cell and under its
    /// height, at the data's own sizes. Red check, run: a stall roof set 0.1 m
    /// higher pokes out of its height and fails. The "cradle" -> "parking_spot"
    /// rename (2026-11-07): with the test asking for parking_spot and the data still
    /// saying cradle, it failed with "cradle has no shape".
    #[test]
    fn every_filler_kind_builds_inside_its_cell() {
        for f in super::zone_fillers() {
            assert!(matches!(f.mesh_kind.as_str(), "rack" | "stall" | "parking_spot" | "array"), "{} has no shape", f.mesh_kind);
            let (fw, fd) = f.footprint;
            let h = f.built_height(6.0);
            let (cx, cz) = (12.5, -40.0);
            let parts = super::filler_parts(&f.mesh_kind, cx, cz, fw, fd, h);
            assert!(parts.len() > 1, "{} is more than a silhouette", f.mesh_kind);
            for [x, z, w, d, y, ph] in parts {
                let e = 1e-4;
                assert!(w > 0.0 && d > 0.0 && ph > 0.0, "{}: an empty box", f.mesh_kind);
                assert!(x >= cx - e && x + w <= cx + fw + e && z >= cz - e && z + d <= cz + fd + e, "{}: outside its cell", f.mesh_kind);
                assert!(y >= -e && y + ph <= h + e, "{}: {y} + {ph} is over {h}", f.mesh_kind);
            }
        }
        assert_eq!(super::filler_parts("box", 0.0, 0.0, 2.0, 2.0, 3.0), vec![[0.0, 0.0, 2.0, 2.0, 0.0, 3.0]]);
    }

    /// A NARROW FILLER CELL BUILDS, IT DOES NOT CRASH (2026-10-02). Every kind,
    /// at 0.5 m and 0.3 m in either direction, still gives non-empty boxes inside
    /// its cell and under its height. `f32::clamp` panics when its floor is over
    /// its ceiling, and the parking spot's rail (floor 0.3 m, ceiling a quarter of
    /// the width) and the stall's counter (floor 0.4 m, ceiling the depth) did
    /// exactly that. Red check, run: with the rail's `clamp` put back the test
    /// panicked ("min > max") at the first 0.5 m parking spot (then called a cradle).
    #[test]
    fn a_narrow_filler_cell_builds_without_panicking() {
        let (cx, cz, h) = (3.0, -2.0, 2.5);
        for kind in ["rack", "stall", "parking_spot", "array"] {
            for (fw, fd) in [(0.5, 0.5), (0.5, 4.0), (4.0, 0.5), (0.3, 0.3), (0.3, 4.0), (4.0, 0.3)] {
                let parts = super::filler_parts(kind, cx, cz, fw, fd, h);
                assert!(!parts.is_empty(), "{kind} {fw}x{fd}: nothing built");
                for [x, z, w, d, y, ph] in parts {
                    let e = 1e-4;
                    assert!(w > 0.0 && d > 0.0 && ph > 0.0, "{kind} {fw}x{fd}: an empty box");
                    assert!(x >= cx - e && x + w <= cx + fw + e && z >= cz - e && z + d <= cz + fd + e, "{kind} {fw}x{fd}: outside its cell");
                    assert!(y >= -e && y + ph <= h + e, "{kind} {fw}x{fd}: {y} + {ph} is over {h}");
                }
            }
        }
    }

    use super::*;

    #[test]
    fn registry_parses_and_has_core_pieces() {
        let types = structure_types();
        assert!(!types.is_empty(), "structure_types.ron should parse");
        for id in ["wall", "stairs", "ladder", "elevator", "teleporter", "train", "road"] {
            assert!(structure_type(id).is_some(), "missing structural type {id}");
        }
    }

    #[test]
    fn wall_is_the_only_wall_kind_and_sorts_first() {
        let cats = palette_categories();
        let structure = cats.iter().find(|(c, _)| c == "Structure").expect("Structure category");
        assert_eq!(structure.1.first().map(|(id, _)| id.as_str()), Some("wall"), "Wall leads the palette");
        let walls = structure_types().iter().filter(|t| t.kind == StructureKind::Wall).count();
        assert_eq!(walls, 1, "exactly one Wall kind");
    }

    #[test]
    fn every_shape_builds_non_empty_geometry() {
        for ty in structure_types() {
            if ty.kind == StructureKind::Wall {
                continue; // wall is drawn, not placed -- its mesh is unused
            }
            let (v, i) = structure_mesh(ty, Vec3::new(5.0, 0.0, 5.0), 0.7);
            assert!(!v.is_empty() && !i.is_empty(), "{} built empty geometry", ty.id);
            assert_eq!(i.len() % 3, 0, "{} indices not triangulated", ty.id);
            // Every index is in range.
            assert!(i.iter().all(|&idx| (idx as usize) < v.len()), "{} index out of range", ty.id);
        }
    }

    #[test]
    fn every_triangle_winds_outward() {
        // The pipeline is CCW-front + back-cull, so each triangle's GEOMETRIC normal (from its winding)
        // must agree in sign with the face's declared vertex normal -- otherwise the face is culled and
        // the piece renders inside-out. This locks the v0.583 winding fixes (aabb_box + the ramp face).
        for ty in structure_types() {
            if ty.kind == StructureKind::Wall {
                continue;
            }
            let (v, idx) = structure_mesh(ty, Vec3::ZERO, 0.0);
            for tri in idx.chunks(3) {
                let (a, b, c) = (v[tri[0] as usize], v[tri[1] as usize], v[tri[2] as usize]);
                let e1 = Vec3::from(b.position) - Vec3::from(a.position);
                let e2 = Vec3::from(c.position) - Vec3::from(a.position);
                let geo = e1.cross(e2);
                let declared = Vec3::from(a.normal);
                if geo.length() < 1e-6 || declared.length() < 1e-6 {
                    continue; // degenerate / unset -- skip
                }
                assert!(
                    geo.dot(declared) > 0.0,
                    "{} has an inside-out triangle (geo {:?} vs declared {:?})",
                    ty.id, geo, declared
                );
            }
        }
    }

    #[test]
    fn no_piece_reaches_farther_than_the_farthest() {
        // EVERY TYPE, TURNED EVERY 5 DEGREES, is stood on only within `farthest_reach` of its place, along X and along Z: the feet
        // pass over whatever lies farther off without asking.
        let reach = farthest_reach();
        let mut met = 0;
        for ty in structure_types() {
            for turn in 0..72 {
                let yaw = (turn as f32 * 5.0).to_radians();
                for along in 0..=40 {
                    let other = reach * (along as f32 / 20.0 - 1.0);
                    for (x, z) in [(reach + 0.01, other), (-reach - 0.01, other), (other, reach + 0.01), (other, -reach - 0.01)] {
                        assert!(!in_footprint(ty, (0.0, 0.0, 0.0), yaw, x, z), "{} turned by {} degrees reaches ({x}, {z})", ty.id, turn * 5);
                    }
                    met += usize::from(in_footprint(ty, (0.0, 0.0, 0.0), yaw, other * 0.5, 0.0));
                }
            }
        }
        assert!(met > 1000, "and within it there is something to stand on: {met}");
    }

    #[test]
    fn walk_surface_ascends_stairs_and_skips_frames() {
        let stairs = structure_type("stairs").unwrap();
        let (_, h, d) = stairs.size;
        let pos = (10.0, 0.0, 10.0);
        // Near edge (low z) is a low step; far edge (high z) is near the full height. yaw 0 -> +Z up.
        let near = walk_surface(stairs, pos, 0.0, 10.0, 10.0 - d * 0.5 + 0.05).unwrap();
        let far = walk_surface(stairs, pos, 0.0, 10.0, 10.0 + d * 0.5 - 0.05).unwrap();
        assert!(far > near, "stairs ascend front-to-back ({near} -> {far})");
        assert!(far <= pos.1 + h + 1e-3 && near >= pos.1, "within [base, base+h]");
        // Outside the footprint -> no footing.
        assert!(walk_surface(stairs, pos, 0.0, 100.0, 100.0).is_none());
        // A hollow frame (teleporter) gives no footing -- you walk through the arch.
        let tp = structure_type("teleporter").unwrap();
        assert!(walk_surface(tp, pos, 0.0, 10.0, 10.0).is_none());
        // A train platform (Box) lifts you onto its flat top.
        let train = structure_type("train").unwrap();
        let top = walk_surface(train, pos, 0.0, 10.0, 10.0).unwrap();
        assert!((top - (pos.1 + train.size.1)).abs() < 1e-3, "platform top = base + height");
    }

    #[test]
    fn a_deck_gives_footing_at_its_placed_height() {
        // The multi-level core (v0.588): a deck placed at height H is a standable floor at ~H, so the
        // ground sampler keeps the player up there after they climb the stairs.
        let deck = structure_type("deck").expect("deck piece exists");
        let h = 3.0_f32;
        let top = walk_surface(deck, (10.0, h, 10.0), 0.0, 10.0, 10.0).expect("deck has footing");
        assert!((top - (h + deck.size.1.clamp(0.02, 0.3))).abs() < 1e-3, "deck top = base height + slab");
        assert!(top > h, "footing is above the placed base, i.e. an upper level");
    }

    #[test]
    fn ramp_surface_interpolates_linearly() {
        let ramp = structure_type("ramp").unwrap();
        let (_, h, d) = ramp.size;
        let pos = (0.0, 0.0, 0.0);
        let mid = walk_surface(ramp, pos, 0.0, 0.0, 0.0).unwrap(); // local z = 0 -> halfway
        assert!((mid - h * 0.5).abs() < 0.05, "ramp midpoint ~ half height, got {mid}");
        let _ = d;
    }

    #[test]
    fn road_types_parse_with_layered_stacks() {
        let roads = road_types();
        assert!(!roads.is_empty(), "road_types.ron should parse");
        for id in ["footpath", "residential", "highway", "runway"] {
            let r = road_type(id).unwrap_or_else(|| panic!("missing road class {id}"));
            assert!(!r.layers.is_empty(), "{id} has a material stack");
            assert!(r.layers.iter().all(|l| l.thickness_m > 0.0), "{id} layer thickness positive");
        }
        // The runway is the heaviest stack (operator: thickest of any class).
        let total = |id: &str| road_type(id).unwrap().layers.iter().map(|l| l.thickness_m).sum::<f32>();
        assert!(total("runway") > total("residential"), "runway is thicker than a residential road");
        // One kind is a rail track, and its ties lie closer than its rails are apart.
        let tracks: Vec<Track> = roads.iter().filter_map(|r| r.track).collect();
        assert!(matches!(tracks[..], [t] if t.gauge_m > 0.5 && t.ties_every_m > 0.3 && t.ties_every_m < t.gauge_m), "{tracks:?}");
    }

    #[test]
    fn rotated_extents_grow_under_45deg() {
        let ty = structure_type("train").unwrap(); // 3 x ? x 8 footprint
        let (hw0, _, hd0) = rotated_half_extents(ty, 0.0);
        let (hw45, _, hd45) = rotated_half_extents(ty, std::f32::consts::FRAC_PI_4);
        assert!(hw45 > hw0 && hd45 < hd0 + 0.01, "45deg rotation widens X, the AABB grows");
    }

    /// v0.640: the 2020 T-slot extrusion profile parses, has a closed polygon, resolves to a real
    /// wall_materials.ron entry (Aluminum), and actually extrudes real geometry at both a short and
    /// a long run length, proving `sweep_profile` (proven for interior trim) works unmodified for a
    /// structural framing member -- no 3D model needed for a constant-cross-section beam.
    #[test]
    fn extrusion_2020_tslot_profile_parses_and_sweeps_to_real_geometry() {
        let profiles = extrusion_profiles();
        assert!(!profiles.is_empty(), "extrusion_profiles.ron should parse");
        let p = extrusion_profile("extrusion_2020_tslot").expect("the 2020 T-slot profile exists");
        assert!(p.points.len() >= 4, "a closed polygon needs at least 4 points");
        assert!(p.mass_kg_per_m > 0.0, "a real mass-per-metre figure");
        assert!(
            crate::home_structure::wall_material(p.material).is_some(),
            "the profile's material id resolves to a real wall_materials.ron entry"
        );

        // A 1m beam (matching the operator's own reference length) along +Z.
        let (v1, i1) = extrude_profile(
            "extrusion_2020_tslot",
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::X,
            Vec3::Y,
        )
        .expect("a 1m run sweeps");
        assert!(!v1.is_empty() && !i1.is_empty(), "real geometry for a 1m beam");
        assert_eq!(i1.len() % 3, 0, "triangulated");

        // A much longer beam (e.g. 4m) produces the SAME cross-section, just extruded further,
        // proving this scales to any length with zero new authored content.
        let (v4, _) = extrude_profile(
            "extrusion_2020_tslot",
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 4.0),
            Vec3::X,
            Vec3::Y,
        )
        .expect("a 4m run sweeps");
        let max_z_1m = v1.iter().map(|v| v.position[2]).fold(f32::MIN, f32::max);
        let max_z_4m = v4.iter().map(|v| v.position[2]).fold(f32::MIN, f32::max);
        assert!(max_z_4m > max_z_1m + 2.0, "a longer run produces a longer beam, not a stretched cap");

        // A degenerate (zero-length) run is a clean no-op, not a panic or garbage geometry.
        assert!(extrude_profile("extrusion_2020_tslot", Vec3::ZERO, Vec3::ZERO, Vec3::X, Vec3::Y).is_none());
        // An unknown profile id is a clean None, not a panic.
        assert!(extrude_profile("no_such_profile", Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0), Vec3::X, Vec3::Y).is_none());
    }
}
