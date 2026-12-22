//! A catalog entry's details on the Apps page (the Tools page's, 2026-10-19): one of the other
//! programs, or a help service, at the right of the parts while it is chosen, in the shelf's
//! details panel (widgets/shelf.rs). Drawn from the catalog and from what the page's worker found,
//! so nothing here reads a file or the registry.
//!
//! Top to bottom: its banner (a panel in its category's colour with its name, and an installed
//! program's own icon), its category and Close; whether it is installed and from where; Launch,
//! Open in Steam (a copy Steam installed), Show in folder, Website, Download page and Install (each
//! only where it applies); its description; its facts (licence, platforms, download size, the file
//! types its category opens, its version, folder, program and Start-menu shortcut when installed,
//! its winget package); a copy Steam installed has Steam's links too (the operator, 2026-10-19:
//! "blender shows it is through Steam but, it doesn't have a link to the steam page"); and where it
//! comes from.

use egui::{RichText, Sense, Vec2};
use humanity_core::i18n::{t, tf};

use super::programs::{self as p, Installing, ProgramsPart};
use super::Act;
use crate::games::links::{self, Opens};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, cover_tile, icons, shelf};
use crate::software::install::{self, Package};
use crate::software::{Installed, CatalogEntry, Via};

/// The banner's shape: a game's.
const HERO_ASPECT: f32 = 3.1;

/// The entry's details, in the details panel (apps/detail.rs).
pub(super) fn body(ui: &mut egui::Ui, theme: &Theme, page: &ProgramsPart, i: usize, e: &CatalogEntry, acts: &mut Vec<Act>) {
    let width = ui.available_width();
    let installed = page.installed(i);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, (width / HERO_ASPECT).round().max(80.0)), Sense::hover());
    cover_tile::paint_cover(ui.painter(), theme, rect, None, page.icon_of(i), &e.name, &e.category_id, theme.font_size_title, theme.border_radius_lg);
    ui.add_space(theme.spacing_sm);

    ui.horizontal(|ui| {
        let (dot, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_small), Sense::hover());
        ui.painter().circle_filled(dot.center(), dot.width() * 0.35, super::library::category_color(theme, e));
        ui.label(RichText::new(&e.category).size(theme.font_size_small).color(theme.text_secondary()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::Button::ghost(t("common.close")).size(widgets::ButtonSize::Small).tooltip(t("apps_shelf.close_hint")).show(ui, theme) {
                acts.push(Act::CloseDetails);
            }
        });
    });
    if let Some(found) = installed {
        ui.horizontal(|ui| {
            let (mark, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_body), Sense::hover());
            icons::paint_check(ui.painter(), mark, theme.success());
            ui.label(RichText::new(installed_words(found)).size(theme.font_size_small).color(theme.success()));
        });
        if found.via == Via::Store {
            // A Store copy whose package lists no app to start says so too.
            let words = if found.launch.is_some() { t("apps_shelf.store_copy") } else { t("apps_shelf.store_copy_no_app") };
            ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(theme.text_muted())).wrap());
        } else if found.launch.is_none() {
            ui.add(egui::Label::new(RichText::new(p::no_program()).size(theme.font_size_small).color(theme.text_muted())).wrap());
        }
    } else if e.is_software() && !e.web_only() {
        // Never "not installed": Windows has no sure way to find every program.
        ui.label(RichText::new(p::not_found()).size(theme.font_size_small).color(theme.text_muted())).on_hover_text(t("apps_shelf.not_sure"));
    }
    ui.add_space(theme.spacing_xs);
    actions(ui, theme, page, i, e, installed, acts);
    install_step(ui, theme, page, i, e, installed, acts);
    ui.add_space(theme.spacing_sm);
    ui.add(egui::Label::new(RichText::new(&e.description).size(theme.font_size_body).color(theme.text_primary())).wrap());
    about(ui, theme, i, e, installed);
    steam_links(ui, theme, e, installed, acts);
    if e.is_software() && !e.web_only() {
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("apps_shelf.own_project")).size(theme.font_size_small).color(theme.text_muted()));
    }
    ui.add_space(theme.spacing_lg);
}

