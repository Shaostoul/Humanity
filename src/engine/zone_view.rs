//! The ship generator's ZONE VIEW in the world (docs/design/ship-generator.md sections 6 and 9,
//! rung 1): the generated ship's shell, every surface flat in its zone kind's colour and unlit, so
//! what is what reads from far away, whole or cut open.
//!
//! WHAT IT DRAWS. The WORLD SHIP always (the ship generator's goal 3, 2026-12-18): drums.ron's
//! `world_ship`, standing so its first plot's corner is the zero of ship metres
//! (humanity_ship::ring_plots). With the view on, also every order in `data/ship/orders/`, side by
//! side at full scale where drums.ron's `lineup` stands them, outside the world ship's hull (the
//! operator's first goal, 2026-12-18: "Getting the ships to spawn as the simple colors in their full
//! size close together so I can easily look at them with the f9 dev flight cheat"). When a rig's
//! `zone_view_ship` pin asks for one ship, that ship alone stands where the world ship does. Each
//! is planned by the generator
//! (`humanity_ship::ship_gen`), its surfaces made by `ship_gen::shell`, and all of them drawn by one
//! patch tree (`humanity_core::surface_patches`): small patches near the eye, large ones far away,
//! a frame's builds held to `patches.build_ms`. Their patches go in the home's draw list and ride the
//! station offset like everything else aboard.
//!
//! WHERE IT STANDS. All of it is worked out in the world ship's plan (`ship_gen`: the spin axis along x at y 0
//! and z 0), which never moves; `World::at` puts that plan on p1's plate of the ring's floor, and the
//! home's frame from there to the eye's own plate (`Stands`; humanity_ship::home_frame).
//!
//! THE RINGS TURN (2026-12-26; humanity_ship::ring_turns): nothing is built again for it. Each surface is of a ring or of what
//! stands still (`World::surface_ring`), and the patches of each part are chosen from where the eye is in that part's numbers and
//! drawn where the part is turned to this frame.
//!
//! THE SWITCHES. `GuiState.world.zone_view`: your ship alone, or with every size beside it, whole,
//! cut in half along the axis, or cut across where the first ring's floor is lowest (the Z key
//! steps through them; the `zone_view` showcase verb sets one). A cut cuts the world ship too. On the
//! Maps page, the "Ship zones" layer shows every size whole while the page is open.
//!
//! THE TWO LOOKS (`GuiState.world.zone_look`, the X key, Settings > Graphics > Ship look):
//! - ZONE COLOURS are data (`data/ship/zone_kinds.ron`), one material a kind, of material type 28
//!   (`MATERIAL_TYPE_FLAT_ZONE`): the colour as it is, no sun and no shadow (90-fragment-main.wgsl).
//! - MATERIALS (goal 2, 2026-12-18: "get them to render with proper textures"): each surface drawn
//!   as what it is made of (drums.ron's `materials` by its part's role), lit and shadowed, one
//!   material a look of `data/ship/looks.ron`, of material type 29 (`MATERIAL_TYPE_SHIP_LOOK`):
//!   welded plates, glass panes in frames, grass and soil, water, the patterns made in the shader
//!   from each vertex's metres on its surface. Air is left out of the shell (`Shell::of_without`),
//!   so a cut shows the space under the homes empty. A see-through look (glass: its `alpha` under 1)
//!   goes in the transparent list, so the sky shows through the roofs from the floor. The Maps
//!   page's layer is always zone colours.
//!
//! COST (section 8). Measured per frame as `cpu.zone_view` (the selection, the builds, the list)
//! and its meshes' memory as `vram.zone_view`; the figures for each vantage are in
//! ship-generator.md, rung 1.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use glam::{DVec3, Vec3};
use humanity_core::surface_patches::{PatchCache, PatchKey};
use humanity_ship::drums::Drums;
use humanity_ship::pasture_fence::PastureFence;
use humanity_ship::plot_copies::Reach;
use humanity_ship::floor::{Floor, Pose, HOME};
use humanity_ship::home_frame::HomeFrame;
use humanity_ship::house_sign::{HouseSign, Signs, HOUSE_SIGN_FILE};
use humanity_ship::leaves_and_armor::ShipEdges;
use humanity_ship::ring_shade::{lit_by, FarShare, Ring, RoofGlass};
use humanity_ship::ring_turns::RingTurns;
use humanity_ship::roof_lines::{BoxBars, RoundBars};
use humanity_ship::ship_gen::shafts::{tall_walls, TallWall};
use humanity_ship::ship_gen::shell::{Cutaway, Face, Shell};
use humanity_ship::ship_gen::{self, GenData, RingGrid, Shape, VaultLayout, ZoneKinds};
use humanity_ship::ship_lamps::{ShipLamps, Stands as ShipStands, Strip};
use humanity_ship::ship_looks::{Pattern, ShipLooks};
use humanity_ship::street_lamps::StreetLamps;
use humanity_ship::street_things::{StreetThings, STREET_THINGS_FILE};
use humanity_ship::sunline::Sunline;

use crate::engine::far_plots;
use crate::engine::pasture::Fences;
use crate::engine::state::EngineState;
use crate::gui::areas::world::{ZoneLook, ZoneView};
use crate::renderer::mesh::Mesh;
use crate::renderer::ring_shade::{RingPlace, RingShade};
use crate::renderer::RenderObject;

/// Material type 28, a zone view surface: its base colour exactly as zone_kinds.ron writes it, no
/// sun, no shadow, no texture, so what is what reads at any distance (2026-12-18). The shader
/// (90-fragment-main.wgsl) takes it back through the tone curve, as a mirror's glass is, and hands it
/// to the screens' emitter path; its emissive above 0.05 keeps it out of the shadows
/// (`local_shadows::casts`). Listed with the other types in renderer/materials.rs.
pub(crate) const MATERIAL_TYPE_FLAT_ZONE: f32 = 28.0;

/// Material type 29, a zone view surface in its materials look (goal 2, 2026-12-18): lit and
/// shadowed like any surface, its base colour, metallic and roughness the look's, its `params2` the
/// look's pattern packed (`humanity_ship::ship_looks::Look::shader_params2`), drawn by
/// `ship_look` in 90-fragment-main.wgsl from the vertex's metres on its surface. Listed with the
/// other types in renderer/materials.rs.
pub(crate) const MATERIAL_TYPE_SHIP_LOOK: f32 = humanity_ship::ship_looks::MATERIAL_TYPE;

/// How often the ship's files are checked for a change while reuse is on.
const RECHECK: Duration = Duration::from_secs(1);
/// How far past the drawn ship "aboard" reaches, metres: the hand-built ship's own margin
/// (`ShipStructure::aboard_bounds`).
const ABOARD_PAD_M: f64 = 50.0;

/// Where "aboard" ends this frame, on the eye's plate laid flat: the drawn ships' box, or the home's own places'
/// until they are drawn. A ship asked for alone need not reach round the home, so then it is both.
pub(crate) fn aboard_bounds(state: &EngineState) -> Option<humanity_ship::ship_space::Aabb> {
    let loaded = state.zone_view.loaded.as_ref();
    let Some(world) = loaded.and_then(|l| l.result.as_ref().ok()) else { return state.aboard_bounds };
    let home = state.home_frame();
    let drawn = ships_box(&world.ships, &Stands::of(&home, world, home.turns.eye).flat);
    match state.aboard_bounds.filter(|_| loaded.is_some_and(|l| l.ship != LINEUP)) {
        Some((lo, hi)) => Some((lo.min(drawn.0), hi.max(drawn.1))),
        None => Some(drawn),
    }
}

/// Where the plan of one part of the drawn ships is this frame: of a ring, or of all that does not turn.
#[derive(Clone, Copy)]
struct Stands {
    /// On the eye's plate laid flat, where the home's lists are drawn.
    flat: Pose,
    /// In render space.
    render: Pose,
}

impl Stands {
    fn of(home: &HomeFrame, world: &World, part: Option<usize>) -> Self {
        let flat = home.first().after(&world.at).after(&home.turns.pose(part));
        Stands { flat, render: Pose { turn: home.rot.as_dquat(), off: home.off.as_dvec3() }.after(&flat) }
    }
}

/// A box round every ship, each a cylinder about its axis with room to spare, where `at` puts them. (Its sides are
/// level with the plate's, however that is turned.)
fn ships_box(ships: &[Stood], at: &Pose) -> humanity_ship::ship_space::Aabb {
    let each = ships.iter().map(|s| {
        let (middle, r) = (at.point(s.middle), s.radius_m + ABOARD_PAD_M);
        let half = DVec3::new(s.half_m + ABOARD_PAD_M, r, r);
        ((middle - half).as_vec3(), (middle + half).as_vec3())
    });
    each.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap_or((Vec3::ZERO, Vec3::ZERO))
}

/// From the plan of a part of the world ship (one of its rings, or None for what stands still) to render space this frame; None
/// while there is no ship.
pub(crate) fn plan_to_render(state: &EngineState, part: Option<usize>) -> Option<Pose> {
    let world = state.zone_view.loaded.as_ref()?.result.as_ref().ok()?;
    Some(Stands::of(&state.home_frame(), world, part).render)
}

/// The middle of the world ship's axis in render space, how long or how wide its whole hull is, whichever is more, and how far its
/// petals and leaves stand out from that middle, metres: what the Maps page stands back from, and by (engine/map_feed.rs). None while
/// there is no ship.
pub(crate) fn world_hull(state: &EngineState) -> Option<(DVec3, f64, f64)> {
    let world = state.zone_view.loaded.as_ref()?.result.as_ref().ok()?;
    let ship = world.ships.first()?;
    let out_m = crate::engine::big_leaves::stands_out_m(state, ship.middle.x).unwrap_or(0.0);
    Some((Stands::of(&state.home_frame(), world, None).render.point(ship.middle), ship.half_m.max(ship.radius_m) * 2.0, out_m))
}

