//! EVERY NAME AT ONCE, WHILE TAB IS HELD (docs/design/navigation-redesign.md 13.31, 2026-12-23; the
//! operator: "let's make it so when we're in that menu we can press/hold tab and see all the
//! titles/description stuff. Like how in the game world tab reveal interactable GUI elements."). The
//! same key as the game world's reveal (`reveal_peek`, data/keybinds.toml), so a person who changed it
//! holds the key they chose in both.
//!
//! What shows, for everything in the four corners that has a hint line (`Hint::hint_at`):
//! - an icon in a column down the window's side: its own line, where the pointer would open it;
//! - what stands in a bar (a corner, the clock, Back, the tabs, the bell, the door, the chat): a row of its
//!   corner's list, its picture, its name and what it does, from the corner on. Side by side in a bar, their
//!   lines would lie over each other and over the columns'. The top left corner's list hangs from the bar in
//!   the middle of the window; each other corner's stands at the window's side with a corner on the tip of its
//!   column's slanted end, its pictures over the column's icons (the operator, 2026-12-24: "Move that tool tip
//!   to the left left of the screen touching the screen edge. The bottom left of the tooltip is the tip of the
//!   green arrow. Do the same for blue and gray. Keep red top middle."). In a window too low for that, a side's
//!   lists stand in the middle by their bars.
//!
//! Each is in its button's own colours (13.34, 2026-12-24, the operator: "Color code the tooltips to its
//! button."): an icon's line in its column's, a list's every row in its own control's, so a list fades as
//! its bar does.
//!
//! A quick press of Tab goes on moving the keyboard one control along: the names wait for the key to be
//! held (`names_after_ms`, data/gui/navigation.json), so walking through a page never flashes them, and
//! the key's repeats move nothing while they show (engine/frame_keys.rs `keeps_tab`). With Shift, Ctrl
//! or Alt it is another key. Asked for this plainly, the words show whatever the hint mode is.
//!
//! COST: nothing kept or laid out until the key has been held; then one line of text for each control,
//! laid out each frame (egui keeps the layouts). Painted (`painted_card`), so it takes no click.

use std::sync::Arc;

use egui::{Align, Align2, Context, Galley, Id, Pos2, Rect, Response};

use super::super::icons::Icon;
use super::super::painted_card::{PaintedCard, Place};
use super::{Face, LineOf, LINE_GAP, LINE_PAD, LINE_WIDEST};
use crate::gui::layers::Layer;
use crate::gui::theme::Tint;

const KEY: &str = "hos_all_names";
const TOLD: &str = "hos_all_names_told";
/// Between the lines, and between them and the lists in the middle.
const GAP: f32 = 16.0;
/// Between two lists at one side of the window.
const SIDE_GAP: f32 = 4.0;
/// Between a list's rows.
const ROW_GAP: f32 = 7.0;
/// The most rows of words one control gets in a list, fewer where the window is low.
const MOST_ROWS: usize = 3;
/// An icon beside its name in a list, as a share of the name's size.
const PICTURE: f32 = 1.25;

/// One control and its line: where the button is, where the line would open, its colours, and what it says
/// (no name for one in a column whose button shows it: "How buttons show").
#[derive(Clone)]
struct Told {
    button: Rect,
    at: Pos2,
    pivot: Align2,
    tint: Tint,
    name: Option<String>,
    words: String,
    picture: Option<Icon>,
}

/// The key: the last pass a page with the corners was drawn, when the key went down, and whether it has
/// been held long enough.
#[derive(Clone, Copy, Default)]
struct Held {
    pass: u64,
    since: Option<f64>,
    on: bool,
}

/// This frame's lines, and what the control being drawn calls itself and shows.
#[derive(Clone, Default)]
struct All {
    said: Option<(Id, String)>,
    drawn: Option<(Id, Icon)>,
    told: Vec<Told>,
}

fn with<T>(ctx: &Context, f: impl FnOnce(&mut All) -> T) -> T {
    ctx.data_mut(|d| f(d.get_temp_mut_or_default::<All>(Id::unique(TOLD))))
}