/// "Installed, version 3.2.4.0", or through Steam.
fn installed_words(found: &Installed) -> String {
    match (&found.version, found.via) {
        (Some(v), Via::Store) => tf("apps_shelf.from_store_version", &[("version", v)]),
        (None, Via::Store) => t("apps_shelf.from_store").to_string(),
        (Some(v), _) => tf("apps_shelf.installed_version", &[("version", v)]),
        (None, Via::Steam) => t("apps_shelf.installed_steam").to_string(),
        (None, _) => t("apps_shelf.installed").to_string(),
    }
}

/// Its Steam app id, when the copy found is the one Steam installed.
fn steam_copy(e: &CatalogEntry, installed: Option<&Installed>) -> Option<String> {
    installed.filter(|f| f.via == Via::Steam).and(e.steam_appid).map(|id| id.to_string())
}

/// Launch, Open in Steam (a copy Steam installed) and Show in folder when installed; Website;
/// Download page (a program to download whose project has one, and not a copy Steam keeps up to
/// date); Install (a program not installed with a winget package, on Windows).
fn actions(ui: &mut egui::Ui, theme: &Theme, page: &ProgramsPart, i: usize, e: &CatalogEntry, installed: Option<&Installed>, acts: &mut Vec<Act>) {
    // Install: on Windows, for a program not found that winget has and that is not website only,
    // while no install is under way (the consent step, below, takes its place while it is).
    let can_install = cfg!(windows) && installed.is_none() && e.installable() && page.install.is_none();
    let steam = steam_copy(e, installed);
    ui.horizontal_wrapped(|ui| {
        if let Some(found) = installed {
            if found.launch.is_some() && widgets::Button::primary(t("apps_shelf.launch")).size(widgets::ButtonSize::Large).tooltip(p::launch_tip(found)).show(ui, theme) {
                acts.push(Act::Launch(i));
            }
            if let Some(open) = steam.as_deref().and_then(links::open_in_steam) {
                if widgets::Button::secondary(t("apps_shelf.open_in_steam")).tooltip(t("apps_shelf.open_steam_hint")).show(ui, theme) {
                    acts.push(Act::Open(open));
                }
            }
            if let Some(show) = found.show() {
                if widgets::Button::ghost(t("chat.transfer_rows.show_in_folder")).tooltip(t("apps_shelf.show_in_folder_hint")).show(ui, theme) {
                    acts.push(Act::Open(crate::games::Launch::ShowInFolder(show)));
                }
            }
        }
        if can_install && widgets::Button::primary(t("app_update.install")).tooltip(t("apps_shelf.install_line")).show(ui, theme) {
            acts.push(Act::Install(i));
        }
        let website_label = if e.is_software() { t("profile.website_label") } else { t("apps_shelf.open_website") };
        if widgets::Button::secondary(website_label).tooltip(t("apps_shelf.website_hint")).show(ui, theme) {
            acts.push(Act::Web(e.url.clone()));
        }
        let kept_by_a_store = steam.is_some() || installed.is_some_and(|f| f.via == Via::Store);
        let has_download = e.is_software() && !e.web_only() && e.download_page() != e.url && !kept_by_a_store;
        if has_download && widgets::Button::secondary(t("apps_shelf.download_page")).tooltip(t("apps_shelf.download_page_hint")).show(ui, theme) {
            acts.push(Act::Web(e.download_page().to_string()));
        }
    });
    // Why there is no Install, said where the person looks for it (CLAUDE.md, "Saying what we will
    // not build, and why": the catalog names whose rule it is).
    if installed.is_none() {
        if let Some(why) = &e.website_only {
            ui.add(egui::Label::new(RichText::new(tf("apps_shelf.no_install_here", &[("why", why)])).size(theme.font_size_small).color(theme.text_secondary())).wrap());
        } else if cfg!(windows) && e.is_software() && !e.web_only() && e.winget.is_none() {
            ui.add(egui::Label::new(RichText::new(not_in_winget()).size(theme.font_size_small).color(theme.text_muted())).wrap());
        }
    }
    if let Some(busy) = &page.install {
        if busy.entry() != i && installed.is_none() && e.installable() {
            ui.label(RichText::new(t("apps_shelf.another_install")).size(theme.font_size_small).color(theme.text_muted()));
        }
    }
}

