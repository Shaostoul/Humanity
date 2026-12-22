//! COLONY (2026-12-20, docs/design/top-menu-and-game-pages.md section 10, the third of Play's four
//! pages): the place your home stands in. The mothership today; later the launch's desert outpost,
//! a station or a town on Earth. The brief: "Word it so it fits any colony, not only a ship", so
//! every word on this page names the colony, never a ship.
//!
//! WHAT IT HOLDS, as `data/gui/colony.json` lists its widgets (Notepad; read again when saved,
//! `KeptJson`). The page has no Arrange control yet: the file is edited in a text editor, a gap
//! logged in docs/design/in-app-ops.md.
//! - "where": which colony your home is in and where in it, by the address the Map's Find gives your
//!   home (`humanity_ship::finds::address`).
//! - "power": the colony's power plant and your home's tie to it. The Ship status page showed it
//!   until that page folded into Your home on 2026-12-18. It moved out of Your home to here the
//!   day this page was built. The rows are the plant (data/ship_power.ron), whether your home is on
//!   it, what your home draws and gives back now, and the meter's totals. Your home keeps its own
//!   power, with the one flow chart in which the colony's feed is one of its sources, and the graph
//!   of what it draws and gives back.
//! - "ways": a button to the Map, whose Find and Directions (Maps increment 4, aboard) find the
//!   colony's places, streets, homes, rooms, lifts and hangars. Nothing of the map is drawn twice.
//! - "captain", "crew", "hangars": the colony's captain, the people who live and work in it, and the
//!   hangars' comings and goings. Spaces today, which say plainly what will be there and that
//!   nothing is yet; the crew and logistics lanes fill them.
//!
//! WHAT IT READS: the plant from `GuiState.world.colony_plant`, which engine/frame_cards.rs copies
//! from the data store on the frames that draw this page; the feed from `world.power_ship` (every
//! frame, for the HUD as well); the address from the ship's structure (`build.ship_structure`).
//!
//! THE WEBSITE: /colony (web/pages/colony.html, colony-app.js) is an example of this page, read
//! only, from data/game_example.json (scripts/gen-game-example.js writes its `colony` from the same
//! files): the widgets in this file's order, the plant, and the spaces with their words.
//!
//! COST: six cards of a few lines on frames the app draws anyway; the address is one search of the
//! ship's zones for your home's street, only while this page is drawn.

use egui::{Align2, FontId, RichText, Sense, Ui, Vec2};
use humanity_core::i18n::{fill, t, t_marked, tf};
use humanity_core::platform::device::{self, Capability};
use serde::Deserialize;

use crate::gui::kept_json::KeptJson;
use crate::gui::theme::Theme;
use crate::gui::widgets::tint_section::{self, Tint};
use crate::gui::widgets::{self, cards};
use crate::gui::{GuiPage, GuiState, How};

/// The widgets this page can draw, by the id `data/gui/colony.json` names them with: the code's own
/// list of kinds, like Your home's; which show, and in what order, is the file's.
pub const KINDS: &[&str] = &["where", "power", "ways", "captain", "crew", "hangars"];

/// The page's layout file, as written.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Layout {
    /// The least width of a widget's card, points: as many stand across as fit.
    pub card_width: f32,
    /// The widgets, in order across and then down.
    pub widgets: Vec<Slot>,
}

/// One widget's place in the list.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Slot {
    /// Which widget ([`KINDS`]).
    pub id: String,
    /// False hides it.
    #[serde(default = "shown")]
    pub show: bool,
    /// Its picture beside its heading, any emoji (drawn from the app's emoji pictures); empty for
    /// none.
    #[serde(default)]
    pub icon: String,
}

fn shown() -> bool {
    true
}

/// The ids in `layout` this version cannot draw, or that it lists twice: said on the page and in
/// the log, never silently dropped.
pub fn refused(layout: &Layout) -> Vec<String> {
    let mut seen: Vec<&str> = Vec::new();
    let mut bad = Vec::new();
    for s in &layout.widgets {
        if !KINDS.contains(&s.id.as_str()) || seen.contains(&s.id.as_str()) {
            bad.push(s.id.clone());
        }
        seen.push(&s.id);
    }
    bad
}

