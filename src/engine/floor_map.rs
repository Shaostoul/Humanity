//! THE MAP ON THE TOWN SQUARE'S FLOOR (docs/design/ship-homes-and-logistics.md section 10.4, 2026-12-23). The
//! operator: "each player once per minute change where they're located by walking over to the appropriate spot
//! on the map carpet thing and holding F for 3 seconds. Make sure to show the RGB charging wheel widget so
//! people know something is happening and display the text."
//!
//! Where every plot lies on it is `humanity_ship::floor_map`; how it is drawn, renderer/floor_map.rs and
//! 87-floor-map.wgsl; which homes are free, the same answer the page Your home shows (engine/home_address.rs
//! keeps it, and asks a server for it while somebody is near a square). This file is a person standing on it:
//! the plot their eyes are on ([`tick`]), the key they hold down ([`Hold`]), the words and the ring on their
//! screen (gui/floor_map.rs draws [`FloorMapHud`]), and the map in the frame's lists ([`push`]).
//!
//! CHOOSING goes the one way in: the plot asked for is left in `HomesArea::move_house`, as the page does.
//!
//! NOTHING IS SENT while somebody looks or holds the key. A server hears of it when they have chosen.

use std::time::Instant;

use glam::{Quat, Vec3};
use humanity_core::i18n::{t, tf, tn};
use humanity_core::input::bindings::GameAction;
use humanity_core::vertex::Vertex;
use humanity_ship::floor_map::{corners, FloorMap, FloorMapFile, FLOOR_MAP_FILE};
use humanity_ship::home_cells::{address_words, PlotKey, RingMap, FREE, NEVER, PRIZE, SHUT, TAKEN};

use crate::engine::floor_map_picture::{cell_id, plots_picture, shines};
use crate::engine::state::EngineState;
use crate::gui::screen_surface::ScreenSurface;
use crate::gui::floor_map::FloorMapHud;
use crate::gui::{GuiPage, GuiState};
use crate::renderer::floor_map::{FloorMapSurface, Moment};
use crate::renderer::materials::{MATERIAL_TYPE_CHARACTER, MATERIAL_TYPE_SCREEN};
use crate::renderer::mesh::Mesh;
use crate::renderer::RenderObject;

/// The mist's picture, relative to the data dir: 512 dots a side, and it repeats.
const MIST_FILE: &str = "ship/floor_map_mist.png";
/// How far from a square its map is drawn, and how far off somebody's homes are asked for, metres.
const DRAWN_M: f32 = 220.0;
/// A step off its edge is still standing at it.
const EDGE_M: f64 = 1.0;
/// A plot lights up, and lets go, over this long.
const LIGHT_S: f32 = 0.12;

/// `EngineState::floor_map`.
#[derive(Default)]
pub(crate) struct FloorMapView {
    /// None until it is read; the file's own words when it was refused.
    file: Option<Result<FloorMapFile, String>>,
    drawn: Option<Drawn>,
    /// The map's corner in every square, in the home's metres, and the `BuildArea::ship_rev` they were found in.
    at: Option<(u64, Vec<Vec3>)>,
    hold: Hold,
    /// The plot lit up, and how strongly.
    lit: Option<(PlotKey, f32)>,
    mist_s: f32,
    /// Somebody stands on it: its key is the map's, not the swing's.
    on_it: bool,
}

impl FloorMapView {
    /// The map's corner in every square (`at`).
    pub(crate) fn squares(&self) -> &[Vec3] {
        self.at.as_ref().map_or(&[], |(_, squares)| squares)
    }

    /// When the pillar over your own home stands (engine/home_pillar.rs); None until the file is read.
    pub(crate) fn pillar(&self) -> Option<&humanity_ship::floor_map::Pillar> {
        self.file.as_ref()?.as_ref().ok().map(|f| &f.pillar)
    }
}

/// THE HOLD: which plot the key is held down for, and how long. Looking away from the plot, letting go, or a page
/// over the world ends it. Pure.
#[derive(Default, Debug, Clone, PartialEq)]
pub(crate) struct Hold {
    on: Option<PlotKey>,
    s: f32,
}

