//! HOW YOUR HOUSE LOOKS: the house itself, and the roof, the walls, the fence, the paint and the flowers a person
//! picks for their own home (2026-12-22, docs/design/home-grid.md section 13.6, rungs 5 and 6), a
//! widget of Home, under Game (your_home.rs).
//!
//! WHY. The neighbours' homes are each dealt a roof, walls, a fence, a paint and flowers, so no two match (the
//! operator, 2026-12-22: "clone to all the other plots with a bit of variation"). A person's own home
//! is never changed for them: it stays as its design is until they pick here.
//!
//! WHAT IS PICKED FROM is data/homes/finishes.ron, the list the neighbours are dealt from, so a row
//! added there in Notepad can be picked here. A pick is kept in the home itself
//! (`HomeStructure::finishes`) and the world is drawn again at once, by the same mark the build editor
//! sets, so it is saved with the home as any edit of it is (engine/own_home.rs).
//!
//! ANOTHER HOUSE is looked at first and moved into with a button: a click on its name draws it, in the
//! person's own picks, and says what it is; "Move into this house" moves everything that stands in the
//! home along (engine/moving_house.rs). What the person built onto the old house in the build editor stays
//! with it, and the card says so beforehand.
//!
//! THE DRAWING is the house itself: the geometry the world draws (`HomeStructure::house_facets`), in the
//! colours picked, turned by dragging. It is drawn into a small picture with a depth for every point,
//! because a window's frame stands 2 cm off its wall and no order of whole triangles gets that right.
//! The picture is made again when a pick or the turn changes, never every frame.
//!
//! IN THE DEV MODE THERE ARE TWO HOMES (2026-12-23): the one everyone on this computer starts with, which the
//! build editor makes there (`config::authors_data_files`), and the person's own. The card picks which one
//! stands on the plot (engine/own_home.rs `stand_asked_home`). While the first does, its houses are only
//! looked at, and one sentence says so in place of the picks and the move.
//!
//! A ROOM SHARED WITH THE HOME BEHIND (2026-12-25, docs/design/joined-homes.md, rung 2) is built and taken down here too
//! (engine/shared_room.rs): it is part of the house. Where it can't be, the card says why.
//!
//! A home with no house to finish (a cabin aboard) has no card. The website has none either: it has no
//! world to draw the home in, and a home is saved by the app.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use egui::{Atom, Color32, ColorImage, CornerRadius, RichText, Sense, Stroke, StrokeKind, Vec2};
use glam::Vec3;
use humanity_core::i18n::{language, t, tf};
use humanity_ship::home_exterior::Facet;
use humanity_ship::home_structure::HomeStructure;
use humanity_ship::home_variety::{finish_edits, house_of, Finishing, DESIGN_CHOICE, FENCE_CHOICE, FLOWERS_CHOICE, ROOF_CHOICE, TINT_CHOICE, WALLS_CHOICE};
use humanity_ship::ship_structure::HomeDesign;
use humanity_ship::window_flowers::FlowerRow;

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, cards, Hint};
use crate::gui::GuiState;

/// The choices in the order a person looks a house over: from the top down, then the paint and the flowers.
/// (choice, its line with what is picked, the hint on its options)
const CHOICES: [(&str, &str, &str); 5] = [
    (ROOF_CHOICE, "home_outside.roof", "home_outside.roof_hint"),
    (WALLS_CHOICE, "home_outside.walls", "home_outside.walls_hint"),
    (FENCE_CHOICE, "home_outside.fence", "home_outside.fence_hint"),
    (TINT_CHOICE, "home_outside.tint", "home_outside.tint_hint"),
    (FLOWERS_CHOICE, "home_outside.flowers", "home_outside.flowers_hint"),
];

/// How tall the drawing is, points.
const DRAWING_H: f32 = 250.0;
/// How far the drawing's eye looks down, radians.
const PITCH: f32 = 0.42;
/// The turn it starts at: the front, with a gable and a long side both in view.
const TURN: f32 = 0.65;
/// Dots drawn a point, so edges are smooth when the picture is laid down.
const DOTS: f32 = 2.0;
/// Longer than this since the card was last drawn, seconds, and the house is read again: it may have
/// been built on in the editor meanwhile.
const AWAY_S: f64 = 0.5;