/// A copy Steam installed: Steam's links for it, in Steam and on the web, each opened only on a
/// click (games/links.rs, the same a Steam game's details offer).
fn steam_links(ui: &mut egui::Ui, theme: &Theme, e: &CatalogEntry, installed: Option<&Installed>, acts: &mut Vec<Act>) {
    let Some(appid) = steam_copy(e, installed) else { return };
    let all = links::steam_program_links(&appid);
    if all.is_empty() {
        return;
    }
    shelf::section_heading(ui, theme, t("profile_links.links_heading"), None);
    ui.label(RichText::new(t("apps_shelf.steam_copy")).size(theme.font_size_small).color(theme.text_muted()));
    ui.horizontal_wrapped(|ui| {
        for link in &all {
            if widgets::Button::secondary(link.label).size(widgets::ButtonSize::Small).tooltip(link.tip).show(ui, theme) {
                acts.push(match &link.opens {
                    Opens::InStore(l) => Act::Open(l.clone()),
                    Opens::Web(u) => Act::OpenWeb(u.clone()),
                });
            }
        }
    });
}


/// Said for a program winget does not have (no reason of law or rule: nobody packaged it there).
pub(super) fn not_in_winget() -> &'static str {
    t("apps_shelf.not_in_winget")
}

/// The install under way for entry `i`, in its details: winget being asked about the package, the
/// consent step, winget installing it, or how the last install ended.
fn install_step(ui: &mut egui::Ui, theme: &Theme, page: &ProgramsPart, i: usize, e: &CatalogEntry, installed: Option<&Installed>, acts: &mut Vec<Act>) {
    match &page.install {
        Some(Installing::Reading { entry, .. }) if *entry == i => {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(theme.font_size_body));
                ui.label(RichText::new(t("apps_shelf.asking_winget")).size(theme.font_size_small).color(theme.text_secondary()));
            });
        }
        Some(Installing::Asking { entry, package }) if *entry == i => consent(ui, theme, i, e, package, acts),
        Some(Installing::Running { entry, line, .. }) if *entry == i => {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(theme.font_size_body));
                ui.label(RichText::new(tf("apps_shelf.installing_name", &[("name", &e.name)])).size(theme.font_size_body).color(theme.text_primary()));
            });
            if !line.is_empty() {
                ui.add(egui::Label::new(RichText::new(line).size(theme.font_size_small).color(theme.text_muted())).truncate());
            }
        }
        _ => {
            if let Some((entry, words, problem)) = &page.install_note {
                if *entry == i && (installed.is_none() || !*problem) {
                    let color = if *problem { theme.warning() } else { theme.text_secondary() };
                    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(color)).wrap());
                }
            }
        }
    }
}

