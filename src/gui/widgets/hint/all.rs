//! EVERY NAME AT ONCE, WHILE TAB IS HELD (docs/design/navigation-redesign.md 13.31, 2026-12-23; the
//! operator: "let's make it so when we're in that menu we can press/hold tab and see all the
//! titles/description stuff. Like how in the game world tab reveal interactable GUI elements."). The
//! same key as the game world's reveal (`reveal_peek`, data/keybinds.toml), so a person who changed it
//! holds the key they chose in both.
//!
//! What shows, for everything in the four corners that has a hint line (`Hint::hint_at`):
//! - an icon in a column down the window's side: its own line, where the pointer would open it;
//! - what stands in a bar (a corner, the clock, Back, the tabs, the bell, the door, the chat): a row of
//!   a list in the middle of the window by that bar, its picture, its name and what it does, in the bar's
//!   order. Side by side in a bar, their lines would lie over each other and over the columns'.
//!
//! A quick press of Tab goes on moving the keyboard one control along: the names wait for the key to be
//! held (`names_after_ms`, data/gui/navigation.json), so walking through a page never flashes them, and
//! the key's repeats move nothing while they show (engine/frame_keys.rs `keeps_tab`). With Shift, Ctrl or Alt it is another
//! key. Asked for this plainly, the words show whatever the hint mode is.
//!
//! COST: nothing kept or laid out until the key has been held; then one line of text for each control,
//! laid out each frame (egui keeps the layouts). Painted (`painted_card`), so it takes no click.

use std::sync::Arc;

use egui::{Align, Align2, Context, Galley, Id, Pos2, Rect, Response};

use super::super::icons::Icon;
use super::super::painted_card::{PaintedCard, Place};
use super::{Face, LineOf, LINE_GAP, LINE_PAD, LINE_WIDEST};
use crate::gui::layers::Layer;

const KEY: &str = "hos_all_names";
const TOLD: &str = "hos_all_names_told";
/// Between the lines, and between them and the lists in the middle.
const GAP: f32 = 16.0;
/// Between a list's rows.
const ROW_GAP: f32 = 7.0;
/// The most rows of words one control gets in a list, fewer where the window is low.
const MOST_ROWS: usize = 3;
/// An icon beside its name in a list, as a share of the name's size.
const PICTURE: f32 = 1.25;

