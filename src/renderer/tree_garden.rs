//! A GARDEN'S TREE WITH A FULL CROWN (2026-12-25, docs/design/home-grid.md section 13.7): the small fruit
//! trees and the blossoming ones of the homes, squares and greens, two or three metres tall, grown by the
//! same trunk and branches as the planet's trees (`tree_species::broadleaf`) and hung with their leaves,
//! their flowers and their fruit.
//!
//! WHAT IT REPLACES: `plant_mesh::build_plant`'s form "tree", five straight sticks with a dozen leaves,
//! and for apples and oranges the low-polygon stage models. A recipe of data/plants_visual.ron with a
//! `crown` is drawn by this instead, wherever a plant stands in the ground; in a tower's net cup it stays
//! the little plant it was.
//!
//! A BUSH IS THE SAME TREE WITHOUT A TRUNK (`Crown::bush`): its lowest branches leave the ground, so that it is a round
//! heap of leaves. Its thinnest wood is left out close by too, since nobody sees it in there; and a leaf that would hang
//! into the ground lies on it.
//!
//! LEAVES, NOT CARDS. A forest tree's leaf area needs pictures of twigs (`emit_cluster_cards`); a crown
//! of a metre and a half is covered by its own leaves within the same triangles. `Detail::Plain` is the
//! same tree for farther off: one leaf in `ONE_IN` of as many as its recipe says, each as much larger, so that the
//! crown stays as full, and no wood thinner than `THIN_M`, a line or two of pixels in among the leaves there.
//!
//! ONE OF THE PLANET'S OWN TREES (`PlantVisualDef::planet_tree`): a recipe can name a species of
//! data/vegetation/trees.ron instead of a crown. It is that tree as it stands on the planet, at the height the recipe gives
//! it and pruned as it says, with its own bark and the pictures of its twigs, and its far picture is taken of the same tree
//! (`planet_tree_to_picture`). Plain it is the same branches and the same pictures without what nobody sees from there: the
//! single leaves, which are for an arm's length away, and the thin wood; and of the pictures `PLAIN_CARDS`, each as much larger.
//!
//! A CHILD of `tree_mesh`, as `tree_species` is and for the same reason.

use super::*;
use humanity_terrain::plant_mesh::{wilted, Crown, PlantVisualDef};

/// How a garden tree is built: whole, or for farther off (see the top of the file).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Detail {
    Full,
    Plain,
}

/// Of how many leaves of its recipe's a plain tree has one. A tree of many twigs has more of them than its recipe says,
/// one tuft a twig at least.
const ONE_IN: usize = 4;
/// Wood thinner than this across its half is left out of a plain tree, metres: two pixels wide 14 m off, and hung with
/// leaves.
const THIN_M: f32 = 0.01;
/// A fruit no thicker than this across its half is a dot on a plain tree, two pixels wide or three: an olive, a berry.
const SMALL_M: f32 = 0.0125;
/// How many pictures of twigs one of the planet's trees keeps when it is plain: with its wood it is to stay within the triangles
/// of a plain tree of leaves, so that a row of them costs no more than a row of fruit trees.
const PLAIN_CARDS: usize = 450;
/// The thinnest wood of a bush close by.
const THIN_IN_A_BUSH_M: f32 = 0.005;
/// A leaf is a triangle seen from both sides (`blade`): so many vertices.
const LEAF_VERTICES: usize = 6;
/// The picture of a twig is a square seen from both sides (`tree_cards::emit_card`): so many vertices.
const CARD_VERTICES: usize = 12;

/// Which of its four stages a tree at growth `t` is drawn at: the quarters the stage models go by
/// (`plant_pass::stage_model_name`), so that few different trees are made and pictured.
pub fn stage(t: f32) -> u32 {
    ((t * 4.0).ceil() as u32).clamp(1, 4)
}

/// A tree or a bush standing in the ground, its foot at the origin and +y up.
pub struct GrownTree {
    /// In the packed colours of the garden plants' material (type 20): a tree of a `crown` whole; of one of the planet's trees its
    /// single leaves and flowers.
    pub packed: PlantMeshBuilder,
    /// The rest of one of the planet's trees.
    pub planet: Option<PlanetTree>,
}

