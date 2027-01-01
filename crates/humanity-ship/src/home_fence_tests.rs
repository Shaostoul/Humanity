//! Hedges and dry-stone walls (home_fence.rs), on the shipped houses with the shipped finishes.

use super::*;
use crate::gardens::GardenPlan;
use crate::home_variety::{Finishes, Finishing, Recipe, Surface, FENCE_CHOICE, TINT_CHOICE};
use crate::ship_structure::{HomeDesign, ShipStructure};
use std::path::{Path, PathBuf};

fn data() -> PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shapes() -> Vec<FenceShape> {
    Finishes::load(&data()).expect("data/homes/finishes.ron").fence_shapes
}

/// Every house there is, with the fence its person may put round the garden (none has one as it is made, 2026-12-31).
fn houses() -> impl Iterator<Item = (&'static str, HomeStructure)> {
    HomeDesign::built_in_of("homestead").map(|id| (id, fenced(id)))
}

fn fenced(id: &str) -> HomeStructure {
    let mut body = HomeDesign::built_in(id).expect("a shipped house").body;
    body.put_fence(true);
    body
}

/// A mesh's triangles, each its corners.
fn triangles<'a>(v: &'a [Vertex], i: &'a [u32]) -> impl Iterator<Item = [Vec3; 3]> + 'a {
    i.chunks_exact(3).map(|t| [0, 1, 2].map(|k| Vec3::from(v[t[k] as usize].position)))
}

fn area(v: &[Vertex], i: &[u32]) -> f32 {
    triangles(v, i).map(|[a, b, c]| (b - a).cross(c - a).length() * 0.5).sum()
}

/// A HEDGE OR A WALL STANDS WHERE THE DESIGN HAS A FENCE ON ITS EDGE, AND NOWHERE ELSE. For every house,
/// both shapes, near and far: every corner is within half the thickness (and a leaf or a cope stone's
/// width) of the line of an edge fence and no taller than it; along each fence something stands every
/// half metre at most of its height; every face looks out, so none is see-through; and it keeps to its
/// triangles. A wall near by is its core, which its stones (stone_wall_tests.rs) are laid over.
///
/// Seen red 2026-12-23 with the sides turned inward: "homestead, dry_stone, near false: its faces close in
/// 6.0 m3 of 30.6".
#[test]
fn a_thick_fence_stands_on_every_edge_fence_and_nowhere_else() {
    let mut fences = 0;
    for (house, body) in houses() {
        let runs = body.edge_fences(0.0, &[], &[]);
        fences += runs.len();
        assert!(runs.iter().map(|r| r.len).sum::<f32>() > 50.0, "{house}: {} fences on its edges", runs.len());
        for shape in shapes() {
            for near in [true, false] {
                let what = format!("{house}, {}, near {near}", shape.id);
                let groups = body.bake_fence(&shape, &[], &[], near);
                let [g] = groups.as_slice() else { panic!("{what}: {} groups", groups.len()) };
                assert_eq!(g.part, ShellPart::Fence);
                let half = shape.thick_m * 0.5;
                for v in &g.vertices {
                    let p = Vec3::from(v.position);
                    let on = runs.iter().any(|r| {
                        let t = (p - r.from).dot(r.along);
                        let s = (p - r.from).dot(r.across());
                        t > -half - 0.06 && t < r.len + half + 0.06 && s.abs() < half + 0.06 && p.y > -0.01 && p.y < r.height + 0.06
                    });
                    assert!(on, "{what}: something at {p:?}, on no fence's line");
                }
                for r in &runs {
                    // The highest thing in each half metre of it.
                    let mut top = vec![0.0f32; (r.len / 0.5).ceil() as usize];
                    let n = top.len();
                    for c in triangles(&g.vertices, &g.indices) {
                        let t = c.map(|p| (p - r.from).dot(r.along));
                        if c.iter().any(|p| (*p - r.from).dot(r.across()).abs() > half + 0.06) {
                            continue;
                        }
                        let (lo, hi) = (t.iter().copied().fold(f32::MAX, f32::min), t.iter().copied().fold(f32::MIN, f32::max));
                        let y = c.iter().map(|p| p.y).fold(0.0, f32::max);
                        for (k, at) in top.iter_mut().enumerate().take(n) {
                            let mid = (k as f32 + 0.5) * r.len / n as f32;
                            if lo <= mid + 0.25 && hi >= mid - 0.25 {
                                *at = at.max(y);
                            }
                        }
                    }
                    let low = top.iter().copied().fold(f32::MAX, f32::min);
                    assert!(low > r.height * 0.85, "{what}: {low:.2} m tall somewhere along a fence of {} m", r.height);
                }
                // What its faces close in, counted by the side they are drawn from: a face turned inward takes
                // away. (Its foot, on the ground, adds nothing.) Leaves lie over a body of their own.
                let within: f32 = triangles(&g.vertices, &g.indices).map(|[a, b, c]| a.dot(b.cross(c)) / 6.0).sum();
                let solid: f32 = runs.iter().map(|r| r.len * r.height * shape.thick_m).sum();
                let (least, most) = if !near { (0.7, 1.05) } else if shape.stones.is_some() { (0.45, 0.8) } else { (0.7, 2.6) };
                assert!(within > solid * least && within < solid * most, "{what}: its faces close in {within:.1} m3 of {solid:.1}");
                let count = g.indices.len() / 3;
                eprintln!("{what}: {count} triangles, {:.2} MB", (g.vertices.len() * 32 + g.indices.len() * 4) as f32 / 1e6);
                assert!(count < if near { 60_000 } else { 200 }, "{what}: {count} triangles");
            }
        }
    }
    assert!(fences >= 15, "{fences} edge fences in all the houses");
}

