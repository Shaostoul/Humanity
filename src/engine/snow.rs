//! SNOW YOU SINK INTO (2026-12-26, docs/design/snow.md): on a planet where snow lies deep enough (engine/frame_ground_cover.rs says
//! how deep), the ground round you wears a surface of its own that high over it, in waves the wind left, and every foot presses a
//! hole into it that stays until new snow fills it or it thaws. Farther off, on walls, roofs and things, snow is the white that
//! 84-ground-cover.wgsl lays on whatever faces up. How it lies is engine/snow_field.rs; this places, keeps and draws its squares.
//! For the picture only, like the prints: each game works it out from the feet it sees, nothing is sent or saved.

use std::collections::HashMap;

use glam::{DVec3, Vec2};
use humanity_systems::construction::site::PlanetSite;

use crate::engine::frame_prelude::*;
use crate::engine::snow_field::{squares, surface, Holes, Made, SnowRules, SquareId, Under};

/// Its file under the data folder.
pub(crate) const FILE: &str = "weather/snow.ron";
/// Its colour, linear, as SNOW_ALBEDO in assets/shaders/pbr/84-ground-cover.wgsl.
const WHITE: [f32; 4] = [0.82, 0.86, 0.90, 1.0]; // theme-exempt: fresh snow, not UI
/// Seen from higher over the ground than this it has no surface, metres.
const SEEN_FROM_M: f32 = 150.0;
/// This far from where its squares are counted from they are counted anew, metres.
const NEW_PLACE_M: f64 = 1000.0;
/// So many squares are made in one frame at the most, the nearest first.
const MADE_A_FRAME: usize = 3;
/// New snow falls into the holes in helpings this deep, metres.
const HELPING_M: f32 = 0.005;

/// One square as it was made: nothing to draw where the ground is under water.
struct Square {
    drawn: Option<(usize, Vec3)>,
    under: Option<Under>,
    made: Made,
}

/// The snow round the player.
#[derive(Default)]
pub(crate) struct Snow {
    rules: Option<SnowRules>,
    /// The place its squares and holes are counted from.
    site: Option<PlanetSite>,
    holes: Holes,
    // reuse: site: a square is made again when a foot went into it or the snow grew; with reuse off, all of them in turn.
    squares: HashMap<SquareId, Square>,
    /// Meshes nobody uses now.
    free: Vec<usize>,
    material: Option<usize>,
    /// How deep the holes think it is.
    depth_m: f32,
    /// How finely the ground was drawn that the squares were made on.
    finest: u8,
    turn: usize,
}

impl Snow {
    /// Read the file again at the next frame (a save to it, engine/hot_reload_gates.rs).
    pub(crate) fn reread(&mut self) {
        self.rules = None;
        self.gone();
    }

    /// Whether the ground outdoors has a surface of snow now, with real holes where prints would be.
    pub(crate) fn lies(&self) -> bool {
        self.site.is_some()
    }

    /// A foot goes down at `at` on `body`, pointing along `ahead`, both in the planet's own frame.
    pub(crate) fn step(&mut self, body: &str, at: DVec3, ahead: DVec3) {
        let (Some(site), Some(rules)) = (self.site.as_ref().filter(|s| s.body == body), &self.rules) else { return };
        let (at, ahead) = (site.to_local(at), site.dir_to_local(ahead));
        self.holes.step(rules.foot(), Vec2::new(at.x, at.z), Vec2::new(ahead.x, ahead.z));
    }

    /// The surface goes and the meshes are kept for the next.
    fn gone(&mut self) {
        self.free.extend(self.squares.drain().filter_map(|(_, s)| s.drawn).map(|d| d.0));
    }

    /// Nothing lies here.
    fn clear(&mut self) {
        self.gone();
        self.holes.clear();
        self.site = None;
    }

    /// The snow is `depth` deep now: what fell since goes into the holes too.
    fn grown(&mut self, depth: f32) {
        let Some(rules) = &self.rules else { return };
        if depth >= self.depth_m + HELPING_M {
            self.holes.fill(rules, depth - self.depth_m);
            self.depth_m = depth;
        } else if depth < self.depth_m {
            self.depth_m = depth;
        }
    }
}

/// This frame's surface, for the list of what stands on planets. Before engine/planet_build.rs lists its pieces, which uses up
/// where the planet is drawn.
pub(crate) fn push_render_objects(state: &mut EngineState, out: &mut Vec<RenderObject>) {
    let mut snow = std::mem::take(&mut state.snow);
    draw(state, &mut snow, out);
    state.snow = snow;
}

