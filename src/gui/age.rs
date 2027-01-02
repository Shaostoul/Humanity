//! HOW OLD ONE MUST BE to join and to go into a shared world (2027-01-02, GitHub #285): one number, `data/rules/age.json`,
//! and one sentence, `rules.age_line`, at the first window (pages/title_begin.rs) and among the rules (pages/rules.rs).
//! Joining under that sentence is the yes. Whoever has an account without having said it is asked once, before the shared
//! world (gui/world_line.rs `Wait::Age`). Kept: that they said yes, to which number, in this device's own settings. No date
//! of birth, and nothing is sent. The website does the same (web/shared/age.js).

use humanity_core::i18n::{fill, t, tf};

use super::GuiState;

#[derive(serde::Deserialize)]
struct Age {
    to_join: u8,
}

/// The file as it came with the app, for a data folder that lacks it or holds something else there.
const SHIPPED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/rules/age.json"));

/// The number.
pub fn to_join() -> u8 {
    // reuse: site: the parsed file, kept while its modified time matches (`reuse::keeps`, in gui/kept_json.rs); with the
    // switch off it is read again every time.
    static FILE: super::kept_json::KeptJson<Age> = super::kept_json::KeptJson::new("rules/age.json");
    FILE.get().map_or_else(|| serde_json::from_str::<Age>(SHIPPED).expect("data/rules/age.json as it was built in").to_join, |a| a.to_join)
}

/// The sentence at every way in.
pub fn line() -> String {
    tf("rules.age_line", &[("age", &to_join())])
}

/// The words of `key`, which name the number.
pub fn words(key: &'static str) -> String {
    put_in(t(key))
}

/// `words` with the number where they name it.
pub fn put_in(words: &str) -> String {
    fill(words, &[("age", &to_join())])
}

impl GuiState {
    /// Whether they said yes to the number as it is today, or to a higher one.
    pub fn said_old_enough(&self) -> bool {
        self.shell.said_old_enough >= to_join()
    }

    /// They say it, by joining under the sentence or by answering the question.
    pub fn say_old_enough(&mut self) {
        self.shell.said_old_enough = to_join();
        self.prefs.settings_dirty = true;
    }
}

#[cfg(test)]
#[path = "age_tests.rs"]
mod tests;
