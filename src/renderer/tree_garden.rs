//! A GARDEN'S TREE WITH A FULL CROWN (2026-12-25, docs/design/home-grid.md section 13.7): the small fruit
//! trees and the bushes of the homes, squares and greens, one to three metres tall, hung with their leaves, their flowers and their fruit.
//!
//! ITS WOOD grows by the rules of `humanity_terrain::tree_wood`: limbs, branches and shoots in the order of its buds, each as thick as
//! what it carries. Its leaves sit on its shoots, its flowers along them and its fruit hangs from their feet, as an apple's does.
//! `tree_limbs` draws the bark.
//!
//! WHAT IT REPLACES: `plant_mesh::build_plant`'s form "tree", five straight sticks with a dozen leaves,
//! and for apples and oranges the low-polygon stage models. A recipe of data/plants_visual.ron with a
//! `crown` is drawn by this instead, wherever a plant stands in the ground; in a tower's net cup it stays
//! the little plant it was.
//!
//! A BUSH IS THE SAME TREE WITH LITTLE TRUNK OR NONE (`Wood::bare`), in leaf nearly from the ground up.
//!
//! LEAVES, NOT CARDS. A forest tree's leaf area needs pictures of twigs (`emit_cluster_cards`); a crown
//! of a metre and a half is covered by its own leaves. `Detail::Close` is the tree right in front of you, each leaf of several pieces along a
//! middle rib that bows. `Detail::Plain` is the
//! same tree for farther off: one leaf in `ONE_IN` of as many as its recipe says, each as much larger, so that the
//! crown stays as full, and no wood thinner than `tree_limbs::thinnest`, a line or two of pixels in among the leaves there.
//!
//! THE SHAPE OF A LEAF. The planet's leaves are triangles (`blade`), and you stand under those trees; a garden's
//! crown is at eye height, where a triangle a hand long is a splinter and not a leaf ("low polygon trees behind a photographed
//! face", of the operator's own picture). So here each gets the outline of its recipe's row of `leaf_shapes` (`shaped`): a foot, a widest
//! part, a tip, its halves folded up a little from the midrib, and light that goes round the crown as well as over the leaf; and its corners
//! say where on that leaf they lie, by which the light finds its ribs (leaf_pictures.rs).
//!
//! ONE OF THE PLANET'S OWN TREES (`PlantVisualDef::planet_tree`): a recipe can name a species of
//! data/vegetation/trees.ron instead of a crown. It is that tree as it stands on the planet, at the height the recipe gives
//! it and pruned as it says, with its own bark and the pictures of its twigs, its single leaves in the shape the recipe names (`planet_leaf`)
//! and flowers where the planet's builder has a blade of the blossom's colour (`leaves_and_flowers`), and its far picture is taken of the same tree
//! (`planet_tree_to_picture`). Plain it is the same branches and the same pictures without what nobody sees from there: the
//! single leaves, which are for a few steps away, and the thin wood; and of the pictures `PLAIN_CARDS`, each as much larger.
//!
//! A CHILD of `tree_mesh`, as `tree_species` is and for the same reason.

use super::tree_limbs::{wood_of, Barks};
use super::*;
use humanity_core::vertex::LeafSpot;
use humanity_terrain::leaf_shape::Shaped;
use humanity_terrain::plant_mesh::{nth_leaf, wilted, Crown, PlantVisualDef, TreeLeaf};
use humanity_terrain::tree_registry::RoundCrown;
use humanity_terrain::tree_wood::{self, Limbs, Part};

/// How a garden tree is built: right before your eyes, whole, or for farther off (see the top of the file).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Detail {
    Close,
    Full,
    Plain,
}

