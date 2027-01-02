//! PATTERNS ON WHAT PEOPLE WEAR (2027-01-01, docs/design/bodies-from-bones.md, "Patterns on cloth"). Swimwear is made of a pattern of
//! data/patterns/ (`humanity_core::patterns`). Its picture is painted here, on this computer, on a thread of its own, once for everybody near who
//! wears the same; it then lies in a slot like any garment's picture (engine/animation.rs, `garment_texture`) and costs a frame what that costs.
//! Until it is there one sees what was worn before it, or cloth of its first color. From far away it is one color, the picture's mean.
//!
//! What it costs: nothing per frame beside the slot's memory, 2.7 MB at 1024 dots a side and 11 MB at 2048, and the painting, once.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

use humanity_animation::LookLibrary;
use humanity_art::cloth::{front, mean, Painter, Plan, Signs};
use humanity_core::embedded_data::load_data_or_embedded;
use humanity_core::patterns::{light_of, Pattern, Worn, PATTERNS, PLAIN};

use crate::engine::animation::FigureKey;
use crate::engine::look_textures::Loaded;
use crate::gui::characters::PatternChoice;
use crate::renderer::texture_pool::{SlotClass, MIP_MIN_PX};

/// The pictures' places among the garments' (`GarmentTex`) begin here, past every garment.
const FIRST: usize = 1 << 24;
/// So many different ones at once. Whoever wears one more is seen in its mean color.
const MOST: usize = 24;
/// A picture is at most so many dots wide and high: finer than that no thread of it would show.
const MOST_PX: u32 = 2048;
/// A picture on the page, dots a side: two for each point of the screen, and sharp on a large one.
const TILE_PX: usize = 96;
/// As many far colors as are remembered.
const MOST_MEANS: usize = 64;

/// A picture: of which garment, in what.
struct Row {
    g: usize,
    worn: Worn,
    /// The files it was painted from (`WornPatterns::version`).
    version: u32,
    /// When somebody near last wore it.
    used: f32,
}

#[derive(Default)]
pub(crate) struct WornPatterns {
    files: HashMap<String, Option<Arc<Pattern>>>,
    signs: Option<Arc<Signs>>,
    plans: HashMap<usize, Option<Arc<Plan>>>,
    rows: Vec<Row>,
    /// Which one somebody is seen in.
    shown: HashMap<FigureKey, usize>,
    /// Which one is being painted for somebody: one at a time, so that a slider pulled along paints no hundred pictures.
    coming: HashMap<FigureKey, usize>,
    means: Vec<(Worn, [f32; 3])>,
    version: u32,
    offer: Option<Offer>,
}

/// What the page shows to choose from.
struct Offer {
    /// Of which garment and files.
    of: (usize, u32),
    /// None until all were painted once.
    there_are: Option<Arc<Vec<PatternChoice>>>,
    /// Where the next pictures come from while they are painted.
    coming: Option<Receiver<Vec<PatternChoice>>>,
}

/// A picture to paint, and where it goes.
#[derive(Clone)]
pub(crate) struct Job {
    pub key: usize,
    pattern: Arc<Pattern>,
    worn: Worn,
    plan: Arc<Plan>,
    signs: Arc<Signs>,
}

/// What somebody is to be seen in.
pub(crate) struct Asked {
    pub job: Job,
    /// Its place held another picture, which nobody near wears.
    pub anew: bool,
    /// What they are seen in until it is there.
    pub before: Option<usize>,
}

impl WornPatterns {
    /// A file changed: everything is painted again, and what is seen stays until then.
    pub fn read_again(&mut self) {
        self.files.clear();
        self.signs = None;
        self.plans.clear();
        self.means.clear();
        self.version += 1;
    }

    /// The garments are others now, and so are their pictures' places.
    pub fn clear(&mut self) {
        *self = Self { version: self.version + 1, ..Self::default() };
    }

    /// Only who is still about is remembered.
    pub fn keep(&mut self, about: impl Fn(&FigureKey) -> bool) {
        self.shown.retain(|who, _| about(who));
        self.coming.retain(|who, _| about(who));
    }

    fn pattern(&mut self, data_dir: &Path, name: &str) -> Option<Arc<Pattern>> {
        if let Some(had) = self.files.get(name) {
            return had.clone();
        }
        let read = Pattern::named(data_dir, name).map_err(|e| log::warn!("Patterns: {e}")).ok().map(Arc::new);
        self.files.insert(name.to_string(), read.clone());
        read
    }

