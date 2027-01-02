//! Tests of the pieces the server keeps, the game's side (shared_build.rs). Each was seen to fail
//! before it passed; the failure is in its comment.

use super::*;
use humanity_ship::build_frames::BuildFrames;
use humanity_systems::construction::placement;
use humanity_systems::inventory::{placed::PlacedItem, Inventory, ItemRegistry, TransferOp};
use glam::Quat;
use std::sync::Mutex;

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn registry() -> BlueprintRegistry {
    BlueprintRegistry::from_ron(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/basic.ron"))).unwrap()
}

/// The shipped ship with the home on `plot`.
fn ship(plot: &str) -> ShipStructure {
    ShipStructure::load_and_assemble_shipped(&data_dir(), Some(plot)).expect("the shipped ship assembles")
}

/// A point on the floor of plot `id` of the shipped ship, `x` and `z` in from its corner. (The
/// seed ship's plots were 55 x 89 m, r0-30-0 99 m south of r0-32-0, until 2026-12-18; the generated ship's are
/// 21 x 34 m, in a row along the ship's length.)
fn in_plot(id: &str, x: f32, z: f32) -> Vec3 {
    let s = ship("r0-32-0");
    let p = s.plots.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("the ship has {id}"));
    Vec3::new(p.origin.0 + x, p.origin.1, p.origin.2 + z)
}

/// A point on the Commons' floor, `x` and `z` in from its corner (the seed ship's (65, 0, 20)
/// until 2026-12-18).
fn in_commons(x: f32, z: f32) -> Vec3 {
    BuildFrames::of_ship(&ship("r0-32-0")).get("zone:commons").expect("the Commons' frame").origin + Vec3::new(x, 0.0, z)
}

/// The relay's clock, Unix seconds.
const T: f64 = 1_759_500_000.0;

/// A piece as the relay sends it: `local` metres from its frame's corner, unturned, the blueprint's
/// size, kept at `placed_at`.
fn piece(id: u64, bp: &str, local: [f32; 3], placed_at: f64, mine: bool) -> Piece {
    let size = registry().get(bp).unwrap_or_else(|| panic!("{bp} in basic.ron")).size;
    Piece { piece_id: id, blueprint_id: bp.into(), position: local, rotation: [0.0, 0.0, 0.0, 1.0], scale: size, placed_at, mine }
}

/// A frame's whole list in one part.
fn list(frame: &str, seq: u64, pieces: Vec<Piece>) -> FromRelay {
    part(frame, seq, 1, 1, pieces)
}

fn part(frame: &str, seq: u64, part: u32, parts: u32, pieces: Vec<Piece>) -> FromRelay {
    FromRelay::Pieces { frame: frame.into(), seq, server_time: T, part, parts, pieces }
}

fn built(frame: &str, seq: u64, piece: Piece, req_id: Option<u32>) -> FromRelay {
    FromRelay::Built { frame: frame.into(), seq, server_time: T, piece, req_id }
}

fn unbuilt(frame: &str, seq: u64, piece_id: u64, req_id: Option<u32>) -> FromRelay {
    FromRelay::Unbuilt { frame: frame.into(), seq, piece_id, req_id }
}

fn refused(req_id: Option<u32>, action: Action, reason: Reason, why: Option<Why>) -> FromRelay {
    FromRelay::Refused { req_id, action, reason, why, message: "(the relay's words)".into() }
}

/// What the game holds for one test: the books, a world with the player's pack, the data the code
/// reads (blueprints, items, the channels), and the GUI state with the home on `plot`, in a shared
/// world.
struct Game {
    sb: SharedBuild,
    world: hecs::World,
    data: DataStore,
    gui: GuiState,
}