impl Hold {
    /// The key went down or up (never a repeat of one held down) with the eyes on `over`, a plot that can be chosen. With
    /// `once` a press starts the hold and the next one stops it (Settings, "Press once instead of holding").
    fn key(&mut self, down: bool, once: bool, over: Option<PlotKey>) {
        let stops = if down { once && self.on.is_some() } else { !once };
        if stops {
            *self = Hold::default();
        } else if down {
            *self = Hold { on: over, s: 0.0 };
        }
    }

    /// A frame of `dt` seconds with the eyes on `over`: the plot chosen, once, when `need_s` are full.
    fn step(&mut self, dt: f32, over: Option<PlotKey>, need_s: f32) -> Option<PlotKey> {
        let on = self.on?;
        if over != Some(on) {
            *self = Hold::default();
            return None;
        }
        // A slow frame counts as a tenth of a second and no more: nobody's home moves in one hitch.
        self.s += dt.clamp(0.0, 0.1);
        if self.s < need_s {
            return None;
        }
        *self = Hold::default();
        Some(on)
    }
}

/// What it is drawn with, made again when anything it shows changed.
struct Drawn {
    file: FloorMapFile,
    rings: Vec<RingMap>,
    yours: Option<PlotKey>,
    map: FloorMap,
    /// (mesh, material): the rings' faces, the frame, its gold edges, the words.
    face: (usize, usize),
    parts: [(usize, usize); 3],
    words: ScreenSurface,
    painted: Vec<String>,
}

/// The file, read once, and again when it is saved ([`reload`]). A refused one is said once in the log and draws nothing.
fn file(state: &mut EngineState) -> Option<&FloorMapFile> {
    let dir = &state.data_dir;
    let read = state.floor_map.file.get_or_insert_with(|| {
        let read = FloorMapFile::load(dir);
        if let Err(why) = &read {
            log::warn!("{why}: the town square has no map until it is put right");
        }
        read
    });
    read.as_ref().ok()
}

/// data/ship/floor_map.ron or the mist's picture was saved (engine/hot_reload_gates.rs).
pub(crate) fn reload(state: &mut EngineState) {
    let before = state.floor_map.file.take();
    if file(state).is_none() && matches!(before, Some(Ok(_))) {
        // The one that reads stays: a slip in Notepad does not take the map away.
        state.floor_map.file = before;
    }
    (state.floor_map.drawn, state.floor_map.at) = (None, None);
}

/// The map's corner in every square of the ship (`FloorMapView::at`), looked for again when the ship aboard changed.
fn find_squares(state: &mut EngineState, file: &FloorMapFile) {
    let rev = state.gui_state.build.ship_rev;
    // reuse: site: tagged with the ship's own count of its changes; with the switch off they are looked for every frame.
    if state.floor_map.at.as_ref().is_some_and(|(r, _)| *r == rev) && humanity_core::reuse::enabled() {
        return;
    }
    state.floor_map.at = state.gui_state.build.ship_structure.as_ref().map(|ship| (rev, corners(ship, file)));
}

/// Is `what` one of the map's files?
pub(crate) fn is_its_file(what: &str) -> bool {
    [FLOOR_MAP_FILE, MIST_FILE].iter().any(|f| what.ends_with(f))
}

/// Does the map have the key now? Then a press of it never swings what is in hand (engine/frame_keys.rs).
pub(crate) fn has_the_key(state: &EngineState) -> bool {
    state.floor_map.on_it
}

/// Its key went down or up.
pub(crate) fn key(state: &mut EngineState, down: bool) {
    let once = state.gui_state.prefs.settings.press_once;
    let over = state.gui_state.homes.floor_map.can_choose.filter(|_| state.floor_map.on_it);
    state.floor_map.hold.key(down, once, over);
}

