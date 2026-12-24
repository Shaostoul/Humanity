//! THE LOOK OF THE PICTURE (colour grading, 2026-12-23; docs/design/picture-looks.md): how the finished frame is
//! shown, as a photographer finishes a picture. A colour for its dark parts and one for its bright ones, the
//! contrast, and how strong its colours are. Off ("natural") until a person picks one.
//!
//! It works on LIGHT, in the present pass just before the one tone curve (assets/shaders/present.wgsl `looked`), so
//! a lamp still goes to white through the curve and a brighter display would show the same look. Only the picture a
//! person looks at has it, the window and its screenshots: a camera's screen inside the world would get it twice.
//!
//! The looks are data/lighting/picture_looks.ron: anyone can add one with a text editor. What turns the picture into a
//! drawing, a painting or an old film is another setting (effect_looks.rs), laid on after this one.

use std::sync::{Arc, RwLock};

use humanity_core::embedded_data::load_data_or_embedded;
use serde::Deserialize;

use super::Renderer;

/// The data file, under the data folder.
pub const FILE: &str = "lighting/picture_looks.ron";
/// The look that changes nothing: always there, and what a new player has.
pub const NATURAL: &str = "natural";
/// How much of the look is laid on, with the setting where it starts.
pub const DEFAULT_STRENGTH: f32 = 1.0;
/// Middle grey, which the contrast turns about, in the scene's light (white paper in the noon Sun is 0.8).
const MIDDLE: f32 = 0.18;
/// How the eye weighs red, green and blue (ITU-R BT.709).
const WEIGHTS: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// One look of the file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    pub id: String,
    /// What it is called, for a look somebody added; the shipped ones' names are in the language files.
    #[serde(default)]
    pub name: Option<String>,
    pub dark: (f32, f32, f32),
    pub bright: (f32, f32, f32),
    pub contrast: f32,
    pub colour: f32,
}

/// The present pass's rows (present.wgsl `Look`).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct Rows {
    /// rgb: what the dark parts are multiplied by; w: the contrast.
    dark: [f32; 4],
    /// rgb: the bright parts; w: how strong the colours are.
    bright: [f32; 4],
    /// x: how much of it is laid on, 0 to leave the picture as it is.
    lay: [f32; 4],
}

impl Rows {
    /// The picture as it is.
    pub(super) const NONE: Rows = Rows { dark: [1.0; 4], bright: [1.0; 4], lay: [0.0; 4] };
}

fn parse(text: &str) -> Result<Vec<Look>, String> {
    let looks: Vec<Look> = ron::from_str(text).map_err(|e| e.to_string())?;
    for (i, l) in looks.iter().enumerate() {
        let said = |what: &str| format!("look {:?}: {what}", l.id);
        if l.id.trim().is_empty() || l.id == NATURAL || looks[..i].iter().any(|o| o.id == l.id) {
            return Err(said("its id is empty, taken, or \"natural\", which is always there"));
        }
        let tints = [l.dark.0, l.dark.1, l.dark.2, l.bright.0, l.bright.1, l.bright.2];
        if !tints.iter().all(|v| (0.05..=20.0).contains(v)) {
            return Err(said("dark and bright: each colour from 0.05 to 20"));
        }
        if !(0.3..=3.0).contains(&l.contrast) || !(0.0..=3.0).contains(&l.colour) {
            return Err(said("contrast: from 0.3 to 3, colour: from 0 to 3"));
        }
    }
    Ok(looks)
}

fn read() -> Arc<Vec<Look>> {
    let looks = load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| parse(std::str::from_utf8(b).map_err(|e| e.to_string())?));
    Arc::new(looks.expect("the built-in lighting/picture_looks.ron reads (a test reads it)"))
}

static LOOKS: RwLock<Option<Arc<Vec<Look>>>> = RwLock::new(None);

/// The looks Settings offers beside "natural".
pub fn looks() -> Arc<Vec<Look>> {
    if let Some(l) = LOOKS.read().ok().and_then(|l| l.clone()) {
        return l;
    }
    let l = read();
    if let Ok(mut kept) = LOOKS.write() {
        *kept = Some(l.clone());
    }
    l
}

/// A colour that leaves a grey as bright as it was.
fn even(c: (f32, f32, f32)) -> [f32; 3] {
    let c = [c.0, c.1, c.2];
    let sum: f32 = c.iter().zip(WEIGHTS).map(|(v, w)| v * w).sum();
    c.map(|v| v / sum)
}