impl Game {
    fn at(plot: &str) -> Game {
        let mut data = DataStore::new();
        data.insert("blueprint_registry", registry());
        data.insert("item_registry", ItemRegistry::from_csv(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/items.csv"))).unwrap());
        data.insert("inventory_transfer_ops", Mutex::new(Vec::<TransferOp>::new()));
        data.insert(shared::OUT_CHANNEL, OutQueue::default());
        data.insert("build_request", Mutex::new(Vec::<BuildRequest>::new()));
        let mut world = hecs::World::new();
        world.spawn((Inventory::new(16), humanity_core::ecs::components::Controllable));
        let mut gui = GuiState::default();
        gui.build.ship_structure = Some(ship(plot));
        gui.world_people.copresence_active = true;
        Game { sb: SharedBuild::default(), world, data, gui }
    }

    fn cx(&mut self) -> Ctx<'_> {
        Ctx { sb: &mut self.sb, world: &mut self.world, data: &self.data, gui: &mut self.gui }
    }

    /// The relay says `m`, written as it goes on the wire.
    fn hear(&mut self, m: &FromRelay) -> bool {
        let v = serde_json::to_value(m).unwrap();
        on_message(&mut self.cx(), &v)
    }

    /// A relay message written as JSON (one this file has no variant for builds it by hand).
    fn hear_json(&mut self, v: serde_json::Value) -> bool {
        on_message(&mut self.cx(), &v)
    }

    /// A welcome, as the relay writes it (`ranks` may be missing).
    fn welcome(&mut self, v: serde_json::Value) {
        welcome(&mut self.cx(), &v);
    }

    /// One frame of `dt` real seconds, joined and welcomed.
    fn frame(&mut self, dt: f32) {
        tick_core(&mut self.cx(), dt, true, true);
    }

    /// One frame of `dt` real seconds out of the shared world: a Respawn's step out, a dropped
    /// socket, before the next join goes.
    fn out(&mut self, dt: f32) {
        tick_core(&mut self.cx(), dt, false, false);
    }

    /// One frame of `dt` real seconds joined again, the welcome not yet here.
    fn rejoining(&mut self, dt: f32) {
        tick_core(&mut self.cx(), dt, true, false);
    }

    /// What went to the relay since the last look.
    fn sent(&mut self) -> Vec<serde_json::Value> {
        self.sb.outbox.drain(..).map(|m| serde_json::from_str(&m).unwrap()).collect()
    }

    /// Every piece the server keeps in the world: (piece id, frame, finished), in id order.
    fn pieces(&self) -> Vec<(u64, String, bool)> {
        let mut out: Vec<(u64, String, bool)> = self
            .world
            .query::<(&SharedPiece, Option<&Structure>)>()
            .iter()
            .map(|(k, done)| (k.piece_id, k.frame.clone(), done.is_some()))
            .collect();
        out.sort();
        out
    }

    fn entity(&self, id: u64) -> hecs::Entity {
        entity_of(&self.world, id).unwrap_or_else(|| panic!("piece {id} is in the world"))
    }

    /// What was queued back into the backpack.
    fn ops(&self) -> Vec<TransferOp> {
        self.data.get::<Mutex<Vec<TransferOp>>>("inventory_transfer_ops").unwrap().lock().unwrap().clone()
    }

    /// A build the ConstructionSystem paid for, waiting in the channel: `bp` at the floor point
    /// (x, z) of ship metres, posed as the ghost poses it, having spent `spent`.
    fn paid(&mut self, frame: &str, bp: &str, x: f32, z: f32, spent: Spent) -> Transform {
        let reg = registry();
        let pose = placement::placement_pose(reg.get(bp).unwrap(), Vec3::new(x, 0.0, z), 0, &hecs::World::new(), &reg, None);
        let intent = SharedBuildIntent { frame: frame.into(), blueprint_id: bp.into(), pose: pose.clone(), spent };
        self.data.get::<OutQueue>(shared::OUT_CHANNEL).unwrap().lock().unwrap().push(intent);
        pose
    }
}

fn planks(n: u32) -> Spent {
    Spent { pack: vec![("wood_plank_0".into(), n)], storage: Vec::new() }
}

fn plank_op(n: u32) -> TransferOp {
    TransferOp { item_id: "wood_plank_0".into(), qty: n, add: true, ..Default::default() }
}

/// The relay's `game_pieces_check` (every 5 s, shared.rs `FromRelay::Check`): `frames` as
/// `{"plot:p1": 4, ...}`, `ranks` as the welcome writes them. Written by hand, as the relay sends it.
fn check(frames: serde_json::Value, ranks: serde_json::Value) -> serde_json::Value {
    serde_json::json!({ "type": "game_pieces_check", "frames": frames, "ranks": ranks })
}

/// The `game_pieces_request` for `frame`, as the game sends it.
fn asks_for(frame: &str) -> serde_json::Value {
    serde_json::json!({ "type": "game_pieces_request", "frame": frame })
}

/// THE GATE, EVERY ROW (plan section 3.4). On the shipped ship with the home on r0-32-0: OFFLINE, as
/// before increment 5 (your own yard yes, the Commons and someone else's plot no, the Dev mode
/// anywhere, a guest nowhere); a planet's ground is always the player's own; IN A SHARED WORLD, a
/// shell piece in your own yard goes to the server and a chest stays in your home; a foundation
/// over your plot's line is refused for the plot rule; someone else's plot refuses a wall as theirs
/// and a chest for its kind; the Commons refuses a wall without the ship-editing rank and takes it
/// with the rank, but never a chest; a corridor takes nothing (with the rank its own words: since
/// 2026-12-18 shown off every place, at the empty row of r0-32-0's pair (6 m past r0-32-0's 34 m since
/// 2026-12-19), as the generated ship's
/// corridors are a metre long and no point of the build grid falls inside one); the
/// Dev mode is exempt from nothing; a guest builds on no plot but in the Commons with the rank; and
/// a wall reaching past the Commons' edge is refused for that.
///
/// Seen red 2026-10-05 with the zone and rank arm removed from `gate` (every shared space refused
/// for the rank): `["joined, the rank, a wall in the Commons: want Shared(\"zone:commons\"), got
/// Refused(\"the ship's shared spaces are built by people this server has given that rank\")",
/// "joined guest, the rank, a wall in the Commons: want Shared(\"zone:commons\"), got Refused(\"the
/// ship's shared spaces are built by people this server has given that rank\")", "joined, the rank,
/// a wall past the Commons' edge: want Refused(\"a piece in the ship's shared spaces must stand
/// wholly inside one\"), got Refused(\"the ship's shared spaces are built by people this server has
/// given that rank\")"]`.
#[test]
fn the_gate_in_and_out_of_the_shared_world() {
    let reg = registry();
    let p1 = ship("r0-32-0");
    let guest = p1.put_home_away().expect("the home can be put away");
    let none = Ranks::default();
    let rank = Ranks { can_edit_ship: true, take_down_any: false };
    let theirs = |w: Why| Gate::Refused(shared::why_words(Action::Build, Reason::NotAllowed, Some(w)));
    let plot_rule = |g: bool| Gate::Refused(build_place::off_plot_reason(g).to_string());
    let shells = Gate::Refused(shared::only_shell_pieces_words(&reg));
    struct Row<'a> {
        what: &'a str,
        joined: bool,
        dev: bool,
        ship: &'a ShipStructure,
        bp: &'a str,
        at: (f32, f32),
        planet: bool,
        ranks: Ranks,
        want: Gate,
    }
    #[allow(clippy::too_many_arguments)]
    fn row<'a>(what: &'a str, joined: bool, dev: bool, ship: &'a ShipStructure, bp: &'a str, at: (f32, f32), ranks: Ranks, want: Gate) -> Row<'a> {
        Row { what, joined, dev, ship, bp, at, planet: false, ranks, want }
    }
    let xz = |v: Vec3| (v.x, v.z);
    let (yard, commons, their_plot) = (xz(in_plot("r0-32-0", 10.0, 10.0)), xz(in_commons(16.0, 30.0)), xz(in_plot("r0-30-0", 10.0, 10.0)));
    // A spot in nobody's plot and no place: the first empty cell along the ring (the herds' grass), its middle.
    let frames = BuildFrames::of_ship(&p1);
    let corridor = (-16..=19)
        .map(|pair| in_plot("r0-32-0", 74.0 * pair as f32 + 17.0, 27.0))
        .find(|at| frames.frame_at(*at).is_none())
        .map(xz)
        .expect("a cell with nothing on it");
    let mut rows = vec![
        row("offline, your yard", false, false, &p1, "wood_wall", yard, none, Gate::Private),
        row("offline, the Commons", false, false, &p1, "wood_wall", commons, none, plot_rule(false)),
        row("offline, someone else's plot", false, false, &p1, "wood_wall", their_plot, none, plot_rule(false)),
        row("offline Dev, the Commons", false, true, &p1, "wood_wall", commons, none, Gate::Private),
        row("offline guest, the default plot's yard", false, false, &guest, "wood_wall", yard, none, plot_rule(true)),
        row("joined, your yard, a wall", true, false, &p1, "wood_wall", yard, none, Gate::Shared("plot:r0-32-0".into())),
        row("joined, your yard, a chest", true, false, &p1, "storage_chest", yard, none, Gate::Private),
        // A 4 m foundation centred on r0-32-0's far edge, 34 m along (21 m until 2026-12-19).
        row("joined, a foundation over your plot's line", true, false, &p1, "wood_foundation", xz(in_plot("r0-32-0", 34.0, 17.0)), none, plot_rule(false)),
        row("joined, someone else's plot, a wall", true, false, &p1, "wood_wall", their_plot, none, theirs(Why::NotYourPlot)),
        row("joined, someone else's plot, a chest", true, false, &p1, "storage_chest", their_plot, none, shells.clone()),
        row("joined, the Commons, no rank", true, false, &p1, "wood_wall", commons, none, theirs(Why::ShipRank)),
        row("joined, the rank, a wall in the Commons", true, false, &p1, "wood_wall", commons, rank, Gate::Shared("zone:commons".into())),
        row("joined, the rank, a chest in the Commons", true, false, &p1, "storage_chest", commons, rank, shells.clone()),
        row("joined, a corridor, no rank", true, false, &p1, "wood_wall", corridor, none, plot_rule(false)),
        row("joined, the rank, a corridor", true, false, &p1, "wood_wall", corridor, rank, Gate::Refused(not_in_a_corridor().into())),
        row("joined Dev, the Commons, no rank", true, true, &p1, "wood_wall", commons, none, theirs(Why::ShipRank)),
        row("joined Dev, someone else's plot", true, true, &p1, "wood_wall", their_plot, none, theirs(Why::NotYourPlot)),
        row("joined guest, the default plot's yard", true, false, &guest, "wood_wall", yard, none, theirs(Why::Guest)),
        row("joined guest, the rank, a wall in the Commons", true, false, &guest, "wood_wall", commons, rank, Gate::Shared("zone:commons".into())),
        // The Commons is 68 m wide (34 m until 2026-12-23): a wall centred on its east edge running
        // east-west reaches 2 m past it.
        row("joined, the rank, a wall past the Commons' edge", true, false, &p1, "wood_wall", xz(in_commons(68.0, 30.0)), rank, Gate::Refused(zone_edge().into())),
    ];
    rows.push(Row { planet: true, ..row("joined, on a planet's ground", true, false, &p1, "wood_wall", commons, none, Gate::Private) });
    let site = PlanetSite { body: "earth".into(), origin: glam::DVec3::new(6.371e6, 0.0, 0.0) };
    let world = hecs::World::new();
    let mut wrong = Vec::new();
    for r in &rows {
        let bp = reg.get(r.bp).unwrap_or_else(|| panic!("{} in basic.ron", r.bp));
        let pose = placement::placement_pose(bp, Vec3::new(r.at.0, 0.0, r.at.1), 0, &world, &reg, None);
        let got = gate(&GateInput {
            joined: r.joined,
            ship_scope: r.dev,
            ship: Some(r.ship),
            registry: Some(&reg),
            bp: Some(bp),
            pose: &pose,
            site: r.planet.then_some(&site),
            ranks: r.ranks,
            household: &crate::net::household::Household::default(),
            held: &[],
            now_s: 0,
        });
        if got != r.want {
            wrong.push(format!("{}: want {:?}, got {:?}", r.what, r.want, got));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// THE TAKE-DOWN GATE MIRRORS THE RELAY'S `may_remove`. The home on r0-32-0: the holder takes down
/// anything on their own plot, their own piece or a household member's; a visitor with no working
/// household permit takes down nothing on someone else's plot, not even a piece of their own there
/// (with one: `take_down_gate_lets_a_permit_holder_take_down_only_their_own`); the
/// Commons needs the ship-editing rank; the server's admins take down anything anywhere; a guest
/// takes down nothing on the plot their home stood on; a frame the ship does not have is nobody's.
/// And F's refusal reads as the take-down sentence of the contract.
///
/// Seen red 2026-10-05 with the visitor row allowed (`take_down_gate`'s last arm `Ok(())`):
/// `["a visitor, the holder's piece on p2: want Err(NotYourPlot), got Ok(())", "a visitor, their own
/// piece on p2 (no permit): want Err(NotYourPlot), got Ok(())", "a guest, the default plot: want
/// Err(NotYourPlot), got Ok(())", "a planet site: want Err(NotYourPlot), got Ok(())"]`.
#[test]
fn take_down_gate_mirrors_may_remove() {
    let p1 = ship("r0-32-0");
    let guest = p1.put_home_away().unwrap();
    let kept = |frame: &str, mine: bool| SharedPiece { piece_id: 7, frame: frame.into(), mine };
    let none = Ranks::default();
    let rank = Ranks { can_edit_ship: true, take_down_any: false };
    let admin = Ranks { can_edit_ship: true, take_down_any: true };
    let rows: Vec<(&str, &ShipStructure, SharedPiece, Ranks, Result<(), Why>)> = vec![
        ("the holder, their own piece on their plot", &p1, kept("plot:r0-32-0", true), none, Ok(())),
        ("the holder, a household member's piece on their plot", &p1, kept("plot:r0-32-0", false), none, Ok(())),
        ("a visitor, the holder's piece on r0-30-0", &p1, kept("plot:r0-30-0", false), none, Err(Why::NotYourPlot)),
        ("a visitor, their own piece on r0-30-0 (no working permit)", &p1, kept("plot:r0-30-0", true), none, Err(Why::NotYourPlot)),
        ("the Commons without the rank", &p1, kept("zone:commons", true), none, Err(Why::ShipRank)),
        ("the Commons with the rank", &p1, kept("zone:commons", false), rank, Ok(())),
        ("an admin, someone else's plot", &p1, kept("plot:r0-30-0", false), admin, Ok(())),
        ("an admin, the Commons", &p1, kept("zone:commons", false), admin, Ok(())),
        ("a guest, the default plot", &guest, kept("plot:r0-32-0", true), none, Err(Why::NotYourPlot)),
        ("a planet site", &p1, kept("site:moon-1", true), none, Err(Why::NotYourPlot)),
    ];
    let mut wrong = Vec::new();
    for (what, ship, k, ranks, want) in &rows {
        let got = take_down_gate(k, Some(ship), *ranks, &Default::default());
        if got != *want {
            wrong.push(format!("{what}: want {want:?}, got {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(
        shared::refusal_message(Action::Unbuild, "Wood Wall", Reason::NotAllowed, Some(Why::NotYourPlot)),
        "Wood Wall not taken down: this is someone else's plot, and you cannot take down what stands on it."
    );
}

/// A FRAME'S LIST REPLACES THAT FRAME AND LEAVES THE OTHERS. Plot r0-32-0 holds pieces 1 and 2 and the
/// Commons piece 3; then r0-32-0's new list arrives in two parts: nothing changes until the last part,
/// then piece 1 is gone, piece 2 stays the same entity (a listed piece already drawn is kept as it
/// is), piece 5 is new, and the Commons keeps piece 3, the same entity. Each frame's seq is its own
/// list's.
///
/// Seen red 2026-10-05 with a global replace (`replace_frame` taking down every piece the list
/// does not name, whatever its frame): the Commons' list took r0-32-0's pieces down, "left: [(3,
/// \"zone:commons\", true)], right: [(1, \"plot:r0-32-0\", true), (2, \"plot:r0-32-0\", true), (3,
/// \"zone:commons\", true)]".
#[test]
fn a_snapshot_replaces_one_frame_and_leaves_the_others() {
    let mut g = Game::at("r0-32-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    let old = T - 100.0;
    g.hear(&list("plot:r0-32-0", 4, vec![piece(1, "wood_foundation", [20.0, 0.0, 20.0], old, false), piece(2, "wood_wall", [24.0, 0.0, 20.0], old, false)]));
    g.hear(&list("zone:commons", 7, vec![piece(3, "wood_wall", [11.0, 0.0, 50.0], old, false)]));
    let s = |id: u64, f: &str| (id, f.to_string(), true);
    assert_eq!(g.pieces(), vec![s(1, "plot:r0-32-0"), s(2, "plot:r0-32-0"), s(3, "zone:commons")]);
    let (two, three) = (g.entity(2), g.entity(3));

    g.hear(&part("plot:r0-32-0", 6, 1, 2, vec![piece(2, "wood_wall", [24.0, 0.0, 20.0], old, false)]));
    assert_eq!(g.pieces(), vec![s(1, "plot:r0-32-0"), s(2, "plot:r0-32-0"), s(3, "zone:commons")], "nothing changes until the last part");
    g.hear(&part("plot:r0-32-0", 6, 2, 2, vec![piece(5, "wood_foundation", [30.0, 0.0, 30.0], old, false)]));
    let now = g.pieces();
    assert_eq!(now, vec![s(2, "plot:r0-32-0"), s(3, "zone:commons"), s(5, "plot:r0-32-0")], "left: {now:?}: the Commons lost its piece to r0-32-0's list");
    assert_eq!(g.entity(2), two, "a listed piece already drawn is kept as it is");
    assert_eq!(g.entity(3), three, "another frame's piece is left alone");
    let seqs: Vec<(String, u64)> = g.sb.frame_seqs().map(|(f, s)| (f.clone(), *s)).collect();
    assert_eq!(seqs, vec![("plot:r0-32-0".to_string(), 6), ("zone:commons".to_string(), 7)]);
}

/// A DUPLICATE IS IGNORED AND A GAP ASKS FOR THAT FRAME AGAIN. After r0-30-0's (empty) list at seq 3:
/// piece 10 built at seq 4 goes up once, though the message comes twice; piece 11 "built" at seq 3
/// (news the list already holds) does not go up; 10 taken down at seq 5 comes down; piece 12 built
/// at seq 8 (three ahead: two messages lost) goes up AND the next frame asks for r0-30-0's whole list,
/// once; and news about r0-44-0, whose list this game does not hold, waits for that list (which it
/// asks for, but for the first news of a frame, which is all there is to know of it: `news_about_a_frame_with_no_list_asks_for_its_list`).
///
/// Seen red 2026-10-05 with the seq compare removed from `SharedBuild::step`: "a game_built at a seq
/// the list already holds drew piece 11: [(10, \"plot:r0-30-0\", true), (11, \"plot:r0-30-0\", true)]".
#[test]
fn a_duplicate_is_ignored_and_a_gap_asks_for_that_frame_again() {
    let mut g = Game::at("r0-32-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    let old = T - 100.0;
    let p = |id: u64| piece(id, "wood_wall", [10.0 + id as f32, 0.0, 10.0], old, false);
    g.hear(&list("plot:r0-30-0", 3, Vec::new()));
    assert!(g.pieces().is_empty(), "an empty plot");
    g.hear(&built("plot:r0-30-0", 4, p(10), None));
    g.hear(&built("plot:r0-30-0", 4, p(10), None));
    assert_eq!(g.pieces().len(), 1, "piece 10 once: {:?}", g.pieces());
    g.hear(&built("plot:r0-30-0", 3, p(11), None));
    let now = g.pieces();
    assert_eq!(now.len(), 1, "a game_built at a seq the list already holds drew piece 11: {now:?}");
    g.hear(&unbuilt("plot:r0-30-0", 5, 10, None));
    g.hear(&unbuilt("plot:r0-30-0", 5, 10, None));
    assert!(g.pieces().is_empty(), "10 came down");
    g.frame(0.016);
    assert!(g.sent().is_empty(), "no gap yet, nothing asked");
    g.hear(&built("plot:r0-30-0", 8, p(12), None));
    assert_eq!(g.pieces(), vec![(12, "plot:r0-30-0".to_string(), true)], "after a gap the news is applied");
    g.frame(0.016);
    g.frame(0.016);
    assert_eq!(g.sent(), vec![serde_json::json!({ "type": "game_pieces_request", "frame": "plot:r0-30-0" })], "and r0-30-0's whole list asked for, once");
    g.hear(&built("plot:r0-44-0", 2, p(13), None));
    assert_eq!(g.pieces().len(), 1, "news about a frame with no list waits for its list");
    let seqs: Vec<(String, u64)> = g.sb.frame_seqs().map(|(f, s)| (f.clone(), *s)).collect();
    assert_eq!(seqs, vec![("plot:r0-30-0".to_string(), 8)]);
}

/// OUT OF VIEW TAKES ONLY THAT FRAME'S PIECES DOWN. Plot r0-32-0 holds pieces 1 and 2, the Commons
/// piece 3; r0-32-0 goes out of view: 1 and 2 come down, 3 stays, and r0-32-0 has no list any more, so a
/// piece built there meanwhile is not drawn; r0-32-0's next list (when it comes back into view) draws
/// all three of its pieces again.
///
/// Seen red 2026-10-05 with the frame filter removed from `forget_frame` (every shared piece taken
/// down): "the Commons' piece went with p1: left: []", left: `[]`, right: `[(3, "zone:commons",
/// true)]`.
#[test]
fn out_of_view_takes_only_that_frames_pieces_down() {
    let mut g = Game::at("r0-30-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    let old = T - 100.0;
    let p = |id: u64| piece(id, "wood_wall", [10.0 + id as f32, 0.0, 10.0], old, false);
    g.hear(&list("plot:r0-32-0", 4, vec![p(1), p(2)]));
    g.hear(&list("zone:commons", 2, vec![p(3)]));
    assert_eq!(g.pieces().len(), 3);
    g.hear(&FromRelay::View { gone: vec!["plot:r0-32-0".into()] });
    let now = g.pieces();
    assert_eq!(now, vec![(3, "zone:commons".to_string(), true)], "the Commons' piece went with r0-32-0: left: {now:?}");
    g.hear(&built("plot:r0-32-0", 5, p(4), None));
    assert_eq!(g.pieces().len(), 1, "r0-32-0 has no list: its news waits");
    g.hear(&list("plot:r0-32-0", 5, vec![p(1), p(2), p(4)]));
    let ids: Vec<u64> = g.pieces().iter().map(|r| r.0).collect();
    assert_eq!(ids, vec![1, 2, 3, 4], "back in view, r0-32-0 is drawn again");
}

/// A REFUSAL GIVES BACK EXACTLY WHAT WAS SPENT AND SAYS WHY (plan section 3.5). A Wood Wall paid
/// for with 4 planks from the pack and 2 from home storage goes to the relay. "Too much at once"
/// gives nothing back and sends the same request again half a second later; "one already stands
/// there" gives back the 4 to the pack (through the Take to backpack channel) and the 2 into placed
/// storage (onto the planks in the Barn), and says so in one line; the same refusal again gives
/// nothing more.
///
/// Seen red 2026-10-05 with the refund removed from `refund_build`: "the 4 planks from the pack go
/// back", left: `[]`, right: `[TransferOp { item_id: "wood_plank_0", qty: 4, add: true, wear: 0,
/// quality: 0, age_s: 0.0 }]`.
#[test]
fn a_refusal_refunds_exactly_what_was_spent_and_says_why() {
    let mut g = Game::at("r0-32-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    g.gui.build.placed_items = vec![PlacedItem { key: "wood_plank_0".into(), name: "Wood Plank".into(), qty: 3, container: "0/1".into(), ..Default::default() }];
    let spent = Spent { pack: vec![("wood_plank_0".into(), 4)], storage: vec![("wood_plank_0".into(), 2)] };
    let pose = g.paid("plot:r0-32-0", "wood_wall", 30.0, 20.0, spent);
    g.frame(0.3);
    let sent = g.sent();
    assert_eq!(sent.len(), 1, "{sent:?}");
    let (b, req) = (&sent[0], sent[0]["req_id"].as_u64().unwrap() as u32);
    assert_eq!((b["type"].as_str(), b["frame"].as_str(), b["blueprint_id"].as_str()), (Some("game_build"), Some("plot:r0-32-0"), Some("wood_wall")));
    assert_eq!(b["position"], serde_json::json!(pose.position.to_array()), "r0-32-0's corner is the ship's origin: the same numbers");
    assert!(b.get("permit").is_none(), "no permit on your own plot");

    g.hear(&refused(Some(req), Action::Build, Reason::RateLimited, None));
    g.frame(0.3);
    assert!(g.sent().is_empty() && g.ops().is_empty() && g.gui.shell.pending_notices.is_empty(), "too soon: nothing back, nothing said yet");
    g.frame(0.3);
    assert_eq!(g.sent(), sent, "the same request again, half a second later");

    g.hear(&refused(Some(req), Action::Build, Reason::Occupied, None));
    assert_eq!(g.ops(), vec![plank_op(4)], "the 4 planks from the pack go back");
    assert_eq!(g.gui.build.placed_items.len(), 1, "{:?}", g.gui.build.placed_items);
    assert_eq!((g.gui.build.placed_items[0].qty, g.gui.build.placed_items[0].container.as_str()), (5, "0/1"), "the 2 from storage go back onto the stored planks");
    assert_eq!(g.gui.shell.pending_notices, vec!["Wood Wall not built: one already stands there. 6 Wood Plank back.".to_string()]);
    assert_eq!(g.sb.counts(), (0, 0, 0), "nothing waits");
    g.hear(&refused(Some(req), Action::Build, Reason::Occupied, None));
    assert_eq!(g.ops().len(), 1, "a second refusal of the same request gives nothing more");
}

/// MY PIECE IS CONFIRMED BY ITS REQ_ID AND BY A LIST. Three Wood Walls paid for in r0-32-0's yard go to
/// the relay. The first is answered (`game_built` with its req_id, `mine`): it is settled at once,
/// nothing comes back, and the relay's piece goes up as a scaffold. The other two go unanswered: ten
/// seconds on, r0-32-0's list is asked for, once; the list holds the second as ours (its answer was
/// lost: kept, nothing back) and not the third (never kept: its 6 planks come back, and the player
/// is told).
///
/// Seen red 2026-10-05 with the confirmation by req_id removed from `receive`: "the answered build
/// is settled: left: 3, right: 2".
#[test]
fn my_piece_is_confirmed_by_its_req_id_and_by_a_snapshot() {
    let mut g = Game::at("r0-32-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    g.hear(&list("plot:r0-32-0", 0, Vec::new()));
    for x in [20.0, 24.0, 28.0] {
        g.paid("plot:r0-32-0", "wood_wall", x, 20.0, planks(6));
    }
    for _ in 0..3 {
        g.frame(0.3);
    }
    let reqs: Vec<u32> = g.sent().iter().map(|m| m["req_id"].as_u64().unwrap() as u32).collect();
    assert_eq!(reqs.len(), 3, "one build each 250 ms");
    g.hear(&built("plot:r0-32-0", 1, piece(21, "wood_wall", [20.0, 0.0, 20.0], T, true), Some(reqs[0])));
    assert_eq!(g.sb.counts().0, 2, "the answered build is settled: left: {}, right: 2", g.sb.counts().0);
    assert_eq!(g.pieces(), vec![(21, "plot:r0-32-0".to_string(), false)], "the relay's piece goes up, a scaffold");
    assert!(g.ops().is_empty() && g.gui.shell.pending_notices.is_empty());

    g.frame(11.0);
    g.frame(0.016);
    assert_eq!(g.sent(), vec![serde_json::json!({ "type": "game_pieces_request", "frame": "plot:r0-32-0" })], "ten seconds unanswered: r0-32-0's list, asked for once");
    g.hear(&list("plot:r0-32-0", 2, vec![piece(21, "wood_wall", [20.0, 0.0, 20.0], T, true), piece(22, "wood_wall", [24.0, 0.0, 20.0], T, true)]));
    assert_eq!(g.sb.counts(), (0, 0, 0), "both settled by the list");
    assert_eq!(g.ops(), vec![plank_op(6)], "only the third, never kept, gives its planks back");
    assert_eq!(g.gui.shell.pending_notices, vec!["Wood Wall not built: the server never said it kept it. 6 Wood Plank back.".to_string()]);
}

/// OUR TAKE-DOWN GIVES THE PIECE'S MATERIALS BACK ONCE, TO WHOEVER TOOK IT DOWN (decision 1 of the
/// increment 5 plan), the way F gives back a piece of the player's own (build_place.rs
/// `apply_take_down`): through the "Take to backpack" channel, so what the backpack has no room
/// for lands in home storage. The home on r0-32-0, whose list holds our finished Wood Foundation (7), our
/// Wood Wall still going up (8), and two finished pieces a household member built (9, 10). The
/// backpack holds 20 Wood Planks, 163 L in a 65 L pack, put in past its volume as the rig's "stock
/// all materials" puts a stack of every recipe input. F at the foundation and the dev verb at the
/// scaffold ask the relay and change nothing; when the relay says each came down with our req_id,
/// its whole price comes back once (8 planks, then the scaffold's 6, what was paid for it) and the
/// player is told, and with no room in the backpack all of it lands in home storage. A duplicate of
/// that answer, the frame's next list and someone else's take-down of piece 9 give nothing. Then,
/// with the backpack empty, our take-down of the household member's foundation (10) gives its 8
/// planks to us: 7 into the backpack (8 planks are 65.4 L) and 1 into home storage. Counted as the
/// probe counts them, the backpack (`pack_counts`) and home storage (`storage_counts`): the first
/// --build run read the backpack alone and saw "12 before, 12 once it came down".
///
/// Seen red 2026-10-05 with `give_back` taken out of `took_down` (nothing comes back):
/// "the foundation's 8 planks come back once, into home storage: the backpack has no room: left:
/// (20, 0), right: (20, 8)".
#[test]
fn our_take_down_gives_the_materials_back_once_and_what_the_pack_cannot_hold_lands_in_storage() {
    use humanity_core::ecs::systems::System;
    use humanity_systems::inventory::InventorySystem;
    let mut g = Game::at("r0-32-0");
    g.data.insert("inventory_transfer_returns", Mutex::new(Vec::<(String, u32)>::new()));
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    let old = T - 100.0;
    let theirs = |id: u64, bp: &str, x: f32| piece(id, bp, [x, 0.0, 40.0], old, false);
    g.hear(&list(
        "plot:r0-32-0",
        3,
        vec![piece(7, "wood_foundation", [20.0, 0.0, 20.0], old, true), piece(8, "wood_wall", [26.0, 0.0, 30.0], T - 1.0, true), theirs(9, "wood_wall", 32.0), theirs(10, "wood_foundation", 40.0)],
    ));
    let p1 = |id: u64, built: bool| (id, "plot:r0-32-0".to_string(), built);
    assert_eq!(g.pieces(), vec![p1(7, true), p1(8, false), p1(9, true), p1(10, true)]);
    let set_pack = |g: &mut Game, planks: u32| {
        let (_e, inv) = g.world.query_mut::<(hecs::Entity, &mut Inventory)>().into_iter().next().expect("the player's backpack");
        let have = inv.count_item("wood_plank_0");
        if have > planks {
            inv.remove_item("wood_plank_0", have - planks);
        } else {
            inv.add_item("wood_plank_0", planks - have, 20);
        }
    };
    // One frame of the engine: the InventorySystem applies the "Take to backpack" channel (and
    // counts what the backpack holds, as it does every frame), and what did not fit goes back to
    // storage, as lib.rs files it after the systems' tick.
    let mut inventory = InventorySystem::new();
    let tick = |g: &mut Game, inventory: &mut InventorySystem| {
        inventory.tick(&mut g.world, 0.016, &g.data);
        let returned = std::mem::take(&mut *g.data.get::<Mutex<Vec<(String, u32)>>>("inventory_transfer_returns").unwrap().lock().unwrap());
        for (key, qty) in returned {
            crate::gui::return_to_storage(&mut g.gui.build.placed_items, &key, qty, None, &key);
        }
    };
    // What the player holds of the planks, as the probe counts it: (the backpack, home storage).
    let held = |g: &Game| {
        let n = |m: BTreeMap<String, u32>| m.get("wood_plank_0").copied().unwrap_or(0);
        (n(pack_counts(&g.world)), n(storage_counts(&g.world, &g.gui.build.placed_items)))
    };
    set_pack(&mut g, 20);
    tick(&mut g, &mut inventory);
    assert_eq!(held(&g), (20, 0));

    // F at the foundation, as F finds what it looks at and asks.
    let reg = registry();
    let eye = Vec3::new(20.0, 1.7, 23.0);
    let (seven, name, materials) = build_place::take_down_plan(&g.world, &g.gui.build.placed_items, Some(&reg), eye, Vec3::new(0.0, -1.6, -3.0).normalize(), None, Default::default()).expect("F finds the foundation");
    assert_eq!((seven, name.as_str()), (g.entity(7), "Wood Foundation"));
    assert_eq!(materials, vec![("wood_plank_0".to_string(), 8)], "F gives back a finished foundation's whole price");
    assert_eq!(build_place::take_down_entity_on(&mut g.sb, &mut g.world, &g.data, &g.gui, seven, &name, &materials), None);
    // The dev verb at the scaffold (F reaches only finished pieces, the player's own or not).
    let eight = g.entity(8);
    let (wall, back) = build_place::kept_piece_back(&g.world, Some(&reg), eight);
    assert_eq!((wall.as_str(), back.clone()), ("Wood Wall", vec![("wood_plank_0".to_string(), 6)]), "a scaffold gives back what was paid for it");
    assert_eq!(build_place::take_down_entity_on(&mut g.sb, &mut g.world, &g.data, &g.gui, eight, &wall, &back), None);
    tick(&mut g, &mut inventory);
    assert_eq!(held(&g), (20, 0), "nothing back before the relay says so");
    g.frame(0.3);
    g.frame(0.3);
    let sent = g.sent();
    let req_of = |piece: u64| sent.iter().find(|m| m["piece_id"].as_u64() == Some(piece)).and_then(|m| m["req_id"].as_u64()).map(|r| r as u32);
    assert_eq!(sent.len(), 2, "one game_unbuild each: {sent:?}");

    // The relay: our foundation came down.
    g.hear(&unbuilt("plot:r0-32-0", 4, 7, req_of(7)));
    tick(&mut g, &mut inventory);
    assert_eq!(held(&g), (20, 8), "the foundation's 8 planks come back once, into home storage: the backpack has no room");
    // The same answer again, the frame's next list, and someone else taking down piece 9.
    g.hear(&unbuilt("plot:r0-32-0", 4, 7, req_of(7)));
    g.hear(&list("plot:r0-32-0", 4, vec![piece(8, "wood_wall", [26.0, 0.0, 30.0], T - 1.0, true), theirs(9, "wood_wall", 32.0), theirs(10, "wood_foundation", 40.0)]));
    g.hear(&unbuilt("plot:r0-32-0", 5, 9, None));
    tick(&mut g, &mut inventory);
    assert_eq!(held(&g), (20, 8), "a duplicate, a later list and someone else's take-down give nothing");
    // Our scaffold came down.
    g.hear(&unbuilt("plot:r0-32-0", 6, 8, req_of(8)));
    tick(&mut g, &mut inventory);
    assert_eq!(held(&g), (20, 14), "the scaffold's 6 planks, once");

    // An empty backpack: the household member's foundation, taken down by us, gives its 8 planks to
    // us, 7 into the backpack and the one it has no room for into home storage.
    set_pack(&mut g, 0);
    tick(&mut g, &mut inventory);
    let ten = g.entity(10);
    let (name, back) = build_place::kept_piece_back(&g.world, Some(&reg), ten);
    assert_eq!(build_place::take_down_entity_on(&mut g.sb, &mut g.world, &g.data, &g.gui, ten, &name, &back), None);
    g.frame(0.3);
    let sent = g.sent();
    assert_eq!(sent.len(), 1, "{sent:?}");
    g.hear(&unbuilt("plot:r0-32-0", 7, 10, sent[0]["req_id"].as_u64().map(|r| r as u32)));
    tick(&mut g, &mut inventory);
    assert_eq!(held(&g), (7, 15), "whoever takes a piece down gets its materials: 7 into the backpack, 1 into home storage");
    assert_eq!(
        g.gui.shell.pending_notices,
        vec![
            "Took down the Wood Foundation: 8 Wood Plank back".to_string(),
            "Took down the Wood Wall: 6 Wood Plank back".to_string(),
            "Took down the Wood Foundation: 8 Wood Plank back".to_string(),
        ]
    );
    assert!(g.pieces().is_empty(), "every piece came down: {:?}", g.pieces());
    assert_eq!(g.sb.counts(), (0, 0, 0), "nothing waits");
    // The probe reports both counts, so the rig can find what came back wherever it landed.
    let src = include_str!("shared_build.rs");
    for wired in ["\"pack\": pack_counts(world)", "\"storage\": storage_counts(world, &gui.build.placed_items)"] {
        assert!(src.contains(wired), "the probe's shared_build never writes {wired}");
    }
}

/// A STALE INDEX ENTRY NEVER DESPAWNS ANOTHER ENTITY. The index can point at an entity that is no
/// longer the piece (a departure takes pieces down without it). Here piece 7's entry points at the
/// player's own wall in the home: when the relay takes 7 down, piece 7 comes down (found by its
/// marker) and the player's wall stays.
///
/// Seen red 2026-10-05 with the SharedPiece id check removed from `despawn_piece` (the index
/// trusted as it stands): "the player's own wall was taken down by a stale index entry".
#[test]
fn a_stale_index_entry_never_despawns_another_entity() {
    let mut g = Game::at("r0-32-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    let old = T - 100.0;
    g.hear(&list("plot:r0-32-0", 1, vec![piece(7, "wood_wall", [20.0, 0.0, 20.0], old, true), piece(8, "wood_wall", [24.0, 0.0, 20.0], old, true)]));
    let seven = g.entity(7);
    let reg = registry();
    let bp = reg.get("wood_wall").unwrap();
    let pose = placement::placement_pose(bp, Vec3::new(10.0, 0.0, 10.0), 0, &hecs::World::new(), &reg, None);
    let wall = g.world.spawn((pose, Structure { blueprint_id: "wood_wall".into(), health: bp.health, max_health: bp.health, provides: bp.provides.clone(), uid: 1 }));
    g.sb.index.insert(7, wall);
    g.hear(&unbuilt("plot:r0-32-0", 2, 7, None));
    assert!(g.world.contains(wall), "the player's own wall was taken down by a stale index entry");
    assert!(!g.world.contains(seven), "piece 7 itself came down");
    assert_eq!(g.pieces(), vec![(8, "plot:r0-32-0".to_string(), true)]);
}

/// A WELCOME STARTS THE SHARED PIECES AFRESH AND READS THE RANKS. The first welcome gives the
/// ship-editing rank and the take-down-anything rank. A build goes to the relay and the connection
/// drops before its answer; the next welcome (the reconnect) has no `ranks` (both read false) and
/// takes down every piece of the last session and its lists: news about r0-32-0 waits for r0-32-0's list,
/// which draws r0-32-0's pieces again. That list does not hold the build sent before the welcome, so it
/// was never kept, and its planks come back.
///
/// Seen red 2026-10-05 with `welcome` doing nothing but starting the session (the code before
/// `on_welcome`): "the welcome's ranks: left: Ranks { can_edit_ship: false, take_down_any: false },
/// right: Ranks { can_edit_ship: true, take_down_any: true }".
#[test]
fn a_welcome_starts_the_shared_pieces_afresh_and_reads_the_ranks() {
    let mut g = Game::at("r0-32-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3, "ranks": { "can_edit_ship": true, "take_down_any": true } }));
    assert_eq!(g.sb.ranks, Ranks { can_edit_ship: true, take_down_any: true }, "the welcome's ranks");
    let old = T - 100.0;
    g.hear(&list("plot:r0-32-0", 4, vec![piece(1, "wood_wall", [20.0, 0.0, 20.0], old, true)]));
    g.hear(&list("zone:commons", 2, vec![piece(3, "wood_wall", [11.0, 0.0, 50.0], old, false)]));
    g.paid("plot:r0-32-0", "wood_foundation", 40.0, 40.0, planks(8));
    g.frame(0.3);
    assert_eq!(g.sent().len(), 1, "the build went out");

    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 4 }));
    assert!(g.pieces().is_empty(), "the last session's pieces are still drawn: {:?}", g.pieces());
    assert_eq!(g.sb.ranks, Ranks::default(), "no ranks in the welcome: none");
    assert!(g.sb.frame_seqs().next().is_none(), "no list is held");
    g.hear(&built("plot:r0-32-0", 5, piece(2, "wood_wall", [24.0, 0.0, 20.0], old, false), None));
    assert!(g.pieces().is_empty(), "news about r0-32-0 waits for r0-32-0's list");
    assert!(g.ops().is_empty(), "the build sent before is still waiting");
    g.hear(&list("plot:r0-32-0", 5, vec![piece(1, "wood_wall", [20.0, 0.0, 20.0], old, true), piece(2, "wood_wall", [24.0, 0.0, 20.0], old, false)]));
    let ids: Vec<u64> = g.pieces().iter().map(|r| r.0).collect();
    assert_eq!(ids, vec![1, 2]);
    assert_eq!(g.ops(), vec![plank_op(8)], "the build from before, not in the list, gives its planks back");
    assert_eq!(g.gui.shell.pending_notices, vec!["Wood Foundation not built: the server never said it kept it. 8 Wood Plank back.".to_string()]);
}

/// A piece seen young grows from when the relay took it; one older than its build time stands
/// finished (Wave 1B's note), and each carries the relay's id and whether it is ours; a frame's
/// corner is added to its pose. Seen red 2026-10-05 with the age test inverted in `spawn_piece` (a
/// young piece spawned finished): "2 s into a 4 s wall is a scaffold 2 s grown:
/// MissingComponent(MissingComponent(\"humanity_engine::systems::construction::Construction\"))".
#[test]
fn a_piece_grows_from_when_the_relay_took_it() {
    let reg = registry();
    let frames = BuildFrames::of_ship(&ship("r0-32-0"));
    let commons = frames.get("zone:commons").unwrap();
    let mut world = hecs::World::new();
    let young = spawn_piece(&mut world, Some(&reg), commons, &piece(5, "wood_wall", [11.0, 0.0, 50.0], T - 2.0, true), T);
    let old = spawn_piece(&mut world, Some(&reg), commons, &piece(6, "wood_wall", [15.0, 0.0, 50.0], T - 4.5, false), T);
    let c = world.get::<&Construction>(young).expect("2 s into a 4 s wall is a scaffold 2 s grown");
    assert!((c.progress - 2.0).abs() < 1e-3 && c.build_time == 4.0, "{} of {}", c.progress, c.build_time);
    drop(c);
    assert!(world.get::<&Structure>(old).is_ok(), "past its build time it stands finished");
    assert_eq!(*world.get::<&SharedPiece>(young).unwrap(), SharedPiece { piece_id: 5, frame: "zone:commons".into(), mine: true });
    assert_eq!(world.get::<&Transform>(young).unwrap().position, commons.origin + Vec3::new(11.0, 0.0, 50.0), "the Commons' corner {} added", commons.origin);
    assert_eq!(world.get::<&Transform>(old).unwrap().rotation, Quat::IDENTITY);
}

// ── The review of increment 5 (2026-10-05): findings 1, 2 and 5 ───────────

/// A LOST MESSAGE IS PUT RIGHT BY THE NEXT CHECK, WITHOUT A REJOIN (review of increment 5,
/// finding 1, case A, and the same loss of a whole list or of a frame leaving the view). The
/// relay skips what a socket that fell behind missed and keeps the connection open (relay.rs
/// post.rs), so a game can lose any message without a word. The home on r0-30-0: r0-32-0's
/// list holds a neighbour's walls 7 and 8 (seq 4), the Commons' a wall 3 (seq 2), r0-30-0's nothing.
/// Then three messages are lost: r0-32-0's take-down of wall 7 (seq 5), First Street's whole list, and
/// the word that the Commons left the view. Nothing else changes on r0-32-0, so no gap in its seq ever
/// shows, and five seconds pass with nothing asked: before the fix wall 7 stood, solid, until the
/// next change on r0-32-0, a 300 m walk away and back, or a rejoin. The relay's next check
/// (`game_pieces_check`, every `shared::CHECK_INTERVAL_S`) names r0-32-0 at 5, r0-30-0 at 0 and First
/// Street at 0, and not the Commons: the Commons' wall comes down at once, r0-32-0's list is asked for
/// the next frame and First Street's a second later (one list a second, the relay's limit), and
/// r0-32-0's list takes wall 7 down. Healed within one check and a second for each frame behind. A
/// check that agrees with what the game holds asks for nothing.
///
/// Seen red 2026-10-05 on inc5-integration (d6c327c62), the check not understood: "the check
/// asked for nothing: left: []", left: `[]`, right: `[Object {"frame": String("plot:p1"), "type":
/// String("game_pieces_request")}]`. And with the forgetting of frames the check does not name
/// taken out of `check`: "the Commons, out of view, came down: [(3, \"zone:commons\", true), (7,
/// \"plot:r0-32-0\", true), (8, \"plot:r0-32-0\", true)]".
///
/// First Street (`zone:street-1`) went with the seed ship on 2026-12-18: the street here is r0-30-0's
/// own, `street` below.
#[test]
fn a_lost_message_is_put_right_by_the_next_check() {
    let mut g = Game::at("r0-30-0");
    let street = format!("zone:{}", ship("r0-30-0").plots.iter().find(|p| p.id == "r0-30-0").expect("r0-30-0").door.zone);
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    let old = T - 100.0;
    let wall = |id: u64, x: f32| piece(id, "wood_wall", [x, 0.0, 10.0], old, false);
    g.hear(&list("plot:r0-32-0", 4, vec![wall(7, 20.0), wall(8, 24.0)]));
    g.hear(&list("plot:r0-30-0", 0, Vec::new()));
    g.hear(&list("zone:commons", 2, vec![wall(3, 11.0)]));
    // The three messages are lost, and five seconds pass: nothing tells the game, nor does a check that names no frames.
    g.hear_json(serde_json::json!({ "type": "game_pieces_check", "ranks": {} }));
    for _ in 0..5 {
        g.frame(1.0);
    }
    assert!(g.sent().is_empty(), "nothing shows a loss until the check");
    let frames = serde_json::json!({ "plot:r0-32-0": 5, "plot:r0-30-0": 0, street.clone(): 0 });
    g.hear_json(check(frames.clone(), serde_json::json!({})));
    g.frame(0.016);
    let sent = g.sent();
    assert_eq!(sent, vec![asks_for("plot:r0-32-0")], "the check asked for nothing: left: {sent:?}");
    let now = g.pieces();
    assert_eq!(now, vec![(7, "plot:r0-32-0".to_string(), true), (8, "plot:r0-32-0".to_string(), true)], "the Commons, out of view, came down: {now:?}");
    g.frame(0.5);
    assert!(g.sent().is_empty(), "one list a second");
    g.frame(0.6);
    assert_eq!(g.sent(), vec![asks_for(&street)], "the street's list, a second later");
    g.hear(&list("plot:r0-32-0", 5, vec![wall(8, 24.0)]));
    g.hear(&list(&street, 0, Vec::new()));
    assert_eq!(g.pieces(), vec![(8, "plot:r0-32-0".to_string(), true)], "wall 7 came down with r0-32-0's list");
    // A check that agrees asks for nothing.
    assert!(g.hear_json(check(frames, serde_json::json!({}))), "the check is the game's to read");
    for _ in 0..3 {
        g.frame(1.1);
    }
    assert!(g.sent().is_empty(), "a check that agrees asks for nothing");
    let seqs: Vec<(String, u64)> = g.sb.frame_seqs().map(|(f, s)| (f.clone(), *s)).collect();
    assert_eq!(seqs, vec![("plot:r0-30-0".to_string(), 0), ("plot:r0-32-0".to_string(), 5), (street, 0)]);
}

/// F ON A PIECE THE SERVER NO LONGER KEEPS TAKES IT DOWN HERE AND ASKS FOR ITS FRAME (review of
/// increment 5, finding 1, case A at the crosshair). The home on r0-32-0, whose list holds wall 7 (seq
/// 4). A household member took it down and that news was lost, so the wall still stands here,
/// solid. F at it asks the relay, which answers `no_such_piece`: the wall comes down at once
/// (before the fix it stayed, though the game had just said it was gone), the player is told it
/// was already gone, nothing comes back (whoever took it down got its materials), and r0-32-0's whole
/// list is asked for the next frame, since this game missed at least that change.
///
/// Seen red 2026-10-05 on inc5-integration (d6c327c62): "the wall the server no longer keeps
/// still stands", left: `[(7, "plot:p1", true)]`, right: `[]`. And with the list not asked for in
/// `refused`: "p1's list, which missed at least that change", left: `[]`, right: `[Object
/// {"frame": String("plot:p1"), "type": String("game_pieces_request")}]`.
#[test]
fn f_on_a_piece_already_gone_takes_it_down_and_asks_for_its_frame() {
    let mut g = Game::at("r0-32-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    g.hear(&list("plot:r0-32-0", 4, vec![piece(7, "wood_wall", [20.0, 0.0, 20.0], T - 100.0, false)]));
    let reg = registry();
    let seven = g.entity(7);
    let (name, back) = build_place::kept_piece_back(&g.world, Some(&reg), seven);
    assert_eq!(build_place::take_down_entity_on(&mut g.sb, &mut g.world, &g.data, &g.gui, seven, &name, &back), None, "F asks the relay");
    g.frame(0.3);
    let sent = g.sent();
    assert_eq!(sent.len(), 1, "{sent:?}");
    let req = sent[0]["req_id"].as_u64().map(|r| r as u32);
    g.hear(&refused(req, Action::Unbuild, Reason::NoSuchPiece, None));
    let now = g.pieces();
    assert!(now.is_empty(), "the wall the server no longer keeps still stands: left: {now:?}, right: []");
    assert_eq!(g.gui.shell.pending_notices, vec!["Wood Wall not taken down: it is already gone.".to_string()]);
    assert!(g.ops().is_empty(), "nothing comes back: someone else took it down");
    g.frame(0.016);
    assert_eq!(g.sent(), vec![asks_for("plot:r0-32-0")], "r0-32-0's list, which missed at least that change");
    assert_eq!(g.sb.counts(), (0, 0, 0), "nothing waits");
}

/// A LIST WHOSE LAST PART WAS LOST IS ASKED FOR AGAIN AFTER A FEW SECONDS (review of increment 5,
/// finding 1, case B). The home on r0-32-0. r0-32-0's list comes in two parts at the welcome, and the second
/// is lost. Every part of a list leaves the relay together, so past `shared::PARTS_WAIT_S` (3 s)
/// the rest is not coming: r0-32-0's whole list is asked for again, once, and when it comes both pieces
/// stand. Before the fix the half-received list waited for good, and with no list for r0-32-0 every
/// later piece built there, the player's own included, was never drawn.
///
/// Seen red 2026-10-05 on inc5-integration (d6c327c62): "3.5 s after its first part, p1's list
/// was never asked for again: left: []", left: `[]`, right: `[Object {"frame": String("plot:p1"),
/// "type": String("game_pieces_request")}]`.
#[test]
fn a_list_whose_last_part_was_lost_is_asked_for_again() {
    let mut g = Game::at("r0-32-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    let ours = |id: u64, x: f32| piece(id, "wood_foundation", [x, 0.0, 20.0], T - 100.0, true);
    g.hear(&part("plot:r0-32-0", 6, 1, 2, vec![ours(1, 10.0)]));
    g.frame(2.0);
    assert!(g.sent().is_empty() && g.pieces().is_empty(), "2 s: nothing yet");
    g.frame(1.5);
    let sent = g.sent();
    assert_eq!(sent, vec![asks_for("plot:r0-32-0")], "3.5 s after its first part, r0-32-0's list was never asked for again: left: {sent:?}");
    g.frame(1.1);
    assert!(g.sent().is_empty(), "asked once");
    g.hear(&part("plot:r0-32-0", 6, 1, 2, vec![ours(1, 10.0)]));
    g.hear(&part("plot:r0-32-0", 6, 2, 2, vec![ours(2, 20.0)]));
    let ids: Vec<u64> = g.pieces().iter().map(|r| r.0).collect();
    assert_eq!(ids, vec![1, 2], "the whole list, at last");
}

/// NEWS ABOUT A FRAME WITH NO LIST ASKS FOR THE LIST (review of increment 5, finding 1, case B).
/// The home on r0-32-0, and r0-32-0's whole list was lost at the welcome. The player builds a wall on r0-32-0: the
/// relay keeps it and answers with its req_id, which settles the build (nothing comes back), but
/// with no list for r0-32-0 the game has nothing to add it to. Before the fix the news was ignored, as
/// was every later piece built there: materials spent, nothing seen all session. Now the next
/// frame asks for r0-32-0's list, and the list draws the wall, ours. Someone else's piece on First
/// Street, whose list was lost too, asks for First Street's list a second later.
///
/// THE FIRST PIECE ANYBODY BUILDS SOMEWHERE NEEDS NO LIST (2026-12-24): the relay says nothing of a frame nobody has built
/// in, so its first news, at 1, is drawn at once and asks for nothing, and the next follows on from it.
///
/// Seen red 2026-10-05 on inc5-integration (d6c327c62): "news about p1, which has no list, never
/// asked for it: left: []", left: `[]`, right: `[Object {"frame": String("plot:p1"), "type":
/// String("game_pieces_request")}]`.
#[test]
fn news_about_a_frame_with_no_list_asks_for_its_list() {
    let mut g = Game::at("r0-32-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    g.hear(&list("zone:commons", 0, Vec::new()));
    g.paid("plot:r0-32-0", "wood_wall", 30.0, 20.0, planks(6));
    g.frame(0.3);
    let sent = g.sent();
    assert_eq!(sent.len(), 1, "{sent:?}");
    let req = sent[0]["req_id"].as_u64().map(|r| r as u32);
    g.hear(&built("plot:r0-32-0", 5, piece(21, "wood_wall", [30.0, 0.0, 20.0], T, true), req));
    assert_eq!(g.sb.counts(), (0, 0, 0), "the answer settles the build");
    assert!(g.ops().is_empty(), "kept: nothing comes back");
    g.frame(0.016);
    let sent = g.sent();
    assert_eq!(sent, vec![asks_for("plot:r0-32-0")], "news about r0-32-0, which has no list, never asked for it: left: {sent:?}");
    g.hear(&list("plot:r0-32-0", 5, vec![piece(21, "wood_wall", [30.0, 0.0, 20.0], T, true)]));
    assert_eq!(g.pieces(), vec![(21, "plot:r0-32-0".to_string(), false)], "our wall, drawn at last: a scaffold, growing");
    g.hear(&built("zone:street-1", 3, piece(30, "wood_wall", [10.0, 0.0, 10.0], T, false), None));
    g.frame(1.1);
    assert_eq!(g.sent(), vec![asks_for("zone:street-1")], "someone else's news on First Street, whose list was lost too");

    for (seq, id) in [(1, 40), (2, 41)] {
        g.hear(&built("plot:r0-30-0", seq, piece(id, "wood_wall", [10.0 + id as f32 / 4.0, 0.0, 10.0], T, false), None));
        assert!(g.pieces().iter().any(|p| p.0 == id), "piece {id}, r0-30-0's change {seq}, is drawn");
    }
    g.frame(1.1);
    assert!(g.sent().is_empty(), "and no list is asked for");
}

/// A TAKE-DOWN THE RELAY DID GIVES BACK ONCE, ACROSS A RESPAWN AND A LOST ANSWER (review of
/// increment 5, finding 2). The home on r0-32-0, whose list holds three walls of ours, 7, 8 and 9. F at
/// each sends a take-down; then the player presses Respawn, which steps out of the shared world
/// and joins again, inside the round trip. On the same connection the relay's answer for 7 still
/// arrives, after the step out: its 6 planks come back, once (before the fix the step out dropped
/// every take-down not answered, and the planks were gone for good though the relay had taken the
/// wall down). The answers for 8 and 9 are lost. The next welcome's list of r0-32-0 holds 9, and neither
/// 7 nor 8: 8 was taken down, and its 6 planks come back, once; 9 still stands, so nothing comes
/// back for it and the player is told. A late copy of 8's answer and another list give nothing
/// more.
///
/// Seen red 2026-10-05 on inc5-integration (d6c327c62): "the relay took 7 down and its answer came
/// after the step out: its planks are gone", left: `[]`, right: `[TransferOp { item_id:
/// "wood_plank_0", qty: 6, add: true, wear: 0, quality: 0, age_s: 0.0 }]`.
#[test]
fn a_take_down_the_relay_did_gives_back_once_across_a_respawn_and_a_lost_answer() {
    let mut g = Game::at("r0-32-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    let wall = |id: u64, x: f32| piece(id, "wood_wall", [x, 0.0, 20.0], T - 100.0, true);
    g.hear(&list("plot:r0-32-0", 3, vec![wall(7, 20.0), wall(8, 24.0), wall(9, 28.0)]));
    let reg = registry();
    for id in [7, 8, 9] {
        let e = g.entity(id);
        let (name, back) = build_place::kept_piece_back(&g.world, Some(&reg), e);
        assert_eq!(build_place::take_down_entity_on(&mut g.sb, &mut g.world, &g.data, &g.gui, e, &name, &back), None);
    }
    for _ in 0..3 {
        g.frame(0.3);
    }
    let sent = g.sent();
    assert_eq!(sent.len(), 3, "{sent:?}");
    let req_of = |piece: u64| sent.iter().find(|m| m["piece_id"].as_u64() == Some(piece)).and_then(|m| m["req_id"].as_u64()).map(|r| r as u32);
    // Respawn: out of the shared world, and straight back in.
    g.out(0.016);
    assert!(g.pieces().is_empty(), "out of the shared world, its pieces come down");
    // 7's answer, on the same connection, after the step out.
    g.hear(&unbuilt("plot:r0-32-0", 4, 7, req_of(7)));
    let ops = g.ops();
    assert_eq!(ops, vec![plank_op(6)], "the relay took 7 down and its answer came after the step out: its planks are gone: left: {ops:?}");
    g.rejoining(0.016);
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 4 }));
    g.hear(&list("plot:r0-32-0", 5, vec![wall(9, 28.0)]));
    assert_eq!(g.ops(), vec![plank_op(6), plank_op(6)], "8 was taken down, its answer lost: its planks, once");
    assert_eq!(
        g.gui.shell.pending_notices,
        vec![
            "Took down the Wood Wall: 6 Wood Plank back".to_string(),
            "Took down the Wood Wall: 6 Wood Plank back".to_string(),
            "Wood Wall not taken down: the server never said it came down.".to_string(),
        ]
    );
    assert_eq!(g.sb.counts(), (0, 0, 0), "every take-down settled");
    // A late copy of 8's answer, and r0-32-0's list again: nothing more.
    g.hear(&unbuilt("plot:r0-32-0", 5, 8, req_of(8)));
    g.hear(&list("plot:r0-32-0", 5, vec![wall(9, 28.0)]));
    assert_eq!(g.ops().len(), 2, "nothing more");
    assert_eq!(g.pieces(), vec![(9, "plot:r0-32-0".to_string(), true)]);
}

/// NOTHING IS GIVEN BACK INTO A COPY OF A HOME (engine/home_look.rs), whose things are gone when you leave it: neither what a
/// take-down answered meanwhile brings, nor what a paid-for build that never went had taken. Both wait until your own home
/// stands again, and come back once.
#[test]
fn nothing_is_given_back_while_a_copy_of_a_home_is_looked_round() {
    let mut g = Game::at("r0-32-0");
    let welcome = |id: u32| serde_json::json!({ "type": "game_welcome", "player_id": id });
    g.welcome(welcome(3));
    g.hear(&list("plot:r0-32-0", 3, vec![piece(7, "wood_wall", [20.0, 0.0, 20.0], T - 100.0, true)]));
    let e = g.entity(7);
    let (name, back) = build_place::kept_piece_back(&g.world, Some(&registry()), e);
    assert_eq!(build_place::take_down_entity_on(&mut g.sb, &mut g.world, &g.data, &g.gui, e, &name, &back), None);
    g.frame(0.3);
    let req = g.sent().iter().find(|m| m["piece_id"].as_u64() == Some(7)).and_then(|m| m["req_id"].as_u64()).expect("the take-down went") as u32;
    let at = in_plot("r0-32-0", 26.0, 30.0);
    g.paid("plot:r0-32-0", "wood_wall", at.x, at.z, planks(5));

    g.gui.homes.look.now = crate::engine::home_look::tests::looking().homes.look.now.take();
    let quiet = |g: &Game, when: &str| {
        let ops = g.ops();
        assert!(ops.is_empty() && g.gui.shell.pending_notices.is_empty(), "{when}: {ops:?} {:?}", g.gui.shell.pending_notices);
    };
    g.out(0.016);
    assert!(g.hear(&unbuilt("plot:r0-32-0", 4, 7, Some(req))));
    g.out(0.016);
    quiet(&g, "in the copy");
    let look = g.gui.homes.look.now.take().expect("the copy");
    g.gui.homes.look.returning = Some(look.back);
    g.out(0.016);
    quiet(&g, "your own home does not stand yet");

    g.gui.homes.look.returning = None;
    g.out(0.016);
    assert_eq!(g.ops(), vec![plank_op(5)], "what the build that never went had taken");
    g.rejoining(0.016);
    g.welcome(welcome(4));
    g.hear(&list("plot:r0-32-0", 5, vec![]));
    assert_eq!(g.ops(), vec![plank_op(5), plank_op(6)], "the relay took 7 down: its planks, once");
    assert_eq!(g.sb.counts(), (0, 0, 0));
}

/// A TAKE-DOWN WHOSE ANSWER IS LOST IN A SESSION IS SETTLED BY THE LIST ASKED FOR LATER (review of
/// increment 5, finding 2). The home on r0-32-0, walls 7 and 8 of ours. F at both; the relay takes 7
/// down and refuses 8, and both answers are lost to a socket that fell behind (no rejoin, no
/// Respawn). Ten seconds on, r0-32-0's list is asked for, once; it comes without 7 and with 8: 7's 6
/// planks come back, once (before the fix the take-down was dropped after 10 s with its planks),
/// and the player is told 8 still stands.
///
/// Seen red 2026-10-05 with take-downs left out of `timeouts` (never asked about): "ten seconds
/// with no answer, and p1's list was never asked for: left: []".
#[test]
fn a_take_down_whose_answer_is_lost_is_settled_by_the_list_asked_for_later() {
    let mut g = Game::at("r0-32-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    let wall = |id: u64, x: f32| piece(id, "wood_wall", [x, 0.0, 20.0], T - 100.0, true);
    g.hear(&list("plot:r0-32-0", 3, vec![wall(7, 20.0), wall(8, 24.0)]));
    let reg = registry();
    for id in [7, 8] {
        let e = g.entity(id);
        let (name, back) = build_place::kept_piece_back(&g.world, Some(&reg), e);
        assert_eq!(build_place::take_down_entity_on(&mut g.sb, &mut g.world, &g.data, &g.gui, e, &name, &back), None);
    }
    g.frame(0.3);
    g.frame(0.3);
    assert_eq!(g.sent().len(), 2, "both take-downs went");
    // Both answers are lost.
    g.frame(11.0);
    let sent = g.sent();
    assert_eq!(sent, vec![asks_for("plot:r0-32-0")], "ten seconds with no answer, and r0-32-0's list was never asked for: left: {sent:?}");
    assert!(g.ops().is_empty(), "nothing back before the list");
    g.hear(&list("plot:r0-32-0", 4, vec![wall(8, 24.0)]));
    assert_eq!(g.ops(), vec![plank_op(6)], "7's planks, once");
    assert_eq!(
        g.gui.shell.pending_notices,
        vec!["Took down the Wood Wall: 6 Wood Plank back".to_string(), "Wood Wall not taken down: the server never said it came down.".to_string()]
    );
    assert_eq!(g.sb.counts(), (0, 0, 0), "both settled");
    assert_eq!(g.pieces(), vec![(8, "plot:r0-32-0".to_string(), true)]);
}

/// A BUILD THE RELAY KEPT IS NEVER GIVEN BACK, HOWEVER LONG THE RECONNECT (review of increment 5,
/// finding 2). The home on r0-32-0, its list empty. Three Wood Walls paid for go to the relay, and the
/// connection drops before any answer. For 25 s the game is out of the shared world: before the
/// fix every build sent and not answered came back after 20 s out, though the relay may have kept
/// it (planks back AND the piece, the next welcome's list showing it as ours). Now nothing comes
/// back while out. The reconnect's list of r0-32-0 holds the first wall as ours (kept: it stays paid
/// for, once), not the second (never kept: its 6 planks come back, once), and where the third
/// would stand a Wood Wall with Window of ours: the same box, another piece, so the relay refused
/// the third as occupied, and its planks come back (a build is matched by its blueprint as well
/// as its box). Another list gives nothing more.
///
/// Seen red 2026-10-05 on inc5-integration (d6c327c62): "25 s out of the shared world gave back
/// builds the relay may have kept: left: [TransferOp { item_id: \"wood_plank_0\", qty: 6, add:
/// true, wear: 0, quality: 0, age_s: 0.0 }, (the same twice more)], right: []". And with the
/// blueprint left out of `settle_by_list`'s match (the box alone): "the second and the third come
/// back, once each; the first was kept", left: one `TransferOp` of 6 planks, right: two.
#[test]
fn a_build_the_relay_kept_is_never_given_back_however_long_the_reconnect() {
    let mut g = Game::at("r0-32-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    g.hear(&list("plot:r0-32-0", 0, Vec::new()));
    for x in [20.0, 24.0, 28.0] {
        g.paid("plot:r0-32-0", "wood_wall", x, 20.0, planks(6));
    }
    for _ in 0..3 {
        g.frame(0.3);
    }
    assert_eq!(g.sent().len(), 3, "three builds sent");
    // The connection drops before any answer, for 25 s.
    for _ in 0..25 {
        g.out(1.0);
    }
    let ops = g.ops();
    assert!(ops.is_empty(), "25 s out of the shared world gave back builds the relay may have kept: left: {ops:?}, right: []");
    assert_eq!(g.sb.counts().0, 3, "all three wait for the next session's lists");
    g.rejoining(0.5);
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 4 }));
    let kept = piece(21, "wood_wall", [20.0, 0.0, 20.0], T - 30.0, true);
    let window = piece(22, "wood_wall_window", [28.0, 0.0, 20.0], T - 300.0, true);
    g.hear(&list("plot:r0-32-0", 2, vec![kept.clone(), window.clone()]));
    assert_eq!(g.ops(), vec![plank_op(6), plank_op(6)], "the second and the third come back, once each; the first was kept");
    let never = "Wood Wall not built: the server never said it kept it. 6 Wood Plank back.".to_string();
    assert_eq!(g.gui.shell.pending_notices, vec![never.clone(), never]);
    assert_eq!(g.sb.counts(), (0, 0, 0), "every build settled");
    g.hear(&list("plot:r0-32-0", 2, vec![kept, window]));
    assert_eq!(g.ops().len(), 2, "another list gives nothing more");
}

/// A RANK GIVEN MID-SESSION REACHES THE GAME'S GATE, AND ONE TAKEN AWAY LEAVES IT (review of
/// increment 5, finding 5). The game learned its ranks only from the welcome, while the relay
/// judges every request by the ranks as they stand, so someone given `can_edit_ship` mid-session
/// was refused at their own crosshair until they rejoined. The home on r0-32-0, welcomed with no rank:
/// a Wood Wall in the Commons is refused with the rank's words. The relay's next check carries the
/// rank: the same wall goes to the server (`zone:commons`), and F on a piece there is let through.
/// A later check without it refuses both again.
///
/// Seen red 2026-10-05 on inc5-integration (d6c327c62): "the check's rank never reached the gate",
/// left: `Refused("the ship's shared spaces are built by people this server has given that
/// rank")`, right: `Shared("zone:commons")`.
#[test]
fn a_rank_given_mid_session_reaches_the_gate() {
    let mut g = Game::at("r0-32-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3, "ranks": { "can_edit_ship": false, "take_down_any": false } }));
    let reg = registry();
    let bp = reg.get("wood_wall").unwrap();
    let pose = placement::placement_pose(bp, in_commons(16.0, 30.0), 0, &hecs::World::new(), &reg, None);
    let gate_now = |g: &Game| gate_here(&g.gui, Some(&reg), g.sb.ranks, Some(bp), &pose, None);
    let rank_words = Gate::Refused(shared::why_words(Action::Build, Reason::NotAllowed, Some(Why::ShipRank)));
    assert_eq!(gate_now(&g), rank_words, "no rank: refused");
    let in_commons = SharedPiece { piece_id: 3, frame: "zone:commons".into(), mine: false };
    g.hear_json(check(serde_json::json!({}), serde_json::json!({ "can_edit_ship": true, "take_down_any": false })));
    let now = gate_now(&g);
    assert_eq!(now, Gate::Shared("zone:commons".into()), "the check's rank never reached the gate: left: {now:?}");
    assert_eq!(take_down_gate(&in_commons, g.gui.build.ship_structure.as_ref(), g.sb.ranks, &g.gui.homes.household), Ok(()), "and F there too");
    g.hear_json(check(serde_json::json!({}), serde_json::json!({ "can_edit_ship": false, "take_down_any": false })));
    assert_eq!(gate_now(&g), rank_words, "taken away: refused again");
    assert_eq!(take_down_gate(&in_commons, g.gui.build.ship_structure.as_ref(), g.sb.ranks, &g.gui.homes.household), Err(Why::ShipRank));
}

/// A LIST STILL ARRIVING AT THE CHECK'S SEQ IS LEFT TO ITS PARTS. A list the player asked for goes
/// out under the relay's read lock, as the check does (relay shared_build.rs `send_checks`), so its
/// parts can straddle a check. r0-32-0's list is at seq 6 in two parts; the first is here when a check
/// names r0-32-0 at 6: nothing is asked (the second part is on its way, and `shared::PARTS_WAIT_S` looks
/// after it if it was lost), and when it comes the list is whole. Asking again would bring a
/// second list for nothing.
///
/// Seen red 2026-10-05 with the `arriving` test taken out of `check`: "a check asked again for a
/// list still arriving in parts: left: [Object {\"frame\": String(\"plot:r0-32-0\"), \"type\":
/// String(\"game_pieces_request\")}]".
#[test]
fn a_list_still_arriving_at_the_checks_seq_is_left_to_its_parts() {
    let mut g = Game::at("r0-32-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    let ours = |id: u64, x: f32| piece(id, "wood_foundation", [x, 0.0, 20.0], T - 100.0, true);
    g.hear(&part("plot:r0-32-0", 6, 1, 2, vec![ours(1, 10.0)]));
    g.hear_json(check(serde_json::json!({ "plot:r0-32-0": 6 }), serde_json::json!({})));
    g.frame(0.016);
    let sent = g.sent();
    assert!(sent.is_empty(), "a check asked again for a list still arriving in parts: left: {sent:?}");
    g.hear(&part("plot:r0-32-0", 6, 2, 2, vec![ours(2, 20.0)]));
    let ids: Vec<u64> = g.pieces().iter().map(|r| r.0).collect();
    assert_eq!(ids, vec![1, 2], "the list, whole");
    g.frame(4.0);
    assert!(g.sent().is_empty(), "and nothing asked later");
}

/// SOMEONE ELSE'S TAKE-DOWN FIRST SETTLES OURS, AND NOTHING IS PAID TWICE (review of increment 5,
/// finding 2). The home on r0-32-0; F at wall 7 sends our take-down. Before the relay reaches it, a
/// household member's take-down of the same wall arrives (no req_id of ours): the wall comes down,
/// ours is settled on the spot with nothing back (they got its materials), and the player is told
/// once. Our own answer (`no_such_piece`) is then lost: no list is asked for on its account, and
/// r0-32-0's next list, without the wall, gives nothing either. Without this, that list would have read
/// as our take-down done, and the wall's planks would have been paid twice.
///
/// Seen red 2026-10-05 with `beaten_to_it` not called (ours left waiting): "the wall's planks were
/// paid twice, to whoever took it down and to us", left: `[TransferOp { item_id: "wood_plank_0",
/// qty: 6, add: true, wear: 0, quality: 0, age_s: 0.0 }]`, right: `[]`.
#[test]
fn someone_elses_take_down_first_settles_ours_and_nothing_is_paid_twice() {
    let mut g = Game::at("r0-32-0");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    g.hear(&list("plot:r0-32-0", 3, vec![piece(7, "wood_wall", [20.0, 0.0, 20.0], T - 100.0, false)]));
    let reg = registry();
    let seven = g.entity(7);
    let (name, back) = build_place::kept_piece_back(&g.world, Some(&reg), seven);
    assert_eq!(build_place::take_down_entity_on(&mut g.sb, &mut g.world, &g.data, &g.gui, seven, &name, &back), None);
    g.frame(0.3);
    assert_eq!(g.sent().len(), 1, "our take-down went");
    g.hear(&unbuilt("plot:r0-32-0", 4, 7, None));
    assert!(g.pieces().is_empty(), "the wall came down");
    // Our answer is lost. Eleven seconds on, r0-32-0's next list.
    g.frame(11.0);
    g.frame(0.016);
    g.hear(&list("plot:r0-32-0", 4, Vec::new()));
    let ops = g.ops();
    assert!(ops.is_empty(), "the wall's planks were paid twice, to whoever took it down and to us: left: {ops:?}, right: []");
    assert_eq!(g.gui.shell.pending_notices, vec!["Wood Wall not taken down: it is already gone.".to_string()], "told once");
    assert_eq!(g.sb.counts(), (0, 0, 0), "settled");
    assert!(g.sent().is_empty(), "no list asked for on its account");
}

/// A REQUEST WAITS FOR THE SERVER IT WENT TO (review of increment 5, finding 2). A build sent to one
/// server, and the player switches to another before its answer comes: that server's lists say
/// nothing of it (its r0-32-0 is another place, its pieces other pieces), so there it is neither given
/// back nor taken as kept, nor asked about. Back on the first server, that server's list settles
/// it, once.
///
/// Seen red 2026-10-05 with the server left out of `settle_by_list`'s match: "another server's
/// list settled a build sent to the first", left: `[TransferOp { item_id: "wood_plank_0", qty: 6,
/// add: true, wear: 0, quality: 0, age_s: 0.0 }]`, right: `[]`.
#[test]
fn a_request_waits_for_the_server_it_went_to() {
    let mut g = Game::at("r0-32-0");
    let (one, two) = ("ws://one.example:3210".to_string(), "ws://two.example:3210".to_string());
    let switch = |g: &mut Game, server: &str| {
        g.out(0.016);
        g.rejoining(0.016);
        g.sb.server = server.to_string();
        g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    };
    switch(&mut g, &one);
    g.hear(&list("plot:r0-32-0", 0, Vec::new()));
    g.paid("plot:r0-32-0", "wood_wall", 20.0, 20.0, planks(6));
    g.frame(0.3);
    assert_eq!(g.sent().len(), 1, "the build went to the first server");
    switch(&mut g, &two);
    g.hear(&list("plot:r0-32-0", 0, Vec::new()));
    for _ in 0..3 {
        g.frame(11.0);
    }
    let ops = g.ops();
    assert!(ops.is_empty(), "another server's list settled a build sent to the first: left: {ops:?}, right: []");
    assert!(g.sent().is_empty(), "nor was that server asked about it");
    assert_eq!(g.sb.counts().0, 1, "it waits for its own server");
    switch(&mut g, &one);
    g.hear(&list("plot:r0-32-0", 3, Vec::new()));
    assert_eq!(g.ops(), vec![plank_op(6)], "back on the first server, its list: never kept, its planks back once");
    assert_eq!(g.sb.counts(), (0, 0, 0));
}

/// WHAT WAITS FOR ANOTHER SERVER HOLDS NOTHING UP HERE (review of increment 5, finding 2). A build
/// and a take-down sent to one server wait for it after the player switches to another (the test
/// above). There, E at the same spot is not taken as already on its way, and F on that server's
/// piece of the same number is sent: each server's spots and piece numbers are its own.
///
/// Seen red 2026-10-05 before `waiting_at` and `ask_take_down` looked only at this server's
/// requests: "a build waiting for the first server held up the same spot on this one".
#[test]
fn what_waits_for_another_server_holds_nothing_up_here() {
    let mut g = Game::at("r0-32-0");
    let switch = |g: &mut Game, server: &str| {
        g.out(0.016);
        g.rejoining(0.016);
        g.sb.server = server.to_string();
        g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3 }));
    };
    let wall7 = |mine: bool| piece(7, "wood_wall", [30.0, 0.0, 20.0], T - 100.0, mine);
    let take_down_7 = |g: &mut Game| {
        let reg = registry();
        let seven = g.entity(7);
        let (name, back) = build_place::kept_piece_back(&g.world, Some(&reg), seven);
        build_place::take_down_entity_on(&mut g.sb, &mut g.world, &g.data, &g.gui, seven, &name, &back)
    };
    switch(&mut g, "ws://one.example:3210");
    g.hear(&list("plot:r0-32-0", 0, vec![wall7(true)]));
    let spot = g.paid("plot:r0-32-0", "wood_wall", 20.0, 20.0, planks(6));
    assert_eq!(take_down_7(&mut g), None);
    g.frame(0.3);
    g.frame(0.3);
    assert_eq!(g.sent().len(), 2, "the take-down and the build went to the first server");
    assert!(g.sb.waiting_at(&g.data, &spot), "on its own server the spot is held while the build waits");
    switch(&mut g, "ws://two.example:3210");
    g.hear(&list("plot:r0-32-0", 0, vec![wall7(false)]));
    assert!(!g.sb.waiting_at(&g.data, &spot), "a build waiting for the first server held up the same spot on this one");
    assert_eq!(take_down_7(&mut g), None);
    g.frame(0.3);
    let sent = g.sent();
    assert_eq!(sent.len(), 1, "F on this server's piece 7 was never sent: {sent:?}");
    assert_eq!(sent[0]["piece_id"], 7);
    assert_eq!(g.sb.counts(), (1, 2, 0), "the first server's build and take-down wait on, beside this one's take-down");
}

// ── Household permits, the game's glue (ship homes 5b, lane 2A, 2026-10-12) ─────────────────────

use crate::engine::household::{self as household_glue, PlotPermit};
use crate::engine::household_world::{open_for, set_open};
use crate::net::household::{HeldPermit, Household, Judged, PermitKey, Verdict};
use humanity_core::build_permission::{Permit, PermitMay};

const DAY: u64 = 86_400;

/// The computer's clock, Unix seconds: the household reads permits' end dates against it.
fn unix_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// A permit to build that `from` gave this game for `plot`, named `serial`, running out at `expiry` (Unix
/// seconds). The game never checks a held permit's signature itself (it was checked when it
/// arrived, engine/household.rs `ingest`, and the relay checks it again), so these carry a
/// stand-in one.
fn held(from: &str, plot: &str, serial: &str, expiry: u64) -> HeldPermit {
    let permit = Permit {
        issuer: from.into(),
        aud: "relay.example".into(),
        plot: plot.into(),
        grantee: "did:hum:ThisGame".into(),
        may: PermitMay::Build,
        serial: serial.into(),
        expiry,
        sig: "c2ln".into(),
    };
    HeldPermit { from: from.into(), permit, at: 1 }
}

/// A serial made of one byte, repeated.
fn serial(n: u8) -> String {
    format!("{n:02x}").repeat(16)
}

impl Game {
    /// Give this game a DM store holding `permits` (never saved: nothing lands on disk).
    fn holding(&mut self, permits: Vec<HeldPermit>) {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let mut store = crate::net::dm_store::DmStore::load(&crate::net::keys::IdentityKeys::from_seed(&[77u8; 32]).unwrap(), "me", &format!("https://household-glue-{nanos}.example"));
        for p in permits {
            store.keep_permit(p);
        }
        self.gui.chat.dm_store = Some(store);
    }

    fn held(&self) -> Vec<HeldPermit> {
        self.gui.chat.dm_store.as_ref().map(|s| s.permits_held().to_vec()).unwrap_or_default()
    }

    /// The plots open to this game now, standing at `at` (ship metres; None: not aboard), its
    /// permits read against `now_s`: what `household_world::apply_open` sets on the ship each frame.
    fn open_at(&mut self, at: Option<Vec3>, now_s: u64) -> humanity_ship::ship_structure::OpenPlots {
        let held = self.held();
        let ship = self.gui.build.ship_structure.clone().expect("a ship");
        open_for(&mut self.gui.homes.household, &held, &ship, at, now_s)
    }

    /// The relay's answer to check `req_id`, written as the relay writes it.
    fn status(&mut self, req_id: u64, plot: &str, ok: bool, why: Option<Why>, again: bool) -> bool {
        let message = why.map(|w| shared::why_words(Action::Build, Reason::NotAllowed, Some(w))).unwrap_or_default();
        self.hear(&FromRelay::PermitStatus { req_id: req_id as u32, plot: plot.into(), ok, why, again, message })
    }

    /// What this game asked the relay about its permits since the last look: (req_id, plot).
    fn checks(&mut self) -> Vec<(u64, String)> {
        self.sent()
            .into_iter()
            .filter(|m| m["type"] == "game_permit_check")
            .map(|m| (m["req_id"].as_u64().unwrap(), m["permit"]["plot"].as_str().unwrap().to_string()))
            .collect()
    }

    /// The verdict this session on the permit `from` gave for `plot`.
    fn verdict(&self, from: &str, plot: &str) -> Option<Verdict> {
        let h = self.held().into_iter().find(|h| h.from == from && h.permit.plot == plot)?;
        self.gui.homes.household.verdict(&h)
    }
}

/// Where a player stands, ship metres at eye height, on the shipped ship: the Commons (where a guest
/// arrives), the middle of r0-32-0's door corridor and inside r0-32-0. Until 2026-12-18 the seed ship's
/// (80, 1.7, 40), (60, 1.7, 40) on the corridor from r0-32-0 at x 55 to the Commons at x 65, and
/// (40, 1.7, 40); since then read off the generated ship, where r0-32-0's corridor is the metre from its
/// x = 0 wall to its own street.
fn commons() -> Vec3 {
    ship("r0-32-0").guest_spawn().expect("the ship has a Commons")
}

fn p1_corridor() -> Vec3 {
    let s = ship("r0-32-0");
    let p1 = s.plots.iter().find(|p| p.id == "r0-32-0").expect("r0-32-0");
    let g = s.plot_door_tube(p1, None).expect("r0-32-0 has a door corridor");
    (g.end_from + g.end_to) * 0.5 + Vec3::Y * 1.7
}

/// In the garden of r0-32-0, which is everybody's to walk through.
fn in_p1_garden() -> Vec3 {
    in_plot("r0-32-0", 10.0, 17.0) + Vec3::Y * 1.7
}

fn in_p1() -> Vec3 {
    in_house("r0-32-0")
}

/// In a room of the house on plot `id`, a metre and a half from its edges.
fn in_house(id: &str) -> Vec3 {
    let s = ship("r0-30-0");
    let holds = |x: f32, z: f32| {
        let at = in_plot(id, x, z);
        humanity_ship::neighbours::off_house(&s, id, (at.x, at.z)) == Some(0.0)
    };
    let well = |x: f32, z: f32| [(-1.5, -1.5), (1.5, -1.5), (-1.5, 1.5), (1.5, 1.5)].iter().all(|(dx, dz)| holds(x + dx, z + dz));
    let (x, z) = (2..32).flat_map(|x| (2..53).map(move |z| (x as f32, z as f32))).find(|(x, z)| well(*x, *z)).expect("a room in it");
    in_plot(id, x, z) + Vec3::Y * 1.7
}

/// EACH HELD PERMIT IS CHECKED AFTER A WELCOME, AND THE ANSWER OPENS ITS PLOT (plan 3.4 and 3.5).
/// The home on r0-30-0. The game holds five permits: Ada's for r0-32-0, Cy's for r0-38-0, Dee's for r0-28-0 (ran out),
/// Eve's for p99 (not a plot of this ship) and Fay's for r0-30-0 (this game's own plot). Nothing is
/// asked before the welcome; the welcome names r0-30-0 as this session's plot, and then exactly r0-32-0 and
/// r0-38-0 are asked about, one check at a time, a quarter second apart (the relay turns away a second
/// within 200 ms), each carrying its whole permit. The relay says Ada's works and Cy's is not from
/// the plot's holder: r0-32-0 is usable, and the ship takes it as open, its garden now walked onto from
/// its street by this player (a ship rebuilt since, with nothing open, takes it again). Thirty seconds after
/// their answers both are asked again (the plot may come back to Cy); while r0-32-0's check is out its
/// door stays open. A check unanswered for 10 s is asked again; one the relay could not judge
/// (`again`) is asked again 5 s later, and a permit that worked keeps working meanwhile.
///
/// Seen red 2026-10-12 with `on_status` ignoring the answer (returning before the verdict is set):
/// "the relay's answer opens p1" failed, left `{}`, right `{"p1"}`. And (the 2026-10-12 review)
/// with `again` turning a working permit to Later, as it first did: "an again keeps a working
/// permit working" failed, left `Some(Later)`, right `Some(Works)`.
#[test]
fn each_held_permit_is_checked_after_a_welcome_and_the_answer_opens_its_plot() {
    let mut g = Game::at("r0-30-0");
    let now = unix_now();
    let ada = held("ada", "r0-32-0", &serial(1), now + 30 * DAY);
    g.holding(vec![
        ada.clone(),
        held("cy", "r0-38-0", &serial(2), now + 30 * DAY),
        held("dee", "r0-28-0", &serial(3), now - DAY),
        held("eve", "p99", &serial(4), now + DAY),
        held("fay", "r0-30-0", &serial(5), now + DAY),
    ]);
    g.rejoining(1.0);
    assert!(g.checks().is_empty(), "nothing is asked before the welcome");
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3, "home_plot": { "id": "r0-30-0" } }));
    assert_eq!(g.gui.homes.household.my_plot.as_deref(), Some("r0-30-0"), "the welcome names this session's plot");

    g.frame(0.016);
    let first = g.checks();
    g.frame(0.1);
    assert!(g.checks().is_empty(), "a second check waits a quarter second");
    g.frame(0.2);
    let second = g.checks();
    for _ in 0..3 {
        g.frame(0.3);
    }
    assert!(g.checks().is_empty(), "nothing else is asked");
    let asked: Vec<&str> = first.iter().chain(&second).map(|(_, p)| p.as_str()).collect();
    assert_eq!(asked, ["r0-32-0", "r0-38-0"], "the permits for neighbours' plots of this ship that have not run out");
    // The check carries the whole permit, as the relay reads it.
    g.frame(10.5); // both lapse unanswered; Ada's goes again
    let sent = g.sent();
    let again = sent.iter().find(|m| m["type"] == "game_permit_check").expect("asked again after 10 s unanswered");
    assert_eq!(again["permit"], serde_json::to_value(&ada.permit).unwrap(), "with the whole permit");
    let p1_req = again["req_id"].as_u64().unwrap();
    g.frame(0.3);
    let (p3_req, _) = g.checks().pop().expect("Cy's again too");

    assert!(g.status(p1_req, "r0-32-0", true, None, false), "the answer is the household's");
    assert!(g.status(p3_req, "r0-38-0", false, Some(Why::PermitNotFromHolder), false));
    let open = g.open_at(Some(commons()), now);
    assert_eq!(g.gui.homes.household.usable, BTreeSet::from(["r0-32-0".to_string()]), "the relay's answer opens r0-32-0");
    assert_eq!(open.plots, BTreeSet::from(["r0-32-0".to_string()]));
    household_glue::heard_shown_out(&mut g.gui, &serde_json::json!({ "plot": "r0-32-0", "out": true }));
    assert!(g.open_at(Some(commons()), now).plots.is_empty(), "shown out, a permit opens nothing");
    household_glue::heard_shown_out(&mut g.gui, &serde_json::json!({ "plot": "r0-32-0", "out": false }));
    assert_eq!(g.open_at(Some(commons()), now).plots, open.plots, "until they may come again");
    assert_eq!(g.verdict("ada", "r0-32-0"), Some(Verdict::Works));
    assert_eq!(g.verdict("cy", "r0-38-0"), Some(Verdict::Refused(Why::PermitNotFromHolder)));
    let ship = g.gui.build.ship_structure.as_mut().unwrap();
    // Whether the doors into r0-32-0's house open to this player.
    let walks_in = |s: &ShipStructure| {
        let (lo, hi) = s.plots.iter().find(|p| p.id == "r0-32-0").expect("r0-32-0").aabb();
        let doors: Vec<_> = humanity_ship::door_panels::panels_of_homes_round(s)
            .into_iter()
            .filter(|p| p.into.is_some() && p.center.x > lo.x && p.center.x < hi.x && p.center.z > lo.z && p.center.z < hi.z)
            .collect();
        assert!(!doors.is_empty(), "its house has doors");
        doors.iter().all(|p| !p.others_only)
    };
    assert!(!walks_in(&*ship), "r0-32-0 is shut to this player before");
    assert!(set_open(ship, open.clone()), "the ship takes it");
    assert!(walks_in(&*ship), "its doors open to this player now");
    assert!(!set_open(ship, open.clone()), "the same again changes nothing");
    let mut rebuilt = self::ship("r0-30-0");
    assert!(set_open(&mut rebuilt, open.clone()), "a ship rebuilt since opens it again");

    g.frame(household_glue::RECHECK_S as f32 - 1.0);
    assert!(g.checks().is_empty(), "nothing before RECHECK_S");
    g.frame(2.0);
    g.frame(0.3);
    let rechecked = g.checks();
    assert_eq!(rechecked.iter().map(|(_, p)| p.as_str()).collect::<Vec<_>>(), ["r0-32-0", "r0-38-0"], "both again after RECHECK_S");
    assert!(g.open_at(Some(commons()), now).plots.contains("r0-32-0"), "r0-32-0 stays open while it is asked about");
    g.status(rechecked[1].0, "r0-38-0", false, Some(Why::PermitNotFromHolder), false);
    assert!(g.status(rechecked[0].0, "r0-32-0", false, None, true), "the relay could not judge it");
    assert_eq!(g.verdict("ada", "r0-32-0"), Some(Verdict::Works), "an again keeps a working permit working");
    assert!(g.open_at(Some(commons()), now).plots.contains("r0-32-0"), "and its door open");
    g.frame(4.0);
    assert!(g.checks().is_empty(), "asked again only after 5 s");
    g.frame(1.5);
    assert_eq!(g.checks().iter().map(|(_, p)| p.as_str()).collect::<Vec<_>>(), ["r0-32-0"], "then once more");
    g.gui.chat.dm_store.as_ref().unwrap().remove_file_for_test();
}

/// THE PERMIT STATUS REACHES THE HOUSEHOLD (plan 5, 2A: the router's side). engine/net_route.rs
/// `route_game_message` hands every `game_*` message to this file before its own match (where an
/// unknown type falls to `_ => {}`); `game_permit_status`, written by hand as the relay writes it
/// and parsed as the router parses the payload after `__game__:`, is claimed and sets the verdict
/// of the permit its check asked about. A status answering no check of this session is claimed and
/// changes nothing.
///
/// Seen red 2026-10-12 with `is_ours` not listing `msg::PERMIT_STATUS`: "the router's hook never
/// hands game_permit_status to the household" failed.
#[test]
fn the_permit_status_reaches_the_household() {
    let src = include_str!("net_route.rs").replace("\r\n", "\n");
    let start = src.find("pub(crate) fn route_game_message(").expect("the router");
    let body = &src[start..start + src[start..].find("\n}\n").expect("its end")];
    let hook = body.find("crate::engine::shared_build::on_game_message(state, &v)").expect("the router's hook");
    assert!(hook < body.find("match v.get(\"type\")").expect("the router's own match"), "the hook comes before the router's own match");

    let mut g = Game::at("r0-30-0");
    g.holding(vec![held("ada", "r0-32-0", &serial(1), unix_now() + DAY)]);
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3, "home_plot": { "id": "r0-30-0" } }));
    g.frame(0.016);
    let (req, _) = g.checks().pop().expect("Ada's permit is asked about");
    let wire = format!(r#"__game__:{{"type":"game_permit_status","req_id":{req},"plot":"r0-32-0","ok":true}}"#);
    let v: serde_json::Value = serde_json::from_str(wire.strip_prefix("__game__:").unwrap()).unwrap();
    assert!(on_message(&mut g.cx(), &v), "the router's hook never hands game_permit_status to the household");
    assert_eq!(g.verdict("ada", "r0-32-0"), Some(Verdict::Works));
    let stray = serde_json::json!({ "type": "game_permit_status", "req_id": 999, "plot": "r0-32-0", "ok": false, "why": "permit_withdrawn" });
    assert!(on_message(&mut g.cx(), &stray), "claimed");
    assert_eq!(g.verdict("ada", "r0-32-0"), Some(Verdict::Works), "an answer to no check of ours changes nothing");
    g.gui.chat.dm_store.as_ref().unwrap().remove_file_for_test();
}

/// THE GATE OPENS A PLOT YOU HOLD A WORKING PERMIT FOR (plan 3.8). The home on r0-32-0, in a shared
/// world; permits held for r0-30-0 (the relay said works), r0-38-0 (being checked), r0-28-0 (the relay could not
/// judge it yet), r0-40-0 (worked, then ran out by this game's clock), r0-24-0 (not from the plot's holder)
/// and r0-44-0 (taken back); none for r0-22-0. A wall on r0-30-0 goes to the server in `plot:r0-30-0`, with the hint
/// naming the permit; a foundation over r0-30-0's line is refused for the plot's edge; a chest on r0-30-0 is
/// refused for its kind (only shell pieces are built outside your own home); r0-38-0 and r0-28-0 say the
/// permit is being checked; r0-40-0, r0-24-0 and r0-44-0 say why it does not work; r0-22-0 is someone else's plot as
/// before. A guest holding the same permits builds on r0-30-0 too; offline nothing changes.
///
/// Seen red 2026-10-12 with `usable` ignored in `household::plot_permit` (its first check
/// removed): "a wall on p2: want Shared(\"plot:r0-30-0\"), got Refused(\"your household permit for this
/// plot has run out; ask its holder for a new one\")", and the same for the foundation over r0-30-0's
/// line and the guest's wall on r0-30-0.
#[test]
fn the_gate_opens_a_plot_you_hold_a_working_permit_for() {
    let reg = registry();
    let p1 = ship("r0-32-0");
    let guest = p1.put_home_away().unwrap();
    let now = 1_800_000_000;
    // Eight homes, counted from 1, the first this player's own.
    let homes = ["r0-32-0", "r0-30-0", "r0-38-0", "r0-28-0", "r0-40-0", "r0-24-0", "r0-44-0", "r0-22-0"];
    let at_plot = |n: usize| {
        let at = in_plot(homes[n - 1], 10.0, 17.0);
        (at.x, at.z)
    };
    let mut permits: Vec<HeldPermit> =
        (2..=7usize).map(|n| held("ada", homes[n - 1], &serial(n as u8), if n == 5 { now - 60 } else { now + 30 * DAY })).collect();
    // And one to come in, which opens the home and builds nothing.
    let mut enter = held("ada", "r0-46-0", &serial(8), now + 30 * DAY);
    enter.permit.may = PermitMay::ComeIn;
    permits.push(enter);
    let mut hh = Household { my_plot: Some("r0-32-0".into()), ..Default::default() };
    let verdicts = [
        ("r0-46-0", Verdict::Works),
        ("r0-30-0", Verdict::Works),
        ("r0-38-0", Verdict::Checking),
        ("r0-28-0", Verdict::Later),
        ("r0-40-0", Verdict::Works),
        ("r0-24-0", Verdict::Refused(Why::PermitNotFromHolder)),
        ("r0-44-0", Verdict::Refused(Why::PermitWithdrawn)),
    ];
    for (plot, v) in verdicts {
        let h = permits.iter().find(|h| h.permit.plot == plot).unwrap();
        hh.verdicts.insert(PermitKey::of(h), Judged { verdict: v, at: 0.0 });
    }
    let mine = |may: PermitMay| hh.usable_plots(&permits, may, |p| p != "r0-32-0", now);
    (hh.usable, hh.building) = (mine(PermitMay::ComeIn), mine(PermitMay::Build));
    let why = |w: Why| Gate::Refused(shared::why_words(Action::Build, Reason::NotAllowed, Some(w)));
    let checking = Gate::Refused(household_glue::checking_words().into());
    let rows: Vec<(&str, bool, &ShipStructure, &str, (f32, f32), Gate)> = vec![
        ("a wall on r0-30-0", true, &p1, "wood_wall", at_plot(2), Gate::Shared("plot:r0-30-0".into())),
        // A 4 m foundation centred on r0-30-0's far edge, 34 m along (21 m until 2026-12-19).
        ("a foundation over r0-30-0's line", true, &p1, "wood_foundation", (in_plot("r0-30-0", 34.0, 17.0).x, at_plot(2).1), Gate::Refused(permit_plot_edge().into())),
        ("a chest on r0-30-0", true, &p1, "storage_chest", at_plot(2), Gate::Refused(shared::only_shell_pieces_words(&reg))),
        ("r0-38-0, being checked", true, &p1, "wood_wall", at_plot(3), checking.clone()),
        ("r0-28-0, not judged yet", true, &p1, "wood_wall", at_plot(4), checking),
        ("r0-40-0, ran out", true, &p1, "wood_wall", at_plot(5), why(Why::PermitExpired)),
        ("r0-24-0, not from the holder", true, &p1, "wood_wall", at_plot(6), why(Why::PermitNotFromHolder)),
        ("r0-44-0, taken back", true, &p1, "wood_wall", at_plot(7), why(Why::PermitWithdrawn)),
        ("r0-46-0, only to come in", true, &p1, "wood_wall", { let at = in_plot("r0-46-0", 10.0, 17.0); (at.x, at.z) }, why(Why::PermitOnlyToComeIn)),
        ("r0-22-0, no permit", true, &p1, "wood_wall", at_plot(8), why(Why::NotYourPlot)),
        ("a guest, a wall on r0-30-0", true, &guest, "wood_wall", at_plot(2), Gate::Shared("plot:r0-30-0".into())),
        ("offline, a wall on r0-30-0", false, &p1, "wood_wall", at_plot(2), Gate::Refused(build_place::off_plot_reason(false).into())),
    ];
    let world = hecs::World::new();
    let mut wrong = Vec::new();
    for (what, joined, ship, bp, at, want) in &rows {
        let bp = reg.get(bp).unwrap();
        let pose = placement::placement_pose(bp, Vec3::new(at.0, 0.0, at.1), 0, &world, &reg, None);
        let got = gate(&GateInput {
            joined: *joined,
            ship_scope: false,
            ship: Some(ship),
            registry: Some(&reg),
            bp: Some(bp),
            pose: &pose,
            site: None,
            ranks: Ranks::default(),
            household: &hh,
            held: &permits,
            now_s: now,
        });
        if got != *want {
            wrong.push(format!("{what}: want {want:?}, got {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(household_glue::plot_permit(&hh, &permits, "r0-22-0", now), PlotPermit::None);
    assert_eq!(kept_words("plot:r0-30-0", &hh), kept_with_your_permit(), "the hint names the permit");
    // What a helper builds is the home's from then on, and they are told so before they build (game-modes.md, 7.3).
    assert!(kept_with_your_permit().contains("as a gift") && kept_with_your_permit().contains("take it down"), "{}", kept_with_your_permit());
    assert_eq!(kept_words("plot:r0-32-0", &hh), shared::kept_by_the_server());
    assert_eq!(kept_words("zone:commons", &hh), shared::kept_by_the_server());
}

/// THE TAKE-DOWN GATE LETS A PERMIT HOLDER TAKE DOWN ONLY THEIR OWN (plan 3.8, the relay's
/// `may_remove` mirrored). The home on r0-32-0, a working permit for r0-30-0: this player's own piece on r0-30-0
/// comes down; the piece Ada (r0-30-0's holder) put up there does not, as someone else's piece; on r0-38-0,
/// with no permit, not even their own; their own plot as before. And F's refusal reads as the
/// contract's take-down sentence.
///
/// Seen red 2026-10-12 with `kept.mine` ignored in `take_down_gate` (a permit plot's pieces all
/// `Ok`): "Ada's piece on p2: want Err(NotYourPiece), got Ok(())".
#[test]
fn take_down_gate_lets_a_permit_holder_take_down_only_their_own() {
    let p1 = ship("r0-32-0");
    let [open, building] = [vec!["r0-30-0", "r0-46-0"], vec!["r0-30-0"]].map(|p| p.into_iter().map(String::from).collect::<BTreeSet<String>>());
    let household = Household { usable: open, building, ..Default::default() };
    let kept = |frame: &str, mine: bool| SharedPiece { piece_id: 7, frame: frame.into(), mine };
    let rows: Vec<(&str, SharedPiece, Result<(), Why>)> = vec![
        ("my piece on r0-30-0", kept("plot:r0-30-0", true), Ok(())),
        ("Ada's piece on r0-30-0", kept("plot:r0-30-0", false), Err(Why::NotYourPiece)),
        ("my piece on r0-46-0, where I am only let in now", kept("plot:r0-46-0", true), Err(Why::PermitOnlyToComeIn)),
        ("my piece on r0-38-0, no permit", kept("plot:r0-38-0", true), Err(Why::NotYourPlot)),
        ("a piece on my own plot", kept("plot:r0-32-0", false), Ok(())),
    ];
    let mut wrong = Vec::new();
    for (what, k, want) in &rows {
        let got = take_down_gate(k, Some(&p1), Ranks::default(), &household);
        if got != *want {
            wrong.push(format!("{what}: want {want:?}, got {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(
        shared::refusal_message(Action::Unbuild, "Wood Wall", Reason::NotAllowed, Some(Why::NotYourPiece)),
        "Wood Wall not taken down: it was put up by someone else, and only this plot's holder can take it down."
    );
}

/// A game at home on r0-32-0 holding Ada's permit for r0-30-0, welcomed, the relay having said it works.
fn with_a_working_permit_for_p2() -> (Game, HeldPermit) {
    let mut g = Game::at("r0-32-0");
    let ada = held("ada", "r0-30-0", &serial(9), unix_now() + 30 * DAY);
    g.holding(vec![ada.clone()]);
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3, "home_plot": { "id": "r0-32-0" } }));
    g.frame(0.016);
    let (req, _) = g.checks().pop().expect("the permit is asked about");
    g.status(req, "r0-30-0", true, None, false);
    g.open_at(None, unix_now());
    assert!(g.gui.homes.household.usable.contains("r0-30-0"), "r0-30-0 is usable");
    (g, ada)
}

/// A BUILD ON A PERMITTED PLOT ATTACHES ITS PERMIT (plan 3.8). With a working permit for r0-30-0, a
/// wall paid for on r0-30-0 goes to the relay with Ada's whole permit; one on the player's own r0-32-0 goes
/// with none. When the relay refuses the r0-30-0 build as `permit_withdrawn`, the planks come back as
/// for any refusal, and the permit is refused from then on (plan 3.4 item 3): r0-30-0 is no longer
/// usable.
///
/// Seen red 2026-10-12 with `send_next` sending `permit: None` again: "the build on p2 carries
/// Ada's permit" failed, left `Null`.
#[test]
fn a_build_on_a_permitted_plot_attaches_its_permit() {
    let (mut g, ada) = with_a_working_permit_for_p2();
    g.hear(&list("plot:r0-30-0", 0, Vec::new()));
    g.paid("plot:r0-30-0", "wood_wall", 30.0, 140.0, planks(6));
    g.paid("plot:r0-32-0", "wood_wall", 30.0, 20.0, planks(6));
    g.frame(0.3);
    g.frame(0.3);
    let builds: Vec<serde_json::Value> = g.sent().into_iter().filter(|m| m["type"] == "game_build").collect();
    assert_eq!(builds.len(), 2);
    let on = |frame: &str| builds.iter().find(|m| m["frame"] == frame).unwrap_or_else(|| panic!("a build in {frame}")).clone();
    assert_eq!(on("plot:r0-30-0")["permit"], serde_json::to_value(&ada.permit).unwrap(), "the build on r0-30-0 carries Ada's permit");
    assert!(on("plot:r0-32-0").get("permit").is_none(), "one on my own plot carries none");

    let req = on("plot:r0-30-0")["req_id"].as_u64().map(|r| r as u32);
    g.hear(&refused(req, Action::Build, Reason::NotAllowed, Some(Why::PermitWithdrawn)));
    assert_eq!(g.ops(), vec![plank_op(6)], "its planks back");
    assert_eq!(g.verdict("ada", "r0-30-0"), Some(Verdict::Refused(Why::PermitWithdrawn)), "the permit is refused from now on");
    g.open_at(None, unix_now());
    assert!(!g.gui.homes.household.usable.contains("r0-30-0"), "r0-30-0 is not usable now");
    g.gui.chat.dm_store.as_ref().unwrap().remove_file_for_test();
}

/// A TAKE-DOWN OF MY PIECE THERE ATTACHES IT TOO (plan 3.8). With a working permit for r0-30-0, whose
/// list holds this player's wall 7 and Ada's wall 8: F on wall 7 is asked of the relay with Ada's
/// whole permit; F on wall 8 is refused at the crosshair as someone else's piece, and nothing goes.
///
/// Seen red 2026-10-12 with `send_next` sending a take-down with `permit: None` again: "the
/// take-down of my wall on p2 carries Ada's permit" failed, left `Null`.
#[test]
fn a_take_down_of_my_piece_there_attaches_it_too() {
    let (mut g, ada) = with_a_working_permit_for_p2();
    let old = T - 100.0;
    g.hear(&list("plot:r0-30-0", 3, vec![piece(7, "wood_wall", [20.0, 0.0, 30.0], old, true), piece(8, "wood_wall", [26.0, 0.0, 30.0], old, false)]));
    let reg = registry();
    let take_down = |g: &mut Game, id: u64| {
        let e = g.entity(id);
        let (name, back) = build_place::kept_piece_back(&g.world, Some(&reg), e);
        build_place::take_down_entity_on(&mut g.sb, &mut g.world, &g.data, &g.gui, e, &name, &back)
    };
    assert_eq!(take_down(&mut g, 7), None, "my wall: asked of the relay");
    assert_eq!(
        take_down(&mut g, 8).as_deref(),
        Some("Wood Wall not taken down: it was put up by someone else, and only this plot's holder can take it down."),
        "Ada's wall: refused at the crosshair"
    );
    g.frame(0.3);
    g.frame(0.3);
    let unbuilds: Vec<serde_json::Value> = g.sent().into_iter().filter(|m| m["type"] == "game_unbuild").collect();
    assert_eq!(unbuilds.len(), 1, "only mine goes: {unbuilds:?}");
    assert_eq!(unbuilds[0]["piece_id"], 7);
    assert_eq!(unbuilds[0]["permit"], serde_json::to_value(&ada.permit).unwrap(), "the take-down of my wall on r0-30-0 carries Ada's permit");
    g.gui.chat.dm_store.as_ref().unwrap().remove_file_for_test();
}

/// A HOUSE STAYS OPEN UNTIL YOU STEP OUT OF IT (plan 3.6 and 3.7). The home on r0-30-0, a working permit
/// for r0-32-0. From the Commons, r0-32-0 is open (walkable) and not lit; in r0-32-0's corridor and inside r0-32-0 it is
/// lit too. The permit runs out while the player stands in r0-32-0's house: it is no longer usable, yet r0-32-0
/// stays walkable and lit, so nobody is walled in. Once they step into its garden, where nobody is shut in, its
/// doors close, and going back to the house does not open them again. Away from
/// the ship (not aboard) only usable plots are open. Another plot never opens because of where the
/// player stands, and this game's own plot is never "open".
///
/// Seen red 2026-10-12 with `walkable = usable` in `open_for` (where the player stands ignored):
/// "inside p1 as it runs out: still walkable" failed, left `{}`, right `{"p1"}`.
#[test]
fn a_house_stays_open_until_you_step_out_of_it() {
    let mut g = Game::at("r0-30-0");
    let now = 1_800_000_000;
    g.holding(vec![held("ada", "r0-32-0", &serial(1), now + DAY)]);
    g.gui.homes.household.my_plot = Some("r0-30-0".into());
    let h = g.held()[0].clone();
    g.gui.homes.household.verdicts.insert(PermitKey::of(&h), Judged { verdict: Verdict::Works, at: 0.0 });
    let p1 = || BTreeSet::from(["r0-32-0".to_string()]);
    let lit = |g: &Game| g.gui.homes.household.lit.clone();

    assert_eq!(g.open_at(Some(commons()), now).plots, p1(), "from the Commons, r0-32-0 is open");
    assert_eq!(lit(&g), None, "and not lit");
    assert_eq!(g.open_at(Some(p1_corridor()), now).lit.as_deref(), Some("r0-32-0"), "lit from its corridor");
    assert_eq!(g.open_at(Some(in_p1()), now).lit.as_deref(), Some("r0-32-0"), "and inside");

    let ran_out = now + DAY + 1;
    let open = g.open_at(Some(in_p1()), ran_out);
    assert!(g.gui.homes.household.usable.is_empty(), "run out: no longer usable");
    assert_eq!(open.plots, p1(), "inside r0-32-0 as it runs out: still walkable");
    assert_eq!(open.lit.as_deref(), Some("r0-32-0"), "and still lit");
    let off = g.open_at(Some(in_p1_garden()), ran_out);
    assert!(off.plots.is_empty() && off.lit.is_none(), "stepped out into its garden: closed, {off:?}");
    assert!(g.open_at(Some(in_p1()), ran_out).plots.is_empty(), "going back does not open it again");

    let away = g.open_at(None, now);
    assert_eq!((away.plots, away.lit), (p1(), None), "not aboard: the usable plots only");
    let p3_yard = in_plot("r0-38-0", 10.0, 17.0) + Vec3::Y * 1.7;
    assert_eq!(g.open_at(Some(p3_yard), now).plots, p1(), "standing on r0-38-0 opens nothing more");
    let own = in_plot("r0-30-0", 10.0, 17.0) + Vec3::Y * 1.7;
    let at_home = g.open_at(Some(own), now);
    assert!(!at_home.plots.contains("r0-30-0") && at_home.lit.is_none(), "my own plot is never open: {at_home:?}");
    g.gui.chat.dm_store.as_ref().unwrap().remove_file_for_test();
}

/// LEAVING THE SHARED WORLD CLOSES EVERY PLOT BUT THE ONE YOU STAND IN (plan 3.7, 2A's notes). The
/// home on r0-30-0, working permits for r0-32-0 and r0-38-0, a permit to a friend on its way and the card's last
/// line. The player stands inside r0-32-0, both plots open. The session ends (the game steps out):
/// this session's plot and what the relay said go, so neither is usable, but r0-32-0, where the player
/// stands, stays walkable and lit until they step off it; r0-38-0 closes at once. What was on its way to
/// a friend and the card's line are kept. A late answer to a check of the ended session changes
/// nothing, and the next welcome asks about both again.
///
/// Seen red 2026-10-12 with `session_ended` also clearing `walkable`: "the plot I stand in stays
/// open" failed, left `{}`, right `{"p1"}`.
#[test]
fn leaving_the_shared_world_closes_every_plot_but_the_one_you_stand_in() {
    let mut g = Game::at("r0-30-0");
    let now = unix_now();
    g.holding(vec![held("ada", "r0-32-0", &serial(1), now + DAY), held("cy", "r0-38-0", &serial(2), now + DAY)]);
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3, "home_plot": { "id": "r0-30-0" } }));
    g.frame(0.016);
    g.frame(0.3);
    let asked = g.checks();
    assert_eq!(asked.len(), 2);
    for (req, plot) in &asked {
        g.status(*req, plot, true, None, false);
    }
    g.gui.homes.household.on_their_way.push(crate::net::household::PermitPut {
        reference: "r1".into(),
        peer: "bo".into(),
        plot: "r0-30-0".into(),
        serial: serial(7),
        expiry: now + DAY,
        days: 1,
        self_copy: serde_json::Value::Null,
        at: std::time::Instant::now(),
    });
    g.gui.homes.household.line = "Sending Bo a permit...".into();
    assert_eq!(g.open_at(Some(in_p1()), now).plots, BTreeSet::from(["r0-32-0".to_string(), "r0-38-0".to_string()]));

    g.frame(0.3);
    g.sent();
    g.out(0.016);
    assert_eq!(g.gui.homes.household.my_plot, None, "no plot of this server is mine now");
    assert!(g.gui.homes.household.verdicts.is_empty() && g.gui.homes.household.asked.is_empty(), "nothing the relay said counts");
    assert_eq!((g.gui.homes.household.on_their_way.len(), g.gui.homes.household.line.as_str()), (1, "Sending Bo a permit..."), "the sends are kept");
    let open = g.open_at(Some(in_p1()), now);
    assert!(g.gui.homes.household.usable.is_empty(), "nothing is usable");
    assert_eq!(open.plots, BTreeSet::from(["r0-32-0".to_string()]), "the plot I stand in stays open");
    assert_eq!(open.lit.as_deref(), Some("r0-32-0"));
    assert!(g.open_at(Some(commons()), now).plots.is_empty(), "and closes once I step off it");
    g.status(asked[0].0, "r0-32-0", true, None, false);
    assert!(g.gui.homes.household.verdicts.is_empty(), "a late answer to a check of the ended session changes nothing");

    g.rejoining(0.016);
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 4, "home_plot": { "id": "r0-30-0" } }));
    g.frame(0.016);
    g.frame(0.3);
    assert_eq!(g.checks().len(), 2, "the next welcome asks about both again");
    g.gui.chat.dm_store.as_ref().unwrap().remove_file_for_test();
}

/// A WITHDRAWN PERMIT CLOSES ITS PLOT ONCE YOU STEP OFF IT (amendment A1, plan 3.7). The home on
/// r0-30-0; Ada's permit for r0-32-0 works and the player walks into r0-32-0. Ada takes it back: at the next check
/// the relay answers `permit_withdrawn`. The notice says so in plain words; r0-32-0 is no longer usable,
/// and E there says why; r0-32-0 stays walkable while the player stands in it, and closes once they step
/// into the Commons. A permit taken back is never asked about again.
///
/// Seen red 2026-10-12 with `on_status` returning before the verdict is set when the relay refuses
/// a permit that worked (`if !ok && <its verdict is Works> { return true; }`): "p1 leaves usable"
/// failed, left `{"p1"}`, right `{}`.
#[test]
fn a_withdrawn_permit_closes_its_plot_once_you_step_off_it() {
    let mut g = Game::at("r0-30-0");
    g.gui.chat.chat_users.push(crate::gui::ChatUser { name: "Ada".into(), public_key: "ada".into(), role: String::new(), status: String::new() });
    let now = unix_now();
    g.holding(vec![held("ada", "r0-32-0", &serial(1), now + 30 * DAY)]);
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3, "home_plot": { "id": "r0-30-0" } }));
    g.frame(0.016);
    let (req, _) = g.checks().pop().unwrap();
    g.status(req, "r0-32-0", true, None, false);
    assert!(g.open_at(Some(in_p1()), now).plots.contains("r0-32-0"), "in r0-32-0, open");

    g.frame(household_glue::RECHECK_S as f32 + 1.0);
    let (req, plot) = g.checks().pop().expect("asked again after five minutes");
    assert_eq!(plot, "r0-32-0");
    assert!(g.status(req, "r0-32-0", false, Some(Why::PermitWithdrawn), false));
    let open = g.open_at(Some(in_p1()), now);
    assert_eq!(g.gui.homes.household.usable, BTreeSet::new(), "r0-32-0 leaves usable");
    assert_eq!(open.plots, BTreeSet::from(["r0-32-0".to_string()]), "walkable while I stand in it");
    assert_eq!(
        g.gui.shell.pending_notices.last().map(String::as_str),
        Some("Your household permit for plot 1 Street 17 no longer works: Ada took it back.")
    );
    let reg = registry();
    let bp = reg.get("wood_wall").unwrap();
    let pose = placement::placement_pose(bp, in_plot("r0-32-0", 10.0, 17.0), 0, &hecs::World::new(), &reg, None);
    let gate_now = gate_here(&g.gui, Some(&reg), g.sb.ranks, Some(bp), &pose, None);
    assert_eq!(gate_now, Gate::Refused(shared::why_words(Action::Build, Reason::NotAllowed, Some(Why::PermitWithdrawn))), "E there says why");
    assert!(g.open_at(Some(commons()), now).plots.is_empty(), "closed once I step off it");
    g.frame(household_glue::RECHECK_S as f32 * 2.0);
    g.frame(1.0);
    assert!(g.checks().is_empty(), "a permit taken back is never asked about again");
    g.gui.chat.dm_store.as_ref().unwrap().remove_file_for_test();
}

