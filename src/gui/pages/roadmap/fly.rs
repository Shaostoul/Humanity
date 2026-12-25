//! The Roadmap as a path to fly along (docs/design/roadmap-flight.md): every item is a world, alive when it
//! is finished, half finished while it is built and only lines while it is to come. Press one for its plain
//! line, "Read more" for the whole text. The wheel, a drag, the arrow keys and the buttons move along it.
//!
//! The path is one control to the keyboard and a screen reader, which reads out the world it is on; the plain
//! list (list.rs) holds the same things for whoever would rather have that.

use egui::{pos2, vec2, Align, Event, FontId, Key, Label, Layout, Rect, RichText, ScrollArea, Sense, Shape, Stroke, Ui, UiBuilder, Vec2};
use humanity_core::i18n::{t, tf};

use super::flight::{self, Part, Path, Road, World};
use super::{paint, status_word, words, Item, Roadmap};
use crate::gui::theme::Theme;
use crate::gui::widgets::cut_box::{self, CutButton, Mark};
use crate::gui::widgets::{fling, icons, space};
use crate::gui::GuiState;

/// What the page remembers while the app runs.
#[derive(Default)]
pub struct Flight {
    pub road: Road,
    /// The world the card is about, by its id.
    pub chosen: Option<String>,
    /// "Read more" is open.
    pub open: bool,
    /// How many worlds the page held last.
    pub places: usize,
    /// The room in which the path did not fit: the page is the list there.
    pub no_room: Option<Vec2>,
}

/// The stretches, with their words and hints.
const PARTS: [(Part, &str, &str); 4] = [
    (Part::Done, "roadmap.part_done", "roadmap.part_done_hint"),
    (Part::Now, "roadmap.part_now", "roadmap.part_now_hint"),
    (Part::Next, "roadmap.part_next", "roadmap.part_next_hint"),
    (Part::Later, "roadmap.part_later", "roadmap.part_later_hint"),
];

/// Where a press leads.
enum Go {
    /// To a world, which is chosen.
    World(usize),
    /// To the first world of a stretch, on the page's second row.
    Part(Part),
}

pub(super) fn page(ui: &mut Ui, theme: &Theme, state: &mut GuiState, map: &Roadmap) {
    let all = flight::worlds(map);
    let (whole, body) = (ui.max_rect(), theme.font_size_body);
    if all.is_empty() {
        return;
    }
    space::sky(ui, theme, whole);
    // The words grow with a wide window, as the worlds do.
    let f = (whole.width() / 72.0).clamp(body, 1.6 * body);
    let inside = whole.shrink2(vec2(f, f * 0.8));
    let (mut to, under_head) = head(ui, theme, state, map, inside, f);

    let still = state.prefs.settings.reduce_motion;
    let mut fly = std::mem::take(&mut state.governance.roadmap.flight);
    let card = Card::plan(ui, theme, inside, f, &all);
    let room = Rect::from_min_max(pos2(whole.left(), under_head + f * 0.6), pos2(whole.right(), card.closed.top() - f * 0.6));
    if let Some(path) = Path::new(room, body) {
        let mut chosen = fly.settle(&all, &path, still);
        let hit = the_path(ui, theme, &mut fly, &path, room, whole, &all, chosen, still);
        to = to.or(hit);
        if let Some(go) = card.show(ui, theme, &all[chosen], chosen, &mut fly.open, room.top(), still) {
            to = Some(go);
        }
        match to {
            Some(Go::World(i)) => {
                chosen = i.min(all.len() - 1);
                fly.road.show(chosen, &path, all.len(), still);
            }
            Some(Go::Part(Part::Done)) => {
                // The newest finished ones, the last of them chosen.
                chosen = flight::first(&all, Part::Now).or(flight::first(&all, Part::Next)).unwrap_or(all.len()).saturating_sub(1);
                fly.road.go((chosen + 1).saturating_sub(path.n()), still);
            }
            Some(Go::Part(part)) => {
                if let Some(i) = flight::first(&all, part) {
                    chosen = i;
                    fly.road.go(path.window(i, path.rows / 2, all.len()), still);
                }
            }
            None => {}
        }
        fly.choose(&all, chosen, &path);
        if fly.road.glide(ui.input(|i| i.stable_dt).min(0.05)) {
            ui.ctx().request_repaint();
        }
    } else {
        // Too small for a path: the list, from this frame on.
        fly.no_room = Some(whole.size());
        ui.ctx().request_discard("the Roadmap as a list");
    }
    state.governance.roadmap.flight = fly;
}

