//! NEIGHBOURS (increment 2 of docs/design/ship-homes-and-logistics.md, "Meet in the Commons").
//!
//! WHY: since increment 1b every player's home stands on their own plot of the ship, and the game
//! draws only its own. Every other plot was empty floor-less void, so a person walking down First
//! Street saw nothing where their neighbour lives, and saw that neighbour walk out of a wall.
//!
//! WHAT: every plot that stands as itself but the one this game's home stands on
//! (`ShipStructure::standing_neighbours`: the few nearest to where you are, the open ones and the parks,
//! home_cells.rs; every other home is a copy, plot_copies.rs; never a plot the home's own plot
//! sits in or holds) is drawn as its kind's DEFAULT design, the shipped one (`HomeDesign::built_in_ref`),
//! never this player's own edited home: until homes are shared, a neighbour's home looks like the
//! default. With it, the plot's door corridor, and the hole that corridor makes in its own shell
//! and in the shared zone it runs to (the street's wall where the neighbour's corridor arrives). A
//! plot the default design does not fit is not drawn (the rule `assemble` uses for the player's
//! own home, `design_fits_plot`), with one line in the log.
//!
//! THE GARDEN IS EVERYBODY'S TO WALK THROUGH, THE HOUSE IS SHUT (the operator, 2026-12-31: "I can't hop fences. At this point
//! they mostly just seem like a waste on a ship where everyone is united in peaceful harmony."; docs/design/who-may-come-in.md):
//! what stands on a neighbour's plot stops a body where it is drawn (`garden_lines`, `segments`, read by wall_collision.rs), and the doors
//! into its house open for the other players (the neighbour walking home) and never for this one (`house_doors`,
//! `door_panels::panels_of_homes_round`), as do the sliding doors at a walled street's corridor mouths (`neighbour_mouths`). Until then a
//! neighbour's home was render only and the street's edge stopped everybody. It still has no machines (they are not part of a body) and
//! no rooms (so no lights, no "you are in" volume, no sealed-atmosphere bound). What the eye meets agrees with what is drawn (increment
//! 2 review, finding 8): the HUD's sight check (`wall_collision::ship_sight_segments`) sees the neighbours' walls, corridors and doors.
//!
//! BUILT ONCE (increment 2 review, finding 6). Every home rebuild runs `ShipStructure::
//! generate_meshes`, and an editor drag rebuilds every frame; none of what a neighbour draws
//! depends on the player's own home. So the view is kept (`neighbour_view`, one per thread) and
//! made again only when what it is made from changes (`NeighbourKey`: which plot is the home's,
//! the plots, which of them stand, and the shared zones' boxes); each shipped design is parsed once per process
//! (`HomeDesign::built_in_ref`); and one shell is baked per design and door (the same door on the
//! same design bakes the same shell), then moved to each plot that uses it. As you walk other homes stand, and
//! their view is made on a thread of its own (`made_apart`) and given to the game's (`MadeView::keep`).
//!
//! OPEN PLOTS (ship homes increment 5b, docs/design/ship-homes-increment-5b-plan.md section 3.7).
//! A plot this game holds a working household permit for is OPEN (`ShipStructure::open`, set by
//! engine/household.rs), and for this player alone its doors open, those into the house and its corridor's
//! (`mouths_by_plot`, door_panels.rs), and while this player stands there its
//! design's own placed lights come on (`design_lights_of`, engine/home_meshes.rs `home_lights`),
//! charged to nobody's meter. These are queries on the view already made, so opening or closing a plot that
//! stands anyway bakes nothing; one that stood as a copy is baked, and the home's meshes made again
//! (engine/household_world.rs `apply_open`).
//!
//! FINISHED PLOT BY PLOT (2026-12-22, docs/design/home-grid.md 13.6 rung 4). Every home of a kind
//! has the same walls, and each is finished as its plot was dealt (`home_variety::Finishing`): the
//! house's walls, the fences and the painted frames in their plot's looks, and the plot's own roof
//! over the house (`HomeStructure::bake_roof`). Those pieces go into the trim family, one group a look
//! however many homes wear it; the rest of the shell is drawn as it was. One shell is still baked per
//! design and door, and one roof per design and shape.
//!
//! It replaces the v0.638 clone tiling (`HomeStructure::tile_home_clones`, which stamped the
//! player's OWN home into every slot of a residential district and laid walkway connectors between
//! the slots; increment 1a switched it off because the clones overlapped the Commons).

use humanity_core::vertex::Vertex;
use crate::fibonacci::{HomesteadMeshes, TrimGroup};
use crate::home_structure::{glass_slab_face_alpha, PlacedLight, ShellBake, ShellCut, ShellGroup, ShellPart, GLASS_ROOF_RGBA, GLASS_ROOF_TYPE};
use crate::home_fence::{moved, Lines, Stretch};
use crate::home_variety::Finishing;
use crate::shown_home::{House, ShownHome};
use crate::ship_structure::{
    design_fits_plot, end_mouth_cut, push_corridor_tube, CorridorGeom, CorridorMouth, HomeDesign, Plot, ShipStructure,
};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// One neighbour as this game draws it: its plot, the design drawn there (one of its kind's shipped
/// designs, the one its recipe deals it: `home_variety::design_of`) with its id, and its door corridor
/// (None when the corridor does not resolve: the home is then drawn shut, as the ship file's
/// validation would have refused it anyway).
pub struct Neighbour {
    pub plot: Plot,
    pub design_id: &'static str,
    pub design: House,
    pub tube: Option<CorridorGeom>,
}

/// Every neighbour of one ship, the holes their corridors make in its zones, and
/// everything they draw, baked once (`neighbour_view`).
pub struct NeighbourView {
    pub neighbours: Vec<Neighbour>,
    /// (zone index, the hole, the index in `neighbours` of the one whose corridor makes it) for
    /// each neighbour corridor's end on a shared zone.
    zone_cuts: Vec<(usize, ShellCut, usize)>,
    /// The neighbours' shells and corridor tubes, ready to append (`draw_into`).
    meshes: HomesteadMeshes,
    /// How many shells were baked for it: one per (design, door), however many plots use it.
    // Read only by the tests that prove one bake per (design, door).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) shells_baked: usize,
}

/// What says which plots stand (`ShipStructure::standing_neighbours`): how many, round where, and the open ones.
#[derive(Clone, PartialEq)]
struct Asked {
    stand: Option<crate::home_cells::Stand>,
    around: Option<(f32, f32)>,
    open: BTreeSet<String>,
}

/// The home shown as its owner built it (`ShownHome::n`).
fn shown_of(ship: &ShipStructure) -> Option<u64> {
    ship.shown.as_ref().map(|s| s.n)
}

impl Asked {
    fn of(ship: &ShipStructure) -> Asked {
        Asked { stand: ship.stand, around: ship.around, open: ship.open.plots.clone() }
    }
}

/// What a ship's neighbours are made from, and so when the view must be made again: which plot
/// the home stands on (None while it is put away, or for a ship file on its own), every plot and which stand, and
/// each zone's id and box (a corridor runs to a zone's face and cuts its wall). The player's own
/// home's walls, lights and rooms are not in it: an edit of the home never re-bakes a neighbour.
/// It is held against the ship many times a frame, so it is compared where it stands (`same_ship`), never copied.
struct NeighbourKey {
    own: Option<String>,
    plots: Vec<Plot>,
    /// Which of them stand, and what was asked when that was worked out.
    stand: Vec<String>,
    asked: Asked,
    zones: Vec<(String, (f32, f32, f32), f32, f32, f32)>,
    /// The shared zones' open edges, which say whether a front walk crosses open ground
    /// (`ship_structure::OpenGround`) or is a tube with doors.
    open: Vec<Vec<crate::home_structure::OpenSpan>>,
    /// Whether the neighbours' glass is drawn as glass (`glass_drawn`; false is the red twin).
    glass: bool,
    /// Whether the trim is baked (room_trim.rs `trim_drawn`; the showcase's `room_trim`).
    trim: bool,
    /// The edits of the files the homes are finished from (`home_variety::finish_edits`).
    finish_edits: u64,
    /// The player's own half of the room shared with the home behind, whose other half that one is drawn with (joined.rs).
    shares: Option<crate::joined::Half>,
    shown: Option<u64>,
    /// Where the player's own house stands on its plot's edges: a neighbour's hedge leaves that out (home_fence.rs).
    own_walls: Vec<Stretch>,
}

impl NeighbourKey {
    fn of(ship: &ShipStructure) -> NeighbourKey {
        NeighbourKey {
            own: ship.home_plot().map(|p| p.id.clone()),
            plots: ship.plots.clone(),
            stand: standing_ids(ship),
            asked: Asked::of(ship),
            zones: ship
                .zones
                .iter()
                .map(|z| (z.id.clone(), z.origin, z.body.width, z.body.depth, z.body.height))
                .collect(),
            open: ship.zones.iter().filter(|z| z.id != crate::ship_structure::HOME_ZONE_ID).map(|z| z.body.open_shell.clone()).collect(),
            glass: glass_drawn(),
            trim: crate::room_trim::trim_drawn(),
            finish_edits: crate::home_variety::finish_edits(),
            shares: crate::joined::own_half(ship),
            shown: shown_of(ship),
            own_walls: crate::home_fence::own_walls(ship).collect(),
        }
    }

    /// Whether `ship` is the one this was made of, whichever of its homes stand.
    fn same_ship(&self, ship: &ShipStructure) -> bool {
        let boxes = |((id, at, w, d, h), z): (&(String, (f32, f32, f32), f32, f32, f32), &crate::ship_structure::ShipZone)| {
            *id == z.id && *at == z.origin && (*w, *d, *h) == (z.body.width, z.body.depth, z.body.height)
        };
        let shared = ship.zones.iter().filter(|z| z.id != crate::ship_structure::HOME_ZONE_ID).map(|z| &z.body.open_shell);
        self.own.as_deref() == ship.home_plot().map(|p| p.id.as_str())
            && self.plots == ship.plots
            && self.zones.len() == ship.zones.len()
            && self.zones.iter().zip(&ship.zones).all(boxes)
            && self.open.iter().eq(shared)
            && (self.glass, self.trim) == (glass_drawn(), crate::room_trim::trim_drawn())
            && self.finish_edits == crate::home_variety::finish_edits()
            && crate::joined::own_half_is(ship, &self.shares)
            && self.shown == shown_of(ship)
            && self.own_walls.iter().copied().eq(crate::home_fence::own_walls(ship))
    }
}

/// The plots that stand, by id, in the ship's order.
fn standing_ids(ship: &ShipStructure) -> Vec<String> {
    ship.standing_neighbours().iter().map(|p| p.id.clone()).collect()
}