/// The scene pass's far plane is the Render distance setting (frame_tail.rs; 500 m unless changed,
/// 2,000 m at most), which suits the rooms of a home and would cut the generated ships off a few
/// hundred metres out: the far side of Drum 1 and every larger ship came out missing (2026-12-18).
/// The world ship is always drawn (goal 3, 2026-12-18), so the far plane always reaches past the
/// farthest corner of the drawn ships, never nearer than the setting. Only the projection reads
/// the far plane, and the depth is reverse-Z floating point, so tens of kilometres cost the
/// near scene no precision.
fn reach_far_plane(state: &mut EngineState, (lo, hi): humanity_ship::ship_space::Aabb, cam: DVec3) {
    let corner = |pick: [bool; 3]| {
        let c = |i: usize| if pick[i] { hi[i] as f64 } else { lo[i] as f64 };
        DVec3::new(c(0), c(1), c(2))
    };
    let mut reach = 0.0f64;
    for k in 0..8 {
        reach = reach.max((corner([k & 1 != 0, k & 2 != 0, k & 4 != 0]) - cam).length());
    }
    let setting = state.gui_state.prefs.settings.render_distance;
    state.camera.far = setting.max((reach * 1.01 + 100.0) as f32);
}

/// The ring's own light this frame, which every screenshot's done file carries (`ring_light`): the ship's
/// hour, the light in lux, how far up the street lamps are and which side of the glass the eye is on. A rig's
/// `ring_clock` holds inside and outside to one clock by it (scripts/lib/ring-clock-check.js, BUG-782).
pub(crate) fn ring_json(state: &EngineState) -> serde_json::Value {
    state.zone_view.ring_now.map_or(serde_json::Value::Null, |(inside, hour, light)| {
        serde_json::json!({ "inside": inside, "hour": hour, "lux": light.lux, "street_lamps": state.zone_view.lamps_lit })
    })
}

/// What the zone view did last frame, for the dev IPC's status (`zone_view`).
pub(crate) fn probe_json(state: &EngineState) -> serde_json::Value {
    let r = &state.zone_view.report;
    let rings_turned_deg = [0, 1].map(|n| state.ring_turns.turn(Some(n)).to_degrees());
    serde_json::json!({
        "view": state.gui_state.world.zone_view.id(),
        "look": r.look,
        "ship": r.ship,
        "drawn": r.drawn,
        "built": r.built,
        "kept": r.kept,
        "roots": r.roots,
        "vram_bytes": r.vram_bytes,
        "error": r.error,
        // The far homes seen from above on the ring's floor (rung 3b): how many pictures, their
        // memory, how long the worker took to draw them, and why it could not.
        "far_homes": far_plots::probe_json(&state.zone_view.far.report),
        "standing_homes": crate::engine::plot_copies::probe_json(&state.zone_view.far.copies),
        "ships": r.ships.iter().map(|(id, axis, radius)| serde_json::json!({ "order": id, "axis_middle": [axis.x, axis.y, axis.z], "radius_m": radius })).collect::<Vec<_>>(),
        // The sunline this frame (rung 3a): null outside the world ship's rings, where the Sun lights;
        // "error" says why data/ship/sunline.ron did not read.
        "sunline": state.zone_view.sunline_now.map(|l| serde_json::json!({ "lux": l.lux, "colour": l.colour })),
        // Where the ship stands ("by_a_star", "between_the_stars"), and whether that takes the Sun, the planets
        // and the moons out of this view (`at_a_stop`).
        "stands": state.zone_view.stands.id(),
        // How far round each ring is, degrees, and which one the eye turns with (null: none).
        "rings_turned_deg": rings_turned_deg,
        "eye_turns_with_ring": state.ring_turns.eye,
        "big_leaves": crate::engine::big_leaves::json(state),
        "at_a_stop": at_a_stop(state),
        "sunline_error": state.zone_view.loaded.as_ref().and_then(|l| l.result.as_ref().ok()).and_then(|w| w.sunline.as_ref().err()),
    })
}

/// The zone view's memory between frames (`State::zone_view`).
#[derive(Default)]
pub struct ZoneViewState {
    // reuse: site: the world's ship, its plan and its shell, tagged with the stamp of every file they
    // come from (checked once a second), the walls that go through its deck, and the switch's cut; with the switch off they are made
    // again once a second, the rule's schedule form (a plan and shell take milliseconds, not a frame).
    loaded: Option<Loaded>,
    checked: Option<Instant>,
    // reuse: site: the built patches of that shell (`PatchCache::built`). With the switch off the
    // drawn patches built longest ago are built again first, a frame's build time at a time (the
    // planet's `reuse_off_rebuilds`), so none is older than its turn. Its split set is not a reuse:
    // it is DEFINED against last frame's (the tree's hysteresis).
    cache: PatchCache<Built>,
    free_meshes: Vec<usize>,
    /// One material a zone kind (zone colours) and one a material id (materials), made when first
    /// asked for and set again when the files are read again.
    materials: HashMap<String, usize>,
    /// (`far_plots` reads these: a ring floor's id ends in its ring's number).
    pub(crate) look_materials: HashMap<String, usize>,
    /// The homes too far away to be drawn, seen from above on the ring's floor (rung 3b).
    pub(crate) far: crate::engine::far_plots::FarPlots,
    /// What the last frame did, for the frame-cost overlay and the rigs' reports.
    pub report: ZoneReport,
    /// The sunline's light this frame while the camera is inside a ring (set by
    /// engine/frame_sky_light.rs from `ring_light`), for the probe report; None under the Sun.
    pub(crate) sunline_now: Option<humanity_ship::sunline::Light>,
    /// What lit the ring this frame, for the eye inside or outside it (`ring_json`): whether it is inside, the
    /// hour and the light.
    pub(crate) ring_now: Option<(bool, f32, humanity_ship::sunline::Light)>,
    /// Where the ship stands (`take_stands`): what this frame's sky and the bars' lamps are drawn for.
    pub(crate) stands: ShipStands,
    /// Earth's clouds are worked out behind the deck too, as before 2026-12-23 (the `behind_deck`
    /// showcase: the red twin of `ring_hides`).
    pub(crate) behind_deck: bool,
    /// The rigs' own roof by day (the `ship_roof` showcase), None for the player's.
    pub(crate) roof_pin: Option<String>,
    /// The rigs' own ship detail (the `ship_detail` showcase), None for the player's.
    pub(crate) detail_pin: Option<f64>,
    /// How far up the streets' lamps are, 0 to 1 (set beside `sunline_now`).
    pub(crate) lamps_lit: f32,
    /// The hull and its bars as if seen from this many times nearer (the `hull_detail` showcase).
    pub(crate) hull_pin: Option<f64>,
}

/// What the last frame of the zone view did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ZoneReport {
    pub ship: String,
    /// The look drawn: "zones" or "materials" (`ZoneLook::id`).
    pub look: &'static str,
    pub drawn: usize,
    pub built: usize,
    /// Patches built and kept (drawn or waiting to be).
    pub kept: usize,
    pub roots: usize,
    pub vram_bytes: u64,
    pub error: Option<String>,
    /// Where each ship stands: its order, the middle of its axis in the ship frame, and its
    /// widest radius (hull and shield), metres.
    pub ships: Vec<(String, DVec3, f64)>,
}

/// What `Loaded::ship` says when no one ship is asked for: every order, side by side.
const LINEUP: &str = "(lineup)";

/// How far over a drum's deck nothing hangs, metres: its hub is hundreds of metres up, and what stands
/// on the deck is under this.
const DRUM_CLEAR_M: f64 = 60.0;

struct Loaded {
    stamp: u64,
    /// The ship's walls tall enough to go through its deck, which opens inside the shafts they close
    /// off (ship_gen/shafts.rs).
    walls: Vec<TallWall>,
    ship: String,
    cut: ZoneView,
    look: ZoneLook,
    result: Result<World, String>,
}

/// A drawn ship: its order, the middle of its axis (the world ship's plan's metres), half its length, and its
/// widest radius (hull and shield).
struct Stood {
    order: String,
    middle: DVec3,
    half_m: f64,
    radius_m: f64,
}

struct World {
    /// Every drawn ship's surfaces, in the world ship's plan's metres.
    shell: Shell,
    /// That plan on p1's plate, in ship metres.
    at: Pose,
    drums: Drums,
    kinds: ZoneKinds,
    looks: ShipLooks,
    /// Each of `shell.surfaces`' material id (drums.ron's `materials` by its part's role and its
    /// face: `Drums::face_material`).
    surface_material: Vec<String>,
    /// The ring of the world ship each of them turns with; None for what stands still.
    surface_ring: Vec<Option<usize>>,
    /// The world ship's rings, none turned.
    turns: RingTurns,
    ships: Vec<Stood>,
    /// The world ship's rings, where its sunline lights (`ring_light`).
    rings: Vec<RingSpace>,
    /// The bars on each see-through material's panes (the roof's ribs, the front wall's bars), painted
    /// on the glass where they are too far off to be drawn (`humanity_ship::roof_lines`).
    bars: HashMap<String, RoundBars>,
    /// The world ship's deep arches round a ring: their size, how many, and the first one's turn
    /// from straight down. None where none stand round it.
    arches: Option<(BoxBars, u64, f64)>,
    /// The disc at its stern: from where it faces them to its other side, along the ship's axis, and how far out it reaches.
    disc: Option<(f64, f64, f64)>,
    /// Where along the avenues the planted strips are paved (`Streets::openings_m`, data/ways/kinds.ron).
    open_strips: Vec<(f32, f32)>,
    /// data/ship/sunline.ron, or why it did not read (the light is then the Sun's, as before the
    /// sunline, and the log says why once a read).
    sunline: Result<Sunline, String>,
    /// data/ship/street_lamps.ron, or why it did not read (the streets are then dark, and the log says why
    /// once a read).
    lamps: Result<StreetLamps, String>,
    /// data/ship/street_things.ron, or why it did not read (nothing then stands along the streets, and the log says why once a read).
    things: Result<StreetThings, String>,
    /// The fence round the herds' grass and where it stands on each ring, or why data/ship/pasture_fence.ron did not
    /// read (the grass is then open, and the log says why once a read).
    fence: Result<Arc<Fences>, String>,
    /// The house numbers by the gates, or why data/ship/house_sign.ron did not read (no sign then stands, and the log says why
    /// once a read).
    signs: Result<Arc<Signs>, String>,
    /// What stands in the halls under the homes (data/ways/halls.ron), or why it did not read (they are then bare, and the
    /// log says why once a read).
    halls: Result<Arc<humanity_ship::ways::halls::Halls>, String>,
    /// The carts that go round there and the shapes of what moves (data/ways/carts.ron, things.ron), or why they did not read.
    moving: Result<Arc<humanity_ship::ways::carts::Moving>, String>,
    /// The strips of lamps under the roof's bars, as they look while the ship stands between the stars
    /// (data/ship/lamps.ron), or why the file did not read (the bars are then dark there).
    strip: Result<Strip, String>,
}

