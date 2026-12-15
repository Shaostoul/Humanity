//! An item's edit form (Media round 5, lane 1D; docs/design/media-round-5-plan.md 3.9, with the
//! operator's answers in its section 10 and the orchestrator's decision 1 in section 9), for the
//! item's uploader and for admins. Since 2026-10-19 it is drawn IN PLACE of the item's details, in
//! the right pane (operator: "When clicking edit, instead of popping up another window, just
//! change the details panel on the right to accept edits. Once done clicking save undoes the GUI
//! changes for edit mode. ... when we switch to edit mode, add the RGB boxed areas so edit mode
//! stands out."): "Editing <title>" at the top, the three parts in the chat sidebar's colours
//! (widgets/tint_section.rs) scrolling under it, Save and Cancel always in view at the foot, and
//! the pane's border in the nav bar's moving colours (panes.rs `edit_border`). No window opens for
//! it; the file picker for Add a file and the questions (Remove a file, unsaved changes) are the
//! only things drawn over the page. Edit on the item's details, or on a tile in the Gallery, opens
//! it:
//!
//! - the title, the description, the category (its description under it), the content labels;
//! - who can see it, under the same rules and words as Add to Files (a file already public where
//!   it was shared stays public; a members-only Files page makes everything members only);
//! - the licence, with the server's own line for it, and "Offer this for the game", shown only
//!   with a licence that allows it (CC0 and CC BY 4.0: the server's `game`). The editor states
//!   the facts plainly before Save: a Creative Commons licence cannot be taken back for copies
//!   already taken (`cc_warning`), and on a members-only item any Creative Commons licence lets
//!   every member who receives it republish it publicly (`cc_members_warning`). An admin editing
//!   someone else's item sees the licence and the tick but cannot change them: "Only Ann can
//!   change these." (a licence is the rights holder's grant);
//! - the hosting paragraph ("Your uploads stay yours."), as the server words it;
//! - the files: Remove on each added file and the cover (the uploader and admins), and, for the
//!   uploader, Add a file and Cover picture. A picked file is the same upload as Add to Files's,
//!   a row under "Uploads in progress", added to this item when it is up instead of published
//!   (uploading.rs `start_attach`).
//!
//! Save sends the edit (`POST /api/files/edit`, every field, signed over the BLAKE3 of the edit
//! exactly as sent: api_items.rs `edit_request`) and, apart from it, the visibility when that
//! changed (`POST /api/files/visibility`). The pane is the item's details again when both are
//! answered; a refusal is shown in the form in the relay's own words. Cancel with nothing changed
//! goes straight back; with changes it asks first (item_view.rs `Discard`), as pressing another
//! item, closing the item's window or leaving the page does. Every word about a licence comes from
//! the server's answer (data/files/licences.json on the relay), never from a copy in this app.

use std::collections::BTreeSet;

use egui::RichText;
use humanity_core::i18n::{t, tf};

use super::api::{self, Item, ItemFile, Licences};
use super::api_items::{edit_request, visibility_request, AttachTo, EditFields, FileRole};
use super::item_view::{self, ItemPage};
use super::{signer_or_say, spawn, Job};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::file_browser::FilePickerState;
use crate::gui::widgets::tint_section::{self, Tint};
use crate::gui::GuiState;

/// A licence and the game tick, as a form shows them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LicenceChoice {
    pub licence: String,
    pub project_use: bool,
}