/// What the card keeps between frames.
#[derive(Default)]
struct Kept {
    /// The finishes as read, and what they were read for: the language and the count of their edits.
    finishing: Option<((&'static str, u64), Option<Rc<Finishing>>)>,
    /// The house drawn, and what it was drawn from: its design's id and the picks.
    house: Option<((&'static str, BTreeMap<String, String>), Rc<Vec<Facet>>)>,
    /// The house the person is looking at, when it is not their own.
    looking: Option<&'static str>,
    /// The picture of it, and the turn, width and height it was drawn at.
    picture: Option<((u32, usize, usize), egui::TextureHandle)>,
    /// How far the person has turned it, radians.
    turned: f32,
    last_drawn: f64,
}

fn with_kept<R>(f: impl FnOnce(&mut Kept) -> R) -> R {
    // reuse: the finishes are read again after an edit of their files (`finish_edits`) or another
    // language, the house and its picture made again after a pick or a visit elsewhere; all of it
    // every frame with the reuse switch off (`kept_finishing`, `kept_house`, `draw_house`).
    thread_local! {
        static KEPT: RefCell<Kept> = RefCell::new(Kept::default());
    }
    KEPT.with(|k| f(&mut k.borrow_mut()))
}

/// The finishes to pick from. None while their files do not read (the log says why).
fn kept_finishing() -> Option<Rc<Finishing>> {
    let want = (language(), finish_edits());
    with_kept(|k| {
        if !humanity_core::reuse::keeps(k.finishing.as_ref().map(|f| f.0), want, humanity_core::reuse::enabled()) {
            let read = Finishing::load(&humanity_core::storage::data_dir(), "", std::iter::empty()).map(Rc::new);
            k.finishing = Some((want, read));
            k.house = None;
        }
        k.finishing.as_ref().and_then(|f| f.1.clone())
    })
}

/// The house `body` (of design `id`) as it is picked now, for the drawing.
fn kept_house(id: &'static str, body: &HomeStructure, finishing: &Finishing, now: f64) -> Rc<Vec<Facet>> {
    with_kept(|k| {
        let away = now - k.last_drawn > AWAY_S || now < k.last_drawn;
        k.last_drawn = now;
        let want = (id, body.finishes.clone());
        let have = k.house.as_ref().filter(|_| !away).map(|h| &h.0);
        if !humanity_core::reuse::keeps(have, &want, humanity_core::reuse::enabled()) {
            k.house = Some((want, Rc::new(body.house_facets(finishing))));
            k.picture = None;
        }
        k.house.as_ref().map(|h| h.1.clone()).unwrap_or_default()
    })
}

/// The person's own home in the world, while there is one with a house on it.
fn own_home(state: &GuiState) -> Option<&HomeStructure> {
    let ship = state.build.ship_structure.as_ref()?;
    ship.zones.get(ship.home_zone_index()).map(|z| &z.body).filter(|b| b.has_a_house())
}

/// The card, or nothing for a home with no house to finish.
pub fn draw_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let Some(body) = own_home(state) else { return };
    let Some(finishing) = kept_finishing() else { return };
    let kind = state.build.ship_structure.as_ref().and_then(|s| s.home.as_ref()).map_or("", |h| h.kind.as_str());
    let Some((mine, built)) = house_of(kind, body) else { return };
    let mut picks = body.finishes.clone();
    picks.remove(DESIGN_CHOICE);
    // The house on show: the person's own, or another they are looking at, in their own picks.
    let looking = with_kept(|k| k.looking).filter(|id| *id != mine);
    let other = looking.and_then(HomeDesign::built_in_ref).map(|d| HomeStructure { finishes: body.finishes.clone(), ..d.body.clone() });
    let house = kept_house(looking.unwrap_or(mine), other.as_ref().unwrap_or(body), &finishing, ui.input(|i| i.time));
    let own_work = looking.is_some() && !body.same_plan(&built.body);
    let mut move_into: Option<&'static str> = None;
    let mut picked: Option<(&'static str, Option<String>)> = None;
    let mut undo = false;
    let (fenced, mut fence) = (body.is_fenced(), None);
    let look_only = crate::config::authors_data_files(state);
    let two_homes = state.prefs.settings.play_mode.allows(crate::config::Capability::DefaultHomeAuthoring);
    let mut stand: Option<bool> = None;
    let shared = shared_room(state).filter(|_| looking.is_none());
    let mut share: Option<bool> = None;
    widgets::card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        if !widgets::section_disclosure(ui, theme, ("homes_sec", "outside"), t("home_outside.title"), None) { // i18n-exempt: a section id, never shown
            return;
        }
        if !look_only {
            widgets::body_hint(ui, theme, t("home_outside.intro"));
            ui.add_space(theme.spacing_sm);
        }
        cards::Grid::new("home_outside").plain().top_aligned().min_width(420.0).max_columns(2).show(ui, theme, 2, |ui, i| {
            if i == 0 {
                draw_house(ui, theme, &house);
                return;
            }
            if two_homes {
                stand = draw_two_homes(ui, theme, !look_only);
            }
            if let Some(id) = draw_houses(ui, theme, &finishing, kind, looking.unwrap_or(mine)) {
                with_kept(|k| k.looking = Some(id).filter(|id| *id != mine));
            }
            if look_only {
                ui.label(RichText::new(t("home_outside.look_only")).size(theme.font_size_body).color(theme.text_secondary()));
                return;
            }
            if let Some(id) = looking {
                if own_work {
                    widgets::body_hint(ui, theme, t("home_outside.own_work"));
                }
                if widgets::Button::primary(t("home_outside.move_in")).hint("home_outside.move_in_hint").show(ui, theme) {
                    move_into = Some(id);
                }
                ui.add_space(theme.spacing_sm);
            }
            fence = draw_fence(ui, theme, fenced);
            for (choice, line, hint) in CHOICES {
                if let Some(p) = draw_choice(ui, theme, &finishing, &picks, choice, line, hint) {
                    picked = Some((choice, p));
                }
            }
            if (fenced || picks != built.body.finishes) && widgets::touch::small_button(ui, t("home_outside.reset")).hint("home_outside.reset_hint").clicked() {
                undo = true;
            }
            if let Some(shared) = &shared {
                share = draw_shared_room(ui, theme, shared);
            }
        });
    });
    ui.add_space(theme.spacing_sm);
    if stand.is_some() {
        with_kept(|k| k.looking = None);
        state.homes.dev_home = stand;
        return;
    }
    if share.is_some() {
        state.homes.shared_room = share;
    }
    if let Some(id) = move_into {
        with_kept(|k| k.looking = None);
        state.homes.move_into = Some(id.to_string());
    }
    if undo {
        fence = Some(false);
    }
    if picked.is_none() && fence.is_none() {
        return;
    }
    let Some(ship) = state.build.ship_structure.as_mut() else { return };
    let home = ship.home_zone_index();
    let Some(zone) = ship.zones.get_mut(home) else { return };
    if undo {
        let house = zone.body.finishes.remove_entry(DESIGN_CHOICE);
        zone.body.finishes = built.body.finishes.iter().map(|(c, p)| (c.clone(), p.clone())).chain(house).collect();
    }
    if let Some(fenced) = fence {
        zone.body.put_fence(fenced);
    }
    if let Some((choice, pick)) = picked {
        match pick.or_else(|| built.body.finishes.get(choice).cloned()) {
            Some(id) => zone.body.finishes.insert(choice.to_string(), id),
            None => zone.body.finishes.remove(choice),
        };
    }
    state.build.construction_structure_dirty = true;
}

/// The room shared with the home behind: whether one stands at the person's home, or why none can be built, in plain words.
/// None for a home that is on no plot, or has no house.
pub(crate) fn shared_room(state: &GuiState) -> Option<Result<bool, String>> {
    let ship = state.build.ship_structure.as_ref()?;
    let body = own_home(state)?;
    let kind = ship.home_plot()?.kind.as_str();
    if humanity_ship::joined::joined_with(ship).is_some() {
        return Some(Ok(true));
    }
    if humanity_systems::persistence::live_save::active_home().is_server() {
        return Some(Err(t("home_outside.shared_on_server").to_string()));
    }
    if humanity_ship::joined::home_behind(ship).is_none() {
        return Some(Err(t("home_outside.shared_nobody_behind").to_string()));
    }
    let (mine, _) = house_of(kind, body)?;
    if mine != kind {
        // It fits the kind's first house so far (joined-homes.md, rung 6).
        let finishing = kept_finishing()?;
        let first = finishing.finishes().houses.iter().find(|h| h.id == kind)?;
        return Some(Err(tf("home_outside.shared_other_house", &[("name", &first.name)])));
    }
    Some(Ok(false))
}

/// The shared room: what it is, and the button that builds it or takes it down; or why there is none to build. What was asked for this frame.
fn draw_shared_room(ui: &mut egui::Ui, theme: &Theme, shared: &Result<bool, String>) -> Option<bool> {
    ui.add_space(theme.spacing_sm);
    ui.label(RichText::new(t("home_outside.shared_title")).size(theme.font_size_body).color(theme.text_primary()));
    let stands = match shared {
        Ok(stands) => *stands,
        Err(why) => {
            widgets::body_hint(ui, theme, why);
            return None;
        }
    };
    widgets::body_hint(ui, theme, t(if stands { "home_outside.shared_have" } else { "home_outside.shared_intro" }));
    let (label, hint) = if stands { ("home_outside.shared_take_down", "home_outside.shared_take_down_hint") } else { ("home_outside.shared_build", "home_outside.shared_build_hint") };
    widgets::Button::secondary(t(label)).hint(hint).show(ui, theme).then_some(!stands)
}

/// In the Dev mode, the two homes that can stand on the plot, the one that does picked out (`own`: theirs).
/// The other one when it was clicked this frame.
fn draw_two_homes(ui: &mut egui::Ui, theme: &Theme, own: bool) -> Option<bool> {
    ui.label(RichText::new(t("home_outside.on_plot")).size(theme.font_size_body).color(theme.text_primary()));
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        for (theirs, name, hint) in [
            (false, "home_outside.on_plot_shared", "home_outside.on_plot_shared_hint"),
            (true, "home_outside.on_plot_own", "home_outside.on_plot_own_hint"),
        ] {
            if ui.add(egui::Button::selectable(own == theirs, t(name))).hint(hint).clicked() && own != theirs {
                clicked = Some(theirs);
            }
        }
    });
    ui.add_space(theme.spacing_sm);
    clicked
}