/// A ring of the world ship in its plan's metres: from `x0` to `x1` along the axis, its hull `hull_radius_m` from it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RingSpace {
    pub x0: f64,
    pub x1: f64,
    pub hull_radius_m: f64,
    /// The deck's radius from the axis, and the lowest of the roof over it.
    pub floor_radius_m: f64,
    pub roof_m: f64,
    /// Which way it turns (the sign of `RingPlan::spin_rad_s`): 1.0 with the lowest of its floor going to +z, the way `round` grows;
    /// -1.0 the other way.
    pub spin: f64,
    /// How much of the far side's light reaches the deck, along the ring (the light in the shade).
    pub far_side: FarShare,
    /// Its homes' grid, which its streets' lamps stand by, and the flat plates of its floor.
    pub grid: RingGrid,
    pub floor: Option<Floor>,
    /// Where the doors of its places are on its streets (engine/street_ways.rs).
    pub doors: crate::engine::way_lines::Places,
}

impl RingSpace {
    /// Whether `p` (the plan's metres) is inside the ring: between its ends and inside its hull, the
    /// floor's homes and the underside under them both, which the sunline (or, under the deck, the
    /// rooms' own lamps) lights and the Sun never reaches.
    pub fn holds(&self, p: DVec3) -> bool {
        p.x >= self.x0 && p.x <= self.x1 && p.y.hypot(p.z) < self.hull_radius_m
    }

    /// Whether `p` (the plan's metres) is in front of an end of the ring, not beside its hull.
    pub fn faces(&self, p: DVec3) -> bool {
        p.y.hypot(p.z) < self.hull_radius_m
    }

    /// How far `p` (the plan's metres) is from the ring's hull or its nearer end, 0 inside.
    pub fn off_m(&self, p: DVec3) -> f64 {
        let past_an_end = (self.x0 - p.x).max(p.x - self.x1).max(0.0);
        let past_the_hull = (p.y.hypot(p.z) - self.hull_radius_m).max(0.0);
        past_an_end.hypot(past_the_hull)
    }

    /// Whether the ring stands between `eye`, over its deck, and everything within `half` radians of the
    /// way `to` (the plan's metres): each way there meets the hull before it is past an end. So the deck is
    /// in the way too, and down a lift's shaft, which the deck is open for, the hull is, which is closed.
    /// The middle and the rim are looked at, the rim a twentieth wider for what lies between two looks
    /// and `LEAD` wider again: what comes into sight is worked out some seconds before you see it.
    pub fn hides(&self, eye: DVec3, to: DVec3, half: f64) -> bool {
        const LOOKS: usize = 32;
        // Radians: about 3 degrees.
        const LEAD: f64 = 0.05;
        let (y, z) = (eye.y, eye.z);
        let from_axis = y * y + z * z;
        let short = self.hull_radius_m.powi(2) - from_axis;
        if from_axis >= self.floor_radius_m.powi(2) || half > 1.2 || !(self.x0..=self.x1).contains(&eye.x) {
            return false;
        }
        let meets = |d: DVec3| {
            let (across, toward) = (d.y * d.y + d.z * d.z, d.y * y + d.z * z);
            let far = (toward * toward + across * short).sqrt() - toward;
            across > 1e-12 && (self.x0..=self.x1).contains(&(eye.x + d.x * far / across))
        };
        let to = to.normalize_or_zero();
        let side = to.any_orthonormal_vector();
        let (sin, cos) = (half * 1.05 + LEAD).sin_cos();
        meets(to)
            && (0..LOOKS).all(|n| {
                let (s, c) = (n as f64 * std::f64::consts::TAU / LOOKS as f64).sin_cos();
                meets(to * cos + (side * c + to.cross(side) * s) * sin)
            })
    }

    /// How it turns when things weigh `pull` m/s2 on its floor: the axis, as long as the turn is quick, radians a second.
    pub fn turn(&self, pull: f64) -> DVec3 {
        DVec3::NEG_X * (self.spin * (pull / self.floor_radius_m).sqrt())
    }

    /// The ring's up at `p`: from `p` straight toward the axis (zero on the axis itself).
    pub fn up_at(&self, p: DVec3) -> DVec3 {
        DVec3::new(0.0, -p.y, -p.z).normalize_or_zero()
    }
}

/// A ring this near has its own light when you look into it from outside, metres: from here it is two pixels wide, and
/// the camera's numbers in the shader, which are 32-bit, are still true to a quarter of a metre.
const SEEN_FROM_M: f64 = 3_000_000.0;

/// From this far in front of a ring's glass the shadow views look along the ring's light and no longer along the Sun's, so its
/// first homes have their shadows before you are in it, metres.
const VIEWED_AHEAD_M: f64 = 120.0;

/// What stands out past a ring's ends is still its own when you see it from inside: its front wall bows
/// out 4.5 m (gen_rules.ron). From outside, that wall's outer face is the Sun's.
const PAST_THE_END_M: f64 = 10.0;

/// From where to where along the ship's axis its own light is, seen from inside (`inside`) or not: every ring in line
/// with `nth`, the gaps between them, and the face of the disc at the stern, which has no light but theirs.
fn lit_from_to(rings: &[RingSpace], nth: usize, disc_x: Option<f64>, inside: bool) -> (f64, f64) {
    let r = &rings[nth];
    let in_line = rings.iter().filter(|o| (o.floor_radius_m - r.floor_radius_m).abs() < 1.0);
    let (x0, x1) = in_line.fold((r.x0, r.x1), |(a, b), o| (a.min(o.x0), b.max(o.x1)));
    let past = if inside { PAST_THE_END_M } else { 0.0 };
    (x0 - past, disc_x.map_or(x1 + past, |d| d + 0.5))
}

/// The ship's own light this frame, while the camera is inside a ring of the world ship, or near enough
/// to look into one: the
/// sunline at this hour, its direction at the camera (the ring's up there, for the shadows and
/// everything that takes one direction), and the ring's axis in the render frame, for the shader
/// to point the light at each fragment's own up (80-fragment-shared.wgsl `key_light_dir`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RingLight {
    /// Whether the camera is in the ring. From outside, the Sun stays the camera's own light, and what is in the
    /// ring still has the ring's, sunline and shade both (`place`).
    pub inside: bool,
    /// Where the ship's own light is.
    pub place: RingPlace,
    pub light: humanity_ship::sunline::Light,
    /// What of it comes straight down from the axis: its colour, the brightest channel 1, and its strength. The rest is the
    /// panes', in `shade`.
    pub down: ([f32; 3], f32),
    /// The ship's own hour it was read at, on a 24-hour dial.
    pub hour: f32,
    /// Toward the axis from the camera, the render frame.
    pub up_at_camera: Vec3,
    /// The light in the shade on the deck at this hour (renderer/ring_shade.rs).
    pub shade: RingShade,
    /// Where the ground's light is worked out for (`far_plots::ground_squares`): the ring, how far
    /// round its floor from the lowest point and how far along from its fore end the eye is, metres.
    pub at: (usize, f64, f64),
    /// The camera uniform's `street_lamps` rows, and how far up the lamps are at this hour, 0 to 1.
    pub lamps: [[f32; 4]; 8],
    pub lamps_lit: f32,
}

/// The camera uniform's rows for the streets' lamps, `lit` of the way up: their light and its reach,
/// `down` (straight down at the camera) and their height, and the `lines` they stand in, with what the `ground` under
/// them sends back of their light and how large a lamp's light looks in what mirrors it.
fn lamp_rows(l: &StreetLamps, lit: f32, down: Vec3, ground: [f32; 3], lines: [[f32; 4]; humanity_ship::street_lamps::ROWS]) -> [[f32; 4]; 8] {
    let c = l.light.colour;
    let k = crate::renderer::light::units(l.light.candela(), [c.0, c.1, c.2]) * lit;
    let mut out = [[0.0; 4]; 8];
    out[0] = [c.0 * k, c.1 * k, c.2 * k, l.light.reach_m];
    out[1] = down.extend(l.post.height_m).to_array();
    out[2..].copy_from_slice(&lines);
    out[6][3] = crate::renderer::street_light::packed(ground);
    out[7][2] = l.post.light_half_m();
    out
}

/// Which of `rings` the light at `p` (the plan's metres) is of, and whether `p` is in it: the one that
/// holds it, or the nearest within `SEEN_FROM_M`.
fn ring_seen_from(rings: &[RingSpace], p: DVec3) -> Option<(usize, bool)> {
    if let Some(n) = rings.iter().position(|r| r.holds(p)) {
        return Some((n, true));
    }
    let off = rings.iter().map(|r| r.off_m(p)).enumerate().min_by(|a, b| a.1.total_cmp(&b.1))?;
    (off.1 <= SEEN_FROM_M).then_some((off.0, false))
}

/// How far the homes on the far plots stand, times data/ship/drums.ron's distances (Settings > Graphics'
/// ship detail, or a rig's `ship_detail` showcase); 0 leaves their flat pictures alone.
pub(crate) fn detail(state: &EngineState) -> f64 {
    state.zone_view.detail_pin.unwrap_or(f64::from(state.gui_state.prefs.settings.ship_detail))
}

/// Whether the ring the camera is in stands between it and a ball of `radius_m` at `middle` (render
/// space), so that nothing of the ball can show: its deck and hull are in the way, whole and in their own
/// look, and were drawn last frame.
pub(crate) fn ring_hides(state: &EngineState, middle: DVec3, radius_m: f64) -> bool {
    let zv = &state.zone_view;
    let Some(l) = zv.loaded.as_ref().filter(|l| matches!(l.cut, ZoneView::Ship | ZoneView::Whole) && l.look == ZoneLook::Materials) else { return false };
    let Ok(world) = &l.result else { return false };
    if zv.report.drawn == 0 || zv.behind_deck {
        return false;
    }
    // Any part's numbers do: a ring hides the same however far round it is.
    let home = state.home_frame();
    let to_plan = Stands::of(&home, world, home.turns.eye).render.back();
    let camera = state.camera.effective_position().as_dvec3();
    let (eye, to) = (to_plan.point(camera), to_plan.turn * (middle - camera));
    let half = (radius_m / to.length().max(1.0)).min(1.0).asin();
    world.rings.iter().any(|r| r.hides(eye, to, half))
}

