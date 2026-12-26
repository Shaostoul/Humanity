//! `data/ship/drums.ron`: the generated ship the world shows, where it stands in the ship's frame,
//! and the patch tree's settings for drawing its shell (docs/design/ship-geometry.md section 9,
//! rung 1; ship-generator.md section 9, rung 1). The shell's surfaces come from the generator's plan
//! (`ship_gen::shell`), never from this file: it says what the world does with them.

use std::path::Path;

use glam::DVec3;
use humanity_core::surface_patches::{CacheParams, SelectParams};
use serde::{Deserialize, Serialize};

use crate::ship_gen::shell::{Cutaway, Face, Shell};
use crate::ship_gen::ShipPlan;
use crate::ship_looks::{Pattern, ShipLooks};
use crate::ship_model::SmallModel;

/// Where the file lives under the data folder.
pub const DRUMS_FILE: &str = "ship/drums.ron";

/// A kept patch is let go only after this many frames unused (about four seconds at 60 frames a
/// second), so turning round and back rebuilds nothing.
pub const PATCH_IDLE_FRAMES: u64 = 240;

/// The patch tree's settings (the file's `patches`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatchSettings {
    pub grid: u32,
    pub split_px: f64,
    pub keep_split: f64,
    pub max_angle_deg: f64,
    pub max_depth: u8,
    pub max_leaves: usize,
    pub max_requests: usize,
    pub build_ms: f64,
    /// A patch of members draws them once each side is at most this many times their width.
    pub member_side_per_width: f64,
}

impl PatchSettings {
    /// The selection's parameters for a viewport `px_per_rad` pixels a radian.
    pub fn select_params(&self, px_per_rad: f64) -> SelectParams {
        SelectParams {
            split_px: self.split_px,
            keep_split: self.keep_split,
            px_per_rad,
            max_angle_rad: self.max_angle_deg.to_radians(),
            max_depth: self.max_depth,
            max_leaves: self.max_leaves,
            max_requests: self.max_requests,
        }
    }

    /// How the zone view keeps its built patches: up to three budgets' worth (`max_leaves` drawn,
    /// and the patches they were split from and the ones just turned away from), each kept until
    /// it has gone unused for `PATCH_IDLE_FRAMES`. `reuse` is the reuse switch's.
    pub fn cache_params(&self, reuse: bool) -> CacheParams {
        CacheParams { reuse, cap: self.max_leaves * 3, idle_frames: PATCH_IDLE_FRAMES }
    }
}

/// The homes too far away to be drawn as themselves, shown from above on the floor they stand on
/// (the file's `far_plots`; `plot_floor` and `plot_bake`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FarPlots {
    /// How many texels a side each home's picture is, a power of two.
    pub px: u32,
    /// They begin to show this far from the eye, metres, and show fully from `full_m`: nearer, a
    /// picture lying flat on the ground would read as a carpet.
    pub from_m: f64,
    pub full_m: f64,
    /// How far from the eye each plot's home stands up, metres (`plot_copies`): with its greenhouses'
    /// bars to `bars_m`; with its doors and windows to `whole_m`; with plain walls to `plain_m`; past that
    /// it is its picture.
    pub bars_m: f64,
    pub whole_m: f64,
    pub plain_m: f64,
    /// How far its garden's trees stand, metres.
    pub trees_m: f64,
}

/// A part drawn as members, and from when (the file's `members`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DrawnMember {
    pub role: String,
    /// Drawn while they are at least this many pixels wide, fading out over the last fifth of that way.
    pub from_px: f64,
}

/// Where every size stands side by side (the file's `lineup`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lineup {
    pub start: (f64, f64, f64),
    pub gap_m: f64,
}

/// What one role of part is made of (the file's `materials`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoleMaterial {
    pub role: String,
    /// A material id, or "hull" for the order's own hull material.
    pub material: String,
    /// The plate's depth; None for the part's own depth.
    #[serde(default)]
    pub thickness_m: Option<f64>,
    /// What holds it, when it cannot stand bare (a shield's water is held in tanks): a material id,
    /// or "hull", drawn on every face of the part but a cut and the faces `shows` lists.
    #[serde(default)]
    pub skin: Option<String>,
    /// The faces that show the material itself although it has a skin (a deck's soil on its top,
    /// `Inner`).
    #[serde(default)]
    pub shows: Vec<Face>,
}

/// The whole file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drums {
    pub world_ship: String,
    pub lineup: Lineup,
    pub patches: PatchSettings,
    pub far_plots: FarPlots,
    /// The roles drawn as members (`ship_gen::shell`'s MEMBERS): a band roof's ribs, gutters and
    /// columns, each from how many pixels wide.
    pub members: Vec<DrawnMember>,
    pub materials: Vec<RoleMaterial>,
    pub other_material: String,
    /// The whole ship as one small model, for its spec sheet's picture.
    pub small_model: SmallModel,
}

