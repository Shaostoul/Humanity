#!/usr/bin/env node
// second-player: a scripted second player for the shared game world.
//
// WHY THIS EXISTS
// One person testing multiplayer needs to see ANOTHER player walking around,
// and until now that took a second human at a second computer. This script is
// that second person: it signs in to a relay exactly the way a real person's
// client does, steps into the shared world, and walks a path you choose
// (a circle or a back-and-forth line) at walking speed, sending its position
// fifteen times a second like the desktop app does. Open the game, enter the
// world, run this, and you should see someone walking.
//
// HOW IT SIGNS IN (the same way a person does)
// It is NOT a bot. Bots use a `bot_` key and a shared server password; this
// uses a real identity: a 32-byte master seed, from which it derives a
// Dilithium3 (ML-DSA-65) key pair exactly as the web client does
// (web/chat/pq.js: BLAKE3 derive_key("hum/dilithium3/v1", seed), then
// ML-DSA-65 keygen). Since v0.274.0 the relay asks every non-bot client to
// PROVE it holds its key (src/relay/relay.rs, the Identify arm):
//
//   client -> {"type":"identify", "public_key": <Dilithium3 public key hex>, ...}
//   relay  -> {"type":"identify_challenge", "nonce": <64 hex chars>}
//   client -> {"type":"identify_response", "sig_b64": <base64 signature over
//              the exact text "hum/identify/v2\n" + audience + "\n" + nonce + "\n" +
//              public_key>, "audience": <the host[:port] this script connected to>}
//   relay  -> {"type":"peer_list", ...}   (you are in)
//
// The signing library is the one the chat client already ships, the
// vendored noble bundle web/shared/vendor/noble-pq.bundle.js. Its output is
// pinned to the Rust relay's by scripts/pq-kat.mjs, so no second crypto
// implementation is introduced here and nothing is installed.
//
// HOW IT MOVES (the same messages the desktop app sends)
// After signing in it sends `game_join` (src/lib.rs sends the same), waits
// for `game_welcome`, and then sends `game_position_update`
// fifteen times a second (lib.rs: `game_pos_timer >= 1.0 / 15.0`). Like the
// desktop app (src/engine/net_route.rs send_game_position, which sends its
// real velocity since 2026-10-02), it sends a REAL velocity: metres per
// second, worked out from its last step. Other clients use it to keep a
// figure moving smoothly between updates (src/net/sync.rs), so a real one
// matters.
//
// THE TIMESTAMP RULE (shared with the desktop app and every receiver): the
// `timestamp` of a game_position_update is the SENDER's own steady clock in
// SECONDS (a fractional number), counted from any start the sender likes;
// only the difference between two of one sender's stamps means anything. It
// advances by exactly the time step the movement used, so velocity =
// distance moved / stamp difference holds for every pair of updates. 0, or no
// field, means "no clock" (an older sender) and receivers then use their own
// arrival times. The relay passes the field on untouched. This script's clock
// is performance.now() in seconds, which never jumps when the wall clock is
// changed.
//
// The relay refuses any single update that moves more than 100 m
// (src/relay/handlers/msg_handlers.rs handle_game_position_update, "reject
// teleportation"), and every update after a refused one is measured from
// the old place, so they would all be refused until the path came back near
// it. So no step is ever longer than 90 m: not on the way from where the
// relay put us to the start of the path (which may be far), and not on the
// path itself after a pause (a slow computer, a console window held by a
// text selection), when a whole pause's worth of walking would otherwise
// arrive in one step.
//
// LOCAL RELAYS ONLY unless you pass --allow-remote. united-humanity.us is the
// operator's live service; putting a scripted figure in front of real people
// there is his decision, not a test script's.
//
// HOW IT BUILDS (ship homes increment 5, 2026-10-05: building only on your own
// plot). A line on its input asks it to build or take down a piece in the
// shared world, the way the desktop app does when a player presses E or F there
// (crates/humanity-systems/src/construction/shared.rs, the contract both the relay and the game
// compile):
//   build wood_wall@plot:r0-32-0:46,0.2,36,1    game_build: the blueprint, its frame
//                                         (plot:<id> or zone:<id>), x,y,z metres
//                                         from the frame's corner, quarter turns
//   unbuild 12                            game_unbuild: take piece 12 down
//   permit r0-32-0 did:hum:... 30         mint a household permit for r0-32-0 (it must
//                                         be our plot) for that person, 30 days, to
//                                         come in and build ("come_in" after the days:
//                                         to come in alone; "live": to live there too),
//                                         good on this relay only
//                                         (the address this walker opened is in the words)
//   ... permit {json}                     either of the first two, carrying a permit
// It sends the pose as the relay's checks want it: the turn exactly as the
// game's placement makes it (`quarterTurn`, placement.rs `quarter_turn`) and
// the size the blueprint's own, read from data/blueprints/basic.ron (the file
// the relay reads). Requests go at the game's own pace (`makeRequests`: at most
// one every 250 ms, and one the relay turns away as `rate_limited` goes again
// 500 ms later), so a rig may ask for the next piece the moment the last is
// kept. What the relay answers is logged one line each (`logBuilds`), in the
// patterns this module exports, which scripts/verify-copresence.js --build reads.
//
// HOW IT TAKES PART IN PRIVATE MESSAGES (ship homes 5b, 2026-10-12: a household
// permit travels as a sealed DM). It opens the sealed-sender DMs the relay
// delivers to it (`dm_new`) and checks each sender's signature, exactly as the
// desktop app (src/net/dm_pq.rs) and the website (web/chat/crypto.js) do, with
// scripts/lib/sealed-dm.js, that module's twin. It keeps each member's DM key
// from their own key card, once the member list has named them, so it can seal to them:
//   befriend <key>                         a contact request, built as the
//                                          website builds one (/shared/reach.js,
//                                          with its pass from /shared/friend-pass.js)
//   give-permit <key> <plot> <days>        mint a household permit for that
//                                          person, to come in and build (or, with
//                                          "come_in" after the days, to come in
//                                          alone, or "live", to live there too),
//                                          and send it as a sealed note,
//                                          [[hum:permit:v1]] then its JSON, carrying
//                                          the pass they gave this walker
// and logs what arrives, in the patterns this module exports (`makeDms`):
// "dm: friend pass from <first 12 of key>", "dm: follow from <12>", and for a
// permit "permit received: {json}" then "permit checks out: ..." once its own
// checks pass (the game's net/household.rs `judge_arrival`, the same order).
//
// WHERE IT LIVES, AND A MEAL (ship homes increment 6, 2026-10-12). `--start cabin` asks for a
// cabin in its join, as a game names its save's start (the relay gives the kind asked for, and
// keeps a plot already held whatever is asked). On its input, `home` asks the relay where it
// lives and what is free (`game_home_request`), `choose-home <start>` chooses a home while it holds
// none (`game_choose_home`), `move-home <plot>` moves the home it holds (`game_move_home`), `open-home <nobody|friends|everybody>`
// says who may come into it (`game_home_guests`), `copy-home <plot>` shows visitors of its open home the rooms of the open home on that
// plot (the server's copy of them, asked for and sent as its own), and `take-meal` takes a crew meal from the nearest food store within
// 5 m. Each answer is one line, in the patterns this module exports (HOME_RE, MEAL_TAKEN_RE, ...),
// which scripts/verify-copresence.js --starts reads.
//
// Usage:
//   node scripts/second-player.js                      walk a circle on ws://localhost:3210/ws
//   node scripts/second-player.js --path line --radius 6 --axis z
//   node scripts/second-player.js --center 10,1.7,-4 --seconds 60 --chat "hello"
//   node scripts/second-player.js --help               every option
//
// Stop it with Ctrl+C: it stands still, steps out of the world, and closes
// the connection. Exit 0 = finished or stopped. Exit 1 = bad options or
// refused before connecting. Exit 2 = the relay refused us or the connection
// failed.
//
// The same file is a small library: scripts/tests/second-player.test.js
// checks its paths, steps, clock and names without a relay, and
// scripts/tests/second-player-relay.test.js signs its own listening client
// in with the same code.

"use strict";

const fs = require("fs");
const path = require("path");
const { pathToFileURL } = require("url");
const { performance } = require("perf_hooks");
const zlib = require("zlib");

const REPO = path.resolve(__dirname, "..");
const BUNDLE = path.join(REPO, "web", "shared", "vendor", "noble-pq.bundle.js");
// The sealed-sender DM, byte for byte the desktop app's (src/net/dm_pq.rs), and the website's own
// words for a friendship pass and a contact request (classic scripts that are CommonJS under Node).
const DM = require("./lib/sealed-dm.js");
const RAW = require("./lib/raw-ws.js");
const MOVE_ROW = require("./lib/move-row.js");
const FRIEND_PASS = require("../web/shared/friend-pass.js");
const REACH = require("../web/shared/reach.js");
// Key cards (2026-10-22): the website's words for a card, its check and the pin rule.
const KEY_CARD = require("../web/shared/key-card.js");
const PUZZLE = require("../web/shared/puzzle.js");
const BLAKE3 = require("../web/shared/blake3.js");
const ADD_LINK = require("../web/shared/add-link.js");

// ── Constants, each one copied from the place that decides it ───────────────

const DEFAULT_SERVER = "ws://localhost:3210/ws";
// The desktop app sends its position when `game_pos_timer >= 1.0 / 15.0`
// (src/lib.rs), so fifteen times a second.
const SEND_HZ = 15;
// The relay checks every update against how far anyone can go in the time since
// (ship homes increment 4, src/relay/handlers/move_check.rs, with the rules in
// data/ship/shared_world.ron): a player may bank at most 46.9 m of allowance
// (25 m/s on foot, with a quarter's margin, kept 1.5 s) and it builds at
// 31.25 m/s; a move past that is CORRECTED, not taken. So no step is longer than
// this, even after a long pause (makeWalk), and none goes faster than
// MAX_SPEED_MPS. (Until increment 4 the rule was 100 m an update, and this was 90.)
const MAX_STEP_M = 30;
// The fastest the walker goes, m/s: under the relay's 25 m/s on foot.
const MAX_SPEED_MPS = 20;
// When the path starts somewhere other than where the relay put us, we get
// there in about this many seconds (never slower than walking speed, never
// faster than MAX_SPEED_MPS).
const APPROACH_SECONDS = 4;
// A plain walking pace for a person, metres per second.
const DEFAULT_SPEED = 1.4;
const DEFAULT_RADIUS = 4;
// Names the relay accepts, checked here so a bad name fails before connecting.
const NAMES = require("../web/shared/names.js");
// The relay adds everyone who signs in to the server's member list for good,
// EXCEPT names starting AISampleBot, TestBot or SampleBot (relay.rs, the
// Identify arm, "is_test_bot_name"), which also get purged from the name
// register at every relay start (storage/members.rs purge_test_bot_members).
// That exemption exists because test clients kept coming back after the
// operator kicked them, so the default name carries the prefix.
const TEST_BOT_PREFIX = "TestBot";
const DEFAULT_NAME = `${TEST_BOT_PREFIX}Walker`;
// The domain strings: identical to web/chat/pq.js and crates/humanity-protocol/src/pq_crypto.rs.
const DIL_CONTEXT = "hum/dilithium3/v1";
const KYBER_CONTEXT = "hum/kyber768/v1";
// Ours alone: turns a --seed word (or the name) into a 32-byte master seed.
const SEED_CONTEXT = "hum/second-player/seed/v1";
// How the scripted player looks to others (crates/humanity-core/src/player_look.rs): skin, hair,
// height. Fixed, so a person learns to recognise it.
const LOOK = { skin: [0.72, 0.53, 0.42], hair: [0.12, 0.08, 0.05], height: 1.0 };
const CHAT_CHANNEL = "global";
// A start id the relay reads from a join or a choice (crates/humanity-ship/src/starts.rs `is_start_id`): 1 to 32
// of a-z, 0-9, - and _. A row of data/homes/starts.ron: "cabin", "homestead".
const START_ID_RULE = /^[a-z0-9_-]{1,32}$/;
// How near a player stands to take a meal from a food store, metres, and on their own floor (ship
// homes increment 7): the relay's reach rule, crates/humanity-ship/src/moves.rs `in_reach`, with its INTERACT_REACH_M,
// STOREY_M and STOREY_BAND_BELOW_M, and crates/humanity-systems/src/surface_walk.rs EYE_HEIGHT_M (a test holds them equal).
const INTERACT_REACH_M = 5;
const STOREY_M = 3;
const STOREY_BAND_BELOW_M = 0.5;
const EYE_HEIGHT_M = 1.7;
// The game_home wire (crates/humanity-ship/src/starts.rs HOME_REQUEST, CHOOSE_HOME, MOVE_HOME, HOME_GUESTS, HOME_ANSWER; a test reads them).
const HOME_REQUEST = "game_home_request";
const CHOOSE_HOME = "game_choose_home";
/** The kind of home a person who names none has (data/homes/starts.ron `default`; a test reads it). */
const DEFAULT_START = "homestead";
const HOME_GUESTS = "game_home_guests";
/** Where the copy of an open home is sent and asked for (crates/humanity-protocol/src/home_seal.rs PATH), and the header that says whose session it is
 *  (src/relay/files.rs UPLOAD_TOKEN_HEADER); a test reads both. */
const HOME_COPY = "/api/ship/home-copy";
const TOKEN_HEADER = "x-upload-token";
/** Who may come into a home (crates/humanity-core/src/build_permission.rs HomeGuests). */
const GUESTS = ["nobody", "friends", "everybody"];
const MOVE_HOME = "game_move_home";
const HOME_ANSWER = "game_home";

// ── Options ──────────────────────────────────────────────────────────────────

const HELP = `
second-player: a scripted second player that walks around the shared world.

  --server URL      relay to join (default ${DEFAULT_SERVER}).
                    http://host:port is accepted and turned into ws://host:port/ws.
  --name NAME       the name it signs in and appears under (default
                    ${DEFAULT_NAME}). Letters, numbers, _ and -, at most 24.
                    A name starting ${TEST_BOT_PREFIX} is kept off the server's
                    member list; any other name joins it for good.
  --seed TEXT       which identity to be. Any word or phrase gives the same
                    identity every run, so you can recognise it; 64 hex
                    characters are used as the raw 32-byte master seed;
                    "random" gives a brand-new identity (and, unless --name is
                    given, a name ending in a few characters of its key, since
                    a name already taken by another identity is refused).
                    Default: made from the name, so the same name is always
                    the same identity.
  --path circle|line|still  what to walk (default circle). A line goes back
                    and forth through the centre; still stands where the relay
                    put it (a builder, verify-copresence --build).
  --axis x|z        which way the line runs (default x).
  --center X,Y,Z    the middle of the path, in world metres. "auto" (the
                    default): when the relay gave us a plot of our own (it
                    hands every player one since increment 1b), the path
                    STARTS at our spawn on it, so we walk in our own home;
                    as a guest (the ship is full) it centres on the first
                    other player already in the world, or on our own spawn
                    point when nobody is there.
                    Y is eye height, like the desktop app sends.
  --radius M        circle radius, or half the line's length (default ${DEFAULT_RADIUS}).
  --speed M/S       walking speed (default ${DEFAULT_SPEED}).
  --seconds N       stop after N seconds of walking (default: until Ctrl+C).
  --route "X,Y,Z;X,Y,Z;..."  walk THROUGH these points, in order, before the
                    path starts (a way out of your home, through its door and
                    corridor, into the Commons). Without it the walk goes
                    straight to the start of the path in about ${APPROACH_SECONDS} s.
  --route-speed M/S how fast the route is walked (default: --speed).
  --home-spawn X,Z  your home's door, in metres from your plot's corner (what
                    the desktop app names in its join): the relay spawns you
                    there on your plot instead of in its middle.
  --chat TEXT       say one line in #${CHAT_CHANNEL} after joining (signed like a
                    person's message). A brand-new name has to wait a minute
                    before posting in public; it waits and tries again.
  --start ID        the kind of home to ask for in the join (ship homes increment
                    6): a row of data/homes/starts.ron, such as cabin or homestead.
                    Without it the relay gives the default (a homestead). A plot
                    this identity already holds is kept whatever is asked.
  --wake PLACE      come in as somebody who died and wakes there (the join a respawn
                    sends): a shared respawner's place, such as town-centre. Whoever is
                    near sees them wake in a burst of light.
  --look-colour R,G,B  skin and hair in this one colour (linear, 0 to 1 each), so a
                    rig can find the body in a picture by its colour: the
                    co-presence rig sends teal (0.15,0.75,0.85). Without it the
                    player has its fixed, natural look.
  --as-host HOST      sign for this name of the server's, one in its PUBLIC_HOSTS, instead of
                      the address opened; --forwarded-for needs one, because the relay takes
                      127.0.0.1 as its own name only from this computer
  --forwarded-for IP  the address this connection says it comes from, in the
                    X-Forwarded-For header nginx writes in front of a live
                    relay. A relay signs up at most five NEW accounts an hour
                    from one address, and every local connection without the
                    header shares one; a rig with many players gives each its
                    own. Local relays only, like everything here.
  --allow-remote    allow a relay that is not on this computer. Do not point
                    this at united-humanity.us without the operator's say-so.

A line "stop" on its input stops it the way Ctrl+C does (a rig's way to end it
gracefully: Windows gives a child process no signal to catch).

Lines on its input also build in the shared world (ship homes increment 5):
  build <blueprint>@<frame>:<x>,<y>,<z>,<turns>   e.g. build wood_wall@plot:r0-32-0:46,0.2,36,1
                    (frame plot:<id> or zone:<id>; x,y,z metres from its corner;
                    turns 0 to 3 quarter turns about the vertical)
  unbuild <piece number>                          take a piece down
  permit <plot id> <grantee did:hum> <days> [may]  mint a household permit (90 days at most)
                    to build there, with come_in as the last word only to walk in, or with live
                    to live there too; good on this relay only: it names the address this walker opened
and a build or an unbuild may end with "permit <the JSON a permit line logged>".
What the relay answers is logged, one line each.

And in private messages (ship homes 5b), sealed and signed as the apps do:
  befriend <key>                    send that member a contact request (their identity
                    key in hex, as the member list names them), with this walker's pass for
                    them: once they accept, they send their pass and a follow back
  befriend @<name>                  the same, to the member of that display name in the member
                    lists this walker has been sent (one a directory lists or not: a rig's
                    fresh identity is in no directory)
  give-permit <key> <plot id> <days> [may]  give that member a household permit for this
                    walker's plot (90 days at most) to build there, with come_in as the
                    last word only to walk in, or with live to live there too, as a sealed note carrying the pass they gave
                    this walker
What arrives is logged: a friend pass, a follow, a permit and whether it checks out.

And where it lives on the ship, and a meal (ship homes increment 6):
  home                  ask the relay where this walker lives and how many homes of
                        each kind are free; logged "home: <plot> <kind>; free <id> <n>, ..."
                        or "home: none; free ..."
  choose-home <start>   choose a home of that kind while holding none (cabin, homestead);
                        logged "home chosen: <plot> <kind>" or "home refused: <why>: <words>"
  move-home <plot>      move the home held to that plot (r0-20-1); logged
                        "home moved: <plot> <kind>" or "home refused: <why>: <words>"
  open-home <who>       say who may come into the home held: nobody, friends or
                        everybody; logged "home open to: <who>"
  copy-home <plot>      show visitors of the open home held the rooms of the open home on
                        that plot; logged "home copied: <plot>, <n> bytes, <n> machines, name ..."
                        or "home not copied: <why>"
  take-meal             take a free crew meal from the nearest food store within
                        ${INTERACT_REACH_M} m on its floor that this walker knows of; logged "meal taken: <item>"
                        or "meal refused: <why>"
`;

