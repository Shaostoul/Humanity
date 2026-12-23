//! What each particle effect is: the rows of `data/particles.ron`, read live and saved back.
//!
//! Split out of `particles.rs` on 2026-12-22 (docs/design/visual-effects.md, section 3a), when the
//! file stopped being read once at startup. Three copies of a row can differ, and each has a job:
//!
//! - the FILE's row, as it was last read (`EffectDefs::file`);
//! - the LIVE row, which every emitter runs on (`EffectDefs::get`). It is the file's row until
//!   someone moves a slider at an effect's stand on the street, and the change is then on screen the
//!   same frame, everywhere the effect plays;
//! - an emitter's OWN row (`particles::Emitter::own`), the live row made calmer or stronger for one
//!   stand.
//!
//! `save` writes the live row into the file, only the fields that differ and with the file's notes
//! left alone (`assets/ron_edit.rs`); `put_back` throws the live changes away. When the file is saved
//! by hand while the game runs (`reload`), every row nobody is changing takes the new values, a row
//! being changed keeps the changes, and a file that does not read is refused with the old rows kept.

use std::collections::BTreeMap;
use std::path::Path;

use glam::Vec3;

/// The file, under the data folder.
pub const FILE: &str = "particles.ron";

/// One row of the file, as it is written.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(default)]
struct EmitterDefRon {
    max_particles: usize,
    spawn_rate: f32,
    burst: usize,
    lifetime_min: f32,
    lifetime_max: f32,
    speed_min: f32,
    speed_max: f32,
    direction: (f32, f32, f32),
    spread_angle_deg: f32,
    gravity: (f32, f32, f32),
    size_start: f32,
    size_end: f32,
    color_start: (f32, f32, f32, f32),
    color_end: (f32, f32, f32, f32),
    emissive: f32,
    blend_mode: String,
    spawn_radius: f32,
    streak_stretch: f32,
    shape: f32,
}

impl Default for EmitterDefRon {
    fn default() -> Self {
        let d = EmitterDef::default();
        Self {
            max_particles: d.max_particles,
            spawn_rate: d.spawn_rate,
            burst: d.burst,
            lifetime_min: d.lifetime_min,
            lifetime_max: d.lifetime_max,
            speed_min: d.speed_min,
            speed_max: d.speed_max,
            direction: d.direction.into(),
            spread_angle_deg: d.spread_angle_deg,
            gravity: d.gravity.into(),
            size_start: d.size_start,
            size_end: d.size_end,
            color_start: d.color_start.into(),
            color_end: d.color_end.into(),
            emissive: d.emissive,
            blend_mode: "alpha".into(),
            spawn_radius: d.spawn_radius,
            streak_stretch: d.streak_stretch,
            shape: d.shape,
        }
    }
}

impl EmitterDefRon {
    fn to_def(&self) -> EmitterDef {
        EmitterDef {
            max_particles: self.max_particles,
            spawn_rate: self.spawn_rate,
            burst: self.burst,
            lifetime_min: self.lifetime_min,
            lifetime_max: self.lifetime_max,
            speed_min: self.speed_min,
            speed_max: self.speed_max,
            direction: self.direction.into(),
            spread_angle_deg: self.spread_angle_deg,
            gravity: self.gravity.into(),
            size_start: self.size_start,
            size_end: self.size_end,
            color_start: self.color_start.into(),
            color_end: self.color_end.into(),
            emissive: self.emissive,
            blend_additive: self.blend_mode == "additive",
            spawn_radius: self.spawn_radius,
            streak_stretch: self.streak_stretch,
            shape: self.shape,
        }
    }
}

/// What one particle effect is (a row of `data/particles.ron`, whose header says each in words).
#[derive(Clone, Debug, PartialEq)]
pub struct EmitterDef {
    pub max_particles: usize,
    pub spawn_rate: f32,
    /// How many come out at once each time the effect goes off. 0 = a steady stream
    /// (`spawn_rate`); an explosion is a burst and nothing after it.
    pub burst: usize,
    pub lifetime_min: f32,
    pub lifetime_max: f32,
    pub speed_min: f32,
    pub speed_max: f32,
    pub direction: Vec3,
    pub spread_angle_deg: f32,
    pub gravity: Vec3,
    pub size_start: f32,
    pub size_end: f32,
    pub color_start: [f32; 4],
    pub color_end: [f32; 4],
    pub emissive: f32,
    pub blend_additive: bool,
    /// Particles start anywhere inside this distance of the emitter (v0.966: area effects like
    /// drifting leaves and space dust need a volume, not a point). 0 = a point.
    pub spawn_radius: f32,
    /// Motion-blur streak length in SECONDS of travel (v0.1036): each particle's quad stretches
    /// along its velocity by v * this. 0 = a round sprite; rain uses ~0.035 s so 12 m/s drops draw
    /// as ~40 cm streaks while snow stays a drifting flake.
    pub streak_stretch: f32,
    /// Sprite SHAPE (v0.1064): 0 = the classic soft round dot, 1 = a procedural six-fold snowflake.
    /// Operator: "Can we also do procedural snowflake designs instead of just dots? While it won't
    /// matter much for distant snow the stuff that falls real close to the screen will look
    /// beautiful." A data field rather than a magic sentinel packed into emissive, so new shapes
    /// (hail, ash, blossom) are a data edit and a shader arm.
    pub shape: f32,
}

