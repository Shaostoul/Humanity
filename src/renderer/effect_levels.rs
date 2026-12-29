//! How much of the effects this computer draws: the levels of Settings > Graphics > Effects
//! (2026-12-22, docs/design/visual-effects.md, block 2). Each is a row of `data/gui/effect_levels.json`,
//! read when it is first asked for and again whenever the file is saved, so a level can be added or
//! changed in Notepad while the game runs.

use std::sync::{Arc, RwLock};

/// The file, under the data folder.
pub const FILE: &str = "gui/effect_levels.json";
/// The one a new player has, and the one an unknown name falls back to.
pub const DEFAULT_LEVEL: &str = "full";

/// One level.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    pub id: String,
    /// Which part of every effect's particles come out, 1 = all of them.
    pub amount: f32,
    /// Particles fade into what is behind them instead of being cut off along a line.
    pub soft_edges: bool,
    /// Shockwaves, hot air and the pull of a heavy thing bend the picture behind them.
    pub bends: bool,
    /// How many of the effects' lamps light the place at once (`EffectPlayer::keep_lamps`).
    pub lamps: usize,
    /// Which part of a fountain's drops are drawn, and how wide the cells of the pool under it are, metres.
    pub water: f32,
    pub water_cell_m: f32,
}

#[derive(serde::Deserialize)]
struct File {
    levels: Vec<Level>,
}

static LEVELS: RwLock<Option<Arc<Vec<Level>>>> = RwLock::new(None);

/// The design's own level, there even when the file is not.
fn full() -> Level {
    Level { id: DEFAULT_LEVEL.to_string(), amount: 1.0, soft_edges: true, bends: true, lamps: 64, water: 1.0, water_cell_m: 0.025 }
}

fn parse(text: &str) -> Result<Vec<Level>, String> {
    let mut levels = serde_json::from_str::<File>(text).map_err(|e| e.to_string())?.levels;
    for l in &mut levels {
        l.amount = if l.amount.is_finite() { l.amount.clamp(0.0, 1.0) } else { 1.0 };
        l.water = if l.water.is_finite() { l.water.clamp(0.05, 1.0) } else { 1.0 };
        l.water_cell_m = if l.water_cell_m.is_finite() { l.water_cell_m.clamp(0.02, 0.2) } else { 0.05 };
    }
    if !levels.iter().any(|l| l.id == DEFAULT_LEVEL) {
        levels.push(full());
    }
    Ok(levels)
}

/// Read the file again (it was saved). One that does not read changes nothing, and the log says why.
pub fn reload(data_dir: &std::path::Path) {
    let read = std::fs::read_to_string(data_dir.join(FILE)).map_err(|e| e.to_string()).and_then(|t| parse(&t));
    let mut now = LEVELS.write().unwrap_or_else(|e| e.into_inner());
    match read {
        Ok(levels) => *now = Some(Arc::new(levels)),
        Err(e) => {
            log::error!("data/{FILE} is not used: {e}");
            now.get_or_insert_with(|| Arc::new(vec![full()]));
        }
    }
}

/// Every level, in the file's order.
pub fn levels() -> Arc<Vec<Level>> {
    if let Some(l) = LEVELS.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
        return l.clone();
    }
    reload(&humanity_core::storage::data_dir());
    LEVELS.read().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_else(|| Arc::new(vec![full()]))
}

/// The level of that name; the design's own when there is none.
pub fn level(id: &str) -> Level {
    levels().iter().find(|l| l.id == id).cloned().unwrap_or_else(full)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE SHIPPED LEVELS READ, the design's own is among them at its full strength, each has its words,
    /// and a file somebody spoiled still leaves the design's own.
    /// Seen red 2026-12-23 with the level "full" renamed: "no words for graphics.effects_choice.whole".
    #[test]
    fn the_shipped_levels_read_and_full_is_always_there() {
        let shipped = parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/effect_levels.json"))).expect("the shipped levels");
        assert_eq!(shipped.iter().find(|l| l.id == DEFAULT_LEVEL), Some(&full()));
        assert!(shipped.iter().any(|l| l.amount < 1.0 && !l.soft_edges && !l.bends && l.lamps < full().lamps && l.water < 1.0), "one for a weaker card");
        for l in &shipped {
            for key in [format!("graphics.effects_choice.{}", l.id), format!("graphics.effects_says.{}", l.id)] {
                assert!(humanity_core::words::known(&key).is_some(), "no words for {key}");
            }
        }
        let odd = parse(r#"{"levels":[{"id":"mine","amount":7.5,"soft_edges":true,"bends":false,"lamps":3,"water":0.5,"water_cell_m":9.0}]}"#).expect("reads");
        assert_eq!(odd, [Level { id: "mine".into(), amount: 1.0, soft_edges: true, bends: false, lamps: 3, water: 0.5, water_cell_m: 0.2 }, full()]);
        assert!(parse("{}").is_err() && parse("levels").is_err());
    }
}