/** Read the command line into a plain options object. Throws an Error with a
 *  readable message for anything wrong, before any connection is made. */
function parseOptions(argv) {
  const known = new Set([
    "--server", "--name", "--seed", "--path", "--axis", "--center", "--radius",
    "--speed", "--seconds", "--chat", "--route", "--route-speed", "--home-spawn",
    "--forwarded-for", "--as-host", "--start", "--wake", "--look-colour",
  ]);
  const flags = new Set(["--allow-remote", "--help", "-h"]);
  const raw = {};
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (flags.has(a)) {
      raw[a] = true;
    } else if (known.has(a)) {
      if (argv[i + 1] === undefined) throw new Error(`${a} needs a value`);
      raw[a] = argv[++i];
    } else {
      throw new Error(`unknown option "${a}" (try --help)`);
    }
  }
  if (raw["--help"] || raw["-h"]) return { help: true };

  const num = (flag, def, ok, rule) => {
    if (raw[flag] === undefined) return def;
    const v = Number(raw[flag]);
    if (!Number.isFinite(v) || !ok(v)) throw new Error(`${flag} must be ${rule}`);
    return v;
  };

  const name = String(raw["--name"] ?? DEFAULT_NAME).trim();
  if (NAMES.check(name) !== "") {
    throw new Error("--name may only hold letters, numbers, _ and -, at most 24 characters");
  }
  const pathKind = String(raw["--path"] ?? "circle").toLowerCase();
  if (pathKind !== "circle" && pathKind !== "line" && pathKind !== "still") throw new Error("--path must be circle, line or still");
  const axis = String(raw["--axis"] ?? "x").toLowerCase();
  if (axis !== "x" && axis !== "z") throw new Error("--axis must be x or z");

  let center = "auto";
  if (raw["--center"] !== undefined && String(raw["--center"]).toLowerCase() !== "auto") {
    const parts = String(raw["--center"]).split(",").map((s) => Number(s.trim()));
    if (parts.length !== 3 || !parts.every(Number.isFinite)) {
      throw new Error('--center must be "auto" or three numbers like 10,1.7,-4');
    }
    center = parts;
  }

  // The route: points walked through in order before the path (increment 2 of
  // docs/design/ship-homes-and-logistics.md: from your door, through your
  // corridor, into the Commons).
  let route = [];
  if (raw["--route"] !== undefined && String(raw["--route"]).trim() !== "") {
    route = String(raw["--route"]).split(";").map((pt) => pt.split(",").map((s) => Number(s.trim())));
    if (!route.every((p) => p.length === 3 && p.every(Number.isFinite))) {
      throw new Error('--route must be points like "54,1.7,40;66,1.7,40" (three numbers each, ; between points)');
    }
  }
  let homeSpawn = null;
  if (raw["--home-spawn"] !== undefined) {
    homeSpawn = String(raw["--home-spawn"]).split(",").map((s) => Number(s.trim()));
    if (homeSpawn.length !== 2 || !homeSpawn.every(Number.isFinite)) throw new Error("--home-spawn must be two numbers like 53.5,40.5");
  }
  let asHost = null;
  if (raw["--as-host"] !== undefined) {
    asHost = String(raw["--as-host"]).trim().toLowerCase();
    if (!/^[a-z0-9.-]+(:\d{1,5})?$/.test(asHost)) throw new Error("--as-host must be a host like crowd.example");
  }
  let forwardedFor = null;
  if (raw["--forwarded-for"] !== undefined) {
    forwardedFor = String(raw["--forwarded-for"]).trim();
    // An IPv4 or IPv6 address and nothing else: it goes into a header as it stands.
    if (!/^[0-9A-Fa-f.:]{2,45}$/.test(forwardedFor)) throw new Error("--forwarded-for must be an address like 10.77.0.3");
  }
  // The kind of home the join asks for (ship homes increment 6). Checked as the relay reads it, so
  // a misspelt one fails here instead of quietly asking for the default.
  let start = null;
  if (raw["--start"] !== undefined) {
    start = String(raw["--start"]).trim();
    if (!START_ID_RULE.test(start)) throw new Error("--start must be a start id like cabin or homestead (a-z, 0-9, - and _, at most 32)");
  }
  // Where a respawn's join asks to wake (2026-12-25), read as the relay reads a place's id.
  let wake = null;
  if (raw["--wake"] !== undefined) {
    wake = String(raw["--wake"]).trim();
    if (!/^[a-z0-9_-]{1,64}$/.test(wake)) throw new Error("--wake must be a place's id like town-centre (a-z, 0-9, - and _, at most 64)");
  }
  // One colour for skin and hair (2026-11-15): since every person is a skinned, clothed body
  // (character animation rung 1, 2026-11-08) a rig cannot find the figure by the old teal box, so it
  // asks for a body whose face, hands and hair are a colour nothing else in the room is.
  let look = LOOK;
  if (raw["--look-colour"] !== undefined) {
    const c = String(raw["--look-colour"]).split(",").map(Number);
    if (c.length !== 3 || !c.every((v) => Number.isFinite(v) && v >= 0 && v <= 1)) throw new Error("--look-colour must be three numbers from 0 to 1 like 0.15,0.75,0.85");
    look = { ...LOOK, skin: c, hair: c };
  }

  return {
    help: false,
    server: normaliseServer(String(raw["--server"] ?? DEFAULT_SERVER)),
    name,
    nameGiven: raw["--name"] !== undefined,
    seed: raw["--seed"] === undefined ? null : String(raw["--seed"]),
    path: pathKind,
    axis,
    center,
    radius: num("--radius", DEFAULT_RADIUS, (v) => v > 0 && v <= 10000, "a number of metres above 0"),
    speed: num("--speed", DEFAULT_SPEED, (v) => v > 0 && v <= 100, "a number of metres per second above 0 and at most 100"),
    seconds: num("--seconds", 0, (v) => v >= 0, "0 or more"),
    route,
    routeSpeed: num("--route-speed", null, (v) => v > 0 && v <= 100, "a number of metres per second above 0 and at most 100"),
    homeSpawn,
    forwardedFor,
    asHost,
    start,
    wake,
    look,
    chat: raw["--chat"] === undefined ? null : String(raw["--chat"]),
    allowRemote: !!raw["--allow-remote"],
  };
}

/** Accept ws://, wss://, http:// and https://, and add /ws when no path is
 *  given, so the same address works for this and for live-publish.js. */
function normaliseServer(s) {
  let u;
  try {
    u = new URL(s.trim());
  } catch {
    throw new Error(`--server "${s}" is not an address`);
  }
  if (u.protocol === "http:") u.protocol = "ws:";
  if (u.protocol === "https:") u.protocol = "wss:";
  if (u.protocol !== "ws:" && u.protocol !== "wss:") throw new Error(`--server must be ws:// or http://, got ${u.protocol}`);
  if (u.pathname === "/" || u.pathname === "") u.pathname = "/ws";
  return u.toString();
}

/** The web address of a relay given by its socket address: ws://host:port/ws
 *  becomes http://host:port (wss becomes https). Pure. */
function httpBase(serverUrl) {
  const u = new URL(serverUrl);
  u.protocol = u.protocol === "wss:" ? "https:" : "http:";
  return u.origin;
}

/** The ship the relay holds plots on, { id, hash }, from its public
 *  /api/server-info (ship homes increment 1b). A join naming this ship holds a
 *  plot of it, as the desktop app's does; one naming none is a guest in the
 *  Commons. Null when the relay names no ship (its ship did not load, or it is
 *  older than 1b). Rejects when the relay cannot be asked. */
async function fetchShip(serverUrl, { timeoutMs = 5000 } = {}) {
  const res = await fetch(`${httpBase(serverUrl)}/api/server-info`, { signal: AbortSignal.timeout(timeoutMs) });
  if (!res.ok) throw new Error(`/api/server-info answered ${res.status}`);
  const info = await res.json();
  const ship = info && info.ship;
  return ship && typeof ship.hash === "string" && ship.hash ? { id: String(ship.id || ""), hash: ship.hash } : null;
}

/** True for this computer: localhost, 127.x.x.x and ::1. */
function isLoopback(serverUrl) {
  const h = new URL(serverUrl).hostname.replace(/^\[|\]$/g, "").toLowerCase();
  return h === "localhost" || h === "::1" || /^127\./.test(h);
}

// ── Identity ─────────────────────────────────────────────────────────────────

let nobleModule = null;

/** Load the vendored post-quantum bundle the chat client ships. */
async function loadNoble() {
  if (nobleModule) return nobleModule;
  if (!fs.existsSync(BUNDLE)) {
    throw new Error(`the vendored post-quantum bundle is missing: ${BUNDLE} (run \`just pq-vendor\`)`);
  }
  // The bundle is an ES module in a .js file and this script is CommonJS, so
  // Node prints a four-line MODULE_TYPELESS_PACKAGE_JSON warning on import.
  // Drop that ONE warning (live-publish.js does the same); every other
  // warning still prints.
  // (Node 24 puts the name in `code`, older ones in `name`; check both.)
  process.removeAllListeners("warning");
  process.on("warning", (w) => {
    if (w && (w.code === "MODULE_TYPELESS_PACKAGE_JSON" || w.name === "MODULE_TYPELESS_PACKAGE_JSON")) return;
    // Printed the way Node prints a warning by default.
    console.error(`(node:${process.pid}) ${w && w.name ? `${w.name}: ${w.message}` : String(w)}`);
  });
  const n = await import(pathToFileURL(BUNDLE).href);
  if (!n.ml_dsa65 || !n.blake3 || !n.ml_kem768) throw new Error("the vendored bundle lacks ml_dsa65 / ml_kem768 / blake3");
  nobleModule = n;
  return n;
}

/** The 32-byte master seed (the thing a person's recovery phrase holds).
 *  - 64 hex characters: used as is.
 *  - "random": a fresh one, a new identity every run.
 *  - any other text, or nothing (then the name is used): hashed into one, so
 *    the same text always gives the same identity. */
function masterSeedFrom(noble, seedText, name) {
  if (seedText && /^[0-9a-fA-F]{64}$/.test(seedText.trim())) {
    return new Uint8Array(Buffer.from(seedText.trim(), "hex"));
  }
  if (seedText && seedText.trim().toLowerCase() === "random") {
    return new Uint8Array(require("crypto").randomBytes(32));
  }
  const text = seedText && seedText.trim() ? seedText.trim() : `name:${name}`;
  const ctx = new TextEncoder().encode(SEED_CONTEXT);
  return noble.blake3.create({ context: ctx, dkLen: 32 }).update(new TextEncoder().encode(text)).digest();
}

/** Derive the identity a person's client derives from the same seed:
 *  the Dilithium3 key (who you are, and what you sign with) and the Kyber768
 *  key (what others use to send you private messages). Same steps as
 *  web/chat/pq.js pqDeriveIdentity and pqDeriveKyber. */
function deriveIdentity(noble, master) {
  const enc = new TextEncoder();
  const dilSeed = noble.blake3.create({ context: enc.encode(DIL_CONTEXT), dkLen: 32 }).update(master).digest();
  const dil = noble.ml_dsa65.keygen(dilSeed);
  const kyberSeed = noble.blake3.create({ context: enc.encode(KYBER_CONTEXT), dkLen: 64 }).update(master).digest();
  const kyber = noble.ml_kem768.keygen(kyberSeed);
  return {
    publicKeyHex: Buffer.from(dil.publicKey).toString("hex"),
    kyberPublicB64: Buffer.from(kyber.publicKey).toString("base64"),
    // What opens the DMs sealed to kyberPublicB64 (scripts/lib/sealed-dm.js `openV2`).
    kyberSecretKey: kyber.secretKey,
    // noble's argument order is sign(message, secretKey).
    sign: (bytes) => noble.ml_dsa65.sign(bytes, dil.secretKey),
  };
}

/** The name to sign in under. Normally the one asked for (or the default).
 *  With `--seed random` and no `--name`, a dash and the first six characters
 *  of the new key are added (TestBotWalker-3fa9c1): the relay ties a name to
 *  the first identity that used it ("already registered to another
 *  identity"), so a second random run under the plain default name would be
 *  refused. Stays inside the relay's 24-character limit. */
function nameFor(opts, publicKeyHex) {
  const isRandom = !!opts.seed && opts.seed.trim().toLowerCase() === "random";
  if (!isRandom || opts.nameGiven) return opts.name;
  const suffix = `-${publicKeyHex.slice(0, 6)}`;
  return `${opts.name.slice(0, 24 - suffix.length)}${suffix}`;
}

/** The exact text the relay checks the sign-in signature against (2026-11-21:
 *  humanity_protocol::signed_request::identify_preimage, "hum/identify/v2", the audience, the
 *  nonce, the key). */
function identifyPreimage(audience, nonce, publicKeyHex) {
  return `hum/identify/v2\n${audience}\n${nonce}\n${publicKeyHex}`;
}

/** The audience for the address this script opened: its host, lowercase, and its port when not
 *  the scheme's default (the WHATWG URL parser drops 80 and 443 for ws, wss, http and https). */
function audienceOf(url) {
  return new URL(url).host.toLowerCase();
}

/** The audience for these options: the address opened, or the name of `--as-host`. A connection with
 *  X-Forwarded-For counts as one from outside this computer, where 127.0.0.1 names no server
 *  (relay/audience.rs), so `--forwarded-for` needs a name the relay has in its PUBLIC_HOSTS. */
function audienceFor(opts) {
  return opts.asHost || audienceOf(opts.server);
}

/** The exact text the relay checks a chat signature against
 *  (broadcast.rs verify_dilithium_signature: "{content}\n{timestamp}"),
 *  the same as web/chat/crypto.js pqSignChatMessage. */
function chatPreimage(content, timestamp) {
  return `${content}\n${timestamp}`;
}

/** A chat message the relay will accept: signed with Dilithium3, the
 *  signature sent as hex in `pq_signature` (as the web client does). */
function buildChatMessage(identity, name, content, timestamp, channel = CHAT_CHANNEL) {
  const sig = identity.sign(new TextEncoder().encode(chatPreimage(content, timestamp)));
  return {
    type: "chat",
    from: identity.publicKeyHex,
    from_name: name,
    content,
    timestamp,
    channel,
    pq_signature: Buffer.from(sig).toString("hex"),
  };
}

// ── The connection ───────────────────────────────────────────────────────────

/** My key card (key cards, 2026-10-22): my Kyber768 key signed by my identity, sent with the
 *  identify so the relay keeps it and anyone can check the key they seal to me with. */
function keyCardOf(identity, at = Date.now()) {
  const sig = identity.sign(new TextEncoder().encode(KEY_CARD.cardText(identity.publicKeyHex, identity.kyberPublicB64, at)));
  return { v: KEY_CARD.CARD_VERSION, key: identity.publicKeyHex, kyber: identity.kyberPublicB64, at, sig: Buffer.from(sig).toString("base64") };
}

/** Each member's DM key (base64 ML-KEM-768), by identity key, ONLY from their key card checked
 *  here (signed by their own identity and naming them; key cards, 2026-10-22), never a key a
 *  server merely says. The member list has a name, an id and the time of the card (`card`) for each
 *  member, and no key: the walker opens it (`members_list`), asks for each member's
 *  whole key by the id (`member_key`), takes it only when it has that id, and then asks for the card
 *  (`key_card_request`, 16 keys a frame); each `key_cards` answer is checked card by card with the
 *  vendored noble bundle. Only a walker that writes to somebody does (`meet`): the apps ask for the one key they need, and
 *  200 walkers who each asked for everybody's were past their message allowance before they had asked to come in. A key once kept
 *  is kept (the walker never sees a key change in a rig). Returns a promise that settles when the
 *  message's cards are checked. */