impl Default for EmitterDef {
    fn default() -> Self {
        Self {
            max_particles: 100,
            spawn_rate: 20.0,
            burst: 0,
            lifetime_min: 0.5,
            lifetime_max: 1.5,
            speed_min: 1.0,
            speed_max: 2.0,
            direction: Vec3::Y,
            spread_angle_deg: 30.0,
            gravity: Vec3::ZERO,
            size_start: 0.05,
            size_end: 0.01,
            color_start: [1.0, 1.0, 1.0, 1.0],
            color_end: [1.0, 1.0, 1.0, 0.0],
            emissive: 0.0,
            blend_additive: false,
            spawn_radius: 0.0,
            streak_stretch: 0.0,
            shape: 0.0,
        }
    }
}

/// A number as the file writes one: at most four decimals, and always with a point.
fn num(v: f32) -> String {
    let s = format!("{v:.4}");
    let s = s.trim_end_matches('0');
    if s.ends_with('.') { format!("{s}0") } else { s.to_string() }
}

fn tuple(v: &[f32]) -> String {
    format!("({})", v.iter().map(|x| num(*x)).collect::<Vec<_>>().join(", "))
}

impl EmitterDef {
    /// Every field of the row as the file writes it, in the file's order.
    fn fields(&self) -> Vec<(&'static str, String)> {
        vec![
            ("max_particles", self.max_particles.to_string()),
            ("spawn_rate", num(self.spawn_rate)),
            ("burst", self.burst.to_string()),
            ("lifetime_min", num(self.lifetime_min)),
            ("lifetime_max", num(self.lifetime_max)),
            ("speed_min", num(self.speed_min)),
            ("speed_max", num(self.speed_max)),
            ("direction", tuple(&self.direction.to_array())),
            ("spread_angle_deg", num(self.spread_angle_deg)),
            ("gravity", tuple(&self.gravity.to_array())),
            ("size_start", num(self.size_start)),
            ("size_end", num(self.size_end)),
            ("color_start", tuple(&self.color_start)),
            ("color_end", tuple(&self.color_end)),
            ("emissive", num(self.emissive)),
            ("blend_mode", if self.blend_additive { "\"additive\"" } else { "\"alpha\"" }.to_string()),
            ("spawn_radius", num(self.spawn_radius)),
            ("streak_stretch", num(self.streak_stretch)),
            ("shape", num(self.shape)),
        ]
    }

    /// The fields of `self` that are written differently in `was`: what a save has to write.
    fn changed_from(&self, was: &EmitterDef) -> Vec<(&'static str, String)> {
        self.fields().into_iter().zip(was.fields()).filter(|(now, old)| now.1 != old.1).map(|(now, _)| now).collect()
    }

    /// The row with everything a graphics card or a clock could choke on brought back into range: a
    /// number typed wrong in Notepad must never become an endless loop or a million particles.
    fn sane(mut self) -> Self {
        let ok = |v: f32, lo: f32, hi: f32| if v.is_finite() { v.clamp(lo, hi) } else { lo };
        self.max_particles = self.max_particles.min(MOST_PARTICLES);
        self.burst = self.burst.min(self.max_particles);
        self.spawn_rate = ok(self.spawn_rate, 0.0, 1.0e6);
        self.lifetime_min = ok(self.lifetime_min, 0.01, 600.0);
        self.lifetime_max = ok(self.lifetime_max, self.lifetime_min, 600.0);
        self.speed_min = ok(self.speed_min, 0.0, 1000.0);
        self.speed_max = ok(self.speed_max, self.speed_min, 1000.0);
        self.size_start = ok(self.size_start, 0.0, 100.0);
        self.size_end = ok(self.size_end, 0.0, 100.0);
        self.emissive = ok(self.emissive, 0.0, 100.0);
        self.spawn_radius = ok(self.spawn_radius, 0.0, 1000.0);
        self
    }
}

/// The most particles one row may ask for. Rain at its heaviest slider asks for 100 times its row
/// (`Emitter::cap_scale`) on top of this.
const MOST_PARTICLES: usize = 200_000;