/// Of how many leaves a plain tree has one.
const ONE_IN: usize = 4;
/// Wood thinner than this across its half is left out of a plain tree, metres: two pixels wide 14 m off, and hung with
/// leaves.
pub(super) const THIN_M: f32 = 0.01;
/// A fruit no thicker than this across its half is a dot on a plain tree, two pixels wide or three: an olive, a berry.
const SMALL_M: f32 = 0.0125;
/// How many pictures of twigs one of the planet's trees keeps when it is plain: with its wood it is to stay within the triangles
/// of a plain tree of leaves, so that a row of them costs no more than a row of fruit trees.
const PLAIN_CARDS: usize = 450;
/// A leaf is a triangle seen from both sides before it gets its shape: so many vertices.
const LEAF_VERTICES: usize = 6;
/// Of how many pieces along it a leaf is whole and farther off: one more is two triangles a side of the leaf more.
const PIECES: usize = 3;
const PIECES_FAR: usize = 2;
/// Close by it has one for so many metres of it, at most `PIECES_CLOSE`, and no more than keep the whole crown's leaves under
/// `CLOSE_TRIANGLES`.
const PIECE_CLOSE_M: f32 = 0.028;
const PIECES_CLOSE: usize = 8;
const CLOSE_TRIANGLES: usize = 90_000;
/// How high a leaf's middle rib bows over the line from its foot to its tip close by, as a share of its length: from leaf to leaf 0.4 to
/// 1.6 times this.
const BOW: f32 = 0.06;
/// And how far to one side, as a share of its half width, at most.
const ASIDE: f32 = 0.2;
/// How far the edges stand over the midrib, as a share of the half width.
const FOLD: f32 = 0.35;
/// How much of the way a leaf's light is taken from the round of the crown and not from the leaf, 0 to 1: with none of it a
/// crown is a heap of bright and dark flakes, and with all of it a ball.
const ROUND: f32 = 0.45;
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
        } else if let Some((leaf, shape)) = def.planet_leaf.as_ref().and_then(|l| Some((l, l.shaped.as_ref()?))) {
            tree.mesh = leaves_and_flowers(&tree.mesh, &tree.blossoms, leaf, shape, wilted(species.blossom_color, wilt), detail);
        }
        let twigs = twigs.into_iter().map(|(layer, m)| (layer, shed(&m, wilt))).collect();
        return Some(GrownTree { packed: tree.mesh, planet: Some(PlanetTree { species, wood: tree.wood, twigs }) });
    }
    let crown = def.crown.as_ref()?;
    Some(GrownTree { packed: garden_tree(id, def, crown, stage, wilt, detail), planet: None })
}

