//! What Server settings is made of (2026-12-25): headings, under each its topics, in each its parts. It is
//! data, data/gui/server_settings.json, so a part moves to another topic by moving its line in Notepad; the
//! code holds what a part draws ([`super::PARTS`]), by its id.
//!
//! WHO SEES WHAT. A part says who it is for; a topic none of whose parts are yours is not in your list, nor
//! is a heading without a topic. The server asks again whatever is pressed: this only keeps a person from
//! seeing what would be refused.
//!
//! The plan, and which of the old page's parts went where: docs/design/server-settings-page.md, 7.1.

use humanity_core::i18n::t_dyn;
use serde::Deserialize;

/// The file, under the data folder.
const FILE: &str = "gui/server_settings.json";
/// The one this app was built with, for a data folder whose own does not read.
const BUILT_IN: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/server_settings.json"));

#[derive(Debug, Clone, Deserialize)]
pub struct File {
    pub headings: Vec<Heading>,
    /// The commonest jobs, as the first page offers them.
    #[serde(default)]
    pub jobs: Vec<Job>,
    /// What the Security topic is made of (security.rs).
    #[serde(default)]
    pub security: Vec<Half>,
}

/// One side of the Security topic: what comes from outside, or from inside.
#[derive(Debug, Clone, Deserialize)]
pub struct Half {
    pub id: String,
    pub lines: Vec<Line>,
}

/// One thing that keeps the server safe, by the id security.rs knows it by, and where its button leads.
#[derive(Debug, Clone, Deserialize)]
pub struct Line {
    pub id: String,
    /// A file in data/gui/icons.
    pub icon: String,
    #[serde(default = "admin")]
    pub who: Who,
    /// Empty: it is set right there.
    #[serde(default)]
    pub topic: String,
    #[serde(default)]
    pub part: String,
    #[serde(default)]
    pub setting: String,
}

fn admin() -> Who {
    Who::Admin
}

/// A job, by the words a person would say it in, and the place it is done.
#[derive(Debug, Clone, Deserialize)]
pub struct Job {
    pub id: String,
    /// A file in data/gui/icons.
    pub icon: String,
    pub who: Who,
    pub topic: String,
    /// The part of the topic, and the key of the words the setting there shows. Empty: the topic itself.
    #[serde(default)]
    pub part: String,
    #[serde(default)]
    pub setting: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Heading {
    /// Empty: its topics stand by themselves, above the headings.
    pub id: String,
    /// Folded away until somebody opens it, or something in it is opened from elsewhere.
    #[serde(default)]
    pub closed: bool,
    pub topics: Vec<Topic>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Topic {
    pub id: String,
    /// A file in data/gui/icons.
    pub icon: String,
    /// It holds a table: its column may be wider than one of words.
    #[serde(default)]
    pub wide: bool,
    pub parts: Vec<Part>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Part {
    pub id: String,
    pub who: Who,
    /// It has a list and details of its own, each scrolling by itself, so it takes the topic's whole room: who sees
    /// it sees no other part of the topic.
    #[serde(default)]
    pub panes: bool,
    /// Only an expert touches it: it stands folded at the topic's end, under a sentence about when somebody needs it
    /// (`Topic::experts`). "Find a setting" finds it like any other.
    #[serde(default)]
    pub experts: bool,
    /// The keys of the words it shows, for "Find a setting".
    #[serde(default)]
    pub settings: Vec<String>,
    /// Those only an admin has in it, where moderators see the part too.
    #[serde(default)]
    pub for_admins: Vec<String>,
}

/// Who a part is for: they, and everybody with more to say than they.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Who {
    Everybody,
    Moderator,
    Admin,
    Owner,
}

impl Who {
    /// Whether somebody of this `role` on the server sees it.
    pub fn sees(self, role: &str) -> bool {
        use crate::net::roles::{is_admin_role, is_owner_role, is_staff_role};
        match self {
            Who::Everybody => true,
            Who::Moderator => is_staff_role(role),
            Who::Admin => is_admin_role(role),
            Who::Owner => is_owner_role(role),
        }
    }
}

impl Part {
    /// The keys of the words it shows somebody of this `role`.
    pub fn settings_for(&self, role: &str) -> impl Iterator<Item = &String> {
        let admin = Who::Admin.sees(role);
        self.settings.iter().chain(self.for_admins.iter().filter(move |_| admin))
    }
}

impl Heading {
    pub fn name(&self) -> &'static str {
        if self.id.is_empty() {
            return "";
        }
        t_dyn(&format!("server_settings.topics.headings.{}", self.id))
    }
}

impl Job {
    pub fn name(&self) -> &'static str {
        t_dyn(&format!("server_settings.overview.jobs.{}.name", self.id))
    }