fn held_now(ctx: &Context) -> Held {
    ctx.data(|d| d.get_temp(Id::unique(KEY))).unwrap_or_default()
}

/// Start a frame of the corners: `held`, whether the reveal key is down, and how long it is held before
/// the names show.
pub fn begin(ctx: &Context, held: bool, after_ms: u64) {
    let (now, other_key, tab) = ctx.input(|i| (i.time, i.modifiers.any(), i.key_down(egui::Key::Tab)));
    // A key that types (the reveal moved off Tab) is for the text box while one is in use.
    let held = held && !other_key && (tab || !ctx.text_edit_focused());
    let pass = ctx.cumulative_pass_nr();
    let was = held_now(ctx);
    // A key held since another page, or since the game, starts its wait here.
    let since = held.then(|| was.since.filter(|_| was.pass + 1 >= pass).unwrap_or(now));
    let left = since.map(|s| s + after_ms as f64 / 1000.0 - now);
    let on = left.is_some_and(|left| left <= 0.0);
    ctx.data_mut(|d| d.insert_temp(Id::unique(KEY), Held { pass, since, on }));
    if on {
        with(ctx, |all| all.told.clear());
    } else if let Some(left) = left {
        ctx.request_repaint_after_secs(left as f32);
    }
}

/// Whether the names show in the frame being drawn.
pub fn on(ctx: &Context) -> bool {
    let held = held_now(ctx);
    held.on && held.pass == ctx.cumulative_pass_nr()
}

/// Whether the names are on the screen now, asked between frames (engine/frame_keys.rs, for the key's repeats).
pub fn showing(ctx: &Context) -> bool {
    let held = held_now(ctx);
    held.on && held.pass + 1 >= ctx.cumulative_pass_nr()
}

/// What this control is called, for one that shows its own name (an icon alone says `called`), or
/// something else (`known_as`: the clock).
pub(crate) fn say(resp: &Response, name: &str) {
    if on(&resp.ctx) {
        with(&resp.ctx, |all| all.said = Some((resp.id, name.to_string())));
    }
}

/// The picture this control shows, kept for its row in a list.
pub(super) fn drawn(resp: &Response, icon: impl FnOnce() -> Option<Icon>) {
    if on(&resp.ctx) {
        let icon = icon().map(|i| (resp.id, i));
        with(&resp.ctx, |all| all.drawn = icon);
    }
}

/// Keep this control's line for [`finish`].
pub(super) fn tell(resp: &Response, at: Pos2, pivot: Align2, tint: Tint, name: Option<String>, words: &str) {
    let column = pivot.y() == Align::Center;
    with(&resp.ctx, |all| {
        let own = |id: Id| id == resp.id;
        let said = all.said.take().filter(|(id, _)| own(*id)).map(|(_, n)| n);
        let picture = all.drawn.take().filter(|(id, _)| own(*id)).map(|(_, i)| i);
        // A row of a list says the name its button shows (WIP, where its hint under the pointer opens with
        // "Unfinished software warning"); a line beside an icon does not say it twice. The
        // further parts of a slanted corner have no name, and no row of their own.
        let name = if column { name } else { said.or(name) };
        if name.is_some() || (column && !words.is_empty()) {
            all.told.push(Told { button: resp.rect, at, pivot, tint, name, words: words.to_string(), picture });
        }
    });
}

/// The line of the `k`th icon, and the lists: by the top bar (0) and the bottom one (1) in the middle, and at the
/// tip of the bottom left (2), the top right (3) and the bottom right (4) column; by egui id.
pub(crate) fn line_id(k: usize) -> Id {
    Id::unique((KEY, "line", k))
}
pub(crate) fn list_id(k: usize) -> Id {
    Id::unique((KEY, "list", k))
}

/// Where the corners end, for the lists.
pub struct Ends {
    /// The tip of each column's slanted end, at the window's side, in `Corner::ALL`'s order: top left, top
    /// right, bottom left, bottom right.
    pub tips: [f32; 4],
    /// Where the top right corner's controls begin in the top bar.
    pub right_from: f32,
    /// How wide an icon's place in a column is.
    pub icon: f32,
}

