#!/usr/bin/env node
// load-test: how many people one HumanityOS server holds when a crowd arrives at once, and what
// gives way first (2026-12-23; planned as "F2" in docs/design/mobile-pilot.md).
//
//   just load-test 25                  one step of 25 people
//   just load-test 25,50,100 --hold 30
//   node scripts/load-test.js --help
//
// The real runs are on GitHub, not on the operator's PC (.github/workflows/load-test.yml, started
// by hand: 4 cores, as the live server has). What they found: docs/design/flood-defense.md.
//
// WHAT IT DOES. For each step it starts a relay of its own (scripts/lib/throwaway-relay.js: a copy
// of the exe, a new empty database, 127.0.0.1 only) with the server settings this tree ships, and
// brings in that many scripted newcomers at a steady rate. Each one is a real identity from an
// address of its own (X-Forwarded-For, as nginx says it on the live server) and does what a
// newcomer does: opens a socket, proves its key (solving the puzzle when the relay asks), reads
// #global, asks who whoever writes there is, joins the shared world as a guest in the town square and
// walks in circles there, sending its position 15 times a second as the game does (whoever stays in the
// chat has the list of members open instead). One in a hundred writes in #global: once at once (new
// accounts are told to wait a minute, and that is counted), and when the minute is over every twelve seconds.
//
// THE LINE (2026-12-23, docs/design/flood-defense.md section 15). With --waiting, that many more people stand in
// line for the shared world once the others are in, each from an address of its own, by the same small requests
// both apps make (src/relay/world_line_api.rs), and ask again as often as the relay says. Then five walkers
// leave the world, and whoever is told that it is their turn connects and goes in, with the chat full or not.
//
// PEOPLE AT HOME (2026-12-26, section 21 there). With --homes, that many of the walkers ask for a home of their own on the ship, as the
// game does, and walk there: the crowd in the square and the people all round the ring, whom it must not hold up. There are as
// many homes as data/ship/homes.ron opens: whoever finds none free stands in the square and is counted there.
//
// A WHOLE RING, AND THEN ONE SQUARE (2027-01-01, section 26 there). With --all-round those homes are not the ones nearest the town hall but
// spread evenly over every free home of the ship, right round it. With --to-square everybody at home then sets off for the first town
// square at so many metres a second, down their street and along Main Street, and every 30 seconds it is written down how many are
// there, how late movement is for them and for those still on the way, and what else has become slow.
//
// A SLOW LINE (2026-12-24, section 20 there). With --slow, that many of the walkers have a line that stops during the hold,
// for 5, 10 and 20 seconds, as a phone's does in a lift: nothing is read and nothing sent. Then it is measured how long until they
// are told where people are NOW, whether the relay had to skip messages to them, and, asked for as the game does after a skip
// (`game_view_again`), how many people had come into their view or left it without their being told. The system keeps megabytes
// for a connection on one computer, which hides a short stop from the relay: load-test.yml makes that small first.
//
// WHAT IT MEASURES, in two parts: the ARRIVAL (first person to last) and the HOLD (everyone in,
// walking): who got in and what the others were told; the sign-in's wait on the relay; how old a
// position is when another player gets it, and how many times a second each player is sent each
// other one (a game sends 15; the relay passes on every one of the nearest players' and fewer of the
// rest, data/ship/shared_world.ron); bytes to each person and in total; the relay's processor
// and memory; the database's growth; and how often the relay skipped messages to a person who had
// fallen behind (`resync`).
//
// WHY IT CANNOT BE AIMED. It has no option that names a server: it only ever connects to the relay
// it started itself, on 127.0.0.1 (scripts/lib/raw-ws.js opens no other address), and an argument
// that looks like an address is refused in words. A load test pointed at united-humanity.us would
// be an attack on it.
//
// READING THE NUMBERS. The crowd runs on the same computer as the relay and takes some of its
// processor. The crowd's own business is measured too ("crowd busy"): when a crowd thread is more
// than 85% busy, the delays are partly its own and the step says so. There is no network between
// them, so the bytes are what a line would HAVE to carry, not what one can.

"use strict";

const fs = require("node:fs");
const http = require("node:http");
const https = require("node:https");
const os = require("node:os");
const path = require("node:path");
const { performance } = require("node:perf_hooks");
const { Worker, isMainThread, parentPort, workerData } = require("node:worker_threads");
const RAW = require("./lib/raw-ws.js");
const MOVE_ROW = require("./lib/move-row.js");
const SP = require("./second-player.js");

const REPO = path.resolve(__dirname, "..");
const DEFAULT_STEPS = [25, 50, 100, 200, 400, 600];
const SEND_HZ = SP.SEND_HZ;
/** One in this many people writes in #global, and says something this often: a few who talk and many who read, so a writer's key and
 *  who they are is new to everybody only once. (A new writer for every line is the worst case, section 23 of flood-defense.md.) */
const ONE_WRITER_IN = 100;
const TALKS_EVERY_MS = 12_000;
/** With --front: the port nginx passes to on a real server, where the relay listens then, and nginx's own. */
const RELAY_PORT = 3210;
const FRONT_PORT = 443;
/** What somebody who follows a link opens first, and how many connections a browser opens for it. */
const PAGES = ["/", "/chat"];
const BROWSER_OPENS = 6;
/** With --front, a newcomer looks at the website this often while everybody is there: does it still open for them? */
const LOOK_EVERY_MS = 5000;
/** People in line come this many a second, whatever --rate says: thousands at 10 a second would take all day. */
const LINE_RATE = 50;
/** How many walkers leave the world once people wait for their places. */
const LEAVERS = 5;
/** How long a slow line stops, seconds, one after another, with a few to breathe between them. */
const STALLS_S = [5, 10, 20];
const BREATHE_S = 5;
/** With --to-square: how long each measured piece of the way is, how many there are at most, and how many more once everybody is there. */
const SLICE_S = 30;
const MOST_SLICES = 30;
const SLICES_AFTER = 2;
/** After a skip the game asks who is in view this much later (src/engine/net_route.rs `VIEW_AGAIN`). */
const VIEW_AGAIN_MS = 5000;
/** A new account may not post for this long (relay handlers/chat_gate.rs), and a little over. */
const POST_AFTER_MS = 62_000;
/** How long a person waits to be let in, or for the world, before the test calls it a failure. */
const PATIENCE_MS = 45_000;
/** The name the crowd reaches its relay by, as people reach the live one by its own name behind
 *  nginx: a name only this test's relay answers to (its PUBLIC_HOSTS), and one no real server can
 *  have (.example, RFC 2606). The connection itself is always to 127.0.0.1. */
const CROWD_HOST = "crowd.example";
/** What the live server has free for the relay (2026-12-23: 5.9 GB in all, about 2.5 GB free). */
const LIVE_FREE_MB = 2500;

/** Seconds on the machine's own steady clock, the same in every thread of this process. */
const clockS = () => Number(process.hrtime.bigint()) / 1e9;

const HELP = `
load-test: bring a crowd to a relay of its own on this computer, and measure it.

  node scripts/load-test.js [steps] [options]

  steps               people in each step, commas between (default ${DEFAULT_STEPS.join(",")})
  --rate N            people arriving a second (default 10)
  --hold S            seconds everyone stays once in (default 65: past the minute a new
                      account waits before it may post)
  --world SHARE       the share who join the shared world and walk, 0 to 1 (default 1);
                      the others only read and write in #global, as website visitors do
  --world-people N    the most the shared world takes at once, in place of the shipped number (0: none is set, so
                      the relay goes by what it carries; 100000: no limit, to measure past it); the rest are put in line
  --line MBIT         the relay's line to everybody carries this many megabits a second (Linux; it slows this whole
                      computer's own network address, so not on one that somebody uses)
  --waiting N         this many more people stand in line for the shared world (default 0); five who
                      are in it then leave
  --homes N           this many of the walkers ask for a home on the ship and walk in it, all round the ring; the
                      others arrive in the town square, as whoever finds none free does (default 0)
  --cores N           the relay has only the first N cores of this computer and the crowd the others, to see what each
                      added one carries (Linux; with all of them they share, as without this)
  --slow N            this many of the walkers have a line that stops for ${STALLS_S.join(", ")} s during the hold (default 0)
  --standing SHARE    the share of those in the square who stand still, 0 to 1 (default 0)
  --writers N         one in N people writes in #global (default ${ONE_WRITER_IN})
  --front             everybody comes through nginx on this computer's port ${FRONT_PORT}, set up as on a real server to pass to
                      ${RELAY_PORT}, each from an address of their own (Linux; first: ip route add local 198.18.0.0/15 dev lo)
  --pages             with --front: everybody opens the website first, as whoever follows a link does
  --one-address       everybody comes from the same address, as at a school or behind a phone company's shared one
  --exe PATH          the relay to copy and run (default this tree's target/release build,
                      which must be a build of this tree)
  --any-build         take --exe as it is, without asking whether it is this tree's build
  --profile           also note where the relay's processor time goes during the hold (Linux, with perf)
  --all-round         the homes of --homes are spread evenly over every free home of the ship, right round it
  --to-square MPS     after the hold everybody at home sets off for the first town square, this many metres a second
  --crowd-threads N   threads the crowd runs on (default 2)
  --max-memory-mb N   stop a step when the relay holds more (default 9000), so a runaway step
                      ends in words and not with the computer out of memory
  --out FILE          write everything measured as JSON (and FILE with .md: the table)

It takes no server address, on purpose: it only ever tests the relay it starts on 127.0.0.1.
`;

/** Read the command line. Throws, in words, for anything wrong and for anything that looks like a
 *  server to aim at. */
