//! EVERY BUTTON'S NAME AT ONCE (docs/design/navigation-redesign.md 13.33, 2026-12-28; the operator: "We need a
//! button somewhere that makes all the buttons have their tooltips."). The question mark at the end of System's
//! column (pages/menu/realm_buttons.rs `Slot::Names`) and the key `show_names` (data/keybinds.toml) turn it on:
//! - an icon in a column shows its own line, as under the pointer ([`super::line`]), on two rows at most, so none
//!   lies on the next; one whose name stands on it (13.36) a line with only what it does;
//! - an icon in a bar (Back, Forward, a tab without its word, the bell, the language, the door, the chat) shows its
//!   name alone with its picture before it, in the bar where that is free, else past the bar's edge;
//! - an icon on the page itself shows its name alone beside it, over empty page where there is a choice, and one with
//!   no free place beside it shows none. A name several of them have (Mute room, on every room's row) shows once, at
//!   the first in sight with a place, after the names only one has: those are never left out for it (issue 210).
//!
//! What shows its own word in a bar or on the page needs nothing. The names cover no button, so every button can still be pressed. A press
//! anywhere, the button or the key again, Escape (engine/frame_keys.rs) or another page takes them away; nothing
//! is kept. Whoever turns it on asks for the words, so they show in the Off hint mode too. The website's twin is
//! web/shared/every-name.js.
//!
//! COST: nothing while it is off. On, one layout of text for each button a frame (egui keeps the layouts), and the
//! one pass over the placed names that the Maps' labels take (widgets/label_placer.rs).

use egui::{Align, Align2, Context, Id, LayerId, Pos2, Rect, Response, Shape, Vec2};

use super::super::icons::{self, Icon};
use super::super::label_placer::{LabelPlacer, LABEL_GAP};
use crate::gui::layers::{self, Layer};

const OPEN_ID: &str = "hos_every_name";
const TOLD_ID: &str = "hos_every_name_told";
/// The widest and tallest a control on the page is that counts as an icon.
const ICON_MOST: f32 = 72.0;
/// A line beside a column goes a third of the way into the window at most, in a narrow one up to this many points
/// where that leaves [`MIDDLE`] between the two sides, for the bars' names.
const LINE_LEAST: f32 = 460.0;
const MIDDLE: f32 = 260.0;
/// The widest a name stands before "…".
const NAME_MOST: f32 = 240.0;
/// Rows of names under or over a row of icons that stand closer than their names are long: on the page, past a bar.
const ROWS: usize = 4;
const BAR_ROWS: usize = 8;
/// How far a bar's name moves along at a time until it finds a free place.
const STEP: f32 = 8.0;
/// Inside a name's card, at its sides and over and under it.
const PAD: Vec2 = Vec2::new(8.0, 3.0);

/// Turned on in the pass `since`; `seen`: the last pass [`finish`] ran in; `page`: the page it was turned on over.
#[derive(Clone, Copy)]
struct Open {
    since: u64,
    seen: u64,
    page: Option<Id>,
}

/// Where a control stands: in a column or a bar, with the place its hint opens at, or on the page, in its layer.
#[derive(Clone, Copy, PartialEq)]
enum Spot {
    Column(Pos2, Align2),
    Bar(Pos2, Align2),
    Page(LayerId),
}

#[derive(Clone)]
struct Told {
    id: Id,
    button: Rect,
    spot: Spot,
    name: Option<String>,
    words: String,
    picture: Option<Icon>,
}

/// This frame's controls, and the picture the one being drawn shows.
#[derive(Clone, Default)]
struct All {
    picture: Option<(Id, Icon)>,
    told: Vec<Told>,
}

fn with<T>(ctx: &Context, f: impl FnOnce(&mut All) -> T) -> T {
    ctx.data_mut(|d| f(d.get_temp_mut_or_default::<All>(Id::unique(TOLD_ID))))
}

fn open(ctx: &Context) -> Option<Open> {
    let pass = ctx.cumulative_pass_nr();
    // A page without the corners' frame (the world, the title screen) never finishes it: it is over there.
    ctx.data(|d| d.get_temp::<Open>(Id::unique(OPEN_ID))).filter(|o| o.seen + 1 >= pass)
}

/// Whether every name shows.
pub fn on(ctx: &Context) -> bool {
    open(ctx).is_some()
}