/// The single leaves of one of the planet's trees as its recipe has them, each in place of one of `blades`, the triangles the tree is
/// built with; and where those in `blossoms` stand for flowers, as many as its recipe says for each (`TreeLeaf::flowers`), of the colour
/// `pink`: the ones in the pictures of its twigs.
fn leaves_and_flowers(blades: &PlantMeshBuilder, blossoms: &[std::ops::Range<usize>], leaf: &TreeLeaf, shape: &Shaped, pink: [f32; 3], detail: Detail) -> PlantMeshBuilder {
    let (mut leaves, mut flowers) = (PlantMeshBuilder::new(), PlantMeshBuilder::new());
    let (lobes, spread, shorter) = leaf.lobes.unwrap_or((1, 0.0, 0.0));
    let (mut middle, mut longest) = (glam::Vec3::ZERO, 0.0f32);
    for (n, one) in blades.vertices.chunks_exact(LEAF_VERTICES).enumerate() {
        let [l, tip, r] = [0, 1, 2].map(|k| glam::Vec3::from(one[k].position));
        let foot = (l + r) * 0.5;
        let (ahead, across) = (tip - foot, r - l);
        let (way, side) = (ahead.normalize_or_zero(), across.normalize_or_zero());
        middle += foot;
        if blossoms.iter().any(|b| b.contains(&(n * LEAF_VERTICES))) {
            let up = way.cross(side);
            for k in 0..leaf.flowers.each as usize {
                // One behind the other along the shoot, to its one side and its other, each looking its own way.
                let (along, out) = ((k + 1) as f32 / leaf.flowers.each as f32, [-0.45, 0.45, 0.0][k % 3]);
                let looks = (up + way * 0.6 + side * (out * 1.6)).normalize_or(up);
                self::flower(&mut flowers, (foot + ahead * along + across * out).to_array(), looks.to_array(), leaf.flowers.across_m, pink, leaf.flowers.stamens && detail == Detail::Close);
            }
            continue;
        }
        longest = longest.max(ahead.length());
        for k in 0..lobes {
            // From -1, the outermost lobe on one side, to 1.
            let out = if lobes > 1 { k as f32 / (lobes - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
            let (s, c) = (out * spread.to_radians()).sin_cos();
            let long = ahead.length() * (1.0 - shorter * out.abs());
            let (along, half) = ((way * c + side * s) * long, (side * c - way * s) * (long * leaf.width * 0.5));
            for (v, p) in one.iter().zip([foot - half, foot + along, foot + half, foot - half, foot + half, foot + along]) {
                let mut v = *v;
                v.position = p.to_array();
                leaves.indices.push(leaves.vertices.len() as u32);
                leaves.vertices.push(v);
            }
        }
    }
    middle /= (blades.vertices.len() / LEAF_VERTICES).max(1) as f32;
    // A lobe is a small and narrow leaf: a kite does for it a few steps off.
    let pieces = if lobes > 1 && detail == Detail::Full { 2 } else { pieces(detail, longest, leaves.vertices.len() / LEAF_VERTICES) };
    let mut out = shaped(&leaves, shape, pieces, detail == Detail::Close, middle.to_array());
    let base = out.vertices.len() as u32;
    out.indices.extend(flowers.indices.iter().map(|i| i + base));
    out.vertices.extend(flowers.vertices);
    out
}

/// `species` as the recipe `def` of the plant `id` stands it: at the recipe's height, its colours wilted.
fn on_the_planet(species: &TreeDef, id: &str, def: &PlantVisualDef, stage: u32, wilt: f32) -> TreeBuild {
    let (h, seed) = grows(id, def, stage);
    build_tree_and_cards(&kept(species, def, wilt), h, seed)
}

/// `species` as the recipe `def` keeps it: pruned as it says, and in its colours at `wilt`.
fn kept(species: &TreeDef, def: &PlantVisualDef, wilt: f32) -> TreeDef {
    let round = def.round_crown.map(|r| RoundCrown { wide: def.spread_m / def.height_m.max(0.1), ..r });
    let mut clusters = species.clusters.clone();
    if let Some((twigs, round)) = clusters.as_mut().zip(round) {
        // Its pictures close the crown (`room`): it has about as many single leaves and flowers as one of the woods, and they are
        // a share of its pictures' triangles.
        twigs.near_blade_tri_frac *= 0.16;
        twigs.target_lai *= round.fill;
    }
    TreeDef {
        pruned: def.pruned,
        round,
        clusters,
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
    // The limbs of a round crown are behind its twigs.
    parts.leave_out_m = if species.round.is_some() { THIN_M * 1.5 } else { THIN_M };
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
    let ripe = (t >= def.fruit_at && def.fruit_kind != "none").then(|| ((t - def.fruit_at) / (1.0 - def.fruit_at).max(0.05)).clamp(0.0, 1.0));
    let fruits = (crown.fruit as f32 * g * g).round() as usize;
    let size = tree_wood::Size { tall: def.height_m, wide: def.spread_m, foot: def.stem_radius, leaves: crown.leaves, leaf: crown.leaf.0 };
    let limbs = tree_wood::grow(&crown.wood, size, seed).scaled(g);
    let (stem, leaf) = (wilted(def.stem_color, wilt), wilted(def.leaf_color, wilt));
    // This year's wood is half green still; a cut's face is paler than its bark.
    let barks = Barks { old: stem, young: mix3(stem, leaf, 0.25), cut: stem.map(|c| (c * 1.4).min(1.0)) };
    let bark = wood_of(&limbs, crown.wood.roots, &barks, detail);

    let mut leaves = PlantMeshBuilder::new();
    leaves.set_organ(Organ::Leaf);
    let (all, keep) = (limbs.leaves.len(), (limbs.leaves.len() as f32 * g * g) as usize);
    let spread = leaf_colour::of(id);
    for (n, l) in limbs.leaves.iter().enumerate().filter(|(n, _)| (n + 1) * keep / all > n * keep / all) {
        // Its upper side up, turned a little about its rib, each a different way.
        let side = l.way.cross(glam::Vec3::Y).normalize_or(glam::Vec3::X);
        let turn = ((n as f32 * 0.618_034).fract() - 0.5) * 1.1;
        let side = side * turn.cos() + side.cross(l.way) * turn.sin();
        let long = crown.leaf.0 * l.size * if in_flower { crown.leaf_in_flower } else { 1.0 };
        let half = side * (long * crown.leaf.1 * 0.5);
        let colour = leaf_colour::jitter(leaf, spread, leaf_colour::key_at(l.foot.to_array(), n as u64));
        leaves.tri2((l.foot + half).to_array(), (l.foot + l.way * long).to_array(), (l.foot - half).to_array(), colour);
    }
    let mut flowers = if in_flower { blossoms(&limbs, def, crown, wilt) } else { PlantMeshBuilder::new() };
    if detail == Detail::Plain {
        let count = |b: &PlantMeshBuilder| b.vertices.len() / LEAF_VERTICES / ONE_IN;
        leaves = fewer_larger(&leaves, LEAF_VERTICES, count(&leaves));
        flowers = fewer_larger(&flowers, LEAF_VERTICES, count(&flowers));
    }
    if let Some(shape) = &crown.shaped {
        let count = leaves.vertices.len() / LEAF_VERTICES;
        leaves = shaped(&leaves, shape, pieces(detail, crown.leaf.0, count), detail == Detail::Close, limbs.middle().to_array());
    }
    let (mut out, drawn) = as_large(&[bark, flowers, leaves], (h, def.spread_m * g));
    if let Some(ripe) = ripe {
        hang_on_shoots(&mut out, def, &limbs, fruits, ripe, wilt, drawn, &barks, seed, detail);
    }
    out
}

/// The flowers of a tree in flower: a few together at the tip and half way along as many of its shoots as its recipe says, each of its petals
/// round a middle, facing away from the shoot. Each petal and each middle is one triangle seen from both sides, as a leaf is before it gets its shape.
fn blossoms(limbs: &Limbs, def: &PlantVisualDef, crown: &Crown, wilt: f32) -> PlantMeshBuilder {
    /// How many stand together.
    const TOGETHER: u32 = 3;
    let mut b = PlantMeshBuilder::new();
    b.set_organ(Organ::Leaf);
    let (petal, middle) = (wilted(def.flower_color, wilt), wilted(def.flower_center_color, wilt));
    let (r, petals) = (crown.flower_m * 0.5, def.petal_count.max(3));
    let shoots = limbs.stems.iter().filter(|s| s.part == Part::Shoot).enumerate();
    for (n, s) in shoots.filter(|(n, _)| (*n as f32 * 0.618_034).fract() < crown.blossom) {
        for k in 0..TOGETHER * 2 {
            let (from, along) = s.at(if k < TOGETHER { 1.0 } else { 0.45 });
            let looks = glam::Vec3::from(tilt(along.to_array(), 25.0 + 14.0 * k as f32, (n as u32 + k) as f32 * 2.399_963));
            let at = from + looks * (r * 1.6);
            let a = looks.any_orthonormal_vector();
            let c = looks.cross(a);
            let out = |q: f32, far: f32| a * (q.cos() * far) + c * (q.sin() * far);
            for p in 0..petals {
                let q = (p as f32 / petals as f32 + 0.13 * k as f32) * std::f32::consts::TAU;
                // Broad at its end, cupped a little.
                let edge = |side: f32| (at + out(q + side * 2.8 / petals as f32, r) + looks * (r * 0.3)).to_array();
                b.tri2(at.to_array(), edge(-1.0), edge(1.0), petal);
            }
            let m = [0.0, 1.0, 2.0].map(|p| (at + looks * (r * 0.16) + out(p * std::f32::consts::TAU / 3.0, r * 0.3)).to_array());
            b.tri2(m[0], m[1], m[2], middle);
        }
    }
    b
}

/// `count` fruits on short stalks under the feet of the shoots that stand farthest out, where they are seen.
#[allow(clippy::too_many_arguments)]
fn hang_on_shoots(b: &mut PlantMeshBuilder, def: &PlantVisualDef, limbs: &Limbs, count: usize, ripe: f32, wilt: f32, drawn: (f32, f32), barks: &Barks, seed: u32, detail: Detail) {
    let middle = limbs.middle();
    let mut feet: Vec<glam::Vec3> = limbs.stems.iter().filter(|s| s.part == Part::Shoot).map(|s| s.at(0.1).0).collect();
    feet.sort_by(|p, q| (*q - middle).length_squared().total_cmp(&(*p - middle).length_squared()));
    feet.truncate(count * 3);
    if feet.is_empty() {
        return;
    }
    let mut rng = Rng::new(seed as u64 ^ 0xF2_017);
    for i in 0..count {
        let own = (ripe + rng.range(-0.25, 0.15)).clamp(0.0, 1.0);
        let r = def.fruit_size * 0.5 * (0.6 + 0.4 * own);
        // Every third, and round again: they keep apart, and no two share a foot.
        let foot = feet[(i * 3 + i * 3 / feet.len()) % feet.len()];
        let foot = [foot.x * drawn.0, foot.y * drawn.1, foot.z * drawn.0];
        let stalk = def.fruit_size * rng.range(0.25, 0.45);
        let top = [foot[0], foot[1] - stalk, foot[2]];
        if detail != Detail::Plain {
            b.tube(foot, add(top, [0.0, -1.0, 0.0], r * 0.1), 0.0014, 0.0011, 3, barks.young);
        }
        one_fruit(b, [top[0], (top[1] - r).max(r), top[2]], r, wilted(mix3(def.fruit_color_unripe, def.fruit_color_ripe, own), wilt), detail);
    }
}

/// The `parts` of a tree in one, as tall and as wide as `size` says: its top twigs and their leaves grow past its trunk's end, and its crown's
/// own reach, both ways across, is drawn out or in. How much it was, across and up. The last of the parts is the leaves.
fn as_large(parts: &[PlantMeshBuilder], size: (f32, f32)) -> (PlantMeshBuilder, (f32, f32)) {
    let top = parts.iter().flat_map(|p| &p.vertices).fold(0.1f32, |top, v| top.max(v.position[1]));
    let tall = (size.0 / top).clamp(0.5, 1.5);
    let across = |axis: usize| {
        let leaves = parts.last().into_iter().flat_map(|p| &p.vertices);
        let (lo, hi) = leaves.fold((0.0f32, 0.0f32), |(lo, hi), v| (lo.min(v.position[axis]), hi.max(v.position[axis])));
        hi - lo
    };
    let widen = (2.0 * size.1 / (across(0) + across(2)).max(0.1)).clamp(0.5, 2.0);
    let mut out = PlantMeshBuilder::new();
    for part in parts {
        let base = out.vertices.len() as u32;
        out.vertices.extend(part.vertices.iter().map(|v| {
            let mut v = *v;
            v.position[0] *= widen;
            v.position[2] *= widen;
            v.position[1] *= tall;
            v
        }));
        out.indices.extend(part.indices.iter().map(|i| i + base));
    }
    (out, (widen, tall))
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

/// Of how many pieces along it a leaf `long` metres is built, one of `count`.
fn pieces(detail: Detail, long: f32, count: usize) -> usize {
    match detail {
        Detail::Plain => PIECES_FAR,
        Detail::Full => PIECES,
        // Two sides of four triangles a piece, less two at each end.
        Detail::Close => ((long / PIECE_CLOSE_M).ceil() as usize).min(CLOSE_TRIANGLES / (8 * count.max(1)) + 1).clamp(PIECES, PIECES_CLOSE),
    }
}

/// The same leaves, each with the outline of `shape` in `pieces` in place of its triangle, as long and as wide, seen from both sides;
/// `middle` is the crown's. With `bowed` it has corners along its middle rib too, which bows.
fn shaped(leaves: &PlantMeshBuilder, shape: &Shaped, pieces: usize, bowed: bool, middle: [f32; 3]) -> PlantMeshBuilder {
    let mut out = PlantMeshBuilder::new();
    let nought = [0.0; 3];
    let outline = &shape.outline;
    // A corner `side` of its middle at `t` along it, -1 its right edge seen from above and 1 its left, as `tri2` goes round it: how far
    // along the leaf, how much of its half width to the side, and its place on it.
    let corner = |t: f32, side: f32| {
        let (along, across) = outline.spot(t, -side, pieces);
        (t - side.abs() * outline.back(t), side * outline.wide(t, pieces), LeafSpot { kind: shape.kind, along, across })
    };
    let rows = &outline.rows(pieces)[1..pieces];
    let edge = |side: f32| rows.iter().map(move |&t| (t, side));
    // Once round: the foot, one edge, the tip, the other edge; and then the middle rib.
    let mut corners: Vec<(f32, f32)> = std::iter::once((0.0, 0.0)).chain(edge(-1.0)).chain([(1.0, 0.0)]).chain(edge(1.0).rev()).collect();
    let (n, tip) = (rows.len() as u32, rows.len() as u32 + 1);
    let mut faces: Vec<[u32; 3]> = Vec::new();
    if bowed {
        let rib = corners.len() as u32;
        corners.extend(edge(0.0));
        // Row by row, each by its corners on the one edge, the rib and the other edge.
        let row = |r: u32| (1 + r, rib + r, tip + n - r);
        let (l, m, r) = row(0);
        faces.extend([[0, l, m], [0, m, r]]);
        for k in 1..n {
            let ((l, m, r), (l2, m2, r2)) = (row(k - 1), row(k));
            faces.extend([[m, l, l2], [m, l2, m2], [m, m2, r2], [m, r2, r]]);
        }
        let (l, m, r) = row(n - 1);
        faces.extend([[m, l, tip], [m, tip, r]]);
    } else {
        faces.extend((1..corners.len() as u32 - 1).map(|k| [0, k, k + 1]));
    }
    let corners: Vec<(f32, f32, LeafSpot)> = corners.into_iter().map(|(t, side)| corner(t, side)).collect();
    for (nth, leaf) in leaves.vertices.chunks_exact(LEAF_VERTICES).enumerate() {
        // Two numbers of its own, 0 to 1.
        let [high, aside] = [0.618_034f32, 0.754_878].map(|step| (nth as f32 * step).fract());
        let (bow, aside) = if bowed { (BOW * (0.4 + 1.2 * high), ASIDE * (aside * 2.0 - 1.0)) } else { (0.0, 0.0) };
        // `tri2`: an edge's end, the tip, the other edge's end, then the same from behind.
        let [l, tip, r] = [0, 1, 2].map(|k| leaf[k].position);
        let foot = add(add(nought, l, 0.5), r, 0.5);
        let (along, half) = (sub(tip, foot), add(nought, sub(r, l), 0.5));
        let across = norm(half);
        let up = leaf[0].normal;
        let fold = dist(half, nought) * FOLD;
        let away = norm(sub(add(foot, along, 0.5), middle));
        let (long, ahead) = (dist(along, nought), norm(along));
        for (face, uv) in [(1.0, leaf[0].uv), (-1.0, leaf[LEAF_VERTICES / 2].uv)] {
            let base = out.vertices.len() as u32;
            for &(at, wide, spot) in &corners {
                // How far its rib has risen there: highest half way along.
                let arch = 4.0 * at * (1.0 - at);
                let position = add(add(add(foot, along, at), half, wide + aside * arch), up, fold * wide.abs() + bow * long * arch);
                let leaf_s = norm(add(add(up, across, -FOLD * wide.signum() * wide.abs().min(1.0)), ahead, -bow * 4.0 * (1.0 - 2.0 * at)));
                let mut v = leaf[0];
                v.position = position;
                v.normal = norm(add(add(nought, leaf_s, face * (1.0 - ROUND)), away, ROUND));
                v.uv = [nth_leaf(uv[0], nth), uv[1]];
                out.vertices.push(v.on_leaf(spot));
            }
            for &[a, b, c] in &faces {
                let (b, c) = if face > 0.0 { (b, c) } else { (c, b) };
                out.indices.extend([base + a, base + b, base + c]);
            }
        }
    }
    out
}

fn one_fruit(b: &mut PlantMeshBuilder, at: [f32; 3], r: f32, colour: [f32; 3], detail: Detail) {
    match detail {
        Detail::Close | Detail::Full => b.fruit_sphere(at, r, 1.0, colour),
        Detail::Plain if r < SMALL_M => four_sides(b, at, r, colour),
        Detail::Plain => eight_sides(b, at, r, colour),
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
    use humanity_terrain::plant_mesh::{build_plant, PlantVisualRegistry, TreeFlowers};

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
            let mut good = (8_000..=28_000).contains(&tris(&full)) && (1_000..=4_500).contains(&tris(&plain));
            if crown.wood.bare < 0.1 {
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

    /// A LEAF HAS A LEAF'S SHAPE: as long as the triangle it was and no wider, more of it covered, widest before its middle and
    /// pointed at both ends, seen from both sides, its edges over its midrib; and its light leans toward the outside of the crown.
    #[test]
    fn a_garden_s_leaf_has_the_outline_of_one() {
        let mut one = PlantMeshBuilder::new();
        one.set_organ(Organ::Leaf);
        // 10 cm long along x, 6 cm wide along z, its upper side up.
        one.tri2([0.0, 1.0, 0.03], [0.1, 1.0, 0.0], [0.0, 1.0, -0.03], [0.2, 0.4, 0.1]);
        assert!(one.vertices[0].normal[1] > 0.99, "{:?}", one.vertices[0].normal);
        let area = |b: &PlantMeshBuilder, up: bool| -> f32 {
            let faces = b.indices.chunks_exact(3).map(|t| {
                let [a, p, q] = [0, 1, 2].map(|k| b.vertices[t[k] as usize].position);
                cross(sub(p, a), sub(q, a))[1] * 0.5
            });
            faces.filter(|a| (*a > 0.0) == up).map(f32::abs).sum()
        };
        let apple = crowned().into_iter().find(|(id, _, _)| id == "apple").expect("an apple tree").2.shaped.expect("its leaves have a shape");
        for (detail, faces) in [(Detail::Close, 24), (Detail::Full, 8), (Detail::Plain, 4)] {
            let leaf = shaped(&one, &apple, pieces(detail, 0.1, 2800), detail == Detail::Close, [0.05, 1.0, -5.0]);
            assert_eq!(leaf.indices.len() / 3, faces);
            let (lo, hi) = bounds(&leaf);
            assert!((hi[0] - lo[0] - 0.1).abs() < 1.0e-4 && (0.054..0.0601).contains(&(hi[2] - lo[2])), "{lo:?} to {hi:?}");
            assert!(lo[1] > 0.9999 && hi[1] > 1.005 && hi[1] < 1.03, "folded up from its midrib: {lo:?} to {hi:?}");
            // As much of it from below as from above, and every one of its faces looks away from the leaf.
            let (over, under) = (area(&leaf, true), area(&leaf, false));
            assert!((over - under).abs() < 1.0e-6 && over >= area(&one, true) * 0.95, "{over} m2 from over it, {under} from under it");
            for t in leaf.indices.chunks_exact(3) {
                let [a, p, q] = [0, 1, 2].map(|k| &leaf.vertices[t[k] as usize]);
                let way = cross(sub(p.position, a.position), sub(q.position, a.position))[1];
                assert!((way > 0.0) == (t[0] < leaf.vertices.len() as u32 / 2), "{detail:?}: a face of the wrong side");
            }
            // Its corners say where on it they are: its foot, its tip, and its two edges on either side of the rib.
            for v in &leaf.vertices {
                let (is, [x, _, z]) = (v.leaf_spot(), v.position);
                assert!(is.kind == apple.kind && (is.along - x * 10.0).abs() < 0.02 && (is.across > 0.501) == (z > 0.008), "{detail:?}: {is:?} at {x} {z}");
            }
            let widest = leaf.vertices.iter().max_by(|a, b| a.position[2].total_cmp(&b.position[2])).expect("corners").position[0];
            assert!(widest > 0.02 && widest < 0.06, "widest {widest} m along it");
            assert!(leaf.vertices.iter().all(|v| v.uv == one.vertices[0].uv), "its colour is the triangle's");
            // The middle of the crown is far off along -z, so the light on both sides leans to +z.
            assert!(leaf.vertices.iter().all(|v| v.direction().z > 0.1), "{:?}", leaf.vertices.iter().map(|v| v.direction()).collect::<Vec<_>>());
        }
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
            // About the triangles of a tree with a crown at most, close by, near and far off (`a_garden_tree_has_a_full_crown`).
            for (what, detail, most) in [("close by", Detail::Close, CLOSE_TRIANGLES + 6_000), ("near", Detail::Full, 34_000), ("far off", Detail::Plain, 3_000)] {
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

    /// A STREET'S CHERRY HAS A CLOSED CROWN (2026-12-28). The orchestrator, of the picture of the first trees a newcomer sees: "tufts of
    /// blossom on bare limbs". From four sides the middle of a round crown is twigs in flower and not sky, more of it than the same tree
    /// has as it grows in the woods.
    #[test]
    fn a_round_crown_is_closed() {
        let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/plants_visual.ron")).expect("data/plants_visual.ron");
        let all = PlantVisualRegistry::from_ron(&text).expect("data/plants_visual.ron parses");
        let round: Vec<_> = all.plants.iter().filter(|(_, def)| def.round_crown.is_some()).collect();
        assert!(round.iter().any(|(id, _)| *id == "cherry_blossom"), "the square's cherries");
        for (id, def) in round {
            let bare = def.pruned.expect("how much of its trunk is bare");
            let cover = |def: &PlantVisualDef, detail| {
                let tree = grown_tree(id, def, 4, 0.0, detail).expect("a tree");
                let mut whole = PlantMeshBuilder::new();
                for (_, m) in &tree.planet.as_ref().expect("the planet's").twigs {
                    let base = whole.vertices.len() as u32;
                    whole.vertices.extend(m.vertices.iter().copied());
                    whole.indices.extend(m.indices.iter().map(|i| i + base));
                }
                let (from, to) = (def.height_m * (bare + (1.0 - bare) * 0.2), def.height_m * (bare + (1.0 - bare) * 0.8));
                covered(&whole, def.spread_m * 1.2, from, to)
            };
            let wild = PlantVisualDef { round_crown: None, ..(*def).clone() };
            let (near, far, was) = (cover(def, Detail::Full), cover(def, Detail::Plain), cover(&wild, Detail::Full));
            assert!(near > 0.9 && far > 0.8 && was < near - 0.15, "{id}: covers {near:.2} near and {far:.2} far off, {was:.2} as it grows in the woods");
        }
    }

    /// THE PLANET'S TREES HAVE THEIR OWN LEAVES AND FLOWERS (2026-12-27): every single leaf near you is of its kind's shape, a maple's of as
    /// many lobes as its recipe says, and what else hangs there is a flower, no part of which is longer than the flower. Until then all
    /// of them were flat triangles 9 cm long, a cherry's blossom too. A flower has its stamens right before
    /// your eyes, and fewer flowers in the recipe are fewer on the tree.
    #[test]
    fn a_planets_tree_has_its_own_leaves_and_flowers() {
        let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/plants_visual.ron")).expect("data/plants_visual.ron");
        let all = PlantVisualRegistry::from_ron(&text).expect("data/plants_visual.ron parses");
        let mut said = Vec::new();
        for id in ["birch", "cherry_blossom", "maple"] {
            let def = all.get(id).expect("a recipe");
            let (leaf, species) = (def.planet_leaf.as_ref().expect("its leaf"), planet_species(def).expect("the planet's"));
            let kind = leaf.shaped.as_ref().expect("its shape").kind;
            let (h, seed) = grows(id, def, 4);
            let built = build_tree_and_cards(&kept(species, def, 0.0), h, seed);
            let blades = built.mesh.vertices.len() / LEAF_VERTICES;
            let pink = built.blossoms.iter().map(|b| b.len()).sum::<usize>() / LEAF_VERTICES;
            assert_eq!(pink > 0, species.blossom_frac > 0.0, "{id}: {pink} blades of blossom");
            let mut lighter = def.clone();
            lighter.planet_leaf.as_mut().expect("its leaf").flowers = TreeFlowers { each: 1, across_m: 0.06, stamens: false };
            for (def, detail) in [(def, Detail::Full), (def, Detail::Close), (&lighter, Detail::Full)] {
                let (leaf, mesh) = (def.planet_leaf.as_ref().expect("its leaf"), grown_tree(id, def, 4, 0.0, detail).expect("a tree").packed);
                let has = leaf.flowers;
                let (mut of_leaves, mut of_flowers) = (0, 0);
                for f in mesh.indices.chunks_exact(3) {
                    let c = [0, 1, 2].map(|k| &mesh.vertices[f[k] as usize]);
                    if c.iter().all(|v| v.leaf_spot().kind == kind) {
                        of_leaves += 1;
                        continue;
                    }
                    let long = (0..3).map(|k| dist(c[k].position, c[(k + 1) % 3].position)).fold(0.0, f32::max);
                    assert!(long < has.across_m + 0.001, "{id}: a triangle {long} m long is no leaf and no flower");
                    of_flowers += 1;
                }
                let lobes = leaf.lobes.map_or(1, |l| l.0 as usize);
                // Two faces of two triangles at least to each leaf or lobe; five petals of four and five stamens of two to a flower.
                assert!(of_leaves >= (blades - pink) * lobes * 4, "{id}: {of_leaves} triangles of leaves for {} leaves", blades - pink);
                let flowers = pink * has.each as usize;
                assert_eq!(of_flowers, flowers * if has.stamens && detail == Detail::Close { 30 } else { 20 }, "{id}");
                said.push(format!("{id} {detail:?}: {} leaves, {of_leaves} triangles; {flowers} flowers, {of_flowers}", blades - pink));
            }
        }
        eprintln!("{}", said.join("\n"));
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
