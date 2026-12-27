//! WHAT A HOUSE IS TRIMMED WITH (2026-12-27, docs/design/whole-earth-maps.md, "Rung 8 in detail"): gutters and downpipes, boards
//! at its corners, a concrete foot, a chimney or solar tiles, a porch over its door, and a shop's machines on its roof. Three
//! distances: `far` is the bare house, `near` what still reads across a street or two, `close` what you see from the pavement.
//!
//! All of it is boxes and flat faces on the house's own walls (`Build::block`), each a finger proud of what it lies on.

use glam::{Vec2, Vec3};

use crate::houses::{Build, Dice, Face, Part, Style, Wall, Wears, EDGE_M, PANE_OUT_M};

/// The sides of a block, as you look at its wall from outside: which of them are made.
pub(crate) const FRONT: u8 = 1;
pub(crate) const TOP: u8 = 2;
pub(crate) const UNDER: u8 = 4;
pub(crate) const LEFT: u8 = 8;
pub(crate) const RIGHT: u8 = 16;
pub(crate) const BACK: u8 = 32;
pub(crate) const ROUND: u8 = FRONT | LEFT | RIGHT | BACK;
#[cfg(feature = "native")]
pub(crate) const ALL_BUT_UNDER: u8 = ROUND | TOP;

/// How far what is laid on a wall stands out of it, metres: the foot, then the corner boards, then the frames and panes of
/// `houses`, then what lies on a pane.
const FOOT_OUT_M: f32 = 0.015;
const BOARD_OUT_M: f32 = 0.018;
pub(crate) const ON_PANE_M: f32 = PANE_OUT_M + 0.015;
/// How wide a corner board, a gutter and a downpipe are, metres.
const BOARD_M: f32 = 0.11;
const GUTTER_M: f32 = 0.11;
const PIPE_M: f32 = 0.08;
/// How high over the ground the foot shows, metres.
const FOOT_M: f32 = 0.18;

/// A roof as what stands on it sees it: its ridge from `mid` both ways along `s`, `ridge` metres each, its eaves `half` metres
/// out along `t`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Top {
    pub mid: Vec2,
    pub s: Vec2,
    pub t: Vec2,
    pub ridge: f32,
    pub half: f32,
    pub eaves: f32,
    pub pitch: f32,
}

impl Top {
    /// A spot of the roof, `s` along the ridge and `t` out from it, `up` metres over the shingles.
    fn at(&self, s: f32, t: f32, up: f32) -> Vec3 {
        (self.mid + self.s * s + self.t * t).extend(self.eaves + self.pitch * (self.half - t.abs()) + up)
    }

    fn high(&self) -> f32 {
        self.eaves + self.pitch * self.half
    }
}

impl Build {
    /// A box on `wall`: from `x.0` to `x.1` along it, `o.0` to `o.1` out from it and `z.0` to `z.1` up, of which `sides` are
    /// made. A free-standing one is on a wall of its own.
    pub(crate) fn block(&self, wears: Wears, wall: Wall, x: (f32, f32), o: (f32, f32), z: (f32, f32), sides: u8) -> Vec<Face> {
        let at = |x: f32, o: f32, z: f32| (wall.a + wall.dir * x - wall.dir.perp() * o).extend(z);
        let mut out = Vec::with_capacity(sides.count_ones() as usize);
        let mut side = |which: u8, c: [(f32, f32, f32); 4], uv: fn((f32, f32, f32)) -> Vec2| {
            if sides & which != 0 {
                out.push(self.face(wears, c.map(|(x, o, z)| at(x, o, z)), c.map(uv)));
            }
        };
        let ((x0, x1), (o0, o1), (z0, z1)) = (x, o, z);
        side(FRONT, [(x0, o1, z0), (x1, o1, z0), (x1, o1, z1), (x0, o1, z1)], |p| Vec2::new(p.0, p.2));
        side(BACK, [(x1, o0, z0), (x0, o0, z0), (x0, o0, z1), (x1, o0, z1)], |p| Vec2::new(p.0, p.2));
        side(LEFT, [(x0, o0, z0), (x0, o1, z0), (x0, o1, z1), (x0, o0, z1)], |p| Vec2::new(p.1, p.2));
        side(RIGHT, [(x1, o1, z0), (x1, o0, z0), (x1, o0, z1), (x1, o1, z1)], |p| Vec2::new(p.1, p.2));
        side(TOP, [(x0, o1, z1), (x1, o1, z1), (x1, o0, z1), (x0, o0, z1)], |p| Vec2::new(p.0, p.1));
        side(UNDER, [(x0, o0, z0), (x1, o0, z0), (x1, o1, z0), (x0, o1, z0)], |p| Vec2::new(p.0, p.1));
        out
    }

