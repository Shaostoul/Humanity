//! A THING'S SPEC SHEET (docs/design/spec-sheets.md, 2026-12-24). The operator, of a sheet of the mothership:
//! "Let's make this a thing in HOS. [...] The little window could even show a live preview. Pretty much for the
//! player character too and all gear, vehicles, planets, etc."
//!
//! ONE WIDGET FOR EVERY KIND OF THING, never a page a kind: a model of it you can turn, and its numbers beside it. The
//! rows are a data file a kind (`data/sheets/<kind>.ron`, `humanity_core::spec_sheet`), read again when saved, and no
//! number is typed in either: each comes from the thing's own data and the game's own sums. What code knows of a kind
//! is only [`Thing`]: which file lists its rows, and how its figures and its model are made.
//!
//! RUNG 1: a ship, opened from the Colony page (the one people live on) and from Compare ships on the Maps page. Its
//! figures come from `humanity_systems::ship_sheet` and its model from `humanity_ship::ship_model`, both from the plan
//! the world itself is generated from.
//!
//! RUNG 2: CHANGE IT. A row whose file says how (`change`) gets a slider or buttons. What is changed is a copy: the
//! thing's own file is never written. Every change asks the worker for the numbers and then the picture; the last ones
//! stay until the new ones are ready. A change that cannot be built is not kept, and the sheet says why in the
//! generator's own words. Undo, Back to the original, and Save as mine, which writes the copy into the person's own
//! folder (`humanity_ship::ship_gen::mine`), where the sheet and Compare ships find it again.
//!
//! WHERE IT IS DRAWN: over any page, like the chat's 3D window (engine/frame_ui_run.rs), and on a wall screen of its
//! own (gui/screen_surface.rs); the open sheet is `state.shell.spec_sheet`.
//!
//! COST: the figures and the model are made on a worker, when the sheet opens and after each change; changes that come
//! faster than it answers are left out but the last. The picture is drawn again only when it is turned or the model is
//! another (gui/model_view/gpu.rs), and nothing moves by itself.

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use egui::{vec2, Context, FontId, Pos2, Response, RichText, ScrollArea, Sense, Stroke, Ui, Vec2};
use humanity_core::i18n::{t, t_dyn, tf};
use humanity_core::spec_sheet::{put, value_at, words, Answer, Change, Row, Sheet};
use humanity_ship::ship_gen::mine;
use humanity_systems::ship_sheet::ShipSheets;
use serde_json::{json, Value};

use super::hint::Hint;
use super::tint_section::{self, Tint};
use crate::gui::kept_json::KeptRon;
use crate::gui::model_view::load::{self, Model};
use crate::gui::model_view::Viewer;
use crate::gui::theme::Theme;

/// What a sheet can be opened for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Thing {
    /// A ship, by its order's id: one of data/ship/orders/ or one the person made. None is the ship people live on
    /// (data/ship/drums.ron's `world_ship`).
    Ship(Option<String>),
}

/// The person's own designs, beside their config.json: a folder laid out as data/ is, so a file from it can be copied there.
pub fn designs_dir() -> PathBuf {
    crate::config::AppConfig::config_path().with_file_name("designs")
}

impl Thing {
    /// The file of its rows, under data/.
    pub fn rows_file(&self) -> &'static str {
        match self {
            Thing::Ship(_) => "sheets/ship.ron",
        }
    }

    /// Which of its facts is its own data: what a change changes, and Save as mine keeps.
    fn own(&self) -> &'static str {
        match self {
            Thing::Ship(_) => "order",
        }
    }

    /// Answer what the sheet asks until it closes. On a worker.
    fn work(self, asks: Receiver<Ask>, told: Sender<Told>) {
        match self {
            Thing::Ship(id) => {
                let ships = ShipSheets::load(&humanity_core::storage::data_dir(), Some(&designs_dir()), id.as_deref());
                let ships = || ships.as_ref().map_err(String::clone);
                let figures = |own: Option<&Value>| {
                    let ship = ships()?.sheet(own)?;
                    let (facts, refused) = (ship.facts.clone(), ships()?.refused(&ship));
                    Ok((ship, facts, refused))
                };
                answer(asks, told, figures, |ship| ships()?.model(ship));
            }
        }
    }

    /// Keep `own` as the person's, called `name`: over the one of theirs of that name, or as a new one. Its id.
    fn save(&self, own: &Value, name: &str) -> Result<String, String> {
        match self {
            Thing::Ship(_) => mine::save(&designs_dir(), name, &serde_json::from_value(own.clone()).map_err(|e| e.to_string())?),
        }
    }

    /// The person's own of this kind, by id and name.
    fn mine(&self) -> Vec<(String, String)> {
        match self {
            Thing::Ship(_) => mine::load(&designs_dir()).into_iter().map(|(id, order)| (id, order.name_key)).collect(),
        }
    }

    /// The one of theirs with this id.
    fn named(&self, id: String) -> Thing {
        match self {
            Thing::Ship(_) => Thing::Ship(Some(id)),
        }
    }

    fn delete(&self, id: &str) -> Result<(), String> {
        match self {
            Thing::Ship(_) => mine::delete(&designs_dir(), id),
        }
    }
}

