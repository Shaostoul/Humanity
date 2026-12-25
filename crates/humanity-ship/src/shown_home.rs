//! SOMEBODY'S OWN HOME ON THEIR PLOT (docs/design/who-may-come-in.md, rung 3): the house they built and the furniture in it, as a
//! visitor sees them, in place of the plain home of its kind. What they are comes from the copy the server keeps of an open home
//! (humanity_systems `HomeCopy`); this says where each piece stands.
//!
//! EACH STANDS WHERE IT STANDS IN THEIR OWN GAME: laid from the same point, turned with the home in an odd row, by the rules
//! that lay one's own (`ShipStructure::zone_rects`, `MachineHome::place`). Nothing here runs, holds or makes anything: it is to look at.

use crate::machines::{resolve_zone_rect, HouseholdMachines, MachineHome, PlacedMachine, ZoneRect};
use crate::ship_structure::{design_fits_plot, HomeDesign, Plot, ShipStructure, HOME_POD_ZONE_ID, HOME_ZONE_ID};

/// A home as it stands on a plot that is somebody else's.
#[derive(Debug, Clone)]
pub struct ShownHome {
    pub plot: String,
    /// The house as it stands there: turned half round in an odd row.
    pub design: HomeDesign,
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
        Some(ShownHome { plot: plot.id.clone(), design, furniture })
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
    #[test]
    fn a_shown_home_s_furniture_stands_where_its_owner_has_it() {
        let ship_at = |plot: &str| ShipStructure::load_and_assemble_shipped(&data(), Some(plot)).expect("the shipped ship assembles");
        let mine = MachineHome::load(&data().join("machines/home.ron")).expect("the household's machines");
        let visitor = ship_at("r0-34-0");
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

    /// A house larger than its plot is not shown, nor one on a plot the ship does not have.
    #[test]
    fn a_home_that_does_not_fit_is_not_shown() {
        let ship = ShipStructure::load_and_assemble_shipped(&data(), Some("r0-34-0")).expect("the shipped ship assembles");
        let mine = MachineHome::load(&data().join("machines/home.ron")).expect("the household's machines");
        let mut design = HomeDesign::built_in("homestead").expect("the homestead");
        let on = |design: &HomeDesign, plot: &str| ShownHome::on(&ship, plot, design, HouseholdMachines::default(), &mine).is_some();
        assert!(on(&design, "r0-32-0") && !on(&design, "r9-99-9"));
        design.body.width += 3.0;
        assert!(!on(&design, "r0-32-0"));
    }
}