/// The wood and the twigs of one of the planet's own trees, each drawn with a material of its species.
pub struct PlanetTree {
    /// Its row of data/vegetation/trees.ron.
    pub species: &'static TreeDef,
    /// Its wood, for the species' bark (type 22).
    pub wood: PlantMeshBuilder,
    /// The pictures of its twigs (type 21).
    pub twigs: Vec<(ClusterLayer, PlantMeshBuilder)>,
}

impl PlanetTree {
    pub fn meshes(&self) -> impl Iterator<Item = &PlantMeshBuilder> {
        std::iter::once(&self.wood).chain(self.twigs.iter().map(|(_, m)| m))
    }
}

impl GrownTree {
    pub fn vertex_count(&self) -> usize {
        self.packed.vertices.len() + self.planet.iter().flat_map(|p| p.meshes()).map(|m| m.vertices.len()).sum::<usize>()
    }
}

/// The species of the planet's that `def` stands as in the ground.
pub fn planet_species(def: &PlantVisualDef) -> Option<&'static TreeDef> {
    let id = def.planet_tree.as_ref()?;
    humanity_terrain::tree_registry::registry().trees.iter().find(|t| t.id == *id && t.is_procedural())
}

/// Whether `def` stands in the ground as a tree or a bush grown branch by branch.
pub fn stands_as_a_tree(def: &PlantVisualDef) -> bool {
    def.crown.is_some() || planet_species(def).is_some()
}

/// How tall the recipe `def` stands at `stage`, and the seed of its branches: the same tree every time.
fn grows(id: &str, def: &PlantVisualDef, stage: u32) -> (f32, u32) {
    // Fast at first and then slower, as `build_plant`.
    (def.height_m * (stage as f32 * 0.25).sqrt(), id.bytes().fold(0x811c_9dc5_u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193)))
}

/// The plant `id` standing in the ground at one of its four stages. None for a recipe that stands no tree.
pub fn grown_tree(id: &str, def: &PlantVisualDef, stage: u32, wilt: f32, detail: Detail) -> Option<GrownTree> {
    if let Some(species) = planet_species(def) {
        let mut tree = on_the_planet(species, id, def, stage, wilt);
        let mut twigs: Vec<_> = tree.cards.into_iter().map(|c| (c.layer, c.mesh)).collect();
        if detail == Detail::Plain {
            tree.mesh = PlantMeshBuilder::new();
            tree.wood = thick_wood(species, id, def, stage, wilt);
            let all: usize = twigs.iter().map(|(_, m)| m.vertices.len() / CARD_VERTICES).sum();
            for (_, m) in &mut twigs {
                *m = fewer_larger(m, CARD_VERTICES, m.vertices.len() / CARD_VERTICES * PLAIN_CARDS / all.max(PLAIN_CARDS));
            }
        }
        let twigs = twigs.into_iter().map(|(layer, m)| (layer, shed(&m, wilt))).collect();
        return Some(GrownTree { packed: tree.mesh, planet: Some(PlanetTree { species, wood: tree.wood, twigs }) });
    }
    let crown = def.crown.as_ref()?;
    Some(GrownTree { packed: garden_tree(id, def, crown, stage, wilt, detail), planet: None })
}

/// `species` as the recipe `def` of the plant `id` stands it: at the recipe's height, its colours wilted.
fn on_the_planet(species: &TreeDef, id: &str, def: &PlantVisualDef, stage: u32, wilt: f32) -> TreeBuild {
    let (h, seed) = grows(id, def, stage);
    build_tree_and_cards(&kept(species, def, wilt), h, seed)
}

/// `species` as the recipe `def` keeps it: pruned as it says, and in its colours at `wilt`.
fn kept(species: &TreeDef, def: &PlantVisualDef, wilt: f32) -> TreeDef {
    TreeDef {
        pruned: def.pruned,
        trunk_color: wilted(species.trunk_color, wilt),
        leaf_color: wilted(species.leaf_color, wilt),
        blossom_color: wilted(species.blossom_color, wilt),
        ..species.clone()
    }
}