async function noteKeyCards(client, msg) {
  if (!msg || typeof msg !== "object") return;
  if (msg.type === "peer_list") client.here = msg;
  if (!client.meets) return;
  const listed = [];
  const note = (who, at) => {
    if (typeof who === "string" && KEY_CARD.isKeyText(who) && typeof at === "number" && !client.kyber.has(who) && !client.asked.has(who)) listed.push(who);
  };
  // The names too, for `befriend @<name>` (the last list to name someone wins).
  const name = (who, display) => {
    if (typeof who === "string" && KEY_CARD.isKeyText(who) && typeof display === "string" && display) client.named.set(display.toLowerCase(), who);
  };
  if (msg.type === "peer_list") {
    for (const p of Array.isArray(msg.peers) ? msg.peers : []) {
      if (!p) continue;
      name(p.public_key, p.display_name);
      note(p.public_key, p.key_card_at);
    }
    // Everybody here, a hundred at a time, and whoever comes from now on.
    client.send({ type: "members_list", open: true, search: "", from: 0 });
  }
  if ((msg.type === "members" || msg.type === "members_page") && Array.isArray(msg.rows)) {
    for (const row of msg.rows) {
      if (!row || typeof row.id !== "string") continue;
      const before = client.members.get(row.id);
      client.members.set(row.id, { name: row.name, card: row.card, key: before && before.key });
      if (!before) client.send({ type: "member_key", id: row.id });
      else if (before.key) { name(before.key, row.name); note(before.key, row.card); }
    }
    if (msg.type === "members_page" && msg.more) client.send({ type: "members_list", open: true, search: "", from: msg.from + msg.rows.length });
  }
  if (msg.type === "member_key" && typeof msg.public_key === "string" && client.members.has(msg.id) && ADD_LINK.idOfKey(msg.public_key, BLAKE3.hash) === msg.id) {
    const member = client.members.get(msg.id);
    member.key = msg.public_key;
    name(member.key, member.name);
    note(member.key, member.card);
  }
  for (let i = 0; i < listed.length; i += KEY_CARD.REQUEST_MAX) {
    const keys = listed.slice(i, i + KEY_CARD.REQUEST_MAX);
    for (const k of keys) client.asked.add(k);
    client.send({ type: "key_card_request", keys });
  }
  if (msg.type === "key_cards" && Array.isArray(msg.cards)) {
    const noble = await loadNoble();
    const verify = (pub, m, sig) => { try { return !!noble.ml_dsa65.verify(sig, m, pub); } catch { return false; } };
    for (const raw of msg.cards) {
      const card = KEY_CARD.parseCard(raw);
      if (card && (await KEY_CARD.cardFor(card, card.key, verify))) client.kyber.set(card.key, card.kyber);
    }
  }
}

/** The identity key of somebody this walker writes to, by `key` or `name`, once their DM key is known too; what is known of them when it is not
 *  within `timeoutMs`. The first time it opens the member list (`noteKeyCards`). */
async function meet(client, { key = null, name = "" }, { timeoutMs = 10000 } = {}) {
  if (!client.meets) {
    client.meets = true;
    client.cardsChecked = client.cardsChecked.then(() => noteKeyCards(client, client.here)).catch(() => {});
  }
  const who = () => key || client.named.get(name.toLowerCase());
  for (const t0 = Date.now(); !client.kyber.has(who()) && Date.now() - t0 < timeoutMs; ) await new Promise((r) => setTimeout(r, 50));
  return who();
}

/** Wrap a WebSocket: JSON in and out, and game messages unwrapped. The relay
 *  delivers game messages as {"type":"system","message":"__game__:{...}"}
 *  (a private one is turned into the same shape before it is sent). The
 *  client's `kyber` map is every member's DM key from a key card checked here
 *  (`noteKeyCards`), once it writes to somebody (`meet`). */
function wrapSocket(ws) {
  const listeners = new Set();
  const moves = new MOVE_ROW.Reader();
  let at = [0, 0, 0];
  ws.binaryType = "arraybuffer";
  const client = {
    ws,
    /** Each member's DM key, by identity key, from their checked key card (`noteKeyCards`). */
    kyber: new Map(),
    /** Whether it writes to anybody, and so asks for the members' keys (`meet`). */
    meets: false,
    /** The list of who is here that ended the sign-in. */
    here: null,
    /** Members whose key card was asked for. */
    asked: new Set(),
    /** Each member of the server's list by their id: their name, their card's time, and their whole key once the
     *  server has said it (`noteKeyCards`). */
    members: new Map(),
    /** This session's token at the server, for its web requests: our own row of its list of who is here has it. */
    token: "",
    /** Each member's identity key by their display name in lowercase, for `befriend @<name>`. */
    named: new Map(),
    /** The key-card checks in progress (each `noteKeyCards`), so a caller can wait for them. */
    cardsChecked: Promise.resolve(),
    /** Send one JSON message (dropped quietly if the socket has closed). */
    send(obj) {
      if (obj.type === "game_position_update") at = obj.position;
      if (ws.readyState === 1) ws.send(JSON.stringify(obj));
    },
    /** Call fn(msg, game) for every message; game is the unwrapped game
     *  payload or null. Returns a function that removes the listener. */
    on(fn) {
      listeners.add(fn);
      return () => listeners.delete(fn);
    },
    /** Call fn(game) for every game message only. */
    onGame(fn) {
      return client.on((_m, g) => g && fn(g));
    },
    close() {
      try {
        ws.close();
      } catch {}
    },
  };
  ws.addEventListener("message", (ev) => {
    if (typeof ev.data !== "string") {
      // The movement of the players around us comes in bytes; an attack's pictures too, which no scripted player sees.
      const bytes = Buffer.from(ev.data);
      if (!MOVE_ROW.isMoves(bytes)) return;
      const game = { type: "game_moves", moves: moves.read(bytes, at), crowdedOut: MOVE_ROW.crowdedOut(bytes) };
      for (const fn of [...listeners]) fn({ type: "game_moves" }, game);
      return;
    }
    let msg;
    try {
      msg = JSON.parse(ev.data);
    } catch {
      return;
    }
    if (msg && msg.type === "peer_list") client.token = ((msg.peers || []).find((p) => p && p.upload_token) || {}).upload_token || client.token;
    client.cardsChecked = client.cardsChecked.then(() => noteKeyCards(client, msg)).catch(() => {});
    let game = null;
    if (msg && msg.type === "system" && typeof msg.message === "string" && msg.message.startsWith("__game__:")) {
      try {
        game = JSON.parse(msg.message.slice("__game__:".length));
      } catch {}
    }
    // Where we are, by which a row of movement is read (scripts/lib/move-row.js).
    if (game && game.type === "game_welcome") at = ((game.world_snapshot || []).find((e) => e.entity_id === game.player_id) || {}).position || at;
    if (game && game.type === "game_position_correction") at = game.position;
    for (const fn of [...listeners]) fn(msg, game);
  });
  return client;
}

/** Open a socket and sign in as `identity` under `name`, answering the
 *  relay's challenge. Resolves with the wrapped client once the relay lets
 *  us in (its `peer_list`); rejects with the relay's own reason otherwise.
 *  `forwardedFor`: the address this connection says it comes from
 *  (X-Forwarded-For, the --forwarded-for option); Node's WebSocket takes
 *  headers in its second argument, all but `Host`, so `asHost` (--as-host) goes
 *  through our own small client, which opens only this computer (lib/raw-ws.js). */
function signIn(serverUrl, identity, name, { timeoutMs = 20000, forwardedFor = null, asHost = null } = {}) {
  if (typeof WebSocket === "undefined") {
    return Promise.reject(new Error("this Node has no built-in WebSocket; use Node 22 or newer"));
  }
  return new Promise((resolve, reject) => {
    const { port, pathname } = new URL(serverUrl);
    const ws = asHost
      ? RAW.asWebSocket({ port: Number(port), path: pathname, host: asHost, forwardedFor })
      : forwardedFor ? new WebSocket(serverUrl, { headers: { "x-forwarded-for": forwardedFor } }) : new WebSocket(serverUrl);
    const client = wrapSocket(ws);
    let settled = false;
    const finish = (err) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      off();
      if (err) {
        client.close();
        reject(err);
      } else {
        resolve(client);
      }
    };
    const timer = setTimeout(() => finish(new Error(`the relay did not let us in within ${timeoutMs / 1000} s`)), timeoutMs);

    ws.addEventListener("open", () => {
      client.send({
        type: "identify",
        public_key: identity.publicKeyHex,
        display_name: name,
        // My key card: the only way anyone gets a key to seal to me with (key cards, 2026-10-22).
        key_card: keyCardOf(identity),
      });
    });
    ws.addEventListener("error", (e) => {
      finish(new Error(`could not reach ${serverUrl} (${(e && e.message) || "connection failed"}). Is a relay running there?`));
    });
    ws.addEventListener("close", () => finish(new Error("the relay closed the connection before letting us in")));

    const off = client.on((msg) => {
      if (msg.type === "identify_challenge" && typeof msg.nonce === "string") {
        // Prove we hold the key: sign the exact text the relay will check.
        // Signed for the address this script opened (or `--as-host`), never one the relay names.
        const audience = asHost || audienceOf(serverUrl);
        const sig = identity.sign(new TextEncoder().encode(identifyPreimage(audience, msg.nonce, identity.publicKeyHex)));
        const answer = { type: "identify_response", sig_b64: Buffer.from(sig).toString("base64"), audience };
        // The sixth new account in an hour from one address is asked for a puzzle, as the game and the website are
        // (2026-12-28: three of eight people of verify-newcomers never got in without it).
        if (msg.puzzle) answer.puzzle = PUZZLE.solve({ seed: msg.nonce, bits: msg.puzzle.bits, parts: msg.puzzle.parts });
        client.send(answer);
      } else if (msg.type === "peer_list") {
        // The relay sends the peer list once the socket is bound: we are in.
        finish(null);
      } else if (msg.type === "name_taken") {
        finish(new Error(`the relay refused the name: ${msg.message || "taken"}`));
      } else if (msg.type === "system" && typeof msg.message === "string") {
        // The relay's refusals during sign-in arrive as plain system text. A refused audience or
        // signature is one sentence since 2026-11-21 (relay/audience.rs REFUSED_AS_REACHED).
        if (/verification failed|cannot take this signature|Too many|authentication failed|banned/i.test(msg.message)) {
          finish(new Error(`the relay refused the sign-in: ${msg.message}`));
        }
      }
    });
  });
}

/** The `game_join` this script sends: the desktop app's (src/lib.rs,
 *  "game_join"), naming the relay's ship when `ship` is given so the join holds
 *  a plot (engine/home_plot.rs `add_join_fields`). A scripted player draws no
 *  home, so by default it names no door and arrives in the middle of its plot;
 *  `homeSpawn` ([x, z], plot-local metres, `--home-spawn`) names one, as a
 *  desktop player with that home does, and the relay spawns it at that door
 *  (increment 2: the walker then walks out through its own corridor). `start`
 *  (`--start`, ship homes increment 6) is the kind of home it asks for, as the
 *  game's join names its save's start (engine/home_plot.rs `add_join_fields`);
 *  none asks for the default. `wake` (`--wake`) makes it the join a respawn sends, waking at
 *  that shared respawner (engine/wake.rs `join_field`). Pure. */
function joinMessage(name, look, ship, homeSpawn = null, start = null, wake = null) {
  const msg = { type: "game_join", player_name: name, character_mode: "local", appearance: look };
  if (ship && ship.hash) msg.ship_hash = ship.hash;
  if (ship && ship.hash && Array.isArray(homeSpawn)) msg.home_spawn = [homeSpawn[0], homeSpawn[1]];
  if (typeof start === "string" && start) msg.start = start;
  if (wake) msg.wake = { place: wake };
  return msg;
}

/** Step into the shared world. Resolves with the relay's `game_welcome`
 *  (our entity id, and everyone already there). `ship`: the relay's ship
 *  (`fetchShip`), named in the join, with a home picked on it first; `start`: the kind of
 *  home asked for (`joinMessage`). */
function joinWorld(client, name, { look = LOOK, timeoutMs = 15000, ship = null, homeSpawn = null, start = null, wake = null } = {}) {
  return new Promise((resolve, reject) => {
    let off = () => {};
    const timer = setTimeout(() => {
      off();
      reject(new Error(`no game_welcome within ${timeoutMs / 1000} s`));
    }, timeoutMs);
    off = client.on((msg, game) => {
      const done = (err, value) => {
        clearTimeout(timer);
        off();
        if (err) reject(err);
        else resolve(value);
      };
      if (game && game.type === "game_welcome") done(null, game);
      else if (game && game.type === "game_line") done(new Error(`the shared world is full: number ${game.place} of ${game.of} in line`));
      else if (game && game.type === "game_join_denied") done(new Error(`the relay refused to let us into the world: ${game.message || game.reason}`));
      else if (msg.type === "system" && /has 'game' disabled/.test(msg.message || "")) done(new Error(msg.message));
    });
    // Coming in gives nobody a home: whoever names the ship picks the first free one of their kind before, as on the game's Where you live card.
    if (ship) client.send(chooseHomeMessage(start || DEFAULT_START));
    client.send(joinMessage(name, look, ship, homeSpawn, start, wake));
  });
}

/** The players' movement in a game message the relay sent: `wrapSocket` makes a `game_moves` of the
 *  bytes it comes in, with a row for each player who moved (scripts/lib/move-row.js `read` says
 *  what is in one); any other message has none. */
function movesIn(g) {
  return g.type === "game_moves" ? g.moves : [];
}

/** Log the OTHER players the relay tells us about, for a rig to read
 *  (scripts/verify-copresence.js --plots, the step-out-and-back check):
 *    in view: entity N "name" at (x, y, z)         they came, or came near
 *    player left: entity N
 *    saw entity N at (x, y, z)                     an update the relay passed on
 *  An update is logged when it is the first since that player came into view, when it
 *  is a quarter metre or more from the last one logged, or two seconds after
 *  it: enough to see every move, never 15 lines a second. `me` is our own
 *  entity id (never logged). Returns the function that stops it. */
function logOthers(client, me, log, { minMoveM = 0.25, everyS = 2 } = {}) {
  const last = new Map(); // entity id -> { pos, at }
  return client.onGame((g) => {
    if (g.type === "game_player_left" && g.player_id !== me) {
      last.delete(g.player_id);
      log(`player left: entity ${g.player_id}`);
    } else if (g.type === "game_player_joined" && g.player_id !== me) {
      // Another player came into the world. No name: they do not show us theirs.
      last.delete(g.player_id);
      log(`in view: entity ${g.player_id} "${g.name || ""}" at ${fmt((g.position || [0, 0, 0]).map(Number))}`);
    } else if (g.type === "game_in_view" && g.entity && g.entity.entity_type === "player" && g.entity.entity_id !== me) {
      // Or into our view (increment 4: the relay sends moves only to the players who have the mover in view,
      // src/relay/handlers/game_interest.rs).
      last.delete(g.entity.entity_id);
      log(`in view: entity ${g.entity.entity_id} "${(g.entity.components && g.entity.components.name) || ""}" at ${fmt((g.entity.position || [0, 0, 0]).map(Number))}`);
    } else if (g.type === "game_out_of_view" && g.entity_id !== me) {
      last.delete(g.entity_id);
      log(`out of view: entity ${g.entity_id}`);
    } else for (const id of g.crowdedOut || []) {
      last.delete(id);
      log(`out of view: entity ${id}`);
    }
    for (const m of movesIn(g)) {
      if (m.player_id === me) continue;
      const prev = last.get(m.player_id);
      const now = Date.now();
      const moved = prev ? Math.hypot(...m.position.map((v, i) => v - prev.pos[i])) : Infinity;
      if (!prev || moved >= minMoveM || now - prev.at >= everyS * 1000) {
        last.set(m.player_id, { pos: m.position, at: now });
        log(`saw entity ${m.player_id} at ${fmt(m.position)}`);
      }
    }
  });
}

// ── Paths and facing ─────────────────────────────────────────────────────────

/** The point `s` metres along the path. The path never ends: a circle goes
 *  round and round, a line goes back and forth.
 *  - circle: starts at centre + (radius, 0, 0), turning from +X towards +Z.
 *  - line: starts at centre - radius along the axis, walks to + radius, and back. */
function pathPoint(plan, s) {
  // Standing still (a builder): always the centre, which is where it stands.
  if (plan.path === "still") return plan.center.slice(0, 3);
  const [cx, cy, cz] = plan.center;
  const r = plan.radius;
  if (plan.path === "line") {
    const u = ((s % (4 * r)) + 4 * r) % (4 * r);
    const offset = u <= 2 * r ? u - r : 3 * r - u;
    return plan.axis === "z" ? [cx, cy, cz + offset] : [cx + offset, cy, cz];
  }
  const a = s / r;
  return [cx + r * Math.cos(a), cy, cz + r * Math.sin(a)];
}

/** The rotation that faces a direction of travel on the ground, in the
 *  desktop app's own encoding (net_route.rs send_game_position): a turn
 *  about the vertical axis by the camera's yaw, [0, sin(yaw/2), 0, cos(yaw/2)],
 *  where a camera at that yaw looks along (sin yaw, 0, -cos yaw)
 *  (renderer/camera.rs forward). So a desktop player walking the same way
 *  would send this same rotation. */
function facingQuat(vx, vz) {
  const yaw = Math.atan2(vx, -vz);
  return [0, Math.sin(yaw / 2), 0, Math.cos(yaw / 2)];
}

/** Where to centre the path: the --center given; or (auto) with a plot of our
 *  own, the centre that makes the path START at our spawn on it (a line runs
 *  on from there along its axis, a circle starts at centre + (radius, 0, 0));
 *  or, as a guest, the first other player already in the world, or our own
 *  spawn point. Starting at the spawn means no approach walk at all, and a
 *  walk that stays in our own home: another player's spot is inside THEIR
 *  home since increment 1b. */