/// The houses of the kind: which is on show, in words, then every one by name, and what the one on show is.
/// The one clicked this frame.
fn draw_houses(ui: &mut egui::Ui, theme: &Theme, finishing: &Finishing, kind: &str, shown: &str) -> Option<&'static str> {
    let rows = &finishing.finishes().houses;
    let mut houses: Vec<_> = HomeDesign::built_in_of(kind).filter_map(|id| Some((id, rows.iter().find(|h| h.id == id)?))).collect();
    houses.sort_by(|a, b| a.1.name.cmp(&b.1.name));
    if houses.len() < 2 {
        return None;
    }
    let on = houses.iter().find(|h| h.0 == shown).map(|h| h.1);
    let line = tf("home_outside.house", &[("name", &on.map_or("", |h| h.name.as_str()))]);
    ui.label(RichText::new(line).size(theme.font_size_body).color(theme.text_primary()));
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        for (id, row) in &houses {
            if ui.add(egui::Button::selectable(*id == shown, row.name.as_str())).hint("home_outside.house_hint").clicked() {
                clicked = Some(*id);
            }
        }
    });
    if let Some(h) = on {
        widgets::body_hint(ui, theme, &h.about);
    }
    ui.add_space(theme.spacing_sm);
    clicked
}

/// What is round the garden: nothing, as on every plot, or a fence. Some with the one clicked this frame.
fn draw_fence(ui: &mut egui::Ui, theme: &Theme, fenced: bool) -> Option<bool> {
    let name = if fenced { t("home_outside.garden_fence") } else { t("home_outside.garden_open") };
    ui.label(RichText::new(tf("home_outside.garden", &[("name", &name)])).size(theme.font_size_body).color(theme.text_primary()));
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        for (to, name, hint) in
            [(false, "home_outside.garden_open", "home_outside.garden_open_hint"), (true, "home_outside.garden_fence", "home_outside.garden_fence_hint")]
        {
            if ui.add(egui::Button::selectable(fenced == to, t(name))).hint(hint).clicked() && fenced != to {
                clicked = Some(to);
            }
        }
    });
    ui.add_space(theme.spacing_sm);
    clicked
}

