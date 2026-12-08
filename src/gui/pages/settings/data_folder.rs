//! Settings > Data > "Data folder" (BUG-163 part 2, 2026-10-12; docs/design/data-folder-updates.md
//! section 6). Child of settings.rs.
//!
//! The data folder holds the game's data files (items, plants, recipes, the ship, the home
//! designs) where a player or a mod can edit them, and since 2026-10-12 every update brings the
//! files nobody edited up to date and keeps every edited one (crates/humanity-core/src/storage/refresh.rs). This block
//! says so in the app, so nobody needs the log or a terminal to learn it (the GUI-first rule):
//! - which version's files the folder holds, or why the game leaves it alone (a source tree, a
//!   rig's linked folder);
//! - what the last update brought up to date, and which files it could not write;
//! - each file it KEPT because it was edited, with "Use the game's copy" (moves the player's file
//!   aside as `<name>.yours-<version>`, never deletes it) and "Show the file";
//! - each file this run did not use because this version cannot read it, and why (BUG-163 part
//!   1's `[built-in data copy]` line), so a player whose edit did nothing can see why.

use egui::RichText;

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::HintDisplay;
use humanity_core::storage::refresh::{self, View};

/// What a press in the block asked for (acted on after drawing).
#[derive(Debug, Clone, PartialEq)]
enum Asked {
    UseGamesCopy(String),
    Show(String),
}

#[cfg(test)]
thread_local! {
    /// ONE TEST THREAD draws the files "not used this run" from a fixed list (2026-11-29, BUG-432): the
    /// real list is the whole process's (embedded_data.rs `builtin_copies_this_run`), and the data
    /// loaders' own tests fill it with their temp folders' paths, so the phone sweep's counts of
    /// Settings > Data moved with whichever tests ran beside it (gui/phone_path_tests.rs). A fixed list,
    /// not none, so the sweep still measures how those lines lay out on a phone (the critic's third look).
    static NOT_USED_HERE: std::cell::RefCell<Option<Vec<(String, String)>>> = const { std::cell::RefCell::new(None) };
}

/// Draw the files not used this run from `list` on this thread (`NOT_USED_HERE`), or (None) from the
/// process's own list again.
#[cfg(test)]
pub(crate) fn not_used_here(list: Option<Vec<(String, String)>>) {
    NOT_USED_HERE.with(|h| *h.borrow_mut() = list);
}

/// The fixed files not used that the phone sweep draws (gui/phone_path_tests.rs) and the width test
/// below measures: two lines as a player meets them, one with a long path.
#[cfg(test)]
pub(crate) fn not_used_sample() -> Vec<(String, String)> {
    vec![
        ("status_effects.csv".to_string(), "this version cannot read line 21: a column it does not know".to_string()),
        ("ships/hulls/long_range_hauler_with_a_very_long_file_name_that_runs_on.ron".to_string(), "it names a part this version does not have".to_string()),
    ]
}

/// The block, drawn inside Settings > Data's card. Nothing when there is no data folder yet.
pub(super) fn draw_data_folder(ui: &mut egui::Ui, theme: &Theme, hint: HintDisplay) {
    let Some(view) = refresh::view() else { return };
    #[allow(unused_mut)]
    let mut not_used = humanity_core::embedded_data::builtin_copies_this_run();
    #[cfg(test)]
    if let Some(fixed) = NOT_USED_HERE.with(|h| h.borrow().clone()) {
        not_used = fixed;
    }
    let result_id = egui::Id::unique("data_folder_result");
    ui.add_space(theme.spacing_lg);
    match draw_view(ui, theme, hint, &view, &not_used) {
        Some(Asked::UseGamesCopy(rel)) => {
            let line = match refresh::use_the_games_copy(&rel) {
                Ok(done) => done,
                Err(e) => format!("Nothing was changed: {e}"),
            };
            ui.data_mut(|d| d.insert_temp(result_id, line));
        }
        // Joined part by part: a shipped path is written with `/`, which Explorer's /select does
        // not take.
        Some(Asked::Show(rel)) => show_file(&rel.split('/').fold(view.dir.clone(), |p, part| p.join(part))),
        None => {}
    }
    if let Some(line) = ui.data_mut(|d| d.get_temp::<String>(result_id)) {
        if !line.is_empty() {
            ui.add_space(theme.spacing_xs);
            let failed = line.starts_with("Nothing was changed");
            small(ui, theme, &line, if failed { theme.danger() } else { theme.success() });
        }
    }
}

