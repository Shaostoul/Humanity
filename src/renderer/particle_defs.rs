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
#[serde(default, deny_unknown_fields)]
struct EmitterDefRon {
    spawn_rate: f32,
    burst: usize,
    lifetime_min: f32,
    lifetime_max: f32,
    speed_min: f32,
    speed_max: f32,
    direction: (f32, f32, f32),
    spread_angle_deg: f32,
    spawn_radius: f32,
    gravity: (f32, f32, f32),
    drag: f32,
    swirl: f32,
    swirl_m: f32,
    bounce: f32,
    size: Vec<f32>,
    color: Vec<(f32, f32, f32, f32)>,
    emissive: f32,
    covers: f32,
    picture: String,
    spin: f32,
    soft_m: f32,
    streak_stretch: f32,
}

impl Default for EmitterDefRon {
    fn default() -> Self {
        let d = EmitterDef::default();
        Self {
            spawn_rate: d.spawn_rate,
            burst: d.burst,
            lifetime_min: d.lifetime_min,
            lifetime_max: d.lifetime_max,
            speed_min: d.speed_min,
            speed_max: d.speed_max,
            direction: d.direction.into(),
            spread_angle_deg: d.spread_angle_deg,
            spawn_radius: d.spawn_radius,
            gravity: d.gravity.into(),
            drag: d.drag,
            swirl: d.swirl,
            swirl_m: d.swirl_m,
            bounce: d.bounce,
            size: d.size,
            color: d.color.into_iter().map(Into::into).collect(),
            emissive: d.emissive,
            covers: d.covers,
            picture: d.picture,
            spin: d.spin,
            soft_m: d.soft_m,
            streak_stretch: d.streak_stretch,
        }
    }
}

impl EmitterDefRon {
    fn into_def(self) -> EmitterDef {
        EmitterDef {
            spawn_rate: self.spawn_rate,
            burst: self.burst,
            lifetime_min: self.lifetime_min,
            lifetime_max: self.lifetime_max,
            speed_min: self.speed_min,
            speed_max: self.speed_max,
            direction: self.direction.into(),
            spread_angle_deg: self.spread_angle_deg,
            spawn_radius: self.spawn_radius,
            gravity: self.gravity.into(),
            drag: self.drag,
            swirl: self.swirl,
            swirl_m: self.swirl_m,
            bounce: self.bounce,
            size: self.size,
            color: self.color.into_iter().map(Into::into).collect(),
            emissive: self.emissive,
            covers: self.covers,
            picture: self.picture,
            spin: self.spin,
            soft_m: self.soft_m,
            streak_stretch: self.streak_stretch,
        }
    }
}

/// What one particle effect is (a row of `data/particles.ron`, whose header says each in words).
#[derive(Clone, Debug, PartialEq)]
pub struct EmitterDef {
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
    /// Particles start anywhere inside this distance of the emitter (v0.966: area effects like
    /// drifting leaves and space dust need a volume, not a point). 0 = a point.
    pub spawn_radius: f32,
    pub gravity: Vec3,
    /// How fast the air slows them, a part of their speed each second.
    pub drag: f32,
    /// How hard moving air swirls them (m/s2), and how big its eddies are (metres).
    pub swirl: f32,
    pub swirl_m: f32,
    /// How much of its speed one keeps when it hits the floor under its effect. 0 = it ends there.
    pub bounce: f32,
    /// How big, and in what colour, through a particle's life: any number of steps, evenly spaced.
    pub size: Vec<f32>,
    pub color: Vec<[f32; 4]>,
    pub emissive: f32,
    /// How much it hides what is behind it: 1 smoke, 0 only adds light, a flame in between.
    pub covers: f32,
    /// Its picture, by the name of a file in `data/effects/pictures/`; empty is a soft dot.
    pub picture: String,
    /// Turns a second, at most, either way. 0 = its picture stays upright.
    pub spin: f32,
    /// How far from a wall it starts to fade into it, metres. 0 = cut along a line.
    pub soft_m: f32,
    /// Motion-blur streak length in SECONDS of travel (v0.1036): each particle's quad stretches
    /// along its velocity by v * this. 0 = a round sprite; rain uses ~0.035 s so 12 m/s drops draw
    /// as ~40 cm streaks while snow stays a drifting flake.
    pub streak_stretch: f32,
}

impl EmitterDef {
    /// How many of its particles are in the air at a time, near enough: what a steady stream keeps
    /// up, or one burst.
    pub fn at_once(&self) -> usize {
        let (least, most) = self.life();
        if self.burst > 0 { self.burst } else { (self.spawn_rate * (least + most) * 0.5).round() as usize }
    }

    /// The shortest and the longest that one of its particles lives, seconds. A big one lives a third of a second
    /// at least, whatever its row says: coming and going faster, it would flicker (flash_guard.rs).
    pub fn life(&self) -> (f32, f32) {
        let least = if self.size.iter().any(|s| *s > 0.5) { 1.0 / super::flash_guard::MOST_PAST } else { 0.0 };
        (self.lifetime_min.max(least), self.lifetime_max.max(least))
    }

    /// How brightly one of its particles shines at its brightest.
    pub fn glow(&self) -> f32 {
        self.emissive * self.color.iter().map(|c| c[0].max(c[1]).max(c[2]) * c[3]).fold(0.0, f32::max)
    }
}