/// The edit form's working copy of an item.
#[derive(Debug, Clone)]
pub struct EditForm {
    /// The item as it was when Edit opened: what Save compares with (the visibility is sent only
    /// when it changed), and whose files the window lists (they follow the item as files are added
    /// or taken off: item_view.rs `take_item`).
    pub was: Item,
    pub title: String,
    pub description: String,
    pub category: i64,
    pub labels: BTreeSet<String>,
    pub choice: LicenceChoice,
    pub members_only: bool,
    /// Why the last Save did not go, in the relay's own words.
    pub problem: String,
    /// The file picker for Add a file or Cover picture, while open.
    pub picker: Option<(FileRole, FilePickerState)>,
    /// The file being renamed (its number) and the name typed so far, without its ending.
    pub renaming: Option<(i64, String)>,
    /// The licence choice as the form first showed it (the server's default put in for an item
    /// with none, the game tick taken off where the licence does not allow it): what Cancel
    /// compares with, so a form nobody touched never asks about changes.
    pub shown_choice: Option<LicenceChoice>,
}

impl EditForm {
    /// The form for `item`, as it is now.
    pub fn of(item: &Item) -> Self {
        EditForm {
            was: item.clone(),
            title: item.title.clone(),
            description: item.description.clone(),
            category: if item.category_id > 0 { item.category_id } else { api::GENERAL_CATEGORY },
            labels: item.labels.iter().cloned().collect(),
            choice: LicenceChoice { licence: item.licence.clone(), project_use: item.project_use },
            members_only: item.members_only(),
            problem: String::new(),
            picker: None,
            renaming: None,
            shown_choice: None,
        }
    }

    /// Whether the person changed anything in the form that Save would send (or a file's new name
    /// typed and not yet saved): what Cancel, another item, closing the window and leaving the
    /// page ask about first.
    pub fn changed(&self) -> bool {
        let was = EditForm::of(&self.was);
        let choice = self.shown_choice.as_ref().unwrap_or(&was.choice);
        let renamed = self.renaming.as_ref().is_some_and(|(file, typed)| {
            let f = item_view::files_of(&self.was).into_iter().chain(self.was.cover.clone()).find(|f| f.file == *file);
            f.is_some_and(|f| stem_of(&super::open::shown_file_name(&self.was, &f), &stored_ending(&f.filename)) != *typed)
        });
        self.title != was.title
            || self.description != was.description
            || self.category != was.category
            || self.labels != was.labels
            || self.choice != *choice
            || self.members_only != was.members_only
            || renamed
    }

    /// What the edit sends: every field the form shows. Someone who is not the uploader (an admin)
    /// sends the licence and the tick as they were: only the uploader changes either.
    pub fn fields(&self, own: bool) -> EditFields {
        let choice = if own { self.choice.clone() } else { LicenceChoice { licence: self.was.licence.clone(), project_use: self.was.project_use } };
        EditFields {
            title: self.title.clone(),
            description: self.description.clone(),
            category_id: self.category,
            labels: self.labels.iter().cloned().collect(),
            licence: choice.licence,
            project_use: choice.project_use,
        }
    }
}

/// Turn `item`'s details pane into its edit form (the item shown first when another, or none, is;
/// from the Gallery, the panes are shown).
pub(crate) fn open_edit(state: &mut GuiState, item: &Item) {
    if state.tools.files.item.as_ref().map(|p| p.id) != Some(item.id) {
        item_view::open(state, item);
    }
    super::panes::set_gallery(state, false);
    if let Some(page) = state.tools.files.item.as_mut().filter(|p| p.id == item.id) {
        if page.edit.is_none() {
            page.edit = Some(EditForm::of(item));
        }
    }
}

