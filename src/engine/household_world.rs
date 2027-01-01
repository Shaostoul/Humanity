//! The household permits in the running world (ship homes increment 5b, lane 2A, 2026-10-12):
//! the plots this game may walk into, opened on the live ship every frame, and what the dev IPC
//! reports of the household. The permits themselves (giving, taking back, receiving, the checks
//! with the relay and their answers) are engine/household.rs, which works on the GUI's state and
//! is the GUI crate's; these work on the engine's (the camera, the door panels, the lights), so
//! they are the engine's. Split out in the crate split's rung 0, part B (2026-10-31): they were
//! the second half of engine/household.rs, the half that reached up into the engine.

use std::collections::BTreeSet;

use crate::engine::household::{friends, now_s, Standing};
use crate::gui::GuiState;
use crate::net::household::{self as hh, GivenPermit, HeldPermit, Verdict};
use crate::relay::storage::plot_owner_id;
use humanity_core::build_permission::PermitMay;

/// THE OPEN PLOTS NOW (plan 3.7; [`apply_open`]'s core, pure on its parts). Sets `household.usable`
/// (and `building`, those of them that may be built on, and `living`, those I share) from the permits `held` (works this session, not run out at `now_s`, a neighbour's plot of
/// `ship`), then `walkable` = usable, plus the nearest home open to friends, to everybody or to me after a knock ([`near_open`]), plus the
/// plot in whose house the player stands
/// (`standing`, ship metres; None while not aboard) when it was walkable already, plus the home behind that shares a
/// room with mine, and `lit` = the plot stood in when walkable. Standing somewhere never opens a plot that was shut, so nobody opens a home
/// by pressing against its door; a game restarted inside one is put at its own door on arrival
/// instead (engine/home_plot.rs `plan_welcome`). Returns what `ship.open` should be.
pub(crate) fn open_for(
    household: &mut hh::Household,
    held: &[HeldPermit],
    ship: &humanity_ship::ship_structure::ShipStructure,
    standing: Option<glam::Vec3>,
    now_s: u64,
) -> humanity_ship::ship_structure::OpenPlots {
    // Nothing held: nothing usable, and no set of the ship's plots built every frame for it.
    (household.usable, household.building, household.living) = if held.is_empty() {
        Default::default()
    } else {
        let neighbours: BTreeSet<&str> = ship.neighbour_plots().map(|p| p.id.as_str()).collect();
        let may = |may: PermitMay| household.usable_plots(held, may, |p| neighbours.contains(p), now_s);
        (may(PermitMay::ComeIn), may(PermitMay::Build), may(PermitMay::Live))
    };
    // Once a second is soon enough for a walk, and there may be 16,600 homes to look through.
    if standing.is_none() || household.near_looked_s != now_s {
        household.let_in_until.retain(|_, until| *until > now_s);
        household.near = standing.and_then(|p| near_open(household, ship, (p.x, p.z)));
        household.near_looked_s = now_s;
    }
    // One that shut to me since is not near.
    let near = household.near.take().filter(|id| lets_me_in(household, id));
    household.near = near;
    // Where the player stands matters only when something is or was open.
    // The home behind that shares a room with mine is open to me always, and lit while I am on either plot: the room is one, and
    // its other half is that home's (humanity_ship::joined).
    let joined = humanity_ship::joined::joined_with(ship);
    let others = !household.usable.is_empty() || household.near.is_some() || household.walkable.iter().any(|w| Some(w) != joined.as_ref());
    let here = standing.filter(|_| others).and_then(|p| crate::engine::home_plot::plot_ground_of(ship, p)).map(|p| p.id.clone());
    let mut walkable = household.usable.clone();
    walkable.extend(household.near.clone());
    // Nobody is walled in where a door shut behind them; out in the garden nobody is.
    let in_house = |h: &str| standing.and_then(|p| humanity_ship::neighbours::off_house(ship, h, (p.x, p.z))).is_none_or(|off| off == 0.0);
    if let Some(h) = here.as_ref().filter(|h| !walkable.contains(*h) && household.walkable.contains(*h) && in_house(h)) {
        walkable.insert(h.clone());
    }
    walkable.extend(joined.clone());
    let in_ours = standing.is_some_and(|p| humanity_ship::joined::on_the_pair(ship, (p.x, p.z)));
    household.lit = joined.filter(|_| in_ours).or(here).filter(|h| walkable.contains(h));
    household.walkable = walkable;
    humanity_ship::ship_structure::OpenPlots { plots: household.walkable.clone(), lit: household.lit.clone() }
}