// ── Homes open to friends or to everybody (docs/design/who-may-come-in.md, rung 2) ─────────────────

/// A HOME OPEN TO EVERYBODY OPENS WHEN I AM NEAR IT, AND ONLY THE NEAREST. The welcome names two that stand 148 m
/// apart: the one I stand in is open, then the other. One that shuts while I am inside
/// stays walkable until I step off it, and I can build in none.
#[test]
fn a_home_open_to_everybody_opens_when_i_am_near_it() {
    let mut g = Game::at("r0-30-0");
    g.holding(Vec::new());
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3, "home_plot": { "id": "r0-30-0" }, "open_homes": ["r0-28-0", "r0-32-0"] }));
    let only = |id: &str| BTreeSet::from([id.to_string()]);
    let there = in_house("r0-28-0");
    assert_eq!(g.open_at(Some(in_p1()), 1).plots, only("r0-32-0"));
    assert_eq!(g.open_at(Some(there), 2).plots, only("r0-28-0"));
    assert_eq!(g.open_at(Some(in_p1()), 2).plots, only("r0-28-0"), "looked for once a second");
    assert!(g.gui.homes.household.usable.is_empty() && g.gui.homes.household.building.is_empty(), "no permit, and nothing to build on");
    assert!(g.open_at(None, 3).plots.is_empty(), "off the ship");

    g.open_at(Some(in_p1()), 4);
    household_glue::heard_open_homes(&mut g.gui, &serde_json::json!({ "open": [], "shut": ["r0-28-0", "r0-32-0"] }));
    assert_eq!(g.open_at(Some(in_p1()), 5).plots, only("r0-32-0"), "nobody is walled in");
    assert!(g.open_at(Some(commons()), 6).plots.is_empty(), "shut once I have left");
    assert!(g.open_at(Some(in_p1()), 7).plots.is_empty(), "and it stays shut");
    household_glue::heard_open_homes(&mut g.gui, &serde_json::json!({ "open": ["r0-32-0"], "shut": [] }));
    assert_eq!(g.open_at(Some(in_p1()), 8).plots, only("r0-32-0"));
    household_glue::heard_shown_out(&mut g.gui, &serde_json::json!({ "plot": "r0-32-0", "out": true }));
    assert!(g.open_at(Some(commons()), 9).plots.is_empty() && g.open_at(Some(in_p1()), 10).plots.is_empty(), "open to everybody but me");
    // And somebody who let me in after a knock, for as long as they said.
    g.gui.homes.household.let_in_until.insert("r0-28-0".into(), 60);
    assert_eq!(g.open_at(Some(there), 11).plots, only("r0-28-0"));
    assert_eq!(g.open_at(Some(there), 61).plots, only("r0-28-0"), "the hour is over, and I can walk out");
    assert!(g.open_at(Some(commons()), 62).plots.is_empty() && g.gui.homes.household.let_in_until.is_empty());
    g.frame(0.016);
    g.out(0.016);
    assert!(g.gui.homes.household.open_homes.is_empty(), "another server has other homes");
    household_glue::heard_open_homes(&mut g.gui, &serde_json::json!({ "open": ["r0-32-0"], "shut": [] }));
    assert!(g.gui.homes.household.open_homes.is_empty(), "told as I left: no home opens outside the shared world");
    g.gui.chat.dm_store.as_ref().unwrap().remove_file_for_test();
}