impl Flight {
    /// The world chosen, and the path where it was: the first time, what is being built, on the second row.
    fn settle(&mut self, all: &[World], path: &Path, still: bool) -> usize {
        let known = self.chosen.as_ref().and_then(|id| all.iter().position(|w| w.item.id == *id));
        let chosen = known.or(flight::first(all, Part::Now)).unwrap_or(0);
        if known.is_none() || self.places != path.n() {
            self.places = path.n();
            self.road.go(path.window(chosen, path.rows / 2, all.len()), true);
        }
        if self.road.to as usize > path.last(all.len()) {
            self.road.go(path.last(all.len()), still);
        }
        chosen
    }

    /// `chosen`, or the nearest world on the page when it was flown past. Another world's text starts closed.
    fn choose(&mut self, all: &[World], chosen: usize, path: &Path) {
        let first = self.road.to as usize;
        let id = &all[chosen.clamp(first, first + path.n() - 1).min(all.len() - 1)].item.id;
        if self.chosen.as_ref() != Some(id) {
            self.open = false;
            self.chosen = Some(id.clone());
        }
    }
}

/// The page's name, the four stretches, how much is done, and the way to the list. Returns where a press
/// leads, and how far down it all goes.
fn head(ui: &mut Ui, theme: &Theme, state: &mut GuiState, map: &Roadmap, inside: Rect, f: f32) -> (Option<Go>, f32) {
    let mut to = None;
    let wide = inside.width() > 58.0 * f;
    let drawn = ui.scope_builder(UiBuilder::new().max_rect(inside), |ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(f * 0.5);
        let title = |ui: &mut Ui| {
            ui.add(Label::new(RichText::new(t("roadmap.title")).size(f * if wide { 1.9 } else { 1.4 }).color(theme.map_label())).extend());
        };
        let parts = |ui: &mut Ui, to: &mut Option<Go>| {
            for (part, word, hint) in PARTS {
                let mark = Some(Mark::World(paint::far(theme, part)));
                if (CutButton { words: humanity_core::i18n::t_dyn(word), mark, tone: paint::colour(theme, part), filled: false, size: f, least: 0.0, hint, name: None }).show(ui, theme) {
                    *to = Some(Go::Part(part));
                }
            }
        };
        let list = |ui: &mut Ui, state: &mut GuiState| {
            // On a small phone its drawing alone, or the page's top would take a row more.
            let words = if inside.width() > 23.0 * f { t("roadmap.as_list") } else { "" };
            let button = CutButton { words, mark: Some(Mark::Icon("tasklist")), tone: theme.map_label_minor(), filled: false, size: f, least: 0.0, hint: "roadmap.as_list_hint", name: Some(t("roadmap.as_list")) };
            if button.show(ui, theme) {
                state.prefs.settings.roadmap_list = true;
                state.prefs.settings_dirty = true;
            }
        };
        if wide {
            ui.horizontal(|ui| {
                title(ui);
                ui.add_space(f);
                parts(ui, &mut to);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    list(ui, state);
                    ui.add_space(f * 0.5);
                    count(ui, theme, map, f);
                });
            });
            ui.label(RichText::new(t("roadmap.fly_note")).size(f).color(theme.map_label_minor()));
        } else {
            ui.horizontal_wrapped(|ui| {
                title(ui);
                count(ui, theme, map, f);
                list(ui, state);
            });
            ui.horizontal_wrapped(|ui| parts(ui, &mut to));
        }
    });
    (to, drawn.response.rect.bottom())
}