/// The licence picker shared by Add to Files and Edit: the licences this server offers, the
/// server's line for the one chosen and a link to its deed, "Offer this for the game" only with a
/// licence that allows it (and turned off with one that does not), and the plain facts before a
/// Creative Commons licence is saved: it cannot be taken back for copies already taken, and on a
/// `members` item every member who receives it may republish it publicly. `was` is the licence the
/// item has now (the fact is stated when leaving a Creative Commons licence too). With
/// `owner_only` (an admin on someone else's item) the choice is shown and cannot be changed, with
/// "Only {name} can change these."
pub(crate) fn draw_licence_choice(ui: &mut egui::Ui, theme: &Theme, licences: &Licences, choice: &mut LicenceChoice, members: bool, was: Option<&str>, owner_only: Option<&str>) {
    if choice.licence.trim().is_empty() {
        choice.licence = licences.default.clone();
    }
    let name_of = |id: &str| licences.get(id).map(|l| l.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| id.to_string());
    widgets::form_row(ui, theme, "Licence", |ui| match owner_only {
        Some(_) => {
            ui.label(RichText::new(name_of(&choice.licence)).size(theme.font_size_body).color(theme.text_primary()));
        }
        None => {
            egui::ComboBox::from_id_salt("media_licence_choice").selected_text(name_of(&choice.licence)).show_ui(ui, |ui| {
                for l in &licences.offered {
                    let hover = if l.official_name.is_empty() { l.line.clone() } else { format!("{}. {}", l.official_name, l.line) };
                    if ui.selectable_label(l.id == choice.licence, &l.name).on_hover_text(hover).clicked() {
                        choice.licence = l.id.clone();
                    }
                }
            });
        }
    });
    let chosen = licences.get(&choice.licence);
    if let Some(l) = chosen {
        if !l.line.trim().is_empty() {
            widgets::body_hint(ui, theme, &l.line);
        }
        if l.url.starts_with("https://") {
            ui.hyperlink_to(RichText::new(format!("Read {} in full", l.name)).size(theme.font_size_small), &l.url);
        }
    }
    // The game tick: only with a licence the server marks `game`; any other turns it off.
    let game = chosen.is_some_and(|l| l.game);
    if !game {
        choice.project_use = false;
    }
    if game && !licences.game_label.trim().is_empty() {
        ui.add_enabled_ui(owner_only.is_none(), |ui| {
            let tick = ui.checkbox(&mut choice.project_use, licences.game_label.as_str());
            if !licences.game_line.trim().is_empty() {
                tick.on_hover_text(&licences.game_line);
            }
        });
    }
    if let Some(name) = owner_only {
        widgets::body_hint(ui, theme, &format!("Only {name} can change these."));
        return;
    }
    // The facts, stated plainly before Save (the operator's answer of 2026-10-12).
    let cc = chosen.is_some_and(|l| l.cc);
    let leaving_cc = was.is_some_and(|w| w != choice.licence && licences.get(w).is_some_and(|l| l.cc));
    if (cc || leaving_cc) && !licences.cc_warning.trim().is_empty() {
        ui.label(RichText::new(&licences.cc_warning).size(theme.font_size_small).color(theme.warning()));
    }
    if cc && members && !licences.cc_members_warning.trim().is_empty() {
        ui.label(RichText::new(&licences.cc_members_warning).size(theme.font_size_small).color(theme.warning()));
    }
}

/// The hosting paragraph ("Your uploads stay yours." and what putting a file on this server lets
/// its people do), beside Add to Files and on the edit screen, in the server's own words; nothing
/// when the server sent none.
pub(crate) fn draw_hosting(ui: &mut egui::Ui, theme: &Theme, licences: &Licences) {
    if licences.hosting_heading.trim().is_empty() && licences.hosting_text.trim().is_empty() {
        return;
    }
    ui.add_space(theme.spacing_xs);
    if !licences.hosting_heading.trim().is_empty() {
        ui.label(RichText::new(&licences.hosting_heading).size(theme.font_size_small).color(theme.text_primary()).strong());
    }
    if !licences.hosting_text.trim().is_empty() {
        widgets::body_hint(ui, theme, &licences.hosting_text);
    }
}

/// The picture types a cover can be (the relay: "A cover must be a picture: PNG, JPEG, GIF or WebP.").
pub const COVER_EXTS: &[&str] = &["png", "jpg", "jpeg", "gif", "webp"];

/// What the edit form's buttons asked for, done once it is drawn.
#[derive(Default)]
struct Pressed {
    save: bool,
    cancel: bool,
    remove: Option<ItemFile>,
    add: Option<FileRole>,
    /// Save name, with the file and the name typed; Use as cover, with the picture.
    rename: Option<(ItemFile, String)>,
    cover: Option<ItemFile>,
}