/// One choice: what is picked, in words, then every option with its colour beside its name. The option
/// clicked this frame (None in it: as the home was built).
fn draw_choice(
    ui: &mut egui::Ui,
    theme: &Theme,
    finishing: &Finishing,
    picks: &BTreeMap<String, String>,
    choice: &str,
    line: &'static str,
    hint: &'static str,
) -> Option<Option<String>> {
    let f = finishing.finishes();
    let tint = picks.get(TINT_CHOICE).map(String::as_str);
    let mut options: Vec<(&str, &str, Color32)> = if choice == TINT_CHOICE {
        f.tints.iter().map(|c| (c.id.as_str(), c.name.as_str(), paint(c.colour))).collect()
    } else if choice == FLOWERS_CHOICE {
        // The colour most of them have; a row with no flowers shows no colour.
        let most = |r: &FlowerRow| r.colours.iter().max_by_key(|c| c.1).map_or(Color32::TRANSPARENT, |c| paint(c.0));
        f.flowers.iter().map(|r| (r.id.as_str(), r.name.as_str(), most(r))).collect()
    } else {
        let rows = match choice {
            ROOF_CHOICE => &f.roofs,
            WALLS_CHOICE => &f.walls,
            _ => &f.fences,
        };
        rows.iter().map(|r| (r.id.as_str(), r.name.as_str(), shown(finishing.swatch(r, tint)))).collect()
    };
    options.sort_by(|a, b| a.1.cmp(b.1));
    let on = picks.get(choice).map(String::as_str);
    let name = on.and_then(|id| options.iter().find(|o| o.0 == id)).map_or(t("home_outside.as_built"), |o| o.1);
    ui.label(RichText::new(tf(line, &[("name", &name)])).size(theme.font_size_body).color(theme.text_primary()));
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        if ui.add(egui::Button::selectable(on.is_none(), t("home_outside.as_built"))).hint("home_outside.as_built_hint").clicked() {
            clicked = Some(None);
        }
        for (id, name, colour) in options {
            let edge = Stroke::new(1.0_f32, theme.text_muted());
            let square = Atom::paint(Vec2::splat(theme.font_size_body), move |ui, args| {
                ui.painter().rect(args.rect, CornerRadius::same(3), colour, edge, StrokeKind::Inside);
            });
            if ui.add(egui::Button::selectable(on == Some(id), (square, name))).hint(hint).clicked() {
                clicked = Some(Some(id.to_string()));
            }
        }
    });
    ui.add_space(theme.spacing_sm);
    clicked
}

