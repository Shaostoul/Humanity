//! WHICH SECTIONS STAND UNDER WHICH PICTURE on the front of Settings (2027-01-01, docs/design/settings-page.md,
//! section 7): data, in `data/gui/settings_groups.json`, which the website's Settings reads too. A section the file
//! names nowhere goes under the last picture, so a new section can be reached the day it is drawn.

use std::sync::OnceLock;

use egui::Color32;
use serde::Deserialize;

use super::{section_accent, SECTIONS};
use crate::gui::theme::Theme;
use crate::gui::SettingsCategory;

/// The data file, under the data folder.
const FILE: &str = "gui/settings_groups.json";

/// One picture, and what opens under it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Group {
    pub id: String,
    /// The key of its name.
    pub name: String,
    /// What is drawn on it (front.rs), or `photo:` and a file under data/gui/pictures.
    pub picture: String,
    /// Never empty.
    pub sections: Vec<SettingsCategory>,
}

impl Group {
    /// Its colour: its first section's.
    pub(super) fn ink(&self, theme: &Theme) -> Color32 {
        section_accent(self.sections[0], theme)
    }
}

#[derive(Deserialize)]
struct File {
    groups: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    id: String,
    name: String,
    #[serde(default)]
    picture: String,
    /// The app's sections, by their ids.
    #[serde(default)]
    app: Vec<String>,
}

/// The groups the file's words make: an unknown section is an error, one named twice stands where it was named
/// first, and the ones named nowhere join the last.
fn parse(text: &str) -> Result<Vec<Group>, String> {
    let file: File = serde_json::from_str(text).map_err(|e| format!("it is not the groups file ({e})"))?;
    let mut left: Vec<SettingsCategory> = SECTIONS.iter().map(|(_, c)| *c).collect();
    let mut out = Vec::new();
    for row in file.groups {
        let mut sections = Vec::new();
        for id in &row.app {
            let Some((_, cat)) = SECTIONS.iter().find(|(name, _)| name.to_lowercase() == *id) else {
                return Err(format!("the group {} names a section there is none of: {id}", row.id));
            };
            if let Some(at) = left.iter().position(|c| c == cat) {
                sections.push(left.remove(at));
            }
        }
        if !sections.is_empty() {
            out.push(Group { id: row.id, name: row.name, picture: row.picture, sections });
        }
    }
    match out.last_mut() {
        Some(last) => last.sections.append(&mut left),
        None => return Err("it has no group for the app".into()),
    }
    Ok(out)
}

/// Every group in order, read once for the run: the data folder's file, else the copy built into the exe.
pub(crate) fn all() -> &'static [Group] {
    static FILE_READ: OnceLock<Vec<Group>> = OnceLock::new();
    FILE_READ.get_or_init(|| {
        humanity_core::embedded_data::load_text_or_embedded(&humanity_core::storage::data_dir(), FILE, parse).unwrap_or_else(|e| {
            log::warn!("{e}: Settings shows every section under one picture");
            let sections = SECTIONS.iter().map(|(_, c)| *c).collect();
            vec![Group { id: "all".into(), name: "settings.sections_title".into(), picture: String::new(), sections }]
        })
    })
}

/// The group a section stands in.
pub(crate) fn of(section: SettingsCategory) -> &'static Group {
    all().iter().find(|g| g.sections.contains(&section)).unwrap_or(&all()[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIPPED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/settings_groups.json"));

    /// NO SECTION IS LOST OR TWICE THERE, each group has words and a picture, and the website's ids are real.
    ///
    /// Seen red 2027-01-01 with the website's Accessibility under no picture: "and every one of the website's
    /// is named" (15 for 14).
    #[test]
    fn every_section_stands_under_exactly_one_picture() {
        let groups = parse(SHIPPED).expect("the shipped file");
        for (name, cat) in SECTIONS {
            assert_eq!(groups.iter().filter(|g| g.sections.contains(cat)).count(), 1, "{name}");
        }
        assert_eq!(groups.len(), 9, "nine pictures on the front");
        let file: serde_json::Value = serde_json::from_str(SHIPPED).unwrap();
        let page = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/web/pages/settings.html")).expect("the website's page");
        let named: Vec<String> = file["groups"].as_array().unwrap().iter().flat_map(|g| g["web"].as_array().unwrap()).map(|s| s.as_str().unwrap().to_string()).collect();
        for id in &named {
            assert!(page.contains(&format!("id=\"sec-{id}\"")), "{id} is a section of the website's Settings");
            assert_eq!(named.iter().filter(|n| *n == id).count(), 1, "{id} is named once");
        }
        assert_eq!(page.matches("id=\"sec-").count(), named.len(), "and every one of the website's is named");
        for g in &groups {
            assert!(humanity_core::i18n::t_dyn(&g.name) != g.name && !g.picture.is_empty(), "{} has a name and a picture", g.id);
            if let Some(file) = g.picture.strip_prefix("photo:") {
                let path = concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/pictures/").to_string() + file;
                assert!(std::path::Path::new(&path).exists(), "{path} ships");
            }
        }
    }

    /// A section the file forgets goes under the last picture; a name that is no section is said, not passed over.
    ///
    /// Seen red 2027-01-01 with the forgotten sections dropped: "left: [1, 1], right: [1, 14]".
    #[test]
    fn a_forgotten_section_goes_under_the_last_picture() {
        let groups = parse(r#"{"groups":[{"id":"a","name":"x","app":["audio"]},{"id":"web","name":"x"},{"id":"b","name":"x","app":["data","audio"]}]}"#).unwrap();
        assert_eq!(groups.iter().map(|g| g.sections.len()).collect::<Vec<_>>(), [1, SECTIONS.len() - 1]);
        assert!(parse(r#"{"groups":[{"id":"a","name":"x","app":["audoi"]}]}"#).unwrap_err().contains("audoi"));
    }
}