/// Once a frame: who stands on the map, the plot under their eyes, the hold, and what their screen says of it.
pub(crate) fn tick(state: &mut EngineState, dt: f32) {
    let hud = look(state).unwrap_or_default();
    let (over, need_s) = (hud.can_choose, state.floor_map.file.as_ref().and_then(|f| f.as_ref().ok()).map_or(3.0, |f| f.hold_s));
    if !hud.on_it {
        state.floor_map.hold = Hold::default();
    }
    state.floor_map.on_it = hud.on_it;
    let chosen = state.floor_map.hold.step(dt, over, need_s);
    let held = state.floor_map.hold.s;
    let holding = state.floor_map.hold.on.is_some();
    if let Some(home) = chosen {
        state.gui_state.homes.move_house = Some(home.to_string());
    }
    if !state.gui_state.prefs.settings.reduce_motion {
        // It comes round to its start after about two hours, at a whole number of its slides.
        state.floor_map.mist_s = (state.floor_map.mist_s + dt) % 10_000.0;
    }
    let step = dt / LIGHT_S;
    state.floor_map.lit = match (state.floor_map.lit, hud.over) {
        (Some((was, s)), Some(now)) if was == now => Some((now, (s + step).min(1.0))),
        (_, Some(now)) => Some((now, step.min(1.0))),
        (Some((was, s)), None) if s > step => Some((was, s - step)),
        _ => None,
    };
    let words = if holding { holding_words(state, (need_s - held).ceil().max(1.0) as i64) } else { hud.words };
    state.gui_state.homes.floor_map = FloorMapHud { words, held: if holding { (held / need_s).clamp(0.0, 1.0) } else { 0.0 }, holding, ..hud };
}

fn holding_words(state: &EngineState, left: i64) -> String {
    let key = if state.gui_state.prefs.settings.press_once { "floor_map.press_to_stop" } else { "floor_map.keep_holding" };
    tn(key, left, &[("key", &state.gui_state.prefs.keybinds.key_words(GameAction::ChooseHome))])
}

/// What somebody at the map sees of it. None: they are at none.
fn look(state: &mut EngineState) -> Option<FloorMapHud> {
    if !state.aboard_station {
        return None;
    }
    let file = file(state)?.clone();
    let home = state.home_frame();
    let (eye, way) = (home.to_home(state.camera.position), home.rot.inverse() * state.camera.forward());
    find_squares(state, &file);
    let corner = state.floor_map.squares().iter().min_by(|a, b| a.distance(eye).total_cmp(&b.distance(eye)))?;
    see(&state.gui_state, &file, eye - *corner, way)
}