function parseOptions(argv) {
  const o = { steps: DEFAULT_STEPS, rate: 10, hold: 65, world: 1, worldPeople: null, waiting: 0, homes: 0, line: null, cores: null, slow: 0, standing: 0, writers: ONE_WRITER_IN, front: false, pages: false, exe: null, anyBuild: false, crowdThreads: 2, maxMemoryMb: 9000, out: null, profile: false, help: false };
  const num = (name, v, lo, hi) => {
    const n = Number(v);
    if (v === undefined || v === "" || !Number.isFinite(n) || n < lo || n > hi) throw new Error(`${name} takes a number from ${lo} to ${hi}, got ${JSON.stringify(v)}`);
    return n;
  };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (/^--(server|host|url|address|port|allow-remote)\b/.test(a) || /^(wss?|https?):\/\//i.test(a) || (/[a-z]/i.test(a) && !a.startsWith("--"))) {
      throw new Error(`"${a}": this test takes no server. It only ever connects to the relay it starts itself on ${RAW.LOOPBACK}; pointed at a live server it would be an attack on it.`);
    }
    if (a === "--help") o.help = true;
    else if (a === "--rate") o.rate = num(a, argv[++i], 0.1, 200);
    else if (a === "--hold") o.hold = num(a, argv[++i], 1, 3600);
    else if (a === "--world") o.world = num(a, argv[++i], 0, 1);
    else if (a === "--world-people") o.worldPeople = Math.round(num(a, argv[++i], 0, 100_000));
    else if (a === "--waiting") o.waiting = Math.round(num(a, argv[++i], 0, 10000));
    else if (a === "--line") o.line = Math.round(num(a, argv[++i], 1, 100000));
    else if (a === "--homes") o.homes = Math.round(num(a, argv[++i], 0, 5000));
    else if (a === "--all-round") o.allRound = true;
    else if (a === "--to-square") o.toSquare = num(a, argv[++i], 0, SP.MAX_SPEED_MPS);
    else if (a === "--cores") o.cores = Math.round(num(a, argv[++i], 1, 1024));
    else if (a === "--slow") o.slow = Math.round(num(a, argv[++i], 0, 1000));
    else if (a === "--standing") o.standing = num(a, argv[++i], 0, 1);
    else if (a === "--writers") o.writers = Math.round(num(a, argv[++i], 1, 1e6));
    else if (a === "--front") o.front = true;
    else if (a === "--pages") o.pages = true;
    else if (a === "--one-address") o.oneAddress = true;
    else if (a === "--exe") o.exe = path.resolve(argv[++i] || "");
    else if (a === "--any-build") o.anyBuild = true;
    else if (a === "--profile") o.profile = true;
    else if (a === "--crowd-threads") o.crowdThreads = Math.round(num(a, argv[++i], 1, 16));
    else if (a === "--max-memory-mb") o.maxMemoryMb = num(a, argv[++i], 100, 1e6);
    else if (a === "--out") o.out = path.resolve(argv[++i] || "");
    else if (/^\d+(,\d+)*$/.test(a)) o.steps = a.split(",").map((s) => num("steps", s, 1, 5000));
    else throw new Error(`unknown option ${a} (--help lists them)`);
  }
  if (o.pages && !o.front) throw new Error("--pages needs --front: nginx serves the website, not the relay");
  if ((o.allRound || o.toSquare) && !o.homes) throw new Error("--all-round and --to-square are about people at home: say how many with --homes");
  const stops = sum(STALLS_S) + BREATHE_S * (STALLS_S.length + 1);
  if (o.slow && o.hold < stops) throw new Error(`--slow needs --hold ${stops} or more: the lines stop for ${STALLS_S.join(", ")} seconds, one after another`);
  return o;
}

// ── What a frame is, from its first bytes ─────────────────────────────────────

const TYPE_AT = '{"type":"'.length;
const GAME_PREFIX = '{"type":"system","message":"__game__:';
const GAME_AT = GAME_PREFIX.length;
const SYSTEM = Buffer.from('system"');
const GAME_MARK = Buffer.from("__game__:");
const TYPE_MARK = Buffer.from('\\"type\\":\\"');
const has = (buf, at, end, want) => at + want.length <= end && buf.compare(want, 0, want.length, at, at + want.length) === 0;
const quoted = (buf, at, end) => {
  let e = at;
  while (e < end && e < at + 40 && buf[e] !== 0x22 && buf[e] !== 0x5c) e++;
  return buf.latin1Slice(at, e);
};

/** The kind of one frame: its `type`, or for a game message the game's own type. `buf` holds the
 *  frame from `start` to `end` (a counted member list is cut). */
function kindOf(buf, start, end) {
  const at = start + TYPE_AT;
  if (!has(buf, at, end, SYSTEM)) return quoted(buf, at, end);
  if (!has(buf, start + GAME_AT - GAME_MARK.length, end, GAME_MARK)) return "system";
  const body = buf.subarray(start + GAME_AT, end);
  const t = body.indexOf(TYPE_MARK);
  return t < 0 ? "game" : quoted(body, t + TYPE_MARK.length, body.length);
}

/** This process runs on the cores `from` to `to` from now on: this thread, or all of its threads. */
function onCores(from, to, everyThread) {
  const { execFileSync } = require("node:child_process");
  execFileSync("taskset", [everyThread ? "-acp" : "-cp", `${from}-${to}`, String(process.pid)], { stdio: "ignore" });
}

/** The computer's own address (127.0.0.1) carries `mbit` a second from now on, as a server's line does; null: as much as it can. */
function lineOf(mbit) {
  const { execFileSync } = require("node:child_process");
  const to = mbit ? ["replace", "dev", "lo", "root", "tbf", "rate", `${mbit}mbit`, "burst", "256k", "latency", "500ms"] : ["del", "dev", "lo", "root"];
  execFileSync("sudo", ["-n", "tc", "qdisc", ...to], { stdio: mbit ? "inherit" : "ignore" });
}

/** Whether walker `i` of `walkers` is one of the `homes` who have a home: evenly among them all. Pure. */
function hasHome(i, walkers, homes) {
  return i < walkers && Math.floor(((i + 1) * homes) / walkers) > Math.floor((i * homes) / walkers);
}

/** `n` of the homes that are free on the maps of a ship's rings (GET /api/ship/homes), evenly over them all, right round each ring: its
 *  plot's id, its ring and its row. Not in their order round the ring, so that whoever comes first is not all in one place. Pure. */
function homesAllRound(maps, n) {
  const free = [];
  for (const m of maps) {
    for (let col = 0; col < m.cols; col++) {
      // A plot's id counts outward from Main Street, past it and before it by turns (home_cells.rs `PlotKey::at`).
      const out = col < Math.ceil(m.cols / 2) ? col * 2 : (m.cols - col) * 2 - 1;
      for (let row = 0; row < m.rows; row++) if (m.kinds[row * m.cols + col] === "h") free.push({ plot: `r${m.ring}-${row}-${out}`, ring: m.ring, row });
    }
  }
  const take = Math.min(n, free.length);
  const turn = Math.ceil(take * 0.382);
  const taken = new Set();
  return Array.from({ length: take }, (_, i) => {
    let k = (i * turn) % take;
    while (taken.has(k)) k = (k + 1) % take;
    taken.add(k);
    return free[Math.floor((k * free.length) / take)];
  });
}

/** The way from the homes to the square: where each row's street is, along the ship, and the middle of the square. `at`: where everybody
 *  arrived, those at home with their row, the others in the square. An odd row's homes stand turned half round (`PlotKey::home_turned`),
 *  so what the arrival is off the middle of its plot falls away between an even row's and an odd one's. Pure. */
function wayToSquare(map, at) {
  const rowX = (row) => map.margin_m + map.path_m + Math.floor(row / 2) * (2 * map.along_m + map.path_m) + (row % 2) * map.along_m;
  const middle = (list) => list.sort((a, b) => a - b)[Math.floor(list.length / 2)];
  const off = (odd) => middle(at.filter((p) => p.home && p.row % 2 === odd).map((p) => p.at[0] - rowX(p.row) - map.along_m / 2));
  const from = (off(0) + off(1)) / 2;
  const guests = at.filter((p) => !p.home);
  if (!Number.isFinite(from) || !guests.length) throw new Error("the way to the square needs people at home on both sides of a street, and somebody in the square");
  const square = [0, 1, 2].map((k) => middle(guests.map((p) => p.at[k])));
  // An even row has its street before it, an odd one behind it.
  const streets = Array.from({ length: map.rows }, (_, row) => from + rowX(row) + (row % 2 ? map.along_m + map.path_m / 2 : -map.path_m / 2));
  return { ring: map.ring, streets, square, mainStreetZ: -map.cross_m / 2 };
}

/** How long ago each row of a message of movement was true, ms: the walker's own clock when it sent
 *  the move (all of the crowd's is this one) against `now`, seconds. The clock in a row comes round
 *  every 13 s, and the relay lets go of anything older than one. */
function agesIn(buf, start, end, now) {
  const ages = [];
  // (Up to half a second into the future counts as that, and not as 12.6 s ago.)
  MOVE_ROW.eachRow(buf, start, end, (row) => ages.push(((now - MOVE_ROW.clockAt(buf, row) + 0.5) % MOVE_ROW.CLOCK_ROUND_S - 0.5) * 1000));
  return ages;
}

// ── Delays, counted in bins so threads can add theirs up ──────────────────────

const BINS = 11_200;
const binOf = (ms) => (ms < 10_000 ? Math.max(0, Math.floor(ms)) : 10_000 + Math.min(1199, Math.floor((ms - 10_000) / 100)));
const msOf = (bin) => (bin < 10_000 ? bin : 10_000 + (bin - 10_000) * 100);
/** The value `share` (0 to 1) of the counted delays are at or under, ms; null with none. */
function binPercentile(bins, share) {
  let total = 0;
  for (const c of bins) total += c;
  if (!total) return null;
  let left = Math.max(1, Math.ceil(total * share));
  for (let i = 0; i < bins.length; i++) if ((left -= bins[i]) <= 0) return msOf(i);
  return msOf(bins.length - 1);
}
/** The same for a plain list of numbers. */
function percentile(list, share) {
  if (!list.length) return null;
  const s = [...list].sort((a, b) => a - b);
  return s[Math.min(s.length - 1, Math.max(0, Math.ceil(s.length * share) - 1))];
}

// ── The crowd: one thread's share of the people ───────────────────────────────

const PHASES = ["arrival", "hold"];
const newCounts = () => ({ bytes: 0, kinds: {}, sent: 0, rows: 0, delay: new Uint32Array(BINS), homeDelay: new Uint32Array(BINS), chatDelay: new Uint32Array(BINS), chats: 0, wait: performance.eventLoopUtilization() });

/** The address person `i` says they come from: 198.18.0.0/15, the range set aside for testing
 *  networks (RFC 2544), so it is nobody's. */
