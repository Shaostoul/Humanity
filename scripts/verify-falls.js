#!/usr/bin/env node
// PARKED (2026-12-18). Its legs aboard walk the two-storey homestead of the 55 x 89 m acre, which
// went with the seed ship on the operator's yes of 2026-12-18 ("Yes, delete them"), so after the
// freshness gate the rig refuses with scripts/lib/falls-judge.js PARKED and boots nothing, until
// the ring has a home to stage them in (that file's note says what re-staging needs; the planet
// legs need none of it). --dry-verdict still judges a saved run. What follows is the rig as staged.
//
// verify-falls: proves in the RUNNING game that falls hurt the player the way the code and
// data/medical/falls.ron say (2026-10-20, `just verify-falls`).
//
// Falls shipped in v0.1527.0 (crates/humanity-systems/src/falls.rs) with unit tests over the walk, the watch and
// the body pass, and nothing that looked at the game: `player_landed` logged nothing and no probe
// said what health or wounds the player had, so a landing that never reached the body would have
// left everything green. This boots the release binary in its own portable rig (.probe-rig/falls,
// background, never focused, silent, no server), enters the world through the dev autopilot (the
// rig's own home, aboard the homestead), places a 3 m deck in the greenhouse with the build
// editor's console, and walks the player off its edge, the way a player does, by holding the
// forward key (the showcase `hold` verb, the controller's own action path): once in Forgiving, once
// in Realistic. It walks the player down the homestead's stairs (every riser a step, no fall), and
// climbs the homestead's ladder by holding Space and steps off its top through the hatch onto the
// upper floor (the gate must let a climber through, and nothing may hurt). Then it PLACES the player
// at the deck's height beside it and lets them fall: a teleport's drop, which must hurt nobody. And
// the first look after world entry must show no landing reached the body getting there. Then the
// planet legs (below). scripts/lib/falls-judge.js judges it all against falls.ron, read by its own
// code.
//
// THE UPPER FLOOR (ship homes increment 7, 2026-10-21; docs/design/homestead-upper-floor.md, its
// "As built" section, and docs/design/ship-homes-increment-7-plan.md, decision 10). Until then the
// homestead had nothing at 3 m but the top step of stairs-1 and the top of ladder-1, so the walks
// went up the stairs and off their top (a 3 m drop, 7.67 m/s) and the ladder leg let go at the top
// and stepped back off it (3.2 m, 7.92 m/s). Increment 7 gave the homestead an upper floor: the
// stairs (now 16 risers of 187.5 mm, along the hall's north wall) lead onto it, the ladder climbs
// into a guarded hatch with a gate, and no unguarded 3 m edge is left in the home by design. So:
//   - The walks off a raised floor go off a DECK THE RIG PLACES FOR ITSELF: the build editor's
//     console line `add_structure deck x y z 0` through the showcase `console` verb (engine/ipc.rs
//     `console_this_session`: the live home for this session only, never written to the data
//     files the rig's data junction shares with the tree, nor to a save), its top at the upper
//     floor's height (3.0 m), in the middle of the home's largest room open to the roof (the
//     greenhouse, 6 m to its glass), the player stood on it 1 m from its south edge facing south.
//     scripts/lib/falls-judge.js `pickAboardDeck` finds the place from the tree; the rig refuses
//     when there is none. The console's answer is in the manifest (`deck_console`), and the deck is
//     taken away again (`rm_structure`) after the legs aboard. Placing the player ON the deck works
//     since lane M: every placement stands on the floor it put the feet on (engine/footing.rs
//     `Footing::reseat`, `CameraController::placed_since_walk`).
//   - The ladder leg CLIMBS THROUGH THE HATCH: stood in the hatch's hole facing ladder-1, Space held
//     to the top, then forward held off the top across the gate (engine/footing.rs `ladder_gates`,
//     open only to a body ON the ladder) onto the upper floor. It must end standing on that floor,
//     and nothing may land harder than the 0.2 m step from the top rung's hold down onto the floor
//     (the walk hands that one to the body at 1.98 m/s, which cannot hurt): no wound, no health.
//   - The stairs-down leg stays: 16 risers, every one a step.
//   - The placement leg drops from the deck's height beside the deck.
// (RED and GREEN for this increment: the bottom of this header.)
//
// THE FRAME RATE MOVES THE DROP (found on the stairs walk of 2026-10-20). A tread was 0.26 m and
// the walk 5 m/s, so at frames over about
// 50 ms (a machine busy with a build) the walk can skip the top tread and leave from the one below
// it: the first real run's Realistic walk fell 2.79 m, not 3.00 (7.39 m/s, a sprain and 8.17
// health, not 9.68). That is the game, not the rig, so the judge works out what falls.ron says
// from the drop the camera actually made, after checking the game's landing speed agrees with it.
//
// WHAT THE GAME REPORTS (src/engine/body_probe.rs): the recorder (debug/remote_players_request.json)
// writes health per frame, and in its done JSON the home session's vitals (health, wounds by id
// and name) and a `falls` block (landings handed to the body, the last one's speed, the mode,
// gravity, flight, aboard). The showcase `illness` verb sets Settings > Gameplay > Illness and
// injury as its radio does. The game.log's "[Falls]" lines (crates/humanity-systems/src/falls.rs player_landed)
// are kept in the manifest.
//
// ON A PLANET'S GROUND (the second increment, 2026-10-20). A planet has its own walk
// (`surface_move::radial_step`, which lib.rs hands to the body through
// `CameraController::surface_step` right after `state.on_ground_planet = vs.grounded;`), its own
// gravity (the body's data file) and its own exemptions (dev flight, the flight band, water, a
// camera park's pin), and nothing aboard touches any of them. So after the legs aboard the rig
// parks over open Sahara sand at 23.5 N, 13.08 E (the probe sweep's walk vantage,
// planet-open-noon-walk: flat, dry, nothing built, reachable on foot), lets the ground stream in,
// stands the player on it on foot (`stand`, `walk`), and twice holds Space and lets go: on a
// planet Space is a climb at walking speed, so the body rises about 2.6 m (the climb and its
// coast) and falls back. Forgiving must hurt nobody; Realistic must give what falls.ron says of
// the landing, at the gravity the planet walk itself pulled with (the `falls` block reports it on
// a planet, and the judge checks it against data/planets/earth.ron). Last the player is PLACED
// 3 m over the ground (`stand`) and must not be hurt. The height is the eye's distance from the
// planet's centre (`planet_r`, every recorder frame), not the camera's y. The climb is the walk's
// own speed, limp included: the sprained and broken ankles the legs aboard leave climb at 1.5 m/s,
// not 5 (the first run with the hold timed for 5 m/s rose 0.7 m), so the rig reads the rate the
// game reports (`falls.climb_m_s`) and holds Space as long as that needs (1.68 s).
//
// THE DECK (2026-10-20, the third increment). The brief for the planet legs was a deck of known
// height built on the ground with the dev `build` verb, walked off, and it could not be done then:
// the planet walk did not stand on built pieces (its floor was the terrain alone; built pieces
// only stopped a step sideways, `planet_build::collide_on_site`). Tried in the running game that
// day, `build` stood up four wood walls and a Wood Roof 40 m east of the legs' spot ("5 of 5
// pieces stood up"), and the eye put at standing height over the roof's top (3.11 m over the
// ground) came to rest 0.03 m BELOW the ground's standing height beside the hut: straight through
// the roof to the ground inside. The walk's floor is now the higher of the terrain and the top of
// a built piece under the body within a step up of its feet (`planet_build::built_floor_radius`,
// `surface_move::walk_rest`), and the planet_deck_fall leg, the last, holds it to that: `build`
// puts up a Wood Roof on three Wood Walls (3.2 m, open to the south: scripts/lib/falls-judge.js
// DECK, its sizes read from data/blueprints/basic.ron) 40 m east of the spot, `stand` puts the
// eye 0.3 m over standing height on the roof 1 m from its south edge, facing south, and forward
// is held, at the walk speed the game reports, to the edge and 1.5 m past it. The eye must stand
// on the roof (`stood_on_deck`: the deck's height over the sand it comes to rest on), and the
// landing must reach the body at the speed of that drop with what falls.ron says of it in
// Realistic (a 3.15 m drop lands at about 7.8 m/s, a hair either side of the Broken Ankle's
// 7.73 m/s, so the judge works the wound out from the game's own landing, as for every leg).
// RED FIRST (2026-10-20), a build of this tree with lib.rs passing no built floor (the walk as
// it was), the rig said (exit 2):
//   FAIL  planet_deck_fall.stood_on_deck   before walking off, the eye stood -0.01 m over the ground
//         it came to rest on (the deck is 3.20 m, at most 0.3 off): the walk did not stand on the
//         built deck, it went through it to the ground (the planet walk's floor:
//         planet_build::built_floor_radius, surface_move::walk_rest)
//   FAIL  planet_deck_fall.dropped         the eye fell 0.00 m (from r 6371692.40 to 6371692.40)
//   RESULT: FAIL  80/82 passed
// The game.log said "Showcase: build -> 4 of 4 pieces stood up", so the deck was there; every other
// leg passed (tests/fixtures/falls/red-deck-floor-disabled.json). With the floor, this tree's
// build, 88/88: the eye stood 3.12 m over the sand it later came to rest on (the deck's 3.20 m,
// less the sand's 0.05 m clearance and the ground between), walked off the edge, fell 3.12 m, and
// one landing reached the body at 7.67 m/s (the drop says 7.82, the integrator's 2%): a Sprained
// Ankle in Realistic (falls.ron's broken ankle starts at 7.73) and 9.70 health, falling 0.03 s
// after the eye landed (tests/fixtures/falls/green-with-deck.json).
//
// THE RIG QUIRK THIS FOUND AND FIXED. A camera park pins the eye (`probe_hold`) until movement
// input arrives; a person's key press lets go of it, and the rig's `hold` did not. The pin is one
// of surface_step's exemptions, so every fall a rig made after a park was exempt. Seen in the
// running game (2026-10-20, the build before the fix): `probe_hold` true before and after the held
// Space on both planet fall legs, the climb's landing (3.5 m/s) never handed to the body, and the
// rig said FAIL on planet_forgiving_fall.park_released, planet_realistic_fall.park_released and
// planet_placed_drop.park_released (tests/fixtures/falls/red-park-held.json). On a planet the pin
// did NOT stop the walk moving the body (the frame lock moves the body by its anchor, which the
// pin does not hold): it only made the falls exempt. Both key paths now go through
// engine::input::apply_game_action (src/engine/rig_walk.rs tests it, and that lib.rs's keyboard
// arm and `hold_keys` both call it).
//
// A REQUEST LOST MID-WRITE. One run's planet Forgiving leg ran in Realistic: its `illness` request
// was read while the rig was still writing it, empty, and deleted (game.log had no "Showcase:
// illness" line). The rig now writes every request to a side name and renames it into place
// (scripts/lib/write-request.js, the one writer every rig shares), and
// the game leaves an empty showcase request for the next frame (engine/ipc.rs take_request_text).
//
// RED FIRST ON A PLANET (2026-10-20). Run against a build with lib.rs's `surface_step` call (the
// planet hand-off) commented out, the quirk fixed: the eye rose 2.60 m and 2.63 m on Space and
// fell back on Earth's 9.81 m/s^2, and the rig said (exit 2):
//   FAIL  planet_forgiving_fall.landing_handed 0 landings reached the body for a 2.60 m drop
//         (expected exactly 1). The planet walk's landing never got to player_landed: the lib.rs
//         hand-off after radial_step (CameraController::surface_step), an exemption left on (dev
//         flight, the flight band, the camera park, water), or radial_step reporting no impact
//   FAIL  planet_realistic_fall.landing_handed (the same, 2.63 m)
//   FAIL  planet_realistic_fall.wound      read at 7.19 m/s falls.ron gives Sprained Ankle
//                                          (sprained_ankle); the body has no wound
//   FAIL  planet_realistic_fall.health     health 78.81 -> 78.81, took -0.00; falls.ron at 7.19
//                                          m/s takes 7.04 (tolerance 0.5)
//   RESULT: FAIL  60/64 passed
// With it back, 69/69 (76/76 once the stairs-down leg was added): both planet landings reached the
// body at about 7.0 m/s, Forgiving took nothing, Realistic sprained the (already sprained) ankle
// again and took 6.2 health. The red run is tests/fixtures/falls/red-surface-step-removed.json.
//
// THE PLANET LANDING READS ABOUT 2% SLOW. The game's planet landing was 7.03 m/s where the eye's
// own 2.62 m drop at 9.81 gives 7.17: the planet walk integrates a fall frame by frame (v then r,
// surface_walk::vertical_step), which loses speed in proportion to the frame (20 frames of 33 ms
// fall: sqrt(20/21) = 0.976, measured 0.979), and `falls::landing_speed` corrects only the last
// frame. Inside the judge's 3% at 30 frames a second; at 54 ms frames it would be about 4% and
// `landing_speed` would fail. Not fixed here (it is the planet walk's integrator).
//
// DOWN THE STAIRS (BUG-208, 2026-10-20). Before BUG-208 nothing in the aboard walk followed the
// floor down, so walking DOWN the homestead's stairs flew off the top tread and landed at the
// bottom from 3.0 m at 7.67 m/s, a sprained ankle in Realistic, and no leg here walked down
// stairs. The realistic_stairs_down leg (right after the Forgiving walk, so the body walks at the
// full 5 m/s) walks up to one of the top treads (watched, not timed), is turned round there by a
// placement onto the top tread, and walks down the whole flight: no landing may reach the body.
// Red first (2026-10-20), on main with BUG-208's step down taken out (camera.rs's "Down a step,
// or off an edge" block disabled), the rig said (exit 2):
//   FAIL  realistic_stairs_down.no_landing a landing reached the body (1 -> 2, the last at 7.67
//         m/s) walking DOWN the stairs: the walk left a tread instead of stepping down it (a 3.00 m
//         flight lands at 7.67 m/s if it is all one fall). The aboard walk's step down (BUG-208,
//         renderer/camera.rs, STEP_DOWN_M)
//   FAIL  realistic_stairs_down.no_wound   new wound(s) sprained_ankle from walking down stairs
//   FAIL  realistic_stairs_down.health     health 100.00 -> 90.32
//   RESULT: FAIL  73/76 passed
// (tests/fixtures/falls/red-stairs-down-before-bug208.json). With the step down back, 76/76: the
// eye walked down all 3.00 m of the stairs, no landing reached the body, no wound, health 100 to
// 100 (tests/fixtures/falls/green-with-planet.json, every leg of the rig).
//
// RED FIRST (2026-10-20). This rig was run against a build with lib.rs's hand-off commented out
// (the `take_landing` -> `falls::player_landed` block after `death_pack::frame`), the state in
// which every unit test of falls stays green. In the running game the camera fell 3.00 m off the
// stairs and 3.20 m off the ladder and the body never moved; the rig said (exit 2):
//   FAIL  forgiving_walk.landing_handed    0 landings reached the body for a 3.00 m drop (expected
//         exactly 1). The walk's landing never got to player_landed: the lib.rs hand-off
//         (take_landing -> falls::player_landed), FallWatch treating the walk as a placement, or
//         the walk reporting no impact
//   FAIL  realistic_walk.landing_handed    (the same)
//   FAIL  realistic_walk.wound             read at 7.67 m/s falls.ron gives Sprained Ankle
//                                          (sprained_ankle); the body has no wound
//   FAIL  realistic_walk.health            health 100.00 -> 100.00, took 0.00; falls.ron at 7.67
//                                          m/s takes 9.68 (tolerance 0.5)
//   FAIL  realistic_ladder.landing_handed  0 landings reached the body for a 3.20 m drop ...
//   FAIL  realistic_ladder.wound           read at 7.92 m/s falls.ron gives Broken Ankle
//                                          (broken_ankle); the body has no wound
//   FAIL  realistic_ladder.health          health 100.00 -> 100.00, took 0.00; falls.ron at 7.92
//                                          m/s takes 11.51 (tolerance 0.5)
//   RESULT: FAIL  25/32 passed
// With the hand-off back the same rig passed 40/40. Both runs are kept, trimmed, as
// tests/fixtures/falls/red-hand-off-removed.json and green.json, and scripts/tests/
// falls-judge.test.js holds the judge to them.
//
// RED FIRST ON THE UPPER FLOOR (2026-10-21). Run against a build of this tree with the ladder
// hatch's gate shut to a body ON the ladder too (engine/footing.rs `shut_gates` extending
// `ladder_gates` whatever `on_ladder` said) and with this rig's deck line not sent (`deckSaid =
// null`), the rig said (exit 2):
//   FAIL  deck_placed                      the console answered "(nothing)" to "add_structure deck
//         32.5 2.8 62 0": the deck was not placed (engine/ipc.rs console_this_session, ...)
//   FAIL  forgiving_walk.stood_on_deck     before walking off, the eye stood 0.00 m over the floor it
//         came to rest on (the deck is 3.00 m, at most 0.3 off): the body was not standing on the
//         deck the rig placed (...)
//   FAIL  forgiving_walk.dropped           the eye fell 0.00 m (from y 1.70 to 1.70), starting at
//         (32.50, 1.70, 63.00) for (32.50, 4.70, 63.00): under 2.50 m, so the walk never went off
//         the deck from standing on it (...)
//   FAIL  realistic_walk.stood_on_deck     (the same)
//   FAIL  realistic_walk.dropped           (the same)
//   FAIL  realistic_ladder.on_upper_floor  it ended hanging at the ladder's top over the hatch at
//         (33.00, 4.90, 27.62): the gate across the ladder's top did not let the climber through
//         onto the floor (engine/footing.rs ladder_gates; shut_gates leaves it out only for a body
//         on the ladder)
//   RESULT: FAIL  71/77 passed
// The stairs-down leg passed there too (16 risers, 3.00 m, no landing). The run, trimmed, is
// tests/fixtures/falls/red-gate-shut-no-deck.json.
// GREEN, this tree's build, 88/88 (tests/fixtures/falls/green-upper-floor.json): the console said
// "added structure #8 (deck) at (32.5,2.8,62) yaw 0"; off the deck both walks stood 3.00 m over the
// greenhouse floor, fell 3.00 m and landed at 7.67 m/s (Forgiving: no wound, no health; Realistic:
// a Sprained Ankle and 9.68 health, the health falling on the landing frame); down the stairs from
// the top tread 3.00 m and no landing; up the ladder to the top rung's hold (eye 4.90), then across
// the gate onto the lift lobby's floor, ending standing at (32.98, 4.70, 29.89) with one landing at
// 1.98 m/s (the 0.20 m step from the hold, which cannot hurt) and no wound; the placement beside the
// deck fell 2.97 m and reached no body; "removed structure #8" after. The planet legs as before.
//
// ONE GPU (CLAUDE.md): waits (bounded, --wait-min, 60 by default) while another HumanityOS.exe
// runs, the operator's own game included, or another rig holds the machine-wide boot lock, and
// refuses if it is still up; never sets the take-focus env var.
//
// Usage:
//   node scripts/verify-falls.js [--exe PATH] [--keep-open] [--timeout-min N] [--wait-min N]
//                                [--allow-other-build "<reason>"]
// --wait-min: how long to wait for another HumanityOS (another session's rig) to close before
// refusing, minutes (default 60, lib/machine-guard.js WAIT_MIN_DEFAULT).
//   node scripts/verify-falls.js --dry-verdict <manifest.json>   re-judge, nothing booted
// Exit 0 = every check passed. 1 = refused (nothing booted). 2 = a check failed, a panic, or a
// data file served from the copy built into the exe (BUILT-IN DATA).
//
// THE BINARY (BUG-133): the exe must be this tree's build (the freshness gate,
// scripts/check-fresh-exe.js), or another build on purpose with --allow-other-build "<why>",
// recorded in the manifest as other_build. The copy in the rig must be byte-identical to what the
// gate judged, and the game starts through lib/game-launch.js spawnGame (the copy checked again
// right before it spawns, HUMANITY_NO_HANDOFF=1, the sandbox's settings pinned).