/// The same for eyes at `from`, metres from the map's corner, looking along `way`. Pure.
fn see(gui: &GuiState, file: &FloorMapFile, from: Vec3, way: Vec3) -> Option<FloorMapHud> {
    if from.length() > DRAWN_M {
        return None;
    }
    let near = FloorMapHud { near: true, ..Default::default() };
    let homes = &gui.homes;
    // No answer yet which homes are free: the map is drawn when there is one.
    let Some(map) = FloorMap::lay(file, &homes.rings) else { return Some(near) };
    let (x, z) = (f64::from(from.x), f64::from(from.z));
    let on_it = (-EDGE_M..=map.size.0 + EDGE_M).contains(&x) && (-EDGE_M..=map.size.1 + EDGE_M).contains(&z) && (0.3..3.0).contains(&from.y);
    let busy = gui.shell.active_page != GuiPage::None || gui.build.showroom_active || gui.build.construction_active || gui.chat.chat_input_active || gui.world.player_death_cause.is_some();
    if !on_it || busy {
        return Some(near);
    }
    // Somebody or something between them and the map: its words stand under the crosshair, and no home is chosen past it.
    let people = &gui.world_people;
    if homes.targeted_machine.is_some() || [&people.npc_prompt, &people.livestock_prompt, &homes.control_panel_prompt].iter().any(|p| !p.is_empty()) {
        return Some(FloorMapHud { on_it, ..near });
    }
    let once = gui.prefs.settings.press_once;
    // A visitor may look at it all and choose nothing (relay: visitors.rs).
    let visitor = people.line.visitor.is_some();
    let key = gui.prefs.keybinds.key_words(GameAction::ChooseHome);
    let at = map.pointed((x, f64::from(from.y) - file.rise_m, z), (f64::from(way.x), f64::from(way.y), f64::from(way.z)), file.reach_m);
    let Some((over, letter)) = at.and_then(|(x, z)| map.plot_at(x, z)).and_then(|k| Some((k, map.letter(k)?))) else {
        // Newcomers arrive on the map (arrivals.rs), so this is the first thing some of them read.
        if homes.homes_not_open || homes.rings_unsaid {
            let when = if homes.homes_not_open { ["\n", t("floor_map.not_open")].concat() } else { String::new() };
            return Some(FloorMapHud { on_it, words: format!("{}{when}", t("floor_map.look_round")), ..near });
        }
        if visitor {
            return Some(FloorMapHud { on_it, words: format!("{}\n{}", t("floor_map.look_round"), t("floor_map.verified_only")), ..near });
        }
        return Some(FloorMapHud { on_it, words: tf(if once { "floor_map.look_once" } else { "floor_map.look" }, &[("key", &key)]), ..near });
    };
    let address = address_words(&over.to_string());
    let wait = homes.move_wait_until.map_or(0, |u| u.saturating_duration_since(Instant::now()).as_secs_f32().ceil() as i64);
    let asking = homes.move_house_asked.is_some();
    let yours = homes.rings_mine == Some(over);
    let free = letter == FREE && !yours && !homes.homes_not_open && !homes.rings_unsaid && !visitor;
    let say = |key: &'static str| tf(key, &[("address", &address)]);
    let words = match letter {
        _ if yours => say("floor_map.yours"),
        FREE if homes.homes_not_open => format!("{address}\n{}", t("floor_map.not_open")),
        FREE if homes.rings_unsaid => address,
        FREE if visitor => format!("{address}\n{}", t("floor_map.verified_only")),
        FREE if asking => t("floor_map.asking").to_string(),
        FREE if wait > 0 => format!("{address}\n{}", tn("floor_map.wait", wait, &[])),
        FREE => {
            let way = match (once, homes.rings_mine.is_some()) {
                (false, true) => "floor_map.hold_to_move",
                (false, false) => "floor_map.hold_to_live",
                (true, true) => "floor_map.press_to_move",
                (true, false) => "floor_map.press_to_live",
            };
            let words = tf(way, &[("key", &key), ("address", &address)]);
            if homes.home_map.may_reset() { format!("{words}\n{}", t("home_map.may_reset_short")) } else { words }
        }
        TAKEN => say("floor_map.taken"),
        SHUT | PRIZE | NEVER => say("floor_map.shut"),
        b'p' | b'a' | b'm' => t("floor_map.park").to_string(),
        b's' => t("floor_map.stairs").to_string(),
        b'r' => t("floor_map.ramp").to_string(),
        b'l' => t("floor_map.shaft").to_string(),
        _ => t("floor_map.shared").to_string(),
    };
    Some(FloorMapHud { on_it, over: Some(over), can_choose: (free && wait == 0 && !asking).then_some(over), words, ..near })
}

// ---- Drawing ----

/// A picture of words: numbers in cells of one size, then longer words in wider ones, then the towns' names in some between.
const NUMBER_PX: (u32, u32) = (96, 64);
const WORDS_PX: (u32, u32) = (384, 64);
const TOWN_PX: (u32, u32) = (192, 64);
const ACROSS_PX: u32 = 768;
/// A line of words is this tall on the map, metres.
const WORDS_M: f64 = 0.16;

/// The words on the map: every street's number, the first house after every tram line, each ring's name, then "You are
/// here", then the names of a ring's towns.
struct Labels {
    numbers: Vec<String>,
    words: Vec<String>,
    towns: Vec<String>,
}

impl Labels {
    fn of(map: &FloorMap) -> Labels {
        let ring = map.rings().next().map(|r| r.0);
        let streets = ring.map_or(0, |r| r.rows / 2 + 1);
        let numbers = (1..=streets).map(|n| n.to_string()).chain(lines(map).into_iter().map(|(_, house)| house.to_string())).collect();
        let rings = map.rings().map(|(r, _)| tf("floor_map.ring", &[("n", &(r.ring + 1))]));
        let towns = (1..=map.rings().map(|(r, _)| r.squares.len()).max().unwrap_or(0)).map(|n| tf("floor_map.town", &[("n", &n)])).collect();
        Labels { numbers, words: rings.chain([t("floor_map.you_are_here").to_string()]).collect(), towns }
    }

    fn all(&self) -> Vec<String> {
        self.numbers.iter().chain(&self.words).chain(&self.towns).cloned().collect()
    }