/// A paint of the file (sRGB, 0 to 255) as the screen draws it.
fn paint((r, g, b): (u8, u8, u8)) -> Color32 {
    Color32::from_rgb(r, g, b) // theme-exempt: the paint's own colour, homes/finishes.ron data
}

/// A colour in linear light as the screen draws it.
fn shown(rgb: [f32; 3]) -> Color32 {
    egui::Rgba::from_rgb(rgb[0], rgb[1], rgb[2]).into() // theme-exempt: a finish's own colour, ship/looks.ron data
}

/// The house, turned by dragging it.
fn draw_house(ui: &mut egui::Ui, theme: &Theme, house: &[Facet]) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), DRAWING_H), Sense::drag());
    let resp = resp.called(t("home_outside.drawing")).hint("home_outside.drawing_hint");
    if house.is_empty() || !ui.is_rect_visible(rect) {
        return;
    }
    let turned = with_kept(|k| {
        k.turned -= resp.drag_delta().x * 0.01;
        k.turned
    });
    let turn = TURN + turned;
    // Fewer dots where the drawing is wider than the graphics card takes a picture (BUG-976).
    let most = ui.input(|i| i.max_texture_side) as f32;
    let dots = DOTS.min(most / rect.width().max(rect.height()));
    let (w, h) = ((rect.width() * dots) as usize, (rect.height() * dots) as usize);
    let want = (turn.to_bits(), w, h);
    let ctx = ui.ctx().clone();
    let texture = with_kept(|k| {
        if !humanity_core::reuse::keeps(k.picture.as_ref().map(|p| p.0), want, humanity_core::reuse::enabled()) {
            let image = picture(house, turn, w, h);
            k.picture = Some((want, ctx.load_texture("home_outside", image, egui::TextureOptions::LINEAR)));
        }
        k.picture.as_ref().map(|p| p.1.id())
    });
    let radius = CornerRadius::same(theme.border_radius as u8);
    ui.painter().rect_filled(rect, radius, theme.bg_secondary());
    if let Some(id) = texture {
        let whole = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
        ui.painter().image(id, rect, whole, Color32::WHITE);
    }
    let edge = if resp.hovered() { theme.hover_stroke() } else { Stroke::new(1.0_f32, theme.border()) };
    ui.painter().rect_stroke(rect, radius, edge, StrokeKind::Inside);
}