"use strict";

const fs = require("fs");
const path = require("path");
const PLAT = require("./lib/platform.js");
const { execSync } = require("child_process");
const MG = require("./lib/machine-guard.js");
// What this rig needs from the machine (2026-10-22): its checks are about behaviour, so while one
// of the operator's GPU-heavy programs runs it boots its game in LOW IMPACT beside it rather than
// wait (--low-impact asks for it anyway; --full-graphics waits for his program instead).
const RN = require("./lib/rig-needs.js");
const DXC = require("./lib/dxc-dlls.js");
const { runFreshGate, requireBootCopy, bootRecord, otherBuildNotice } = require("./lib/src-fingerprint.js");
const GL = require("./lib/game-launch.js");
const FJ = require("./lib/falls-judge.js");
const WR = require("./lib/write-request.js");

const REPO = path.resolve(__dirname, "..");
const args = process.argv.slice(2);
const opt = (name, def) => {
  const i = args.indexOf(name);
  return i >= 0 && args[i + 1] ? args[i + 1] : def;
};
const EXE = path.resolve(opt("--exe", PLAT.builtExe(REPO)));
const KEEP_OPEN = args.includes("--keep-open");
const DRY = opt("--dry-verdict", null);
const TIMEOUT_MS = Number(opt("--timeout-min", "10")) * 60 * 1000;