/// Draw them all, once everything in the corners has been drawn.
pub fn finish(ctx: &Context, ends: impl FnOnce() -> Ends) {
    if !on(ctx) {
        return;
    }
    let ends = ends();
    let told = with(ctx, |all| std::mem::take(&mut all.told));
    let screen = ctx.content_rect();
    let face = Face::of(ctx);
    let (icons, bars): (Vec<Told>, Vec<Told>) = told.into_iter().partition(|t| t.pivot.y() == Align::Center);
    // Each bar's controls by their corner, from the corner on.
    let mut own: [Vec<Told>; 4] = Default::default();
    for t in bars {
        let (top, x) = (t.pivot.y() == Align::TOP, t.button.center().x);
        let right = x >= if top { ends.right_from } else { screen.center().x };
        own[usize::from(!top) * 2 + usize::from(right)].push(t);
    }
    for (k, list) in own.iter_mut().enumerate() {
        list.sort_by(|a, b| a.button.center().x.total_cmp(&b.button.center().x));
        if k % 2 == 1 {
            list.reverse();
        }
    }
    // A side's lists stand at its tips where it is tall enough for them with a row of words each.
    let edge = |k: usize| Some(Edge { right: k % 2 == 1, icon: ends.icon });
    let tall = |k: usize| if own[k].is_empty() { 0.0 } else { List::lay(ctx, &face, &own[k], LINE_WIDEST, 1, edge(k)).size.y };
    let room = [ends.tips[2] - ends.tips[0], ends.tips[3] - ends.tips[1]];
    let at_tips = [tall(2) <= room[0], tall(1) + SIDE_GAP + tall(3) <= room[1]];
    let [mut top, right_top, left_foot, right_foot] = own;
    let mut foot = Vec::new();
    let mut sides: [[Vec<Told>; 2]; 2] = Default::default();
    if at_tips[0] {
        sides[0][1] = left_foot;
    } else {
        foot.extend(left_foot);
    }
    if at_tips[1] {
        sides[1] = [right_top, right_foot];
    } else {
        // In the middle they go on in their bar's order.
        top.extend(right_top.into_iter().rev());
        foot.extend(right_foot.into_iter().rev());
    }

    // A third of the window each: the lines from the left, the lists in the middle, the lines from the right;
    // the lines go further where the lists leave the room.
    let wish = [&top, &foot].map(|list| List::lay(ctx, &face, list, LINE_WIDEST, 1, None).size.x).into_iter().fold(0.0, f32::max);
    let side = (screen.width() / 3.0).max((screen.width() - wish) * 0.5 - 2.0 * GAP);
    let (mut from, mut to) = (screen.left() + GAP, screen.right() - GAP);
    for (k, t) in icons.iter().enumerate() {
        let right = t.pivot.x() == Align::RIGHT;
        let past = if right { screen.right() - t.at.x } else { t.at.x - screen.left() };
        let line = LineOf { at: t.at, pivot: t.pivot, tint: t.tint, tall: t.button.height(), name: t.name.as_deref(), words: &t.words };
        let r = face.line(ctx, line_id(k), line, Some(side - past));
        if right {
            to = to.min(r.left() - GAP);
        } else {
            from = from.max(r.right() + GAP);
        }
    }
    let wide = to - from;
    let high = match (top.first(), foot.first()) {
        (Some(a), Some(b)) => b.at.y - a.at.y - GAP,
        _ => f32::INFINITY,
    };
    let mut middle = Vec::new();
    for (k, (list, told)) in List::two(ctx, &face, [&top, &foot], wide, high, [None, None]).into_iter().zip([&top, &foot]).enumerate() {
        if let Some(first) = told.first() {
            let pivot = if k == 0 { Align2::CENTER_TOP } else { Align2::CENTER_BOTTOM };
            // In the middle of the window where the lines leave it the room, else of what they leave.
            let half = list.size.x * 0.5;
            let x = screen.center().x.clamp((from + half).min(to - half), (to - half).max(from + half));
            middle.push(list.paint(ctx, &face, list_id(k), Place::At(egui::pos2(x, first.at.y), pivot)));
        }
    }
    // The lists at the tips, each as far as the middle of the window at most, and clear of a list there.
    for (s, told) in sides.iter().enumerate() {
        let right = s == 1;
        let (upper, lower) = (ends.tips[s], ends.tips[2 + s]);
        let side = if right { screen.right() } else { screen.left() };
        let clear = middle.iter().filter(|m| m.top() < lower && upper < m.bottom()).map(|m| if right { side - m.right() } else { m.left() - side });
        let wide = clear.fold(screen.width() * 0.5, f32::min) - GAP;
        let edges = [edge(s), edge(s)];
        for (k, list) in List::two(ctx, &face, [&told[0], &told[1]], wide, lower - upper - SIDE_GAP, edges).into_iter().enumerate() {
            if !told[k].is_empty() {
                let x = if right { Align::RIGHT } else { Align::LEFT };
                let (y, pivot) = if k == 0 { (upper, Align2([x, Align::TOP])) } else { (lower, Align2([x, Align::BOTTOM])) };
                let id = if k == 0 { 3 } else { 2 + 2 * s };
                list.paint(ctx, &face, list_id(id), Place::At(egui::pos2(side, if right { y + 6.0 } else { y }), pivot));
            }
        }
    }
}