/// TWO OPEN HOMES ACROSS ONE STREET (BUG-817): whichever gate I come to is the open one, though I come from the other's; and along the
/// middle of the street neither takes over from the other.
/// Seen red 2026-12-25 with a home kept 8 m past where you left it: "second 2, 0 of the way to hers".
#[test]
fn the_open_home_across_the_street_opens_as_i_come_to_its_gate() {
    let mut g = Game::at("r0-30-0");
    g.holding(Vec::new());
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3, "home_plot": { "id": "r0-30-0" }, "open_homes": ["r0-31-0", "r0-32-0"] }));
    let (hers, his) = (in_plot("r0-32-0", -1.0, 17.0), in_plot("r0-31-0", 35.0, 17.0));
    let street = hers.x - his.x;
    assert!((1.0..12.0).contains(&street), "the test's own: a street is between the two gates, not {street} m");
    let at = |along: f32| Some(his + Vec3::X * street * along);
    for (second, along, plot) in [(1, 1.0, "r0-32-0"), (2, 0.0, "r0-31-0"), (3, 1.0, "r0-32-0"), (4, 0.55, "r0-32-0"), (5, 0.45, "r0-32-0"), (6, 0.0, "r0-31-0"), (7, 0.55, "r0-31-0")] {
        assert_eq!(g.open_at(at(along), second).plots, BTreeSet::from([plot.to_string()]), "second {second}, {along} of the way to hers");
    }
    g.gui.chat.dm_store.as_ref().unwrap().remove_file_for_test();
}