fn small(ui: &mut egui::Ui, theme: &Theme, text: &str, color: egui::Color32) {
    ui.label(RichText::new(text).size(theme.font_size_small).color(color));
}

/// Draw `view` (and the files this run did not use) and return what was pressed. Pure apart from
/// the drawing, so a test can draw any state of the folder.
fn draw_view(ui: &mut egui::Ui, theme: &Theme, hint: HintDisplay, view: &View, not_used: &[(String, String)]) -> Option<Asked> {
    let mut asked = None;
    ui.label(RichText::new("Data folder").color(theme.text_secondary()).strong());
    ui.add_space(theme.spacing_xs);
    widgets::setting_hint(
        ui,
        theme,
        hint,
        "The game's data files (items, plants, recipes, the ship, your home's design) are kept in the \
         Game data folder above, where you or a mod can edit them. When the game updates, every file \
         nobody edited is brought up to date, and every file that was edited is kept as it is.",
    );

    if let Some(why) = &view.left_alone {
        small(ui, theme, &format!("The game does not update this folder: {why}."), theme.text_muted());
    } else {
        let holds = match (&view.version, view.stamped) {
            (Some(v), _) => format!("Holds the data files of version {v}."),
            (None, true) => "The last update could not bring every file up to date. The game tries again at the next start.".to_string(),
            (None, false) => "Written by a version from before the game kept a record of its data files.".to_string(),
        };
        small(ui, theme, &holds, theme.text_primary());
        if let Some(r) = &view.last_update {
            let when = crate::gui::pages::chat::format_full_timestamp(r.at.saturating_mul(1000));
            // No `from`: the folder was written before the game kept a record of its files.
            let from = r.from.as_deref().map(|f| format!("from {f} ")).unwrap_or_else(|| "from an earlier version ".to_string());
            let mut line = format!(
                "Last update, {from}to {} ({when}): {} brought up to date",
                r.to,
                count(r.updated.len(), "file", "files")
            );
            if !r.added.is_empty() {
                line.push_str(&format!(", {} added", count(r.added.len(), "new file", "new files")));
            }
            line.push('.');
            small(ui, theme, &line, theme.text_secondary());
            for f in &r.failed {
                small(ui, theme, &format!("Not brought up to date: {}: {}. The game tries again at the next start.", f.file, f.why), theme.warning());
            }
            if !r.kept.is_empty() {
                ui.add_space(theme.spacing_xs);
                small(
                    ui,
                    theme,
                    "Kept as you left them, because they differ from the copy the game wrote there. \
                     \"Use the game's copy\" moves yours aside (it is renamed, never deleted) and puts this \
                     version's copy in its place:",
                    theme.text_secondary(),
                );
                for rel in &r.kept {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(rel).size(theme.font_size_small).strong().color(theme.text_primary()));
                        if widgets::compact_button(ui, theme, "Use the game's copy", widgets::ButtonVariant::Secondary) {
                            asked = Some(Asked::UseGamesCopy(rel.clone()));
                        }
                        if widgets::compact_button(ui, theme, "Show the file", widgets::ButtonVariant::Secondary) {
                            asked = Some(Asked::Show(rel.clone()));
                        }
                    });
                }
            }
        }
    }

    if !not_used.is_empty() {
        ui.add_space(theme.spacing_xs);
        small(
            ui,
            theme,
            "Not used this run, because this version cannot read them (the game used its own copy instead):",
            theme.text_secondary(),
        );
        for (rel, why) in not_used {
            small(ui, theme, &format!("{rel}: {why}"), theme.warning());
        }
    }
    asked
}

fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// Show a file in the system's file manager, selected where it can be (Windows), else its folder.
fn show_file(path: &std::path::Path) {
    crate::gui::widgets::file_caution::show_in_folder(path);
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_core::storage::refresh::{NotWritten, Report};

    /// The words drawn for `view`, and what a press would ask for (none: nothing is pressed).
    fn drawn(view: &View, not_used: &[(String, String)]) -> Vec<String> {
        let theme = crate::gui::theme::load_theme();
        let ctx = crate::gui::headless::context();
        let out = ctx.run_pass(egui::RawInput::default(), |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                draw_view(ui, &theme, HintDisplay::Full, view, not_used);
            }));
        });
        out.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_string()),
                _ => None,
            })
            .collect()
    }

    /// THE FILES NOT USED THIS RUN FIT A PHONE'S WIDTH (2026-11-29, the critic's third look: the phone
    /// sweep stopped drawing them, since their real list is the whole test process's, so their layout
    /// on a phone went unmeasured): drawn from the fixed sample on a phone's 412-point screen, every line
    /// of the block, the long path included, stays within the panel's room (measured unclipped: a line
    /// cut off at the screen's edge still counts its whole length).
    ///
    /// Seen red 2026-11-29 with the block's lines laid out on one line each (`Label::extend`): "a line
    /// runs past the phone's room".
    #[test]
    fn the_files_not_used_fit_a_phones_width() {
        fn visit(shape: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
            match shape {
                egui::Shape::Text(t) => out.push((t.galley.text().to_string(), t.galley.rect.translate(t.pos.to_vec2()))),
                egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, out)),
                _ => {}
            }
        }
        let theme = crate::gui::theme::load_theme();
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        theme.apply_to_egui(&ctx);
        let view = View { dir: std::path::PathBuf::from("data"), left_alone: Some("it is a source tree's own data folder".into()), version: None, stamped: false, last_update: None };
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(412.0, 2000.0));
        let (mut out, mut room) = (None, f32::MAX);
        for _ in 0..2 {
            out = Some(ctx.run_pass(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ctx| {
                ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                    room = ui.max_rect().right();
                    draw_view(ui, &theme, HintDisplay::Full, &view, &not_used_sample());
                }));
            }));
        }
        let mut texts = Vec::new();
        out.as_ref().unwrap().shapes.iter().for_each(|c| visit(&c.shape, &mut texts));
        assert!(texts.iter().any(|(t, _)| t.contains("long_range_hauler")), "the sample was not drawn: {texts:?}");
        for (t, r) in &texts {
            assert!(r.right() <= room + 0.5, "a line runs past the phone's room ({} > {room}): {t}", r.right());
        }
    }

    /// The person sees which files the last update brought up to date and which it KEPT because
    /// they edited them, each kept one with "Use the game's copy" and "Show the file", and every
    /// file this run did not use, with why (design section 6).
    ///
    /// Seen red 2026-10-12 with the kept rows not drawn: "each kept file is named: [\"Data
    /// folder\", ...]"; and with a folder from before stamps given no `from`: the texts drawn,
    /// "Last update, to 0.1490.0 (...)" among them, where "from an earlier version" belongs.
    #[test]
    fn the_block_names_each_kept_file_with_its_two_buttons_and_each_file_not_used() {
        let view = View {
            dir: std::path::PathBuf::from("data"),
            left_alone: None,
            version: Some("0.1490.0".into()),
            stamped: true,
            last_update: Some(Report {
                from: Some("0.1489.0".into()),
                to: "0.1490.0".into(),
                at: 1_760_000_000,
                updated: vec!["items.csv".into(), "blueprints/ship_structure.ron".into()],
                added: vec![],
                kept: vec!["plants.csv".into()],
                failed: vec![NotWritten { file: "recipes.csv".into(), why: "it could not be written (in use)".into() }],
            }),
        };
        let not_used = vec![("status_effects.csv".to_string(), "this version cannot read line 21".to_string())];
        let texts = drawn(&view, &not_used);
        let has = |want: &str| texts.iter().any(|t| t.contains(want));
        assert!(has("Holds the data files of version 0.1490.0."), "{texts:?}");
        assert!(has("Last update, from 0.1489.0 to 0.1490.0") && has("2 files brought up to date"), "{texts:?}");
        assert!(texts.iter().any(|t| t == "plants.csv"), "each kept file is named: {texts:?}");
        assert_eq!(texts.iter().filter(|t| *t == "Use the game's copy").count(), 1, "{texts:?}");
        assert_eq!(texts.iter().filter(|t| *t == "Show the file").count(), 1, "{texts:?}");
        assert!(has("Not brought up to date: recipes.csv: it could not be written (in use)"), "{texts:?}");
        assert!(has("status_effects.csv: this version cannot read line 21"), "{texts:?}");

        // A folder written before stamps: the last update says it came from an earlier version.
        let mut first = view.clone();
        first.last_update.as_mut().unwrap().from = None;
        let texts = drawn(&first, &[]);
        assert!(texts.iter().any(|t| t.starts_with("Last update, from an earlier version to 0.1490.0")), "{texts:?}");

        let alone = View { left_alone: Some("it is a source tree's own data folder".into()), ..view.clone() };
        let texts = drawn(&alone, &[]);
        assert!(texts.iter().any(|t| t == "The game does not update this folder: it is a source tree's own data folder."), "{texts:?}");
        assert!(!texts.iter().any(|t| t == "Use the game's copy"), "nothing to change in a folder the game leaves alone: {texts:?}");
    }
}
