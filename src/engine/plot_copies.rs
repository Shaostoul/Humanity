//! THE HOMES THAT STAND ON THE FAR PLOTS (ship generator rung 3c, 2026-12-22,
//! docs/design/ship-generator.md section 9): past the dozen homes drawn as themselves, every plot near
//! enough stands its own home, with walls and a roof, on the picture of it the ring's floor shows
//! (engine/far_plots.rs).
//!
//! WHAT RUNS WHERE. The worker that bakes the pictures also makes each design's pieces (`make`; the
//! geometry is `humanity_ship::plot_copies`). The
//! frame that finds them ready uploads them, once a bake (`take`). Each frame after that chooses which
//! cells stand, whole or plain, inside the view, and hands the renderer one list of placements
//! (`place`, renderer/copies.rs): a few thousand cells looked at, one draw a piece. The trees of the
//! gardens near enough go with the near gardens' far trees, a picture each (`Grove`,
//! plot_gardens.rs `draw_impostors`, renderer/plant_impostors.rs); of the few nearest
//! (`COPY_PLANTS_M`), every plant stands itself, the far level's meshes laid on the home's own ground.
//!
//! THE STREETS' LAMP POSTS near you ride the same list (rung 3g, 2026-12-23; `Posts`,
//! `humanity_ship::street_lamps`): their light is the shader's own and has no end.
//!
//! THE FENCE round the herds' grass rides it too (engine/pasture.rs), and THE HOUSE NUMBERS by the gates
//! (engine/house_signs.rs).
//!
//! BUDGET (stated before it was built): under 0.25 ms of graphics time a frame (the design's), under
//! 0.15 ms of processor time (the four parts of `cpu.standing`), at most 1.3 MB of meshes a
//! design of house (seven stand, 6.5 MB in all: the homestead's five, the park's and the commons') and
//! 48 bytes a home; nothing sent, saved or kept across runs. The nearest gardens' plants: at most
//! 0.5 ms of graphics time beside your own street (some six gardens), and no meshes of their own.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use glam::{Quat, Vec3};
use humanity_core::vertex::Vertex;
use humanity_ship::plot_bake::{Ground, Lamp, Walls};
use humanity_ship::floor::Pose;
use humanity_ship::gardens::GardenPlan;
use humanity_ship::home_structure::ShellPart;
use humanity_ship::home_variety::Finishing;
use humanity_ship::plot_copies::{fading_at, fence_pieces, flower_pieces, lit, pieces, roof_pieces, tint_at, without, Cells, Detail, Piece, Site, Skin};
use humanity_ship::plot_floor::{Picture, PlotFloor};
use humanity_ship::ring_plots;
use humanity_ship::ship_gen::{GenRules, ShipPlan};
use humanity_ship::ship_structure::HomeDesign;
use humanity_ship::street_lamps::{post_meshes, Post};
use humanity_ship::wall_paintings::BareWall;

use crate::engine::far_plots::{self, Worn};
use crate::engine::home_meshes::{roof_frame_rgba, GLASS_ROOF_LOOK};
use crate::engine::pasture::Seen;
use crate::engine::plot_gardens::{self, Level};
use crate::engine::state::EngineState;
use crate::engine::wall_art;
use crate::renderer::copies::{CopyDraw, CopyInstance};
use crate::renderer::mesh::Mesh;
use crate::renderer::RenderObject;

/// How far a home reaches from the middle of its plot's floor, metres, for the view's cull: half the
/// diagonal of its 34 x 55 m, and its height.
const HOME_RADIUS_M: f64 = 34.0;

/// How finely a home's walls are looked at for what they keep a lamp's light from, squares a side (7 by
/// 11 cm each).
const WALLS_PX: u32 = 512;

/// Which drawing of a picture's home: the picture and its detail.
fn set_index(picture: usize, detail: Detail) -> usize {
    picture * Detail::ALL.len() + detail as usize
}

/// What the worker makes: every piece once, which of them each drawing is made of (`set_index`) and how
/// each is drawn there, and each ring's cells.
#[derive(Default)]
pub(crate) struct Made {
    pieces: Vec<Piece>,
    sets: Vec<Vec<(usize, Skin)>>,
    /// A ring's cells and its floor's radius.
    rings: Vec<(Cells, f64)>,
    /// The ground every home stands on, and each picture's gardens in the open, each with the corner of
    /// its room (`plot_gardens::room_corner`).
    site: Option<Site>,
    gardens: Vec<Vec<(plot_gardens::Garden, Vec3)>>,
    /// The bare walls of each picture's home, in the numbers it is stood by, for a painting.
    walls: Vec<Vec<BareWall>>,
}