/// `house` as a picture `w` by `h` dots, looked at from `turn` round it and a little above, on a patch of
/// grass, with nothing (see-through) round it. Every dot keeps the nearest face.
fn picture(house: &[Facet], turn: f32, w: usize, h: usize) -> ColorImage {
    let (lo, hi) = house.iter().flat_map(|f| f.corners).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), p| (lo.min(p), hi.max(p)));
    let middle = (lo + hi) * 0.5;
    // The patch it stands on: a metre past it all round.
    let y = lo.y.min(0.0) - 0.01;
    let patch = [(lo.x - 1.0, lo.z - 1.0), (hi.x + 1.0, lo.z - 1.0), (hi.x + 1.0, hi.z + 1.0), (lo.x - 1.0, hi.z + 1.0)].map(|(x, z)| Vec3::new(x, y, z));
    let grass = |a: usize, b: usize, c: usize| Facet { corners: [patch[a], patch[b], patch[c]], normal: Vec3::Y, rgb: GRASS_RGB };
    let ground = [grass(0, 1, 2), grass(0, 2, 3)];
    let (st, ct) = turn.sin_cos();
    let (sp, cp) = PITCH.sin_cos();
    let (right, up, toward) = (Vec3::new(ct, 0.0, -st), Vec3::new(-st * sp, cp, -ct * sp), Vec3::new(st * cp, sp, ct * cp));
    // The scale at which it fits whichever way it is turned.
    let reach = Vec3::new(hi.x - lo.x + 2.0, 0.0, hi.z - lo.z + 2.0).length() * 0.5;
    let tall = (hi.y - y) * 0.5 * cp + reach * sp;
    let scale = (w as f32 * 0.5 / reach).min(h as f32 * 0.5 / tall) * 0.98;
    let mut dots = vec![Color32::TRANSPARENT; w * h];
    let mut near = vec![f32::MIN; w * h];
    for f in ground.iter().chain(house) {
        if f.normal.dot(toward) <= 0.0 {
            continue;
        }
        let p = f.corners.map(|c| {
            let c = c - middle;
            Vec3::new(w as f32 * 0.5 + c.dot(right) * scale, h as f32 * 0.5 - c.dot(up) * scale, c.dot(toward))
        });
        // Light from high on one side, so two walls that meet are told apart.
        let lit = 0.42 + 0.62 * f.normal.dot(Vec3::new(0.45, 0.8, 0.4)).max(0.0);
        let colour = shown(f.rgb.map(|c| (c * lit).min(1.0)));
        let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
        if area.abs() < 1e-6 {
            continue;
        }
        let range = |a: f32, b: f32, c: f32, n: usize| (a.min(b).min(c).floor().max(0.0) as usize)..((a.max(b).max(c).ceil().max(0.0) as usize).min(n));
        for y in range(p[0].y, p[1].y, p[2].y, h) {
            for x in range(p[0].x, p[1].x, p[2].x, w) {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let b = ((px - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (py - p[0].y)) / area;
                let c = ((p[1].x - p[0].x) * (py - p[0].y) - (px - p[0].x) * (p[1].y - p[0].y)) / area;
                let a = 1.0 - b - c;
                if a < 0.0 || b < 0.0 || c < 0.0 {
                    continue;
                }
                let depth = a * p[0].z + b * p[1].z + c * p[2].z;
                let at = y * w + x;
                if depth > near[at] {
                    near[at] = depth;
                    dots[at] = colour;
                }
            }
        }
    }
    ColorImage::new([w, h], dots)
}

/// The grass the drawing stands on, in linear light.
const GRASS_RGB: [f32; 3] = [0.09, 0.16, 0.05]; // theme-exempt: grass, not a colour of the app's

#[cfg(test)]
#[path = "home_outside_tests.rs"]
mod tests;