/// How the ring turns (`RingSpace::turn`, in render space) that holds `at`; None outside every ring. What is thrown
/// in one falls along a curve (renderer/moving_water/flight.rs).
pub(crate) fn turning(state: &EngineState, at: Vec3, pull: f32) -> Option<Vec3> {
    let world = state.zone_view.loaded.as_ref()?.result.as_ref().ok()?;
    let home = state.home_frame();
    // Each ring in its own numbers, for each turns by itself.
    let holds = |(n, ring): (usize, &RingSpace)| {
        let stands = Stands::of(&home, world, Some(n)).render;
        ring.holds(stands.back().point(at.as_dvec3())).then(|| (stands.turn * ring.turn(f64::from(pull))).as_vec3())
    };
    world.rings.iter().enumerate().find_map(holds)
}

/// The sunline's light at the ship's own hour (`time::ship_hour`, never the clock of whoever looks: BUG-782)
/// in the world ship's ring the camera is inside, or in
/// the nearest one when it is outside them all; None far from them, and while the zone view has no ship or no sunline, when the Sun
/// lights everything as before.
pub(crate) fn ring_light(state: &EngineState) -> Option<RingLight> {
    let hour = humanity_systems::time::ship_hour(&state.data_store);
    let world = state.zone_view.loaded.as_ref()?.result.as_ref().ok()?;
    let sunline = world.sunline.as_ref().ok()?;
    let home = state.home_frame();
    let camera = state.camera.seen_from().as_dvec3();
    let (nth, inside) = ring_seen_from(&world.rings, Stands::of(&home, world, home.turns.eye).render.back().point(camera))?;
    // From here on in that ring's own numbers.
    let stands = Stands::of(&home, world, Some(nth)).render;
    let to_plan = stands.back();
    let cam = to_plan.point(camera);
    let ring = &world.rings[nth];
    // On the axis itself any way is up.
    let up = Some(ring.up_at(cam)).filter(|u| *u != DVec3::ZERO).unwrap_or(DVec3::Y);
    let (from, to) = lit_from_to(&world.rings, nth, world.disc.map(|d| d.0), inside);
    let ends_m = [(from - cam.x) as f32, (to - cam.x) as f32];
    let point = stands.point(DVec3::new(cam.x, 0.0, 0.0));
    let along = stands.turn * DVec3::X;
    let up_r = (stands.turn * up).as_vec3();
    let roof = state.zone_view.roof_pin.as_deref().unwrap_or(&state.gui_state.prefs.settings.ship_roof);
    let light = sunline.light_under(roof, hour);
    let in_units = |lux: [f32; 3]| lux.map(|v| v / crate::renderer::light::LUX_PER_UNIT);
    let (down, sky) = light.parts();
    let (down, sky) = (in_units(down), in_units(sky));
    let ground = crate::engine::far_plots::ground(&state.zone_view.far, nth, &world.looks);
    let (far_side, from_below) = lit_by(std::array::from_fn(|c| down[c] + sky[c]), ground, ring.far_side.at(cam.x - ring.x0));
    // As bright as a whole sky that gives the floor so much.
    let panes = sky.map(|v| v * std::f32::consts::FRAC_1_PI);
    let strongest = down[0].max(down[1]).max(down[2]);
    let shade = RingShade {
        from_above: std::array::from_fn(|c| far_side[c] + panes[c]),
        from_below,
        panes,
        key: strongest,
        floor_radius_m: ring.floor_radius_m as f32,
        ends_m,
        along: sunline.along,
        strip_half_m: sunline.strip_half_m,
        eye_m: (ring.floor_radius_m - cam.y.hypot(cam.z)) as f32,
        roof_m: ring.roof_m as f32,
        // The halls are under the first ring's homes.
        hall: if nth == 0 { crate::engine::ways_look::even_light(state, ring.floor_radius_m) } else { [0.0; 4] },
    };
    // The eye itself, which in third person stands off from the camera's own place.
    let eye = to_plan.point(state.camera.effective_position().as_dvec3());
    let round_of = |p: DVec3| ring.floor_radius_m * p.z.atan2(-p.y);
    let round = round_of(eye);
    // The lamps' rows are measured from the axis' point nearest the camera and from straight down there.
    let lamps_lit = sunline.lamps_at(hour);
    let lamps = world.lamps.as_ref().ok().filter(|_| lamps_lit > 0.0).map_or([[0.0; 4]; 8], |l| {
        lamp_rows(l, lamps_lit, -up_r, ground, l.rows(&ring.grid, cam.x - ring.x0, round_of(cam)))
    });
    Some(RingLight {
        lamps,
        lamps_lit,
        inside,
        hour,
        light,
        down: (down.map(|c| c / strongest.max(1.0e-20)), strongest),
        shade,
        at: (nth, round, eye.x - ring.x0),
        up_at_camera: up_r,
        place: RingPlace {
            axis: point.as_vec3(),
            along: along.as_vec3(),
            floor_radius_m: ring.floor_radius_m as f32,
            hull_radius_m: ring.hull_radius_m as f32,
            ends_m,
            inside,
            viewed: inside || ring.off_m(cam) < VIEWED_AHEAD_M && ring.faces(cam),
        },
    })
}

/// Where the eye is among the world ship's rings, for the stones in their sidewalks (engine/path_stones.rs): the one
/// it is in and those it sees from outside. None far from the ship, as the rings' own light is.
pub(crate) fn sidewalks_here(state: &EngineState) -> Option<crate::engine::path_stones::Here<'_>> {
    let world = state.zone_view.loaded.as_ref()?.result.as_ref().ok()?;
    let day = world.sunline.as_ref().ok()?;
    let home = state.home_frame();
    let stands = Stands::of(&home, world, home.turns.eye).render;
    let render_eye = state.camera.effective_position();
    let eye = stands.back().point(render_eye.as_dvec3());
    ring_seen_from(&world.rings, eye)?;
    let out_m = eye.y.hypot(eye.z);
    // On the axis itself any way is down.
    let down = if out_m > 1.0e-3 { DVec3::new(0.0, eye.y, eye.z) / out_m } else { DVec3::NEG_Y };
    let rings = world.rings.iter().enumerate().filter(|(_, r)| r.floor.is_some() && r.grid.blocks > 0);
    // How far round each ring the eye is, in that ring's own numbers, for each turns by itself.
    let round = |n: usize| {
        let there = Stands::of(&home, world, Some(n)).render.back().point(render_eye.as_dvec3());
        there.z.atan2(-there.y)
    };
    Some(crate::engine::path_stones::Here {
        eye: render_eye,
        along: (stands.turn * DVec3::X).as_vec3(),
        down: (stands.turn * down).as_vec3(),
        out_m,
        rings: rings.map(|(n, r)| crate::engine::path_stones::RingHere { from_m: r.x0 - eye.x, round_m: r.grid.radius_m * round(n), grid: &r.grid, doors: &r.doors }).collect(),
        lux: day.light_at(humanity_systems::time::ship_hour(&state.data_store)).lux,
        layers: &[],
        open: &world.open_strips,
        // The computer's own clock: the game's can run a thousand times as fast.
        now_s: (!state.gui_state.prefs.settings.reduce_motion).then(|| state.start_time.elapsed().as_secs_f64()),
    })
}

/// Pixels a radian of the view, down the screen: how large a metre looks from a metre away. More than the
/// screen's own where a rig asks for the hull further off (`hull_detail`).
pub(crate) fn px_per_rad(state: &EngineState) -> f64 {
    let viewport_h = state.gpu.as_ref().map_or(1, |g| g.renderer.viewport_size().1);
    viewport_h.max(1) as f64 / (state.camera.fov_degrees.max(1.0) as f64).to_radians() * state.zone_view.hull_pin.unwrap_or(1.0)
}

/// The camera uniform's `ship_lines` rows (00-bindings-vertex.wgsl says what each holds): where the world
/// ship's axis runs and what its far bars are, inside a ring or not. All zero with no ship to draw.
pub(crate) fn ship_lines(state: &EngineState) -> [[f32; 4]; 5] {
    let none = [[0.0; 4]; 5];
    let Some(world) = state.zone_view.loaded.as_ref().and_then(|l| l.result.as_ref().ok()) else { return none };
    let Some(ring) = world.rings.first() else { return none };
    if ring.floor_radius_m <= 0.0 {
        return none;
    }
    let home = state.home_frame();
    let stands = Stands::of(&home, world, Some(0)).render;
    let cam = stands.back().point(state.camera.seen_from().as_dvec3());
    // The second ring's arches stand as far round from the first's as it has turned past it.
    let second = world.rings.get(1).map_or([0.0; 4], |next| {
        let past = (home.turns.seen(Some(1)) - home.turns.seen(Some(0))).rem_euclid(std::f64::consts::TAU);
        [((ring.x1 + next.x0) / 2.0 - cam.x) as f32, past as f32, 0.0, 0.0]
    });
    let axis = stands.point(DVec3::new(cam.x, 0.0, 0.0)).as_vec3();
    let (along, down) = ((stands.turn * DVec3::X).as_vec3(), (stands.turn * DVec3::NEG_Y).as_vec3());
    let ppr = px_per_rad(state);
    // Metres of distance for each metre of a bar's width, to where the bar itself is gone.
    let reach = |role: &str| world.drums.members.iter().find(|m| m.role == role).map_or(0.0, |m| (ppr / m.from_px) as f32);
    let (arch, count, first) = world.arches.map_or(([0.0; 3], 0.0, 0.0), |(a, n, first)| ([a.width_m as f32, a.depth_m as f32, a.gap_m as f32], n as f32, first as f32));
    [
        [axis.x, axis.y, axis.z, reach("roof_ribs")],
        [along.x, along.y, along.z, count],
        [down.x, down.y, down.z, first],
        [arch[0], arch[1], arch[2], reach("roof_arches")],
        second,
    ]
}

/// What is built for one patch (`PatchCache` keeps when it was built and last used).
struct Built {
    /// None for a patch with nothing to draw (wholly inside an opening).
    mesh: Option<usize>,
    material: usize,
    /// See-through (a glass look): drawn in the transparent list.
    transparent: bool,
    anchor: DVec3,
    bytes: u64,
}

