//! What stands over an open document (library.rs draws the document): what it teaches, the way back, Define words and
//! the document's own tags in one row (three until 2027-01-01), and its contents.

use egui::{CursorIcon, Label, RichText, Sense, Ui};

use super::{front, tag_chip_resp, LibState};
use crate::gui::areas::tools::ToolsArea;
use crate::gui::LibraryEntry;
use crate::gui::theme::Theme;
use crate::gui::widgets::{markdown, one_pane, Button, Hint};
use humanity_core::i18n::{aside, t, tf};

/// Draw it. `behind`: the Library places one step back from here, each the app's own Back (gui/history.rs). Returns
/// whether Back was pressed.
pub(super) fn draw(ui: &mut Ui, theme: &Theme, tools: &ToolsArea, s: &mut LibState, entry: Option<&LibraryEntry>, behind: usize) -> bool {
    if let Some(e) = entry {
        teaches(ui, theme, tools, &e.slug);
    }
    let mut back = false;
    ui.horizontal_wrapped(|ui| {
        // Back first, so following a cross-reference is visibly reversible, and only where there is somewhere to go.
        if behind > 0 {
            let label = if behind == 1 { t("nav.back").to_string() } else { tf("library.back_count", &[("count", &behind)]) };
            back = Button::secondary(&label).hint("library.back_hint").show(ui, theme);
        }
        // On: any word of the document can be pressed for what it means, and the dictionary's are underlined.
        if Button::secondary(t(if s.define_mode { "library.define_on" } else { "library.define_off" })).hint("library.define_hint").show(ui, theme) {
            s.define_mode = !s.define_mode;
            if !s.define_mode {
                s.define_popup = None;
            }
        }
        if s.define_mode {
            ui.label(RichText::new(t("library.define_note")).size(theme.font_size_small).color(theme.text_muted()));
        }
        // The document's own tags: a reader who likes it finds its siblings in one press. Their words say what they are
        // for (2027-01-02: "Start here", "Project" and "Reference" alone looked like three pages), and the list they
        // shorten comes up where only one pane shows, on a phone.
        let tags = entry.filter(|_| !tools.library_tags.is_empty()).map_or(&[][..], |e| &e.tags[..]);
        if !tags.is_empty() {
            ui.label(RichText::new(t("library.more_like")).size(theme.font_size_small).color(theme.text_muted()));
        }
        for id in tags {
            let on = s.tag_filter.as_deref() == Some(id.as_str());
            if tag_chip_resp(ui, theme, &front::tag_label(tools, id), on).hint("library.more_like_hint").clicked() {
                s.tag_filter = (!on).then(|| id.clone());
                one_pane::show_pane(ui.ctx(), "library", 0);
            }
        }
    });
    ui.add_space(theme.spacing_xs);
    if let Some(e) = entry {
        contents(ui, theme, s, &e.body);
    }
    back
}

/// What the document is FOR: a guide on a shelf does not say which real-life question it answers; the syllabus does,
/// and this is where the two meet.
fn teaches(ui: &mut Ui, theme: &Theme, tools: &ToolsArea, slug: &str) {
    let taught = tools.curriculum.topics_for_slug(slug);
    if taught.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("library.teaches")).size(theme.font_size_small).color(theme.text_muted()));
        for topic in taught.iter() {
            let subject = tools.curriculum.subjects.iter().find(|x| x.id == topic.subject).map_or(topic.subject.as_str(), |x| x.title.as_str());
            ui.label(RichText::new(aside(&topic.title, subject)).size(theme.font_size_small).color(theme.text_secondary()));
            if topic.hazard == "lethal" {
                ui.label(RichText::new(format!("\u{26a0} {}", t("library.hazard_lethal"))).size(theme.font_size_small).color(theme.danger()));
            }
        }
    });
    ui.add_space(theme.spacing_xs);
}

/// The document's contents, folded, so they cost a reader who does not want them one line; open or folded carries to
/// the next document. One or two headings are its title, not its contents.
fn contents(ui: &mut Ui, theme: &Theme, s: &mut LibState, body: &str) {
    let heads = markdown::headings(body);
    if heads.len() < 3 {
        return;
    }
    let label = tf("library.contents_sections", &[("n", &heads.len())]);
    let folded = egui::CollapsingHeader::new(RichText::new(label).size(theme.font_size_small).color(theme.text_muted()))
        .id_salt("library_toc")
        .open(Some(s.toc_open))
        .show(ui, |ui| {
            for h in heads.iter() {
                // Set in by its level, so the shape of the document is seen and not only its sections' names.
                ui.horizontal(|ui| {
                    ui.add_space(theme.spacing_sm * h.level.saturating_sub(1) as f32);
                    let ink = if h.level == 1 { theme.text_primary() } else { theme.text_secondary() };
                    let line = Label::new(RichText::new(&h.text).size(theme.font_size_small).color(ink)).sense(Sense::click()); // hint-exempt: the section's own name
                    if ui.add(line).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        s.scroll_to = Some(h.slug.clone());
                    }
                });
            }
        });
    if folded.header_response.clicked() {
        s.toc_open = !s.toc_open;
    }
    ui.add_space(theme.spacing_xs);
}