/// The thing's own data to work out, numbered; None as its file has it.
type Ask = (u32, Option<Value>);

/// What the worker tells the sheet.
enum Told {
    /// What the numbers of an ask are, and why it can't be built, in words, when it can't.
    Facts(u32, Result<(Value, Vec<String>), String>),
    /// The model of the last that could be built.
    Model(Result<Model, String>),
    /// Everything asked is answered.
    Done,
}

/// The worker's loop: the numbers of the newest ask, then, once nothing newer waits, the model of the last that could be
/// built. It ends when the sheet is gone.
fn answer<T>(asks: Receiver<Ask>, told: Sender<Told>, figures: impl Fn(Option<&Value>) -> Result<(T, Value, Vec<String>), String>, model: impl Fn(&T) -> Result<Vec<u8>, String>) {
    let mut undrawn: Option<T> = None;
    while let Ok(first) = asks.recv() {
        let mut next = Some(first);
        while let Some(ask) = next {
            let (n, own) = asks.try_iter().last().unwrap_or(ask);
            let made = figures(own.as_ref()).map(|(thing, facts, refused)| {
                // A change that can't be built is not kept. A thing whose own file asks for one is shown as far as it goes.
                if own.is_none() || refused.is_empty() {
                    undrawn = Some(thing);
                }
                (facts, refused)
            });
            let _ = told.send(Told::Facts(n, made));
            next = asks.try_recv().ok();
            if next.is_none() {
                if let Some(thing) = undrawn.take() {
                    let _ = told.send(Told::Model(model(&thing).and_then(|bytes| load::load("sheet.glb", &bytes))));
                    next = asks.try_recv().ok();
                }
            }
        }
        if told.send(Told::Done).is_err() {
            return;
        }
    }
}

/// The copy a person is changing.
struct Copy {
    /// The thing's own data as its file has it, as the last that could be built has it, and as it is asked for now. Each
    /// is the facts with only that one in them, so a row's `at` leads into it.
    original: Value,
    good: Value,
    now: Value,
    /// What it was before each change, and the row changed last: a slider's whole way is one step back.
    undo: Vec<Value>,
    last: String,
    /// What to save it as, and how the last save or delete went.
    name: String,
    said: Option<Result<String, String>>,
    mine: Vec<(String, String)>,
}

/// One open sheet.
pub struct SpecSheet {
    thing: Thing,
    /// The key of the thing's name, or the name the person gave it.
    name: String,
    facts: Option<Arc<Value>>,
    /// Why there are no figures.
    failed: Option<String>,
    /// Why what was asked for last can't be built: a change, which is then not kept, or what the thing's own file says.
    refused: Vec<String>,
    picture: Viewer,
    /// The worker's ends (none in a test that has its figures already), the number of the last ask, and whether an answer
    /// is still to come.
    worker: Option<(Sender<Ask>, Receiver<Told>)>,
    asked: u32,
    busy: bool,
    /// "More numbers" is pressed; "Change it" is.
    all: bool,
    changing: bool,
    copy: Option<Copy>,
    /// Closed with a change not saved: kept, so opening it again goes on from there.
    hidden: bool,
}

// reuse: site: the rows of the sheet shown, read again when its file's modified time changes; with the "turn off all
// reuse" switch off, read every frame (gui/kept_json.rs).
static ROWS: KeptRon<Sheet> = KeptRon::new();

/// The sheet's most, in points, and the least width that puts the picture beside the rows rather than over them.
const MOST: Vec2 = vec2(1240.0, 820.0);
const SIDE_BY_SIDE: f32 = 820.0;
/// The picture's share of the width beside the rows, and of the height over them.
const PICTURE_WIDE: f32 = 0.56;
const PICTURE_TALL: f32 = 0.42;
/// The longest name a saved thing takes, in letters.
const NAME_MOST: usize = 60;