/// How much is done: a ring as full as that, and the numbers.
fn count(ui: &mut Ui, theme: &Theme, map: &Roadmap, f: f32) {
    let (done, all) = (map.summary.done, map.summary.total);
    ui.add(Label::new(RichText::new(tf("roadmap.count", &[("n", &done), ("total", &all)])).size(f).color(theme.map_label())).extend());
    let (at, _) = ui.allocate_exact_size(Vec2::splat(f * 1.8), Sense::hover());
    let line = f * 0.28;
    let ring = |long: f32, ink| Shape::line(paint::arc(at.center(), at.width() / 2.0 - line, -0.25, long), Stroke::new(line, ink));
    ui.painter().add(ring(1.0, theme.map_label().gamma_multiply(0.18)));
    ui.painter().add(ring(done as f32 / all.max(1) as f32, theme.map_road_done()));
}

/// The path itself: moved, pressed and drawn. Returns where a press leads.
fn the_path(ui: &mut Ui, theme: &Theme, fly: &mut Flight, path: &Path, room: Rect, whole: Rect, all: &[World], chosen: usize, still: bool) -> Option<Go> {
    let resp = ui.interact(room, ui.scope_id().with("roadmap_path"), Sense::click_and_drag()); // hint-exempt: words over the path would hide it; the line under the page's name says what to do
    let last = path.last(all.len()) as f32;
    let mut to = None;

    // The wheel: a world for each notch, and a trackpad as far as the fingers go.
    if resp.hovered() {
        let turned: f32 = ui.input(|i| {
            let mut sum = 0.0;
            for e in &i.events {
                if let Event::MouseWheel { unit, delta, modifiers, .. } = e {
                    let d = if delta.y.abs() >= delta.x.abs() { delta.y } else { delta.x };
                    sum -= match unit {
                        _ if modifiers.ctrl || modifiers.command => 0.0,
                        egui::MouseWheelUnit::Line => d,
                        egui::MouseWheelUnit::Point => d / 50.0,
                        egui::MouseWheelUnit::Page => d * path.cols as f32,
                    };
                }
            }
            sum
        });
        fly.road.spare += turned;
        let whole = fly.road.spare.trunc();
        if whole != 0.0 {
            fly.road.spare -= whole;
            fly.road.go((fly.road.to + whole).clamp(0.0, last) as usize, still);
        }
    }

    // A drag, along the row it began on or from row to row.
    if resp.drag_started() {
        fly.road.held = Some(fly.road.at);
    }
    if let Some(held) = fly.road.held {
        let from = ui.input(|i| i.pointer.press_origin()).unwrap_or(room.center());
        let along = |v: Vec2| {
            if path.cols > 1 && v.x.abs() > v.y.abs() {
                let back = if path.runs_back(from.y) { -1.0 } else { 1.0 };
                -back * v.x / path.step.x
            } else {
                -v.y / path.step.y * path.cols as f32
            }
        };
        if resp.dragged() {
            fly.road.at = (held + along(resp.total_drag_delta().unwrap_or_default())).clamp(0.0, last);
        } else {
            // Let go: on a little, as fast as it went, to a whole world.
            let speed = along(ui.input(|i| i.pointer.velocity()));
            fly.road.held = None;
            fly.road.go((fly.road.at + speed * 0.15).round().clamp(0.0, last) as usize, still);
        }
    }

    // The keys, on the path itself or while nothing else on the page has them.
    let focused = resp.has_focus();
    if focused || ui.memory(|m| m.focused().is_none()) {
        to = keys(ui, fly, path, all.len(), chosen, focused.then_some(resp.id));
    }

    let places = paint::places(ui, theme, path, room, fly.road.at, all, chosen);
    let under = resp.hover_pos().and_then(|p| places.iter().find(|q| q.holds(p))).map(|q| q.world);
    if under.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        resp.request_focus();
        match resp.interact_pointer_pos().map(|p| places.iter().find(|q| q.holds(p)).map(|q| q.world)) {
            Some(Some(world)) if world == chosen => fly.open = !fly.open,
            Some(Some(world)) => to = Some(Go::World(world)),
            Some(None) => {}
            None => fly.open = !fly.open, // Enter, or a screen reader's press
        }
    }
    // One world a row leaves at the top and the bottom, so it is cut there; else at the page's sides.
    let old = ui.clip_rect();
    ui.set_clip_rect(old.intersect(if path.cols == 1 { room } else { whole }));
    paint::draw(ui, theme, path, room, fly.road.at, all, places, chosen, under, focused);
    ui.set_clip_rect(old);

    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, t("roadmap.path_label")));
    if ui.ctx().has_accesskit_node(resp.id) {
        let w = &all[chosen];
        let now = tf("roadmap.path_value", &[("name", &paint::w_name(w)), ("status", &status_word(&w.item.status)), ("line", &words(&w.item.id, "line")), ("n", &(chosen + 1)), ("total", &all.len())]);
        ui.ctx().accesskit_node_builder(resp.id, |n| {
            n.set_value(now);
            n.set_live(egui::accesskit::Live::Polite);
        });
    }
    to
}