/// MY FRIENDS' HOMES ARE ASKED ABOUT WITH THE PASSES THEY GAVE ME: a few at a time after the welcome, then not again for
/// a while; never one of somebody who is no friend. The answer goes by the pass's number, and opens that friend's home.
#[test]
fn my_friends_homes_are_asked_about_with_the_passes_they_gave_me() {
    let mut g = Game::at("r0-30-0");
    g.holding(Vec::new());
    let many = humanity_ship::starts::PASSES_AT_ONCE + 1;
    let pass = |n: usize| serde_json::json!({ "v": 3, "aud": "relay.example", "serial": serial(n as u8), "may": "message", "sig": "c2ln" }).to_string();
    let store = g.gui.chat.dm_store.as_mut().unwrap();
    for n in 0..many + 1 {
        let friend = format!("f{n:02}");
        // The last one does not follow me back.
        store.set_follower(&friend, n < many);
        store.set_following(&friend, true);
        store.store_cert_from(&friend, &pass(n));
    }
    g.welcome(serde_json::json!({ "type": "game_welcome", "player_id": 3, "home_plot": { "id": "r0-30-0" } }));
    let asked = |g: &mut Game| {
        let asks = g.sent().into_iter().filter(|m| m["type"] == "game_friends_homes");
        asks.map(|m| m["passes"].as_array().unwrap().iter().map(|p| p["key"].as_str().unwrap().to_string()).collect::<Vec<_>>()).collect::<Vec<_>>()
    };
    g.frame(0.016);
    let first = asked(&mut g);
    assert_eq!((first.len(), first[0].len()), (1, many - 1), "as many as one question takes: {first:?}");
    g.frame(1.0);
    assert!(asked(&mut g).is_empty(), "the server takes such a question every two seconds");
    g.frame(2.1);
    assert_eq!(asked(&mut g), [[format!("f{:02}", many - 1)]], "then the rest, and nobody who is no friend");
    g.frame(4.0);
    g.frame(30.0);
    assert!(asked(&mut g).is_empty(), "not again for a while");
    g.frame(60.0);
    assert_eq!(asked(&mut g).len(), 1, "a friend may have opened their home since");

    household_glue::heard_friends_homes(&mut g.gui, &serde_json::json!({ "asked": [serial(0), serial(1)], "homes": [{ "serial": serial(1), "plot": "r0-32-0" }] }));
    household_glue::heard_friends_homes(&mut g.gui, &serde_json::json!({ "asked": [serial(99)], "homes": [{ "serial": serial(99), "plot": "r0-28-0" }] }));
    assert_eq!(g.gui.homes.household.friends_homes, std::collections::BTreeMap::from([("f01".to_string(), "r0-32-0".to_string())]), "and no pass I did not show");
    assert!(g.open_at(Some(in_p1()), 1).plots.contains("r0-32-0"));
    household_glue::heard_friends_homes(&mut g.gui, &serde_json::json!({ "asked": [serial(1)], "homes": [] }));
    assert!(g.gui.homes.household.friends_homes.is_empty(), "shut again");
    g.gui.chat.dm_store.as_ref().unwrap().remove_file_for_test();
}

