//! The Roadmap's path as numbers (docs/design/roadmap-flight.md): which world comes where on it, the
//! shape it takes in the room it has, and how it moves. Nothing here draws; the website's twin is
//! web/shared/roadmap-flight.js.
//!
//! A window of places stands still on the page, in rows that turn back at each side, or one under the
//! other on a phone. `Road::at` is the world on the first place, and gliding it carries every world along
//! the path, round its turns too.

use egui::{pos2, vec2, Pos2, Rect, Vec2};

use super::{Item, Roadmap};

/// The four stretches of the path, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Done,
    Now,
    Next,
    Later,
}

impl Part {
    /// An item's stretch, by its status. What is planned for later and what is only an idea are both Later:
    /// neither has a date.
    pub fn of(status: &str) -> Part {
        match status {
            "done" => Part::Done,
            "building" => Part::Now,
            "next" => Part::Next,
            _ => Part::Later,
        }
    }
}

/// One world on the path.
pub struct World<'a> {
    pub item: &'a Item,
    /// The theme it belongs to.
    pub theme: &'a str,
    pub part: Part,
}

/// The number after the first `v0.` of a version, or 0 without one: what an item is ordered by.
fn shipped(item: &Item) -> u32 {
    let digits = |v: &str| v.split("v0.").nth(1).map(|v| v.chars().take_while(char::is_ascii_digit).collect::<String>());
    item.version.as_deref().and_then(digits).and_then(|d| d.parse().ok()).unwrap_or(0)
}

/// Every item of the themes, along the path: what is done first, the oldest first; then what is being built,
/// what is next, and what comes later, each as the file has them.
pub fn worlds(map: &Roadmap) -> Vec<World<'_>> {
    let mut all: Vec<World> = map.themes.iter().flat_map(|t| t.items.iter().map(|item| World { item, theme: &t.title, part: Part::of(&item.status) })).collect();
    all.sort_by_key(|w| (w.part, if w.part == Part::Done { shipped(w.item) } else { 0 }));
    all
}

/// The first world of a stretch.
pub fn first(worlds: &[World], part: Part) -> Option<usize> {
    worlds.iter().position(|w| w.part == part)
}

/// The path in the room it has.
pub struct Path {
    pub cols: usize,
    pub rows: usize,
    /// The size of the words on it, and a world's radius, in points.
    pub font: f32,
    pub radius: f32,
    /// From one world to the next across, and from one row to the next.
    pub step: Vec2,
    line: Vec<Pos2>,
    /// How far along the path each point of `line` is.
    far: Vec<f32>,
    /// How far along it each place is: the one before the first, the places, and the one after the last.
    places: Vec<f32>,
}

/// The least room the path is drawn in, in lines of its words: less, and the page is the list.
pub const LEAST: Vec2 = vec2(15.0, 13.0);

impl Path {
    /// The path in `room`, for words of `body` points; None where it has no room.
    pub fn new(room: Rect, body: f32) -> Option<Path> {
        let (w, h) = (room.width(), room.height());
        if w < LEAST.x * body || h < LEAST.y * body {
            return None;
        }
        let cols = ((w / (13.5 * body)) as usize).clamp(1, 5);
        let cell = w / cols as f32;
        // Alone in its row a world has its name beside it, in half the width.
        let font = (cell / if cols == 1 { 24.0 } else { 14.5 }).clamp(body, 1.6 * body);
        let mut p = if cols == 1 { Path::down(room, font) } else { Path::to_and_fro(room, cols, font) };
        p.far = p.line.iter().scan((0.0, p.line[0]), |(far, last), at| {
            *far += last.distance(*at);
            *last = *at;
            Some(*far)
        }).collect();
        // `places` holds which point of the line each is; from here on how far along.
        p.places = p.places.iter().map(|i| p.far[*i as usize]).collect();
        Some(p)
    }

    /// Rows that turn back at each side, as a road does up a hill.
    fn to_and_fro(room: Rect, cols: usize, font: f32) -> Path {
        let rows = ((room.height() / (9.0 * font)) as usize).clamp(1, 3);
        let (cell, pitch) = (room.width() / cols as f32, room.height() / rows as f32);
        let radius = (cell * 0.19).min(pitch * 0.24);
        // A world stands a little above its row's middle: its name is under it.
        let y = |row: usize| room.top() + pitch * (row as f32 + 0.5) - font * 0.9;
        let x = |col: f32| room.left() + cell * (col + 0.5);
        let bulge = cell * 0.5 - radius * 0.6;
        let (mut line, mut places) = (vec![pos2(x(-1.0), y(0))], vec![0.0]);
        for row in 0..rows {
            let back = row % 2 == 1;
            for n in 0..cols {
                places.push(line.len() as f32);
                line.push(pos2(x(if back { cols - 1 - n } else { n } as f32), y(row)));
            }
            let edge = *line.last().unwrap_or(&room.center());
            let out = if back { -1.0 } else { 1.0 };
            if row + 1 < rows {
                for step in 1..24 {
                    let turn = step as f32 / 24.0 * std::f32::consts::PI;
                    line.push(edge + vec2(out * bulge * turn.sin(), pitch * 0.5 * (1.0 - turn.cos())));
                }
            } else {
                places.push(line.len() as f32);
                line.push(edge + vec2(out * cell, 0.0));
            }
        }
        Path { cols, rows, font, radius, step: vec2(cell, pitch), line, far: Vec::new(), places }
    }