/// THE NEIGHBOURS' GLASS (2026-11-14, BUG-307): their glass roofs and glass slabs drawn as glass,
/// where the frame draws the player's own (`HomeStructure::bake_shell`), and the hull's plating open
/// over a glass roof as over a glass zone roof (hull.rs `hull_geom`), so the near sun view lets the
/// sun through a neighbour's roof exactly as through your own. False is the red twin, the
/// all-opaque bake and the shut plating of before, which put every neighbour's yard in shade at
/// noon: showcase
/// `{"neighbour_glass":"0"}` (src/engine/ipc.rs), the same-boot A/B. Process-wide, read into the
/// view's key, so flipping it bakes the view again at the next rebuild.
static GLASS_DRAWN: AtomicBool = AtomicBool::new(true);

/// Whether the neighbours' glass is drawn as glass (`GLASS_DRAWN`).
pub fn glass_drawn() -> bool {
    GLASS_DRAWN.load(Ordering::Relaxed)
}

/// Set `GLASS_DRAWN`; true when it changed (the caller rebuilds the home's meshes then).
pub fn set_glass_drawn(on: bool) -> bool {
    GLASS_DRAWN.swap(on, Ordering::Relaxed) != on
}

thread_local! {
    /// The views made on this thread, what each was made from and the level it was cut at (None:
    /// whole). At most two: a game runs one ship, every reader in one rebuild (the meshes, the
    /// hull, the sight lines, the doors) asks for the same whole view, and the Maps page's level
    /// (Maps increment 3, `neighbour_view_at`) is the second, so moving between the two re-bakes
    /// neither.
    static VIEW: RefCell<Vec<(NeighbourKey, Option<u32>, Arc<NeighbourView>)>> = const { RefCell::new(Vec::new()) };
    /// How many views this thread has made (the test that an edit of the home makes none).
    static MADE: Cell<usize> = const { Cell::new(0) };
}

/// How many neighbour views this thread has made since it started (tests only read it).
#[cfg(test)]
pub(crate) fn views_made() -> usize {
    MADE.with(|m| m.get())
}

/// Held by a test that counts the views made, and by the one that counts an edit of the finishes: that
/// count is the whole process's and is in the view's key, so an edit counted beside a counting test
/// makes it a view it did not ask for.
#[cfg(test)]
pub(crate) fn views_alone() -> std::sync::MutexGuard<'static, ()> {
    static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    ALONE.lock().unwrap_or_else(|e| e.into_inner())
}

/// The neighbours of `ship` (see the module comment): kept from the last call on this thread
/// while what they are made from is unchanged (`NeighbourKey`), else made afresh
/// (`make_view`). Cheap to call from every reader of one rebuild.
pub fn neighbour_view(ship: &ShipStructure) -> Arc<NeighbourView> {
    neighbour_view_at(ship, None)
}

/// `neighbour_view` with every neighbour's home CUT AWAY at the ship level whose floor is `level`
/// (ship metres; Maps increment 3, ship/levels.rs): each design drawn as `HomeStructure::cut_away`
/// leaves it at the storey that level is on, the rule the build editor and the map's own zones
/// are cut by. None is the whole view. The holes, doors and lights are the whole view's.
pub fn neighbour_view_at(ship: &ShipStructure, level: Option<f32>) -> Arc<NeighbourView> {
    let lv = level.map(f32::to_bits);
    let asked = Asked::of(ship);
    VIEW.with(|slot| {
        let mut views = slot.borrow_mut();
        let is = |(k, l, _): &(NeighbourKey, Option<u32>, Arc<NeighbourView>)| *l == lv && k.same_ship(ship);
        let hit = views.iter().position(|v| v.0.asked == asked && is(v)).or_else(|| {
            // Asked from somewhere else, or with another plot open, the same homes may stand.
            let stand = standing_ids(ship);
            let i = views.iter().position(|v| v.0.stand == stand && is(v))?;
            views[i].0.asked = asked;
            Some(i)
        });
        if let Some(i) = hit {
            let hit = views.remove(i);
            let v = hit.2.clone();
            views.push(hit);
            return v;
        }
        let key = NeighbourKey::of(ship);
        let view = Arc::new(make_view(ship, level, key.glass));
        MADE.with(|m| m.set(m.get() + 1));
        hold(&mut views, (key, lv, view.clone()));
        view
    })
}

/// Hold one view more, and of the older ones the last alone.
fn hold(views: &mut Vec<(NeighbourKey, Option<u32>, Arc<NeighbourView>)>, made: (NeighbourKey, Option<u32>, Arc<NeighbourView>)) {
    views.push(made);
    if views.len() > 2 {
        views.remove(0);
    }
}

/// A view made on another thread than the one that reads it, with what it was made from.
pub struct MadeView {
    key: NeighbourKey,
    view: Arc<NeighbourView>,
}

/// The neighbours of `ship` as this thread sees them, to be given to another (`MadeView::keep`).
pub fn made_apart(ship: &ShipStructure) -> MadeView {
    MadeView { view: neighbour_view(ship), key: NeighbourKey::of(ship) }
}

impl MadeView {
    pub fn view(&self) -> &Arc<NeighbourView> {
        &self.view
    }

    /// This thread's readers find it from here on (`neighbour_view`), as long as their ship is the one it was made of.
    pub fn keep(self) -> Arc<NeighbourView> {
        VIEW.with(|slot| hold(&mut slot.borrow_mut(), (self.key, None, self.view.clone())));
        self.view
    }
}

/// `view`, another thread's, is what this one sees round `ship` too, so that nothing is made again.
pub fn seen_here(ship: &ShipStructure, view: Arc<NeighbourView>) {
    MadeView { key: NeighbourKey::of(ship), view }.keep();
}

/// Make the view: each neighbour plot with the shipped design it is dealt, its door corridor from
/// that design's box, the hole its corridor makes in the shared zone it runs to, and the meshes,
/// one shell baked per (design, door, storey cut) and moved to each plot that uses it. A plot
/// whose kind has no built-in design, or whose design does not fit it, is left out. Pure but for
/// the log line. `level`: the ship level each home is cut away at (`neighbour_view_at`); `glass`:
/// their glass drawn as glass (`GLASS_DRAWN`).
fn make_view(ship: &ShipStructure, level: Option<f32>, glass: bool) -> NeighbourView {
    let dir = humanity_core::storage::data_dir();
    let standing = ship.standing_neighbours();
    let mut looks = looks_of(&dir, &ship.id, &standing);
    // A home that is shown wears what its owner chose, and not what its plot was dealt.
    if let Some(shown) = &ship.shown {
        looks.remove(&shown.plot);
    }
    let (neighbours, zone_cuts) = on_plots(&ship.into(), standing, &looks);
    let finishing = Finishing::of_picks(&dir, looks);
    let lines = Lines::of(ship);
    let walled: Vec<Vec<Stretch>> = neighbours.iter().map(|n: &Neighbour| lines.taken(n.plot.origin, &n.design.body)).collect();
    let (meshes, shells_baked) = bake(&neighbours, &walled, level, glass, finishing.as_ref());
    NeighbourView { neighbours, zone_cuts, meshes, shells_baked }
}

/// The plots this player walks onto besides their own (`ShipStructure::plots_walked_onto`), with nothing drawn: what stands on
/// each and the hole its way in makes. Of the homes those that stand as themselves and the open ones, and every park: one a
/// thousand metres off has its walls and its open side from the start, and on a server, where nobody stands anywhere
/// (wall_collision.rs).
pub fn walked_onto(at: &crate::zone_finder::Zones) -> NeighbourView {
    let open = at.ship.plots_walked_onto();
    plain(at, at.ship.neighbour_plots().filter(|p| open.contains(&p.id)).collect())
}

/// Every park and commons, in the same way: the same in every player's game.
pub fn parks(at: &crate::zone_finder::Zones) -> NeighbourView {
    plain(at, at.ship.neighbour_plots().filter(|p| crate::ring_plots::shared_cell_plot(&p.id).is_some()).collect())
}

fn plain(at: &crate::zone_finder::Zones, plots: Vec<&Plot>) -> NeighbourView {
    let looks = looks_of(&humanity_core::storage::data_dir(), &at.ship.id, &plots);
    let (neighbours, zone_cuts) = on_plots(at, plots, &looks);
    NeighbourView { neighbours, zone_cuts, meshes: empty_meshes(), shells_baked: 0 }
}

/// What stands on each of `plots` in the shipped design it is dealt, the holes their ways in make in the shared zones
/// (`NeighbourView::zone_cuts`). `looks`: what each plot was dealt.
fn on_plots(at: &crate::zone_finder::Zones, plots: Vec<&Plot>, looks: &Looks) -> (Vec<Neighbour>, Vec<(usize, ShellCut, usize)>) {
    let ship = at.ship;
    let mut neighbours = Vec::new();
    let mut zone_cuts = Vec::new();
    let joined = crate::joined::behind(ship);
    for plot in plots {
        // The home that shares a room with the player's own is its kind's first house with the other half on it.
        let shares = joined.as_ref().filter(|j| j.plot == plot.id);
        let look = looks.get(&plot.id).filter(|_| shares.is_none());
        let Some((design_id, design)) = crate::home_variety::design_of(&plot.kind, look) else { continue };
        let shown = ShownHome::at(ship, &plot.id).filter(|_| shares.is_none());
        let design = shares.map_or(design, |j| j.design);
        if let Err(e) = design_fits_plot(design, plot) {
            log::warn!("Neighbours: plot {} is not drawn: {e}", plot.id);
            continue;
        }
        // Its way in runs from its own house, which `plot_door_tube_by` turns itself: turned again it is as its file has it.
        let own = shown.map(|s| s.design.on(plot).into_owned());
        let tube = ship.plot_door_tube_by(at, plot, Some(own.as_ref().unwrap_or(design))).ok();
        if let Some(g) = &tube {
            let z = &ship.zones[g.to_zone_idx];
            let cut = end_mouth_cut(z.origin_vec(), z.body.width, z.body.depth, z.body.height, g, g.end_to, g.end_from);
            zone_cuts.push((g.to_zone_idx, cut, neighbours.len()));
        }
        // As it stands: turned half round in an odd row.
        let design = match (shares, shown) {
            (Some(j), _) if plot.half_turn() => House::Shipped(j.turned),
            (Some(j), _) => House::Shipped(j.design),
            (None, Some(own)) => House::Shown(own.clone()),
            (None, None) => House::Shipped(HomeDesign::built_in_on(design_id, plot).unwrap_or(design)),
        };
        neighbours.push(Neighbour { plot: plot.clone(), design_id, design, tube });
    }
    (neighbours, zone_cuts)
}

/// Where people step from one garden into the next, or onto the street, an alley or a park beside it: the cuts in the walking lines of
/// both, for the ship's rooms (your own home is one) and for each neighbour (`NeighbourView::garden_lines`).
#[derive(Default)]
pub struct GardenLines {
    rooms: Vec<(usize, ShellCut)>,
    homes: Vec<Vec<ShellCut>>,
}

impl GardenLines {
    pub fn room_cuts(&self, zi: usize) -> impl Iterator<Item = ShellCut> + '_ {
        self.rooms.iter().filter(move |(z, _)| *z == zi).map(|(_, c)| *c)
    }
}