/// A HOME I SHARE (joined-homes.md, section 5). The server stood me in Ada's home, whose permit it had just read: her home
/// is open to me and is one I share from the first frame, before any check was answered. When she takes the permit back,
/// what I built there is asked for once, by itself, though she still lets me walk in; and I wake at my own home again.
/// While she lets me build there by another permit, nothing is asked for.
#[test]
fn a_home_i_share_is_mine_to_wake_in_until_it_is_not() {
    let now = unix_now();
    let mut live = held("ada", "r0-32-0", &serial(1), now + 30 * DAY);
    live.permit.may = PermitMay::Live;
    let mut g = Game::at("r0-30-0");
    g.holding(vec![live.clone()]);
    g.gui.homes.wake.usual = Some("r0-32-0".into());
    let welcome = serde_json::json!({ "type": "game_welcome", "player_id": 3, "home_plot": { "id": "r0-30-0" }, "lives_in": "r0-32-0" });
    g.welcome(welcome.clone());
    assert!(g.open_at(Some(commons()), now).plots.contains("r0-32-0"), "open at once");
    assert_eq!(g.gui.homes.household.living, BTreeSet::from(["r0-32-0".to_string()]));

    // She takes it back, and lets me walk in from now on.
    let mut enter = held("ada", "r0-32-0", &serial(2), now + 30 * DAY);
    (enter.permit.may, enter.at) = (PermitMay::ComeIn, 2);
    g.gui.chat.dm_store.as_mut().unwrap().keep_permit(enter);
    assert_eq!(household_glue::held_rows(&g.gui).iter().map(|r| r.may).collect::<Vec<_>>(), [PermitMay::ComeIn], "the card shows what stands");
    let withdrawn = Judged { verdict: Verdict::Refused(Why::PermitWithdrawn), at: 0.0 };
    let asked = |g: &mut Game| {
        let mut asked = Vec::new();
        for _ in 0..3 {
            g.gui.homes.household.verdicts.insert(PermitKey::of(&live), withdrawn);
            g.frame(61.0);
            asked.extend(g.sent().into_iter().filter(|m| m["type"] == "game_things_home"));
        }
        asked
    };
    let wishes = asked(&mut g);
    assert_eq!(wishes.len(), 1, "asked for once: {wishes:?}");
    assert_eq!(wishes[0]["permit"]["serial"], serial(1), "with the permit by which I lived there");
    assert_eq!(g.gui.homes.wake.choose, Some(None), "I wake at my own home");

    // Another session, in which a third permit lets me build at hers.
    let mut build = held("ada", "r0-34-0", &serial(3), now + 30 * DAY);
    build.at = 3;
    g.gui.chat.dm_store.as_mut().unwrap().keep_permit(build);
    g.welcome(welcome);
    assert!(asked(&mut g).is_empty(), "what I built there may stay");
    g.gui.chat.dm_store.as_ref().unwrap().remove_file_for_test();
}

