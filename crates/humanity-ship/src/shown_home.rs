//! SOMEBODY'S OWN HOME ON THEIR PLOT (docs/design/who-may-come-in.md, rung 3): the house they built and the furniture in it, as a
//! visitor sees them, in place of the plain home of its kind. What they are comes from the copy the server keeps of an open home
//! (humanity_systems `HomeCopy`); this says where each piece stands.
//!
//! EACH STANDS WHERE IT STANDS IN THEIR OWN GAME: laid from the same point, turned with the home in an odd row, by the rules
//! that lay one's own (`ShipStructure::zone_rects`, `MachineHome::place`). Nothing here runs, holds or makes anything: it is to look at.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use crate::door_panels::PanelPlacement;
use crate::machines::{resolve_zone_rect, HouseholdMachines, MachineHome, PlacedMachine, ZoneRect};
use crate::ship_structure::{design_fits_plot, HomeDesign, Plot, ShipStructure, ShipZone, HOME_POD_ZONE_ID, HOME_ZONE_ID};

/// The house that stands on a neighbour's plot.
#[derive(Debug, Clone)]
pub enum House {
    /// One of its kind's shipped designs, the one its plot was dealt.
    Shipped(&'static HomeDesign),
    /// Its owner's own.
    Shown(Arc<ShownHome>),
}

impl std::ops::Deref for House {
    type Target = HomeDesign;
    fn deref(&self) -> &HomeDesign {
        match self {
            House::Shipped(d) => d,
            House::Shown(s) => &s.design,
        }
    }
}

impl House {
    /// Its design for as long as the ship is lent, not only the view it was found in. None for a home the ship shows no longer.
    pub fn of<'a>(&self, ship: &'a ShipStructure) -> Option<&'a HomeDesign> {
        match self {
            House::Shipped(d) => Some(*d),
            House::Shown(_) => ship.shown.as_ref().map(|s| &s.design),
        }
    }
}

/// Numbers each home shown in this run, so that what is worked out of one is never taken for another's.
static NEXT: AtomicU64 = AtomicU64::new(1);

/// A home as it stands on a plot that is somebody else's.
#[derive(Debug, Clone)]
pub struct ShownHome {
    pub n: u64,
    pub plot: String,
    /// The house as it stands there: turned half round in an odd row.
    pub design: HomeDesign,
    /// It as a part of the ship, for whoever walks in it (`Zones::fitted`): its body once more, with its place.
    pub zone: ShipZone,
    /// Where its house stands, on its plot.
    pub indoors: crate::indoors::Indoors,
    pub furniture: Vec<Shown>,
}

/// One piece of furniture, and what it is in the catalog.
#[derive(Debug, Clone)]
pub struct Shown {
    pub kind: String,
    pub placed: PlacedMachine,
}

impl ShownHome {
    /// The home `design` with `rows` in it, on `plot` of `ship`. `mine` is the household of whoever looks: the catalog is theirs, as
    /// it is this app's, so a piece this app does not know is left out. None for a plot the ship does not have, or a house that does
    /// not fit it.
    pub fn on(ship: &ShipStructure, plot: &str, design: &HomeDesign, rows: HouseholdMachines, mine: &MachineHome) -> Option<ShownHome> {
        let plot = ship.plots.iter().find(|p| p.id == plot)?;
        if let Err(e) = design_fits_plot(design, plot) {
            log::warn!("Homes: the home on {} is shown as a plain one: {e}", plot.id);
            return None;
        }
        let design = design.on(plot).into_owned();
        let rects = rects(ship, plot, &design);
        let mut theirs = mine.clone();
        theirs.set_household_rows(rows);
        // A piece on the lower deck of a home whose lower deck is not built here has nowhere to stand.
        let stands = |zone: &str| zone == HOME_ZONE_ID || (zone == HOME_POD_ZONE_ID && rects.len() > 1);
        let place = |i: crate::machines::MachineInstance| {
            let placed = theirs.place(&i, None, resolve_zone_rect(&rects, &i.zone))?;
            Some(Shown { kind: i.machine, placed })
        };
        let furniture = theirs.all_instances().into_iter().filter(|i| stands(&i.zone)).filter_map(place).collect();
        let zone = ShipZone { id: plot.id.clone(), label: String::new(), purpose: "residence".into(), origin: plot.origin, body: design.body.clone() };
        let indoors = crate::indoors::Indoors::of(&design.body);
        Some(ShownHome { n: NEXT.fetch_add(1, Ordering::Relaxed), plot: plot.id.clone(), design, zone, indoors, furniture })
    }

