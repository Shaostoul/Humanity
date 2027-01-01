//! EDIT LOOK IN FOUR CORNERS (2026-12-31, docs/design/play-characters.md, "Edit look in four corners"; the operator,
//! 2026-12-30: "We could add a four corner like menu to this page too for separating areas of concern and making full use of
//! our available GUI state."). Face, Body, Hair and Clothes stand in the window's corners as the app's own four do (the same
//! buttons, menu/corners.rs `page_corner`; the app's are away while this is open). A press opens that corner's panel along its
//! side of the window, and closes the other corner's there; the figure keeps the middle, which nothing covers. In a window too
//! narrow for a panel on both sides one is open at a time. Undo, the backdrop and Done stand in the middle at the bottom, the
//! character's name in the middle at the top.
//!
//! WHICH CORNER HOLDS WHAT is a file, [`FILE`], read again whenever it is saved: a new part of the body, or another order,
//! needs no code. What the parts look like is showroom.rs's (`draw_body_shape`, `draw_details`, `draw_wardrobe`) and faces.rs's.

use egui::{Context, Frame, Id, Layout, Margin, Panel, Pos2, Rect, RichText, ScrollArea, Stroke, TextEdit, UiBuilder, Vec2};
use humanity_core::ecs::components::{Appearance, Outfit};
use humanity_core::i18n::{t, t_dyn};
use serde::Deserialize;

use super::{draw_backdrop, draw_body_shape, draw_body_type, draw_color, draw_details, draw_height, draw_wardrobe, draw_wearables, faces};
use crate::gui::kept_json::KeptRon;
use crate::gui::navigation::{realm_shades_of, Corner};
use crate::gui::pages::menu::corners::{self, PageCorner};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::GuiState;

/// Which corner holds what, in the data folder.
pub const FILE: &str = "characters/edit_look.ron";
/// A panel is this share of the window, never narrower or wider than this, and never more than the last of the window.
const PANEL_SHARE: f32 = 0.32;
const PANEL_MIN: f32 = 380.0;
const PANEL_MAX: f32 = 520.0;
const PANEL_MOST: f32 = 0.75;
/// The least the figure keeps between two panels; in a narrower window one is open at a time.
const STAGE_MIN: f32 = 360.0;
/// How wide the name's box is, and how many changes Undo goes back.
const NAME_WIDTH: f32 = 180.0;
const UNDO_MOST: usize = 200;

/// [`FILE`], read: the page's corners.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub corners: Vec<LookCorner>,
}

/// One corner: its words' name, where it stands, its colour and icon, and what its panel shows.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LookCorner {
    pub id: String,
    pub corner: Corner,
    pub colour: String,
    pub icon: String,
    pub parts: Vec<Part>,
}

/// A part of a panel; the file says what each is.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    Faces,
    Color(Tint),
    BodyType,
    Height,
    Shape,
    Wear(Vec<String>),
    Details(Vec<String>),
    OtherDetails,
    Wardrobe,
}

/// A color of the look.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tint {
    Skin,
    Hair,
    Eyes,
    /// The swimwear's, which an adult wears who wears nothing else.
    Swim,
}

/// The file's corners.
pub(super) fn plan() -> Option<std::sync::Arc<Plan>> {
    // reuse: site: which corner holds what, read again when the file is saved; with the "turn off all reuse" switch off, every
    // frame (gui/kept_json.rs).
    static PLAN: KeptRon<Plan> = KeptRon::new();
    PLAN.get(FILE)
}

/// What Undo takes back: the body and what it wears.
type Look = (Appearance, Outfit);

/// Edit look while it is open (`BuildArea::edit_look`). Never saved.
#[derive(Debug, Clone, Default)]
pub struct EditLook {
    /// The corner open at the left and the one at the right, by id, and which side was opened last.
    open: [Option<String>; 2],
    last: usize,
    /// What it was opened for (`showroom_mode`), and the pass it was last drawn in: not drawn for one, it was closed.
    mode: u8,
    drawn: u64,
    /// The look as it is, and as it was before each change, the latest last.
    now: Option<Look>,
    past: Vec<Look>,
    /// The figure was turned once: the line that says how is gone.
    turned: bool,
    /// Whose figure is looked at.
    pub(super) looked: super::figures::Looked,
    /// What the figure is seen as, and doing.
    pub study: super::figures::Study,
}

impl EditLook {
    /// The figure looked at in place of the look's own (`player_look::with_figure`), while the page is open.
    pub fn figure(&self) -> Option<&str> {
        self.looked.at()
    }