/// A stamp of every file the zone view reads: names, sizes and modification times.
fn files_stamp(data_dir: &std::path::Path) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let mut note = |p: &std::path::Path| {
        p.hash(&mut h);
        if let Ok(m) = std::fs::metadata(p) {
            m.len().hash(&mut h);
            if let Ok(t) = m.modified() {
                t.hash(&mut h);
            }
        }
    };
    for rel in [ship_gen::RULES_FILE, ship_gen::ZONE_KINDS_FILE, ship_gen::SPACE_PROGRAM_FILE, humanity_ship::drums::DRUMS_FILE, humanity_ship::ship_looks::LOOKS_FILE, humanity_ship::ring_plots::SHARED_PLACES_FILE, humanity_ship::home_cells::HOMES_FILE, humanity_ship::sunline::SUNLINE_FILE, humanity_ship::street_lamps::STREET_LAMPS_FILE, STREET_THINGS_FILE, humanity_ship::ways::KINDS_FILE, humanity_ship::ways::RING_FILE, humanity_ship::ways::MEETS_FILE, humanity_ship::ways::halls::HALLS_FILE, humanity_ship::ways::carts::CARTS_FILE, humanity_ship::ways::carts::SOUNDS_FILE, humanity_ship::ways::cargo::CARGO_FILE, humanity_ship::ways::halls::signs::SIGNS_FILE, humanity_ship::ways::things::THINGS_FILE, humanity_ship::ways::sets::SETS_FILE, humanity_ship::ways::goods::GOODS_FILE, humanity_ship::ways::loads::LOADS_FILE, humanity_ship::ship_lamps::SHIP_LAMPS_FILE, ship_gen::SECTIONS_FILE, humanity_ship::pasture_fence::PASTURE_FENCE_FILE, HOUSE_SIGN_FILE] {
        note(&data_dir.join(rel));
    }
    if let Ok(entries) = std::fs::read_dir(data_dir.join(ship_gen::ORDERS_DIR)) {
        let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for p in paths {
            note(&p);
        }
    }
    h.finish()
}

/// Read the ship files and make the shell: the world ship (or `want_ship`) standing where the home
/// stands on it (its first plot's corner at zero), and with the view past `Ship`, every order side by side,
/// smallest first (drums.ron's `lineup`: the operator's first goal, 2026-12-18, every size at full
/// scale to fly round as a ghost, F9).
fn load(data_dir: &std::path::Path, want_ship: Option<&str>, cut: ZoneView, look: ZoneLook, walls: &[TallWall]) -> Result<World, String> {
    let drums = Drums::load(data_dir)?;
    let data = GenData::load(data_dir)?;
    let looks = ShipLooks::load(data_dir)?;
    let hull_of = |order_id: &str| data.orders.iter().find(|(id, _)| id == order_id).map(|(_, o)| o.hull_material.clone()).unwrap_or_default();
    let standing = want_ship.unwrap_or(drums.world_ship.as_str());
    let order = &data.orders.iter().find(|(id, _)| id == standing).ok_or_else(|| format!("no order {standing} in data/ship/orders/"))?.1;
    let plan = ship_gen::generate(standing, order, &data.rules, &data.bow);
    // Where the home's plot puts the ship. A ship asked for alone whose first ring is too small for
    // the shared places has no plots: it stands with its lowest floor line at zero instead.
    let shared = humanity_ship::ring_plots::SharedPlaces::load(data_dir)?;
    let floor = match humanity_ship::ring_plots::floor_of(&plan, &data.rules, &shared, &humanity_ship::home_cells::Homes::load(data_dir)?) {
        Ok(floor) => Some(floor),
        Err(_) if want_ship.is_some() => None,
        Err(e) => return Err(e),
    };
    let middle = Drums::ring_at_origin(&plan);
    let at = floor.map_or(Pose { off: middle, ..Pose::NONE }, |f| f.pose(HOME).back());
    // The world ship's rings, where its sunline lights (only the ship standing where the home does:
    // the lineup's ships beside it are seen from outside, in the Sun's light).
    // A drum's glass is its end caps', far from the deck, so nothing hides its far side; its deck
    // stands open to the axis.
    let vaults = plan.shape.vaults();
    let glass = vaults.map(|_| RoofGlass::of(looks.of(&drums.face_material("roof", 0.0, "", Face::Inner).0)));
    let rings = plan
        .rings
        .iter()
        .map(|r| {
            let floor = Ring { radius_m: r.radius_m, length_m: r.x1 - r.x0, roof_m: vaults.map_or(0.0, |v| v.spring_m + v.rise_m / 2.0) };
            RingSpace {
                x0: r.x0,
                x1: r.x1,
                hull_radius_m: r.hull_radius_m,
                floor_radius_m: r.radius_m,
                roof_m: vaults.map_or(DRUM_CLEAR_M, |v| v.spring_m),
                spin: r.spin_rad_s.signum(),
                far_side: FarShare::new(&floor, glass.as_ref()),
                grid: r.grid.clone(),
                floor: Floor::new(r, r.x0),
                doors: crate::engine::street_ways::places(&r.grid, &data.rules, &shared),
            }
        })
        .collect();
    let disc = plan.parts.iter().filter(|p| p.role == "disc_frame").find_map(|p| match p.shape {
        ship_gen::Shape::Ring { x0, x1, r_out, .. } => Some((x0, x1, r_out)),
        _ => None,
    });
    let sunline = Sunline::load(data_dir);
    if let Err(why) = &sunline {
        log::warn!("zone view: the sunline did not read, so the Sun lights the ship: {why}");
    }
    let lamps = StreetLamps::load(data_dir).and_then(|l| plan.rings.iter().try_for_each(|r| l.fits(&r.grid)).map(|()| l));
    if let Err(why) = &lamps {
        log::warn!("zone view: the streets have no lamps: {why}");
    }
    let things = StreetThings::load(data_dir);
    if let Err(why) = &things {
        log::warn!("zone view: nothing stands along the streets: {why}");
    }
    let fence = PastureFence::load(data_dir).map(|f| Arc::new(Fences::new(&f, &plan, &data.rules, |l| far_plots::from_afar(looks.of(l)))));
    if let Err(why) = &fence {
        log::warn!("zone view: the herds' grass has no fence: {why}");
    }
    let halls = humanity_ship::ways::halls::Halls::load(data_dir).map(Arc::new);
    if let Err(why) = &halls {
        log::warn!("zone view: the halls under the homes are bare: {why}");
    }
    let moving = halls.as_ref().map_err(Clone::clone).and_then(|h| humanity_ship::ways::carts::Moving::load(data_dir, h)).map(Arc::new);
    if let Err(why) = &moving {
        log::warn!("zone view: nothing moves in the halls: {why}");
    }
    let door = humanity_ship::ship_structure::HomeDesign::built_in_ref(humanity_ship::ring_plots::PLOT_KIND).map(|d| d.door);
    let signs = HouseSign::load(data_dir).and_then(|s| {
        let door = door.ok_or("no home's design to stand them by")?;
        Ok(Arc::new(Signs::new(s, &data.rules, door, |l| far_plots::from_afar(looks.of(l)))))
    });
    if let Err(why) = &signs {
        log::warn!("zone view: no house has its number by the gate: {why}");
    }
    let glass_of = |role: &str| drums.face_material(role, 0.0, "", Face::Inner).0;
    let bars = plan
        .parts
        .iter()
        .filter_map(|p| match p.shape {
            Shape::Arches { width_m, gap_m, round: true, .. } => Some((glass_of("roof"), RoundBars { across_m: width_m, off_m: gap_m + width_m / 2.0 })),
            Shape::FrontBars { width_m, gap_m, .. } => Some((glass_of("front_glass"), RoundBars { across_m: width_m, off_m: gap_m + width_m / 2.0 })),
            _ => None,
        })
        .collect();
    let arches = plan.parts.iter().find_map(|p| match p.shape {
        Shape::Arches { first_m, count, width_m, depth_m, round: false, gap_m, spring_r, layout: VaultLayout::Round { .. }, .. } => {
            Some((BoxBars { width_m, depth_m, gap_m }, count, (first_m + width_m / 2.0) / spring_r))
        }
        _ => None,
    });
    // How much of the roof its round bars cover, each with a strip of lamps as wide as itself under it.
    let cover = plan.parts.iter().find_map(|p| match p.shape {
        Shape::Arches { width_m, pitch_m, round: true, .. } if pitch_m > 0.0 => Some(width_m / pitch_m),
        _ => None,
    });
    let strip = ShipLamps::load(data_dir).and_then(|l| cover.map(|c| l.strip(c)).ok_or_else(|| "no round bars over a ring to hang lamps under".to_string()));
    if let Err(why) = &strip {
        log::warn!("zone view: no lamps show on the roof's bars at a stop: {why}");
    }
    let mut placed = vec![(plan, DVec3::ZERO)];
    if want_ship.is_none() && cut != ZoneView::Ship {
        // Laid out from the middle of the world ship's floor.
        let beside = drums.lineup(data.orders.iter().map(|(id, o)| ship_gen::generate(id, o, &data.rules, &data.bow)).collect());
        placed.extend(beside.into_iter().map(|(plan, at)| (plan, at - middle)));
    }
    let mut shell = Shell::empty(drums.patches.grid);
    let turns = if want_ship.is_none() { RingTurns::of(&placed[0].0) } else { RingTurns::default() };
    let mut surface_material = Vec::new();
    let mut surface_ring = Vec::new();
    let mut ships = Vec::with_capacity(placed.len());
    for (plan, at) in &placed {
        let cutaway = match cut {
            ZoneView::Half => Cutaway::Half,
            // Across the first ring where its floor is lowest: the section the home will stand in.
            ZoneView::Across => Cutaway::Across { x: plan.rings.first().map(|r| (r.x0 + r.x1) / 2.0).unwrap_or(0.0) },
            ZoneView::Whole | ZoneView::Ship => Cutaway::Whole,
        };
        let hull = hull_of(&plan.order_id);
        // The roof's ribs, gutters and columns as members (drums.ron's `members`) and, in the
        // materials look, a part made of a Void material (air) no solid at all.
        let mut one = drums.shell_of(plan, cutaway, &hull, &looks, look == ZoneLook::Materials, *at);
        // Each face its own: a shield's water shows only where a cut opens its tanks.
        // The world ship's ring floors have a material each, for the table of the homes on them
        // (`far_plots`); another ship's floor shows none, so it is grass.
        let world_ship = ships.is_empty();
        if let (true, Some(floor)) = (world_ship, &floor) {
            one.open_shafts(plan, floor, walls);
        }
        surface_ring.extend(one.surfaces.iter().map(|s| plan.ring_of(&plan.parts[s.part].id).filter(|_| world_ship)));
        surface_material.extend(one.surfaces.iter().map(|s| {
            let part = &plan.parts[s.part];
            let id = drums.face_material(part.role, s.own_depth_m, &hull, s.face).0;
            match plan.ring_of(&part.id) {
                Some(ring) if world_ship && looks.of(&id).pattern == Pattern::Homes => far_plots::ring_floor_id(&id, ring),
                _ => id,
            }
        }));
        shell.append(one);
        let (x0, x1, r) = plan.extent();
        ships.push(Stood { order: plan.order_id.clone(), middle: *at + DVec3::X * ((x0 + x1) / 2.0), half_m: (x1 - x0) / 2.0, radius_m: r });
    }
    // Read for the streets themselves too (far_plots.rs), which says so when it does not read.
    let open_strips = humanity_ship::streets::Streets::load(data_dir).map_or_else(|_| Vec::new(), |s| s.openings_m.iter().map(|o| (o.0 as f32, o.1 as f32)).collect());
    Ok(World { shell, at, drums, kinds: data.kinds, looks, surface_material, surface_ring, turns, ships, rings, open_strips, disc, bars, arches, sunline, lamps, things, fence, signs, halls, moving, strip })
}