/// THE GAPS THINGS PASS THROUGH STAY OPEN: a hedge with a gate's cut in the middle of it has nothing
/// there, and one cut from end to end (the walk's join to open ground) is whole.
///
/// Seen red 2026-12-23 with the cuts left out: "left: [(0.0, 34.0)] right: [(0.0, 10.0), (11.2, 22.8)]".
#[test]
fn a_cut_leaves_a_gap_in_a_hedge() {
    let (_, body) = houses().next().expect("a house");
    // The fence on the edge x = 34, its first 34 m.
    let runs = |cuts: &[ShellCut]| body.edge_fences(0.0, cuts, &[]).iter().filter(|r| r.from.x > 33.0 && r.along.x == 0.0).map(|r| (r.from.z, r.len)).collect::<Vec<_>>();
    let cut = |at: f32, width: f32| ShellCut { edge: 1, at, width, base: 0.0, height: 2.1 };
    assert_eq!(runs(&[]), [(0.0, 34.0)]);
    assert_eq!(runs(&[cut(10.0, 1.2)]), [(0.0, 10.0), (11.2, 34.0 - 11.2)]);
    assert_eq!(runs(&[cut(0.0, 55.0)]), [(0.0, 34.0)], "a cut over all of it is no gap");
    // Where the next home's house stands there is no hedge, along all of it too.
    let beside = |from: f32, to: f32| body.edge_fences(0.0, &[], &[(1, from, to)]).iter().filter(|r| r.from.x > 33.0 && r.along.x == 0.0).map(|r| (r.from.z, r.len)).collect::<Vec<_>>();
    assert_eq!(beside(0.0, 21.0), [(21.0, 13.0)]);
    assert!(beside(0.0, 34.0).is_empty());
}

