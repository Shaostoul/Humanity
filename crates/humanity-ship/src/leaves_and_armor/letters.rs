//! `data/ship/letters.ron`: the letters of the ship's name on its hull, as strokes of a broad brush.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::Checked;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Letters {
    /// In heights of a letter, as all of it.
    pub broad: f32,
    pub next: f32,
    pub strokes: BTreeMap<char, Vec<Vec<(f32, f32)>>>,
}

impl Letters {
    /// A line of text as straight strokes, each from one place to the next, and for each of its letters the first of its strokes and
    /// how many it has. A letter there is none of, and a space, has none.
    pub fn line(&self, text: &str) -> (Vec<[f32; 4]>, Vec<(u32, u32)>) {
        let (mut strokes, mut letters) = (Vec::new(), Vec::new());
        for c in text.chars() {
            let first = strokes.len() as u32;
            for s in self.strokes.get(&c.to_ascii_uppercase()).into_iter().flatten() {
                strokes.extend(s.windows(2).map(|w| [w[0].0, w[0].1, w[1].0, w[1].1]));
            }
            letters.push((first, strokes.len() as u32 - first));
        }
        (strokes, letters)
    }
}

impl Checked for Letters {
    fn check(&self) -> Result<(), String> {
        if !(self.broad > 0.0 && self.next > 0.0) {
            return Err("broad and next must be more than 0".into());
        }
        if let Some((c, _)) = self.strokes.iter().find(|(_, s)| s.iter().any(|s| s.len() < 2 || s.iter().any(|p| !(-0.5..=1.5).contains(&p.0) || !(-0.5..=1.5).contains(&p.1)))) {
            return Err(format!("every stroke of '{c}' needs two places or more, none farther than half a letter outside it"));
        }
        Ok(())
    }
}