/** Ask nginx on this computer for a page, as the browser at the address `from` does. Answers { status, ms, body, why }. */
function askFront(from, url, { agent = null, method = "GET", headers = {}, body = null } = {}) {
  return new Promise((resolve) => {
    const t = performance.now();
    const how = { localAddress: from, servername: CROWD_HOST, rejectUnauthorized: false, path: url, method, timeout: PATIENCE_MS, headers: { host: CROWD_HOST, ...headers }, agent: agent || false };
    const req = https.request({ ...how, port: FRONT_PORT, host: RAW.LOOPBACK }, (res) => {
      const parts = [];
      res.on("data", (d) => parts.push(d));
      res.on("end", () => resolve({ status: res.statusCode, ms: performance.now() - t, body: Buffer.concat(parts) }));
      res.on("error", (e) => resolve({ status: 0, ms: performance.now() - t, why: e.code || e.message }));
    });
    req.on("error", (e) => resolve({ status: 0, ms: performance.now() - t, why: e.code || e.message }));
    req.on("timeout", () => req.destroy(new Error("no answer")));
    req.end(body);
  });
}
/** The files a page names in its own text: its scripts, styles and pictures. Pure. */
function filesOf(html, page) {
  const out = new Set();
  for (const m of html.matchAll(/<(?:script|link|img)\b[^>]*?\b(?:src|href)="([^"#]+)"/g)) {
    if (/^(https?:|data:|\/\/)/.test(m[1]) || /rel="(canonical|alternate)"/.test(m[0])) continue;
    const u = new URL(m[1], "https://" + CROWD_HOST + page);
    out.add(u.pathname + u.search);
  }
  return [...out];
}

const addressOf = (i) => `198.18.${Math.floor(i / 250)}.${(i % 250) + 1}`;
const nameOf = (i) => `Visitor${String(i).padStart(4, "0")}`;

async function crowdThread({ index, threads }) {
  const PUZZLE = require("../web/shared/puzzle.js");
  const BLAKE3 = require("../web/shared/blake3.js");
  const ADD_LINK = require("../web/shared/add-link.js");
  const KEYS_ONCE = require("../web/shared/keys-once.js");
  const noble = await SP.loadNoble();
  let people = [];
  let line = []; // people in line by plain requests, a person each until it is their turn
  let asks = [];
  let phase = "arrival";
  let counts = { arrival: newCounts(), hold: newCounts() };
  let step = null;
  /** Whose address this person comes from: their own, or with --one-address the first one's. */
  const at = (p) => (step.oneAddress ? 0 : p.i);
  let ticker = null;
  const told = new Map(); // the relay's words to people, digits as N -> how many
  const hear = (words) => {
    const w = String(words).replace(/\d+/g, "N").slice(0, 200);
    told.set(w, (told.get(w) || 0) + 1);
  };

  function makePerson(i) {
    const identity = SP.deriveIdentity(noble, SP.masterSeedFrom(noble, `load-test-${i}`, ""));
    return { i, name: nameOf(i), identity, card: SP.keyCardOf(identity), walk: null, nextAt: 0, state: "waiting", inWorld: false, waited: 0, askedAt: 0, puzzle: false, corrections: 0, resyncs: 0, stalls: [], missed: 0, knows: new Set(), httpMs: null, why: null, sayAt: Infinity, says: 0 };
  }

  /** GET a page of the relay as this person's browser does (POST with a `body`), and how long it took. */
  function get(p, url, body = null) {
    if (step.front) return askFront(addressOf(at(p)), url, { agent: p.browser, method: body ? "POST" : "GET", headers: body ? { "content-type": "application/json", "content-length": Buffer.byteLength(body) } : {}, body });
    return new Promise((resolve) => {
      const t = performance.now();
      const headers = { host: CROWD_HOST, "x-forwarded-for": addressOf(at(p)), ...(body ? { "content-type": "application/json", "content-length": Buffer.byteLength(body) } : {}) };
      const req = http.request({ host: RAW.LOOPBACK, port: step.port, path: url, method: body ? "POST" : "GET", headers, timeout: PATIENCE_MS }, (res) => {
        const parts = [];
        res.on("data", (d) => parts.push(d));
        res.on("end", () => resolve({ status: res.statusCode, ms: performance.now() - t, body: Buffer.concat(parts) }));
      });
      req.on("error", () => resolve({ status: 0, ms: performance.now() - t }));
      req.on("timeout", () => req.destroy());
      req.end(body);
    });
  }

  /** Person `p` takes a place in line, or asks where it is now, and asks again when the relay says. */
  async function ask(p) {
    if (phase === "closing") return;
    let body = null;
    if (!p.ticket) {
      const at = Date.now();
      const sig = p.identity.sign(new TextEncoder().encode(`hum/request/v2\n${CROWD_HOST}\nworld_line\n${at}`));
      body = JSON.stringify({ key: p.identity.publicKeyHex, timestamp: at, sig: Buffer.from(sig).toString("hex") });
    }
    const r = await get(p, `/api/world-line${body ? "" : `?ticket=${p.ticket}`}`, body);
    asks.push({ ms: r.ms, first: !!body, status: r.status });
    if (r.status !== 200 && p.sock) {
      // A walker the relay put in line: a place that is gone is taken anew, as the game does.
      p.ticket = null;
      p.again = setTimeout(() => ask(p), 5000);
      return;
    }
    if (r.status !== 200) {
      p.lineWhy = r.status ? `${r.status} ${String(r.body).slice(0, 120)}` : "no answer";
      return lineSettled();
    }
    const v = JSON.parse(r.body);
    p.ticket = v.ticket;
    p.place = v.place ?? null;
    if (!p.sock) lineSettled();
    if ((v.turn || v.in) && p.sock) return join(p);
    if (v.turn || v.in) {
      p.turnAt = performance.now();
      people.push(p);
      return arrive(p);
    }
    p.again = setTimeout(() => ask(p), (v.again_s + Math.random()) * 1000);
  }
  /** Everybody in line has a place, or was told why not. */
  function lineSettled() {
    if (line.every((p) => p.ticket || p.lineWhy)) parentPort.postMessage({ settled: true });
  }

  const settled = (p) => p.state === "in" || p.state === "failed";
  function settle(p, state, why = null) {
    if (settled(p)) return;
    clearTimeout(p.patience);
    p.state = state;
    p.why = why;
    if (state === "failed") p.sock && p.sock.close();
    if (people.every(settled)) parentPort.postMessage({ settled: true });
  }

  /** The website as a browser opens it: each page, then the files it names, over as many connections as a browser opens,
   *  which stay open afterwards until nginx closes them. Whoever cannot open a page goes no further. */
  async function openPages(p) {
    const t = performance.now();
    p.browser = new https.Agent({ keepAlive: true, maxSockets: BROWSER_OPENS });
    const seen = new Set();
    p.files = { asked: 0, bad: 0 };
    for (const page of PAGES) {
      const r = await get(p, page);
      if (r.status !== 200) {
        settle(p, "failed", `the website did not open: ${r.status || r.why}`);
        return false;
      }
      const files = filesOf(r.body.toString("utf8"), page).filter((f) => !seen.has(f) && seen.add(f));
      const got = await Promise.all(files.map((f) => get(p, f)));
      p.files.asked += files.length;
      p.files.bad += got.filter((g) => g.status !== 200).length;
    }
    p.siteMs = performance.now() - t;
    return true;
  }

  async function arrive(p) {
    if (step.pages && !p.siteMs && !(await openPages(p))) return;
    const startedAt = performance.now();
    const c = () => counts[phase];
    p.state = "connecting";
    p.askedAt = startedAt;
    p.patience = setTimeout(() => settle(p, "failed", p.signedIn ? "no answer to the join" : "no answer to the sign-in"), PATIENCE_MS);
    // The parts of the sign-in spent waiting for the relay, without this device's own signing.
    const waited = () => (p.waited += performance.now() - p.askedAt);
    let lastWords = null;
    const keys = KEYS_ONCE.connection();
    p.sock = RAW.connect({
      port: step.front ? FRONT_PORT : step.port,
      host: CROWD_HOST,
      forwardedFor: addressOf(at(p)),
      from: step.front ? addressOf(at(p)) : null,
      onBytes: (n) => {
        c().bytes += n;
        p[phase === "hold" ? "holdBytes" : "arrivalBytes"] = (p[phase === "hold" ? "holdBytes" : "arrivalBytes"] || 0) + n;
      },
      onOpen: () => p.sock.send(JSON.stringify({ type: "identify", public_key: p.identity.publicKeyHex, display_name: p.name, key_card: p.card, keys_once: true })),
      onEnd: (why) => {
        if (p.state === "in") p.dropped = why;
        // Told that it is their turn, and the connection refused: again in a moment, as the app does.
        if (p.turnAt && !p.signedIn && (p.tries = (p.tries || 0) + 1) < 10) {
          clearTimeout(p.patience);
          setTimeout(() => phase !== "closing" && arrive(p), 2000);
          return;
        }
        settle(p, "failed", lastWords || why);
      },
      onBinary: (buf, start, end) => {
        const kind = MOVE_ROW.isMoves(buf, start) ? "movement" : "bytes";
        const k = c().kinds[kind] || (c().kinds[kind] = [0, 0]);
        k[0]++;
        k[1] += end - start;
        if (kind !== "movement") return;
        // Whoever a crowd took out of their view, and is back in it with a row.
        if (p.drawn) {
          MOVE_ROW.crowdedOut(buf, start, end).forEach((id) => p.drawn.delete(id));
          MOVE_ROW.read(buf, p.at, start, end).forEach((row) => p.drawn.add(row.player_id));
        }
        // Back after a stop: how long until they are told of the present, and not of what was while it lasted.
        if (p.back && agesIn(buf, start, end, clockS()).some((age) => age < 500)) {
          p.stalls.push({ s: p.back.s, presentMs: performance.now() - p.back.at });
          p.back = null;
        }
        // Counted, and the age looked at in one of eight: a crowd of 400 is sent a hundred thousand rows a second.
        if ((k[0] & 7) !== 0) c().rows += MOVE_ROW.eachRow(buf, start, end);
        else for (const age of agesIn(buf, start, end, clockS())) c().rows++, c()[p.home && !p.there ? "homeDelay" : "delay"][binOf(age)]++;
      },
      onText: (buf, start, end) => {
        const kind = kindOf(buf, start, end);
        const k = c().kinds[kind] || (c().kinds[kind] = [0, 0]);
        k[0]++;
        k[1] += end - start;
        if (buf.subarray(start, end).includes(1)) {
          // Somebody's key, whole once and a number after that, as both apps read it.
          buf = Buffer.from(keys.whole(buf.toString("utf8", start, end)));
          [start, end] = [0, buf.length];
        }
        if (kind === "identify_challenge") {
          waited();
          const msg = JSON.parse(buf.toString("utf8", start, end));
          const sig = p.identity.sign(new TextEncoder().encode(SP.identifyPreimage(CROWD_HOST, msg.nonce, p.identity.publicKeyHex)));
          const answer = { type: "identify_response", sig_b64: Buffer.from(sig).toString("base64"), audience: CROWD_HOST };
          if (msg.puzzle) {
            p.puzzle = true;
            answer.puzzle = PUZZLE.solve({ seed: msg.nonce, bits: msg.puzzle.bits, parts: msg.puzzle.parts });
          }
          p.askedAt = performance.now();
          p.sock.send(JSON.stringify(answer));
        } else if (kind === "peer_list" && !p.signedIn) {
          waited();
          p.signedIn = true;
          p.signInMs = performance.now() - startedAt;
          afterSignIn(p);
        } else if (kind === "game_welcome") {
          const g = JSON.parse(JSON.parse(buf.toString("utf8", start, end)).message.slice(GAME_MARK.length));
          const me = g.world_snapshot.find((e) => e.entity_id === g.player_id);
          p.z = me.position[2];
          p.at = me.position;
          // Whoever has no home after all stands in the square, and is counted there.
          p.home = p.home && !!g.home_plot;
          // Whoever stands still sends nothing, as in the game.
          if (hasHome(p.i, step.n, Math.round(step.n * (1 - step.standing)))) startWalk(p, me.position);
          p.inWorld = true;
          p.wentInAt = Date.now();
          p.joinMs = performance.now() - p.joinedAt;
          if (p.turnAt) p.turnMs = performance.now() - p.turnAt;
          settle(p, "in");
          if (p.slow) p.drawn = new Set(g.world_snapshot.filter((e) => e.entity_id !== g.player_id && (e.entity_type === "player" || (e.components || {}).chore_agent)).map((e) => e.entity_id));
        } else if (p.drawn && /^game_(in_view|out_of_view|player_left)$/.test(kind)) {
          const g = JSON.parse(JSON.parse(buf.toString("utf8", start, end)).message.slice(GAME_MARK.length));
          const id = g.entity ? g.entity.entity_id : g.entity_id ?? g.player_id;
          const knew = p.drawn.has(id);
          const here = kind === "game_in_view";
          if (here) p.drawn.add(id);
          else p.drawn.delete(id);
          if (p.asked && knew !== here) p.missed++;
        } else if (kind === "game_position_correction") {
          const g = JSON.parse(JSON.parse(buf.toString("utf8", start, end)).message.slice(GAME_MARK.length));
          p.corrections++;
          p.corrected = Number(g.seq);
          if (p.walk) p.walk.corrected(p.corrected, g.position);
        } else if (kind === "chat") {
          const msg = JSON.parse(buf.toString("utf8", start, end));
          // Somebody new wrote in the open room: both apps ask who they are and hear of them from then on
          // (src/engine/member_rows.rs, web/chat/chat-members.js).
          if (msg.from && !p.knows.has(msg.from)) {
            p.knows.add(msg.from);
            p.sock.send(JSON.stringify({ type: "members_watch", ids: [idOf(msg.from)], more: true }));
          }
          if (typeof msg.timestamp === "number" && /^hello from /.test(msg.content || "")) {
            c().chats++;
            c().chatDelay[binOf(Date.now() - msg.timestamp)]++;
          }
        } else if (kind === "resync") {
          p.resyncs++;
          if (p.drawn && !p.askAgain) p.askAgain = setTimeout(() => viewAgain(p), VIEW_AGAIN_MS);
        } else if (kind === "system" || kind === "name_taken" || kind === "name_held") {
          const words = JSON.parse(buf.toString("utf8", start, end)).message;
          hear(words);
          if (!p.signedIn) lastWords = words;
          else if (p.state === "joining" && /disabled|full/.test(words)) settle(p, "failed", words);
        } else if (kind === "game_line") {
          // Put in line by the relay: they go on chatting, as the game goes on in their own world, and ask as it does until it is
          // their turn.
          const g = JSON.parse(JSON.parse(buf.toString("utf8", start, end)).message.slice(GAME_MARK.length));
          p.inLine = true;
          p.ticket = g.ticket;
          clearTimeout(p.again);
          p.again = setTimeout(() => ask(p), ((g.again_s || 1) + Math.random()) * 1000);
          settle(p, "in");
        } else if (kind === "game_join_denied") {
          const g = JSON.parse(JSON.parse(buf.toString("utf8", start, end)).message.slice(GAME_MARK.length));
          hear(g.message || g.reason);
          settle(p, "failed", g.message || g.reason);
        }
      },
    });
  }

  /** The id a member list has `key` under (web/shared/add-link.js): the same few writers over and over. */
  const ids = new Map();
  function idOf(key) {
    if (!ids.has(key)) ids.set(key, ADD_LINK.idOfKey(key, BLAKE3.hash));
    return ids.get(key);
  }

  async function afterSignIn(p) {
    p.state = "reading";
    if (p.i % step.writers === 0) p.sayAt = performance.now() + 1000;
    const pages = [await get(p, "/api/server-info"), await get(p, "/api/messages?channel=global&limit=100")];
    p.httpMs = Math.max(...pages.map((r) => r.ms));
    p.httpBad = pages.some((r) => r.status !== 200) ? pages.map((r) => r.status).join(" and ") : null;
    if (settled(p)) return;
    const world = p.turnAt || p.i / step.n < step.world;
    if (!world) {
      // The chat is on their screen, and the list of who is here beside it.
      p.sock.send(JSON.stringify({ type: "members_list", open: true, search: "", from: 0 }));
      return settle(p, "in");
    }
    // The look of the app before Play is pressed.
    await new Promise((r) => setTimeout(r, 1000));
    if (settled(p)) return;
    p.state = "joining";
    join(p);
  }

  function join(p) {
    p.joinedAt = performance.now();
    // Coming in gives nobody a home: they pick the first free one before.
    if (p.home) p.sock.send(JSON.stringify(p.plot ? SP.moveHomeMessage(p.plot.plot) : SP.chooseHomeMessage(SP.DEFAULT_START)));
    p.sock.send(JSON.stringify(SP.joinMessage(p.name, { skin: [0.72, 0.53, 0.42], hair: [0.12, 0.08, 0.05], height: 1.0 }, p.home ? step.ship : null)));
  }

  /** Some time after a skip, as the game does: whom this person draws, and what is not so comes back. What it brings is what
   *  the skip had lost (counted for three seconds: in a standing crowd nobody else comes or goes). */
  function viewAgain(p) {
    p.askAgain = null;
    p.asked = true;
    setTimeout(() => (p.asked = false), 3000);
    p.sock.send(JSON.stringify({ type: "game_view_again", drawn: [...p.drawn] }));
  }

  /** This person's line stops for each of STALLS_S, one after another. */
  async function stopAndGo(p) {
    for (const s of STALLS_S) {
      await new Promise((r) => setTimeout(r, BREATHE_S * 1000));
      if (p.state !== "in" || p.dropped || phase !== "hold") return;
      p.stopped = true;
      p.sock.stall();
      await new Promise((r) => setTimeout(r, s * 1000));
      p.stopped = false;
      p.back = { s, at: performance.now() };
      p.sock.goOn();
    }
  }

  function startWalk(p, at) {
    const near = (m) => (Math.random() * 2 - 1) * m;
    // At home everyone stays on their own plot, 34 by 55 m, whose middle they arrive in.
    const [off, wide] = p.home ? [3, 5] : [8, 10];
    const plan = { path: "circle", center: [at[0] + near(off), at[1], at[2] + near(off)], radius: 3 + Math.random() * wide, speed: 1.4 + Math.random() * 2 };
    p.walk = SP.makeWalk(plan, at, clockS());
    p.nextAt = clockS() + Math.random() / SEND_HZ;
  }

  /** Everyone's steps that are due, and lines to say: one timer for the thread. */
  function tick() {
    const now = clockS();
    const ms = performance.now();
    for (const p of people) {
      if (p.state !== "in" || p.dropped || p.stopped) continue;
      if (p.walk && now >= p.nextAt) {
        // Never a burst to catch up: a game that stalls sends one update when it goes on.
        p.nextAt = Math.max(p.nextAt + 1 / SEND_HZ, now);
        p.sock.send(JSON.stringify(p.walk.next(clockS()).msg));
        counts[phase].sent++;
        if (p.goes && !p.there && p.walk.onPath()) p.there = true;
      }
      if (ms >= p.sayAt) {
        p.says++;
        p.sock.send(JSON.stringify(SP.buildChatMessage(p.identity, p.name, `hello from ${p.name}, line ${p.says}`, Date.now())));
        p.sayAt = ms + (p.says === 1 ? POST_AFTER_MS : TALKS_EVERY_MS);
      }
    }
  }

  const doing = {
    prepare({ n, waiting }) {
      people = [];
      line = [];
      asks = [];
      told.clear();
      for (let i = index; i < n; i += threads) people.push(makePerson(i));
      for (let i = index; i < waiting; i += threads) line.push(makePerson(n + i));
      return {};
    },
    run(s) {
      step = s;
      phase = "arrival";
      counts = { arrival: newCounts(), hold: newCounts() };
      for (const p of people) {
        // (The first few walkers leave the world when people wait in line.)
        p.slow = p.i >= LEAVERS && p.i < LEAVERS + s.slow;
        p.home = hasHome(p.i, s.n * s.world, s.homes);
        p.plot = p.home && s.plots ? s.plots[Math.floor((p.i * s.homes) / (s.n * s.world))] || null : null;
        setTimeout(() => arrive(p), (p.i / s.rate) * 1000);
      }
      ticker = setInterval(tick, 4);
      if (!people.length) parentPort.postMessage({ settled: true });
      return {};
    },
    line() {
      line.forEach((p) => setTimeout(() => ask(p), ((p.i - step.n) / LINE_RATE) * 1000));
      if (!line.length) parentPort.postMessage({ settled: true });
      return {};
    },
    /** The first few walkers leave the world, and stay in the chat. */
    leave() {
      for (const p of people.filter((q) => q.i < LEAVERS && q.walk)) {
        p.walk = null;
        p.sock.send(JSON.stringify({ type: "game_leave" }));
      }
      return {};
    },
    stops() {
      people.filter((p) => p.slow && p.inWorld).forEach(stopAndGo);
      return {};
    },
    /** Where everybody in the world arrived. */
    where() {
      return people.filter((p) => p.inWorld && !p.dropped).map((p) => ({ home: p.home, row: p.plot ? p.plot.row : null, at: p.at }));
    },
    /** Everybody at home on the square's ring sets off for it: out to their street, along it to Main Street, and on that to the square. */
    gather({ ring, streets, square, mainStreetZ, mps }) {
      for (const p of people.filter((q) => q.home && q.plot && q.plot.ring === ring && q.walk && !q.dropped)) {
        const [at, street] = [p.walk.position(), streets[p.plot.row]];
        const near = (m) => (Math.random() * 2 - 1) * m;
        const route = [[street, at[1], at[2]], [street, square[1], mainStreetZ], [square[0], square[1], mainStreetZ]];
        const plan = { path: "circle", center: [square[0] + near(8), square[1], square[2] + near(8)], radius: 3 + Math.random() * 10, speed: 1.4 + Math.random() * 2, route, routeSpeed: mps };
        p.walk = SP.makeWalk(plan, at, clockS());
        // The last time the relay put them back goes with them: it takes no step that does not know of it.
        if (p.corrected) p.walk.corrected(p.corrected, at);
        p.goes = true;
      }
      return {};
    },
    there() {
      const going = people.filter((p) => p.goes);
      return { going: going.length, there: going.filter((p) => p.there).length, dropped: people.filter((p) => p.dropped).length, corrections: sum(people.map((p) => p.corrections)) };
    },
    phase({ name }) {
      const before = counts[phase];
      before.busy = performance.eventLoopUtilization(before.wait).utilization;
      delete before.wait;
      phase = name;
      if (counts[phase]) counts[phase].wait = performance.eventLoopUtilization();
      else counts[phase] = newCounts();
      return {};
    },
    finish() {
      clearInterval(ticker);
      const out = {
        line: { asks, people: line.map((p) => ({ place: p.place ?? null, turn: !!p.turnAt, turnMs: p.turnMs ?? null, why: p.lineWhy || (p.turnAt && p.state !== "in" ? p.why || "still going in when the step ended" : null) })) },
        counts: Object.fromEntries(Object.entries(counts).filter(([ph]) => ph !== "closing")),
        told: [...told],
        people: people.filter((p) => !p.turnAt).map((p) => ({ i: p.i, siteMs: p.siteMs ?? null, files: p.files || null, inLine: !!p.inLine, state: p.state, signedIn: !!p.signedIn, inWorld: p.inWorld, wentInAt: p.wentInAt ?? null, home: !!p.home, z: p.z ?? null, why: p.why, waitedMs: p.signedIn ? p.waited : null, signInMs: p.signInMs ?? null, joinMs: p.joinMs ?? null, httpMs: p.httpMs, httpBad: p.httpBad || null, puzzle: p.puzzle, corrections: p.corrections, resyncs: p.resyncs, stalls: p.slow ? p.stalls : null, missed: p.missed, dropped: p.dropped || null, holdBytes: p.holdBytes || 0, arrivalBytes: p.arrivalBytes || 0 })),
      };
      phase = "closing";
      counts.closing = newCounts();
      for (const p of [...people, ...line]) {
        clearTimeout(p.patience);
        clearTimeout(p.again);
        clearTimeout(p.askAgain);
        if (p.sock) p.sock.close();
        if (p.browser) p.browser.destroy();
      }
      return out;
    },
  };
  parentPort.on("message", (m) => {
    try {
      parentPort.postMessage({ id: m.id, answer: doing[m.do](m) });
    } catch (e) {
      parentPort.postMessage({ id: m.id, error: e.stack });
    }
  });
}

/** The crowd's threads, as the main thread talks to them. */
class Crowd {
  constructor(threads) {
    this.seq = 0;
    this.waiting = new Map();
    this.settledThreads = new Set();
    this.workers = Array.from({ length: threads }, (_, index) => {
      const w = new Worker(__filename, { workerData: { loadTestCrowd: { index, threads } } });
      w.on("message", (m) => {
        if (m.settled) this.settledThreads.add(index);
        const ask = this.waiting.get(m.id);
        if (!ask) return;
        this.waiting.delete(m.id);
        if (m.error) ask.no(new Error(m.error));
        else ask.yes(m.answer);
      });
      w.on("error", (e) => {
        this.broken = e;
        for (const { no } of this.waiting.values()) no(e);
      });
      return w;
    });
  }
  ask(what, args = {}) {
    if (what === "run" || what === "line") this.settledThreads.clear();
    return Promise.all(
      this.workers.map(
        (w) =>
          new Promise((yes, no) => {
            const id = ++this.seq;
            this.waiting.set(id, { yes, no });
            w.postMessage({ ...args, do: what, id });
          }),
      ),
    );
  }
  get settled() {
    return this.settledThreads.size === this.workers.length;
  }
  stop() {
    return Promise.all(this.workers.map((w) => w.terminate()));
  }
}

// ── The relay's processor and memory (Linux: /proc) ───────────────────────────

const TICKS_PER_S = 100; // USER_HZ, which Linux fixes at 100 for /proc
/** { cpuS, rssMb, peakMb } of process `pid`, or null where there is no /proc. */
function usageOf(pid) {
  try {
    const stat = fs.readFileSync(`/proc/${pid}/stat`, "utf8");
    const f = stat.slice(stat.lastIndexOf(")") + 2).split(" ");
    const status = fs.readFileSync(`/proc/${pid}/status`, "utf8");
    const kb = (name) => Number((status.match(new RegExp(`${name}:\\s+(\\d+)`)) || [])[1] || 0);
    return { cpuS: (Number(f[11]) + Number(f[12])) / TICKS_PER_S, rssMb: kb("VmRSS") / 1024, peakMb: kb("VmHWM") / 1024 };
  } catch {
    return null;
  }
}
/** The database's size with what waits beside it, MB. */
function databaseMb(dbPath) {
  let bytes = 0;
  for (const s of ["", "-wal"]) {
    try {
      bytes += fs.statSync(dbPath + s).size;
    } catch {}
  }
  return bytes / 1e6;
}
/** What the relay answers at `path`, and after how many ms; null when it does not within 5 s. */
function askRelay(port, path) {
  return new Promise((resolve) => {
    const t = performance.now();
    const req = http.get({ host: RAW.LOOPBACK, port, path, timeout: 5000 }, (res) => {
      const parts = [];
      res.on("data", (b) => parts.push(b));
      res.on("end", () => resolve({ status: res.statusCode, text: Buffer.concat(parts).toString("utf8"), ms: performance.now() - t }));
    });
    req.on("error", () => resolve(null));
    req.on("timeout", () => req.destroy());
  });
}
/** How long the relay takes to say it is well, ms, or null when it does not within 5 s. */
const healthMs = async (port) => (await askRelay(port, "/health"))?.ms ?? null;

// ── One step ──────────────────────────────────────────────────────────────────

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const sum = (list) => list.reduce((a, b) => a + b, 0);

async function runStep(n, opts, exe, crowd, say) {
  const { startRelay } = require("./lib/throwaway-relay.js");
  say(`${n} people: making their identities`);
  await crowd.ask("prepare", { n, waiting: opts.waiting });
  const config = JSON.parse(fs.readFileSync(path.join(REPO, "data", "server-config.json"), "utf8"));
  const all = os.cpus().length;
  if (opts.line) lineOf(opts.line);
  if (opts.cores) onCores(0, opts.cores - 1, false); // what this thread starts has them too
  const relay = await startRelay({ sourceExe: exe.path, expectSha256: exe.sha256, prefix: "load-test-relay-", config, port: opts.front ? RELAY_PORT : null, env: { PUBLIC_HOSTS: CROWD_HOST, HUMANITY_WORLD_TIMES: "1" } });
  if (opts.cores) onCores(opts.cores < all ? opts.cores : 0, all - 1, true);
  if (!relay.health) {
    const log = relay.logText().slice(-2000);
    await relay.stop();
    throw new Error(`the relay did not start:\n${log}`);
  }
  if (opts.worldPeople !== null) {
    // The relay's own copy of the file, read again within ten seconds (src/relay/world_line.rs).
    const file = path.join(relay.dir, "data", "server", "world_line.ron");
    fs.writeFileSync(file, fs.readFileSync(file, "utf8").replace(/^(\s*people:) \d+,/m, `$1 ${opts.worldPeople},`));
    await sleep(11_000);
  }
  const before = usageOf(relay.pid);
  const dbBefore = databaseMb(relay.dbPath);
  const samples = [];
  let last = { at: performance.now(), cpuS: before ? before.cpuS : 0 };
  let phase = "arrival";
  let over = null;
  const sampler = setInterval(async () => {
    const ph = phase;
    const u = usageOf(relay.pid);
    const at = performance.now();
    const s = { phase: ph, cores: u ? (u.cpuS - last.cpuS) / ((at - last.at) / 1000) : null, rssMb: u ? u.rssMb : null, health: undefined };
    if (u) last = { at, cpuS: u.cpuS };
    samples.push(s);
    if (u && u.rssMb > opts.maxMemoryMb && !over) over = `the relay's memory passed ${opts.maxMemoryMb} MB, so the step was stopped`;
    if (relay.exited() && !over) over = "the relay stopped by itself";
    s.health = await healthMs(relay.port);
  }, 1000);
  // Somebody new looks at the website, each time from an address of their own.
  const looks = [];
  const looker = opts.front ? setInterval(async () => {
    const ph = phase;
    const r = await askFront(addressOf(20_000 + looks.length), "/");
    looks.push({ phase: ph, ms: r.ms, said: r.status || r.why });
  }, LOOK_EVERY_MS) : null;
  let result;
  try {
    say(`${n} people: arriving at ${opts.rate} a second`);
    const t0 = performance.now();
    const begunAt = Date.now();
    const ship = opts.homes ? await SP.fetchShip(`http://${RAW.LOOPBACK}:${relay.port}`) : null;
    if (opts.homes && !ship) throw new Error("the relay names no ship, so nobody can have a home on it");
    const maps = opts.allRound || opts.toSquare ? await ringMaps(relay.port) : [];
    const plots = opts.allRound ? homesAllRound(maps, opts.homes) : null;
    if (plots && plots.length < opts.homes) throw new Error(`only ${plots.length} homes are free on this ship, and ${opts.homes} people want one: open more columns (data/ship/homes.ron)`);
    await crowd.ask("run", { n, port: relay.port, rate: opts.rate, world: opts.world, slow: opts.slow, homes: opts.homes, plots, ship, standing: opts.standing, writers: opts.writers, front: opts.front, pages: opts.pages, oneAddress: opts.oneAddress });
    const deadline = t0 + (n / opts.rate) * 1000 + 2 * PATIENCE_MS + 5000;
    while (!crowd.settled && performance.now() < deadline && !over) await sleep(200);
    const arrivalS = (performance.now() - t0) / 1000;
    if (!over) await sleep(2000);
    if (opts.waiting && !over) {
      say(`${n} people: ${opts.waiting} more stand in line for the shared world`);
      await crowd.ask("line");
      const until = performance.now() + (opts.waiting / LINE_RATE) * 1000 + PATIENCE_MS;
      while (!crowd.settled && performance.now() < until && !over) await sleep(200);
    }
    phase = "hold";
    const saidBefore = relay.logText().length;
    const arrivalSaid = relay.logText();
    await crowd.ask("phase", { name: "hold" });
    say(`${n} people: everyone has an answer after ${arrivalS.toFixed(0)} s; holding ${opts.hold} s`);
    const h0 = performance.now();
    if (opts.waiting) await crowd.ask("leave");
    if (opts.slow) await crowd.ask("stops");
    const profile = opts.profile && !over ? profileOf(relay.pid, Math.min(20, opts.hold - 5)) : null;
    while (performance.now() - h0 < opts.hold * 1000 && !over) await sleep(200);
    const holdS = (performance.now() - h0) / 1000;
    const saidByWay = relay.logText().length;
    const way = [];
    if (opts.toSquare && !over) {
      const to = wayToSquare(maps[0], (await crowd.ask("where")).flat());
      say(`${n} people: everybody at home sets off for the square at ${opts.toSquare} m/s`);
      await crowd.ask("gather", { ...to, mps: opts.toSquare });
      for (let left = MOST_SLICES, after = SLICES_AFTER; left > 0 && after > 0 && !over; left--) {
        phase = `way ${way.length + 1}`;
        const s0 = performance.now();
        await crowd.ask("phase", { name: phase });
        while (performance.now() - s0 < SLICE_S * 1000 && !over) await sleep(200);
        const seen = await crowd.ask("there");
        const all = (key) => sum(seen.map((s) => s[key]));
        way.push({ name: phase, seconds: (performance.now() - s0) / 1000, going: all("going"), there: all("there"), dropped: all("dropped"), corrections: all("corrections") });
        say(`${n} people: ${way.length * SLICE_S} s on the way, ${all("there")} of ${all("going")} are in the square`);
        // Whoever lost their connection never gets there.
        if (all("there") + all("dropped") >= all("going")) after--;
      }
    }
    phase = "closing";
    await crowd.ask("phase", { name: "closing" });
    const after = usageOf(relay.pid);
    const dbMb = databaseMb(relay.dbPath);
    const parts = await crowd.ask("finish");
    const log = relay.logText();
    result = summarise({ n, opts, parts, samples, arrivalS, holdS, begunAt, before, after, dbBefore, dbMb, log, over, way });
    result.looks = looks;
    const opened = parts.flatMap((p) => p.people).filter((p) => p.siteMs !== null).map((p) => p.siteMs).sort((a, b) => a - b);
    const files = parts.flatMap((p) => p.people).map((p) => p.files).filter(Boolean);
    if (opts.pages) result.site = { opened: opened.length, ms: { median: percentile(opened, 0.5), worst5: percentile(opened, 0.95) }, files: sum(files.map((f) => f.asked)), bad: sum(files.map((f) => f.bad)) };
    result.world = worldTimes(log.slice(saidBefore, way.length ? saidByWay : undefined));
    result.worldArrival = worldTimes(arrivalSaid);
    result.worldWay = way.length ? worldTimes(log.slice(saidByWay)) : null;
    result.full = fullTimes(log, begunAt);
    result.profile = profile ? await profile : null;
  } finally {
    clearInterval(sampler);
    clearInterval(looker);
    await crowd.ask("finish").catch(() => {});
    await relay.stop();
  }
  return result;
}

/** The map of each of the ship's rings, as the page Your home draws it. */
async function ringMaps(port) {
  const maps = [];
  for (;;) {
    const said = await askRelay(port, `/api/ship/homes?ring=${maps.length}`);
    if (!said || said.status !== 200) break;
    maps.push(JSON.parse(said.text).map);
  }
  if (!maps.length) throw new Error("the relay shows no map of its ship's homes");
  return maps;
}

/** Where the relay's processor time goes, for so many seconds: perf's own list, by function. Words when there is none. */
function profileOf(pid, seconds) {
  const { execFile } = require("node:child_process");
  const run = (args) => new Promise((done) => execFile("sudo", ["-n", "perf", ...args], { maxBuffer: 500e6 }, (e, out) => done(e && !out ? `no profile: ${e.message}` : out)));
  const file = path.join(require("./lib/scratch.js").dir(), `load-test-${pid}.perf`);
  // With who called whom, which needs a relay built with frame pointers (.github/workflows/load-test.yml does so for a profile).
  return run(["record", "-F", "299", "--call-graph", "fp", "-p", String(pid), "-o", file, "--", "sleep", String(seconds)])
    .then(() => run(["script", "-i", file, "--no-inline", "-F", "ip,sym,dso"]))
    .then((out) => (out.startsWith("no profile") ? out : whoseTime(out)));
}

/** Whose the processor's time is, from `perf script`'s samples: for each function of ours the share it and what it called of other
 *  people's code took (copying, hashing, sending), with the three largest of those beside it; then the same by the innermost
 *  function alone. Pure. */
function whoseTime(script) {
  const short = (s) => s.replace(/^\s*[0-9a-f]+\s+/, "").replace(/\s+\((?:.*\/)?([^/)]*)\)$/, (_, dso) => (/HumanityOS/.test(dso) ? "" : `  (${dso.slice(0, 18)})`)).replace(/\+0x[0-9a-f]+/, "").replace(/humanity_engine::/g, "").trim();
  const [ours, inner] = [new Map(), new Map()];
  let all = 0;
  for (const sample of script.split(/\n\s*\n/)) {
    const frames = sample.split("\n").filter((l) => /^\s*[0-9a-f]+\s/.test(l)).map(short);
    if (!frames.length) continue;
    all++;
    // Generic code of others names our types too (`Vec<humanity_ship::..>`): ours is what begins with our name.
    const own = frames.find((f) => /^<?&?(?:mut )?(?:relay|humanity_\w+|gui|net)::/.test(f)) || "(none of ours: the workers' own time, and the system's)";
    const under = ours.get(own) || new Map();
    ours.set(own, under.set(frames[0], (under.get(frames[0]) || 0) + 1));
    inner.set(frames[0], (inner.get(frames[0]) || 0) + 1);
  }
  const share = (n) => `${((100 * n) / all).toFixed(1).padStart(5)}%`;
  const most = (m) => [...m].sort((a, b) => b[1] - a[1]);
  const sum = (m) => [...m.values()].reduce((a, b) => a + b, 0);
  const lines = most(new Map([...ours].map(([own, under]) => [own, sum(under)]))).filter(([, n]) => n / all >= 0.004).slice(0, 45);
  return [
    `${all} samples. Whose time it is, with what it called of others' code:`,
    ...lines.map(([own, n]) => `${share(n)}  ${own.slice(0, 110)}${most(ours.get(own)).filter(([f]) => f !== own).slice(0, 3).map(([f, k]) => `\n          ${share(k)} ${f.slice(0, 90)}`).join("")}`),
    "The innermost alone:",
    ...most(inner).slice(0, 25).map(([f, n]) => `${share(n)}  ${f.slice(0, 120)}`),
  ].join("\n");
}