/// A list at the window's side: which side, and how wide the icons' place there is.
#[derive(Clone, Copy)]
struct Edge {
    right: bool,
    icon: f32,
}

/// A control's row in a list: its picture, its name, what it does, and its colours.
struct Row {
    picture: Option<Icon>,
    name: Arc<Galley>,
    words: Arc<Galley>,
    tint: Tint,
}

/// A bar's controls laid out as a list, each on a band of its own button's colour from one side of the card
/// to the other; at the window's right side the same leftwards, as the lines there are.
struct List {
    rows: Vec<Row>,
    edge: Option<Edge>,
    /// From the card's own side: the middle of the pictures, where the names begin, and where the words do.
    picture: f32,
    name: f32,
    words: f32,
    /// The whole card, its margins and its line included.
    size: egui::Vec2,
}

impl List {
    /// `told` in a card at most `room` wide, each control's words on `rows` lines at most.
    fn lay(ctx: &Context, face: &Face, told: &[Told], room: f32, rows: usize, edge: Option<Edge>) -> Self {
        let margin = LINE_GAP + face.frame.stroke.width;
        let picture = face.big.size * PICTURE;
        let (picture, name) = match edge {
            // Over the icons of the column whose tip it stands on, its names where their names begin.
            Some(e) => (e.icon * 0.5, e.icon + LINE_GAP),
            None if told.iter().any(|t| t.picture.is_some()) => (margin + picture * 0.5, margin + picture + LINE_GAP * 0.75),
            None => (margin, margin),
        };
        let names: Vec<_> = told.iter().map(|t| face.name(ctx, t.name.as_deref().unwrap_or_default(), t.tint.ink)).collect();
        let words = name + names.iter().map(|n| face.bold_width(n)).fold(0.0, f32::max) + LINE_GAP;
        let wide = (room.min(LINE_WIDEST) - words - margin).max(LINE_WIDEST * 0.1);
        let right = edge.is_some_and(|e| e.right);
        let row = |(t, name): (&Told, Arc<Galley>)| Row { picture: t.picture.clone(), name, words: face.words(ctx, &t.words, t.tint.quiet, wide, rows, right), tint: t.tint };
        let rows: Vec<Row> = told.iter().zip(names).map(row).collect();
        let said = rows.iter().map(|r| r.words.size().x).fold(0.0, f32::max);
        let mut list = List { rows, edge, picture, name, words, size: egui::Vec2::ZERO };
        let tall: f32 = (0..list.rows.len()).map(|k| list.tall(face, k)).sum::<f32>() + ROW_GAP * list.rows.len().saturating_sub(1) as f32;
        list.size = egui::vec2(words + said + margin, tall + 2.0 * (LINE_PAD + face.frame.stroke.width));
        list
    }