impl Drums {
    pub fn from_ron(text: &str) -> Result<Self, String> {
        let d: Self = ron::from_str(text).map_err(|e| format!("{DRUMS_FILE}: {e}"))?;
        if d.patches.grid < 2 || d.patches.grid > 64 {
            return Err(format!("{DRUMS_FILE}: patches.grid {} is not 2 to 64", d.patches.grid));
        }
        if let Some(m) = d.members.iter().find(|m| !(0.1..=20.0).contains(&m.from_px)) {
            return Err(format!("{DRUMS_FILE}: members' {} needs a from_px of 0.1 to 20", m.role));
        }
        let f = &d.far_plots;
        if !f.px.is_power_of_two() || !(64..=2048).contains(&f.px) || !(f.from_m >= 0.0 && f.full_m > f.from_m) || !(f.bars_m >= 0.0 && f.whole_m > f.bars_m && f.plain_m > f.whole_m && f.trees_m >= 0.0) {
            return Err(format!("{DRUMS_FILE}: far_plots needs a px that is a power of two, 64 to 2048, a full_m above its from_m, a whole_m above its bars_m and a plain_m above its whole_m"));
        }
        if d.patches.max_leaves == 0 || d.patches.split_px <= 0.0 || d.patches.max_angle_deg <= 0.0 || d.patches.member_side_per_width < 1.0 {
            return Err(format!("{DRUMS_FILE}: patches needs max_leaves, split_px and max_angle_deg above 0, and member_side_per_width of 1 or more"));
        }
        d.small_model.check().map_err(|e| format!("{DRUMS_FILE}: {e}"))?;
        if d.lineup.gap_m < 0.0 {
            return Err(format!("{DRUMS_FILE}: lineup.gap_m must not be below 0"));
        }
        if let Some(m) = d.materials.iter().find(|m| m.thickness_m.is_some_and(|t| t <= 0.0)) {
            return Err(format!("{DRUMS_FILE}: the {} material's thickness_m must be above 0", m.role));
        }
        if let Some(m) = d.materials.iter().find(|m| m.skin.is_none() && !m.shows.is_empty()) {
            return Err(format!("{DRUMS_FILE}: the {} material lists faces it shows but has no skin to show them through", m.role));
        }
        Ok(d)
    }

    /// Every plan side by side (the file's `lineup`), smallest first: each with the offset of its
    /// ring frame in the ship frame (ship = ring + offset). Axes along x; each ship's first ring's
    /// floor lowest at the start's y, the ship's whole length centred on the start's x; along +z,
    /// the first hull starting at the start's z and `gap_m` between hulls.
    pub fn lineup(&self, mut plans: Vec<ShipPlan>) -> Vec<(ShipPlan, DVec3)> {
        plans.sort_by(|a, b| a.extent().2.total_cmp(&b.extent().2).then_with(|| a.order_id.cmp(&b.order_id)));
        let (sx, sy, sz) = self.lineup.start;
        let mut z = sz;
        plans
            .into_iter()
            .map(|plan| {
                let (x0, x1, r) = plan.extent();
                let floor_r = plan.rings.first().map(|rp| rp.radius_m).unwrap_or(r);
                let at = DVec3::new(sx - (x0 + x1) / 2.0, sy + floor_r, z + r);
                z += 2.0 * r + self.lineup.gap_m;
                (plan, at)
            })
            .collect()
    }

    /// What a surface of a part with `role` is made of, and its plate's depth: the file's
    /// `materials` row for the role ("hull" there becoming `hull_material`), else `other_material`;
    /// the row's thickness, else the part's own depth `own_m`.
    pub fn material_of(&self, role: &str, own_m: f64, hull_material: &str) -> (String, f64) {
        match self.materials.iter().find(|m| m.role == role) {
            Some(m) => {
                let material = if m.material == "hull" { hull_material.to_string() } else { m.material.clone() };
                (material, m.thickness_m.unwrap_or(own_m))
            }
            None => (self.other_material.clone(), own_m),
        }
    }

    /// What one face of a part with `role` shows, and the part's plate depth: its skin's material
    /// where it has one (every face but a cut and those its row `shows`), else `material_of`'s.
    pub fn face_material(&self, role: &str, own_m: f64, hull_material: &str, face: Face) -> (String, f64) {
        let (material, depth) = self.material_of(role, own_m, hull_material);
        let skin = self.materials.iter().find(|m| m.role == role).and_then(|m| m.skin.as_ref().filter(|_| face != Face::Cut && !m.shows.contains(&face)));
        match skin {
            Some(s) if s == "hull" => (hull_material.to_string(), depth),
            Some(s) => (s.clone(), depth),
            None => (material, depth),
        }
    }

    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join(DRUMS_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_ron(&text)
    }