    fn signs(&mut self, data_dir: &Path) -> Option<Arc<Signs>> {
        if self.signs.is_none() {
            let text = |file: &str| load_data_or_embedded(data_dir, file, |b| String::from_utf8(b.to_vec()).map_err(|e| e.to_string()));
            let read = text("art/sewn_letters.ron").and_then(|l| Signs::read(&l, &text("art/signs.ron")?));
            self.signs = read.map_err(|e| log::warn!("Patterns: data/art/{e}")).ok().map(Arc::new);
        }
        self.signs.clone()
    }

    /// How a garment's cloth lies flat; None: it is not made of a pattern.
    fn plan(&mut self, data_dir: &Path, look: &LookLibrary, g: usize) -> Option<Arc<Plan>> {
        self.plans
            .entry(g)
            .or_insert_with(|| {
                let def = look.garments.get(g).map(|x| &x.def).filter(|d| d.tags.iter().any(|t| t == "skin_tight"))?;
                let file = crate::engine::animation::resolve_model(data_dir, &format!("{}.plan.ron", def.file.strip_suffix(".bin")?));
                let read = std::fs::read_to_string(&file).map_err(|e| e.to_string()).and_then(|t| Plan::read(&t));
                read.map_err(|e| log::warn!("Patterns: {}: {e}", file.display())).ok().map(Arc::new)
            })
            .clone()
    }

    /// The color somebody's pattern is from far away.
    pub fn afar(&mut self, data_dir: &Path, look: &LookLibrary, worn: &Worn) -> [f32; 3] {
        if let Some((_, color)) = self.means.iter().find(|(w, _)| w == worn).filter(|_| humanity_core::reuse::enabled()) {
            return *color;
        }
        let first = worn.colors.first().and_then(|c| light_of(c));
        let Some(pattern) = self.pattern(data_dir, &worn.pattern) else { return first.unwrap_or([0.1; 3]) };
        let ground = light_of(&pattern.dyed(&worn.colors).ground.color).unwrap_or([0.1; 3]);
        // (Plain cloth has the color one chose: the garment's own picture has its hem already.)
        let color = if worn.pattern == PLAIN {
            ground
        } else {
            let g = (0..look.garments.len()).find(|&g| self.plan(data_dir, look, g).is_some());
            match g.and_then(|g| self.plan(data_dir, look, g)).zip(self.signs(data_dir)) {
                Some((plan, signs)) => mean(&pattern, worn, &plan, &signs),
                None => ground,
            }
        };
        if self.means.len() >= MOST_MEANS {
            self.means.remove(0);
        }
        self.means.push((worn.clone(), color));
        color
    }

    /// EVERY PATTERN CLOTH CAN BE MADE OF, on the garment this body wears, for the page that asks: painted once on a thread of its own, and again when
    /// a file or the body changes. One that is in `worn` is shown as it is worn there, and painted again when that changes, one picture after the
    /// other, so that a slider pulled along paints no hundred. None: nothing new.
    pub fn choices(&mut self, data_dir: &Path, look: &LookLibrary, body: &str, worn: &BTreeMap<String, Worn>) -> Option<Arc<Vec<PatternChoice>>> {
        let made_of = |x: &humanity_animation::look::Garment, of: &str| x.def.tags.iter().any(|t| t == of);
        let g = look.garments.iter().position(|x| made_of(x, "skin_tight") && made_of(x, body)).or_else(|| look.garments.iter().position(|x| made_of(x, "skin_tight")))?;
        let of = (g, self.version);
        let mut offer = self.offer.take().filter(|o| o.of == of).unwrap_or(Offer { of, there_are: None, coming: None });
        let painted = offer.coming.as_ref().and_then(|rx| rx.try_recv().ok());
        let news = painted.is_some();
        if let Some(painted) = painted {
            offer.coming = None;
            match &mut offer.there_are {
                None => offer.there_are = Some(Arc::new(painted)),
                Some(all) => {
                    let all = Arc::make_mut(all);
                    for new in painted {
                        if let Some(old) = all.iter_mut().find(|c| c.name == new.name) {
                            *old = new;
                        }
                    }
                }
            }
        }
        // All of them at first, then those that are worn otherwise than they are shown.
        let others: Option<Vec<String>> = offer.there_are.as_ref().map(|all| all.iter().filter(|c| worn.get(&c.name).is_some_and(|w| *w != c.shown)).map(|c| c.name.clone()).collect());
        if offer.coming.is_none() && others.as_ref().is_none_or(|o| !o.is_empty()) {
            offer.coming = self.paint_choices(data_dir, look, g, others, worn.clone());
        }
        let there_are = offer.there_are.clone().filter(|_| news);
        self.offer = Some(offer);
        there_are
    }