    /// Two lists over each other, up to three rows of words a control, as many as `high` has room for: the
    /// shorter list's first.
    fn two(ctx: &Context, face: &Face, told: [&[Told]; 2], room: f32, high: f32, edges: [Option<Edge>; 2]) -> [List; 2] {
        let lay = |k: usize, rows| List::lay(ctx, face, told[k], room, rows, edges[k]);
        let tall = |l: &List| if l.rows.is_empty() { 0.0 } else { l.size.y };
        let mut lists = [lay(0, 1), lay(1, 1)];
        let shorter = usize::from(told[1].len() <= told[0].len());
        for rows in 2..=MOST_ROWS {
            for k in [shorter, 1 - shorter] {
                let more = lay(k, rows);
                if tall(&more) + tall(&lists[1 - k]) <= high {
                    lists[k] = more;
                }
            }
        }
        lists
    }

    /// How tall its `k`th row is.
    fn tall(&self, face: &Face, k: usize) -> f32 {
        let row = &self.rows[k];
        let picture = if row.picture.is_some() { face.big.size * PICTURE } else { 0.0 };
        picture.max(row.name.size().y).max(row.words.size().y)
    }

    fn paint(self, ctx: &Context, face: &Face, id: Id, place: Place) -> Rect {
        let margin = egui::vec2(LINE_GAP + face.frame.stroke.width, LINE_PAD + face.frame.stroke.width);
        let right = self.edge.is_some_and(|e| e.right);
        // The card is the first row's, the corner's own: its edge is the whole list's.
        let mut frame = self.rows.first().map_or(face.frame, |r| face.card(r.tint));
        if self.edge.is_some() {
            // Square where it meets the window's side.
            let round = frame.corner_radius;
            frame.corner_radius = if right { egui::CornerRadius { ne: 0, se: 0, ..round } } else { egui::CornerRadius { nw: 0, sw: 0, ..round } };
        }
        let line = frame.stroke.width;
        PaintedCard::new(frame)
            .block(self.size - 2.0 * margin, |p, r| {
                let card = r.expand2(margin);
                let inside = card.shrink(line);
                // `from` its own side on, for something `wide`.
                let x = |from: f32, wide: f32| if right { card.right() - from - wide } else { card.left() + from };
                let mut y = r.top();
                for k in 0..self.rows.len() {
                    let tall = self.tall(face, k);
                    let Row { picture, name, words, tint } = &self.rows[k];
                    // Its band: to the middle of the room between two rows, the ends' to the card's own.
                    let (first, last) = (k == 0, k + 1 == self.rows.len());
                    let top = if first { inside.top() } else { y - ROW_GAP * 0.5 };
                    let foot = if last { inside.bottom() } else { y + tall + ROW_GAP * 0.5 };
                    let mut round = frame.corner_radius - line.round() as u8;
                    if !first {
                        (round.nw, round.ne) = (0, 0);
                    }
                    if !last {
                        (round.sw, round.se) = (0, 0);
                    }
                    p.rect_filled(Rect::from_x_y_ranges(inside.x_range(), top..=foot), round, self.rows[0].tint.ground);
                    if let Some(icon) = picture {
                        icon.paint(p, Rect::from_center_size(egui::pos2(x(self.picture, 0.0), y + tall * 0.5), egui::Vec2::splat(face.big.size * PICTURE)), tint.ink);
                    }
                    let level = |g: &Galley| y + (tall - g.size().y) * 0.5;
                    super::paint_bold(p, egui::pos2(x(self.name, face.bold_width(name)), level(name)), name.clone(), face.big.size, tint.ink);
                    // Words that end at the right are laid out from there.
                    p.galley(egui::pos2(x(self.words, 0.0), level(words)), words.clone(), tint.quiet);
                    y += tall + ROW_GAP;
                }
            })
            .paint(ctx, id, Layer::Tooltip, place)
    }
}