const RIG = path.join(REPO, ".probe-rig", "falls");
const DEBUG = path.join(RIG, "debug");
const LOG = path.join(RIG, "logs", "game.log");

/** The deck walks aboard (ship homes increment 7): forward is held long enough to walk the deck's
 *  `edge_m` to its edge and its `walk_on_m` past it at the walk speed the game reports
 *  (`falls.climb_m_s`, never more than the walk's), and each walk is recorded that long and this
 *  much more: the 3 m fall's 0.8 s and a few seconds for the body pass to take the landing. */
const DECK_WALK_RECORD_AFTER_S = 4;
/** How long the placement's drop is recorded, seconds. */
const DROP_RECORD_S = 4;
/** The stairs-down leg (BUG-208): forward held first this long from the foot (about halfway up
 *  at the walk's 5 m/s), then in short pulses until the body stands within STOP_BELOW_TOP_M of the
 *  top, which a placement can step it up from onto the top tread (the floor sampler's step up is
 *  0.6 m, engine/footing.rs STEP_UP_M). */
const UP_FIRST_S = 0.55;
const UP_PULSE_S = 0.05;
const STOP_BELOW_TOP_M = 0.5;
/** Then forward held this long from the top tread, facing down: past the stairs' foot at 5 m/s. */
const DOWN_HOLD_S = 1.0;
const DOWN_RECORD_S = 5;
/** The ladder leg (through the hatch, ship homes increment 7): Space held this long climbs the
 *  3.2 m to the top at the climb's 3 m/s (the controller's speed times 0.6, which no limp slows)
 *  and waits there; then, after LADDER_TOP_S, forward is held long enough to walk the hatch's
 *  `walk_m` (from the stand, over the ladder's top, across the gate and out of its reach onto the
 *  floor) at the walk speed the game reports, LADDER_WALK_SPARE_M more; recorded LADDER_AFTER_S
 *  past that. */