/// Make the homes `names` (the pictures) stand as, in the walls, roofs and paint their pictures wear, on
/// the rings of `plan` whose tables are `floors`.
pub(crate) fn make(names: &[Picture], finishing: Option<&Finishing>, floors: &[PlotFloor], plan: &ShipPlan, rules: &GenRules, data_dir: &Path, media: &[humanity_systems::grow_machines::GrowMedium]) -> Made {
    let mut made = Made::default();
    let site = Site { along_m: rules.grid.cell_along_m as f32, around_m: rules.grid.cell_around_m as f32 };
    made.sets = vec![Vec::new(); set_index(names.len(), Detail::Whole)];
    let mut stand = |list: Vec<Piece>| -> Vec<usize> {
        let first = made.pieces.len();
        made.pieces.extend(list.into_iter().map(|p| site.stand(p)));
        (first..made.pieces.len()).collect()
    };
    // A design's shell is the same in every model home that has it, so it is made once a design, and each shape of roof
    // once a design; and its walls and lamps, which light its rooms at night. A design goes by where it
    // stands in memory: each is built in once.
    let mut shells: BTreeMap<(*const HomeDesign, Detail), Vec<usize>> = BTreeMap::new();
    // So is a hedge or a wall on its plot's edges, in place of the shell's boards there.
    let mut roofs: BTreeMap<(*const HomeDesign, &str), Vec<usize>> = BTreeMap::new();
    let mut fences: BTreeMap<(*const HomeDesign, &str), Vec<usize>> = BTreeMap::new();
    let mut flowers: BTreeMap<(*const HomeDesign, &str), Vec<usize>> = BTreeMap::new();
    let mut rooms: BTreeMap<*const HomeDesign, (Walls, Vec<Lamp>)> = BTreeMap::new();
    let ground = Ground { along_m: site.along_m, around_m: site.around_m };
    let mut parts = Vec::new();
    made.gardens = vec![Vec::new(); names.len()];
    made.walls = vec![Vec::new(); names.len()];
    for (n, name) in names.iter().enumerate() {
        let Some((design_id, design)) = far_plots::house(finishing, name) else { continue };
        let key: *const HomeDesign = design;
        let worn = Worn::of(finishing, name);
        made.walls[n] = design.body.bare_walls().into_iter().map(|w| BareWall { at: site.spot(w.at), ..w }).collect();
        // Each plan's beds and its trained rows' posts, where this house has its room.
        let mut timber = Vec::new();
        for (id, plan) in GardenPlan::for_plot(data_dir, &name.0, design_id, far_plots::garden(finishing, name)) {
            let Some(room) = design.body.zones.iter().find(|z| z.id == plan.zone) else { continue };
            let corner = Vec3::from(room.origin);
            let here = plot_gardens::plan_beds(data_dir, &id, media);
            let posts = plot_gardens::row_boxes(data_dir, &id).0;
            timber.extend(plot_gardens::bed_boxes(&here).into_iter().chain(posts).map(|(at, turn, size)| (corner + at, turn, size)));
            // What grows under glass is on the picture, seen through the roof.
            if room.room_type.as_deref() != Some("hydroponics") {
                made.gardens[n].push((id, corner));
            }
        }
        let (vertices, indices) = plot_gardens::box_mesh(&timber);
        // The beds' sides alone: their crops are on the picture, which a soil bed's top would hide.
        let beds = (!indices.is_empty()).then(|| Piece { part: ShellPart::Fixed, skin: Skin::Solid(plot_gardens::boards_colour(data_dir)), vertices, indices });
        let beds = beds.map(|p| without(p, |t| t.iter().all(|v| v.normal[1] > 0.9)));
        let (walls, lamps) = &*rooms.entry(key).or_insert_with(|| {
            let shell = design.body.bake_shell(&[], true);
            (Walls::of(&far_plots::shell_sheets(&shell, &[], &Worn::default()), ground, WALLS_PX), far_plots::lamps(&design.body, Vec3::ZERO))
        });
        let lit = |p: Piece| lit(p, lamps, walls);
        let beds = stand(beds.map(lit).into_iter().collect());
        let roof = worn.roof().map(|shape| &*roofs.entry((key, shape.id.as_str())).or_insert_with(|| stand(roof_pieces(&design.body, shape).into_iter().map(lit).collect())));
        let fence = worn.fence().map(|shape| &*fences.entry((key, shape.id.as_str())).or_insert_with(|| stand(fence_pieces(&design.body, shape).into_iter().map(lit).collect())));
        let boxes = worn.flowers().map(|row| &*flowers.entry((key, row.id.as_str())).or_insert_with(|| stand(flower_pieces(&design.body, row).into_iter().map(lit).collect())));
        let more: Vec<usize> = roof.into_iter().chain(fence).flatten().chain(&beds).copied().collect();
        for detail in Detail::ALL {
            let shell = shells.entry((key, detail)).or_insert_with(|| stand(pieces(&design.body, detail).into_iter().map(lit).collect()));
            let boxes = boxes.filter(|_| detail == Detail::Whole).into_iter().flatten().copied();
            parts.push((set_index(n, detail), shell.clone(), more.iter().copied().chain(boxes).collect::<Vec<_>>()));
        }
    }
    for (set, shell, more) in parts {
        let worn = Worn::of(finishing, &names[set / set_index(1, Detail::Whole)]);
        let boards = worn.fence().is_none();
        let shell = shell.into_iter().filter(|p| boards || made.pieces[*p].part != ShellPart::Fence);
        made.sets[set] = shell.chain(more).map(|p| (p, made.pieces[p].worn(|part| Some(worn.colour(part)?.0)))).collect();
    }
    made.site = Some(site);
    made.rings = plan.rings.iter().zip(floors).map(|(r, f)| (Cells::new(r, rules, f), r.grid.radius_m)).collect();
    made
}