impl Default for EmitterDef {
    fn default() -> Self {
        Self {
            spawn_rate: 20.0,
            burst: 0,
            lifetime_min: 0.5,
            lifetime_max: 1.5,
            speed_min: 1.0,
            speed_max: 2.0,
            direction: Vec3::Y,
            spread_angle_deg: 30.0,
            spawn_radius: 0.0,
            gravity: Vec3::ZERO,
            drag: 0.0,
            swirl: 0.0,
            swirl_m: 0.5,
            bounce: 0.0,
            size: vec![0.05, 0.01],
            color: vec![[1.0, 1.0, 1.0, 1.0], [1.0, 1.0, 1.0, 0.0]],
            emissive: 0.0,
            covers: 1.0,
            picture: String::new(),
            spin: 0.0,
            soft_m: 0.0,
            streak_stretch: 0.0,
        }
    }
}

/// A number as the file writes one: at most four decimals, and always with a point.
fn num(v: f32) -> String {
    let s = format!("{v:.4}");
    let s = s.trim_end_matches('0');
    if s.ends_with('.') { format!("{s}0") } else { s.to_string() }
}

fn list(v: impl Iterator<Item = String>) -> String {
    format!("[{}]", v.collect::<Vec<_>>().join(", "))
}

fn tuple(v: &[f32]) -> String {
    format!("({})", v.iter().map(|x| num(*x)).collect::<Vec<_>>().join(", "))
}

impl EmitterDef {
    /// Every field of the row as the file writes it, in the file's order.
    fn fields(&self) -> Vec<(&'static str, String)> {
        vec![
            ("spawn_rate", num(self.spawn_rate)),
            ("burst", self.burst.to_string()),
            ("lifetime_min", num(self.lifetime_min)),
            ("lifetime_max", num(self.lifetime_max)),
            ("speed_min", num(self.speed_min)),
            ("speed_max", num(self.speed_max)),
            ("direction", tuple(&self.direction.to_array())),
            ("spread_angle_deg", num(self.spread_angle_deg)),
            ("spawn_radius", num(self.spawn_radius)),
            ("gravity", tuple(&self.gravity.to_array())),
            ("drag", num(self.drag)),
            ("swirl", num(self.swirl)),
            ("swirl_m", num(self.swirl_m)),
            ("bounce", num(self.bounce)),
            ("size", list(self.size.iter().map(|s| num(*s)))),
            ("color", list(self.color.iter().map(|c| tuple(c)))),
            ("emissive", num(self.emissive)),
            ("covers", num(self.covers)),
            ("picture", format!("{:?}", self.picture)),
            ("spin", num(self.spin)),
            ("soft_m", num(self.soft_m)),
            ("streak_stretch", num(self.streak_stretch)),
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
        self.lifetime_min = ok(self.lifetime_min, 0.01, 600.0);
        self.lifetime_max = ok(self.lifetime_max, self.lifetime_min, 600.0);
        self.burst = self.burst.min(MOST_AT_ONCE / 2);
        self.spawn_rate = ok(self.spawn_rate, 0.0, MOST_AT_ONCE as f32 / self.lifetime_max);
        self.speed_min = ok(self.speed_min, 0.0, 1000.0);
        self.speed_max = ok(self.speed_max, self.speed_min, 1000.0);
        self.spread_angle_deg = ok(self.spread_angle_deg, 0.0, 180.0);
        self.spawn_radius = ok(self.spawn_radius, 0.0, 1000.0);
        self.drag = ok(self.drag, 0.0, 100.0);
        self.swirl = ok(self.swirl, 0.0, 1000.0);
        self.swirl_m = ok(self.swirl_m, 0.01, 1000.0);
        self.bounce = ok(self.bounce, 0.0, 1.0);
        self.emissive = ok(self.emissive, 0.0, 100.0);
        self.covers = ok(self.covers, 0.0, 1.0);
        self.spin = ok(self.spin, 0.0, 100.0);
        self.soft_m = ok(self.soft_m, 0.0, 100.0);
        self.streak_stretch = ok(self.streak_stretch, 0.0, 10.0);
        for v in [&mut self.direction, &mut self.gravity] {
            *v = v.map(|c| ok(c.abs(), 0.0, 1000.0) * c.signum());
        }
        // A list with nothing in it is nothing to draw: one step of nothing says so.
        self.size.iter_mut().for_each(|s| *s = ok(*s, 0.0, 100.0));
        self.color.iter_mut().flatten().for_each(|c| *c = ok(*c, 0.0, 100.0));
        if self.size.is_empty() {
            self.size.push(0.0);
        }
        if self.color.is_empty() {
            self.color.push([0.0; 4]);
        }
        self
    }
}

/// The most particles one row may have in the air at once. Rain at its heaviest slider asks for 100
/// times its row (`Emitter::rate_scale`) on top of this, and gets what the pool has left.
const MOST_AT_ONCE: usize = 100_000;

/// Read the whole file's text into rows.
fn parse(text: &str) -> Result<BTreeMap<String, EmitterDef>, String> {
    let rows: BTreeMap<String, EmitterDefRon> = humanity_core::data_parse::parse_ron(text.as_bytes())?;
    if rows.is_empty() {
        return Err("it holds no effects".into());
    }
    Ok(rows.into_iter().map(|(id, r)| (id, r.into_def().sane())).collect())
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