/// Open the sheet of `thing`, whose name is the key `name`, in the app's one place for it. `changing`: ready to change.
pub fn open(place: &mut Option<SpecSheet>, thing: Thing, name: &str, changing: bool) {
    match place {
        Some(sheet) if sheet.thing == thing => sheet.hidden = false,
        _ => *place = Some(SpecSheet::new(thing, name)),
    }
    if let Some(sheet) = place {
        sheet.changing |= changing;
    }
}

impl SpecSheet {
    fn new(thing: Thing, name: &str) -> SpecSheet {
        let (ask, asks) = channel();
        let (tell, told) = channel();
        let worked = thing.clone();
        let started = std::thread::Builder::new().name("spec_sheet".into()).spawn(move || worked.work(asks, tell));
        let _ = ask.send((0, None));
        SpecSheet { failed: started.err().map(|e| e.to_string()), worker: Some((ask, told)), busy: true, ..SpecSheet::blank(thing, name) }
    }

    /// A sheet with nothing on it and nobody working on it.
    fn blank(thing: Thing, name: &str) -> SpecSheet {
        SpecSheet {
            thing,
            name: name.to_string(),
            facts: None,
            failed: None,
            refused: Vec::new(),
            picture: Viewer::waiting("sheet.glb"),
            worker: None,
            asked: 0,
            busy: false,
            all: false,
            changing: false,
            copy: None,
            hidden: false,
        }
    }

    /// A sheet already holding its figures and its model (the snapshot tests draw only a few frames).
    #[cfg(test)]
    pub fn with(thing: Thing, name: &str, facts: Value, model: Model) -> SpecSheet {
        let mut sheet = SpecSheet { facts: Some(Arc::new(facts)), ..SpecSheet::blank(thing, name) };
        sheet.picture.put(Ok(model));
        sheet
    }

    /// Take what the worker told since the last frame.
    fn poll(&mut self, ctx: &Context) {
        let Some((_, told)) = &self.worker else { return };
        for news in told.try_iter() {
            match news {
                Told::Facts(n, Ok((facts, refused))) => {
                    let own = json!({ self.thing.own(): facts[self.thing.own()] });
                    let kept = refused.is_empty() || self.copy.as_ref().is_none_or(|c| c.original == own);
                    if n == self.asked {
                        self.refused = refused;
                    }
                    if kept {
                        if let Some(copy) = self.copy.as_mut() {
                            copy.good = own;
                        }
                        self.facts = Some(Arc::new(facts));
                    }
                }
                Told::Facts(_, Err(why)) if self.facts.is_none() => {
                    self.picture.put(Err(tf("spec_sheet.unread", &[("why", &why)])));
                    self.failed = Some(why);
                }
                // A change whose data doesn't read back is not kept either.
                Told::Facts(n, Err(why)) if n == self.asked => self.refused = vec![why],
                Told::Facts(..) => {}
                Told::Model(made) => self.picture.put(made),
                Told::Done => self.busy = false,
            }
        }
        // What was refused goes back to the last that could be built, once the person lets go of the slider.
        if let Some(copy) = self.copy.as_mut().filter(|c| !self.busy && !self.refused.is_empty() && c.now != c.good) {
            if !ctx.input(|i| i.pointer.any_down()) {
                copy.now = copy.good.clone();
                copy.last.clear();
                if copy.undo.last() == Some(&copy.good) {
                    copy.undo.pop();
                }
            }
        }
        if self.busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
    }

    /// Ask for the copy as it is now.
    fn ask(&mut self) {
        let (Some((ask, _)), Some(copy)) = (&self.worker, &self.copy) else { return };
        self.asked += 1;
        self.busy = ask.send((self.asked, Some(copy.now[self.thing.own()].clone()))).is_ok();
    }

    /// Set what `at` leads to, a step `Undo` takes back.
    fn change(&mut self, at: &str, to: Value, slid: bool) {
        let Some(copy) = self.copy.as_mut() else { return };
        let before = copy.now.clone();
        if !put(&mut copy.now, at, to) || copy.now == before {
            return;
        }
        if !slid || copy.last != at {
            copy.undo.push(before);
        }
        copy.last = if slid { at.to_string() } else { String::new() };
        copy.said = None;
        self.ask();
    }

    /// Have the copy as `was` had it.
    fn put_back(&mut self, was: Value) {
        if let Some(copy) = self.copy.as_mut() {
            copy.now = was;
            copy.last.clear();
        }
        self.ask();
    }