/// A widget's words by key: its heading, its hint, and for a space the line saying what will be
/// there. Keys are `&'static str` so the hint lint and the held-keys check can read them.
fn words(id: &str) -> (&'static str, &'static str, Option<&'static str>) {
    match id {
        "where" => ("colony.where", "colony.where_hint", None),
        "power" => ("colony.power", "colony.power_hint", None),
        "ways" => ("colony.ways", "colony.ways_hint", None),
        "captain" => ("colony.captain", "colony.captain_hint", Some("colony.captain_empty")),
        "crew" => ("colony.crew", "colony.crew_hint", Some("colony.crew_empty")),
        _ => ("colony.hangars", "colony.hangars_hint", Some("colony.hangars_empty")),
    }
}

// reuse: site: the page's layout file, read again when its modified time changes; with the "turn
// off all reuse" switch off, read every frame (gui/kept_json.rs).
static LAYOUT: KeptJson<Layout> = KeptJson::new("gui/colony.json");

/// What a press on the page asked for, done after the panel is drawn.
enum Press {
    /// Open the Map, whose Find and Directions find the colony's places.
    Map,
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let mut press = None;
    ctx.root_ui(|root| {
        egui::CentralPanel::default().frame(widgets::page_frame(theme)).show(root, |ui| {
            // A finger's flick keeps the page going (widgets/fling.rs).
            let reduce = state.prefs.settings.reduce_motion;
            widgets::fling::vertical(ui, "colony_page", reduce, egui::ScrollArea::vertical().id_salt("colony_page").auto_shrink([false, false]), |ui| {
                press = draw_page(ui, theme, state);
            });
        })
    });
    match press {
        Some(Press::Map) => state.go(GuiPage::Maps, How::From),
        None => {}
    }
}

fn draw_page(ui: &mut Ui, theme: &Theme, state: &GuiState) -> Option<Press> {
    widgets::section_header(ui, theme, t("colony.title"));
    widgets::glossary_note(ui, theme, "colony.lead");
    ui.add_space(theme.spacing_sm);
    // Everything here reads the 3D world running on this device, which phones do not run yet (the
    // hardware-notice rule: say what it needs and what works instead).
    if !device::has(Capability::World3d) {
        widgets::alert(ui, theme, widgets::AlertKind::Info, t("colony.phone"));
        return None;
    }
    let Some(layout) = LAYOUT.get() else {
        widgets::alert(ui, theme, widgets::AlertKind::Error, t("colony.layout_unread"));
        return None;
    };
    let bad = refused(&layout);
    if !bad.is_empty() {
        widgets::alert(ui, theme, widgets::AlertKind::Warning, &tf("colony.layout_refused", &[("ids", &bad.join(t("common.list_separator")))]));
    }
    let mut seen: Vec<&str> = Vec::new();
    let shown: Vec<&Slot> = layout
        .widgets
        .iter()
        .filter(|s| {
            let first = !seen.contains(&s.id.as_str());
            seen.push(&s.id);
            s.show && first && KINDS.contains(&s.id.as_str())
        })
        .collect();
    if shown.is_empty() {
        return None;
    }
    let mut press = None;
    let gap = theme.spacing_md;
    let across = cards::columns_for(ui.available_width().max(1.0), layout.card_width, gap, shown.len()).clamp(1, shown.len());
    ui.columns(across, |cols| {
        for (i, slot) in shown.iter().enumerate() {
            let ui = &mut cols[i % across];
            if let Some(p) = widget(ui, theme, state, slot) {
                press = Some(p);
            }
            ui.add_space(gap);
        }
    });
    press
}

/// One widget's card: its tint, its heading with its picture and hint, then its body.
fn widget(ui: &mut Ui, theme: &Theme, state: &GuiState, slot: &Slot) -> Option<Press> {
    let id = slot.id.as_str();
    let (title, hint, empty) = words(id);
    let tint = match id {
        "where" => Tint::Green,
        "power" => Tint::Red,
        "ways" => Tint::Blue,
        "captain" | "crew" => Tint::Yellow,
        _ => Tint::Cyan,
    };
    let mut press = None;
    tint_section::frame(ui, theme, tint, |ui| {
        ui.set_min_width(ui.available_width());
        widgets::with_hint(ui, hint, |ui| {
            ui.horizontal(|ui| {
                if !slot.icon.is_empty() {
                    let size = theme.font_size_heading * 1.2;
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
                    widgets::emoji::text(ui.painter(), r.center(), Align2::CENTER_CENTER, &slot.icon, FontId::proportional(size * 0.86), theme.text_primary());
                }
                ui.add(egui::Label::new(RichText::new(t(title)).size(theme.font_size_heading).strong().color(theme.text_primary())).selectable(false));
            })
        });
        ui.add_space(theme.spacing_xs);
        match id {
            "where" => where_you_live(ui, theme, state),
            "power" => power(ui, theme, state),
            "ways" => {
                line(ui, theme, t("colony.ways_lead"));
                ui.add_space(theme.spacing_xs);
                if widgets::Button::primary(t("colony.ways_open")).hint("colony.ways_open_hint").show(ui, theme) {
                    press = Some(Press::Map);
                }
            }
            // The spaces other lanes fill: what will be here, and that nothing is yet.
            _ => line(ui, theme, empty.map(t).unwrap_or_default()),
        }
    });
    press
}