    /// A box standing by itself round `mid`, its long side along `dir`: `size` is along, across and up from `foot`.
    pub(crate) fn stands(&self, wears: Wears, mid: Vec2, dir: Vec2, size: Vec3, foot: f32, sides: u8) -> Vec<Face> {
        let wall = Wall { a: mid - dir * (size.x * 0.5), dir, long: size.x };
        self.block(wears, wall, (0.0, size.x), (-size.y * 0.5, size.y * 0.5), (foot, foot + size.z), sides)
    }

    /// The gutter along an eave, from its left end to its right as you look at it from outside.
    pub(crate) fn gutter(&mut self, wears: Wears, from: Vec3, to: Vec3) {
        let along = (to - from).truncate();
        if !self.gutters || along.length() < 0.5 {
            return;
        }
        let wall = Wall { a: from.truncate(), dir: along.normalize(), long: along.length() };
        let made = self.block(wears, wall, (0.0, wall.long), (0.0, GUTTER_M), (from.z - 0.13, from.z - 0.02), FRONT | UNDER | LEFT | RIGHT);
        self.near.extend(made);
    }

    /// The concrete round a home's foot, a board up each side of its outward corners, and a pipe down one board in two.
    pub(crate) fn foot_and_corners(&mut self, walls: &[Wall], foot_m: f32, eaves: f32, (base, trim): (Wears, Wears)) {
        let n = walls.len();
        for (i, w) in walls.iter().enumerate() {
            let foot = self.on_wall(base, *w, (0.0, w.long), (-foot_m, FOOT_M), FOOT_OUT_M);
            self.near.push(foot);
            let outward = |a: &Wall, b: &Wall| a.dir.perp_dot(b.dir) > 0.3;
            let (first, last) = (outward(&walls[(i + n - 1) % n], w), outward(w, &walls[(i + 1) % n]));
            if w.long < 4.0 * BOARD_M {
                continue;
            }
            if first {
                let board = self.on_wall(trim, *w, (0.0, BOARD_M), (FOOT_M, eaves), BOARD_OUT_M);
                self.near.push(board);
            }
            if last {
                let board = self.on_wall(trim, *w, (w.long - BOARD_M, w.long), (FOOT_M, eaves), BOARD_OUT_M);
                self.near.push(board);
                if i % 2 == 0 {
                    let x = w.long - BOARD_M - PIPE_M - 0.03;
                    let pipe = self.block(trim, *w, (x, x + PIPE_M), (0.0, 0.07), (0.1, eaves - 0.1), FRONT | LEFT | RIGHT);
                    self.close.extend(pipe);
                }
            }
        }
    }

    /// What a window of `x` along and `z` up has round and over its pane: a sill, and with `bars` the bars between its panes.
    pub(crate) fn window_fittings(&mut self, wall: Wall, x: (f32, f32), z: (f32, f32), trim: Wears, bars: bool) {
        let sill = self.block(trim, wall, (x.0 - 0.15, x.1 + 0.15), (0.0, 0.08), (z.0 - 0.15, z.0 - 0.1), FRONT | TOP | UNDER);
        self.close.extend(sill);
        if !bars {
            return;
        }
        let (mid, half) = ((x.0 + x.1) * 0.5, 0.025);
        let upright = self.on_wall(trim, wall, (mid - half, mid + half), z, ON_PANE_M);
        let across = (z.0 + z.1) * 0.5;
        let level = self.on_wall(trim, wall, x, (across - half, across + half), ON_PANE_M + 0.002);
        self.close.extend([upright, level]);
    }