    /// The home shown on `plot` of `ship`, if one is.
    pub fn at<'a>(ship: &'a ShipStructure, plot: &str) -> Option<&'a Arc<ShownHome>> {
        ship.shown.as_ref().filter(|s| s.plot == plot)
    }

    /// The doors and windows inside it, where they are on the ship: a visitor uses them as they use their own.
    pub fn panels(&self, ship: &ShipStructure) -> Vec<PanelPlacement> {
        let Some(plot) = ship.plots.iter().find(|p| p.id == self.plot) else { return Vec::new() };
        crate::door_panels::panels_at(&self.design.body, plot.origin.into())
    }
}

/// Where the rows of the home on `plot` are laid, the house first and then its lower deck where that is built: the two
/// `ShipStructure::zone_rects` has for one's own home (the test holds them to each other). `design` as it stands.
fn rects(ship: &ShipStructure, plot: &Plot, design: &HomeDesign) -> Vec<ZoneRect> {
    let half_turn = plot.half_turn();
    let over = crate::joined::over_the_line(&design.body);
    let low = if half_turn { over } else { 0.0 };
    let house = ZoneRect {
        id: HOME_ZONE_ID.to_string(),
        origin: (plot.origin.0 - low, plot.origin.1, plot.origin.2),
        size: (design.body.width + over, design.body.depth, design.body.height),
        frame: (design.trunk.0 + low, 0.0, design.trunk.1),
        half_turn,
    };
    let below = crate::ring_plots::pod_zone_id(&plot.id);
    let pod = ship.zones.iter().rfind(|z| z.id == below).map(|z| ZoneRect {
        id: HOME_POD_ZONE_ID.to_string(),
        origin: z.origin,
        size: (z.body.width, z.body.depth, z.body.height),
        frame: if half_turn { (z.body.width, 0.0, z.body.depth) } else { (0.0, 0.0, 0.0) },
        half_turn,
    });
    std::iter::once(house).chain(pod).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> std::path::PathBuf {
        std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// A VISITOR SEES EACH PIECE WHERE ITS OWNER HAS IT, on a plot of an even row and on one of an odd row, where the home stands
    /// turned half round: the owner's own game, with the home on its plot, and the visitor's, with their own home elsewhere.
    /// Seen red 2026-12-25 with a turned plot not turned: "r0-33-0, its lower deck built".
    #[test]
    fn a_shown_home_s_furniture_stands_where_its_owner_has_it() {
        let ship_at = |plot: &str| ShipStructure::load_and_assemble_shipped(&data(), Some(plot)).expect("the shipped ship assembles");
        let mine = MachineHome::load(&data().join("machines/home.ron")).expect("the household's machines");
        let visitor = ship_at("r0-30-0");
        for plot in ["r0-32-0", "r0-33-0"] {
            let owner = ship_at(plot);
            let (own, design) = (owner.zone_rects(), owner.home_design().expect("the owner's home"));
            // Moved from where the file has it, so that a piece that stands as the visitor's own does is not enough.
            let mut rows = mine.household_rows();
            let moved = rows.instances.iter_mut().find(|i| i.zone == HOME_ZONE_ID).expect("a piece in the home");
            moved.offset.0 += 0.5;
            let mut theirs = mine.clone();
            theirs.set_household_rows(rows.clone());
            let stands = |home: &MachineHome, below: bool| {
                let all = home.all_instances().into_iter().filter(|i| i.zone == HOME_ZONE_ID || (below && i.zone == HOME_POD_ZONE_ID));
                all.filter_map(|i| home.place(&i, None, resolve_zone_rect(&own, &i.zone))).map(|p| (p.id, p.pos, p.rotation, p.size)).collect::<Vec<_>>()
            };
            let seen = |on: &ShipStructure| {
                let shown = ShownHome::on(on, plot, &design, rows.clone(), &mine).expect("a home that fits");
                shown.furniture.into_iter().map(|s| (s.placed.id, s.placed.pos, s.placed.rotation, s.placed.size)).collect::<Vec<_>>()
            };
            assert!(stands(&theirs, true).len() > 50, "a furnished home");
            assert_eq!(seen(&owner), stands(&theirs, true), "{plot}, its lower deck built");
            assert_eq!(seen(&visitor), stands(&theirs, false), "{plot}, from another home");
        }
    }

    /// THE HOUSE ITSELF STANDS THERE, in place of the plain one of its kind: its walls to the eye and to a body, and its doors, after every
    /// other door aboard, so that none of those changes its place in the list. Shown no longer, the plain one stands again.
    /// Seen red 2026-12-25 with the plain house drawn in its place: "r0-32-0: the walls they have, left: 25, right: 24".
    #[test]
    fn a_shown_home_stands_in_place_of_the_plain_one() {
        use crate::door_panels::{panels_of_homes_round, ship_panel_placements};
        use crate::neighbours::neighbour_view;
        use crate::wall_collision::ship_wall_segments;
        let mine = MachineHome::load(&data().join("machines/home.ron")).expect("the household's machines");
        for plot in ["r0-32-0", "r0-33-0"] {
            let mut ship = ShipStructure::load_and_assemble_shipped(&data(), Some("r0-30-0")).expect("the shipped ship assembles");
            ship.open.plots.insert(plot.into());
            let stands = |ship: &ShipStructure| {
                let view = neighbour_view(ship);
                (view.on_plot(plot).expect("it stands").design.body.walls.len(), view.meshes().material_walls.iter().map(|w| w.0.len()).sum::<usize>())
            };
            let (plain, doors, solid) = (stands(&ship), ship_panel_placements(&ship), ship_wall_segments(&ship).len());
            let aboard = doors.len() - panels_of_homes_round(&ship).len();
            // Theirs has one wall inside it less, one with a doorway.
            let mut design = HomeDesign::built_in(&ship.plots.iter().find(|p| p.id == plot).unwrap().kind).expect("a home's kind");
            let taken = design.body.walls.iter().position(|w| w.openings.len() == 1).expect("a wall with one doorway");
            design.body.walls.remove(taken);
            let shown = ShownHome::on(&ship, plot, &design, HouseholdMachines::default(), &mine).expect("a home that fits");
            ship.shown = Some(Arc::new(shown));
            let theirs = stands(&ship);
            assert_eq!(theirs.0, design.body.walls.len(), "{plot}: the walls they have");
            assert!(theirs.1 != plain.1 && ship_wall_segments(&ship).len() < solid, "{plot}: to the eye and to a body");
            let now = ship_panel_placements(&ship);
            let inside = crate::door_panels::panel_placements(&design.body).len();
            let on_it = |list: &[crate::door_panels::PanelPlacement]| {
                let (lo, hi) = ship.plots.iter().find(|p| p.id == plot).unwrap().aabb();
                list.iter().filter(|p| p.center.x > lo.x && p.center.x < hi.x && p.center.z > lo.z && p.center.z < hi.z).count()
            };
            assert_eq!(on_it(&now[aboard..]), inside, "{plot}: their doors and windows, in place of the plain home's ways in");
            assert_eq!(on_it(&now[now.len() - inside..]), inside, "{plot}: the last of all");
            assert!(doors[..aboard].iter().zip(&now).all(|(a, b)| a.center == b.center), "{plot}: after every other");
            ship.shown = None;
            assert_eq!(stands(&ship), plain, "{plot}: shown no longer");
        }
    }

    /// THE NEXT HOME'S HEDGE GIVES WAY TO THE WALLS THAT ARE SHOWN: along the line behind it, where a homestead's house has its back,
    /// and along none of it where its owner has taken the walls down.
    #[test]
    fn a_hedge_gives_way_to_the_walls_that_are_shown() {
        let mine = MachineHome::load(&data().join("machines/home.ron")).expect("the household's machines");
        let mut ship = ShipStructure::load_and_assemble_shipped(&data(), Some("r0-30-0")).expect("the shipped ship assembles");
        let mut taken = |walls: bool| {
            let mut design = HomeDesign::built_in("homestead").expect("the homestead");
            if !walls {
                design.body.walls.clear();
            }
            let shown = ShownHome::on(&ship, "r0-32-0", &design, HouseholdMachines::default(), &mine).expect("a home that fits");
            ship.shown = Some(Arc::new(shown));
            let homes = crate::neighbours::designs_as_they_stand(&ship);
            let (plot, behind) = homes.iter().find(|(p, _)| p.id == "r0-33-0").expect("the home behind it");
            crate::home_fence::Lines::of(&ship).taken(plot.origin, &behind.body).iter().map(|(_, from, to)| to - from).sum::<f32>()
        };
        let (whole, bare) = (taken(true), taken(false));
        assert!(whole > bare + 15.0, "{whole} m with its walls, {bare} m without");
    }

    /// A house larger than its plot is not shown, nor one on a plot the ship does not have.
    /// Seen red 2026-12-25 with its size not asked: "assertion failed: !on(&design, 'r0-32-0')".
    #[test]
    fn a_home_that_does_not_fit_is_not_shown() {
        let ship = ShipStructure::load_and_assemble_shipped(&data(), Some("r0-30-0")).expect("the shipped ship assembles");
        let mine = MachineHome::load(&data().join("machines/home.ron")).expect("the household's machines");
        let mut design = HomeDesign::built_in("homestead").expect("the homestead");
        let on = |design: &HomeDesign, plot: &str| ShownHome::on(&ship, plot, design, HouseholdMachines::default(), &mine).is_some();
        assert!(on(&design, "r0-32-0") && !on(&design, "r9-99-9"));
        design.body.width += 3.0;
        assert!(!on(&design, "r0-32-0"));
    }
}