    /// Paints these patterns' pictures for the page, or all there are, on a thread of its own.
    fn paint_choices(&mut self, data_dir: &Path, look: &LookLibrary, g: usize, which: Option<Vec<String>>, worn: BTreeMap<String, Worn>) -> Option<Receiver<Vec<PatternChoice>>> {
        let (plan, signs) = (self.plan(data_dir, look, g)?, self.signs(data_dir)?);
        let (tx, rx) = channel();
        let dir = data_dir.to_path_buf();
        let paint = move || {
            let one = |name: String| {
                let pattern = Pattern::named(&dir, &name).ok()?;
                let shown = worn.get(&name).cloned().unwrap_or_else(|| Worn { pattern: name.clone(), ..Worn::default() });
                let (wide, dots) = front(&pattern, &shown, &plan, &signs, TILE_PX);
                let bytes: Vec<u8> = dots.into_iter().flatten().collect();
                let picture = Arc::new(egui::ColorImage::from_rgba_unmultiplied([wide, bytes.len() / 4 / wide], &bytes));
                Some(PatternChoice { colors: pattern.palette.clone(), repeats: pattern.repeats(), picture, shown, name })
            };
            let _ = tx.send(which.unwrap_or_else(|| Pattern::for_cloth(&dir)).into_iter().filter_map(one).collect());
        };
        std::thread::Builder::new().name("patterns-to-choose".into()).spawn(paint).map_err(|e| log::warn!("Patterns: {e}")).ok()?;
        Some(rx)
    }

    /// The picture `who` is to be seen in, wearing garment `g` of `worn`. None: it is none of ours, or as many as there can be are worn.
    /// `busy`: is that one still being painted, or waiting for its slot?
    pub fn ask(&mut self, data_dir: &Path, look: &LookLibrary, who: FigureKey, g: usize, worn: &Worn, clock: f32, busy: impl Fn(usize) -> bool) -> Option<Asked> {
        let plan = self.plan(data_dir, look, g)?;
        let before = self.shown.get(&who).copied().filter(|&r| self.rows[r].g == g && worn.pattern != PLAIN);
        let mut anew = false;
        let have = self.rows.iter().position(|r| r.g == g && r.version == self.version && r.worn == *worn);
        // One thing at a time: what is being painted for them is finished first.
        let coming = self.coming.get(&who).copied().filter(|&r| self.rows[r].g == g && busy(FIRST + r));
        let at = match have.or(coming) {
            Some(at) => at,
            None => {
                let row = Row { g, worn: worn.clone(), version: self.version, used: clock };
                if self.rows.len() < MOST {
                    self.rows.push(row);
                    self.rows.len() - 1
                } else {
                    let free = |r: &usize| !self.shown.values().any(|s| s == r) && !busy(FIRST + r);
                    let at = (0..self.rows.len()).filter(free).min_by(|&a, &b| self.rows[a].used.total_cmp(&self.rows[b].used))?;
                    self.rows[at] = row;
                    anew = true;
                    at
                }
            }
        };
        self.coming.insert(who, at);
        self.rows[at].used = clock;
        let worn = self.rows[at].worn.clone();
        let job = Job { key: FIRST + at, pattern: self.pattern(data_dir, &worn.pattern)?, worn, plan, signs: self.signs(data_dir)? };
        Some(Asked { job, anew, before: before.map(|r| FIRST + r) })
    }

    /// `who` is seen in it now. What they were seen in before, if nobody else is, so that its slot is free at once.
    pub fn seen_in(&mut self, who: FigureKey, key: usize) -> Option<usize> {
        let at = key.checked_sub(FIRST)?;
        let old = self.shown.insert(who, at).filter(|&r| r != at)?;
        (!self.shown.values().any(|&r| r == old)).then_some(FIRST + old)
    }
}

impl Job {
    pub fn says(&self) -> String {
        format!("{} on {}", self.worn.pattern, self.plan.of)
    }