impl Look {
    fn rows(&self, strength: f32) -> Rows {
        let ([a, b, c], [d, e, f]) = (even(self.dark), even(self.bright));
        Rows { dark: [a, b, c, self.contrast], bright: [d, e, f, self.colour], lay: [strength, MIDDLE, 0.0, 0.0] }
    }
}

/// Which look is asked for, and how much of it.
#[derive(Debug, Clone, PartialEq)]
pub struct PictureLook {
    /// Settings > Graphics > Image.
    pub id: String,
    pub strength: f32,
    /// A rig's showcase pin; None is the setting.
    pub pin: Option<String>,
}

impl Default for PictureLook {
    fn default() -> Self {
        Self { id: NATURAL.to_string(), strength: DEFAULT_STRENGTH, pin: None }
    }
}

impl PictureLook {
    /// What the present pass is given: nothing for "natural", and for a look that is no longer in the file.
    pub(super) fn rows(&self) -> Rows {
        let id = self.pin.as_deref().unwrap_or(&self.id);
        let strength = if self.strength.is_finite() { self.strength.clamp(0.0, 1.0) } else { DEFAULT_STRENGTH };
        looks().iter().find(|l| l.id == id && strength > 0.0).map_or(Rows::NONE, |l| l.rows(strength))
    }
}

impl Renderer {
    /// Read the file again (a save to it, engine/hot_reload_gates.rs).
    pub fn reread_picture_looks(&self) {
        let l = read();
        log::info!("{FILE}: {} looks", l.len());
        if let Ok(mut kept) = LOOKS.write() {
            *kept = Some(l);
        }
    }

    /// Give the present pass the look for the picture about to be shown: the chosen one for the window and its
    /// screenshots, none for a view that ends up inside the picture. Written before each present is sent.
    pub(super) fn show_look(&self, for_eyes: bool) {
        self.present.set_look(&self.queue, &if for_eyes { self.picture_look.rows() } else { Rows::NONE });
    }
}

#[cfg(all(test, feature = "native"))]
mod tests {
    use super::*;

    const SHIPPED: &str = humanity_core::embedded_data::LIGHTING_PICTURE_LOOKS_RON;

    #[test]
    fn the_shipped_looks_read_and_each_has_a_name() {
        let looks = parse(SHIPPED).expect("it reads");
        for l in &looks {
            assert!(l.name.is_none(), "{}: a shipped look's name is in the language files", l.id);
            let key = format!("graphics.picture_look_choice.{}", l.id);
            assert_ne!(humanity_core::i18n::t_dyn(&key), key, "{key} has no words");
        }
        let with = |a: &str, b: &str| parse(&SHIPPED.replacen(a, b, 1)).unwrap_err();
        assert!(with("id: \"cool\"", "id: \"warm\"").contains("taken"));
        assert!(with("id: \"cool\"", "id: \"natural\"").contains("always there"));
        assert!(with("contrast: 0.85", "contrast: 0.0").contains("contrast"));
        assert!(with("(0.93,", "(-1.0,").contains("dark and bright"));
    }

    #[test]
    fn natural_and_a_look_that_is_gone_change_nothing() {
        let mut p = PictureLook::default();
        assert_eq!(p.rows(), Rows::NONE, "a new player's picture is as it is");
        p.id = "warm".into();
        assert_ne!(p.rows(), Rows::NONE);
        p.strength = 0.0;
        assert_eq!(p.rows(), Rows::NONE);
        (p.strength, p.id) = (1.0, "somebody's own, deleted since".into());
        assert_eq!(p.rows(), Rows::NONE);
        p.pin = Some("soft".into());
        assert_ne!(p.rows(), Rows::NONE, "a rig's pin is over the setting");
    }

    #[test]
    fn a_colour_leaves_a_grey_as_bright_as_it_was() {
        for c in [(1.08, 1.0, 0.88), (2.0, 2.0, 2.0), (0.92, 1.02, 1.06)] {
            let e = even(c);
            let bright: f32 = e.iter().zip(WEIGHTS).map(|(v, w)| v * w).sum();
            assert!((bright - 1.0).abs() < 1e-6, "{e:?}");
        }
        assert_eq!(even((2.0, 2.0, 2.0)), [1.0; 3]);
    }
}