/// How far `at`, a spot on the floor (x, z), is from the house on the neighbour's plot `id` as this player sees it, metres: 0 in it. None
/// while that home does not stand as itself.
pub fn off_house(ship: &ShipStructure, id: &str, at: (f32, f32)) -> Option<f32> {
    let view = neighbour_view(ship);
    let n = view.neighbours.iter().find(|n| n.plot.id == id)?;
    let (o, size) = (glam::Vec3::from(n.plot.origin), glam::Vec3::from(n.plot.size));
    let at = humanity_core::round_the_ring::counted_near(glam::Vec3::new(at.0, o.y, at.1), o + size * 0.5, ship.round_m()) - o;
    let off = |house: &crate::indoors::Indoors| house.off(at.x, at.z);
    match &n.design {
        House::Shown(s) => Some(off(&s.indoors)),
        House::Shipped(_) => crate::indoors::ShippedHouse::on(n.design_id, n.plot.half_turn()).map(|house| off(&house.indoors)),
    }
}

/// What each plot was dealt, by its id.
type Looks = std::collections::BTreeMap<String, crate::home_variety::PlotLook>;

fn looks_of(dir: &std::path::Path, ship_id: &str, plots: &[&Plot]) -> Looks {
    crate::home_variety::looks_of_plots(dir, ship_id, plots.iter().map(|p| (p.id.as_str(), p.kind.as_str())))
}

/// Every other home of `ship`, those drawn as copies too, with its design as it stands on its plot: turned half round in
/// an odd row, with the other half of the room it shares with the player's own, or as its owner built it where it is shown.
pub(crate) fn designs_as_they_stand(ship: &ShipStructure) -> Vec<(&Plot, &HomeDesign)> {
    let plots: Vec<&Plot> = ship.neighbour_plots().collect();
    let looks = looks_of(&humanity_core::storage::data_dir(), &ship.id, &plots);
    let joined = crate::joined::behind(ship);
    let stands = |plot: &Plot| match (joined.as_ref().filter(|j| j.plot == plot.id), ShownHome::at(ship, &plot.id)) {
        (Some(j), _) => Some(if plot.half_turn() { j.turned } else { j.design }),
        (None, Some(shown)) => Some(&shown.design),
        (None, None) => {
            let (id, design) = crate::home_variety::design_of(&plot.kind, looks.get(&plot.id))?;
            Some(HomeDesign::built_in_on(id, plot).unwrap_or(design))
        }
    };
    plots.into_iter().filter_map(|p| Some((p, stands(p)?))).collect()
}

/// The storey of neighbour `n`'s design that ship level `level` (its floor, ship metres) cuts at,
/// when something of the design is above it (`HomeStructure::cut_away`), else None (drawn whole).
fn storey_cut(n: &Neighbour, level: Option<f32>) -> Option<usize> {
    let y = level?;
    let body = &n.design.body;
    let k = crate::home_structure::storey_index(&body.storeys(), y - n.plot.origin.1);
    (k + 1 < body.storeys().len()).then_some(k)
}

/// The door a neighbour's home has, as a hole in its own shell where its corridor leaves (in the
/// shell's own terms, an edge and a distance along it, so the same door on the same design is the
/// same cut on every plot).
fn own_cut(n: &Neighbour) -> Option<ShellCut> {
    let g = n.tube.as_ref()?;
    let b = &n.design.body;
    let o = glam::Vec3::new(n.plot.origin.0, n.plot.origin.1, n.plot.origin.2);
    Some(end_mouth_cut(o, b.width, b.depth, b.height, g, g.end_from, g.end_to))
}

/// Append index-offset copies of `from`, moved by `o`, onto `into`.
fn append_moved(into: &mut (Vec<Vertex>, Vec<u32>), from: &(Vec<Vertex>, Vec<u32>), o: (f32, f32, f32)) {
    append_to(&mut into.0, &mut into.1, (&from.0, &from.1), o);
}

/// The same, onto corners and triangles that are kept apart.
fn append_to(verts: &mut Vec<Vertex>, indices: &mut Vec<u32>, from: (&[Vertex], &[u32]), o: (f32, f32, f32)) {
    let base = verts.len() as u32;
    verts.extend(from.0.iter().map(|v| {
        let mut v = *v;
        v.position[0] += o.0;
        v.position[1] += o.1;
        v.position[2] += o.2;
        v
    }));
    indices.extend(from.1.iter().map(|i| i + base));
}

/// Every neighbour's shell (`HomeStructure::bake_shell`, its door cut through it) at its plot's
/// origin: the opaque parts merged into colour groups the way the district fillers are, its floors and
/// ceilings a mesh a material, and, with
/// `glass`, its glass roof into the ceilings (the transparent ceiling pass the zones' glass roofs
/// are drawn in, so the near sun view's partial casters dim the sun through it as through your own
/// roof) and its glass slabs into one see-through floor in the glass roof's look (the glass floors
/// the frame draws with the glass walls); without, the all-opaque bake of before, the red twin.
/// And its corridor tube (`push_corridor_tube`, the one a ship corridor is drawn with). One bake
/// per (design, door, storey cut): plots sharing all three share the bake, moved. No room is
/// registered for either. Returns the meshes and how many shells it baked. `level`: the ship
/// level each home is cut away at (Maps increment 3), None whole; a home cut away wears no roof.
/// `finishing`: how each plot's home is finished; None draws every one in its design's materials. `walled`: for each, where
/// the houses of the homes beside it stand on its plot's edges.
fn bake(neighbours: &[Neighbour], walled: &[Vec<Stretch>], level: Option<f32>, glass: bool, finishing: Option<&Finishing>) -> (HomesteadMeshes, usize) {
    let mut out = empty_meshes();
    let mut shells: Vec<(&HomeDesign, Option<ShellCut>, Option<usize>, ShellBake)> = Vec::new();
    let mut groups: std::collections::HashMap<[i32; 3], (Vec<Vertex>, Vec<u32>, [f32; 3])> = std::collections::HashMap::new();
    let mut glass_slabs: (Vec<Vertex>, Vec<u32>) = (Vec::new(), Vec::new());
    // The see-through walls and the greenhouses' roofs, a mesh a glass (its rgba) across every home.
    let mut panes: Vec<([f32; 4], (Vec<Vertex>, Vec<u32>))> = Vec::new();
    let mut roofs: Vec<(&HomeDesign, String, Vec<ShellGroup>)> = Vec::new();
    let mut fences: Vec<(&HomeDesign, String, Option<ShellCut>, &[Stretch], Vec<ShellGroup>)> = Vec::new();
    let mut flowers: Vec<(&HomeDesign, String, Vec<ShellGroup>)> = Vec::new();
    for (n, walled) in neighbours.iter().zip(walled) {
        let cut = own_cut(n);
        let storey = storey_cut(n, level);
        let at = match shells.iter().position(|(d, c, k, _)| std::ptr::eq(*d, &*n.design) && *c == cut && *k == storey) {
            Some(at) => at,
            None => {
                let cuts: Vec<ShellCut> = cut.into_iter().collect();
                let body = storey.and_then(|k| n.design.body.cut_away(k));
                let body = body.as_ref().unwrap_or(&n.design.body);
                let mut shell = body.bake_shell(&cuts, glass);
                // The player walks about in a room they share, and in a home that is shown: its walls wear the house's finish
                // outside only, and its trim is whole, as in their own home.
                if crate::joined::line_cut(&n.design.body).is_some() || matches!(n.design, House::Shown(_)) {
                    shell.opaque = crate::home_exterior::finished_outside(shell.opaque, &n.design.body);
                    shell.trim = crate::room_trim::bake_trim(body, &cuts, crate::room_trim::TrimDetail::Full);
                }
                shells.push((&n.design, cut, storey, shell));
                shells.len() - 1
            }
        };
        let o = n.plot.origin;
        let shell = &shells[at].3;
        let finished = finishing.and_then(|f| Some((f, f.of(&n.plot.id).or_else(|| f.of_design(&n.design.body))?)));
        // A piece in its plot's finish, or in the design's own colour for a part its plot does not finish.
        let mut draw = |g: &ShellGroup| {
            if let Some(look) = finished.as_ref().and_then(|(f, finish)| Some(f.look(finish.surface(g.part)?).as_group())) {
                let group = TrimGroup { verts: g.vertices.clone(), indices: g.indices.clone(), look };
                TrimGroup::merge_into(&mut out.trim, vec![group], glam::Vec3::new(o.0, o.1, o.2));
                return;
            }
            let (faces, rgb) = ((g.vertices.as_slice(), g.indices.as_slice()), &g.colour);
            // A floor and a ceiling in their material's pattern, a mesh a look across every home, as your own home's are: the two
            // halves of a shared room meet in the middle of its floor.
            if let Some(kind) = g.floor {
                let look = [rgb[0], rgb[1], rgb[2], 1.0];
                let at = out.floors.iter().position(|(_, _, c, k)| (*c, *k) == (look, kind)).unwrap_or_else(|| {
                    out.floors.push((Vec::new(), Vec::new(), look, kind));
                    out.floors.len() - 1
                });
                let (verts, indices, ..) = &mut out.floors[at];
                append_to(verts, indices, faces, o);
                return;
            }
            let key = [(rgb[0] * 64.0) as i32, (rgb[1] * 64.0) as i32, (rgb[2] * 64.0) as i32];
            let (verts, indices, _) = groups.entry(key).or_insert_with(|| (Vec::new(), Vec::new(), *rgb));
            append_to(verts, indices, faces, o);
        };
        if let Some((shape, false)) = finished.as_ref().and_then(|(f, finish)| Some((f.roof(finish)?, storey.is_some()))) {
            let at = roofs.iter().position(|(d, s, _)| std::ptr::eq(*d, &*n.design) && *s == shape.id).unwrap_or_else(|| {
                roofs.push((&n.design, shape.id.clone(), n.design.body.bake_roof(shape)));
                roofs.len() - 1
            });
            roofs[at].2.iter().for_each(&mut draw);
        }
        if let Some((row, false)) = finished.as_ref().and_then(|(f, finish)| Some((f.flowers(finish)?, storey.is_some()))) {
            let at = flowers.iter().position(|(d, id, _)| std::ptr::eq(*d, &*n.design) && *id == row.id).unwrap_or_else(|| {
                flowers.push((&n.design, row.id.clone(), n.design.body.bake_flowers(row, true)));
                flowers.len() - 1
            });
            flowers[at].2.iter().for_each(&mut draw);
        }
        // A hedge or a wall on the plot's edges stands in place of the shell's boards there.
        let thick = finished.as_ref().and_then(|(f, finish)| f.fence(finish));
        if let Some(shape) = thick {
            let at = fences.iter().position(|(d, s, c, w, _)| std::ptr::eq(*d, &*n.design) && *s == shape.id && *c == cut && *w == walled.as_slice()).unwrap_or_else(|| {
                fences.push((&n.design, shape.id.clone(), cut, walled.as_slice(), n.design.body.bake_fence(shape, cut.as_slice(), walled, true)));
                fences.len() - 1
            });
            fences[at].4.iter().for_each(&mut draw);
        }
        let runs = finished.as_ref().map_or_else(Vec::new, |(f, finish)| f.fence_runs(finish, &n.design.body, cut.as_slice(), walled));
        out.fences.extend(moved(runs, glam::Vec3::new(o.0, o.1, o.2)));
        shell.opaque.iter().filter(|g| thick.is_none() || g.part != ShellPart::Fence).for_each(&mut draw);
        // Its trim at low detail (room_trim.rs `TrimDetail::Coarse`), in the trim family with the
        // player's own: one draw per trim look across every home.
        TrimGroup::merge_into(&mut out.trim, shell.trim.clone(), glam::Vec3::new(o.0, o.1, o.2));
        append_moved(&mut glass_slabs, &shell.glass_slabs, o);
        for (v, i, c) in &shell.glass_walls {
            let at = panes.iter().position(|(have, _)| have == c).unwrap_or_else(|| {
                panes.push((*c, Default::default()));
                panes.len() - 1
            });
            append_moved(&mut panes[at].1, &(v.clone(), i.clone()), o);
        }
        append_moved(&mut out.ceilings, &shell.glass_roof, o);
        append_moved(&mut out.roof_frame, &shell.glass_roof_frame, o);
        if let Some(g) = &n.tube {
            push_corridor_tube(&mut out, g, n.design.body.shell_material);
        }
    }
    let mut list: Vec<_> = groups.into_iter().collect();
    list.sort_by_key(|(k, _)| *k);
    out.material_walls.extend(list.into_iter().map(|(_, (v, i, c))| (v, i, [c[0], c[1], c[2], 1.0])));
    if !glass_slabs.0.is_empty() {
        let g = GLASS_ROOF_RGBA;
        out.floors.push((glass_slabs.0, glass_slabs.1, [g[0], g[1], g[2], glass_slab_face_alpha()], GLASS_ROOF_TYPE));
    }
    out.floors.extend(panes.into_iter().map(|(c, (v, i))| (v, i, c, GLASS_ROOF_TYPE)));
    (out, shells.len())
}