    /// Whether there is a change nobody saved.
    fn unsaved(&self) -> bool {
        self.copy.as_ref().is_some_and(|c| c.now != c.original)
    }

    /// The model and the line under it, `size` points in all.
    fn picture(&mut self, ui: &mut Ui, theme: &Theme, size: Vec2) {
        ui.vertical(|ui| {
            ui.set_width(size.x);
            let line = ui.painter().layout(t("spec_sheet.turn_hint").to_string(), FontId::proportional(theme.font_size_small), theme.text_muted(), size.x);
            let tall = (size.y - line.size().y - ui.spacing().item_spacing.y).max(1.0);
            self.picture.picture(ui, theme, vec2(size.x, tall), t("spec_sheet.making"));
            ui.add(egui::Label::new(line));
        });
    }

    /// The thing in a line or two, what is done with a changed one, its rows by group, and the button for the rest of them.
    fn rows(&mut self, ui: &mut Ui, theme: &Theme) {
        let Some(sheet) = ROWS.get(self.thing.rows_file()) else {
            super::alert(ui, theme, super::AlertKind::Error, &tf("spec_sheet.unread", &[("why", &self.thing.rows_file())]));
            return;
        };
        ui.label(RichText::new(t_dyn(&sheet.about)).size(theme.font_size_body).color(theme.text_secondary()));
        ui.add_space(theme.spacing_sm);
        if let Some(why) = &self.failed {
            super::alert(ui, theme, super::AlertKind::Error, &tf("spec_sheet.unread", &[("why", why)]));
            return;
        }
        let Some(facts) = self.facts.clone() else {
            ui.label(RichText::new(t("spec_sheet.making")).size(theme.font_size_body).color(theme.text_muted()));
            return;
        };
        if sheet.rows().any(|r| r.change != Change::No) {
            self.change_panel(ui, theme, &facts);
        }
        for why in &self.refused {
            super::alert(ui, theme, super::AlertKind::Warning, &tf("spec_sheet.refused", &[("why", why)]));
            ui.add_space(theme.spacing_sm);
        }
        let mut changed = None;
        for group in &sheet.groups {
            let now = self.copy.as_ref().filter(|_| self.changing).map(|c| &c.now);
            // A row to change is there while changing, whether or not it is one of the short list.
            let can = |r: &Row| now.is_some_and(|now| r.change.at().is_some_and(|at| value_at(now, at).is_some()));
            let said: Vec<(&Row, String)> = group.rows.iter().filter(|r| self.all || !r.more || can(r)).filter_map(|r| Some((r, words(r.unit, &r.answer(&facts))?))).collect();
            if said.is_empty() {
                continue;
            }
            tint_section::frame(ui, theme, Tint::Blue, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new(t_dyn(&group.title)).size(theme.font_size_heading).strong().color(theme.text_primary()));
                for (n, (r, value)) in said.iter().enumerate() {
                    let said = row(ui, theme, r, value, n > 0);
                    if let Some(now) = now {
                        changed = control(ui, theme, r, &facts, now, said.id).or(changed.take());
                    }
                }
            });
            ui.add_space(theme.spacing_sm);
        }
        if let Some((at, to, slid)) = changed {
            self.change(&at, to, slid);
        }
        if sheet.rows().any(|r| r.more) {
            let press = if self.all {
                super::Button::secondary(t("spec_sheet.fewer")).hint("spec_sheet.fewer_hint").show(ui, theme)
            } else {
                super::Button::secondary(t("spec_sheet.more")).hint("spec_sheet.more_hint").show(ui, theme)
            };
            self.all ^= press;
        }
        // A row that asks for something nobody knows is a mistake in the file: said here, where whoever edits it looks.
        let unknown: Vec<&str> = sheet.rows().filter(|r| r.answer(&facts) == Answer::Unknown).map(|r| r.from.as_str()).collect();
        if !unknown.is_empty() {
            super::alert(ui, theme, super::AlertKind::Warning, &tf("spec_sheet.unknown", &[("rows", &unknown.join(t("common.long_list_separator")))]));
        }
    }

    /// Change it, and while changing: Undo, Back to the original, saving it, and the person's own.
    fn change_panel(&mut self, ui: &mut Ui, theme: &Theme, facts: &Value) {
        let mut undo = false;
        let mut back = false;
        ui.horizontal_wrapped(|ui| {
            if super::Button::secondary(t("spec_sheet.change")).active(self.changing).hint("spec_sheet.change_hint").show(ui, theme) {
                self.changing = !self.changing;
            }
            if self.changing {
                undo = super::Button::secondary(t("spec_sheet.undo")).disabled(self.copy.as_ref().is_none_or(|c| c.undo.is_empty())).hint("spec_sheet.undo_hint").show(ui, theme);
                back = super::Button::secondary(t("spec_sheet.back")).disabled(!self.unsaved()).hint("spec_sheet.back_hint").show(ui, theme);
            }
        });
        if !self.changing {
            ui.add_space(theme.spacing_sm);
            return;
        }
        if self.copy.is_none() {
            let own = json!({ self.thing.own(): facts[self.thing.own()] });
            let mine = self.thing.mine();
            // One of theirs is saved again under its own name.
            let name = mine.iter().find(|(id, _)| self.thing.named(id.clone()) == self.thing).map(|(_, name)| name.clone()).unwrap_or_default();
            self.copy = Some(Copy { original: own.clone(), good: own.clone(), now: own, undo: Vec::new(), last: String::new(), name, said: None, mine });
        }
        if undo {
            if let Some(was) = self.copy.as_mut().and_then(|c| c.undo.pop()) {
                self.put_back(was);
            }
        } else if back {
            if let Some(copy) = self.copy.as_mut() {
                copy.undo.push(copy.now.clone());
                let original = copy.original.clone();
                self.put_back(original);
            }
        }
        let Some(copy) = self.copy.as_mut() else { return };
        let mut save = false;
        ui.horizontal_wrapped(|ui| {
            let wide = (ui.available_width() - 160.0).clamp(120.0, 320.0);
            ui.add(egui::TextEdit::singleline(&mut copy.name).char_limit(NAME_MOST).hint_text(t("spec_sheet.name")).desired_width(wide)).hint("spec_sheet.name_hint");
            save = super::Button::primary(t("spec_sheet.save")).disabled(copy.name.trim().is_empty() || self.busy).hint("spec_sheet.save_hint").show(ui, theme);
        });
        if save {
            let name = copy.name.trim().to_string();
            match self.thing.save(&copy.good[self.thing.own()], &name) {
                Ok(id) => {
                    // What is on the sheet now is that one, saved.
                    copy.original = copy.good.clone();
                    copy.said = Some(Ok(tf("spec_sheet.saved", &[("name", &name)])));
                    self.thing = self.thing.named(id);
                    self.name = name;
                    copy.mine = self.thing.mine();
                }
                Err(why) => copy.said = Some(Err(tf("spec_sheet.not_saved", &[("why", &why)]))),
            }
        }
        match &copy.said {
            Some(Ok(words)) => super::alert(ui, theme, super::AlertKind::Success, words),
            Some(Err(words)) => super::alert(ui, theme, super::AlertKind::Error, words),
            None => {}
        }
        let mut chosen = None;
        if !copy.mine.is_empty() {
            ui.label(RichText::new(t("spec_sheet.mine")).size(theme.font_size_small).color(theme.text_muted()));
            let mut gone = None;
            ui.horizontal_wrapped(|ui| {
                for (id, name) in &copy.mine {
                    let shown = self.thing.named(id.clone()) == self.thing;
                    if super::Button::secondary(name).active(shown).hint("spec_sheet.mine_hint").show(ui, theme) && !shown {
                        chosen = Some((id.clone(), name.clone()));
                    }
                    let hint = tf("spec_sheet.delete_hint", &[("name", name)]);
                    if super::hold_to_confirm(ui, theme, ui.scope_id().with(("spec_sheet_delete", id)), "\u{00D7}", 1.0, &hint) { // hint-exempt: its tooltip argument is its hint
                        gone = Some(id.clone());
                    }
                }
            });
            if let Some(id) = gone {
                copy.said = self.thing.delete(&id).err().map(|why| Err(tf("spec_sheet.not_saved", &[("why", &why)])));
                copy.mine = self.thing.mine();
            }
        }
        ui.add_space(theme.spacing_sm);
        if let Some((id, name)) = chosen {
            *self = SpecSheet { changing: true, all: self.all, ..SpecSheet::new(self.thing.named(id), &name) };
        }
    }
}