/// The homes' memory between frames (`FarPlots::copies`).
#[derive(Default)]
pub(crate) struct PlotCopies {
    // reuse: site: the pieces' meshes and the rings' cells, of the same bake as the pictures they stand
    // on (`FarPlots::made_from`): made again whenever those are, and with the switch off as often.
    /// Each drawing's pieces (`set_index`): mesh, material and whether it is glass.
    sets: Vec<Vec<(usize, usize, bool)>>,
    rings: Vec<(Cells, f64)>,
    pub site: Option<Site>,
    pub gardens: Vec<Vec<(plot_gardens::Garden, Vec3)>>,
    walls: Vec<Vec<BareWall>>,
    /// This frame's gardens whose trees stand (`place`).
    pub groves: Vec<Grove>,
    /// The meshes' memory, bytes.
    pub bytes: u64,
    /// Every mesh slot ever taken, for the next bake to fill again.
    slots: Vec<usize>,
    /// A material a skin.
    materials: HashMap<String, usize>,
    /// This frame's placements a drawing, its memory kept.
    groups: Vec<Vec<CopyInstance>>,
    /// The streets' lamp posts.
    posts: Option<Posts>,
    /// The fence round the herds' grass.
    fence: crate::engine::pasture::Drawn,
    /// The house numbers by the gates.
    signs: crate::engine::house_signs::Drawn,
    /// Whether the ship was drawn this frame in its own look, so its homes stand (`zone_view::push`).
    pub ship_drawn: bool,
    pub report: CopiesReport,
}

/// The lamp post as it is drawn: made from this file's `post` in this paint, its pole and shade, and the
/// light under the shade glowing as far as the lamps are up.
struct Posts {
    post: Post,
    paint: ([f32; 3], f32),
    meshes: [usize; 2],
    materials: [usize; 2],
    lit: f32,
}

/// The colour of a lamp's light where you look into it: nearly white, whatever it paints the ground.
const LAMP_GLASS: [f32; 4] = [1.0, 0.92, 0.78, 1.0];

impl Posts {
    /// The post for this file, made again when the file has changed; its glow follows `lit`.
    fn ready(have: &mut Option<Posts>, renderer: &mut crate::renderer::Renderer, post: &Post, paint: ([f32; 3], f32), lit: f32) {
        let ([r, g, b], rough) = paint;
        let same = have.as_ref().is_some_and(|p| p.post == *post && p.paint == paint);
        if !same {
            let made = post_meshes(post).map(|(v, i)| Mesh::from_vertices(&renderer.device, &v, &i));
            let (meshes, materials) = match have.take() {
                Some(p) => {
                    made.into_iter().zip(p.meshes).for_each(|(m, slot)| renderer.replace_mesh(slot, m));
                    renderer.update_material_full(p.materials[0], [r, g, b, 1.0], 0.0, rough, 1.0, 0.0);
                    (p.meshes, p.materials)
                }
                None => (made.map(|m| renderer.add_mesh(m)), [renderer.add_material_full([r, g, b, 1.0], 0.0, rough, 1.0, 0.0), renderer.add_material_full(LAMP_GLASS, 0.0, 0.5, 1.0, 0.0)]),
            };
            *have = Some(Posts { post: post.clone(), paint, meshes, materials, lit: -1.0 });
        }
        if let Some(p) = have.as_mut().filter(|p| p.lit != lit) {
            renderer.update_material_full(p.materials[1], LAMP_GLASS, 0.0, 0.5, 1.0, p.post.glow * lit);
            p.lit = lit;
        }
    }
}

