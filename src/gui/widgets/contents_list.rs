//! One long list under a few headings, like a book's table of contents (2026-12-24; the operator,
//! of the Apps page: "We can do a like table of contents like list on the left half and a details
//! panel on the right side.").
//!
//! THE HEADINGS NEVER LEAVE THE LIST. Each waits at its own place among the rows; one scrolled past
//! stops at the top edge, one still to come waits at the bottom edge, so all of them are in sight
//! however long the list is. Pressing one that waits at an edge goes to its rows; pressing one at
//! its own place folds its rows away or brings them back (the triangle says which), and what comes
//! back is brought into sight.
//!
//! ONLY THE ROWS IN SIGHT ARE DRAWN, so hundreds cost no more than a screenful. The caller draws a
//! row's contents in the rectangle it is given; the list draws the row's ground, takes the press
//! and says what was pressed ([`Did`]). The keyboard is the caller's: it knows what a press opens.
//!
//! A LIST OF THINGS WITH MORE TO SAY has taller rows, on two grounds in turn so each stands out from the next,
//! and lets the mouse drag one to another place ([`Rows`]; Server settings > Channels, 2026-12-25).
//!
//! Colours and sizes are the theme's. Web mirror: `.contents-list` (web/pages/apps-app.js and
//! web/pages/apps.html).

use egui::{Id, Rect, Sense, Stroke, Ui, Vec2};
use humanity_core::i18n::{t, tf};

use super::icons;
use super::tint_section::{self, Tint};
use crate::gui::theme::Theme;

/// One heading and how many rows are under it.
#[derive(Debug, Clone, Copy)]
pub struct Group<'a> {
    /// Empty: its rows stand by themselves, without a heading, and it can't be folded.
    pub title: &'a str,
    /// Its rows, shown while it is open.
    pub rows: usize,
    pub open: bool,
    /// Whether a press folds it. A search holds the headings it found something under open.
    pub folds: bool,
    /// Said in place of the rows when there are none.
    pub empty: &'a str,
    /// Its colour: the heading's ground and a bar at its left, and a thin line beside its rows. None:
    /// the theme's own greys.
    pub tint: Option<Tint>,
}

/// What the rows are like, where they are more than one line of words.
#[derive(Debug, Clone, Copy, Default)]
pub struct Rows {
    /// A row's height. None: one line's ([`row_height`]).
    pub tall: Option<f32>,
    /// They stand on the theme's two row colours in turn, so each stands out from the next.
    pub banded: bool,
    /// The mouse can drag one to another place, under another heading too. Not on a phone, where a drag moves
    /// the list.
    pub drags: bool,
}

/// What a press did. Groups and rows by their place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Did {
    /// Fold a group away, or bring it back.
    Fold(usize),
    /// Show this row's details.
    Pick(usize, usize),
    /// A double press: open the thing itself.
    Open(usize, usize),
    /// A row was dragged from its place to before another's (a group's number of rows: to its end).
    Move { from: (usize, usize), to: (usize, usize) },
}

/// `text` on one line no wider than `width`, cut with an ellipsis.
pub fn fitted(ui: &Ui, text: &str, size: f32, width: f32, colour: egui::Color32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), egui::FontId::proportional(size), colour);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    ui.painter().layout_job(job)
}

/// A row's height: a finger's on a phone.
pub fn row_height(ui: &Ui, theme: &Theme) -> f32 {
    (theme.font_size_body + theme.spacing_md).round().max(super::touch::min(ui).y)
}

/// A heading's height.
pub fn heading_height(ui: &Ui, theme: &Theme) -> f32 {
    (theme.font_size_body + theme.spacing_lg).round().max(super::touch::min(ui).y)
}

/// Each heading's height, given one's: none for a group without a title.
fn heads(groups: &[Group], head: f32) -> Vec<f32> {
    groups.iter().map(|g| if g.title.is_empty() { 0.0 } else { head }).collect()
}

/// Where each heading and the list's end are, from the list's top, given how many rows each open
/// group has (one line's room for a group with none).
fn tops(groups: &[Group], heads: &[f32], row: f32) -> Vec<f32> {
    let mut y = 0.0;
    let mut out = vec![y];
    for (g, head) in groups.iter().zip(heads) {
        y += head + if g.open { g.rows.max(1) as f32 * row } else { 0.0 };
        out.push(y);
    }
    out
}