/// How near a home open to friends, to everybody or after a knock has to be before it opens, metres: well before anybody is at its gate.
const NEAR_M: f32 = 30.0;
/// The one that is open stays so until another is nearer by this much, or it is this much farther than [`NEAR_M`]
/// away, metres: walking along the middle of a street must not open two in turn, and yet the gate across the street must open
/// before you are at it, and a street is 6 m wide (BUG-817: at 8 m it never did).
const KEEP_M: f32 = 1.5;

/// Whether the home on plot `id` is one that friends or everybody may come into, whose person let me in, or for which I hold a permit; and I
/// was not shown out of it.
fn lets_me_in(household: &hh::Household, id: &String) -> bool {
    let friends = || household.friends_homes.values().any(|h| h == id);
    let open = household.open_homes.contains(id) || friends() || household.let_in_until.contains_key(id) || household.usable.contains(id);
    open && !household.shown_out.contains(id)
}

/// The nearest home that friends or everybody may come into, or whose person let me in, for somebody at `at` (ship metres, x and z). One at a time
/// opens, however many there are: a home that is open is built in full, with its inside (`ShipStructure::open`), and
/// there may be thousands of them. Those of the permits I hold are open wherever I am, and may be the nearest too: its rooms are shown
/// (engine/shown_home.rs).
fn near_open(household: &hh::Household, ship: &humanity_ship::ship_structure::ShipStructure, at: (f32, f32)) -> Option<String> {
    if household.open_homes.is_empty() && household.friends_homes.is_empty() && household.let_in_until.is_empty() && household.usable.is_empty() {
        return None;
    }
    let far = |p: &humanity_ship::ship_structure::Plot| {
        let kept = if household.near.as_deref() == Some(p.id.as_str()) { KEEP_M } else { 0.0 };
        ship.off_plot(p, at).sqrt() - kept
    };
    // How far first: it costs less than whether one is open, and hardly any is near.
    let near = ship.plots.iter().map(|p| (far(p), p)).filter(|(d, p)| *d < NEAR_M && household.my_plot.as_ref() != Some(&p.id) && lets_me_in(household, &p.id));
    near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, p)| p.id.clone())
}

/// Make `ship.open` `want`; true when it changed. Compared with the LIVE ship each frame, so a ship
/// rebuilt since (which starts with nothing open) is opened again.
pub(crate) fn set_open(ship: &mut humanity_ship::ship_structure::ShipStructure, want: humanity_ship::ship_structure::OpenPlots) -> bool {
    if ship.open == want {
        return false;
    }
    ship.open = want;
    true
}

/// Once a frame (engine/shared_build.rs `tick`, joined or not): the plots this game may walk into
/// ([`open_for`]), from where the camera stands while aboard; when they changed, the ship takes
/// them and the colliders, doors and lights that read them are redone
/// (engine/home_meshes.rs `open_plots_changed`), and the homes round you drawn again when one opened that
/// stood as a copy (engine/surroundings.rs `draw_changed`).
pub(crate) fn apply_open(state: &mut crate::engine::state::EngineState) {
    let standing = crate::engine::home_plot::aboard(state).then_some(state.camera.position);
    let gs = &mut state.gui_state;
    let Some(ship) = gs.build.ship_structure.as_ref() else { return };
    let held: &[HeldPermit] = gs.chat.dm_store.as_ref().map_or(&[], |s| s.permits_held());
    let want = open_for(&mut gs.homes.household, held, ship, standing, now_s());
    let Some(ship) = gs.build.ship_structure.as_mut().filter(|s| s.open != want) else { return };
    let stood = |ship: &humanity_ship::ship_structure::ShipStructure| ship.standing_neighbours().iter().map(|p| p.id.clone()).collect::<Vec<_>>();
    let before = stood(ship);
    set_open(ship, want);
    // A home that was a copy until now is baked, or goes back to being one.
    if stood(ship) == before || crate::engine::surroundings::draw_changed(state) {
        crate::engine::home_meshes::open_plots_changed(state);
    } else {
        crate::engine::home_meshes::rebuild_homestead(state);
    }
}

