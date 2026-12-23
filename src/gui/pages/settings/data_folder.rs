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
//!   1's `[built-in data copy]` line), so a player whose edit did nothing can see why; apart from
//!   them, those the game has no copy of its own for, whose things are missing from it. Each is also
//!   said once on the screen when it is found (gui/unread_files.rs).

use egui::RichText;

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint};
use crate::gui::HintDisplay;
use humanity_core::embedded_data::UnusedFile;
use humanity_core::i18n::{t, tf, tn};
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
    /// real list is the whole process's (embedded_data.rs `unused_files`), and the data
    /// loaders' own tests fill it with their temp folders' paths, so the phone sweep's counts of
    /// Settings > Data moved with whichever tests ran beside it (gui/phone_path_tests.rs). A fixed list,
    /// not none, so the sweep still measures how those lines lay out on a phone (the critic's third look).
    static NOT_USED_HERE: std::cell::RefCell<Option<Vec<UnusedFile>>> = const { std::cell::RefCell::new(None) };
}

/// Draw the files not used this run from `list` on this thread (`NOT_USED_HERE`), or (None) from the
/// process's own list again.
#[cfg(test)]
pub(crate) fn not_used_here(list: Option<Vec<UnusedFile>>) {
    NOT_USED_HERE.with(|h| *h.borrow_mut() = list);
}

/// The fixed files not used that the phone sweep draws (gui/phone_path_tests.rs) and the width test
/// below measures: a line of each list as a player meets them, one with a long path.
#[cfg(test)]
pub(crate) fn not_used_sample() -> Vec<UnusedFile> {
    let file = |rel: &str, why: &str, built_in: bool| UnusedFile { rel: rel.into(), why: why.into(), built_in, unreadable: true };
    vec![
        file("status_effects.csv", "this version cannot read line 21: a column it does not know", true),
        file("ships/hulls/long_range_hauler_with_a_very_long_file_name_that_runs_on.ron", "it names a part this version does not have", false),
    ]
}

/// The block, drawn inside Settings > Data's card. Nothing when there is no data folder yet. A file
/// `live` says was refused while the game ran is named by its block, not by this one: the game keeps
/// what it had of it, not the copy it came with.
pub(super) fn draw_data_folder(ui: &mut egui::Ui, theme: &Theme, live: &super::data_reload::DataReloadState, hint: HintDisplay) {
    let Some(view) = refresh::view() else { return };
    let mut not_used = humanity_core::embedded_data::unused_files();
    #[cfg(test)]
    if let Some(fixed) = NOT_USED_HERE.with(|h| h.borrow().clone()) {
        not_used = fixed;
    }
    let not_used = not_named_below(not_used, live);
    let result_id = egui::Id::unique("data_folder_result");
    ui.add_space(theme.spacing_lg);
    match draw_view(ui, theme, hint, &view, &not_used) {
        Some(Asked::UseGamesCopy(rel)) => {
            // The line, and whether it says the change failed (drawn in the danger colour).
            let line = match refresh::use_the_games_copy(&rel) {
                Ok(done) => (done, false),
                Err(e) => (tf("settings.data_folder.nothing_changed", &[("error", &e)]), true),
            };
            ui.data_mut(|d| d.insert_temp(result_id, line));
        }
        // Joined part by part: a shipped path is written with `/`, which Explorer's /select does
        // not take.
        Some(Asked::Show(rel)) => show_file(&rel.split('/').fold(view.dir.clone(), |p, part| p.join(part))),
        None => {}
    }
    if let Some((line, failed)) = ui.data_mut(|d| d.get_temp::<(String, bool)>(result_id)) {
        if !line.is_empty() {
            ui.add_space(theme.spacing_xs);
            small(ui, theme, &line, if failed { theme.danger() } else { theme.success() });
        }
    }
}

/// The files not used, without those the live block names as refused.
fn not_named_below(mut not_used: Vec<UnusedFile>, live: &super::data_reload::DataReloadState) -> Vec<UnusedFile> {
    not_used.retain(|f| !live.refused(&f.rel));
    not_used
}

fn small(ui: &mut egui::Ui, theme: &Theme, text: &str, color: egui::Color32) {
    ui.label(RichText::new(text).size(theme.font_size_small).color(color));
}