/// One line: what the number is on the left, the number on the right, and what it means when pointed at.
fn row(ui: &mut Ui, theme: &Theme, row: &Row, value: &str, line_above: bool) -> Response {
    let width = ui.available_width();
    let (font, gap, label) = (FontId::proportional(theme.font_size_body), theme.spacing_md, t_dyn(&row.label));
    let value_g = ui.painter().layout(value.to_string(), font.clone(), theme.text_primary(), width * 0.6);
    let label_g = ui.painter().layout(label.to_string(), font, theme.text_secondary(), (width - value_g.size().x - gap).max(1.0));
    let pad = theme.spacing_xs;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, value_g.size().y.max(label_g.size().y) + 2.0 * pad), Sense::hover());
    if line_above {
        ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0, theme.border()));
    }
    ui.painter().galley(rect.min + vec2(0.0, pad), label_g, theme.text_secondary());
    ui.painter().galley(Pos2::new(rect.right() - value_g.size().x, rect.top() + pad), value_g, theme.text_primary());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, format!("{label}: {value}")));
    resp.hint_dyn(&row.hint)
}

/// A row's slider or buttons under its line: what to set where, and whether it was slid. Nothing for a row nobody changes,
/// or for a part this thing doesn't have. `line`: the row's own, which names the slider to a screen reader.
fn control(ui: &mut Ui, theme: &Theme, row: &Row, facts: &Value, now: &Value, line: egui::Id) -> Option<(String, Value, bool)> {
    let at = row.change.at()?;
    let held = value_at(now, at)?;
    if let Change::Slide { least, most, step, each, .. } = &row.change {
        let mut n = held.as_f64()? / each;
        let slid = ui
            .scope(|ui| {
                ui.spacing_mut().slider_width = ui.available_width();
                crate::gui::widgets::slider(ui, theme, egui::Slider::new(&mut n, *least..=*most).step_by(*step).show_value(false)).hint_dyn(&row.hint).labelled_by(line)
            })
            .inner;
        // A count stays a whole number; anything else is kept to the sixth decimal, so 0.3 is saved as 0.3.
        let to = if held.is_f64() { json!((n * each * 1e6).round() / 1e6) } else { json!((n * each).round() as i64) };
        return slid.changed().then(|| (at.to_string(), to, true));
    }
    let mut chosen = None;
    ui.horizontal_wrapped(|ui| {
        for choice in row.change.choices(facts) {
            let is_now = choice.is_now(held);
            if super::Button::secondary(t_dyn(&choice.label)).active(is_now).hint_dyn(&choice.hint).show(ui, theme) && !is_now {
                chosen = Some((at.to_string(), choice.is, false));
            }
        }
    });
    chosen
}