/// WHAT I BUILT THERE COMES HOME: what it was made of goes into my own home's storage, once, the server is told which pieces
/// I have, and I am told. A piece this game cannot price is left with the server. That I had built nothing is said only
/// to somebody who pressed the button. While I look round a copy of a home nothing is put into it, and the server, told
/// nothing, keeps it for me.
#[test]
fn what_i_built_at_a_shared_home_comes_home() {
    let mut g = Game::at("r0-30-0");
    let piece = |id: u64, blueprint: &str| serde_json::json!({ "piece_id": id, "blueprint_id": blueprint });
    let came = |pieces: Vec<serde_json::Value>| serde_json::json!({ "type": "game_things_home", "plot": "r0-32-0", "pieces": pieces });
    let planks = |g: &Game| storage_counts(&g.world, &g.gui.build.placed_items).get("wood_plank_0").copied().unwrap_or(0);
    assert!(g.hear_json(came(vec![piece(7, "wood_foundation"), piece(8, "wood_wall"), piece(9, "of_another_game")])));
    assert_eq!(planks(&g), 8 + 6, "a foundation and a wall");
    let told = g.sent();
    assert_eq!((told.len(), &told[0]["got"]), (1, &serde_json::json!([7, 8])), "{told:?}");
    assert!(g.gui.shell.pending_notices.iter().any(|n| n.starts_with("What you built at 1 Street 17 came home with you.")), "{:?}", g.gui.shell.pending_notices);

    g.gui.homes.household.line.clear();
    g.hear_json(came(Vec::new()));
    assert!(g.gui.homes.household.line.is_empty() && g.sent().is_empty(), "nobody asked");
    g.gui.homes.household.line = "Bringing home what you built at 1 Street 17...".into();
    g.hear_json(came(Vec::new()));
    assert_eq!(g.gui.homes.household.line, "You have built nothing at 1 Street 17.");

    g.gui.homes.look.now = crate::engine::home_look::tests::looking().homes.look.now.take();
    assert!(g.hear_json(came(vec![piece(10, "wood_wall")])));
    assert!(planks(&g) == 8 + 6 && g.sent().is_empty(), "given into the copy, where it would be lost");
    g.gui.homes.look.now = None;
    g.hear_json(came(vec![piece(10, "wood_wall")]));
    assert_eq!(planks(&g), 8 + 6 + 6, "it is there still when it is asked for again");
}