function chooseCenter(opts, welcome) {
  const snap = Array.isArray(welcome.world_snapshot) ? welcome.world_snapshot : [];
  const me = snap.find((e) => e.entity_id === welcome.player_id);
  const start = me && Array.isArray(me.position) ? me.position.slice(0, 3) : [0, 1, 0];
  if (opts.center !== "auto") return { center: opts.center, start, why: "as asked" };
  // A builder (ship homes increment 5) stands where the relay put it, never beside someone else.
  if (opts.path === "still") return { center: start.slice(), start, why: "standing where the relay put us" };
  if (welcome.home_plot) {
    const r = opts.radius ?? DEFAULT_RADIUS;
    let center;
    if (opts.path === "line") center = opts.axis === "z" ? [start[0], start[1], start[2] + r] : [start[0] + r, start[1], start[2]];
    else center = [start[0] - r, start[1], start[2]];
    return { center, start, why: `starting at our own spawn on plot ${welcome.home_plot.id}` };
  }
  const other = snap.find((e) => e.entity_type === "player" && e.entity_id !== welcome.player_id && Array.isArray(e.position));
  if (other) {
    const who = (other.components && other.components.name) || `player ${other.entity_id}`;
    return { center: other.position.slice(0, 3), start, why: `around ${who}` };
  }
  return { center: start, start, why: "around our own spawn point (nobody else is in the world)" };
}

const fmt = (p) => `(${p.map((v) => v.toFixed(2)).join(", ")})`;

/** The line a walker logs when the relay corrects it (ship homes increment 4), and the pattern a
 *  rig finds it by: scripts/verify-copresence.js counts every walker's corrections with
 *  CORRECTED_RE, so the two are one place (the review of increment 4, R5: the rig matched its own
 *  /corrected to/, and rewording the line or dropping the handler left every test green).
 *  Groups: x, y, z, the reason, the correction's number. */
const CORRECTED_RE = /corrected to \(([-\d.]+), ([-\d.]+), ([-\d.]+)\) \(([a-z_]+), correction (\d+)\)/;
const correctedLine = (position, reason, seq) => `corrected to ${fmt(position.map(Number))} (${reason}, correction ${seq})`;

/** One game message for the walk: a correction (`game_position_correction`) is logged in the line
 *  the rig reads (`correctedLine`) and the walk stands where the relay holds it and walks on from
 *  there (`walk.corrected`). Returns true when the message was one. */
function onCorrection(g, walk, log) {
  if (!g || g.type !== "game_position_correction" || !Array.isArray(g.position)) return false;
  log(correctedLine(g.position, g.reason, g.seq));
  walk.corrected(Number(g.seq), g.position);
  return true;
}

/** The plot the relay gave us, as the one line the log carries (and
 *  scripts/verify-copresence.js reads): "home_plot {json}" with the welcome's
 *  {id, kind, start, origin, size} (`start` since ship homes increment 6), or
 *  "home_plot null" for a guest (no plot of the kind asked for is free, which
 *  it names when the welcome does, `home_full`), or "home_plot missing" when
 *  the welcome has no such field (a relay from before increment 1b). */
function homePlotLine(welcome) {
  if (!welcome || !("home_plot" in welcome)) return "home_plot missing (this relay hands out no plots)";
  if (welcome.home_plot === null) {
    const full = typeof welcome.home_full === "string" && START_ID_RULE.test(welcome.home_full) ? welcome.home_full : null;
    return full ? `home_plot null (no ${full} is free on the ship: a guest in the Commons)` : "home_plot null (the ship is full: a guest in the Commons)";
  }
  return `home_plot ${JSON.stringify(welcome.home_plot)}`;
}

// ── Where it lives, and a meal (ship homes increment 6, 2026-10-12) ──────────
//
// A rig asks the walker where it lives (`home`), has it choose a home (`choose-home cabin`) and
// take a crew meal at the mess hall (`take-meal`); the relay's answers are logged one line each, in
// the patterns below, which scripts/verify-copresence.js --starts reads.

/** "home: c1 cabin; free cabin 15, homestead 12" or "home: none; free ...": a `game_home` answer
 *  (crates/humanity-ship/src/starts.rs HomeAnswer). Groups: the plot ("none" for none), its kind, the free list. */
const HOME_RE = /\bhome: (\S+?)(?: (\S+))?; free (.*)$/;
/** "home chosen: c2 cabin". Groups: the plot, its kind. */
const HOME_CHOSEN_RE = /\bhome chosen: (\S+) (\S+)$/;
/** "home moved: r0-20-1 homestead". Groups: the plot, its kind. */
const HOME_MOVED_RE = /\bhome moved: (\S+) (\S+)$/;
/** "home refused: full: No cabin is free ...". Groups: the refusal (starts.rs HomeRefusal), its words. */
const HOME_REFUSED_RE = /\bhome refused: ([a-z_]+): (.*)$/;
/** A welcome's free homes, for a guest: "home free: cabin 16, homestead 0". Group: the list. */
const HOME_FREE_RE = /\bhome free: (.*)$/;
/** "home open to: everybody": who may come into the home held, in every answer about it. Group: who. */
const HOME_GUESTS_RE = /\bhome open to: ([a-z]+)$/;
/** "home copied: r0-30-0, 17102 bytes, 88 machines, name \"\"": what `copy-home` found and now shows as its own.
 *  Groups: the plot, the bytes, the machines, the name in it. */
const HOME_COPIED_RE = /\bhome copied: (\S+), (\d+) bytes, (\d+) machines, name "(.*)"$/;
/** "meal taken: ration_basic_0". Group: the item. */
const MEAL_TAKEN_RE = /\bmeal taken: (\S+)$/;
/** "meal refused: not_yet" (and anything after). Group: why. */
const MEAL_REFUSED_RE = /\bmeal refused: ([a-z_]+)/;

/** The `game_home_request` the `home` command sends: where do I live, and what is free? Pure. */
function homeRequestMessage() {
  return { type: HOME_REQUEST };
}

/** The `game_choose_home` the `choose-home` command sends. Pure. */
function chooseHomeMessage(start) {
  return { type: CHOOSE_HOME, start };
}

/** The `game_move_home` the `move-home` command sends. Pure. */
function moveHomeMessage(plot) {
  return { type: MOVE_HOME, plot };
}

/** What the server shows of the open home on `plot`, sent back as the rooms of the home we hold, which has to be open to everybody too.
 *  `token`: this session's at the server. Answers what the copy is. */
async function copyHome(serverUrl, token, plot) {
  const url = serverUrl.replace(/^ws/, "http").replace(/\/ws$/, "") + HOME_COPY;
  const headers = { [TOKEN_HEADER]: token };
  const ok = async (answer) => {
    if (!answer.ok) throw new Error(`${answer.status} ${await answer.text()}`);
    return answer;
  };
  const packed = Buffer.from(await (await ok(await fetch(`${url}/${plot}`, { headers }))).arrayBuffer());
  await ok(await fetch(url, { method: "POST", headers, body: packed }));
  const copy = JSON.parse(zlib.inflateSync(packed).toString("utf8"));
  return { bytes: packed.length, name: String(copy.name ?? ""), machines: ((copy.machines && copy.machines.instances) || []).length };
}

/** The `game_home_guests` the `open-home` command sends. Pure. */
function homeGuestsMessage(who) {
  return { type: HOME_GUESTS, who };
}

/** "cabin 15, homestead 12": each OFFERED start of an answer with how many are free (a start not
 *  offered cannot be chosen, so it is left out). Pure. */
function freeList(starts) {
  const list = (Array.isArray(starts) ? starts : []).filter((s) => s && s.offered === true && typeof s.id === "string");
  return list.map((s) => `${s.id} ${Number.isFinite(Number(s.free)) ? Number(s.free) : 0}`).join(", ") || "nothing";
}

/** The lines a `game_home` answer is logged as: "home chosen: ..." for a choice made, "home
 *  moved: ..." for a move made, "home
 *  refused: <why>: <words>" for a refusal, and "home: ...; free ..." whenever it says where we live
 *  or what is free (a refusal that says neither, `again` or `no_ship`, is only its own line). [] for
 *  any other message. Pure. */
function homeAnswerLines(g) {
  if (!g || g.type !== HOME_ANSWER) return [];
  const lines = [];
  const plot = g.plot && typeof g.plot === "object" && typeof g.plot.id === "string" ? g.plot : null;
  if (g.chose === true && plot) lines.push(`home chosen: ${plot.id} ${plot.kind}`);
  if (g.moved === true && plot) lines.push(`home moved: ${plot.id} ${plot.kind}`);
  if (typeof g.refused === "string" && g.refused) lines.push(`home refused: ${g.refused}: ${typeof g.message === "string" ? g.message : ""}`);
  const starts = Array.isArray(g.starts) ? g.starts : [];
  if (plot || starts.length) lines.push(`home: ${plot ? `${plot.id} ${plot.kind}` : "none"}; free ${freeList(starts)}`);
  if (GUESTS.includes(g.guests)) lines.push(`home open to: ${g.guests}`);
  return lines;
}

/** For a guest's welcome that lists the free homes (`home_free`, ship homes increment 6): "home
 *  free: cabin 16, homestead 0"; null for anyone else. Pure. */
function homeFreeLine(welcome) {
  const free = welcome && welcome.home_plot === null && welcome.home_free;
  if (!free || typeof free !== "object") return null;
  const parts = Object.entries(free).filter(([id, n]) => START_ID_RULE.test(id) && Number.isFinite(Number(n))).map(([id, n]) => `${id} ${Number(n)}`);
  return parts.length ? `home free: ${parts.join(", ")}` : null;
}

/** The food stores a welcome's snapshot lists (entity_type "food_store"), as { id, position }.
 *  Stores never move, and every one is in every welcome (game_interest.rs `snapshot_for`). Pure. */
function foodStoresIn(welcome) {
  const snap = Array.isArray(welcome && welcome.world_snapshot) ? welcome.world_snapshot : [];
  return snap.filter(isFoodStore).map((e) => ({ id: e.entity_id, position: e.position.slice(0, 3).map(Number) }));
}

/** True for a snapshot entry (or a `game_in_view` entity) that is a food store with a place. */
function isFoodStore(e) {
  return !!e && e.entity_type === "food_store" && Number.isSafeInteger(e.entity_id) && Array.isArray(e.position) && e.position.length >= 3;
}

/** True when a thing whose point is at height `thingY` stands on the storey of a person whose eyes
 *  are at `eyeY`: from half a metre under their feet to 2.5 m over them (crates/humanity-ship/src/moves.rs
 *  `on_my_storey`, the relay's rule). Pure. */
function onMyStorey(eyeY, thingY) {
  const rise = thingY - (eyeY - EYE_HEIGHT_M);
  return rise >= -STOREY_BAND_BELOW_M && rise <= STOREY_M - STOREY_BAND_BELOW_M;
}

/** The nearest of `stores` within `reach` metres of `pos` (the walker's eyes) and on its floor
 *  (`onMyStorey`), or null: what the relay would take a meal from. Pure. */
function nearestStore(stores, pos, reach = INTERACT_REACH_M) {
  let best = null;
  for (const s of stores) {
    const d = Math.hypot(s.position[0] - pos[0], s.position[1] - pos[1], s.position[2] - pos[2]);
    if (d <= reach && onMyStorey(pos[1], s.position[1]) && (!best || d < best.distance)) best = { ...s, distance: d };
  }
  return best;
}

/** The `game_interact` a `take-meal` sends to a store (msg_handlers.rs `handle_game_interact`,
 *  ship_stores.rs `take_meal`). Pure. */
function takeMealMessage(entityId) {
  return { type: "game_interact", entity_id: entityId, action: "take_meal" };
}

/** The line a meal's answer is logged as: "meal taken: <item>" (the relay names the meal's item,
 *  fleet_ledger.rs `take_meal_and_record`) or "meal refused: <why>" (ship_stores.rs `take_meal`'s
 *  errors: too_far, not_yet, empty, ...); null for any other message. Pure. */
function mealLine(g) {
  if (!g || g.type !== "game_interact_result" || g.action !== "take_meal") return null;
  if (g.success === true) return `meal taken: ${typeof g.meal_item === "string" && g.meal_item ? g.meal_item : "a_meal"}`;
  const why = typeof g.error === "string" && /^[a-z_]+$/.test(g.error) ? g.error : "unknown";
  return `meal refused: ${why}${g.error === "not_yet" && Number.isFinite(Number(g.next_meal_in_s)) ? ` (the next in ${Math.ceil(Number(g.next_meal_in_s))} game s)` : ""}`;
}

/** The OTHER players already in the world when we joined, as the welcome's
 *  snapshot gives them, one line each for a rig to read: "player present:
 *  entity N "name" at (x, y, z)" (scripts/verify-copresence.js, the meeting in
 *  the Commons: a player standing still sends no updates, so the relay's word in
 *  the welcome is how the walker sees them). Pure. */
function presentLines(welcome) {
  const snap = Array.isArray(welcome && welcome.world_snapshot) ? welcome.world_snapshot : [];
  return snap
    .filter((e) => e.entity_type === "player" && e.entity_id !== welcome.player_id && Array.isArray(e.position))
    .map((e) => `player present: entity ${e.entity_id} "${(e.components && e.components.name) || ""}" at ${fmt(e.position.map(Number))}`);
}

/** The sender's own steady clock, in seconds (THE TIMESTAMP RULE, top of
 *  this file). performance.now() counts from this process's start and never
 *  jumps when the wall clock is changed. Kept above zero, since a stamp of 0
 *  means "no clock". */
const senderClockS = () => Math.max(performance.now() / 1000, 0.001);

/** The walk itself, with no timers and no socket, so a test can drive it
 *  with a made-up clock. `startS` is the sender's clock (seconds) at the
 *  first update. Every update it hands back is a complete
 *  game_position_update message.
 *
 *  - here(): standing still where we are, stamped with the current clock.
 *    Sent once before the first step.
 *  - next(nowS): move on by the time since the last update and return
 *    { msg, reachedPath }. The clock advances by exactly the time step the
 *    movement used, so msg.velocity = distance moved / stamp difference.
 *  - stopped(nowS): one last update standing still (velocity zero), so
 *    nobody's screen keeps sliding the figure on along its last velocity. */
function makeWalk(plan, start, startS) {
  let pos = start.slice();
  let facing = [0, 0, 0, 1];
  let travelled = 0; // metres along the path, once on it
  let clockS = startS; // the timestamp of the last update handed out
  const target = pathPoint(plan, 0);
  const gap = Math.hypot(target[0] - pos[0], target[1] - pos[1], target[2] - pos[2]);
  // The approach: through the route's points, in order (`plan.route`, increment 2: out of our
  // home through its door and corridor), then to the start of the path. With no route it is
  // the one straight leg it always was, walked in about APPROACH_SECONDS; a route is walked at
  // `plan.routeSpeed` (else the walking speed), a person's pace through doors and corridors.
  const route = Array.isArray(plan.route) ? plan.route : [];
  const legs = [...route.map((p) => p.slice()), target];
  let leg = 0;
  const approachM = legs.reduce((acc, p, i) => acc + Math.hypot(...p.map((v, k) => v - (i ? legs[i - 1] : start)[k])), 0);
  let onPath = route.length === 0 && gap < 0.01;
  const approachSpeed = Math.min(route.length ? plan.routeSpeed || plan.speed : Math.max(plan.speed, gap / APPROACH_SECONDS), MAX_SPEED_MPS);
  // The newest correction the relay sent and we stood at (increment 4): every update says it, so
  // the relay can tell the updates sent before it from those after.
  let applied = 0;

  const update = (velocity) => ({
    type: "game_position_update",
    position: pos.slice(),
    rotation: facing.slice(),
    velocity,
    timestamp: clockS, // the sender clock, SECONDS (THE TIMESTAMP RULE)
    correction: applied,
  });

  return {
    gap,
    approachM,
    target,
    onPath: () => onPath,
    position: () => pos.slice(),
    here: () => update([0, 0, 0]),
    /** The relay corrected us (`game_position_correction`, increment 4): stand where it holds
     *  us, say so in every update from now on, and walk back to where the path is now. */
    corrected(seq, at) {
      if (!(seq > applied) || !Array.isArray(at) || at.length !== 3) return false;
      applied = seq;
      pos = at.map(Number);
      if (onPath) {
        onPath = false;
        legs.length = 0;
        legs.push(pathPoint(plan, travelled));
        leg = 0;
      }
      return true;
    },
    next(nowS) {
      // The time step: how long since the last update, by the same clock the
      // stamps come from. (At least a millisecond, so a velocity never
      // divides by zero; the stamp then moves on by that same millisecond.)
      const dt = Math.max(0.001, nowS - clockS);
      clockS += dt;
      let next;
      let reachedPath = false;
      if (!onPath) {
        // This step's distance along the approach, through as many of its points as it reaches
        // (never more than MAX_STEP_M, the relay's rule, even after a long pause).
        let budget = Math.min(approachSpeed * dt, MAX_STEP_M);
        next = pos.slice();
        while (!onPath) {
          const t = legs[leg];
          const d = Math.hypot(t[0] - next[0], t[1] - next[1], t[2] - next[2]);
          if (d > budget) {
            next = next.map((v, i) => v + ((t[i] - v) * budget) / d);
            break;
          }
          next = t.slice();
          budget -= d;
          leg += 1;
          if (leg >= legs.length) {
            // At the start of the path: the rest of this step is not walked (it never was).
            onPath = true;
            reachedPath = true;
          }
        }
      } else {
        // At most MAX_STEP_M along the path per update. Along a circle or a
        // line, the straight distance between two points is never more than
        // the distance walked between them, so the step is at most 90 m too,
        // under the relay's 100 m limit even after a long pause.
        travelled += Math.min(plan.speed * dt, MAX_STEP_M);
        next = pathPoint(plan, travelled);
      }
      // The velocity is the real one: how far this step went, over the same
      // time step the stamp moved on by.
      const velocity = next.map((v, i) => (v - pos[i]) / dt);
      pos = next;
      if (Math.hypot(velocity[0], velocity[2]) > 1e-3) facing = facingQuat(velocity[0], velocity[2]);
      return { msg: update(velocity), reachedPath };
    },
    stopped(nowS) {
      // Stamped later than the last update, never at the same instant.
      clockS = Math.max(nowS, clockS + 0.001);
      return update([0, 0, 0]);
    },
  };
}