// ── What the dev IPC reports (engine/ipc.rs, the recorder's `household`) ───────────────────────

/// The probe's `household` (engine/ipc.rs's recorder, done JSON; scripts/verify-copresence.js
/// --household reads it).
pub(crate) fn probe_json(state: &crate::engine::state::EngineState) -> serde_json::Value {
    let mut v = probe_core(&state.gui_state, &state.door_panels);
    v["signs"] = crate::engine::home_sign::near_you(state).into();
    v["shown_home"] = crate::engine::shown_home::probe_json(state);
    v
}

/// [`probe_json`] on its parts: `doors` are the door panels with their open fractions
/// (`EngineState::door_panels`). Fields:
/// - `me` (my full key), `me_did` (my id as the relay holds plots under it), `server` (the server's
///   own `did:hum:` this DM store holds), `my_plot` (this session's);
/// - `friends`: the card's "Your plot" rows, each with its permit's standing;
/// - `given` and `held`: every permit given and held on this server, `given` with its state as the
///   card reads it, `held` with what the relay said this session (`verdict`: works, checking,
///   later, refused, or null; `why` for refused);
/// - `open_homes`, `friends_homes` (whose, and where), `near` (the one of them that is open for this player) and `guests`
///   (who may come into my own home, as the server says);
/// - `usable`, `building` (those of them that may be built on), `living` (those I share), `walkable`, `lit`, `open_plots` (what the ship has open now) and `open_lights` (how
///   many lights the lit open plot adds);
/// - `mouths`: each neighbour plot's corridor door mouths, both ends (none where its front walk is a
///   path over open ground), with `others_only` (true:
///   shut to this player) and `open` (the doors' largest open fraction);
/// - `checks_waiting`, `sending`, `withdrawals_waiting` and `line`;
/// - `signs` ([`probe_json`] alone): how many boards stand at the gates of open houses near you.
pub(crate) fn probe_core(gs: &GuiState, doors: &[(humanity_ship::door_panels::PanelPlacement, f32)]) -> serde_json::Value {
    use serde_json::json;
    let store = gs.chat.dm_store.as_ref();
    let household = &gs.homes.household;
    let me = gs.profile.profile_public_key.as_str();
    let friend_rows: Vec<serde_json::Value> = friends(gs)
        .iter()
        .map(|r| {
            json!({
                "key": r.key,
                "name": r.name,
                "friend": r.friend,
                "blocked": r.blocked,
                "sealable": r.sealable,
                "permit": standing_json(&r.permit),
                "other_plots": r.other_plots,
            })
        })
        .collect();
    let given: Vec<serde_json::Value> = store
        .map(|s| {
            s.permits_given()
                .iter()
                .map(|g| {
                    let row = GivenPermit { state: household.given_state(g), ..g.clone() };
                    serde_json::to_value(row).unwrap_or_default()
                })
                .collect()
        })
        .unwrap_or_default();
    let held: Vec<serde_json::Value> = store
        .map(|s| {
            s.permits_held()
                .iter()
                .map(|h| {
                    let (verdict, why) = match household.verdict(h) {
                        None => (None, None),
                        Some(Verdict::Works) => (Some("works"), None),
                        Some(Verdict::Checking) => (Some("checking"), None),
                        Some(Verdict::Later) => (Some("later"), None),
                        Some(Verdict::Refused(w)) => (Some("refused"), Some(w.as_str())),
                    };
                    json!({
                        "from": h.from,
                        "plot": h.permit.plot,
                        "may": h.permit.may,
                        "serial": h.permit.serial,
                        "expiry": h.permit.expiry,
                        "at": h.at,
                        "verdict": verdict,
                        "why": why,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let ship = gs.build.ship_structure.as_ref();
    json!({
        "me": me,
        "me_did": (!me.is_empty()).then(|| plot_owner_id(me)),
        "server": store.and_then(|s| s.pass_server()),
        "my_plot": household.my_plot,
        "friends": friend_rows,
        "given": given,
        "held": held,
        "open_homes": household.open_homes,
        "friends_homes": household.friends_homes,
        "near": household.near,
        "guests": gs.homes.home_answer.as_ref().and_then(|a| a.guests),
        "usable": household.usable,
        "building": household.building,
        "living": household.living,
        "walkable": household.walkable,
        "lit": household.lit,
        "open_plots": ship.map(|s| s.open.plots.clone()).unwrap_or_default(),
        "open_lights": ship.map_or(0, |s| crate::engine::home_meshes::open_plot_lights(s).len()),
        "mouths": ship.map_or_else(|| json!({}), |s| mouths_json(s, doors)),
        "checks_waiting": household.asked.len(),
        "sending": household.on_their_way.len(),
        "withdrawals_waiting": store.map_or(0, |s| s.pending_withdrawals().len()),
        "line": household.line,
    })
}

/// A [`Standing`] as the probe writes it: `{"state": "stands", "expiry": ..., "days": ...}`.
fn standing_json(s: &Standing) -> serde_json::Value {
    use serde_json::json;
    match s {
        Standing::None => json!({ "state": "none" }),
        Standing::Sending { expiry } => json!({ "state": "sending", "expiry": expiry }),
        Standing::Stands { may, expiry, days } => json!({ "state": "stands", "may": may, "expiry": expiry, "days": days }),
        Standing::Unconfirmed { expiry } => json!({ "state": "unconfirmed", "expiry": expiry }),
        Standing::Refused { reason } => json!({ "state": "refused", "reason": reason }),
        Standing::RanOut { expiry } => json!({ "state": "ran_out", "expiry": expiry }),
        Standing::TakingBack { expiry } => json!({ "state": "taking_back", "expiry": expiry }),
        Standing::TakenBack { expiry } => json!({ "state": "taken_back", "expiry": expiry }),
    }
}

/// Each neighbour plot's corridor door mouths (`NeighbourView::mouths_by_plot`, both ends of its
/// corridor), keyed by plot: where the mouth is (its aperture's floor centre, ship metres), how many
/// door halves stand in it, whether they open only for the other players (`others_only`, null with
/// none), and how far open they are (the larger fraction). A plot whose front walk has no doors (a
/// path over open ground, `ship_structure::OpenGround`: every homestead's) is listed with none. The halves are found by where they stand
/// among the corridors' doors, which `ship_panel_placements` puts last but for those of the homes round the player.
fn mouths_json(ship: &humanity_ship::ship_structure::ShipStructure, doors: &[(humanity_ship::door_panels::PanelPlacement, f32)]) -> serde_json::Value {
    use humanity_ship::ship_structure::CorridorAxis;
    let view = humanity_ship::neighbours::neighbour_view(ship);
    let tail_len = humanity_ship::door_panels::neighbour_panel_placements(ship).len();
    let end = doors.len().saturating_sub(humanity_ship::door_panels::panels_of_homes_round(ship).len());
    let tail = &doors[end.saturating_sub(tail_len)..end];
    let mut out: std::collections::BTreeMap<String, Vec<serde_json::Value>> =
        view.neighbours.iter().filter(|n| n.tube.is_some()).map(|n| (n.plot.id.clone(), Vec::new())).collect();
    for (plot, m) in view.mouths_by_plot(ship) {
        let (x, z) = match m.axis {
            CorridorAxis::X => (m.plane, m.lat),
            CorridorAxis::Z => (m.lat, m.plane),
        };
        let in_mouth = |c: glam::Vec3| {
            let (along, across) = match m.axis {
                CorridorAxis::X => (c.x, c.z),
                CorridorAxis::Z => (c.z, c.x),
            };
            (along - m.plane).abs() < 0.05 && (across - m.lat).abs() <= m.door.0 * 0.5 + 0.01 && (c.y - m.floor_y).abs() < 0.05
        };
        let halves: Vec<&(humanity_ship::door_panels::PanelPlacement, f32)> = tail.iter().filter(|(p, _)| in_mouth(p.center)).collect();
        let others_only = (!halves.is_empty()).then(|| halves.iter().all(|(p, _)| p.others_only));
        let open = halves.iter().map(|(_, f)| *f).fold(0.0f32, f32::max);
        out.entry(plot.to_string()).or_default().push(serde_json::json!({
            "at": [x, m.floor_y, z],
            "doors": halves.len(),
            "others_only": others_only,
            "open": open,
        }));
    }
    serde_json::to_value(out).unwrap_or_default()
}