/// THE HOME BEHIND THAT SHARES A ROOM WITH MINE stands open to me, with no permit and nobody asked, wherever I am; and it is lit as my own
/// is while I am on either of our plots, and not from the street. No other home opens with it.
#[test]
fn the_home_i_share_a_room_with_is_open_to_me() {
    let mut g = Game::at("r0-32-0");
    let now = unix_now();
    let mine = g.gui.build.ship_structure.take().unwrap();
    let plot = mine.home_plot().unwrap().clone();
    let at = |x: f32, z: f32| Some(plot.home_to_ship(Vec3::new(x, 1.7, z)));
    let (street, garden, over_the_line) = (at(-3.0, 30.0), at(10.0, 20.0), at(38.0, 25.0));
    g.gui.build.ship_structure = Some(mine.clone());
    for spot in [street, garden, over_the_line, None] {
        let open = g.open_at(spot, now);
        assert!(open.plots.is_empty() && open.lit.is_none(), "two homes are two homes until a room joins them");
    }

    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let rooms = humanity_ship::joined::Joined::load(&data).expect("data/homes/joined.ron");
    let mut design = mine.home_design().unwrap();
    humanity_ship::joined::build(&mut design, &mut Default::default(), rooms.room_for(2).unwrap()).unwrap();
    g.gui.build.ship_structure = Some(mine.ship_file().assemble(design, "r0-32-0").unwrap());
    let theirs = "r0-33-0".to_string();
    for (spot, lit) in [(street, None), (garden, Some(&theirs)), (over_the_line, Some(&theirs)), (None, None)] {
        let open = g.open_at(spot, now);
        assert_eq!(open.plots, BTreeSet::from([theirs.clone()]), "at {spot:?}");
        assert_eq!(open.lit.as_ref(), lit, "at {spot:?}");
    }
}