/// The id of the sheet's window.
pub const WINDOW_ID: &str = "spec_sheet";

/// Draw the open sheet, if one is, and close it when the person asks (its X, a click beside it, Back or Escape).
pub fn draw_window(ctx: &Context, theme: &Theme, open_sheet: &mut Option<SpecSheet>) {
    let Some(sheet) = open_sheet.as_mut().filter(|s| !s.hidden) else { return };
    sheet.poll(ctx);
    let mut open = true;
    let title = tf("spec_sheet.title", &[("thing", &t_dyn(&sheet.name))]);
    let size = super::dialog::body_room(ctx, theme).min(MOST);
    // On a phone the window's whole body scrolls by itself (widgets/window_fit.rs).
    let scrolls = super::window_fit::small(ctx);
    super::dialog(ctx, theme, WINDOW_ID, &title, &mut open, |ui| {
        if scrolls {
            sheet.picture(ui, theme, vec2(ui.available_width(), size.y * PICTURE_TALL));
            sheet.rows(ui, theme);
            return;
        }
        ui.set_width(size.x);
        if size.x >= SIDE_BY_SIDE {
            ui.horizontal_top(|ui| {
                sheet.picture(ui, theme, vec2(size.x * PICTURE_WIDE, size.y));
                ui.add_space(theme.spacing_sm);
                // A column of its own: a scroll area lays its body out the way what holds it does, here side by side.
                ui.vertical(|ui| ScrollArea::vertical().id_salt("spec_sheet_rows").auto_shrink([false, false]).max_height(size.y).show(ui, |ui| sheet.rows(ui, theme)));
            });
        } else {
            sheet.picture(ui, theme, vec2(size.x, size.y * PICTURE_TALL));
            ScrollArea::vertical().id_salt("spec_sheet_rows").auto_shrink([false, false]).max_height(size.y * (1.0 - PICTURE_TALL) - theme.spacing_md).show(ui, |ui| sheet.rows(ui, theme));
        }
    });
    if !open {
        sheet.hidden = sheet.unsaved();
        if !sheet.hidden {
            *open_sheet = None;
        }
    }
}

#[cfg(test)]
#[path = "spec_sheet_tests.rs"]
mod tests;