impl ZoneViewState {
    /// Each of the world ship's rings' floor radius, and how far from the eye the homes on them stand
    /// (engine/plot_copies.rs).
    pub(crate) fn world_rings(&self) -> Option<(Vec<f64>, Reach)> {
        let w = self.loaded.as_ref()?.result.as_ref().ok()?;
        let far = &w.drums.far_plots;
        Some((w.rings.iter().map(|r| r.floor_radius_m).collect(), Reach { bars_m: far.bars_m, whole_m: far.whole_m, plain_m: far.plain_m, trees_m: far.trees_m }))
    }

    /// The sizes of the world ship that its leaves, its armor and its lamps hang on, in the plan's metres; None while there is no ship,
    /// or it stands cut open.
    pub(crate) fn edges(&self) -> Option<ShipEdges> {
        let l = self.loaded.as_ref().filter(|l| matches!(l.cut, ZoneView::Ship | ZoneView::Whole))?;
        let world = l.result.as_ref().ok()?;
        world.turns.round_s()?;
        let r = world.rings.first()?;
        let drums = world.rings.iter().map(|r| (r.x0, r.x1)).collect();
        // The generator builds no spine yet, so no lamp hangs on one.
        Some(ShipEdges { blocks: r.grid.blocks as u32, floor_r: r.floor_radius_m, hull_r: r.hull_radius_m, drums, spine: None, disc: world.disc })
    }

    /// What stands in the halls under the homes, and the looks it is made in; None while there is no ship or its file did not read.
    pub(crate) fn halls(&self) -> Option<(Arc<humanity_ship::ways::halls::Halls>, &ShipLooks)> {
        let world = self.loaded.as_ref()?.result.as_ref().ok()?;
        Some((world.halls.as_ref().ok()?.clone(), &world.looks))
    }

    /// The carts of the halls and the shapes of what moves there; None while there is no ship or a file did not read.
    pub(crate) fn moving(&self) -> Option<Arc<humanity_ship::ways::carts::Moving>> {
        self.loaded.as_ref()?.result.as_ref().ok()?.moving.as_ref().ok().cloned()
    }

    /// The world ship's rings, none turned (engine/eye_plate.rs turns them); None while there is no ship.
    pub(crate) fn turns(&self) -> Option<RingTurns> {
        Some(self.loaded.as_ref()?.result.as_ref().ok()?.turns)
    }

    /// The streets' lamps, with their look's colour and roughness, and each ring's grid and floor; None
    /// while there is no ship or its file did not read.
    pub(crate) fn world_lamps(&self) -> Option<(StreetLamps, ([f32; 3], f32), Vec<(RingGrid, Floor)>)> {
        let w = self.loaded.as_ref()?.result.as_ref().ok()?;
        let l = w.lamps.as_ref().ok()?.clone();
        let paint = far_plots::from_afar(w.looks.of(&l.post.look));
        Some((l, paint, w.rings.iter().filter_map(|r| Some((r.grid.clone(), r.floor?))).collect()))
    }

    /// The streets' lamps, for what hangs from them.
    pub(crate) fn street_lamps(&self) -> Option<&StreetLamps> {
        self.loaded.as_ref()?.result.as_ref().ok()?.lamps.as_ref().ok()
    }

    /// What stands along the streets, and the floor of each ring in turn; None while there is no ship or its file did not read.
    pub(crate) fn street_things(&self) -> Option<(&StreetThings, impl Iterator<Item = Option<Floor>> + '_)> {
        let w = self.loaded.as_ref()?.result.as_ref().ok()?;
        Some((w.things.as_ref().ok()?, w.rings.iter().map(|r| r.floor)))
    }

    /// A number that changes when the ship is read again.
    pub(crate) fn read_as(&self) -> u64 {
        self.loaded.as_ref().map_or(0, |l| l.stamp)
    }

    /// Where along the avenues the planted strips are paved.
    pub(crate) fn open_strips(&self) -> &[(f32, f32)] {
        self.loaded.as_ref().and_then(|l| l.result.as_ref().ok()).map_or(&[], |w| &w.open_strips)
    }

    /// Every ring's streets and the floor they lie on.
    pub(crate) fn streets(&self) -> Vec<(&RingGrid, &Floor)> {
        let world = self.loaded.as_ref().and_then(|l| l.result.as_ref().ok());
        world.into_iter().flat_map(|w| &w.rings).filter_map(|r| Some((&r.grid, r.floor.as_ref()?))).collect()
    }

    /// The fence round the herds' grass; None while there is no ship or its file did not read.
    pub(crate) fn world_fence(&self) -> Option<Arc<Fences>> {
        self.loaded.as_ref()?.result.as_ref().ok()?.fence.as_ref().ok().cloned()
    }

    /// The house numbers by the gates; None while there is no ship or their file did not read.
    pub(crate) fn world_signs(&self) -> Option<Arc<Signs>> {
        self.loaded.as_ref()?.result.as_ref().ok()?.signs.as_ref().ok().cloned()
    }

    /// Let every mesh go (switched off, or the shell changed with reuse off).
    fn release_all(&mut self, renderer: &mut crate::renderer::Renderer) {
        let free = &mut self.free_meshes;
        self.cache.clear(&mut |b: Built| release(free, renderer, b.mesh));
    }

    /// A newer shell of the same ship (its files changed): keep every patch whose surface the
    /// change left alone, under its root in the new shell, and let the rest go, so a save rebuilds
    /// only what it touched (ship-geometry.md section 8). A surface keeps its key when only what it
    /// is made of changed (drums.ron's `materials`), so its material must match too, or its patches
    /// would stay in the old material until the next start.
    fn remap(&mut self, renderer: &mut crate::renderer::Renderer, old: &World, new: &World) {
        let old_keys = old.shell.surface_keys();
        let new_roots = new.shell.roots_by_key();
        let mut kept = HashMap::with_capacity(self.cache.built.len());
        for (k, b) in self.cache.built.drain() {
            let found = old.shell.roots.get(k.root as usize).and_then(|&(s, ru, rv)| {
                new_roots
                    .get(&(old_keys[s as usize], ru, rv))
                    .filter(|&&root| new.surface_material.get(new.shell.roots[root as usize].0 as usize) == old.surface_material.get(s as usize))
            });
            match found {
                Some(&root) => {
                    kept.insert(PatchKey { root, ..k }, b);
                }
                None => release(&mut self.free_meshes, renderer, b.item.mesh),
            }
        }
        self.cache.rekey(kept);
    }

    /// Every kind's material set to zone_kinds.ron's colour again, and every material id's to its
    /// look in looks.ron (after the files are read again).
    fn recolour(&mut self, renderer: &mut crate::renderer::Renderer, world: &World) {
        let stands = self.stands;
        for (kind, &m) in &self.materials {
            renderer.update_material_full(m, zone_colour(&world.kinds, kind), 0.0, 1.0, MATERIAL_TYPE_FLAT_ZONE, 1.0);
        }
        for (material, &m) in &self.look_materials {
            set_look(renderer, m, world, material, stands);
        }
    }
}

/// The material for a zone kind (`ZoneViewState::materials`), made the first time it is asked for
/// (a material is never let go, so one a kind for the run: about a dozen).
fn kind_material(materials: &mut HashMap<String, usize>, renderer: &mut crate::renderer::Renderer, kinds: &ZoneKinds, kind: &str) -> usize {
    if let Some(&m) = materials.get(kind) {
        return m;
    }
    let m = renderer.add_material_full(zone_colour(kinds, kind), 0.0, 1.0, MATERIAL_TYPE_FLAT_ZONE, 1.0);
    materials.insert(kind.to_string(), m);
    m
}

/// The material for a material id in the materials look (`ZoneViewState::look_materials`), made the
/// first time it is asked for (about a dozen for the run, as the kinds').
fn look_material(look_materials: &mut HashMap<String, usize>, renderer: &mut crate::renderer::Renderer, world: &World, material: &str, stands: ShipStands) -> usize {
    if let Some(&m) = look_materials.get(material) {
        return m;
    }
    let m = renderer.add_material_full([1.0; 4], 0.0, 1.0, MATERIAL_TYPE_SHIP_LOOK, 0.0);
    set_look(renderer, m, world, material, stands);
    look_materials.insert(material.to_string(), m);
    m
}

/// Is a material id's look see-through (glass)? Drawn in the transparent list then.
fn see_through(looks: &ShipLooks, material: &str) -> bool {
    looks.of(far_plots::look_of(material)).alpha < 0.999
}