/// The words over the form, and what Cancel says when hovered.
pub fn editing_words(title: &str) -> String {
    format!("Editing \"{title}\"")
}
pub const CANCEL_TIP: &str = "Go back to its details without changing anything (asks first when something was changed).";

/// The item's edit form, in place of its details in the right pane (the item's window, from a
/// card in chat, has the same pane), and its file picker while open.
pub(crate) fn draw_in_place(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, page: &mut ItemPage) {
    let Some(mut form) = page.edit.take() else { return };
    let ctx = ui.ctx().clone();
    let item = form.was.clone();
    let own = item_view::own(state, &item);
    let members_server = super::members_only_server(state);
    let categories = state.tools.files.list.categories.clone();
    let labels = state.tools.files.list.labels.clone();
    let licences = state.tools.files.list.licences.clone();
    let saving = item_view::saving(state, item.id);
    let uploads: Vec<(String, String)> = state
        .tools.files
        .uploads
        .iter()
        .filter(|e| e.record.attach.as_ref().is_some_and(|a| a.id == item.id))
        .map(|e| (super::uploading::row_heading(state, &e.record), e.run.words()))
        .collect();
    // Files dropped on the window while this is open are added to the item, as Add a file adds
    // them (gui/drop_files.rs); only its uploader adds files.
    if own {
        crate::gui::drop_files::register(&ctx, crate::gui::drop_files::Level::Window, drop_words(&item), |state: &mut GuiState, paths| add_dropped(state, &paths));
    } else {
        crate::gui::drop_files::refuse(&ctx, crate::gui::drop_files::Level::Window, format!("Files cannot be dropped here: only {} can add files to this item.", item.by_name()));
    }
    let mut pressed = Pressed::default();
    ui.label(RichText::new(editing_words(&item.display_title())).size(theme.font_size_heading).color(theme.text_primary()).strong());
    ui.add_space(theme.spacing_xs);
    // Save and Cancel stay in view at the foot (laid out first, from the bottom up); the parts
    // scroll in what is left above them.
    ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
        super::panes::foot_row(ui, egui::Id::unique(("media_edit_foot", item.id)), false, |ui| {
            ui.add_enabled_ui(!saving, |ui| {
                pressed.save = widgets::Button::primary(SAVE).show(ui, theme);
            });
            if saving {
                ui.label(RichText::new("Saving...").size(theme.font_size_small).color(theme.text_muted()));
            }
            pressed.cancel = widgets::Button::secondary("Cancel").tooltip(CANCEL_TIP).show(ui, theme);
        });
        if !form.problem.is_empty() {
            ui.add(egui::Label::new(RichText::new(&form.problem).size(theme.font_size_small).color(theme.danger())).wrap());
        }
        ui.add_space(theme.spacing_sm);
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            egui::ScrollArea::vertical().id_salt(("media_edit", item.id)).auto_shrink([false, false]).show(ui, |ui| {
                // Three parts in the chat sidebar's colours, darker (widgets/tint_section.rs, 2026-10-17):
                // what it is, who can see it, its files.
                tint_section::show(ui, theme, Tint::Red, ABOUT_IT, |ui| {
                    widgets::form_row(ui, theme, "Title", |ui| {
                        widgets::emoji::text_box::show(egui::TextEdit::singleline(&mut form.title).desired_width(320.0).char_limit(120).layouter(&mut widgets::emoji::text_box::one_line), ui);
                    });
                    widgets::form_row(ui, theme, "Category", |ui| {
                        let shown = categories.iter().find(|c| c.id == form.category).map(|c| c.name.clone()).unwrap_or_else(|| item.category_name.clone());
                        egui::ComboBox::from_id_salt("media_edit_category").selected_text(shown).show_ui(ui, |ui| {
                            for c in &categories {
                                if ui.selectable_label(c.id == form.category, &c.name).on_hover_text(&c.description).clicked() {
                                    form.category = c.id;
                                }
                            }
                        });
                    });
                    if let Some(about) = categories.iter().find(|c| c.id == form.category).map(|c| c.description.clone()).filter(|d| !d.trim().is_empty()) {
                        widgets::body_hint(ui, theme, &about);
                    }
                    ui.label(RichText::new("Description").size(theme.font_size_small).color(theme.text_secondary()));
                    widgets::emoji::text_box::show(egui::TextEdit::multiline(&mut form.description).desired_rows(4).desired_width(ui.available_width()).char_limit(2000).layouter(&mut widgets::emoji::text_box::lines), ui);
                    if !labels.is_empty() {
                        ui.label(RichText::new("Content labels: a labelled item stays hidden until someone clicks it.").size(theme.font_size_small).color(theme.text_secondary()));
                        ui.horizontal_wrapped(|ui| {
                            for l in &labels {
                                let mut on = form.labels.contains(&l.id);
                                if ui.checkbox(&mut on, &l.label).on_hover_text(&l.desc).changed() {
                                    if on {
                                        form.labels.insert(l.id.clone());
                                    } else {
                                        form.labels.remove(&l.id);
                                    }
                                }
                            }
                        });
                    }
                });

                // Who can see it: the same rules and words as Add to Files.
                ui.add_space(theme.spacing_sm);
                tint_section::show(ui, theme, Tint::Green, WHO_CAN_SEE_IT, |ui| {
                    if item.keeps_file {
                        ui.label(RichText::new(super::add::ALREADY_PUBLIC_LINE).size(theme.font_size_small).color(theme.text_secondary()));
                    } else if members_server {
                        ui.label(RichText::new(super::add::MEMBERS_SERVER_LINE).size(theme.font_size_small).color(theme.text_secondary()));
                    } else {
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut form.members_only, false, "Public");
                            ui.radio_value(&mut form.members_only, true, "Members only");
                        });
                    }

                    ui.add_space(theme.spacing_xs);
                    let members = members_server || form.members_only;
                    let owner_only = (!own).then(|| item.by_name().to_string());
                    draw_licence_choice(ui, theme, &licences, &mut form.choice, members, Some(item.licence.as_str()), owner_only.as_deref());
                    if form.shown_choice.is_none() {
                        form.shown_choice = Some(form.choice.clone());
                    }
                    draw_hosting(ui, theme, &licences);
                });

                ui.add_space(theme.spacing_sm);
                tint_section::show(ui, theme, Tint::Blue, FILES, |ui| draw_files(ui, theme, &item, own, &uploads, &mut form.renaming, &mut pressed));
            });
        });
    });

    if let Some(f) = pressed.remove {
        page.confirm_file = Some(f);
    }
    if let Some((f, name)) = pressed.rename {
        match item_view::rename_file(state, &item, &f, &name) {
            Ok(()) => {
                form.renaming = None;
                form.problem.clear();
            }
            Err(words) => form.problem = words,
        }
    }
    if let Some(f) = pressed.cover {
        match item_view::cover_from_file(state, &item, &f) {
            Ok(()) => form.problem.clear(),
            Err(words) => form.problem = words,
        }
    }
    if let Some(role) = pressed.add {
        let exts: &[&str] = if role == FileRole::Cover { COVER_EXTS } else { crate::gui::pages::chat::ATTACH_EXTS };
        let limit = state.tools.files.mine.as_ref().map(|m| m.file_limit_bytes.max(0) as u64).unwrap_or(0);
        let picker = FilePickerState::new(exts, limit).with_pick_verb("Add");
        // Several files at once (2026-10-16); a cover is one picture.
        let picker = if role == FileRole::Cover { picker } else { picker.multiple() };
        form.picker = Some((role, picker));
        super::refresh_mine(state);
    }
    draw_picker(&ctx, theme, state, &mut form);
    if pressed.save && !saving {
        save(state, &mut form, own);
    }
    if pressed.cancel {
        if form.changed() {
            // Asked first (item_view.rs draws the question); the form stays until it is answered.
            page.confirm_discard = Some(item_view::Discard::Cancel);
        } else {
            page.status.clear();
            return;
        }
    }
    page.edit = Some(form);
}