    /// "You are here", among `all`.
    fn here(&self) -> usize {
        self.numbers.len() + self.words.len() - 1
    }

    /// How many rows of cells the numbers fill, and the words after them.
    fn rows(&self) -> (usize, usize) {
        (self.numbers.len().div_ceil((ACROSS_PX / NUMBER_PX.0) as usize), self.words.len().div_ceil((ACROSS_PX / WORDS_PX.0) as usize))
    }

    /// Where word `i` of `all` is painted.
    fn cell(&self, i: usize) -> egui::Rect {
        let (numbers, words) = self.rows();
        let (px, n, above) = match (i.checked_sub(self.numbers.len()), i.checked_sub(self.numbers.len() + self.words.len())) {
            (_, Some(town)) => (TOWN_PX, town, numbers + words),
            (Some(word), None) => (WORDS_PX, word, numbers),
            (None, None) => (NUMBER_PX, i, 0),
        };
        let across = (ACROSS_PX / px.0) as usize;
        let (col, row) = (n % across, above + n / across);
        let at = egui::pos2(col as f32 * px.0 as f32, row as f32 * px.1 as f32);
        egui::Rect::from_min_size(at, egui::vec2(px.0 as f32, px.1 as f32))
    }

    fn picture_px(&self) -> (u32, u32) {
        let rows = self.rows().0 + self.rows().1 + self.towns.len().div_ceil((ACROSS_PX / TOWN_PX.0) as usize);
        (ACROSS_PX, rows as u32 * NUMBER_PX.1)
    }
}

/// Every tram line's place round the ring, metres, with the number of the first house after it.
fn lines(map: &FloorMap) -> Vec<(f64, u64)> {
    let Some((ring, _)) = map.rings().next() else { return Vec::new() };
    let blocks = ring.cols / ring.block.max(1);
    (0..blocks).step_by(ring.line_every.max(1) as usize).map(|b| (ring.col_s(b * ring.block) - ring.cross_m / 2.0, ring.key(0, b * ring.block).house())).collect()
}

/// Flat pieces with their sides, in the map's metres, their tops at `y`.
#[derive(Default)]
struct Slabs(Vec<Vertex>, Vec<u32>);

impl Slabs {
    fn quad(&mut self, corners: [Vec3; 4], uv: [[f32; 2]; 4]) {
        let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize_or_zero().to_array();
        let first = self.0.len() as u32;
        self.0.extend(corners.iter().zip(uv).map(|(c, uv)| Vertex { position: c.to_array(), normal, uv }));
        self.1.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
    }

    /// The rectangle from `a` to `b` with its top at `y` and sides down to the paving.
    fn slab(&mut self, a: (f64, f64), b: (f64, f64), y: f64) {
        let p = |x: f64, y: f64, z: f64| Vec3::new(x as f32, y as f32, z as f32);
        let flat = [[0.0, 0.0]; 4];
        self.quad([p(a.0, y, b.1), p(b.0, y, b.1), p(b.0, y, a.1), p(a.0, y, a.1)], flat);
        self.quad([p(a.0, 0.0, b.1), p(b.0, 0.0, b.1), p(b.0, y, b.1), p(a.0, y, b.1)], flat);
        self.quad([p(b.0, 0.0, a.1), p(a.0, 0.0, a.1), p(a.0, y, a.1), p(b.0, y, a.1)], flat);
        self.quad([p(b.0, 0.0, b.1), p(b.0, 0.0, a.1), p(b.0, y, a.1), p(b.0, y, b.1)], flat);
        self.quad([p(a.0, 0.0, a.1), p(a.0, 0.0, b.1), p(a.0, y, b.1), p(a.0, y, a.1)], flat);
    }
}

/// The rings' faces: one rectangle each, whose texture coordinates are ship metres.
fn faces(map: &FloorMap, y: f64) -> Slabs {
    let mut out = Slabs::default();
    for f in map.faces() {
        let corner = |a: f64, b: f64| {
            let at = Vec3::new((f.at.0 + a * f.size.0) as f32, y as f32, (f.at.1 + b * f.size.1) as f32);
            (at, [(f.uv.0 + a * f.size.0 * map.scale) as f32, (f.uv.1 + b * f.size.1 * map.scale) as f32])
        };
        let c = [corner(0.0, 1.0), corner(1.0, 1.0), corner(1.0, 0.0), corner(0.0, 0.0)];
        out.quad(c.map(|c| c.0), c.map(|c| c.1));
    }
    out
}