fn draw(state: &mut EngineState, snow: &mut Snow, out: &mut Vec<RenderObject>) {
    let rules = *snow.rules.get_or_insert_with(|| {
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| {
            SnowRules::from_ron(std::str::from_utf8(b).map_err(|e| e.to_string())?)
        })
        .expect("the built-in snow.ron reads (a test reads it)")
    });
    let depth = state.camera.cover[0][2] + state.ground_now.lasting_m;
    // The simplified mode is white ground with prints on it (engine/marks.rs).
    let level = state.marks.pin.as_deref().unwrap_or(&state.gui_state.prefs.settings.surface_marks);
    let deep = depth >= rules.from_m && !matches!(level, "off" | "simplified");
    let low = state.gui_state.world.surface_altitude_m.is_some_and(|a| a < SEEN_FROM_M);
    let Some((body, render_off, rot)) = state.planet_body_frame.as_ref().filter(|_| low && deep).map(|f| (f.body.clone(), f.render_off, f.rot)) else {
        if snow.site.is_some() {
            snow.clear();
        }
        return;
    };
    // Whoever looks, in the planet's own frame: a ghost far from its body has the snow round itself.
    let eye = state.frame_lock_anchor + rot.inverse() * (state.camera.seen_from() - state.camera.position).as_dvec3();
    if !snow.site.as_ref().is_some_and(|s| s.body == body && s.origin.distance(eye) < NEW_PLACE_M) {
        snow.clear();
        snow.site = Some(PlanetSite { body: body.clone(), origin: eye });
        snow.depth_m = depth;
    }
    snow.grown(depth);
    let Some(site) = snow.site.clone() else { return };
    let from = site.to_local(eye);
    let (drawn, missing) = squares(Vec2::new(from.x, from.z), rules.reach_m, &|id| snow.squares.contains_key(&id));

    // What is out of date comes before what is not there yet: it is under somebody's feet.
    let reuse = humanity_core::reuse::enabled();
    let mut wanted: Vec<SquareId> = drawn.iter().filter(|id| !snow.squares.get(id).is_some_and(|s| s.made.still_right(**id, &snow.holes, depth))).copied().collect();
    wanted.extend(missing.iter().map(|m| m.1));
    if !reuse && !drawn.is_empty() {
        snow.turn = (snow.turn + 1) % drawn.len();
        wanted.push(drawn[snow.turn]);
    }
    wanted.truncate(MADE_A_FRAME);
    if !wanted.is_empty() {
        make(state, snow, &rules, &site, depth, reuse, &wanted);
    }

    let material = *snow.material.get_or_insert_with(|| gpu!(state).renderer.add_material_typed(WHITE, 0.0, 0.75, crate::renderer::materials::MATERIAL_TYPE_SNOW));
    for id in &drawn {
        let Some((mesh, at)) = snow.squares.get(id).and_then(|s| s.drawn) else { continue };
        let (position, rotation) = site.render_pose(&Transform { position: at, ..Default::default() }, render_off, rot);
        out.push(RenderObject { fade: 0.0, position, rotation, scale: Vec3::ONE, mesh, material });
    }
    // Squares left behind by more than their own width give their meshes back.
    let eye = Vec2::new(from.x, from.z);
    let left: Vec<SquareId> = snow.squares.keys().filter(|id| (id.middle() - eye).abs().max_element() > rules.reach_m.min(4.0 * id.wide_m()) + 2.0 * id.wide_m()).copied().collect();
    for id in left {
        snow.free.extend(snow.squares.remove(&id).and_then(|s| s.drawn).map(|d| d.0));
    }
}

/// Makes these squares, on the ground as it is drawn: by the rule the feet go by (humanity_systems::surface_walk).
fn make(state: &mut EngineState, snow: &mut Snow, rules: &SnowRules, site: &PlanetSite, depth: f32, reuse: bool, ids: &[SquareId]) {
    let earth = site.body == "earth";
    let ocean = if earth { state.ocean_mask.as_ref() } else { None };
    let (Some(def), Some(chunks), Some(hm)) = (state.planet_defs.get(&site.body), state.planet_chunk_states.get(&site.body), state.planet_heightmaps.get(&site.body)) else { return };
    let finest = chunks.last_drawn.iter().map(|p| p.depth).max().unwrap_or(0);
    if finest == 0 || (def.has_water && ocean.is_none()) {
        return;
    }
    if snow.finest != finest {
        // The ground was drawn coarser until now.
        snow.finest = finest;
        snow.gone();
    }
    let source = humanity_terrain::planet_chunks::ElevationSource::Heightmap { hm: hm.as_ref(), detail: &chunks.detail, tiles: earth.then_some(&state.terrain_tiles), ocean };
    let mut faces = None;
    let mut ground = |p: Vec2| {
        let way = site.to_body(Vec3::new(p.x, 0.0, p.y)).normalize();
        let r = faces.get_or_insert_with(|| humanity_terrain::drawn_surface::DrawnPatchSurface::new(def, &source, finest)).radius_at(way);
        let sea = ocean.is_some_and(|o| o.is_ocean(way.as_vec3())) || (def.has_water && r < def.radius - 60.0);
        (!sea).then(|| site.to_local(way * r).y)
    };
    let mut fresh = Vec::new();
    for id in ids {
        let kept = snow.squares.get_mut(id).filter(|_| reuse).and_then(|s| s.under.take());
        let under = kept.or_else(|| Under::read(*id, &mut ground));
        let shape = under.as_ref().map(|u| (surface(rules, *id, u, &snow.holes, depth), Vec3::new(id.middle().x, u.base, id.middle().y)));
        fresh.push((*id, under, Made::now(*id, &snow.holes, depth), shape));
    }
    let renderer = &mut gpu!(state).renderer;
    for (id, under, made, shape) in fresh {
        let mut slot = snow.squares.remove(&id).and_then(|s| s.drawn).map(|d| d.0);
        let drawn = shape.map(|((corners, faces), at)| {
            let mesh = Mesh::from_vertices(&renderer.device, &corners, &faces);
            let slot = match slot.take().or_else(|| snow.free.pop()) {
                Some(k) => {
                    renderer.replace_mesh(k, mesh);
                    k
                }
                None => renderer.add_mesh(mesh),
            };
            (slot, at)
        });
        snow.free.extend(slot);
        snow.squares.insert(id, Square { drawn, under, made });
    }
}