/// One far garden that stands this frame: its picture's number, the foot and the turn its home stands at
/// (render space), and the dissolve of its plants themselves and of its trees' pictures, each None while
/// it isn't drawn (`plot_gardens::copy_levels_at`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Grove {
    pub picture: usize,
    pub foot: Vec3,
    pub turn: Quat,
    pub plants: Option<f32>,
    pub trees: Option<f32>,
}

/// What the last frame stood, for the probe report.
#[derive(Default, Clone, Copy, PartialEq)]
pub(crate) struct CopiesReport {
    pub whole: usize,
    pub barless: usize,
    pub plain: usize,
    pub draws: usize,
    pub triangles: usize,
    pub groves: usize,
    pub posts: usize,
    pub panels: usize,
    pub signs: usize,
    /// How many gardens' plants stand themselves, and their triangles.
    pub planted: usize,
    pub plant_triangles: usize,
    pub place_ms: f64,
}

pub(crate) fn probe_json(c: &PlotCopies) -> serde_json::Value {
    let r = &c.report;
    serde_json::json!({ "whole": r.whole, "barless": r.barless, "plain": r.plain, "draws": r.draws, "triangles": r.triangles, "groves": r.groves, "planted": r.planted, "plant_triangles": r.plant_triangles, "posts": r.posts, "fence_panels": r.panels, "house_signs": r.signs, "place_ms": r.place_ms, "meshes": c.slots.len(), "vram_bytes": c.bytes })
}

/// A material's `params2` where a copy's texture coordinates are not places but the light its lamps send each
/// corner (`humanity_ship::plot_copies::lit`). The shader reads them so by this mark alone.
const LIT_CORNERS: [f32; 4] = [0.0, 0.0, 1.0, 0.0];

/// A skin's look, as the near homes' same part is drawn (engine/home_meshes.rs
/// `apply_homestead_meshes`): colour, metallic, roughness, material type, emissive.
fn look(skin: &Skin) -> ([f32; 4], f32, f32, f32, f32) {
    let (met, rough, glow) = GLASS_ROOF_LOOK;
    match *skin {
        Skin::Solid([r, g, b]) => ([r, g, b, 1.0], 0.1, 0.7, 0.0, 0.0),
        // The bars a far pane carries ride where a pane has no use for a metal's share (the shader's
        // `pane_bars`).
        Skin::GlassWall(c, bars) => (c, bars, 0.1, 1.0, 0.0),
        Skin::GlassRoof(c, bars) => (c, met.max(bars), rough, humanity_ship::home_structure::GLASS_ROOF_TYPE as f32, glow),
        Skin::RoofBars => (roof_frame_rgba(), 0.0, 0.55, 1.0, 0.0),
        Skin::Window => {
            let [r, g, b] = humanity_ship::plot_copies::WINDOW_RGB;
            ([r, g, b, 1.0], 0.0, 0.3, 0.0, 0.0)
        }
    }
}

impl PlotCopies {
    /// Take what the worker made: its meshes uploaded into the slots of the last bake's.
    pub(crate) fn take(&mut self, renderer: &mut crate::renderer::Renderer, made: Made) {
        self.bytes = 0;
        for (n, p) in made.pieces.iter().enumerate() {
            let mesh = Mesh::from_vertices(&renderer.device, &p.vertices, &p.indices);
            self.bytes += (p.vertices.len() * std::mem::size_of::<Vertex>() + p.indices.len() * 4) as u64;
            match self.slots.get(n) {
                Some(&s) => renderer.replace_mesh(s, mesh),
                None => self.slots.push(renderer.add_mesh(mesh)),
            }
        }
        let (slots, materials) = (&self.slots, &mut self.materials);
        let mut drawn = |&(piece, skin): &(usize, Skin)| {
            let material = *materials.entry(format!("{skin:?}")).or_insert_with(|| {
                let (rgba, metallic, rough, kind, glow) = look(&skin);
                let m = renderer.add_material_full(rgba, metallic, rough, kind, glow);
                if !skin.see_through() {
                    renderer.update_material_params2(m, LIT_CORNERS);
                }
                m
            });
            (slots[piece], material, skin.see_through())
        };
        self.sets = made.sets.iter().map(|set| set.iter().map(&mut drawn).collect()).collect();
        // The slots this bake has no use for hold nothing.
        for &s in self.slots.iter().skip(made.pieces.len()) {
            renderer.replace_mesh(s, Mesh::placeholder(&renderer.device));
        }
        self.rings = made.rings;
        self.site = made.site;
        self.gardens = made.gardens;
        self.walls = made.walls;
    }
}