    /// The picture as a slot of `px` dots a side holds it, with its smaller sizes: the cloth on the left, and on the right its sheen, the same
    /// everywhere, as the garments' own makers write them (scripts/gen-swimwear.js).
    pub fn paint(&self, px: u32, compressed: bool) -> Loaded {
        let class = SlotClass::for_half(px.min(MOST_PX), compressed);
        let side = class.height as usize;
        let painter = Painter::new(&self.pattern, &self.worn, &self.plan, &self.signs, side);
        // (Half the cores and at most four: a person's other programs and the frame go on.)
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get() / 2).clamp(1, 4);
        let part = side.div_ceil(cores);
        let mut light: Vec<[f32; 3]> = std::thread::scope(|s| {
            let parts: Vec<_> = (0..cores).map(|k| (k * part, ((k + 1) * part).min(side))).filter(|(a, b)| a < b).map(|(a, b)| s.spawn({ let painter = &painter; move || painter.rows(a, b) })).collect();
            parts.into_iter().flat_map(|p| p.join().unwrap_or_default()).collect()
        });
        light.resize(side * side, [0.1; 3]);
        let shade = Shade::new();
        let mut levels = Vec::with_capacity(class.levels as usize);
        let mut side = side;
        for level in 0..class.levels {
            if level > 0 {
                let (was, half) = (side, side / 2);
                light = (0..half * half).map(|i| (i % half * 2, i / half * 2)).map(|(x, y)| std::array::from_fn(|k| (light[y * was + x][k] + light[y * was + x + 1][k] + light[(y + 1) * was + x][k] + light[(y + 1) * was + x + 1][k]) * 0.25)).collect();
                side = half;
            }
            let dots: Vec<[u8; 3]> = light.iter().map(|c| c.map(|x| shade.of(x))).collect();
            levels.push(if compressed { blocks(&dots, side, cores) } else { plain(&dots, side) });
        }
        debug_assert!(side as u32 >= MIP_MIN_PX);
        Loaded { class, levels }
    }
}

/// Cloth's sheen, roughness and what light comes through, as the right half of its garment's own picture has them.
const SHEEN: [u8; 3] = [241, 206, 56];

fn blocks(dots: &[[u8; 3]], side: usize, cores: usize) -> Vec<u8> {
    let sheen = crate::renderer::bc7::encode_block(&[SHEEN; 16]);
    let across = side / 4;
    let row = |by: usize| -> Vec<u8> {
        let mut out = Vec::with_capacity(across * 32);
        for bx in 0..across {
            let block: [[u8; 3]; 16] = std::array::from_fn(|i| dots[(by * 4 + i / 4) * side + bx * 4 + i % 4]);
            out.extend(crate::renderer::bc7::encode_block(&block));
        }
        (0..across).for_each(|_| out.extend(sheen));
        out
    };
    let part = across.div_ceil(cores);
    std::thread::scope(|s| {
        let parts: Vec<_> = (0..cores).map(|k| (k * part).min(across)..((k + 1) * part).min(across)).map(|rows| s.spawn({ let row = &row; move || rows.flat_map(row).collect::<Vec<u8>>() })).collect();
        parts.into_iter().flat_map(|p| p.join().unwrap_or_default()).collect()
    })
}

fn plain(dots: &[[u8; 3]], side: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(side * side * 8);
    for row in dots.chunks_exact(side) {
        row.iter().for_each(|[r, g, b]| out.extend([*r, *g, *b, 255]));
        (0..side).for_each(|_| out.extend([SHEEN[0], SHEEN[1], SHEEN[2], 255]));
    }
    out
}

/// Light as a picture's bytes, by a table: a picture has millions.
struct Shade(Vec<u8>);

impl Shade {
    fn new() -> Self {
        Self((0..=65_535u32).map(|i| { let v = i as f32 / 65_535.0; ((if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) * 255.0).round() as u8 }).collect())
    }

    fn of(&self, x: f32) -> u8 {
        self.0[(x.clamp(0.0, 1.0) * 65_535.0) as usize]
    }
}

/// Is this file one of those patterns on cloth are made of?
pub(crate) fn is_ours(changed: &str) -> bool {
    let at = changed.replace('\\', "/");
    at.contains(&format!("{PATTERNS}/")) || at.ends_with("art/sewn_letters.ron") || at.ends_with("art/signs.ron")
}

#[cfg(test)]
#[path = "worn_patterns_tests.rs"]
mod tests;
