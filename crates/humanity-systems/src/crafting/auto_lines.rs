//! What each automated machine is doing, as facts rather than a sentence (2026-11-28, companion
//! play rung 1, docs/design/companion-play.md section 11).
//!
//! WHY. The crafting tick has told the GUI what every AutoRefine machine is doing since v0.681
//! ("Smelt Iron: waiting for Iron Ore x2"), first as English lines, one per machine with no
//! machine named. The Your home page needs the same answer per machine and in the person's own
//! language, and the home's view
//! (`home_view`) is a contract the server will send in rung 6, so it may carry no English
//! (docs/crates/humanity-systems.md: "It speaks in word keys and arguments, never English").
//!
//! So the tick now decides each machine's state ONCE, as an [`AutoLine`] (which machine, which
//! recipe, what it is doing with its numbers) and publishes those in [`LINES_KEY`], and every page
//! that says it makes its words from them, so the factory lines, the machine's own card and the Your
//! home page can never disagree about a machine. (The English lines and their "auto_craft_status"
//! channel went on 2026-12-22, when the last page that read them took its words by key.)

use crate::words;
use humanity_core::amount::amount;
use serde::{Deserialize, Serialize};

/// The DataStore channel (`Mutex<Vec<AutoLine>>`) the crafting tick publishes every machine's
/// state in.
pub const LINES_KEY: &str = "auto_craft_lines";

/// What one automated machine is doing this tick.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum AutoState {
    /// A batch is under way, `pct` percent done (never 100: a batch at 100 has finished).
    Working { pct: u8 },
    /// A batch started this tick.
    Starting,
    /// Short of an input: `short` more of `item` (`name` its display name) are needed, looked
    /// for in the machine's own feed vessel too when `in_drum`.
    Waiting { item: String, name: String, short: u32, in_drum: bool },
    /// Enough of its first output is on hand: `keep` of `item`, so it rests.
    Resting { item: String, name: String, keep: u32 },
    /// A vehicle line whose factory pad has no free lane.
    PadFull,
    /// Its outputs would not fit where they go.
    InventoryFull,
    /// There is no home inventory to work from.
    NoHome,
    /// The machine names a recipe the recipe file does not have.
    UnknownRecipe,
    /// Its owner switched it off (companion play rung 2, `SwitchedOff`): it starts no batch.
    SwitchedOff,
    /// It works through a list a person makes (a printer), and there is nothing on it.
    NothingListed,
    /// It takes beads, and at the real speed no pipe brings it any (`OffTheBeadPipe`).
    NoPipe,
}

/// One automated machine's line: which machine (`machine`, its instance id, None for a machine
/// with no id), the recipe it runs (`recipe`, the recipe id; `recipe_name` its display name) and
/// what it is doing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutoLine {
    pub machine: Option<String>,
    pub recipe: String,
    pub recipe_name: String,
    pub state: AutoState,
}

impl AutoState {
    /// What the machine is doing in as few words as say it, for the narrow row of its own card in
    /// the world ("42%", "waiting for 2 Iron Ore"). The pages have room for a sentence
    /// (`gui::pages::your_home::auto_state_words`).
    pub fn card_words(&self) -> String {
        match self {
            AutoState::Working { pct } => format!("{pct}%"),
            AutoState::Starting => words::t("crafting.card.starting").to_string(),
            AutoState::Waiting { item, name, short, .. } => words::tf("crafting.card.waiting", &[("item", name), ("n", &amount(item, *short))]),
            AutoState::Resting { item, name, keep } => words::tf("crafting.card.resting", &[("n", &amount(item, *keep)), ("item", name)]),
            AutoState::PadFull => words::t("crafting.card.pad_full").to_string(),
            AutoState::InventoryFull => words::t("crafting.card.full").to_string(),
            AutoState::NoHome => words::t("crafting.card.no_home").to_string(),
            AutoState::UnknownRecipe => words::t("crafting.card.unknown_recipe").to_string(),
            AutoState::SwitchedOff => words::t("crafting.card.off").to_string(),
            AutoState::NothingListed => words::t("crafting.card.nothing_listed").to_string(),
            AutoState::NoPipe => words::t("crafting.card.no_pipe").to_string(),
        }
    }
}

/// Publish this tick's lines.
pub fn publish(data: &humanity_core::hot_reload::data_store::DataStore, lines: Vec<AutoLine>) {
    if let Some(slot) = data.get::<std::sync::Mutex<Vec<AutoLine>>>(LINES_KEY) {
        if let Ok(mut s) = slot.lock() {
            *s = lines;
        }
    }
}

/// The lines the crafting tick published last (empty before its first tick, or with no channel).
pub fn lines(data: &humanity_core::hot_reload::data_store::DataStore) -> Vec<AutoLine> {
    data.get::<std::sync::Mutex<Vec<AutoLine>>>(LINES_KEY).and_then(|m| m.lock().ok().map(|l| l.clone())).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each state's few words on the machine's card. Seen red 2026-11-28, on the English lines
    /// these replaced, with the waiting line's "x" dropped ("waiting for Iron Ore 2").
    #[test]
    fn each_state_says_what_the_machine_is_doing_in_a_few_words() {
        assert_eq!(AutoState::Working { pct: 42 }.card_words(), "42%");
        assert_eq!(AutoState::Starting.card_words(), "starting");
        let wait = AutoState::Waiting { item: "iron_ore_0".into(), name: "Iron Ore".into(), short: 2, in_drum: false };
        assert_eq!(wait.card_words(), "waiting for 2 Iron Ore");
        let rest = AutoState::Resting { item: "iron_beads_g".into(), name: "Iron Beads".into(), keep: 20_000 };
        assert_eq!(rest.card_words(), "20 kg Iron Beads on hand, resting");
        assert_eq!(AutoState::PadFull.card_words(), "pad full, line paused");
        assert_eq!(AutoState::InventoryFull.card_words(), "inventory full");
        assert_eq!(AutoState::NoHome.card_words(), "no home inventory");
        assert_eq!(AutoState::UnknownRecipe.card_words(), "unknown recipe");
        assert_eq!(AutoState::SwitchedOff.card_words(), "switched off");
        assert_eq!(AutoState::NothingListed.card_words(), "nothing on its list");
        assert_eq!(AutoState::NoPipe.card_words(), "no bead pipe reaches it");
    }
}