/// Save's label.
pub const SAVE: &str = "Save";

/// The three parts of the edit form and of Add to Files (widgets/tint_section.rs), the website's
/// too (web/pages/files-item.js).
pub const ABOUT_IT: &str = "About it";
pub const WHO_CAN_SEE_IT: &str = "Who can see it";
pub const FILES: &str = "Files";

/// The files part of the edit form: every file and the cover with Remove, the item's main file
/// (file 0) included while it has another (BUG-250, operator 2026-11-04: "We need to be able to
/// remove all files and add new ones": the next file then becomes the main one), and the only file
/// saying plainly why it stays; the uploads on their way to it; and, for the uploader, Add a file
/// and Cover picture.
fn draw_files(ui: &mut egui::Ui, theme: &Theme, item: &Item, own: bool, uploads: &[(String, String)], renaming: &mut Option<(i64, String)>, pressed: &mut Pressed) {
    let small = widgets::ButtonSize::Small;
    let files = item_view::files_of(item);
    // The cover is not one of its files: an item with one file keeps it.
    let only = files.len() <= 1;
    // Each file's type first, always (widgets/file_badge.rs, 2026-10-17).
    let badge = |ui: &mut egui::Ui, name: &str| widgets::file_badge::show(ui, theme, &crate::net::file_risk::file_type(name, None));
    for f in files.iter().chain(item.cover.iter()) {
        let name = super::open::shown_file_name(item, f);
        let cover = item.cover.as_ref() == Some(f);
        // Renaming this one: the name without its ending in a box, the ending after it, fixed
        // (operator, 2026-10-17: "Can we allow renaming of files in the edit window?").
        if let Some((_, typed)) = renaming.as_mut().filter(|(file, _)| *file == f.file) {
            let ending = stored_ending(&f.filename);
            let mut save = false;
            let mut cancel = false;
            ui.horizontal_wrapped(|ui| {
                badge(ui, &name);
                let resp = ui.add(egui::TextEdit::singleline(typed).desired_width(240.0).char_limit(120));
                if !ending.is_empty() {
                    ui.label(RichText::new(format!(".{ending}")).size(theme.font_size_small).color(theme.text_secondary()));
                }
                save = widgets::Button::primary(SAVE_NAME).size(small).show(ui, theme) || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                cancel = widgets::Button::secondary("Cancel").size(small).show(ui, theme);
            });
            if save {
                let full = if ending.is_empty() { typed.trim().to_string() } else { format!("{}.{ending}", typed.trim()) };
                pressed.rename = Some((f.clone(), full));
            }
            if cancel {
                *renaming = None;
            }
            continue;
        }
        let main = f.file == 0;
        ui.horizontal_wrapped(|ui| {
            badge(ui, &name);
            let size = api::size_words(f.size_bytes);
            let line = if main {
                tf("files.edit.main_file_line", &[("name", &name), ("size", &size)])
            } else if cover {
                format!("{name}, cover picture, {size}")
            } else {
                format!("{name}, {size}")
            };
            ui.label(RichText::new(line).size(theme.font_size_small).color(theme.text_primary()));
            if widgets::Button::secondary(RENAME).size(small).tooltip(RENAME_TIP).show(ui, theme) {
                *renaming = Some((f.file, stem_of(&name, &stored_ending(&f.filename))));
            }
            // A picture already on the item can be its cover (operator: "I uploaded a png with the
            // blend and STL files but, I can't seem to assign it as the preview photo").
            if own && !cover && !main && f.kind == "picture" && widgets::Button::secondary(USE_AS_COVER).size(small).tooltip(USE_AS_COVER_TIP).show(ui, theme) {
                pressed.cover = Some(f.clone());
            }
            if !(main && only)
                && widgets::Button::danger("Remove")
                    .size(small)
                    .tooltip(if main { t("files.edit.remove_main_hint") } else { "Take it off this item. It is deleted from the server." })
                    .show(ui, theme)
            {
                pressed.remove = Some(f.clone());
            }
        });
        if main && only {
            // Why the only file has no Remove, said where it is (the relay refuses it in its words too).
            widgets::body_hint(ui, theme, &tf("files.edit.only_file", &[("name", &name)]));
        }
    }
    for (heading, words) in uploads {
        ui.label(RichText::new(format!("{heading}: {words}")).size(theme.font_size_small).color(theme.text_secondary()));
    }
    if own {
        ui.horizontal_wrapped(|ui| {
            if widgets::Button::secondary(ADD_FILE).tooltip("Upload another file to go with this item.").show(ui, theme) {
                pressed.add = Some(FileRole::File);
            }
            let cover = if item.cover.is_some() { "Replace the cover picture" } else { COVER_PICTURE };
            if widgets::Button::secondary(cover).tooltip("A picture shown on its card and page: PNG, JPEG, GIF or WebP.").show(ui, theme) {
                pressed.add = Some(FileRole::Cover);
            }
        });
        widgets::body_hint(ui, theme, "Each goes up under Uploads in progress on the Files page and is added here when it is up.");
    }
}