const LADDER_CLIMB_S = 1.8;
const LADDER_TOP_S = 0.3;
const LADDER_WALK_SPARE_M = 0.2;
const LADDER_AFTER_S = 3;
/** Eye height above the feet, metres (src/renderer/camera.rs, `eye_height`). */
const EYE_M = 1.7;
/** The planet legs (scripts/lib/falls-judge.js PLANET: open Sahara sand) climb this high, metres
 *  over the ground, and fall back: at Earth's 9.81 a 7.1 m/s landing, past falls.ron's sprain
 *  (6.26) and short of its broken ankle (7.73) in Realistic, under its first harm at 70% in
 *  Forgiving (4.97). */
const PLANET_RISE_M = 2.6;
/** The planet climb's thrust (crates/humanity-systems/src/surface_walk.rs `vertical_step`): it ramps to the climb rate at
 *  max(3 g, 20 m/s^2, rate / 1.5 s). */
const THRUST_ACCEL_G_MULT = 3.0;
const THRUST_ACCEL_MIN = 20.0;
const THRUST_RAMP_S = 1.5;
/**
 * How long to hold Space on a planet to rise `rise` metres. On a planet Space is a climb at the
 * walk's own speed (`surface_move::radial_step`'s walking branch), so the rate is whatever the
 * body walks at now: 5 m/s unhurt, 1.5 m/s with the sprained and broken ankles the legs aboard
 * leave (the game reports it, `falls.climb_m_s`). The thrust ramps to that rate, holds it, and when
 * the key comes up the body coasts up another v^2 / 2 g before it falls. Unhurt at 9.81 that is
 * 0.35 s for 2.6 m; with both ankles hurt, 1.68 s. A frame late letting go adds a few centimetres,
 * and the judge reads the drop the eye really made.
 */
function climbHoldS(rate, g, rise) {
  const a = Math.max(THRUST_ACCEL_G_MULT * g, THRUST_ACCEL_MIN, rate / THRUST_RAMP_S);
  const rampS = rate / a;
  const rampM = (rate * rate) / (2 * a);
  const coastM = (rate * rate) / (2 * g);
  return rampS + Math.max(0, rise - rampM - coastM) / rate;
}
/** How long each planet leg is recorded after Space goes down, seconds, beyond the hold: about
 *  1.5 s of coast and fall, most of a second for the settle glue to set the eye down, and the
 *  body pass. */
const PLANET_RECORD_AFTER_S = 4;
/** The planet placement: the eye put this many metres over its standing height, then let fall. */
const PLANET_PLACED_M = 3.0;
/** After the camera park, seconds for the ground under it to stream in before the stand (the
 *  probe sweep's own settle for this vantage). */
const PLANET_SETTLE_S = 10;
/** The deck leg (scripts/lib/falls-judge.js DECK): the eye is stood this much over standing height
 *  on the deck's roof, so it settles onto the roof (a placement: it hurts nobody) whatever the sand
 *  under the stand point does; forward is then held long enough to walk the metre to the deck's
 *  south edge and DECK_WALK_ON_M past it, at the walk speed the game reports. */
const DECK_GAP_M = 0.3;
const DECK_WALK_ON_M = 1.5;
const DECK_RECORD_AFTER_S = 4;

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const log = (m) => console.log(`[falls] ${m}`);
function refuse(lines) {
  console.error("");
  for (const l of lines) console.error(l);
  console.error("");
  process.exit(1);
}

function printVerdict(run, prefix) {
  const result = FJ.judgeFalls(run);
  console.log("");
  console.log("-".repeat(96));
  for (const [id, o] of Object.entries(result.observed)) {
    const wounds = (o.wounds_after || []).map((w) => `${w.name} (${w.id})`).join(", ") || "none";
    console.log(
      `${id.padEnd(22)} ${String(o.where).padEnd(8)} g ${fmt(o.gravity_m_s2)}  mode ${String(o.mode).padEnd(9)} health ${fmt(o.health_before)} -> ${fmt(o.health_after)}  ` +
        `drop ${fmt(o.drop_m)} m  landing ${o.landing_m_s === null ? "none handed to the body" : `${fmt(o.landing_m_s)} m/s`}  wounds ${wounds}`
    );
  }
  console.log("");
  const lines = FJ.verdictLines(result);
  lines[lines.length - 1] = prefix + lines[lines.length - 1];
  for (const l of lines) console.log(l);
  console.log("-".repeat(96));
  return result;
}
const fmt = (x) => (Number.isFinite(Number(x)) && x !== null ? Number(x).toFixed(2) : "(none)");

// ── --dry-verdict: the judge over a saved run, nothing booted ────────────────────────────────────
if (DRY) {
  const p = path.resolve(DRY);
  if (!fs.existsSync(p)) refuse([`--dry-verdict: no such manifest: ${p}`]);
  const run = JSON.parse(fs.readFileSync(p, "utf8"));
  if (run.other_build) console.log(otherBuildNotice(run.other_build));
  const result = printVerdict(run, "DRY VERDICT (nothing was booted): ");
  process.exit(result.ok ? 0 : 2);
}

// ── PARKED (2026-12-18) ──────────────────────────────────────────────────────────────────────────
// The acre its legs aboard were staged in went with the seed ship, and the rig waits to be
// re-staged on the generated ring (scripts/lib/falls-judge.js, its note and PARKED). The freshness
// gate first, so an exe that is not this tree's build is refused for that
// (scripts/tests/rig-boot.test.js), then the sentence, before the machine is planned or waited for,
// since nothing will boot.
if (FJ.PARKED) {
  if (!fs.existsSync(EXE)) refuse([`ERROR: exe not found: ${EXE}`, "  build one first: cargo build --features native --release"]);
  if (runFreshGate(EXE, args, { cwd: REPO }).status !== 0) refuse(["verify-falls: REFUSED - see the freshness failure above. Nothing was booted."]);
  refuse([FJ.PARKED]);
}

