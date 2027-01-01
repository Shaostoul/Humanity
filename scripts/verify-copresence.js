#!/usr/bin/env node
// THE STAGE (2026-12-23). The walk and --plots stand on the generated ring, at places planned from what
// the running game reports (its door points) and the tree's own files, never typed in
// (scripts/lib/copresence-stage.js): the walk on the open grass of the game's own plot, the meeting in
// the shared place both homes reach soonest (the town square today), the crew where most of them are
// seen at work. Before anything boots the same stages are planned on the committed report of the shipped
// ship (scripts/tests/fixtures/door-points-r0-33-0.json, which a Rust test holds to what the game reports), so
// a stage the data no longer has is said at once. --pose, --meet-pose and --crew-pose name a spot instead.
//
// STILL PARKED (2026-12-18): --build, --household and --starts, whose stages went with the seed ship:
// building and walking at acre metres (48, 0, 36 and the great room), choosing the Cabin. After the
// freshness gate each refuses with its judge's PARKED sentence and boots nothing (shared-build-judge.js,
// household-judge.js and starts-judge.js PARKED; each judge's note says what re-staging it on the ring
// needs). --dry-verdict still judges a saved run, and what follows says what each did as staged.
//
// verify-copresence: proves, in the REAL game with nobody at the keyboard,
// that a second player is drawn and walks smoothly.
//
// WHY: the week plan's Day 3 (v0.1440.0) shipped scripts/second-player.js (a
// scripted player that signs in as a real identity, joins the shared world and
// walks a path) and smooth drawing of other players in src/net/sync.rs
// (snapshot interpolation on the sender's clock). Unit tests and a relay test
// cover both, but they feed the drawing made-up deliveries; nothing proved
// that the game a person runs draws the figure at all, let alone smoothly.
// That is the "verify on the state the player actually reaches" rule. This
// rig closes it.
//
// WHAT IT DOES, one plain line per step:
//   1. guard   refuses (exit 1) while ANY HumanityOS.exe runs (one GPU, one
//              instance; scripts/lib/machine-guard.js), and checks the build
//              is the current source (scripts/check-fresh-exe.js).
//   2. relay   a throwaway relay: a COPY of the exe, --headless, in a temp
//              folder, on a free port, with its own database, killed by PID
//              on exit and on Ctrl+C (scripts/lib/throwaway-relay.js).
//   3. boot    ONE game instance in its own probe-rig sandbox
//              (.probe-rig/copresence: portable, background, never focused,
//              silent), pointed at that relay by the autopilot request.
//   4. join    waits until the game has joined the shared world (the
//              recorder's one-frame probe reports game_joined).
//   5. camera  puts the player on the open floor of its own plot, facing a quarter turn
//              (the showcase request's `cam` verb, which keeps the player
//              walking in the shared world; the camera request would not, see
//              step 5 below), then reads the camera's real position and yaw
//              back from the game (the recorder's one-frame probe), so the
//              rig knows where it looks.
//   6. walk    scripts/second-player.js walks a straight line across the view,
//              6 m in front of the camera, at a walking pace.
//   7. record  the game records, every frame, where it DREW each remote
//              player, with its own frame times (debug/remote_players_request
//              .json, src/engine/ipc.rs).
//   8. shots   two viewport screenshots a moment apart with the walker in view.
//   9. judge   scripts/lib/copresence-judge.js: seen; never backwards; speed
//              near the walker's real speed on every frame (by the RECORDED
//              frame times); no single-frame jump; stays on its line; in view;
//              and in both screenshots its teal body is actually visible
//              under the nameplate the game drew (a window drawn over it
//              fails, which is what hid it on this rig's third run).
// Everything is saved under .probe-rig/copresence/runs/<stamp>/: manifest.json
// beside samples.json (the recorder's frames), the two PNGs, game.log,
// relay.log and walker.log.
//
// NEVER PRODUCTION: the relay is one this rig started, on loopback, with a
// database nobody else has. second-player.js refuses a non-loopback server
// unless told otherwise, and this rig never tells it otherwise.
//
// FOCUS: the game is launched as a script child, which the engine already
// treats as background (src/engine/launch_focus.rs), with HUMANITY_NO_FOCUS=1
// and the no_focus.txt marker as belt and braces. Every other HUMANITY_*
// variable of this shell is left out of its environment, so no focus opt-in
// can leak in from the shell either.
//
// HOMES ON PLOTS (--plots, increments 1b and 2 of docs/design/ship-homes-and-logistics.md):
// the relay hands each player a plot of the ship, and the game moves its home
// to its own plot. --plots runs the rig twice, once per join order (walker
// first, then game first; --order picks one), each with its own relay and
// boot. AT HOME, standing in two homes, it judges where things are: the two
// plot ids differ, by the join order; after joining, the game's camera is
// inside the plot the game should hold; and every position the game DREW for
// the walker (the recorder records figures off screen too) is inside the
// walker's plot, with the smoothness checks on one forward leg of its walk.
// Then the two MEET IN A SHARED PLACE (increment 2, "Meet in the Commons"), judged under meet_* ids: the
// game reports its door points (debug/door_points_request.json, from its own
// corridor geometry, so no corridor maths lives in this rig) and WALKS from its
// door to the place (the showcase `walk_to` verb at WALK_MPS, increment 4:
// the relay's speed check corrects a teleport nobody could make, which the 40 m
// `cam` steps of increments 2 and 3 had been under the old 100 m rule), to a pose
// facing a line there (`meetingStage`); the walker steps out of the
// world and back in at ITS door (it names it in its join, --home-spawn) and
// walks out through its own corridor to the place and along the line
// (second-player.js --route, from the same door points). The game records where
// it drew the walker and photographs it twice: the walk's smoothness, the view,
// the walker's teal body counted in both pictures, its nameplate moving the way
// it walks, the walker drawn coming out through its corridor, the relay holding
// the game there, and the walker seeing the game there.
// THE CREW (increment 3: the relay's world is the ship, and its crew work the Commons and
// its mess hall, where the Pioneer's crew stood inside the home on p1). Every recording
// carries the crew figures the game drew, each frame (the recorder's `crew` rows), and after
// the meeting and the jump the game walks to the Commons, to the spot most of them are seen at
// work from (`crewStage`), asks for each drawn crew member's nameplate (the ui `find` verb: the HUD
// names a crew member only within 40 m and not behind a wall), photographs it (crew.png) and
// records a few seconds. Judged under crew_* ids (copresence-judge.js judgeCrew): every crew
// member drawn, no crew figure ever drawn on a plot, every one in the Commons during the look,
// and at least one SEEN there: named on screen, drawn in front of the camera, and its figure
// in the picture, counted as the pixels inside its box on the screen that differ from the same
// view photographed again without the crew (crew_without.png, the showcase `crew_figures`;
// 2026-11-21, when the crew became people in their own clothes and the old amber count saw
// nothing). THE OVERSIZED JUMP (increment 4,
// the relay's speed check): from the meeting, where the walker watches, the game jumps (the `cam`
// verb) to the shared zones' place farthest away that the walker still has in view, farther than
// anyone can go in one update; judged under jump_* ids
// (copresence-judge.js judgeJump): the relay corrected it once (the probe's `moves`, measured
// from where the game itself says the jump put it), one sentence came on screen, it stands back
// where the relay holds it, nothing of the jump reached the walker, and its next move did. And
// over the whole run (moves_* ids, judgeHonestMoves) that jump drew the game's only corrections,
// the relay sent exactly the corrections the game applied (its relay.log), and no walker was
// ever corrected: the door walks, the teleporter, Respawn, the step out and back and the build
// editor's close were each taken. (A reconnect's grant is not exercised here: the guest's
// reconnect stands back where the relay held it. The relay tests cover the grant.) Every walk
// the rig makes must arrive, and a turn in place is never sent from anywhere else (walks_* ids,
// judgeWalks). THE HOME'S OWN TELEPORTER (tele_* ids, judgeTeleporter), in a home whose design has a
// pair: after the step back in, the game stands beside its home's west pad and walks onto it; the pad
// jumps it to the other one, farther than anyone can go in one update, and the relay must pass the
// declared jump on uncorrected; then it comes back the same way. The ring's homestead has no
// teleporter, so the leg is left out there and the verdict says so (tele_none_in_the_home, which
// fails when the design has one the game does not report, or the other way about). Then, in each order, the game STEPS OUT of
// the shared world and back (the showcase `solo` verb, the switch the
// launcher's offline home and Dev travel flip), having been moved more than
// 100 m from its door while out: the relay spawns it afresh at its door, and
// the judge checks the game then stands where the relay holds it and that its
// next move reaches the walker (the second review of 1b found it frozen there).
// Last, the game walks, in steps the relay accepts, to the same far place and
// presses Respawn (the showcase `respawn` verb, the death screen's button): the
// relay must stand it at its door too, judged the same way under respawn_* ids
// (the third review found Respawn left it frozen at the far end for everyone).
// Then, from its door, the game opens and shuts the build editor (the showcase
// `build_editor` verb, the B key's own function), which makes the door its build
// spot; walks about 60 m into the ship and opens and shuts it there, which must
// stand it back at the build spot with the relay passing the declared jump on
// (editorjump_* ids, judgeEditorJump); walks to the far place again, and opens and shuts the editor there:
// shutting it must leave the game where the relay holds it, judged under editor_*
// ids (round 5 of the review found it put the game back at its build spot, more
// than 100 m away, frozen for everyone). The far place is the place in a shared
// zone farthest from the door that the walker at the meeting still has in view
// (copresence-judge.js farPlaceInView, from the door points: the relay sends
// nothing about a player out of view, and since the twelve plots along First
// Street of 2026-10-04 the street runs 1.1 km, past it), and every walk to it
// goes through the doors. Last, THE NEXT BOOT (increment 2's remembered plot): the
// game steps out, quits and boots again against the same relay, coming in the
// same way; its world load must build the home on the plot it held before it
// joins, and its welcome only confirm it (reboot_* ids).
//
// THE GUEST (--order guest; the increment 2 review, finding 2: no rig run had a
// guest in it, though the thirteenth person to join any server running the
// shipped ship is one). The plots walker and a second identity take the first
// two plots and stay, walking at home; households (second-player.js, each from
// an address of its own) take the rest one after another and step out again,
// until one is given none; the game comes in after them all. Judged under guest_* ids
// (scripts/lib/copresence-judge.js judgeGuest): its welcome is a guest's and its
// home is put away, a notice on screen tells it so in the guest's own sentence
// (engine/home_plot.rs GUEST_ARRIVAL), none of the home's things (hologram, showroom stage, animals,
// plants, built pieces, vehicles) stands on a plot, it stands in the Commons and
// its Respawn point is there; B opens no build editor and says why (the probe's
// notices); walked through the ship as far as the walker at home still sees it, it wakes after Respawn in
// General Services, at the ship's public respawner, where the relay spawns it; stepping out brings the home back onto the
// default plot with everything it holds, and stepping back in puts it away again.
// Last, THE DROPPED CONNECTION (the review's finding 1): the showcase `drop_link`
// verb drops the connection with no game_leave and holds the reconnect
// GUEST_DROP_HOLD_S seconds; the home comes back on the default plot, the camera
// walks into it, the connection comes back inside the relay's grace (the welcome
// says rejoin, the probe's last_welcome_rejoin), and the welcome must stand the
// guest off the plot where the relay holds it, its next move reaching the others.
// Evidence in runs/<stamp>-plots-<order>/.
//
// SHARED BUILDING (--build, `just verify-shared-build`; ship homes increment 5, "building only
// on your own plot", docs/design/ship-homes-increment-5-plan.md section 5). One game and two
// scripted builders (second-player.js --path still, each building through lines on its input) on a
// throwaway relay whose admin is the second builder (its ADMIN_KEYS, so it holds the server's
// ship-editing rank). The plain builder joins first and holds p1, the game second (p2), the rank
// holder third (p3). Then, judged by scripts/lib/shared-build-judge.js from the game's own
// recordings (the recorder's `shared` rows), its probe (`shared_build`), the builders' logs and the
// relay's log: THEIRS REACHES US (the builder's foundation and wall on its plot drawn in the
// game's world in time, where built, as scaffolds finishing on the relay's clock, never in the
// save); OURS REACHES THEM (the game's own foundation on its plot, the showcase `place` verb, spent
// once, seen by the builder); THE NAMED CASE both ways (the builder's build inside the game's plot
// refused by the relay as someone else's plot and never drawn; the game's place inside the
// builder's plot refused on its own screen, nothing spent or sent); WHO TAKES DOWN (the builder
// cannot take the game's piece down; the game can, the `take_down` verb, and the planks come back
// once, counted in the backpack and home storage together, since what the stocked backpack has no
// room for lands in storage); THE SHIP'S SHARED SPACES (the game walks into the Commons, where its
// place and the builder's build are refused for the rank and the rank holder's wall is drawn in
// front of the camera and counted in a picture); DEV ONLY OFFLINE (no ship editing while joined;
// out of the shared world, ship editing and no shared piece; back in, the same pieces by the same
// ids, finished). Evidence in runs/<stamp>-build/.
//
// HOUSEHOLD PERMITS (--household, `just verify-household`; ship homes increment 5b, "the household
// page, and walking into a permitted plot", docs/design/ship-homes-increment-5b-plan.md section 6,
// with its section 8 amendments: a permit can be taken back). One game and one scripted friend,
// Ada (second-player.js --path still: she befriends, gives permits and builds through lines on her
// input), on a throwaway relay. Ada joins first and holds p1, with a foundation and a wall on it;
// the game p2. Judged by scripts/lib/household-judge.js from the game's probe (its `household`
// block, read only through that judge's readHousehold, where the field names live once), Ada's log
// and the relay's: FRIENDS (her contact request named in the game's notice, accepted, her pass
// and follow logged); SHUT BEFORE A PERMIT (the game's walk into her corridor stopped at the
// Commons' wall, her corridor doors for other players only, nothing open or lit); THE GAME GIVES
// THROUGH ITS PAGE (the Home page's Household card clicked by its words: one given row, taken, Ada
// receiving it and her own check passing; and no relay permit-check line naming anyone); HER
// PERMIT WORKS FOR HER OWN PIECES ONLY (built on the game's plot and drawn as hers, her take-down
// of the game's piece refused not_your_piece); RENEW (a second permit, the first taken back); THE
// GAME HOLDS ONE (checked by the relay within 2 s, her plot opened); WALKS IN (through her
// corridor, never corrected, Ada seeing it), LIT, SEES HER WALL (wood in its screen rect, gone in a
// picture at the same pose once she took it down); BUILDS THERE and TAKES DOWN ONLY ITS OWN; TAKE
// BACK (her next build with the permit taken back refused permit_withdrawn). Evidence in
// runs/<stamp>-household/.
//
// WHERE YOU LIVE, FRESH ON A SERVER (--starts, `just verify-starts`; ship homes increment 6, "the
// starts as data, the Cabin, the mess hall", docs/design/ship-homes-increment-6-plan.md section 6).
// One game and one scripted walker, TestBotCabin (second-player.js --path still, its own
// forwarded address), on a throwaway relay. The game's sandbox is paired with its own home
// ("home:") and keeps its progress between worlds, so it boots in its own home, alone. Judged by
// scripts/lib/starts-judge.js from the game's probe (its `home_session` block), the walker's log
// and the relay's, against the tree's own data (the Cabin's kit and opening, the plots, the serving
// counter, the meal's good, read when the run is made and kept in the manifest): MARKED OFFLINE
// (the Dev stock fills its backpack, OFFLINE_MARK); THE WALKER joins asking for a cabin, gets the
// first cabin plot and hears what is free; THE GAME CHOOSES A CABIN on the server and pairs with
// it: FRESH there (the Cabin's kit, no skills, the Cabin's opening,
// nothing of OFFLINE_MARK) with the same look, ITS CABIN on the next cabin plot; TO THE MESS HALL
// through the doors, never corrected; EATS (a meal on the fleet ledger, then "not yet") and FILLS
// ITS BOTTLES, the walker eats too; THE OPENING FOLLOWS; HOME AGAIN to OFFLINE_MARK untouched,
// the server's save kept on disk; BACK TO THE SERVER, its cabin remembered. Evidence in
// runs/<stamp>-starts/.
//
// WHO MAY COME IN (--open-house, `just verify-open-house`; docs/design/who-may-come-in.md). One game and one
// scripted neighbour on a throwaway relay: her garden is open and her house shut, she opens her home to everybody and the game
// walks into her house, she shuts it and the game is on the street a minute later. Judged by
// scripts/lib/open-house-judge.js. Evidence, the pictures of the sign and the room too, in
// runs/<stamp>-open-house/.
//
// HOW THE GAME COMES IN (--entry, round 4 of the 1b review): a returning
// player's game identifies on the title screen (its auto-connect) and only then
// is Enter World pressed, so the join gate runs on that frame, BEFORE the
// world has loaded. The first 1b build sent a join naming no ship there and
// the relay refused it as another ship. The autopilot creates the identity as
// it enters, so its socket identifies after the world loads and that race
// never runs. So --entry menu connects first (the autopilot's "enter": false),
// waits for the handshake, answers the first-run privacy window, and presses
// the menu's own Enter World button; --entry autopilot is the all-in-one entry.
// By default game-first comes in from the menu and walker-first by autopilot,
// so a --plots run covers both paths. The judge's entered_from_menu_after_identify
// fails a menu entry on which the race did not really run.
//
// Usage:
//   node scripts/verify-copresence.js [--exe PATH] [--pose x,y,z,yaw,pitch]
//        [--distance M] [--radius M] [--speed M/S] [--timeout-min N] [--keep-open]
//        [--allow-other-build "<reason>"]   run a build that is NOT this tree, on
//        purpose (a red check); passed to scripts/check-fresh-exe.js and recorded
//        in the manifest as other_build
//   node scripts/verify-copresence.js --plots [--order walker-first|game-first|guest|both|all]
//        [--entry menu|autopilot] [--exe PATH] [--radius M] [--speed M/S] [--timeout-min N]
//        [--meet-pose x,y,z,yaw,pitch] [--crew-pose x,y,z,yaw,pitch] [--allow-other-build "<reason>"]
//   node scripts/verify-copresence.js --build [--exe PATH] [--timeout-min N]
//        [--allow-other-build "<reason>"]
//   node scripts/verify-copresence.js --household [--exe PATH] [--timeout-min N]
//        [--allow-other-build "<reason>"]
//   node scripts/verify-copresence.js --starts [--exe PATH] [--timeout-min N]
//        [--allow-other-build "<reason>"]
//   node scripts/verify-copresence.js --open-house [--exe PATH] [--timeout-min N]
//        [--allow-other-build "<reason>"]
//   node scripts/verify-copresence.js --dry-verdict <manifest.json>
// Exit 0 = every check passed. Exit 1 = refused to run. Exit 2 = failed.
// Exit 3 = CONTAMINATED: nothing failed, but the walk's speed could not be judged because the
// machine was starved during the capture (BUG-161; the CONTAMINATED line says how). Not a pass.
//
// THE MACHINE DURING A CAPTURE (BUG-161): for the length of each recording the steady-speed
// judges read (the walk past the camera, the walk at home, the meeting), every cargo, rustc,
// link and cl process running on this computer is held at BelowNormal priority and put back
// afterwards, on an error or Ctrl+C too (scripts/lib/machine-guard.js holdBuilds). The builds
// keep building, behind the game. What was held is in the manifest's builds_held.

"use strict";

const fs = require("fs");
const path = require("path");
const PLAT = require("./lib/platform.js");
const { spawn, spawnSync, execSync } = require("child_process");
const MG = require("./lib/machine-guard.js");
// What this rig needs from the machine (2026-10-22): its checks are about behaviour, so while one
// of the operator's GPU-heavy programs runs it boots its game in LOW IMPACT beside it rather than
// wait, at 30 frames a second and the full window (its steady-speed band and its pixel counts are
// sized to those: lib/rig-needs.js). --low-impact asks for it anyway; --full-graphics waits for his
// program instead.
const RN = require("./lib/rig-needs.js");
const DXC = require("./lib/dxc-dlls.js");
const { copyExeIntoRig } = require("./lib/rig-exe-copy.js");
const TR = require("./lib/throwaway-relay.js");
/** The relay's loopback self-check for the rig's output: what the operating
 *  system showed it listening on (startRelay refuses, and stops the relay, when
 *  any of it is not loopback, so a relay that got here listens on loopback only
 *  and never raises a Windows Firewall prompt). */
const loopbackNote = (relay) =>
  relay.listening && relay.listening.length
    ? `listening only on ${relay.listening.map((x) => `${x.host}:${x.port}`).join(", ")} (loopback, by the operating system's own list)`
    : "its listening addresses were not checked";
const {
  judgeCopresence,
  // BUG-161: a check the machine kept from being judged (steady_speed on a starved capture) is
  // CONTAMINATED: printed as such, never counted as a pass, and its own exit code (3).
  outcomeOf,
  OUTCOME_EXIT,
  checkWord,
  outcomeLine,
  LIMITS,
  figurePixels,
  FIGURE_MIN_PX,
  approachClear,
  judgePlots,
  forwardLegStart,
  judgeRejoin,
  judgeEditorClose,
  judgeEntry,
  placeAt,
  doorRoute,
  routeClear,
  inViewM,
  FAR_VIEW_MARGIN_M,
  judgeMeet,
  toldEveryS,
  farWalk,
  judgeReboot,
  judgeGuest,
  judgeCrew,
  crewDrawnPixels,
  crewPictureControl,
  bankedAllowanceM,
  judgeJump,
  judgeHonestMoves,
  relayCorrections,
  turnInPlace,
  walkYaw,
  routeFacings,
  judgeWalks,
  padApproach,
  editorJumpTarget,
  judgeEditorJump,
  judgeTeleporter,
  storeyWalls,
  groundWalls,
  stepsAlong,
  furnitureNearTargets,
} = require("./lib/copresence-judge.js");
const HF = require("./lib/home-furniture.js");
// Where everyone stands: planned from the game's door points and the tree's files (its header).
const CS = require("./lib/copresence-stage.js");
const { readBody } = require("./lib/falls-judge.js");
const png = require("./lib/png.js");
// The line a walker logs when the relay corrects it, one pattern for the walker and this rig.
const { CORRECTED_RE } = require("./second-player.js");
// --build (ship homes increment 5): the scripted builders' own identity, blueprint reader and the
// lines they log, one copy each in second-player.js; and the judge of a --build run.
const SP = require("./second-player.js");
const { judgeSharedBuild } = require("./lib/shared-build-judge.js");
// --household (ship homes increment 5b): its judge, and the one reader of the probe's household block.
const HJ = require("./lib/household-judge.js");
// Why the walk or --plots refuses (null while they are staged); the other modes' sentences are their judges'.
const { PARKED: COPRESENCE_PARKED } = require("./lib/copresence-judge.js");
const { PARKED: BUILD_PARKED } = require("./lib/shared-build-judge.js");
// --starts (ship homes increment 6): its judge, and the readers of the tree's data it judges against.
const SJ = require("./lib/starts-judge.js");
// --open-house (who may come into a home): its judge.
const OJ = require("./lib/open-house-judge.js");
// The freshness gate, run through its one runner so --allow-other-build reaches
// it and comes back as the manifest's other_build record (BUG-133).
const { runFreshGate, otherBuildNotice, requireBootCopy, bootRecord } = require("./lib/src-fingerprint.js");
// Starting the game (the copy checked again right before the spawn, no hand-off,
// an early exit watched), and what a game.log must not say (BUG-133).
const GL = require("./lib/game-launch.js");
// A brand-new identity every run (BUG-316).
const RID = require("./lib/rig-identity.js");
const WR = require("./lib/write-request.js");

const REPO = path.resolve(__dirname, "..");
const args = process.argv.slice(2);
const opt = (name, def) => {
  const i = args.indexOf(name);
  return i >= 0 && args[i + 1] ? args[i + 1] : def;
};
const flag = (name) => args.includes(name);
const KEEP_OPEN = flag("--keep-open");
const EXE = path.resolve(opt("--exe", PLAT.builtExe(REPO)));
// A --plots run boots the game twice (the second boot proves the remembered plot) and walks
// the meeting, the crew look and the 1b legs between, over a kilometre of the ring in all: 30 minutes
// per join order by default. A --build run boots
// it once and builds for a few minutes: 15. A --household run boots it once and walks, clicks and
// waits on a friend through thirteen steps: 20. A --starts run boots it once, swaps its save three
// times and walks to the mess hall: 15. An --open-house run boots it once, walks into one home and waits
// out the minute a visitor has to leave: 12.
const TIMEOUT_MS = Number(opt("--timeout-min", flag("--plots") ? "30" : flag("--build") ? "15" : flag("--household") ? "20" : flag("--starts") ? "15" : flag("--open-house") ? "12" : "10")) * 60 * 1000;
const DRY = opt("--dry-verdict", null);
const PLOTS = flag("--plots");
// Shared building (ship homes increment 5): `just verify-shared-build`.
const BUILD = flag("--build");
// Household permits (ship homes increment 5b): `just verify-household`.
const HOUSEHOLD = flag("--household");
// Where you live, fresh on a server (ship homes increment 6): `just verify-starts`.
const STARTS = flag("--starts");
// Who may come into a home: `just verify-open-house`.
const OPEN_HOUSE = flag("--open-house");
// The join orders: the walker first, the game first, and the GUEST (scripted players take every
// plot, the game comes in after them). All three by default; `both` is the first two.
const ORDERS = {
  all: ["walker-first", "game-first", "guest"],
  both: ["walker-first", "game-first"],
  "walker-first": ["walker-first"],
  "game-first": ["game-first"],
  guest: ["guest"],
}[opt("--order", "all")];
// How the game comes into the world in a --plots run (see the header): menu or
// autopilot for every order, or by default menu for game-first and autopilot
// for walker-first.
const ENTRY = opt("--entry", null);
const entryFor = (order) => ENTRY || (order === "game-first" ? "menu" : "autopilot");

// THE STAGE, named by hand: `--pose x,y,z,yaw,pitch` for the walk, --meet-pose and --crew-pose for
// --plots, each instead of the one the rig plans (the header; copresence-stage.js). In ship metres at
// eye height, which are also the shared world's coordinates: the game sends its camera position as its
// own position, and draws other players at the positions they send. The walk's and the meeting's yaw
// must be a quarter turn because second-player.js walks lines along X or Z only.
const POSE_ASKED = opt("--pose", null);
const MEET_POSE_ASKED = opt("--meet-pose", null);
const CREW_POSE_ASKED = opt("--crew-pose", null);
/** The camera looks a little down at a person six metres off, radians. */
const STAGE_PITCH = -0.05;
/** A pose as the showcase `cam` verb takes it. */
const poseText = (at, yaw, pitch = STAGE_PITCH) => [...at, yaw, pitch].join(",");
/** "x,y,z,yaw,pitch" as { cam, yaw, pitch }, or null when none was asked for. Refuses anything else. */
function askedPose(name, text) {
  if (text === null) return null;
  const n = text.split(",").map(Number);
  if (n.length !== 5 || !n.every(Number.isFinite)) refuse([`${name} must be five numbers x,y,z,yaw,pitch, got "${text}"`]);
  return { cam: n.slice(0, 3), yaw: n[3], pitch: n[4] };
}
/** What the game reported of the shipped ship when it was last written down (door_points.rs
 *  `write_the_rigs_fixture`; a Rust test fails when it no longer is what the game reports): what the
 *  stages are planned on before anything boots. */
const SHIPPED_REPORT = path.join(__dirname, "tests", "fixtures", "door-points-r0-33-0.json");
/** The relay's own rules for moving aboard, read where the relay reads them. */
const SHARED_WORLD_RON = path.join(REPO, "data", "ship", "shared_world.ron");
/** How far from each walker watching it a far place may stand (copresence-judge.js
 *  farPlaceInView): the relay's view, read from the file the relay reads, less
 *  FAR_VIEW_MARGIN_M. NaN when the file does not say (farPlaceInView then finds none). */
const farViewM = () => {
  const v = inViewM(fs.readFileSync(SHARED_WORLD_RON, "utf8"));
  return v === null ? NaN : v - FAR_VIEW_MARGIN_M;
};
// The line: DISTANCE in front of the camera, 2 x RADIUS long, across the view.
// At 6 m out and 4 m either side, the figure stays within 34 degrees of the
// camera's heading (the camera's vertical field of view is 90 degrees, so the
// picture is wider still). 8 m, not 6: the background game draws 13 to 17
// frames a second on this machine, and a 6 m line gave only 43 judged frame
// pairs on 2026-10-03, too near the judge's floor of 30 for a slower machine.
const DISTANCE = Number(opt("--distance", "6"));
const RADIUS = Number(opt("--radius", "4"));
// second-player.js's own walking pace.
const SPEED = Number(opt("--speed", "1.4"));
/** How fast the game walks through the ship (the showcase `walk_to` verb), m/s: a run, well under
 *  the 25 m/s the relay lets anyone go on foot (data/ship/shared_world.ron). */
const WALK_MPS = 6;
// Where the relay puts the walker. Since increment 1b every player whose join
// names the relay's ship gets a plot of it (src/relay/handlers/game_state.rs
// assign_home); the walker asks /api/server-info for the ship and names it. The
// game joins first, so the walker holds the second home plot, and, drawing no
// home and so naming no door, arrives in its middle (copresence-stage.js
// `plotMiddle`). It walks from there to the line in front of the
// camera; the rig plans a line that straight approach can never pass for the walk on
// (the judge's approachClear), and checks it again on the start the
// walker actually reports.
// second-player.js reaches the start of its path in about 4 s (APPROACH_SECONDS),
// but never faster than its MAX_SPEED_MPS (20 m/s, under the relay's 25 m/s on
// foot since its speed check, ship homes increment 4): from the next home's middle on
// the ring to the line in front of the camera is about 62 m, so the 4 s hold. A walk of
// this long covers an approach of up to 160 m, one full pass and a margin.
const APPROACH_MAX_S = 8;
const WALK_S = Math.ceil(APPROACH_MAX_S + (2 * RADIUS) / SPEED + 2);
// The recording starts just before the walker and runs past its end; signing
// in (loading the post-quantum library, deriving the keys) takes a few seconds.
const RECORD_S = WALK_S + 10;
const WALKER_NAME = "TestBotCrosser"; // the TestBot prefix keeps it off the member list
// Every scripted walker's skin and hair, the old remote-player teal (2026-11-15): since character
// animation rung 1 (2026-11-08) another player is a skinned, clothed body, not a teal box, so
// figure_visible finds the body by its face, hands and hair in this colour (copresence-judge.js
// isFigureTeal), the real body as a person sees it, not a stand-in.
const WALKER_LOOK = "0.15,0.75,0.85";
const WALKER_SEED = "verify-copresence-walker";
// The figure is drawn this far behind the walker (src/net/sync.rs INTERP_DELAY_S).
const DRAW_DELAY_S = 0.15;
// First-run windows drawn over the middle of the view, by the text of the
// button that answers each with its default (see step 5b).
const FIRST_RUN_BUTTONS = ["Use this privacy level"];

const RIG = path.join(REPO, ".probe-rig", "copresence");
const DEBUG = path.join(RIG, "debug");
const LOG = path.join(RIG, "logs", "game.log");
const RIG_EXE = path.join(RIG, PLAT.EXE_NAME);

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const pad = (s, n) => String(s).padEnd(n);
const rel = (p) => {
  const r = path.relative(REPO, p);
  return !r || r.startsWith("..") ? p : r;
};
const fmt = (p) => `(${p.map((v) => Number(v).toFixed(2)).join(", ")})`;
function log(msg) {
  console.log(`[copresence] ${msg}`);
}
function refuse(lines) {
  console.error("");
  for (const l of lines) console.error(l);
  console.error("");
  process.exit(1);
}

// ── The plan: where the line goes, from the camera's pose (copresence-stage.js) ─
const { planLine } = CS;
/** True when the walker's straight approach from `from` can never pass for
 *  the line in the judge (the judge's approachClear). */
const clearApproach = (from, plan) => approachClear(from, { start: plan.start, end: plan.end });

// ── The verdict: rig steps plus the judge, over a manifest ──────────────────
function verdict(m, dir) {
  const checks = [];
  const add = (id, ok, detail) => checks.push({ id, ok: !!ok, detail });
  const s = m.steps_ok || {};
  add("relay_up", s.relay && s.relay.ok, s.relay ? s.relay.detail : "never started");
  add("game_in_world", s.joined && s.joined.ok, s.joined ? s.joined.detail : "never joined");
  add("camera_parked", s.camera && s.camera.ok, s.camera ? s.camera.detail : "never parked");
  add("walker_ran", s.walker && s.walker.ok, s.walker ? s.walker.detail : "never ran");
  add("approach_clear", s.approach && s.approach.ok, s.approach ? s.approach.detail : "the walker's start was never reported");
  add("view_clear", s.view && s.view.ok, s.view ? s.view.detail : "never checked");
  add("screenshots", s.screenshots && s.screenshots.ok, s.screenshots ? s.screenshots.detail : "none taken");
  add("on_screen", s.on_screen && s.on_screen.ok, s.on_screen ? s.on_screen.detail : "the nameplate was never looked for");
  // The figure is VISIBLE in both pictures, not just drawn: its teal body
  // counted under where the game put its nameplate (the whole picture when no
  // nameplate position was recorded). Computed from the PNGs here, so
  // --dry-verdict re-checks it (`figureVisible`, shared with the meeting in the Commons).
  const vis = figureVisible(Array.isArray(m.screenshots) ? m.screenshots : [], dir);
  add("figure_visible", vis.ok, vis.detail);
  let judged = null;
  const samplesPath = m.samples ? path.join(dir, m.samples) : null;
  if (samplesPath && fs.existsSync(samplesPath) && m.walker && m.line) {
    const rec = JSON.parse(fs.readFileSync(samplesPath, "utf8"));
    judged = judgeCopresence({
      frames: rec.frames || [],
      walker: { id: m.walker.id, name: m.walker.name },
      line: { start: m.line.start, end: m.line.end },
      speed: m.speed,
      onLineEpochMs: m.walker.on_line_epoch_ms,
    });
    for (const c of judged.checks) checks.push(c);
  } else {
    add("recorded", false, samplesPath ? `no samples at ${rel(samplesPath)}` : "nothing was recorded");
  }
  const panics = Number(m.panics || 0);
  add("no_panics", panics === 0, `${panics} PANIC line(s) in game.log`);
  // BUG-133: a data file served from the copy built into the exe (the tree's
  // was missing or did not parse) makes the run about other data than the tree's.
  // Not recorded fails (the increment 2 review's finding 15, the same pattern in --plots).
  const builtin = m.builtin_data;
  add(
    "no_builtin_data",
    Array.isArray(builtin) && builtin.length === 0,
    !Array.isArray(builtin)
      ? "not recorded: which data files came from the copy built into the exe"
      : builtin.length
        ? `${builtin.length} line(s) in game.log/relay.log serving a built-in copy: ${builtin[0].replace(/^.*?\[built-in data copy\]\s*/, "")}`
        : "every data file came from the tree's data/ (no built-in copy served)",
  );
  return { checks, pass: checks.every((c) => c.ok), stats: judged ? judged.stats : null };
}

/** The machine during a judged walk, from the judge's stats (BUG-161): how fast the game drew
 *  and its longest frame, the numbers that say whether the speed could be judged at all. */
function machineNote(stats) {
  const mc = stats && stats.machine;
  if (!mc || !Number.isFinite(mc.frames_per_s)) return null;
  return `machine: the game drew ${mc.frames_per_s.toFixed(1)} frames a second over the judged walk, longest frame ${(mc.longest_frame_s * 1000).toFixed(0)} ms, ${mc.stalls} frame(s) over ${(mc.stall_frame_s * 1000).toFixed(0)} ms`;
}

/** What the guard held at BelowNormal for each capture (BUG-161, the manifest's builds_held). */
function heldNotes(m) {
  const list = Array.isArray(m.builds_held) ? m.builds_held : m.builds_held ? [m.builds_held] : [];
  return list.map((h) => `builds held: ${MG.describeHold(h)}`);
}

function printVerdict(prefix, m, dir) {
  const { checks, stats } = verdict(m, dir);
  const outcome = outcomeOf(checks);
  console.log("");
  console.log("-".repeat(72));
  for (const c of checks) console.log(`${checkWord(c)}  ${pad(c.id, 21)} ${c.detail}`);
  console.log("-".repeat(72));
  if (stats && stats.speed) {
    console.log(
      `measured: ${stats.pairs} frame pairs judged; drawn speed ${stats.speed.min.toFixed(3)} to ${stats.speed.max.toFixed(3)} m/s ` +
        `(median ${stats.speed.median.toFixed(3)}) for a ${stats.speed.walker} m/s walk; frame times ` +
        `${(stats.frame_dt.min * 1000).toFixed(1)} to ${(stats.frame_dt.max * 1000).toFixed(1)} ms`,
    );
  }
  const machine = machineNote(stats);
  if (machine) console.log(machine);
  for (const l of heldNotes(m)) console.log(l);
  if (m.other_build) console.log(otherBuildNotice(m.other_build));
  console.log(outcomeLine(prefix, checks, "co-presence checks"));
  console.log(`        evidence ${rel(dir)}`);
  console.log("-".repeat(72));
  console.log("");
  return outcome;
}

/** The exit code for what a printer returned: the co-presence and --plots printers return an
 *  outcome ("pass", "fail", "contaminated"), the --build, --household, --starts and --open-house ones a
 *  boolean (none of their checks can be contaminated). */
const exitFor = (result) => (result === true ? 0 : result === false ? 2 : OUTCOME_EXIT[result] !== undefined ? OUTCOME_EXIT[result] : 2);

if (DRY) {
  const manifest = path.resolve(DRY);
  if (!fs.existsSync(manifest)) refuse([`--dry-verdict: no such manifest: ${manifest}`]);
  const m = JSON.parse(fs.readFileSync(manifest, "utf8"));
  console.log(`[dry] verdict only, nothing booted: ${rel(manifest)}`);
  const printer =
    m.kind === "verify-copresence-build"
      ? printBuildVerdict
      : m.kind === "verify-copresence-household"
        ? printHouseholdVerdict
        : m.kind === "verify-copresence-starts"
          ? printStartsVerdict
          : m.kind === "verify-copresence-open-house"
            ? printOpenHouseVerdict
            : m.kind === "verify-copresence-plots"
              ? printPlotsVerdict
              : printVerdict;
  const result = printer("DRY VERDICT (nothing was booted): ", m, path.dirname(manifest));
  process.exit(exitFor(result));
}

// ── PARKED (2026-12-18: --build, --household and --starts) ───────────────────
// The mode's stage went with the seed ship (the header): the freshness gate first, so an exe that
// is not this tree's build is refused for that (scripts/tests/rig-boot.test.js), then the mode's
// sentence, before the machine is planned or waited for, since nothing will boot. The walk and --plots
// have a sentence of their own to lose their stage to (copresence-judge.js PARKED), null since 2026-12-23.
{
  const parked = PLOTS ? COPRESENCE_PARKED.plots : BUILD ? BUILD_PARKED : HOUSEHOLD ? HJ.PARKED : STARTS ? SJ.PARKED : OPEN_HOUSE ? null : COPRESENCE_PARKED.walk;
  if (parked) {
    if (!fs.existsSync(EXE)) refuse([`ERROR: exe not found: ${EXE}`, "  build one first: cargo build --features native --release"]);
    if (runFreshGate(EXE, args).status !== 0) refuse(["verify-copresence: REFUSED - see the freshness failure above. Nothing was booted."]);
    refuse([parked]);
  }
}

// ── Preconditions ────────────────────────────────────────────────────────────
console.log("");
console.log("verify-copresence  a real game, a real relay, a scripted second player walking past");
console.log("");

const ASKED = { pose: askedPose("--pose", POSE_ASKED), meet: askedPose("--meet-pose", MEET_POSE_ASKED), crew: askedPose("--crew-pose", CREW_POSE_ASKED) };
if (!(DISTANCE > 0 && RADIUS > 0 && SPEED > 0)) refuse(["--distance, --radius and --speed must be above 0"]);
if (PLOTS && !ORDERS) refuse(["--order must be walker-first, game-first or both"]);
if (PLOTS && ENTRY && ENTRY !== "menu" && ENTRY !== "autopilot") refuse(["--entry must be menu or autopilot"]);
if ([PLOTS, BUILD, HOUSEHOLD, STARTS, OPEN_HOUSE].filter(Boolean).length > 1) refuse(["--plots, --build, --household, --starts and --open-house are separate runs: pick one (each boots the game on its own relay)"]);
// --starts judges against the tree's own data (starts-judge.js readTreeData): refuse before booting
// anything when it cannot be read, since the run plans its walk on it.
if (STARTS) {
  const d = SJ.readTreeData(REPO);
  if (d.errors.length) refuse(["REFUSED: --starts could not read the tree's data it is judged against:", ...d.errors.map((e) => `  ${e}`)]);
}
/** What the tree says stands in the homes and the shared places, and where its crew work: what the
 *  walk's and --plots' stages are planned round (copresence-stage.js `readTree`). */
let TREE = null;
// Refuse a stage the judge could not read, or one the shipped ship no longer has, before booting
// anything: the same plan the run makes from the running game, on the committed report of the ship.
if (!BUILD && !HOUSEHOLD && !STARTS && !OPEN_HOUSE) {
  if (2 * RADIUS <= LIMITS.START_MARGIN_M + LIMITS.END_MARGIN_M + 1) refuse([`--radius ${RADIUS} leaves too short a pass to judge`]);
  let errors;
  try {
    TREE = CS.readTree(REPO);
    errors = CS.preflight(JSON.parse(fs.readFileSync(SHIPPED_REPORT, "utf8")), TREE, { distance: DISTANCE, radius: RADIUS, viewM: farViewM(), plots: PLOTS, asked: ASKED }).errors;
  } catch (e) {
    errors = [String(e.message || e)];
  }
  if (errors.length) {
    refuse([
      "REFUSED: the shipped ship has no stage for this run (planned on scripts/tests/fixtures/door-points-r0-33-0.json):",
      ...errors.map((e) => `  ${e}`),
      "Nothing was booted. A changed home, square or wall took the clear spot away, or a pose named on the command line is no good:",
      "scripts/lib/copresence-stage.js says what a stage needs, and node --test scripts/tests/copresence-stage.test.js plans every one.",
    ]);
  }
}

// How this run boots: full graphics, or low impact beside the operator's program (lib/rig-needs.js).
// Planned first, because a light run is not held by his own HumanityOS (MG.blockingInstances), and
// at full graphics (--full-graphics) it waits for his program to close (waitForOperator, below).
const BOOT_PLAN = RN.planOrRefuse("verify-copresence", { log });
const instances = MG.blockingInstances(BOOT_PLAN.own);
if (instances.length) {
  refuse([
    `REFUSED: ${PLAT.EXE_NAME} is already running (${instances.map((p) => `pid ${p.pid} ${p.exe}`).join("; ")}).`,
    "One GPU, one instance (CLAUDE.md). This rig also starts a headless relay from the same",
    "binary, so a leftover of either would be counted twice. Wait for it to exit, then run again.",
    `If it is a leftover rig of ours: ${PLAT.killCommand("<pid>", { force: true })}`,
  ]);
}
RN.waitForOperator(BOOT_PLAN, { exe: RIG_EXE, log });

// This tree's build (or another, on purpose, with --allow-other-build
// "<reason>", recorded in the manifest as other_build; BUG-133).
const fresh = runFreshGate(EXE, args);
if (fresh.status !== 0) {
  console.error("verify-copresence: REFUSED - see the freshness failure above. Nothing was booted.");
  process.exit(1);
}
const OTHER_BUILD = fresh.other_build;

// ── Rig setup (the verify-live-screen pattern) ──────────────────────────────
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
  PLAT.killByExe(RIG_EXE); // lib/platform.js: PowerShell's Get-Process on Windows, the process list elsewhere
}
/** A BRAND-NEW IDENTITY EVERY RUN (2026-11-15, BUG-316; scripts/lib/rig-identity.js says why).
 *  Each run, every mode, at setupRig: the sandbox's config.json and the autopilot's seed are
 *  forgotten, so the game boots as a first launch and is asked the first-run privacy question
 *  every run. HISTORY KEPT ONLY WHERE A LEG NEEDS IT: the --plots reboot leg boots the game a
 *  second time inside one run without setupRig, on purpose with the same identity and config,
 *  because it proves the server remembers the plot THAT identity was given. */
function forgetSandboxIdentity() {
  const { gone, error } = RID.forgetIdentity(RIG);
  if (error) refuse([`ERROR: could not forget the sandbox's identity: ${error}`, "  a run must start as a brand-new identity (BUG-316)"]);
  log(`     a brand-new identity: ${gone.length ? `forgot ${gone.join(" and ")}` : "the sandbox had none yet"}`);
  return gone;
}

function setupRig() {
  fs.mkdirSync(DEBUG, { recursive: true });
  fs.mkdirSync(path.join(RIG, "logs"), { recursive: true });
  // portable.txt: identity/config/saves stay inside the rig, and the dev
  // autopilot runs (it refuses against a real installed identity).
  fs.writeFileSync(path.join(RIG, "portable.txt"), "verify-copresence rig\n");
  // no_focus.txt: the engine boots background even if the env var is lost.
  fs.writeFileSync(path.join(RIG, "no_focus.txt"), "engine marker: boot background, never steal focus.\n");
  ensureJunction(path.join(RIG, "data"), path.join(REPO, "data"));
  ensureJunction(path.join(RIG, "assets"), path.join(REPO, "assets"));
  if (!fs.existsSync(EXE)) refuse([`ERROR: exe not found: ${EXE}`, "  build one first: cargo build --features native --release"]);
  // Stop anything left running from the rig copy, then wait out the lock it
  // leaves on the file (the 2026-10-04 --plots EBUSY between join orders).
  copyExeIntoRig(EXE, RIG_EXE, { stop: killRigProcesses, log });
  // What boots is the copy, so the copy must be what the gate judged (BUG-133).
  requireBootCopy(RIG_EXE, fresh, "verify-copresence");
  // After the copy, which stopped any game left running from it (it could write config.json again).
  forgetSandboxIdentity();
  // The DXC shader compiler dlls, from beside the exe or else the repo root
  // (target/release has none; the repo root does). Without them the game
  // falls back to FXC, and on 2026-10-03 this rig's first run sat in FXC's
  // pipeline compile for over three minutes, past the autopilot's wait.
  // One shared lookup, scripts/lib/dxc-dlls.js, which logs which folder it
  // used or that it found neither.
  DXC.copyDxcDlls({ exe: EXE, repo: REPO, dest: RIG, log });
  for (const f of fs.readdirSync(DEBUG)) {
    if (/\.png$/.test(f) || /_done\.json(\.tmp)?$/.test(f) || WR.isRequestLeftover(f)) fs.unlinkSync(path.join(DEBUG, f));
  }
  if (fs.existsSync(LOG)) fs.truncateSync(LOG, 0);
}

// ── IPC helpers (the same file-drop protocol the other rigs use) ────────────
function clearDone(...names) {
  for (const n of names) {
    const p = path.join(DEBUG, n);
    if (fs.existsSync(p)) fs.unlinkSync(p);
  }
}
async function waitFile(name, timeoutMs, pollMs = 250) {
  const p = path.join(DEBUG, name);
  const t0 = Date.now();
  while (Date.now() - t0 < timeoutMs) {
    if (fs.existsSync(p)) {
      try {
        return JSON.parse(fs.readFileSync(p, "utf8"));
      } catch {
        // half-written; retry
      }
    }
    await sleep(pollMs);
  }
  return null;
}
// Written whole, through the one shared writer (scripts/lib/write-request.js): a side file
// renamed into place. A plain write can be read EMPTY by the game's next frame, which deletes
// it, and the request is lost with no error (verify-falls lost one so on 2026-10-20).
function req(name, body) {
  WR.writeRequest(path.join(DEBUG, name), body);
}
async function waitBoot(timeoutMs, game = null) {
  const t0 = Date.now();
  while (Date.now() - t0 < timeoutMs) {
    if (fs.existsSync(LOG)) {
      const txt = fs.readFileSync(LOG, "utf8");
      if (/PANIC/.test(txt)) throw new Error("PANIC during boot (see game.log)");
      if (/Cloud noise volumes generated|\[Boot\] first frame drawn/.test(txt)) return true;
    }
    // An exit before boot finishes, said as one (naming a hand-off if the game made one).
    if (game && game.exited()) throw new Error(`before it finished booting, ${game.describe()}`);
    await sleep(1000);
  }
  throw new Error("the exe did not finish booting in time");
}
function panicCount() {
  if (!fs.existsSync(LOG)) return 0;
  return (fs.readFileSync(LOG, "utf8").match(/PANIC/g) || []).length;
}
/** The recorder's one-frame probe: is the game in the shared world, and where
 *  is its camera? */
async function probe() {
  clearDone("remote_players_done.json");
  req("remote_players_request.json", { seconds: 0 });
  return waitFile("remote_players_done.json", 15000);
}
/** One main-UI request (debug/ui_request.json, src/engine/ipc.rs
 *  poll_ui_request): `find` a drawn text, or `click` a window pixel. */
async function ui(body, timeoutMs = 15000) {
  clearDone("ui_request_done.json");
  req("ui_request.json", body);
  return waitFile("ui_request_done.json", timeoutMs);
}
/** A window screenshot. `find` names a drawn text: the game then says where THE CAPTURED FRAME
 *  drew it (the done file's `find`, src/engine/capture_find.rs), returned as `find`. */
async function screenshot(name, find = null) {
  clearDone("screenshot_done.json");
  req("screenshot_request.json", find ? { note: `verify-copresence ${name}`, find } : { note: `verify-copresence ${name}` });
  const shot = await waitFile("screenshot_done.json", 30000);
  if (!shot || !shot.ok || !shot.path) return { ok: false, error: shot ? shot.error || "no path" : "no screenshot_done.json in 30 s" };
  const src = path.isAbsolute(shot.path) ? shot.path : path.join(RIG, shot.path);
  if (!fs.existsSync(src)) return { ok: false, error: `the game said it wrote ${shot.path}, which is not there` };
  return { ok: true, src, find: shot.find || null };
}

/** The game's environment: this shell's, minus every HUMANITY_* variable (no
 *  focus opt-in, data folder or owner key can leak in), plus the background
 *  marker. */
function gameEnv() {
  const env = {};
  for (const [k, v] of Object.entries(process.env)) if (!k.toUpperCase().startsWith("HUMANITY_")) env[k] = v;
  env.HUMANITY_NO_FOCUS = "1";
  // Run this copy, never a newer v*_HumanityOS.exe it could hand off to (BUG-133).
  env.HUMANITY_NO_HANDOFF = "1";
  return env;
}

// ── The live run ─────────────────────────────────────────────────────────────
const stamp = new Date().toISOString().replace(/[-:]/g, "").replace(/\..+/, "").replace("T", "-");
const OUT = path.join(RIG, "runs", stamp);

async function main() {
  setupRig();
  fs.mkdirSync(OUT, { recursive: true });
  const manifest = {
    kind: "verify-copresence",
    stamp,
    exe: EXE,
    binary: bootRecord(fresh, RIG_EXE),
    ...(OTHER_BUILD ? { other_build: OTHER_BUILD } : {}),
    rig: RIG,
    pose: null, // planned once the game has reported its ship (the stage step)
    distance_m: DISTANCE,
    radius_m: RADIUS,
    speed: SPEED,
    limits: LIMITS,
    relay: null,
    camera: null,
    line: null,
    walker: null,
    samples: null,
    screenshots: [],
    steps: [],
    steps_ok: {},
    foreign_before: [],
    foreign_after: [],
    panics: 0,
  };
  const save = () => fs.writeFileSync(path.join(OUT, "manifest.json"), JSON.stringify(manifest, null, 2));
  const step = (id, ok, detail, extra = {}) => {
    manifest.steps.push({ id, ok, detail, ...extra });
    save();
    log(`${ok ? "ok  " : "FAIL"} ${pad(id, 10)} ${detail}`);
    return ok;
  };

  // Everything we start, so nothing is left running whatever happens. The
  // relay has its own net (scripts/lib/throwaway-relay.js); this one covers
  // the game (started detached, so it is NOT in Node's kill-on-exit job) and
  // the walker.
  let relay = null;
  let gamePid = null;
  let game = null;
  let walker = null;
  // The builds held at BelowNormal for the capture (BUG-161). Put back when the recording comes
  // back, after an abort below, and by the guard itself on any exit (an error, Ctrl+C).
  let heldBuilds = null;
  let killed = false;
  const killAll = () => {
    if (killed) return;
    killed = true;
    if (walker && walker.exitCode === null) {
      try {
        PLAT.killTree(walker.pid, { force: true });
      } catch {}
    }
    if (gamePid) {
      if (game) game.expectExit(); // our own stop: not a hand-off to look for
      try {
        PLAT.killTree(gamePid, { force: true });
      } catch {}
    }
    killRigProcesses();
    if (relay) {
      relay.kill();
      relay.removeDir();
    }
  };
  process.on("exit", () => {
    if (!KEEP_OPEN) killAll();
  });
  // Ctrl+C and friends: exit the way an interrupted program does; the "exit"
  // handler above (and the relay helper's) then cleans up.
  for (const [sig, code] of [["SIGINT", 130], ["SIGTERM", 143], ["SIGBREAK", 149], ["SIGHUP", 129]]) {
    process.on(sig, () => process.exit(code));
  }
  const watchdog = setTimeout(() => {
    log(`TIMEOUT after ${TIMEOUT_MS / 60000} min; killing everything`);
    manifest.steps.push({ id: "timeout", ok: false, detail: `run exceeded ${TIMEOUT_MS / 60000} min` });
    manifest.panics = panicCount();

    manifest.low_impact = RN.recordFromRig(BOOT_PLAN, RIG);

    for (const l of RN.verdictLines(manifest.low_impact)) log(l);
    save();
    killAll();
    printVerdict("RESULT: ", manifest, OUT);
    process.exit(2);
  }, TIMEOUT_MS);

  const walkerOut = [];
  try {
    // ── 2. The throwaway relay.
    relay = await TR.startRelay({
      sourceExe: EXE,
      // Its copy must be the bytes the gate judged, like the rig's (BUG-133).
      expectSha256: fresh.result && fresh.result.exe_sha256,
      prefix: "verify-copresence-relay-",
      config: { server_name: "verify-copresence relay" },
    });
    // listening: what the OS showed it listening on (startRelay refuses
    // anything but loopback, so this rig never raises a firewall prompt).
    manifest.relay = { url: relay.httpUrl, pid: relay.pid, dir: relay.dir, health: relay.health, listening: relay.listening.map((r) => r.line) };
    manifest.steps_ok.relay = relay.health
      ? { ok: true, detail: `${relay.httpUrl} answered /health (pid ${relay.pid}, a copy in ${relay.dir}); ${loopbackNote(relay)}` }
      : { ok: false, detail: `${relay.httpUrl} never answered /health: ${relay.logText().slice(-400)}` };
    step("relay", manifest.steps_ok.relay.ok, manifest.steps_ok.relay.detail);
    if (!relay.health) throw new Error("the throwaway relay did not come up");

    // ── 3. The game, pointed at OUR relay.
    // gameplay.server_url: the sandbox's server is this run's throwaway relay, never one off this
    // computer (lib/rig-gameplay.js; spawnGame pins it and clears every saved server).
    game = GL.spawnGame(RIG_EXE, [], { fresh, rigName: "verify-copresence", lowImpact: BOOT_PLAN.lowImpact, log, cwd: RIG, detached: true, stdio: "ignore", env: gameEnv(), gameplay: { server_url: relay.httpUrl } });
    const child = game.child;
    gamePid = child.pid;
    fs.writeFileSync(path.join(RIG, "probe_pid.txt"), String(gamePid));
    child.unref();
    manifest.foreign_before = MG.foreignProcs({ pids: [gamePid, relay.pid], exe: RIG_EXE, gameOnly: true, ...BOOT_PLAN.own }).map(MG.describe);
    step("launch", true, `game pid ${gamePid} from ${rel(RIG_EXE)} (background, no focus)`);
    await waitBoot(180000, game);
    step("boot", true, "booted (game.log: cloud noise volumes generated, no PANIC)");
    clearDone("autopilot_done.json");
    req("autopilot_request.json", { server_url: relay.httpUrl, user_name: "CopresenceRig", character_name: "CopresenceRig" });
    const ap = await waitFile("autopilot_done.json", 300000);
    if (!ap || ap.ok !== true) {
      const last = fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8").trim().split(/\r?\n/).pop() : "(no game.log)";
      throw new Error(
        ap
          ? `the autopilot refused: ${ap.error || JSON.stringify(ap)}`
          : `the game never answered the autopilot request in 300 s (still booting? the last line of game.log: ${last})`,
      );
    }
    step("autopilot", true, `entering the world as ${ap.character_name} on ${ap.server_url}`);

    // ── 4. In the shared world, with the welcome applied: on arriving, the
    // welcome stands the player where the relay holds them (increment 1b,
    // engine/home_plot.rs), so a pose set before it would be undone by it. A
    // build from before 1b reports no `welcomed` and is read once joined.
    let pr = null;
    for (const t0 = Date.now(); Date.now() - t0 < 120000; ) {
      pr = await probe();
      if (pr && pr.ok && pr.world_loaded && pr.game_joined && pr.copresence_active && pr.welcomed !== false) break;
      await sleep(1000);
    }
    const joined = !!(pr && pr.ok && pr.world_loaded && pr.game_joined && pr.copresence_active && pr.welcomed !== false);
    manifest.steps_ok.joined = {
      ok: joined,
      detail: pr
        ? `world_loaded=${pr.world_loaded} ws_identified=${pr.ws_identified} game_joined=${pr.game_joined} copresence_active=${pr.copresence_active} welcomed=${pr.welcomed}`
        : "the recorder never answered (is this build older than the recorder?)",
    };
    step("join", joined, manifest.steps_ok.joined.detail);
    if (!joined) throw new Error("the game never joined the shared world");

    // ── 5. The camera, at a known pose, WITHOUT leaving the shared world.
    // Not the camera request: every form of it turns on dev fly mode, and fly
    // mode steps the player OUT of the shared world on purpose (lib.rs, "Dev
    // travel sync": "Engaging fly while JOINED to the shared world STEPS
    // OUT"), which despawns every other player. Seen on this rig's second run
    // (2026-10-03): "Co-presence: stepped out of the shared world (solo)" a
    // frame after the station request. The showcase request's `cam` verb moves
    // the player's body and camera and nothing else (photograph-home.js uses
    // it), so the player stays a walking member of the shared world.
    const entry = pr && pr.camera_end;
    if (entry) log(`     world entry left the camera at ${fmt(entry.pos)} yaw ${entry.yaw.toFixed(3)}`);
    // Where to stand: the clearest open floor of the game's own plot, by its own door points and the
    // furniture of the home the tree ships; the walker will come from the middle of the next home plot
    // (`homeStage`). Or --pose.
    const dp = await doorPointsOf();
    if (!dp || dp.ok !== true) throw new Error(`the game reported no door points: ${JSON.stringify(dp)}`);
    manifest.door_points = dp;
    const homes = Array.isArray(pr.ship_plots) ? pr.ship_plots.filter((p) => p.kind === TREE.home.plotKind) : [];
    const own = CS.ownPlot(dp);
    const next = homes.map((p) => dp.places.find((x) => x.id === `plot:${p.id}`)).find((x) => x && !x.own) || null;
    if (!own || !next) throw new Error(`the game reports ${homes.length} home plots (${TREE.home.plotKind}) and ${own ? "" : "no "}plot of its own: there is none for a second player`);
    const stage = CS.homeStage(dp, TREE.home, { distance: DISTANCE, radius: RADIUS, from: CS.plotMiddle(next), pose: ASKED.pose });
    if (stage.error) throw new Error(`no stage on ${own.id}: ${stage.error}`);
    const pose = poseText(stage.cam, stage.yaw, ASKED.pose ? ASKED.pose.pitch : STAGE_PITCH);
    manifest.pose = pose;
    manifest.stage = { plot: own.id, room: stage.room, clear_m: stage.clear, walker_from: next.id };
    step("stage", true, `on ${own.id}, ${stage.room}: the camera at ${fmt(stage.cam)}, everything on the stage ${stage.clear.toFixed(1)} m clear of the walls and the furniture; the walker comes from the middle of ${next.id}`);
    clearDone("showcase_done.json");
    req("showcase_request.json", { cam: pose });
    // Let the pose settle (the body lands on the floor in walking mode), then
    // read it back from the game itself, twice a second apart: the line is
    // planned from where the camera REALLY is, and only if it holds still.
    await sleep(2500);
    const p1 = await probe();
    await sleep(1000);
    const p2 = await probe();
    const c1 = p1 && p1.camera_end;
    const c2 = p2 && p2.camera_end;
    const drift = c1 && c2 ? Math.hypot(...c2.pos.map((v, i) => v - c1.pos[i])) : Infinity;
    const turn = c1 && c2 ? Math.abs(c2.yaw - c1.yaw) : Infinity;
    const plan = c2 ? planLine(c2.pos, c2.yaw, DISTANCE, RADIUS) : { error: "the game never reported its camera" };
    const asked = stage.cam;
    const off = c2 ? Math.hypot(...c2.pos.map((v, i) => v - asked[i])) : Infinity;
    manifest.camera = { requested: pose, entry: entry || null, read_back: c2 || null, off_requested_m: off };
    manifest.line = plan.error ? null : { start: plan.start, end: plan.end, center: plan.center, axis: plan.axis, radius: RADIUS };
    const held = drift < 0.01 && turn < 0.001;
    const stillIn = !!(p2 && p2.game_joined && p2.copresence_active);
    manifest.steps_ok.camera = {
      ok: !plan.error && held && stillIn && off < 0.5,
      detail: plan.error
        ? plan.error
        : `at ${fmt(c2.pos)} yaw ${c2.yaw.toFixed(3)} pitch ${c2.pitch.toFixed(3)} (asked ${pose}, ${off.toFixed(3)} m off); ` +
          `${held ? "holding still" : `NOT holding still: moved ${drift.toFixed(3)} m and turned ${turn.toFixed(4)} rad in a second`}; ` +
          `${stillIn ? "still in the shared world" : "NOT in the shared world any more"}; ` +
          `the walk: ${fmt(plan.start)} -> ${fmt(plan.end)} along ${plan.axis}, ${DISTANCE} m out`,
    };
    step("camera", manifest.steps_ok.camera.ok, manifest.steps_ok.camera.detail);
    if (!manifest.steps_ok.camera.ok) throw new Error("the camera did not hold a known pose in the shared world");

    // ── 5b. A clear view. A brand-new identity is asked to pick its privacy
    // level in a window drawn over the middle of the screen, exactly where
    // the walker crosses: on this rig's third run (2026-10-03) both
    // screenshots showed that window and no figure, while the HUD said
    // "1 here: TestBotCrosser". Answer it the way a person would: find the
    // button by its text, click it (the default, Private, is already
    // selected), then make sure the window is gone. Since BUG-316 every run is a
    // brand-new identity (forgetSandboxIdentity), so the window must be there:
    // the first-run path every new person takes is tested on every run.
    manifest.steps_ok.view = await clearFirstRunWindows({ mustAsk: true, out: OUT });
    step("view", manifest.steps_ok.view.ok, manifest.steps_ok.view.detail);

    // ── 6 + 7. Start recording, then start the walker. Every build on this computer is held
    // at BelowNormal until the recording comes back (BUG-161: a dozen compiles starved the game
    // to 6 fps and the walk read as a regression).
    heldBuilds = MG.holdBuilds({ label: "the walk past the camera" });
    clearDone("remote_players_done.json");
    req("remote_players_request.json", { seconds: RECORD_S });
    step("record", true, `recording every frame for ${RECORD_S} s of the game's frame clock`);
    const walkerArgs = [
      path.join(__dirname, "second-player.js"),
      "--server", relay.url,
      "--name", WALKER_NAME,
      "--seed", WALKER_SEED,
      "--path", "line",
      "--axis", plan.axis,
      "--center", plan.center.join(","),
      "--radius", String(RADIUS),
      "--speed", String(SPEED),
      "--seconds", String(WALK_S),
      "--look-colour", WALKER_LOOK,
    ];
    const walkerStarted = Date.now();
    walker = spawn(process.execPath, walkerArgs, { cwd: REPO, stdio: ["ignore", "pipe", "pipe"] });
    const take = (b) => {
      for (const line of String(b).split(/\r?\n/).filter(Boolean)) walkerOut.push({ at_s: (Date.now() - walkerStarted) / 1000, line });
    };
    walker.stdout.on("data", take);
    walker.stderr.on("data", take);
    const walkerExit = new Promise((r) => walker.on("exit", (code) => r(code)));
    const waitLine = async (re, timeoutMs) => {
      let ended = false;
      walkerExit.then(() => (ended = true));
      for (const t0 = Date.now(); Date.now() - t0 < timeoutMs; ) {
        const hit = walkerOut.find((o) => re.test(o.line));
        if (hit) return { hit, m: hit.line.match(re) };
        if (ended) return null;
        await sleep(50);
      }
      return null;
    };
    manifest.walker = { name: WALKER_NAME, seed: WALKER_SEED, args: walkerArgs.slice(1), id: null, start: null, exit_code: null };
    const inWorld = await waitLine(SP.IN_WORLD_RE, 40000);
    if (!inWorld) throw new Error(`the walker never got into the world: ${walkerOut.map((o) => o.line).join(" | ")}`);
    manifest.walker.id = Number(inWorld.m[1]);
    manifest.walker.start = [Number(inWorld.m[2]), Number(inWorld.m[3]), Number(inWorld.m[4])];
    // The judge's window is sound only if the approach never runs along the
    // line; checked on the start the relay really gave it.
    const clear = clearApproach(manifest.walker.start, plan);
    manifest.steps_ok.approach = {
      ok: clear,
      detail: clear
        ? `the walker started at ${fmt(manifest.walker.start)}; its straight approach to the line's start ${fmt(plan.start)} never runs along the line`
        : `the walker started at ${fmt(manifest.walker.start)}: its approach to ${fmt(plan.start)} runs along the line and could be judged as the walk; pick another --pose`,
    };
    step("walker", true, `${WALKER_NAME} in the world as entity ${manifest.walker.id}, starting at ${fmt(manifest.walker.start)}`);

    // ── 8. Two screenshots a moment apart while it crosses: a third and
    // two thirds of the way along, timed from when it reached the line
    // (plus the drawing delay). Right before each, the game is asked where it
    // drew the walker's NAMEPLATE (the ui `find` verb, exact text match: the
    // HUD's "1 here: <name>" roster line only contains the name, so it can
    // only win when no nameplate is drawn). That is the game's own word that
    // the figure is on screen, and where, independent of anyone's eyes.
    const onPath = await waitLine(/on the path at/, 15000);
    let shots = [];
    if (onPath) {
      // When the walker reached the line, by the computer's clock: the judge's
      // "on time" check counts the walker's real position from it.
      manifest.walker.on_line_epoch_ms = walkerStarted + onPath.hit.at_s * 1000;
      // The pictures (`takeShots`, shared with the meeting in the Commons).
      shots = await takeShots(WALKER_NAME, manifest.walker.on_line_epoch_ms + DRAW_DELAY_S * 1000, (2 * RADIUS) / SPEED, OUT);
    }
    manifest.screenshots = shots;
    const shotsOk = shots.length === 2 && shots.every((s) => s.file);
    manifest.steps_ok.screenshots = {
      ok: shotsOk,
      detail: onPath
        ? shots.map((s) => (s.file ? `${s.file} at ${s.s_after_reaching_line} s into the line (about ${s.expected_along_m} m along)` : `failed: ${s.error}`)).join("; ")
        : "the walker never reported reaching its line",
    };
    step("shots", shotsOk, manifest.steps_ok.screenshots.detail);
    // The nameplate was on screen at both moments, and moved across the
    // screen the way the walk goes (the walk's direction along the camera's
    // right: +X is to the right for a camera facing north; `nameplateMoves`).
    manifest.steps_ok.on_screen = nameplateMoves(shots, manifest.camera.read_back.yaw, plan.dir, WALKER_NAME);
    step("on_screen", manifest.steps_ok.on_screen.ok, manifest.steps_ok.on_screen.detail);

    // ── The walker finishes on its own; the recording ends after it.
    const code = await Promise.race([walkerExit, sleep((WALK_S + 30) * 1000).then(() => "still running")]);
    manifest.walker.exit_code = code;
    manifest.steps_ok.walker = {
      ok: code === 0,
      detail: `${WALKER_NAME} (entity ${manifest.walker.id}) walked ${WALK_S} s and exited ${code}`,
    };
    step("walked", code === 0, manifest.steps_ok.walker.detail);
    const rec = await waitFile("remote_players_done.json", (RECORD_S + 60) * 1000);
    manifest.builds_held = heldBuilds.release();
    if (!rec || rec.ok !== true) {
      step("samples", false, `no recording came back: ${JSON.stringify(rec && rec.error)}`);
    } else {
      fs.copyFileSync(path.join(DEBUG, "remote_players_done.json"), path.join(OUT, "samples.json"));
      manifest.samples = "samples.json";
      manifest.recording = {
        frame_count: rec.frame_count,
        recorded_s: rec.recorded_s,
        wall_s: rec.wall_s,
        truncated: rec.truncated,
        game_joined: rec.game_joined,
      };
      step("samples", true, `${rec.frame_count} frames over ${rec.recorded_s.toFixed(2)} s of frame clock (${rec.wall_s.toFixed(2)} s wall) -> samples.json`);
    }
  } catch (e) {
    manifest.steps.push({ id: "abort", ok: false, detail: String(e.message || e) });
    log(`ABORT ${e.message || e}`);
  }
  // An abort mid-capture: put the builds back now (release is idempotent; a finished hold
  // just hands back its record).
  if (heldBuilds) manifest.builds_held = heldBuilds.release();
  clearTimeout(watchdog);
  manifest.foreign_after = MG.foreignProcs({ pids: [gamePid, relay && relay.pid].filter(Boolean), exe: RIG_EXE, gameOnly: true, ...BOOT_PLAN.own }).map(MG.describe);
  manifest.panics = panicCount();

  manifest.low_impact = RN.recordFromRig(BOOT_PLAN, RIG);

  for (const l of RN.verdictLines(manifest.low_impact)) log(l);
  // BUILT-IN DATA (BUG-133): the game's game.log and the relay's log, each line
  // where a loader served the exe's own copy of a data file instead of the tree's.
  manifest.builtin_data = [
    ...GL.builtinDataLines(fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8") : ""),
    ...(relay ? GL.builtinDataLines(relay.logText()).map((l) => `relay: ${l}`) : []),
  ];
  fs.writeFileSync(path.join(OUT, "walker.log"), walkerOut.map((o) => `${o.at_s.toFixed(2)}s ${o.line}`).join("\n") + "\n");
  try {
    fs.copyFileSync(LOG, path.join(OUT, "game.log"));
  } catch {}
  if (relay) {
    try {
      fs.copyFileSync(relay.logPath, path.join(OUT, "relay.log"));
    } catch {}
  }
  save();
  if (!KEEP_OPEN) killAll();
  else
    log(
      `--keep-open: the game (pid ${gamePid}) is still running; the relay stopped with this script (its helper cleans it up on exit), ` +
        `so the game shows no other player now. ${PLAT.killCommand(gamePid, { tree: true, force: true })}`,
    );
  const outcome = printVerdict("RESULT: ", manifest, OUT);
  if (outcome === "contaminated") contaminatedHelp(OUT);
  else if (outcome !== "pass") {
    console.log("What to do:");
    console.log(`  1. read the first FAIL line above and the step log above it: each says what it saw`);
    if (fs.existsSync(path.join(OUT, "shot_a.png"))) console.log(`  2. look at ${rel(path.join(OUT, "shot_a.png"))} and shot_b.png: is the teal figure there?`);
    if (fs.existsSync(path.join(OUT, "samples.json"))) console.log(`  3. samples.json holds every frame's drawn position and phase (Interpolating, Extrapolating, Holding)`);
    console.log(`  4. read walker.log, relay.log ("Game:" lines) and game.log (any PANIC) in ${rel(OUT)}`);
    console.log(`  5. re-judge without booting: node scripts/verify-copresence.js --dry-verdict ${rel(path.join(OUT, "manifest.json"))}`);
    console.log("");
  }
  process.exit(OUTCOME_EXIT[outcome]);
}

/** What to do about a CONTAMINATED run (BUG-161): nothing failed, and nothing passed either. */
function contaminatedHelp(out) {
  console.log("What to do (CONTAMINATED: this is NOT a pass, and nothing failed):");
  console.log("  1. the CONTAMINATED line above names the frame rate and the longest frame: the machine was starved");
  console.log("     while the walk was recorded, so whether the drawing keeps the walker's speed could not be told");
  console.log("  2. the rig already held every cargo, rustc, link and cl at BelowNormal during the capture (builds held,");
  console.log("     above); look for what else was busy: tasklist /v, Task Manager's CPU column, another rig");
  console.log("  3. run it again when the machine is quieter. A FAIL is still a FAIL: only a speed check whose every");
  console.log("     off-pace frame came right after a stalled frame reads CONTAMINATED");
  console.log(`  4. re-judge without booting: node scripts/verify-copresence.js --dry-verdict ${rel(path.join(out, "manifest.json"))}`);
  console.log("");
}

// ── --plots: homes on plots, in both join orders (increments 1b and 2) ───────
//
// One run per join order, each with its own relay (so the plots start free)
// and its own boot of the game (one GPU: the runs never overlap):
//   walker-first  the walker joins before the game boots, so it claims the
//                 first plot (p1) and the game the second (p2): the game must
//                 move its home off the default plot it built at boot.
//   game-first    the game joins first and keeps the default plot (p1); the
//                 walker arrives second, on p2.
// In both, the walker walks a line from its own spawn along +Z, back and forth
// for as long as it runs (--center auto starts the path at its spawn when it
// holds a plot), and the game records every frame where it drew it. Then the
// two MEET IN THE COMMONS (increment 2), and the 1b legs and the second boot
// follow (see the header).

const PLOTS_WALKER_NAME = "TestBotPlots"; // the TestBot prefix keeps it off the member list
const PLOTS_WALKER_SEED = "verify-copresence-plots-walker";
// The guest order's second scripted player (the increment 2 review, finding 2): with it and the
// plots walker holding the first two plots, and the households below the rest, the game comes in
// after them all, a guest.
const GUEST_SECOND_NAME = "TestBotPlotsTwo";
const GUEST_SECOND_SEED = "verify-copresence-plots-walker-two";
// THE REST OF THE SHIP, for the guest order (56 homes since 2026-12-23):
// households of second-player.js, FILL_AT_ONCE at a time, each taking the next free plot and stepping
// out again (a plot once given is held whether or not its holder stands in the world), until one
// is given none. Each comes from an address of its own (`--forwarded-for`, FILL_NET.<n>): the
// relay signs up at most five new accounts an hour from one address (src/relay/handlers/
// sign_ups.rs), reading it from X-Forwarded-For as nginx writes it in front of
// the live relay, and the rig's two walkers and the game already share the one every socket
// with no header has. FILL_MAX stops a ship that never fills.
const FILL_NAME = "TestBotPlotsFill"; // the TestBot prefix keeps them off the member list
const FILL_SEED = "verify-copresence-plots-fill";
const FILL_NET = "10.77.0";
/** The name the walkers from an address of their own sign for (second-player.js --as-host): the
 *  relays below have it in PUBLIC_HOSTS, and no real server can have it (RFC 2606). */
const OUTSIDE_HOST = "copresence.example";
const FILL_AT_ONCE = 8;
const FILL_MAX = 200;
// How long the guest leg's dropped connection stays down, seconds: long enough for the rig to
// walk the camera into the home that came back, far inside the relay's 90 s grace (its entity is
// alive when the game joins again, so the welcome says rejoin). The relay sees the old socket
// go within a moment: the dropped link's thread ends on the next message it is sent.
const GUEST_DROP_HOLD_S = 12;
/** One back-and-forth of the walker's line, seconds (second-player.js walks
 *  2r out and 2r back). */
const CYCLE_S = (4 * RADIUS) / SPEED;
/** Long enough to hold one whole forward leg (2r / speed) wherever in the
 *  cycle the recording happens to start, plus the drawing delay and margins. */
const PLOTS_RECORD_S = Math.ceil(CYCLE_S + (2 * RADIUS) / SPEED + 4);

// THE MEETING (increment 2 of docs/design/ship-homes-and-logistics.md). Where the game stands and
// the line the walker walks in front of it are planned from the game's door points once it has joined
// (copresence-stage.js `meetingStage`: a clear stage in the shared place both homes reach soonest,
// both routes reaching it without running along the line), or named by --meet-pose.
/** Where --build stands its camera in the Commons (PARKED: this is the seed ship's Commons). */
const BUILD_POSE = "76,1.7,64,3.14159265,-0.05";
/** The longest leg between two points of the game's walks (doorRoute's steps), metres. Since
 *  increment 4 the game WALKS them (the showcase `walk_to` verb, at WALK_MPS): the relay's speed
 *  check corrects a jump nobody could make, which the `cam` verb's 40 m teleports had been under
 *  the old 100 m rule. */
const MEET_STEP_M = 40;
// How long the crew look records, seconds of the game's frame clock.
const CREW_RECORD_S = 6;
// How long the game's crew figures are recorded after the step back in and after Respawn.
const CREW_AFTER_S = 4;
// How long the look waits for a crew member's nameplate to come on screen (the crew walk between
// the aisle and the mess hall; all of them can be past 40 m at once for a while).
const CREW_LOOK_WAIT_S = 45;
/** How fast the walker walks its route out of its home to the meeting, m/s: a brisk walk. A long way
 *  round is hurried just enough to fit in one recording (copresence-stage.js `meetPace`). */
const MEET_ROUTE_SPEED = 3;

/** A clear view: answer every first-run window drawn over the middle of the
 *  screen (FIRST_RUN_BUTTONS) the way a person would, by finding its button by
 *  its text and clicking it, then check it is gone. A sandbox that answered it in
 *  an earlier run finds nothing to click. Returns { ok, detail }. (Shared by the
 *  default rig's step 5b and the meeting in the Commons: on the first --plots run
 *  of increment 2 the autopilot's walker-first game had never been asked, and both
 *  pictures of the meeting showed the privacy window and 0 teal pixels.)
 *  `mustAsk`: the game is a brand-new identity that has just connected (forgetSandboxIdentity),
 *  so the window MUST be there: not finding it fails, as a first run that skipped the question
 *  would (BUG-316: the rig had not met this window since its first run). */
async function clearFirstRunWindows({ mustAsk = false, out = null } = {}) {
  const cleared = [];
  // The game's own answers to each find and click, kept in the manifest as the evidence.
  const answers = [];
  let ok = true;
  for (const label of FIRST_RUN_BUTTONS) {
    const f = await ui({ action: "find", text: label });
    if (!f || f.ok !== true) {
      ok = false;
      cleared.push(`could not ask about "${label}": ${JSON.stringify(f)}`);
      continue;
    }
    if (!f.found || f.text !== label) {
      if (mustAsk) ok = false;
      cleared.push(mustAsk ? `"${label}" not on screen, though a brand-new identity must be asked` : `"${label}" not on screen`);
      continue;
    }
    const click = await ui({ action: "click", pos: f.pos_px });
    await sleep(800);
    const again = await ui({ action: "find", text: label });
    const gone = !!(again && again.ok === true && !(again.found && again.text === label));
    ok = ok && gone;
    // The picture of what stood over the button, taken at once (a toast lives seconds): copied
    // into the run's folder as view_fail.png when the caller names it.
    let picture = null;
    if (!gone) {
      const shot = await screenshot("view_fail");
      if (shot.ok && out) {
        fs.copyFileSync(shot.src, path.join(out, "view_fail.png"));
        picture = "view_fail.png";
      } else picture = shot.ok ? shot.src : shot.error;
    }
    answers.push({ label, find: f, click, again, picture });
    // When it stays, what took the press, in the game's own words (engine/ipc.rs
    // complete_ui_request: the layer on top at the pointer and the widget the press landed on).
    const took =
      click && click.ok === true
        ? `; the press landed on ${JSON.stringify(click.press_lands_on ?? null)}, the layer on top there ${JSON.stringify(click.layer_at_pointer ?? null)}, egui's pointer at ${JSON.stringify(click.egui_pointer_px ?? null)} px`
        : `; the click answered ${JSON.stringify(click)}`;
    cleared.push(gone ? `clicked "${label}" at ${fmt(f.pos_px)} px; its window is gone` : `clicked "${label}" at ${fmt(f.pos_px)} px but it is STILL drawn${took}`);
  }
  return { ok, detail: cleared.join("; "), answers };
}

/** The game's door points (debug/door_points_request.json, crates/humanity-ship/src/door_points.rs). */
async function doorPointsOf() {
  clearDone("door_points_done.json");
  req("door_points_request.json", {});
  return waitFile("door_points_done.json", 15000);
}

/** Two screenshots a moment apart while the walker crosses its line: a third
 *  and two thirds of the way along, timed from when it reached the line plus
 *  the drawing delay. Right before each, the game is asked where it drew the
 *  walker's NAMEPLATE (the ui `find` verb, exact text): the game's own word that
 *  the figure is on screen at the moment chosen, and where (`nameplate`, which
 *  `nameplateMoves` reads). The capture itself names it too, so the game says
 *  where THE PICTURE'S OWN FRAME drew it (`nameplate_in_picture`, the screenshot
 *  request's `find`, src/engine/capture_find.rs), which `figureVisible` reads.
 *  Copies each PNG into `out` as `<prefix>shot_a.png` and `<prefix>shot_b.png`. */
async function takeShots(name, onLineAt, passS, out, prefix = "") {
  const shots = [];
  for (const [label, share] of [["shot_a", 0.3], ["shot_b", 0.65]]) {
    const due = onLineAt + share * passS * 1000;
    if (Date.now() < due) await sleep(due - Date.now());
    const np = await ui({ action: "find", text: name });
    const requested = (Date.now() - onLineAt) / 1000;
    // The picture, and where its own frame drew the name. A find before or after the request
    // cannot stand in for it (2026-11-21): a window capture waits for 16 settled frames, 1 to 3 s
    // on a busy machine, and the walker turned at its line's end inside that time, so the names
    // asked before and after the capture both stood near 77.1 to 77.7 m while the picture showed
    // the walker near 79 m, outside the box between them (runs 20261121-230950 and -232752).
    const s = await screenshot(`${prefix}${label}`, name);
    // When the capture was done, by the computer's clock: the capture's own long frame (400+ ms
    // on a busy machine) is the rig disturbing the drawing, so the meeting judges its walk on a
    // forward leg after the last of them (meetChecks).
    const taken = Date.now();
    const nameplate = np && np.found && np.text === name ? { pos_px: np.pos_px, rect_px: np.rect_px } : null;
    const pf = s.ok ? s.find : null;
    // null: the picture's frame drew no such name (the whole picture is then counted); absent
    // from the record only when the capture failed.
    const nameplateInPicture = pf && pf.found && pf.text === name ? { pos_px: pf.pos_px, rect_px: pf.rect_px } : null;
    const npNote = np ? (np.found ? `found "${np.text}"` : "not drawn") : "no answer";
    const pfNote = pf ? (pf.found ? `found "${pf.text}"` : "not drawn") : "no answer";
    const rec = { nameplate, nameplate_in_picture: nameplateInPicture, nameplate_find: npNote, picture_find: pfNote, taken_epoch_ms: taken };
    if (s.ok) {
      fs.copyFileSync(s.src, path.join(out, `${prefix}${label}.png`));
      shots.push({ file: `${prefix}${label}.png`, s_after_reaching_line: Number(requested.toFixed(2)), expected_along_m: Number((SPEED * requested).toFixed(2)), ...rec });
    } else {
      shots.push({ file: null, error: s.error, ...rec });
    }
  }
  return shots;
}

/** THE CREW LOOK (ship homes increment 3). From `from` (where the meeting and the jump left the game)
 *  the game walks, in steps the relay accepts, to the place the crew work in, to the spot most of them
 *  are seen at work from (`crewStage`, or --crew-pose), and stands facing them. Then, until a crew member's nameplate is on
 *  screen (up to CREW_LOOK_WAIT_S: the crew walk between the aisle and the mess hall, and the
 *  HUD names one only within 40 m), it takes one recorder frame (where each crew member is
 *  drawn) and asks for each one's nameplate (the ui `find` verb). Once one is named it
 *  photographs (crew.png) and then, straight after the picture, takes ONE recorder frame
 *  (where each crew member is drawn) and asks for every nameplate again: the positions, names
 *  and picture the judge reads are of that moment, not of the waiting loop (the review of
 *  increment 3, finding 14: a crew member recorded 5 m from the camera had walked on toward
 *  the mess hall by the time crew.png was taken). Then the same view without the crew
 *  (2026-11-21): the showcase `crew_figures` "hidden" leaves their figures out, the camera held
 *  where it stands, crew_without.png is taken, one more recorder frame says where the camera
 *  stood for it, and the crew are shown again. It records CREW_RECORD_S seconds
 *  (crew_samples.json). Returns what judgeCrew's look needs (what each crew member's figure
 *  changed inside its box is counted from the two pictures by `crewChecks`, so --dry-verdict
 *  counts it again). */
async function crewLook({ out, dp, on, from, walkRoute, turnTo, step, showcase }) {
  const place = CS.crewPlace(dp, TREE.crew);
  const stage = crewStageFrom(dp, on, place, from);
  const box = place ? { id: place.id, min: place.min, max: place.max } : null;
  if (stage.error) {
    step("crew_walk", false, `no crew look from ${fmt(from)}: ${stage.error}`);
    return { error: stage.error, place: box };
  }
  const pitch = ASKED.crew ? ASKED.crew.pitch : STAGE_PITCH;
  const pose = poseText(stage.cam, stage.yaw, pitch);
  const route = { points: stepsAlong(from, stage.waypoints, MEET_STEP_M) };
  step("crew_stage", true, `in ${place.id}, ${fmt(stage.cam)} facing ${stage.yaw.toFixed(2)} rad: ${stage.who} of ${TREE.crew.length} crew members work in view of it; ${stage.length.toFixed(0)} m to walk`);
  await walkRoute(route.points, stage.yaw, pitch, "crew");
  // There already: this only turns the camera (no move; refused if the walk stopped short).
  await turnTo(pose);
  await sleep(2500);
  const t0 = Date.now();
  let seen = [];
  let cam = null;
  let frames = 0;
  while (Date.now() - t0 < CREW_LOOK_WAIT_S * 1000) {
    const pr = await probe();
    const fr = pr && pr.frames && pr.frames[0];
    frames++;
    if (pr && pr.camera_end) cam = [...pr.camera_end.pos, pr.camera_end.yaw, pr.camera_end.pitch];
    seen = [];
    for (const c of (fr && fr.crew) || []) {
      const fd = await ui({ action: "find", text: c.name });
      const found = !!(fd && fd.found && fd.text === c.name);
      seen.push({ name: c.name, id: c.id, pos: c.pos, found, pos_px: found ? fd.pos_px : null });
    }
    if (seen.some((s) => s.found)) break;
    await sleep(2000);
  }
  const waited = (Date.now() - t0) / 1000;
  const shot = await screenshot("crew");
  if (shot.ok) fs.copyFileSync(shot.src, path.join(out, "crew.png"));
  // The moment of the picture: one recorder frame straight after it (where each crew member is
  // drawn, and the camera), then each nameplate (a crew member walks 1.1 m/s, so these, not
  // the waiting loop's, are what the picture shows). Where a name was on screen just BEFORE
  // the picture is kept beside it (`pos_px_before`): the figure is under one of the two.
  const before = new Map(seen.filter((x) => x.found).map((x) => [x.name, x.pos_px]));
  const after = await probe();
  const fa = after && after.frames && after.frames[0];
  if (after && after.camera_end) cam = [...after.camera_end.pos, after.camera_end.yaw, after.camera_end.pitch];
  if (fa && Array.isArray(fa.crew)) {
    seen = [];
    for (const c of fa.crew) {
      const fd = await ui({ action: "find", text: c.name });
      const found = !!(fd && fd.found && fd.text === c.name);
      // `rect`: the box its figure filled on the screen this frame (ipc.rs `crew_screen_rect`).
      seen.push({ name: c.name, id: c.id, pos: c.pos, rect: Array.isArray(c.rect) ? c.rect : null, found, pos_px: found ? fd.pos_px : null, pos_px_before: before.get(c.name) || null });
    }
  }
  // The same view without the crew (2026-11-21): what the crew's figures change in the picture
  // is what crew.png and this one differ by, inside each one's box. The camera stays where the
  // rig parked it; the frame after says where it stood, and the judge refuses a moved one.
  let bare = { ok: false, error: "crew.png was not taken" };
  let camWithout = null;
  if (shot.ok) {
    await showcase({ crew_figures: "hidden" });
    await sleep(600);
    bare = await screenshot("crew_without");
    if (bare.ok) fs.copyFileSync(bare.src, path.join(out, "crew_without.png"));
    const pw = await probe();
    if (pw && pw.camera_end) camWithout = [...pw.camera_end.pos, pw.camera_end.yaw, pw.camera_end.pitch];
    await showcase({ crew_figures: "shown" });
  }
  step("crew_without", bare.ok && !!camWithout, bare.ok ? `crew_without.png from ${camWithout ? fmt(camWithout.slice(0, 3)) : "(no camera)"}` : `no picture without the crew: ${bare.error}`);
  const named = seen.filter((s) => s.found).map((s) => s.name);
  step("crew_look", named.length > 0 && shot.ok, `from ${cam ? fmt(cam.slice(0, 3)) : "(no camera)"} after ${waited.toFixed(1)} s (${frames} looks): ${seen.length} crew drawn, named on screen: ${named.join(", ") || "none"}; ${shot.ok ? "crew.png" : `no picture: ${shot.error}`}`);
  clearDone("remote_players_done.json");
  req("remote_players_request.json", { seconds: CREW_RECORD_S });
  const rec = await waitFile("remote_players_done.json", (CREW_RECORD_S + 60) * 1000);
  const samples = rec && rec.ok === true ? "crew_samples.json" : null;
  if (samples) fs.copyFileSync(path.join(DEBUG, "remote_players_done.json"), path.join(out, samples));
  step("crew_samples", !!samples, samples ? `${rec.frame_count} frames over ${rec.recorded_s.toFixed(2)} s -> ${samples}` : `no recording came back: ${JSON.stringify(rec && rec.error)}`);
  return { pose, place: box, route: route.points, cam, cam_without: camWithout, seen, shot: shot.ok ? "crew.png" : null, shot_without: bare.ok ? "crew_without.png" : null, samples, waited_s: Number(waited.toFixed(1)) };
}

/** The first plot the relay hands out, by the game's report of the ship: the first of the kind a player
 *  who asks for no start is given. null when none is reported. */
const firstHomePlot = (plots) => ((plots || []).find((p) => p.kind === TREE.home.plotKind) || { id: null }).id;

/** The walk from `from` to `to` in steps, through the doors and round what stands in the way (`on`,
 *  copresence-stage.js `furnished`). Throws when there is none, saying why. */
const routeTo = (on, from, to) => {
  const r = doorRoute(on.route, from, to, MEET_STEP_M);
  if (r.error) throw new Error(`no way to walk from ${fmt(from)} to ${fmt(to)}: ${r.error}`);
  return r.points;
};

/** The crew look's stage, walked to from `from` (copresence-stage.js `crewStage`). */
const crewStageFrom = (dp, on, place, from) => CS.crewStage(dp, on, CS.crewSites(dp, TREE.crew, TREE.shared), { place, from, pose: ASKED.crew });

/** Record CREW_AFTER_S seconds of what the game draws (every frame's players and crew) into
 *  `file` in the evidence folder, after the step back into the shared world or after Respawn:
 *  net::sync drops every crew figure when the game leaves and stands them again from the
 *  welcome, so a crew figure drawn wrong only then would otherwise not be seen (the review of
 *  increment 3, finding 16). Returns the file name, or null when no recording came back. Beside it the
 *  caller records whom it must show (`crewExpected`). */
async function recordCrewAfter(file, stepId, out, step) {
  clearDone("remote_players_done.json");
  req("remote_players_request.json", { seconds: CREW_AFTER_S });
  const rec = await waitFile("remote_players_done.json", (CREW_AFTER_S + 60) * 1000);
  const ok = !!(rec && rec.ok === true);
  if (ok) fs.copyFileSync(path.join(DEBUG, "remote_players_done.json"), path.join(out, file));
  step(stepId, ok, ok ? `${rec.frame_count} frames over ${rec.recorded_s.toFixed(2)} s -> ${file}` : `no recording came back: ${JSON.stringify(rec && rec.error)}`);
  return ok ? file : null;
}

/** The crew the relay tells a player standing at `at` about wherever they are working (its `in_view_m`):
 *  the names a recording made there must show. From the first home plot the far end of the mess hall is
 *  past the relay's view. */
const crewExpected = (dp, at) => (at ? CS.crewInView(CS.crewSites(dp, TREE.crew, TREE.shared), at, farViewM() + FAR_VIEW_MARGIN_M) : []);

/** The crew checks of a --plots run (ship homes increment 3), from its manifest and evidence
 *  folder: every recording's crew rows (the walk at home, the meeting, the crew look), the
 *  ship's plots, the Commons from the door points, the number of crew the tree's crew.ron had
 *  (recorded at the run), and the crew look with, for each crew member, the pixels inside its
 *  box on the screen that crew.png and crew_without.png differ by, and the same count outside
 *  every box (the control). */
function crewChecks(m, dir) {
  const read = (name) => {
    const p = name ? path.join(dir, name) : null;
    return p && fs.existsSync(p) ? JSON.parse(fs.readFileSync(p, "utf8")).frames || [] : [];
  };
  const look = m.crew_look || null;
  const recordings = [
    { name: m.samples || "samples.json", frames: read(m.samples) },
    { name: (m.meet && m.meet.samples) || "meet_samples.json", frames: read(m.meet && m.meet.samples) },
    { name: (look && look.samples) || "crew_samples.json", frames: read(look && look.samples) },
    // A few seconds after stepping back into the world and after Respawn, where net::sync drops
    // and stands every crew figure again (the review of increment 3, finding 16): judged like
    // the rest, and each must draw the crew in view of there again (`crew_back_after_rejoin`).
    { name: (m.rejoin && m.rejoin.crew_samples) || "rejoin_crew_samples.json", frames: read(m.rejoin && m.rejoin.crew_samples), after: "the step back in", expect: m.rejoin && m.rejoin.crew_expected },
    { name: (m.respawn && m.respawn.crew_samples) || "respawn_crew_samples.json", frames: read(m.respawn && m.respawn.crew_samples), after: "Respawn", expect: m.respawn && m.respawn.crew_expected },
  ];
  let seen = [];
  let control = null;
  if (look && Array.isArray(look.seen)) {
    const decode = (name) => (name && fs.existsSync(path.join(dir, name)) ? png.decode(fs.readFileSync(path.join(dir, name))) : null);
    const pic = decode(look.shot);
    const bare = decode(look.shot_without);
    // Each crew member's box, as the game drew it at the moment of crew.png; with no box (a run
    // from before 2026-11-21) or no pictures, nothing is counted and the look is not seen.
    seen = look.seen.map((s) => ({ ...s, drawn: pic && bare && Array.isArray(s.rect) ? crewDrawnPixels(pic, bare, s.rect).count : null }));
    control = crewPictureControl(pic, bare, look.seen.map((s) => s.rect).filter(Array.isArray));
  }
  // The place the crew work in: the look's own, not the meeting's, which is another place on the ring.
  const commons = look && look.place ? look.place : null;
  return judgeCrew({
    recordings,
    plots: m.plots,
    commons,
    // Every wall a person walks against on the deck, from the door points (`groundWalls`:
    // the crew stand on the deck): no crew figure may be drawn in one (the review of increment 3,
    // finding 15).
    walls: m.door_points ? groundWalls(m.door_points) : null,
    expectCrew: m.expect_crew,
    look: look && !look.error ? { cam: look.cam, cam_without: look.cam_without || null, frames: read(look.samples), seen, control } : null,
  }).checks;
}

/** How many crew members the tree's data/npc/crew.ron stands (the relay stands every one). */
function crewInTree() {
  const text = fs.readFileSync(path.join(REPO, "data", "npc", "crew.ron"), "utf8");
  return (text.match(/^\s*name:\s*"/gm) || []).length;
}

/** The figure is VISIBLE in both pictures, not just drawn: its teal body
 *  counted under where THE PICTURE'S OWN FRAME put its nameplate
 *  (`nameplate_in_picture`, takeShots; the whole picture when that frame drew
 *  no nameplate). Computed from the PNGs, so --dry-verdict re-checks it.
 *  Returns { ok, detail }.
 *
 *  A record without the picture's own answer is not judged (2026-11-21): the
 *  names asked before and after a capture are about other frames, and on a busy
 *  machine the walk turned between them, so the box between them missed a figure
 *  in plain view. Seen red so on runs 20261121-230950 and -232752 (walker-first):
 *  "meet_shot_b.png: 29 teal px under its nameplate (x 1133 before the capture,
 *  1086 after)" and "0 teal px ... (x 1115 before the capture, 1034 after)", with
 *  827 and 824 teal px in those pictures, centred at x 984 and 844. */
function figureVisible(shots, dir) {
  const seenIn = (shots || []).map((sh) => {
    if (!sh.file || !fs.existsSync(path.join(dir, sh.file))) return { file: sh.file, ok: false, note: "no picture" };
    if (!("nameplate_in_picture" in sh) || !/^(found|not drawn)/.test(sh.picture_find || "")) {
      return { file: sh.file, ok: false, note: `the game never said where this picture's frame drew the nameplate (${sh.picture_find || "not recorded"}): the screenshot request's find, src/engine/capture_find.rs` };
    }
    const at = sh.nameplate_in_picture ? sh.nameplate_in_picture.pos_px : null;
    const f = figurePixels(png.decode(fs.readFileSync(path.join(dir, sh.file))), at);
    const where = at ? `under its nameplate in the picture (x ${at[0].toFixed(0)})` : "in the whole picture (its frame drew no nameplate)";
    return { file: sh.file, ok: f.count >= FIGURE_MIN_PX, note: `${f.count} teal px ${where}${f.centroid ? ` (centre x ${f.centroid[0].toFixed(0)})` : ""}` };
  });
  return {
    ok: seenIn.length === 2 && seenIn.every((x) => x.ok),
    detail: seenIn.length ? `${seenIn.map((x) => `${x.file}: ${x.note}`).join("; ")} (at least ${FIGURE_MIN_PX} each)` : "no screenshots",
  };
}

/** The nameplate was on screen at both moments and moved across the screen the
 *  way the walk goes (the walk's direction along the camera's right). */
function nameplateMoves(shots, yaw, dir, name) {
  const [na, nb] = [shots[0] && shots[0].nameplate, shots[1] && shots[1].nameplate];
  const sideways = dir[0] * Math.cos(yaw) + dir[2] * Math.sin(yaw); // camera right = (cos yaw, 0, sin yaw); +1: walks right
  const ok = !!(na && nb && (nb.pos_px[0] - na.pos_px[0]) * sideways > 0);
  return {
    ok,
    detail:
      na && nb
        ? `${name}'s nameplate drawn at x ${na.pos_px[0].toFixed(0)} px then x ${nb.pos_px[0].toFixed(0)} px, moving ${sideways > 0 ? "right" : "left"} as the walk goes` + (ok ? "" : ": WRONG WAY or not at all")
        : `nameplate at the two screenshots: ${shots.map((s) => s.nameplate_find).join(", ") || "never asked"}`,
  };
}

/** The meeting's checks (increment 2), from the manifest's `meet` record and
 *  its samples: the rig's own steps, judgeMeet (the game's way in, the walker's
 *  way out through its corridor, each seeing the other), the walk itself with
 *  the VIEW (judgeCopresence, checkView on), and both pictures. All ids start
 *  meet_. Re-runs from the manifest. */
function meetChecks(m, dir) {
  const checks = [];
  const add = (id, ok, detail) => checks.push({ id: `meet_${id}`, ok: !!ok, detail });
  const s = m.steps_ok || {};
  const meet = m.meet;
  if (!meet) {
    add("ran", false, (s.meet && s.meet.detail) || "the meeting never ran");
    return checks;
  }
  add("camera_parked", s.meet_camera && s.meet_camera.ok, s.meet_camera ? s.meet_camera.detail : "never parked");
  // A missing record FAILS (increment 2 review, finding 15: it used to leave the check out).
  add("view_clear", s.meet_view && s.meet_view.ok, s.meet_view ? s.meet_view.detail : "not recorded: the first-run windows were never cleared at the meeting");
  add("route_clear", meet.route_clear, `the walker's route ${(meet.walker_route || []).map((p) => `(${p.map((v) => Number(v).toFixed(1)).join(", ")})`).join(" -> ")} ${meet.route_clear ? "never runs along the line" : "RUNS ALONG THE LINE and could pass for the walk"}`);
  const samplesPath = meet.samples ? path.join(dir, meet.samples) : null;
  const frames = samplesPath && fs.existsSync(samplesPath) ? JSON.parse(fs.readFileSync(samplesPath, "utf8")).frames || [] : [];
  const walker = { id: meet.walker ? meet.walker.id : null, name: (meet.walker && meet.walker.name) || "TestBotPlots" };
  const walkerDrawn = [];
  for (const fr of frames) for (const p of fr.players || []) if (walker.id !== null && Number(p.id) === Number(walker.id)) walkerDrawn.push(p.pos.map(Number));
  // The walls every route and the view are checked against: the door points the game reported,
  // the ground storey's (every route walks the deck; a wall upstairs is over its head).
  const walls = (m.door_points && groundWalls(m.door_points)) || undefined;
  // The first walker, at home, is who says what the relay passed on: from that far away it is told
  // only so often.
  const listener = (meet.walker_route || [])[0];
  const farM = listener ? Math.max(0, ...(meet.gameSteps || []).map((p) => Math.hypot(p[0] - listener[0], p[2] - listener[2]))) : 0;
  for (const c of judgeMeet({ ...meet, walls, walkerDrawn, toldEveryS: toldEveryS(farM), gameWalkMps: WALK_MPS }).checks) checks.push(c);
  if (frames.length && meet.line) {
    // The walk is judged on the first forward leg AFTER the pictures (the walker walks the line
    // back and forth): each capture holds the game for one long frame (465 ms on a busy machine,
    // 2026-10-04), its figure buffer runs dry, and the frames after it ease back at up to 1.86 m/s
    // for a 1.4 m/s walk. That is the rig disturbing the drawing, not the drawing; the at-home
    // walk is judged on a forward leg the same way. A run with no capture times FAILS here
    // (increment 2 review, finding 15: it used to be judged on the first pass instead).
    const onLine = meet.walker ? meet.walker.on_line_epoch_ms : null;
    const shotTimes = (meet.screenshots || []).map((s) => Number(s.taken_epoch_ms)).filter(Number.isFinite);
    const legMs = ((2 * meet.line.radius) / m.speed) * 1000;
    const leg = Number.isFinite(onLine) && shotTimes.length ? forwardLegStart(onLine, m.speed, meet.line.radius, Math.max(...shotTimes) + 500) : NaN;
    const epochs = frames.map((f) => Number(f.epoch_ms)).filter(Number.isFinite);
    const whole = Number.isFinite(leg) && epochs.length && leg + legMs + 500 <= epochs[epochs.length - 1];
    add(
      "leg_recorded",
      whole,
      Number.isFinite(leg) && epochs.length
        ? `the judged forward leg starts ${((leg - onLine) / 1000).toFixed(2)} s after the walker reached the line (the first after the pictures) and lasts ${(legMs / 1000).toFixed(2)} s; the recording ran to ${((epochs[epochs.length - 1] - leg) / 1000).toFixed(2)} s past its start` +
            (whole ? "" : ": NOT all of it inside the recording")
        : !shotTimes.length
          ? "not recorded: when the pictures were taken, so the leg after them cannot be found"
          : "no time the walker reached the line, or no frame times",
    );
    if (whole) {
      const j = judgeCopresence({ frames, walker, line: meet.line, speed: m.speed, onLineEpochMs: leg, fromEpochMs: leg, checkView: true });
      for (const c of j.checks) checks.push({ ...c, id: `meet_${c.id}` });
    }
  } else {
    add("recorded", false, samplesPath ? `no frames in ${rel(samplesPath)}` : "nothing was recorded at the meeting");
  }
  const vis = figureVisible(meet.screenshots, dir);
  add("figure_visible", vis.ok, vis.detail);
  const np = nameplateMoves(meet.screenshots || [], meet.camera_yaw || 0, meet.line_dir || [1, 0, 0], walker.name);
  add("on_screen", np.ok, np.detail);
  return checks;
}

/** The --plots verdict: rig steps, the plot checks, the smoothness checks on
 *  one forward leg of the walk at home, the meeting in the Commons (with the
 *  view and the pictures), the 1b legs and the second boot. Re-runs from the
 *  manifest. */
function plotsVerdict(m, dir) {
  const checks = [];
  const add = (id, ok, detail) => checks.push({ id, ok: !!ok, detail });
  const s = m.steps_ok || {};
  add("relay_up", s.relay && s.relay.ok, s.relay ? s.relay.detail : "never started");
  // How the game came into the world (a menu entry must have run the race). Not recorded fails
  // (judgeEntry's entry_known).
  for (const c of judgeEntry(m.entry).checks) checks.push(c);
  // A menu entry answers the first-run privacy window on the menu, a brand-new identity every run
  // since BUG-316 (forgetSandboxIdentity): asked, clicked, gone.
  if (m.entry && m.entry.kind === "menu") {
    add("menu_view_clear", s.menu_view && s.menu_view.ok, s.menu_view ? s.menu_view.detail : "not recorded: the menu entry never answered the first-run window");
  }
  add("game_in_world", s.joined && s.joined.ok, s.joined ? s.joined.detail : "never joined");
  add("walker_in_world", s.walker && s.walker.ok, s.walker ? s.walker.detail : "never ran");
  const samplesPath = m.samples ? path.join(dir, m.samples) : null;
  const frames = samplesPath && fs.existsSync(samplesPath) ? JSON.parse(fs.readFileSync(samplesPath, "utf8")).frames || [] : [];
  if (!frames.length) add("recorded", false, samplesPath ? `no frames in ${rel(samplesPath)}` : "nothing was recorded");
  // (Not PLOTS_WALKER_NAME: --dry-verdict runs this before that constant is set.)
  const walker = { id: m.walker ? m.walker.id : null, name: (m.walker && m.walker.name) || "TestBotPlots" };
  const plots = judgePlots({
    order: m.order,
    plots: m.plots,
    homeKind: m.home_kind || null,
    carries: m.home_carries || null,
    gamePlot: m.game_plot,
    walkerPlot: m.walker_plot,
    camera: m.camera_after_join,
    homeThings: m.home_things,
    frames,
    walker,
  });
  for (const c of plots.checks) checks.push(c);
  let stats = null;
  const onLine = m.walker ? m.walker.on_line_epoch_ms : null;
  const epochs = frames.map((f) => Number(f.epoch_ms)).filter(Number.isFinite);
  if (m.line && Number.isFinite(onLine) && epochs.length) {
    const first = epochs[0];
    const last = epochs[epochs.length - 1];
    const legMs = ((2 * m.radius) / m.speed) * 1000;
    const leg = forwardLegStart(onLine, m.speed, m.radius, first + 500);
    // Two homes stand far apart on the ring, so the walker is told of less often and drawn later.
    const cam = (frames.find((f) => Array.isArray(f.cam)) || {}).cam;
    const farM = cam ? Math.min(...[m.line.start, m.line.end].map((p) => Math.hypot(Number(p[0]) - cam[0], Number(p[2]) - cam[2]))) : 0;
    const far = farWalk(farM, m.speed);
    const whole = leg + legMs + 500 + far.waitMs <= last;
    add(
      "forward_leg_recorded",
      whole,
      `the recording ran ${((last - first) / 1000).toFixed(1)} s; the judged forward leg starts ${((leg - first) / 1000).toFixed(2)} s in and lasts ${(legMs / 1000).toFixed(2)} s` +
        (whole ? "" : ": NOT all of it inside the recording"),
    );
    if (whole) {
      // At home the two stand in their own homes and cannot see each other: no view check here
      // (the meeting below has it).
      const j = judgeCopresence({ frames, walker, line: m.line, speed: m.speed, onLineEpochMs: leg, fromEpochMs: leg + far.waitMs, checkView: false }, far.limits);
      for (const c of j.checks) checks.push(c);
      stats = j.stats;
    }
  } else {
    add("forward_leg_recorded", false, "no line, no time the walker reached it, or no frame times: the walk cannot be judged");
  }
  // The meeting in a shared place (increment 2).
  for (const c of meetChecks(m, dir)) checks.push(c);
  // The crew (increment 3): never drawn on a plot, seen in the Commons.
  for (const c of crewChecks(m, dir)) checks.push(c);
  // Stepping out of the shared world and back (the second review of 1b).
  if (m.rejoin) {
    for (const c of judgeRejoin(m.rejoin).checks) checks.push(c);
  } else {
    add("rejoin_ran", false, (s.rejoin && s.rejoin.detail) || "the step out of the shared world and back never ran");
  }
  // Respawn far from the door (the third review of 1b).
  if (m.respawn) {
    for (const c of judgeRejoin(m.respawn, { prefix: "respawn", when: "it pressed Respawn" }).checks) checks.push(c);
  } else {
    add("respawn_ran", false, (s.respawn && s.respawn.detail) || "the walk away and Respawn never ran");
  }
  // Shutting the build editor far from the build spot (round 5 of the 1b review).
  if (m.editor) {
    for (const c of judgeEditorClose(m.editor).checks) checks.push(c);
  } else {
    add("editor_ran", false, (s.editor && s.editor.detail) || "the walk away and the build editor's open and shut never ran");
  }
  // The second boot against the same relay (increment 2, the remembered plot).
  if (m.reboot) {
    for (const c of judgeReboot(m.reboot).checks) checks.push(c);
  } else {
    add("reboot_ran", false, (s.reboot && s.reboot.detail) || "the second boot never ran");
  }
  // The relay's speed check (increment 4): the oversized jump corrected, never frozen, and every
  // honest move of the run taken.
  if (m.jump) {
    for (const c of judgeJump(m.jump).checks) checks.push(c);
  } else {
    add("jump_ran", false, "the oversized jump never ran");
  }
  // The fast moves that are declared, end to end (the increment 4 review, R1): the home's own
  // teleporter, and shutting the build editor away from the build spot.
  if (m.tele && m.tele.in_design === 0) {
    // A home with no teleporter in its design has none to walk onto: what is judged is that the game
    // agrees, so a link the design lost, or one the reader missed, is still a failure.
    const links = m.tele.links;
    add("tele_none_in_the_home", links === 0, `the home's design (data/homes/shipped/${m.tele.design}.ron) has no teleporter, so none was walked onto; the game reports ${Number.isFinite(links) ? links : "nothing about its"} teleporter link(s) in the home`);
  } else if (m.tele) {
    for (const c of judgeTeleporter(m.tele).checks) checks.push(c);
  } else {
    add("tele_ran", false, "the walk onto the home's own teleporter never ran");
  }
  if (m.editorjump) {
    for (const c of judgeEditorJump(m.editorjump).checks) checks.push(c);
  } else {
    add("editorjump_ran", false, "the walk away from the build spot and the build editor's open and shut never ran");
  }
  for (const c of judgeHonestMoves(honestOf(m, dir)).checks) checks.push(c);
  // Every walk arrived, and no turn finished one (R4).
  for (const c of judgeWalks(m.walks, m.turns).checks) checks.push(c);
  const panics = Number(m.panics || 0);
  add("no_panics", panics === 0, `${panics} PANIC line(s) in game.log`);
  // BUG-133, as the default rig: a data file served from the copy built into the exe makes the
  // run about other data than the tree's. Both boots' game.logs and the relay's log. Not recorded
  // fails (increment 2 review, finding 15).
  add(
    "no_builtin_data",
    Array.isArray(m.builtin_data) && m.builtin_data.length === 0,
    !Array.isArray(m.builtin_data)
      ? "not recorded: which data files came from the copy built into the exe"
      : m.builtin_data.length
        ? `${m.builtin_data.length} line(s) in game.log/relay.log serving a built-in copy: ${m.builtin_data[0].replace(/^.*?\[built-in data copy\]\s*/, "")}`
        : "every data file came from the tree's data/ (no built-in copy served), in both boots and the relay",
  );
  return { checks, pass: checks.every((c) => c.ok), stats };
}

/** What judgeHonestMoves reads from a --plots manifest and its run folder (increment 4): the
 *  game's corrections over both boots, the jump's share, the corrections the relay sent the game
 *  (its relay.log in the run folder, without the walkers' keys, the review of increment 4, R7),
 *  and the walkers' correction lines. Not recorded stays null, which fails. */
function honestOf(m, dir) {
  const first = m.corrections_first_boot;
  const second = m.corrections_second_boot;
  const gameTotal = Number.isFinite(first) ? first + (Number.isFinite(second) ? second : 0) : null;
  const j = m.jump || null;
  const fromJump = j && j.after && j.before ? Number(j.after.count) - Number(j.before.count) : 0;
  const relayLog = dir ? path.join(dir, "relay.log") : null;
  const relaySent = relayLog && fs.existsSync(relayLog) && Array.isArray(m.walker_keys) ? relayCorrections(fs.readFileSync(relayLog, "utf8"), m.walker_keys).total : null;
  return { gameTotal, fromJump, relaySent, walkerLines: Array.isArray(m.walker_corrections) ? m.walker_corrections : null };
}

/** The guest order's verdict: the rig's steps, the entry, judgeGuest, and the run's
 *  logs. Re-runs from the manifest. */
function guestVerdict(m, dir) {
  const checks = [];
  const add = (id, ok, detail) => checks.push({ id, ok: !!ok, detail });
  const s = m.steps_ok || {};
  add("relay_up", s.relay && s.relay.ok, s.relay ? s.relay.detail : "never started");
  for (const c of judgeEntry(m.entry).checks) checks.push(c);
  add("walkers_in_world", s.walker && s.walker.ok, s.walker ? s.walker.detail : "never ran");
  add("game_in_world", s.joined && s.joined.ok, s.joined ? s.joined.detail : "never joined");
  if (m.guest) for (const c of judgeGuest(m.guest).checks) checks.push(c);
  else add("guest_ran", false, (s.guest && s.guest.detail) || "the guest legs never ran");
  // Increment 4: no honest move of the guest's was corrected, and every walk arrived (R4).
  for (const c of judgeHonestMoves(honestOf(m, dir)).checks) checks.push(c);
  for (const c of judgeWalks(m.walks, m.turns).checks) checks.push(c);
  const panics = Number(m.panics || 0);
  add("no_panics", panics === 0, `${panics} PANIC line(s) in game.log`);
  add(
    "no_builtin_data",
    Array.isArray(m.builtin_data) && m.builtin_data.length === 0,
    !Array.isArray(m.builtin_data)
      ? "not recorded: which data files came from the copy built into the exe"
      : m.builtin_data.length
        ? `${m.builtin_data.length} line(s) in game.log/relay.log serving a built-in copy: ${m.builtin_data[0].replace(/^.*?\[built-in data copy\]\s*/, "")}`
        : "every data file came from the tree's data/ (no built-in copy served)",
  );
  return { checks, pass: checks.every((c) => c.ok), stats: null };
}

/** Prints one --plots order's verdict; returns its outcome: "pass", "fail" or "contaminated"
 *  (BUG-161: steady_speed or meet_steady_speed not judged on a starved machine; never a pass). */
function printPlotsVerdict(prefix, m, dir) {
  const { checks, stats } = m.order === "guest" ? guestVerdict(m, dir) : plotsVerdict(m, dir);
  const outcome = outcomeOf(checks);
  console.log("");
  console.log("-".repeat(72));
  console.log(`--plots, ${m.order}`);
  for (const c of checks) console.log(`${checkWord(c)}  ${pad(c.id, 25)} ${c.detail}`);
  console.log("-".repeat(72));
  if (stats && stats.speed) {
    console.log(
      `measured: ${stats.pairs} frame pairs judged; drawn speed ${stats.speed.min.toFixed(3)} to ${stats.speed.max.toFixed(3)} m/s ` +
        `(median ${stats.speed.median.toFixed(3)}) for a ${stats.speed.walker} m/s walk`,
    );
  }
  const machine = machineNote(stats);
  if (machine) console.log(`${machine} (the walk at home)`);
  for (const l of heldNotes(m)) console.log(l);
  if (m.other_build) console.log(otherBuildNotice(m.other_build));
  console.log(outcomeLine(prefix, checks, "plot checks", ` (${m.order})`));
  console.log(`        evidence ${rel(dir)}`);
  console.log("-".repeat(72));
  console.log("");
  return outcome;
}

/** Forget every server save the rig sandbox's game kept from earlier runs, so each run's first
 *  boot is a newcomer's: a fresh server save, built on the default plot, whatever port an earlier
 *  run's relay happened to share with this one's. Since ship homes increment 6 (lane 2A) the plot
 *  a server gave, and everything played there, lives in that server's own save
 *  (saves/servers/<server>-<identity>.json, its ship_place); config.json's home_plots is gone.
 *  Called once at a run's start, so the --plots reboot leg keeps the save it made. */
function forgetSandboxPlots() {
  const dir = path.join(RIG, "saves", "servers");
  if (!fs.existsSync(dir)) return;
  let gone = 0;
  for (const f of fs.readdirSync(dir)) {
    if (!f.endsWith(".json")) continue;
    try {
      fs.unlinkSync(path.join(dir, f));
      gone += 1;
    } catch (e) {
      log(`     could not remove the sandbox's server save ${f} (${e.message}); left as it is`);
    }
  }
  if (gone) log(`     forgot ${gone} server save(s) the sandbox's game kept from earlier runs`);
}

/** One --plots run in one join order. Returns true when every check passed. */
async function runPlotsOnce(order, runStamp, cleanups) {
  setupRig();
  forgetSandboxPlots();
  const out = path.join(RIG, "runs", `${runStamp}-plots-${order}`);
  fs.mkdirSync(out, { recursive: true });
  const manifest = {
    kind: "verify-copresence-plots",
    order,
    entry: { kind: entryFor(order) },
    stamp: runStamp,
    exe: EXE,
    binary: bootRecord(fresh, RIG_EXE),
    ...(OTHER_BUILD ? { other_build: OTHER_BUILD } : {}),
    rig: RIG,
    speed: SPEED,
    radius: RADIUS,
    relay: null,
    plots: null,
    home_kind: null,
    home_carries: null,
    game_plot: null,
    walker_plot: null,
    camera_after_join: null,
    home_things: null,
    walker: null,
    line: null,
    samples: null,
    door_points: null,
    meet: null,
    reboot: null,
    // Every walk of the game and every turn in place (R4, judgeWalks).
    walks: [],
    turns: [],
    steps: [],
    steps_ok: {},
    panics: 0,
  };
  const save = () => fs.writeFileSync(path.join(out, "manifest.json"), JSON.stringify(manifest, null, 2));
  const step = (id, ok, detail) => {
    manifest.steps.push({ id, ok, detail });
    save();
    log(`${ok ? "ok  " : "FAIL"} ${pad(id, 10)} ${detail}`);
    return ok;
  };
  let relay = null;
  let gamePid = null;
  // The game as spawnGame started it (scripts/lib/game-launch.js): told before the rig stops
  // it, so its exit is not read as a hand-off to another exe.
  let plotsGame = null;
  let walker = null;
  // Every walker this run started (the guest order runs two at once), for the cleanup.
  const walkers = [];
  // BUG-161: the builds held at BelowNormal for the capture under way (the walk at home, then the
  // meeting), and how each hold went, for the manifest. letGo() puts them back; an abort lets go
  // after the catch below, and the guard itself lets go on any exit (an error, Ctrl+C).
  let holding = null;
  const holdBuildsFor = (label) => {
    holding = MG.holdBuilds({ label });
  };
  const letGo = () => {
    if (!holding) return;
    (manifest.builds_held = manifest.builds_held || []).push(holding.release());
    holding = null;
  };
  let killed = false;
  // PANIC lines of a first session's game.log, kept when the second boot starts a fresh one.
  let earlierPanics = 0;
  let earlierBuiltin = [];
  const killGame = () => {
    if (gamePid) {
      if (plotsGame) plotsGame.expectExit(); // our own stop: not a hand-off to look for
      try {
        PLAT.killTree(gamePid, { force: true });
      } catch {}
    }
    killRigProcesses();
  };
  const killAll = () => {
    if (killed) return;
    killed = true;
    for (const w of walkers) {
      if (w.exitCode !== null) continue;
      try {
        PLAT.killTree(w.pid, { force: true });
      } catch {}
    }
    killGame();
    if (relay) {
      relay.kill();
      relay.removeDir();
    }
  };
  cleanups.push(killAll);
  const watchdog = setTimeout(() => {
    log(`TIMEOUT after ${TIMEOUT_MS / 60000} min; killing everything`);
    manifest.steps.push({ id: "timeout", ok: false, detail: `run exceeded ${TIMEOUT_MS / 60000} min` });
    manifest.panics = earlierPanics + panicCount();
    manifest.low_impact = RN.recordFromRig(BOOT_PLAN, RIG);
    save();
    killAll();
    printPlotsVerdict("RESULT: ", manifest, out);
    process.exit(2);
  }, TIMEOUT_MS);

  // Every line every walker of this run printed, with the computer's clock: the
  // first walker walks at home, the second (the same identity, after the first
  // stepped out) walks to the meeting and stays for the 1b legs.
  const walkerOut = [];
  let walkerExit = null;
  const waitLine = async (re, timeoutMs, from = 0) => {
    let ended = false;
    if (walkerExit) walkerExit.then(() => (ended = true));
    for (const t0 = Date.now(); Date.now() - t0 < timeoutMs; ) {
      const hit = walkerOut.slice(from).find((o) => re.test(o.line));
      if (hit) return { hit, m: hit.line.match(re) };
      if (ended) return null;
      await sleep(50);
    }
    return null;
  };
  /** Start a walker with `extra` arguments after the shared ones, as `who` (the
   *  plots walker by default; the guest order starts a second identity too);
   *  returns the index in walkerOut its lines start at. Each line is tagged with
   *  the walker's name. */
  const spawnWalker = (extra, who = { name: PLOTS_WALKER_NAME, seed: PLOTS_WALKER_SEED }) => {
    const args = [
      path.join(__dirname, "second-player.js"),
      "--server", relay.url,
      "--name", who.name,
      "--seed", who.seed,
      "--path", "line",
      "--radius", String(RADIUS),
      "--speed", String(SPEED),
      "--seconds", "0", // until this rig stops it
      "--look-colour", WALKER_LOOK,
      ...extra,
    ];
    const from = walkerOut.length;
    const started = Date.now();
    // Its input is a pipe: a line "stop" ends it cleanly (stopWalker).
    walker = spawn(process.execPath, args, { cwd: REPO, stdio: ["pipe", "pipe", "pipe"] });
    walkers.push(walker);
    const take = (b) => {
      for (const line of String(b).split(/\r?\n/).filter(Boolean)) walkerOut.push({ at_s: (Date.now() - started) / 1000, epoch: Date.now(), line, who: who.name });
    };
    walker.stdout.on("data", take);
    walker.stderr.on("data", take);
    walkerExit = new Promise((r) => walker.on("exit", (code) => r(code)));
    return { from, args: args.slice(1) };
  };
  /** Stop the walker the way Ctrl+C does (game_leave, then close): the relay
   *  takes its figure out at once instead of holding it for the 90 s grace. */
  const stopWalker = async () => {
    if (!walker || walker.exitCode !== null) return true;
    try {
      walker.stdin.write("stop\n");
    } catch {}
    const code = await Promise.race([walkerExit, sleep(10000).then(() => "still running")]);
    if (code === "still running") {
      try {
        PLAT.killTree(walker.pid, { force: true });
      } catch {}
      return false;
    }
    return true;
  };
  /** Start the walker at home and wait until it is walking: its entity, the
   *  plot the relay gave it, its line, and when it reached the line. */
  const startWalker = async () => {
    const { from, args } = spawnWalker(["--axis", "z"]);
    manifest.walker = { name: PLOTS_WALKER_NAME, seed: PLOTS_WALKER_SEED, args, id: null, start: null };
    const inWorld = await waitLine(SP.IN_WORLD_RE, 40000, from);
    const plotLine = await waitLine(/home_plot (null|missing|\{.*\})/, 5000, from);
    const centred = await waitLine(/centred on \(([-\d.]+), ([-\d.]+), ([-\d.]+)\)/, 5000, from);
    const onPath = await waitLine(/on the path at/, 15000, from);
    if (!inWorld || !centred || !onPath) {
      manifest.steps_ok.walker = { ok: false, detail: `the walker never got walking: ${walkerOut.slice(from).map((o) => o.line).join(" | ")}` };
      step("walker", false, manifest.steps_ok.walker.detail);
      throw new Error("the walker never got walking");
    }
    manifest.walker.id = Number(inWorld.m[1]);
    manifest.walker.start = [Number(inWorld.m[2]), Number(inWorld.m[3]), Number(inWorld.m[4])];
    manifest.walker.home_plot_line = plotLine ? plotLine.hit.line : null;
    const hp = plotLine && plotLine.m[1].startsWith("{") ? JSON.parse(plotLine.m[1]) : null;
    manifest.walker_plot = hp ? hp.id : null;
    manifest.walker.on_line_epoch_ms = onPath.hit.epoch;
    const c = [Number(centred.m[1]), Number(centred.m[2]), Number(centred.m[3])];
    manifest.line = { start: [c[0], c[1], c[2] - RADIUS], end: [c[0], c[1], c[2] + RADIUS], axis: "z", radius: RADIUS };
    // Walking; the end of the run says whether it still was when the recording ended.
    manifest.steps_ok.walker = { ok: true, detail: `${PLOTS_WALKER_NAME} (entity ${manifest.walker.id}) joined and is walking` };
    step(
      "walker",
      true,
      `${PLOTS_WALKER_NAME} in the world as entity ${manifest.walker.id} at ${fmt(manifest.walker.start)}, ${plotLine ? plotLine.m[0] : "home_plot never logged"}; walking ${fmt(manifest.line.start)} -> ${fmt(manifest.line.end)} and back`,
    );
  };
  const showcase = async (body) => {
    req("showcase_request.json", body);
    // The game deletes the request when it takes it (engine/ipc.rs poll_showcase_request).
    for (const t0 = Date.now(); Date.now() - t0 < 10000 && fs.existsSync(path.join(DEBUG, "showcase_request.json")); ) await sleep(100);
  };
  /** Walk the game to `p` (the showcase `walk_to` verb, increment 4) at WALK_MPS, ending facing
   *  yaw and pitch, and wait until it has arrived: the probe's `moves.walking` false and the
   *  camera there. The game walks it the way a person does (BUG-165, engine/move_check.rs
   *  `walk_step`): it turns to face the way it goes, walks, and at `p` turns to yaw and pitch,
   *  which is when it has arrived. A `yaw` of null ends facing the way this walk went
   *  (`walkYaw` from where the camera stands), for the doors on a route (`walkRoute`). Every walk
   *  is recorded (`manifest.walks`, judged by judgeWalks), and one that never arrives is a failed
   *  step, never silence (the review of increment 4, R4: the rig went on as if it had, and the
   *  turn after it finished the walk with a teleport). Returns { ok, probe }. */
  const walkGame = async (p, yaw, pitch, label = "walk") => {
    const from = await probe();
    const here = from && from.camera_end ? from.camera_end.pos : p;
    const far = Math.hypot(...[0, 1, 2].map((k) => p[k] - here[k]));
    const endYaw = yaw === null ? walkYaw(here, p, from && from.camera_end ? from.camera_end.yaw : 0) : yaw;
    await showcase({ walk_to: `${p.join(",")},${endYaw},${pitch},${WALK_MPS}` });
    const at = (pr) => pr && pr.moves && pr.moves.walking === false && pr.camera_end && Math.hypot(...[0, 1, 2].map((k) => pr.camera_end.pos[k] - p[k])) < 0.05;
    const pr = await until(at, Math.ceil((far / WALK_MPS) * 1000) + 15000);
    const ok = !!at(pr);
    const stopped = pr && pr.camera_end ? pr.camera_end.pos : null;
    manifest.walks.push({ label, to: p, at: stopped, ok });
    if (!ok) step(`${label}_walk`, false, `the walk to ${fmt(p)} never arrived: the camera stopped at ${stopped ? fmt(stopped) : "(unknown)"}${pr && pr.moves && pr.moves.walking ? ", still walking" : ""}`);
    return { ok, probe: pr };
  };
  /** Walk the game through `points` in order (`walkGame`), stopping at the first walk that never
   *  arrives. It reaches each door facing the way it walked there, level, and turns to yaw and
   *  pitch only at the last point (`routeFacings`, BUG-165). Returns true when every one did. */
  const walkRoute = async (points, yaw, pitch, label = "walk") => {
    const facings = routeFacings(points.length, yaw, pitch);
    for (const [i, p] of points.entries()) {
      if (!(await walkGame(p, facings[i].yaw, facings[i].pitch, label)).ok) return false;
    }
    return true;
  };
  /** Turn the game where it stands, to `pose` ("x,y,z,yaw,pitch", the `cam` verb, which is a
   *  teleport): only when the camera already stands within TURN_IN_PLACE_M of its point, else the
   *  walk there stopped short, and the turn is refused and recorded, never sent (R4). */
  const turnTo = async (pose) => {
    const pr = await probe();
    const at = pr && pr.camera_end ? pr.camera_end.pos : null;
    const t = turnInPlace(at, pose);
    manifest.turns.push({ pose, at, off: Number.isFinite(t.off) ? Number(t.off.toFixed(3)) : null, ok: t.ok });
    if (!t.ok) {
      step("turn", false, `refused to turn to ${pose}: the camera stands ${Number.isFinite(t.off) ? t.off.toFixed(2) : "?"} m from it, at ${at ? fmt(at) : "(unknown)"}`);
      return false;
    }
    await showcase({ cam: pose });
    return true;
  };
  const until = async (ok, ms) => {
    let p = null;
    for (const t0 = Date.now(); Date.now() - t0 < ms; ) {
      p = await probe();
      if (p && ok(p)) return p;
      await sleep(500);
    }
    return p;
  };
  const sawRe = /saw entity (\d+) at \(([-\d.]+), ([-\d.]+), ([-\d.]+)\)/;
  /** Every position the walker logged the relay passing on for `entity` (any
   *  entity but `notEntity` when `entity` is null), from walkerOut index `from`. */
  const seenSince = (from, entity, notEntity = null) =>
    walkerOut
      .slice(from)
      .map((o) => o.line.match(sawRe))
      .filter((x) => x && (entity === null ? Number(x[1]) !== notEntity : Number(x[1]) === entity))
      .map((x) => [Number(x[2]), Number(x[3]), Number(x[4])]);

  /** Boot the game and bring it into the shared world the way this order's
   *  entry does (the autopilot, or the returning player's menu: connect first,
   *  answer the privacy window, press Enter World). `entry` records it. Returns
   *  the probe once joined and welcomed (or the last probe). Through spawnGame,
   *  like every rig (BUG-133 follow-up): it checks the copy against the judged
   *  bytes just before starting it and switches off the hand-off to another exe;
   *  both boots of a --plots run (the second proves the remembered plot) go
   *  through it. */
  const bootAndEnter = async (entry, label) => {
    // The sandbox's server is this run's relay (lib/rig-gameplay.js); the plot it remembers for
    // that relay (loopback) survives the pin, which is what the second boot proves.
    plotsGame = GL.spawnGame(RIG_EXE, [], { fresh, rigName: "verify-copresence", lowImpact: BOOT_PLAN.lowImpact, log, cwd: RIG, detached: true, stdio: "ignore", env: gameEnv(), gameplay: { server_url: relay.httpUrl } });
    const child = plotsGame.child;
    gamePid = child.pid;
    fs.writeFileSync(path.join(RIG, "probe_pid.txt"), String(gamePid));
    child.unref();
    step(`${label}launch`, true, `game pid ${gamePid} from ${rel(RIG_EXE)} (background, no focus)`);
    await waitBoot(180000, plotsGame);
    step(`${label}boot`, true, "booted (game.log: cloud noise volumes generated, no PANIC)");
    const fromMenu = entry.kind === "menu";
    clearDone("autopilot_done.json");
    req("autopilot_request.json", { server_url: relay.httpUrl, user_name: "CopresencePlots", character_name: "CopresencePlots", enter: !fromMenu });
    const ap = await waitFile("autopilot_done.json", 300000);
    if (!ap || ap.ok !== true) throw new Error(`the autopilot did not run: ${ap ? ap.error || JSON.stringify(ap) : "no answer in 300 s"}`);
    if (fromMenu && ap.entered !== false) throw new Error(`the autopilot entered the world although asked not to (entered=${ap.entered}): this build predates "enter": false`);
    step(`${label}autopilot`, true, fromMenu ? `connecting from the title screen on ${ap.server_url}` : `entering the world on ${ap.server_url}`);
    if (fromMenu) {
      // The returning player's path: connected and identified on the title screen,
      // then Enter World pressed. Wait for the handshake with the world unloaded.
      let mp = null;
      for (const t0 = Date.now(); Date.now() - t0 < 60000; ) {
        mp = await probe();
        if (mp && mp.ok && mp.ws_identified) break;
        await sleep(500);
      }
      // The first-run privacy window opens over the middle of the menu once this
      // identity connects (a brand-new one every run since BUG-316); give it a
      // moment, then answer it as a person would, and check it went.
      await sleep(1500);
      // The first boot must be asked; the reboot leg ("reboot_") is the same identity, which
      // chose already, so there it may find nothing to click.
      const menuView = await clearFirstRunWindows({ mustAsk: label === "" });
      manifest.steps_ok[`${label}menu_view`] = menuView;
      step(`${label}menu_view`, menuView.ok, menuView.detail);
      const cleared = [menuView.detail];
      const before = await probe();
      entry.identified = !!(before && before.ws_identified);
      entry.world_loaded = !!(before && before.world_loaded);
      const btn = await ui({ action: "find", text: "Enter World" });
      if (!btn || btn.ok !== true || !btn.found || String(btn.text).trim() !== "Enter World") {
        entry.error = `the title screen's Enter World button was not drawn: ${JSON.stringify(btn)}`;
        step(`${label}enter`, false, entry.error);
        throw new Error(entry.error);
      }
      const click = await ui({ action: "click", pos: btn.pos_px });
      entry.page_after_click = click ? click.active_page : null;
      entry.world_loaded_after_click = click ? !!click.world_loaded : null;
      step(
        `${label}enter`,
        true,
        `identified=${entry.identified} world_loaded=${entry.world_loaded} on the menu${cleared.length ? ` (${cleared.join(", ")})` : ""}; ` +
          `pressed Enter World at ${fmt(btn.pos_px)} px: page ${entry.page_after_click}, world_loaded=${entry.world_loaded_after_click}`,
      );
    }
    // In the shared world, with the welcome applied (a build from before 1b
    // reports no `welcomed`, and is read as soon as it has joined).
    let pr = null;
    for (const t0 = Date.now(); Date.now() - t0 < 120000; ) {
      pr = await probe();
      if (pr && pr.ok && pr.world_loaded && pr.game_joined && pr.copresence_active && pr.welcomed !== false) break;
      if (pr && pr.copresence_refused) break;
      await sleep(1000);
    }
    return pr;
  };

  /** Start a walker at home as `who` and wait until it walks: its entity, the
   *  plot the relay gave it, and the index its lines start at (the guest order). */
  const startHomeWalker = async (who) => {
    const { from } = spawnWalker(["--axis", "z"], who);
    const inWorld = await waitLine(SP.IN_WORLD_RE, 40000, from);
    const plotLine = await waitLine(/home_plot (null|missing|\{.*\})/, 5000, from);
    const onPath = await waitLine(/on the path at/, 15000, from);
    if (!inWorld || !onPath) throw new Error(`${who.name} never got walking: ${walkerOut.slice(from).map((o) => o.line).join(" | ")}`);
    const hp = plotLine && plotLine.m[1].startsWith("{") ? JSON.parse(plotLine.m[1]) : null;
    const start = [Number(inWorld.m[2]), Number(inWorld.m[3]), Number(inWorld.m[4])];
    return { name: who.name, id: Number(inWorld.m[1]), plot: hp ? hp.id : null, from, start };
  };
  /** One household of the guest order's fill (FILL_NAME): second-player.js from an address of
   *  its own, which joins, takes the next free plot, walks a second and steps out again. Its
   *  lines go into walkerOut under its name (walker.log). Not started through spawnWalker, which
   *  makes each new walker THE walker that waitLine and stopWalker follow. Resolves with
   *  { name, id, plot } (plot null for a guest: the ship is full); throws when it never said. */
  const holdOnePlot = async (k) => {
    const who = { name: `${FILL_NAME}${k}`, seed: `${FILL_SEED}-${k}` };
    const args = [
      path.join(__dirname, "second-player.js"),
      "--server", relay.url,
      "--name", who.name,
      "--seed", who.seed,
      "--path", "line",
      "--axis", "z",
      "--radius", "1",
      "--speed", String(SPEED),
      "--seconds", "1",
      "--forwarded-for", `${FILL_NET}.${k}`,
      "--as-host", OUTSIDE_HOST,
    ];
    const started = Date.now();
    const lines = [];
    const child = spawn(process.execPath, args, { cwd: REPO, stdio: ["ignore", "pipe", "pipe"] });
    walkers.push(child);
    const take = (b) => {
      for (const line of String(b).split(/\r?\n/).filter(Boolean)) {
        lines.push(line);
        walkerOut.push({ at_s: (Date.now() - started) / 1000, epoch: Date.now(), line, who: who.name });
      }
    };
    child.stdout.on("data", take);
    child.stderr.on("data", take);
    const code = await Promise.race([new Promise((r) => child.on("exit", r)), sleep(60000).then(() => "still running")]);
    if (code === "still running") {
      try {
        PLAT.killTree(child.pid, { force: true });
      } catch {}
    }
    const plotLine = lines.map((l) => l.match(/home_plot (null|missing|\{.*\})/)).find(Boolean);
    const inWorld = lines.map((l) => l.match(/in the world as entity (\d+)/)).find(Boolean);
    if (!plotLine || plotLine[1] === "missing") throw new Error(`${who.name} never said which plot it was given (exit ${code}): ${lines.join(" | ")}`);
    return { name: who.name, id: inWorld ? Number(inWorld[1]) : null, plot: plotLine[1] === "null" ? null : JSON.parse(plotLine[1]).id };
  };
  /** Positions walker `name` logged the relay passing on for `entity`, from walkerOut index `from`. */
  const seenBy = (name, from, entity) =>
    walkerOut
      .slice(from)
      .filter((o) => o.who === name)
      .map((o) => o.line.match(sawRe))
      .filter((x) => x && Number(x[1]) === entity)
      .map((x) => [Number(x[2]), Number(x[3]), Number(x[4])]);
  const cameRe = /in view: entity (\d+) "[^"]*" at \(([-\d.]+), ([-\d.]+), ([-\d.]+)\)/;
  /** The first "in view" walker `name` logged from index `from` for an entity
   *  not in `not`: [entity, [x, y, z]], or null. */
  const joinedSeenBy = async (name, from, not, timeoutMs) => {
    for (const t0 = Date.now(); Date.now() - t0 < timeoutMs; ) {
      const hit = walkerOut
        .slice(from)
        .filter((o) => o.who === name)
        .map((o) => o.line.match(cameRe))
        .find((x) => x && !not.includes(Number(x[1])));
      if (hit) return [Number(hit[1]), [Number(hit[2]), Number(hit[3]), Number(hit[4])]];
      await sleep(200);
    }
    return null;
  };
  const camOf = (p) => (p && p.camera_end ? p.camera_end.pos : null);

  /** THE GUEST (the increment 2 review, finding 2). Two scripted players take the
   *  first two plots and stay, walking at home; households take the rest, FILL_AT_ONCE
   *  at a time, until one is given none; the game comes in after them all, a guest. Recorded under
   *  manifest.guest and judged by judgeGuest. */
  const guestRun = async () => {
    const A = await startHomeWalker({ name: PLOTS_WALKER_NAME, seed: PLOTS_WALKER_SEED });
    const B = await startHomeWalker({ name: GUEST_SECOND_NAME, seed: GUEST_SECOND_SEED });
    const fill = [];
    let full = null;
    for (let k = 1; !full; k += FILL_AT_ONCE) {
      if (k > FILL_MAX) throw new Error(`the ship never filled: ${FILL_MAX} households each got a plot`);
      const came = await Promise.all(Array.from({ length: FILL_AT_ONCE }, (_, i) => holdOnePlot(k + i)));
      fill.push(...came.filter((h) => h.plot !== null));
      full = came.find((h) => h.plot === null) || null;
    }
    // Their last lines (a walker seeing them leave) settle before the game's join is looked for.
    await sleep(1500);
    manifest.steps_ok.walker = {
      ok: true,
      detail: `${A.name} (entity ${A.id}) holds ${A.plot}, ${B.name} (entity ${B.id}) holds ${B.plot}, both walking at home; ${fill.length} households took ${fill.map((h) => h.plot).join(", ") || "nothing"} and stepped out; ${full.name} was given none (the ship is full)`,
    };
    step("walkers", true, manifest.steps_ok.walker.detail);
    const g = { walkers: [A, B, ...fill].map(({ name, id, plot }) => ({ name, id, plot })), full: { name: full.name, id: full.id } };
    manifest.guest = g;
    // Entities that are not the game, for every "in view" the rig reads from here on.
    const notGame = [A.id, B.id, ...fill.map((h) => h.id), full.id].filter((x) => x !== null);

    // The game comes in after them all.
    const markJoin = walkerOut.length;
    const pr = await bootAndEnter(manifest.entry, "");
    const joined = !!(pr && pr.ok && pr.game_joined && pr.copresence_active && pr.welcomed !== false);
    manifest.steps_ok.joined = {
      ok: joined,
      detail: pr ? `world_loaded=${pr.world_loaded} game_joined=${pr.game_joined} copresence_active=${pr.copresence_active} welcomed=${pr.welcomed} refused=${pr.copresence_refused}` : "the recorder never answered",
    };
    step("join", joined, manifest.steps_ok.joined.detail);
    if (!joined) throw new Error("the game never joined the shared world");
    await sleep(2000);
    const pj = await probe();
    const dp = await doorPointsOf();
    if (!dp || dp.ok !== true) throw new Error(`the game reported no door points: ${JSON.stringify(dp)}`);
    manifest.door_points = dp;
    manifest.plots = pj && Array.isArray(pj.ship_plots) ? pj.ship_plots : null;
    const commons = dp.places.find((p) => p.purpose === "commons");
    g.plots = manifest.plots;
    g.doors = dp.doors;
    g.commons = commons ? { min: commons.min, max: commons.max } : null;
    // Where a guest wakes after a death (game-setting-and-intro.md rung 2): General Services.
    const services = dp.places.find((p) => p.id === "zone:town-centre");
    g.generalServices = services ? { min: services.min, max: services.max } : null;
    // The ship's default plot: the first the relay hands out, where a guest's home comes back.
    g.defaultPlot = firstHomePlot(manifest.plots);
    // The kind of plot the game, asking for no start, would be given (data/homes/starts.ron): full
    // means every one of these is held, whatever other kinds (the parks) stand free.
    g.kind = TREE.home.plotKind;
    // The report a walk is planned on: with the furniture that stops one in it.
    const on = CS.furnished(dp, TREE);
    // The notices on screen two seconds after the welcome: the guest's own sentence
    // (GUEST_ARRIVAL) stays up 12 s (gui NOTICE_LIFE), so it is there to read.
    g.arrived = { lastWelcome: pj.last_welcome, homePlot: pj.home_plot, homeAway: pj.home_away, camera: camOf(pj), homeThings: pj.home_things, bootPlot: pj.boot_plot, notices: Array.isArray(pj.notices) ? pj.notices : null };
    const gameJoin = await joinedSeenBy(A.name, markJoin, notGame, 10000);
    const entity = gameJoin ? gameJoin[0] : null;
    step("guest", true, `the game's welcome did "${pj.last_welcome}"; home on ${pj.home_plot ? pj.home_plot.id : "no plot"}, put away: ${pj.home_away}; its camera at ${fmt(camOf(pj) || [0, 0, 0])}; the relay spawned it as entity ${entity} at ${gameJoin ? fmt(gameJoin[1]) : "(not seen)"}`);
    save();

    // B: a guest cannot build aboard, and is told why.
    await showcase({ build_editor: "1" });
    await sleep(1500);
    const pe = await probe();
    g.editor = { open: !!(pe && pe.build_editor), notices: pe && Array.isArray(pe.notices) ? pe.notices : null };
    step("guest_b", true, `after B the build editor is ${g.editor.open ? "open" : "shut"}; notices on screen: ${JSON.stringify(g.editor.notices)}`);
    if (g.editor.open) await showcase({ build_editor: "0" });

    // Respawn from far down the ship: the relay must stand the guest at the ship's public respawner. The
    // far place is the one farthest from where it arrived that A, walking at home on p1, still has in
    // view (farStage): A is the one whose log says where the relay held the guest.
    const yaw = pj && pj.camera_end ? pj.camera_end.yaw : 0;
    const pitch = pj && pj.camera_end ? pj.camera_end.pitch : 0;
    const arrival = camOf(pj) || (commons ? commons.min : [0, 0, 0]);
    const watchA = [A.start, [A.start[0], A.start[1], A.start[2] + 2 * RADIUS]];
    const farTarget = CS.farStage(dp, on, { from: arrival, watchers: watchA, viewM: farViewM(), walkFrom: [arrival] });
    if (!farTarget) throw new Error(`no shared place within ${farViewM()} m of ${A.name} walking at ${fmt(A.start)} can be walked to from ${fmt(arrival)}`);
    const route = routeTo(on, arrival, farTarget);
    const markWalk = walkerOut.length;
    await walkRoute(route, yaw, pitch, "guest_far");
    await sleep(1500);
    const walked = seenBy(A.name, markWalk, entity);
    const heldFar = walked.length ? walked[walked.length - 1] : null;
    step("guest_far", !!heldFar, `walked ${route.length} steps to ${fmt(farTarget)}; the relay last passed the guest on at ${heldFar ? fmt(heldFar) : "(never)"}`);
    const markRespawn = walkerOut.length;
    await showcase({ respawn: "1" });
    const respawned = await joinedSeenBy(A.name, markRespawn, notGame, 15000);
    await until((p) => p.game_joined && p.welcomed, 20000);
    await sleep(1500);
    const pr2 = await probe();
    const cam2 = camOf(pr2);
    const nudged2 = cam2 ? CS.clearStep(cam2, groundWalls(on.route)) : null;
    const markNudge2 = walkerOut.length;
    if (nudged2) await showcase({ cam: `${nudged2.join(",")},${yaw},${pitch}` });
    await sleep(2500);
    const entity2 = respawned ? respawned[0] : entity;
    g.respawn = { far: heldFar, relaySpawn: respawned ? respawned[1] : null, camera: cam2, nudged: nudged2, seen: seenBy(A.name, markNudge2, entity2), entity: entity2, route };
    step("guest_respawn", true, `Respawn: the relay spawned the guest as entity ${entity2} at ${g.respawn.relaySpawn ? fmt(g.respawn.relaySpawn) : "(not seen)"}; its camera at ${cam2 ? fmt(cam2) : "(none)"}; ${g.respawn.seen.length} relayed move(s) after the nudge`);
    save();

    // Out of the shared world: the home comes back onto the ship, on the default plot.
    await showcase({ solo: "1" });
    const outside = await until((p) => p.game_joined === false && p.home_away === false, 20000);
    await sleep(1500);
    const po = await probe();
    g.back = { homeAway: po ? po.home_away : null, homePlot: po ? po.home_plot : null, homeThings: po ? po.home_things : null, joined: po ? po.game_joined : null };
    step("guest_out", !!(outside && outside.game_joined === false), `stepped out: the home is ${g.back.homeAway === false ? "back" : "still away"} on ${g.back.homePlot ? g.back.homePlot.id : "no plot"}`);

    // Back in: a guest again, the home put away again.
    const markAgain = walkerOut.length;
    await showcase({ solo: "0" });
    await until((p) => p.game_joined && p.welcomed, 30000);
    await sleep(1500);
    const pa = await probe();
    const again = await joinedSeenBy(A.name, markAgain, notGame, 10000);
    g.again = { lastWelcome: pa ? pa.last_welcome : null, homeAway: pa ? pa.home_away : null, camera: camOf(pa) };
    const entity3 = again ? again[0] : entity2;
    step("guest_in", true, `stepped back in as entity ${entity3}: the welcome did "${g.again.lastWelcome}", the home put away: ${g.again.homeAway}; the camera at ${g.again.camera ? fmt(g.again.camera) : "(none)"}`);
    save();

    // THE DROPPED CONNECTION (finding 1). The game stands where the relay spawned it,
    // in the Commons; the connection drops (no game_leave), so the game leaves the
    // shared world on its side and the home comes back on the default plot; the
    // camera walks into it (nothing goes to the relay while out); the connection
    // comes back inside the relay's 90 s grace and the welcome says rejoin. The
    // welcome must stand the guest back off the plot, where the relay holds it.
    const heldAt = again ? again[1] : g.again.camera;
    await showcase({ drop_link: String(GUEST_DROP_HOLD_S) });
    const dropped = await until((p) => p.game_joined === false && p.home_away === false, 10000);
    const def = dp.places.find((p) => p.id === `plot:${g.defaultPlot}`);
    const into = def && def.door ? def.door : null;
    if (into) await showcase({ cam: `${into.join(",")},${yaw},${pitch}` });
    await sleep(800);
    const pd = await probe();
    g.reconnect = {
      held: heldAt,
      hold_s: GUEST_DROP_HOLD_S,
      during: { joined: dropped ? dropped.game_joined : null, homeAway: dropped ? dropped.home_away : null, homePlot: dropped && dropped.home_plot ? dropped.home_plot.id : null },
      before: camOf(pd),
    };
    step("guest_drop", !!(dropped && dropped.game_joined === false && dropped.home_away === false), `the connection dropped: joined ${g.reconnect.during.joined}, the home ${g.reconnect.during.homeAway === false ? "back" : "NOT back"} on ${g.reconnect.during.homePlot}; the camera walked into it, to ${g.reconnect.before ? fmt(g.reconnect.before) : "(none)"}`);
    const back = await until((p) => p.game_joined && p.welcomed && p.last_welcome_rejoin !== undefined && p.last_welcome_rejoin !== null && p.last_welcome_rejoin !== false, (GUEST_DROP_HOLD_S + 40) * 1000);
    await sleep(1500);
    const pc = await probe();
    const cam4 = camOf(pc);
    g.reconnect.after = { lastWelcome: pc ? pc.last_welcome : null, rejoin: pc ? pc.last_welcome_rejoin : null, homeAway: pc ? pc.home_away : null, camera: cam4 };
    const nudged4 = cam4 ? CS.clearStep(cam4, groundWalls(on.route)) : null;
    const markNudge4 = walkerOut.length;
    if (nudged4) await showcase({ cam: `${nudged4.join(",")},${yaw},${pitch}` });
    await sleep(2500);
    g.reconnect.nudged = nudged4;
    g.reconnect.seen = seenBy(A.name, markNudge4, entity3);
    step("guest_back", !!(back && back.game_joined && back.last_welcome_rejoin === true), `reconnected: the welcome did "${g.reconnect.after.lastWelcome}", rejoin ${g.reconnect.after.rejoin}; the home put away: ${g.reconnect.after.homeAway}; the camera at ${cam4 ? fmt(cam4) : "(none)"}; ${g.reconnect.seen.length} relayed move(s) after the nudge`);
    manifest.steps_ok.guest = { ok: true, detail: "the guest legs ran" };
    const pEnd = await probe();
    manifest.corrections_first_boot = pEnd && pEnd.moves ? Number(pEnd.moves.count) : null;
    save();
  };

  try {
    relay = await TR.startRelay({
      sourceExe: EXE,
      // Its copy must be the bytes the gate judged, like the rig's (BUG-133).
      expectSha256: fresh.result && fresh.result.exe_sha256,
      prefix: "verify-copresence-relay-",
      config: { server_name: "verify-copresence plots relay" },
      env: { PUBLIC_HOSTS: OUTSIDE_HOST },
    });
    manifest.relay = { url: relay.httpUrl, pid: relay.pid, dir: relay.dir, health: relay.health, listening: relay.listening.map((x) => x.line) };
    manifest.steps_ok.relay = relay.health
      ? { ok: true, detail: `${relay.httpUrl} answered /health (pid ${relay.pid}); ${loopbackNote(relay)}` }
      : { ok: false, detail: `${relay.httpUrl} never answered /health: ${relay.logText().slice(-400)}` };
    step("relay", manifest.steps_ok.relay.ok, manifest.steps_ok.relay.detail);
    if (!relay.health) throw new Error("the throwaway relay did not come up");

    if (order === "guest") {
      await guestRun();
    } else {
      if (order === "walker-first") await startWalker();

      const pr = await bootAndEnter(manifest.entry, "");
      const joined = !!(pr && pr.ok && pr.game_joined && pr.copresence_active && pr.welcomed !== false);
      manifest.steps_ok.joined = {
        ok: joined,
        detail: pr
          ? `world_loaded=${pr.world_loaded} game_joined=${pr.game_joined} copresence_active=${pr.copresence_active} welcomed=${pr.welcomed} refused=${pr.copresence_refused}` +
            (pr.copresence_refused_note ? ` ("${pr.copresence_refused_note}")` : "")
          : "the recorder never answered",
      };
      step("join", joined, manifest.steps_ok.joined.detail);
      if (!joined) throw new Error("the game never joined the shared world");
      // Let the move settle (the rebuild runs on the welcome's frame), then read
      // where the game put its home and its camera.
      await sleep(2000);
      const pj = await probe();
      manifest.game_plot = pj && pj.home_plot ? pj.home_plot.id : null;
      manifest.camera_after_join = pj && pj.camera_end ? pj.camera_end.pos : null;
      // Where the home's own things stand (Respawn point, hologram, showroom
      // stage, animals, plants): judged against the plot the game should hold.
      manifest.home_things = pj && pj.home_things ? pj.home_things : null;
      // The ship's plots, from the game that made them (the ring's come from its generator, not from a
      // file); which kind a player is given and what their home comes with, from the tree.
      manifest.plots = pj && Array.isArray(pj.ship_plots) ? pj.ship_plots : [];
      manifest.home_kind = TREE.home.plotKind;
      manifest.home_carries = TREE.home.carries;
      step(
        "home",
        true,
        `the game's home stands on ${manifest.game_plot || "(no plot reported)"} (built on ${pj ? pj.boot_plot : "?"} at boot, the welcome did "${pj ? pj.last_welcome : "?"}"); its camera at ${manifest.camera_after_join ? fmt(manifest.camera_after_join) : "(none)"}; it reports ${manifest.plots.length} plots, ${manifest.plots.filter((p) => p.kind === manifest.home_kind).length} of them ${manifest.home_kind}`,
      );

      if (order === "game-first") await startWalker();

      // The builds held back for the length of the recording (BUG-161).
      holdBuildsFor(`the walk at home (${order})`);
      clearDone("remote_players_done.json");
      req("remote_players_request.json", { seconds: PLOTS_RECORD_S });
      step("record", true, `recording every frame for ${PLOTS_RECORD_S} s of the game's frame clock (one walk cycle is ${CYCLE_S.toFixed(2)} s)`);
      const rec = await waitFile("remote_players_done.json", (PLOTS_RECORD_S + 60) * 1000);
      letGo();
      if (!rec || rec.ok !== true) {
        step("samples", false, `no recording came back: ${JSON.stringify(rec && rec.error)}`);
      } else {
        fs.copyFileSync(path.join(DEBUG, "remote_players_done.json"), path.join(out, "samples.json"));
        manifest.samples = "samples.json";
        step("samples", true, `${rec.frame_count} frames over ${rec.recorded_s.toFixed(2)} s of frame clock`);
      }
      const stillWalking = walker && walker.exitCode === null;
      manifest.steps_ok.walker = {
        ok: stillWalking,
        detail: stillWalking
          ? `${PLOTS_WALKER_NAME} (entity ${manifest.walker.id}) was still walking when the recording ended`
          : `${PLOTS_WALKER_NAME} had stopped (exit ${walker ? walker.exitCode : "none"}) before the recording ended`,
      };
      step("walked", stillWalking, manifest.steps_ok.walker.detail);

      // ── MEET IN A SHARED PLACE (increment 2, "Meet in the Commons"). The game reports its door
      // points (from its own corridor geometry); the rig plans the place, the stage in it and both
      // walks on them (copresence-stage.js `meetingStage`).
      // The game walks from its door to the place in steps the relay
      // accepts and stands at the meeting pose; the walker steps out of the world
      // and back in at ITS door, walks out through its corridor to the place
      // and along the line in front of the game's camera; the game records where
      // it drew it, and photographs it.
      const dp = await doorPointsOf();
      if (!dp || dp.ok !== true) {
        manifest.steps_ok.meet = { ok: false, detail: `the game reported no door points: ${JSON.stringify(dp)}` };
        step("doors", false, manifest.steps_ok.meet.detail);
        throw new Error("no door points");
      }
      manifest.door_points = dp;
      step("doors", true, `the game reported ${dp.places.length} places (${dp.places.map((p) => p.id).join(", ")}) and ${dp.doors.length} doors`);
      const wPlace = dp.places.find((p) => p.id === `plot:${manifest.walker_plot}`);
      if (!wPlace || !wPlace.door) throw new Error(`the walker's plot ${manifest.walker_plot} is not in the door points`);
      const ownPlot = CS.ownPlot(dp);
      const gameDoor = ownPlot && ownPlot.door ? ownPlot.door : manifest.home_things && manifest.home_things.respawn;
      // What every walk is planned on: the report with the furniture that stops a walk in it.
      const on = CS.furnished(dp, TREE);
      const met = CS.meetingStage(dp, on, { gameDoor, walkerDoor: wPlace.door, distance: DISTANCE, radius: RADIUS, pose: ASKED.meet });
      const pace = met.error ? met : CS.meetPace(met.walker.length, { speed: MEET_ROUTE_SPEED, maxSpeed: WALK_MPS, radius: RADIUS, lineSpeed: SPEED });
      if (pace.error) {
        manifest.steps_ok.meet = { ok: false, detail: `no meeting: ${pace.error}` };
        step("meet", false, manifest.steps_ok.meet.detail);
        throw new Error("no meeting place");
      }
      const { plan, cam: meetCam, yaw: myaw } = met;
      const mpitch = ASKED.meet ? ASKED.meet.pitch : STAGE_PITCH;
      const meetPose = poseText(meetCam, myaw, mpitch);
      const gameWalk = { points: stepsAlong(gameDoor, met.game.waypoints, MEET_STEP_M), doors: met.game.doors };
      step(
        "meet_stage",
        true,
        `in ${met.place.id}: the camera at ${fmt(meetCam)} yaw ${myaw.toFixed(2)}, the line ${fmt(plan.start)} -> ${fmt(plan.end)}, ${met.clear.toFixed(1)} m clear all round; ${met.game.length.toFixed(0)} m for the game to walk, ${met.walker.length.toFixed(0)} m for the walker`,
      );
      // From its door, so the walk is the one a person takes out of their home, ending facing
      // the line the walker will walk (BUG-165: it turns there as a person does).
      const markGame = walkerOut.length;
      const gameSteps = [gameDoor, ...gameWalk.points];
      await walkRoute(gameSteps, myaw, mpitch, "meet");
      await sleep(1500);
      // At the meeting pose already, facing the line: this only stands it exactly there (no move;
      // refused if the walk stopped short).
      await turnTo(meetPose);
      await sleep(2500);
      const c1 = await probe();
      await sleep(1000);
      const c2 = await probe();
      const camA = c1 && c1.camera_end;
      const camB = c2 && c2.camera_end;
      const drift = camA && camB ? Math.hypot(...camB.pos.map((v, i) => v - camA.pos[i])) : Infinity;
      const turn = camA && camB ? Math.abs(camB.yaw - camA.yaw) : Infinity;
      const off = camB ? Math.hypot(...camB.pos.map((v, i) => v - meetCam[i])) : Infinity;
      const stillIn = !!(c2 && c2.game_joined && c2.copresence_active);
      const parked = drift < 0.01 && turn < 0.001 && stillIn && off < 0.5;
      manifest.steps_ok.meet_camera = {
        ok: parked,
        detail: camB
          ? `the game moved from its door ${fmt(gameDoor)} through ${gameWalk.doors.join(", ")} in ${gameSteps.length} steps to ${fmt(camB.pos)} yaw ${camB.yaw.toFixed(3)} (asked ${meetPose}, ${off.toFixed(3)} m off); ` +
            `${drift < 0.01 && turn < 0.001 ? "holding still" : `NOT holding still (${drift.toFixed(3)} m, ${turn.toFixed(4)} rad)`}; ${stillIn ? "still in the shared world" : "NOT in the shared world any more"}`
          : "the game never reported its camera",
      };
      step("meet_cam", parked, manifest.steps_ok.meet_camera.detail);
      // A clear view of the line before the walker comes (the first-run privacy window).
      manifest.steps_ok.meet_view = await clearFirstRunWindows();
      step("meet_view", manifest.steps_ok.meet_view.ok, manifest.steps_ok.meet_view.detail);
      // Where the relay held the game when it got there: the last of its moves the
      // walker at home saw (any entity but the walker's own).
      const gameSeen = seenSince(markGame, null, manifest.walker.id);
      const gameHeld = gameSeen.length ? gameSeen[gameSeen.length - 1] : null;
      step("meet_held", !!gameHeld, `the relay passed on ${gameSeen.length} of the game's moves; the last at ${gameHeld ? fmt(gameHeld) : "(never)"}`);

      // The walker steps out (cleanly: the relay takes its figure out at once) and
      // comes back at its own door, then walks out through its corridor.
      const left = await stopWalker();
      step("meet_out", left, left ? `${PLOTS_WALKER_NAME} stepped out of the shared world (game_leave)` : "the walker did not stop when asked; it was killed (the relay holds its figure for its grace)");
      await sleep(1500);
      const wDoor = dp.doors.find((d) => d.from === wPlace.id || d.to === wPlace.id);
      const wRoute = met.walker;
      const routeArg = wRoute.waypoints.slice(0, -1); // the line's start is where the path begins
      const routeClearOk = routeClear([wPlace.door, ...wRoute.waypoints], { start: plan.start, end: plan.end });
      const routeLen = wRoute.length;
      const { recordS: meetRecordS, speed: routeSpeed } = pace;
      // The builds held back for the length of the recording (BUG-161).
      holdBuildsFor(`the meeting in ${met.place.id} (${order})`);
      clearDone("remote_players_done.json");
      req("remote_players_request.json", { seconds: meetRecordS });
      step("meet_record", true, `recording ${meetRecordS} s: the walker's ${routeLen.toFixed(1)} m route through ${wRoute.doors.join(", ")} at ${routeSpeed.toFixed(2)} m/s, then the line`);
      const w2 = spawnWalker([
        "--axis", plan.axis,
        "--center", plan.center.join(","),
        "--route", routeArg.map((p) => p.join(",")).join(";"),
        "--route-speed", routeSpeed.toFixed(3),
        "--home-spawn", wPlace.door_local.join(","),
      ]);
      const inWorld2 = await waitLine(SP.IN_WORLD_RE, 40000, w2.from);
      if (!inWorld2) throw new Error(`the walker never came back into the world: ${walkerOut.slice(w2.from).map((o) => o.line).join(" | ")}`);
      const w2id = Number(inWorld2.m[1]);
      const w2start = [Number(inWorld2.m[2]), Number(inWorld2.m[3]), Number(inWorld2.m[4])];
      const atDoor = Math.hypot(...w2start.map((v, i) => v - wPlace.door[i]));
      step("meet_walker", atDoor < 0.5, `${PLOTS_WALKER_NAME} back in the world as entity ${w2id} at ${fmt(w2start)}, ${atDoor.toFixed(2)} m from its door ${fmt(wPlace.door)}; walking out through ${wRoute.doors.join(", ")}`);
      const onPath2 = await waitLine(/on the path at/, (routeLen / routeSpeed + 30) * 1000, w2.from);
      let shots = [];
      if (onPath2) {
        shots = await takeShots(PLOTS_WALKER_NAME, onPath2.hit.epoch + DRAW_DELAY_S * 1000, (2 * RADIUS) / SPEED, out, "meet_");
      }
      step("meet_shots", shots.length === 2 && shots.every((s) => s.file), onPath2 ? shots.map((s) => (s.file ? `${s.file} at ${s.s_after_reaching_line} s into the line` : `failed: ${s.error}`)).join("; ") : "the walker never reached the line");
      const presentRe = /player present: entity (\d+) "[^"]*" at \(([-\d.]+), ([-\d.]+), ([-\d.]+)\)/;
      const recM = await waitFile("remote_players_done.json", (meetRecordS + 60) * 1000);
      letGo();
      if (recM && recM.ok === true) {
        fs.copyFileSync(path.join(DEBUG, "remote_players_done.json"), path.join(out, "meet_samples.json"));
        step("meet_samples", true, `${recM.frame_count} frames over ${recM.recorded_s.toFixed(2)} s of frame clock`);
      } else {
        step("meet_samples", false, `no recording came back: ${JSON.stringify(recM && recM.error)}`);
      }
      // What the walker saw of the game: the relay's word when it joined, and any move after.
      const sawGame = walkerOut
        .slice(w2.from)
        .map((o) => o.line.match(presentRe) || o.line.match(sawRe))
        .filter((x) => x && Number(x[1]) !== w2id)
        .map((x) => [Number(x[2]), Number(x[3]), Number(x[4])]);
      manifest.meet = {
        pose: meetPose,
        place: { id: met.place.id, min: met.place.min, max: met.place.max },
        line: { start: plan.start, end: plan.end, center: plan.center, axis: plan.axis, radius: RADIUS },
        line_dir: plan.dir,
        camera_yaw: camB ? camB.yaw : myaw,
        gameFrom: gameDoor,
        gameSteps: [...gameSteps.slice(1), camB ? camB.pos : meetCam],
        // Every position the relay passed on for the game on its way (the walker at home logged
        // them): judgeMeet finds each planned step among them, in order (increment 2 review,
        // finding 12; the plan alone was judged before).
        gameRelayed: gameSeen,
        gameCamera: camB ? camB.pos : null,
        gameHeld,
        // The walker's door, from the door points: it must come back into the world there
        // (finding 13, judgeMeet's walker_from_its_door).
        walkerDoor: wPlace.door,
        walkerTube: wDoor ? { min: wDoor.tube[0], max: wDoor.tube[1] } : null,
        walkerSawGame: sawGame,
        walker_route: [wPlace.door, ...wRoute.waypoints],
        route_clear: routeClearOk,
        walker: { id: w2id, name: PLOTS_WALKER_NAME, start: w2start, on_line_epoch_ms: onPath2 ? onPath2.hit.epoch : null },
        samples: recM && recM.ok === true ? "meet_samples.json" : null,
        screenshots: shots,
      };
      manifest.steps_ok.meet = { ok: true, detail: "the meeting ran" };
      save();
      // From here on the walker of the 1b legs is the one at the meeting (still walking its line).
      manifest.walker.meet_id = w2id;

      // ── THE OVERSIZED JUMP (increment 4: the relay's speed check). At the meeting, where the walker
      // sees it (on the ring the Commons, where the crew look comes next, is past the walker's view).
      // The game stands still where the relay holds it, then jumps (the `cam` verb) to the shared
      // zones' place farthest from there, farther than anyone can go in one update. The relay must answer with a correction,
      // the game stand back where the relay holds it, nothing of the jump reach the walker, and
      // the game's next move reach it: corrected, never frozen (the old 100 m rule refused such a
      // move without a word, and every one after it).
      {
        const gameEntity = (() => {
          const hit = walkerOut.slice(w2.from).map((o) => o.line.match(presentRe) || o.line.match(sawRe)).find((x) => x && Number(x[1]) !== w2id);
          return hit ? Number(hit[1]) : null;
        })();
        const pj0 = await probe();
        const jFrom = camOf(pj0);
        const jYaw = pj0 && pj0.camera_end ? pj0.camera_end.yaw : 0;
        const jPitch = pj0 && pj0.camera_end ? pj0.camera_end.pitch : 0;
        // Where the relay holds it: the last the walker heard, on joining or since (it stands still).
        const jHeld = sawGame.length ? sawGame[sawGame.length - 1] : null;
        const allowance = bankedAllowanceM(fs.readFileSync(SHARED_WORLD_RON, "utf8"));
        // The shared place farthest from here that the walker at the meeting still has in view
        // (farPlaceInView): a jump the relay let through must reach someone to be caught.
        const jTarget = CS.farStage(dp, on, { from: jFrom || meetCam, watchers: [plan.start, plan.end], viewM: farViewM() });
        if (!jTarget) throw new Error(`no shared place is within ${farViewM()} m of the walker's line ${fmt(plan.start)} to ${fmt(plan.end)}`);
        const markJump = walkerOut.length;
        await showcase({ cam: `${jTarget.join(",")},${jYaw},${jPitch}` });
        const before = pj0 && pj0.moves ? pj0.moves : null;
        await until((p) => p.moves && before && Number(p.moves.count) > Number(before.count), 10000);
        await sleep(1500);
        const pj1 = await probe();
        const relayedAfterJump = gameEntity === null ? [] : seenSince(markJump, gameEntity);
        const camJ = camOf(pj1);
        const nudgedJ = camJ ? CS.clearStep(camJ, groundWalls(on.route)) : null;
        const markNudgeJ = walkerOut.length;
        if (nudgedJ) await walkGame(nudgedJ, jYaw, jPitch, "jump_nudge");
        await sleep(2500);
        manifest.jump = {
          from: jFrom,
          held: jHeld,
          target: jTarget,
          allowance_m: allowance,
          before,
          after: pj1 && pj1.moves ? pj1.moves : null,
          camera: camJ,
          relayedAfterJump,
          // The notices on screen after the correction (the one sentence the game shows, R7).
          notices: pj1 && Array.isArray(pj1.notices) ? pj1.notices : null,
          nudged: nudgedJ,
          seen: gameEntity === null ? [] : seenSince(markNudgeJ, gameEntity),
          entity: gameEntity,
        };
        const jl = manifest.jump.after && manifest.jump.after.last;
        step(
          "jump",
          true,
          `jumped from ${jFrom ? fmt(jFrom) : "?"} to ${fmt(jTarget)} (the relay allows ${allowance === null ? "?" : allowance.toFixed(1)} m in one update); ` +
            (jl ? `correction ${jl.seq} (${jl.reason}) stood the game at ${fmt(jl.at)}` : "NO correction reached the game") +
            `; its camera now at ${camJ ? fmt(camJ) : "(none)"}; ${manifest.jump.seen.length} relayed move(s) after the nudge`,
        );
        save();
      }

      // ── The crew at work (increment 3): the game walks to the Commons and looks at them there and
      // in the mess hall (crewLook).
      manifest.expect_crew = crewInTree();
      {
        const here = await probe();
        manifest.crew_look = await crewLook({ out, dp, on, from: camOf(here) || meetCam, walkRoute, turnTo, step, showcase });
        save();
      }

      // ── Step out of the shared world and back (the second review of 1b). The
      // relay takes the game out at its game_leave and, when it joins again,
      // spawns it AFRESH at its door, wherever the game stands. Out of the world,
      // the game is moved to the place on the ship farthest from its door (more
      // than 100 m: one of the shared zones' corners, from the door points), so a
      // game that stayed where it stood would have every update refused by the
      // relay's 100 m rule. The walker (still walking) logs where the relay
      // spawned it and every move the relay passes on.
      const before = await probe();
      const door = before && before.home_things ? before.home_things.respawn : null;
      const yaw = before && before.camera_end ? before.camera_end.yaw : 0;
      const pitch = before && before.camera_end ? before.camera_end.pitch : 0;
      // The far place: the shared place farthest from the door that the walker at the meeting
      // still has in view (farPlaceInView). Since the twelve plots First Street runs 1.1 km, and
      // the relay sends nothing about a player out of view, so a far place past the walker's view
      // would leave walk_away, respawn_* and editor_* reading nothing.
      const farTarget = CS.farStage(dp, on, { from: door || gameDoor, watchers: [plan.start, plan.end], viewM: farViewM(), walkFrom: [door || gameDoor] });
      if (!farTarget) throw new Error(`no shared place within ${farViewM()} m of the walker's line ${fmt(plan.start)} to ${fmt(plan.end)} can be walked to`);
      const mark = walkerOut.length;
      await showcase({ solo: "1" });
      const outside = await until((p) => p.game_joined === false, 20000);
      const stepped = !!(outside && outside.game_joined === false);
      step("step_out", stepped, stepped ? "the game stepped out of the shared world (solo)" : `the game did not step out: game_joined=${outside && outside.game_joined}`);
      if (!stepped) throw new Error("the game never stepped out of the shared world");
      // EVIDENCE, not judged: out of the world (no move is sent), a picture of the neighbour's
      // plot from the shared zone its corridor runs to, 2 m in from its mouth, looking back down
      // the corridor at its door: the hole in the zone's wall, the corridor, and the neighbour's
      // home drawn as the default design (increment 2, crates/humanity-ship/src/neighbours.rs).
      const nbr = dp.doors.find((d) => d.from.startsWith("plot:") && !(dp.places.find((p) => p.id === d.from) || {}).own);
      if (nbr) {
        const dir = [0, 1, 2].map((k) => nbr.mouths[1][k] - nbr.mouths[0][k]);
        const dl = Math.hypot(dir[0], dir[2]) || 1;
        const eye = [nbr.mouths[1][0] + (dir[0] / dl) * 2, nbr.mouths[1][1] + 1.7, nbr.mouths[1][2] + (dir[2] / dl) * 2];
        const lookYaw = Math.atan2(-dir[0] / dl, dir[2] / dl);
        await showcase({ cam: `${eye.join(",")},${lookYaw},0` });
        await sleep(2500);
        const shot = await screenshot("neighbour");
        if (shot.ok) fs.copyFileSync(shot.src, path.join(out, "neighbour.png"));
        manifest.neighbour_view = { door: `${nbr.from}->${nbr.to}`, eye, yaw: lookYaw, file: shot.ok ? "neighbour.png" : null, error: shot.ok ? null : shot.error };
        step("neighbour", true, `evidence: ${shot.ok ? "neighbour.png" : `no picture (${shot.error})`}, from ${fmt(eye)} looking down ${nbr.from}'s corridor`);
      }
      await showcase({ cam: `${farTarget.join(",")},${yaw},${pitch}` });
      await sleep(2500);
      const atFar = await probe();
      const far = atFar && atFar.camera_end ? atFar.camera_end.pos : null;
      step("far", !!far, `out of the world, moved to ${far ? fmt(far) : "(unknown)"} (asked ${fmt(farTarget)}), ${door && far ? Math.hypot(far[0] - door[0], far[2] - door[2]).toFixed(1) : "?"} m from the door at ${door ? fmt(door) : "?"}`);
      await showcase({ solo: "0" });
      const back = await until((p) => p.game_joined && p.welcomed, 30000);
      const rejoined = !!(back && back.game_joined && back.welcomed);
      step("step_back", rejoined, rejoined ? "the game joined the shared world again and its welcome was applied" : `no rejoin: game_joined=${back && back.game_joined} welcomed=${back && back.welcomed}`);
      if (!rejoined) throw new Error("the game never rejoined the shared world");
      // The game is the only other player, and the walker never logs itself; its name is the
      // relay's (the game may join as "Player"), so it is not matched.
      const nameRe = /in view: entity (\d+) "[^"]*" at \(([-\d.]+), ([-\d.]+), ([-\d.]+)\)/;
      let joinedLine = null;
      for (const t0 = Date.now(); Date.now() - t0 < 10000 && !joinedLine; ) {
        joinedLine = walkerOut.slice(mark).map((o) => o.line.match(nameRe)).find(Boolean) || null;
        if (!joinedLine) await sleep(200);
      }
      const entity = joinedLine ? Number(joinedLine[1]) : null;
      const relaySpawn = joinedLine ? [Number(joinedLine[2]), Number(joinedLine[3]), Number(joinedLine[4])] : null;
      await sleep(1500);
      const settled = await probe();
      const camera = settled && settled.camera_end ? settled.camera_end.pos : null;
      // One small step, by the same verb a person's walk amounts to: the move the
      // relay must pass on.
      const nudged = camera ? CS.clearStep(camera, groundWalls(on.route)) : null;
      const markNudge = walkerOut.length;
      if (nudged) await showcase({ cam: `${nudged.join(",")},${yaw},${pitch}` });
      await sleep(2500);
      const seen = seenSince(markNudge, entity);
      manifest.rejoin = { far, relaySpawn, camera, nudged, seen, entity, door, far_target: farTarget };
      manifest.steps_ok.rejoin = { ok: true, detail: `rejoined as entity ${entity}, the relay spawned it at ${relaySpawn ? fmt(relaySpawn) : "(never seen)"}` };
      step("rejoin", true, `${manifest.steps_ok.rejoin.detail}; its camera at ${camera ? fmt(camera) : "(none)"}; ${seen.length} relayed move(s) seen after the nudge to ${nudged ? fmt(nudged) : "(none)"}`);
      // The crew drawn again after a way back into the world: recorded where the relay tells of some of them. From the
      // ring's second home that is a walk towards the Commons and back (copresence-stage.js `crewWatch`, 2026-12-24).
      const crewAgain = async (leg, at, stepId) => {
        const sites = CS.crewSites(dp, TREE.crew, TREE.shared);
        const look = crewStageFrom(dp, on, CS.crewPlace(dp, TREE.crew), at);
        const watch = look.error ? look : CS.crewWatch(on.route, at, look.cam, sites, inViewM(fs.readFileSync(SHARED_WORLD_RON, "utf8")));
        if (watch.error) step(stepId, false, `nowhere to look for the crew from ${fmt(at)}: ${watch.error}`);
        const there = !watch.error && (await walkRoute(watch.points, yaw, pitch, stepId));
        leg.crew_at = there ? watch.at : at;
        leg.crew_expected = crewExpected(dp, leg.crew_at);
        leg.crew_samples = await recordCrewAfter(`${stepId}_samples.json`, stepId, out, step);
        if (there) await walkRoute(watch.back, yaw, pitch, `${stepId}_back`);
      };
      await crewAgain(manifest.rejoin, nudged || door, "rejoin_crew");
      save();

      // ── THE HOME'S OWN TELEPORTER (the review of increment 4, R1: no leg stepped on one, so a
      // lost declaration would have had every use of it corrected with every check green). A home
      // whose design has a pair is walked onto its west pad, which jumps it farther than the relay
      // lets anyone move in one update. The ring's homestead has none (its verdict says so).
      // From its door the game stands beside the west pad (one
      // `cam` step under the relay's allowance after standing still: the home's rooms are walled,
      // and this rig plans no routes through them), then walks onto the pad: the pad jumps it to
      // the east one and its next update declares the jump, which the relay must pass on with no
      // correction. Then it steps off, back on (the way back), and stands at its door again.
      {
        const allowanceT = bankedAllowanceM(fs.readFileSync(SHARED_WORLD_RON, "utf8"));
        const pt = await probe();
        const links = pt && Array.isArray(pt.transit) ? pt.transit.filter((l) => l.zone === "home") : [];
        // The west pad: the home link whose entry pad stands farthest west (least x).
        const link = links.slice().sort((a, b) => a.from_at[0] - b.from_at[0] || a.from_at[2] - b.from_at[2])[0] || null;
        const tele = { link, allowance_m: allowanceT, entity, design: TREE.home.kind, in_design: TREE.home.teleporters, links: pt && Array.isArray(pt.transit) ? links.length : null };
        manifest.tele = tele;
        if (tele.in_design === 0) {
          step("tele", tele.links === 0, `the home's design (${tele.design}) has no teleporter to walk onto; the game reports ${tele.links} link(s) in the home`);
        } else if (!link) {
          step("tele", false, `the game reports no teleporter link in its home (${links.length} home link(s))`);
        } else {
          // The walls of the pad's own storey (`from_at` is its floor point).
          const onto = padApproach(link.from_at, storeyWalls(dp, link.from_at[1]));
          tele.approach = onto.p;
          await sleep(2000); // standing still: the relay's allowance fills
          await showcase({ cam: `${onto.p.join(",")},${yaw},${pitch}` });
          await sleep(1500);
          const pa = await probe();
          tele.before = pa && pa.moves ? pa.moves : null;
          tele.at_pad = camOf(pa);
          const markTele = walkerOut.length;
          // Onto the pad's middle at a walk: the pad jumps the game as it steps in, which ends the walk.
          await showcase({ walk_to: `${link.from_at[0]},${onto.p[1]},${link.from_at[2]},${yaw},${pitch},3` });
          await until((p) => p.moves && p.moves.walking === false, 15000);
          await sleep(2500);
          const pt2 = await probe();
          tele.camera = camOf(pt2);
          tele.after = pt2 && pt2.moves ? pt2.moves : null;
          tele.seen = entity === null ? [] : seenSince(markTele, entity);
          const hereT = tele.camera;
          step(
            "tele",
            true,
            `stepped onto ${link.from} at ${fmt(link.from_at)} from ${fmt(onto.p)}: the camera now at ${hereT ? fmt(hereT) : "(none)"} (${link.to} is at ${fmt(link.to_at)}); ${tele.seen.length} relayed move(s) after it; corrections ${tele.before ? tele.before.count : "?"} before, ${tele.after ? tele.after.count : "?"} after`,
          );
          // The way back: off the east pad, a moment off every pad (they re-arm 1.2 s after), back
          // onto it, which lands on the west pad; then one step under the allowance to the door.
          const off = padApproach(link.to_at, storeyWalls(dp, link.to_at[1]));
          await walkGame(off.p, yaw, pitch, "tele_off");
          await sleep(1800);
          await showcase({ walk_to: `${link.to_at[0]},${off.p[1]},${link.to_at[2]},${yaw},${pitch},3` });
          await until((p) => p.moves && p.moves.walking === false, 15000);
          await sleep(2500);
          const pb = await probe();
          tele.back = { camera: camOf(pb), moves: pb && pb.moves ? pb.moves : null };
          await showcase({ cam: `${(nudged || door).join(",")},${yaw},${pitch}` });
          await sleep(2000);
          const pd = await probe();
          tele.home = camOf(pd);
          step("tele_back", true, `back through the link to ${tele.back.camera ? fmt(tele.back.camera) : "(none)"}, then at the door ${tele.home ? fmt(tele.home) : "(none)"}; corrections now ${pd && pd.moves ? pd.moves.count : "?"}`);
        }
        save();
      }

      // ── Respawn far from the door (the third review of 1b). In the world this
      // time, the game walks to the same far place in steps the relay accepts
      // (through the doors, from the door points), so the relay holds it there (the
      // walker sees it arrive), and presses Respawn (the showcase `respawn` verb).
      // Respawn puts the game at its door, more than 100 m from where the relay
      // holds it: unless the relay stands it there too, every update is refused
      // and the others see it frozen at the far end.
      const route = routeTo(on, nudged || door || farTarget, farTarget);
      const markWalk = walkerOut.length;
      await walkRoute(route, yaw, pitch, "respawn");
      await sleep(1500);
      const walked = seenSince(markWalk, entity);
      const heldFar = walked.length ? walked[walked.length - 1] : null;
      const atFarEnd = !!heldFar && Math.hypot(heldFar[0] - farTarget[0], heldFar[2] - farTarget[2]) < 3;
      step(
        "walk_away",
        atFarEnd,
        `walked ${route.length} steps to ${fmt(farTarget)}; the relay last passed on the game at ${heldFar ? fmt(heldFar) : "(never)"} (${walked.length} relayed move(s))`,
      );
      const markRespawn = walkerOut.length;
      // At its front door, as before respawners (the dev place "door", engine/wake.rs): the
      // legs after this one walk from the door on the ground floor, and the Homestead's own
      // respawner is upstairs (verify-respawn judges the pods; the guest leg wakes in General
      // Services through the relay).
      await showcase({ respawn: "door" });
      let respawnLine = null;
      for (const t0 = Date.now(); Date.now() - t0 < 15000 && !respawnLine; ) {
        respawnLine = walkerOut.slice(markRespawn).map((o) => o.line.match(nameRe)).find(Boolean) || null;
        if (!respawnLine) await sleep(200);
      }
      const respawnEntity = respawnLine ? Number(respawnLine[1]) : entity;
      const relayRespawn = respawnLine ? [Number(respawnLine[2]), Number(respawnLine[3]), Number(respawnLine[4])] : null;
      await until((p) => p.game_joined && p.welcomed, 20000);
      await sleep(1500);
      const afterRespawn = await probe();
      const camera2 = afterRespawn && afterRespawn.camera_end ? afterRespawn.camera_end.pos : null;
      const nudged2 = camera2 ? CS.clearStep(camera2, groundWalls(on.route)) : null;
      const markNudge2 = walkerOut.length;
      if (nudged2) await showcase({ cam: `${nudged2.join(",")},${yaw},${pitch}` });
      await sleep(2500);
      const seen2 = seenSince(markNudge2, respawnEntity);
      manifest.respawn = { far: heldFar, relaySpawn: relayRespawn, camera: camera2, nudged: nudged2, seen: seen2, entity: respawnEntity, route };
      manifest.steps_ok.respawn = {
        ok: true,
        detail: relayRespawn ? `respawned as entity ${respawnEntity}, the relay spawned it at ${fmt(relayRespawn)}` : "the walker never saw the game join again after Respawn",
      };
      step("respawn", true, `${manifest.steps_ok.respawn.detail}; its camera at ${camera2 ? fmt(camera2) : "(none)"}; ${seen2.length} relayed move(s) seen after the nudge`);
      await crewAgain(manifest.respawn, nudged2 || door, "respawn_crew");
      save();

      // ── Shutting the build editor far from the build spot (round 5 of the 1b
      // review). At its door after Respawn, the game opens the build editor and
      // shuts it (the showcase `build_editor` verb, the B key's own function):
      // that puts the build-mode avatar where it stands and stands it there, its
      // build spot. Then it walks, in steps the relay accepts, to the same far
      // place, more than 100 m from that spot, and opens and shuts the editor
      // again. Shutting it used to stand the game at the build spot, a jump the
      // relay refuses: frozen at the far place for everyone else.
      // A point 1 m from `at` toward `to`, across the floor (x and z).
      const nudgeToward = (at, to) => {
        const dx = to[0] - at[0];
        const dz = to[2] - at[2];
        const len = Math.hypot(dx, dz) || 1;
        return [at[0] + dx / len, at[1], at[2] + dz / len];
      };
      const editorTo = async (open) => {
        await showcase({ build_editor: open ? "1" : "0" });
        return until((p) => p.build_editor === open, 10000);
      };
      const opened1 = await editorTo(true);
      await sleep(1000);
      const shut1 = await editorTo(false);
      await sleep(1500);
      const atSpot = await probe();
      const buildSpot = atSpot && atSpot.camera_end ? atSpot.camera_end.pos : null;
      const toggled = !!(opened1 && opened1.build_editor === true && shut1 && shut1.build_editor === false);
      step(
        "editor_spot",
        toggled && !!buildSpot,
        toggled
          ? `opened and shut the build editor at the door; the build spot is ${buildSpot ? fmt(buildSpot) : "(unknown)"}`
          : `the build editor did not open and shut (build_editor ${opened1 && opened1.build_editor}, then ${shut1 && shut1.build_editor}); a build without the verb?`,
      );
      // ── SHUTTING THE EDITOR AWAY FROM THE BUILD SPOT (the review of increment 4, R1: in every
      // green run both editor closes were moves of 0 m, so a lost declaration would have had every
      // real one corrected with every check green). From the build spot the game walks about 60 m
      // into the ship (`editorJumpTarget`: more than the relay lets anyone move in one update,
      // well inside the 90 m an editor close may jump), opens the editor and shuts it: the close
      // stands it back at the build spot on its own plot, a jump its next update declares, which
      // the relay must pass on with no correction.
      if (toggled && buildSpot) {
        const allowanceE = bankedAllowanceM(fs.readFileSync(SHARED_WORLD_RON, "utf8"));
        const ejTarget = editorJumpTarget(on.route, buildSpot, allowanceE);
        const ej = { buildSpot, allowance_m: allowanceE, target: ejTarget.at || null };
        manifest.editorjump = ej;
        if (ejTarget.error) {
          step("editorjump", false, ejTarget.error);
        } else {
          const walkedThere = await walkRoute(ejTarget.route, yaw, pitch, "editorjump");
          await sleep(1500);
          const pw = await probe();
          ej.walkedTo = camOf(pw);
          ej.before = pw && pw.moves ? pw.moves : null;
          const markEj = walkerOut.length;
          const o = await editorTo(true);
          await sleep(1000);
          const sh = await editorTo(false);
          ej.toggled = !!(o && o.build_editor === true && sh && sh.build_editor === false);
          await sleep(2500);
          const pe = await probe();
          ej.camera = camOf(pe);
          ej.after = pe && pe.moves ? pe.moves : null;
          ej.seen = seenSince(markEj, respawnEntity);
          step(
            "editorjump",
            walkedThere,
            `walked ${ejTarget.dist.toFixed(1)} m from the build spot ${fmt(buildSpot)} to ${ej.walkedTo ? fmt(ej.walkedTo) : "(none)"}, opened and shut the editor (${ej.toggled ? "it did" : "it did NOT"}): the camera now at ${ej.camera ? fmt(ej.camera) : "(none)"}; ${ej.seen.length} relayed move(s) after the shut; corrections ${ej.before ? ej.before.count : "?"} before, ${ej.after ? ej.after.count : "?"} after`,
          );
        }
        save();
        const route3 = routeTo(on, buildSpot, farTarget);
        const markWalk3 = walkerOut.length;
        await walkRoute(route3, yaw, pitch, "editor_far");
        await sleep(1500);
        const walked3 = seenSince(markWalk3, respawnEntity);
        const held3 = walked3.length ? walked3[walked3.length - 1] : null;
        step(
          "walk_away2",
          !!held3 && Math.hypot(held3[0] - farTarget[0], held3[2] - farTarget[2]) < 3,
          `walked ${route3.length} steps to ${fmt(farTarget)}; the relay last passed on the game at ${held3 ? fmt(held3) : "(never)"} (${walked3.length} relayed move(s))`,
        );
        const opened2 = await editorTo(true);
        await sleep(1000);
        const shut2 = await editorTo(false);
        await sleep(1500);
        const afterShut = await probe();
        const camera3 = afterShut && afterShut.camera_end ? afterShut.camera_end.pos : null;
        // One metre back along the walk, not on along +Z: the far place can stand at the end of
        // street-1, where +Z runs into its end wall and the step stops short (the first green run
        // of this leg: the relay passed the move, at 194.67 for a nudge to 195).
        const toward = route3.length > 1 ? route3[route3.length - 2] : buildSpot;
        const nudged3 = camera3 ? nudgeToward(camera3, toward) : null;
        const markNudge3 = walkerOut.length;
        if (nudged3) await showcase({ cam: `${nudged3.join(",")},${yaw},${pitch}` });
        await sleep(2500);
        const seen3 = seenSince(markNudge3, respawnEntity);
        manifest.editor = { buildSpot, held: held3, camera: camera3, nudged: nudged3, seen: seen3, route: route3 };
        const shutOk = !!(opened2 && opened2.build_editor === true && shut2 && shut2.build_editor === false);
        manifest.steps_ok.editor = { ok: shutOk, detail: shutOk ? "opened and shut the build editor at the far place" : "the build editor did not open and shut at the far place" };
        step("editor", shutOk, `${manifest.steps_ok.editor.detail}; its camera at ${camera3 ? fmt(camera3) : "(none)"}; ${seen3.length} relayed move(s) seen after the nudge`);
      } else {
        manifest.steps_ok.editor = { ok: false, detail: "the build editor never opened and shut at the door" };
      }

      // ── THE NEXT BOOT (increment 2, the remembered plot). The game steps out
      // (the relay takes its figure out at once), quits, and boots again against
      // the same relay, coming in the same way as before. It remembered its plot
      // on this server at the welcome, so its world load builds the home on that
      // plot before it joins, and the welcome only confirms it (a Stay). In the
      // walker-first order the game holds p2, which is not the default plot, so a
      // game that forgot builds on p1 and fails here.
      // Every correction the game took this boot (increment 4): only the jump's may be among them.
      const pBefore = await probe();
      manifest.corrections_first_boot = pBefore && pBefore.moves ? Number(pBefore.moves.count) : null;
      await showcase({ solo: "1" });
      await until((p) => p.game_joined === false, 20000);
      killGame();
      for (const t0 = Date.now(); Date.now() - t0 < 15000 && MG.listInstances().some((p) => p.pid === gamePid); ) await sleep(500);
      await sleep(1500);
      earlierPanics += panicCount();
      earlierBuiltin = GL.builtinDataLines(fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8") : "");
      try {
        fs.copyFileSync(LOG, path.join(out, "run-first.log"));
        fs.truncateSync(LOG, 0);
      } catch {}
      const again = { kind: manifest.entry.kind };
      const pr2 = await bootAndEnter(again, "reboot_");
      const joined2 = !!(pr2 && pr2.ok && pr2.game_joined && pr2.copresence_active && pr2.welcomed !== false);
      await sleep(2000);
      const pb = await probe();
      const heldPlot = manifest.game_plot;
      manifest.reboot = {
        entry: again,
        joined: joined2,
        heldPlot,
        // The relay hands out the ship's home plots in order, so the first is the one a newcomer's
        // game builds on (the ship's default plot).
        defaultPlot: firstHomePlot(manifest.plots),
        bootPlot: pb ? pb.boot_plot : null,
        lastWelcome: pb ? pb.last_welcome : null,
        camera: pb && pb.camera_end ? pb.camera_end.pos : null,
        plot: Array.isArray(manifest.plots) ? manifest.plots.find((p) => p.id === heldPlot) || null : null,
      };
      manifest.corrections_second_boot = pb && pb.moves ? Number(pb.moves.count) : null;
      manifest.steps_ok.reboot = { ok: joined2, detail: joined2 ? "the game booted again and joined" : "the second boot never joined" };
      step("reboot", joined2, `the second boot built the home on ${manifest.reboot.bootPlot} (it held ${heldPlot}); its welcome did "${manifest.reboot.lastWelcome}"; its camera at ${manifest.reboot.camera ? fmt(manifest.reboot.camera) : "(none)"}`);
    }
  } catch (e) {
    manifest.steps.push({ id: "abort", ok: false, detail: String(e.message || e) });
    log(`ABORT ${e.message || e}`);
  }
  // An abort mid-capture: the builds go back now, not when the last order ends (BUG-161).
  letGo();
  clearTimeout(watchdog);
  manifest.panics = earlierPanics + panicCount();
  // BUILT-IN DATA (BUG-133): both boots' game.logs and the relay's log, each line where a
  // loader served the exe's own copy of a data file instead of the tree's.
  manifest.builtin_data = [
    ...earlierBuiltin,
    ...GL.builtinDataLines(fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8") : ""),
    ...(relay ? GL.builtinDataLines(relay.logText()).map((l) => `relay: ${l}`) : []),
  ];
  fs.writeFileSync(path.join(out, "walker.log"), walkerOut.map((o) => `${o.at_s.toFixed(2)}s [${o.who}] ${o.line}`).join("\n") + "\n");
  // Every correction a walker took (increment 4): an honest walk must never draw one. Found with the
  // walker's own pattern (second-player.js CORRECTED_RE, the review of increment 4, R5).
  manifest.walker_corrections = walkerOut.filter((o) => CORRECTED_RE.test(o.line)).map((o) => `[${o.who}] ${o.line}`);
  // The walkers' keys (each one's first 16 hex digits, from its "connecting ... (key ...)" line), so
  // the corrections the relay's log says it sent can be told apart: the rest are the game's (R7).
  manifest.walker_keys = [...new Set(walkerOut.map((o) => (o.line.match(/\(key ([0-9a-f]{16})\.\.\.\)/) || [])[1]).filter(Boolean))];
  try {
    fs.copyFileSync(LOG, path.join(out, "game.log"));
  } catch {}
  if (relay) {
    try {
      fs.copyFileSync(relay.logPath, path.join(out, "relay.log"));
    } catch {}
  }
  save();
  await stopWalker();
  killAll();
  // The relay helper removes the folder; give the game a moment to be gone
  // before the next run copies the exe over its file.
  await sleep(2000);
  manifest.low_impact = RN.recordFromRig(BOOT_PLAN, RIG);
  for (const l of RN.verdictLines(manifest.low_impact)) log(l);
  return printPlotsVerdict("RESULT: ", manifest, out);
}

async function mainPlots() {
  const cleanups = [];
  process.on("exit", () => {
    for (const k of cleanups) k();
  });
  for (const [sig, code] of [["SIGINT", 130], ["SIGTERM", 143], ["SIGBREAK", 149], ["SIGHUP", 129]]) {
    process.on(sig, () => process.exit(code));
  }
  const results = [];
  for (const order of ORDERS) {
    log(`── --plots, ${order} ──`);
    results.push([order, await runPlotsOnce(order, stamp, cleanups)]);
  }
  console.log("");
  // Each order's outcome; the run's is the same sum as one order's checks (BUG-161): any FAIL
  // fails it (exit 2), else any CONTAMINATED order leaves it not judged and not passed (exit 3).
  const asChecks = results.map(([order, outcome]) => ({ id: `--plots ${order}`, ok: outcome === "pass", contaminated: outcome === "contaminated" }));
  for (const c of asChecks) console.log(`${checkWord(c)}  ${c.id}`);
  const outcome = outcomeOf(asChecks);
  if (outcome === "contaminated") contaminatedHelp(path.join(RIG, "runs", `${stamp}-plots-${results.find(([, o]) => o === "contaminated")[0]}`));
  process.exit(OUTCOME_EXIT[outcome]);
}

// ── --build: building only on your own plot (ship homes increment 5) ─────────────────────────
//
// docs/design/ship-homes-increment-5-plan.md section 5, step by step; judged by
// scripts/lib/shared-build-judge.js (its header lists every check). One game, one relay, two
// scripted builders, one run.
//
// WHAT THE GAME MUST PROVIDE (increment 5 Wave 2B, src/engine/ipc.rs), all of it read here:
//   showcase verbs  {"stock":"1"}                    the Cheats page's "Stock all
//                                                    materials" (fills the pack)
//                   {"place":"<blueprint>@<x>,<z>,<turns>"}  what E does with that piece in hand
//                                                    aimed at that floor point (ship metres), through
//                                                    the same gate: kept by the server on the
//                                                    player's own plot, refused at the crosshair
//                                                    elsewhere; nothing is left in hand after it
//                   {"take_down":"<piece_id>"}       what F does at that shared piece
//   the probe's     shared_build: { ranks {can_edit_ship, take_down_any} (the last welcome's),
//   done JSON       ship_editing (config::ship_editing_allowed now), pieces [{piece_id, frame,
//                   blueprint_id, pos (ship metres, the bottom centre it is drawn from), rot
//                   [x,y,z,w], scale, mine, built (false while a scaffold), progress}] (every
//                   SharedPiece in the world), save_constructions (the constructions the save
//                   would hold now), pack {item: count} (the player's backpack), pending {builds,
//                   unbuilds, intents}, hint (the placing line under the crosshair, or null),
//                   editor_zone (the id of the zone the build editor edits: "home" when pinned),
//                   frames [{frame, seq}] } and screen_px [w, h]
//   each recorded   shared: the same piece rows plus rect [x0,y0,x1,y1]: the piece's box projected
//   frame           with camera.view_projection_matrix(), in the window's physical pixels (the
//                   space of the screenshot and of the ui `find` verb's pos_px), null when any
//                   corner is behind the camera
// AND THE RELAY (Wave 2A), in its log: "Game: built piece {id} {bp} on {frame}", "Game: build
// refused ({reason}/{why}) on {frame}", "Game: took down piece {id} on {frame}", "Game: take-down
// refused ({reason}/{why})"; and in each welcome, `ranks`.

/** The plain builder: joins first, so it holds the ship's first plot. */
const BUILD_BUILDER = { name: "TestBotBuilder", seed: "verify-copresence-build-builder" };
/** The rank holder: the throwaway relay's admin (ADMIN_KEYS), so the built-in Admin role's
 *  ship-editing rank is its own; joins third. */
const BUILD_SHIPWRIGHT = { name: "TestBotShipwright", seed: "verify-copresence-build-shipwright" };
/** Step 3: what the builder puts up on its own plot, in metres from the plot's corner: a
 *  foundation, and a wall on its west edge (on top of it, 0.2 m up, turned to run along z). */
const BUILD_THEIRS = [
  { blueprint: "wood_foundation", local: [48, 0, 36], turns: 0 },
  { blueprint: "wood_wall", local: [46, 0.2, 36], turns: 1 },
];
/** Step 4: what the game puts up on its own plot (the same spot of its plot). */
const BUILD_OURS = { blueprint: "wood_foundation", local: [48, 0, 36], turns: 0 };
/** Step 5: where each tries to build on the other's plot. */
const BUILD_ACROSS = { blueprint: "wood_foundation", local: [20, 0, 20], turns: 0 };
/** Step 7: the Commons, and where the game and the plain builder try to build in it (east of
 *  the room block, behind the camera at the meeting pose). */
const BUILD_ZONE = "zone:commons";
const BUILD_ZONE_TRY = { blueprint: "wood_foundation", local: [23, 0, 33], turns: 0 };
/** How far in front of the parked camera the rank holder's wall stands, metres (plan: 6 m). */
const BUILD_WALL_AHEAD_M = 6;
/** How long the game records while the builder builds on its plot (two builds, a 5 s and a 4 s
 *  scaffold, with margin), and while the rank holder's wall goes up, seconds of its frame clock. */
const BUILD_THEIRS_RECORD_S = 14;
const BUILD_ZONE_RECORD_S = 12;
/** How long the rig waits for the relay's answer to a builder's request, ms. */
const BUILD_ANSWER_MS = 8000;
/** The relay's log lines about pieces (Wave 2A), any of the four. */
const RELAY_PIECE_RE = /Game: (built piece|build refused|took down piece|take-down refused)/;

/** The game's report of the pieces the server keeps (the probe's `shared_build`), or {} from a
 *  build without it (then every check that reads it fails as not recorded). */
const sharedOf = (p) => (p && p.shared_build && typeof p.shared_build === "object" ? p.shared_build : {});
const piecesOf = (p) => (Array.isArray(sharedOf(p).pieces) ? sharedOf(p).pieces : []);
/** Did the game report its shared pieces at all? A list read from a game that did not is
 *  recorded as null (not recorded, which fails), never as an empty list (which would pass
 *  "nothing drawn" with no evidence: the checks-that-cannot-fail class). */
const reported = (p) => !!(p && p.shared_build && typeof p.shared_build === "object" && Array.isArray(p.shared_build.pieces));
/** One piece row as the manifest keeps it. */
const pieceRecord = (x) => ({ piece_id: Number(x.piece_id), frame: x.frame, blueprint_id: x.blueprint_id, mine: x.mine === true, pos: x.pos, rot: x.rot, built: x.built === true });

/** The evidence of a --build run in its folder (what its manifest names): the recordings, the two
 *  pictures and the relay's log, read for the judge. Missing ones are left out (the judge fails
 *  their checks as not recorded). */
function buildEvidence(m, dir) {
  const recordings = {};
  const pictures = {};
  const wall = (m.zone && m.zone.wall) || {};
  for (const name of [m.theirs && m.theirs.samples, wall.samples].filter(Boolean)) {
    try {
      recordings[name] = JSON.parse(fs.readFileSync(path.join(dir, name), "utf8")).frames || [];
    } catch {}
  }
  for (const name of [wall.before, wall.after].filter(Boolean)) {
    try {
      pictures[name] = png.decode(fs.readFileSync(path.join(dir, name)));
    } catch {}
  }
  let relayLog = null;
  try {
    relayLog = fs.readFileSync(path.join(dir, "relay.log"), "utf8");
  } catch {}
  return { recordings, pictures, relayLog };
}

/** Print a --build run's verdict (the judge over its folder's evidence). Used live and by
 *  --dry-verdict. Returns true when every check passed. */
function printBuildVerdict(prefix, m, dir) {
  const { checks, pass } = judgeSharedBuild(m, buildEvidence(m, dir));
  console.log("");
  console.log("-".repeat(72));
  console.log("--build, building only on your own plot");
  for (const c of checks) console.log(`${c.ok ? "PASS" : "FAIL"}  ${pad(c.id, 33)} ${c.detail}`);
  console.log("-".repeat(72));
  if (m.other_build) console.log(otherBuildNotice(m.other_build));
  if (pass) console.log(`${prefix}PASS  ${checks.length}/${checks.length} shared-build checks passed`);
  else {
    const failed = checks.filter((c) => !c.ok).map((c) => c.id);
    console.log(`${prefix}FAIL  ${checks.length - failed.length}/${checks.length} passed; failed: ${failed.join(", ")}`);
  }
  console.log(`        evidence ${rel(dir)}`);
  console.log("-".repeat(72));
  console.log("");
  return pass;
}

// ── THE WALKER POOL (--build and --household) ────────────────────────────────────────────────────
/**
 * The scripted players of one run, each second-player.js --path still on the run's relay: it stands
 * where the relay puts it and acts on lines written to its input (build, unbuild, befriend,
 * give-permit, stop). Every line any of them prints lands in `walkerOut` with the computer's clock
 * and its name, so a step reads what a walker logged since a mark (an index into it). `serverUrl()`
 * names the run's relay, read as each walker starts (the relay is up first).
 *
 * Lifted out of runBuildOnce (ship homes 5b, 2026-10-12) so --household's Ada is started, asked,
 * waited on and stopped by the same code as --build's builders; the move was proven by re-judging
 * the last green --build run (.probe-rig/copresence/runs/20261006-004750-build) with --dry-verdict,
 * 35/35 before and after. Two things were added on the way: a build or take-down may carry a
 * household permit (the walker's "... permit {json}"), and a line the walker prints in pieces (its
 * permit lines run past 8 KB, and a pipe may hand them over in more than one chunk) is put back
 * together before anyone reads it, where each chunk used to be split into lines on its own.
 */
function makeWalkerPool(serverUrl) {
  const walkerOut = [];
  const builders = [];
  /** The first line builder `b` printed from index `from` matching `re` (and, when given,
   *  `wanted(match)`), waiting up to `ms`: { hit, m }, or null (also once the builder has exited). */
  const waitFor = async (b, re, from, ms, wanted = () => true) => {
    let ended = false;
    b.exit.then(() => (ended = true));
    for (const t0 = Date.now(); Date.now() - t0 < ms; ) {
      for (const o of walkerOut.slice(from)) {
        if (o.who !== b.name) continue;
        const m = o.line.match(re);
        if (m && wanted(m)) return { hit: o, m };
      }
      if (ended) return null;
      await sleep(50);
    }
    return null;
  };
  const linesOf = (b, from) => walkerOut.slice(from).filter((o) => o.who === b.name).map((o) => o.line);
  /** Start a scripted builder as `who` (second-player.js --path still: it stands where the relay
   *  puts it and builds through lines on its input) and wait until it stands in the world: its
   *  entity, its plot, what its welcome says it may do, and its key. */
  const joinBuilder = async (who) => {
    // `who.extra`: options of its own after these (--starts: the start it asks for, its address, and
    // for its walk to the mess hall its route, its door and where it stands).
    const args = [path.join(__dirname, "second-player.js"), "--server", serverUrl(), "--name", who.name, "--seed", who.seed, "--path", "still", "--seconds", "0", ...(Array.isArray(who.extra) ? who.extra : [])];
    const from = walkerOut.length;
    const started = Date.now();
    // Its input is a pipe: the rig's build lines, and "stop" to end it cleanly.
    const child = spawn(process.execPath, args, { cwd: REPO, stdio: ["pipe", "pipe", "pipe"] });
    const b = { ...who, args: args.slice(1), child, from, exit: new Promise((r) => child.on("exit", (code) => r(code))) };
    builders.push(b);
    const push = (line) => walkerOut.push({ at_s: (Date.now() - started) / 1000, epoch: Date.now(), line, who: who.name });
    // Whole lines only: what follows the last line break of a chunk waits for the next chunk (or
    // the stream's end), one buffer per stream.
    const taker = (stream) => {
      let partial = "";
      stream.on("data", (buf) => {
        const parts = (partial + String(buf)).split(/\r?\n/);
        partial = parts.pop();
        for (const line of parts.filter(Boolean)) push(line);
      });
      stream.on("end", () => {
        if (partial) push(partial);
        partial = "";
      });
    };
    taker(child.stdout);
    taker(child.stderr);
    child.stdin.on("error", () => {});
    const inWorld = await waitFor(b, SP.IN_WORLD_RE, from, 40000);
    if (!inWorld) throw new Error(`${who.name} never got into the world: ${linesOf(b, from).join(" | ")}`);
    const plotLine = await waitFor(b, /home_plot (null|missing|\{.*\})/, from, 5000);
    const ranksLine = await waitFor(b, SP.RANKS_RE, from, 5000);
    const keyLine = await waitFor(b, /\(key ([0-9a-f]{16})\.\.\.\)/, from, 1000);
    const hp = plotLine && plotLine.m[1].startsWith("{") ? JSON.parse(plotLine.m[1]) : null;
    let ranks = null;
    try {
      ranks = ranksLine && ranksLine.m[1] !== "missing" ? JSON.parse(ranksLine.m[1]) : null;
    } catch {}
    Object.assign(b, {
      id: Number(inWorld.m[1]),
      start: [Number(inWorld.m[2]), Number(inWorld.m[3]), Number(inWorld.m[4])],
      plot: hp ? hp.id : null,
      ranks,
      key16: keyLine ? keyLine.m[1] : null,
    });
    return b;
  };
  /** A builder's record for the manifest. */
  const builderRecord = (b) => ({ name: b.name, seed: b.seed, args: b.args, id: b.id, start: b.start, plot: b.plot, ranks: b.ranks, key16: b.key16 });
  /** Write `line` on builder `b`'s input and wait up to `ms` for its first line from then matching
   *  `okRe` (and `wanted(match)`), or its "command refused" line: { hit, m, mark } or { error, mark }.
   *  For the commands that are no build request (befriend, give-permit). */
  const tell = async (b, line, okRe, ms = 8000, wanted = () => true) => {
    const mark = walkerOut.length;
    try {
      b.child.stdin.write(`${line}\n`);
    } catch (e) {
      return { error: `could not write to ${b.name}: ${e.message}`, mark };
    }
    for (const t0 = Date.now(); Date.now() - t0 < ms; ) {
      for (const o of walkerOut.slice(mark)) {
        if (o.who !== b.name) continue;
        const m = o.line.match(okRe);
        if (m && wanted(m)) return { hit: o, m, mark };
        if (/command refused: /.test(o.line)) return { error: o.line, mark };
      }
      await sleep(50);
    }
    return { error: `${b.name} never answered "${line.slice(0, 60)}${line.length > 60 ? "..." : ""}" within ${ms / 1000} s`, mark };
  };
  /** Write one command on builder `b`'s input and wait until it says it sent it (with its
   *  req_id), or why it did not. { req, mark } or { error }. */
  const command = async (b, line) => {
    const mark = walkerOut.length;
    try {
      b.child.stdin.write(`${line}\n`);
    } catch (e) {
      return { error: `could not write to ${b.name}: ${e.message}` };
    }
    for (const t0 = Date.now(); Date.now() - t0 < 5000; ) {
      for (const o of walkerOut.slice(mark)) {
        if (o.who !== b.name) continue;
        const s = o.line.match(SP.SENT_RE);
        if (s) return { req: Number(s[2]), mark };
        if (/command refused: /.test(o.line)) return { error: o.line };
      }
      await sleep(50);
    }
    return { error: `${b.name} never said it sent "${line.slice(0, 80)}${line.length > 80 ? "..." : ""}"` };
  };
  /** The relay's answer to builder `b`'s request `req` (its lines from `mark`): kept, taken down or
   *  refused, as the builder logged it. Null after BUILD_ANSWER_MS. */
  const answer = async (b, req, mark) => {
    for (const t0 = Date.now(); Date.now() - t0 < BUILD_ANSWER_MS; ) {
      for (const o of walkerOut.slice(mark)) {
        if (o.who !== b.name) continue;
        let m = o.line.match(SP.BUILT_RE);
        if (m && Number(m[8]) === req) return { kind: "built", m, line: o.line, epoch: o.epoch };
        m = o.line.match(SP.TOOK_DOWN_RE);
        if (m && Number(m[3]) === req) return { kind: "took", m, line: o.line, epoch: o.epoch };
        m = o.line.match(SP.REFUSED_RE);
        if (m && m[4] !== "-" && Number(m[4]) === req) return { kind: "refused", m, line: o.line, epoch: o.epoch };
      }
      await sleep(50);
    }
    return null;
  };
  const refusalOf = (a) => ({ action: a.m[1], reason: a.m[2], why: a.m[3] || null, line: a.line });
  /** The words a household permit adds to a build or take-down line ("... permit {json}"). */
  const withPermit = (permit) => (permit ? ` permit ${JSON.stringify(permit)}` : "");
  /** Builder `b` builds `cmd` ({ blueprint, frame, local, turns }, and a household `permit` it
   *  carries, when given); the record the judge reads (the permit by its serial, `permit_serial`). */
  const buildBy = async (b, cmd) => {
    const { permit = null, ...plain } = cmd;
    const ps = permit ? { permit_serial: permit.serial } : {};
    const sent = await command(b, `build ${plain.blueprint}@${plain.frame}:${plain.local.join(",")},${plain.turns}${withPermit(permit)}`);
    if (sent.error) return { cmd: plain, ...ps, req: null, piece_id: null, refusal: null, error: sent.error };
    const a = await answer(b, sent.req, sent.mark);
    if (!a) return { cmd: plain, ...ps, req: sent.req, piece_id: null, refusal: null, error: `no answer from the relay in ${BUILD_ANSWER_MS / 1000} s` };
    if (a.kind === "built") {
      return {
        cmd: plain,
        ...ps,
        req: sent.req,
        piece_id: Number(a.m[1]),
        line_epoch_ms: a.epoch,
        placed_at: Number(a.m[10]),
        logged: { frame: a.m[3], local: [Number(a.m[4]), Number(a.m[5]), Number(a.m[6])], turn: Number(a.m[7]) },
        refusal: null,
        line: a.line,
      };
    }
    return { cmd: plain, ...ps, req: sent.req, piece_id: null, refusal: refusalOf(a), line_epoch_ms: a.epoch };
  };
  /** Builder `b` takes piece `pieceId` down (carrying `permit` when given); the record the judge
   *  reads. */
  const unbuildBy = async (b, pieceId, permit = null) => {
    const sent = await command(b, `unbuild ${pieceId}${withPermit(permit)}`);
    if (sent.error) return { req: null, took: false, refusal: null, error: sent.error };
    const a = await answer(b, sent.req, sent.mark);
    if (!a) return { req: sent.req, took: false, refusal: null, error: `no answer from the relay in ${BUILD_ANSWER_MS / 1000} s` };
    if (a.kind === "took") return { req: sent.req, took: true, refusal: null, line: a.line, epoch: a.epoch };
    return { req: sent.req, took: false, refusal: refusalOf(a), epoch: a.epoch };
  };
  /** Stop every builder the way Ctrl+C does (game_leave, then close). */
  const stopBuilders = async () => {
    for (const b of builders) {
      if (b.child.exitCode !== null) continue;
      try {
        b.child.stdin.write("stop\n");
      } catch {}
      const code = await Promise.race([b.exit, sleep(10000).then(() => "still running")]);
      if (code === "still running") {
        try {
          PLAT.killTree(b.child.pid, { force: true });
        } catch {}
      }
    }
  };
  /** Kill every builder still running at once (a run's cleanup, the watchdog, Ctrl+C). */
  const killBuilders = () => {
    for (const b of builders) {
      if (b.child.exitCode !== null) continue;
      try {
        PLAT.killTree(b.child.pid, { force: true });
      } catch {}
    }
  };
  /** Every line a builder printed since index `mark`, tagged with its name. */
  const walkerLinesSince = (mark) => walkerOut.slice(mark).map((o) => `[${o.who}] ${o.line}`);
  return { walkerOut, builders, waitFor, linesOf, joinBuilder, builderRecord, tell, command, answer, buildBy, unbuildBy, stopBuilders, killBuilders, walkerLinesSince };
}

/** The one --build run. Returns true when every check passed. */
async function runBuildOnce(runStamp, cleanups) {
  setupRig();
  forgetSandboxPlots();
  const out = path.join(RIG, "runs", `${runStamp}-build`);
  fs.mkdirSync(out, { recursive: true });
  const manifest = {
    kind: "verify-copresence-build",
    stamp: runStamp,
    exe: EXE,
    binary: bootRecord(fresh, RIG_EXE),
    ...(OTHER_BUILD ? { other_build: OTHER_BUILD } : {}),
    rig: RIG,
    relay: null,
    frames: null,
    blueprints: null,
    walkers: {},
    game: {},
    theirs: null,
    ours: null,
    named: {},
    take_down: {},
    zone: {},
    dev: {},
    // Every walk of the game and every turn in place (judgeWalks, as --plots).
    walks: [],
    turns: [],
    steps: [],
    steps_ok: {},
    panics: 0,
  };
  const save = () => fs.writeFileSync(path.join(out, "manifest.json"), JSON.stringify(manifest, null, 2));
  const step = (id, ok, detail) => {
    manifest.steps.push({ id, ok, detail });
    save();
    log(`${ok ? "ok  " : "FAIL"} ${pad(id, 12)} ${detail}`);
    return ok;
  };
  let relay = null;
  let gamePid = null;
  let game = null;
  // The builders, and every line they print (the walker pool, makeWalkerPool): the relay is up
  // before the first one starts.
  const pool = makeWalkerPool(() => relay.url);
  const builders = pool.builders;
  let killed = false;
  const killGame = () => {
    if (gamePid) {
      if (game) game.expectExit(); // our own stop: not a hand-off to look for
      try {
        PLAT.killTree(gamePid, { force: true });
      } catch {}
    }
    killRigProcesses();
  };
  const killAll = () => {
    if (killed) return;
    killed = true;
    for (const b of builders) {
      if (b.child.exitCode !== null) continue;
      try {
        PLAT.killTree(b.child.pid, { force: true });
      } catch {}
    }
    killGame();
    if (relay) {
      relay.kill();
      relay.removeDir();
    }
  };
  cleanups.push(killAll);
  const watchdog = setTimeout(() => {
    log(`TIMEOUT after ${TIMEOUT_MS / 60000} min; killing everything`);
    manifest.steps.push({ id: "timeout", ok: false, detail: `run exceeded ${TIMEOUT_MS / 60000} min` });
    manifest.panics = panicCount();

    manifest.low_impact = RN.recordFromRig(BOOT_PLAN, RIG);

    for (const l of RN.verdictLines(manifest.low_impact)) log(l);
    save();
    killAll();
    printBuildVerdict("RESULT: ", manifest, out);
    process.exit(2);
  }, TIMEOUT_MS);

  // Starting, asking, waiting on and stopping the builders, and every line they print: the walker
  // pool both --build and --household use (makeWalkerPool, lifted out of here on 2026-10-12).
  const { walkerOut, waitFor, linesOf, joinBuilder, builderRecord, command, answer, buildBy, unbuildBy, stopBuilders } = pool;
  /** The relay's log so far, as a mark, and its piece lines since a mark (a window). */
  const relayMark = () => (relay ? relay.logText().length : 0);
  const relayLinesSince = (mark) => (relay ? relay.logText().slice(mark).split(/\r?\n/).filter((l) => RELAY_PIECE_RE.test(l)) : null);
  /** Every line either builder printed since index `mark`. */
  const walkerLinesSince = (mark) => walkerOut.slice(mark).map((o) => `[${o.who}] ${o.line}`);
  const showcase = async (body) => {
    req("showcase_request.json", body);
    // The game deletes the request when it takes it (engine/ipc.rs poll_showcase_request).
    for (const t0 = Date.now(); Date.now() - t0 < 10000 && fs.existsSync(path.join(DEBUG, "showcase_request.json")); ) await sleep(100);
  };
  const until = async (ok, ms) => {
    let p = null;
    for (const t0 = Date.now(); Date.now() - t0 < ms; ) {
      p = await probe();
      if (p && ok(p)) return p;
      await sleep(500);
    }
    return p;
  };
  const camOf = (p) => (p && p.camera_end ? p.camera_end.pos : null);
  /** Walk the game to `p` (the showcase `walk_to` verb at WALK_MPS), ending facing yaw and pitch,
   *  and wait until it arrives; a `yaw` of null ends facing the way this walk went (`walkYaw` from
   *  where the camera stands), for the doors on a route (`walkRoute`, BUG-165). Every walk recorded
   *  for judgeWalks (as --plots' walkGame). Returns whether it arrived. */
  const walkGame = async (p, yaw, pitch, label) => {
    const from = await probe();
    const here = camOf(from) || p;
    const far = Math.hypot(...[0, 1, 2].map((k) => p[k] - here[k]));
    const endYaw = yaw === null ? walkYaw(here, p, from && from.camera_end ? from.camera_end.yaw : 0) : yaw;
    await showcase({ walk_to: `${p.join(",")},${endYaw},${pitch},${WALK_MPS}` });
    const at = (pr) => pr && pr.moves && pr.moves.walking === false && pr.camera_end && Math.hypot(...[0, 1, 2].map((k) => pr.camera_end.pos[k] - p[k])) < 0.05;
    const pr = await until(at, Math.ceil((far / WALK_MPS) * 1000) + 15000);
    const ok = !!at(pr);
    const stopped = camOf(pr);
    manifest.walks.push({ label, to: p, at: stopped, ok });
    if (!ok) step(`${label}_walk`, false, `the walk to ${fmt(p)} never arrived: the camera stopped at ${stopped ? fmt(stopped) : "(unknown)"}`);
    return ok;
  };
  /** Walk the game through `points` in order (`walkGame`), stopping at the first walk that never
   *  arrives (a failed step: the turn after it would be a teleport). It reaches each door facing
   *  the way it walked there, level, and turns to yaw and pitch only at the last point
   *  (`routeFacings`, BUG-165), as --plots' walkRoute: asking every door for one facing had the
   *  camera turn to it at each door and back again for the next leg. True when every walk arrived. */
  const walkRoute = async (points, yaw, pitch, label) => {
    const facings = routeFacings(points.length, yaw, pitch);
    for (const [i, p] of points.entries()) {
      if (!(await walkGame(p, facings[i].yaw, facings[i].pitch, label))) return false;
    }
    return true;
  };
  /** Turn the game where it stands (the `cam` verb), only when it already stands there (R4). */
  const turnTo = async (pose) => {
    const pr = await probe();
    const at = camOf(pr);
    const t = turnInPlace(at, pose);
    manifest.turns.push({ pose, at, off: Number.isFinite(t.off) ? Number(t.off.toFixed(3)) : null, ok: t.ok });
    if (!t.ok) {
      step("turn", false, `refused to turn to ${pose}: the camera stands ${Number.isFinite(t.off) ? t.off.toFixed(2) : "?"} m from it`);
      return false;
    }
    await showcase({ cam: pose });
    return true;
  };
  /** The counts in the game's pack of `blueprint`'s materials ({ item: count }), or null when the
   *  probe reports no pack. */
  const packOf = (p, blueprint) => {
    const pack = sharedOf(p).pack;
    const bp = manifest.blueprints && manifest.blueprints[blueprint];
    if (!pack || typeof pack !== "object" || !bp) return null;
    const o = {};
    for (const [item] of bp.materials) o[item] = Number.isFinite(Number(pack[item])) ? Number(pack[item]) : 0;
    return o;
  };
  /** The same counts in home storage (the probe's `storage`), or null when the probe reports none:
   *  what a take-down gives back lands there when the backpack has no room, and the stocked
   *  backpack has none (src/engine/shared_build.rs `storage_counts`). */
  const storeOf = (p, blueprint) => {
    const store = sharedOf(p).storage;
    const bp = manifest.blueprints && manifest.blueprints[blueprint];
    if (!store || typeof store !== "object" || !bp) return null;
    const o = {};
    for (const [item] of bp.materials) o[item] = Number.isFinite(Number(store[item])) ? Number(store[item]) : 0;
    return o;
  };
  /** The frame `id`'s box from the game's door points, and a point `local` metres from its corner
   *  in ship metres. */
  const boxOf = (id) => (manifest.frames || []).find((f) => f.id === id) || null;
  const shipAt = (id, local) => {
    const f = boxOf(id);
    return f ? [0, 1, 2].map((k) => f.min[k] + local[k]) : null;
  };
  /** The showcase `place` verb's body for a piece at `local` metres from frame `id`'s corner. */
  const placeBody = (id, piece) => {
    const at = shipAt(id, piece.local);
    return at ? { place: `${piece.blueprint}@${at[0]},${at[2]},${piece.turns}` } : null;
  };
  /** The game tries to build `piece` in frame `id` where its own gate refuses it (step 5, step 7):
   *  what is on its screen after, what it spent, what the relay and the builders heard. */
  const placeRefusedHere = async (id, piece) => {
    const place = { blueprint: piece.blueprint, frame: id, local: piece.local, turns: piece.turns, at: shipAt(id, piece.local), epoch_ms: null };
    const body = placeBody(id, piece);
    if (!body) return { place, error: `no frame ${id} in the game's door points` };
    const before = await probe();
    const rMark = relayMark();
    const wMark = walkerOut.length;
    place.epoch_ms = Date.now();
    await showcase(body);
    await sleep(2000);
    const after = await probe();
    return {
      place,
      notices: after && Array.isArray(after.notices) ? after.notices : null,
      hint: typeof sharedOf(after).hint === "string" ? sharedOf(after).hint : null,
      pack_before: packOf(before, piece.blueprint),
      pack_after: packOf(after, piece.blueprint),
      relay_lines: relayLinesSince(rMark),
      walker_lines: walkerLinesSince(wMark),
      pending: sharedOf(after).pending && typeof sharedOf(after).pending === "object" ? sharedOf(after).pending : null,
    };
  };

  try {
    // ── 1. The relay, its admin the rank holder: R's key derived exactly as R will sign in
    // (second-player.js's own masterSeedFrom and deriveIdentity), named in ADMIN_KEYS, which the
    // relay reads at startup (src/relay/mod.rs) and which startRelay never takes from the shell.
    const noble = await SP.loadNoble();
    const rankKey = SP.deriveIdentity(noble, SP.masterSeedFrom(noble, BUILD_SHIPWRIGHT.seed, BUILD_SHIPWRIGHT.name)).publicKeyHex;
    relay = await TR.startRelay({
      sourceExe: EXE,
      // Its copy must be the bytes the gate judged, like the rig's (BUG-133).
      expectSha256: fresh.result && fresh.result.exe_sha256,
      prefix: "verify-copresence-relay-",
      config: { server_name: "verify-copresence build relay" },
      env: { ADMIN_KEYS: rankKey },
    });
    manifest.relay = { url: relay.httpUrl, pid: relay.pid, dir: relay.dir, health: relay.health, listening: relay.listening.map((x) => x.line), admin: `${rankKey.slice(0, 16)}... (${BUILD_SHIPWRIGHT.name})` };
    manifest.steps_ok.relay = relay.health
      ? { ok: true, detail: `${relay.httpUrl} answered /health (pid ${relay.pid}), its admin ${BUILD_SHIPWRIGHT.name}; ${loopbackNote(relay)}` }
      : { ok: false, detail: `${relay.httpUrl} never answered /health: ${relay.logText().slice(-400)}` };
    step("relay", manifest.steps_ok.relay.ok, manifest.steps_ok.relay.detail);
    if (!relay.health) throw new Error("the throwaway relay did not come up");
    // The relay's own did:hum (/api/server-info), which any household permit given on it names
    // (Wave 0's 6e0174cd7). This run mints none (the plan's section 5 has no permit leg); a builder
    // that is told to mint one fetches it the same way first (second-player.js fetchServerDid).
    try {
      manifest.relay.server_did = await SP.fetchServerDid(relay.url);
    } catch (e) {
      manifest.relay.server_did = null;
      log(`     could not ask the relay for its did:hum: ${e.message}`);
    }
    // The blueprints the builds use, from the file the relay and the builders read.
    const bps = SP.readBlueprints(fs.readFileSync(SP.BLUEPRINTS_RON, "utf8"));
    manifest.blueprints = {};
    for (const id of new Set([...BUILD_THEIRS, BUILD_OURS, BUILD_ACROSS, BUILD_ZONE_TRY, { blueprint: "wood_wall" }].map((x) => x.blueprint))) {
      const bp = bps.get(id);
      if (!bp) throw new Error(`data/blueprints/basic.ron has no ${id}`);
      manifest.blueprints[id] = { name: bp.name, size: bp.size, build_time: bp.build_time, materials: bp.materials, shared: bp.shared };
    }

    // ── 2. The plain builder first (the ship's first plot), the game second, the rank holder third.
    const A = await joinBuilder(BUILD_BUILDER);
    manifest.walkers.builder = builderRecord(A);
    step("builder", !!A.plot, `${A.name} in the world as entity ${A.id} at ${fmt(A.start)}, holding ${A.plot || "no plot"}; its welcome's ranks ${JSON.stringify(A.ranks)}`);
    save();
    game = GL.spawnGame(RIG_EXE, [], { fresh, rigName: "verify-copresence", lowImpact: BOOT_PLAN.lowImpact, log, cwd: RIG, detached: true, stdio: "ignore", env: gameEnv(), gameplay: { server_url: relay.httpUrl } });
    gamePid = game.child.pid;
    fs.writeFileSync(path.join(RIG, "probe_pid.txt"), String(gamePid));
    game.child.unref();
    step("launch", true, `game pid ${gamePid} from ${rel(RIG_EXE)} (background, no focus)`);
    await waitBoot(180000, game);
    step("boot", true, "booted (game.log: cloud noise volumes generated, no PANIC)");
    clearDone("autopilot_done.json");
    req("autopilot_request.json", { server_url: relay.httpUrl, user_name: "CopresenceBuild", character_name: "CopresenceBuild" });
    const ap = await waitFile("autopilot_done.json", 300000);
    if (!ap || ap.ok !== true) throw new Error(`the autopilot did not run: ${ap ? ap.error || JSON.stringify(ap) : "no answer in 300 s"}`);
    step("autopilot", true, `entering the world on ${ap.server_url}`);
    let pj = null;
    for (const t0 = Date.now(); Date.now() - t0 < 120000; ) {
      pj = await probe();
      if (pj && pj.ok && pj.world_loaded && pj.game_joined && pj.copresence_active && pj.welcomed !== false) break;
      if (pj && pj.copresence_refused) break;
      await sleep(1000);
    }
    const joined = !!(pj && pj.ok && pj.game_joined && pj.copresence_active && pj.welcomed !== false);
    manifest.steps_ok.joined = {
      ok: joined,
      detail: pj ? `world_loaded=${pj.world_loaded} game_joined=${pj.game_joined} copresence_active=${pj.copresence_active} welcomed=${pj.welcomed} refused=${pj.copresence_refused}` : "the recorder never answered",
    };
    step("join", joined, manifest.steps_ok.joined.detail);
    if (!joined) throw new Error("the game never joined the shared world");
    await sleep(2000);
    const pg = await probe();
    manifest.game = { plot: pg && pg.home_plot ? pg.home_plot.id : null, ranks: sharedOf(pg).ranks || null, last_welcome: pg ? pg.last_welcome : null, camera: camOf(pg) };
    step("game", !!manifest.game.plot, `the game holds ${manifest.game.plot || "no plot"} (the welcome did "${manifest.game.last_welcome}"); its ranks ${JSON.stringify(manifest.game.ranks)}${pg && pg.shared_build ? "" : " (this build reports no shared_build: older than increment 5's Wave 2B?)"}`);
    const R = await joinBuilder(BUILD_SHIPWRIGHT);
    manifest.walkers.rank = builderRecord(R);
    manifest.steps_ok.walkers = {
      ok: !!(A.plot && R.plot),
      detail: `${A.name} (entity ${A.id}) holds ${A.plot || "no plot"}, ${R.name} (entity ${R.id}, the relay's admin) holds ${R.plot || "no plot"}; ranks ${JSON.stringify(A.ranks)} and ${JSON.stringify(R.ranks)}`,
    };
    step("shipwright", manifest.steps_ok.walkers.ok, manifest.steps_ok.walkers.detail);
    // Every frame's box, from the game's own door points (crates/humanity-ship/src/door_points.rs places are named
    // exactly as frames: "plot:p1", "zone:commons").
    const dp = await doorPointsOf();
    if (!dp || dp.ok !== true) throw new Error(`the game reported no door points: ${JSON.stringify(dp)}`);
    manifest.door_points = dp;
    manifest.frames = dp.places.map((p) => ({ id: p.id, kind: p.kind, min: p.min, max: p.max }));
    step("frames", true, `${manifest.frames.length} frames: ${manifest.frames.map((f) => f.id).join(", ")}`);
    const aFrame = `plot:${A.plot}`;
    const gFrame = `plot:${manifest.game.plot}`;
    save();

    // ── 3. THEIRS REACHES US: the builder's foundation and wall on its own plot, recorded in the
    // game as they arrive and grow (no picture: a neighbour's plot is behind its shell from
    // everywhere a player can stand).
    const p3 = await probe();
    manifest.theirs = { samples: null, save_before: Number.isFinite(Number(sharedOf(p3).save_constructions)) ? Number(sharedOf(p3).save_constructions) : null, save_after: null, builds: [] };
    clearDone("remote_players_done.json");
    req("remote_players_request.json", { seconds: BUILD_THEIRS_RECORD_S });
    step("record", true, `recording ${BUILD_THEIRS_RECORD_S} s while ${A.name} builds on ${aFrame}`);
    await sleep(1000);
    for (const t of BUILD_THEIRS) {
      const b = await buildBy(A, { blueprint: t.blueprint, frame: aFrame, local: t.local, turns: t.turns });
      manifest.theirs.builds.push(b);
      step("theirs", Number.isInteger(b.piece_id), Number.isInteger(b.piece_id) ? `${A.name}: ${b.line}` : `${A.name}'s ${t.blueprint} on ${aFrame} was not kept: ${b.refusal ? b.refusal.line : b.error}`);
    }
    const rec3 = await waitFile("remote_players_done.json", (BUILD_THEIRS_RECORD_S + 60) * 1000);
    if (rec3 && rec3.ok === true) {
      fs.copyFileSync(path.join(DEBUG, "remote_players_done.json"), path.join(out, "theirs_samples.json"));
      manifest.theirs.samples = "theirs_samples.json";
      const n = Number(sharedOf(rec3).save_constructions);
      manifest.theirs.save_after = Number.isFinite(n) ? n : null;
      step("theirs_rec", true, `${rec3.frame_count} frames over ${rec3.recorded_s.toFixed(2)} s -> theirs_samples.json`);
    } else {
      step("theirs_rec", false, `no recording came back: ${JSON.stringify(rec3 && rec3.error)}`);
    }
    save();

    // ── 4. OURS REACHES THEM: the game's own foundation on its own plot, from a stocked pack.
    {
      const place = { blueprint: BUILD_OURS.blueprint, frame: gFrame, local: BUILD_OURS.local, turns: BUILD_OURS.turns, at: shipAt(gFrame, BUILD_OURS.local), epoch_ms: null };
      manifest.ours = { place, pack_before: null, pack_after: null, pack_later: null, piece: null, seen_by_walker: null, save: null };
      await showcase({ stock: "1" });
      await sleep(1500);
      const before = await probe();
      manifest.ours.pack_before = packOf(before, place.blueprint);
      const mark = walkerOut.length;
      place.epoch_ms = Date.now();
      const body = placeBody(gFrame, BUILD_OURS);
      if (body) await showcase(body);
      else step("ours", false, `no frame ${gFrame} in the game's door points: nothing to place on`);
      const mine = (p) => piecesOf(p).find((x) => x.mine === true && x.frame === gFrame) || null;
      const pr = await until((p) => !!mine(p), 8000);
      const piece = mine(pr);
      manifest.ours.piece = piece ? pieceRecord(piece) : null;
      manifest.ours.pack_after = packOf(pr, place.blueprint);
      // The builder's word that the relay passed the game's piece on to it (on the game's plot).
      const saw = await waitFor(A, SP.SAW_BUILT_RE, mark, 5000, (m) => m[3] === gFrame);
      manifest.ours.seen_by_walker = saw ? { epoch_ms: saw.hit.epoch, piece_id: Number(saw.m[1]), frame: saw.m[3], local: [Number(saw.m[4]), Number(saw.m[5]), Number(saw.m[6])], turn: Number(saw.m[7]) } : null;
      await sleep(3000);
      const later = await probe();
      manifest.ours.pack_later = packOf(later, place.blueprint);
      const n = Number(sharedOf(later).save_constructions);
      manifest.ours.save = Number.isFinite(n) ? n : null;
      step("ours", !!piece, piece ? `the game's piece ${piece.piece_id} stands on ${gFrame}, mine ${piece.mine}; ${A.name} ${saw ? `saw it: ${saw.hit.line}` : "never saw it"}` : `the game's ${place.blueprint} on ${gFrame} never stood in its world`);
      save();
    }
    const ourId = manifest.ours.piece ? manifest.ours.piece.piece_id : null;

    // ── 5. THE NAMED CASE, both ways. The builder's build inside the game's plot, refused by the
    // relay and never drawn; the game's inside the builder's plot, refused at the game's own
    // crosshair before anything is spent or sent.
    {
      const cmd = { blueprint: BUILD_ACROSS.blueprint, frame: gFrame, local: BUILD_ACROSS.local, turns: BUILD_ACROSS.turns };
      const rMark = relayMark();
      const b = await buildBy(A, cmd);
      await sleep(1000);
      const pr = await probe();
      manifest.named.theirs_in_ours = {
        cmd,
        refusal: b.refusal,
        piece_id: b.piece_id,
        error: b.error || null,
        relay_lines: relayLinesSince(rMark),
        drawn_others: reported(pr) ? piecesOf(pr).filter((x) => x.frame === gFrame && Number(x.piece_id) !== ourId).map((x) => Number(x.piece_id)) : null,
      };
      step("named_a", !!b.refusal, `${A.name}'s build in ${gFrame}: ${b.refusal ? b.refusal.line : b.piece_id ? `KEPT as piece ${b.piece_id}` : b.error}`);
      manifest.named.ours_in_theirs = await placeRefusedHere(aFrame, BUILD_ACROSS);
      const o = manifest.named.ours_in_theirs;
      step("named_game", true, `the game's place in ${aFrame}: notices ${JSON.stringify(o.notices)}, hint ${JSON.stringify(o.hint)}; ${o.relay_lines ? o.relay_lines.length : "?"} relay piece line(s) in that window`);
      save();
    }

    // ── 6. WHO TAKES DOWN: the builder may not take the game's piece down; the game may.
    if (ourId === null) {
      step("take_down", false, "the game's own piece never stood, so nothing could be taken down");
    } else {
      const rMark = relayMark();
      const u = await unbuildBy(A, ourId);
      await sleep(1000);
      const pr = await probe();
      manifest.take_down.theirs = { piece_id: ourId, refusal: u.refusal, took: u.took, error: u.error || null, relay_lines: relayLinesSince(rMark), still_drawn: reported(pr) ? piecesOf(pr).some((x) => Number(x.piece_id) === ourId) : null };
      step("their_take", !!u.refusal, `${A.name} took down piece ${ourId}: ${u.refusal ? u.refusal.line : u.took ? "TAKEN DOWN" : u.error}`);
      const before = await probe();
      const rMark2 = relayMark();
      const mark = walkerOut.length;
      const epoch = Date.now();
      await showcase({ take_down: String(ourId) });
      const saw = await waitFor(A, SP.SAW_UNBUILT_RE, mark, 5000, (m) => Number(m[1]) === ourId);
      const gonePr = await until((p) => reported(p) && !piecesOf(p).some((x) => Number(x.piece_id) === ourId), 6000);
      await sleep(500);
      const after = await probe();
      await sleep(3000);
      const later = await probe();
      manifest.take_down.ours = {
        piece_id: ourId,
        blueprint: BUILD_OURS.blueprint,
        epoch_ms: epoch,
        seen_by_walker: saw ? { epoch_ms: saw.hit.epoch, piece_id: ourId, line: saw.hit.line } : null,
        gone: reported(gonePr) ? !piecesOf(gonePr).some((x) => Number(x.piece_id) === ourId) : null,
        pack_before: packOf(before, BUILD_OURS.blueprint),
        pack_after: packOf(after, BUILD_OURS.blueprint),
        pack_later: packOf(later, BUILD_OURS.blueprint),
        store_before: storeOf(before, BUILD_OURS.blueprint),
        store_after: storeOf(after, BUILD_OURS.blueprint),
        store_later: storeOf(later, BUILD_OURS.blueprint),
        relay_lines: relayLinesSince(rMark2),
      };
      step("our_take", !!saw, `the game took down piece ${ourId}: ${saw ? `${A.name} saw it: ${saw.hit.line}` : `${A.name} never saw it come down`}`);
      save();
    }

    // ── 7. THE SHIP'S SHARED SPACES: the game walks from its door into the Commons (the door
    // route, `walk_to`) and stands at the meeting pose; its place and the builder's build there are
    // refused for the rank; the rank holder's wall goes up in front of the camera.
    {
      const ownPlot = dp.places.find((p) => p.kind === "plot" && p.own);
      const door = ownPlot && ownPlot.door ? ownPlot.door : manifest.game.camera;
      const [mx, my, mz, myaw, mpitch] = BUILD_POSE.split(",").map(Number);
      const meetCam = [mx, my, mz];
      const zoneBox = boxOf(BUILD_ZONE);
      const route = door ? doorRoute(dp, door, meetCam, MEET_STEP_M) : { error: "the game's door is unknown" };
      let walked = false;
      if (!zoneBox || !placeAt({ places: [zoneBox] }, meetCam)) {
        manifest.zone.parked = { ok: false, detail: `the meeting pose ${BUILD_POSE} is not inside ${BUILD_ZONE} as the game reports it` };
      } else if (route.error) {
        manifest.zone.parked = { ok: false, detail: `no route from the game's door to the Commons: ${route.error}` };
      } else {
        // From its door, the walk a person takes out of their home: facing each leg as it goes, and
        // turning to the meeting pose's facing only at its end (BUG-165), as --plots' meeting walks.
        walked = await walkRoute([door, ...route.points], myaw, mpitch, "zone");
      }
      if (walked) {
        await sleep(1500);
        // At the meeting pose already, facing the way it asks: this only stands it exactly there
        // (no move; refused if the walk stopped short).
        await turnTo(BUILD_POSE);
        await sleep(2500);
        const c1 = await probe();
        await sleep(1000);
        const c2 = await probe();
        const a = c1 && c1.camera_end;
        const b = c2 && c2.camera_end;
        const drift = a && b ? Math.hypot(...b.pos.map((v, i) => v - a.pos[i])) : Infinity;
        const turn = a && b ? Math.abs(b.yaw - a.yaw) : Infinity;
        const off = b ? Math.hypot(...b.pos.map((v, i) => v - meetCam[i])) : Infinity;
        const stillIn = !!(c2 && c2.game_joined && c2.copresence_active);
        const ok = drift < 0.01 && turn < 0.001 && stillIn && off < 0.5;
        manifest.zone.camera = b ? { pos: b.pos, yaw: b.yaw, pitch: b.pitch } : null;
        manifest.zone.parked = {
          ok,
          detail: b
            ? `walked from its door ${fmt(door)} through ${route.doors.join(", ")} to ${fmt(b.pos)} yaw ${b.yaw.toFixed(3)} (asked ${BUILD_POSE}, ${off.toFixed(3)} m off); ${drift < 0.01 && turn < 0.001 ? "holding still" : `NOT holding still (${drift.toFixed(3)} m, ${turn.toFixed(4)} rad)`}; ${stillIn ? "still in the shared world" : "NOT in the shared world any more"}`
            : "the game never reported its camera",
        };
      } else if (!manifest.zone.parked) {
        manifest.zone.parked = { ok: false, detail: "a walk into the Commons never arrived (see the walks)" };
      }
      step("zone_cam", manifest.zone.parked.ok, manifest.zone.parked.detail);
      // A clear view for the pictures (the first-run privacy window, as the meeting clears it).
      manifest.zone.view = await clearFirstRunWindows();
      step("zone_view", manifest.zone.view.ok, manifest.zone.view.detail);
      // The game may not build here.
      manifest.zone.game_place = await placeRefusedHere(BUILD_ZONE, BUILD_ZONE_TRY);
      step("zone_game", true, `the game's place in ${BUILD_ZONE}: notices ${JSON.stringify(manifest.zone.game_place.notices)}, hint ${JSON.stringify(manifest.zone.game_place.hint)}`);
      // Nor may the plain builder.
      {
        const cmd = { blueprint: BUILD_ZONE_TRY.blueprint, frame: BUILD_ZONE, local: BUILD_ZONE_TRY.local, turns: BUILD_ZONE_TRY.turns };
        const rMark = relayMark();
        const b = await buildBy(A, cmd);
        await sleep(800);
        manifest.zone.walker_refused = { cmd, refusal: b.refusal, piece_id: b.piece_id, error: b.error || null, relay_lines: relayLinesSince(rMark) };
        step("zone_a", !!b.refusal, `${A.name}'s build in ${BUILD_ZONE}: ${b.refusal ? b.refusal.line : b.piece_id ? `KEPT as piece ${b.piece_id}` : b.error}`);
      }
      // The rank holder's wall, BUILD_WALL_AHEAD_M in front of the camera, across the view.
      const cam = manifest.zone.camera ? manifest.zone.camera.pos : meetCam;
      const yaw = manifest.zone.camera ? manifest.zone.camera.yaw : myaw;
      const fwd = [Math.sin(yaw), 0, -Math.cos(yaw)];
      const wallShip = [Math.round(cam[0] + fwd[0] * BUILD_WALL_AHEAD_M), zoneBox ? zoneBox.min[1] : 0, Math.round(cam[2] + fwd[2] * BUILD_WALL_AHEAD_M)];
      const cmd = {
        blueprint: "wood_wall",
        frame: BUILD_ZONE,
        local: zoneBox ? [0, 1, 2].map((k) => wallShip[k] - zoneBox.min[k]) : [11, 0, 50],
        turns: Math.abs(fwd[0]) > Math.abs(fwd[2]) ? 1 : 0,
      };
      const shotBefore = await screenshot("zone_before");
      if (shotBefore.ok) fs.copyFileSync(shotBefore.src, path.join(out, "zone_before.png"));
      clearDone("remote_players_done.json");
      req("remote_players_request.json", { seconds: BUILD_ZONE_RECORD_S });
      await sleep(500);
      const w = await buildBy(R, cmd);
      step("zone_wall", Number.isInteger(w.piece_id), Number.isInteger(w.piece_id) ? `${R.name}: ${w.line}` : `${R.name}'s wall in ${BUILD_ZONE} was not kept: ${w.refusal ? w.refusal.line : w.error}`);
      // The picture once the wall has finished on the relay's clock, and a moment more.
      const due = Number.isFinite(w.placed_at) ? w.placed_at * 1000 + manifest.blueprints.wood_wall.build_time * 1000 + 1500 : Date.now() + 1000;
      if (due > Date.now()) await sleep(due - Date.now());
      const shotAfter = await screenshot("zone_after");
      const afterEpoch = Date.now();
      if (shotAfter.ok) fs.copyFileSync(shotAfter.src, path.join(out, "zone_after.png"));
      const recZ = await waitFile("remote_players_done.json", (BUILD_ZONE_RECORD_S + 60) * 1000);
      if (recZ && recZ.ok === true) fs.copyFileSync(path.join(DEBUG, "remote_players_done.json"), path.join(out, "zone_samples.json"));
      manifest.zone.wall = {
        ...w,
        samples: recZ && recZ.ok === true ? "zone_samples.json" : null,
        before: shotBefore.ok ? "zone_before.png" : null,
        after: shotAfter.ok ? "zone_after.png" : null,
        after_epoch_ms: afterEpoch,
        screen_px: recZ && Array.isArray(recZ.screen_px) ? recZ.screen_px : null,
        shot_errors: [shotBefore.ok ? null : shotBefore.error, shotAfter.ok ? null : shotAfter.error].filter(Boolean),
      };
      step("zone_shots", shotBefore.ok && shotAfter.ok && !!(recZ && recZ.ok), `zone_before.png ${shotBefore.ok ? "taken" : `failed: ${shotBefore.error}`}, zone_after.png ${shotAfter.ok ? "taken" : `failed: ${shotAfter.error}`}, ${recZ && recZ.ok ? `${recZ.frame_count} frames -> zone_samples.json` : "no recording"}`);
      save();
    }

    // ── 8. DEV KEEPS EVERYTHING ONLY OFFLINE: no ship editing in the shared world, the build
    // editor pinned to the home; out of it, ship editing and no shared piece; back in, the same
    // pieces by the same ids, finished.
    {
      const pj8 = await probe();
      await showcase({ build_editor: "1" });
      const opened = await until((p) => p.build_editor === true, 10000);
      await sleep(1500);
      const pe = await probe();
      await showcase({ build_editor: "0" });
      await until((p) => p.build_editor === false, 10000);
      manifest.dev.joined = { ship_editing: sharedOf(pj8).ship_editing ?? null, editor_open: !!(opened && opened.build_editor === true), editor_zone: sharedOf(pe).editor_zone ?? null };
      step("dev_joined", manifest.dev.joined.ship_editing === false, `in the shared world: ship editing ${manifest.dev.joined.ship_editing}; the build editor ${manifest.dev.joined.editor_open ? "opened" : "did not open"} on ${JSON.stringify(manifest.dev.joined.editor_zone)}`);
      await sleep(1500);
      // The pieces standing before stepping out: the ones that must come back, by the same ids.
      const pb = await probe();
      manifest.dev.expect_ids = reported(pb) ? piecesOf(pb).map((x) => Number(x.piece_id)) : null;
      const expect = manifest.dev.expect_ids || [];
      await showcase({ solo: "1" });
      await until((p) => p.game_joined === false, 20000);
      await sleep(1500);
      const po = await probe();
      manifest.dev.solo = { joined: po ? po.game_joined : null, ship_editing: sharedOf(po).ship_editing ?? null, pieces: reported(po) ? piecesOf(po).map(pieceRecord) : null };
      step("dev_solo", manifest.dev.solo.joined === false, `out of the shared world: ship editing ${manifest.dev.solo.ship_editing}, ${manifest.dev.solo.pieces ? manifest.dev.solo.pieces.length : "?"} shared piece(s) left`);
      await showcase({ solo: "0" });
      await until((p) => p.game_joined && p.welcomed, 30000);
      // Each frame's list comes right after the welcome (plan section 3.3): until every piece is
      // back, or 10 s.
      const back = await until((p) => reported(p) && expect.every((id) => piecesOf(p).some((x) => Number(x.piece_id) === id)), 10000);
      manifest.dev.back = { joined: back ? back.game_joined === true : null, pieces: reported(back) ? piecesOf(back).map(pieceRecord) : null };
      step("dev_back", manifest.dev.back.joined === true, `back in: pieces ${JSON.stringify(manifest.dev.back.pieces && manifest.dev.back.pieces.map((x) => x.piece_id))} (before stepping out ${JSON.stringify(manifest.dev.expect_ids)})`);
      save();
    }

    // ── 9. Every correction the game took this run (none may be).
    const pEnd = await probe();
    manifest.corrections_game = pEnd && pEnd.moves ? Number(pEnd.moves.count) : null;
  } catch (e) {
    manifest.steps.push({ id: "abort", ok: false, detail: String(e.message || e) });
    log(`ABORT ${e.message || e}`);
  }
  clearTimeout(watchdog);
  manifest.panics = panicCount();

  manifest.low_impact = RN.recordFromRig(BOOT_PLAN, RIG);

  for (const l of RN.verdictLines(manifest.low_impact)) log(l);
  // BUILT-IN DATA (BUG-133), as every rig: the game's game.log and the relay's log.
  manifest.builtin_data = [
    ...GL.builtinDataLines(fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8") : ""),
    ...(relay ? GL.builtinDataLines(relay.logText()).map((l) => `relay: ${l}`) : []),
  ];
  await stopBuilders();
  fs.writeFileSync(path.join(out, "walker.log"), walkerOut.map((o) => `${o.at_s.toFixed(2)}s [${o.who}] ${o.line}`).join("\n") + "\n");
  // Every correction a builder took (none may be: they stand still), by the walker's own pattern.
  manifest.walker_corrections = walkerOut.filter((o) => CORRECTED_RE.test(o.line)).map((o) => `[${o.who}] ${o.line}`);
  // The builders' keys (first 16 hex digits), so the relay's corrections to the game can be told
  // from theirs (judgeHonestMoves, as --plots).
  manifest.walker_keys = [...new Set(walkerOut.map((o) => (o.line.match(/\(key ([0-9a-f]{16})\.\.\.\)/) || [])[1]).filter(Boolean))];
  try {
    fs.copyFileSync(LOG, path.join(out, "game.log"));
  } catch {}
  if (relay) {
    try {
      fs.copyFileSync(relay.logPath, path.join(out, "relay.log"));
    } catch {}
  }
  save();
  killAll();
  await sleep(2000);
  const pass = printBuildVerdict("RESULT: ", manifest, out);
  if (!pass) {
    console.log("What to do:");
    console.log("  1. read the first FAIL line above and the step log above it: each says what it saw");
    console.log(`  2. walker.log holds every line the two builders printed (what the relay told them), relay.log its "Game:" lines`);
    console.log("  3. theirs_samples.json and zone_samples.json hold every frame's shared pieces as the game had them");
    console.log(`  4. re-judge without booting: node scripts/verify-copresence.js --dry-verdict ${rel(path.join(out, "manifest.json"))}`);
    console.log("");
  }
  return pass;
}

async function mainBuild() {
  const cleanups = [];
  process.on("exit", () => {
    for (const k of cleanups) k();
  });
  for (const [sig, code] of [["SIGINT", 130], ["SIGTERM", 143], ["SIGBREAK", 149], ["SIGHUP", 129]]) {
    process.on(sig, () => process.exit(code));
  }
  log("── --build, building only on your own plot ──");
  const ok = await runBuildOnce(stamp, cleanups);
  process.exit(ok ? 0 : 2);
}

// ── HOUSEHOLD PERMITS (--household, `just verify-household`; ship homes increment 5b) ─────────────
//
// docs/design/ship-homes-increment-5b-plan.md section 6, with its section 8 amendments (a permit
// can be taken back, and Block takes it back). ONE game and ONE scripted friend, Ada
// (second-player.js --path still, TestBotAda), on a throwaway relay. Each step's record is what
// scripts/lib/household-judge.js reads; its header says what each check holds, and the probe's
// `household` block is read only through its `readHousehold` (the field names live there, once).
//
//   1-2  the relay; Ada joins first (p1) and builds a wood foundation and a wall on her plot, the
//        "what is really there"; the game boots and joins (p2).
//   3    Ada sends the game a contact request (`befriend` with the probe's `household.me`); the
//        game's notice names it; the showcase `accept_request` verb accepts it; Ada logs the game's
//        pass and follow.
//   4    the game walks to the Commons' side of her corridor and on into it at walking pace: the
//        wall must stop it (no permit yet); then back.
//   5    the Home page (the showcase `page` verb) and its Household card: "30 days", "Walk in
//        and build", "Give a permit", "Give"; Ada logs the permit and her own check of it.
//   6    the game's own foundation on its plot; Ada builds there with the permit (kept, drawn as
//        hers); her take-down of the game's piece with it (refused not_your_piece); the game takes
//        hers down.
//   7    "Renew for 30 days": Ada gets a second permit; the first is taken back (A1).
//   8    Ada gives the game a permit for her plot; the relay checks it (its log, by the rig's clock).
//   9    the game walks through her corridor at walking pace and on to a point inside her home.
//   10   a picture there, facing her wall, with a recording of where the game drew it.
//   11   the game builds a foundation on her plot (the `place` verb); Ada sees it.
//   12   the game's take-down of her wall (refused at its own crosshair), then of its own piece.
//   13   "Take back" and its confirm on the card; Ada's next build on the game's plot with the
//        permit taken back.
//   then Ada takes her wall down, and the same pose is photographed without it: the control that
//   makes step 10's wood her wall and not the room.
//
// THE WALKS AGAINST AND THROUGH HER CORRIDOR GO AT HOUSE_DOOR_MPS, a walking pace. The showcase
// `walk_to` moves the camera itself each frame and the wall collision then pushes it out of a wall
// it stepped into; at the meeting rigs' 6 m/s a frame's stride (0.6 m at the 0.1 s step cap) can
// land past a wall's middle and be pushed out the far side, so a shut corridor could pass for an
// open one. At 1.4 m/s a stride is 0.14 m, under the collision's own 0.15 m substep.
// (scripts/tests/household-judge.test.js holds this.)

/** Ada: the friend, a scripted player. Joins first, so she holds the ship's first plot. */
const HOUSE_ADA = { name: "TestBotAda", seed: "verify-copresence-household-ada" };
/** The game's name on the relay (the autopilot's), how Ada's log names it. */
const HOUSE_GAME_NAME = "CopresenceHouse";
/** Step 2: what Ada builds on her own plot, metres from its corner: a foundation, and a wall on
 *  its south edge facing north, toward where the game stands in step 10. Both in her home's
 *  common room (data/homes/shipped/homestead.ron room-common, x 42..55, z 43..51), in its open
 *  east half, clear of the couch, side table and dining set (data/machines/home.ron). They first
 *  stood in the wet room, behind the hall's wall from the game's spot, and the picture showed
 *  only that wall (verify-household, 2026-10-12: 0% wood where hers was drawn). Whole metres:
 *  the relay refuses a piece off the metre grid (`off_grid`; shared.rs `pose_in_frame`). */
const HOUSE_HER_PIECES = [
  { blueprint: "wood_foundation", local: [49, 0, 48], turns: 0 },
  { blueprint: "wood_wall", local: [49, 0.2, 50], turns: 2 },
];
/** Step 6: the game's own foundation on its plot (what Ada's permit may not take down). */
const HOUSE_OURS = { blueprint: "wood_foundation", local: [48, 0, 36], turns: 0 };
/** Steps 6 and 13: where Ada builds on the game's plot with its permit. */
const HOUSE_HERS_THERE = { blueprint: "wood_foundation", local: [20, 0, 20], turns: 0 };
/** Step 11: where the game builds on her plot with hers. */
const HOUSE_OURS_THERE = { blueprint: "wood_foundation", local: [20, 0, 20], turns: 0 };
/** Step 9: where the game walks to inside her home (metres from her plot's corner, at eye height),
 *  and its facing there: south, across the common room's open floor to her wall 6 m off
 *  (yaw 0 looks along -Z, so pi looks along +Z). Just inside the room from the hall, where the
 *  walk in already ended before (it was (48, 1.7, 44) facing north). */
const HOUSE_INSIDE = { local: [49, 1.7, 44], yaw: Math.PI, pitch: -0.05 };
/** The length the page gives and renews, days (one of data/ship/household.ron's lengths). */
const HOUSE_DAYS = 30;
/** The pace of the walks against and through her corridor, m/s (see above: a walking pace). */
const HOUSE_DOOR_MPS = 1.4;
/** How long the shut walk is given to get through, seconds: her corridor is 10 m and a step a
 *  metre inside each end, 12 m in all, 8.6 s at HOUSE_DOOR_MPS, and a turn first. */
const HOUSE_SHUT_WAIT_S = 14;
/** How long the rig waits for a friend's answer, the game's household to change, a permit to
 *  arrive, ms. */
const HOUSE_WAIT_MS = 15000;
/** THE HOUSEHOLD CARD'S WORDS (lane 2B's page, src/gui/pages/household.rs; plan section 3.9 and
 *  amendment A1), clicked by finding the drawn text (the ui `find` verb, exact match). Written
 *  before 2B merged: if a button reads otherwise, change it here. A confirm whose button wears the
 *  row button's words is clicked by its place beside its Cancel (`clickConfirm`). */
const HOUSE_UI = {
  card: "Household",
  length: `${HOUSE_DAYS} days`,
  may_build: "Walk in and build",
  give: "Give a permit",
  confirm_give: "Give",
  renew: `Renew for ${HOUSE_DAYS} days`,
  take_back: "Take back",
  confirm_take_back: "Take back",
  cancel: "Cancel",
};

/** The evidence of a --household run in its folder (what its manifest names): the recording at the
 *  picture, the two pictures and the relay's log, read for the judge. Missing ones are left out
 *  (the judge fails their checks as not recorded). */
function householdEvidence(m, dir) {
  const recordings = {};
  const pictures = {};
  const pic = m.picture || {};
  if (pic.samples) {
    try {
      recordings[pic.samples] = JSON.parse(fs.readFileSync(path.join(dir, pic.samples), "utf8")).frames || [];
    } catch {}
  }
  for (const name of [pic.with, pic.without].filter(Boolean)) {
    try {
      pictures[name] = png.decode(fs.readFileSync(path.join(dir, name)));
    } catch {}
  }
  let relayLog = null;
  try {
    relayLog = fs.readFileSync(path.join(dir, "relay.log"), "utf8");
  } catch {}
  return { recordings, pictures, relayLog };
}

/** Print a --household run's verdict (the judge over its folder's evidence). Used live and by
 *  --dry-verdict. Returns true when every check passed. */
function printHouseholdVerdict(prefix, m, dir) {
  const { checks, pass } = HJ.judgeHousehold(m, householdEvidence(m, dir));
  console.log("");
  console.log("-".repeat(72));
  console.log("--household, household permits: give, use, renew, hold, walk in, take back");
  for (const c of checks) console.log(`${c.ok ? "PASS" : "FAIL"}  ${pad(c.id, 33)} ${c.detail}`);
  console.log("-".repeat(72));
  if (m.other_build) console.log(otherBuildNotice(m.other_build));
  if (pass) console.log(`${prefix}PASS  ${checks.length}/${checks.length} household checks passed`);
  else {
    const failed = checks.filter((c) => !c.ok).map((c) => c.id);
    console.log(`${prefix}FAIL  ${checks.length - failed.length}/${checks.length} passed; failed: ${failed.join(", ")}`);
  }
  console.log(`        evidence ${rel(dir)}`);
  console.log("-".repeat(72));
  console.log("");
  return pass;
}

/** The corridor between plot `frameId` and the zone it opens on, from the game's door points:
 *  { plot, zone, axis, mouth_zone, mouth_plot, step_zone, step_plot }, or null. */
function corridorOf(dp, frameId) {
  const d = ((dp && dp.doors) || []).find((x) => (x.from === frameId && /^zone:/.test(x.to)) || (x.to === frameId && /^zone:/.test(x.from)));
  if (!d || !Array.isArray(d.mouths) || !Array.isArray(d.steps)) return null;
  const z = d.from === frameId ? 1 : 0;
  return { plot: frameId, zone: z === 1 ? d.to : d.from, axis: d.axis, mouth_zone: d.mouths[z], mouth_plot: d.mouths[1 - z], step_zone: d.steps[z], step_plot: d.steps[1 - z] };
}

/** The one --household run. Returns true when every check passed. */
async function runHouseholdOnce(runStamp, cleanups) {
  setupRig();
  forgetSandboxPlots();
  const out = path.join(RIG, "runs", `${runStamp}-household`);
  fs.mkdirSync(out, { recursive: true });
  const manifest = {
    kind: "verify-copresence-household",
    stamp: runStamp,
    exe: EXE,
    binary: bootRecord(fresh, RIG_EXE),
    ...(OTHER_BUILD ? { other_build: OTHER_BUILD } : {}),
    rig: RIG,
    relay: null,
    frames: null,
    blueprints: null,
    walkers: {},
    game: {},
    household_joined: null,
    her_pieces: null,
    friends: null,
    closed: null,
    give: null,
    ours_p2: null,
    her_build: null,
    her_pieces_only: null,
    renew: null,
    held: null,
    walk_in: null,
    picture: null,
    build_p1: null,
    take_down_p1: null,
    take_back: null,
    // Every walk of the game and every turn in place (judgeWalks, as --build). The shut walk of
    // step 4 is not one: it must NOT arrive, and is kept in `closed`.
    walks: [],
    turns: [],
    steps: [],
    steps_ok: {},
    panics: 0,
  };
  const save = () => fs.writeFileSync(path.join(out, "manifest.json"), JSON.stringify(manifest, null, 2));
  const step = (id, ok, detail) => {
    manifest.steps.push({ id, ok, detail });
    save();
    log(`${ok ? "ok  " : "FAIL"} ${pad(id, 12)} ${detail}`);
    return ok;
  };
  let relay = null;
  let gamePid = null;
  let game = null;
  // Ada, and every line she prints (the walker pool, makeWalkerPool): the relay is up first.
  const pool = makeWalkerPool(() => relay.url);
  let killed = false;
  const killGame = () => {
    if (gamePid) {
      if (game) game.expectExit(); // our own stop: not a hand-off to look for
      try {
        PLAT.killTree(gamePid, { force: true });
      } catch {}
    }
    killRigProcesses();
  };
  const killAll = () => {
    if (killed) return;
    killed = true;
    pool.killBuilders();
    killGame();
    if (relay) {
      relay.kill();
      relay.removeDir();
    }
  };
  cleanups.push(killAll);
  const watchdog = setTimeout(() => {
    log(`TIMEOUT after ${TIMEOUT_MS / 60000} min; killing everything`);
    manifest.steps.push({ id: "timeout", ok: false, detail: `run exceeded ${TIMEOUT_MS / 60000} min` });
    manifest.panics = panicCount();

    manifest.low_impact = RN.recordFromRig(BOOT_PLAN, RIG);

    for (const l of RN.verdictLines(manifest.low_impact)) log(l);
    save();
    killAll();
    printHouseholdVerdict("RESULT: ", manifest, out);
    process.exit(2);
  }, TIMEOUT_MS);
  const { walkerOut, waitFor, joinBuilder, builderRecord, tell, buildBy, unbuildBy, stopBuilders } = pool;

  /** The relay's log so far, as a mark, and its piece lines since a mark (a window). */
  const relayMark = () => (relay ? relay.logText().length : 0);
  const relayLinesSince = (mark) => (relay ? relay.logText().slice(mark).split(/\r?\n/).filter((l) => RELAY_PIECE_RE.test(l)) : null);
  const showcase = async (body) => {
    req("showcase_request.json", body);
    // The game deletes the request when it takes it (engine/ipc.rs poll_showcase_request).
    for (const t0 = Date.now(); Date.now() - t0 < 10000 && fs.existsSync(path.join(DEBUG, "showcase_request.json")); ) await sleep(100);
  };
  const until = async (ok, ms) => {
    let p = null;
    for (const t0 = Date.now(); Date.now() - t0 < ms; ) {
      p = await probe();
      if (p && ok(p)) return p;
      await sleep(500);
    }
    return p;
  };
  const camOf = (p) => (p && p.camera_end ? p.camera_end.pos : null);
  const gap3 = (a, b) => (Array.isArray(a) && Array.isArray(b) ? Math.hypot(...[0, 1, 2].map((k) => Number(a[k]) - Number(b[k]))) : Infinity);
  /** The game's household block in a probe, as it wrote it (kept in the manifest), and read
   *  (household-judge.js `readHousehold`, the one reader of its field names). */
  const hhOf = (p) => HJ.householdOfProbe(p);
  const Hof = (p) => HJ.readHousehold(HJ.householdOfProbe(p));
  /** Walk the game to `p` (the showcase `walk_to` verb at `mps`), ending facing yaw and pitch (a
   *  `yaw` of null: the way this walk goes), and wait until it arrives. Recorded for judgeWalks.
   *  As --build's walkGame, with the pace a parameter. Returns whether it arrived. */
  const walkGame = async (p, yaw, pitch, label, mps = WALK_MPS) => {
    const from = await probe();
    const here = camOf(from) || p;
    const far = gap3(p, here);
    const endYaw = yaw === null ? walkYaw(here, p, from && from.camera_end ? from.camera_end.yaw : 0) : yaw;
    await showcase({ walk_to: `${p.join(",")},${endYaw},${pitch},${mps}` });
    const at = (pr) => pr && pr.moves && pr.moves.walking === false && pr.camera_end && gap3(pr.camera_end.pos, p) < 0.05;
    const pr = await until(at, Math.ceil((far / mps) * 1000) + 15000);
    const ok = !!at(pr);
    const stopped = camOf(pr);
    manifest.walks.push({ label, to: p, at: stopped, ok });
    if (!ok) step(`${label}_walk`, false, `the walk to ${fmt(p)} never arrived: the camera stopped at ${stopped ? fmt(stopped) : "(unknown)"}`);
    return ok;
  };
  /** Walk the game through `points` in order, facing each leg, turning to yaw and pitch only at
   *  the last (`routeFacings`, BUG-165). True when every walk arrived. */
  const walkRoute = async (points, yaw, pitch, label, mps = WALK_MPS) => {
    const facings = routeFacings(points.length, yaw, pitch);
    for (const [i, p] of points.entries()) {
      if (!(await walkGame(p, facings[i].yaw, facings[i].pitch, label, mps))) return false;
    }
    return true;
  };
  /** Turn the game where it stands (the `cam` verb), only when it already stands there (R4). */
  const turnTo = async (pose) => {
    const pr = await probe();
    const at = camOf(pr);
    const t = turnInPlace(at, pose);
    manifest.turns.push({ pose, at, off: Number.isFinite(t.off) ? Number(t.off.toFixed(3)) : null, ok: t.ok });
    if (!t.ok) {
      step("turn", false, `refused to turn to ${pose}: the camera stands ${Number.isFinite(t.off) ? t.off.toFixed(2) : "?"} m from it`);
      return false;
    }
    await showcase({ cam: pose });
    return true;
  };
  /** The counts of `blueprint`'s materials in the game's backpack (`pack`) or home storage
   *  (`storage`), or null when the probe reports none (as --build). */
  const countsOf = (p, blueprint, field) => {
    const have = sharedOf(p)[field];
    const bp = manifest.blueprints && manifest.blueprints[blueprint];
    if (!have || typeof have !== "object" || !bp) return null;
    const o = {};
    for (const [item] of bp.materials) o[item] = Number.isFinite(Number(have[item])) ? Number(have[item]) : 0;
    return o;
  };
  const boxOf = (id) => (manifest.frames || []).find((f) => f.id === id) || null;
  const shipAt = (id, local) => {
    const f = boxOf(id);
    return f ? [0, 1, 2].map((k) => f.min[k] + local[k]) : null;
  };
  /** The showcase `place` verb's body for `piece` at its `local` metres from frame `id`'s corner. */
  const placeBody = (id, piece) => {
    const at = shipAt(id, piece.local);
    return at ? { place: `${piece.blueprint}@${at[0]},${at[2]},${piece.turns}` } : null;
  };
  /** Click the drawn text `label` (the ui `find` verb, exact match only, then `click`):
   *  { label, ok, pos, why }. */
  const clickText = async (label) => {
    const f = await ui({ action: "find", text: label });
    if (!f || f.ok !== true) return { label, ok: false, why: `could not ask: ${JSON.stringify(f)}` };
    if (!f.found || f.text !== label) return { label, ok: false, why: f.found ? `"${f.text}" is drawn, not "${label}"` : "not drawn" };
    await ui({ action: "click", pos: f.pos_px });
    await sleep(700);
    return { label, ok: true, pos: f.pos_px };
  };
  /** Click a confirm's button `label`, after the row's button `row` (clickText's record) opened it.
   *  Its own button when it is drawn somewhere else than the row's; when the confirm's button
   *  wears the row button's words (the row's is drawn first, so `find` names it), by its place:
   *  just left of the confirm's Cancel, the two side by side, the action first. */
  const clickConfirm = async (label, row) => {
    const f = await ui({ action: "find", text: label });
    if (!f || f.ok !== true) return { label, ok: false, why: `could not ask: ${JSON.stringify(f)}` };
    const exact = f.found && f.text === label;
    const sameSpot = exact && row && Array.isArray(row.pos) && Math.hypot(f.pos_px[0] - row.pos[0], f.pos_px[1] - row.pos[1]) < 3;
    if (exact && !sameSpot) {
      await ui({ action: "click", pos: f.pos_px });
      await sleep(700);
      return { label, ok: true, pos: f.pos_px, how: "its own button" };
    }
    const c = await ui({ action: "find", text: HOUSE_UI.cancel });
    if (!c || c.found !== true || c.text !== HOUSE_UI.cancel || !Array.isArray(c.rect_px)) {
      return { label, ok: false, why: exact ? `only the row's "${label}" is drawn, and no "${HOUSE_UI.cancel}" of a confirm beside it` : `"${label}" is not drawn` };
    }
    const h = c.rect_px[3] - c.rect_px[1];
    const pos = [c.rect_px[0] - 1.5 * h, (c.rect_px[1] + c.rect_px[3]) / 2];
    await ui({ action: "click", pos });
    await sleep(700);
    return { label, ok: true, pos, how: `by its place, left of "${HOUSE_UI.cancel}" (the row's "${label}" is drawn first)` };
  };
  /** Open the Home page (the showcase `page` verb) and its Household card when it is shut (a row
   *  of it not drawn: its header is clicked). Returns the clicks made. */
  const openCard = async () => {
    const clicks = [];
    await showcase({ page: "homes" });
    await sleep(1500);
    for (let i = 0; i < 2; i++) {
      for (const label of [HOUSE_UI.length, HOUSE_UI.give, HOUSE_UI.renew, HOUSE_UI.take_back]) {
        const f = await ui({ action: "find", text: label });
        if (f && f.found === true && f.text === label) return clicks;
      }
      clicks.push(await clickText(HOUSE_UI.card));
      await sleep(800);
    }
    return clicks;
  };
  /** The page drawn now (the ui `state` verb's `active_page`: "None" for the world view), or null. */
  const pageNow = async () => {
    const st = await ui({ action: "state" });
    return st && st.ok === true && typeof st.active_page === "string" ? st.active_page : null;
  };
  /** Back to the world view: the `page` verb's "none", and, should a page still be drawn, a walk to
   *  where the camera already stands (`walk_to` shuts any page; it ends at once and moves nothing).
   *  A page left over the view would hide her wall in a picture. Returns the page drawn after. */
  const closePage = async () => {
    await showcase({ page: "none" });
    await sleep(800);
    if ((await pageNow()) === "None") return "None";
    const p = await probe();
    const c = p && p.camera_end;
    if (c) await showcase({ walk_to: `${c.pos.join(",")},${c.yaw},${c.pitch},1` });
    await sleep(1000);
    return pageNow();
  };
  /** A permit line Ada logged, read ({ permit, epoch_ms }), or null. */
  const permitOf = (hit) => {
    if (!hit) return null;
    try {
      return { permit: JSON.parse(hit.m[1]), epoch_ms: hit.hit.epoch };
    } catch {
      return null;
    }
  };
  const checksOutOf = (hit) => (hit ? { plot: hit.m[1], serial: hit.m[2], expiry: Number(hit.m[3]), from: hit.m[4] } : null);

  try {
    // ── 1. The relay. Its own did:hum (/api/server-info) is what every permit given on it names.
    relay = await TR.startRelay({
      sourceExe: EXE,
      // Its copy must be the bytes the gate judged, like the rig's (BUG-133).
      expectSha256: fresh.result && fresh.result.exe_sha256,
      prefix: "verify-copresence-relay-",
      config: { server_name: "verify-copresence household relay" },
    });
    // `audience`: the address the game opens, which every permit it gives names (permit v3, 2026-11-21).
    manifest.relay = { url: relay.httpUrl, pid: relay.pid, dir: relay.dir, health: relay.health, listening: relay.listening.map((x) => x.line), server_did: null, audience: SP.audienceOf(relay.url) };
    manifest.steps_ok.relay = relay.health
      ? { ok: true, detail: `${relay.httpUrl} answered /health (pid ${relay.pid}); ${loopbackNote(relay)}` }
      : { ok: false, detail: `${relay.httpUrl} never answered /health: ${relay.logText().slice(-400)}` };
    step("relay", manifest.steps_ok.relay.ok, manifest.steps_ok.relay.detail);
    if (!relay.health) throw new Error("the throwaway relay did not come up");
    try {
      manifest.relay.server_did = await SP.fetchServerDid(relay.url);
    } catch (e) {
      log(`     could not ask the relay for its did:hum: ${e.message}`);
    }
    // The blueprints the builds use, from the file the relay and Ada read.
    const bps = SP.readBlueprints(fs.readFileSync(SP.BLUEPRINTS_RON, "utf8"));
    manifest.blueprints = {};
    for (const id of new Set([...HOUSE_HER_PIECES, HOUSE_OURS, HOUSE_HERS_THERE, HOUSE_OURS_THERE].map((x) => x.blueprint))) {
      const bp = bps.get(id);
      if (!bp) throw new Error(`data/blueprints/basic.ron has no ${id}`);
      manifest.blueprints[id] = { name: bp.name, size: bp.size, build_time: bp.build_time, materials: bp.materials, shared: bp.shared };
    }

    // ── 2. Ada first (the ship's first plot), and what is really there on it.
    const A = await joinBuilder(HOUSE_ADA);
    const keyLine = await waitFor(A, SP.PUBLIC_KEY_RE, A.from, 3000);
    const didLine = await waitFor(A, SP.DID_RE, A.from, 3000);
    A.key = keyLine ? keyLine.m[1].toLowerCase() : null;
    A.did = didLine ? didLine.m[1] : null;
    manifest.walkers.ada = { ...builderRecord(A), key: A.key, did: A.did };
    manifest.steps_ok.walker = {
      ok: !!(A.plot && A.key && A.did),
      detail: `${A.name} in the world as entity ${A.id} at ${fmt(A.start)}, holding ${A.plot || "no plot"}; ${A.key ? `key ${A.key.slice(0, 16)}...` : "her whole key NOT logged"}, ${A.did || "her did:hum NOT logged"}`,
    };
    step("ada", manifest.steps_ok.walker.ok, manifest.steps_ok.walker.detail);
    if (!A.plot || !A.key) throw new Error(`${A.name} holds no plot, or never said her key: nothing of the household can be tried`);
    const aFrame = `plot:${A.plot}`;
    manifest.her_pieces = { builds: [] };
    for (const t of HOUSE_HER_PIECES) {
      const b = await buildBy(A, { ...t, frame: aFrame });
      manifest.her_pieces.builds.push(b);
      step("hers", Number.isInteger(b.piece_id), Number.isInteger(b.piece_id) ? `${A.name}: ${b.line}` : `${A.name}'s ${t.blueprint} on ${aFrame} was not kept: ${b.refusal ? b.refusal.line : b.error}`);
    }
    const herWall = manifest.her_pieces.builds[1];
    const wallId = herWall && Number.isInteger(herWall.piece_id) ? herWall.piece_id : null;

    // The game, second (p2).
    game = GL.spawnGame(RIG_EXE, [], { fresh, rigName: "verify-copresence", lowImpact: BOOT_PLAN.lowImpact, log, cwd: RIG, detached: true, stdio: "ignore", env: gameEnv(), gameplay: { server_url: relay.httpUrl } });
    gamePid = game.child.pid;
    fs.writeFileSync(path.join(RIG, "probe_pid.txt"), String(gamePid));
    game.child.unref();
    step("launch", true, `game pid ${gamePid} from ${rel(RIG_EXE)} (background, no focus)`);
    await waitBoot(180000, game);
    step("boot", true, "booted (game.log: cloud noise volumes generated, no PANIC)");
    clearDone("autopilot_done.json");
    req("autopilot_request.json", { server_url: relay.httpUrl, user_name: HOUSE_GAME_NAME, character_name: HOUSE_GAME_NAME });
    const ap = await waitFile("autopilot_done.json", 300000);
    if (!ap || ap.ok !== true) throw new Error(`the autopilot did not run: ${ap ? ap.error || JSON.stringify(ap) : "no answer in 300 s"}`);
    step("autopilot", true, `entering the world on ${ap.server_url}`);
    let pj = null;
    for (const t0 = Date.now(); Date.now() - t0 < 120000; ) {
      pj = await probe();
      if (pj && pj.ok && pj.world_loaded && pj.game_joined && pj.copresence_active && pj.welcomed !== false) break;
      if (pj && pj.copresence_refused) break;
      await sleep(1000);
    }
    const joined = !!(pj && pj.ok && pj.game_joined && pj.copresence_active && pj.welcomed !== false);
    manifest.steps_ok.joined = {
      ok: joined,
      detail: pj ? `world_loaded=${pj.world_loaded} game_joined=${pj.game_joined} copresence_active=${pj.copresence_active} welcomed=${pj.welcomed} refused=${pj.copresence_refused}` : "the recorder never answered",
    };
    step("join", joined, manifest.steps_ok.joined.detail);
    if (!joined) throw new Error("the game never joined the shared world");
    await sleep(2000);
    const pg = await probe();
    manifest.game = { plot: pg && pg.home_plot ? pg.home_plot.id : null, last_welcome: pg ? pg.last_welcome : null, camera: camOf(pg), name: HOUSE_GAME_NAME, entity: null };
    manifest.household_joined = hhOf(pg);
    const H0 = HJ.readHousehold(manifest.household_joined);
    step("game", !!(manifest.game.plot && H0 && H0.me), `the game holds ${manifest.game.plot || "no plot"} (the welcome did "${manifest.game.last_welcome}"); ${H0 ? `its household says plot ${H0.my_plot}, key ${H0.me ? `${H0.me.slice(0, 16)}...` : "NOT reported"}` : "this build reports NO household (the probe's household block: ship homes 5b lane 2A)"}`);
    if (!H0 || !H0.me) throw new Error("the game reports no household or no key of its own, so nothing of the household can be tried (a build from before ship homes 5b lane 2A?)");
    const me = H0.me;
    const gFrame = `plot:${manifest.game.plot}`;
    // The game's entity as Ada's log names it (her "saw entity" lines of step 9). The game is the
    // only other player and the walker never logs itself, so any name matches: the game may join
    // as "Player" whatever the autopilot asked (as the meeting rig found), and matching
    // HOUSE_GAME_NAME left the entity unknown, so step 9 recorded nothing Ada saw (2026-10-12).
    const ent = await waitFor(A, /in view: entity (\d+) "[^"]*"/, A.from, 10000);
    manifest.game.entity = ent ? Number(ent.m[1]) : null;
    // Every frame's box and her corridor, from the game's own door points.
    const dp = await doorPointsOf();
    if (!dp || dp.ok !== true) throw new Error(`the game reported no door points: ${JSON.stringify(dp)}`);
    manifest.door_points = dp;
    manifest.frames = dp.places.map((p) => ({ id: p.id, kind: p.kind, min: p.min, max: p.max }));
    const door = corridorOf(dp, aFrame);
    manifest.her_door = door;
    step("frames", !!door, `${manifest.frames.length} frames; ${door ? `${aFrame}'s corridor opens on ${door.zone} at ${fmt(door.mouth_zone)}` : `NO corridor for ${aFrame} in the door points`}`);
    save();

    // ── 3. FRIENDS: her contact request, the game's notice of it, Accept.
    {
      const sent = await tell(A, `befriend ${me}`, SP.REQUEST_SENT_RE);
      step("befriend", !sent.error, sent.error ? `${A.name} could not send a contact request: ${sent.error}` : `${A.name}: ${sent.hit.line.slice(0, 120)}`);
      const seen = [];
      let notice = null;
      for (const t0 = Date.now(); Date.now() - t0 < HOUSE_WAIT_MS && !notice; ) {
        const p = await probe();
        for (const n of p && Array.isArray(p.notices) ? p.notices : []) {
          if (!seen.includes(n)) seen.push(n);
          if (String(n).includes(A.name) && /contact request/.test(String(n))) notice = n;
        }
        if (!notice) await sleep(400);
      }
      const mark = walkerOut.length;
      await showcase({ accept_request: A.key });
      const pass = await waitFor(A, SP.DM_PASS_RE, mark, HOUSE_WAIT_MS);
      const follow = await waitFor(A, SP.DM_FOLLOW_RE, mark, HOUSE_WAIT_MS);
      const pf = await until((p) => {
        const H = Hof(p);
        return !!H && H.friends.includes(A.key);
      }, 10000);
      manifest.friends = { notice, notices_seen: seen.slice(-12), pass_from: pass ? pass.m[1] : null, follow_from: follow ? follow.m[1] : null, household: hhOf(pf) };
      step("friends", !!(notice && pass && follow), `notice ${notice ? JSON.stringify(notice) : "NOT seen"}; ${A.name} logged ${pass ? pass.hit.line.slice(0, 80) : "NO pass"}, ${follow ? "a follow" : "NO follow"}`);
    }

    // ── 4. SHUT BEFORE A PERMIT: from the game's door to the Commons' side of her corridor, then
    // into it at walking pace; the Commons' wall at the corridor must stop it. Then back.
    {
      const own = dp.places.find((p) => p.kind === "plot" && p.own);
      const start = own && own.door ? own.door : manifest.game.camera;
      let atDoor = false;
      if (door && start) {
        const route = doorRoute(dp, start, door.step_zone, MEET_STEP_M);
        if (route.error) step("to_her_door", false, `no route from the game's door to her corridor: ${route.error}`);
        else atDoor = await walkRoute([start, ...route.points], walkYaw(door.step_zone, door.step_plot, 0), 0, "to_her_door");
      } else {
        step("to_her_door", false, door ? "the game's door is unknown" : `no corridor for ${aFrame}`);
      }
      if (atDoor) {
        await sleep(1000);
        const c0 = await probe();
        const track = [];
        let last = null;
        let arrived = false;
        await showcase({ walk_to: `${door.step_plot.join(",")},${walkYaw(door.step_zone, door.step_plot, 0)},0,${HOUSE_DOOR_MPS}` });
        for (const t0 = Date.now(); Date.now() - t0 < HOUSE_SHUT_WAIT_S * 1000; ) {
          last = await probe();
          if (last && last.camera_end) track.push(last.camera_end.pos);
          if (last && last.moves && last.moves.walking === false) {
            arrived = gap3(camOf(last), door.step_plot) < 0.05;
            break;
          }
          await sleep(400);
        }
        manifest.closed = { door, from: camOf(c0), to: door.step_plot, track, end: camOf(last), arrived, walking_at_end: !!(last && last.moves && last.moves.walking), household: hhOf(last) };
        const past = HJ.pastWall(door, camOf(last));
        step("shut", !arrived, `the walk into ${aFrame}'s corridor ${arrived ? "ARRIVED inside her plot" : `stopped at ${camOf(last) ? fmt(camOf(last)) : "(unknown)"}, ${Number.isFinite(past) ? past.toFixed(2) : "?"} m past the wall`}`);
        // Back to the Commons' side: a walk of its own replaces the one held at the wall.
        await walkGame(door.step_zone, walkYaw(door.step_plot, door.step_zone, 0), 0, "back_from_her_door", HOUSE_DOOR_MPS);
      }
      save();
    }

    // ── 5. THE GAME GIVES, THROUGH ITS PAGE.
    {
      const clicks = await openCard();
      clicks.push(await clickText(HOUSE_UI.length));
      // "Walk in" until another is picked: that one only opens the door.
      clicks.push(await clickText(HOUSE_UI.may_build));
      const row = await clickText(HOUSE_UI.give);
      clicks.push(row);
      const mark = walkerOut.length;
      const epoch = Date.now();
      clicks.push(await clickConfirm(HOUSE_UI.confirm_give, row));
      const pr = await until((p) => {
        const H = Hof(p);
        return !!H && HJ.givenTo(H, A.key).some((g) => g.state === HJ.WORDS.given_taken);
      }, HOUSE_WAIT_MS);
      const rec = await waitFor(A, SP.PERMIT_RECEIVED_RE, mark, HOUSE_WAIT_MS);
      const ok = rec ? await waitFor(A, SP.PERMIT_OK_RE, mark, 5000) : null;
      const no = await waitFor(A, SP.PERMIT_REFUSED_RE, mark, 100);
      await closePage();
      manifest.give = { epoch_ms: epoch, days: HOUSE_DAYS, clicks, household: hhOf(pr), received: permitOf(rec), checks_out: checksOutOf(ok), refused: no ? no.m[1] : null };
      step("give", !!(rec && ok), `clicks ${clicks.map((c) => `${c.label}:${c.ok ? "ok" : c.why}`).join(", ")}; ${A.name} ${rec ? `received a permit for ${manifest.give.received ? manifest.give.received.permit.plot : "?"}${ok ? " that checks out" : " that did NOT check out"}` : "received NO permit"}`);
    }
    const givenPermit = manifest.give && manifest.give.received ? manifest.give.received.permit : null;

    // ── 6. HER PERMIT WORKS, AND ONLY FOR HER OWN PIECES.
    {
      await showcase({ stock: "1" });
      await sleep(1500);
      const body = placeBody(gFrame, HOUSE_OURS);
      if (body) await showcase(body);
      const mine = (p) => piecesOf(p).find((x) => x.mine === true && x.frame === gFrame) || null;
      const pr = await until((p) => !!mine(p), 8000);
      const ours = mine(pr);
      manifest.ours_p2 = { place: { ...HOUSE_OURS, frame: gFrame }, piece: ours ? pieceRecord(ours) : null };
      step("ours_p2", !!ours, ours ? `the game's piece ${ours.piece_id} stands on ${gFrame}` : `the game's ${HOUSE_OURS.blueprint} on ${gFrame} never stood`);
      const hb = givenPermit
        ? await buildBy(A, { ...HOUSE_HERS_THERE, frame: gFrame, permit: givenPermit })
        : { cmd: { ...HOUSE_HERS_THERE, frame: gFrame }, permit_serial: null, piece_id: null, refusal: null, error: `${A.name} holds no permit from the game` };
      let row = null;
      if (Number.isInteger(hb.piece_id)) {
        const p = await until((q) => piecesOf(q).some((x) => Number(x.piece_id) === hb.piece_id), 6000);
        const x = piecesOf(p).find((y) => Number(y.piece_id) === hb.piece_id);
        row = x ? pieceRecord(x) : null;
      }
      manifest.her_build = { ...hb, game_row: row };
      step("her_build", Number.isInteger(hb.piece_id), Number.isInteger(hb.piece_id) ? `${A.name} with the game's permit: ${hb.line}` : `${A.name}'s build on ${gFrame} with the permit: ${hb.refusal ? hb.refusal.line : hb.error}`);
      let ht = null;
      if (ours && givenPermit) {
        const rMark = relayMark();
        const u = await unbuildBy(A, ours.piece_id, givenPermit);
        await sleep(1000);
        const p = await probe();
        ht = { piece_id: Number(ours.piece_id), refusal: u.refusal, took: u.took, error: u.error || null, relay_lines: relayLinesSince(rMark), still_drawn: reported(p) ? piecesOf(p).some((x) => Number(x.piece_id) === Number(ours.piece_id)) : null };
        step("her_take", !!u.refusal, `${A.name} took down the game's piece ${ours.piece_id} with her permit: ${u.refusal ? u.refusal.line : u.took ? "TAKEN DOWN" : u.error}`);
      }
      let ot = null;
      if (Number.isInteger(hb.piece_id)) {
        const mark = walkerOut.length;
        const epoch = Date.now();
        await showcase({ take_down: String(hb.piece_id) });
        const saw = await waitFor(A, SP.SAW_UNBUILT_RE, mark, 5000, (m) => Number(m[1]) === hb.piece_id);
        const gone = await until((p) => reported(p) && !piecesOf(p).some((x) => Number(x.piece_id) === hb.piece_id), 6000);
        ot = { piece_id: hb.piece_id, epoch_ms: epoch, seen_by_walker: saw ? { epoch_ms: saw.hit.epoch, piece_id: hb.piece_id, line: saw.hit.line } : null, gone: reported(gone) ? !piecesOf(gone).some((x) => Number(x.piece_id) === hb.piece_id) : null };
        step("our_take", !!saw, `the game took down ${A.name}'s piece ${hb.piece_id}: ${saw ? `she saw it: ${saw.hit.line}` : "she never saw it come down"}`);
      }
      manifest.her_pieces_only = { her_take_down: ht, our_take_down: ot };
      save();
    }

    // ── 7. RENEW: one press; the first permit is taken back once the server took the new one (A1).
    {
      const clicks = await openCard();
      const mark = walkerOut.length;
      const epoch = Date.now();
      clicks.push(await clickText(HOUSE_UI.renew));
      const isNew = (m) => {
        try {
          return !givenPermit || JSON.parse(m[1]).serial !== givenPermit.serial;
        } catch {
          return false;
        }
      };
      const rec = await waitFor(A, SP.PERMIT_RECEIVED_RE, mark, HOUSE_WAIT_MS, isNew);
      const got = permitOf(rec);
      const ok = got ? await waitFor(A, SP.PERMIT_OK_RE, mark, 5000, (m) => m[2] === got.permit.serial) : null;
      const pr = await until((p) => {
        const H = Hof(p);
        if (!H || !got) return false;
        const stand = HJ.standingTo(H, A.key);
        const old = givenPermit ? H.given.find((g) => g.serial === givenPermit.serial) : null;
        return stand.length === 1 && stand[0].serial === got.permit.serial && stand[0].state === HJ.WORDS.given_taken && (!old || old.state === HJ.WORDS.given_taken_back);
      }, HOUSE_WAIT_MS);
      await closePage();
      manifest.renew = { epoch_ms: epoch, clicks, received: got, checks_out: checksOutOf(ok), household: hhOf(pr) };
      step("renew", !!(got && ok), `clicks ${clicks.map((c) => `${c.label}:${c.ok ? "ok" : c.why}`).join(", ")}; ${A.name} ${got ? `received a second permit ending ${got.permit.expiry}${ok ? ", and it checks out" : ", which did NOT check out"}` : "received NO second permit"}`);
    }

    // ── 8. THE GAME HOLDS ONE: Ada gives it a permit for her plot; the relay checks it.
    {
      const rMark = relayMark();
      const sent = await tell(A, `give-permit ${me} ${A.plot} ${HOUSE_DAYS}`, SP.PERMIT_SENT_RE);
      let permit = null;
      try {
        permit = sent.m ? JSON.parse(sent.m[4]) : null;
      } catch {}
      const ref = sent.m ? sent.m[3] : null;
      const putOk = ref ? await waitFor(A, SP.DM_PUT_OK_RE, sent.mark, HOUSE_WAIT_MS, (m) => m[1] === ref) : null;
      // The relay's check of it, timed by the rig's clock as the line appears in its log.
      let checkLine = null;
      for (const t0 = Date.now(); Date.now() - t0 < HOUSE_WAIT_MS && !checkLine; ) {
        const hit = relay
          .logText()
          .slice(rMark)
          .split(/\r?\n/)
          .find((l) => {
            const m = l.match(HJ.RELAY_PERMIT_CHECK_RE);
            return !!m && m[1] === A.plot;
          });
        if (hit) checkLine = { line: hit, epoch_ms: Date.now() };
        else await sleep(100);
      }
      const pr = await until((p) => {
        const H = Hof(p);
        return !!H && H.held.some((h) => h.from === A.key && h.plot === A.plot && h.verdict === HJ.WORDS.verdict_works) && H.walkable.includes(A.plot);
      }, HOUSE_WAIT_MS);
      manifest.held = { sent: permit ? { permit, ref, put_ok_epoch_ms: putOk ? putOk.hit.epoch : null } : null, check_line: checkLine, household: hhOf(pr), error: sent.error || null };
      step("held", !!(permit && putOk && checkLine), `${A.name} ${permit ? `gave the game a permit for ${A.plot}${putOk ? ", stored by the relay" : ", NOT stored by the relay"}` : `could not give one: ${sent.error}`}; the relay ${checkLine ? `logged "${checkLine.line.replace(/^.*?Game: /, "Game: ")}"` : "logged NO check of it"}`);
    }

    // ── 9. WALKS IN: through her corridor at walking pace, then on into her home.
    const target = shipAt(aFrame, HOUSE_INSIDE.local);
    const pose = target ? `${target.join(",")},${HOUSE_INSIDE.yaw},${HOUSE_INSIDE.pitch}` : null;
    {
      const c0 = await probe();
      const before = c0 && c0.moves ? Number(c0.moves.count) : null;
      const mark = walkerOut.length;
      let arrived = false;
      if (door && target) {
        const inDoor = await walkGame(door.step_plot, null, 0, "into_her_door", HOUSE_DOOR_MPS);
        const inside = inDoor ? doorRoute(dp, door.step_plot, target, MEET_STEP_M) : null;
        if (inside && inside.error) step("into_her_home", false, `no route inside her home: ${inside.error}`);
        arrived = !!inside && !inside.error && (await walkRoute(inside.points, HOUSE_INSIDE.yaw, HOUSE_INSIDE.pitch, "into_her_home"));
      }
      await sleep(1000);
      const c1 = await probe();
      const sawRe = /saw entity (\d+) at \(([-\d.]+), ([-\d.]+), ([-\d.]+)\)/;
      const seen =
        manifest.game.entity === null
          ? null
          : walkerOut
              .slice(mark)
              .filter((o) => o.who === A.name)
              .map((o) => o.line.match(sawRe))
              .filter((x) => x && Number(x[1]) === manifest.game.entity)
              .map((x) => [Number(x[2]), Number(x[3]), Number(x[4])]);
      manifest.walk_in = { target, at: camOf(c1), arrived, corrections_before: before, corrections_after: c1 && c1.moves ? Number(c1.moves.count) : null, seen_by_ada: seen, household: hhOf(c1) };
      step("walk_in", arrived, `the walk into ${aFrame} to ${target ? fmt(target) : "(no target)"} ${arrived ? "arrived" : "did NOT arrive"}; ${A.name} saw the game at ${seen ? seen.length : "?"} place(s) on its way`);
      save();
    }

    // ── 10. SEES WHAT IS THERE: a picture facing her wall, and a recording of where it is drawn.
    {
      if (pose) await turnTo(pose);
      await sleep(1500);
      const view = await clearFirstRunWindows();
      const pageWith = await closePage();
      clearDone("remote_players_done.json");
      req("remote_players_request.json", { seconds: 3 });
      await sleep(1200);
      const shot = await screenshot("inside_p1");
      const withEpoch = Date.now();
      if (shot.ok) fs.copyFileSync(shot.src, path.join(out, "inside_p1.png"));
      const rec = await waitFile("remote_players_done.json", 60000);
      if (rec && rec.ok === true) fs.copyFileSync(path.join(DEBUG, "remote_players_done.json"), path.join(out, "inside_p1_samples.json"));
      manifest.picture = {
        pose,
        view,
        wall_piece_id: wallId,
        // The page drawn when each picture was taken: "None", the world view, or the picture shows a page.
        page_with: pageWith,
        page_without: null,
        with: shot.ok ? "inside_p1.png" : null,
        with_epoch_ms: withEpoch,
        samples: rec && rec.ok === true ? "inside_p1_samples.json" : null,
        screen_px: rec && Array.isArray(rec.screen_px) ? rec.screen_px : null,
        without: null,
        without_epoch_ms: null,
        wall_gone: null,
        shot_errors: [shot.ok ? null : shot.error].filter(Boolean),
      };
      step("picture", shot.ok && !!(rec && rec.ok), `inside_p1.png ${shot.ok ? "taken" : `failed: ${shot.error}`}, ${rec && rec.ok ? `${rec.frame_count} frames -> inside_p1_samples.json` : "no recording"}; ${view.detail}`);
    }

    // ── 11. BUILDS THERE: the game's foundation on her plot, with her permit.
    let ourThereId = null;
    {
      const place = { ...HOUSE_OURS_THERE, frame: aFrame, at: shipAt(aFrame, HOUSE_OURS_THERE.local), epoch_ms: null };
      const body = placeBody(aFrame, HOUSE_OURS_THERE);
      const rMark = relayMark();
      const mark = walkerOut.length;
      place.epoch_ms = Date.now();
      if (body) await showcase(body);
      const mine = (p) => piecesOf(p).find((x) => x.mine === true && x.frame === aFrame) || null;
      const pr = await until((p) => !!mine(p), 8000);
      const piece = mine(pr);
      const saw = await waitFor(A, SP.SAW_BUILT_RE, mark, 5000, (m) => m[3] === aFrame);
      await sleep(500);
      manifest.build_p1 = {
        place,
        piece: piece ? pieceRecord(piece) : null,
        notices: pr && Array.isArray(pr.notices) ? pr.notices : null,
        relay_lines: relayLinesSince(rMark),
        seen_by_walker: saw ? { epoch_ms: saw.hit.epoch, piece_id: Number(saw.m[1]), frame: saw.m[3], local: [Number(saw.m[4]), Number(saw.m[5]), Number(saw.m[6])], turn: Number(saw.m[7]) } : null,
      };
      ourThereId = piece ? Number(piece.piece_id) : null;
      step("build_p1", !!piece, piece ? `the game's piece ${piece.piece_id} stands on ${aFrame}, mine ${piece.mine}; ${A.name} ${saw ? `saw it: ${saw.hit.line}` : "never saw it"}` : `the game's ${place.blueprint} on ${aFrame} never stood (on screen: ${JSON.stringify(manifest.build_p1.notices)})`);
    }

    // ── 12. TAKES DOWN ONLY ITS OWN: her wall refused at the crosshair; its own piece comes down.
    {
      let theirs = null;
      if (wallId !== null) {
        const rMark = relayMark();
        await showcase({ take_down: String(wallId) });
        await sleep(2000);
        const p = await probe();
        theirs = { piece_id: wallId, notices: p && Array.isArray(p.notices) ? p.notices : null, relay_lines: relayLinesSince(rMark), still_drawn: reported(p) ? piecesOf(p).some((x) => Number(x.piece_id) === wallId) : null };
        step("their_wall", theirs.still_drawn === true, `the game's take-down of ${A.name}'s wall ${wallId}: notices ${JSON.stringify(theirs.notices)}; ${theirs.relay_lines ? theirs.relay_lines.length : "?"} relay piece line(s)`);
      }
      let ours = null;
      if (ourThereId !== null) {
        const before = await probe();
        const mark = walkerOut.length;
        const epoch = Date.now();
        await showcase({ take_down: String(ourThereId) });
        const saw = await waitFor(A, SP.SAW_UNBUILT_RE, mark, 5000, (m) => Number(m[1]) === ourThereId);
        const gonePr = await until((p) => reported(p) && !piecesOf(p).some((x) => Number(x.piece_id) === ourThereId), 6000);
        await sleep(500);
        const after = await probe();
        await sleep(3000);
        const later = await probe();
        const bp = HOUSE_OURS_THERE.blueprint;
        ours = {
          piece_id: ourThereId,
          blueprint: bp,
          epoch_ms: epoch,
          seen_by_walker: saw ? { epoch_ms: saw.hit.epoch, piece_id: ourThereId, line: saw.hit.line } : null,
          gone: reported(gonePr) ? !piecesOf(gonePr).some((x) => Number(x.piece_id) === ourThereId) : null,
          pack_before: countsOf(before, bp, "pack"),
          pack_after: countsOf(after, bp, "pack"),
          pack_later: countsOf(later, bp, "pack"),
          store_before: countsOf(before, bp, "storage"),
          store_after: countsOf(after, bp, "storage"),
          store_later: countsOf(later, bp, "storage"),
        };
        step("our_take_p1", !!saw, `the game took down its piece ${ourThereId} on ${aFrame}: ${saw ? `${A.name} saw it` : `${A.name} never saw it come down`}`);
      }
      manifest.take_down_p1 = theirs || ours ? { theirs, ours } : null;
      save();
    }

    // ── 13. TAKE BACK (amendment A1): through the card; then Ada tries the permit taken back.
    {
      const clicks = await openCard();
      const before = Hof(await probe());
      const standingBefore = before ? HJ.standingTo(before, A.key).map((g) => g.serial) : [];
      const row = await clickText(HOUSE_UI.take_back);
      clicks.push(row);
      const epoch = Date.now();
      clicks.push(await clickConfirm(HOUSE_UI.confirm_take_back, row));
      const pr = await until((p) => {
        const H = Hof(p);
        return !!H && HJ.standingTo(H, A.key).length === 0;
      }, HOUSE_WAIT_MS);
      await closePage();
      // The serial that stood before the click and reads taken back after it: what the game took back.
      const Hafter = Hof(pr);
      const back = Hafter ? Hafter.given.filter((g) => standingBefore.includes(g.serial) && g.state === HJ.WORDS.given_taken_back).map((g) => g.serial) : [];
      const serial = back.length === 1 ? back[0] : null;
      const held = [givenPermit, manifest.renew && manifest.renew.received ? manifest.renew.received.permit : null].filter(Boolean);
      const permit = held.find((p) => p.serial === serial) || null;
      // The game sent cert_revoke on its own socket at the confirm; a moment for it to land first.
      await sleep(2000);
      const rMark = relayMark();
      const b = permit
        ? await buildBy(A, { ...HOUSE_HERS_THERE, frame: gFrame, permit })
        : { cmd: { ...HOUSE_HERS_THERE, frame: gFrame }, permit_serial: null, piece_id: null, refusal: null, error: "no permit of hers reads taken back on the game's card" };
      await sleep(800);
      manifest.take_back = { epoch_ms: epoch, clicks, standing_before: standingBefore, serial, household: hhOf(pr), build: { ...b, relay_lines: relayLinesSince(rMark) } };
      step("take_back", !!(b.refusal && b.refusal.why === "permit_withdrawn"), `clicks ${clicks.map((c) => `${c.label}:${c.ok ? (c.how ? `ok (${c.how})` : "ok") : c.why}`).join(", ")}; ${A.name}'s next build on ${gFrame} with it: ${b.refusal ? b.refusal.line : Number.isInteger(b.piece_id) ? `KEPT as piece ${b.piece_id}` : b.error}`);
      save();
    }

    // ── The control picture: Ada takes her wall down, and the same pose is photographed without it.
    if (manifest.picture && wallId !== null) {
      const u = await unbuildBy(A, wallId);
      const gone = await until((p) => reported(p) && !piecesOf(p).some((x) => Number(x.piece_id) === wallId), 6000);
      manifest.picture.wall_gone = reported(gone) ? !piecesOf(gone).some((x) => Number(x.piece_id) === wallId) : null;
      manifest.picture.wall_take_down = { took: u.took, refusal: u.refusal, error: u.error || null };
      if (pose) await turnTo(pose);
      await sleep(1500);
      manifest.picture.page_without = await closePage();
      const shot = await screenshot("inside_p1_without");
      manifest.picture.without_epoch_ms = Date.now();
      if (shot.ok) {
        fs.copyFileSync(shot.src, path.join(out, "inside_p1_without.png"));
        manifest.picture.without = "inside_p1_without.png";
      } else manifest.picture.shot_errors.push(shot.error);
      step("control", shot.ok && manifest.picture.wall_gone === true, `${A.name} took her wall down (${u.took ? "kept" : u.refusal ? u.refusal.line : u.error}); the game ${manifest.picture.wall_gone ? "no longer has it" : "STILL HAS IT"}; inside_p1_without.png ${shot.ok ? "taken" : `failed: ${shot.error}`}`);
      save();
    }

    // ── 14. Every correction the game took this run (none may be).
    const pEnd = await probe();
    manifest.corrections_game = pEnd && pEnd.moves ? Number(pEnd.moves.count) : null;
  } catch (e) {
    manifest.steps.push({ id: "abort", ok: false, detail: String(e.message || e) });
    log(`ABORT ${e.message || e}`);
  }
  clearTimeout(watchdog);
  manifest.panics = panicCount();

  manifest.low_impact = RN.recordFromRig(BOOT_PLAN, RIG);

  for (const l of RN.verdictLines(manifest.low_impact)) log(l);
  // BUILT-IN DATA (BUG-133), as every rig: the game's game.log and the relay's log.
  manifest.builtin_data = [
    ...GL.builtinDataLines(fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8") : ""),
    ...(relay ? GL.builtinDataLines(relay.logText()).map((l) => `relay: ${l}`) : []),
  ];
  await stopBuilders();
  fs.writeFileSync(path.join(out, "walker.log"), walkerOut.map((o) => `${o.at_s.toFixed(2)}s [${o.who}] ${o.line}`).join("\n") + "\n");
  // Every correction Ada took (none may be: she stands still).
  manifest.walker_corrections = walkerOut.filter((o) => CORRECTED_RE.test(o.line)).map((o) => `[${o.who}] ${o.line}`);
  // Ada's key (first 16 hex digits), so the relay's corrections to the game can be told from hers.
  manifest.walker_keys = [...new Set(walkerOut.map((o) => (o.line.match(/\(key ([0-9a-f]{16})\.\.\.\)/) || [])[1]).filter(Boolean))];
  try {
    fs.copyFileSync(LOG, path.join(out, "game.log"));
  } catch {}
  if (relay) {
    try {
      fs.copyFileSync(relay.logPath, path.join(out, "relay.log"));
    } catch {}
  }
  save();
  killAll();
  await sleep(2000);
  const pass = printHouseholdVerdict("RESULT: ", manifest, out);
  if (!pass) {
    console.log("What to do:");
    console.log("  1. read the first FAIL line above and the step log above it: each says what it saw");
    console.log(`  2. walker.log holds every line Ada printed (what the relay and the game sent her), relay.log its "Game:" lines`);
    console.log("  3. manifest.json keeps the game's household block at each step as it reported it (household-judge.js PROBE reads it)");
    console.log(`  4. re-judge without booting: node scripts/verify-copresence.js --dry-verdict ${rel(path.join(out, "manifest.json"))}`);
    console.log("");
  }
  return pass;
}

async function mainHousehold() {
  const cleanups = [];
  process.on("exit", () => {
    for (const k of cleanups) k();
  });
  for (const [sig, code] of [["SIGINT", 130], ["SIGTERM", 143], ["SIGBREAK", 149], ["SIGHUP", 129]]) {
    process.on(sig, () => process.exit(code));
  }
  log("── --household, household permits ──");
  // The walk into her home ends at HOUSE_INSIDE, in a homestead's great room (2026-11-14): the walk
  // stops at furniture, so a piece moved onto that spot refuses here, named, before the two boots.
  {
    const rd = (...p) => fs.readFileSync(path.join(REPO, ...p), "utf8");
    const body = readBody(rd("crates", "humanity-ship", "src", "wall_collision.rs"));
    const furniture = HF.footprints(HF.readShippedHome(REPO));
    const floor = HOUSE_INSIDE.local[1] - (Number.isFinite(body.eye_m) ? body.eye_m : 1.7);
    const near = furnitureNearTargets([{ what: "the walk into her home's end (HOUSE_INSIDE)", at: [HOUSE_INSIDE.local[0], HOUSE_INSIDE.local[2]], floor }], furniture, body);
    if (near.length) refuse(["REFUSED: furniture stands where a walk ends (scripts/lib/copresence-judge.js furnitureNearTargets):", ...near.map((p) => `  - ${p}`), "Move the piece (data/machines/home.ron) or the target. Nothing was booted."]);
  }
  const ok = await runHouseholdOnce(stamp, cleanups);
  process.exit(ok ? 0 : 2);
}

// ── WHERE YOU LIVE, FRESH ON A SERVER (--starts, `just verify-starts`; ship homes increment 6) ───
//
// docs/design/ship-homes-increment-6-plan.md section 6, step by step; judged by
// scripts/lib/starts-judge.js (its header lists every check and what each record is). ONE game and
// ONE scripted walker, TestBotCabin, on a throwaway relay; never beside another rig or the
// operator's game (the machine guard at the top refuses it).
//
// WHAT THE GAME MUST PROVIDE (increment 6 lane 2B, src/engine/ipc.rs), all of it read here:
//   showcase verbs  {"choose_start":"cabin"}  a server card's Choose (save_slot::choose_on_server)
//                   {"pairing":"home"|"server"}  the picker's Enter (save_slot::enter_pairing)
//                   {"meal":"1"} {"water":"1"}   the serving counter's two buttons (mess_hall.rs)
//                   {"stock":"1"}               the recipe book's Dev stock (increment 5)
//                   {"page":"play"|"none"}      open a page (5b), for the opening's first step
//                   Each home verb's result is the probe's `home_session.last_verb`, and only the
//                   LAST is kept, so the rig sends `choose_start` and `pairing` as two requests.
//   the probe's     home_session (ipc.rs home_session_core): which save is live, its start, the
//   done JSON       home it built, the backpack, skills, quests, look, vitals, the
//                   counter's sentence, the fleet ledger's meals, the server's game_home answer,
//                   both save files on disk, and last_verb; beside game_joined, welcomed,
//                   last_welcome, home_plot, moves and camera_end, which the other modes read too.
// AND THE RELAY: "Game: home chosen (cabin)" in its log, never with a key.

/** The scripted walker: it joins asking for a cabin (the first cabin plot), and later walks from
 *  its door to the mess hall's counter and takes a meal there. Its own forwarded address, so its
 *  sign-up counts against an address of its own (the relay signs up at most five new accounts an
 *  hour from one), as the --plots guest leg's households do. */
const STARTS_WALKER = { name: "TestBotCabin", seed: "verify-copresence-starts-cabin" };
const STARTS_WALKER_ADDR = "10.78.0.1";
/** The game's own names, as the autopilot signs it in. */
const STARTS_GAME_NAME = "CopresenceStarts";
/** How far east of the game's place at the counter the walker stands, metres: beside it, both in
 *  reach of the food store (second-player.js INTERACT_REACH_M). */
const STARTS_WALKER_EAST_M = 1.2;
/** The game's walking pace through the cabin's 0.9 m door, the hall and the corridors, metres a
 *  second: a brisk walk, so each frame's stride (at most 0.1 s of it, engine/move_check.rs) stays
 *  well inside the door's clearance either side of the player. */
const STARTS_WALK_MPS = 3;
/** How long the rig waits for a verb's answer from the game or the relay, ms. */
const STARTS_ANSWER_MS = 20000;
/** How long a save swap and the join after it may take, ms (the swap writes one save, reads or
 *  makes another and rebuilds the home; the join then waits for the relay's welcome). */
const STARTS_SWAP_MS = 120000;

/** The evidence of a --starts run in its folder (what its manifest names): the relay's log, read for
 *  the judge. A missing one is left out (the judge fails its checks as not recorded). */
function startsEvidence(m, dir) {
  let relayLog = null;
  try {
    relayLog = fs.readFileSync(path.join(dir, "relay.log"), "utf8");
  } catch {}
  return { relayLog };
}

/** Print a --starts run's verdict (the judge over its folder's evidence). Used live and by
 *  --dry-verdict. Returns true when every check passed. */
function printStartsVerdict(prefix, m, dir) {
  const { checks, pass } = SJ.judgeStarts(m, startsEvidence(m, dir));
  console.log("");
  console.log("-".repeat(72));
  console.log("--starts, where you live: fresh on a server, the mess hall, home again");
  for (const c of checks) console.log(`${c.ok ? "PASS" : "FAIL"}  ${pad(c.id, 23)} ${c.detail}`);
  console.log("-".repeat(72));
  if (m.other_build) console.log(otherBuildNotice(m.other_build));
  if (pass) console.log(`${prefix}PASS  ${checks.length}/${checks.length} starts checks passed`);
  else {
    const failed = checks.filter((c) => !c.ok).map((c) => c.id);
    console.log(`${prefix}FAIL  ${checks.length - failed.length}/${checks.length} passed; failed: ${failed.join(", ")}`);
  }
  console.log(`        evidence ${rel(dir)}`);
  console.log("-".repeat(72));
  console.log("");
  return pass;
}

/** Forget the sandbox game's own home save (saves/offline_home.json), so the run's boot is a new
 *  player's own home, the default start on the default plot, whatever an earlier run left there:
 *  this run keeps progress between worlds (fresh_world_each_launch false), so a save left over
 *  would be loaded. The rig sandbox's only; never anyone's own. */
function forgetSandboxOwnHome() {
  const f = path.join(RIG, "saves", "offline_home.json");
  if (!fs.existsSync(f)) return;
  try {
    fs.unlinkSync(f);
    log("     forgot the sandbox game's own home save from an earlier run");
  } catch (e) {
    log(`     could not remove the sandbox's own home save (${e.message}); left as it is`);
  }
}

/** Pair the sandbox's game with its own home ("home:", the fresh home of the new-home row), so it
 *  boots there alone: solo, out of the shared world (config.rs `apply_to_gui_state`), its own home's
 *  save the live one (save_slot::boot_slot). Written before spawnGame, whose pin (rig-gameplay.js)
 *  leaves a home pairing as it is. */
function pairSandboxWithHome() {
  const f = path.join(RIG, "config.json");
  let cfg = {};
  try {
    if (fs.existsSync(f)) cfg = JSON.parse(fs.readFileSync(f, "utf8"));
  } catch (e) {
    log(`     the sandbox's config.json did not parse (${e.message}); starting it over with only the pairing`);
    cfg = {};
  }
  cfg.last_world = "home:";
  // No character to load by name over it (config.rs `default_character`, what Play repeats).
  cfg.default_character = "";
  fs.writeFileSync(f, JSON.stringify(cfg, null, 2));
}

/** The one --starts run. Returns true when every check passed. */
async function runStartsOnce(runStamp, cleanups) {
  setupRig();
  forgetSandboxPlots();
  forgetSandboxOwnHome();
  pairSandboxWithHome();
  const out = path.join(RIG, "runs", `${runStamp}-starts`);
  fs.mkdirSync(out, { recursive: true });
  // The tree's data the run plans on and is judged against (checked readable before booting).
  const data = SJ.readTreeData(REPO);
  const chosen = data.starts[data.chosen];
  const opening = data.opening;
  const manifest = {
    kind: "verify-copresence-starts",
    stamp: runStamp,
    exe: EXE,
    binary: bootRecord(fresh, RIG_EXE),
    ...(OTHER_BUILD ? { other_build: OTHER_BUILD } : {}),
    rig: RIG,
    relay: null,
    data,
    offline: null,
    walker: null,
    choose: null,
    server: null,
    walk: null,
    meal: null,
    meal_again: null,
    water: null,
    walker_meal: null,
    opening: null,
    home_again: null,
    server_again: null,
    // Every walk of the game (the one to the mess hall), as the other modes keep them.
    walks: [],
    turns: [],
    steps: [],
    steps_ok: {},
    panics: 0,
  };
  const save = () => fs.writeFileSync(path.join(out, "manifest.json"), JSON.stringify(manifest, null, 2));
  const step = (id, ok, detail) => {
    manifest.steps.push({ id, ok, detail });
    save();
    log(`${ok ? "ok  " : "FAIL"} ${pad(id, 12)} ${detail}`);
    return ok;
  };
  let relay = null;
  let gamePid = null;
  let game = null;
  // The walker, and every line it prints (the walker pool, makeWalkerPool): the relay is up first.
  const pool = makeWalkerPool(() => relay.url);
  let killed = false;
  const killGame = () => {
    if (gamePid) {
      if (game) game.expectExit(); // our own stop: not a hand-off to look for
      try {
        PLAT.killTree(gamePid, { force: true });
      } catch {}
    }
    killRigProcesses();
  };
  const killAll = () => {
    if (killed) return;
    killed = true;
    pool.killBuilders();
    killGame();
    if (relay) {
      relay.kill();
      relay.removeDir();
    }
  };
  cleanups.push(killAll);
  const watchdog = setTimeout(() => {
    log(`TIMEOUT after ${TIMEOUT_MS / 60000} min; killing everything`);
    manifest.steps.push({ id: "timeout", ok: false, detail: `run exceeded ${TIMEOUT_MS / 60000} min` });
    manifest.panics = panicCount();

    manifest.low_impact = RN.recordFromRig(BOOT_PLAN, RIG);

    for (const l of RN.verdictLines(manifest.low_impact)) log(l);
    save();
    killAll();
    printStartsVerdict("RESULT: ", manifest, out);
    process.exit(2);
  }, TIMEOUT_MS);
  const { walkerOut, waitFor, linesOf, joinBuilder, builderRecord, tell, stopBuilders } = pool;

  const showcase = async (body) => {
    req("showcase_request.json", body);
    // The game deletes the request when it takes it (engine/ipc.rs poll_showcase_request).
    for (const t0 = Date.now(); Date.now() - t0 < 10000 && fs.existsSync(path.join(DEBUG, "showcase_request.json")); ) await sleep(100);
  };
  const until = async (ok, ms) => {
    let p = null;
    for (const t0 = Date.now(); Date.now() - t0 < ms; ) {
      p = await probe();
      if (p && ok(p)) return p;
      await sleep(500);
    }
    return p;
  };
  const camOf = (p) => (p && p.camera_end ? p.camera_end.pos : null);
  const gap3 = (a, b) => (Array.isArray(a) && Array.isArray(b) ? Math.hypot(...[0, 1, 2].map((k) => Number(a[k]) - Number(b[k]))) : Infinity);
  /** The probe's home_session block (lane 2B), or null from a build without it. */
  const hsOf = (p) => (p && p.home_session && typeof p.home_session === "object" ? p.home_session : null);
  /** The last home verb the game carried out, as the probe says. */
  const lastVerb = (p) => (hsOf(p) && hsOf(p).last_verb) || null;
  /** The game's corrections so far (the probe's moves.count), or null. */
  const movesOf = (p) => (p && p.moves && Number.isFinite(Number(p.moves.count)) ? Number(p.moves.count) : null);
  /** The live save swapped to `slot` and, for a server's, the game in its world with the welcome
   *  come: { joined, welcomed, copresence }. */
  const settled = (slot) => (p) => {
    const s = hsOf(p);
    if (!s || s.slot !== slot) return false;
    return slot === "server" ? !!(p.game_joined && p.welcomed && p.copresence_active) : p.game_joined === false;
  };
  /** Walk the game to `p` (the showcase `walk_to` verb at STARTS_WALK_MPS), ending facing yaw and
   *  pitch (a `yaw` of null: the way this walk goes), and wait until it arrives. Recorded for the
   *  manifest's walks. Returns whether it arrived. */
  const walkGame = async (p, yaw, pitch, label) => {
    const from = await probe();
    const here = camOf(from) || p;
    const far = gap3(p, here);
    const endYaw = yaw === null ? walkYaw(here, p, from && from.camera_end ? from.camera_end.yaw : 0) : yaw;
    await showcase({ walk_to: `${p.join(",")},${endYaw},${pitch},${STARTS_WALK_MPS}` });
    const at = (pr) => pr && pr.moves && pr.moves.walking === false && pr.camera_end && gap3(pr.camera_end.pos, p) < 0.05;
    const pr = await until(at, Math.ceil((far / STARTS_WALK_MPS) * 1000) + 15000);
    const ok = !!at(pr);
    const stopped = camOf(pr);
    manifest.walks.push({ label, to: p, at: stopped, ok });
    if (!ok) step(`${label}_walk`, false, `the walk to ${fmt(p)} never arrived: the camera stopped at ${stopped ? fmt(stopped) : "(unknown)"}`);
    return ok;
  };
  /** Walk the game through `points` in order, facing each leg, turning to yaw and pitch only at the
   *  last (`routeFacings`, BUG-165). True when every walk arrived. */
  const walkRoute = async (points, yaw, pitch, label) => {
    const facings = routeFacings(points.length, yaw, pitch);
    for (const [i, p] of points.entries()) {
      if (!(await walkGame(p, facings[i].yaw, facings[i].pitch, label))) return false;
    }
    return true;
  };
  /** Stop scripted player `b` the way Ctrl+C does (game_leave, then close), and wait for it. */
  const stopOne = async (b) => {
    if (b.child.exitCode !== null) return true;
    try {
      b.child.stdin.write("stop\n");
    } catch {}
    const code = await Promise.race([b.exit, sleep(10000).then(() => "still running")]);
    if (code === "still running") {
      try {
        PLAT.killTree(b.child.pid, { force: true });
      } catch {}
      return false;
    }
    return true;
  };
  /** Every position the walker logged the relay passing on for another player since walkerOut
   *  index `from` (the game is the only other player in this run). */
  const sawRe = /saw entity (\d+) at \(([-\d.]+), ([-\d.]+), ([-\d.]+)\)/;
  const seenSince = (from, notEntity) =>
    walkerOut
      .slice(from)
      .map((o) => o.line.match(sawRe))
      .filter((x) => x && Number(x[1]) !== notEntity)
      .map((x) => [Number(x[2]), Number(x[3]), Number(x[4])]);

  try {
    // ── 1. SETUP: the relay (the tree's data/ mirrored, loopback only), then the game, paired
    // with its own home (pairSandboxWithHome) and keeping its progress between worlds
    // (fresh_world_each_launch false: going home must find what it left there, not the default
    // home built again).
    relay = await TR.startRelay({
      sourceExe: EXE,
      // Its copy must be the bytes the gate judged, like the rig's (BUG-133).
      expectSha256: fresh.result && fresh.result.exe_sha256,
      prefix: "verify-copresence-relay-",
      config: { server_name: "verify-copresence starts relay" },
      env: { PUBLIC_HOSTS: OUTSIDE_HOST },
    });
    manifest.relay = { url: relay.httpUrl, pid: relay.pid, dir: relay.dir, health: relay.health, listening: relay.listening.map((x) => x.line) };
    manifest.steps_ok.relay = relay.health
      ? { ok: true, detail: `${relay.httpUrl} answered /health (pid ${relay.pid}); ${loopbackNote(relay)}` }
      : { ok: false, detail: `${relay.httpUrl} never answered /health: ${relay.logText().slice(-400)}` };
    step("relay", manifest.steps_ok.relay.ok, manifest.steps_ok.relay.detail);
    if (!relay.health) throw new Error("the throwaway relay did not come up");
    game = GL.spawnGame(RIG_EXE, [], {
      fresh,
      rigName: "verify-copresence", lowImpact: BOOT_PLAN.lowImpact,
      log,
      cwd: RIG,
      detached: true,
      stdio: "ignore",
      env: gameEnv(),
      gameplay: { server_url: relay.httpUrl, fresh_world_each_launch: false },
    });
    gamePid = game.child.pid;
    fs.writeFileSync(path.join(RIG, "probe_pid.txt"), String(gamePid));
    game.child.unref();
    step("launch", true, `game pid ${gamePid} from ${rel(RIG_EXE)} (background, no focus), paired with its own home`);
    await waitBoot(180000, game);
    step("boot", true, "booted (game.log: cloud noise volumes generated, no PANIC)");
    // The autopilot makes the identity, connects to the relay and enters the world: with the home
    // pairing the world is its own home, and nothing joins the server's.
    clearDone("autopilot_done.json");
    req("autopilot_request.json", { server_url: relay.httpUrl, user_name: STARTS_GAME_NAME, character_name: STARTS_GAME_NAME });
    const ap = await waitFile("autopilot_done.json", 300000);
    if (!ap || ap.ok !== true) throw new Error(`the autopilot did not run: ${ap ? ap.error || JSON.stringify(ap) : "no answer in 300 s"}`);
    step("autopilot", true, `entering its own home, connected to ${ap.server_url}`);
    // In its own home, with the socket identified (a server card's Choose needs it).
    const p1 = await until((p) => p.ok && p.world_loaded && p.ws_identified && !!hsOf(p), 120000);
    const homeUp = !!(p1 && p1.ok && p1.world_loaded && p1.ws_identified && hsOf(p1));
    manifest.steps_ok.home = {
      ok: homeUp,
      detail: p1 ? `world_loaded=${p1.world_loaded} ws_identified=${p1.ws_identified} game_joined=${p1.game_joined} home_session=${hsOf(p1) ? "reported" : "NOT REPORTED (a build without lane 2B's probe?)"}` : "the recorder never answered",
    };
    step("home", homeUp, manifest.steps_ok.home.detail);
    if (!homeUp) throw new Error("the game never stood in its own home, connected");
    // A brand-new identity every run (BUG-316, forgetSandboxIdentity), connected: it is asked its
    // privacy level here, in its own home. Answered as a person would, and checked gone.
    await sleep(1500);
    manifest.steps_ok.view = await clearFirstRunWindows({ mustAsk: true });
    step("view", manifest.steps_ok.view.ok, manifest.steps_ok.view.detail);

    // ── 2. MARKED OFFLINE: the Dev stock fills the backpack; what it holds then is OFFLINE_MARK.
    await sleep(1500);
    const p2 = await probe();
    manifest.offline = { session: hsOf(p2), joined: p2 ? p2.game_joined : null, ws_identified: p2 ? p2.ws_identified : null, before: hsOf(p2) ? hsOf(p2).backpack : null, mark: null };
    save();
    await showcase({ stock: "1" });
    // Until the backpack has changed and reads the same twice running (the stock lands on a later
    // frame, and what does not fit goes to storage).
    let prev = null;
    let marked = null;
    for (const t0 = Date.now(); Date.now() - t0 < 15000; ) {
      const p = await probe();
      const b = hsOf(p) ? hsOf(p).backpack : null;
      if (b && !SJ.bagEqual(b, manifest.offline.before) && prev && SJ.bagEqual(b, prev)) {
        marked = p;
        break;
      }
      prev = b;
      await sleep(700);
    }
    manifest.offline.mark = marked ? hsOf(marked).backpack : null;
    manifest.offline.mark_session = hsOf(marked);
    const offS = manifest.offline.session;
    step(
      "offline",
      !!marked,
      `${offS ? `the live save ${offS.slot}, a ${offS.start} on ${offS.home ? offS.home.plot : "?"}` : "no home session"}, joined ${manifest.offline.joined}; ` +
        (marked ? `OFFLINE_MARK: ${Object.keys(manifest.offline.mark).length} item kinds after the stock` : "the stock never changed the backpack (the Dev mode's cheats off?)"),
    );

    // The ship's places and doors, from the game's own corridor geometry (crates/humanity-ship/src/door_points.rs).
    const dp = await doorPointsOf();
    if (!dp || dp.ok !== true) throw new Error(`the game reported no door points: ${JSON.stringify(dp)}`);
    manifest.door_points = dp;

    // ── 3. THE WALKER joins asking for a cabin, then asks where it lives.
    const W = await joinBuilder({ ...STARTS_WALKER, extra: ["--start", data.chosen, "--forwarded-for", STARTS_WALKER_ADDR, "--as-host", OUTSIDE_HOST] });
    const plotLine = linesOf(W, W.from).map((l) => l.match(/home_plot (\{.*\})/)).find(Boolean);
    let homePlot = null;
    try {
      homePlot = plotLine ? JSON.parse(plotLine[1]) : null;
    } catch {}
    manifest.walker = { ...builderRecord(W), home_plot: homePlot, home_line: null };
    step("walker", !!W.plot, `${W.name} in the world as entity ${W.id} at ${fmt(W.start)}, asking for a ${data.chosen}: given ${homePlot ? `${homePlot.id} (${homePlot.kind}, start ${homePlot.start})` : "no plot"}`);
    const asked = await tell(W, "home", SP.HOME_RE, 8000);
    manifest.walker.home_line = asked.hit ? asked.hit.line : null;
    step("walker_home", !!asked.hit, asked.hit ? asked.hit.line : `no answer: ${asked.error}`);
    save();

    // ── 4. THE GAME CHOOSES A CABIN on the server (a server card's Choose), then pairs with the
    // server (the picker's Enter). Two requests: the probe keeps only the last verb.
    await showcase({ choose_start: data.chosen });
    const pc = await until((p) => {
      const v = lastVerb(p);
      const a = hsOf(p) && hsOf(p).answer;
      return !!v && v.verb === "choose_start" && (v.ok === false || (!!a && (a.chose === true || !!a.refused)));
    }, STARTS_ANSWER_MS);
    const answer = hsOf(pc) ? hsOf(pc).answer : null;
    manifest.choose = { verb: lastVerb(pc), answer };
    step("choose", !!(answer && answer.chose === true), `the game's Choose said ${JSON.stringify(lastVerb(pc))}; the server answered ${answer ? JSON.stringify({ plot: answer.plot, chose: answer.chose, refused: answer.refused, message: answer.message }) : "nothing"}`);
    // The look the character wears right before the swap: what must cross into the server's world.
    const pl = await probe();
    manifest.offline.look = hsOf(pl) ? hsOf(pl).look : null;
    save();
    await showcase({ pairing: "server" });
    const ps = await until(settled("server"), STARTS_SWAP_MS);
    await sleep(2000);
    const ps2 = await probe();
    manifest.server = {
      verb: lastVerb(ps),
      session: hsOf(ps2),
      joined: !!(ps2 && ps2.game_joined && ps2.copresence_active),
      welcomed: ps2 ? ps2.welcomed : null,
      last_welcome: ps2 ? ps2.last_welcome : null,
      home_plot: ps2 ? ps2.home_plot : null,
      camera: camOf(ps2),
    };
    const sS = manifest.server.session;
    manifest.steps_ok.joined = {
      ok: !!(settled("server")(ps) && manifest.server.joined),
      detail: `pairing said ${JSON.stringify(manifest.server.verb)}; the live save ${sS ? sS.slot : "?"}, a ${sS ? sS.start : "?"} on ${sS && sS.home ? sS.home.plot : "?"}; joined ${manifest.server.joined}, the welcome ${JSON.stringify(manifest.server.last_welcome)}`,
    };
    step("server", manifest.steps_ok.joined.ok, manifest.steps_ok.joined.detail);
    save();
    if (!manifest.steps_ok.joined.ok) throw new Error("the game never stood in the server's world on its server save");

    // ── 6. TO THE MESS HALL. The opening's first step first: the vitals on screen (Play >
    // Status), as a player checks them. Then through the doors to stand in front of the counter.
    await showcase({ page: "play" });
    await sleep(2500);
    const pv = await probe();
    await showcase({ page: "none" });
    await sleep(1000);
    const vitalsStep = opening ? SJ.stepOf(hsOf(pv), opening.quest) : null;
    const dp2 = await doorPointsOf();
    if (!dp2 || dp2.ok !== true) throw new Error(`the game reported no door points on the server: ${JSON.stringify(dp2)}`);
    const gamePlot = sS && sS.home ? sS.home.plot : null;
    const gPlace = dp2.places.find((p) => p.id === `plot:${gamePlot}`);
    if (!gPlace || !gPlace.door) throw new Error(`the game's plot ${gamePlot} is not in its door points`);
    const counter = data.counter;
    const stand = counter.stand;
    const faceYaw = walkYaw(stand, counter.centre, 0);
    const route = doorRoute(dp2, gPlace.door, stand, MEET_STEP_M);
    if (route.error) throw new Error(`no route from ${gPlace.id} to the counter: ${route.error}`);
    const gameSteps = [gPlace.door, ...route.points];
    const pw0 = await probe();
    const markWalk = walkerOut.length;
    const arrived = await walkRoute(gameSteps, faceYaw, -0.05, "to_mess_hall");
    await sleep(2500);
    const pw1 = await probe();
    manifest.walk = {
      from: gPlace.door,
      stand,
      steps: gameSteps,
      doors: route.doors,
      arrived,
      at: camOf(pw1),
      relayed: seenSince(markWalk, W.id),
      corrections_before: movesOf(pw0),
      corrections_after: movesOf(pw1),
      vitals_step: vitalsStep,
      quest_step: opening ? SJ.stepOf(hsOf(pw1), opening.quest) : null,
    };
    step(
      "walk",
      arrived,
      `through ${route.doors.join(", ")} in ${gameSteps.length} steps to ${fmt(stand)}: ${arrived ? "arrived" : "did NOT arrive"} at ${camOf(pw1) ? fmt(camOf(pw1)) : "?"}; ` +
        `the walker saw ${manifest.walk.relayed.length} position(s); the opening at step ${vitalsStep} after Inventory > Status, ${manifest.walk.quest_step} after the walk`,
    );
    save();

    // ── 7. EATS AND DRINKS at the counter: a meal from the server (eaten, a fleet ledger line), a
    // second refused for now, and the empty bottles filled.
    {
      const pb = await probe();
      const before = { backpack: hsOf(pb) ? hsOf(pb).backpack : null, vitals: hsOf(pb) ? hsOf(pb).vitals : null };
      await showcase({ meal: "1" });
      // The server's answer (the counter's sentence changes from the asking one) ...
      await until((p) => {
        const v = lastVerb(p);
        const s = hsOf(p);
        return !!v && v.verb === "meal" && !!s && typeof s.counter === "string" && s.counter !== v.said;
      }, STARTS_ANSWER_MS);
      // ... then the meal eaten and the ledger with its new line (fetched after the answer).
      const pa = await until((p) => {
        const s = hsOf(p);
        return !!s && SJ.usedMeals(s.fleet_meals) >= 1 && !(Number(s.backpack && s.backpack[data.meal_good]) > 0);
      }, 10000);
      await sleep(1500);
      const pa2 = await probe();
      const s = hsOf(pa2);
      manifest.meal = {
        verb: lastVerb(pa) || lastVerb(pa2),
        before,
        after: s ? { backpack: s.backpack, vitals: s.vitals, counter: s.counter, fleet_meals: s.fleet_meals } : null,
      };
      step("meal", !!s && s.counter === SJ.SENTENCES.eaten, `the counter said ${JSON.stringify(s && s.counter)}; the ledger's meals ${JSON.stringify(s && s.fleet_meals)}; food ${before.vitals ? before.vitals.satiation : "?"} -> ${s && s.vitals ? s.vitals.satiation : "?"}`);
      save();
    }
    {
      const eatenSaid = manifest.meal && manifest.meal.after ? manifest.meal.after.counter : null;
      await sleep(1500);
      await showcase({ meal: "1" });
      // Until the counter says something other than the first meal's words and the asking ones.
      const pr = await until((p) => {
        const s = hsOf(p);
        return !!s && typeof s.counter === "string" && s.counter !== eatenSaid && s.counter !== SJ.SENTENCES.asked;
      }, STARTS_ANSWER_MS);
      const s = hsOf(pr);
      manifest.meal_again = s ? { verb: lastVerb(pr), counter: s.counter, backpack: s.backpack, fleet_meals: s.fleet_meals, vitals: s.vitals } : null;
      step("meal_again", !!s && SJ.SENTENCES.not_yet_re.test(String(s.counter)), `asked again: ${JSON.stringify(s && s.counter)}`);
      save();
    }
    {
      const pb = await probe();
      const before = { backpack: hsOf(pb) ? hsOf(pb).backpack : null };
      await showcase({ water: "1" });
      const pr = await until((p) => {
        const v = lastVerb(p);
        return !!v && v.verb === "water";
      }, STARTS_ANSWER_MS);
      await sleep(1000);
      const pr2 = await probe();
      manifest.water = { verb: lastVerb(pr), before, after: { backpack: hsOf(pr2) ? hsOf(pr2).backpack : null } };
      step("water", !!lastVerb(pr), `the counter said ${JSON.stringify(lastVerb(pr) && lastVerb(pr).said)}`);
      save();
    }

    // ── 8. THE OPENING FOLLOWS: its walk and its meal done.
    {
      const po = await probe();
      manifest.opening = { session: hsOf(po) };
      step("opening", true, `the quests now: ${JSON.stringify(hsOf(po) && hsOf(po).quests)}`);
      save();
    }

    // ── The walker walks to the counter too, and takes a meal: it steps out (cleanly) and comes
    // back at its own door with a route through its hall, First Street and the Commons.
    {
      const left = await stopOne(W);
      step("walker_out", left, left ? `${W.name} stepped out of the shared world (game_leave)` : `${W.name} did not stop when asked; it was killed`);
      await sleep(1500);
      const wPlace = dp2.places.find((p) => p.id === `plot:${W.plot}`);
      if (!wPlace || !wPlace.door || !wPlace.door_local) throw new Error(`the walker's plot ${W.plot} is not in the door points`);
      const wStand = [stand[0] + STARTS_WALKER_EAST_M, stand[1], stand[2]];
      const wRoute = doorRoute(dp2, wPlace.door, wStand);
      if (wRoute.error) throw new Error(`no route for the walker: ${wRoute.error}`);
      const routeArg = wRoute.waypoints.slice(0, -1); // the counter's place is where its path stands
      const routeLen = [wPlace.door, ...wRoute.waypoints].slice(1).reduce((a, p, i, all) => a + gap3(p, i ? all[i - 1] : wPlace.door), 0);
      const W2 = await joinBuilder({
        ...STARTS_WALKER,
        extra: [
          "--start", data.chosen,
          "--forwarded-for", STARTS_WALKER_ADDR,
          "--as-host", OUTSIDE_HOST,
          "--center", wStand.join(","),
          "--route", routeArg.map((p) => p.join(",")).join(";"),
          "--route-speed", String(MEET_ROUTE_SPEED),
          "--home-spawn", wPlace.door_local.join(","),
        ],
      });
      const reached = await waitFor(W2, /on the path at/, W2.from, (routeLen / MEET_ROUTE_SPEED + 30) * 1000);
      const ate = reached ? await tell(W2, "take-meal", /meal (taken|refused): /, 10000) : null;
      manifest.walker_meal = {
        rejoined: builderRecord(W2),
        route: [wPlace.door, ...wRoute.waypoints],
        route_m: Number(routeLen.toFixed(1)),
        arrived: !!reached,
        line: ate && ate.hit ? ate.hit.line : null,
        error: ate ? ate.error || null : "the walker never reached its place at the counter",
      };
      step("walker_meal", !!(ate && ate.hit), `${W2.name} walked ${routeLen.toFixed(1)} m through ${wRoute.doors.join(", ")}: ${reached ? "arrived" : "did NOT arrive"}; ${ate && ate.hit ? ate.hit.line : manifest.walker_meal.error}`);
      save();
    }

    // ── 9. HOME AGAIN: the picker's Enter on its own home.
    {
      await showcase({ pairing: "home" });
      const ph = await until(settled("offline"), STARTS_SWAP_MS);
      await sleep(2000);
      const ph2 = await probe();
      manifest.home_again = { verb: lastVerb(ph), session: hsOf(ph2), joined: ph2 ? ph2.game_joined : null, home_plot: ph2 ? ph2.home_plot : null };
      const s = hsOf(ph2);
      step("home_again", !!settled("offline")(ph2), `pairing said ${JSON.stringify(lastVerb(ph))}; the live save ${s ? s.slot : "?"}, a ${s ? s.start : "?"} on ${s && s.home ? s.home.plot : "?"}; joined ${manifest.home_again.joined}; the server's save ${s && s.server_save ? (s.server_save.exists ? "on disk" : "NOT on disk") : "not reported"}`);
      save();
    }

    // ── 10. BACK TO THE SERVER: its cabin save, its plot remembered.
    {
      await showcase({ pairing: "server" });
      const pr = await until(settled("server"), STARTS_SWAP_MS);
      await sleep(2000);
      const pr2 = await probe();
      manifest.server_again = {
        verb: lastVerb(pr),
        session: hsOf(pr2),
        joined: !!(pr2 && pr2.game_joined && pr2.copresence_active),
        last_welcome: pr2 ? pr2.last_welcome : null,
        home_plot: pr2 ? pr2.home_plot : null,
        camera: camOf(pr2),
      };
      const s = hsOf(pr2);
      step("server_again", !!settled("server")(pr2), `the live save ${s ? s.slot : "?"}, a ${s ? s.start : "?"} on ${s && s.home ? s.home.plot : "?"}; joined ${manifest.server_again.joined}, the welcome ${JSON.stringify(manifest.server_again.last_welcome)}`);
      save();
    }

    // ── 11. Every correction the game took this run (none may be).
    const pEnd = await probe();
    manifest.corrections_game = movesOf(pEnd);
  } catch (e) {
    manifest.steps.push({ id: "abort", ok: false, detail: String(e.message || e) });
    log(`ABORT ${e.message || e}`);
  }
  clearTimeout(watchdog);
  manifest.panics = panicCount();

  manifest.low_impact = RN.recordFromRig(BOOT_PLAN, RIG);

  for (const l of RN.verdictLines(manifest.low_impact)) log(l);
  // BUILT-IN DATA (BUG-133), as every rig: the game's game.log and the relay's log.
  manifest.builtin_data = [
    ...GL.builtinDataLines(fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8") : ""),
    ...(relay ? GL.builtinDataLines(relay.logText()).map((l) => `relay: ${l}`) : []),
  ];
  await stopBuilders();
  fs.writeFileSync(path.join(out, "walker.log"), walkerOut.map((o) => `${o.at_s.toFixed(2)}s [${o.who}] ${o.line}`).join("\n") + "\n");
  // Every correction the walker took (none may be: it stands, and walks at a walking pace).
  manifest.walker_corrections = walkerOut.filter((o) => CORRECTED_RE.test(o.line)).map((o) => `[${o.who}] ${o.line}`);
  manifest.walker_keys = [...new Set(walkerOut.map((o) => (o.line.match(/\(key ([0-9a-f]{16})\.\.\.\)/) || [])[1]).filter(Boolean))];
  try {
    fs.copyFileSync(LOG, path.join(out, "game.log"));
  } catch {}
  if (relay) {
    try {
      fs.copyFileSync(relay.logPath, path.join(out, "relay.log"));
    } catch {}
  }
  save();
  killAll();
  await sleep(2000);
  const pass = printStartsVerdict("RESULT: ", manifest, out);
  if (!pass) {
    console.log("What to do:");
    console.log("  1. read the first FAIL line above and the step log above it: each says what it saw");
    console.log(`  2. walker.log holds every line TestBotCabin printed (what the relay told it), relay.log its "Game:" lines`);
    console.log("  3. manifest.json keeps the game's home_session at each step as it reported it, and the tree's data it was judged against");
    console.log(`  4. re-judge without booting: node scripts/verify-copresence.js --dry-verdict ${rel(path.join(out, "manifest.json"))}`);
    console.log("");
  }
  return pass;
}

async function mainStarts() {
  const cleanups = [];
  process.on("exit", () => {
    for (const k of cleanups) k();
  });
  for (const [sig, code] of [["SIGINT", 130], ["SIGTERM", 143], ["SIGBREAK", 149], ["SIGHUP", 129]]) {
    process.on(sig, () => process.exit(code));
  }
  log("── --starts, where you live: fresh on a server, the mess hall, home again ──");
  const ok = await runStartsOnce(stamp, cleanups);
  process.exit(ok ? 0 : 2);
}

// ── WHO MAY COME IN (--open-house, `just verify-open-house`; docs/design/who-may-come-in.md) ─────
//
// ONE game and ONE scripted neighbour, Ada, on a throwaway relay. Judged by scripts/lib/open-house-judge.js
// (its header lists every check):
//   1  Ada joins and gets a home, the game joins and gets its own; every home starts shut
//   2  the game walks in at Ada's gate and stops there
//   3  the game and Ada open their homes to everybody (`open-home everybody`), and Ada shows as her own rooms what the
//      server shows her of the game's (`copy-home`); the game photographs her gate with the sign, waits until her
//      rooms stand, then walks through the gate, up the front walk and through the front door, and photographs the room
//   4  Ada shuts it again; the game stays where it stands, and is put on the street a minute later
// The walks at her gate and in her home go at HOUSE_DOOR_MPS, for the reason --household's do.

const OPEN_ADA = { name: "TestBotAda", seed: "verify-copresence-open-house-ada" };
const OPEN_GAME_NAME = "CopresenceVisitor";
/** How fast the game walks through the gardens, metres a second: a brisk walk. */
const OPEN_GARDEN_MPS = 2;
/** From how far before the shut front door it is photographed, metres: near enough that a knock is offered. */
const OPEN_DOOR_SHOT_M = 2.5;
/** From how far along the street the gate and its sign are photographed, metres. */
const OPEN_GATE_SHOT_M = 4;
/** How long the rig watches for the end of the visit, ms (the server gives a minute). */
const OPEN_LEAVE_WATCH_MS = 85000;
/** How long the game's home may take to reach the server once it is open, and Ada's rooms to stand in the game, ms: a home with nothing to
 *  show is asked about again a minute later (engine/shown_home.rs ASK_AGAIN). */
const OPEN_COPY_MS = 60000;
const OPEN_ROOMS_MS = 90000;

/** Print an --open-house run's verdict. Used live and by --dry-verdict. True when every check passed. */
function printOpenHouseVerdict(prefix, m, dir) {
  let relayLog = null;
  try {
    relayLog = fs.readFileSync(path.join(dir, "relay.log"), "utf8");
  } catch {}
  const { checks, pass } = OJ.judgeOpenHouse(m, { relayLog });
  console.log("");
  console.log("-".repeat(72));
  console.log("--open-house, who may come in: shut, open to everybody, shut again");
  for (const c of checks) console.log(`${c.ok ? "PASS" : "FAIL"}  ${pad(c.id, 12)} ${c.detail}`);
  console.log("-".repeat(72));
  if (m.other_build) console.log(otherBuildNotice(m.other_build));
  const failed = checks.filter((c) => !c.ok).map((c) => c.id);
  console.log(pass ? `${prefix}PASS  ${checks.length}/${checks.length} open house checks passed` : `${prefix}FAIL  ${checks.length - failed.length}/${checks.length} passed; failed: ${failed.join(", ")}`);
  console.log(`        evidence ${rel(dir)}`);
  console.log("-".repeat(72));
  console.log("");
  return pass;
}

/** The one --open-house run. Returns true when every check passed. */
async function runOpenHouseOnce(runStamp, cleanups) {
  setupRig();
  forgetSandboxPlots();
  const out = path.join(RIG, "runs", `${runStamp}-open-house`);
  fs.mkdirSync(out, { recursive: true });
  const manifest = {
    kind: "verify-copresence-open-house",
    stamp: runStamp,
    exe: EXE,
    binary: bootRecord(fresh, RIG_EXE),
    ...(OTHER_BUILD ? { other_build: OTHER_BUILD } : {}),
    rig: RIG,
    relay: null,
    ada: null,
    game: null,
    door: null,
    her_box: null,
    gardens: null,
    shut: null,
    opened: null,
    copied: null,
    walk_in: null,
    shut_again: null,
    put_out: null,
    pictures: {},
    walks: [],
    steps: [],
    panics: 0,
  };
  const save = () => fs.writeFileSync(path.join(out, "manifest.json"), JSON.stringify(manifest, null, 2));
  const step = (id, ok, detail) => {
    manifest.steps.push({ id, ok, detail });
    save();
    log(`${ok ? "ok  " : "FAIL"} ${pad(id, 12)} ${detail}`);
    return ok;
  };
  let relay = null;
  let game = null;
  const pool = makeWalkerPool(() => relay.url);
  let killed = false;
  const killAll = () => {
    if (killed) return;
    killed = true;
    pool.killBuilders();
    if (game) {
      game.expectExit(); // our own stop: not a hand-off to look for
      try {
        PLAT.killTree(game.child.pid, { force: true });
      } catch {}
    }
    killRigProcesses();
    if (relay) {
      relay.kill();
      relay.removeDir();
    }
  };
  cleanups.push(killAll);
  const watchdog = setTimeout(() => {
    log(`TIMEOUT after ${TIMEOUT_MS / 60000} min; killing everything`);
    manifest.steps.push({ id: "timeout", ok: false, detail: `run exceeded ${TIMEOUT_MS / 60000} min` });
    manifest.panics = panicCount();
    save();
    killAll();
    printOpenHouseVerdict("RESULT: ", manifest, out);
    process.exit(2);
  }, TIMEOUT_MS);
  const { walkerOut, waitFor, joinBuilder, tell, stopBuilders } = pool;

  const showcase = async (body) => {
    req("showcase_request.json", body);
    // The game deletes the request when it takes it (engine/ipc.rs poll_showcase_request).
    for (const t0 = Date.now(); Date.now() - t0 < 10000 && fs.existsSync(path.join(DEBUG, "showcase_request.json")); ) await sleep(100);
  };
  const camOf = (p) => (p && p.camera_end ? p.camera_end.pos : null);
  const gap3 = (a, b) => (a && b ? Math.hypot(...[0, 1, 2].map((k) => Number(a[k]) - Number(b[k]))) : Infinity);
  /** Whether `a` stands on the spot `b`: 5 cm over the ground, and half a metre up or down, because a garden's
   *  ground lies lower than the walk (2026-12-25: 6 cm, and the walk through her gate "never arrived"). */
  const onSpot = (a, b) => !!a && !!b && Math.hypot(a[0] - b[0], a[2] - b[2]) < 0.05 && Math.abs(a[1] - b[1]) < 0.5;
  const correctionsOf = (p) => (p && p.moves ? Number(p.moves.count) : null);
  /** Walk the game to `p` and wait until it stands there or stops for good. True when it arrived. With `track`, where it was on the way
   *  goes in there, and not arriving is no failure of the rig: a shut house is meant to stop it. */
  const walkGame = async (p, yaw, label, mps, track = null) => {
    const from = await probe();
    const here = camOf(from) || p;
    await showcase({ walk_to: `${p.join(",")},${yaw === null ? walkYaw(here, p, from && from.camera_end ? from.camera_end.yaw : 0) : yaw},0,${mps}` });
    let last = null;
    for (const t0 = Date.now(); Date.now() - t0 < (gap3(p, here) / mps) * 1000 + 15000; ) {
      last = await probe();
      if (track && camOf(last)) track.push(camOf(last));
      if (last && last.moves && last.moves.walking === false && onSpot(camOf(last), p)) break;
      await sleep(400);
    }
    const ok = onSpot(camOf(last), p);
    manifest.walks.push({ label, to: p, at: camOf(last), ok });
    if (!ok && !track) step(`${label}`, false, `the walk to ${fmt(p)} never arrived: it stands at ${camOf(last) ? fmt(camOf(last)) : "(unknown)"}`);
    return ok;
  };
  TREE = CS.readTree(REPO);
  /** Walk the game from where it stands to `to` by the doors, round the furniture. True when it arrived. */
  const walkThere = async (dp, to, label, mps, track = null) => {
    const at = camOf(await probe());
    const route = at ? doorRoute(CS.furnished(dp, TREE).route, at, to, MEET_STEP_M) : { error: "the game never said where it stands" };
    if (route.error) return step(label, false, `no way to ${fmt(to)}: ${route.error}`);
    for (const p of route.points) if (!(await walkGame(p, null, label, mps, track))) return false;
    return true;
  };
  const picture = async (name) => {
    await sleep(1500);
    const shot = await screenshot(name);
    if (shot.ok) {
      fs.copyFileSync(shot.src, path.join(out, `${name}.png`));
      manifest.pictures[name] = `${name}.png`;
    }
    step("picture", shot.ok, shot.ok ? `${name}.png` : `${name}: ${shot.error}`);
  };
  /** Ada says who may come in, and the rig times until the game knows: whether her plot is among the open ones. */
  const adaSays = async (who, plot) => {
    const said = await tell(pool.ada, `open-home ${who}`, SP.HOME_GUESTS_RE);
    const t0 = Date.now();
    const want = who === "everybody";
    let after = null;
    while (after === null && Date.now() - t0 < 15000) {
      const hh = HJ.householdOfProbe(await probe());
      if (hh && Array.isArray(hh.open_homes) && hh.open_homes.includes(plot) === want) after = (Date.now() - t0) / 1000;
      else await sleep(300);
    }
    const r = { answered: said.error ? null : said.m[1], told_after_s: after };
    step(want ? "open" : "shut_again", r.answered === who && after !== null, said.error || `the server says her home is open to ${r.answered}; the game ${after === null ? "never heard of it" : `heard it ${after.toFixed(1)} s later`}`);
    return r;
  };

  try {
    // ── 1. The relay, Ada, and the game, each with a home.
    relay = await TR.startRelay({
      sourceExe: EXE,
      expectSha256: fresh.result && fresh.result.exe_sha256,
      prefix: "verify-copresence-relay-",
      config: { server_name: "verify-copresence open house relay" },
    });
    manifest.relay = { url: relay.httpUrl, pid: relay.pid, health: relay.health };
    step("relay", !!relay.health, relay.health ? `${relay.httpUrl} answered /health (pid ${relay.pid}); ${loopbackNote(relay)}` : `${relay.httpUrl} never answered /health: ${relay.logText().slice(-400)}`);
    if (!relay.health) throw new Error("the throwaway relay did not come up");
    const ada = await joinBuilder(OPEN_ADA);
    pool.ada = ada;
    const keyLine = await waitFor(ada, SP.PUBLIC_KEY_RE, ada.from, 3000);
    manifest.ada = { name: ada.name, id: ada.id, plot: ada.plot, key: keyLine ? keyLine.m[1].toLowerCase() : null };
    step("ada", !!ada.plot, `${ada.name} in the world as entity ${ada.id}, holding ${ada.plot || "no plot"}`);
    if (!ada.plot) throw new Error("Ada holds no home, so there is none to open");
    game = GL.spawnGame(RIG_EXE, [], { fresh, rigName: "verify-copresence", lowImpact: BOOT_PLAN.lowImpact, log, cwd: RIG, detached: true, stdio: "ignore", env: gameEnv(), gameplay: { server_url: relay.httpUrl } });
    fs.writeFileSync(path.join(RIG, "probe_pid.txt"), String(game.child.pid));
    game.child.unref();
    step("launch", true, `game pid ${game.child.pid} from ${rel(RIG_EXE)} (background, no focus)`);
    await waitBoot(180000, game);
    clearDone("autopilot_done.json");
    req("autopilot_request.json", { server_url: relay.httpUrl, user_name: OPEN_GAME_NAME, character_name: OPEN_GAME_NAME });
    const ap = await waitFile("autopilot_done.json", 300000);
    if (!ap || ap.ok !== true) throw new Error(`the autopilot did not run: ${ap ? ap.error || JSON.stringify(ap) : "no answer in 300 s"}`);
    let pj = null;
    const inWorld = (p) => p && p.ok && p.world_loaded && p.game_joined && p.copresence_active && p.welcomed !== false;
    const until = async (ready) => {
      for (const t0 = Date.now(); Date.now() - t0 < 120000 && !ready(pj); ) {
        pj = await probe();
        if (pj && pj.copresence_refused) break;
        if (!ready(pj)) await sleep(1000);
      }
    };
    await until(inWorld);
    // Coming in gives nobody a home (2026-12-28): a newcomer is a guest until they pick one, and then comes in again to take it.
    if (inWorld(pj) && !pj.home_plot) {
      await showcase({ choose_start: "homestead" });
      pj = null;
      await until((p) => inWorld(p) && p.home_plot);
    }
    const view = await clearFirstRunWindows({ mustAsk: true, out });
    step("view", view.ok, view.detail);
    if (!inWorld(pj) || !pj.home_plot) throw new Error(`the game never stood in the shared world with a home of its own: ${pj ? `joined=${pj.game_joined} welcomed=${pj.welcomed} refused=${pj.copresence_refused}` : "no answer"}`);
    manifest.game = { plot: pj.home_plot.id };
    step("game", true, `the game holds ${manifest.game.plot}`);
    // It came in twice, as a guest and with its home: the last number Ada saw it under is the one it has.
    await waitFor(ada, /in view: entity (\d+) "[^"]*"/, ada.from, 10000);
    const seenAs = walkerOut.filter((o) => o.who === ada.name).map((o) => o.line.match(/in view: entity (\d+) "/)).filter(Boolean).pop();
    manifest.game.entity = seenAs ? Number(seenAs[1]) : null;
    const dp = await doorPointsOf();
    if (!dp || dp.ok !== true) throw new Error(`the game reported no door points: ${JSON.stringify(dp)}`);
    const frame = `plot:${ada.plot}`;
    const place = dp.places.find((p) => p.id === frame);
    const door = corridorOf(dp, frame);
    if (!place || !place.door || !door) throw new Error(`the game's door points have no gate or front door for ${frame}`);
    manifest.door = door;
    manifest.her_box = { min: place.min, max: place.max };
    save();

    // ── 2. Everybody's gardens: the nearest two that lie back to back and are not the game's own, through both from street to street,
    // and back. No fence stands between homes, and nobody is put back for walking there. (Behind Ada's own home may lie the land kept for
    // the ring's stream, which cannot be walked on yet.)
    if (!(await walkThere(dp, door.step_zone, "to_gate", WALK_MPS))) throw new Error("the game never reached Ada's gate");
    {
      const homes = dp.places.filter((p) => p.kind === "plot" && !p.own && !/^plot:(park|commons)-/.test(p.id));
      const same = (a, b) => Math.abs(a - b) < 0.1;
      const pairs = homes.flatMap((a) => homes.filter((b) => same(a.max[0], b.min[0]) && same(a.min[2], b.min[2]) && same(a.max[2], b.max[2])).map((b) => {
        const z = (a.min[2] + a.max[2]) / 2;
        return { ids: [a.id, b.id], ends: [[a.min[0] - 3, door.step_zone[1], z], [b.max[0] + 3, door.step_zone[1], z]] };
      }));
      const off = (p) => gap3(p, door.step_zone);
      const pair = pairs.sort((a, b) => Math.min(...a.ends.map(off)) - Math.min(...b.ends.map(off)))[0];
      if (!pair) throw new Error("no two homes lie back to back");
      const [near, far] = pair.ends.sort((a, b) => off(a) - off(b));
      const track = [];
      if (!(await walkThere(dp, near, "to_gardens", WALK_MPS))) throw new Error("the game never reached the street beside the gardens");
      const before = correctionsOf(await probe());
      const there = (await walkGame(far, null, "gardens", OPEN_GARDEN_MPS, track));
      const end = camOf(await probe());
      await picture("gardens");
      const back = there && (await walkGame(near, null, "gardens", OPEN_GARDEN_MPS, track));
      manifest.gardens = { homes: pair.ids, near, far, end, there, back, corrections_before: before, corrections_after: correctionsOf(await probe()), track };
      step("gardens", there && back, `from street to street through the gardens of ${pair.ids.join(" and ")}: ${there ? "there" : `stopped at ${end ? fmt(end) : "(unknown)"}`}${back ? " and back" : ""}`);
    }

    // ── 3. Shut: to her gate, through her garden, which is open to everybody, and to her front door, which has to stop it.
    if (!(await walkThere(dp, door.step_zone, "to_gate_again", WALK_MPS))) throw new Error("the game never came back to Ada's gate");
    {
      const track = [];
      const before = correctionsOf(await probe());
      const arrived = await walkThere(dp, place.door, "shut_house", HOUSE_DOOR_MPS, track);
      const last = await probe();
      const hh = HJ.householdOfProbe(last);
      manifest.shut = { target: place.door, track, arrived, end: camOf(last), open_homes: hh ? hh.open_homes : null, corrections_before: before, corrections_after: correctionsOf(last), reason: last && last.moves && last.moves.last ? last.moves.last.reason : null };
      step("shut", !arrived, arrived ? "the walk ARRIVED in her house while it was shut" : `the walk to her shut house ended at ${fmt(camOf(last))}, ${(OJ.pastGate(door, camOf(last)) ?? NaN).toFixed(1)} m past her gate`);
      // What the door says, read a few steps straight back from it.
      const at = camOf(last);
      const len = Math.hypot(at[0] - place.door[0], at[2] - place.door[2]);
      const back = at.map((v, i) => (i === 1 ? door.step_zone[1] : v + ((v - place.door[i]) * OPEN_DOOR_SHOT_M) / len));
      if (len > 0.1) await walkGame(back, walkYaw(back, place.door, 0), "before_the_door", HOUSE_DOOR_MPS);
      await picture("door");
      // Back the way it came: every point of the way in that it reached, last first.
      const reached = manifest.walks.filter((w) => w.label === "shut_house" && w.ok).map((w) => w.to).reverse();
      for (const p of [...reached, door.step_zone]) await walkGame(p, null, "back_to_street", WALK_MPS);
    }

    // ── 4. Open to everybody: the gate with its sign, then in at the gate and the front door.
    await showcase({ home_guests: "everybody" });
    manifest.opened = await adaSays("everybody", ada.plot);
    {
      let last = null;
      for (const t0 = Date.now(); Date.now() - t0 < OPEN_COPY_MS && !(last && last.m); await sleep(3000)) last = await tell(ada, `copy-home ${manifest.game.plot}`, SP.HOME_COPIED_RE);
      const m = last && last.m;
      manifest.copied = m ? { plot: m[1], bytes: Number(m[2]), machines: Number(m[3]), name: m[4] } : { error: last ? last.error : "never asked" };
      step("copied", !!m, m ? `Ada shows the game's own rooms as hers: ${m[3]} machines in ${m[2]} bytes` : `the server never showed Ada the game's home: ${manifest.copied.error}`);
    }
    {
      const along = door.axis === "x" ? 2 : 0;
      const spot = door.step_zone.map((v, i) => (i === along ? v - OPEN_GATE_SHOT_M : v));
      if (await walkGame(spot, walkYaw(spot, door.mouth_plot, 0), "to_the_sign", HOUSE_DOOR_MPS)) await picture("gate");
      await walkGame(door.step_zone, null, "back_to_gate", HOUSE_DOOR_MPS);
    }
    {
      // Her rooms are laid out once her home is the one opened for this player: ask for the walls again.
      let near = null;
      for (const t0 = Date.now(); Date.now() - t0 < 15000 && near !== ada.plot; await sleep(500)) near = (HJ.householdOfProbe(await probe()) || {}).near;
      const standing = (hh) => !!hh && !!hh.shown_home && hh.shown_home.plot === ada.plot;
      const asked = Date.now();
      while (Date.now() - asked < OPEN_ROOMS_MS && !standing(HJ.householdOfProbe(await probe()))) await sleep(1000);
      const dpOpen = await doorPointsOf();
      const before = correctionsOf(await probe());
      const mark = walkerOut.length;
      const arrived = await walkThere(dpOpen && dpOpen.ok === true ? dpOpen : dp, place.door, "walk_in", HOUSE_DOOR_MPS);
      await sleep(1000);
      const p = await probe();
      const hh = HJ.householdOfProbe(p) || {};
      const seen = walkerOut
        .slice(mark)
        .filter((o) => o.who === ada.name)
        .map((o) => o.line.match(/saw entity (\d+) at \(([-\d.]+), ([-\d.]+), ([-\d.]+)\)/))
        .filter((x) => x && Number(x[1]) === manifest.game.entity)
        .map((x) => [Number(x[2]), Number(x[3]), Number(x[4])]);
      manifest.walk_in = { target: place.door, at: camOf(p), arrived, corrections_before: before, corrections_after: correctionsOf(p), seen_by_ada: seen, near: hh.near || null, open_plots: hh.open_plots || [], shown_home: hh.shown_home || null };
      step("walk_in", arrived, `the walk into her house ${arrived ? "arrived" : "did NOT arrive"}; Ada saw the game at ${seen.length} places on its way`);
      await picture("inside");
    }

    // ── 5. Shut again: a minute to leave, then the street.
    const t0 = Date.now();
    manifest.shut_again = await adaSays("nobody", ada.plot);
    {
      const track = [];
      const notices = new Set();
      let last = null;
      while (Date.now() - t0 < OPEN_LEAVE_WATCH_MS) {
        last = await probe();
        if (camOf(last)) track.push({ t_s: (Date.now() - t0) / 1000, at: camOf(last) });
        for (const n of last && Array.isArray(last.notices) ? last.notices : []) notices.add(String(n));
        if (track.length && !OJ.onPlot(manifest.her_box, track[track.length - 1].at)) break;
        await sleep(2000);
      }
      manifest.put_out = { track, reason: last && last.moves && last.moves.last ? last.moves.last.reason : null, notices: [...notices].slice(-12) };
      const end = track[track.length - 1];
      step("put_out", !!end && !OJ.onPlot(manifest.her_box, end.at), end ? `after ${end.t_s.toFixed(0)} s the game stands at ${fmt(end.at)} (${manifest.put_out.reason || "never put back"})` : "never said where it stands");
    }
  } catch (e) {
    manifest.steps.push({ id: "abort", ok: false, detail: String(e.message || e) });
    log(`ABORT ${e.message || e}`);
  }
  clearTimeout(watchdog);
  manifest.panics = panicCount();
  manifest.low_impact = RN.recordFromRig(BOOT_PLAN, RIG);
  for (const l of RN.verdictLines(manifest.low_impact)) log(l);
  manifest.builtin_data = [
    ...GL.builtinDataLines(fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8") : ""),
    ...(relay ? GL.builtinDataLines(relay.logText()).map((l) => `relay: ${l}`) : []),
  ];
  await stopBuilders();
  fs.writeFileSync(path.join(out, "walker.log"), walkerOut.map((o) => `${o.at_s.toFixed(2)}s [${o.who}] ${o.line}`).join("\n") + "\n");
  for (const [from, to] of [[LOG, "game.log"], ...(relay ? [[relay.logPath, "relay.log"]] : [])]) {
    try {
      fs.copyFileSync(from, path.join(out, to));
    } catch {}
  }
  save();
  killAll();
  await sleep(2000);
  const pass = printOpenHouseVerdict("RESULT: ", manifest, out);
  if (!pass) console.log(`Read the first FAIL line above, then game.log, relay.log and walker.log beside the manifest. Judge it again without booting:\n  node scripts/verify-copresence.js --dry-verdict ${rel(path.join(out, "manifest.json"))}\n`);
  return pass;
}

async function mainOpenHouse() {
  const cleanups = [];
  process.on("exit", () => {
    for (const k of cleanups) k();
  });
  for (const [sig, code] of [["SIGINT", 130], ["SIGTERM", 143], ["SIGBREAK", 149], ["SIGHUP", 129]]) {
    process.on(sig, () => process.exit(code));
  }
  log("── --open-house, who may come in ──");
  const ok = await runOpenHouseOnce(stamp, cleanups);
  process.exit(ok ? 0 : 2);
}

(PLOTS ? mainPlots() : BUILD ? mainBuild() : HOUSEHOLD ? mainHousehold() : STARTS ? mainStarts() : OPEN_HOUSE ? mainOpenHouse() : main()).catch((e) => {
  console.error(e);
  process.exit(2);
});