    /// One world a row, on a phone: the path swings from side to side, and a world's name stands beside it.
    fn down(room: Rect, font: f32) -> Path {
        let rows = ((room.height() / (6.5 * font)) as usize).clamp(2, 6);
        let pitch = room.height() / rows as f32;
        let radius = (room.width() * 0.14).min(pitch * 0.34);
        let swing = room.width() * 0.5 - radius * 1.7;
        let (mut line, mut places) = (Vec::new(), Vec::new());
        const STEPS: i32 = 12;
        for step in -STEPS..=rows as i32 * STEPS {
            let row = step as f32 / STEPS as f32;
            if step % STEPS == 0 {
                places.push(line.len() as f32);
            }
            line.push(pos2(room.center().x - swing * (row * std::f32::consts::PI).cos(), room.top() + pitch * (row + 0.5)));
        }
        Path { cols: 1, rows, font, radius, step: vec2(room.width(), pitch), line, far: Vec::new(), places }
    }

    /// How many places there are.
    pub fn n(&self) -> usize {
        self.cols * self.rows
    }

    /// Where the place `at` is, a fraction between two of them on the path between them, and which way the
    /// path goes there. -1 is off the page before the first, and `n` after the last.
    pub fn place(&self, at: f32) -> (Pos2, Vec2) {
        let at = (at + 1.0).clamp(0.0, self.places.len() as f32 - 1.001);
        let i = at as usize;
        let far = egui::lerp(self.places[i]..=self.places[i + 1], at - i as f32);
        let k = self.far.partition_point(|f| *f <= far).clamp(1, self.line.len() - 1);
        let (a, b) = (self.line[k - 1], self.line[k]);
        let t = (far - self.far[k - 1]) / (self.far[k] - self.far[k - 1]).max(1e-3);
        (a + (b - a) * t, (b - a).normalized())
    }

    /// Whether the row under `y` runs to the left.
    pub fn runs_back(&self, y: f32) -> bool {
        let nearest = (0..self.rows).min_by_key(|r| (self.place((r * self.cols) as f32).0.y - y).abs() as i32);
        self.cols > 1 && nearest.is_some_and(|r| r % 2 == 1)
    }

    /// The first world shown when `world` stands `rows_above` rows down.
    pub fn window(&self, world: usize, rows_above: usize, len: usize) -> usize {
        world.saturating_sub(rows_above * self.cols).min(self.last(len))
    }

    /// The last world the first place may hold.
    pub fn last(&self, len: usize) -> usize {
        len.saturating_sub(self.n())
    }
}

/// Where a person is on the path, and where it is gliding to.
#[derive(Clone, Copy, Debug, Default)]
pub struct Road {
    /// The world on the first place, a fraction while it moves.
    pub at: f32,
    pub to: f32,
    /// What is left over of the wheel or the trackpad, less than a world.
    pub spare: f32,
    /// The path as it was when a finger took hold of it.
    pub held: Option<f32>,
}

impl Road {
    /// To the world `to` on the first place: at once with `still` (Reduce motion).
    pub fn go(&mut self, to: usize, still: bool) {
        self.to = to as f32;
        if still {
            self.at = self.to;
        }
    }

    /// One frame of `dt` seconds. True while it moves.
    pub fn glide(&mut self, dt: f32) -> bool {
        if self.held.is_some() || self.at == self.to {
            return false;
        }
        self.at += (self.to - self.at) * (1.0 - (-9.0 * dt).exp());
        if (self.to - self.at).abs() < 0.004 {
            self.at = self.to;
        }
        true
    }

    /// The window that shows `world`, moved no further than it must be, and one world to spare on each side.
    pub fn show(&mut self, world: usize, path: &Path, len: usize, still: bool) {
        let (n, now) = (path.n(), self.to as usize);
        let spare = usize::from(n > 2);
        let to = if world < now + spare {
            world.saturating_sub(spare)
        } else if world + spare >= now + n {
            world + spare + 1 - n
        } else {
            now
        };
        self.go(to.min(path.last(len)), still);
    }
}

/// The world straight above (`down` false) or below the place `at` of the window that begins at `first`:
/// the same place across, in the row that runs the other way.
pub fn across(path: &Path, first: usize, at: usize, down: bool) -> Option<usize> {
    let (row, cols) = (at / path.cols, path.cols);
    let mirror = |r: usize| 2 * cols * r - 1 - at;
    if down {
        Some(first + mirror(row + 1))
    } else if row > 0 {
        Some(first + mirror(row))
    } else {
        // The row above the first is not on the page: as far back as the row below is on.
        (first + at).checked_sub(2 * (at % cols) + 1)
    }
}