/// Which colony your home is in, and its address there.
fn where_you_live(ui: &mut Ui, theme: &Theme, state: &GuiState) {
    line(ui, theme, t("colony.where_mothership"));
    let Some(ship) = state.build.ship_structure.as_ref() else {
        line(ui, theme, t("colony.where_unknown"));
        return;
    };
    match ship.home_plot() {
        Some(plot) => line(ui, theme, &tf("colony.where_address", &[("address", &humanity_ship::finds::address(ship, plot))])),
        None if ship.home_is_away() => line(ui, theme, t("colony.where_away")),
        None => line(ui, theme, t("colony.where_unknown")),
    }
}

/// The colony's power plant and your home's tie to it: the plant, then the meter.
fn power(ui: &mut Ui, theme: &Theme, state: &GuiState) {
    match &state.world.colony_plant {
        Some(plant) => line(ui, theme, &tf("colony.power_plant", &[("plant", &plant.reactor), ("mw", &format!("{:.0}", plant.electric_watts / 1.0e6))])),
        None => line(ui, theme, t("colony.power_no_plant")),
    }
    let feed = &state.world.power_ship;
    if !feed.fed {
        line(ui, theme, t("colony.power_off"));
        return;
    }
    line(ui, theme, &tf("colony.power_now", &[("drawn", &format!("{:.0}", feed.drawn_w)), ("returned", &format!("{:.0}", feed.returned_w))]));
    line(ui, theme, &fill(t_marked("colony.power_totals"), &[("drawn", &format!("{:.1}", feed.drawn_wh / 1000.0)), ("returned", &format!("{:.1}", feed.returned_wh / 1000.0))]));
}

/// One line of a card, its [[terms]] marked for their glossary cards.
fn line(ui: &mut Ui, theme: &Theme, words: &str) {
    widgets::glossary_words(ui, theme, words, theme.font_size_body, theme.text_secondary());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Layout {
        let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/gui/colony.json")).expect("read data/gui/colony.json");
        serde_json::from_str(&text).expect("data/gui/colony.json reads")
    }

    /// The shipped file lists every widget once, so the page draws all six as it comes.
    #[test]
    fn the_shipped_layout_lists_every_widget_once() {
        let layout = shipped();
        assert!(refused(&layout).is_empty(), "nothing refused: {:?}", refused(&layout));
        for k in KINDS {
            assert!(layout.widgets.iter().any(|s| s.id == *k), "data/gui/colony.json lists {k}");
        }
        assert!(layout.card_width >= 200.0, "a card wide enough to read");
    }

    /// A widget this version cannot draw, or one listed twice, is named, so a typo is said rather
    /// than silently dropped.
    #[test]
    fn an_unknown_or_repeated_widget_is_refused() {
        let mut layout = shipped();
        layout.widgets.push(Slot { id: "power".into(), show: true, icon: String::new() });
        layout.widgets.push(Slot { id: "harbour".into(), show: true, icon: String::new() });
        assert_eq!(refused(&layout), vec!["power".to_string(), "harbour".to_string()]);
    }

    /// Every widget has its heading, its hint and, for a space, its line, all in the word file.
    #[test]
    fn every_widget_has_its_words() {
        for k in KINDS {
            let (title, hint, empty) = words(k);
            assert!(title.ends_with(k), "{k}'s heading is its own: {title}");
            for key in [Some(title), Some(hint), empty].into_iter().flatten() {
                assert_ne!(t(key), key, "{key} has words in data/i18n/en.json");
            }
        }
    }
}