/// A `HomesteadMeshes` with nothing in it.
fn empty_meshes() -> HomesteadMeshes {
    HomesteadMeshes {
        floors: Vec::new(),
        walls: (Vec::new(), Vec::new()),
        material_walls: Vec::new(),
        trim: Vec::new(),
        windows: (Vec::new(), Vec::new()),
        mirrors: (Vec::new(), Vec::new()),
        ceilings: (Vec::new(), Vec::new()),
        ceilings_opaque: (Vec::new(), Vec::new()),
        // Filled by `bake`: a neighbour's glass roof's glazing bars (`ShellBake::glass_roof_frame`).
        roof_frame: (Vec::new(), Vec::new()),
        room_info: Vec::new(),
        fences: Vec::new(),
    }
}

/// Append index-offset copies of `from` onto `into`.
fn append(into: &mut (Vec<Vertex>, Vec<u32>), from: &(Vec<Vertex>, Vec<u32>)) {
    let base = into.0.len() as u32;
    into.0.extend_from_slice(&from.0);
    into.1.extend(from.1.iter().map(|i| i + base));
}

impl NeighbourView {
    /// The holes neighbour corridors make in zone `zi`'s shell.
    pub fn zone_cuts(&self, zi: usize) -> impl Iterator<Item = ShellCut> + '_ {
        self.zone_cuts.iter().filter(move |(z, ..)| *z == zi).map(|(_, c, _)| *c)
    }

    /// The neighbour drawn on `plot` (its ship-file id), None when that plot is not drawn as a
    /// neighbour's (the home's own plot, one its design does not fit, or no such plot).
    pub fn on_plot(&self, plot: &str) -> Option<&Neighbour> {
        self.neighbours.iter().find(|n| n.plot.id == plot)
    }

    /// The design's own placed lights of the neighbour on `plot`, and the plot's origin they are
    /// offset by (a design's lights are in its own local metres); None when no neighbour is drawn
    /// there. For the open plot this player stands in (ship homes 5b, `OpenPlots::lit`): those
    /// lights are drawn and never added to a zone, so no meter counts them (`lighting_watts`
    /// reads the zones only).
    pub fn design_lights_of(&self, plot: &str) -> Option<(&[PlacedLight], glam::Vec3)> {
        let n = self.on_plot(plot)?;
        Some((n.design.body.lights.as_slice(), glam::Vec3::new(n.plot.origin.0, n.plot.origin.1, n.plot.origin.2)))
    }

    /// Everything the neighbours draw, baked when the view was made (`bake`).
    pub fn meshes(&self) -> &HomesteadMeshes {
        &self.meshes
    }

    /// Whether a neighbour's front walk is a tube with doors, as on a ship whose streets have walls: it opens a hole in its
    /// street's wall, so the ship's own meshes and its doors change with the homes that stand. On the shipped ship
    /// every one crosses open ground.
    pub fn walled(&self) -> bool {
        self.neighbours.iter().any(|n| n.tube.as_ref().is_some_and(|g| g.ground.is_none()))
    }

    /// Append everything the neighbours draw to `out`: copies of the meshes baked when the view
    /// was made (`bake`, which fills the floors, the opaque walls, the two ceiling buffers and the
    /// trim).
    pub fn draw_into(&self, out: &mut HomesteadMeshes) {
        let m = &self.meshes;
        out.floors.extend(m.floors.iter().cloned());
        out.material_walls.extend(m.material_walls.iter().cloned());
        append(&mut out.ceilings, &m.ceilings);
        append(&mut out.ceilings_opaque, &m.ceilings_opaque);
        append(&mut out.roof_frame, &m.roof_frame);
        // Their trim at low detail, merged into the player's own trim groups by look (one draw a look).
        TrimGroup::merge_into(&mut out.trim, m.trim.clone(), glam::Vec3::ZERO);
        out.fences.extend(m.fences.iter().cloned());
    }

    /// Every neighbour corridor's door mouths, both ends (`ShipStructure::tube_mouths`): where the
    /// sliding door pairs that open only for the other players stand (door_panels.rs).
    pub fn neighbour_mouths(&self, ship: &ShipStructure) -> Vec<CorridorMouth> {
        self.mouths_by_plot(ship).into_iter().map(|(_, m)| m).collect()
    }

    /// `neighbour_mouths` with the plot each mouth's corridor belongs to, in the same order, so
    /// door_panels.rs can open an OPEN plot's doors for this player too (ship homes 5b) and keep
    /// every other neighbour's for the others only.
    pub fn mouths_by_plot(&self, ship: &ShipStructure) -> Vec<(&str, CorridorMouth)> {
        self.neighbours
            .iter()
            .filter_map(|n| n.tube.as_ref().map(|g| (n.plot.id.as_str(), g)))
            .flat_map(|(id, g)| ship.tube_mouths(g).into_iter().map(move |m| (id, m)))
            .collect()
    }

    /// Where the line between two gardens, or between a garden and what else is beside it, is open on both sides and marked by
    /// nothing higher than a step (`OpenSpan::height`), people walk over it (2026-12-31). The operator: "I can't hop fences. At this
    /// point they mostly just seem like a waste on a ship where everyone is united in peaceful harmony." A fence that stands on the
    /// line keeps it.
    pub fn garden_lines(&self, at: &crate::zone_finder::Zones) -> GardenLines {
        use crate::ship_structure::steps_across;
        let ship = at.ship;
        let mut lines = GardenLines { rooms: Vec::new(), homes: vec![Vec::new(); self.neighbours.len()] };
        for (i, n) in self.neighbours.iter().enumerate() {
            let (body, o) = (&n.design.body, n.plot.origin);
            if body.open_shell.is_empty() {
                continue;
            }
            for (zi, less) in ship.zones_beside(at, o, (body.width, body.depth)) {
                let room = &ship.zones[zi];
                if room.body.open_shell.is_empty() || ship.is_away_home(zi) {
                    continue;
                }
                for (mine, theirs) in steps_across((body, o), (&room.body, (room.origin.0, room.origin.1, room.origin.2 + less))) {
                    lines.homes[i].push(mine);
                    lines.rooms.push((zi, theirs));
                }
            }
            for less in ship.round_less(o, body.depth) {
                for (j, m) in self.neighbours[..i].iter().enumerate() {
                    let oo = m.plot.origin;
                    for (mine, theirs) in steps_across((body, o), (&m.design.body, (oo.0, oo.1, oo.2 + less))) {
                        lines.homes[i].push(mine);
                        lines.homes[j].push(theirs);
                    }
                }
            }
        }
        lines
    }

    /// The doors a passer-by meets at each home that is somebody's, but for the one shown as its owner built it, whose doors are its
    /// own (`ShownHome::panels`): those into the house, which open for the others alone where the home's plot is not in `open`, and
    /// the gates in the garden, which open for everybody.
    pub fn house_doors(&self, open: &BTreeSet<String>) -> Vec<crate::door_panels::PanelPlacement> {
        use crate::indoors::ShippedHouse;
        let mut out = Vec::new();
        for n in self.neighbours.iter().filter(|n| crate::ring_plots::shared_cell_plot(&n.plot.id).is_none()) {
            let House::Shipped(design) = &n.design else { continue };
            // The home that shares a room with the player's own is no shipped one.
            let whole = HomeDesign::built_in_on(n.design_id, &n.plot).is_some_and(|d| std::ptr::eq(d, *design));
            let made;
            let house = match ShippedHouse::on(n.design_id, n.plot.half_turn()).filter(|_| whole) {
                Some(house) => house,
                None => {
                    made = ShippedHouse::of(&design.body);
                    &made
                }
            };
            let shut = !open.contains(&n.plot.id);
            out.extend(house.doors.iter().cloned().map(|mut p| {
                let o = glam::Vec3::from(n.plot.origin);
                p.center += o;
                p.hinge += o;
                p.control_panel_pos += o;
                p.others_only = shut && p.into.is_some();
                p
            }));
        }
        out
    }

    /// The walls the neighbours make: each one's walls with its door open, at its plot (its windows
    /// open too when `sight`), and its corridor's two side walls. For the HUD's sight check
    /// (`wall_collision::ship_sight_segments`) and the rig's walls (`everyones_walls`); a walking collider
    /// of this game for those of `walked_onto` alone: the home's walls with its front walk open, its windows solid and its doorways
    /// open, with the doors that hang in them (`house_doors`) in the list of doors, and its garden's edge open where `lines` are.
    pub fn segments(&self, sight: bool, lines: &GardenLines) -> Vec<crate::wall_collision::WallSegment> {
        use crate::wall_collision::{corridor_side_walls, sight_segments_with_shell_cuts, wall_segments_with_shell_cuts};
        let mut out = Vec::new();
        for (i, n) in self.neighbours.iter().enumerate() {
            // Its door, where the room it shares with the player's own home goes on past the line, and its garden's edge.
            let garden = lines.homes.get(i).into_iter().flatten().copied();
            let cuts: Vec<ShellCut> = own_cut(n).into_iter().chain(crate::joined::line_cut(&n.design.body)).chain(garden).collect();
            let origin = glam::Vec3::new(n.plot.origin.0, n.plot.origin.1, n.plot.origin.2);
            let own = if sight { sight_segments_with_shell_cuts(&n.design.body, &cuts) } else { wall_segments_with_shell_cuts(&n.design.body, &cuts) };
            // Body-local to world, heights included (`WallSegment::moved`).
            out.extend(own.into_iter().map(|s| s.moved(origin)));
            if let Some(g) = &n.tube {
                out.extend(corridor_side_walls(g, sight));
            }
        }
        out
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    fn data_dir() -> std::path::PathBuf {
        std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The game's ship with its home on `plot`: the shipped homestead, never the checkout's
    /// data/homes/homestead.ron (the developer's own home).
    fn on(plot: &str) -> ShipStructure {
        ShipStructure::load_and_assemble_shipped(&data_dir(), Some(plot)).expect("the shipped ship assembles")
    }

    /// Every vertex position of every opaque material-wall group, as a flat list.
    fn wall_points(m: &HomesteadMeshes) -> Vec<Vec3> {
        m.material_walls.iter().flat_map(|(v, _, _)| v.iter().map(|x| Vec3::from(x.position))).collect()
    }

    fn inside_xz(p: Vec3, lo: Vec3, hi: Vec3) -> bool {
        p.x >= lo.x - 0.2 && p.x <= hi.x + 0.2 && p.z >= lo.z - 0.2 && p.z <= hi.z + 0.2
    }

    /// THE NEIGHBOUR: with the home on r0-32-0, r0-30-0 is drawn as the default homestead (geometry fills
    /// r0-30-0's box) with its corridor to its street, and nothing of it is a room, a light's room or
    /// a wall anyone walks into. On r0-30-0 the same holds for r0-32-0. Every other plot that stands whole
    /// is a neighbour too (`which_homes_stand_whole`), in the ship's order. Seen red 2026-10-04 with `draw_into` doing nothing (the 1b
    /// game, which drew no neighbour): "p2 is drawn: 0 vertices of the ship's geometry stand on it".
    #[test]
    fn the_other_plot_is_drawn_as_the_default_home_and_its_house_is_shut() {
        use crate::door_panels::ship_panel_placements;
        use crate::wall_collision::ship_wall_segments;
        for (own, other) in [("r0-32-0", "r0-30-0"), ("r0-30-0", "r0-32-0")] {
            let ship = on(own);
            let view = neighbour_view(&ship);
            let ids: Vec<&str> = view.neighbours.iter().map(|n| n.plot.id.as_str()).collect();
            let want: Vec<&str> = ship.standing_neighbours().iter().map(|p| p.id.as_str()).collect();
            assert_eq!(ids, want, "on {own}: every other plot that stands is a neighbour's");
            assert!(ids.contains(&other) && !ids.contains(&own), "on {own}: {ids:?}");
            let (lo, hi) = ship.plots.iter().find(|p| p.id == other).unwrap().aabb();
            let m = ship.generate_meshes();
            let on_it = wall_points(&m).into_iter().filter(|p| inside_xz(*p, lo, hi)).count();
            assert!(on_it > 300, "{other} is drawn: {on_it} vertices of the ship's geometry stand on it");
            // No room of the ship lies on the neighbour's plot: no light, no sealed volume, no HUD room.
            let rooms_on: Vec<&str> = m.room_info.iter().filter(|r| inside_xz(r.center, lo, hi)).map(|r| r.id.as_str()).collect();
            assert!(rooms_on.is_empty(), "on {own}: rooms on the neighbour's plot {other}: {rooms_on:?}");
            // Its garden is everybody's to walk through (2026-12-31), so its walls stop this player, and every door into its house is shut
            // to them.
            let walls_on = ship_wall_segments(&ship)
                .into_iter()
                .filter(|s| inside_xz(Vec3::new(s.a.0, 0.0, s.a.1), lo + Vec3::new(1.0, 0.0, 1.0), hi - Vec3::new(1.0, 0.0, 1.0)))
                .count();
            assert!(walls_on > 20, "on {own}: {walls_on} collision segments stand inside the neighbour's plot {other}");
            let ways: Vec<_> = ship_panel_placements(&ship).into_iter().filter(|p| p.into.is_some() && inside_xz(p.center, lo, hi)).collect();
            assert!(!ways.is_empty() && ways.iter().all(|p| p.others_only), "on {own}: the doors into {other}'s house: {ways:?}");
            // The neighbour's corridor: drawn, and the tube runs from its home's door to its street.
            let n = view.on_plot(other).expect("the neighbour");
            let g = n.tube.as_ref().expect("the neighbour's corridor resolves");
            let p = &n.plot;
            let door = Vec3::new(p.origin.0 + n.design.door.0, p.origin.1, p.origin.2 + n.design.door.1);
            assert!((g.end_from - door).length() < 1e-3, "{other}'s corridor leaves its home at its door {door:?}, got {:?}", g.end_from);
            assert_eq!(ship.zones[g.to_zone_idx].id, p.door.zone, "{other}'s corridor runs to its street");
        }
    }

    /// WHICH HOMES STAND WHOLE (2026-12-23, home_cells.rs `Homes::stand`): of the ship's 106, the twelve nearest to
    /// where you are, the few nearest parks and commons, and an open plot however far; the rest are copies. Nobody having said
    /// where you are, that is your own plot. Down the ring they are the twelve there, with your own home, and not
    /// one of those round it.
    /// Seen red 2027-01-01 with the nearest not sorted out.
    #[test]
    fn which_homes_stand_whole() {
        let stands = |ship: &ShipStructure| -> BTreeSet<String> { ship.standing_neighbours().iter().map(|p| p.id.clone()).collect() };
        let homes = |set: &BTreeSet<String>| set.iter().filter(|id| crate::home_cells::PlotKey::of(id).is_some()).count();
        let (mut ship, end) = (on("r0-32-0"), on("r0-4-0"));
        let (at_middle, at_end) = (stands(&ship), stands(&end));
        assert_eq!((homes(&at_middle), homes(&at_end)), (12, 12), "{at_middle:?} and {at_end:?}");
        assert!(at_middle.contains("r0-31-0") && at_middle.contains("r0-33-0") && at_middle.contains("r0-32-1"), "across the street, back to back and across Main Street: {at_middle:?}");
        assert!(at_end.contains("r0-5-0") && !at_end.contains("r0-32-0"), "{at_end:?}");
        // Of the parks and commons as many as the file says, the nearest too.
        let few = ship.stand.expect("the shipped ship says how many").shared;
        let all: BTreeSet<&str> = ship.plots.iter().map(|p| p.id.as_str()).filter(|id| crate::ring_plots::shared_cell_plot(id).is_some()).collect();
        for set in [&at_middle, &at_end] {
            assert_eq!(set.iter().filter(|id| all.contains(id.as_str())).count(), few.min(all.len()), "{set:?}");
        }
        ship.stand = ship.stand.map(|s| crate::home_cells::Stand { shared: 1, ..s });
        let one: Vec<String> = stands(&ship).into_iter().filter(|id| all.contains(id.as_str())).collect();
        assert_eq!(one, ["park-r0-31-1"], "with one to stand, the nearest");
        ship.stand = ship.stand.map(|s| crate::home_cells::Stand { shared: few, ..s });
        // On the ring's end's own plot: the same twelve but for that plot itself, which is a neighbour's here.
        ship.around = Some(end.stands_round());
        let there = stands(&ship);
        assert_eq!(homes(&there), 12);
        assert!(there.contains("r0-4-0") && !there.contains("r0-31-0"), "{there:?}");
        assert_eq!(at_end.difference(&there).count(), 1, "one gave its place: {there:?}");
        // The whole way round is no way at all.
        let round = ship.floor.expect("the ring's floor").round_m() as f32;
        ship.around = ship.around.map(|(x, z)| (x, z - round));
        assert_eq!(stands(&ship), there);
        ship.around = None;
        ship.open.plots.insert("r0-4-0".into());
        assert_eq!(stands(&ship).difference(&at_middle).collect::<Vec<_>>(), ["r0-4-0"], "a home you may walk into stands");
    }

    /// THE NEAREST ARE FOUND WITHOUT READING EVERY PLOT'S NAME, and they are the same ones in the same order: held against sorting all
    /// of them, from spots all over both ends of the ring, with few, none and more asked for than there are, and with an open home far off.
    /// Every picture asks which homes stand (engine/plot_copies.rs).
    /// Seen red 2027-01-01 with the nearest not sorted out.
    #[test]
    fn neighbours_the_nearest_are_the_same_ones_however_they_are_found() {
        use crate::home_cells::Stand;
        let mut ship = on("r0-32-0");
        let by_sorting_all = |ship: &ShipStructure, at: (f32, f32)| -> Vec<String> {
            let few = ship.stand.expect("how many stand");
            let all: Vec<&Plot> = ship.neighbour_plots().collect();
            let mut stands: BTreeSet<usize> = (0..all.len()).filter(|i| ship.open.plots.contains(&all[*i].id)).collect();
            for (of, n) in [(false, few.homes), (true, few.shared)] {
                let mut near: Vec<usize> = (0..all.len()).filter(|i| crate::ring_plots::shared_cell_plot(&all[*i].id).is_some() == of).collect();
                near.sort_by(|a, b| ship.off_plot(all[*a], at).total_cmp(&ship.off_plot(all[*b], at)));
                stands.extend(near.into_iter().take(n));
            }
            stands.into_iter().map(|i| all[i].id.clone()).collect()
        };
        let (asked, all) = (ship.stand.expect("how many stand"), ship.plots.len());
        ship.open.plots.insert("r0-4-0".into());
        for stand in [asked, Stand { homes: 0, ..asked }, Stand { shared: 0, ..asked }, Stand { homes: 1, shared: 1 }, Stand { homes: all, shared: all }] {
            ship.stand = Some(stand);
            for k in 0..40 {
                let p = &ship.plots[k * 7919 % all];
                let at = (p.origin.0 + k as f32, p.origin.2 - 2.0 * k as f32);
                let found: Vec<String> = ship.standing_from(at).into_iter().map(|p| p.id.clone()).collect();
                assert_eq!(found, by_sorting_all(&ship, at), "{stand:?} from {at:?}, {}", p.id);
            }
        }
        ship.stand = Some(asked);
        let start = std::time::Instant::now();
        (0..20).for_each(|_| drop(std::hint::black_box(ship.standing_from(ship.stands_round()))));
        println!("{all} plots: {:.3} ms a time", start.elapsed().as_secs_f64() * 50.0);
    }

    /// AS YOU WALK the homes round you are baked again only when others stand, and one made on another thread is taken as
    /// it is (engine/surroundings.rs): the reader makes none.
    #[test]
    fn neighbours_a_view_made_apart_is_taken_as_it_is() {
        let _alone = views_alone();
        let mut ship = on("r0-32-0");
        let _ = neighbour_view(&ship);
        let before = views_made();
        let (x, z) = ship.stands_round();
        ship.around = Some((x + 0.5, z));
        let same = neighbour_view(&ship);
        assert_eq!(views_made(), before, "half a metre on, the same homes stand");
        let mut far = ship.clone();
        far.around = Some((x + 600.0, z));
        let made = std::thread::spawn(move || made_apart(&far)).join().expect("the thread");
        ship.around = Some((x + 600.0, z));
        let theirs = made.keep();
        assert!(Arc::ptr_eq(&neighbour_view(&ship), &theirs) && !Arc::ptr_eq(&theirs, &same));
        assert_eq!(views_made(), before, "this thread made none");
        assert!(!theirs.walled(), "every front walk on the shipped ship crosses open ground");
        assert!(neighbour_view(&ship.clone().with_walled_streets()).walled());
    }

    /// The hole a neighbour's corridor makes in the shared zone it runs to is in the MESH only: on
    /// r0-32-0, each neighbour's corridor arrives at its own street's wall at its door (the aft one; a home on an odd
    /// row, across the street, the fore one), so that
    /// street's mesh has an opening there and its collision does not (the wall still stops anyone
    /// walking into a neighbour's corridor). On the generated ring (2026-12-18) every plot has a
    /// street of its own, so each neighbour opens one hole in one street; along First Street from
    /// 2026-10-04 every neighbour opened its west wall. A park or a commons (2026-12-20,
    /// ring_plots.rs) opens one in the way it is open on. Seen red 2026-10-04 with the
    /// neighbour cuts left out of `generate_meshes`: "First Street has no hole where p2's corridor
    /// arrives: 0 cuts".
    #[test]
    fn a_neighbours_corridor_opens_the_street_wall_for_the_eye_only() {
        let ship = on("r0-32-0");
        let view = neighbour_view(&ship);
        let others: Vec<&Plot> = ship.standing_neighbours();
        let parks = others.iter().filter(|p| crate::ring_plots::shared_cell_plot(&p.id).is_some()).count();
        let few = ship.stand.expect("the shipped ship says how many").shared;
        assert!(others.len() - parks >= 10 && parks == few, "the homes that stand and what the ring shares: {} and {parks}", others.len() - parks);
        for p in &others {
            let street = ship.zone_index(&p.door.zone).unwrap_or_else(|| panic!("{}'s street {}", p.id, p.door.zone));
            let cuts: Vec<ShellCut> = view.zone_cuts(street).collect();
            // One hole for each plot whose door opens on that street.
            let doors = others.iter().filter(|q| q.door.zone == p.door.zone).count();
            assert_eq!(cuts.len(), doors, "{}'s street {} has a hole where each corridor arrives: {} cuts for {doors} doors", p.id, p.door.zone, cuts.len());
            // This plot's own hole: its garden's side and its grass's, up to a hens' run that stands on the street, open to the street since 2026-12-22
            // (`ship_structure::OpenGround`; the 2 m of its front walk's door until then). A home's
            // is in its street's aft wall (edge 1, winding +z along x = width), or turned half round in the fore
            // one (edge 3, winding -z along x = 0); a park's or a commons' on its street the same, the whole 55 m of it; and one on
            // Main Street or on an avenue in that one's near wall (edge 0, winding +x
            // along z = 0), going on over the verge to a street that ends beside it.
            let mine: Vec<ShellCut> = view.zone_cuts.iter().filter(|(z, _, ni)| *z == street && view.neighbours[*ni].plot.id == p.id).map(|(_, c, _)| *c).collect();
            assert_eq!(mine.len(), 1, "{}'s corridor opens one hole in its street: {mine:?}", p.id);
            let c = mine[0];
            let o = ship.zones[street].origin;
            let shared = crate::ring_plots::shared_cell_plot(&p.id).is_some();
            let long = if shared {
                p.size.2
            } else {
                let id = view.on_plot(&p.id).expect("it stands").design_id;
                let spans = &crate::ship_structure::HomeDesign::built_in_ref(id).expect("a shipped design").body.open_shell;
                let next = |z: f32| spans.iter().find(|s| s.a.0 == 0.0 && s.b.0 == 0.0 && (s.a.1.min(s.b.1) - z).abs() < 1e-3 && s.height <= crate::wall_collision::STEP_UP_M).map(|s| s.a.1.max(s.b.1));
                std::iter::successors(Some(0.0), |z| next(*z)).last().expect("its garden")
            };
            let (edge, at, width) = if p.door.zone == crate::ring_plots::SPINE_ID || crate::ring_plots::avenue_number(&p.door.zone).is_some() {
                use crate::ring_plots::{STREET_PURPOSE, VERGE_M};
                let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
                let verge = |x: f32| {
                    let edge = |z: &crate::ship_structure::ShipZone| near(z.origin.0, x) || near(z.origin.0 + z.body.width, x);
                    if ship.zones.iter().any(|z| z.purpose == STREET_PURPOSE && near(z.origin.2, p.origin.2) && edge(z)) { VERGE_M } else { 0.0 }
                };
                let (fore, aft) = (verge(p.origin.0 - VERGE_M), verge(p.origin.0 + 34.0 + VERGE_M));
                (0, p.origin.0 - fore - o.0, 34.0 + fore + aft)
            } else {
                // Beside a cross path its street runs on over the verge to it, and so does the open ground: at its garden's end, and
                // at its grass's where that lies open to the plot's own end.
                let verge = |m: f32| if long > p.size.2 - 1e-3 && m < crate::ring_plots::VERGE_M + 1e-3 { m } else { 0.0 };
                let (before, after) = (p.origin.2 - o.2, o.2 + ship.zones[street].body.depth - (p.origin.2 + p.size.2));
                if p.half_turn() { (3, 0.0, long + after + verge(before)) } else { (1, before, long + verge(after)) }
            };
            assert_eq!(c.edge, edge, "{}'s hole is in the wall its front walk meets: {c:?}", p.id);
            assert!((c.at - at).abs() < 1e-3 && (c.width - width).abs() < 1e-3, "{}: {} m wide, edge-local at {}, not {width} at {at}", p.id, c.width, c.at);
            // Collision keeps the street's wall whole there: no zone cut of its own at that hole.
            assert!(
                ship.shell_cuts_for_zone(street).iter().all(|k| !(k.edge == c.edge && (k.at - c.at).abs() < 1e-3)),
                "{}'s street's own (collision) cuts include the neighbour's door: {:?}",
                p.id,
                ship.shell_cuts_for_zone(street)
            );
        }
    }

    /// A neighbour is drawn as the SHIPPED design its plot was dealt, never this player's own edited home: an own
    /// home with an extra wall, saved the way the editor saves it, changes the player's own home
    /// and no neighbour. The built-in copy (`HomeDesign::built_in`) is the shipped file,
    /// data/homes/shipped/homestead.ron.
    ///
    /// Until the final review of increment 2 this test compared the built-in design with the
    /// checkout's data/homes/homestead.ron, which is the developer's OWN home, so an editor Save
    /// in the repo turned it red: with one wall added there it failed "the shipped file is the
    /// built-in copy: left 27, right 28". It now makes its own edited home in a temp dir. Seen red
    /// 2026-10-04 with `make_view` drawing the player's own home in place of the built-in design:
    /// "the neighbour on p2 is drawn with my wall: left 28, right 27".
    #[test]
    fn a_neighbour_is_the_shipped_design_not_my_own_edits() {
        let built_in = HomeDesign::built_in("homestead").expect("the homestead design is built in");
        let shipped_rel = format!("{}/homestead.ron", humanity_core::embedded_data::SHIPPED_HOMES_DIR);
        let shipped_text = std::fs::read_to_string(data_dir().join(&shipped_rel)).expect("the shipped file");
        let shipped: HomeDesign = ron::from_str(&shipped_text).expect("the shipped file parses");
        let ron_of = |d: &HomeDesign| ron::ser::to_string(d).unwrap();
        assert_eq!(ron_of(&built_in), ron_of(&shipped), "the built-in copy is data/{shipped_rel}");

        // My own home, edited: one wall more, saved to a data folder of my own.
        let dir = humanity_core::test_temp::dir("neighbour_own");
        crate::ring_plots::copy_world_ship_files(&data_dir(), &dir).expect("copy the generated ship's files");
        let mut mine = built_in.clone();
        mine.body.walls.push(ron::from_str("(a: (1.0, 1.0), b: (3.0, 1.0))").unwrap());
        mine.save(&dir.join(crate::ship_structure::HOME_DESIGNS_DIR).join("homestead.ron")).expect("my home saves");
        let ship = ShipStructure::load_and_assemble(&dir, Some("r0-32-0")).expect("my ship assembles");
        let walls = built_in.body.walls.len();
        assert_eq!(ship.zones[ship.home_zone_index()].body.walls.len(), walls + 1, "my own home has my wall");
        let view = neighbour_view(&ship);
        assert!(view.on_plot("r0-30-0").is_some());
        for n in &view.neighbours {
            let dealt = HomeDesign::built_in(&n.design_id).unwrap_or_else(|| panic!("{} is dealt {}, which is not built in", n.plot.id, n.design_id));
            assert_eq!(n.design.body.walls.len(), dealt.body.walls.len(), "the neighbour on {} is drawn with my wall", n.plot.id);
        }
        assert!(HomeDesign::built_in("no_such_kind").is_none());
    }

    /// While the home is put away (a guest), EVERY plot is a neighbour's, and nothing of the home
    /// is drawn: no geometry and no room at the place it is kept, and every plot that stands drawn. Seen red
    /// 2026-10-04 with `generate_meshes` drawing the home put away like any zone: "the home put away
    /// is drawn: 23 rooms at its place".
    #[test]
    fn a_home_put_away_is_drawn_nowhere_and_every_plot_is_a_neighbours() {
        let away = on("r0-32-0").put_home_away().expect("the home can be put away");
        assert!(away.home_is_away() && away.home_plot().is_none());
        let view = neighbour_view(&away);
        let ids: Vec<&str> = view.neighbours.iter().map(|n| n.plot.id.as_str()).collect();
        assert_eq!(away.neighbour_plots().count(), away.plots.len(), "every plot is a neighbour's while the home is away");
        let all: Vec<&str> = away.standing_neighbours().iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, all, "and those that stand are drawn");
        assert!(ids.contains(&"r0-32-0"), "the plot it was on among them");
        let m = away.generate_meshes();
        let o = Vec3::from(crate::ship_structure::HOME_AWAY_ORIGIN);
        // The home, its plot and its pod 18 m down all lie within 70 m of its corner. (Within 200 m until
        // 2026-12-23, when the tram's fore stop came to stand 182 m off.)
        let near = |p: Vec3| p.distance(o) < 100.0;
        let rooms = m.room_info.iter().filter(|r| near(r.center)).count();
        assert_eq!(rooms, 0, "the home put away is drawn: {rooms} rooms at its place");
        assert_eq!(wall_points(&m).into_iter().filter(|p| near(*p)).count(), 0, "geometry at the home's place");
        assert!(m.floors.iter().all(|(v, ..)| v.iter().all(|x| !near(Vec3::from(x.position)))), "a floor at the home's place");
    }

    /// FINDING 6 of the increment 2 review: an editor drag rebuilds the home every frame, and
    /// every rebuild re-baked a whole homestead shell per neighbour (twice: the meshes and the
    /// hull each made the view), though nothing a neighbour draws depends on the player's own
    /// home. Now one view per thread is kept and made again only when what it is made from
    /// changes. Here: a rebuild (meshes, hull, sight lines, doors) after an edit of the home makes
    /// no view; a move of the neighbour's plot makes one. Seen red 2026-10-04 with
    /// `neighbour_view` making a view on every call (the c98c5465b behaviour, with the doors and
    /// sight lines below also broken): "a rebuild after an edit of the home made 3 neighbour
    /// views".
    #[test]
    fn an_own_home_edit_does_not_rebake_the_neighbours() {
        let _alone = views_alone();
        let rebuild = |ship: &ShipStructure| {
            let _ = ship.generate_meshes();
            let _ = crate::wall_collision::ship_sight_segments(ship);
            let _ = crate::door_panels::ship_panel_placements(ship);
        };
        let mut ship = on("r0-32-0");
        rebuild(&ship);
        let before = views_made();
        let hz = ship.home_zone_index();
        ship.zones[hz].body.walls.push(ron::from_str("(a: (1.0, 1.0), b: (3.0, 1.0))").unwrap());
        rebuild(&ship);
        let made = views_made() - before;
        assert_eq!(made, 0, "a rebuild after an edit of the home made {made} neighbour views");
        let i = ship.plots.iter().position(|p| p.id == "r0-30-0").unwrap();
        ship.plots[i].origin.0 -= 1.0;
        rebuild(&ship);
        assert_eq!(views_made() - before, 1, "a move of the neighbour's plot is drawn: one view made");
    }

    /// OPENING A PLOT REBAKES NO NEIGHBOUR (ship homes increment 5b, plan section 5 lane 1B): the
    /// open set (`ShipStructure::open`) changes as the player steps onto a plot or off it, and
    /// everything that reads it (the walking walls, the doors, the lights) asks the view already
    /// made. Here: after a rebuild with nothing open, opening r0-32-0, lighting it, and closing it again
    /// each redo what `open_plots_changed` redoes (and the meshes, hull and sight lines) and make
    /// no view; and the open plot's queries answer from that view. A plot whose home did not stand (a
    /// copy, home_cells.rs `Homes::stand`) is built, once. Seen red 2026-10-12 with the
    /// open set put in `NeighbourKey`: "opening, lighting and closing p1 made 3 neighbour views"
    /// failed.
    #[test]
    fn opening_a_plot_rebakes_no_neighbour() {
        let _alone = views_alone();
        use crate::ship_structure::OpenPlots;
        let rebuild = |ship: &ShipStructure| {
            let _ = ship.generate_meshes();
            let _ = crate::wall_collision::ship_wall_segments(ship);
            let _ = crate::wall_collision::ship_sight_segments(ship);
            let _ = crate::door_panels::ship_panel_placements(ship);
        };
        let mut ship = on("r0-30-0");
        rebuild(&ship);
        let before = views_made();
        let p1: BTreeSet<String> = ["r0-32-0".to_string()].into_iter().collect();
        for open in [
            OpenPlots { plots: p1.clone(), lit: None },
            OpenPlots { plots: p1.clone(), lit: Some("r0-32-0".into()) },
            OpenPlots::default(),
        ] {
            ship.open = open;
            rebuild(&ship);
        }
        let made = views_made() - before;
        assert_eq!(made, 0, "opening, lighting and closing r0-32-0 made {made} neighbour views");
        // The open plot's queries, from the view already made: r0-32-0's corridor runs to its street
        // (the Commons until the generated ring, 2026-12-18).
        let view = neighbour_view(&ship);
        let p1_street = ship.plots.iter().find(|p| p.id == "r0-32-0").map(|p| p.door.zone.clone()).expect("r0-32-0");
        let street = ship.zone_index(&p1_street).expect("r0-32-0's street");
        let shut = walked_onto(&(&ship).into());
        ship.open = OpenPlots { plots: p1.clone(), lit: None };
        let open = walked_onto(&(&ship).into());
        ship.open = OpenPlots::default();
        assert!(open.zone_cuts(street).count() > 0, "the front walks of its street cut that street's wall");
        assert_eq!(open.zone_cuts(street).count(), shut.zone_cuts(street).count(), "opening a home changes its doors and no wall");
        assert!(open.on_plot("r0-32-0").is_some() && shut.on_plot("r0-32-0").is_some());
        assert_eq!(view.mouths_by_plot(&ship).iter().filter(|(p, _)| *p == "r0-32-0").count(), 0, "r0-32-0's front walk is a path over open ground, with no doors");
        let (lights, origin) = view.design_lights_of("r0-32-0").expect("r0-32-0 is drawn as a neighbour's");
        assert!(!lights.is_empty() && origin == glam::Vec3::ZERO, "r0-32-0's design lights at r0-32-0's corner");
        assert!(view.design_lights_of("r0-30-0").is_none(), "the home's own plot is no neighbour's");
        assert_eq!(views_made() - before, 0);
        // A home too far to stand here (a copy) must be built before anyone walks into it: one view.
        assert!(view.on_plot("r0-4-0").is_none(), "the ring's last home stands from its middle");
        ship.open.plots.insert("r0-4-0".into());
        rebuild(&ship);
        assert_eq!(views_made() - before, 1, "opening a home that was a copy builds it");
        assert!(neighbour_view(&ship).on_plot("r0-4-0").is_some());
    }

    /// Each shipped design is parsed once per process (finding 6): `built_in_ref` hands back the
    /// same parse every time. Seen red 2026-10-04 with `built_in_ref` parsing on every call
    /// (leaked, as the c98c5465b `built_in` parsed on every call): "two asks gave two parses".
    #[test]
    fn built_in_designs_parse_once() {
        let a = HomeDesign::built_in_ref("homestead").expect("the homestead is built in");
        let b = HomeDesign::built_in_ref("homestead").unwrap();
        assert!(std::ptr::eq(a, b), "two asks gave two parses");
        assert!(HomeDesign::built_in_ref("no_such_kind").is_none());
    }

    /// One shell is baked per design and door, however many plots use them (finding 6): with the
    /// home put away every plot is a neighbour's, each dealt one of its kind's designs
    /// (the homestead's five since 2026-12-22), every design of a kind with the same door, so one bake a
    /// design is moved to each of its plots. Seen red
    /// 2026-10-04 with one bake per neighbour (the c98c5465b `draw_into`): "2 shells baked for 2
    /// neighbours of one design and door".
    #[test]
    fn plots_of_one_design_and_door_share_one_bake() {
        let away = on("r0-32-0").put_home_away().unwrap();
        let view = neighbour_view(&away);
        assert_eq!(view.neighbours.len(), away.standing_neighbours().len());
        let designs: BTreeSet<&str> = view.neighbours.iter().map(|n| n.design_id).collect();
        assert!(designs.len() > 3 && designs.len() < view.neighbours.len(), "the plots are dealt {designs:?}");
        // A home across the street is its design turned half round: a shell of its own.
        let ways: BTreeSet<(&str, bool)> = view.neighbours.iter().map(|n| (n.design_id, n.plot.half_turn())).collect();
        assert!(ways.len() > designs.len(), "homes on both sides of the street: {ways:?}");
        assert_eq!(view.shells_baked, ways.len(), "{} shells baked for {} neighbours of {ways:?}, one door each", view.shells_baked, view.neighbours.len());
        // And all are drawn: each plot carries its share of the geometry (a homestead's walls,
        // rooms and doors are hundreds of vertices; a park's low edge walls about two hundred).
        let m = away.generate_meshes();
        // (A meadow has no wall at all, and is its ground.)
        let walled = |p: &&&Plot| HomeDesign::built_in_ref(&p.kind).is_none_or(|d| d.body.open_shell.iter().any(|s| s.height > 0.0));
        for p in away.standing_neighbours().iter().filter(walled) {
            let (lo, hi) = p.aabb();
            let n = wall_points(&m).into_iter().filter(|q| inside_xz(*q, lo, hi)).count();
            let least = if crate::ring_plots::shared_cell_plot(&p.id).is_some() { 100 } else { 300 };
            assert!(n > least, "{} is drawn: {n} vertices", p.id);
        }
    }

    /// Times the rebuild an editor drag makes every frame, with the neighbours kept and made
    /// afresh each time (the c98c5465b cost, which also made the view a second time for the
    /// hull), and says what each number of standing homes costs to draw (home_cells.rs `Homes::stand`). Not a
    /// check: run with `--ignored --nocapture` to read the numbers.
    #[test]
    #[ignore]
    fn neighbour_rebuild_timing() {
        let mut ship = on("r0-32-0");
        for n in [12, 20, 54] {
            ship.stand = Some(crate::home_cells::Stand { homes: n, shared: 6 });
            let t = std::time::Instant::now();
            let view = make_view(&ship, None, true);
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            let m = ship.generate_meshes();
            let sizes: Vec<(usize, usize)> = m.material_walls.iter().map(|(v, i, _)| (v.len(), i.len())).chain(m.trim.iter().map(|t| (t.verts.len(), t.indices.len()))).chain(m.floors.iter().map(|(v, i, ..)| (v.len(), i.len()))).collect();
            let (verts, tris) = sizes.iter().fold((0, 0), |a, s| (a.0 + s.0, a.1 + s.1 / 3));
            println!("{} homes stand: the view {ms:.0} ms; the ship's walls, trim and floors {verts} corners, {tris} triangles in {} meshes", view.neighbours.len(), sizes.len());
        }
        ship.stand = Some(crate::home_cells::Homes::load(&data_dir()).expect("homes.ron").stand);
        let time = |f: &dyn Fn()| {
            let t = std::time::Instant::now();
            for _ in 0..5 {
                f();
            }
            t.elapsed().as_secs_f64() * 1000.0 / 5.0
        };
        let kept = time(&|| {
            let _ = ship.generate_meshes();
        });
        let one_view = time(&|| {
            let _ = make_view(&ship, None, true);
        });
        println!("rebuild with the neighbours kept: {kept:.1} ms; one neighbour view made: {one_view:.1} ms (the old rebuild made two: about {:.1} ms)", kept + 2.0 * one_view);
    }

    /// FINDING 7 of the increment 2 review, the other half: a plot the shipped design does not
    /// fit (the Dev Plots panel made it 1 m narrower than the design) is not drawn, the rule `assemble` uses for
    /// the player's own home; it used to spill into the next plot or zone. Seen red 2026-10-04 on
    /// c98c5465b (no size check): "a neighbour that does not fit p2 is drawn: 1 neighbour(s)".
    #[test]
    fn a_neighbour_that_does_not_fit_its_plot_is_not_drawn() {
        let mut ship = on("r0-32-0");
        let standing = ship.standing_neighbours().len();
        let i = ship.plots.iter().position(|p| p.id == "r0-30-0").unwrap();
        // A metre narrower than the design, whatever room the plot had round it (since master plan
        // 1.12 the plot is 34 m along and the shipped design 21 m).
        let design_w = HomeDesign::built_in(&ship.plots[i].kind).expect("the plot's design is built in").body.width;
        ship.plots[i].size.0 = design_w - 1.0;
        let view = neighbour_view(&ship);
        let drawn = view.neighbours.iter().filter(|n| n.plot.id == "r0-30-0").count();
        assert_eq!(drawn, 0, "a neighbour that does not fit r0-30-0 is drawn: {drawn} neighbour(s)");
        assert_eq!(view.neighbours.len(), standing - 1, "every other neighbour is still drawn");
        let (lo, hi) = ship.plots[i].aabb();
        let m = ship.generate_meshes();
        // Within the plot's own lines: the fence of the home behind it stands on the one they share.
        let spill = wall_points(&m).into_iter().filter(|p| inside_xz(*p, lo + Vec3::new(0.3, 0.0, 0.3), hi - Vec3::new(0.3, 0.0, 0.3))).count();
        assert_eq!(spill, 0, "{spill} vertices drawn at r0-30-0");
    }

    /// FINDING 8 of the increment 2 review: on First Street the player saw an open hole into
    /// r0-30-0's corridor (their own corridor mouths have sliding doors), walking at it met an
    /// invisible wall, and a neighbour standing in their corridor had their nameplate hidden by
    /// that unseen wall. Now each neighbour corridor mouth (both ends) has a sliding door pair
    /// that opens for the other players and never for this one; the street's collision is still
    /// whole there; and the sight check has the hole open (a closed door blocks it, as the HUD's
    /// live door list adds) and sees the neighbour's walls. Seen red 2026-10-04 with no
    /// neighbour doors and no neighbour sight lines (the c98c5465b behaviour): "no door at
    /// p2's corridor mouth on First Street (x 65, z 139): []". Since 2026-12-18 on the generated
    /// ring: a plot's corridor is the metre of verge between its street and its gate. Since
    /// 2026-12-22 every front walk on the shipped ship crosses open ground and has no gate
    /// (`ship_structure::OpenGround`): the doors are read on the ship with its streets walled.
    #[test]
    fn a_neighbours_corridor_mouth_has_a_door_that_opens_for_others_only() {
        use crate::door_panels::{door_actor_distance, ship_panel_placements};
        use crate::wall_collision::{sight_blocked, ship_sight_segments, ship_wall_segments};
        let shipped = on("r0-32-0");
        let ship = shipped.clone().with_walled_streets();
        let view = neighbour_view(&ship);
        let tube = |id: &str| view.on_plot(id).and_then(|n| n.tube.as_ref()).unwrap_or_else(|| panic!("{id}'s corridor resolves"));
        let (home_end, street_end) = (tube("r0-30-0").end_from, tube("r0-30-0").end_to);
        let lat = street_end.z;
        let doors = ship_panel_placements(&ship);
        let at = |x: f32, z: f32| doors.iter().filter(|p| (p.center.x - x).abs() < 0.01 && (p.center.z - z).abs() < 1.0).collect::<Vec<_>>();
        let street = at(street_end.x, lat);
        assert_eq!(street.len(), 2, "no door at r0-30-0's corridor mouth on its street ({street_end:?}): {street:?}");
        assert!(street.iter().all(|p| p.others_only && !p.is_window), "a neighbour's door opens for the others only");
        assert_eq!(at(home_end.x, lat).len(), 2, "the door at r0-30-0's own end of its corridor");
        // This player's own corridor doors are ordinary: none of them is others-only.
        let p1 = ship.plots.iter().find(|p| p.id == "r0-32-0").expect("r0-32-0");
        let own: Vec<_> = doors.iter().filter(|p| (p.center.z - p1.door.lat).abs() < 1.0 && p.center.x > p1.origin.0 - 1.5 && p.center.x < p1.origin.0 + 0.01).collect();
        assert!(own.len() == 4 && own.iter().all(|p| !p.others_only), "r0-32-0's own corridor doors: {own:?}");
        // Who opens it: the neighbour walking home, never this player (nor an animal).
        let d = street[0];
        // Feet on the door's floor, a metre off it (`door_actor_distance` takes feet).
        let beside = d.center + Vec3::new(1.0, 0.0, 0.0);
        assert_eq!(door_actor_distance(d, Some(beside), &[], &[beside]), f32::MAX, "this player opens a neighbour's door");
        assert!(door_actor_distance(d, None, &[beside], &[]) < 1.5, "the neighbour walking home does not open it");
        let ordinary = doors.iter().find(|p| !p.others_only && !p.is_window).unwrap();
        assert!(door_actor_distance(ordinary, Some(ordinary.center), &[], &[]) < 0.01, "an ordinary door opens for this player");
        // Walking: the mouth is a way through the street's wall, for its garden is everybody's, and the door in it is shut to this player
        // (above). Sight: open there too, under the
        // wall over the hole (the sight test reads heights, ship/sight.rs; a level line at a
        // standing eye's height, 1.7 m over the deck).
        let y = street_end.y;
        // What is as high as a body's middle: the wall goes on over the hole.
        let pack = |s: Vec<crate::wall_collision::WallSegment>| s.into_iter().filter(|w| w.y0 <= y + 1.0 && w.y1 >= y + 0.7).map(|w| [w.a.0, w.a.1, w.b.0, w.b.1]).collect::<Vec<_>>();
        let walk = pack(ship_wall_segments(&ship));
        let sight = crate::sight::SightBlockers { walls: ship_sight_segments(&ship), slabs: Vec::new(), pieces: Vec::new() };
        let eye = |p: (f32, f32)| Vec3::new(p.0, y + 1.7, p.1);
        let (street_eye, in_corridor) = ((street_end.x - 1.0, lat), ((street_end.x + home_end.x) / 2.0, lat));
        assert!(!sight_blocked(street_eye, in_corridor, &walk), "the street's wall has no walking gap at r0-30-0's corridor");
        assert!(!sight.blocked(eye(street_eye), eye(in_corridor)), "the hole into r0-30-0's corridor hides a nameplate in it");
        // On the shipped ship the same walk crosses open ground: no gate, and this player sees onto r0-30-0's garden and walks onto it.
        assert!(ship_panel_placements(&shipped).iter().all(|p| !p.others_only || p.into.is_some()), "a neighbour's front walk has a gate on open ground");
        let walk = pack(ship_wall_segments(&shipped));
        let sight = crate::sight::SightBlockers { walls: ship_sight_segments(&shipped), slabs: Vec::new(), pieces: Vec::new() };
        assert!(!sight_blocked(street_eye, in_corridor, &walk), "this player is kept off r0-30-0's garden");
        assert!(!sight.blocked(eye(street_eye), eye(in_corridor)), "r0-30-0's open garden hides a nameplate in it");
        // The neighbour's own walls block sight as they are drawn: from its front walk, over its
        // garden's street side and on over the strip to its grass, both open (no fence since 2026-12-31), and
        // from its garden not through the house's front wall, between the door and a window.
        let p2 = ship.plots.iter().find(|p| p.id == "r0-30-0").expect("r0-30-0");
        assert!(!sight.blocked(eye(in_corridor), eye((p2.origin.0 + 3.0, p2.origin.2 + 31.0))), "the garden's open street side hides nothing");
        assert!(!sight.blocked(eye(in_corridor), eye((p2.origin.0 + 3.0, p2.origin.2 + 37.0))), "something hides the grass beyond the garden");
        let front = |z: f32| eye((p2.origin.0 + 30.75, p2.origin.2 + z));
        assert!(sight.blocked(front(31.0), front(37.0)), "a nameplate inside r0-30-0's home shows through its walls");
    }

    /// EVERY NEIGHBOUR'S HOME WEARS ITS OWN PLOT'S FINISH (2026-12-22, home-grid.md 13.6 rung 4; the
    /// operator: "They just kind of look like cement slabs for houses."). On the steel ship every
    /// homestead that is a neighbour has its roof's covering over its house, over the flat ceiling,
    /// and its walls and fences round it, each in the looks its plot was dealt; and an edit of the
    /// finishes makes the view again.
    ///
    /// Seen red 2026-12-22 with every home drawn in its design's materials: "nothing is drawn in p1's roof"; and 2026-12-23
    /// with the hedges left out: "p4's hedge has 0 corners along its edge".
    #[test]
    fn every_neighbours_home_wears_its_own_plots_finish() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = ShipStructure::ship_for_relay(&data).expect("the shipped ship");
        let view = neighbour_view(&ship);
        let finishing = Finishing::load(&data, &ship.id, ship.plots.iter().map(|p| (p.id.as_str(), p.kind.as_str()))).expect("the finishes load");
        let homes: Vec<&Neighbour> = view.neighbours.iter().filter(|n| n.plot.kind == "homestead").collect();
        assert!(homes.len() >= 10, "{} homesteads", homes.len());
        let mut worn = BTreeSet::new();
        for n in &homes {
            let finish = finishing.of(&n.plot.id).unwrap_or_else(|| panic!("{} was dealt no finish", n.plot.id));
            let slab = n.design.body.floors.iter().find(|s| s.roof_eaves.is_some()).expect("a homestead has a roof");
            let (x0, z0, x1, z1) = slab.rect();
            let o = n.plot.origin;
            for (what, surface, from) in [("roof", &finish.roof, slab.top + 0.05), ("walls", &finish.walls, 0.0)] {
                let surface = surface.as_ref().unwrap_or_else(|| panic!("{} was dealt no {what}", n.plot.id));
                let look = finishing.look(surface).as_group();
                let group = view.meshes.trim.iter().find(|t| t.look == look).unwrap_or_else(|| panic!("nothing is drawn in {}'s {what}", n.plot.id));
                let here = group.verts.iter().any(|v| {
                    let (x, y, z) = (v.position[0] - o.0, v.position[1] - o.1, v.position[2] - o.2);
                    x > x0 - 0.6 && x < x1 + 0.6 && z > z0 - 0.6 && z < z1 + 0.6 && y >= from
                });
                assert!(here, "{}'s {what} are not in {surface:?}", n.plot.id);
            }
            worn.insert(format!("{finish:?}"));
        }
        // They are fourteen model homes dealt out (home_variety.rs), so a dozen of them hold a few alike, never two that touch.
        assert!(worn.len() * 2 >= homes.len(), "{} homes wear only {} finishes", homes.len(), worn.len());
        let _alone = views_alone();
        assert!(crate::home_variety::note_edit("homes/finishes.ron") && !crate::home_variety::note_edit("homes/homestead.ron"));
        assert!(!Arc::ptr_eq(&view, &neighbour_view(&ship)), "an edit of the finishes left the old view");
    }
}