/// Draw `view` (and the files this run did not use) and return what was pressed. Pure apart from
/// the drawing, so a test can draw any state of the folder.
fn draw_view(ui: &mut egui::Ui, theme: &Theme, hint: HintDisplay, view: &View, not_used: &[UnusedFile]) -> Option<Asked> {
    let mut asked = None;
    ui.label(RichText::new(t("settings.data_folder.title")).color(theme.text_secondary()).strong());
    ui.add_space(theme.spacing_xs);
    widgets::setting_hint(ui, theme, hint, t("settings.data_folder.intro"));

    if let Some(why) = &view.left_alone {
        small(ui, theme, &tf("settings.data_folder.left_alone", &[("why", why)]), theme.text_muted());
    } else {
        let holds = match (&view.version, view.stamped) {
            (Some(v), _) => tf("settings.data_folder.holds", &[("version", v)]),
            (None, true) => t("settings.data_folder.not_all_updated").to_string(),
            (None, false) => t("settings.data_folder.before_records").to_string(),
        };
        small(ui, theme, &holds, theme.text_primary());
        if let Some(r) = &view.last_update {
            let when = crate::gui::pages::chat::format_full_timestamp(r.at.saturating_mul(1000));
            // No `from`: the folder was written before the game kept a record of its files.
            let from = r.from.as_deref().unwrap_or(t("settings.data_folder.earlier_version"));
            let updated = tn("settings.data_folder.files", r.updated.len() as i64, &[]);
            let line = if r.added.is_empty() {
                tf("settings.data_folder.last_update", &[("from", &from), ("to", &r.to), ("when", &when), ("updated", &updated)])
            } else {
                let added = tn("settings.data_folder.new_files", r.added.len() as i64, &[]);
                tf("settings.data_folder.last_update_added", &[("from", &from), ("to", &r.to), ("when", &when), ("updated", &updated), ("added", &added)])
            };
            small(ui, theme, &line, theme.text_secondary());
            for f in &r.failed {
                small(ui, theme, &tf("settings.data_folder.not_updated", &[("file", &f.file), ("why", &f.why)]), theme.warning());
            }
            if !r.kept.is_empty() {
                ui.add_space(theme.spacing_xs);
                small(ui, theme, t("settings.data_folder.kept_intro"), theme.text_secondary());
                for rel in &r.kept {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(rel).size(theme.font_size_small).strong().color(theme.text_primary()));
                        let use_copy = with_hint(ui, "settings.data_folder.use_games_copy_hint", |ui| {
                            widgets::compact_button(ui, theme, t("settings.data_folder.use_games_copy"), widgets::ButtonVariant::Secondary)
                        });
                        if use_copy {
                            asked = Some(Asked::UseGamesCopy(rel.clone()));
                        }
                        let show = with_hint(ui, "settings.data_folder.show_file_hint", |ui| {
                            widgets::compact_button(ui, theme, t("settings.data_folder.show_file"), widgets::ButtonVariant::Secondary)
                        });
                        if show {
                            asked = Some(Asked::Show(rel.clone()));
                        }
                    });
                }
            }
        }
    }

    // Those the game had its own copy of, and those it did not (a mod's file, a character's), whose
    // things are missing from the game.
    for (built_in, intro) in [(true, "settings.data_folder.not_used_intro"), (false, "settings.data_folder.no_copy_intro")] {
        let mut files = not_used.iter().filter(|f| f.built_in == built_in).peekable();
        if files.peek().is_none() {
            continue;
        }
        ui.add_space(theme.spacing_xs);
        small(ui, theme, t(intro), theme.text_secondary());
        for f in files {
            small(ui, theme, &format!("{}: {}", f.rel, f.why), theme.warning());
        }
    }
    asked
}

/// Show a file in the system's file manager, selected where it can be (Windows), else its folder.
fn show_file(path: &std::path::Path) {
    crate::gui::widgets::file_caution::show_in_folder(path);
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_core::storage::refresh::{NotWritten, Report};

    /// A file broken while the game runs keeps what the game had of it, so the live block names it and
    /// this list, whose files were replaced by the game's own copies, does not (BUG-675).
    ///
    /// Seen red 2026-12-22 with every file listed: "named once".
    #[test]
    fn a_file_the_live_block_says_was_refused_is_not_also_said_to_be_replaced() {
        use super::super::data_reload::{DataReloadState, LastDataReload};
        let refused = not_used_sample()[0].clone();
        let mut live = DataReloadState::default();
        assert_eq!(not_named_below(not_used_sample(), &live).len(), 2, "both, with no reload yet");
        live.last = Some(LastDataReload { problems: vec![(refused.rel.clone(), refused.why)], ..Default::default() });
        let left: Vec<String> = not_named_below(not_used_sample(), &live).into_iter().map(|f| f.rel).collect();
        assert!(left.len() == 1 && left[0] != refused.rel, "named once: {left:?}");
    }

    /// The words drawn for `view`, and what a press would ask for (none: nothing is pressed).
    fn drawn(view: &View, not_used: &[UnusedFile]) -> Vec<String> {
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
        let not_used = vec![
            UnusedFile { rel: "status_effects.csv".into(), why: "this version cannot read line 21".into(), built_in: true, unreadable: true },
            UnusedFile { rel: "quests/my_own.ron".into(), why: "3:7: Expected comma".into(), built_in: false, unreadable: true },
        ];
        let texts = drawn(&view, &not_used);
        let has = |want: &str| texts.iter().any(|t| t.contains(want));
        assert!(has("Holds the data files of version 0.1490.0."), "{texts:?}");
        assert!(has("Last update, from 0.1489.0 to 0.1490.0") && has("2 files brought up to date"), "{texts:?}");
        assert!(texts.iter().any(|t| t == "plants.csv"), "each kept file is named: {texts:?}");
        assert_eq!(texts.iter().filter(|t| *t == "Use the game's copy").count(), 1, "{texts:?}");
        assert_eq!(texts.iter().filter(|t| *t == "Show the file").count(), 1, "{texts:?}");
        assert!(has("Not brought up to date: recipes.csv: it could not be written (in use)"), "{texts:?}");
        assert!(has("status_effects.csv: this version cannot read line 21"), "{texts:?}");
        // A file the game has no copy of is never said to be replaced by one (BUG-673). Seen red
        // 2026-12-22 with every file under the one heading: the second heading missing.
        let at = |want: &str| texts.iter().position(|t| t.contains(want)).unwrap_or_else(|| panic!("no line says {want:?}: {texts:?}"));
        assert!(at("the game used its own copy instead") < at("status_effects.csv"), "{texts:?}");
        assert!(at("status_effects.csv") < at("the game has no copy of its own") && at("the game has no copy of its own") < at("quests/my_own.ron"), "{texts:?}");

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
