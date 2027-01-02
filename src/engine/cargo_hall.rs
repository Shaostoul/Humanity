//! THE CARGO HALL IN THE GAME (2027-01-01, docs/design/ship-network.md section 4, step 1d). `humanity_ship::ways::cargo` says where everything in it is
//! at a moment; this draws it: what only stands there, its racks with what is in them, the crane and the lifter, and what they and
//! the belts carry; and it stops a body at its fences.
//!
//! WHAT IT COSTS. The racks are one mesh, and what stands in them one for every `CHUNK` columns, so 700 crates are six draws. On every beat one
//! thing goes in and one comes out: those two pieces are made anew, and the rest stay (reuse.rs's switch makes them all anew, every frame).
//! Nothing at all from further off than `SEEN_M`, or from another hall but the ones beside it.

use glam::Vec3;
use humanity_ship::wall_collision::WallSegment;
use humanity_ship::ways::cargo::{Asks, Cargo, Store, Work};
use humanity_ship::ways::carts::{Moving, Round, Which};
use humanity_ship::ways::halls::{self, Halls};
use humanity_ship::ways::lowest::Lowest;
use humanity_ship::ways::things;

use crate::engine::drive_sound::Runs;
use crate::engine::ways_look::WaysLook;
use crate::renderer::Renderer;

/// From how far its hall is drawn: along the ship beyond its walls, and round the ring.
const SEEN_M: (f32, f32) = (30.0, 190.0);
/// How many columns of a rack are one mesh.
const CHUNK: u32 = 10;

/// Over how long a machine's speed is taken, seconds.
const LATELY_S: f64 = 0.05;

type Meshes = Vec<(usize, usize)>;

/// The cargo hall as it is drawn (`CartsAboard::hall`).
#[derive(Default)]
pub(crate) struct CargoHall {
    /// The round whose cart stops here, and whether that has been looked for.
    round: Option<Option<Round>>,
    stores: Vec<Drawn>,
    /// How its machines go, for what is heard of them (drive_sound.rs): of the last frame it was in sight.
    runs: Vec<Runs>,
}

struct Drawn {
    places: Vec<Vec3>,
    racks: Meshes,
    /// What stands in each piece of the racks: the places and the numbers, and the meshes made of that.
    chunks: Vec<(Vec<(usize, i64)>, Meshes)>,
}

/// Something of the hall to draw: a thing of things.ron at a place in ship metres, or meshes of its own.
pub(crate) enum Piece<'a> {
    Thing(&'a str, Vec3),
    Own(Meshes, Vec3),
}

impl CargoHall {
    /// How its machines go now.
    pub(crate) fn runs(&self) -> &[Runs] {
        &self.runs
    }

    /// The round whose cart stands here between two of them.
    pub(crate) fn round(&mut self, moving: &Moving, low: &Lowest) -> Option<&Round> {
        self.round.get_or_insert_with(|| moving.cargo.serves(&moving.carts, low)).as_ref()
    }

    /// The same, where it has been looked for.
    pub(crate) fn served(&self) -> Option<&Round> {
        self.round.as_ref().and_then(Option::as_ref)
    }

    /// The crates of the player's own that go with `which`.
    pub(crate) fn yours(&mut self, which: Which, own: &[(i64, usize, bool)]) {
        if let Some(r) = self.round.as_mut().and_then(Option::as_mut).filter(|r| r.which == which) {
            r.own = own.to_vec();
        }
    }

    /// Everything it was made of goes back.
    pub(crate) fn let_go(&mut self, ways: &mut WaysLook, r: &mut Renderer) {
        for d in std::mem::take(&mut self.stores) {
            for (_, slot) in d.racks.into_iter().chain(d.chunks.into_iter().flat_map(|c| c.1)) {
                ways.give_back(r, slot);
            }
        }
        self.round = None;
    }