// ── refusals, before anything is touched ─────────────────────────────────────────────────────────
// ONE GPU, ONE INSTANCE (CLAUDE.md). Another session's rig is the common case, so the rig waits for
// it, bounded (lib/machine-guard.js `waitForFree`, games only: a build beside this rig only slows
// its frames, and the judge reads the drop each walk really made), and refuses if it is still up.
// Its own leftover copy (.probe-rig/falls) is never a reason to wait: setupRig kills it.
// The wait ends by taking the machine-wide boot lock (lib/boot-lock.js), and one that gives up is
// the one refusal every rig gives (exit 1, "the machine never went quiet in N min; nothing was
// booted"). --wait-min defaults to lib/machine-guard.js WAIT_MIN_DEFAULT (it was 20 here, 40
// elsewhere, until 2026-10-21).
const WAIT_MIN = Number(opt("--wait-min", String(MG.WAIT_MIN_DEFAULT)));
if (!(WAIT_MIN > 0)) refuse([`verify-falls: REFUSED - --wait-min must be a number of minutes above 0, got "${opt("--wait-min", "")}". Nothing was booted.`]);
// How this run boots: full graphics, or low impact beside the operator's program (lib/rig-needs.js).
const BOOT_PLAN = RN.planOrRefuse("verify-falls", { log });
const wait = MG.waitForFree({ own: { exe: path.join(RIG, PLAT.EXE_NAME), gameOnly: true, ...BOOT_PLAN.own }, label: "verify-falls", rig: "verify-falls", timeoutMs: WAIT_MIN * 60 * 1000 });
if (!wait.free) {
  MG.refuseBusy(wait, {
    rig: "verify-falls",
    hint: [
      `What to do: close it (${PLAT.killCommand("<pid>")}, then ${PLAT.killCommand("<pid>", { force: true })} if it is still there 15 s later), or wait for the`,
      "rig that started it, then run again (--wait-min N waits longer).",
    ],
  });
}
if (!fs.existsSync(EXE)) refuse([`ERROR: exe not found: ${EXE}`, "  build one first: cargo build --features native --release"]);
const FRESH = runFreshGate(EXE, args, { cwd: REPO });
if (FRESH.status !== 0) refuse(["verify-falls: REFUSED - see the freshness failure above. Nothing was booted."]);
const OTHER_BUILD = FRESH.other_build;
let DATA;
try {
  DATA = FJ.readTreeData(REPO);
} catch (e) {
  refuse([`verify-falls: REFUSED - the tree's data could not be read: ${e.message}`]);
}
if (!DATA.stairs) {
  refuse([
    "verify-falls: REFUSED - data/homes/homestead.ron has no Steps-shaped staircase to walk down.",
    "The stairs-down leg needs one; pick another raised floor and update this rig.",
  ]);
}
if (!DATA.deck || DATA.deck.why) {
  refuse([
    `verify-falls: REFUSED - the rig cannot place its deck aboard: ${DATA.deck ? DATA.deck.why : "no deck"}.`,
    "The walk legs step off a deck the rig places in the homestead's largest room open to the roof",
    "(scripts/lib/falls-judge.js pickAboardDeck); see why above, and move the deck or the room.",
  ]);
}
// The furniture (2026-11-14): the walk stops at every placed piece, so a piece in a leg's way
// refuses here, named, before a boot that would fail the leg for a reason nobody can read.
{
  const inTheWay = FJ.furnitureProblems(DATA);
  if (inTheWay.length) {
    refuse([
      "verify-falls: REFUSED - furniture stands in the legs' way (scripts/lib/falls-judge.js furnitureProblems):",
      ...inTheWay.map((p) => `  - ${p}`),
      "Move the piece (data/machines/home.ron) or the leg. Nothing was booted.",
    ]);
  }
}
// The manifest keeps the data the run was judged against, not the furniture's 300 footprints.
const { furniture: _furniture, ...DATA_KEPT } = DATA;

// ── the rig ──────────────────────────────────────────────────────────────────────────────────────
function ensureJunction(link, target) {
  try {
    const st = fs.lstatSync(link);
    if (st.isSymbolicLink() || st.isDirectory()) {
      try {
        if (fs.realpathSync(link).toLowerCase() === fs.realpathSync(target).toLowerCase()) return;
      } catch {}
      fs.rmSync(link, { recursive: true, force: true });
    }
  } catch {}
  fs.symlinkSync(target, link, "junction");
}
function killRigProcesses() {
  // Through lib/platform.js (2026-11-20): PowerShell's Get-Process on Windows, the process list elsewhere.
  PLAT.killByExe(path.join(RIG, PLAT.EXE_NAME));
}
function setupRig() {
  fs.mkdirSync(DEBUG, { recursive: true });
  fs.mkdirSync(path.join(RIG, "logs"), { recursive: true });
  // portable.txt keeps identity, config and saves inside the rig and lets the dev autopilot run;
  // no_focus.txt is the belt to the launch-focus inversion's braces.
  fs.writeFileSync(path.join(RIG, "portable.txt"), "verify-falls rig\n");
  fs.writeFileSync(path.join(RIG, "no_focus.txt"), "engine marker: boot background, never steal focus.\n");
  ensureJunction(path.join(RIG, "data"), path.join(REPO, "data"));
  ensureJunction(path.join(RIG, "assets"), path.join(REPO, "assets"));
  killRigProcesses();
  fs.copyFileSync(EXE, path.join(RIG, PLAT.EXE_NAME));
  requireBootCopy(path.join(RIG, PLAT.EXE_NAME), FRESH, "verify-falls");
  DXC.copyDxcDlls({ exe: EXE, repo: REPO, dest: RIG, log });
  for (const f of fs.readdirSync(DEBUG)) {
    if (/\.png$/.test(f) || /_done\.json$/.test(f) || WR.isRequestLeftover(f)) fs.unlinkSync(path.join(DEBUG, f));
  }
  if (fs.existsSync(LOG)) fs.truncateSync(LOG, 0);
}

/** A request file, written whole: to a side name first, then renamed into place, by the one
 *  writer every rig shares (scripts/lib/write-request.js; this rig's own copy moved there). The
 *  game polls for the file every frame and deletes it once read, so a plain write can be caught
 *  between creating the file and filling it: the game reads it empty, deletes it, and the request
 *  is lost with no error anywhere. That lost the planet Forgiving leg's `illness` verb on
 *  2026-10-20 (the game.log has no "Showcase: illness -> Forgiving" line, and the leg ran in
 *  Realistic). */
function req(name, body) {
  WR.writeRequest(path.join(DEBUG, name), body);
}
function clearDone(name) {
  const p = path.join(DEBUG, name);
  if (fs.existsSync(p)) fs.unlinkSync(p);
}
async function waitFile(name, timeoutMs, pollMs = 200) {
  const p = path.join(DEBUG, name);
  const t0 = Date.now();
  while (Date.now() - t0 < timeoutMs) {
    if (fs.existsSync(p)) {
      try {
        return JSON.parse(fs.readFileSync(p, "utf8"));
      } catch {}
    }
    await sleep(pollMs);
  }
  return null;
}
async function waitBoot(timeoutMs, game) {
  const t0 = Date.now();
  while (Date.now() - t0 < timeoutMs) {
    if (fs.existsSync(LOG)) {
      const txt = fs.readFileSync(LOG, "utf8");
      if (/PANIC/.test(txt)) throw new Error("PANIC during boot (see game.log)");
      if (/Cloud noise volumes generated|\[Boot\] first frame drawn/.test(txt)) return;
    }
    if (game.exited()) throw new Error(`before it finished booting, ${game.describe()}`);
    await sleep(1000);
  }
  throw new Error("the exe did not finish booting in time");
}
/** A showcase request, waited on until the game has taken it (one file: a second request written
 *  before the first is read would replace it). */
async function showcase(body) {
  const p = path.join(DEBUG, "showcase_request.json");
  const t0 = Date.now();
  while (fs.existsSync(p) && Date.now() - t0 < 10000) await sleep(50);
  req("showcase_request.json", body);
  while (fs.existsSync(p)) {
    if (Date.now() - t0 > 15000) throw new Error(`the game never took the showcase request ${JSON.stringify(body)}`);
    await sleep(50);
  }
}
/** One line of the build editor's console on the live home (the showcase `console` verb, engine/
 *  ipc.rs `console_this_session`: never written to a data file or a save), and its answer, read
 *  back from game.log's "Showcase: console <line> -> <answer>" (null when no such line comes). */