/// NO HEDGE AND NO STONE WALL STANDS IN A HOUSE. The shipped ship as it is drawn, your home on a plot in its middle with
/// each thick fence picked: nothing of any home's fence, neither what is drawn nor the line its leaves or stones are laid
/// along, is under the roof of a house or a greenhouse, yours or a neighbour's; and between your garden and the one behind it
/// the fence still stands.
///
/// The fault (BUG-788, 2026-12-25): the home behind stands its hedge along its whole back edge, 34 m, and 21 m of that are
/// your house and your warm glass, whose backs are on the same line: it stood a quarter of a metre deep in both.
///
/// Seen red 2026-12-25 with every fence left whole: "hedge: a fence 34.0 m long from [34, 0, 0] stands at [34.2, 0.4,
/// 0.25], in a house".
#[test]
fn no_thick_fence_stands_in_a_house() {
    let f = Finishing::load(&data(), "test", std::iter::empty()).expect("the finishes read");
    let rows: Vec<_> = f.finishes().fences.iter().filter(|r| r.shape.is_some()).cloned().collect();
    let looks: Vec<_> = rows.iter().map(|r| f.look(&Surface { look: r.look.clone(), paint: None }).as_group()).collect();
    assert!(rows.len() >= 2);
    for row in &rows {
        let mut ship = ShipStructure::load_and_assemble_shipped(&data(), Some("r0-32-0")).expect("the shipped ship assembles");
        let home = ship.home_zone_index();
        ship.zones[home].body.finishes.insert(FENCE_CHOICE.into(), row.id.clone());
        ship.zones[home].body.put_fence(true);
        // The ground under every roof and greenhouse, 10 cm in from its edges (a hedge may run under a balcony).
        let own = (ship.zones[home].origin, &ship.zones[home].body);
        let theirs = crate::neighbours::designs_as_they_stand(&ship);
        let roofed: Vec<(f32, f32, f32, f32)> = std::iter::once(own)
            .chain(theirs.iter().filter(|(p, _)| p.kind == "homestead").map(|(p, d)| (p.origin, &d.body)))
            .flat_map(|(o, body)| body.floors.iter().filter(|s| s.roof_eaves.is_some() || s.greenhouse.is_some()).map(move |s| (o, s.rect())))
            .map(|(o, (x0, z0, x1, z1))| (o.0 + x0 + 0.1, o.2 + z0 + 0.1, o.0 + x1 - 0.1, o.2 + z1 - 0.1))
            .collect();
        assert!(roofed.len() > 200, "{} roofs", roofed.len());
        let under = |p: Vec3| roofed.iter().any(|(x0, z0, x1, z1)| p.x > *x0 && p.x < *x1 && p.z > *z0 && p.z < *z1);
        let m = ship.generate_meshes();
        let mut looked = 0;
        for run in m.fences.iter().map(|f| (&f.run, f.shape.thick_m * 0.4)) {
            for t in 0..=(run.0.len / 0.25) as usize {
                for side in [-run.1, run.1] {
                    let p = run.0.at(t as f32 * 0.25, side, 0.4);
                    looked += 1;
                    assert!(!under(p), "{}: a fence {:.1} m long from {} stands at {p}, in a house", row.id, run.0.len, run.0.from);
                }
            }
        }
        let mut corners = 0;
        for v in m.trim.iter().filter(|t| looks.contains(&t.look)).flat_map(|t| &t.verts).filter(|v| v.position[1] < 1.0) {
            corners += 1;
            assert!(!under(Vec3::from(v.position)), "{}: a corner of a fence is drawn at {:?}, in a house", row.id, v.position);
        }
        // Your own along the back of your garden: 21 m of it are the back of the house behind.
        let yours: Vec<f32> = m.fences.iter().filter(|f| f.look == row.look && (f.run.from.x - 34.0).abs() < 0.01 && f.run.along.x == 0.0 && f.run.from.z.max(f.run.from.z + f.run.along.z * f.run.len) < 34.5 && f.run.from.z > -0.5).map(|f| f.run.len).collect();
        eprintln!("{}: {looked} spots along {} fences and {corners} corners looked at; along your garden's back: {yours:?} m", row.id, m.fences.len());
        assert!(yours.iter().any(|len| (12.5..14.0).contains(len)), "{}: along your garden's back stand {yours:?} m", row.id);
        assert!(looked > 600 && corners > 100, "{looked} spots, {corners} corners");
    }
}