    /// What is seen of it at `now_s` from `eye`.
    pub(crate) fn pieces<'a>(&mut self, ways: &mut WaysLook, r: &mut Renderer, (moving, halls, low): (&'a Moving, &Halls, &Lowest), now_s: f64, eye: Vec3) -> Vec<Piece<'a>> {
        let cargo = &moving.cargo;
        let corner = cargo.corner(low);
        self.runs.clear();
        if !seen(cargo, low, eye) {
            return Vec::new();
        }
        self.round(moving, low);
        let round = self.round.as_ref().and_then(Option::as_ref);
        if self.stores.len() != cargo.stores.len() {
            self.stores = cargo.stores.iter().map(|s| Drawn::new(s, ways, r, halls)).collect();
        }
        let mut out = vec![Piece::Thing(&cargo.stands, corner)];
        for (store, drawn) in cargo.stores.iter().zip(&mut self.stores) {
            let asks = |k: i64| -> Asks { cargo.asks(store, &moving.carts, round, k) };
            let w = store.work(&drawn.places, now_s, asks);
            drawn.fill(store, &w, ways, r, (moving, halls));
            out.push(Piece::Own(drawn.racks.clone(), corner));
            out.extend(drawn.chunks.iter().map(|c| Piece::Own(c.1.clone(), corner)));
            let m = &store.machine;
            let aisle = corner + Vec3::new(store.aisle_x, 0.0, w.z);
            let before = store.work(&drawn.places, now_s - LATELY_S, asks);
            let speed = Vec3::new(w.reach - before.reach, w.y - before.y, w.z - before.z).length() / LATELY_S as f32;
            self.runs.push((m.frame.clone(), aisle + Vec3::Y * w.y, speed));
            out.push(Piece::Thing(&m.frame, aisle));
            out.push(Piece::Thing(&m.carriage, aisle + Vec3::Y * w.y));
            out.push(Piece::Thing(&m.forks, aisle + Vec3::new(w.reach, w.y, 0.0)));
            out.extend(store.loose(&drawn.places, &w, asks).into_iter().map(|(n, at)| Piece::Thing(store.look(n, drawn.places.len()), corner + at)));
        }
        out
    }
}

impl Drawn {
    fn new(store: &Store, ways: &mut WaysLook, r: &mut Renderer, halls: &Halls) -> Drawn {
        let mut shapes = halls::Shapes::new();
        for (of, lo, hi) in store.frames() {
            things::a_box(halls, of, lo, hi, &mut shapes);
        }
        let chunks = (0..store.columns.2.div_ceil(CHUNK)).map(|_| Default::default()).collect();
        Drawn { places: store.places(), racks: ways.make(r, shapes, halls).meshes, chunks }
    }

    /// The pieces of the racks that hold something else than they did, made anew.
    fn fill(&mut self, store: &Store, w: &Work, ways: &mut WaysLook, r: &mut Renderer, (moving, halls): (&Moving, &Halls)) {
        let mut now: Vec<Vec<(usize, i64)>> = vec![Vec::new(); self.chunks.len()];
        for (place, n) in store.stand(self.places.len(), w) {
            now[(store.column(place) / CHUNK) as usize].push((place, n));
        }
        for (chunk, mut now) in self.chunks.iter_mut().zip(now) {
            now.sort_unstable();
            if humanity_core::reuse::enabled() && chunk.0 == now {
                continue;
            }
            for (_, slot) in std::mem::take(&mut chunk.1) {
                ways.give_back(r, slot);
            }
            let mut shapes = halls::Shapes::new();
            for &(place, n) in &now {
                if let Some(thing) = moving.things.of(store.look_stored(n, self.places.len())) {
                    thing.stand(halls, self.places[place], 0, &mut shapes);
                }
            }
            *chunk = (now, ways.make(r, shapes, halls).meshes);
        }
    }
}

/// Whether any of it is seen from `eye`.
fn seen(cargo: &Cargo, low: &Lowest, eye: Vec3) -> bool {
    let (hall, z) = (low.halls[low.middle_hall], low.floor.plate(cargo.plate).z);
    (hall[0] as f32 - SEEN_M.0..hall[1] as f32 + SEEN_M.0).contains(&eye.x) && (z[0] as f32 - SEEN_M.1..z[1] as f32 + SEEN_M.1).contains(&eye.z)
}

/// Its racks, fences and machines as what stops a body at `p`.
pub(crate) fn walls(cargo: &Cargo, low: &Lowest, p: Vec3) -> Vec<WallSegment> {
    let corner = cargo.corner(low);
    let boxes = cargo.stores.iter().flat_map(Store::solids).chain(cargo.stops.iter().map(|(a, b)| (Vec3::from(*a), Vec3::from(*b))));
    boxes
        .map(|(a, b)| (corner + a, corner + b))
        .filter(|(a, b)| p.clamp(*a, *b).distance_squared(p) < 9.0)
        .flat_map(|(a, b)| halls::solid(a, b, (b - a).x.min((b - a).z) > 1.2))
        .collect()
}