/// The consent step: what is installed and from whom, its licence and its agreements, Microsoft's
/// two lines as winget prints them, Windows' permission prompt, winget's usage data, and what
/// pressing "I agree, install" means. Nothing has run but `winget show`.
fn consent(ui: &mut egui::Ui, theme: &Theme, i: usize, e: &CatalogEntry, package: &Package, acts: &mut Vec<Act>) {
    egui::Frame::NONE.fill(theme.bg_secondary()).stroke(egui::Stroke::new(1.0_f32, theme.accent())).corner_radius(egui::CornerRadius::same(theme.border_radius_lg as u8)).inner_margin(theme.spacing_md).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(tf("apps_shelf.install_name", &[("name", &e.name)])).size(theme.font_size_heading).color(theme.text_primary()));
        let mut rows: Vec<(&str, String)> = Vec::new();
        let what = match &package.version {
            Some(v) => tf("apps_shelf.from_winget_version", &[("id", &package.id), ("version", v)]),
            None => tf("apps_shelf.from_winget", &[("id", &package.id)]),
        };
        rows.push((t("apps_shelf.package"), what));
        if let Some(p) = &package.publisher {
            rows.push((t("apps_shelf.publisher"), p.clone()));
        }
        let licence = package.license.clone().unwrap_or_else(|| e.license.clone());
        rows.push((t("files.edit.licence"), if licence.is_empty() { t("apps_shelf.licence_not_stated").to_string() } else { licence }));
        shelf::facts(ui, theme, ("apps_consent", i), &rows);
        let licence_url = e.license_url.clone().or_else(|| package.license_url.clone());
        if let Some(url) = licence_url {
            if widgets::Button::ghost(t("ai.card.read_licence")).size(widgets::ButtonSize::Small).tooltip(t("apps_shelf.read_licence_hint")).show(ui, theme) {
                acts.push(Act::Web(url));
            }
        }
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(t("apps_shelf.its_agreements")).size(theme.font_size_small).color(theme.text_muted()));
        if package.agreements.is_empty() {
            ui.label(RichText::new(t("apps_shelf.no_agreements")).size(theme.font_size_small).color(theme.text_secondary()));
        } else {
            for line in &package.agreements {
                ui.add(egui::Label::new(RichText::new(line).size(theme.font_size_small).color(theme.text_primary())).wrap());
            }
        }
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(t("apps_shelf.winget_says")).size(theme.font_size_small).color(theme.text_muted()));
        ui.add(egui::Label::new(RichText::new(format!("\"{}\"", install::DISCLAIMER_OWNER)).size(theme.font_size_small).color(theme.text_primary())).wrap());
        ui.add(egui::Label::new(RichText::new(format!("\"{}\"", install::DISCLAIMER_MICROSOFT)).size(theme.font_size_small).color(theme.text_primary())).wrap());
        ui.add_space(theme.spacing_xs);
        for line in [t("apps_shelf.permission_line"), t("apps_shelf.usage_data_line")] {
            ui.add(egui::Label::new(RichText::new(line).size(theme.font_size_small).color(theme.text_secondary())).wrap());
        }
        if e.install_interactive {
            ui.add(egui::Label::new(RichText::new(t("apps_shelf.own_installer_line")).size(theme.font_size_small).color(theme.text_secondary())).wrap());
        }
        ui.add_space(theme.spacing_xs);
        ui.add(egui::Label::new(RichText::new(agree_words(&e.name)).size(theme.font_size_small).strong().color(theme.text_primary())).wrap());
        ui.horizontal_wrapped(|ui| {
            if widgets::Button::primary(p::agree_install()).tooltip(t("apps_shelf.agree_hint")).show(ui, theme) {
                acts.push(Act::Agree(i));
            }
            if widgets::Button::secondary(t("common.cancel")).tooltip(t("apps_shelf.cancel_hint")).show(ui, theme) {
                acts.push(Act::CancelInstall);
            }
        });
    });
}

/// What pressing "I agree, install" means, said before it is pressed (the Ninth Circuit's test,
/// the finding's 2.4: a click is agreement only when the person is told it is).
pub(super) fn agree_words(name: &str) -> String {
    tf("apps_shelf.agree_words", &[("button", &p::agree_install()), ("name", &name)])
}

/// Its facts, each only where the catalog or what was found has it.
fn about(ui: &mut egui::Ui, theme: &Theme, i: usize, e: &CatalogEntry, installed: Option<&Installed>) {
    let mut rows: Vec<(&str, String)> = Vec::new();
    if !e.license.is_empty() {
        rows.push((t("files.edit.licence"), e.license.clone()));
    }
    if !e.platforms.is_empty() {
        rows.push((t("apps_shelf.runs_on"), p::platforms_words(e)));
    }
    if !e.size.is_empty() && !e.web_only() {
        rows.push((t("apps_shelf.download_size"), e.size.clone()));
    }
    if e.is_software() && !e.extensions.is_empty() {
        rows.push((t("apps_shelf.opens"), e.extensions.join(t("common.list_separator"))));
    }
    if let Some(found) = installed {
        if let Some(v) = &found.version {
            rows.push((t("diagnostics.version"), v.clone()));
        }
        if let Some(folder) = &found.folder {
            rows.push((t("apps_shelf.installed_in"), folder.display().to_string()));
        }
        if let Some(program) = &found.program {
            rows.push((t("apps_shelf.program"), program.display().to_string()));
        }
        rows.push((t("apps_shelf.found_in"), found.via.words().to_string()));
        // Its program found through its Start-menu shortcut (software/shortcuts.rs).
        if let Some(lnk) = &found.shortcut {
            rows.push((t("apps_shelf.shortcut"), lnk.display().to_string()));
        }
    }
    if let Some(id) = &e.winget {
        rows.push((t("apps_shelf.winget_package"), id.clone()));
    }
    rows.push((t("profile.website_label"), e.host()));
    shelf::section_heading(ui, theme, t("apps_shelf.about"), None);
    shelf::facts(ui, theme, ("apps_entry_about", i), &rows);
}