    /// Solar tiles on the slope that looks south, or a chimney; and the pipes and vents every roof has.
    pub(crate) fn on_the_roof(&mut self, top: &Top, style: &Style, dice: &mut Dice) {
        let (metal, brick) = (style.deal(dice, Part::Metal), style.deal(dice, Part::Brick));
        let (solar, chimney) = (dice.roll() < style.trimmings.solar, dice.roll() < style.trimmings.chimneys);
        // The slope on the side `side` of the ridge looks along `t * side`, here turned to north.
        let north = |side: f32| self.turned((top.t * side).extend(0.0)).y;
        let south = [1.0f32, -1.0].into_iter().find(|side| north(*side) < -0.4);
        if let Some(side) = south.filter(|_| solar && top.half > 2.5 && top.ridge > 2.0) {
            let (half, low, high) = ((top.ridge * 0.8).min(4.5), top.half * 0.85, top.half * 0.25);
            // From the slope's left end to its right as you look at it from outside.
            let along = -side;
            let slant = (low - high) * (1.0 + top.pitch * top.pitch).sqrt();
            let corners = [(-half, low), (half, low), (half, high), (-half, high)].map(|(s, t)| top.at(s * along, t * side, 0.09));
            let uv = [Vec2::ZERO, Vec2::new(2.0 * half, 0.0), Vec2::new(2.0 * half, slant), Vec2::new(0.0, slant)];
            let tiles = self.face(style.deal(dice, Part::Solar), corners, uv);
            self.near.push(tiles);
        } else if chimney {
            let (s, t) = (top.ridge * dice.between((-0.6, 0.6)), top.half * 0.2);
            let (at, foot) = (top.at(s, t, 0.0), top.eaves + top.pitch * top.half * 0.5);
            let up = top.high() + 0.65 - foot;
            let stack = self.stands(brick, at.truncate(), top.s, Vec3::new(0.95, 0.6, up), foot, ROUND);
            let cap = self.stands(style.deal(dice, Part::Base), at.truncate(), top.s, Vec3::new(1.07, 0.72, 0.09), foot + up, ROUND | TOP | UNDER);
            self.near.extend(stack.into_iter().chain(cap));
        }
        for k in 0..style.trimmings.vents {
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let (s, t) = (top.ridge * dice.between((-0.8, 0.8)), side * top.half * dice.between((0.3, 0.6)));
            let at = top.at(s, t, -0.1);
            let size = if k == 0 { Vec3::new(0.09, 0.09, 0.5) } else { Vec3::new(0.32, 0.32, 0.3) };
            let vent = self.stands(metal, at.truncate(), top.s, size, at.z, ROUND | TOP);
            self.close.extend(vent);
        }
    }