/// The dark frame with the strips between the rings, and the gold edge round each: (frame, gold).
fn frame(map: &FloorMap, y: f64) -> (Slabs, Slabs) {
    let (mut dark, mut gold) = (Slabs::default(), Slabs::default());
    let (w, h, f) = (map.size.0, map.size.1, map.frame_m());
    let e = 0.03_f64.min(f / 3.0);
    // Round the outside, and round the rings together: four strips each.
    let ring = |out: &mut Slabs, inset: f64, wide: f64| {
        let (a, b) = ((inset, inset), (w - inset, h - inset));
        out.slab(a, (b.0, a.1 + wide), y);
        out.slab((a.0, b.1 - wide), b, y);
        out.slab((a.0, a.1 + wide), (a.0 + wide, b.1 - wide), y);
        out.slab((b.0 - wide, a.1 + wide), (b.0, b.1 - wide), y);
    };
    ring(&mut gold, 0.0, e);
    ring(&mut dark, e, f - 2.0 * e);
    ring(&mut gold, f - e, e);
    let faces = map.faces();
    for pair in faces.windows(2) {
        dark.slab((pair[0].at.0 + pair[0].size.0, f), (pair[1].at.0, h - f), y);
    }
    (dark, gold)
}

/// The words as they lie: on the frame, read from outside it; and each town's name beside its square.
fn words_mesh(map: &FloorMap, labels: &Labels, y: f64) -> Slabs {
    let mut out = Slabs::default();
    let size = labels.picture_px();
    let y = (y + 0.0015) as f32;
    // Its middle, the way its words run and the way their tops point.
    let mut put = |i: usize, at: (f64, f64), right: Vec3, up: Vec3| {
        let px = labels.cell(i);
        let (high, wide) = (WORDS_M as f32, WORDS_M as f32 * px.width() / px.height());
        let (mid, r, u) = (Vec3::new(at.0 as f32, y, at.1 as f32), right * wide * 0.5, up * high * 0.5);
        let (u0, u1, v0, v1) = (px.left() / size.0 as f32, px.right() / size.0 as f32, px.top() / size.1 as f32, px.bottom() / size.1 as f32);
        out.quad([mid - r - u, mid + r - u, mid + r + u, mid - r + u], [[u0, v1], [u1, v1], [u1, v0], [u0, v0]]);
    };
    let (w, h, half) = (map.size.0, map.size.1, map.frame_m() * 0.5);
    let streets = map.rings().next().map_or(0, |r| r.0.rows as usize / 2 + 1);
    let first_word = labels.numbers.len();
    for (n, (ring, x)) in map.rings().enumerate() {
        let street_x = |s: usize| x + (ring.margin_m + ring.path_m / 2.0 + s as f64 * (2.0 * ring.along_m + ring.path_m)) / map.scale;
        // The ring's name stands in the middle of its end, in place of the numbers under it.
        let name_x = x + ring.long_m() / map.scale / 2.0;
        for (z, right, up) in [(half, Vec3::NEG_X, Vec3::Z), (h - half, Vec3::X, Vec3::NEG_Z)] {
            put(first_word + n, (name_x, z), right, up);
            for s in (0..streets).filter(|s| (street_x(*s) - name_x).abs() > 0.65) {
                put(s, (street_x(s), z), right, up);
            }
        }
        // A town's name just before its square, and "You are here" just past the first ring's first, the one the map lies in.
        for (town, (row, col)) in ring.squares.iter().copied().enumerate().filter(|(_, (row, col))| ring.letter(*row, *col) == Some(b'c')) {
            let at = |round: f64, on: f64| Some((street_x(row as usize / 2 + 1) - ring.along_m / map.scale, map.place(ring.ring, 0.0, round)?.1 + on * WORDS_M));
            if let Some(at) = at(ring.col_s(col), -0.75) {
                put(labels.here() + 1 + town, at, Vec3::NEG_X, Vec3::Z);
            }
            if let Some(at) = at(ring.col_s(col) + ring.around_m, 0.75).filter(|_| (n, town) == (0, 0)) {
                put(labels.here(), at, Vec3::NEG_X, Vec3::Z);
            }
        }
    }
    for (i, (round, _)) in lines(map).into_iter().enumerate() {
        let Some((_, z)) = map.place(map.faces()[0].ring, 0.0, round) else { continue };
        put(streets + i, (half, z), Vec3::Z, Vec3::X);
        put(streets + i, (w - half, z), Vec3::NEG_Z, Vec3::NEG_X);
    }
    out
}