/** Walk `plan` from `start`, sending game_position_update SEND_HZ times a
 *  second. Returns { stop(), position(), sent() }. stop() sends one last
 *  update standing still (makeWalk's stopped()). */
function startWalking(client, plan, start, log) {
  let sent = 0;
  const walk = makeWalk(plan, start, senderClockS());
  const route = Array.isArray(plan.route) ? plan.route : [];
  if (route.length) {
    // One line the rig reads (scripts/verify-copresence.js, the meeting in the Commons).
    log(`walking the route through ${route.length} points (${walk.approachM.toFixed(1)} m at ${(plan.routeSpeed || plan.speed).toFixed(2)} m/s) to the start of the path ${fmt(walk.target)}`);
  } else if (!walk.onPath()) log(`walking ${walk.gap.toFixed(1)} m to the start of the path ${fmt(walk.target)}`);
  else log(`on the path at ${fmt(start)}`);

  const send = (msg) => {
    client.send(msg);
    sent++;
  };

  // "Here I am", standing still, before the first step.
  send(walk.here());

  const tick = () => {
    const { msg, reachedPath } = walk.next(senderClockS());
    if (reachedPath) log(`on the path at ${fmt(msg.position)}`);
    send(msg);
  };

  const timer = setInterval(tick, 1000 / SEND_HZ);
  const status = setInterval(() => log(`walking: ${sent} updates sent, now at ${fmt(walk.position())}`), 15000);

  return {
    position: () => walk.position(),
    sent: () => sent,
    corrected: (seq, at) => walk.corrected(seq, at),
    stop() {
      clearInterval(timer);
      clearInterval(status);
      send(walk.stopped(senderClockS()));
    },
  };
}

// ── Saying one line in chat ──────────────────────────────────────────────────

/** Post `text` in #global, signed. A brand-new name has to wait before
 *  posting in public (relay.rs NEW_IDENTITY_GRACE_SECS); when the relay says
 *  so, wait the time it names and try once more. */
function sayInChat(client, identity, name, text, log) {
  let retried = false;
  let retryTimer = null;
  const attempt = () => client.send(buildChatMessage(identity, name, text, Date.now()));
  const off = client.on((msg) => {
    if (msg.type === "chat" && msg.from === identity.publicKeyHex && msg.content === text) {
      log(`said in #${CHAT_CHANNEL}: "${text}"`);
      off();
    } else if (msg.type === "system" && typeof msg.message === "string") {
      const wait = msg.message.match(/New accounts wait .*Try again in (\d+)s/);
      if (wait && !retried) {
        retried = true;
        const secs = Number(wait[1]) + 1;
        log(`the relay makes a new name wait before posting in public; trying again in ${secs} s`);
        retryTimer = setTimeout(attempt, secs * 1000);
      } else if (/^Message rejected/.test(msg.message)) {
        log(`chat refused: ${msg.message}`);
        off();
      }
    }
  });
  attempt();
  return () => {
    off();
    clearTimeout(retryTimer);
  };
}

// ── Building in the shared world (ship homes increment 5, 2026-10-05) ────────
//
// The messages, their fields and their rules are the contract's, crates/humanity-systems/src/construction/
// shared.rs (`ToRelay`, `FromRelay`, `Permit`); the tests in scripts/tests/second-player.test.js
// read that file and hold the messages here to it.

/** The blueprints file the relay reads (its own copy of the tree's data/, scripts/lib/
 *  throwaway-relay.js), and so the one a scripted build takes its sizes from. */
const BLUEPRINTS_RON = path.join(REPO, "data", "blueprints", "basic.ron");
/** A blueprint id as the contract caps it (shared.rs MAX_BLUEPRINT_ID_LEN, 64 bytes). */
const BLUEPRINT_ID_RULE = /^[a-z0-9_]{1,64}$/;
/** A frame of the ship (crates/humanity-ship/src/build_frames.rs): a plot or a shared space, by its id, at most
 *  shared.rs MAX_FRAME_LEN (64) bytes in all. A planet site (`site:`) is not built through here. */
const FRAME_RULE = /^(plot|zone):[A-Za-z0-9_-]{1,59}$/;
/** A plot's own id, as a permit names it (`p3`, never `plot:p3`; shared.rs `Permit::plot`). */
const PLOT_ID_RULE = /^[A-Za-z0-9_-]{1,64}$/;
/** A member's identity key on a command line: hex, an even number of digits, at most the
 *  longest issuer a permit note may carry (net/household.rs ISSUER_MAX_LEN, 8,192). A Dilithium3
 *  key is 3,904; the lower bound only keeps a typing slip from passing for one. */
const MEMBER_KEY_RULE = /^(?:[0-9a-fA-F]{2}){32,4096}$/;
/** The longest a household permit may run, days: build_permission.rs PERMIT_MAX_DAYS, the relay's
 *  pq_crypto.rs PLOT_PERMIT_MAX_DAYS (the operator, 2026-10-05: no endless permits). */
const PERMIT_MAX_DAYS = 90;
/** The permit's signature domain: pq_crypto.rs PLOT_PERMIT_DOMAIN (v2 since ship homes 5b: the
 *  words name a serial, so the giver can take a permit back; v4: they say what it lets its holder do). */
const PERMIT_DOMAIN = "hum/permit/v4";
/** What a permit may let its holder do: pq_crypto.rs PLOT_PERMIT_MAY. */
const PERMIT_MAY = ["come_in", "build", "live"];
/** A permit's serial: 16 bytes in lowercase hex (pq_crypto.rs `friend_cert_serial_ok`, the
 *  friendship pass's shape: both are withdrawn through the same list). */
const PERMIT_SERIAL_RULE = /^[0-9a-f]{32}$/;
/** f32's pi/2, the step `placement::quarter_turn` multiplies by (std::f32::consts::FRAC_PI_2). */
const F32_FRAC_PI_2 = Math.fround(Math.PI / 2);

/** Split `text` at `sep` where it stands outside every string and bracket (RON). */
function splitTopLevel(text, sep) {
  const out = [];
  let depth = 0;
  let inStr = false;
  let from = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (inStr) {
      if (c === "\\") i++;
      else if (c === '"') inStr = false;
    } else if (c === '"') inStr = true;
    else if (c === "(" || c === "[" || c === "{") depth++;
    else if (c === ")" || c === "]" || c === "}") depth--;
    else if (c === sep && depth === 0) {
      out.push(text.slice(from, i));
      from = i + 1;
    }
  }
  out.push(text.slice(from));
  return out.map((s) => s.trim()).filter(Boolean);
}

/** Every blueprint in the text of a blueprints RON file (data/blueprints/basic.ron), by id: its
 *  name, category, size [x, y, z] metres, build time (s), materials [[item, count]] and whether
 *  it is `shared` (unset is false, as the game's serde default). Comments are skipped wherever
 *  they stand and whatever brackets they hold; the fields are read at each entry's top level, so
 *  a nested value never stands in for one. Pure. */