/// One control and its line: where the button is, where the line would open, and what it says (no name
/// for one in a column whose button shows it: "How buttons show").
#[derive(Clone)]
struct Told {
    button: Rect,
    at: Pos2,
    pivot: Align2,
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
pub(super) fn tell(resp: &Response, at: Pos2, pivot: Align2, name: Option<String>, words: &str) {
    let column = pivot.y() == Align::Center;
    with(&resp.ctx, |all| {
        let own = |id: Id| id == resp.id;
        let said = all.said.take().filter(|(id, _)| own(*id)).map(|(_, n)| n);
        let picture = all.drawn.take().filter(|(id, _)| own(*id)).map(|(_, i)| i);
        // A row of a list says the name its button shows; a line beside an icon does not say it twice. The
        // further parts of a slanted corner have no name, and no row of their own.
        let name = if column { name } else { name.or(said) };
        if name.is_some() || (column && !words.is_empty()) {
            all.told.push(Told { button: resp.rect, at, pivot, name, words: words.to_string(), picture });
        }
    });
}

/// The line of the `k`th icon, and the list by the top bar (0) and the bottom one (1), by egui id.
pub(crate) fn line_id(k: usize) -> Id {
    Id::unique((KEY, "line", k))
}
pub(crate) fn list_id(k: usize) -> Id {
    Id::unique((KEY, "list", k))
}

/// Draw them all, once everything in the corners has been drawn.
pub fn finish(ctx: &Context) {
    if !on(ctx) {
        return;
    }
    let told = with(ctx, |all| std::mem::take(&mut all.told));
    let screen = ctx.content_rect();
    let face = Face::of(ctx);
    let (icons, bars): (Vec<Told>, Vec<Told>) = told.into_iter().partition(|t| t.pivot.y() == Align::Center);
    let (mut top, mut foot): (Vec<Told>, Vec<Told>) = bars.into_iter().partition(|t| t.pivot.y() == Align::TOP);
    for list in [&mut top, &mut foot] {
        list.sort_by(|a, b| a.button.center().x.total_cmp(&b.button.center().x));
    }
    // A third of the window each: the lines from the left, the lists, the lines from the right; the
    // lines go further where the lists leave the room.
    let wish = [&top, &foot].map(|list| List::lay(ctx, &face, list, LINE_WIDEST, 1).size.x).into_iter().fold(0.0, f32::max);
    let side = (screen.width() / 3.0).max((screen.width() - wish) * 0.5 - 2.0 * GAP);
    let (mut from, mut to) = (screen.left() + GAP, screen.right() - GAP);
    for (k, t) in icons.iter().enumerate() {
        let right = t.pivot.x() == Align::RIGHT;
        let past = if right { screen.right() - t.at.x } else { t.at.x - screen.left() };
        let line = LineOf { at: t.at, pivot: t.pivot, tall: t.button.height(), name: t.name.as_deref(), words: &t.words };
        let r = face.line(ctx, line_id(k), line, Some(side - past));
        if right {
            to = to.min(r.left() - GAP);
        } else {
            from = from.max(r.right() + GAP);
        }
    }
    let room = to - from;
    // Up to three rows of words each, as many as the window's height has room for between the two bars: the
    // shorter list's first.
    let high = match (top.first(), foot.first()) {
        (Some(a), Some(b)) => b.at.y - a.at.y - GAP,
        _ => f32::INFINITY,
    };
    let told = [&top, &foot];
    let mut lists = told.map(|list| List::lay(ctx, &face, list, room, 1));
    let shorter = usize::from(foot.len() <= top.len());
    for rows in 2..=MOST_ROWS {
        for k in [shorter, 1 - shorter] {
            let more = List::lay(ctx, &face, told[k], room, rows);
            if more.size.y + lists[1 - k].size.y <= high {
                lists[k] = more;
            }
        }
    }
    for (k, (list, told)) in lists.into_iter().zip(told).enumerate() {
        if let Some(first) = told.first() {
            let pivot = if k == 0 { Align2::CENTER_TOP } else { Align2::CENTER_BOTTOM };
            // In the middle of the window where the lines leave it the room, else of what they leave.
            let half = list.size.x * 0.5;
            let x = screen.center().x.clamp((from + half).min(to - half), (to - half).max(from + half));
            list.paint(ctx, &face, list_id(k), Place::At(egui::pos2(x, first.at.y), pivot));
        }
    }
}

/// A bar's controls laid out as a list: the picture, the name, what it does.
struct List {
    rows: Vec<(Option<Icon>, Arc<Galley>, Arc<Galley>)>,
    /// How wide the pictures' column and the names' are, each with the room after it.
    picture: f32,
    names: f32,
    /// The whole card, its margins and its line included.
    size: egui::Vec2,
}

impl List {
    /// `told` in a card at most `room` wide, each control's words on `rows` lines at most.
    fn lay(ctx: &Context, face: &Face, told: &[Told], room: f32, rows: usize) -> Self {
        let picture = if told.iter().any(|t| t.picture.is_some()) { face.big.size * PICTURE + LINE_GAP * 0.75 } else { 0.0 };
        let names: Vec<_> = told.iter().map(|t| face.name(ctx, t.name.as_deref().unwrap_or_default())).collect();
        let wide = names.iter().map(|n| face.bold_width(n)).fold(0.0, f32::max) + LINE_GAP;
        let edge = 2.0 * (LINE_GAP + face.frame.stroke.width);
        let words = (room.min(LINE_WIDEST) - edge - picture - wide).max(LINE_WIDEST * 0.1);
        let rows: Vec<_> = told.iter().zip(names).map(|(t, n)| (t.picture.clone(), n, face.words(ctx, &t.words, words, rows))).collect();
        let said = rows.iter().map(|(_, _, w)| w.size().x).fold(0.0, f32::max);
        let mut list = List { rows, picture, names: wide, size: egui::Vec2::ZERO };
        let tall: f32 = (0..list.rows.len()).map(|k| list.tall(face, k)).sum::<f32>() + ROW_GAP * list.rows.len().saturating_sub(1) as f32;
        list.size = egui::vec2(picture + wide + said + edge, tall + 2.0 * (LINE_PAD + face.frame.stroke.width));
        list
    }

    /// How tall its `k`th row is.
    fn tall(&self, face: &Face, k: usize) -> f32 {
        let (picture, name, words) = &self.rows[k];
        let picture = if picture.is_some() { face.big.size * PICTURE } else { 0.0 };
        picture.max(name.size().y).max(words.size().y)
    }

    fn paint(self, ctx: &Context, face: &Face, id: Id, place: Place) {
        let inner = self.size - 2.0 * egui::vec2(LINE_GAP + face.frame.stroke.width, LINE_PAD + face.frame.stroke.width);
        PaintedCard::new(face.frame)
            .block(inner, |p, r| {
                let mut y = r.top();
                for k in 0..self.rows.len() {
                    let tall = self.tall(face, k);
                    let (picture, name, words) = &self.rows[k];
                    if let Some(icon) = picture {
                        let size = face.big.size * PICTURE;
                        icon.paint(p, Rect::from_center_size(egui::pos2(r.left() + size * 0.5, y + tall * 0.5), egui::Vec2::splat(size)), face.strong);
                    }
                    let level = |g: &Galley| y + (tall - g.size().y) * 0.5;
                    super::paint_bold(p, egui::pos2(r.left() + self.picture, level(name)), name.clone(), face.big.size, face.strong);
                    p.galley(egui::pos2(r.left() + self.picture + self.names, level(words)), words.clone(), face.ink);
                    y += tall + ROW_GAP;
                }
            })
            .paint(ctx, id, Layer::Tooltip, place);
    }
}