/// The mist's picture, or an even one when it is missing: the map without its mist.
fn mist(data_dir: &std::path::Path) -> (Vec<u8>, u32) {
    match image::open(data_dir.join(MIST_FILE)) {
        Ok(img) if img.width() == img.height() => {
            let img = img.into_rgba8();
            let px = img.width();
            (img.into_raw(), px)
        }
        got => {
            log::warn!("{MIST_FILE}: {}", got.err().map_or("it is not a square".to_string(), |e| e.to_string()));
            (vec![0; 4], 1)
        }
    }
}

/// The ring, row and column of the plot `key` among `rings`, as the picture counts them.
fn on_its_ring(rings: &[RingMap], key: PlotKey) -> Option<(u64, u64, u64)> {
    rings.iter().find_map(|r| r.row_col(key).map(|(row, col)| (r.ring, row, col)))
}

/// Make what is drawn, or make it again when what it shows changed: another home taken, another file, another ship.
fn build(state: &mut EngineState) {
    let Some(file) = file(state).cloned() else { return };
    let (rings, yours) = (state.gui_state.homes.rings.clone(), state.gui_state.homes.rings_mine);
    let fresh = state.floor_map.drawn.as_ref().is_some_and(|d| d.file == file && d.rings == rings && d.yours == yours);
    // reuse: site: the map's meshes and pictures are made every frame, changed or not, with the switch off.
    if fresh && humanity_core::reuse::enabled() {
        return;
    }
    let Some(map) = FloorMap::lay(&file, &rings) else { return };
    let mist = mist(&state.data_dir);
    let labels = Labels::of(&map);
    let theme = &state.theme;
    let Some(gpu) = state.gpu.as_mut() else { return };
    let r = &mut gpu.renderer;
    let y = file.rise_m;
    let (dark, gold) = frame(&map, y);
    let shapes = [faces(&map, y), dark, gold, words_mesh(&map, &labels, y)];
    let meshes = shapes.map(|s| Mesh::from_vertices(&r.device, &s.0, &s.1));
    let mine = yours.and_then(|k| on_its_ring(&rings, k));
    let old = state.floor_map.drawn.take();
    let slot = old.as_ref().map(|d| d.face.1);
    let plots = plots_picture(&file, &rings, mine);
    let face = r.set_floor_map(slot, FloorMapSurface {
        plots: (plots.rgba, plots.w, plots.h),
        mist: (&mist.0, mist.1),
        measures: [rings[0].along_m, rings[0].path_m, rings[0].around_m, rings[0].cross_m].map(|m| m as f32),
        to_map: (1.0 / map.scale) as f32,
        roughness: file.roughness,
        glow: file.glow,
    });
    let px = labels.picture_px();
    let gold_light = humanity_core::cosmos::parse_hex_rgb(&file.colours.gold).unwrap_or([255; 3]).map(|c| crate::renderer::model_materials::to_light(c));
    state.floor_map.drawn = Some(match old {
        Some(mut d) => {
            let slots = [d.face.0, d.parts[0].0, d.parts[1].0, d.parts[2].0];
            for (slot, mesh) in slots.into_iter().zip(meshes) {
                r.replace_mesh(slot, mesh);
            }
            if d.words.core.size() != px {
                d.words = ScreenSurface::new(&r.device, "floor_map", "floor_map", px.0, px.1, theme);
                r.set_material_albedo_view(d.parts[2].1, d.words.view());
                d.painted.clear();
            }
            Drawn { file, rings, yours, map, face: (d.face.0, face), ..d }
        }
        None => {
            let [f, d, g, w] = meshes.map(|m| r.add_mesh(m));
            // theme-exempt: the dark stone of the frame, a thing in the world and not the interface.
            let dark = r.add_material_full([0.026, 0.026, 0.031, 1.0], 0.0, 0.55, MATERIAL_TYPE_CHARACTER, 0.0);
            let gold = r.add_material_full([gold_light[0], gold_light[1], gold_light[2], 1.0], 0.9, 0.35, MATERIAL_TYPE_CHARACTER, 0.0);
            let words = ScreenSurface::new(&r.device, "floor_map", "floor_map", px.0, px.1, theme);
            let sign = r.add_material_with_albedo_view([1.0; 4], 0.0, 1.0, MATERIAL_TYPE_SCREEN, 0.7, words.view());
            Drawn { file, rings, yours, map, face: (f, face), parts: [(d, dark), (g, gold), (w, sign)], words, painted: Vec::new() }
        }
    });
}