fn keys(ui: &Ui, fly: &mut Flight, path: &Path, len: usize, chosen: usize, focus: Option<egui::Id>) -> Option<Go> {
    if let Some(id) = focus {
        ui.memory_mut(|m| m.set_focus_lock_filter(id, egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, escape: fly.open, ..Default::default() }));
    }
    let pressed = ui.input(|i| {
        i.events.iter().find_map(|e| match e {
            Event::Key { key, pressed: true, modifiers, .. } if modifiers.is_none() => Some(*key),
            _ => None,
        })
    })?;
    let (first, page) = (fly.road.to as usize, path.n() - if path.rows > 1 { path.cols } else { 0 });
    let straight = |down| flight::across(path, first, chosen.saturating_sub(first), down);
    let to = match pressed {
        Key::ArrowRight => chosen + 1,
        Key::ArrowLeft => chosen.saturating_sub(1),
        Key::ArrowDown => straight(true).unwrap_or(len),
        Key::ArrowUp => straight(false).unwrap_or(0),
        Key::PageDown => chosen + page,
        Key::PageUp => chosen.saturating_sub(page),
        Key::Home => 0,
        Key::End => len,
        // With the keyboard on the path egui makes Enter a press of it.
        Key::Enter if focus.is_none() => {
            fly.open = !fly.open;
            return None;
        }
        Key::Escape if fly.open => {
            fly.open = false;
            return None;
        }
        _ => return None,
    };
    Some(Go::World(to.min(len - 1)))
}

/// The card at the foot of the page: the chosen world's name, its line and its buttons.
struct Card {
    closed: Rect,
    f: f32,
    /// The buttons stand beside the words, not under them.
    beside: bool,
    strip: Vec2,
}

impl Card {
    /// As tall as the longest line of all needs, so that the path keeps its place from world to world.
    fn plan(ui: &Ui, theme: &Theme, inside: Rect, f: f32, all: &[World]) -> Card {
        let more = Card::more(ui, theme, f, false);
        let step = Card::step(theme.map_label(), f, true);
        let strip = vec2(2.0 * step.size(ui).x + more.size(ui).x + f, more.size(ui).y);
        let mut card = Card { closed: inside, f, beside: inside.width() > 46.0 * f, strip };
        let wide = card.text(inside).width();
        let line = all.iter().map(|w| lines(ui, words(&w.item.id, "line"), f, wide)).fold(0.0, f32::max);
        let said = lines(ui, "X", f * 1.4, wide) + f * 0.25 + line; // i18n-exempt: measures a line's height
        let tall = if card.beside { said.max(strip.y) } else { said + f * 0.7 + strip.y };
        card.closed.min.y = inside.bottom() - tall - 2.0 * card.pad();
        card
    }

    fn pad(&self) -> f32 {
        self.f * 0.9
    }

    /// The part of `rect` its words take, beside the icon.
    fn text(&self, rect: Rect) -> Rect {
        let mut at = rect.shrink(self.pad());
        at.min.x += self.f * 2.8;
        if self.beside {
            at.max.x -= self.strip.x + self.f;
        } else {
            at.max.y -= self.strip.y + self.f * 0.7;
        }
        at
    }

    fn more<'a>(ui: &Ui, theme: &Theme, f: f32, open: bool) -> CutButton<'a> {
        let button = |words, hint| CutButton { words, mark: None, tone: theme.map_label(), filled: true, size: f, least: 0.0, hint, name: None };
        let (more, less) = (button(t("roadmap.read_more"), "roadmap.read_more_hint"), button(t("roadmap.read_less"), "roadmap.read_less_hint"));
        let least = more.size(ui).x.max(less.size(ui).x);
        CutButton { least, ..if open { less } else { more } }
    }