/// Turn it on, or off when it is on.
pub fn toggle(ctx: &Context) {
    if off(ctx) {
        return;
    }
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(Id::unique(OPEN_ID), Open { since: pass, seen: pass, page: None }));
    ctx.request_repaint();
}

/// Take the names away; whether they showed.
pub fn off(ctx: &Context) -> bool {
    let was = on(ctx);
    ctx.data_mut(|d| {
        d.remove::<Open>(Id::unique(OPEN_ID));
        d.remove::<All>(Id::unique(TOLD_ID));
    });
    if was {
        ctx.request_repaint();
    }
    was
}

/// The picture this control shows in a bar, for its name ([`super::Hint::pictured`]).
pub(super) fn picture(resp: &Response, icon: &str) {
    if on(&resp.ctx) {
        let icon = icons::named(icon).map(|i| (resp.id, i));
        with(&resp.ctx, |all| all.picture = icon);
    }
}

/// Keep a control of the corners for [`finish`]: its line opens at `at`, from the side of a column's button or past
/// the edge of a bar.
pub(super) fn corner(resp: &Response, at: Pos2, pivot: Align2, name: Option<String>, words: &str) {
    let spot = if pivot.y() == Align::Center { Spot::Column(at, pivot) } else { Spot::Bar(at, pivot) };
    with(&resp.ctx, |all| {
        let picture = all.picture.take().filter(|(id, _)| *id == resp.id).map(|(_, i)| i);
        all.told.push(Told { id: resp.id, button: resp.rect, spot, name, words: words.to_string(), picture });
    });
}

/// Keep an icon on the page for [`finish`]: a button about as large as an icon, as much of it as the page shows,
/// with nothing over it.
pub(super) fn page(resp: &Response, name: &str) {
    let (ctx, seen) = (&resp.ctx, resp.interact_rect);
    if !(resp.sense.senses_click() || !resp.enabled()) || !seen.is_positive() || seen.size().max_elem() > ICON_MOST {
        return;
    }
    let typed = egui::widgets::text_edit::TextEditState::load(ctx, resp.id).is_some();
    if typed || ctx.layer_id_at(seen.center()).is_some_and(|top| top != resp.layer_id) {
        return;
    }
    with(ctx, |all| {
        if all.told.iter().all(|t| t.id != resp.id) {
            all.told.push(Told { id: resp.id, button: seen, spot: Spot::Page(resp.layer_id), name: Some(name.to_string()), words: String::new(), picture: None });
        }
    });
}

/// The `k`th column's line, by egui id.
fn line_id(k: usize) -> Id {
    Id::unique((OPEN_ID, "line", k))
}

/// Where each name went this pass, for the tests: the button, what it says, and where.
#[cfg(test)]
pub(crate) type Went = Vec<(Rect, String, Rect)>;
#[cfg(test)]
pub(crate) fn went(ctx: &Context) -> Went {
    ctx.data(|d| d.get_temp(Id::unique((OPEN_ID, "went")))).unwrap_or_default()
}