function readBlueprints(text) {
  // Line comments out, strings kept whole.
  const src = String(text);
  let clean = "";
  for (let i = 0, inStr = false; i < src.length; i++) {
    const c = src[i];
    if (inStr) {
      clean += c;
      if (c === "\\" && i + 1 < src.length) clean += src[++i];
      else if (c === '"') inStr = false;
    } else if (c === '"') {
      inStr = true;
      clean += c;
    } else if (c === "/" && src[i + 1] === "/") {
      while (i < src.length && src[i] !== "\n") i++;
      clean += "\n";
    } else {
      clean += c;
    }
  }
  const out = new Map();
  const str = (v) => (v && v.startsWith('"') ? JSON.parse(v) : null);
  const entry = (body) => {
    const f = {};
    for (const field of splitTopLevel(body, ",")) {
      const k = field.indexOf(":");
      if (k > 0) f[field.slice(0, k).trim()] = field.slice(k + 1).trim();
    }
    const id = str(f.id);
    if (!id) return;
    const tuple = (v) => (v && /^\(.*\)$/s.test(v) ? splitTopLevel(v.slice(1, -1), ",").map(Number) : null);
    out.set(id, {
      id,
      name: str(f.name) || id,
      category: str(f.category) || "",
      size: tuple(f.size),
      build_time: f.build_time === undefined ? null : Number(f.build_time),
      materials: [...String(f.materials || "").matchAll(/\(\s*"([^"]*)"\s*,\s*(\d+)\s*\)/g)].map((m) => [m[1], Number(m[2])]),
      shared: f.shared === "true",
    });
  };
  // Each "(" one bracket inside the file's outer "[" opens a blueprint.
  let depth = 0;
  let start = -1;
  for (let i = 0, inStr = false; i < clean.length; i++) {
    const c = clean[i];
    if (inStr) {
      if (c === "\\") i++;
      else if (c === '"') inStr = false;
    } else if (c === '"') inStr = true;
    else if (c === "(" || c === "[") {
      depth++;
      if (c === "(" && depth === 2) start = i;
    } else if (c === ")" || c === "]") {
      if (c === ")" && depth === 2 && start >= 0) {
        entry(clean.slice(start + 1, i));
        start = -1;
      }
      depth--;
    }
  }
  return out;
}

/** A whole quarter turn about the vertical as a quaternion [x, y, z, w], exactly as the game's
 *  placement makes it (crates/humanity-systems/src/construction/placement.rs `quarter_turn`: glam's
 *  `Quat::from_rotation_y((t % 4) as f32 * FRAC_PI_2)`, which is (0, sin(a/2), 0, cos(a/2)),
 *  all in f32). The relay keeps exactly this turn for a build within half a degree of it. */
function quarterTurn(t) {
  const turns = ((Math.trunc(Number(t)) % 4) + 4) % 4;
  const a = Math.fround(Math.fround(turns) * F32_FRAC_PI_2);
  const half = Math.fround(a * 0.5);
  return [0, Math.fround(Math.sin(half)), 0, Math.fround(Math.cos(half))];
}

/** The whole quarter turn (0 to 3) nearest a turn about the vertical [x, y, z, w], either sign. */
function turnOf(q) {
  const yaw = 2 * Math.atan2(Number(q[1]), Number(q[3]));
  return ((Math.round(yaw / (Math.PI / 2)) % 4) + 4) % 4;
}

/** A permit as a build or an unbuild carries it: the JSON a `permit` line logged (shared.rs
 *  `Permit`: issuer, aud, plot, grantee, may, serial, expiry, sig). */
function parsePermitJson(text) {
  let p = null;
  try {
    p = JSON.parse(text);
  } catch {}
  const ok =
    p &&
    typeof p === "object" &&
    typeof p.issuer === "string" &&
    typeof p.aud === "string" &&
    typeof p.plot === "string" &&
    typeof p.grantee === "string" &&
    PERMIT_MAY.includes(p.may) &&
    typeof p.serial === "string" &&
    Number.isInteger(p.expiry) &&
    p.expiry >= 0 &&
    typeof p.sig === "string";
  if (!ok) throw new Error(`a permit must be the JSON a "permit" line logged: {"issuer", "aud", "plot", "grantee", "may", "serial", "expiry", "sig"}, got ${text}`);
  return { issuer: p.issuer, aud: p.aud, plot: p.plot, grantee: p.grantee, may: p.may, serial: p.serial, expiry: p.expiry, sig: p.sig };
}

/** One line of the walker's input, as a command: { kind: "build", blueprint, frame, local:
 *  [x, y, z], turns, permit }, { kind: "unbuild", pieceId, permit }, { kind: "permit", plot,
 *  grantee, days, may }, { kind: "befriend", key }, { kind: "give-permit", key, plot, days, may }, { kind:
 *  "home" }, { kind: "choose-home", start }, { kind: "move-home", plot }, { kind: "open-home", who }, { kind: "copy-home", plot },
 *  { kind: "take-meal" }, { kind: "stop" }, or null for
 *  an empty line. Throws, saying what it wants, for anything else (see the
 *  HELP text). Pure. */
function parseCommand(line) {
  const text = String(line ?? "").trim();
  if (!text) return null;
  // A permit rides at the end of a build or an unbuild: "... permit {json}".
  let head = text;
  let permit = null;
  const at = text.indexOf(" permit {");
  if (at >= 0) {
    permit = parsePermitJson(text.slice(at + " permit ".length).trim());
    head = text.slice(0, at).trim();
  }
  const words = head.split(/\s+/);
  const verb = words[0];
  if (verb === "stop" && words.length === 1 && !permit) return { kind: "stop" };
  if (verb === "build") {
    const wants = `build wants "build <blueprint>@<frame>:<x>,<y>,<z>,<turns>" (e.g. build wood_wall@plot:r0-32-0:46,0.2,36,1), got "${head}"`;
    const m = words.length === 2 ? words[1].match(/^([^@]+)@(.+):([^:]+)$/) : null;
    if (!m || !BLUEPRINT_ID_RULE.test(m[1])) throw new Error(wants);
    const [, blueprint, frame, nums] = m;
    if (!FRAME_RULE.test(frame)) throw new Error(`the frame must be plot:<id> or zone:<id> (crates/humanity-ship/src/build_frames.rs), got "${frame}"`);
    const v = nums.split(",").map((s) => s.trim());
    if (v.length !== 4 || !v.every((s) => s !== "" && Number.isFinite(Number(s)))) throw new Error(wants);
    const [x, y, z, t] = v.map(Number);
    if (!Number.isInteger(t) || t < 0 || t > 3) throw new Error(`turns must be 0, 1, 2 or 3 (quarter turns about the vertical), got ${v[3]}`);
    return { kind: "build", blueprint, frame, local: [x, y, z], turns: t, permit };
  }
  if (verb === "unbuild") {
    if (words.length !== 2 || !/^\d+$/.test(words[1]) || Number(words[1]) < 1 || !Number.isSafeInteger(Number(words[1]))) {
      throw new Error(`unbuild wants a piece number, e.g. "unbuild 12", got "${head}"`);
    }
    return { kind: "unbuild", pieceId: Number(words[1]), permit };
  }
  if (verb === "permit" && !permit) {
    const [, plot, grantee, daysText, may = "build"] = words;
    const days = Number(daysText);
    if (words.length < 4 || words.length > 5 || !PLOT_ID_RULE.test(plot || "") || !grantee || !Number.isFinite(days) || !PERMIT_MAY.includes(may)) {
      throw new Error(`permit wants "permit <plot id> <grantee did:hum> <days> [${PERMIT_MAY.join("|")}]" (the plot's own id, r0-32-0, not plot:r0-32-0), got "${head}"`);
    }
    if (!(days > 0 && days <= PERMIT_MAX_DAYS)) throw new Error(`a household permit lasts at most ${PERMIT_MAX_DAYS} days (and more than none), got ${daysText}`);
    return { kind: "permit", plot, grantee, days, may };
  }
  // Private messages (ship homes 5b): a member is named by their identity key in hex, as the
  // relay's member list names them; it is kept in lowercase, the way every app writes it. Or by
  // "@" and their display name, looked up in the member lists when the command runs.
  if (verb === "befriend" && !permit) {
    if (words.length === 2 && /^@\S+$/.test(words[1])) return { kind: "befriend", name: words[1].slice(1) };
    if (words.length !== 2 || !MEMBER_KEY_RULE.test(words[1])) {
      throw new Error(`befriend wants "befriend <their identity key in hex>" or "befriend @<their name>", got "${head.slice(0, 80)}${head.length > 80 ? "..." : ""}"`);
    }
    return { kind: "befriend", key: words[1].toLowerCase() };
  }
  if (verb === "give-permit" && !permit) {
    const [, key, plot, daysText, may = "build"] = words;
    const days = Number(daysText);
    if (words.length < 4 || words.length > 5 || !MEMBER_KEY_RULE.test(key || "") || !PLOT_ID_RULE.test(plot || "") || !Number.isFinite(days) || !PERMIT_MAY.includes(may)) {
      throw new Error(`give-permit wants "give-permit <their identity key in hex> <plot id> <days> [${PERMIT_MAY.join("|")}]" (the plot's own id, r0-32-0, not plot:r0-32-0), got "${head.slice(0, 80)}${head.length > 80 ? "..." : ""}"`);
    }
    if (!(days > 0 && days <= PERMIT_MAX_DAYS)) throw new Error(`a household permit lasts at most ${PERMIT_MAX_DAYS} days (and more than none), got ${daysText}`);
    return { kind: "give-permit", key: key.toLowerCase(), plot, days, may };
  }
  // Where it lives, and a meal (ship homes increment 6).
  if (verb === "home" && !permit) {
    if (words.length !== 1) throw new Error(`home takes nothing after it, got "${head}"`);
    return { kind: "home" };
  }
  if (verb === "choose-home" && !permit) {
    if (words.length !== 2 || !START_ID_RULE.test(words[1])) {
      throw new Error(`choose-home wants "choose-home <start id>" (a row of data/homes/starts.ron, such as cabin or homestead), got "${head.slice(0, 80)}"`);
    }
    return { kind: "choose-home", start: words[1] };
  }
  if (verb === "move-home" && !permit) {
    if (words.length !== 2 || !/^[a-z0-9-]{1,32}$/.test(words[1])) {
      throw new Error(`move-home wants "move-home <plot id>" (such as r0-20-1), got "${head.slice(0, 80)}"`);
    }
    return { kind: "move-home", plot: words[1] };
  }
  if (verb === "open-home" && !permit) {
    if (words.length !== 2 || !GUESTS.includes(words[1])) throw new Error(`open-home wants "open-home <${GUESTS.join("|")}>", got "${head.slice(0, 80)}"`);
    return { kind: "open-home", who: words[1] };
  }
  if (verb === "copy-home" && !permit) {
    if (words.length !== 2 || !/^[a-z0-9-]{1,32}$/.test(words[1])) throw new Error(`copy-home wants "copy-home <plot id>" (such as r0-20-1), got "${head.slice(0, 80)}"`);
    return { kind: "copy-home", plot: words[1] };
  }
  if (verb === "take-meal" && !permit) {
    if (words.length !== 1) throw new Error(`take-meal takes nothing after it, got "${head}"`);
    return { kind: "take-meal" };
  }
  throw new Error(`unknown command "${head.slice(0, 80)}" (build, unbuild, permit, befriend, give-permit, home, choose-home, move-home, open-home, copy-home, take-meal or stop)`);
}

/** The `game_build` a build command sends (shared.rs `ToRelay::Build`): the pose as given, the
 *  turn as the game's placement makes it, the size the blueprint's own from `blueprints`
 *  (`readBlueprints`). Throws for a blueprint the file does not have. Pure. */
function buildMessage(cmd, reqId, blueprints) {
  const bp = blueprints.get(cmd.blueprint);
  if (!bp || !Array.isArray(bp.size) || bp.size.length !== 3) throw new Error(`no blueprint "${cmd.blueprint}" in data/blueprints/basic.ron`);
  const msg = {
    type: "game_build",
    req_id: reqId,
    frame: cmd.frame,
    blueprint_id: cmd.blueprint,
    position: cmd.local.slice(0, 3),
    rotation: quarterTurn(cmd.turns),
    scale: bp.size.slice(),
  };
  if (cmd.permit) msg.permit = cmd.permit;
  return msg;
}

/** The `game_unbuild` an unbuild command sends (shared.rs `ToRelay::Unbuild`). Pure. */
function unbuildMessage(cmd, reqId) {
  const msg = { type: "game_unbuild", req_id: reqId, piece_id: cmd.pieceId };
  if (cmd.permit) msg.permit = cmd.permit;
  return msg;
}

// ── The pace of what goes to the relay ──────────────────────────────────────
//
// The relay takes one build and one take-down from a player each 200 ms (src/relay/handlers/
// msg_handlers.rs `perception_rate_allows`, PERCEPTION_MIN_INTERVAL_MS) and answers one that comes
// sooner `rate_limited`, keeping nothing. The game paces itself under that (src/engine/
// shared_build.rs `send_next`), and so does this walker, with the contract's own numbers
// (crates/humanity-systems/src/construction/shared.rs). The first --build run (2026-10-05) is why: the rig asks
// for the builder's wall the moment its foundation is kept, the walker sent it a few milliseconds
// later, and the relay turned it away, so the wall the rig was to watch go up never existed.

/** At most one build or take-down this often, milliseconds (shared.rs SEND_INTERVAL_MS). */
const SEND_INTERVAL_MS = 250;
/** One the relay turned away as `rate_limited` goes again after this, milliseconds (shared.rs
 *  RATE_LIMITED_RETRY_MS). */
const RATE_LIMITED_RETRY_MS = 500;
/** How many times one request goes again for `rate_limited` before that refusal is taken as its
 *  answer. The game counts none (an unanswered build settles on its own clock, shared.rs
 *  PENDING_TIMEOUT_S); a rig waits 8 s for each answer (verify-copresence.js BUILD_ANSWER_MS), and
 *  five more sends take about 3 s. */
const RATE_LIMITED_TRIES = 5;

/**
 * The builds and take-downs a rig asks this walker for, on their way to the relay at the game's
 * pace: each gets the next req_id; at most one goes every SEND_INTERVAL_MS, first one the relay
 * turned away for pace that is due again, then the rest in the order they were asked (the game
 * sends take-downs before builds; a rig expects its own order); one turned away for pace goes
 * again, the same message, RATE_LIMITED_RETRY_MS after that answer, at most RATE_LIMITED_TRIES
 * times. Its first send is said in the "sent" line a rig reads (SENT_RE), a turn-away in a line of
 * its own (TOO_SOON_RE: never the "refused" line, which a rig takes for the answer) and a second
 * send in another (RESENT_RE).
 *
 * `send(message)` puts a message on the socket and `log(line)` writes a line; `now`, `setTimer` and
 * `clearTimer` are the clock and its timers (a test passes made-up ones). Returns { build(cmd,
 * blueprints), unbuild(cmd) } (`parseCommand`'s commands; each returns its req_id, and build
 * throws, asking nothing, for a blueprint `blueprints` does not have), heard(g) (each relay
 * message, from `logBuilds`: the line to write INSTEAD of its usual one, or null) and stop().
 */
function makeRequests({ send, log, now = () => performance.now(), setTimer = setTimeout, clearTimer = clearTimeout }) {
  let nextReq = 1;
  // Asked for and not sent yet, in order: { req, kind, message, line }.
  const queue = [];
  // Sent and not answered, by req_id: the same, with how often it went again and when it is due
  // to go again (null when it waits for an answer).
  const out = new Map();
  // The next request may go then.
  let nextAt = -Infinity;
  let timer = null;
  let stopped = false;

  /** Set the one timer for when the next request may go: the first one due again, or the next
   *  turn when one waits to be sent. */
  const arm = () => {
    if (timer !== null) clearTimer(timer);
    timer = null;
    if (stopped) return;
    let at = queue.length ? nextAt : Infinity;
    for (const r of out.values()) if (r.again !== null) at = Math.min(at, Math.max(r.again, nextAt));
    if (at !== Infinity) {
      const t = now();
      timer = setTimer(go, Math.max(0, at - t));
      if (timer && typeof timer.unref === "function") timer.unref();
    }
  };
  /** Send what may go now (at most one), then wait for the next. */
  const go = () => {
    timer = null;
    if (stopped) return;
    const t = now();
    if (t >= nextAt) {
      const due = [...out.values()].find((r) => r.again !== null && r.again <= t);
      if (due) {
        due.again = null;
        send(due.message);
        log(`sent again: ${due.kind} req ${due.req} (${due.tries} of ${RATE_LIMITED_TRIES})`);
        nextAt = t + SEND_INTERVAL_MS;
      } else if (queue.length) {
        const r = queue.shift();
        out.set(r.req, { ...r, tries: 0, again: null });
        send(r.message);
        log(r.line);
        nextAt = t + SEND_INTERVAL_MS;
      }
    }
    arm();
  };
  const ask = (kind, message, line) => {
    const req = message.req_id;
    queue.push({ req, kind, message, line });
    go();
    return req;
  };
  return {
    build(cmd, blueprints) {
      const message = buildMessage(cmd, nextReq, blueprints);
      nextReq += 1;
      return ask("build", message, `sent build: req ${message.req_id} ${cmd.blueprint} on ${cmd.frame} at (${cmd.local.map((v) => v.toFixed(3)).join(", ")}) turn ${cmd.turns}${cmd.permit ? " with a permit" : ""}`);
    },
    unbuild(cmd) {
      const message = unbuildMessage(cmd, nextReq);
      nextReq += 1;
      return ask("unbuild", message, `sent unbuild: req ${message.req_id} piece ${cmd.pieceId}${cmd.permit ? " with a permit" : ""}`);
    },
    heard(g) {
      if (!g || g.req_id === undefined || g.req_id === null || !out.has(g.req_id)) return null;
      const r = out.get(g.req_id);
      if (g.type === "game_built" || g.type === "game_unbuilt") {
        out.delete(g.req_id);
        return null;
      }
      if (g.type !== "game_build_refused") return null;
      if (g.reason === "rate_limited" && r.tries < RATE_LIMITED_TRIES && !stopped) {
        r.tries += 1;
        r.again = now() + RATE_LIMITED_RETRY_MS;
        arm();
        return `${r.kind} req ${r.req}: the relay said too much at once (rate_limited); it goes again in ${RATE_LIMITED_RETRY_MS} ms (${r.tries} of ${RATE_LIMITED_TRIES})`;
      }
      // Any other refusal, or one turned away for pace too often: that refusal is its answer.
      out.delete(g.req_id);
      return null;
    },
    stop() {
      stopped = true;
      arm();
    },
  };
}

/** What a household permit's issuer signs: the relay's own words (crates/humanity-protocol/src/pq_crypto.rs
 *  `plot_permit_preimage`, pinned by its test, which scripts/tests/second-player.test.js reads).
 *  `aud` is the address the giver's app opened to reach the server the permit is given on
 *  (`audienceOf` of the URL; v3, 2026-11-21: v2 named the server's did:hum, which the server itself
 *  claimed): every server hands out its plots in the ship file's order, so one person often holds
 *  the same plot id on several, and a permit is good on its own server only (Wave 0's 6e0174cd7).
 *  `may` is what it lets its holder do (`PERMIT_MAY`; v4), and `serial` names the permit, so its giver can
 *  take it back (v2, ship homes 5b). */
function permitPreimage(aud, plot, grantee, may, serial, expiry) {
  return `${PERMIT_DOMAIN}\n${aud}\n${plot}\n${grantee}\n${may}\n${serial}\n${expiry}`;
}

/** A household permit `identity` (`deriveIdentity`) signs for `grantee` (their did:hum, `didFor`)
 *  on `plot` (its own id, r0-32-0) of the server this walker opened as `aud` (`audienceOf`) until
 *  `expiry` (Unix seconds) to do `may` (to build, when not said), named `serial` (16 random bytes in
 *  lowercase hex, fresh when not given):
 *  { issuer, aud, plot, grantee, may, serial, expiry, sig }, the contract's `Permit` in its field
 *  order, its signature base64. Whether `plot` is the issuer's to give is the relay's question,
 *  and it answers it. */
function mintPermit(identity, { aud, plot, grantee, may = "build", expiry, serial = require("crypto").randomBytes(16).toString("hex") }) {
  const fit = (s) => typeof s === "string" && s.length > 0 && !/[\r\n]/.test(s);
  if (!FRIEND_PASS.passAudienceOk(aud) || !PLOT_ID_RULE.test(String(plot)) || !fit(grantee) || !Number.isSafeInteger(expiry) || expiry < 1) {
    throw new Error(`a permit needs the server's address, a plot id, a grantee and an end date in Unix seconds, got ${JSON.stringify({ aud, plot, grantee, expiry })}`);
  }
  if (!PERMIT_MAY.includes(may)) throw new Error(`a permit lets its holder ${PERMIT_MAY.join(" or ")}, got ${JSON.stringify(may)}`);
  if (!PERMIT_SERIAL_RULE.test(String(serial))) throw new Error(`a permit's serial is 16 bytes in lowercase hex, got ${JSON.stringify(serial)}`);
  const sig = identity.sign(new TextEncoder().encode(permitPreimage(aud, plot, grantee, may, serial, expiry)));
  return { issuer: identity.publicKeyHex, aud, plot, grantee, may, serial, expiry, sig: Buffer.from(sig).toString("base64") };
}

/** The relay's own did:hum (its /api/server-info `server_did`, src/relay/api.rs): the walker
 *  gives passes and permits only once the relay has named it, as the apps wait for its
 *  `identify_challenge` (no pass or permit names it since v3, 2026-11-21: they name the address the
 *  walker opened). Null when the relay names none. Rejects when the relay cannot be asked. */
async function fetchServerDid(serverUrl, { timeoutMs = 5000 } = {}) {
  const res = await fetch(`${httpBase(serverUrl)}/api/server-info`, { signal: AbortSignal.timeout(timeoutMs) });
  if (!res.ok) throw new Error(`/api/server-info answered ${res.status}`);
  const info = await res.json();
  const did = info && typeof info.server_did === "string" ? info.server_did.trim() : "";
  return did.startsWith("did:hum:") ? did : null;
}

/** Base58 in Bitcoin's alphabet, as the relay's `bs58` writes it (each leading zero byte is a 1). */
const BASE58_ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
function base58(bytes) {
  const b = Array.from(bytes);
  let n = 0n;
  for (const x of b) n = (n << 8n) | BigInt(x);
  let out = "";
  while (n > 0n) {
    out = BASE58_ALPHABET[Number(n % 58n)] + out;
    n /= 58n;
  }
  for (const x of b) {
    if (x !== 0) break;
    out = `1${out}`;
  }
  return out;
}

/** The did:hum a relay holds plots under for a Dilithium key (hex): crates/humanity-protocol/src/did.rs, base58
 *  of the first 16 bytes of BLAKE3 of the key. What a household permit names its grantee by. */
function didFor(noble, publicKeyHex) {
  return `did:hum:${base58(noble.blake3(new Uint8Array(Buffer.from(publicKeyHex, "hex"))).slice(0, 16))}`;
}

/** The lines `logBuilds` writes, and the patterns a rig finds them by (scripts/verify-copresence.js
 *  --build), one place for both, as CORRECTED_RE is. Positions are metres from the frame's corner,
 *  to the millimetre; `turn` is the whole quarter turn of the piece's rotation. */
// Our own build, confirmed: id, blueprint, frame, x, y, z, turn, req, seq, placed_at.
const BUILT_RE = /(?:^|: )built: piece (\d+) (\S+) on (\S+) at \(([-\d.]+), ([-\d.]+), ([-\d.]+)\) turn (\d) \(req (\d+), seq (\d+), placed_at ([\d.]+)\)/;
// Someone else's build: id, blueprint, frame, x, y, z, turn, seq.
const SAW_BUILT_RE = /saw built: piece (\d+) (\S+) on (\S+) at \(([-\d.]+), ([-\d.]+), ([-\d.]+)\) turn (\d) \(seq (\d+)\)/;
// Our own take-down, confirmed: id, frame, req, seq.
const TOOK_DOWN_RE = /took down: piece (\d+) on (\S+) \(req (\d+), seq (\d+)\)/;
// Someone else's take-down: id, frame, seq.
const SAW_UNBUILT_RE = /saw unbuilt: piece (\d+) on (\S+) \(seq (\d+)\)/;
// A refusal: action, reason, why (or none), req (or "-"), the relay's sentence.
const REFUSED_RE = /\b(build|unbuild|pieces) refused: ([a-z_]+)(?: \(([a-z_]+)\))? \(req (\d+|-)\): (.*)$/;
// One piece of a frame's list: id, blueprint, frame, x, y, z, turn, " (mine)" or nothing.
const SNAPSHOT_PIECE_RE = /snapshot piece: piece (\d+) (\S+) on (\S+) at \(([-\d.]+), ([-\d.]+), ([-\d.]+)\) turn (\d)( \(mine\))?/;
// A request sent: build or unbuild, req.
const SENT_RE = /sent (build|unbuild): req (\d+)\b/;
// A request the relay turned away for pace, to go again (`makeRequests`): build or unbuild, req.
const TOO_SOON_RE = /\b(build|unbuild) req (\d+): the relay said too much at once \(rate_limited\)/;
// That request sent again: build or unbuild, req.
const RESENT_RE = /sent again: (build|unbuild) req (\d+)\b/;
// The welcome's ranks, as JSON (or "missing" from a relay older than increment 5).
const RANKS_RE = /ranks (\{.*\}|missing)/;
// This walker in the world: its entity and where it starts. A walker that asked for a start
// (--start cabin) says so in brackets before the comma; the rig's matchers once missed that line
// and judged a walker that had joined as never in the world (verify-starts, 2026-10-12).
const IN_WORLD_RE = /in the world as entity (\d+)(?: \([^)]*\))?, starting at \(([-\d.]+), ([-\d.]+), ([-\d.]+)\)/;
// This walker's own did:hum (a permit's grantee is named by it).
const DID_RE = /identity: (did:hum:[1-9A-HJ-NP-Za-km-z]+)/;
// The relay's own did:hum (a permit names the server it is good on).
const SERVER_DID_RE = /server: (did:hum:[1-9A-HJ-NP-Za-km-z]+)/;
// A permit this walker minted, as the JSON a build or an unbuild carries.
const PERMIT_RE = /permit: (\{.*\})$/;

/** The welcome's ranks line (shared.rs `Ranks`: what this player may do beyond their own plot). */
function ranksLine(welcome) {
  if (!welcome || !welcome.ranks || typeof welcome.ranks !== "object") return "ranks missing (the welcome tells none: a relay older than increment 5)";
  return `ranks ${JSON.stringify(welcome.ranks)}`;
}

/** Log what the relay tells us about pieces, one line each, for a rig to read (the patterns
 *  above): our own builds and take-downs (they carry our req_id), everyone else's, refusals with
 *  their codes and sentence, each frame's list as it arrives, and a frame leaving our view. With
 *  `requests` (`makeRequests`), each message is handed to it first: an answer settles its request,
 *  and one turned away for pace that goes again is logged as that (TOO_SOON_RE), never as the
 *  refusal a rig would read as the answer. Returns the function that stops it. */