/// Choose what stands this frame and hand it to the renderer (frame_world_passes, before the scene
/// pass, in render space): nothing while the ship is not drawn, the Maps page looks at it from its
/// own camera, a home is looked at by itself (engine/home_look.rs `by_itself`), or the showcase pin `standing_homes` is "0".
/// `under` the deck (engine/closed_rooms.rs) only what the home's pipes carry, for its pod has some.
///
/// THE ORDER. A hidden pixel costs nothing when what hides it is drawn first. The ship's floor and
/// frame lie behind all that stands on them, so `ship` (its place in `solids`, the scene's list) goes to
/// the end, and the far homes, nearest first, between the rest and it.
pub(crate) fn place(state: &mut EngineState, solids: &mut Vec<RenderObject>, ship: std::ops::Range<usize>, under: bool) {
    // Five parts one after another, so that they add up (the row "Homes, lawns and lamp posts" of the Performance page).
    let which = humanity_core::frame_costs::stage("cpu.standing.which");
    let start = std::time::Instant::now();
    solids[ship.start..].rotate_left(ship.len());
    gpu!(state).renderer.copies.before = solids.len() - ship.len();
    let home = state.home_frame();
    // From each ring, which turn: the first is the one whose homes this game draws whole.
    let ways: Vec<Pose> = (0..state.zone_view.far.copies.rings.len().max(1)).map(|n| crate::engine::zone_view::plan_to_render(state, Some(n)).unwrap_or(Pose::NONE)).collect();
    let proj = humanity_terrain::celestial_projection::celestial_projection_f64(state.camera.fov_degrees.max(1.0) as f64, state.camera.aspect.max(0.01) as f64);
    let view = humanity_terrain::planet_chunks::FrustumPlanes::from_view_proj(&(proj * state.camera.view_matrix().as_dmat4()));
    let views: Vec<_> = ways.iter().map(|w| view.into_local(w.turn, w.off)).collect();
    let camera = state.camera.seen_from().as_dvec3();
    let seen: Vec<Seen> = ways.iter().zip(&views).map(|(&to_render, view)| Seen { eye: to_render.back().point(camera), view, to_render }).collect();
    // Nor any of it round the figure of the Characters screen, which stands in the hidden home.
    let maps = state.gui_state.tools.maps.was_open || state.gui_state.build.showroom_active;
    let alone = crate::engine::home_look::by_itself(&state.gui_state);
    let detail = crate::engine::zone_view::detail(state);
    // The homes this game draws whole, which stand on the first ring.
    let around = state.zone_view.far.copies.rings.first().map_or(0, |(cells, _)| cells.around());
    let whole = state.gui_state.build.ship_structure.as_ref().map(|s| ring_plots::standing_cells(s, 0, around)).unwrap_or_default();
    let days = crate::engine::marks::days(state);
    let zv = &mut state.zone_view;
    let drawn = std::mem::take(&mut zv.far.copies.ship_drawn);
    let renderer = &mut gpu!(state).renderer;
    zv.far.copies.groves.clear();
    let world = zv.world_rings().filter(|_| drawn && !maps && !alone && !renderer.copies.off);
    drop(which);
    let lawns = humanity_core::frame_costs::stage("cpu.standing.lawns");
    // The dry-stone walls' stones near the eye, and the lawns' grass and flowers, go in the same list, and first: they
    // are nearer than any far home. A home looked at by itself has them too.
    let (mut placed, mut draws) = (Vec::new(), Vec::new());
    if !maps {
        // The beads in the home's clear pipes.
        crate::engine::clear_pipes::place(&state.clear_vessels.pipes, &mut placed, &mut draws);
    }
    if !maps && !under {
        let (back, view) = (ways[0].back(), &views[0]);
        let in_view = |p: Vec3, radius: f32| view.sphere_visible(back.point(p.as_dvec3()), radius as f64);
        crate::engine::stones::place(state.camera.seen_from(), &|p| home.standing_at(p), &in_view, renderer, &mut placed, &mut draws);
        state.marks.living.place(renderer, zv.lamps_lit, &mut placed, &mut draws);
        crate::engine::lawns::place(state.camera.seen_from(), &|p| home.standing_at(p), &in_view, renderer, &mut placed, &mut draws);
        crate::engine::animals::place(&state.animals, &|p| home.standing_at(p), &in_view, &mut placed, &mut draws);
    }
    let near = draws.len();
    drop(lawns);
    let homes = humanity_core::frame_costs::stage("cpu.standing.homes");
    let Some((rings, reach)) = world else {
        renderer.set_copies(&placed, draws);
        zv.far.copies.report = CopiesReport::default();
        return;
    };
    let (lamps, lit, fence, signs) = (zv.world_lamps(), zv.lamps_lit, zv.world_fence(), zv.world_signs());
    let c = &mut zv.far.copies;
    state.gui_state.world.homes_reach = Some(reach);
    let reach = reach.times(detail);
    c.groups.iter_mut().for_each(Vec::clear);
    c.groups.resize_with(c.sets.len(), Vec::new);
    let mut report = CopiesReport::default();
    let pictures = !renderer.plant_impostors.off;
    let mut painted = Vec::new();
    for (n, (floor_m, (cells, radius))) in rings.iter().zip(&c.rings).enumerate() {
        if (floor_m - radius).abs() > 0.5 {
            continue;
        }
        let Some(seen) = seen.get(n) else { continue };
        cells.near(seen.eye, reach.plain_m, |s| {
            if (n == 0 && whole.contains(&s.cell)) || !seen.view.sphere_visible(s.middle, HOME_RADIUS_M) {
                return;
            }
            let (at, turned) = seen.placed(s.foot, s.turn);
            if let Some(walls) = c.walls.get(s.picture).filter(|_| s.from_eye_m < wall_art::FAR_M) {
                painted.push(wall_art::Copied { cell: (n as u64, s.cell.0, s.cell.1), walls, at, turn: turned, from_eye_m: s.from_eye_m });
            }
            if let Some(ends) = reach.trees(s.from_eye_m) {
                let mut g = Grove { picture: s.picture, foot: at, turn: turned, plants: None, trees: None };
                for (level, fade) in plot_gardens::copy_levels_at(s.outside_m as f32, pictures).into_iter().flatten() {
                    match level {
                        Level::Picture => g.trees = Some(if fade == 0.0 { ends } else { fade }),
                        _ => g.plants = Some(fade),
                    }
                }
                c.groves.push(g);
            }
            for (detail, fade) in reach.shown(s.from_eye_m).into_iter().flatten() {
                if let Some(g) = c.groups.get_mut(set_index(s.picture, detail)) {
                    g.push(CopyInstance::new(at, turned, tint_at(s.tone, s.from_eye_m), fade));
                    match detail {
                        Detail::Whole => report.whole += 1,
                        Detail::Barless => report.barless += 1,
                        Detail::Plain => report.plain += 1,
                    }
                }
            }
        });
    }
    // The paintings on the walls of the halls and homes near you, and on the copies', unless surface marks are off.
    if state.marks.pin.as_deref().unwrap_or(&state.gui_state.prefs.settings.surface_marks) != "off" {
        let in_view = |p: Vec3, radius: f32| view.sphere_visible(p.as_dvec3(), f64::from(radius));
        let looks = wall_art::Seen { home: &home, eye: state.camera.seen_from(), in_view: &in_view, days, ship_rev: state.gui_state.build.ship_rev };
        let town = state.gui_state.build.ship_structure.as_ref().map(|s| (s, around));
        state.marks.paintings.place(renderer, town, &painted, &looks, &mut placed, &mut draws);
    }
    drop(painted);
    // The nearest gardens' plants, among the solids, before the ship.
    let mut plants = Vec::new();
    for g in &c.groves {
        let (Some(fade), Some(site)) = (g.plants, c.site) else { continue };
        for (garden, corner) in c.gardens.get(g.picture).into_iter().flatten() {
            let at = g.foot + g.turn * site.spot(*corner);
            for (mesh, material) in state.garden_draw.plants.slots_of(&plot_gardens::key(garden, true)).unwrap_or_default() {
                let Some(m) = renderer.meshes.get(mesh) else { continue };
                report.plant_triangles += m.index_count as usize / 3;
                plants.push(RenderObject { fade, position: at, rotation: g.turn, scale: Vec3::ONE, mesh, material });
            }
        }
        report.planted += 1;
    }
    let before = renderer.copies.before;
    renderer.copies.before += plants.len();
    solids.splice(before..before, plants);
    placed.reserve(report.whole + report.barless + report.plain);
    drop(homes);
    let posts = humanity_core::frame_costs::stage("cpu.standing.posts");
    // The streets' lamp posts, which stand before the homes.
    if let Some((lamps, paint, rings)) = lamps {
        let first = placed.len();
        Posts::ready(&mut c.posts, renderer, &lamps.post, paint, lit);
        for ((grid, floor), seen) in rings.iter().zip(&seen) {
            lamps.near(grid, floor, seen.eye, |s| {
                if !seen.view.sphere_visible(s.foot, f64::from(lamps.post.height_m) + 1.0) {
                    return;
                }
                if let Some(fade) = fading_at(s.from_eye_m, f64::from(lamps.post.drawn_m)) {
                    let (at, turned) = seen.stand(s.foot, s.angle);
                    placed.push(CopyInstance::new(at, turned, [1.0; 3], fade));
                }
            });
        }
        report.posts = placed.len() - first;
        if let Some(p) = c.posts.as_ref().filter(|_| report.posts > 0) {
            draws.extend((0..2).map(|n| CopyDraw { mesh: p.meshes[n], material: p.materials[n], at: first as u32..placed.len() as u32, see_through: false }));
        }
    }
    // The fence round the herds' grass.
    if let Some(fence) = fence {
        (report.panels, report.triangles) = c.fence.place(renderer, &fence, &seen, &mut placed, &mut draws);
    }
    // The house numbers, as the server wrote them down where it told of them.
    if let (Some(signs), Some(ship)) = (signs, state.gui_state.build.ship_structure.as_ref()) {
        let written = state.gui_state.homes.home_map.written();
        let triangles;
        (report.signs, triangles) = c.signs.place(renderer, &signs, &c.rings, &ship.rings, &seen, lit, written, &mut placed, &mut draws);
        report.triangles += triangles;
    }
    drop(posts);
    let _order = humanity_core::frame_costs::stage("cpu.standing.order");
    // Nearest first: the whole homes, the barless ones past them, then the plain, and each drawing's own by
    // how far off they stand (the glass is the same blend either way round, to within what a tint
    // changes).
    let far = |i: &CopyInstance| Vec3::new(i.pos_fade[0], i.pos_fade[1], i.pos_fade[2]).distance_squared(state.camera.seen_from());
    c.groups.iter_mut().for_each(|g| g.sort_unstable_by(|a, b| far(a).total_cmp(&far(b))));
    let sets = c.groups.len();
    let order = Detail::ALL.into_iter().flat_map(|d| (d as usize..sets).step_by(Detail::ALL.len()));
    for (group, set) in order.map(|n| (&c.groups[n], &c.sets[n])).filter(|(g, _)| !g.is_empty()) {
        let first = placed.len() as u32;
        placed.extend_from_slice(group);
        for &(mesh, material, see_through) in set {
            report.triangles += renderer.meshes.get(mesh).map_or(0, |m| m.index_count as usize / 3) * group.len();
            draws.push(CopyDraw { mesh, material, at: first..placed.len() as u32, see_through });
        }
    }
    (report.draws, report.groves) = (draws.len() - near, c.groves.len());
    renderer.set_copies(&placed, draws);
    report.place_ms = start.elapsed().as_secs_f64() * 1000.0;
    c.report = report;
}