/// Read the whole file's text into rows.
fn parse(text: &str) -> Result<BTreeMap<String, EmitterDef>, String> {
    let rows: BTreeMap<String, EmitterDefRon> = humanity_core::data_parse::parse_ron(text.as_bytes())?;
    if rows.is_empty() {
        return Err("it holds no effects".into());
    }
    Ok(rows.into_iter().map(|(id, r)| (id, r.to_def().sane())).collect())
}

/// Every particle effect: the file's rows, and the live rows the game runs on (this file's header).
#[derive(Default)]
pub struct EffectDefs {
    live: BTreeMap<String, EmitterDef>,
    file: BTreeMap<String, EmitterDef>,
    /// Goes up whenever a live row may have changed, so what was worked out from one (a stand's
    /// calmer copy) knows to work it out again.
    version: u64,
}

impl EffectDefs {
    /// Read the file at startup, or the copy built into the exe when it does not read.
    pub fn load(&mut self, data_dir: &Path) {
        if let Ok(rows) = humanity_core::embedded_data::load_text_or_embedded(data_dir, FILE, parse) {
            log::info!("Loaded {} particle effects", rows.len());
            self.live = rows.clone();
            self.file = rows;
            self.version += 1;
        }
    }

    /// Read the file again, after it was saved while the game runs (engine/hot_reload_gates.rs).
    /// Every row nobody is changing takes the file's values; one being changed keeps the changes. A
    /// file that does not read is refused, loudly in the log, and the effects stay as they were.
    pub fn reload(&mut self, data_dir: &Path) -> Result<(), String> {
        let read = std::fs::read_to_string(data_dir.join(FILE)).map_err(|e| e.to_string()).and_then(|t| parse(&t));
        let rows = match read {
            Ok(rows) => rows,
            Err(e) => {
                log::error!("data/{FILE} was saved but cannot be read ({e}): the effects stay as they were");
                humanity_core::embedded_data::note_refused(FILE, &e);
                return Err(e);
            }
        };
        humanity_core::embedded_data::note_reads_again(FILE);
        let edited: Vec<(String, EmitterDef)> =
            self.live.iter().filter(|(id, _)| self.edited(id) && rows.contains_key(*id)).map(|(id, d)| (id.clone(), d.clone())).collect();
        self.live = rows.clone();
        self.live.extend(edited);
        self.file = rows;
        self.version += 1;
        log::info!("data/{FILE} was saved: {} particle effects read again", self.live.len());
        Ok(())
    }

    /// The live row of an effect.
    pub fn get(&self, id: &str) -> Option<&EmitterDef> {
        self.live.get(id)
    }

    /// The row as the file has it.
    pub fn in_file(&self, id: &str) -> Option<&EmitterDef> {
        self.file.get(id)
    }

    /// Every effect's id, in the alphabet's order.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.live.keys().map(String::as_str)
    }

    /// Up by one whenever a live row may have changed.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Change an effect's live row: on screen this frame, in the file only once saved.
    pub fn set(&mut self, id: &str, def: EmitterDef) {
        let def = def.sane();
        if let Some(row) = self.live.get_mut(id) {
            if *row != def {
                *row = def;
                self.version += 1;
            }
        }
    }

    /// Whether an effect's live row differs from the file's.
    pub fn edited(&self, id: &str) -> bool {
        match (self.live.get(id), self.file.get(id)) {
            (Some(live), Some(file)) => !live.changed_from(file).is_empty(),
            _ => false,
        }
    }

    /// Throw an effect's changes away: the row is the file's again.
    pub fn put_back(&mut self, id: &str) {
        if let Some(row) = self.file.get(id) {
            self.live.insert(id.to_string(), row.clone());
            self.version += 1;
        }
    }

    /// Write an effect's changes into the file, leaving every other row and every note in it as they
    /// are. The text to be written is read back as the whole file first, so a save can never leave a
    /// file the game cannot read; on any trouble the file is not touched.
    pub fn save(&mut self, data_dir: &Path, id: &str) -> Result<(), String> {
        let path = data_dir.join(FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let on_disk = parse(&text)?;
        let (Some(live), Some(was)) = (self.live.get(id), on_disk.get(id)) else {
            return Err(format!("data/{FILE} has no effect named {id}"));
        };
        let changed = live.changed_from(was);
        let out = crate::assets::ron_edit::set_map_entry_fields(&text, id, &changed).map_err(|e| e.to_string())?;
        let rows = parse(&out)?;
        if rows.get(id).is_none_or(|r| !live.changed_from(r).is_empty()) {
            return Err(format!("data/{FILE}: the changes to {id} did not read back as they were written"));
        }
        std::fs::write(&path, out).map_err(|e| format!("{}: {e}", path.display()))?;
        self.live.insert(id.to_string(), rows[id].clone());
        self.file.insert(id.to_string(), rows[id].clone());
        self.version += 1;
        Ok(())
    }
}

#[cfg(test)]
#[path = "particle_defs_tests.rs"]
mod tests;