function logBuilds(client, log, requests = null) {
  const at3 = (p) => `(${(Array.isArray(p) ? p : []).map((v) => Number(v).toFixed(3)).join(", ")})`;
  const pieceText = (frame, p) => `piece ${p.piece_id} ${p.blueprint_id} on ${frame} at ${at3(p.position)} turn ${turnOf(p.rotation || [0, 0, 0, 1])}`;
  const ours = (g) => g.req_id !== undefined && g.req_id !== null;
  return client.onGame((g) => {
    const instead = requests ? requests.heard(g) : null;
    if (instead) {
      log(instead);
      return;
    }
    if (g.type === "game_built" && g.piece) {
      if (ours(g)) log(`built: ${pieceText(g.frame, g.piece)} (req ${g.req_id}, seq ${g.seq}, placed_at ${Number(g.piece.placed_at).toFixed(3)})`);
      else log(`saw built: ${pieceText(g.frame, g.piece)} (seq ${g.seq})`);
    } else if (g.type === "game_unbuilt") {
      if (ours(g)) log(`took down: piece ${g.piece_id} on ${g.frame} (req ${g.req_id}, seq ${g.seq})`);
      else log(`saw unbuilt: piece ${g.piece_id} on ${g.frame} (seq ${g.seq})`);
    } else if (g.type === "game_build_refused") {
      log(`${g.action} refused: ${g.reason}${g.why ? ` (${g.why})` : ""} (req ${ours(g) ? g.req_id : "-"}): ${g.message || ""}`);
    } else if (g.type === "game_pieces") {
      const pieces = Array.isArray(g.pieces) ? g.pieces : [];
      log(`snapshot: ${g.frame} seq ${g.seq} part ${g.part}/${g.parts}, ${pieces.length} piece(s)`);
      for (const p of pieces) log(`snapshot piece: ${pieceText(g.frame, p)}${p.mine ? " (mine)" : ""}`);
    } else if (g.type === "game_view") {
      for (const f of Array.isArray(g.gone) ? g.gone : []) log(`frame out of view: ${f}`);
    }
  });
}

// ── Private messages (ship homes 5b, 2026-10-12) ─────────────────────────────
//
// A household permit travels as a sealed DM, and only between friends (docs/design/
// ship-homes-increment-5b-plan.md 3.1). So this walker takes part in DMs the way a person's app
// does: it seals and opens them with scripts/lib/sealed-dm.js (src/net/dm_pq.rs's twin), befriends
// with a contact request built from the website's own words (/shared/reach.js, its pass from
// /shared/friend-pass.js), keeps the pass a friend gives it, and checks a permit that arrives the
// way the game does (net/household.rs `parse_note`, `judge_arrival`). It keeps nothing on disk: a
// walker's friends last as long as it runs. scripts/tests/second-player.test.js plays both sides of
// a whole exchange with it, and scripts/tests/sealed-dm.test.js holds the sealing to the Rust code.

/** The longest permit JSON a note may carry after its marker, bytes (net/household.rs NOTE_BODY_MAX_LEN). */
const PERMIT_NOTE_BODY_MAX = 16384;
/** The longest issuer and signature a permit note may carry, characters (household.rs ISSUER_MAX_LEN, SIG_MAX_LEN). */
const PERMIT_ISSUER_MAX = 8192;
const PERMIT_SIG_MAX = 8192;
/** The longest server, plot or grantee id a permit may name (pq_crypto.rs PLOT_PERMIT_FIELD_MAX_LEN). */
const PERMIT_FIELD_MAX = 128;
/** How far past PERMIT_MAX_DAYS the check lets an end date run, seconds (pq_crypto.rs
 *  PLOT_PERMIT_CLOCK_SLACK_SECS): the giver's clock may be ahead of the receiver's. */
const PERMIT_CLOCK_SLACK_S = 86400;

/** The text of the DM that gives `permit`: the marker, then its JSON in the contract's field order
 *  (issuer, aud, plot, grantee, serial, expiry, sig), nothing between. The game's
 *  net/household.rs `note_text` writes the same bytes (serde_json of shared.rs `Permit`). Pure. */
function permitNoteText(permit) {
  const p = permit || {};
  const ordered = { issuer: p.issuer, aud: p.aud, plot: p.plot, grantee: p.grantee, may: p.may, serial: p.serial, expiry: p.expiry, sig: p.sig };
  return `${DM.CTL_PERMIT}${JSON.stringify(ordered)}`;
}

/** Is `text` a permit note? "Starts with the marker", as the game reads it (household.rs
 *  `is_note`): one that does not read is still a note, and never shown as a message. Pure. */
function isPermitNote(text) {
  return typeof text === "string" && text.startsWith(DM.CTL_PERMIT);
}

/** The permit a note carries, or null when it does not read as one (household.rs `parse_note`):
 *  not a permit's JSON, a body over PERMIT_NOTE_BODY_MAX bytes, an issuer that is not hex or over
 *  PERMIT_ISSUER_MAX, a signature empty or over PERMIT_SIG_MAX, a server address not in its one
 *  spelling, a plot or grantee id empty, over PERMIT_FIELD_MAX or holding a line break, or a serial that is not 16 bytes of
 *  lowercase hex. Whether it checks out is `judgePermit`'s question. Pure. */
function parsePermitNote(text) {
  if (!isPermitNote(text)) return null;
  const body = text.slice(DM.CTL_PERMIT.length);
  if (Buffer.byteLength(body, "utf8") > PERMIT_NOTE_BODY_MAX) return null;
  let p;
  try {
    p = parsePermitJson(body);
  } catch {
    return null;
  }
  const idOk = (s) => s.length > 0 && Buffer.byteLength(s, "utf8") <= PERMIT_FIELD_MAX && !/[\r\n]/.test(s);
  const fits =
    p.issuer.length > 0 &&
    p.issuer.length <= PERMIT_ISSUER_MAX &&
    /^[0-9a-fA-F]+$/.test(p.issuer) &&
    p.sig.length > 0 &&
    p.sig.length <= PERMIT_SIG_MAX &&
    FRIEND_PASS.passAudienceOk(p.aud) &&
    [p.plot, p.grantee].every(idOk) &&
    PERMIT_SERIAL_RULE.test(p.serial) &&
    Number.isSafeInteger(p.expiry);
  return fits ? p : null;
}

/**
 * Keep `permit`, which arrived in a DM from `sender` (the DM's checked sender, a Dilithium3 key in
 * hex)? The game's rules in the game's order (net/household.rs `judge_arrival`, then pq_crypto.rs
 * `verify_plot_permit`): the issuer is the sender, the server is known and is this one, I am the
 * grantee (`myDid`), the ids and the serial are well formed, it has not run out and runs at most
 * PERMIT_MAX_DAYS (plus a day's slack) ahead by `nowS`, and the sender's signature covers the
 * permit's words with these facts. Returns null when it checks out, else the game's reason as a
 * word: not_from_its_issuer, not_for_me, ran_out, too_long or does_not_check_out. The server
 * address it names is the relay's to judge (v3, 2026-11-21; the game's `judge_arrival` likewise).
 */
function judgePermit(noble, permit, { sender, myDid, nowS }) {
  if (String(permit.issuer).toLowerCase() !== String(sender).toLowerCase()) return "not_from_its_issuer";
  if (permit.grantee !== myDid) return "not_for_me";
  const idOk = (s) => typeof s === "string" && s.length > 0 && Buffer.byteLength(s, "utf8") <= PERMIT_FIELD_MAX && !/[\r\n]/.test(s);
  if (!FRIEND_PASS.passAudienceOk(permit.aud) || ![permit.plot, myDid].every(idOk) || !PERMIT_SERIAL_RULE.test(permit.serial)) return "does_not_check_out";
  if (permit.expiry <= nowS) return "ran_out";
  if (permit.expiry - nowS > PERMIT_MAX_DAYS * 86400 + PERMIT_CLOCK_SLACK_S) return "too_long";
  try {
    const pk = new Uint8Array(Buffer.from(sender, "hex"));
    const sig = new Uint8Array(Buffer.from(permit.sig, "base64"));
    const words = new TextEncoder().encode(permitPreimage(permit.aud, permit.plot, myDid, permit.may, permit.serial, permit.expiry));
    return noble.ml_dsa65.verify(sig, words, pk) ? null : "does_not_check_out";
  } catch {
    return "does_not_check_out";
  }
}

/** Check a friendship pass `issuer` gave `grantee` (the website's `pqVerifyFriendCert`, the relay's
 *  `verify_friend_cert`): { serial, may } when its signature covers the pass's words with these
 *  facts and the server address it names (the relay judges that address), else null. */
function checkFriendPass(noble, { issuer, grantee, cert }) {
  const pass = FRIEND_PASS.friendPassParse(cert);
  if (!pass || ![issuer, grantee].every(FRIEND_PASS.friendPassFieldOk)) return null;
  try {
    const words = new TextEncoder().encode(FRIEND_PASS.friendPassPreimage(pass.aud, issuer, grantee, pass.serial, pass.may));
    const ok = noble.ml_dsa65.verify(new Uint8Array(Buffer.from(pass.sig, "base64")), words, new Uint8Array(Buffer.from(issuer, "hex")));
    return ok ? { serial: pass.serial, may: pass.may } : null;
  } catch {
    return null;
  }
}

/** The lines `makeDms` writes, and the patterns a rig finds them by (scripts/verify-copresence.js
 *  --household), one place for both, as BUILT_RE is. A member is named by the first 12 characters
 *  of their identity key. */
// This walker's own identity key, whole (what the game's accept_request names).
const PUBLIC_KEY_RE = /public key: ([0-9a-f]{64,})$/;
// A friendship pass from a member, checked: their key's first 12, what it allows.
const DM_PASS_RE = /dm: friend pass from ([0-9a-f]{12}) \(may ([a-z_,]+)\)/;
// A follow from a member: their key's first 12.
const DM_FOLLOW_RE = /dm: follow from ([0-9a-f]{12})\b/;
// An unfollow from a member: their key's first 12.
const DM_UNFOLLOW_RE = /dm: unfollow from ([0-9a-f]{12})\b/;
// A contact request from a member (logged, never acted on): their key's first 12.
const DM_REQUEST_RE = /dm: contact request from ([0-9a-f]{12})\b/;
// A permit that arrived, as the JSON a build or an unbuild carries (`parsePermitJson`).
const PERMIT_RECEIVED_RE = /permit received: (\{.*\})$/;
// That permit checked out: plot, serial, expiry, the giver's key's first 12.
const PERMIT_OK_RE = /permit checks out: plot (\S+) serial ([0-9a-f]{32}) expiry (\d+) from ([0-9a-f]{12})/;
// A permit not kept: the reason (`judgePermit`'s words, not_a_friend or unreadable).
const PERMIT_REFUSED_RE = /permit refused: ([a-z_]+)/;
// A contact request sent: their key's first 12, the put's ref.
const REQUEST_SENT_RE = /sent contact request to ([0-9a-f]{12}) \(ref ([0-9a-f]+)\)/;
// A permit sent: their key's first 12, the plot, the put's ref, the permit's JSON.
const PERMIT_SENT_RE = /sent permit to ([0-9a-f]{12}) for (\S+) \(ref ([0-9a-f]+)[^)]*\): (\{.*\})$/;
// The relay stored a put of ours (`dm_put_ok`): its ref.
const DM_PUT_OK_RE = /dm put ok: ref ([0-9a-f]+)/;
// The relay did not store a put of ours (`dm_put_refused`): its ref, the relay's reason.
const DM_PUT_REFUSED_RE = /dm put refused: ref ([0-9a-f]+) \(([a-z_]+)\)/;

/**
 * This walker's part in private messages. `identity` is `deriveIdentity`'s, `name` the name it
 * signed in under (a contact request carries it), `serverDid` the relay's own did:hum (null when it
 * names none: nothing can be given then), `audience` the address this walker opened (what every pass
 * and permit it gives names, `audienceOf`), `kyberOf(key)` a member's DM key or null (the socket's
 * `kyber` map), `send(frame)` puts a frame on the socket, `log(line)` writes a line; `now` (ms) and
 * `newRef` are the clock and the put ids (a test passes its own). Returns:
 *  - received(msg): every relay message; opens a `dm_new` and acts on what it carries, and settles
 *    a put on its `dm_put_ok` or `dm_put_refused`. True when the message was one of those.
 *  - befriend(key) and givePermit(key, plot, days, may): build, seal and send, as the apps do: the
 *    copy for them goes at once with a `ref`, and my own copy (for my other devices) only once the
 *    server took theirs (the apps' rule since 10l). Each throws, sending nothing, with a sentence
 *    saying why it cannot go.
 *  - passFrom(key): the pass that member gave me, or null; and a few readers for tests.
 */
function makeDms({ noble, identity, name, serverDid, audience, kyberOf, send, log, now = () => Date.now(), newRef = () => require("crypto").randomBytes(16).toString("hex") }) {
  const me = identity.publicKeyHex;
  const myDid = didFor(noble, me);
  const k12 = (k) => String(k).slice(0, 12);
  // The pass each member gave me, checked: key -> { cert, serial, may }.
  const passesFrom = new Map();
  // The pass I gave each member, once the server took it: key -> { cert, serial, may }.
  const passesGiven = new Map();
  const following = new Set();
  const followers = new Set();
  // Permits held (checked) and given (taken by the server), in the order they came.
  const held = [];
  const given = [];
  // Puts waiting for the server's answer: ref -> { what, ours, onOk }.
  const waiting = new Map();

  const passFrom = (key) => (passesFrom.has(key) ? passesFrom.get(key).cert : null);
  const sealable = (key) => {
    const kyber = kyberOf(key);
    if (!kyber) throw new Error(`no checked key card for ${k12(key)} yet: it is asked for once the relay's member list shows they have one`);
    return kyber;
  };
  const hold = (puts, what, onOk) => {
    send(puts.theirs);
    waiting.set(puts.theirs.ref, { what, ours: puts.ours, onOk });
  };

  /** One sealed DM from my mailbox. */
  function openOne(content) {
    let inner;
    try {
      inner = DM.verifyInner(noble, DM.openV2(noble, identity.kyberSecretKey, content));
    } catch (e) {
      log(`dm: one did not open or check out (${e.message})`);
      return;
    }
    const from = inner.from.toLowerCase();
    if (from === me) return; // my own copy of what I sent
    if (inner.to.toLowerCase() !== me) {
      log(`dm: one from ${k12(from)} names someone else, ignored`);
      return;
    }
    const text = inner.text;
    if (text === DM.CTL_FRIEND_CERT) {
      const pass = inner.cert ? checkFriendPass(noble, { issuer: from, grantee: me, cert: inner.cert }) : null;
      if (!pass) {
        log(`dm: a friend pass from ${k12(from)} did not check out (${inner.cert ? "its signature or this server's did:hum" : "it carries none"})`);
        return;
      }
      passesFrom.set(from, { cert: inner.cert, serial: pass.serial, may: pass.may });
      log(`dm: friend pass from ${k12(from)} (may ${pass.may})`);
    } else if (text === DM.CTL_FOLLOW) {
      followers.add(from);
      log(`dm: follow from ${k12(from)}`);
    } else if (text === DM.CTL_UNFOLLOW) {
      // They unfollowed: the pass they gave me goes with it (they withdrew it).
      followers.delete(from);
      passesFrom.delete(from);
      log(`dm: unfollow from ${k12(from)}`);
    } else if (REACH.isContactRequestText(text)) {
      log(`dm: contact request from ${k12(from)} (not answered: a walker accepts no one)`);
    } else if (isPermitNote(text)) {
      const permit = parsePermitNote(text);
      if (!permit) {
        log(`permit refused: unreadable (a permit note from ${k12(from)} that does not read as one)`);
        return;
      }
      log(`permit received: ${JSON.stringify(permit)}`);
      // The game keeps a permit only from a friend (household.rs; plan 3.1); here a friend is
      // someone whose pass this walker holds.
      if (!passesFrom.has(from)) {
        log(`permit refused: not_a_friend (plot ${permit.plot} from ${k12(from)}: no friend pass from them)`);
        return;
      }
      const why = judgePermit(noble, permit, { sender: from, myDid, nowS: Math.floor(now() / 1000) });
      if (why) {
        log(`permit refused: ${why} (plot ${permit.plot} from ${k12(from)})`);
        return;
      }
      held.push({ from, permit });
      log(`permit checks out: plot ${permit.plot} serial ${permit.serial} expiry ${permit.expiry} from ${k12(from)}`);
    } else {
      log(`dm: message from ${k12(from)}: ${JSON.stringify(text.length > 120 ? `${text.slice(0, 120)}...` : text)}`);
    }
  }

  function received(msg) {
    if (!msg || typeof msg !== "object") return false;
    if (msg.type === "dm_new" && typeof msg.content === "string") {
      openOne(msg.content);
      return true;
    }
    if ((msg.type === "dm_put_ok" || msg.type === "dm_put_refused") && waiting.has(msg.ref)) {
      const w = waiting.get(msg.ref);
      waiting.delete(msg.ref);
      if (msg.type === "dm_put_ok") {
        log(`dm put ok: ref ${msg.ref} (${w.what})`);
        // Now my other devices may hear of it (the apps' rule since 10l).
        send(w.ours);
        if (w.onOk) w.onOk();
      } else {
        log(`dm put refused: ref ${msg.ref} (${/^[a-z_]+$/.test(String(msg.reason)) ? msg.reason : "other"}) (${w.what})`);
      }
      return true;
    }
    return false;
  }

  /** A contact request to `key`, as the website sends one (crypto.js pqBuildContactRequest): my
   *  pass for them with the default `may`, in the text /shared/reach.js writes, flagged
   *  `contact_request`. Once the server took it I follow them and count the pass as given. */
  function befriend(key) {
    if (key === me) throw new Error("a walker cannot befriend itself");
    if (!serverDid) throw new Error("the relay named no did:hum at /api/server-info, so no pass can name the server it is good on");
    const toKyber = sealable(key);
    if (!FRIEND_PASS.passAudienceOk(audience)) throw new Error("this walker opened no server address a pass can name");
    if (![me, key].every(FRIEND_PASS.friendPassFieldOk)) throw new Error("a pass cannot name these ids");
    const may = FRIEND_PASS.friendPassMay(FRIEND_PASS.FRIEND_PASS_DEFAULT_MAY);
    const serial = require("crypto").randomBytes(FRIEND_PASS.FRIEND_PASS_SERIAL_BYTES).toString("hex");
    const sig = identity.sign(new TextEncoder().encode(FRIEND_PASS.friendPassPreimage(audience, me, key, serial, may)));
    const cert = FRIEND_PASS.friendPassJson(audience, serial, may, Buffer.from(sig).toString("base64"));
    const text = REACH.contactRequestText(name, cert);
    if (!text) throw new Error(`"${name}" is not a name a contact request can carry`);
    const ref = newRef();
    const puts = DM.dmPuts(noble, identity, { to: key, toKyberB64: toKyber, text, ts: now(), friendCert: passFrom(key), ref, contactRequest: true });
    hold(puts, `contact request to ${k12(key)}`, () => {
      following.add(key);
      passesGiven.set(key, { cert, serial, may });
    });
    log(`sent contact request to ${k12(key)} (ref ${ref})`);
    return { ref, cert, serial, may, puts };
  }

  /** A household permit for `key` on my plot `plot` of this server to do `may`, `days` long, as a sealed note
   *  ([[hum:permit:v1]] then its JSON), carrying the pass they gave me so it gets past their own
   *  "who can reach me" gate. Without one it still goes, and their server may refuse it. */
  function givePermit(key, plot, days, may = "build") {
    if (key === me) throw new Error("a walker gives itself no permit");
    if (!serverDid) throw new Error("the relay named no did:hum at /api/server-info, so no permit can name the server it is good on");
    const toKyber = sealable(key);
    const expiry = Math.floor(now() / 1000) + Math.round(days * 86400);
    const permit = mintPermit(identity, { aud: audience, plot, grantee: didFor(noble, key), may, expiry });
    const friendCert = passFrom(key);
    const ref = newRef();
    const puts = DM.dmPuts(noble, identity, { to: key, toKyberB64: toKyber, text: permitNoteText(permit), ts: now(), friendCert, ref });
    hold(puts, `permit for ${plot} to ${k12(key)}`, () => given.push({ to: key, permit }));
    log(`sent permit to ${k12(key)} for ${plot} (ref ${ref}${friendCert ? "" : ", with no friend pass from them: their server may refuse it"}): ${JSON.stringify(permit)}`);
    return { ref, permit, puts };
  }

  return {
    me,
    myDid,
    received,
    befriend,
    givePermit,
    passFrom,
    passGivenTo: (key) => (passesGiven.has(key) ? passesGiven.get(key).cert : null),
    isFollowing: (key) => following.has(key),
    isFollower: (key) => followers.has(key),
    held: () => held.slice(),
    given: () => given.slice(),
    waiting: () => waiting.size,
  };
}