/// Make the map ready to draw and paint its words when one of them changed (another language), before the scene
/// (engine/frame_load_screens.rs).
pub(crate) fn ready(state: &mut EngineState) {
    if !state.gui_state.homes.floor_map.near || state.gpu.is_none() {
        return;
    }
    build(state);
    let Some(d) = state.floor_map.drawn.as_mut() else { return };
    let labels = Labels::of(&d.map);
    let words = labels.all();
    // reuse: site: the map's words are painted every frame, changed or not, with the switch off.
    if d.painted == words && humanity_core::reuse::enabled() {
        return;
    }
    let gpu = gpu!(state);
    let theme = &mut state.theme;
    let rgb = |text: &str| humanity_core::cosmos::parse_hex_rgb(text).map_or(egui::Color32::WHITE, |[r, g, b]| egui::Color32::from_rgb(r, g, b));
    let (gold, bright, dark) = (rgb(&d.file.colours.gold), rgb(&d.file.colours.pointed), rgb(&d.file.colours.ground));
    let here = labels.here();
    d.words.run_and_render(&gpu.renderer.device, &gpu.renderer.queue, theme, &mut state.gui_state, |core, _, gui| {
        core.run_with(gui, |ctx, _| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            for (i, text) in words.iter().enumerate() {
                let cell = labels.cell(i);
                painter.rect_filled(cell, 0.0, dark);
                let color = if i == here { bright } else { gold };
                // As large as its cell takes: a longer language gets smaller letters, never cut ones.
                let mut px = cell.height() * 0.72;
                let line = loop {
                    let line = painter.layout_no_wrap(text.clone(), egui::FontId::proportional(px), color);
                    if line.size().x <= cell.width() - 8.0 || px < 10.0 {
                        break line;
                    }
                    px *= 0.92;
                };
                painter.galley(cell.center() - line.size() * 0.5, line, color);
            }
        })
    });
    d.painted = words;
}

/// The maps in sight, into the frame's draw list, in the home's metres.
pub(crate) fn push(state: &mut EngineState, out: &mut Vec<RenderObject>) {
    if !state.gui_state.homes.floor_map.near {
        return;
    }
    let (Some(d), Some(gpu)) = (&state.floor_map.drawn, state.gpu.as_mut()) else { return };
    let pointed = state.floor_map.lit.and_then(|(k, s)| {
        let (ring, row, col) = on_its_ring(&d.rings, k)?;
        Some((cell_id(&d.rings, ring, row, col)?, s))
    });
    let now = shines(&d.file, state.zone_view.lamps_lit);
    gpu.renderer.floor_map_now(d.face.1, Moment { pointed, mist_s: state.floor_map.mist_s, glow: d.file.glow * now, mist: d.file.mist * now });
    for corner in state.floor_map.squares().iter().copied() {
        for (mesh, material) in [d.face, d.parts[0], d.parts[1], d.parts[2]] {
            out.push(RenderObject { position: corner, rotation: Quat::IDENTITY, scale: Vec3::ONE, mesh, material, fade: 0.0 });
        }
    }
}

#[cfg(test)]
#[path = "floor_map_tests.rs"]
mod tests;
