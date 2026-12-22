//! What each automated machine is doing, as facts rather than a sentence (2026-11-28, companion
//! play rung 1, docs/design/companion-play.md section 11).
//!
//! WHY. The crafting tick has told the GUI what every AutoRefine machine is doing since v0.681
//! ("Smelt Iron — waiting for Iron Ore x2 in home storage"), as English lines in the
//! "auto_craft_status" channel, one per machine with no machine named. The Your home page needs
//! the same answer per machine and in the person's own language, and the home's view
//! (`home_view`) is a contract the server will send in rung 6, so it may carry no English
//! (docs/crates/humanity-systems.md: "It speaks in word keys and arguments, never English").
//!
//! So the tick now decides each machine's state ONCE, as an [`AutoLine`] (which machine, which
//! recipe, what it is doing with its numbers), publishes those in [`LINES_KEY`], and makes the
//! old English line from the same value ([`AutoLine::words`]), so the Inventory's factory lines
//! and the Your home page can never disagree about a machine. The English line stays until the
//! crafting system's other notices move to keys (PRIORITIES TIER 0 NOW item 3); the words are
//! exactly what they were (the tests in `auto_refine_tests` and `factory_review_fix_tests` read
//! them).

use serde::{Deserialize, Serialize};

/// The DataStore channel (`Mutex<Vec<AutoLine>>`) the crafting tick publishes every machine's
/// state in, beside the English "auto_craft_status" lines made from it.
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

impl AutoLine {
    /// The English line the "auto_craft_status" channel has always carried for this state, word
    /// for word.
    pub fn words(&self) -> String {
        let name = &self.recipe_name;
        match &self.state {
            AutoState::Working { pct } => format!("{name} — {pct}%"),
            AutoState::Starting => format!("{name} — starting"),
            AutoState::Waiting { item: id, name: item, short, in_drum } => {
                let where_ = if *in_drum { "in its drum or home storage" } else { "in home storage" };
                format!("{name} — waiting for {item} {} {where_}", humanity_core::amount::badge(id, *short))
            }
            AutoState::Resting { item: id, name: item, keep } => format!("{name} — {} on hand, resting", humanity_core::amount::named(id, *keep, item)),
            AutoState::PadFull => format!("{name} — pad full, line paused"),
            AutoState::InventoryFull => format!("{name} — inventory full"),
            AutoState::NoHome => format!("{name} — no home inventory"),
            AutoState::UnknownRecipe => format!("Unknown recipe '{}'", self.recipe),
            AutoState::SwitchedOff => format!("{name} — switched off"),
            AutoState::NothingListed => format!("{name} — nothing on its list"),
        }
    }
}

/// Publish this tick's lines, and the English lines made from them, in their two channels.
pub fn publish(data: &humanity_core::hot_reload::data_store::DataStore, lines: Vec<AutoLine>) {
    if let Some(slot) = data.get::<std::sync::Mutex<Vec<String>>>("auto_craft_status") {
        if let Ok(mut s) = slot.lock() {
            *s = lines.iter().map(AutoLine::words).collect();
        }
    }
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

    fn line(state: AutoState) -> AutoLine {
        AutoLine { machine: Some("smelter_1".into()), recipe: "smelt_iron".into(), recipe_name: "Smelt Iron".into(), state }
    }

    /// The English lines are the ones the channel carried before the facts existed, word for word
    /// (the Inventory's factory lines and the crafting tests read them). Seen red 2026-11-28 with
    /// the waiting line's "x" dropped ("waiting for Iron Ore 2 in home storage").
    #[test]
    fn each_state_says_the_words_the_channel_always_carried() {
        assert_eq!(line(AutoState::Working { pct: 42 }).words(), "Smelt Iron — 42%");
        assert_eq!(line(AutoState::Starting).words(), "Smelt Iron — starting");
        let wait = AutoState::Waiting { item: "iron_ore_0".into(), name: "Iron Ore".into(), short: 2, in_drum: false };
        assert_eq!(line(wait).words(), "Smelt Iron — waiting for Iron Ore x2 in home storage");
        let drum = AutoState::Waiting { item: "crude_oil_0".into(), name: "Crude Oil".into(), short: 1, in_drum: true };
        assert_eq!(line(drum).words(), "Smelt Iron — waiting for Crude Oil x1 in its drum or home storage");
        let rest = AutoState::Resting { item: "iron_beads_g".into(), name: "Iron Beads".into(), keep: 20_000 };
        assert_eq!(line(rest).words(), "Smelt Iron — 20 kg Iron Beads on hand, resting");
        assert_eq!(line(AutoState::PadFull).words(), "Smelt Iron — pad full, line paused");
        assert_eq!(line(AutoState::InventoryFull).words(), "Smelt Iron — inventory full");
        assert_eq!(line(AutoState::NoHome).words(), "Smelt Iron — no home inventory");
        assert_eq!(line(AutoState::UnknownRecipe).words(), "Unknown recipe 'smelt_iron'");
        assert_eq!(line(AutoState::SwitchedOff).words(), "Smelt Iron — switched off");
        assert_eq!(line(AutoState::NothingListed).words(), "Smelt Iron — nothing on its list");
    }
}