    /// Opened anew: nothing to undo, and open on what it was opened for: the clothes at a wardrobe (mode 2), else the first.
    /// Whether it was open already.
    fn begin(&mut self, plan: &Plan, mode: u8, pass: u64) -> bool {
        let again = self.drawn != 0 && (self.drawn..=self.drawn + 1).contains(&pass);
        if !again {
            (self.now, self.past, self.looked, self.study) = (None, Vec::new(), Default::default(), Default::default());
        }
        if !again || self.mode != mode {
            let clothes = plan.corners.iter().find(|c| mode == 2 && c.parts.contains(&Part::Wardrobe));
            self.open = [None, None];
            if let Some(c) = clothes.or(plan.corners.first()) {
                self.press(c, true);
            }
        }
        (self.mode, self.drawn) = (mode, pass);
        again
    }

    /// `c`'s corner was pressed: its panel opens in place of the one on its side, or closes. `both`: the window has room for a
    /// panel on each side.
    fn press(&mut self, c: &LookCorner, both: bool) {
        let side = usize::from(!c.corner.left());
        if self.open[side].as_deref() == Some(c.id.as_str()) {
            self.open[side] = None;
            return;
        }
        self.open[side] = Some(c.id.clone());
        self.last = side;
        if !both {
            self.open[1 - side] = None;
        }
    }

    /// The corner with a panel on `side` (0 left, 1 right): the one opened last alone where there is no room for `both`.
    fn shown<'p>(&self, plan: &'p Plan, side: usize, both: bool) -> Option<&'p LookCorner> {
        let id = self.open[side].as_deref().filter(|_| both || side == self.last || self.open[self.last].is_none())?;
        plan.corners.iter().find(|c| c.id == id)
    }

    /// Keep `look` as the one before, once nothing is being dragged, so a slider's whole pull is one step.
    fn keep(&mut self, look: Look, busy: bool) {
        match &mut self.now {
            None => self.now = Some(look),
            Some(now) if *now != look && !busy => {
                self.past.push(std::mem::replace(now, look));
                if self.past.len() > UNDO_MOST {
                    self.past.remove(0);
                }
            }
            Some(_) => {}
        }
    }

    /// Open these corners, by id (a picture's: ui_snapshots.rs).
    #[cfg(test)]
    pub fn open(&mut self, left: &str, right: &str) {
        self.open = [left, right].map(|id| Some(id.to_string()).filter(|id| !id.is_empty()));
    }

    /// The look before the last change, which is the look now; None where nothing was changed.
    fn undo(&mut self) -> Option<Look> {
        let look = self.past.pop()?;
        self.now = Some(look.clone());
        Some(look)
    }
}

/// How wide a panel is in a window `w` wide, and whether there is room for one on both sides of the figure.
pub(super) fn panels(w: f32) -> (f32, bool) {
    let wide = (w * PANEL_SHARE).clamp(PANEL_MIN, PANEL_MAX).min(w * PANEL_MOST);
    (wide, w - 2.0 * wide >= STAGE_MIN)
}