/// The wood of `on_the_planet` without what is thinner than `THIN_M`, for its bark: the same branches, which grow the same however
/// few leaves hang on them.
fn thick_wood(species: &TreeDef, id: &str, def: &PlantVisualDef, stage: u32, wilt: f32) -> PlantMeshBuilder {
    let ((h, seed), species) = (grows(id, def, stage), kept(species, def, wilt));
    let h = h.max(0.5);
    let mut parts = TreeParts::new(&species, h);
    parts.leave_out_m = THIN_M;
    build_parts(parts, &species, h, seed, 0.05, &mut Vec::new()).wood
}

/// What is left of the pictures of twigs on a thirsty tree. Their colours are the pictures', which every tree of the species
/// shares, so thirst shows the way it does on a real one: it sheds, down to a fifth.
fn shed(twigs: &PlantMeshBuilder, wilt: f32) -> PlantMeshBuilder {
    let keep = 1.0 - 0.8 * wilt.clamp(0.0, 1.0);
    let mut out = PlantMeshBuilder::new();
    for (n, card) in twigs.vertices.chunks_exact(CARD_VERTICES).enumerate() {
        if ((n + 1) as f32 * keep).floor() > (n as f32 * keep).floor() {
            out.indices.extend((0..CARD_VERTICES).map(|k| (out.vertices.len() + k) as u32));
            out.vertices.extend_from_slice(card);
        }
    }
    out
}

/// One of the planet's trees for its far picture: its leaves and its wood in packed colours, and the pictures of its twigs. None for a
/// recipe that names none.
pub fn planet_tree_to_picture(id: &str, def: &PlantVisualDef, stage: u32) -> Option<(&'static TreeDef, PlantMeshBuilder, Vec<ClusterCards>)> {
    let species = planet_species(def)?;
    let tree = on_the_planet(species, id, def, stage, 0.0);
    Some((species, tree.bake, tree.cards))
}

/// The tree `id` of data/plants_visual.ron, its recipe `def` with a `crown`, at one of its four stages: its
/// foot at the origin, +y up, in the packed colours of the garden plants' material (type 20). The same
/// tree every time, at every stage the same branches grown further.
fn garden_tree(id: &str, def: &PlantVisualDef, crown: &Crown, stage: u32, wilt: f32, detail: Detail) -> PlantMeshBuilder {
    let t = stage as f32 * 0.25;
    let g = t.sqrt();
    let (h, seed) = grows(id, def, stage);
    let in_flower = def.petal_count > 0 && t >= def.flower_at && t < def.fruit_at;
    let tree = TreeDef {
        form: "broadleaf".into(),
        height_m: def.height_m,
        slenderness: def.height_m / (2.0 * def.stem_radius).max(1.0e-3),
        trunk_color: wilted(def.stem_color, wilt),
        leaf_color: wilted(def.leaf_color, wilt),
        blossom_color: wilted(def.flower_color, wilt),
        // Never quite none: a tree that may flower throws a coin a twig, and its branches are to be the same in every
        // stage.
        blossom_frac: if in_flower { crown.blossom.max(1.0e-6) } else { 1.0e-6 },
        leaf: Some(crown.leaf),
        bole: crown.bush,
        ..TreeDef::default()
    };

    // As many leaves as the recipe says: how many there are is in proportion to the density, and the wood the
    // same at every density (`build_tree`), so one build tells it.
    let mut twigs = Vec::new();
    let first = build_at_density(&tree, h, seed, 1.0, &mut twigs);
    let want = crown.leaves as f32 * g * g * 2.0;
    let density = (want / leaf_tri_count(&first.foliage).max(1) as f32).clamp(0.34, 8.0);
    twigs.clear();
    let mut parts = build_at_density(&tree, h, seed, density, &mut twigs);
    let mut leaves = std::mem::replace(&mut parts.foliage, PlantMeshBuilder::new());
    let mut wood = parts.wood_packed;
    let thinnest = match detail {
        Detail::Plain => THIN_M,
        Detail::Full if crown.bush.is_some() => THIN_IN_A_BUSH_M,
        Detail::Full => 0.0,
    };
    if thinnest > 0.0 {
        let mut thick = TreeParts::new(&tree, h);
        thick.leave_out_m = thinnest;
        wood = build_parts(thick, &tree, h, seed, 0.34, &mut Vec::new()).wood_packed;
    }
    if detail == Detail::Plain {
        let keep = (crown.leaves as f32 * g * g) as usize / ONE_IN;
        leaves = fewer_larger(&leaves, LEAF_VERTICES, keep.min(leaves.vertices.len() / LEAF_VERTICES / ONE_IN));
    }

    // As tall as the recipe says: its top twigs and their leaves grow past the trunk's end. And as wide: the crown's own reach,
    // both ways across, drawn out or in to it.
    let top = wood.vertices.iter().chain(&leaves.vertices).fold(0.1f32, |top, v| top.max(v.position[1]));
    let tall = (h / top).clamp(0.5, 1.5);
    let across = |axis: usize| {
        let (lo, hi) = leaves.vertices.iter().fold((0.0f32, 0.0f32), |(lo, hi), v| (lo.min(v.position[axis]), hi.max(v.position[axis])));
        hi - lo
    };
    let widen = (2.0 * def.spread_m * g / (across(0) + across(2)).max(0.1)).clamp(0.5, 2.0);
    let mut out = PlantMeshBuilder::new();
    for part in [wood, leaves] {
        let base = out.vertices.len() as u32;
        out.vertices.extend(part.vertices.iter().map(|v| {
            let mut v = *v;
            v.position[0] *= widen;
            v.position[2] *= widen;
            v.position[1] *= tall;
            if crown.bush.is_some() {
                v.position[1] = v.position[1].max(0.0);
            }
            v
        }));
        out.indices.extend(part.indices.iter().map(|i| i + base));
    }

    if t >= def.fruit_at && def.fruit_kind != "none" {
        let ripe = ((t - def.fruit_at) / (1.0 - def.fruit_at).max(0.05)).clamp(0.0, 1.0);
        let count = (crown.fruit as f32 * g * g).round() as usize;
        hang_fruit(&mut out, def, &twigs, count, ripe, wilt, h * 0.05, (widen, tall), seed, detail);
    }
    out
}