/// A file row's buttons (2026-10-17).
pub const RENAME: &str = "Rename";
pub const RENAME_TIP: &str = "Change the name people see and download it as. Its ending stays.";
pub const SAVE_NAME: &str = "Save name";
pub const USE_AS_COVER: &str = "Use as cover";
pub const USE_AS_COVER_TIP: &str = "Show this picture on the item's card and page. The cover there now becomes one of its files.";

/// A stored file's ending, as the relay keeps it on a rename (storage/files_items.rs
/// `shown_name_for`): `tar.gz` for a tarball, else its last, lower case.
pub(crate) fn stored_ending(stored: &str) -> String {
    let lower = stored.to_ascii_lowercase();
    if lower.ends_with(".tar.gz") {
        "tar.gz".to_string()
    } else {
        lower.rsplit_once('.').map(|(_, e)| e.to_string()).unwrap_or_default()
    }
}

/// `name` without its `ending`, for the rename box (the ending is shown after it, fixed).
pub(crate) fn stem_of(name: &str, ending: &str) -> String {
    if !ending.is_empty() && name.to_ascii_lowercase().ends_with(&format!(".{ending}")) {
        // to_ascii_lowercase moves no byte, so the cut is at the dot, a character boundary.
        name.get(..name.len() - ending.len() - 1).unwrap_or(name).to_string()
    } else {
        name.to_string()
    }
}