pub(super) fn draw(ctx: &Context, theme: &Theme, state: &mut GuiState) {
    let plan = plan();
    let none = Plan { corners: Vec::new() };
    let plan = plan.as_deref().unwrap_or(&none);
    let screen = ctx.content_rect();
    let (wide, both) = panels(screen.width());
    let pass = ctx.cumulative_pass_nr();
    let again = state.build.edit_look.begin(plan, state.build.showroom_mode, pass);
    super::figures::key(ctx, state);
    // The wall of people keeps its order, and who was picked on it, while the page is open, its corner or not (faces.rs).
    let wall = &mut state.player.characters.wall;
    wall.drawn = if again && wall.drawn != 0 { pass } else { 0 };
    let sides = [0, 1].map(|side| state.build.edit_look.shown(plan, side, both));

    // The corners: each one's words and shades, and the panel it has open.
    let inner = [screen.left() + wide, screen.right() - wide];
    let words: Vec<[String; 3]> = plan.corners.iter().map(|c| [format!("look_{}", c.id), format!("characters.corner_{}", c.id), format!("characters.corner_{}_hint", c.id)]).collect();
    let buttons: Vec<PageCorner> = plan
        .corners
        .iter()
        .zip(&words)
        .map(|(c, [id, word, hint])| {
            let side = usize::from(!c.corner.left());
            PageCorner {
                id,
                corner: c.corner,
                shades: realm_shades_of(&c.colour).map_or_else(|| theme.realm_system(), |s| s(theme)),
                word: t_dyn(word),
                icon: &c.icon,
                hint,
                open: sides[side].is_some_and(|o| o.id == c.id).then_some(inner[side]),
            }
        })
        .collect();
    let reach = |at: Corner| buttons.iter().find(|b| b.corner == at).map_or(0.0, |b| corners::page_corner_at(ctx, theme, b).1);

    // The room of the corners' two bars, free but for what stands in its middle, so the panels stand between the corners.
    strip(ctx, theme, true, [reach(Corner::TopLeft), reach(Corner::TopRight)], |ui| {
        ui.label(RichText::new(t("characters.name")).color(theme.text_secondary()));
        ui.add(TextEdit::singleline(&mut state.player.character_name).desired_width(NAME_WIDTH)).hint("characters.name_in_mirror_hint");
    });
    let (mut undo, mut done) = (false, false);
    strip(ctx, theme, false, [reach(Corner::BottomLeft), reach(Corner::BottomRight)], |ui| {
        undo = widgets::Button::secondary(t("characters.undo")).disabled(state.build.edit_look.past.is_empty()).hint("characters.undo_hint").show(ui, theme);
        ui.add_space(theme.spacing_md);
        draw_backdrop(ui, theme, state);
        ui.add_space(theme.spacing_md);
        done = widgets::Button::primary(t("characters.done")).hint("characters.done_hint").show(ui, theme);
    });

    let mut at = [Rect::NOTHING; 2];
    for (side, c) in sides.into_iter().enumerate() {
        let Some(c) = c else { continue };
        let panel = if side == 0 { Panel::left("edit_look_left") } else { Panel::right("edit_look_right") };
        let edge = buttons.iter().find(|b| b.corner == c.corner).map_or(theme.border(), |b| b.shades.middle);
        at[side] = ctx
            .root_ui(|root| {
                panel.resizable(false).exact_size(wide).show_separator_line(false).show(root, |ui| {
                    ui.add_space(theme.spacing_sm);
                    ScrollArea::vertical().id_salt(("edit_look", &c.id)).auto_shrink([false, false]).show(ui, |ui| {
                        for part in &c.parts {
                            draw_part(ui, theme, state, plan, part);
                        }
                        ui.add_space(theme.spacing_md);
                    });
                })
            })
            .response
            .rect;
        // Its inner side is edged in its corner's color, which goes on from the corner's own.
        ctx.root_ui(|root| root.painter().with_clip_rect(screen).vline(inner[side], at[side].y_range(), Stroke::new(theme.nav_active_border_width, edge)));
    }
    super::DRAWN.with(|d| d.set(super::Drawn { screen, left: at[0], right: at[1] }));
    say_how_to_turn(ctx, theme, state, &at);
    if plan.corners.is_empty() {
        ctx.root_ui(|root| root.label(RichText::new(t("characters.corners_unread")).color(theme.warning())));
    }

    for (c, b) in plan.corners.iter().zip(&buttons) {
        if corners::page_corner(ctx, theme, b) {
            state.build.edit_look.press(c, both);
        }
    }

    if undo {
        if let Some((appearance, outfit)) = state.build.edit_look.undo() {
            (state.player.appearance, state.player.outfit) = (appearance, outfit);
            (state.player.appearance_dirty, state.player.outfit_dirty) = (true, true);
            // Whoever was picked on the wall is not what they look like any more.
            let wall = &mut state.player.characters.wall;
            wall.picked.clear();
            wall.before = None;
        }
    }
    let look = (state.player.appearance.clone(), state.player.outfit.clone());
    state.build.edit_look.keep(look, ctx.input(|i| i.pointer.any_down()));

    if done {
        // The look goes to the shared world now (the look, 2026-11-09): once, when Done is pressed, never while a slider is
        // dragged.
        state.player.characters.look_send = true;
        // Opened from the picker, it goes back there; else into the world.
        if state.build.showroom_return_to_picker {
            state.build.showroom_return_to_picker = false;
            state.build.showroom_mode = 0;
        } else {
            state.build.showroom_confirm = true;
        }
    }
}