/// The place among the rows nearest `y`, from the list's top: its group, and the row it stands before.
fn place_at(groups: &[Group], tops: &[f32], heads: &[f32], row: f32, y: f32) -> (usize, usize) {
    let g = tops[..groups.len()].iter().rposition(|top| *top <= y).unwrap_or(0);
    let before = if groups[g].open { ((y - tops[g] - heads[g]) / row).round().max(0.0) as usize } else { groups[g].rows };
    (g, before.min(groups[g].rows))
}

/// Where heading `i` is drawn, for a list scrolled to `from` and `tall` high: its own place `top`, or the
/// edge it waits at, clear of the headings before it and after it.
fn heading_at(top: f32, i: usize, heads: &[f32], from: f32, tall: f32) -> f32 {
    let highest = from + heads[..i].iter().sum::<f32>();
    let lowest = from + tall - heads[i..].iter().sum::<f32>();
    top.min(lowest).max(highest)
}

/// Draw the list in the room left in `ui`, a finger's flick keeping it going (`widgets::fling`; not with
/// `reduce_motion`). `salt` is this list's own name. `chosen` is the row whose details are shown; `bring` puts
/// it in sight (after a key moved it). `rows` says what a row is like. `name` is a row's name (said to a screen reader) and `hint`
/// its hover words; `paint` draws a row's contents in the rectangle given.
#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut Ui,
    theme: &Theme,
    salt: &'static str,
    reduce_motion: bool,
    groups: &[Group],
    chosen: Option<(usize, usize)>,
    bring: bool,
    rows: Rows,
    name: impl Fn(usize, usize) -> String,
    hint: impl Fn(usize, usize) -> String,
    mut paint: impl FnMut(&mut Ui, Rect, usize, usize),
) -> Vec<Did> {
    let mut did = Vec::new();
    let (head, row) = (heading_height(ui, theme), rows.tall.unwrap_or_else(|| row_height(ui, theme)));
    let heads = heads(groups, head);
    let tops = tops(groups, &heads, row);
    let radius = egui::CornerRadius::same(theme.border_radius as u8);
    let id = Id::unique(salt);
    // The row being dragged, and where to it would go if it were let go now.
    let held_id = id.with("held");
    let held: Option<(usize, usize)> = if rows.drags { ui.data(|d| d.get_temp(held_id)) } else { None };
    let room = ui.available_rect_before_wrap();
    super::fling::vertical(ui, salt, reduce_motion, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
        let origin = ui.max_rect().min;
        // What of the list is in sight, from the list's own top.
        let view = Rect::from_min_size(egui::pos2(0.0, room.top() - origin.y), room.size());
        let width = ui.available_width();
        let clear = theme.spacing_md;
        ui.set_height(tops.last().copied().unwrap_or_default().max(view.height()));
        let at = |y: f32, h: f32| Rect::from_min_size(egui::pos2(origin.x, origin.y + y), Vec2::new((width - clear).max(0.0), h));
        for (g, group) in groups.iter().enumerate().filter(|(_, g)| g.open) {
            let first = tops[g] + heads[g];
            if group.rows == 0 {
                let r = at(first, row);
                let words = fitted(ui, group.empty, theme.font_size_small, r.width() - theme.spacing_lg, theme.text_muted());
                ui.painter().galley(egui::pos2(r.left() + theme.spacing_md, r.center().y - words.size().y / 2.0), words, theme.text_muted());
                continue;
            }
            // The rows' own line: which heading they are under, told quietly.
            if let Some(tint) = group.tint {
                let whole = at(first, group.rows as f32 * row);
                let line = Rect::from_min_size(whole.min, Vec2::new(theme.spacing_xs / 2.0, whole.height()));
                ui.painter().rect_filled(line, 0.0, tint_section::edge(theme, tint).gamma_multiply(0.45));
            }
            // The rows between the view's edges.
            let from = ((view.min.y - first) / row).floor().max(0.0) as usize;
            let to = (((view.max.y - first) / row).ceil().max(0.0) as usize).min(group.rows);
            // And the one being dragged, wherever the list has gone since: a drag ends with the thing dragged.
            let dragged = held.filter(|(hg, hr)| *hg == g && *hr < group.rows && !(from..to).contains(hr)).map(|(_, hr)| hr);
            for r in (from..to).chain(dragged) {
                let rect = at(first + r as f32 * row, row);
                let resp = ui.interact(rect, id.with((g, r)), if rows.drags { Sense::CLICK | Sense::DRAG } else { Sense::CLICK });
                if resp.drag_started_by(egui::PointerButton::Primary) {
                    ui.data_mut(|d| d.insert_temp(held_id, (g, r)));
                }
                if held == Some((g, r)) && !resp.dragged() {
                    ui.data_mut(|d| d.remove_temp::<(usize, usize)>(held_id));
                    let place = ui.ctx().pointer_latest_pos().map(|p| place_at(groups, &tops, &heads, row, p.y - origin.y));
                    // Its own place, before it or after it, is no move.
                    did.extend(place.filter(|p| *p != (g, r) && *p != (g, r + 1)).map(|to| Did::Move { from: (g, r), to }));
                }
                let on = chosen == Some((g, r));
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name(g, r)));
                let ground = if rows.banded {
                    Some(band(theme, r, on, resp.hovered()))
                } else if on {
                    Some(theme.accent().gamma_multiply(0.22))
                } else if resp.hovered() {
                    Some(theme.row_stripe().gamma_multiply(1.6))
                } else {
                    None
                };
                if let Some(fill) = ground {
                    ui.painter().rect_filled(rect, if rows.banded { egui::CornerRadius::ZERO } else { radius }, fill);
                }
                if on {
                    // Said by a bar as well, never by the colour alone.
                    let bar = Rect::from_min_size(rect.min, Vec2::new(theme.spacing_xs, rect.height()));
                    ui.painter().rect_filled(bar, radius, theme.accent());
                }
                paint(ui, rect.shrink2(Vec2::new(theme.spacing_md, 0.0)), g, r);
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if resp.double_clicked() {
                    did.push(Did::Open(g, r));
                } else if resp.clicked() {
                    did.push(Did::Pick(g, r));
                }
                resp.on_hover_text(hint(g, r));
            }
        }
        // The top of a group's rows, clear of the headings that wait above it.
        let start = |g: usize| at(tops[g] - heads[..g].iter().sum::<f32>(), view.height());
        let unfolded = id.with("unfolded");
        if let Some(g) = ui.data_mut(|d| d.remove_temp::<usize>(unfolded)).filter(|g| groups.get(*g).is_some_and(|x| x.open)) {
            ui.scroll_to_rect(start(g), Some(egui::Align::Min));
        }
        if let (true, Some((g, r))) = (bring, chosen) {
            // Clear of the headings that wait at the two edges.
            let rect = at(tops[g] + heads[g] + r as f32 * row, row);
            let (over, under) = (heads[..=g].iter().sum::<f32>(), heads[g + 1..].iter().sum::<f32>());
            let room = Rect::from_min_max(egui::pos2(rect.left(), rect.top() - over), egui::pos2(rect.right(), rect.bottom() + under));
            ui.scroll_to_rect(room, None);
        }
        // The headings last: they lie over the rows, and take the press where the two meet.
        for (g, group) in groups.iter().enumerate().filter(|(_, g)| !g.title.is_empty()) {
            let y = heading_at(tops[g], g, &heads, view.min.y, view.height());
            let away = (y - tops[g]).abs() > head / 2.0;
            let rect = at(y, head);
            let resp = ui.interact(rect, id.with(("heading", g)), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::DisclosureTriangle, true, tf("contents_list.heading", &[("name", &group.title), ("n", &group.rows)])));
            // Its ground hides the rows that pass under it.
            ui.painter().rect_filled(rect, 0.0, theme.bg_card());
            let bar = rect.shrink2(Vec2::new(0.0, theme.spacing_xs / 2.0));
            let (fill, edge) = group.tint.map_or((theme.bg_secondary(), theme.text_muted()), |tint| (tint_section::color(theme, tint), tint_section::edge(theme, tint)));
            let border = match (resp.hovered() || resp.has_focus(), group.tint) {
                (true, _) => theme.accent(),
                (_, Some(_)) => edge.gamma_multiply(0.45),
                _ => theme.border(),
            };
            ui.painter().rect(bar, radius, fill, Stroke::new(1.0_f32, border), egui::StrokeKind::Inside);
            let left = Rect::from_min_size(bar.min, Vec2::new(theme.spacing_xs, bar.height()));
            ui.painter().rect_filled(left, egui::CornerRadius { ne: 0, se: 0, ..radius }, edge);
            let side = theme.font_size_small;
            let mark = Rect::from_center_size(egui::pos2(bar.left() + theme.spacing_md + side / 2.0, bar.center().y), Vec2::splat(side));
            if !group.folds {
            } else if group.open {
                icons::paint_triangle_down(ui.painter(), mark, theme.text_secondary());
            } else {
                icons::paint_triangle_right(ui.painter(), mark, theme.text_secondary());
            }
            let count = fitted(ui, &group.rows.to_string(), theme.font_size_small, bar.width(), theme.text_muted());
            let end = bar.right() - theme.spacing_md - count.size().x;
            ui.painter().galley(egui::pos2(end, bar.center().y - count.size().y / 2.0), count, theme.text_muted());
            let left = mark.right() + theme.spacing_sm;
            let title = fitted(ui, group.title, theme.font_size_body, end - left - theme.spacing_sm, theme.text_strong());
            ui.painter().galley(egui::pos2(left, bar.center().y - title.size().y / 2.0), title, theme.text_strong());
            let goes = away && group.open;
            if !goes && !group.folds {
                continue;
            }
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() && goes {
                ui.scroll_to_rect(start(g), Some(egui::Align::Min));
            } else if resp.clicked() {
                if !group.open {
                    // Its rows are there from the next frame on.
                    ui.data_mut(|d| d.insert_temp(unfolded, g));
                }
                did.push(Did::Fold(g));
            }
            resp.on_hover_text(if goes {
                t("contents_list.go_hint")
            } else if group.open {
                t("contents_list.fold_hint")
            } else {
                t("contents_list.unfold_hint")
            });
        }
        // Over everything, the line where the dragged row would go; and near an edge the list goes on.
        if let (Some(_), Some(p)) = (held, ui.ctx().pointer_latest_pos()) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            let (g, before) = place_at(groups, &tops, &heads, row, p.y - origin.y);
            let y = tops[g] + heads[g] + if groups[g].open { before as f32 * row } else { 0.0 };
            let line = Rect::from_center_size(at(y, 0.0).center(), Vec2::new((width - clear).max(0.0), theme.spacing_xs));
            ui.painter().rect_filled(line, radius, theme.accent());
            let (over, under) = (room.top() + head - p.y, p.y - room.bottom() + head);
            let push = if over > 0.0 { over } else { -under.max(0.0) };
            if push != 0.0 {
                let step = push.clamp(-head, head) * 12.0 * ui.input(|i| i.stable_dt).min(0.1);
                ui.scroll_with_delta_animation(Vec2::new(0.0, step), egui::style::ScrollAnimation::none());
                ui.ctx().request_repaint();
            }
        }
    });
    did
}