async function consoleLine(line) {
  const marker = `Showcase: console ${line} -> `;
  const seen = () => (fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8").split(/\r?\n/).filter((l) => l.includes(marker)).length : 0);
  const before = seen();
  await showcase({ console: line });
  const t0 = Date.now();
  while (Date.now() - t0 < 10000) {
    const lines = fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8").split(/\r?\n/).filter((l) => l.includes(marker)) : [];
    if (lines.length > before) {
      const l = lines[lines.length - 1];
      return l.slice(l.indexOf(marker) + marker.length).trim();
    }
    await sleep(100);
  }
  return null;
}
/** What the judge reads of a recorder answer (the rest is ship-homes evidence it does not need). */
function trim(done) {
  const hs = done.home_session || {};
  return {
    falls: done.falls || null,
    vitals: hs.vitals || null,
    home_box: hs.home && hs.home.box ? hs.home.box : null,
    // planet_r: on a planet's ground, the eye's distance from the body's centre (the height a
    // planet fall is read in; null aboard).
    frames: (done.frames || []).map((f) => ({ t: f.t, cam: f.cam, health: f.health, ...(f.planet_r !== undefined ? { planet_r: f.planet_r } : {}) })),
    camera_end: done.camera_end || null,
    notices: done.notices || [],
  };
}
async function startRecording(seconds) {
  clearDone("remote_players_done.json");
  req("remote_players_request.json", { seconds });
}
async function finishRecording(seconds, what) {
  const done = await waitFile("remote_players_done.json", seconds * 1000 + 30000);
  if (!done || done.ok !== true) throw new Error(`${what}: the recorder never answered (${JSON.stringify(done)})`);
  return trim(done);
}
async function snapshot(what) {
  await startRecording(0);
  return finishRecording(0, what);
}
const panicCount = () => (fs.existsSync(LOG) ? (fs.readFileSync(LOG, "utf8").match(/PANIC/g) || []).length : 0);
const fallLines = () =>
  fs.existsSync(LOG)
    ? fs
        .readFileSync(LOG, "utf8")
        .split(/\r?\n/)
        .filter((l) => l.includes("[Falls]"))
        .map((l) => l.trim())
    : [];

// ── the run ──────────────────────────────────────────────────────────────────────────────────────
const stamp = new Date().toISOString().replace(/[-:]/g, "").replace(/\..+/, "").replace("T", "-");
const OUT = path.join(RIG, "runs", stamp);

async function main() {
  setupRig();
  fs.mkdirSync(OUT, { recursive: true });
  const manifest = {
    kind: "verify-falls",
    stamp,
    exe: EXE,
    binary: bootRecord(FRESH, path.join(RIG, PLAT.EXE_NAME)),
    ...(OTHER_BUILD ? { other_build: OTHER_BUILD } : {}),
    data: DATA_KEPT,
    // Where the planet legs run: written before the boot, so a run that stopped before them is
    // judged as missing them (the judge requires the planet legs of any run that planned them).
    planet: DATA.planet,
    // Every leg this rig runs: the judge requires them all of a run that carries a plan.
    plan: FJ.ALL_LEGS,
    origin: null,
    // The build editor console's answers for the rig's deck aboard: placing it, taking it away.
    deck_console: null,
    deck_removed: null,
    legs: [],
    falls_log: [],
    panics: 0,
    builtin_data: [],
    error: null,
  };
  const save = () => fs.writeFileSync(path.join(OUT, "manifest.json"), JSON.stringify(manifest, null, 2));

  log(`launching ${path.basename(EXE)} in ${path.relative(REPO, RIG)}`);
  const game = GL.spawnGame(path.join(RIG, PLAT.EXE_NAME), [], {
    fresh: FRESH,
    rigName: "verify-falls",
    log,
    cwd: RIG,
    detached: true,
    stdio: "ignore",
    env: { ...process.env, HUMANITY_NO_FOCUS: "1" },
    lowImpact: BOOT_PLAN.lowImpact,
  });
  manifest.low_impact = RN.manifestRecord(BOOT_PLAN, null);
  const pid = game.child.pid;
  game.child.unref();
  let killed = false;
  const kill = () => {
    if (killed) return;
    killed = true;
    game.expectExit();
    try {
      PLAT.killTree(pid, { force: true });
    } catch {}
    killRigProcesses();
  };
  process.on("exit", () => {
    if (!KEEP_OPEN) kill();
  });
  const watchdog = setTimeout(() => {
    log(`TIMEOUT after ${TIMEOUT_MS / 60000} min: stopping the game`);
    manifest.error = "timeout";
    save();
    kill();
    process.exit(2);
  }, TIMEOUT_MS);

  try {
    log("waiting for boot...");
    await waitBoot(240000, game);
    log("entering world (autopilot)...");
    clearDone("autopilot_done.json");
    req("autopilot_request.json", {}); // no server_url: the pinned one (a dead loopback port) stands (BUG-160)
    const ap = await waitFile("autopilot_done.json", 240000);
    if (!ap || ap.ok !== true) throw new Error(`autopilot failed: ${JSON.stringify(ap)}`);
    // The home's walls, rooms and floors are built a few frames after world entry.
    await sleep(6000);

    // Where the home stands in the camera's frame: its box's corner (the plot's origin; on the
    // default plot p1, the ship's origin). The stairs are in home metres.
    const s0 = await snapshot("the first look");
    // Also the world-entry check: no landing may have reached the body getting here.
    manifest.entry = s0;
    const o = s0.home_box && Array.isArray(s0.home_box.min) ? s0.home_box.min.map(Number) : [0, 0, 0];
    manifest.origin = o;
    const at = (p) => [p[0] + o[0], p[1] + o[1], p[2] + o[2]];
    const camOf = (p, yaw) => `${p.map((v) => v.toFixed(3)).join(",")},${yaw.toFixed(4)},0`;
    const st = DATA.stairs;
    const foot = at(st.foot);
    const pose = (p) => camOf(p, st.yaw);
    const DK = DATA.deck;
    log(`home at (${o.join(", ")}); ${st.id} ${st.size[1]} m tall, from (${foot.map((v) => v.toFixed(2)).join(", ")}) facing up it`);
    save();

    // THE DECK (ship homes increment 7, decision 10): the walks off a raised floor go off a deck
    // the rig places for itself, with the build editor's console, for this session only (the
    // showcase `console` verb), in the middle of the home's largest room open to the roof, its top
    // at the upper floor's height. Taken away again after the legs aboard.
    log(`placing a ${DK.top_m} m deck in ${DK.room}: ${DK.console}`);
    const deckSaid = await consoleLine(DK.console);
    manifest.deck_console = { line: DK.console, said: deckSaid };
    save();
    log(`the console said: ${deckSaid === null ? "(nothing: no Showcase: console line in game.log)" : deckSaid}`);
    await sleep(1500); // the home rebuilt with the deck in it

    // Each deck walk: the mode, stood on the deck facing its edge, a look before, then forward held
    // at the walk speed the game reports while recording.
    const deckLeg = async (id, mode) => {
      const stand = at(DK.stand);
      await showcase({ illness: mode });
      await showcase({ walk: "1", cam: camOf(stand, DK.yaw) });
      await sleep(1500); // the placement settles; the watch resets on the first frame standing
      const before = await snapshot(`${id} (before)`);
      const rate = before.falls ? Number(before.falls.climb_m_s) : NaN;
      if (!(rate > 0.1)) throw new Error(`${id}: the game reports no walk speed (climb_m_s ${rate}): is the body overloaded?`);
      // climb_m_s is the walk's speed times a load's share of a jump, never more than the walk's,
      // so this hold walks at least as far as asked.
      const holdS = (DK.edge_m + DK.walk_on_m) / rate;
      const recordS = holdS + DECK_WALK_RECORD_AFTER_S;
      await startRecording(recordS);
      await sleep(300);
      await showcase({ hold: "forward", hold_s: holdS.toFixed(3) });
      const after = await finishRecording(recordS, `${id} (the walk off the deck)`);
      manifest.legs.push({ id, mode, kind: "deck", start: stand, deck_m: DK.top_m, walk_m_s: rate, hold_s: holdS, before, after });
      save();
      log(`${id}: health ${fmt(before.vitals && before.vitals.health)} -> ${fmt(after.vitals && after.vitals.health)}, landings ${before.falls && before.falls.landings} -> ${after.falls && after.falls.landings}`);
    };
    await deckLeg("forgiving_walk", "forgiving");

    // DOWN THE STAIRS (BUG-208), in Realistic, before anything has hurt the body (so it walks at
    // the full 5 m/s, the speed that used to fly off the top tread). Up from the foot to one of
    // the top treads (watched, not timed: a long frame walks further), turned round there by a
    // placement onto the top tread (the watch starts over once standing), then forward held down
    // the whole flight. Every riser must be a step down: no landing, no wound, no health lost.
    {
      const id = "realistic_stairs_down";
      const r = (st.rot_deg * Math.PI) / 180;
      const alongOf = (c) => (c[0] - o[0] - st.pos[0]) * Math.sin(r) + (c[2] - o[2] - st.pos[2]) * Math.cos(r);
      await showcase({ illness: "realistic" });
      await showcase({ walk: "1", cam: pose(foot) });
      await sleep(1500);
      await showcase({ hold: "forward", hold_s: String(UP_FIRST_S) });
      await sleep(UP_FIRST_S * 1000 + 500);
      for (let k = 0; ; k++) {
        const s = await snapshot(`${id} (going up)`);
        const c = s.camera_end && s.camera_end.pos;
        if (!Array.isArray(c)) throw new Error(`${id}: the recorder gave no camera position`);
        const ground = c[1] - o[1] - EYE_M;
        if (alongOf(c) > st.size[2] / 2) throw new Error(`${id}: walked past the top of the stairs while stopping on them (along ${alongOf(c).toFixed(2)} m)`);
        if (ground >= st.top_m - STOP_BELOW_TOP_M) {
          log(`${id}: standing ${ground.toFixed(2)} m up the stairs after ${k} pulse(s)`);
          break;
        }
        if (k >= 40) throw new Error(`${id}: still only ${ground.toFixed(2)} m up the stairs after ${k} pulses of forward`);
        await showcase({ hold: "forward", hold_s: String(UP_PULSE_S) });
        await sleep(350);
      }
      const top = at(st.top_tread_eye);
      await showcase({ walk: "1", cam: camOf(top, st.down_yaw) });
      await sleep(1500);
      const before = await snapshot(`${id} (before)`);
      await startRecording(DOWN_RECORD_S);
      await sleep(300);
      await showcase({ hold: "forward", hold_s: String(DOWN_HOLD_S) });
      const after = await finishRecording(DOWN_RECORD_S, `${id} (the walk down)`);
      manifest.legs.push({ id, mode: "realistic", kind: "stairs_down", start: top, before, after });
      save();
      log(`${id}: health ${fmt(before.vitals && before.vitals.health)} -> ${fmt(after.vitals && after.vitals.health)}, landings ${before.falls && before.falls.landings} -> ${after.falls && after.falls.landings}`);
    }
    await deckLeg("realistic_walk", "realistic");

    // THE LADDER THROUGH THE HATCH (ship homes increment 7): stood in the hatch's hole at the
    // ladder's foot facing it, Space held climbs to the top; then forward held steps off the top
    // across the hatch's gate (open to a body on the ladder) onto the upper floor.
    if (DATA.ladder && DATA.ladder.hatch) {
      const id = "realistic_ladder";
      const H = DATA.ladder.hatch;
      const stand = at(H.stand);
      await showcase({ illness: "realistic" });
      await showcase({ walk: "1", cam: camOf(stand, H.yaw) });
      await sleep(1500);
      const before = await snapshot(`${id} (before)`);
      const rate = before.falls ? Number(before.falls.climb_m_s) : NaN;
      if (!(rate > 0.1)) throw new Error(`${id}: the game reports no walk speed (climb_m_s ${rate}): is the body overloaded?`);
      const stepS = (H.walk_m + LADDER_WALK_SPARE_M) / rate;
      const recordS = LADDER_CLIMB_S + LADDER_TOP_S + stepS + LADDER_AFTER_S;
      await startRecording(recordS);
      await sleep(300);
      await showcase({ hold: "jump", hold_s: String(LADDER_CLIMB_S) });
      await sleep((LADDER_CLIMB_S + LADDER_TOP_S) * 1000);
      await showcase({ hold: "forward", hold_s: stepS.toFixed(3) });
      const after = await finishRecording(recordS, `${id} (the climb and the step onto the upper floor)`);
      manifest.legs.push({ id, mode: "realistic", kind: "ladder_hatch", start: stand, climb_s: LADDER_CLIMB_S, step_s: stepS, walk_m_s: rate, before, after });
      save();
      const end = after.frames.length ? after.frames[after.frames.length - 1].cam : null;
      log(`${id}: ended at ${end ? end.slice(0, 3).map((v) => Number(v).toFixed(2)).join(", ") : "(no frames)"}; health ${fmt(before.vitals && before.vitals.health)} -> ${fmt(after.vitals && after.vitals.health)}, landings ${before.falls && before.falls.landings} -> ${after.falls && after.falls.landings}`);
    } else {
      log("no ladder through a hatch in data/homes/homestead.ron: the ladder leg cannot run (the judge says so)");
    }

    // The placement: on the floor beside the deck, a look before, then PLACED at the height of the
    // eye on the deck and left to fall the same 3 m.
    {
      const id = "placed_drop";
      const low = at([DK.placed_eye[0], EYE_M, DK.placed_eye[2]]);
      await showcase({ illness: "realistic" });
      await showcase({ walk: "1", cam: camOf(low, DK.yaw) });
      await sleep(1500);
      const before = await snapshot(`${id} (before)`);
      await startRecording(DROP_RECORD_S);
      await sleep(300);
      const high = at(DK.placed_eye);
      await showcase({ walk: "1", cam: camOf(high, DK.yaw) });
      const after = await finishRecording(DROP_RECORD_S, `${id} (the drop)`);
      manifest.legs.push({ id, mode: "realistic", kind: "placement", start: high, before, after });
      save();
      log(`${id}: health ${fmt(before.vitals && before.vitals.health)} -> ${fmt(after.vitals && after.vitals.health)}, landings ${before.falls && before.falls.landings} -> ${after.falls && after.falls.landings}`);
    }

    // The deck away again, by the number the console gave it (the home as it was).
    {
      const n = deckSaid && (deckSaid.match(/^added structure #(\d+)/) || [])[1];
      if (n) {
        const said = await consoleLine(`rm_structure ${n}`);
        manifest.deck_removed = said;
        save();
        log(`the deck taken away: ${said === null ? "(no answer)" : said}`);
      }
    }

    // ── THE PLANET LEGS ── Parked over open Sahara sand (the camera park pins the eye there,
    // `probe_hold`), the ground left to stream in, then stood on it on foot (`stand`, `walk`).
    // Each fall leg stands the player afresh (a placement: the watch starts over once standing),
    // holds Space long enough to rise PLANET_RISE_M and lets the body fall back. The first held
    // key must let go of the park, as a person's does (engine/rig_walk.rs `hold`).
    {
      const P = DATA.planet;
      const at = `${P.lat},${P.lon}`;
      const stand = (h) => ({ stand: `0,${h.toFixed(2)},0,0,-5`, stand_at: at, walk: "1" });
      log(`planet: parking over ${P.body} at ${at} (the probe sweep's planet-open-noon-walk ground)`);
      clearDone("camera_done.json");
      req("camera_request.json", { body: P.body, lat: P.lat, lon: P.lon, altitude_km: P.park_altitude_km, look_offset_deg: 60 });
      const cam = await waitFile("camera_done.json", 60000);
      if (!cam || cam.ok !== true) throw new Error(`the planet park failed: ${JSON.stringify(cam)}`);
      await sleep(PLANET_SETTLE_S * 1000);
      await showcase(stand(EYE_M));
      await sleep(3000);
      const planetLeg = async (id, mode) => {
        await showcase({ illness: mode });
        await showcase(stand(EYE_M));
        await sleep(2000); // the stand settles; the watch starts over on the first frame standing
        const before = await snapshot(`${id} (before)`);
        const rate = before.falls ? Number(before.falls.climb_m_s) : NaN;
        const g = before.falls ? Number(before.falls.gravity_m_s2) : NaN;
        if (!(rate > 0.1) || !(g > 0)) {
          throw new Error(`${id}: the game reports no climb (climb_m_s ${rate}, gravity ${g}): is the build older than the planet legs, or is the body overloaded?`);
        }
        const holdS = climbHoldS(rate, g, PLANET_RISE_M);
        const recordS = holdS + PLANET_RECORD_AFTER_S;
        log(`${id}: climbing at ${rate.toFixed(2)} m/s, so Space is held ${holdS.toFixed(2)} s to rise about ${PLANET_RISE_M} m`);
        await startRecording(recordS);
        await sleep(300);
        await showcase({ hold: "jump", hold_s: holdS.toFixed(3) });
        const after = await finishRecording(recordS, `${id} (the climb and the fall)`);
        manifest.legs.push({ id, mode, kind: "planet_fall", body: P.body, climb_m_s: rate, hold_s: holdS, before, after });
        save();
        log(`${id}: health ${fmt(before.vitals && before.vitals.health)} -> ${fmt(after.vitals && after.vitals.health)}, landings ${before.falls && before.falls.landings} -> ${after.falls && after.falls.landings}, park ${before.falls && before.falls.probe_hold} -> ${after.falls && after.falls.probe_hold}`);
      };
      await planetLeg("planet_forgiving_fall", "forgiving");
      await planetLeg("planet_realistic_fall", "realistic");
      {
        const id = "planet_placed_drop";
        await showcase({ illness: "realistic" });
        await showcase(stand(EYE_M));
        await sleep(2000);
        const before = await snapshot(`${id} (before)`);
        await startRecording(DROP_RECORD_S);
        await sleep(300);
        await showcase(stand(EYE_M + PLANET_PLACED_M));
        const after = await finishRecording(DROP_RECORD_S, `${id} (the drop)`);
        manifest.legs.push({ id, mode: "realistic", kind: "planet_placement", body: P.body, placed_m: PLANET_PLACED_M, before, after });
        save();
        log(`${id}: health ${fmt(before.vitals && before.vitals.health)} -> ${fmt(after.vitals && after.vitals.health)}, landings ${before.falls && before.falls.landings} -> ${after.falls && after.falls.landings}`);
      }
      // THE DECK (2026-10-20): a Wood Roof on three Wood Walls built on the sand by the dev
      // `build` verb DECK.dx m east of the spot (open to the south), the player stood on its roof
      // 1 m from its south edge facing south, and forward held: off the edge, a 3.2 m fall. Last,
      // so nothing built stands where the legs before it ran.
      if (P.deck) {
        const id = "planet_deck_fall";
        const D = P.deck;
        await showcase({ illness: "realistic" });
        await showcase({ build: D.spec, build_at: at });
        await sleep(1000);
        await showcase({ stand: `${D.stand[0]},${(EYE_M + D.top_m + DECK_GAP_M).toFixed(2)},${D.stand[1]},${D.heading_deg},-5`, stand_at: at, walk: "1" });
        await sleep(3000); // settles onto the roof; the watch starts over on the first frame standing
        const before = await snapshot(`${id} (before)`);
        const rate = before.falls ? Number(before.falls.climb_m_s) : NaN;
        if (!(rate > 0.1)) throw new Error(`${id}: the game reports no walk speed (climb_m_s ${rate}): is the body overloaded?`);
        // climb_m_s is the walk's speed times a load's share of a jump, never more than the walk's,
        // so this hold walks at least as far as asked.
        const holdS = (D.edge_m + DECK_WALK_ON_M) / rate;
        const recordS = holdS + DECK_RECORD_AFTER_S;
        log(`${id}: on a ${D.top_m.toFixed(2)} m deck, walking at ${rate.toFixed(2)} m/s, so forward is held ${holdS.toFixed(2)} s to go ${D.edge_m} m to its edge and ${DECK_WALK_ON_M} m on`);
        await startRecording(recordS);
        await sleep(300);
        await showcase({ hold: "forward", hold_s: holdS.toFixed(3) });
        const after = await finishRecording(recordS, `${id} (the walk off the deck)`);
        manifest.legs.push({ id, mode: "realistic", kind: "planet_deck", body: P.body, deck_m: D.top_m, walk_m_s: rate, hold_s: holdS, before, after });
        save();
        log(`${id}: health ${fmt(before.vitals && before.vitals.health)} -> ${fmt(after.vitals && after.vitals.health)}, landings ${before.falls && before.falls.landings} -> ${after.falls && after.falls.landings}`);
      } else {
        log("no deck in data/blueprints/basic.ron (wood_wall and roof): the deck leg cannot run (the judge says so)");
      }
    }
  } catch (e) {
    log(`ERROR: ${e.message}`);
    manifest.error = e.message;
  }
  clearTimeout(watchdog);

  manifest.panics = panicCount();
  manifest.builtin_data = GL.builtinDataLines(fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8") : "");
  manifest.falls_log = fallLines();
  manifest.low_impact = RN.manifestRecord(BOOT_PLAN, game.low_impact && game.low_impact.confirmed);
  save();
  try {
    fs.copyFileSync(LOG, path.join(OUT, "game.log"));
  } catch {}
  if (KEEP_OPEN) log(`left running (--keep-open): ${PLAT.killCommand(pid)} to close it`);
  else kill();

  if (OTHER_BUILD) log(otherBuildNotice(OTHER_BUILD));
  if (manifest.builtin_data.length) log(GL.builtinDataRefusal(manifest.builtin_data));
  for (const l of RN.verdictLines(manifest.low_impact)) log(l);
  if (manifest.falls_log.length) {
    log("game.log's fall lines:");
    for (const l of manifest.falls_log) log(`  ${l.replace(/^\[[^\]]*\]\s*/, "")}`);
  }
  const result = printVerdict(manifest, manifest.error ? `(the run stopped early: ${manifest.error}) ` : "RESULT: ");
  log(`evidence: ${path.relative(REPO, OUT)}`);
  process.exit(result.ok && !manifest.error ? 0 : 2);
}

main();