    fn step<'a>(tone: egui::Color32, f: f32, back: bool) -> CutButton<'a> {
        let (icon, name, hint) = if back { ("arrow-left", t("roadmap.back"), "roadmap.back_hint") } else { ("arrow-right", t("roadmap.on"), "roadmap.on_hint") };
        CutButton { words: "", mark: Some(Mark::Icon(icon)), tone, filled: false, size: f, least: 0.0, hint, name: Some(name) }
    }

    /// Draw it, grown upwards over the path while "Read more" is open, to no higher than `top`.
    fn show(&self, ui: &mut Ui, theme: &Theme, w: &World, at: usize, open: &mut bool, top: f32, still: bool) -> Option<Go> {
        let (f, tone, mut to) = (self.f, paint::colour(theme, w.part), None);
        let mut rect = self.closed;
        let from = from_words(w);
        if *open {
            let wide = self.text(rect).width() - ui.spacing().scroll.allocated_width();
            let all = lines(ui, &from, f * 0.85, wide) + f * 0.6 + lines(ui, &w.item.text, f, wide) + f * 0.8;
            rect.min.y = (rect.min.y - all).max(top);
            ui.interact(rect, ui.scope_id().with("roadmap_card"), Sense::click_and_drag()); // hint-exempt: it only keeps a press on the card from the worlds behind it
        }
        // Nothing shows through it: open, it lies over the names of other worlds.
        ui.painter().add(cut_box::shape(rect, f * 0.9, theme.map_space(), Stroke::new(2.0, tone)));
        let text = self.text(rect);
        if let Some(i) = icons::named(&w.item.icon) {
            i.paint(ui.painter(), Rect::from_min_size(rect.min + Vec2::splat(self.pad()), Vec2::splat(f * 1.9)), tone);
        }
        ui.scope_builder(UiBuilder::new().max_rect(text).id_salt(&w.item.id), |ui| {
            ui.spacing_mut().item_spacing = vec2(f * 0.6, f * 0.25);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(paint::w_name(w)).size(f * 1.4).color(theme.map_label()));
                ui.label(RichText::new(status_word(&w.item.status)).size(f).color(tone));
            });
            ui.label(RichText::new(words(&w.item.id, "line")).size(f).color(theme.map_label()));
            if *open {
                ui.add_space(f * 0.5);
                let area = ScrollArea::vertical().auto_shrink([false, true]).max_height(ui.available_height());
                fling::vertical(ui, "roadmap_text", still, area, |ui| {
                    ui.label(RichText::new(&from).size(f * 0.85).color(theme.map_label_minor()));
                    ui.label(RichText::new(&w.item.text).size(f).color(theme.map_label()));
                });
            }
        });
        let strip = Rect::from_min_size(
            pos2(self.closed.right() - self.pad() - self.strip.x, if self.beside { self.closed.center().y - self.strip.y / 2.0 } else { self.closed.bottom() - self.pad() - self.strip.y }),
            self.strip,
        );
        ui.scope_builder(UiBuilder::new().max_rect(strip).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = f * 0.5;
            if Card::step(tone, f, true).show(ui, theme) {
                to = Some(Go::World(at.saturating_sub(1)));
            }
            if Card::step(tone, f, false).show(ui, theme) {
                to = Some(Go::World(at + 1));
            }
            if (CutButton { tone, ..Card::more(ui, theme, f, *open) }).show(ui, theme) {
                *open = !*open;
            }
        });
        to
    }
}

/// How tall `words` are at `size`, `wide` points wide.
fn lines(ui: &Ui, words: &str, size: f32, wide: f32) -> f32 {
    ui.painter().layout(words.to_string(), FontId::proportional(size), egui::Color32::WHITE, wide).size().y // theme-exempt: only its height is used
}

/// The theme an item belongs to, and the versions it came in.
fn from_words(w: &World) -> String {
    let version = |i: &Item| i.version.clone().filter(|v| !v.is_empty());
    [Some(w.theme.to_string()), version(w.item)].into_iter().flatten().collect::<Vec<_>>().join(" \u{b7} ")
}