/// The two buttons that add to an item.
pub const ADD_FILE: &str = "Add a file";
pub const COVER_PICTURE: &str = "Cover picture";

/// The picker for Add a file or Cover picture: the file chosen starts its upload, added to the
/// item when it is up. Its size is checked against the person's share and their role's largest
/// Media file first, as Add to Files's is.
fn draw_picker(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, form: &mut EditForm) {
    use crate::gui::widgets::file_browser::{file_picker_modal, FilePickerResult};
    let Some((role, mut picker)) = form.picker.take() else { return };
    let title = if role == FileRole::Cover { "Cover picture: choose a picture" } else { "Add files: choose one or more" };
    match file_picker_modal(ctx, theme, &mut picker, title) {
        FilePickerResult::Open => form.picker = Some((role, picker)),
        FilePickerResult::Cancelled => {}
        FilePickerResult::Picked(paths) => picked_all(state, form, role, &paths),
    }
}

/// The words over the window while files are dragged onto an item's edit form.
pub(crate) fn drop_words(item: &Item) -> String {
    format!("Drop to add to {}", item.display_title())
}

/// Files dropped while the edit form is open: added to the item as files, as Add a file adds them.
pub(crate) fn add_dropped(state: &mut GuiState, paths: &[std::path::PathBuf]) {
    let Some(mut page) = state.tools.files.item.take() else { return };
    if let Some(mut form) = page.edit.take() {
        picked_all(state, &mut form, FileRole::File, paths);
        page.edit = Some(form);
    }
    state.tools.files.item = Some(page);
}