/// EVERY PICTURE HAS A HOME TO STAND (2026-12-22), checked on the shipped files' one bake by
/// far_plots.rs's `far_plots_bake_every_garden_the_rings_show`: each picture the rings show stands
/// something in all its drawings, each never more than the one nearer the eye; the homesteads, which are most of
/// the ring, have walls, a roof and glass; the homes of different gardens are not all in one finish; and everything together keeps to its memory,
/// so much for each of the `houses` designs that stand. Seen red 2026-12-23 with one limit for them all,
/// set while the homesteads were one house: "12.7 MB of standing homes".
#[cfg(test)]
pub(crate) fn check_made(made: &Made, names: &[Picture], houses: usize, rings: usize) {
    assert_eq!((made.sets.len(), made.rings.len()), (set_index(names.len(), Detail::Whole), rings));
    let triangles = |set: &Vec<(usize, Skin)>| set.iter().map(|(p, _)| made.pieces[*p].indices.len() / 3).sum::<usize>();
    for (n, (kind, garden)) in names.iter().enumerate() {
        let [whole, barless, plain] = Detail::ALL.map(|d| &made.sets[set_index(n, d)]);
        eprintln!("{kind}/{garden:?}: {} triangles whole, {} without bars, {} plain", triangles(whole), triangles(barless), triangles(plain));
        // A town centre's place has a picture and no copies: it stands as itself, or it is seen from across the ring.
        if kind.starts_with("place:") {
            assert_eq!(triangles(whole), 0, "{kind}");
            continue;
        }
        // So has a meadow: grass and flowers, and nothing built on it.
        if humanity_ship::ship_structure::HomeDesign::built_in_ref(kind).is_some_and(|d| d.body.nothing_stands()) {
            assert_eq!(triangles(whole), 0, "{kind}");
            continue;
        }
        assert!(triangles(plain) > 0 && triangles(plain) <= triangles(barless) && triangles(barless) <= triangles(whole), "{kind}/{garden:?}");
        if kind == humanity_ship::ring_plots::PLOT_KIND {
            for set in [whole, barless, plain] {
                assert!(set.iter().any(|(_, s)| matches!(s, Skin::GlassWall(..))), "{kind}/{garden:?} has no glass wall");
                for part in [ShellPart::Fixed, ShellPart::Walls, ShellPart::Roof] {
                    assert!(set.iter().any(|(p, s)| made.pieces[*p].part == part && matches!(s, Skin::Solid(_))), "{kind}/{garden:?} has no {part:?}");
                }
            }
        }
    }
    let walls: std::collections::BTreeSet<String> = made
        .sets
        .iter()
        .flatten()
        .filter(|(p, _)| [ShellPart::Walls, ShellPart::Roof].contains(&made.pieces[*p].part))
        .map(|(_, s)| format!("{s:?}"))
        .collect();
    assert!(walls.len() >= 4, "walls and roofs in {} colours", walls.len());
    let bytes: usize = made.pieces.iter().map(|p| p.vertices.len() * std::mem::size_of::<Vertex>() + p.indices.len() * 4).sum();
    eprintln!("{} pieces of {houses} houses, {:.1} MB", made.pieces.len(), bytes as f64 / 1e6);
    assert!(bytes < houses * 1_300_000, "{:.1} MB of standing homes, {houses} houses", bytes as f64 / 1e6);
}