/// Draw every name, once everything on `page` is drawn (gui/dispatch.rs), or take them away: after a press, or on
/// another page than the one they were asked for on.
pub fn finish(ctx: &Context, page: impl std::hash::Hash + std::fmt::Debug) {
    let Some(mut open) = open(ctx) else { return };
    let (pass, page) = (ctx.cumulative_pass_nr(), Id::unique(page));
    let told = with(ctx, |all| std::mem::take(&mut all.told));
    let fresh = open.since == pass;
    if !fresh && (open.page.is_some_and(|p| p != page) || ctx.input(|i| i.pointer.any_released())) {
        off(ctx);
        return;
    }
    (open.seen, open.page) = (pass, Some(page));
    ctx.data_mut(|d| d.insert_temp(Id::unique(OPEN_ID), open));
    if fresh {
        // Turned on in the middle of this pass: what was drawn before it told nothing.
        ctx.request_repaint();
        return;
    }

    let screen = ctx.content_rect();
    let style = ctx.global_style();
    let (font, ink) = (egui::TextStyle::Body.resolve(&style), style.visuals.strong_text_color());
    // Held a point less apart than the rows stand, so the next row is free.
    let mut free = LabelPlacer::new(screen, LABEL_GAP - 1.0);
    told.iter().for_each(|t| free.reserve_exact(t.button));

    let reach = (screen.width() / 3.0).max(LINE_LEAST.min((screen.width() - MIDDLE) * 0.5));
    let mut lines: Vec<Rect> = Vec::new();
    #[cfg(test)]
    let mut went: Went = Vec::new();
    for t in &told {
        // One that shows its own name was called nothing: its line says only what it does.
        let Spot::Column(at, pivot) = t.spot else { continue };
        if t.name.is_none() && t.words.is_empty() {
            continue;
        }
        let past = if pivot.x() == Align::RIGHT { screen.right() - at.x } else { at.x - screen.left() };
        let r = super::paint_line(ctx, line_id(lines.len()), t.button, at, pivot, t.name.clone(), &t.words, Some(reach - past));
        free.reserve_exact(r);
        // The window's side, its whole height: the columns' alone.
        free.reserve_exact(Rect::from_x_y_ranges(t.button.x_range(), screen.y_range()));
        lines.push(r);
        #[cfg(test)]
        went.push((t.button, t.name.clone().unwrap_or_default(), r));
    }

    // A bar's from its end inward, so they read in the order of their icons.
    let from_left = |t: &Told| t.button.center().x < screen.center().x;
    let mut bars: Vec<&Told> = told.iter().filter(|t| matches!(t.spot, Spot::Bar(..)) && t.picture.is_some()).collect();
    bars.sort_by(|a, b| {
        let along = a.button.left().total_cmp(&b.button.left());
        from_left(b).cmp(&from_left(a)).then(if from_left(a) { along } else { along.reverse() })
    });
    // The page's icons with the same name together, those whose name only one has first; each in reading order, one that
    // a column's line lies over after those in sight.
    let under = |t: &Told| lines.iter().any(|l| l.contains(t.button.center()));
    let mut pages: Vec<&Told> = told.iter().filter(|t| matches!(t.spot, Spot::Page(_))).collect();
    pages.sort_by(|a, b| under(a).cmp(&under(b)).then(a.button.top().total_cmp(&b.button.top())).then(a.button.left().total_cmp(&b.button.left())));
    let mut named: Vec<Vec<&Told>> = Vec::new();
    for t in pages {
        match named.iter_mut().find(|same| same[0].name == t.name) {
            Some(same) => same.push(t),
            None => named.push(vec![t]),
        }
    }
    named.sort_by_key(|same| same.len() > 1);
    let words_there = words_on(ctx, &told);
    let empty = |r: &Rect| !words_there.iter().any(|w| w.intersects(*r));

    let picture = font.size * 1.2;
    let mut cards = Vec::new();
    for same in bars.into_iter().map(|t| vec![t]).chain(named) {
        let t = same[0];
        let Some(name) = &t.name else { continue };
        let mut job = egui::text::LayoutJob::simple(name.clone(), font.clone(), ink, NAME_MOST);
        job.wrap.max_rows = 1;
        let words = ctx.fonts_mut(|f| f.layout_job(job));
        let before = if t.picture.is_some() { picture + PAD.x } else { 0.0 };
        let size = Vec2::new(before + super::bold_width(&words, font.size), words.size().y.max(if t.picture.is_some() { picture } else { 0.0 })) + 2.0 * PAD;
        let place = match t.spot {
            Spot::Bar(at, pivot) => free.place(along_a_bar(screen, t.button, at.y, pivot.y() == Align::TOP, from_left(t), size)).map(|r| (t, r)),
            _ => same
                .iter()
                .find_map(|t| free.place(beside(t.button, size).filter(empty)).map(|r| (*t, r)))
                .or_else(|| same.iter().find_map(|t| free.place(beside(t.button, size)).map(|r| (*t, r)))),
        };
        if let Some((t, r)) = place {
            cards.push((t, r, words, before));
            #[cfg(test)]
            went.push((t.button, name.clone(), r));
        }
    }
    #[cfg(test)]
    ctx.data_mut(|d| d.insert_temp(Id::unique((OPEN_ID, "went")), went));

    let p = layers::painter(ctx, Id::unique((OPEN_ID, "names")), Layer::Tooltip);
    let (fill, edge, round) = (style.visuals.window_fill, style.visuals.window_stroke, egui::CornerRadius::same(4));
    // A name a row or more away from its icon: a line to it, under the names and the columns' lines it passes.
    let leads = layers::painter(ctx, Id::unique((OPEN_ID, "leads")), Layer::Urgent);
    for (t, r, ..) in cards.iter().filter(|(t, r, ..)| matches!(t.spot, Spot::Page(_)) && gap(t.button, *r) > 2.0 * LABEL_GAP) {
        let to = Pos2::new(t.button.center().x.clamp(r.left(), r.right()), r.center().y);
        leads.line_segment([Pos2::new(t.button.center().x, if to.y > t.button.center().y { t.button.bottom() } else { t.button.top() }), to], egui::Stroke::new(1.0, ink));
    }
    for (t, r, words, before) in cards {
        p.rect(r, round, fill, edge, egui::StrokeKind::Inside);
        if let Some(icon) = &t.picture {
            icon.paint(&p, Rect::from_center_size(Pos2::new(r.left() + PAD.x + picture * 0.5, r.center().y), Vec2::splat(picture)), ink);
        }
        super::paint_bold(&p, Pos2::new(r.left() + PAD.x + before, r.center().y - words.size().y * 0.5), words, font.size, ink);
    }
}

