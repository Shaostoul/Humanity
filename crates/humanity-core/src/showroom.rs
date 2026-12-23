//! Character-select showroom data (v0.441): the backdrops you can preview your avatar
//! against. Pure data (serde); the showroom render + camera live in `lib.rs` (native) and
//! the panel in `gui::pages::showroom`.

use serde::Deserialize;
use std::path::Path;

/// One showroom backdrop: a ground tint + ambient level the avatar is previewed against.
#[derive(Debug, Clone, Deserialize)]
pub struct Backdrop {
    pub id: String,
    pub name: String,
    /// Linear RGB of the ground (disc, or planet sphere) under the avatar.
    pub ground: (f32, f32, f32),
    /// Ambient light level 0..1 (brightens the avatar).
    pub ambient: f32,
    /// If true, the avatar stands on a planet SPHERE (a body like Earth/Mars/the Moon)
    /// rather than a flat ground disc. v0.449. serde-default so old data parses.
    #[serde(default)]
    pub sphere: bool,
}

/// Load the backdrop list from `data/showroom/backdrops.ron`, or the copy built into the exe when
/// the file is absent or does not read. A list with none in it gives a single neutral one, so the
/// showroom always has at least one.
pub fn load_backdrops(data_dir: &Path) -> Vec<Backdrop> {
    match crate::embedded_data::load_data_or_embedded(data_dir, "showroom/backdrops.ron", crate::data_parse::parse_ron::<Vec<Backdrop>>) {
        Ok(v) if !v.is_empty() => v,
        _ => fallback(),
    }
}

fn fallback() -> Vec<Backdrop> {
    vec![Backdrop { id: "space".into(), name: "Floating in space".into(), ground: (0.05, 0.05, 0.08), ambient: 0.3, sphere: false }]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_shipped_backdrops() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let b = load_backdrops(&dir);
        assert!(b.len() >= 5, "shipped backdrops should parse, got {}", b.len());
        assert!(b.iter().any(|x| x.id == "mars"), "mars backdrop present");
    }
}