    /// The ship frame's offset of a plan's ring frame (`ship_gen::shell`) that puts the first
    /// ring's floor lowest at the world's origin, halfway along the ring: ship = ring + offset. It is
    /// where a ship with no plots stands when it is asked for alone; the world ship stands with its
    /// first plot at the origin (`crate::ring_plots::floor_of`).
    pub fn ring_at_origin(plan: &ShipPlan) -> DVec3 {
        match plan.rings.first() {
            Some(rp) => DVec3::new(-(rp.x0 + rp.x1) / 2.0, rp.radius_m, 0.0),
            None => DVec3::ZERO,
        }
    }

    /// A ship's shell as the zone view draws it (src/engine/zone_view.rs), standing at `at` in the
    /// ship frame: the roles `members` lists as members (the roof's ribs, gutters and columns) and,
    /// in the materials look, no part made of a Void material (air) at all. `hull` is the order's
    /// own hull material.
    pub fn shell_of(&self, plan: &ShipPlan, cut: Cutaway, hull: &str, looks: &ShipLooks, materials_look: bool, at: DVec3) -> Shell {
        let void = |role: &str| materials_look && looks.of(&self.material_of(role, 1.0, hull).0).pattern == Pattern::Void;
        // How much sooner or later than `split_px` each is drawn.
        let members = |role: &str| self.members.iter().find(|m| m.role == role).map(|m| self.patches.split_px / m.from_px);
        let mut one = Shell::of_drawn(plan, cut, self.patches.grid, &void, &members, self.patches.member_side_per_width);
        if materials_look {
            // The floor that shows its homes must know where on it each spot is (`plot_floor`).
            for s in &mut one.surfaces {
                s.whole_uv = looks.of(&self.face_material(plan.parts[s.part].role, s.own_depth_m, hull, s.face).0).pattern == Pattern::Homes;
            }
        }
        one.place(at);
        one
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ship_gen::{generate, GenData, Shape, Shield};

    fn data_dir() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The file parses and names an order that exists; under `ring_at_origin` its first ring's
    /// floor is lowest at the world's origin, halfway along.
    #[test]
    fn drums_file_parses_and_names_an_order() {
        let drums = Drums::load(&data_dir()).expect("data/ship/drums.ron parses");
        let d = GenData::load(&data_dir()).expect("the generator's data loads");
        let order = &d.orders.iter().find(|(id, _)| *id == drums.world_ship).unwrap_or_else(|| panic!("data/ship/orders/{}.ron exists", drums.world_ship)).1;
        let plan = generate(&drums.world_ship, order, &d.rules, &d.bow);
        let off = Drums::ring_at_origin(&plan);
        let rp = &plan.rings[0];
        // The floor's lowest point halfway along ring 0, in the ring's frame, lands on the origin.
        let floor = DVec3::new((rp.x0 + rp.x1) / 2.0, -rp.radius_m, 0.0) + off;
        assert!(floor.length() < 1e-9);
    }

    /// EACH SURFACE WITH ITS MATERIAL AND THICKNESS (ship-geometry.md rung 1): on every order's
    /// ship, the world's among them, every surface of the shell resolves to a material and a depth
    /// above 0; the hull's is the order's own material at the hull's depth; the shield is water as
    /// deep as the rules' water, on every order whose rings carry it (a bare ring, master plan 1.11,
    /// has none). The hull and shield are checked on their whole faces, as the cut half shows them
    /// (whole, the parts lying on them hide some).
    #[test]
    fn drums_every_surface_has_a_material_and_a_thickness() {
        use crate::ship_gen::shell::{Cutaway, Shell};
        let drums = Drums::load(&data_dir()).expect("data/ship/drums.ron parses");
        let d = GenData::load(&data_dir()).expect("the generator's data loads");
        assert!(d.orders.iter().any(|(id, _)| *id == drums.world_ship), "the world ship's order exists");
        for (id, order) in &d.orders {
            let plan = generate(id, order, &d.rules, &d.bow);
            let mut shell = Shell::of(&plan, Cutaway::Whole, drums.patches.grid);
            shell.append(Shell::of(&plan, Cutaway::Half, drums.patches.grid));
            let mut seen_hull = false;
            let mut seen_shield = false;
            for s in &shell.surfaces {
                let part = &plan.parts[s.part];
                let (material, depth) = drums.material_of(part.role, s.own_depth_m, &order.hull_material);
                assert!(!material.is_empty() && depth > 0.0, "{id}: {}: {material} at {depth} m", part.id);
                if part.role == "hull" {
                    seen_hull = true;
                    assert_eq!(material, order.hull_material);
                    let Shape::Ring { r_in, r_out, .. } = part.shape else { panic!("the hull is a ring") };
                    assert!((depth - (r_out - r_in)).abs() < 1e-9);
                }
                if part.role == "shield" {
                    seen_shield = true;
                    assert_eq!(material, "water");
                    assert!((depth - d.rules.loads.shield_water_m).abs() < 1e-9, "{id}: the shield is {depth} m deep");
                }
            }
            assert!(seen_hull, "{id} has a hull");
            assert_eq!(seen_shield, order.shield == Shield::OnRing, "{id}: a shield on its rings exactly when its order puts one there");
        }
    }

    /// NOTHING STANDS BARE THAT CANNOT (2026-12-18: the operator saw the materials look's ships as
    /// dark, near-black blue cylinders with little plating; every order carries its water shield
    /// outside its hull, and the shield's outside was drawn as deep water). Water is held in tanks:
    /// whole, no face of any ship shows water, a shield's faces showing its tanks' wall; cut in half
    /// or across, the water shows on the cut faces and nowhere else. A deck shows its soil on top
    /// and not underneath, where its plate is. The shells are the materials look's own, the parts
    /// of a Void material (air, the homes' layer) left out, as engine/zone_view.rs draws them.
    #[test]
    fn drums_no_ship_shows_bare_water_but_where_a_cut_opens_it() {
        use crate::ship_gen::shell::{Cutaway, Face, Shell};
        use crate::ship_looks::{Pattern, ShipLooks};
        let drums = Drums::load(&data_dir()).expect("data/ship/drums.ron parses");
        let d = GenData::load(&data_dir()).expect("the generator's data loads");
        let looks = ShipLooks::load(&data_dir()).expect("data/ship/looks.ron parses");
        for (id, order) in &d.orders {
            let plan = generate(id, order, &d.rules, &d.bow);
            let shows = |role: &str, s: &crate::ship_gen::shell::ShellSurface| drums.face_material(role, s.own_depth_m, &order.hull_material, s.face).0;
            let void = |role: &str| looks.of(&drums.material_of(role, 1.0, &order.hull_material).0).pattern == Pattern::Void;
            let shell = |cut: Cutaway| Shell::of_without(&plan, cut, drums.patches.grid, &void);
            let mut deck_top = 0;
            for s in &shell(Cutaway::Whole).surfaces {
                let part = &plan.parts[s.part];
                assert_ne!(shows(part.role, s), "water", "{id}: the {:?} face of {} ({}) is bare water", s.face, part.id, part.role);
            }
            let mid = plan.rings.first().map(|r| (r.x0 + r.x1) / 2.0).expect("every order has a ring");
            let mut cut_water = 0;
            for cut in [Cutaway::Whole, Cutaway::Half, Cutaway::Across { x: mid }] {
                for s in &shell(cut).surfaces {
                    let part = &plan.parts[s.part];
                    let m = shows(part.role, s);
                    if m == "water" {
                        assert_eq!(s.face, Face::Cut, "{id}, cut {cut:?}: {}'s {:?} face is bare water", part.id, s.face);
                        cut_water += 1;
                    }
                    if part.role == "deck" {
                        let own = drums.material_of(part.role, s.own_depth_m, &order.hull_material).0;
                        match s.face {
                            Face::Inner | Face::Cut => {
                                assert_eq!(m, own, "{id}: {}'s {:?} face", part.id, s.face);
                                deck_top += usize::from(s.face == Face::Inner);
                            }
                            Face::Outer => assert_ne!(m, own, "{id}: {}'s underside shows its soil", part.id),
                            Face::Side => {}
                        }
                    }
                }
            }
            // A bare ring (master plan 1.11) carries no water to open.
            if order.shield != Shield::Bare {
                assert!(cut_water > 0, "{id}: no cut opens its shield to show the water");
            }
            assert!(deck_top > 0, "{id}: no deck's top is drawn, so nothing here checks it");
        }
    }

    /// EVERY SIZE SIDE BY SIDE (the operator's first goal, 2026-12-18): every order stands in the
    /// lineup once, smallest first; no two ships' widths overlap and each gap is the file's; every
    /// first ring's floor is lowest at the start's height; the row starts past the world ship's hull.
    #[test]
    fn drums_lineup_stands_every_size_side_by_side() {
        let drums = Drums::load(&data_dir()).expect("data/ship/drums.ron parses");
        let d = GenData::load(&data_dir()).expect("the generator's data loads");
        let plans: Vec<_> = d.orders.iter().map(|(id, o)| generate(id, o, &d.rules, &d.bow)).collect();
        let row = drums.lineup(plans);
        assert_eq!(row.len(), d.orders.len());
        let (_, sy, sz) = drums.lineup.start;
        let mut last_edge = sz;
        let mut last_r = 0.0;
        for (k, (plan, at)) in row.iter().enumerate() {
            let (_, _, r) = plan.extent();
            assert!(r >= last_r, "{} is smaller than the ship before it", plan.order_id);
            let near = at.z - r;
            let gap = if k == 0 { 0.0 } else { drums.lineup.gap_m };
            assert!((near - (last_edge + gap)).abs() < 1e-6, "{} starts at z {near}, not {}", plan.order_id, last_edge + gap);
            let rp = &plan.rings[0];
            assert!((at.y - rp.radius_m - sy).abs() < 1e-9, "{}'s floor is not at the start's height", plan.order_id);
            last_edge = at.z + r;
            last_r = r;
        }
        // The world ship stands with its first plot at the origin, drawn always (the home stands on
        // it), its axis over the lowest of its floor: the row starts a gap clear of its hull.
        let (wid, wo) = d.orders.iter().find(|(id, _)| *id == drums.world_ship).expect("the world ship has an order");
        let world = generate(wid, wo, &d.rules, &d.bow);
        let (_, _, world_r) = world.extent();
        assert!(sz - world_r >= drums.lineup.gap_m, "the row starts at z {sz}, within a gap of the world ship's hull (radius {world_r})");
        // One tree draws the whole row: its roots, all in view at once from far off, leave most of
        // the leaf budget for splitting near the eye.
        use crate::ship_gen::shell::{Cutaway, Shell};
        let mut shell = Shell::empty(drums.patches.grid);
        for (plan, at) in &row {
            let mut one = Shell::of(plan, Cutaway::Whole, drums.patches.grid);
            one.place(*at);
            shell.append(one);
        }
        assert_eq!(shell.ships, row.len());
        assert!(shell.roots.len() * 2 <= drums.patches.max_leaves, "{} roots for {} leaves", shell.roots.len(), drums.patches.max_leaves);
    }

    #[test]
    fn drums_file_refuses_a_bad_grid() {
        let text = std::fs::read_to_string(data_dir().join(DRUMS_FILE)).expect("the file reads");
        let bad = text.replace("grid: 16,", "grid: 1,");
        assert!(Drums::from_ron(&bad).is_err());
    }
    /// THE SHIP HOLDS STILL UNDER A STILL CAMERA (BUG-579, 2026-12-20). The operator, sitting still
    /// high over his home at night after flying round at x100: "the ship LOD keeps flickering all over
    /// the place." The world ship's shell as the zone view draws it (`shell_of`, materials look),
    /// kept by the zone view's own cache (`PatchCache::step` with `cache_params`): fly the ring as he
    /// did, building past the cache's cap, then hold one camera still. From the first frame that
    /// builds nothing (its view is whole), every frame must draw the same patches, build none and
    /// let none go, through and well past the cache's idle time.
    #[test]
    fn drums_a_still_camera_draws_the_same_patches_every_frame() {
        use crate::ship_gen::shell::Cutaway;
        use crate::ship_looks::ShipLooks;
        use humanity_core::det_math::{acos, asin, atan, sin_cos, tan};
        use humanity_core::surface_patches::PatchCache;
        let drums = Drums::load(&data_dir()).expect("data/ship/drums.ron parses");
        let d = GenData::load(&data_dir()).expect("the generator's data loads");
        let looks = ShipLooks::load(&data_dir()).expect("looks.ron");
        let shared = crate::ring_plots::SharedPlaces::load(&data_dir()).expect("shared_places.ron");
        let order = &d.orders.iter().find(|(id, _)| *id == drums.world_ship).expect("the world ship's order").1;
        let plan = generate(&drums.world_ship, order, &d.rules, &d.bow);
        let floor = crate::ring_plots::floor_of(&plan, &d.rules, &shared, &crate::home_cells::Homes::load(&data_dir()).expect("homes.ron")).expect("the world ship has a floor");
        let shell = drums.shell_of(&plan, Cutaway::Whole, &order.hull_material, &looks, true, DVec3::ZERO);
        // His screen: 1440 pixels high under a 70 degree view, 16:9.
        let fov = 70f64.to_radians();
        let params = drums.patches.select_params(1440.0 / fov);
        let keep = drums.patches.cache_params(true);
        let half = atan(tan(fov / 2.0).hypot(tan(fov / 2.0) * 16.0 / 9.0));
        let mut cache: PatchCache<()> = PatchCache::default();
        let run = |cache: &mut PatchCache<()>, keep: &CacheParams, cam: DVec3, look: DVec3| {
            let look = look.normalize();
            // The view as a cone round the look, as wide as the screen's corners.
            let visible = |c: DVec3, r: f64| {
                let to = c - cam;
                let dist = to.length();
                dist <= r || acos((to.dot(look) / dist).clamp(-1.0, 1.0)) <= half + asin((r / dist).min(1.0))
            };
            // A frame's builds: as many as the selection asks for (the engine's 2 ms build anything
            // from a few to its 48 requests).
            cache.step(&shell, &|_| cam, &|_, c, r| visible(c, r), &params, keep, &mut |_| true, &mut |_, _| Some(()), &mut |_| {})
        };
        // In the plan's metres, the ring's axis along x at zero; his home is at the bottom, so up is +y.
        let rp = &plan.rings[0];
        // Flying round: along the ring and up toward the axis, a few frames at each of twelve places.
        for k in 0..12 {
            let turn = k as f64 * 0.5;
            let (s, c) = sin_cos(turn);
            let lift = 0.15 + 0.06 * (k % 12) as f64;
            let cam = DVec3::new(floor.origin_x + ((k * 5 % 12) as f64 - 6.0) * (rp.x1 - rp.x0) / 14.0, -rp.radius_m * (1.0 - lift) * c, rp.radius_m * (1.0 - lift) * s);
            for _ in 0..20 {
                run(&mut cache, &keep, cam, DVec3::new(0.3, c, -s) + DVec3::new(0.0, s, c));
            }
        }
        // Now a cache too small for the flight, which must let go: the shipped cap held it all from
        // 2026-12-22, when long thin surfaces began to split along their length (until then these
        // twelve places filled it), and a cache with room to spare never shows the flicker.
        let full = cache.built.len();
        let keep = CacheParams { cap: full / 2, ..keep };
        assert!(full > 1000, "the flight built the ship ({full} patches)");
        // Sitting still 60 m over his home, looking along the ring and a little up at the far side.
        let cam = floor.to_plan(DVec3::new(17.0, 60.0, 27.0));
        let look = DVec3::new(0.0, 0.35, 1.0);
        let frames: Vec<_> = (0..(3 * keep.idle_frames as usize)).map(|_| run(&mut cache, &keep, cam, look)).collect();
        let whole = frames.iter().position(|f| f.builds == 0).expect("the still camera's view is built");
        assert!(whole < keep.idle_frames as usize / 2, "the view was whole in {whole} frames");
        assert!(frames.iter().any(|f| f.let_go > 0), "the cache was past its cap and let the flight's patches go");
        let first = &frames[whole];
        assert!(first.sel.draws.len() > 100, "the ship is drawn ({} patches)", first.sel.draws.len());
        for (n, f) in frames.iter().enumerate().skip(whole) {
            assert_eq!((f.builds, f.sel.draws == first.sel.draws), (0, true), "frame {n} of the still camera built {} patches and drew {} against {} (let {} go)", f.builds, f.sel.draws.len(), first.sel.draws.len(), f.let_go);
        }
    }
    /// THE MEMORY ITS PATCHES TAKE, held to a budget (2026-12-26). In the town square Light read 1.1 GB: the disc's dishes were drawn
    /// up to a thousand times over (BUG-NEW-28), and nothing had said that the ship's plates had outgrown the 120 MB they were
    /// planned with. So, with every mesh as large as it is: a view on Main Street by home 1 takes no more than `VIEW_MB`; once
    /// round there stays kept, so the second turn builds nothing; and after flying round the ring no more than `KEPT_MB` is kept.
    /// Seen red with the dishes as they were: 370 MB in one view, 836 kept. Now 80 and 194.
    #[test]
    fn drums_the_patches_keep_to_their_memory() {
        use crate::ship_gen::shell::Cutaway;
        use crate::ship_looks::ShipLooks;
        use humanity_core::det_math::{acos, asin, atan, sin_cos, tan};
        use humanity_core::surface_patches::{PatchCache, PatchSurface};
        const VIEW_MB: f64 = 110.0;
        const KEPT_MB: f64 = 260.0;
        let drums = Drums::load(&data_dir()).expect("data/ship/drums.ron parses");
        let d = GenData::load(&data_dir()).expect("the generator's data loads");
        let looks = ShipLooks::load(&data_dir()).expect("looks.ron");
        let shared = crate::ring_plots::SharedPlaces::load(&data_dir()).expect("shared_places.ron");
        let order = &d.orders.iter().find(|(id, _)| *id == drums.world_ship).expect("the world ship's order").1;
        let plan = generate(&drums.world_ship, order, &d.rules, &d.bow);
        let floor = crate::ring_plots::floor_of(&plan, &d.rules, &shared, &crate::home_cells::Homes::load(&data_dir()).expect("homes.ron")).expect("the world ship has a floor");
        let shell = drums.shell_of(&plan, Cutaway::Whole, &order.hull_material, &looks, true, DVec3::ZERO);
        let fov = 75f64.to_radians();
        let params = drums.patches.select_params(1440.0 / fov);
        let half = atan(tan(fov / 2.0).hypot(tan(fov / 2.0) * 16.0 / 9.0));
        // What is turned away from may go at once, so that what stays, stays by the cache's cap alone.
        let keep = CacheParams { idle_frames: 3, ..drums.patches.cache_params(true) };
        let mut cache: PatchCache<u64> = PatchCache::default();
        let run = |cache: &mut PatchCache<u64>, cam: DVec3, look: DVec3| {
            let look = look.normalize();
            let visible = |c: DVec3, r: f64| {
                let to = c - cam;
                let dist = to.length();
                dist <= r || acos((to.dot(look) / dist).clamp(-1.0, 1.0)) <= half + asin((r / dist).min(1.0))
            };
            let mut mesh = |k: &humanity_core::surface_patches::PatchKey, _: Option<u64>| {
                shell.patch_mesh(k).map(|m| (m.vertices.len() * std::mem::size_of::<humanity_core::vertex::Vertex>() + m.indices.len() * 4) as u64)
            };
            cache.step(&shell, &|_| cam, &|_, c, r| visible(c, r), &params, &keep, &mut |_| true, &mut mesh, &mut |_| {})
        };
        let settle = |cache: &mut PatchCache<u64>, cam: DVec3, look: DVec3| {
            let mut builds = 0;
            for _ in 0..400 {
                let f = run(cache, cam, look);
                if f.builds == 0 {
                    let view: u64 = f.sel.draws.iter().chain(&f.sel.split).filter_map(|k| cache.built.get(k)).map(|k| k.item).sum();
                    return (builds, view, f.sel.draws.iter().filter(|k| shell.draws(k)).count());
                }
                builds += f.builds;
            }
            panic!("the view from {cam} never settles");
        };
        let eye = DVec3::new(20.0, 1.7, -5.75);
        let cam = floor.to_plan(eye);
        let ways: Vec<DVec3> = (0..8).map(|k| sin_cos(k as f64 * std::f64::consts::FRAC_PI_4)).map(|(s, c)| floor.to_plan(eye + DVec3::new(s, 0.03, c)) - cam).collect();
        let first: Vec<_> = ways.iter().map(|w| settle(&mut cache, cam, *w)).collect();
        let held = |cache: &PatchCache<u64>| cache.built.values().map(|k| k.item).sum::<u64>() as f64 / 1e6;
        let turn = held(&cache);
        let again: usize = ways.iter().map(|w| settle(&mut cache, cam, *w).0).sum();
        // Round the ring as in the still camera's test, higher and lower, then back in the street.
        let rp = &plan.rings[0];
        for k in 0..12 {
            let (s, c) = sin_cos(k as f64 * 0.5);
            let lift = 0.15 + 0.06 * k as f64;
            let at = DVec3::new(floor.origin_x + ((k * 5 % 12) as f64 - 6.0) * (rp.x1 - rp.x0) / 14.0, -rp.radius_m * (1.0 - lift) * c, rp.radius_m * (1.0 - lift) * s);
            for _ in 0..20 {
                run(&mut cache, at, DVec3::new(0.3, c, -s) + DVec3::new(0.0, s, c));
            }
        }
        settle(&mut cache, cam, ways[0]);
        for _ in 0..5 {
            run(&mut cache, cam, ways[0]);
        }
        let flown = held(&cache);
        let views: Vec<String> = first.iter().map(|(n, b, drawn)| format!("{drawn} drawn {:.0} MB ({n} built)", *b as f64 / 1e6)).collect();
        let said = format!("each way {views:?}; once round {turn:.0} MB; round again built {again}; after the flight {flown:.0} MB in {} patches", cache.built.len());
        let most = first.iter().map(|(_, b, _)| *b).max().unwrap_or(0) as f64 / 1e6;
        assert!(most > 0.0 && most <= VIEW_MB, "one view takes {most:.0} MB of {VIEW_MB}: {said}");
        assert_eq!(again, 0, "a turn on the spot is not kept: {said}");
        assert!(flown <= KEPT_MB, "{flown:.0} MB kept of {KEPT_MB}: {said}");
    }
    /// THE ROOF OVERHEAD IS WHOLE WITHIN SECONDS (2026-12-21, the roof rung's rig pictures: turning
    /// from the bow to look round the ring, the deep arches overhead ended in mid-air, cut off at a
    /// patch's edge, 8 seconds after the turn). Nothing stands in for a patch of members until it is
    /// built, yet they took their turn among the finer patches of glass, floor and hull already on
    /// screen, and half of the 3,000 built ahead of the last of them were finer glass. So: standing
    /// on Main Street, from nothing built, at 4 patches a frame, every roof member patch that the
    /// settled view draws within 150 m of the eye is drawn within 90 frames, 3 seconds at 30 a
    /// second. Seen red 2026-12-21 at 841 frames, and at 751 with only the empty coarse patches no
    /// longer waited for; 59 with the missing patches built first.
    #[test]
    fn drums_the_roof_near_the_eye_is_drawn_within_seconds() {
        use crate::ship_gen::shell::{Cutaway, SurfaceShape};
        use crate::ship_looks::ShipLooks;
        use humanity_core::det_math::{acos, asin, atan, tan};
        use humanity_core::surface_patches::{PatchCache, PatchKey, PatchSurface};
        let drums = Drums::load(&data_dir()).expect("data/ship/drums.ron parses");
        let d = GenData::load(&data_dir()).expect("the generator's data loads");
        let looks = ShipLooks::load(&data_dir()).expect("looks.ron");
        let shared = crate::ring_plots::SharedPlaces::load(&data_dir()).expect("shared_places.ron");
        let order = &d.orders.iter().find(|(id, _)| *id == drums.world_ship).expect("the world ship's order").1;
        let plan = generate(&drums.world_ship, order, &d.rules, &d.bow);
        let floor = crate::ring_plots::floor_of(&plan, &d.rules, &shared, &crate::home_cells::Homes::load(&data_dir()).expect("homes.ron")).expect("the world ship has a floor");
        let shell = drums.shell_of(&plan, Cutaway::Whole, &order.hull_material, &looks, true, DVec3::ZERO);
        let fov = 90f64.to_radians();
        let params = drums.patches.select_params(1440.0 / fov);
        let keep = drums.patches.cache_params(true);
        let half = atan(tan(fov / 2.0).hypot(tan(fov / 2.0) * 16.0 / 9.0));
        // On Main Street, looking round the ring and 20 degrees up (the rig's roof-across-ring).
        let (cam, look) = (floor.to_plan(DVec3::new(-310.0, 1.8, -4.0)), DVec3::new(0.0, 0.343, -0.939).normalize());
        let visible = |c: DVec3, r: f64| {
            let to = c - cam;
            let dist = to.length();
            dist <= r || acos((to.dot(look) / dist).clamp(-1.0, 1.0)) <= half + asin((r / dist).min(1.0))
        };
        let step = |cache: &mut PatchCache<()>, per_frame: usize| {
            cache.step(&shell, &|_| cam, &|_, c, r| visible(c, r), &params, &keep, &mut |b| b < per_frame, &mut |_, _| Some(()), &mut |_| {})
        };
        let near = |k: &PatchKey| {
            let member = shell.patch_rect(k).is_some_and(|(s, ..)| matches!(shell.surfaces[s].shape, SurfaceShape::Members { .. }));
            let (c, r) = shell.bound(k);
            member && shell.draws(k) && (c - cam).length() - r < 150.0
        };
        let mut settled: PatchCache<()> = PatchCache::default();
        let whole = (0..2000).map(|_| step(&mut settled, usize::MAX)).find(|f| f.builds == 0).expect("the view settles");
        let want: Vec<PatchKey> = whole.sel.draws.iter().copied().filter(|k| near(k)).collect();
        assert!(want.len() > 20, "{} roof member patches near the eye", want.len());
        let mut cache: PatchCache<()> = PatchCache::default();
        let mut drawn = 0;
        let frames = (1..=2000)
            .find(|_| {
                let f = step(&mut cache, 4);
                drawn = want.iter().filter(|k| cache.built.contains_key(k) && f.sel.draws.contains(k)).count();
                drawn == want.len()
            })
            .unwrap_or(usize::MAX);
        println!("the {} roof member patches near the eye took {frames} frames to draw", want.len());
        assert!(frames <= 90, "the {} roof member patches near the eye took {frames} frames to draw", want.len());
    }
}