/** Each bin of the relay's times reaches this many times as far as the one before (src/relay/world_lock.rs). */
const WORLD_BIN = 1.5;

/** What the relay said of its shared world's lock between two of its lines (src/relay/world_lock.rs): for each name how often a
 *  second, how many milliseconds of each second, the middle, the slowest hundredth and the longest. Null without them. Pure. */
function worldTimes(log) {
  const lines = [...log.matchAll(/^(\S+).*?world times (\{.*\})\s*$/gm)].map((m) => ({ at: Date.parse(m[1].replace(/\x1b\[[0-9;]*m/g, "")), rows: JSON.parse(m[2]) }));
  if (lines.length < 2) return null;
  const [first, last] = [lines[0], lines[lines.length - 1]];
  const seconds = (last.at - first.at) / 1000;
  const rows = {};
  for (const [name, [n, ms, , bins]] of Object.entries(last.rows)) {
    const [n0, ms0, , bins0] = first.rows[name] || [0, 0, 0, []];
    if (n === n0) continue;
    const now = bins.map((v, i) => v - (bins0[i] || 0));
    const upTo = (share) => {
      let left = (n - n0) * share;
      const i = now.findIndex((v) => (left -= v) <= 0);
      return WORLD_BIN ** (i < 0 ? now.length : i + 1) / 1000;
    };
    rows[name] = { aSecond: (n - n0) / seconds, msASecond: (ms - ms0) / seconds, median: upTo(0.5), worst1: upTo(0.99), most: Math.max(...lines.slice(1).map((l) => (l.rows[name] ? l.rows[name][2] : 0))) };
  }
  return { seconds, rows };
}

/** Everything one step measured, as plain numbers. Pure. */
function summarise({ n, opts, parts, samples, arrivalS, holdS, begunAt, before, after, dbBefore, dbMb, log, over, way = [] }) {
  const people = parts.flatMap((p) => p.people);
  const inside = people.filter((p) => p.state === "in");
  const walkers = people.filter((p) => p.inWorld);
  const words = new Map();
  for (const [w, k] of parts.flatMap((p) => p.told)) words.set(w, (words.get(w) || 0) + k);
  const refused = new Map();
  for (const p of people.filter((q) => q.state !== "in")) {
    const w = String(p.why || "still waiting when the step ended").replace(/\d+/g, "N");
    refused.set(w, (refused.get(w) || 0) + 1);
  }
  const phaseOf = (name, seconds) => {
    const counts = parts.map((p) => p.counts[name]);
    const kinds = {};
    for (const c of counts) for (const [k, [f, b]] of Object.entries(c.kinds)) kinds[k] = [(kinds[k] ? kinds[k][0] : 0) + f, (kinds[k] ? kinds[k][1] : 0) + b];
    const add = (key) => {
      const total = new Float64Array(BINS);
      for (const c of counts) c[key].forEach((v, i) => (total[i] += v));
      return total;
    };
    const homeDelay = add("homeDelay");
    const delay = add("delay").map((v, i) => v + homeDelay[i]);
    const inSquare = add("delay");
    const ages = (bins) => ({ median: binPercentile(bins, 0.5), worst5: binPercentile(bins, 0.95), worst1: binPercentile(bins, 0.99) });
    const chatDelay = add("chatDelay");
    const ss = samples.filter((s) => s.phase === name);
    const cores = ss.map((s) => s.cores).filter((v) => v !== null);
    const health = ss.map((s) => s.health);
    const bytes = sum(counts.map((c) => c.bytes));
    const sent = sum(counts.map((c) => c.sent));
    const rows = sum(counts.map((c) => c.rows));
    const pairs = walkers.length * (walkers.length - 1);
    return {
      seconds,
      bytes,
      mbitPerS: (bytes * 8) / 1e6 / seconds,
      kbPerPersonPerS: inside.length ? bytes / 1000 / seconds / inside.length : null,
      kinds: Object.fromEntries(Object.entries(kinds).sort((a, b) => b[1][1] - a[1][1]).map(([k, [frames, b]]) => [k, { frames, bytes: b }])),
      positionsSent: sent,
      positionsArrived: rows,
      timesASecond: pairs ? rows / pairs / seconds : null,
      delayMs: ages(delay),
      squareDelayMs: ages(inSquare),
      homeDelayMs: ages(homeDelay),
      chatLines: sum(counts.map((c) => c.chats)),
      chatDelayMs: { median: binPercentile(chatDelay, 0.5), worst5: binPercentile(chatDelay, 0.95) },
      relayCores: { mean: cores.length ? sum(cores) / cores.length : null, most: cores.length ? Math.max(...cores) : null },
      healthMs: { median: percentile(health.filter((v) => v !== null && v !== undefined), 0.5), worst5: percentile(health.filter((v) => v !== null && v !== undefined), 0.95), unanswered: health.filter((v) => v === null).length },
      crowdBusy: Math.max(...counts.map((c) => c.busy ?? 0)),
      memoryMb: Math.max(...ss.map((s) => s.rssMb ?? 0)),
    };
  };
  const list = (key) => people.map((p) => p[key]).filter((v) => typeof v === "number");
  const behind = [...log.matchAll(/socket fell (\d+) broadcast messages behind/g)].map((m) => Number(m[1]));
  const rss = samples.map((s) => s.rssMb).filter((v) => v !== null);
  const asks = parts.flatMap((p) => p.line.asks);
  const inLine = parts.flatMap((p) => p.line.people);
  const lineWhy = new Map();
  for (const p of inLine.filter((q) => q.why)) lineWhy.set(p.why, (lineWhy.get(p.why) || 0) + 1);
  const line = !inLine.length ? null : {
    waiting: inLine.length,
    placed: inLine.filter((p) => p.place !== null || p.turn).length,
    turns: inLine.filter((p) => p.turn).length,
    wentIn: inLine.filter((p) => p.turnMs !== null).length,
    turnMs: { median: percentile(inLine.map((p) => p.turnMs).filter((v) => v !== null), 0.5), worst5: percentile(inLine.map((p) => p.turnMs).filter((v) => v !== null), 0.95) },
    asks: asks.length,
    askMs: { median: percentile(asks.map((a) => a.ms), 0.5), worst5: percentile(asks.map((a) => a.ms), 0.95) },
    troubles: [...lineWhy].sort((a, b) => b[1] - a[1]),
  };
  return {
    people: n,
    over,
    rate: opts.rate,
    cores: opts.cores,
    world: opts.world,
    letIn: people.filter((p) => p.signedIn).length,
    settledIn: inside.length,
    inWorld: walkers.length,
    putInLine: people.filter((p) => p.inLine).length,
    inWorldAfter: afterSeconds(walkers.map((p) => (p.wentInAt - begunAt) / 1000), arrivalS + holdS),
    line,
    homes: homesOf(walkers),
    slow: slowLines(people),
    refused: [...refused].sort((a, b) => b[1] - a[1]),
    told: [...words].sort((a, b) => b[1] - a[1]).slice(0, 12),
    askedPuzzle: people.filter((p) => p.puzzle).length,
    dropped: people.filter((p) => p.dropped).length,
    corrections: sum(people.map((p) => p.corrections)),
    signInWaitMs: { median: percentile(list("waitedMs"), 0.5), worst5: percentile(list("waitedMs"), 0.95), most: percentile(list("waitedMs"), 1) },
    signInMs: { median: percentile(list("signInMs"), 0.5), worst5: percentile(list("signInMs"), 0.95) },
    pagesMs: { median: percentile(list("httpMs"), 0.5), worst5: percentile(list("httpMs"), 0.95), bad: people.filter((p) => p.httpBad).length },
    joinMs: { median: percentile(list("joinMs"), 0.5), worst5: percentile(list("joinMs"), 0.95) },
    arrival: phaseOf("arrival", arrivalS + 2),
    hold: phaseOf("hold", holdS),
    way: way.map((s) => ({ ...s, ...phaseOf(s.name, s.seconds) })),
    resyncs: sum(people.map((p) => p.resyncs)),
    skippedMessages: sum(behind),
    memoryMb: { empty: before ? before.rssMb : null, most: after ? Math.max(after.peakMb, ...rss) : rss.length ? Math.max(...rss) : null },
    databaseMb: { before: dbBefore, grown: dbMb - dbBefore },
  };
}

/** How many of the walkers arrived at a home of theirs, and how far along the ring those homes lie, or null with none. Pure. */
function homesOf(walkers) {
  const zs = walkers.filter((p) => p.home && typeof p.z === "number").map((p) => p.z);
  return zs.length ? { people: zs.length, fromZ: Math.min(...zs), toZ: Math.max(...zs), stretches: new Set(zs.map((z) => Math.floor(z / 300))).size } : null;
}

/** What came of the lines that stopped, or null with none: by how long they did, how many, and how long after it they were told
 *  of the present; and what the relay had to skip. Pure. */
function slowLines(people) {
  const slow = people.filter((p) => p.stalls);
  if (!slow.length) return null;
  return {
    people: slow.length,
    stops: STALLS_S.map((s) => {
      const ms = slow.flatMap((p) => p.stalls.filter((b) => b.s === s).map((b) => b.presentMs));
      return { s, back: ms.length, presentMs: { median: percentile(ms, 0.5), most: percentile(ms, 1) } };
    }),
    skips: sum(slow.map((p) => p.resyncs)),
    missed: sum(slow.map((p) => p.missed)),
    dropped: slow.filter((p) => p.dropped).length,
  };
}

// ── What gave way ─────────────────────────────────────────────────────────────

/** Why a step is past what the server holds, one sentence each, worst first; empty when it held.
 *  The limits are what a person would notice, or what the live server has. Pure. */
function troubles(s) {
  const out = [];
  if (s.over) out.push(s.over);
  if (s.memoryMb.most !== null && s.memoryMb.most > LIVE_FREE_MB) out.push(`memory: ${Math.round(s.memoryMb.most)} MB, more than the ${LIVE_FREE_MB} MB the live server has free`);
  const turned = s.people - s.settledIn;
  if (turned) out.push(`${turned} of ${s.people} did not get in: ${s.refused.map(([w, k]) => `${k} x "${w}"`).join("; ")}`);
  if (s.signInWaitMs.worst5 > 3000) out.push(`sign-in: the slowest 5% waited ${(s.signInWaitMs.worst5 / 1000).toFixed(1)} s or more for the relay`);
  if (s.resyncs) out.push(`messages lost: the relay skipped ${s.skippedMessages} messages to people who had fallen behind, ${s.resyncs} times (a skipped one may be a private message or a chat line)`);
  if (s.hold.delayMs.worst5 !== null && s.hold.delayMs.worst5 > 500) out.push(`movement: the latest 5% of positions were ${s.hold.delayMs.worst5} ms old or more`);
  if (s.line && s.line.troubles.length) out.push(`the line: ${s.line.troubles.map(([w, k]) => `${k} x "${w}"`).join("; ")}`);
  if (s.line && !s.line.turns) out.push(`the line: ${LEAVERS} people left the world and nobody in line was told that it was their turn`);
  if (s.dropped) out.push(`${s.dropped} people lost their connection after getting in`);
  if (s.hold.healthMs.unanswered || s.arrival.healthMs.unanswered) out.push(`the relay did not answer /health within 5 s, ${s.hold.healthMs.unanswered + s.arrival.healthMs.unanswered} times`);
  return out;
}

const nf = (v, digits = 0) => (v === null || v === undefined || Number.isNaN(v) ? "-" : v.toFixed(digits));
const pair = (o, digits = 0) => `${nf(o.median, digits)} / ${nf(o.worst5, digits)}`;

/** The steps as a table and, under it, what gave way in each. Pure. */
/** When the relay said the world is full, or has room again, in seconds since the step began: "46 s full (262 in it, 61 of 200 late)". Pure. */
function fullTimes(log, begunAt) {
  const at = (l) => Math.round((Date.parse(l.replace(/\x1b\[[0-9;]*m/g, "").trim().split(/\s/)[0]) - begunAt) / 1000);
  return log.split("\n").filter((l) => /Shared world: (full|room)/.test(l)).map((l) => {
    const [, n, late, of] = /with (\d+) people in it, (\d+) of (\d+)/.exec(l) || [];
    return n ? `${at(l)} s full (${n} in it, ${late} of ${of} late)` : `${at(l)} s room again`;
  });
}

/** How many had gone in by then, some twelve times over the whole: [[second, people]]. Pure. */
function afterSeconds(wentIn, wholeS) {
  const every = Math.max(5, Math.ceil(wholeS / 12 / 5) * 5);
  return Array.from({ length: Math.ceil(wholeS / every) }, (_, i) => (i + 1) * every).map((at) => [at, wentIn.filter((s) => s <= at).length]);
}

/** The way to the square, piece by piece: how many are there, and how late movement, chat and the relay's own answer are by then. Pure. */
function wayTable(s) {
  const three = (d) => `${nf(d.median)} / ${nf(d.worst5)} / ${nf(d.worst1)}`;
  return [
    "",
    `**${s.people} people on their way to one square** (position age, ms: median / latest 5% / latest 1%)`,
    "",
    "| After, s | In the square | Position age there | Position age on the way | Chat line, ms | /health, ms | Relay cores | Mbit/s | Relay memory, MB | Lost their connection | Put back so far | The crowd's own threads |",
    "|---|---|---|---|---|---|---|---|---|---|---|---|",
    ...s.way.map((w, i) => `| ${nf(sum(s.way.slice(0, i + 1).map((q) => q.seconds)))} | ${w.there} of ${w.going} | ${three(w.squareDelayMs)} | ${three(w.homeDelayMs)} | ${pair(w.chatDelayMs)} | ${pair(w.healthMs)}${w.healthMs.unanswered ? ` (${w.healthMs.unanswered} unanswered)` : ""} | ${nf(w.relayCores.mean, 2)} | ${nf(w.mbitPerS, 1)} | ${nf(w.memoryMb)} | ${w.dropped} | ${w.corrections} | ${nf(w.crowdBusy * 100)}% |`),
  ];
}

function report(steps, about) {
  const rows = [
    "| People | Let in / in the world | Sign-in wait on the relay, ms (median / slowest 5%) | Position age, ms (median / latest 5%) | Each other person seen, times a second | To each person, KB/s | From the relay, Mbit/s | Sent during the arrival, MB | Relay's processor, cores | Relay's memory, MB | Database grew, MB | Times messages were skipped | Crowd busy |",
    "|---|---|---|---|---|---|---|---|---|---|---|---|---|",
  ];
  for (const s of steps) {
    const h = s.hold;
    rows.push(`| ${s.people} | ${s.letIn} / ${s.inWorld} | ${pair(s.signInWaitMs)} | ${pair(h.delayMs)} | ${nf(h.timesASecond, 1)} | ${nf(h.kbPerPersonPerS, 1)} | ${nf(h.mbitPerS, 1)} | ${nf(s.arrival.bytes / 1e6)} | ${nf(h.relayCores.mean, 2)} (arrival ${nf(s.arrival.relayCores.mean, 2)}) | ${nf(s.memoryMb.most)} | ${nf(s.databaseMb.grown, 1)} | ${s.resyncs} | ${nf(h.crowdBusy * 100)}% |`);
  }
  const lines = [`Load test, ${about}`, "", ...rows, ""];
  for (const s of steps) {
    const t = troubles(s);
    lines.push(`- **${s.people} people:** ${t.length ? t.join(". ") + "." : "held."}${s.hold.crowdBusy > 0.85 ? " (The crowd's own threads were over 85% busy: its delays are partly its own.)" : ""}`);
    if (s.putInLine) lines.push(`  - put in line by the relay when they wanted into the world: ${s.putInLine}; in the world after ${s.inWorldAfter.map(([at, n]) => `${at} s: ${n}`).join(", ")}`);
    if (s.full && s.full.length) lines.push(`  - the relay found the world full: ${s.full.join(", ")}`);
    if (s.line) lines.push(`  - in line: ${s.line.placed} of ${s.line.waiting} got a place; ${s.line.asks} questions, answered in ${pair(s.line.askMs)} ms; ${s.line.turns} were told it was their turn and ${s.line.wentIn} went in, ${pair(s.line.turnMs)} ms after that`);
    if (s.cores) lines.push(`  - the relay had ${s.cores} of the ${os.cpus().length} cores, and the crowd's threads were ${nf(s.hold.crowdBusy * 100)}% busy`);
    if (s.homes) lines.push(`  - ${s.homes.people} walk at home, from ${nf(s.homes.fromZ)} to ${nf(s.homes.toZ)} m along the ring, in ${s.homes.stretches} pieces of 300 m`);
    const three = (d) => `${nf(d.median)} / ${nf(d.worst5)} / ${nf(d.worst1)}`;
    if (s.inWorld) lines.push(`  - position age, ms (median / latest 5% / latest 1%): ${three(s.hold.delayMs)}${s.homes ? `; in the square ${three(s.hold.squareDelayMs)}; at home ${three(s.hold.homeDelayMs)}` : ""}`);
    if (s.slow) lines.push(`  - ${s.slow.people} with a line that stops: told of the present again ${s.slow.stops.map((b) => `${nf(b.presentMs.median)} ms (at most ${nf(b.presentMs.most)}) after ${b.s} s`).join(", ")}; ${s.slow.skips} skips, ${s.slow.missed} comings and goings missed and made good, ${s.slow.dropped} lost their connection`);
    const top = (ph) => Object.entries(s[ph].kinds).slice(0, 4).map(([k, v]) => `${k} ${(v.bytes / 1e6).toFixed(1)} MB in ${v.frames}`).join(", ");
    lines.push(`  - most of the arrival's bytes: ${top("arrival")}`);
    lines.push(`  - most of the hold's bytes: ${top("hold")}`);
    lines.push(`  - asked for a puzzle: ${s.askedPuzzle}; pages read in ${pair(s.pagesMs)} ms${s.pagesMs.bad ? ` (${s.pagesMs.bad} not answered 200)` : ""}; joined the world in ${pair(s.joinMs)} ms; chat lines took ${pair(s.hold.chatDelayMs)} ms (${s.hold.chatLines} arrived); /health answered in ${pair(s.hold.healthMs, 1)} ms; corrections ${s.corrections}; memory empty ${nf(s.memoryMb.empty)} MB`);
  }
  for (const s of steps.filter((q) => q.way && q.way.length)) lines.push(...wayTable(s));
  for (const s of steps.filter((q) => q.site)) lines.push(`- the website opened for ${s.site.opened} of ${s.people}, whole after ${pair(s.site.ms)} ms; ${s.site.bad} of its ${s.site.files} files did not come`);
  for (const s of steps.filter((q) => q.looks && q.looks.length)) {
    for (const ph of ["arrival", "hold"]) {
      const l = s.looks.filter((x) => x.phase === ph);
      const said = {};
      for (const x of l) said[x.said] = (said[x.said] || 0) + 1;
      if (l.length) lines.push(`- ${s.people} people, ${ph}: somebody new opened the website ${l.length} times: ${Object.entries(said).map(([w, k]) => `${k} x ${w}`).join(", ")}, ${nf(percentile(l.map((x) => x.ms).sort((a, b) => a - b), 0.5))} ms in the middle`);
    }
  }
  for (const [s, world, when] of steps.flatMap((q) => [[q, q.worldArrival, "the arrival"], [q, q.world, "the hold"], [q, q.worldWay, "the way to the square"]]).filter(([, w]) => w)) {
    lines.push("", `**${s.people} people: the shared world's lock and what is done under it** (${nf(world.seconds)} s of ${when})`, "", "| What | Times a second | ms of each second | Middle, ms | Slowest hundredth, ms | Longest, ms |", "|---|---|---|---|---|---|");
    const most = Object.entries(world.rows).sort((a, b) => b[1].msASecond - a[1].msASecond).slice(0, 26);
    for (const [name, r] of most) lines.push(`| ${name} | ${nf(r.aSecond, 1)} | ${nf(r.msASecond, 1)} | ${nf(r.median, 3)} | ${nf(r.worst1, 2)} | ${nf(r.most, 1)} |`);
    if (s.profile) lines.push("", "<details><summary>Where the relay's processor time goes</summary>", "", "```", s.profile, "```", "</details>");
  }
  return lines.join("\n") + "\n";
}

// ── Main ──────────────────────────────────────────────────────────────────────

/** The relay to run: this tree's own build (the freshness gate every rig asks), or with
 *  --any-build whatever --exe names. */
function chooseExe(opts) {
  const exe = opts.exe || path.join(REPO, "target", "release", require("./lib/platform.js").EXE_NAME);
  if (opts.anyBuild) {
    if (!fs.existsSync(exe)) throw new Error(`no relay at ${exe}`);
    return { path: exe, sha256: require("node:crypto").createHash("sha256").update(fs.readFileSync(exe)).digest("hex") };
  }
  const fresh = require("./lib/src-fingerprint.js").runFreshGate(exe, []);
  if (fresh.status !== 0) throw new Error("the relay is not a build of this tree (above). Build it (cargo build --release --features relay --no-default-features), or pass --any-build to test another on purpose.");
  return { path: exe, sha256: fresh.result.exe_sha256 };
}

async function main() {
  const say = (s) => console.log(`load-test: ${s}`);
  let opts;
  try {
    opts = parseOptions(process.argv.slice(2));
  } catch (e) {
    console.error(`load-test: ${e.message}`);
    process.exitCode = 1;
    return;
  }
  if (opts.help) return console.log(HELP);
  const exe = chooseExe(opts);
  const crowd = new Crowd(opts.crowdThreads);
  const about = `${new Date().toISOString().slice(0, 16)}Z on ${os.cpus().length} cores (${os.cpus()[0].model.trim()}), ${opts.rate} arriving a second, ${Math.round(opts.world * 100)}% of them walking in the town square, held ${opts.hold} s${opts.worldPeople !== null ? `, at most ${opts.worldPeople || "as many as the relay finds"} in the shared world` : ""}${opts.line ? `, over a line of ${opts.line} Mbit/s` : ""}${opts.waiting ? `, ${opts.waiting} more in line for it` : ""}${opts.slow ? `, ${opts.slow} with a line that stops` : ""}`;
  const steps = [];
  try {
    for (const n of opts.steps) {
      const s = await runStep(n, opts, exe, crowd, say);
      steps.push(s);
      const t = troubles(s);
      say(`${n} people: ${t.length ? t.join(". ") : "held"}`);
      // Written after every step, so a step that takes the computer down loses only itself.
      if (opts.out) {
        fs.writeFileSync(opts.out, JSON.stringify({ about, commit: process.env.GITHUB_SHA || null, steps }, null, 1));
        fs.writeFileSync(opts.out.replace(/\.json$/, "") + ".md", report(steps, about));
      }
    }
  } finally {
    await crowd.stop();
    if (opts.line) lineOf(null);
  }
  console.log("\n" + report(steps, about));
}

module.exports = { whoseTime, fullTimes, parseOptions, kindOf, agesIn, binOf, msOf, binPercentile, percentile, troubles, summarise, worldTimes, slowLines, hasHome, homesOf, homesAllRound, wayToSquare, wayTable, report, addressOf, nameOf, BINS, LIVE_FREE_MB };

if (!isMainThread && workerData && workerData.loadTestCrowd) crowdThread(workerData.loadTestCrowd);
else if (require.main === module) {
  main().catch((e) => {
    console.error(`load-test: ${e.stack || e}`);
    process.exitCode = 1;
  });
}