// ── The program ──────────────────────────────────────────────────────────────

async function main() {
  const log = (s) => console.log(`second-player: ${s}`);
  const fail = (code, s) => {
    console.error(`second-player: ${s}`);
    process.exitCode = code;
  };

  let opts;
  try {
    opts = parseOptions(process.argv.slice(2));
  } catch (e) {
    return fail(1, `${e.message}`);
  }
  if (opts.help) {
    console.log(HELP);
    return;
  }
  if (!opts.allowRemote && !isLoopback(opts.server)) {
    return fail(1, `${opts.server} is not on this computer. Pass --allow-remote if you really mean it.`);
  }

  let noble;
  try {
    noble = await loadNoble();
  } catch (e) {
    return fail(1, e.message);
  }
  const identity = deriveIdentity(noble, masterSeedFrom(noble, opts.seed, opts.name));
  // From here on opts.name is the name actually used (see nameFor).
  opts.name = nameFor(opts, identity.publicKeyHex);
  log(`connecting to ${opts.server} as "${opts.name}" (key ${identity.publicKeyHex.slice(0, 16)}...)`);
  // Who a household permit names, for a rig that has one walker give another a permit (DID_RE).
  log(`identity: ${didFor(noble, identity.publicKeyHex)}`);
  // The whole key, which a game names this walker by (its contact requests, PUBLIC_KEY_RE).
  log(`public key: ${identity.publicKeyHex}`);
  if (!opts.name.startsWith(TEST_BOT_PREFIX)) {
    log(`note: "${opts.name}" does not start with ${TEST_BOT_PREFIX}, so the relay adds it to its member list for good`);
  }

  let client;
  try {
    client = await signIn(opts.server, identity, opts.name, { forwardedFor: opts.forwardedFor, asHost: opts.asHost });
  } catch (e) {
    return fail(2, e.message);
  }
  log(`signed in: the relay accepted our proof of key${opts.forwardedFor ? ` (from ${opts.forwardedFor}, by X-Forwarded-For)` : ""}`);

  // The relay's ship, named in the join so we hold a plot of it like a desktop
  // player (since ship homes 1b a join naming no ship is a guest in the Commons).
  let ship = null;
  try {
    ship = await fetchShip(opts.server);
    log(ship ? `the relay's ship is ${ship.id} (${ship.hash})` : "the relay names no ship: joining as a guest");
  } catch (e) {
    log(`could not ask the relay which ship it has (${e.message}): joining as a guest`);
  }
  // The relay's own did:hum (ship homes increment 5): a household permit this walker mints names
  // the server it is good on, so it is fetched before any permit is minted (SERVER_DID_RE).
  let serverDid = null;
  try {
    serverDid = await fetchServerDid(opts.server);
    log(serverDid ? `server: ${serverDid}` : "the relay names no did:hum at /api/server-info: no household permit can be minted for it");
  } catch (e) {
    log(`could not ask the relay for its did:hum (${e.message}): no household permit can be minted for it`);
  }
  // Private messages (ship homes 5b, `makeDms`): every DM the relay delivers is opened and acted
  // on from here on, and `befriend` and `give-permit` on our input send them.
  const dms = makeDms({ noble, identity, name: opts.name, serverDid, audience: audienceFor(opts), kyberOf: (key) => client.kyber.get(key) || null, send: (m) => client.send(m), log });
  const stopDms = client.on((msg) => {
    dms.received(msg);
  });

  // The rigs know a walker by its name, which people show only to their friends until they choose otherwise.
  client.send({ type: "reach_set", settings: { name: "anyone" } });
  let welcome;
  try {
    welcome = await joinWorld(client, opts.name, { look: opts.look, ship, homeSpawn: opts.homeSpawn, start: opts.start, wake: opts.wake });
  } catch (e) {
    client.close();
    return fail(2, e.message);
  }
  const { center, start, why } = chooseCenter(opts, welcome);
  log(`in the world as entity ${welcome.player_id}${opts.start ? ` (asked for a ${opts.start})` : ""}, starting at ${fmt(start)}`);
  log(homePlotLine(welcome));
  const freeLine = homeFreeLine(welcome);
  if (freeLine) log(freeLine);
  // The food stores (ship homes increment 6, `take-meal`): every one is in the welcome; one that
  // comes into view later (a second mess hall) is added as it does.
  const stores = new Map(foodStoresIn(welcome).map((s) => [s.id, s]));
  // Where we live and what is free (`home`, `choose-home`), and a meal's answer, one line each.
  const stopHomes = client.onGame((g) => {
    for (const line of homeAnswerLines(g)) log(line);
    const meal = mealLine(g);
    if (meal) log(meal);
    if (g.type === "game_in_view" && isFoodStore(g.entity)) stores.set(g.entity.entity_id, { id: g.entity.entity_id, position: g.entity.position.slice(0, 3).map(Number) });
  });
  // What this player may do beyond its own plot (ship homes increment 5), as the welcome says.
  log(ranksLine(welcome));
  for (const line of presentLines(welcome)) log(line);
  const stopLogging = logOthers(client, welcome.player_id, log);
  // The builds and take-downs a rig asks for on our input, on their way to the relay at the
  // game's own pace (`makeRequests`).
  const requests = makeRequests({ send: (m) => client.send(m), log });
  // Every piece the relay tells us about (increment 5). Attached before anything else is awaited,
  // so the frame lists the relay sends right after the welcome are logged too. It also hands each
  // answer to `requests`, which sends again what the relay turned away for pace.
  const stopBuilds = logBuilds(client, log, requests);
  const shape =
    opts.path === "line"
      ? `back and forth along a ${2 * opts.radius} m line (${opts.axis} axis)`
      : opts.path === "still"
        ? "nowhere: standing still"
        : `a circle of radius ${opts.radius} m`;
  log(`walking ${shape} at ${opts.speed} m/s, centred on ${fmt(center)} ${why}`);

  const plan = { path: opts.path, axis: opts.axis, center, radius: opts.radius, speed: opts.speed, route: opts.route, routeSpeed: opts.routeSpeed };
  const walker = startWalking(client, plan, start, log);
  // A correction from the relay (increment 4): one line a rig reads (CORRECTED_RE; an honest
  // walk never draws one), then stand where the relay holds us and walk on from there.
  const stopCorrections = client.onGame((g) => onCorrection(g, walker, log));
  const stopChat = opts.chat ? sayInChat(client, identity, opts.name, opts.chat, log) : () => {};

  let stopping = false;
  let limitTimer = null;
  const finish = async (reason, code = 0) => {
    if (stopping) return;
    stopping = true;
    clearTimeout(limitTimer);
    stopChat();
    stopLogging();
    stopBuilds();
    stopDms();
    stopHomes();
    requests.stop();
    stopCorrections();
    walker.stop();
    // Stand there for a moment: the relay passes moves on about 30 times a second (2026-12-23,
    // handlers/game_moves.rs), and lets go of one still waiting when its player leaves.
    await new Promise((r) => setTimeout(r, 200));
    // Step out of the world on purpose (the desktop app sends the same),
    // then give the socket a moment to deliver both before closing it.
    client.send({ type: "game_leave" });
    await new Promise((r) => setTimeout(r, 300));
    client.close();
    // Stop listening for "stop", so Node can exit by itself.
    process.stdin.destroy();
    log(`${reason}: stood still and left the world after ${walker.sent()} updates`);
    process.exitCode = code;
    // Everything is closed, so Node exits by itself; this is only a backstop.
    setTimeout(() => process.exit(code), 3000).unref();
  };

  if (opts.seconds > 0) limitTimer = setTimeout(() => finish(`${opts.seconds} s are up`), opts.seconds * 1000);
  process.on("SIGINT", () => {
    if (stopping) process.exit(130); // a second Ctrl+C: stop at once
    finish("stopped (Ctrl+C)");
  });
  // The commands a rig writes on our input (ship homes increment 5, `parseCommand`): build and
  // take down pieces through the relay, mint a household permit. Each request gets the next
  // req_id and goes in its turn (`makeRequests`), said in a "sent" line (SENT_RE) when it goes so
  // a rig can match the relay's answer to it; a command that cannot be sent says why in a
  // "command refused" line and sends nothing.
  let blueprints = null;
  const onCommand = async (line) => {
    let cmd;
    try {
      cmd = parseCommand(line);
    } catch (e) {
      log(`command refused: ${e.message}`);
      return;
    }
    if (!cmd) return;
    if (cmd.kind === "stop") {
      finish("stopped (asked on its input)");
      return;
    }
    try {
      if (cmd.kind === "build") {
        if (!blueprints) blueprints = readBlueprints(fs.readFileSync(BLUEPRINTS_RON, "utf8"));
        requests.build(cmd, blueprints);
      } else if (cmd.kind === "unbuild") {
        requests.unbuild(cmd);
      } else if (cmd.kind === "permit") {
        if (!serverDid) throw new Error("the relay named no did:hum at /api/server-info, so no permit can name the server it is good on");
        const expiry = Math.floor(Date.now() / 1000) + Math.round(cmd.days * 86400);
        log(`permit: ${JSON.stringify(mintPermit(identity, { aud: audienceFor(opts), plot: cmd.plot, grantee: cmd.grantee, may: cmd.may, expiry }))}`);
      } else if (cmd.kind === "befriend") {
        const key = await meet(client, cmd);
        if (!key) throw new Error(`no member named ${cmd.name} in the member list this walker was sent`);
        dms.befriend(key);
      } else if (cmd.kind === "give-permit") {
        dms.givePermit(await meet(client, cmd), cmd.plot, cmd.days, cmd.may);
      } else if (cmd.kind === "home") {
        client.send(homeRequestMessage());
      } else if (cmd.kind === "choose-home") {
        client.send(chooseHomeMessage(cmd.start));
      } else if (cmd.kind === "move-home") {
        client.send(moveHomeMessage(cmd.plot));
      } else if (cmd.kind === "open-home") {
        client.send(homeGuestsMessage(cmd.who));
      } else if (cmd.kind === "copy-home") {
        copyHome(opts.server, client.token, cmd.plot).then(
          (c) => log(`home copied: ${cmd.plot}, ${c.bytes} bytes, ${c.machines} machines, name "${c.name}"`),
          (e) => log(`home not copied: ${e.message}`)
        );
      } else if (cmd.kind === "take-meal") {
        const here = walker.position();
        const store = nearestStore([...stores.values()], here);
        if (!store) {
          log(`meal refused: none_in_reach (no food store within ${INTERACT_REACH_M} m of ${fmt(here)} on its floor that this walker knows of)`);
        } else {
          log(`sent take-meal: store ${store.id}, ${store.distance.toFixed(2)} m away`);
          client.send(takeMealMessage(store.id));
        }
      }
    } catch (e) {
      log(`command refused: ${e.message}`);
    }
  };
  // A line "stop" on our input does what Ctrl+C does. Windows gives a child process no signal
  // it can catch (a "kill" ends it at once, with no game_leave, and the relay then keeps its
  // figure for its 90 s grace), so this is how a rig ends a walker cleanly
  // (scripts/verify-copresence.js). An input that is not a pipe or a console just ends.
  process.stdin.setEncoding("utf8");
  let typed = "";
  process.stdin.on("data", (chunk) => {
    typed += chunk;
    for (let i; (i = typed.indexOf("\n")) >= 0; ) {
      const line = typed.slice(0, i).trim();
      typed = typed.slice(i + 1);
      if (!stopping) onCommand(line);
    }
  });
  process.stdin.on("error", () => {});
  client.ws.addEventListener("close", () => {
    if (stopping) return;
    stopping = true;
    walker.stop();
    clearTimeout(limitTimer);
    stopChat();
    stopBuilds();
    stopDms();
    stopHomes();
    requests.stop();
    fail(2, `the relay closed the connection after ${walker.sent()} updates`);
    setTimeout(() => process.exit(2), 1000).unref();
  });
}

module.exports = {
  movesIn,
  IN_WORLD_RE,
  CORRECTED_RE,
  correctedLine,
  onCorrection,
  SEND_HZ,
  MAX_STEP_M,
  MAX_SPEED_MPS,
  DEFAULT_NAME,
  TEST_BOT_PREFIX,
  parseOptions,
  nameFor,
  makeWalk,
  senderClockS,
  normaliseServer,
  httpBase,
  fetchShip,
  joinMessage,
  logOthers,
  isLoopback,
  loadNoble,
  masterSeedFrom,
  deriveIdentity,
  identifyPreimage,
  audienceOf,
  chatPreimage,
  buildChatMessage,
  signIn,
  joinWorld,
  startWalking,
  pathPoint,
  facingQuat,
  chooseCenter,
  homePlotLine,
  presentLines,
  // Building in the shared world (ship homes increment 5).
  BLUEPRINTS_RON,
  readBlueprints,
  quarterTurn,
  turnOf,
  parseCommand,
  buildMessage,
  unbuildMessage,
  SEND_INTERVAL_MS,
  RATE_LIMITED_RETRY_MS,
  RATE_LIMITED_TRIES,
  makeRequests,
  permitPreimage,
  mintPermit,
  fetchServerDid,
  base58,
  didFor,
  logBuilds,
  ranksLine,
  BUILT_RE,
  SAW_BUILT_RE,
  TOOK_DOWN_RE,
  SAW_UNBUILT_RE,
  REFUSED_RE,
  SNAPSHOT_PIECE_RE,
  SENT_RE,
  TOO_SOON_RE,
  RESENT_RE,
  RANKS_RE,
  DID_RE,
  SERVER_DID_RE,
  PERMIT_RE,
  HELP,
  // Private messages (ship homes 5b).
  parsePermitJson,
  wrapSocket,
  noteKeyCards,
  meet,
  keyCardOf,
  MEMBER_KEY_RULE,
  permitNoteText,
  isPermitNote,
  parsePermitNote,
  judgePermit,
  checkFriendPass,
  makeDms,
  PUBLIC_KEY_RE,
  DM_PASS_RE,
  DM_FOLLOW_RE,
  DM_UNFOLLOW_RE,
  DM_REQUEST_RE,
  PERMIT_RECEIVED_RE,
  PERMIT_OK_RE,
  PERMIT_REFUSED_RE,
  REQUEST_SENT_RE,
  PERMIT_SENT_RE,
  DM_PUT_OK_RE,
  DM_PUT_REFUSED_RE,
  // Where it lives, and a meal (ship homes increment 6).
  START_ID_RULE,
  INTERACT_REACH_M,
  STOREY_M,
  STOREY_BAND_BELOW_M,
  EYE_HEIGHT_M,
  onMyStorey,
  HOME_REQUEST,
  CHOOSE_HOME,
  DEFAULT_START,
  MOVE_HOME,
  HOME_GUESTS,
  HOME_COPY,
  TOKEN_HEADER,
  HOME_COPIED_RE,
  GUESTS,
  HOME_ANSWER,
  HOME_RE,
  HOME_CHOSEN_RE,
  HOME_MOVED_RE,
  HOME_REFUSED_RE,
  HOME_FREE_RE,
  HOME_GUESTS_RE,
  MEAL_TAKEN_RE,
  MEAL_REFUSED_RE,
  homeRequestMessage,
  chooseHomeMessage,
  moveHomeMessage,
  homeGuestsMessage,
  freeList,
  homeAnswerLines,
  homeFreeLine,
  foodStoresIn,
  isFoodStore,
  nearestStore,
  takeMealMessage,
  mealLine,
};

if (require.main === module) main();