/// `keep` of the leaves, one in `ONE_IN` at most, from all over the crown, and each as many times as large about its own
/// middle as it stands for, so that they cover as much.
fn fewer_larger(leaves: &PlantMeshBuilder, corners: usize, keep: usize) -> PlantMeshBuilder {
    let all = leaves.vertices.len() / corners;
    let keep = keep.min(all).max(1);
    let k = (all as f32 / keep as f32).sqrt();
    let mut out = PlantMeshBuilder::new();
    for leaf in leaves.vertices.chunks_exact(corners).enumerate().filter(|(n, _)| (n + 1) * keep / all > n * keep / all).map(|(_, leaf)| leaf) {
        let mid = leaf.iter().fold([0.0f32; 3], |m, v| add(m, v.position, 1.0 / corners as f32));
        for v in leaf {
            let mut v = *v;
            v.position = add(mid, sub(v.position, mid), k);
            out.indices.push(out.vertices.len() as u32);
            out.vertices.push(v);
        }
    }
    out
}

/// `count` fruits at the crown's outside, each under the end of a twig and `past` metres out from it, where they are
/// seen. `drawn`: how much the crown is drawn out across and up.
#[allow(clippy::too_many_arguments)]
fn hang_fruit(b: &mut PlantMeshBuilder, def: &PlantVisualDef, twigs: &[Twig], count: usize, ripe: f32, wilt: f32, past: f32, drawn: (f32, f32), seed: u32, detail: Detail) {
    let tips: Vec<&Twig> = twigs.iter().filter(|t| t.tip).collect();
    if tips.is_empty() {
        return;
    }
    let middle = crown_of(twigs).centre;
    let mut rng = Rng::new(seed as u64 ^ 0xF2_017);
    // Round the tips in steps that share no factor with most counts, so that they hang all over the crown.
    for i in 0..count {
        let end = tips[(i * 7) % tips.len()].end;
        let out = norm(sub(end, middle));
        let own = (ripe + rng.range(-0.25, 0.15)).clamp(0.0, 1.0);
        let r = def.fruit_size * 0.5 * (0.6 + 0.4 * own);
        let at = add(end, [out[0], out[1] * 0.4, out[2]], past * rng.range(0.8, 1.6));
        let at = [at[0] * drawn.0, (at[1] * drawn.1 - r).max(r), at[2] * drawn.0];
        let colour = wilted(mix3(def.fruit_color_unripe, def.fruit_color_ripe, own), wilt);
        match detail {
            Detail::Full => b.fruit_sphere(at, r, 1.0, colour),
            Detail::Plain if r < SMALL_M => four_sides(b, at, r, colour),
            Detail::Plain => eight_sides(b, at, r, colour),
        }
    }
}