/// Every file chosen in the picker, checked together against the person's share first so nothing
/// starts that cannot finish, then each started as `picked` starts one.
pub(crate) fn picked_all(state: &mut GuiState, form: &mut EditForm, role: FileRole, paths: &[std::path::PathBuf]) {
    if paths.len() > 1 {
        let mut files = Vec::new();
        for path in paths {
            match super::resumable::MoreFile::of(path) {
                Ok(m) => files.push(m),
                Err(words) => {
                    form.problem = words;
                    return;
                }
            }
        }
        let named: Vec<(&str, u64)> = files.iter().map(|m| (m.name.as_str(), m.size)).collect();
        if let Some(problem) = api::room_problem_together(&named, state.tools.files.mine.as_ref()) {
            form.problem = problem;
            return;
        }
    }
    let mut problems = Vec::new();
    for path in paths {
        picked(state, form, role, path);
        if !form.problem.is_empty() {
            problems.push(std::mem::take(&mut form.problem));
        }
    }
    let started = paths.len() - problems.len();
    form.problem = problems.join(" ");
    if started > 1 {
        state.tools.files.status = format!("Uploading {started} files: they are under Uploads in progress, and each is added to the item when it is up.");
    }
}

/// `path` was chosen to add to the item as `role`: checked, then uploaded (uploading.rs
/// `start_attach`), or why not said in the window.
pub(crate) fn picked(state: &mut GuiState, form: &mut EditForm, role: FileRole, path: &std::path::Path) {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file").to_string();
    let len = match std::fs::metadata(path) {
        Ok(m) => m.len(),
        Err(e) => {
            form.problem = format!("{name} could not be read ({e}).");
            return;
        }
    };
    if let Some(problem) = api::room_problem(len, state.tools.files.mine.as_ref()) {
        form.problem = problem;
        return;
    }
    let Ok(item) = form.was.reference() else {
        form.problem = api::NO_FILE_NAME.to_string();
        return;
    };
    let to = AttachTo { id: item.id, filename: item.filename, role };
    match super::uploading::start_attach(state, path, &name, len, to) {
        Ok(()) => {
            form.problem.clear();
            state.tools.files.status = format!("Uploading {name}: it is under Uploads in progress, and is added to the item when it is up.");
        }
        Err(words) => form.problem = words,
    }
}

/// Send the edit, and the visibility when it changed: both answer the item as it is now, and the
/// window closes once both are in (item_view.rs `on_answer`).
fn save(state: &mut GuiState, form: &mut EditForm, own: bool) {
    // The recovery phrase guard (step F): nothing published may carry it.
    if crate::engine::warnings::guard_stops(state, &[&form.title, &form.description]) {
        return;
    }
    let r = match form.was.reference() {
        Ok(r) => r,
        Err(words) => {
            form.problem = words;
            return;
        }
    };
    let Some(signer) = signer_or_say(state) else {
        form.problem = super::UNLOCK_LINE.to_string();
        return;
    };
    form.problem.clear();
    let id = form.was.id;
    spawn(state, Job::Edit { id }, edit_request(&signer, &r, &form.fields(own)));
    // Who can see it goes by its own signed route, only when it changed and may change.
    let may_change = !form.was.keeps_file && !super::members_only_server(state);
    if may_change && form.members_only != form.was.members_only() {
        spawn(state, Job::Edit { id }, visibility_request(&signer, &r, form.members_only));
    }
}