#[cfg(test)]
mod tests {
    /// ONLY A FAR HOME'S CORNERS ARE READ AS LIGHT (2026-12-25, BUG-796): a dry wall's stones and a pasture's
    /// fences are copies whose coordinates are metres, and read as nits they shone in the dark, each stone in a
    /// colour of its own. What carries such light is a plain colour with the mark; no other kind of material is asked.
    #[test]
    fn only_a_far_homes_corners_are_read_as_light() {
        use super::{look, LIT_CORNERS};
        use humanity_ship::plot_copies::Skin;
        let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/90-fragment-main.wgsl")).replace('\r', "");
        let reads = shader.find("max(vec3<f32>(in.uv.x, dot(in.uv, LAMP_GREEN), in.uv.y)").expect("the corners' light");
        let asked = shader[..reads].rfind("\n        if (").map(|at| shader[at..reads].lines().nth(1).unwrap_or("").trim()).expect("a condition");
        assert_eq!(asked, "if (material_type < 1.5 && material.params2.z > 0.5) {", "by the mark alone");
        assert!(LIT_CORNERS[2] > 0.5);
        for skin in [Skin::Solid([0.5; 3]), Skin::RoofBars, Skin::Window] {
            assert!(!skin.see_through() && look(&skin).3 < 1.5, "{skin:?} is one of the kinds the shader asks");
        }
    }