/// The ground of row `r` in a banded list. The chosen one's and the pointed one's are the second blue on its way
/// to the theme's information blue; the chosen one has a bar as well. The website's: `.contents-list.banded`.
fn band(theme: &Theme, r: usize, on: bool, pointed: bool) -> egui::Color32 {
    let own = if r % 2 == 0 { theme.list_row_bg() } else { theme.list_row_alt_bg() };
    match (on, pointed) {
        (true, _) => theme.list_row_alt_bg().lerp_to_gamma(theme.info(), 0.4),
        (_, true) => own.lerp_to_gamma(theme.info(), 0.15),
        _ => own,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(rows: usize, open: bool) -> Group<'static> {
        Group { title: "a", rows, open, folds: true, empty: "", tint: None }
    }

    /// EVERY HEADING IS IN SIGHT AT EVERY SCROLL, in order and never over another: three groups of
    /// 16, 200 and 40 rows in a list 600 high.
    // Seen red 2026-12-24 without the top edge: scrolled to 94.4 the first heading was at 0.
    #[test]
    fn every_heading_is_in_sight_at_every_scroll() {
        let (head, row, tall) = (30.0, 24.0, 600.0);
        let groups = [group(16, true), group(200, true), group(40, true), group(0, false)];
        let heads = heads(&groups, head);
        let tops = tops(&groups, &heads, row);
        let end = *tops.last().unwrap();
        for step in 0..=60 {
            let from = (end - tall) * step as f32 / 60.0;
            let ys: Vec<f32> = (0..groups.len()).map(|i| heading_at(tops[i], i, &heads, from, tall)).collect();
            assert!(ys.iter().all(|y| *y >= from - 0.01 && *y + head <= from + tall + 0.01), "scrolled to {from}: {ys:?}");
            assert!(ys.windows(2).all(|w| w[1] - w[0] >= head - 0.01), "none over another at {from}: {ys:?}");
        }
        assert_eq!(heading_at(tops[1], 1, 4, 0.0, tall, head), tops[1], "one whose place is in sight stands at it");
    }

    /// A DRAGGED ROW GOES TO THE PLACE NEAREST THE POINTER: between two rows, to a group's end, under a heading
    /// with nothing in it, and at the end of a folded one.
    #[test]
    fn a_dragged_row_goes_to_the_place_nearest() {
        let (head, row) = (30.0, 20.0);
        let groups = [group(3, true), group(0, true), group(4, false)];
        let heads = heads(&groups, head);
        let tops = tops(&groups, &heads, row);
        let at = |y: f32| place_at(&groups, &tops, &heads, row, y);
        assert_eq!((at(-50.0), at(10.0), at(35.0)), ((0, 0), (0, 0), (0, 0)), "over the first row, however far");
        assert_eq!((at(45.0), at(69.0), at(88.0)), ((0, 1), (0, 2), (0, 3)), "nearest a row's top or its bottom");
        assert_eq!((at(95.0), at(130.0)), ((1, 0), (1, 0)), "under a heading with nothing in it");
        assert_eq!((at(145.0), at(900.0)), ((2, 4), (2, 4)), "a folded group's end");
    }

    /// EACH ROW STANDS OUT FROM THE NEXT, AND THE CHOSEN ONE FROM BOTH, in every ready-made look, with words that
    /// can be read on all of them (4.5 to 1, WCAG 1.4.3).
    #[test]
    fn the_bands_differ_and_their_words_can_be_read() {
        let light = |c: egui::Color32| {
            let part = |v: u8| { let v = f64::from(v) / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
            0.2126 * part(c.r()) + 0.7152 * part(c.g()) + 0.0722 * part(c.b())
        };
        let ratio = |a: egui::Color32, b: egui::Color32| { let (a, b) = (light(a), light(b)); (a.max(b) + 0.05) / (a.min(b) + 0.05) };
        let mut wrong = Vec::new();
        for made in crate::gui::theme::share::all().iter() {
            let mut look = crate::gui::theme::load_theme();
            look.wear(&made.worn.values);
            let grounds = [("one", band(&look, 0, false, false)), ("the next", band(&look, 1, false, false)), ("the chosen", band(&look, 1, true, false))];
            for (i, (what, a)) in grounds.iter().enumerate() {
                for (other, b) in &grounds[i + 1..] {
                    if ratio(*a, *b) < 1.1 {
                        wrong.push(format!("{}: {what} and {other} look the same: {a:?}, {b:?}", made.id));
                    }
                }
                for (ink, c) in [("the name", look.text_primary()), ("the line under it", if i == 2 { look.text_primary() } else { look.text_secondary() })] {
                    if ratio(*a, c) < 4.5 {
                        wrong.push(format!("{}: {ink} on {what} is {:.1} to 1", made.id, ratio(*a, c)));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// A FOLDED GROUP TAKES A HEADING'S ROOM, an open one with nothing in it one line's more.
    // Seen red 2026-12-24 with no line for an empty group: 60 where 80 was wanted.
    #[test]
    fn the_rooms_groups_take() {
        let groups = [group(5, false), group(0, true), group(2, true)];
        assert_eq!(tops(&groups, &heads(&groups, 30.0), 20.0), vec![0.0, 30.0, 80.0, 150.0]);
    }

    /// ROWS WITHOUT A HEADING, as Server settings' first page above its headings: they take their own room and no
    /// more, and the heading after them waits at the very top once they are scrolled away.
    #[test]
    fn rows_can_stand_without_a_heading() {
        let groups = [Group { title: "", ..group(1, true) }, group(20, true)];
        let heads = heads(&groups, 30.0);
        let tops = tops(&groups, &heads, 20.0);
        assert_eq!((heads.as_slice(), tops.as_slice()), ([0.0, 30.0].as_slice(), [0.0, 20.0, 450.0].as_slice()));
        assert_eq!(heading_at(tops[1], 1, &heads, 0.0, 200.0), 20.0, "under the row at first");
        assert_eq!(heading_at(tops[1], 1, &heads, 100.0, 200.0), 100.0, "and then at the list's edge");
    }
}