/// A HOME WITH A HEDGE HAS IT ON ITS EDGES IN PLACE OF THE BOARDS, AND BOARDS WITHIN. The shipped
/// homestead and tower house with each fence picked: a hedge with its leaves or a wall's core is drawn, no
/// board of the design's edge fence is left inside it, and the fence inside the plot (the hens'
/// run, the balcony's rail) is the row its finish names.
///
/// Seen red 2026-12-23 with the shell's boards drawn as well: "homestead: 419 m2 in the look of hedge, whose
/// faces are 158".
#[test]
fn a_home_with_a_hedge_keeps_its_boards_inside_the_plot() {
    let f = Finishing::load(&data(), "test", std::iter::empty()).expect("the finishes read");
    let rows: Vec<_> = f.finishes().fences.iter().filter(|r| r.shape.is_some()).cloned().collect();
    assert!(rows.len() >= 2);
    for id in ["homestead", "homestead_tower"] {
        let design = fenced(id);
        for row in &rows {
            let within = f.finishes().fences.iter().find(|r| Some(&r.id) == row.within.as_ref()).expect("the row within");
            let look = |name: &str| f.look(&Surface { look: name.into(), paint: None }).as_group();
            let drawn = |fence: &str| {
                let picks = [(FENCE_CHOICE, fence), (TINT_CHOICE, "bone")].into_iter().map(|(c, p)| (c.to_string(), p.to_string())).collect();
                HomeStructure { finishes: picks, ..design.clone() }.generate_meshes_open(&[], &[], Some((&f, &[]))).trim
            };
            let with = drawn(&row.id);
            let of = |trim: &[crate::fibonacci::TrimGroup], name: &str| trim.iter().filter(|g| g.look == look(name)).map(|g| area(&g.verts, &g.indices)).sum::<f32>();
            // The hedge as it is made and nothing more in its look: no board stands inside it.
            let shape = f.finishes().fence_shape(row.shape.as_deref().expect("a shape")).expect("its row");
            let made: f32 = design.bake_fence(shape, &[], &[], true).iter().map(|g| area(&g.vertices, &g.indices)).sum();
            let shown = of(&with, &row.look);
            assert!(made > 90.0 && (shown - made).abs() < 1.0, "{id}: {shown:.0} m2 in the look of {}, whose faces are {made:.0}", row.id);
            let inside = of(&with, &within.look);
            let boards = of(&drawn(&within.id), &within.look);
            assert!(inside > 1.0, "{id}: nothing inside the plot is {}", within.id);
            assert!(boards - inside > 90.0, "{id}: {inside:.0} m2 of {} beside {}, {boards:.0} with it all round", within.id, row.id);
        }
    }
}

/// NOTHING GROWS IN A HEDGE. In every garden the recipe deals a homestead, under every house, each bed
/// and plant stands clear of the thickest fence on the plot's edges.
///
/// Seen red 2026-12-23 with one of the orchard's figs by the fence: "homestead, orchard: something at (33.9,
/// 2.5) stands in the fence".
#[test]
fn no_bed_or_plant_stands_in_a_thick_fence() {
    let thick = shapes().iter().map(|s| s.thick_m).fold(0.0, f32::max);
    let recipe = Recipe::load(&data(), "homestead").expect("the homestead's recipe");
    let gardens: Vec<String> = recipe.choices.iter().filter(|c| c.choice == "garden").flat_map(|c| c.options.iter().map(|o| o.pick.clone())).collect();
    assert!(gardens.len() >= 5);
    let mut seen = 0;
    for (house, body) in houses() {
        let runs = body.edge_fences(thick, &[], &[]);
        for garden in &gardens {
            for (id, plan) in GardenPlan::for_plot(&data(), "homestead", house, Some(garden)) {
                let Some(plan) = plan.stood(&body.zones) else { continue };
                for placed in plan.placed() {
                    seen += 1;
                    let (x, z) = placed.at;
                    // A bed is 2 x 1 m, so half a metre from its middle at least.
                    let round = 0.5;
                    let p = Vec3::new(x, 0.0, z);
                    let hit = runs.iter().any(|r| {
                        let (t, s) = ((p - r.from).dot(r.along), (p - r.from).dot(r.across()));
                        t > -round && t < r.len + round && s.abs() < thick * 0.5 + round
                    });
                    assert!(!hit, "{house}, {id}: something at ({x}, {z}) stands in the fence");
                }
            }
        }
    }
    assert!(seen > 500, "only {seen} beds and plants looked at");
}