    /// EVERY HOME LAMP'S GREEN COMES BACK FROM ITS RED AND BLUE (2026-12-22): a far home's walls carry only
    /// those two (`humanity_ship::plot_copies::lit`), and the shader's `LAMP_GREEN` makes the third. A
    /// lamp that is no white (a green sign, a purple grow light) would come out grey here: give the
    /// walls a third number then. The lamps the shipped homes hang; one that stands only in a shared place (a
    /// camera's red one) is in no far home's walls.
    #[test]
    fn plot_copies_every_lamp_keeps_its_colour() {
        let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/90-fragment-main.wgsl"));
        let of = shader.split("const LAMP_GREEN: vec2<f32> = vec2<f32>(").nth(1).and_then(|t| t.split(')').next()).expect("LAMP_GREEN");
        let k: Vec<f32> = of.split(',').map(|v| v.trim().parse().expect("a number")).collect();
        let text = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/light_types.ron"));
        let homes = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/homes/shipped");
        let homes = std::fs::read_dir(homes).expect("the shipped homes").map(|f| f.expect("a file").path());
        let homes: String = homes.filter(|f| f.file_name().is_some_and(|n| n.to_string_lossy().starts_with("homestead"))).map(|f| std::fs::read_to_string(f).expect("a home")).collect();
        let mut seen = 0;
        for lamp in text.split("( id: ").skip(1) {
            let id = lamp.split(',').next().expect("its id");
            if !homes.contains(&format!("(type_id: {id}")) {
                continue;
            }
            let c: Vec<f32> = lamp.split("color: (").nth(1).expect("its colour").split(')').next().expect("a colour").split(',').map(|v| v.trim().parse().expect("a number")).collect();
            assert!((k[0] * c[0] + k[1] * c[2] - c[1]).abs() < 0.04, "a lamp of {c:?} would show {}", k[0] * c[0] + k[1] * c[2]);
            seen += 1;
        }
        assert!(seen >= 3, "only {seen} lamps read");
    }
}