/// The bar's room at the `top` or the bottom with `add` in its middle, between what its two corners take (`ends`); in a window
/// too narrow for it there, in a row of its own beside them, over or under.
fn strip(ctx: &Context, theme: &Theme, top: bool, ends: [f32; 2], add: impl FnOnce(&mut egui::Ui)) {
    let name = if top { "edit_look_top" } else { "edit_look_bottom" };
    let bar = corners::row_height(ctx, theme);
    // As wide as it was last frame.
    let key = Id::unique((name, "width"));
    let need: f32 = ctx.data(|d| d.get_temp(key)).unwrap_or(0.0);
    let beside = need <= ctx.content_rect().width() - ends[0] - ends[1];
    let panel = if top { Panel::top(name) } else { Panel::bottom(name) };
    ctx.root_ui(|root| {
        panel.exact_size(if beside { bar } else { 2.0 * bar }).resizable(false).frame(Frame::NONE).show_separator_line(false).show(root, |ui| {
            let all = ui.max_rect();
            let row = match (beside, top) {
                (true, _) => Rect::from_min_max(all.min + Vec2::new(ends[0], 0.0), all.max - Vec2::new(ends[1], 0.0)),
                (false, true) => all.with_min_y(all.bottom() - bar),
                (false, false) => all.with_max_y(all.top() + bar),
            };
            // With the whole window's width to lay itself out in, so what is measured is what it wants, never what was left
            // for it: squeezed between the corners the name's box said it fitted, and never took the row of its own.
            let from = Pos2::new((row.center().x - 0.5 * need).max(row.left()), row.top());
            let at = Rect::from_min_size(from, Vec2::new(ctx.content_rect().width(), row.height()));
            let plate = Frame::NONE.fill(theme.bg_panel()).corner_radius(theme.border_radius).inner_margin(Margin::symmetric(theme.spacing_sm as i8, 0));
            let layout = Layout::left_to_right(egui::Align::Center);
            let got = ui.scope_builder(UiBuilder::new().max_rect(at).layout(layout), |ui| plate.show(ui, add).response.rect.width()).inner.ceil();
            if (got - need).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(key, got));
                ui.ctx().request_repaint();
            }
        })
    });
}

/// The narrowest the words on turning the figure are written, points: a column narrower than this had one
/// or two words a line, down the whole figure (BUG-NEW-20).
const TURN_WORDS_LEAST: f32 = 200.0;

/// How to turn the figure and come closer, written over the stage until somebody did. Beside an open
/// panel in a small window there is no room for them: they wait until it is shut.
fn say_how_to_turn(ctx: &Context, theme: &Theme, state: &mut GuiState, panels: &[Rect; 2]) {
    let look = &mut state.build.edit_look;
    look.turned |= ctx.input(|i| i.pointer.is_decidedly_dragging()) && !ctx.egui_is_using_pointer();
    if look.turned {
        return;
    }
    let screen = ctx.content_rect();
    let left = if panels[0].is_positive() { panels[0].right() } else { screen.left() };
    let right = if panels[1].is_positive() { panels[1].left() } else { screen.right() };
    let bar = corners::row_height(ctx, theme);
    let room = right - left - 2.0 * bar;
    if room < TURN_WORDS_LEAST {
        return;
    }
    ctx.root_ui(|root| {
        let p = root.painter().with_clip_rect(screen);
        let font = egui::FontId::proportional(theme.font_size_small);
        let mut job = egui::text::LayoutJob::simple(t("characters.orbit_line").to_string(), font, theme.text_primary(), room);
        job.halign = egui::Align::Center;
        let g = p.layout_job(job);
        let at = Pos2::new((left + right) * 0.5, screen.bottom() - 2.5 * bar - g.size().y);
        let plate = Rect::from_min_size(at - Vec2::new(g.size().x * 0.5, 0.0), g.size()).expand(theme.spacing_sm);
        p.rect_filled(plate, theme.border_radius, theme.bg_panel().gamma_multiply(0.7));
        p.galley(at, g, theme.text_primary());
    });
}

fn draw_part(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, plan: &Plan, part: &Part) {
    match part {
        Part::Faces => faces::draw(ui, theme, state),
        Part::Color(tint) => draw_color(ui, theme, state, *tint),
        Part::BodyType => draw_body_type(ui, theme, state),
        Part::Height => draw_height(ui, theme, state),
        Part::Shape => draw_body_shape(ui, theme, state),
        Part::Wear(kinds) => draw_wearables(ui, theme, state, kinds),
        Part::Details(groups) => draw_details(ui, theme, state, |g| groups.iter().any(|x| x == g)),
        Part::OtherDetails => {
            let named = |g: &str| plan.corners.iter().flat_map(|c| &c.parts).any(|p| matches!(p, Part::Details(of) if of.iter().any(|x| x == g)));
            draw_details(ui, theme, state, |g| !named(g));
        }
        Part::Wardrobe => draw_wardrobe(ui, theme, state),
    }
}

#[cfg(test)]
#[path = "edit_tests.rs"]
pub(super) mod tests;