/// A small fruit seen from far off: four triangles, about as large as it is round.
fn four_sides(b: &mut PlantMeshBuilder, at: [f32; 3], r: f32, colour: [f32; 3]) {
    b.set_organ(Organ::Fruit);
    let p = [[1.0, 1.0, 1.0], [1.0, -1.0, -1.0], [-1.0, 1.0, -1.0], [-1.0, -1.0, 1.0]].map(|v| add(at, v, r * 0.75));
    for [i, j, k] in [[0, 1, 2], [0, 3, 1], [0, 2, 3], [1, 3, 2]] {
        b.tri(p[i], p[j], p[k], colour);
    }
    b.set_organ(Organ::Stem);
}

/// A fruit seen from far off: a sphere of eight triangles.
fn eight_sides(b: &mut PlantMeshBuilder, at: [f32; 3], r: f32, colour: [f32; 3]) {
    b.set_organ(Organ::Fruit);
    let round = [[r, 0.0, 0.0], [0.0, 0.0, r], [-r, 0.0, 0.0], [0.0, 0.0, -r]];
    let p = |v: [f32; 3]| add(at, v, 1.0);
    for i in 0..4 {
        let (a, c) = (round[i], round[(i + 1) % 4]);
        b.tri(p(a), p([0.0, r, 0.0]), p(c), colour);
        b.tri(p(c), p([0.0, -r, 0.0]), p(a), colour);
    }
    b.set_organ(Organ::Stem);
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_terrain::plant_mesh::{build_plant, PlantVisualRegistry};

    /// Every recipe of the file with a crown.
    fn crowned() -> Vec<(String, PlantVisualDef, Crown)> {
        let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/plants_visual.ron")).expect("data/plants_visual.ron");
        let all = PlantVisualRegistry::from_ron(&text).expect("data/plants_visual.ron parses");
        let mut out: Vec<_> = all.plants.into_iter().filter_map(|(id, def)| def.crown.clone().map(|c| (id, def, c))).collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        assert!(out.len() >= 5, "the gardens' trees have crowns: {}", out.len());
        out
    }

    /// The lowest and the highest of a mesh along each axis.
    fn bounds(b: &PlantMeshBuilder) -> ([f32; 3], [f32; 3]) {
        b.vertices.iter().fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), v| {
            let p = v.position;
            ([0, 1, 2].map(|k| lo[k].min(p[k])), [0, 1, 2].map(|k| hi[k].max(p[k])))
        })
    }

    /// How much of its crown a tree covers, seen level from 4 sides: the share of a grid over the middle half of the
    /// crown's width, from `lo` to `hi` of its height, that some triangle lies over.
    fn covered(b: &PlantMeshBuilder, wide: f32, lo: f32, hi: f32) -> f32 {
        const N: usize = 24;
        let mut over = 0;
        for side in 0..4 {
            let (s, c) = (side as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            let flat: Vec<[[f32; 2]; 3]> = b.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|k| {
                let p = b.vertices[t[k] as usize].position;
                [p[0] * c + p[2] * s, p[1]]
            })).collect();
            for at in 0..N * N {
                let x = ((at % N) as f32 + 0.5) / N as f32 * wide * 0.5 - wide * 0.25;
                let y = lo + ((at / N) as f32 + 0.5) / N as f32 * (hi - lo);
                let hit = flat.iter().any(|t| {
                    let turn = |a: [f32; 2], b: [f32; 2]| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
                    let e = [turn(t[0], t[1]), turn(t[1], t[2]), turn(t[2], t[0])];
                    e.iter().all(|v| *v > 0.0) || e.iter().all(|v| *v < 0.0)
                });
                over += hit as usize;
            }
        }
        over as f32 / (4 * N * N) as f32
    }

    /// A GARDEN TREE HAS A FULL CROWN: as tall and as wide as its recipe says, from the ground up, and the middle of its
    /// crown is leaves and not sky, near and far; within the triangles that its budget counts on
    /// (`plot_gardens::TREE_NEAR_M`). The old tree of five sticks covers less than two thirds as much. Every tree is looked at before the
    /// test speaks, so that one run tells of them all.
    #[test]
    fn a_garden_tree_has_a_full_crown() {
        let (mut all, mut wrong) = (String::new(), 0);
        for (id, def, crown) in crowned() {
            let full = garden_tree(&id, &def, &crown, 4, 0.0, Detail::Full);
            let plain = garden_tree(&id, &def, &crown, 4, 0.0, Detail::Plain);
            let tris = |b: &PlantMeshBuilder| b.indices.len() / 3;
            let mut good = (2_500..=10_000).contains(&tris(&full)) && (700..=3_000).contains(&tris(&plain));
            if crown.bush.is_some() {
                // Leaves from the ground up: the lowest part of a bush is as full as its middle.
                let low = covered(&full, def.spread_m, def.height_m * 0.12, def.height_m * 0.45);
                good &= low > 0.5;
                all += &format!("\n     {id}, a bush: covers {low:.2} of its lowest part");
            }
            let mut sizes = String::new();
            for (what, b) in [("near", &full), ("far off", &plain)] {
                let (lo, hi) = bounds(b);
                let wide = (hi[0] - lo[0] + hi[2] - lo[2]) * 0.5;
                good &= lo[1] > -0.12 && lo[1] < 0.05 && (hi[1] / def.height_m - 1.0).abs() < 0.1 && (wide / def.spread_m - 1.0).abs() < 0.2;
                sizes += &format!(" {what} from {:.2} to {:.2} m tall (of {}), {wide:.2} m wide (of {}), {} triangles;", lo[1], hi[1], def.height_m, def.spread_m, tris(b));
            }
            let crown_of = |b: &PlantMeshBuilder| covered(b, def.spread_m, def.height_m * 0.45, def.height_m * 0.85);
            let (near, far) = (crown_of(&full), crown_of(&plain));
            let mut sticks = PlantMeshBuilder::new();
            build_plant(&mut sticks, &def, [0.0; 3], [0.7, 0.0, 0.7], 1.0, 0.0, 7);
            let old = crown_of(&sticks);
            good &= near > 0.6 && far > 0.5 && (near - far).abs() < 0.25 && old < near * 0.67;
            wrong += !good as usize;
            all += &format!("\n{} {id}:{sizes} covers {near:.2} near and {far:.2} far off, {old:.2} the old way", if good { "good " } else { "WRONG" });
        }
        assert_eq!(wrong, 0, "{all}");
    }

    /// ONE OF THE PLANET'S TREES FITS WHERE ITS RECIPE SAYS (2026-12-25): every recipe that names one names a tree the planet has, grown
    /// branch by branch; it stands as tall and as wide as the recipe tells whoever plants it, its crown is clear of a grown
    /// person's head round its trunk, and it costs no more than a tree with a crown may, close by and far off
    /// (`a_garden_tree_has_a_full_crown`), as tall and as wide in both. Every tree is looked at before the test speaks.
    #[test]
    fn a_planets_tree_fits_its_recipe() {
        let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/plants_visual.ron")).expect("data/plants_visual.ron");
        let all = PlantVisualRegistry::from_ron(&text).expect("data/plants_visual.ron parses");
        let mut named: Vec<_> = all.plants.iter().filter_map(|(id, def)| Some((id, def, def.planet_tree.as_ref()?))).collect();
        named.sort_by(|a, b| a.0.cmp(b.0));
        assert!(!named.is_empty(), "the blossoming cherry is the planet's");
        let (mut said, mut wrong) = (String::new(), 0);
        for (id, def, species) in named {
            let mut good = true;
            let mut sizes = String::new();
            // The triangles of a tree with a crown at most, close by and far off (`a_garden_tree_has_a_full_crown`).
            for (what, detail, most) in [("near", Detail::Full, MAX_TRIS), ("far off", Detail::Plain, 3_000)] {
                let Some(tree) = grown_tree(id, def, 4, 0.0, detail) else {
                    sizes += &format!(" the planet has no {species};");
                    good = false;
                    continue;
                };
                let planet = tree.planet.as_ref().expect("one of the planet's");
                let meshes: Vec<&PlantMeshBuilder> = std::iter::once(&tree.packed).chain(planet.meshes()).collect();
                let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
                for (l, h) in meshes.iter().filter(|m| !m.vertices.is_empty()).map(|m| bounds(m)) {
                    (lo, hi) = ([0, 1, 2].map(|k| lo[k].min(l[k])), [0, 1, 2].map(|k| hi[k].max(h[k])));
                }
                let wide = (hi[0] - lo[0] + hi[2] - lo[2]) * 0.5;
                // The lowest leaf within a metre and a half of the trunk.
                let head = std::iter::once(&tree.packed).chain(planet.twigs.iter().map(|(_, m)| m)).flat_map(|m| &m.vertices).filter(|v| v.position[0].hypot(v.position[2]) < 1.5).map(|v| v.position[1]).fold(f32::MAX, f32::min);
                let tris = |m: &PlantMeshBuilder| m.indices.len() / 3;
                let (wood, twigs) = (tris(&planet.wood), planet.twigs.iter().map(|(_, m)| tris(m)).sum::<usize>());
                let all = tris(&tree.packed) + wood + twigs;
                good &= (hi[1] / def.height_m - 1.0).abs() < 0.15 && (wide / def.spread_m - 1.0).abs() < 0.15 && head > 1.9 && all <= most && twigs > 0;
                sizes += &format!(" {what} {:.2} m tall (of {}), {wide:.2} m wide (of {}), its lowest leaf near the trunk {head:.2} m up, {all} triangles of {most}, {wood} of them wood and {twigs} pictures of twigs;", hi[1], def.height_m, def.spread_m);
            }
            wrong += !good as usize;
            said += &format!("\n{} {id}, the planet's {species}:{sizes}", if good { "good " } else { "WRONG" });
            let Some(tree) = grown_tree(id, def, 4, 0.0, Detail::Full) else { continue };
            // A thirsty one has shed most of its twigs' leaves and none of its wood.
            let dry = grown_tree(id, def, 4, 1.0, Detail::Full).expect("the same tree");
            let count = |t: &GrownTree| t.planet.iter().flat_map(|p| &p.twigs).map(|(_, m)| m.vertices.len()).sum::<usize>();
            assert!(count(&dry) * 4 < count(&tree) && count(&dry) > 0, "{id}: {} of {} corners of twigs left", count(&dry), count(&tree));
            let wood = |t: &GrownTree| t.planet.as_ref().map(|p| p.wood.vertices.len());
            assert_eq!(wood(&dry), wood(&tree), "{id}");
        }
        assert_eq!(wrong, 0, "{said}");
    }

    /// A tree is the same one every time; it flowers while its recipe says so and bears fruit after; and a smaller stage
    /// is a smaller tree of fewer leaves.
    #[test]
    fn a_garden_tree_flowers_and_then_bears() {
        let organ = |b: &PlantMeshBuilder, bit: u32| b.vertices.iter().filter(|v| v.uv[0] as u32 & bit != 0).count();
        const FRUIT: u32 = 1_048_576;
        let mut bore = 0;
        for (id, def, crown) in crowned() {
            let at = |stage: u32| garden_tree(&id, &def, &crown, stage, 0.0, Detail::Full);
            let again = at(4);
            assert!(at(4).vertices.iter().zip(&again.vertices).all(|(a, b)| a.position == b.position), "{id}: another tree the second time");
            let (small, tall) = (bounds(&at(2)).1[1], bounds(&again).1[1]);
            assert!(small < tall * 0.85 && at(2).indices.len() < again.indices.len(), "{id}: half grown it is {small} m of {tall}");
            let bears = def.fruit_kind != "none" && def.fruit_at <= 1.0;
            assert_eq!(organ(&again, FRUIT) > 0, bears, "{id}: fruit when full grown");
            bore += bears as usize;
            for stage in 1..=4 {
                let t = stage as f32 * 0.25;
                let lone = |frac: f32| garden_tree(&id, &def, &Crown { blossom: frac, ..crown.clone() }, stage, 0.0, Detail::Plain);
                let in_flower = def.petal_count > 0 && (def.flower_at..def.fruit_at).contains(&t);
                let same = lone(0.0).vertices.iter().zip(&lone(1.0).vertices).all(|(a, b)| a.uv == b.uv);
                assert_eq!(!same, in_flower, "{id} at stage {stage}: in flower");
            }
        }
        assert!(bore >= 4, "{bore} of the trees bear fruit");
    }
}