/// Where the words stand in the layers the page's icons are in, as much of them as shows.
fn words_on(ctx: &Context, told: &[Told]) -> Vec<Rect> {
    fn add(shape: &Shape, seen: Rect, out: &mut Vec<Rect>) {
        match shape {
            Shape::Vec(all) => all.iter().for_each(|s| add(s, seen, out)),
            Shape::Text(t) => out.extend(Some(t.visual_bounding_rect().intersect(seen)).filter(|r| r.is_positive())),
            _ => {}
        }
    }
    let mut on: Vec<LayerId> = Vec::new();
    for t in told {
        match t.spot {
            Spot::Page(layer) if !on.contains(&layer) => on.push(layer),
            _ => {}
        }
    }
    let mut out = Vec::new();
    ctx.graphics(|g| on.iter().filter_map(|l| g.get(*l)).flat_map(|l| l.all_entries()).for_each(|s| add(&s.shape, s.clip_rect, &mut out)));
    out
}

/// How far apart two rects stand, up or down.
fn gap(a: Rect, b: Rect) -> f32 {
    (b.top() - a.bottom()).max(a.top() - b.bottom()).max(0.0)
}

/// The places for the name of an icon in a bar, the nearest first: along the bar from the `button` toward the other
/// end of the window, then so in rows past the bar's edge (`edge`: the first one's near side; `top`: the top bar),
/// then back in those rows.
fn along_a_bar(screen: Rect, button: Rect, edge: f32, top: bool, from_left: bool, size: Vec2) -> impl Iterator<Item = Rect> {
    let steps = ((screen.width() - size.x).max(0.0) / STEP) as usize;
    let past = move |k: usize| if top { edge + k as f32 * (size.y + LABEL_GAP) } else { edge - size.y - k as f32 * (size.y + LABEL_GAP) };
    let at = move |y: f32, d: f32| Rect::from_min_size(Pos2::new(if from_left { button.right() + d } else { button.left() - d - size.x }, y), size);
    let on = std::iter::once(button.center().y - size.y * 0.5).chain((0..BAR_ROWS).map(past));
    let on = on.flat_map(move |y| (0..=steps).map(move |k| at(y, LABEL_GAP + k as f32 * STEP)));
    on.chain((0..BAR_ROWS).map(past).flat_map(move |y| (0..=steps).map(move |k| at(y, -size.x - k as f32 * STEP))))
}

/// The places for the name of an icon on the page, the nearest first: under it, over it, after it, before it, then in
/// further rows under and over it.
fn beside(button: Rect, size: Vec2) -> impl Iterator<Item = Rect> {
    let c = button.center();
    let row = move |x: f32, k: usize, under: bool| {
        let d = LABEL_GAP + k as f32 * (size.y + LABEL_GAP);
        Rect::from_min_size(Pos2::new(x, if under { button.bottom() + d } else { button.top() - d - size.y }), size)
    };
    let xs = [c.x - size.x * 0.5, button.left(), button.right() - size.x];
    let y = c.y - size.y * 0.5;
    let sides = [button.right() + LABEL_GAP, button.left() - LABEL_GAP - size.x].map(|x| Rect::from_min_size(Pos2::new(x, y), size));
    let near = [row(xs[0], 0, true), row(xs[0], 0, false), sides[0], sides[1], row(xs[1], 0, true), row(xs[2], 0, true), row(xs[1], 0, false), row(xs[2], 0, false)];
    near.into_iter().chain((1..ROWS).flat_map(move |k| xs.into_iter().flat_map(move |x| [row(x, k, true), row(x, k, false)])))
}