    /// A few words about what is there.
    pub fn more(&self) -> &'static str {
        t_dyn(&format!("server_settings.overview.jobs.{}.more", self.id))
    }

    /// The setting it is about: its part, and the words it shows.
    pub fn at(&self) -> Option<(String, &'static str)> {
        at(&self.part, &self.setting)
    }
}

fn at(part: &str, setting: &str) -> Option<(String, &'static str)> {
    (!setting.is_empty()).then(|| (part.to_string(), t_dyn(setting)))
}

impl Half {
    pub fn name(&self) -> &'static str {
        t_dyn(&format!("server_settings.security.halves.{}.name", self.id))
    }

    pub fn about(&self) -> &'static str {
        t_dyn(&format!("server_settings.security.halves.{}.about", self.id))
    }
}

impl Line {
    pub fn name(&self) -> &'static str {
        t_dyn(&format!("server_settings.security.{}.name", self.id))
    }

    /// Its button's words.
    pub fn go(&self) -> &'static str {
        t_dyn(&format!("server_settings.security.{}.go", self.id))
    }

    pub fn at(&self) -> Option<(String, &'static str)> {
        at(&self.part, &self.setting)
    }
}

impl Topic {
    fn word(&self, what: &str) -> &'static str {
        t_dyn(&format!("server_settings.topics.{}.{what}", self.id))
    }

    pub fn name(&self) -> &'static str {
        self.word("name")
    }

    /// One sentence: what it is for.
    pub fn about(&self) -> &'static str {
        self.word("about")
    }

    /// When somebody needs what is folded away for experts, in one sentence.
    pub fn experts(&self) -> &'static str {
        self.word("experts")
    }

    /// The other words people look for it by, with commas between.
    pub fn called(&self) -> &'static str {
        self.word("called")
    }

    /// Its parts for somebody of this `role`, in order.
    pub fn parts_for<'a>(&'a self, role: &'a str) -> impl Iterator<Item = &'a Part> + 'a {
        let whole = self.parts.iter().any(|p| p.panes && p.who.sees(role));
        self.parts.iter().filter(move |p| p.who.sees(role) && (p.panes || !whole))
    }
}

impl File {
    /// What somebody of this `role` sees: the headings with a topic for them, and those topics.
    pub fn seen_by<'a>(&'a self, role: &str) -> Vec<(&'a Heading, Vec<&'a Topic>)> {
        self.headings
            .iter()
            .map(|h| (h, h.topics.iter().filter(|t| t.parts_for(role).next().is_some()).collect::<Vec<_>>()))
            .filter(|(_, topics)| !topics.is_empty())
            .collect()
    }
}

/// The file as it stands in the data folder now, or the one built in, noted as every data loader notes it: a file with a
/// typo in it is said on the screen too.
pub fn read() -> File {
    use humanity_core::embedded_data::{note_builtin_copy, note_unreadable};
    let path = humanity_core::storage::data_dir().join(FILE);
    let read = match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| note_unreadable("gui/server_settings.json", format_args!("{} does not parse ({e})", path.display()))),
        Err(e) => Err(note_builtin_copy("gui/server_settings.json", format_args!("{} could not be read ({e})", path.display()))),
    };
    read.unwrap_or_else(|()| serde_json::from_str(BUILT_IN).expect("data/gui/server_settings.json, held by a test"))
}

#[cfg(test)]
fn built_in() -> File {
    serde_json::from_str(BUILT_IN).expect("data/gui/server_settings.json, held by a test")
}

#[cfg(test)]
#[path = "topics_tests.rs"]
mod tests;