/// Write a material id's look (looks.ron's row, else its fallback) into material `m`: its colour as
/// linear light with its alpha, metallic (a pane with bars says there what they are: glass has no use for it),
/// roughness, emissive 0 (so it casts shadows), and the packed pattern. A look with lamps under it says how they shine
/// where its lines would be, and only while the ship stands between the stars.
fn set_look(renderer: &mut crate::renderer::Renderer, m: usize, world: &World, material: &str, stands: ShipStands) {
    let look = world.looks.of(far_plots::look_of(material));
    let metallic = world.bars.get(material).filter(|_| look.alpha < 0.999).map_or(look.metallic, RoundBars::packed);
    let (r, g, b) = look.colour;
    let colour = [srgb_to_linear(r), srgb_to_linear(g), srgb_to_linear(b), look.alpha.clamp(0.0, 1.0)];
    renderer.update_material_full(m, colour, metallic, look.roughness, MATERIAL_TYPE_SHIP_LOOK, 0.0);
    let mut params2 = look.shader_params2();
    if let (true, ShipStands::BetweenTheStars, Ok(strip)) = (look.lamps && look.pattern == Pattern::Smooth, stands, &world.strip) {
        (params2[1], params2[2]) = (strip.gain, strip.cos_beam);
    }
    // Paint that glows says so where its lines would be, under 0.
    if let (true, Some((r, g, b))) = (look.glows_cd_m2 > 0.0, look.second) {
        params2[1] = -crate::renderer::light::units(look.glows_cd_m2, [r, g, b].map(srgb_to_linear));
    }
    renderer.update_material_params2(m, params2);
    renderer.set_paved(m, is_ground(look.pattern));
    renderer.set_relief(m, look.shader_relief());
}

/// Whether a street can lie on what looks so: the rings' floor, soil and lawns, and no plate, pane or water.
fn is_ground(pattern: Pattern) -> bool {
    matches!(pattern, Pattern::Homes | Pattern::Mottle | Pattern::Lawn)
}

/// A zone kind's colour as linear light (a kind the file does not know is grey).
fn zone_colour(kinds: &ZoneKinds, kind: &str) -> [f32; 4] {
    let rgb = kinds.get(kind).map(|k| k.color).unwrap_or((128, 128, 128));
    [srgb_to_linear(rgb.0), srgb_to_linear(rgb.1), srgb_to_linear(rgb.2), 1.0]
}

/// Give a patch's mesh slot back (a placeholder in it, the slot on the free list).
fn release(free: &mut Vec<usize>, renderer: &mut crate::renderer::Renderer, mesh: Option<usize>) {
    if let Some(m) = mesh {
        renderer.replace_mesh(m, Mesh::placeholder(&renderer.device));
        free.push(m);
    }
}

/// An sRGB byte as linear light (the materials' colours are linear; zone_kinds.ron's are sRGB, as
/// the palette's page prints them).
fn srgb_to_linear(c: u8) -> f32 {
    let c = c as f64 / 255.0;
    let l = if c <= 0.04045 { c / 12.92 } else { humanity_core::det_math::powf((c + 0.055) / 1.055, 2.4) };
    l as f32
}

/// Where the ship stands this frame, before its sky is drawn: the save's word (`save_load::ship_stands`), once the Dev
/// page's card has had its say. A change lights or puts out the strips under the roof's bars.
pub(crate) fn take_stands(state: &mut EngineState) {
    if let Some(ask) = state.gui_state.world.ship_stands_ask.take() {
        crate::save_load::put_ship_stands(&mut state.data_store, ask);
    }
    let now = crate::save_load::ship_stands(&state.data_store);
    state.gui_state.world.ship_stands = now;
    if state.zone_view.stands == now {
        return;
    }
    state.zone_view.stands = now;
    let zv = &mut state.zone_view;
    if let (Some(gpu), Some(Ok(world))) = (state.gpu.as_mut(), zv.loaded.as_ref().map(|l| &l.result)) {
        for (material, &m) in &zv.look_materials {
            if world.looks.of(far_plots::look_of(material)).lamps {
                set_look(&mut gpu.renderer, m, world, material, now);
            }
        }
    }
}

/// Is there nothing in this view's sky but the stars? While the ship stands between two of them no sun, planet or moon
/// is drawn or lights anything, inside it or out (docs/design/ship-lamps.md, rung 1). A camera held to a
/// planet (a trip there by a cheat) keeps that planet and its Sun: there is ground under it.
pub(crate) fn at_a_stop(state: &EngineState) -> bool {
    state.zone_view.stands == ShipStands::BetweenTheStars && state.frame_lock_body.is_none()
}

