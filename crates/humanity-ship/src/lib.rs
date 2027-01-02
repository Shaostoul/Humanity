//! humanity-ship: the home and the ship as places a person stands in (the crate split,
//! docs/design/crate-split.md; its card is docs/crates/humanity-ship.md). The home's walls, doors,
//! storeys and rooms, the ship's zones, corridors and hull, where a person can stand, see and walk
//! aboard, the starts a new player chooses, the machines a home holds (`machines`) and the
//! homestead station's orbit (`station`): plain data and geometry, no GPU, compiled into the server
//! too.
//!
//! Ships are fleet vessels where players live, work, and travel between planets. Layouts are defined
//! in RON data files under `data/ships/`.
//!
//! It uses only humanity-core. Cut out of the one crate in rung 2 (2026-11-02): what was the `ship`
//! module is the crate root (`humanity_ship::ship_structure`), and `machines` and `station` kept
//! their names under it (`humanity_ship::machines::MachineHome`). Feature flags: `native` (the
//! desktop app's parts; the root's `native` turns it on) and `test-support` (the fixtures other
//! crates' tests use, turned on only by their [dev-dependencies]).

/// The deterministic maths (humanity_core::det_math, BUG-426, 2026-11-28): exp, ln, powf, sin, cos and
/// the rest as the same bits on every platform. Re-exported so this crate calls `crate::det_math::exp(x)`
/// as the core does; tests/det_math_lint.rs refuses the std methods in this crate's non-test code.
pub(crate) use humanity_core::det_math;
/// Where newcomers arrive in a shared world while they have no home aboard: each on a free spot by the map in the
/// first town's square (data/ship/newcomers.ron).
pub mod arrivals;
pub mod assembly;
/// Where the homes are on a ship: a plot and what is under it.
pub mod at_home;
/// Where a piece built in the shared world is kept: a plot (`plot:r0-38-0`) or a shared space
/// (`zone:commons`), and what lies inside one (increment 5 of
/// docs/design/ship-homes-and-logistics.md).
pub mod build_frames;
pub mod clear_vessels;
pub mod conduits;
/// What a pipe, hose or cable is made of, as drawn today: today's four conduit kinds over the one
/// material catalog (`humanity_core::run_materials`, data/piping/pipe_materials.ron).
pub mod pipe_flow;
pub mod pipe_materials;
/// The "to code" rules for runs and the profiles that group them (data/piping/run_rules.ron;
/// spline routing rung 0, 2026-11-02). Data only until rung 8 evaluates them.
pub mod run_rules;
/// Fittings for runs: elbows, drain bends, tees, couplings, glands... (data/piping/fittings.ron).
pub mod run_fittings;
/// Anchors that hold runs: straps, hangers, J-hooks, trays, ramps (data/piping/anchors.ron).
pub mod run_anchors;
/// Benders and the radius each bends at (data/piping/benders.ron).
pub mod run_benders;
/// The coloured marker bands that say what flows in a pipe, scheme by scheme (2026-10-04,
/// data/piping/marking_schemes.ron; docs/reference/findings/2026-10-04-pipe-marking-standards.md).
pub mod pipe_marking;
pub mod door_panels;
pub mod door_points;
pub mod fibonacci;
pub mod floor_map;
pub mod garden_edge;
pub mod gardens;
/// A home's outside as its plot finishes it: the roof coverings and the frames round its doors and
/// windows.
pub mod greenhouse;
pub mod half_turn;
pub mod home_cells;
pub mod home_exterior;
pub mod home_frame;
/// A hedge or a dry-stone wall on a plot's edges, in place of its design's boards.
pub mod home_fence;
/// A hedge's leaves close by, laid along it in pieces.
pub mod hedge_leaves;
/// The boxes of flowers under a house's windows and the tubs beside its doors.
pub mod window_flowers;
/// Which outside walls are bare, and the paintings that hang there.
pub mod wall_paintings;
/// Stones made from a recipe: blocks with round edges, breaks and dents (data/homes/stones.ron).
pub mod stones;
/// A dry-stone wall laid of them, stone by stone.
pub mod stone_wall;
/// The grass and the flowers that grow on a ground, in patches (data/ship/lawns.ron).
pub mod lawns;
pub mod home_structure;
/// Every home of a kind its own: a kind's recipe (data/homes/variety/<kind>.ron) and the picks each
/// plot is dealt (`plot_looks`; docs/design/home-grid.md section 13).
pub mod home_variety;
pub mod home_water;
pub mod house_move;
/// The room two homes back to back share (data/homes/joined.ron).
pub mod joined;
/// Somebody's own home on their plot, as a visitor sees it.
pub mod shown_home;
/// Where a home's house is on its plot: gardens are for everybody to walk through, the house is its household's.
pub mod indoors;
/// The ship's levels (its distinct storey floors), and the ship cut away at one (Maps increment 3:
/// the Maps page's level picker, cutaway, room plan and plan tiles read one list).
pub mod levels;
/// What stands on the ship's still rings and what it wears: the big leaves of colored film, the lotus of armor, the glow and the
/// lamps outside (data/ship/flower.ron and four more; master plan 1.31, 2026-12-26).
pub mod leaves_and_armor;
/// The ship's elevators with their stops (Lift, LiftKey, `lifts`): what the footing runs and the
/// HUD names.
pub mod lifts;
/// The homestead's upper floor checked as the shipped design carries it (ship homes increment 7).
#[cfg(test)]
mod homestead_layout_tests;
/// The room program's layout checks (2026-11-13): the space standard and the lights on every shipped
/// design, the rest on a draft file (its six draft homes were deleted on 2026-12-11).
#[cfg(test)]
mod home_program_tests;
/// Every piece placed in every shipped home flush with its wall and in none (2026-11-14).
#[cfg(test)]
mod furniture_fit_tests;
/// Whose meter a lamp is on, and no dark room in a shared place (2026-12-22).
#[cfg(test)]
mod lamps_tests;
/// Every shared place fills the cells it takes, and its lamps hang in it (2026-12-23).
#[cfg(test)]
mod shared_places_tests;
/// No furniture stands in a doorway, and every room is walked into round its furniture.
#[cfg(test)]
mod doorway_tests;
/// Every room of every home and place we ship is walked into from its front door, and every door in it opens (2027-01-01).
#[cfg(test)]
mod home_walk_tests;
/// Every vantage in scripts/home-vantages.json stands in the room it names.
#[cfg(test)]
mod home_vantage_tests;
/// The refuge at the foot of every home's lift: its steel box, its door, its week of air (2026-12-22).
#[cfg(test)]
mod refuge_tests;
/// Open spans in a shell: open to the eye, joined for the walk only to a shared zone (2026-11-13).
#[cfg(test)]
mod open_shell_tests;
pub mod layout;
pub mod lock_types;
/// Moving aboard the shared ship: the relay's speed rules, how a fast move is declared, who is in
/// view (increment 4 of docs/design/ship-homes-and-logistics.md, data/ship/shared_world.ron).
pub mod moves;
pub mod neighbours;
/// The ground round you of every cell of the ring where nothing stands: the homes not open yet, the towns to come, the pasture.
pub mod door_signs;
pub mod near_ground;
pub mod woodwork;
/// Where a point is in the ship: aboard or not (its bounds), and whose air it breathes (a home's
/// own, the ship's shared spaces', or none) (increment 4).
pub mod ship_space;
/// Transit links: a teleporter and its partner, by stable ids (increment 4).
pub mod transit;
/// Directions aboard (Maps increment 4, rung 1): the ways through the ship's doors, across its
/// open places in straight lines and inside its walled ones over the crowd's navigation mesh, and
/// the shortest walk over them.
pub mod route;
/// Find aboard (Maps increment 4, rung 1): what a person can look for on the ship (its places,
/// homes, rooms, lifts, hangars and machines), from its own data, and the search. Native only: it
/// reads a room's words (`RoomBounds`) and the words of the kinds.
#[cfg(feature = "native")]
pub mod finds;
pub mod rooms;
/// Room finishes (docs/design/room-finishes.md): the trim catalog, a room's or a wall face's choice,
/// and how a face's finish resolves.
pub mod room_finishes;
/// The trim swept along every room's walls, mitred at the corners and stopped at the casings.
pub mod room_trim;
/// The casings round each door and window, mitred at the head, and a window's stool and apron.
pub(crate) mod room_casings;
pub mod ship_structure;
/// When two ships are the same: what a game and a server must agree on to meet, and what may differ.
pub mod same_ship;
/// The ship generator (docs/design/ship-generator.md): every size of colony ship from one short order
/// in data/ship/orders/, as a plan of named parts with zone kinds and the plan's figures.
pub mod ship_gen;
/// data/ship/drums.ron: the generated ship the world shows, where it stands in the ship's frame, and
/// the patch tree's settings for drawing its shell (ship-geometry.md section 9, rung 1).
pub mod drums;
/// data/ship/looks.ron: how each material of the generated ships is drawn in the zone view's
/// materials look (goal 2, 2026-12-18: welded plates, glass panes, grass and soil, water).
pub mod ship_looks;
/// The network of streets, roads, lanes and tram lines: its kinds, where they lie and where they meet (docs/design/ship-network.md).
pub mod ways;
/// data/ways/kinds.ron: what lies across a street, its sidewalks, its road and its grass (home-grid.md 12.2).
pub mod streets;
/// The trees along the towns' streets: which garden plans, and where they stand.
pub mod street_trees;
/// The whole generated ship as one small model file, for its spec sheet's picture
/// (docs/design/spec-sheets.md, rung 1).
pub mod ship_model;
/// data/ship/house_sign.ron: the house number by every gate (docs/design/ship-homes-and-logistics.md question 19).
pub mod house_sign;
/// data/ship/street_lamps.ron: the lamps along every street of a ring (ship generator rung 3g).
pub mod street_lamps;
/// data/ship/street_things.ron: benches, taps, bins and notice boards along every street (docs/design/ship-network.md section 4).
pub mod street_things;
/// data/ship/barracks.ron: bunks for good and in an emergency (docs/design/home-grid.md section 11.7).
pub mod barracks;
/// data/ship/pasture_fence.ron: the fence and gates round the herds' grass (docs/design/ship-animals.md, rung 3).
pub mod pasture_fence;
/// data/ship/sunline.ron: the generated ship's own light, one shared day from each ring's axis
/// (master plan 3.2 and 3.13; ship generator rung 3).
pub mod sunline;
/// data/ship/lamps.ron: the lamps at a stop between two stars, and what goes dim first when power is short
/// (docs/design/ship-lamps.md).
pub mod ship_lamps;
/// How much of the far side's light reaches a spot of a ring's deck through its roofs, for the light
/// in the shade there (ship generator rung 3f).
pub mod ring_shade;
/// The roof's bars seen from too far off to be drawn: which part of the glass each hides.
pub mod roof_lines;
/// The roofed halls that stand open to a garden on one side, found by their roofs (the room light asks).
pub mod open_halls;
pub mod ring_ground;
/// How far each ring of the ship has turned, and which part of it the eye turns with.
pub mod ring_turns;
/// The camera flights round the ship (data/cinema/): what one can be, and where the camera is at each second of it.
pub mod flights;
pub mod flights_ground;
/// The whole floor of a ring laid flat, and the ring of flat plates it is (living at any plot,
/// docs/design/ship-generator.md section 11).
pub mod floor;
/// The world ship's places: its homes' plots, its streets and spine, and the shared places of
/// data/ship/shared_places.ron, on its generated ring's cells (the ship generator's goal 3).
pub mod ring_plots;
/// A home and its garden drawn once from straight above, for the ring's far floor (ship generator
/// rung 3b).
pub mod plot_bake;
/// The streets, front walks and paths people walk out of doors, and the look they are laid in.
pub mod paved_ways;
/// Which home's picture stands on each cell of the ring's far floor (ship generator rung 3b).
pub mod plot_floor;
/// The homes that stand on the plots past the drawn dozen: their pieces, bent to the ring's floor, and
/// which cells are near enough to stand one (ship generator rung 3c).
pub mod plot_copies;
/// Where on a storey of a home a person can stand: a floor with room over it, inside the rooms,
/// never a glass lid or an opening (ship homes increment 7; the build editor's close).
pub mod standing;
/// What a storey edit does to a home, with no editor around it (the B editor's pure half, ship homes
/// increment 7): the storey edited, its name, a new wall or floor slab, the cut-away's box.
pub mod storey_edits;
/// The starts as data (increment 6, data/homes/starts.ron): what each builds, who lives there and
/// what a new character carries (one start since 2026-12-18, the homestead on a cell of the ring;
/// the cabin and apartment went with the seed ship); and the `game_home` wire.
pub mod starts;
pub mod structure;
/// What the eye can see aboard, in three dimensions: the walk-up target and the HUD's labels
/// (ship homes increment 7 review). Walls block across their own heights, solid slabs block.
pub mod sight;
pub mod wall_collision;
/// People who walk somewhere, through doors, round furniture and each other (crowd navigation
/// rung 1, 2026-11-13, docs/design/crowd-navigation.md): the navigation mesh built from the walls,
/// doors, floors and furniture, the path over it, and the avoidance between people.
pub mod crowd_nav;
/// A town's people through the day (2026-12-23, docs/design/crowd-simulation.md, "One town's day"): who
/// is on a town square at a moment and where, worked out alike on every computer from a data file, the
/// ship's walls and the clock, with nothing sent.
pub mod town_life;
pub mod room_types;
/// Respawners as places: where a person wakes after a death (game-setting-and-intro.md 5.6).
pub mod respawners;
#[cfg(test)]
mod respawners_tests;
// The two-storey homestead and its bit of the seed ship, which the tests of a taller home read
// (tests/fixtures/homes/, 2026-12-18).
#[cfg(any(test, feature = "test-support"))]
pub mod test_homes;

// Data-driven machine layout for the 3D home (pure data, relay-safe). The renderer
// placement lives in load_world (native); the structs + RON loader compile everywhere.
pub mod machines;
/// Crewed stations: the homestead as a real orbiting, pointed object.
pub mod station;
/// The trams on the lower deck: their stops, where each car is at any moment, and the ride.
pub mod tram;
pub mod zone_finder;

// Tests of the crates below that reach the ship to do it, moved up from beside their code (the crate
// split, 2026-10-31, docs/design/crate-split.md): crossing_tests.rs.
#[cfg(test)]
mod crossing_tests;
#[cfg(test)]
mod unread_file_tests;
#[cfg(all(test, feature = "native"))]
mod web_plan_tests;