    /// A porch over the door at `x` of `wall`, between `free.0` and `free.1` along it: a floor with a step, two posts, a beam and
    /// a roof of its own that ends under `under`, the lowest edge of the roof above. True when there was room for one.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn porch(&mut self, wall: Wall, x: f32, free: (f32, f32), under: f32, foot_m: f32, (wide, deep): (f32, f32), (base, trim, roof): (Wears, Wears, Wears)) -> bool {
        let (x0, x1) = ((x - wide * 0.5).max(free.0), (x + wide * 0.5).min(free.1));
        let high = under.min(2.95);
        let low = high - 0.13 * deep;
        if x1 - x0 < 1.6 || low < 2.0 {
            return false;
        }
        let floor = self.block(base, wall, (x0, x1), (0.0, deep), (-foot_m, 0.14), FRONT | LEFT | RIGHT | TOP);
        let step = self.block(base, wall, (x - 0.75, x + 0.75), (deep, deep + 0.32), (-foot_m, 0.02), FRONT | LEFT | RIGHT | TOP);
        let beam = low - 0.12;
        let mut made: Vec<Face> = floor.into_iter().chain(step).collect();
        for post in [x0 + 0.06, x1 - 0.2] {
            made.extend(self.block(trim, wall, (post, post + 0.14), (deep - 0.22, deep - 0.08), (0.14, beam - 0.16), ROUND));
        }
        made.extend(self.block(trim, wall, (x0, x1), (deep - 0.23, deep - 0.07), (beam - 0.16, beam), ROUND | UNDER));
        // Its roof: from the wall at `high` to `out` at `low`, a hand thick.
        let (l, r, out, thick) = (x0 - 0.2, x1 + 0.2, deep + 0.15, 0.12);
        let at = |x: f32, o: f32, z: f32| (wall.a + wall.dir * x - wall.dir.perp() * o).extend(z);
        let uv = [Vec2::new(l, 0.0), Vec2::new(r, 0.0), Vec2::new(r, out), Vec2::new(l, out)];
        let over = [at(l, out, low), at(r, out, low), at(r, 0.0, high), at(l, 0.0, high)];
        let down = Vec3::Z * thick;
        made.push(self.face(roof, over, uv));
        made.push(self.face(trim, [over[1] - down, over[0] - down, over[3] - down, over[2] - down], uv));
        let edge = [Vec2::ZERO, Vec2::new(r - l, 0.0), Vec2::new(r - l, thick), Vec2::new(0.0, thick)];
        made.push(self.face(trim, [over[0] - down, over[1] - down, over[1], over[0]], edge));
        made.push(self.face(trim, [over[3] - down, over[0] - down, over[0], over[3]], edge));
        made.push(self.face(trim, [over[1] - down, over[2] - down, over[2], over[1]], edge));
        self.near.extend(made);
        true
    }

    /// A front door's pane, knob and the lamp beside it, lit or not, and a garage door's row of panes and the lines of its boards.
    pub(crate) fn door_fittings(&mut self, wall: Wall, x: f32, (wide, high): (f32, f32), lamp: Wears, metal: Wears) {
        let pane = self.on_wall(Wears::Pane, wall, (x - 0.24, x + 0.24), (0.05 + high - 0.62, 0.05 + high - 0.2), ON_PANE_M);
        self.near.push(pane);
        let beside = x + wide * 0.5 + 0.16;
        if beside + 0.12 < wall.long {
            let light = self.on_wall(lamp, wall, (beside, beside + 0.12), (1.72, 1.94), PANE_OUT_M);
            self.near.push(light);
        }
        let knob = self.block(metal, wall, (x + wide * 0.5 - 0.13, x + wide * 0.5 - 0.07), (0.0, PANE_OUT_M + 0.05), (0.98, 1.06), ROUND | TOP);
        self.close.extend(knob);
    }

    pub(crate) fn garage_fittings(&mut self, wall: Wall, x: f32, (wide, high): (f32, f32), metal: Wears) {
        let boards = 4;
        for k in 1..boards {
            let z = 0.05 + high * k as f32 / boards as f32;
            let line = self.on_wall(metal, wall, (x - wide * 0.5, x + wide * 0.5), (z - 0.012, z + 0.012), ON_PANE_M);
            self.close.push(line);
        }
        let panes = (wide / 1.1).floor().max(1.0);
        for k in 0..panes as i32 {
            let mid = x - wide * 0.5 + (k as f32 + 0.5) * wide / panes;
            let pane = self.on_wall(Wears::Pane, wall, (mid - 0.32, mid + 0.32), (0.05 + high * 0.8, 0.05 + high * 0.93), ON_PANE_M);
            self.near.push(pane);
        }
    }

    /// A shop: a cap on its walls, a foot, glass doors under a canopy in the wall `front`, and the machines on its roof, on the
    /// spots `for_machines`.
    pub(crate) fn shop_fittings(&mut self, walls: &[Wall], front: usize, foot_m: f32, top: f32, wall_wears: Wears, trim: Wears, style: &Style, dice: &mut Dice, for_machines: &[Vec2]) {
        let (base, metal) = (style.deal(dice, Part::Base), style.deal(dice, Part::Metal));
        for w in walls {
            let foot = self.on_wall(base, *w, (0.0, w.long), (-foot_m, 0.5), FOOT_OUT_M);
            let cap = self.on_wall(trim, *w, (0.0, w.long), (top - 0.22, top), BOARD_OUT_M);
            let inner = self.block(wall_wears, *w, (0.0, w.long), (-0.25, 0.0), (top - 0.32, top), BACK | TOP);
            self.near.extend([foot, cap].into_iter().chain(inner));
        }
        let w = walls[front];
        let x = w.long * 0.5;
        if w.long > 6.0 {
            let doors = [(x - 1.0, x - 0.04), (x + 0.04, x + 1.0)].map(|x| self.on_wall(Wears::Pane, w, x, (0.06, 2.35), PANE_OUT_M + 0.02));
            let frame = self.on_wall(metal, w, (x - 1.1, x + 1.1), (0.0, 2.45), PANE_OUT_M + 0.005);
            let canopy = self.block(metal, w, (x - 2.0, x + 2.0), (0.0, 1.5), (2.75, 2.92), FRONT | LEFT | RIGHT | TOP | UNDER);
            self.near.extend(doors.into_iter().chain([frame]).chain(canopy));
        }
        for at in for_machines {
            let size = Vec3::new(dice.between((1.6, 2.6)), dice.between((1.2, 1.8)), dice.between((0.9, 1.5)));
            let machine = self.stands(metal, *at, Vec2::X, size, top - 0.3, ROUND | TOP);
            self.near.extend(machine);
        }
    }

    /// How low the roof's edge comes over a wall, metres up: what stands before the wall has to end under it.
    pub(crate) fn lowest_edge(eaves: f32, pitch: f32, out: f32) -> f32 {
        eaves - pitch * out - EDGE_M - 0.15
    }
}