/// The frame's step: choose, build and list the zone view's patches into `objects` (the home's
/// draw list, on the eye's plate laid flat), or let them all go when it is off.
pub(crate) fn push(state: &mut EngineState, objects: &mut Vec<RenderObject>, transparent: &mut Vec<RenderObject>) {
    let start = Instant::now();
    let mut cut = state.gui_state.world.zone_view;
    let mut look = state.gui_state.world.zone_look;
    // The Maps page's "Ship zones" layer is every size in zone colours, whole unless the world's
    // view is cut.
    if state.gui_state.tools.maps.was_open && state.gui_state.tools.maps.layer_on("zone_view") {
        look = ZoneLook::Zones;
        if cut == ZoneView::Ship {
            cut = ZoneView::Whole;
        }
    }

    let zv = &mut state.zone_view;
    // The ship, its plan and its shell: kept while their files, the cut and the walls that go through
    // the deck are unchanged.
    let reuse = humanity_core::reuse::enabled();
    let want_ship = state.gui_state.world.zone_view_ship.clone();
    let wanted = want_ship.as_deref().unwrap_or(LINEUP);
    let due = zv.loaded.is_none() || zv.checked.is_none_or(|t| t.elapsed() >= RECHECK);
    let changed_switch = zv.loaded.as_ref().is_some_and(|l| l.cut != cut || l.look != look || l.ship != wanted);
    if due || changed_switch {
        let dir = humanity_core::storage::data_dir();
        let stamp = files_stamp(&dir);
        let walls = state.gui_state.build.ship_structure.as_ref().map(tall_walls).unwrap_or_default();
        zv.checked = Some(Instant::now());
        let same = zv.loaded.as_ref().is_some_and(|l| l.stamp == stamp && l.walls == walls && l.cut == cut && l.look == look && l.ship == wanted);
        // With reuse off the shell is made again on every check (once a second).
        if !(same && reuse) {
            let result = load(&dir, want_ship.as_deref(), cut, look, &walls);
            let ship = wanted.to_string();
            if let Err(why) = &result {
                log::warn!("Zone view: {why}");
            }
            // The same ship read again with reuse on keeps what the change left alone; anything
            // else (another ship or cut, a file that does not read, reuse off) starts again.
            let old = zv.loaded.take();
            let renderer = &mut gpu!(state).renderer;
            match (old.as_ref().filter(|o| reuse && o.ship == ship && o.cut == cut && o.look == look).and_then(|o| o.result.as_ref().ok()), result.as_ref().ok()) {
                (Some(o), Some(n)) => zv.remap(renderer, o, n),
                _ => zv.release_all(renderer),
            }
            if let Ok(w) = &result {
                zv.recolour(renderer, w);
            }
            zv.loaded = Some(Loaded { stamp, walls, ship, cut, look, result });
        }
    }
    // The loaded ship is taken out for the frame (the cache beside it is changed while its shell
    // is read) and put back at the end.
    let Some(loaded) = state.zone_view.loaded.take() else { return };
    let world = match &loaded.result {
        Ok(w) => w,
        Err(why) => {
            state.zone_view.report = ZoneReport { ship: loaded.ship.clone(), error: Some(why.clone()), ..Default::default() };
            state.zone_view.loaded = Some(loaded);
            return;
        }
    };

    // The camera and its frustum in the plan's metres, where the shell is made: once for what stands still, and once for each ring.
    let home = state.home_frame();
    let eye = Stands::of(&home, world, home.turns.eye);
    let fov = state.camera.fov_degrees.max(1.0) as f64;
    let proj = humanity_terrain::celestial_projection::celestial_projection_f64(fov, state.camera.aspect.max(0.01) as f64);
    let view_proj = proj * state.camera.view_matrix().as_dmat4();
    let parts: Vec<_> = std::iter::once(None)
        .chain((0..world.rings.len()).map(Some))
        .map(|part| {
            let at = Stands::of(&home, world, part);
            let cam = at.render.back().point(state.camera.seen_from().as_dvec3());
            let frustum = humanity_terrain::planet_chunks::FrustumPlanes::from_view_proj(&view_proj).into_local(at.render.turn, at.render.off);
            (at, cam, frustum)
        })
        .collect();
    // Which of them a root of the patch tree is of.
    let part_of = |root: u32| world.shell.roots.get(root as usize).and_then(|r| world.surface_ring[r.0 as usize]).map_or(&parts[0], |n| &parts[n + 1]);
    let ppr = px_per_rad(state);
    let params = world.drums.patches.select_params(ppr);
    // With the Maps page open its world layer draws this list from its own camera, so nothing is
    // culled by the player's view (the far side comes out coarse, and whole).
    let cull = !state.gui_state.tools.maps.was_open;
    let visible = |root: u32, c: DVec3, r: f64| !cull || part_of(root).2.sphere_visible(c, r);
    let keep = world.drums.patches.cache_params(reuse);

    // The frame's patches (PatchCache::step): chosen, the most wanted built inside the frame's
    // build time (with reuse off, then the drawn patches built longest ago, again), and past the
    // cap the ones longest unused let go.
    // The clock starts at the first build, not before the choosing: choosing alone could use the
    // time up, and then one patch was built a frame however many were wanted (BUG-630).
    let budget = Duration::from_secs_f64(world.drums.patches.build_ms.max(0.1) / 1000.0);
    let build_start = std::cell::Cell::new(None::<Instant>);
    let (zv, renderer) = (&mut state.zone_view, &mut gpu!(state).renderer);
    let ZoneViewState { cache, free_meshes, materials, look_materials, stands, .. } = zv;
    let stands = *stands;
    let step = {
        let free = std::cell::RefCell::new(free_meshes);
        let renderer = std::cell::RefCell::new(renderer);
        cache.step(
            &world.shell,
            &|root| part_of(root).1,
            &visible,
            &params,
            &keep,
            &mut |_| build_start.get().is_none_or(|t| t.elapsed() < budget),
            &mut |key, old| {
                if build_start.get().is_none() {
                    build_start.set(Some(Instant::now()));
                }
                let old = old.and_then(|b: Built| b.mesh);
                let (mut free, mut renderer) = (free.borrow_mut(), renderer.borrow_mut());
                let Some(pm) = world.shell.patch_mesh(key) else {
                    release(&mut free, &mut renderer, old);
                    return None;
                };
                let bytes = (pm.vertices.len() * std::mem::size_of::<humanity_core::vertex::Vertex>() + pm.indices.len() * 4) as u64;
                let (material, see) = match look {
                    ZoneLook::Zones => (kind_material(materials, &mut renderer, &world.kinds, &pm.kind), false),
                    ZoneLook::Materials => {
                        let id = &world.surface_material[pm.surface];
                        (look_material(look_materials, &mut renderer, world, id, stands), see_through(&world.looks, id))
                    }
                };
                let slot = if pm.indices.is_empty() {
                    // Nothing to draw (wholly inside an opening): built, with no mesh.
                    release(&mut free, &mut renderer, old);
                    None
                } else {
                    let build = if see { Mesh::see_through } else { Mesh::from_vertices };
                    let mesh = build(&renderer.device, &pm.vertices, &pm.indices);
                    Some(match old.or_else(|| free.pop()) {
                        Some(m) => {
                            renderer.replace_mesh(m, mesh);
                            m
                        }
                        None => renderer.add_mesh(mesh),
                    })
                };
                Some(Built { mesh: slot, material, transparent: see, anchor: pm.anchor, bytes })
            },
            &mut |b: Built| release(&mut free.borrow_mut(), &mut renderer.borrow_mut(), b.mesh),
        )
    };

    // The list: each drawn patch where its part's plan is on the eye's plate laid flat.
    let zv = &mut state.zone_view;
    let mut drawn = 0;
    for key in &step.sel.draws {
        let Some(b) = zv.cache.built.get(key).map(|k| &k.item) else { continue };
        let Some(mesh) = b.mesh else { continue };
        let list = if b.transparent { &mut *transparent } else { &mut *objects };
        let at = &part_of(key.root).0.flat;
        list.push(RenderObject {
            // Bars fade out pixel by pixel over the last fifth of how far they are drawn.
            fade: world.shell.patch_rect(key).and_then(|(s, ..)| world.shell.members_reach_m(s, ppr, params.split_px)).map_or(0.0, |m| m as f32),
            position: at.point(b.anchor).as_vec3(),
            rotation: at.turn.as_quat(),
            scale: Vec3::ONE,
            mesh,
            material: b.material,
        });
        drawn += 1;
    }
    let builds = step.builds;
    let vram: u64 = zv.cache.built.values().map(|k| k.item.bytes).sum::<u64>();
    zv.report = ZoneReport {
        ship: loaded.ship.clone(),
        look: look.id(),
        drawn,
        built: builds,
        kept: zv.cache.built.len(),
        roots: world.shell.roots.len(),
        vram_bytes: vram,
        error: None,
        ships: world.ships.iter().map(|s| (s.order.clone(), eye.flat.point(s.middle), s.radius_m)).collect(),
    };
    let cam = eye.flat.point(eye.render.back().point(state.camera.seen_from().as_dvec3()));
    reach_far_plane(state, ships_box(&world.ships, &eye.flat), cam);
    let stamp = loaded.stamp;
    state.zone_view.loaded = Some(loaded);
    if let Some(reach) = crate::engine::big_leaves::reach_m(state) {
        state.camera.far = state.camera.far.max((reach * 1.01 + 100.0) as f32);
    }
    if look == ZoneLook::Materials {
        far_plots::step(state, stamp);
        far_plots::bind(state);
        state.zone_view.far.copies.ship_drawn = true;
    }
    humanity_core::frame_costs::set_vram("vram.zone_view", vram + state.zone_view.far.copies.bytes);
    humanity_core::frame_costs::record_cpu("cpu.zone_view", start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE RINGS' FLOOR IS A GROUND THE STREETS LIE ON, and the hull is none: only a ground's pipeline has the streets' stones in it.
    ///
    /// Seen red (2026-12-26) with the homes' own floor left out: 'assertion failed: ["homes_from_above", "mown_lawn", "meadow"]
    /// .into_iter().all(ground)'.
    #[test]
    fn the_rings_floor_is_ground() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let looks = ShipLooks::load(&data).expect("data/ship/looks.ron");
        let ground = |id: &str| is_ground(looks.of(id).pattern);
        assert!(["homes_from_above", "mown_lawn", "meadow"].into_iter().all(ground));
        assert!(!["steel_panel", "glass_laminated"].into_iter().any(ground), "a plate or a pane is no ground");
    }

    /// A ring of the steel ship's size, its fore end at `x0`.
    fn ring_at(x0: f64) -> RingSpace {
        let floor = Ring { radius_m: 2286.0, length_m: 2670.0, roof_m: 30.0 };
        let data = GenData::load(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"))).expect("the generator's data loads");
        RingSpace {
            x0,
            x1: x0 + 2670.0,
            hull_radius_m: 2291.0,
            floor_radius_m: 2286.0,
            roof_m: 30.0,
            spin: 1.0,
            far_side: FarShare::new(&floor, None),
            grid: RingGrid::new(&data.rules, 2286.0, 2670.0),
            floor: None,
            doors: Default::default(),
        }
    }

    /// THE DECK HIDES WHAT IS BEHIND IT, ALL OF IT (2026-12-22): Earth's clouds are left out only while no
    /// way to any of Earth misses the floor. Held against looking out along ways of the disc's inside.
    #[test]
    fn zone_view_hides_earth_only_where_no_way_reaches_it() {
        let ring = ring_at(0.0);
        let half = 8.7f64.to_radians();
        // Metres over the lowest of the floor.
        let up = |x: f64, y: f64| DVec3::new(x, y - 2286.0, 0.0);
        let at = |x: f64| up(x, 1.7);
        assert!(ring.hides(at(1200.0), DVec3::NEG_Y, half), "under your feet");
        assert!(ring.hides(at(1200.0), DVec3::Y, half), "behind the far side overhead");
        assert!(!ring.hides(at(1200.0), DVec3::NEG_X, half), "straight out of the bow");
        assert!(!ring.hides(up(1200.0, -8.0), DVec3::NEG_Y, half), "from under the deck");
        assert!(!ring.hides(up(1200.0, -2.0), DVec3::NEG_Y, half), "from between the deck and the hull");
        assert!(!ring.hides(up(300.0, 4500.0), DVec3::NEG_Y, half), "from high up near the bow, past the front wall");
        assert!(!ring.hides(at(-20.0), DVec3::NEG_Y, half), "from outside");
        // Turned from straight up to the bow, it is let go of before any of its disc shows.
        let shows = |to: DVec3| {
            let (side, up) = (DVec3::Z, to.cross(DVec3::Z));
            (0..2000).any(|n| {
                let (r, a) = ((n as f64 / 2000.0).sqrt() * half, n as f64 * 2.399_963);
                let d = to * r.cos() + (side * a.cos() + up * a.sin()) * r.sin();
                let across = d.y * d.y + d.z * d.z;
                let toward = d.y * (1.7 - 2286.0);
                let far = (toward * toward + across * (2286.0f64.powi(2) - 2284.3f64.powi(2))).sqrt() - toward;
                !(0.0..=2670.0).contains(&(1200.0 + d.x * far / across))
            })
        };
        let mut let_go = 0;
        for step in 0..=900 {
            let a = (step as f64 / 10.0).to_radians();
            let to = DVec3::new(-a.sin(), a.cos(), 0.0);
            if ring.hides(at(1200.0), to, half) {
                assert!(!shows(to), "at {:.1} degrees some of it shows", a.to_degrees());
            } else {
                let_go += 1;
            }
        }
        assert!((600..900).contains(&let_go), "let go of in {let_go} of 901");
    }

    /// A RING IS LIT FOR WHOEVER LOOKS INTO IT (2026-12-22): from inside, the ring you are in; from
    /// outside, its nearest, on the axis too, where there is no up; from far off, none.
    #[test]
    fn zone_view_the_ring_you_look_into_has_its_light() {
        let rings = [ring_at(0.0), ring_at(2700.0)];
        let seen = |x: f64, y: f64| ring_seen_from(&rings, DVec3::new(x, y - 2286.0, 0.0));
        assert_eq!((seen(100.0, 2.0), seen(2800.0, 2.0)), (Some((0, true)), Some((1, true))), "inside each");
        assert_eq!((seen(-300.0, 2.0), seen(-300.0, 2286.0)), (Some((0, false)), Some((0, false))), "before the bow, low and on the axis");
        assert_eq!((seen(5500.0, 2.0), seen(2690.0, 2.0)), (Some((1, false)), Some((1, false))), "astern, and between them");
        assert_eq!((seen(-60_000.0, 2.0), seen(-4.0e6, 2.0)), (Some((0, false)), None), "from as far as it shows, and from farther");
        // Its own light goes from the first ring to the face of the disc past the last, and the front wall, which
        // bows out ahead of it, is the ring's from inside and the Sun's from outside.
        assert_eq!(lit_from_to(&rings, 1, Some(5400.0), false), (0.0, 5400.5));
        assert_eq!(lit_from_to(&rings, 0, Some(5400.0), true), (-10.0, 5400.5));
        assert_eq!(lit_from_to(&rings, 0, None, false), (0.0, 5370.0), "no disc: to the last ring's end");
        assert!(rings[0].faces(DVec3::new(-50.0, 2.0 - 2286.0, 0.0)) && !rings[0].faces(DVec3::new(-50.0, -40.0 - 2286.0, 0.0)), "in front of the glass, and under the hull");
        assert!((rings[0].off_m(DVec3::new(-30.0, -45.0 - 2286.0, 0.0)) - 50.0).abs() < 1e-9, "past the end and the hull");
    }

    /// A RING TURNS THE WAY ITS PLAN SAYS (2026-12-24): the first one's floor goes to +z under the axis, once in 95.9 s,
    /// and its neighbour's the other way.
    #[test]
    fn zone_view_a_ring_turns_the_way_its_plan_says() {
        for spin in [1.0, -1.0] {
            let ring = RingSpace { spin, ..ring_at(0.0) };
            let turn = ring.turn(9.80665);
            let goes = turn.cross(DVec3::new(0.0, -2286.0, 0.0));
            assert!((goes.z * spin - 149.7).abs() < 0.1 && goes.x == 0.0 && goes.y == 0.0, "the floor goes to {goes:?}");
            assert!((std::f64::consts::TAU / turn.length() - 95.9).abs() < 0.1);
        }
    }
}
