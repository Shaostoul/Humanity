// The scripted second player (scripts/second-player.js): the parts that need
// no relay (week plan Day 3, 2026-10-02).
//
// Run: node --test scripts/tests/second-player.test.js   (in `just rig-tests`)
//
// Pure node: nothing is booted, nothing is connected to, well under a second,
// which is why it can sit inside `just verify`. The tests that run the script
// against a REAL relay boot one, so they live in their own file and recipe:
// scripts/tests/second-player-relay.test.js, `just verify-second-player`.
//
// What this proves, in plain terms:
//  1. Its paths and its facing use the desktop app's own conventions.
//  2. No single step is ever longer than MAX_STEP_M, even after a long pause,
//     and no walk faster than MAX_SPEED_MPS, so the relay's speed check (ship
//     homes increment 4: at most 46.9 m banked, 25 m/s on foot) never corrects
//     one; and a correction, should one come, stands the walker where the relay
//     holds it and every later update says so.
//  3. The timestamp follows THE TIMESTAMP RULE (top of second-player.js): the
//     sender's own clock in SECONDS, moving on by exactly the time step the
//     walk used, so velocity = distance moved / stamp difference.
//  4. Its default name starts with TestBot (kept off the server's member
//     list), and a `--seed random` run without `--name` gets a name of its
//     own, so a second random run is not refused as "already registered".

const { test } = require("node:test");
const assert = require("node:assert");

const sp = require("../second-player.js");
const NAMES = require("../../web/shared/names.js");
const BLAKE3 = require("../../web/shared/blake3.js");
const ADD_LINK = require("../../web/shared/add-link.js");
const { bankedAllowanceM } = require("../lib/copresence-judge.js");
const fs = require("fs");
const path = require("path");
// The relay's own rules for moving aboard (data/ship/shared_world.ron, crates/humanity-ship/src/moves.rs).
const RULES = fs.readFileSync(path.join(__dirname, "..", "..", "data", "ship", "shared_world.ron"), "utf8");
const ON_FOOT_MPS = Number(RULES.match(/on_foot_mps:\s*([0-9.]+)/)[1]);

const dist = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

// Red checks run 2026-10-02, each restored afterwards:
//  - facingQuat's yaw changed to atan2(vx, vz) (the crew NPCs' convention,
//    not the desktop camera's): FAILED here at "walking (0, 1) faces (0, -1)",
//    and the relay test at "it faces the way it walks (cos -0.999)".
//  - pathPoint's circle drawn at radius 1 instead of r: FAILED here at "every
//    circle point is radius metres out (s=0)", and the relay test at "only the
//    last 0 of 129 updates were on the circle".
// The walker's own "in the world" line, with and without a start asked for: the rig reads both with
// IN_WORLD_RE. Seen red 2026-10-12: verify-starts' walker joined with --start cabin, printed
// "(asked for a cabin)" before the comma, and the rig's pattern judged it never in the world.
test("the in-world line is read whether or not the walker asked for a start", () => {
  const plain = "second-player: in the world as entity 7, starting at (1.00, 1.70, -2.50)";
  const cabin = "second-player: in the world as entity 38 (asked for a cabin), starting at (82.07, 1.70, 89.25)";
  assert.deepStrictEqual(plain.match(sp.IN_WORLD_RE).slice(1), ["7", "1.00", "1.70", "-2.50"]);
  assert.deepStrictEqual(cabin.match(sp.IN_WORLD_RE).slice(1), ["38", "82.07", "1.70", "89.25"]);
});

test("paths and facing use the desktop app's conventions", () => {
  // The desktop camera at yaw looks along (sin yaw, 0, -cos yaw)
  // (src/renderer/camera.rs forward) and sends [0, sin(yaw/2), 0, cos(yaw/2)]
  // (src/engine/net_route.rs send_game_position). Turn a rotation back into
  // the way it looks, and it must be the way we walked.
  const looksAlong = (q) => {
    const yaw = 2 * Math.atan2(q[1], q[3]);
    return [Math.sin(yaw), -Math.cos(yaw)];
  };
  for (const [vx, vz] of [[1, 0], [0, 1], [-1, 0], [0, -1], [0.6, -0.8], [-3, 4]]) {
    const [fx, fz] = looksAlong(sp.facingQuat(vx, vz));
    const n = Math.hypot(vx, vz);
    assert.ok(Math.abs(fx - vx / n) < 1e-9 && Math.abs(fz - vz / n) < 1e-9, `walking (${vx}, ${vz}) faces (${fx}, ${fz})`);
  }
  // A camera turned a quarter (yaw = +90 degrees) looks along +X.
  const q = sp.facingQuat(1, 0);
  assert.ok(Math.abs(q[1] - Math.sin(Math.PI / 4)) < 1e-9, "a walker facing +X sends the desktop's yaw of +90 degrees");

  const circle = { path: "circle", center: [5, 1.7, -2], radius: 3 };
  for (let s = 0; s < 40; s += 0.7) {
    const p = sp.pathPoint(circle, s);
    assert.ok(Math.abs(Math.hypot(p[0] - 5, p[2] + 2) - 3) < 1e-9, `every circle point is radius metres out (s=${s})`);
    assert.equal(p[1], 1.7);
  }
  const line = { path: "line", axis: "z", center: [0, 0, 0], radius: 2 };
  assert.deepEqual(sp.pathPoint(line, 0), [0, 0, -2], "a line starts at one end");
  assert.deepEqual(sp.pathPoint(line, 4), [0, 0, 2], "reaches the other end after twice the radius");
  assert.deepEqual(sp.pathPoint(line, 6), [0, 0, 0], "and comes back");
});

// Red check run 2026-10-02: the cap taken out of makeWalk's path step
// (`travelled += plan.speed * dt`, the code before this date). FAILED at
// "after a 120 s pause the step on the path was 148.9 m". A 1.4 m/s walk
// round a 100 m circle covers 168 m of path in 120 s, and the straight line
// between those two points is 148.9 m: the relay would drop that update and,
// measuring every later one from the old place, all the ones after it.
test("no step is longer than MAX_STEP_M, even after a long pause", () => {
  assert.ok(sp.MAX_STEP_M < bankedAllowanceM(RULES), `the cap (${sp.MAX_STEP_M} m) sits under what the relay lets anyone bank (${bankedAllowanceM(RULES)} m)`);
  const plan = { path: "circle", center: [0, 1.7, 0], radius: 100, speed: 1.4 };

  // On the path from the start.
  const walk = sp.makeWalk(plan, sp.pathPoint(plan, 0), 1);
  let prev = walk.here();
  let now = 1;
  for (const pause of [1 / 15, 120, 1 / 15, 600, 1 / 15]) {
    now += pause;
    const { msg } = walk.next(now);
    const step = dist(msg.position, prev.position);
    assert.ok(step <= sp.MAX_STEP_M + 1e-9, `after a ${pause.toFixed(2)} s pause the step on the path was ${step.toFixed(1)} m`);
    assert.ok(step > 0, "and it still moved on");
    prev = msg;
  }

  // On the way from a spawn point 1 km away to the start of the path,
  // including a pause on the way.
  const far = sp.makeWalk(plan, [1100, 1.7, 0], 1);
  prev = far.here();
  now = 1;
  for (const pause of [1 / 15, 10, 1 / 15, 30]) {
    now += pause;
    const { msg } = far.next(now);
    const step = dist(msg.position, prev.position);
    assert.ok(step <= sp.MAX_STEP_M + 1e-9, `after a ${pause.toFixed(2)} s pause the step towards the path was ${step.toFixed(1)} m`);
    assert.ok(dist(msg.position, far.target) < dist(prev.position, far.target), "and it got closer to the path");
    prev = msg;
  }
});

// Red checks run 2026-10-02, each restored afterwards:
//  - makeWalk's stamp sent in milliseconds (`timestamp: clockS * 1000`, the
//    unit the script sent before this date): FAILED at "the first update
//    carries the sender clock as given (12.5 s)", and, with that line removed
//    too, at "the stamp moved on by the time step (66.667 s against a
//    0.0667 s step)".
//  - senderClockS counting milliseconds (`performance.now()` without the
//    / 1000): FAILED at "the sender clock counts seconds: 30 ms of waiting
//    moved it by 29.9334".
test("the timestamp is the sender's clock in seconds, moving on by the walk's own time step", () => {
  const plan = { path: "circle", center: [0, 1.7, 0], radius: 4, speed: 1.4 };
  // The sender may count from any start it likes; 12.5 s is as good as any.
  const t0 = 12.5;
  const walk = sp.makeWalk(plan, sp.pathPoint(plan, 0), t0);
  const first = walk.here();
  assert.equal(first.timestamp, t0, `the first update carries the sender clock as given (${t0} s)`);
  assert.deepEqual(first.velocity, [0, 0, 0], "standing still before the first step");

  let prev = first;
  let now = t0;
  // Uneven steps, as real timers give: the stamps must follow them exactly.
  for (const dt of [1 / 15, 1 / 15, 0.05, 0.2, 1 / 15, 0.0005]) {
    now += dt;
    const { msg } = walk.next(now);
    const stampDt = msg.timestamp - prev.timestamp;
    // A step under a millisecond is treated as one millisecond, by the stamp
    // and the velocity alike (makeWalk's next()).
    const used = Math.max(dt, 0.001);
    assert.ok(Math.abs(stampDt - used) < 1e-9, `the stamp moved on by the time step (${stampDt.toFixed(3)} s against a ${used.toFixed(4)} s step)`);
    const moved = [0, 1, 2].map((k) => (msg.position[k] - prev.position[k]) / stampDt);
    const err = Math.hypot(...[0, 1, 2].map((k) => msg.velocity[k] - moved[k]));
    assert.ok(err < 1e-6, `velocity = distance moved / stamp difference (sent ${msg.velocity.map((v) => v.toFixed(3))}, moved ${moved.map((v) => v.toFixed(3))})`);
    prev = msg;
  }

  const last = walk.stopped(now);
  assert.deepEqual(last.velocity, [0, 0, 0], "the last update stands still");
  assert.deepEqual(last.position, prev.position, "where it was");
  assert.ok(last.timestamp > prev.timestamp, "stamped after the update before it");

  // The real clock: seconds, steady, and never 0 (0 means "no clock").
  const a = sp.senderClockS();
  assert.ok(a > 0, "a sender clock reading is never 0");
  assert.ok(a < 1e6, `the sender clock is seconds since this process started, not milliseconds since 1970 (${a})`);
  const waitFrom = Date.now();
  while (Date.now() - waitFrom < 30) {} // 30 ms, by a different clock
  const moved = sp.senderClockS() - a;
  assert.ok(moved > 0.02 && moved < 1, `the sender clock counts seconds: 30 ms of waiting moved it by ${moved}`);
});

// Red checks run 2026-10-02, each restored afterwards:
//  - the default name put back to "Walker": FAILED at "the default name
//    starts with TestBot (got Walker)".
//  - nameFor returning opts.name unchanged (no key suffix, the code before
//    this date): FAILED at "two random identities get two different names
//    (TestBotWalker and TestBotWalker)".
test("names: TestBot by default, and a random identity gets a name of its own", () => {
  const def = sp.parseOptions([]);
  assert.ok(def.name.startsWith(sp.TEST_BOT_PREFIX), `the default name starts with ${sp.TEST_BOT_PREFIX} (got ${def.name})`);
  assert.equal(def.nameGiven, false);

  const keyA = "3fa9c1" + "0".repeat(58);
  const keyB = "77e012" + "0".repeat(58);

  // A fixed identity keeps the plain name, so it is recognisable run to run.
  assert.equal(sp.nameFor(def, keyA), def.name, "no --seed: the plain name");
  assert.equal(sp.nameFor(sp.parseOptions(["--seed", "my walker"]), keyA), def.name, "a fixed --seed: the plain name");

  // --seed random without --name: the name carries part of the new key.
  const random = sp.parseOptions(["--seed", "random"]);
  const a = sp.nameFor(random, keyA);
  const b = sp.nameFor(random, keyB);
  assert.notEqual(a, b, `two random identities get two different names (${a} and ${b})`);
  assert.equal(a, `${def.name}-3fa9c1`);
  assert.ok(a.startsWith(sp.TEST_BOT_PREFIX), "and keep the TestBot prefix");
  assert.ok(NAMES.check(a) === "", `a name the relay accepts (${a})`);

  // A name asked for is used as asked.
  assert.equal(sp.nameFor(sp.parseOptions(["--seed", "random", "--name", "Bob"]), keyA), "Bob");

  // A long default still fits the relay's 24 characters with its suffix.
  const long = sp.nameFor({ name: `${sp.TEST_BOT_PREFIX}${"x".repeat(17)}`, nameGiven: false, seed: "random" }, keyA);
  assert.equal(long.length, 24, `trimmed to 24 characters (${long})`);
  assert.ok(NAMES.check(long) === "" && long.endsWith("-3fa9c1"));
});

// Increment 1b (docs/design/ship-homes-and-logistics.md): the relay hands
// every player a plot, so another player's spot is inside THEIR home. With a
// plot of its own the walker starts its path at its own spawn on it (no
// approach walk, and the walk stays at home); as a guest the old rule holds.
// Seen red 2026-10-03 with the home_plot branch of chooseCenter removed (the
// Day 3 rule): "a line along x starts at our own spawn" failed, the path
// starting 99.08 m away, around the other player.
test("with a plot of its own the walk starts at its own spawn; a guest walks round the others", () => {
  const welcome = (homePlot) => ({
    type: "game_welcome",
    player_id: 9,
    home_plot: homePlot,
    world_snapshot: [
      { entity_id: 4, entity_type: "player", position: [53.5, 1.7, 40.5], components: { name: "Other" } },
      { entity_id: 9, entity_type: "player", position: [53.5, 1.7, 139.5], components: { name: "Me" } },
    ],
  });
  const p2 = { id: "p2", kind: "homestead", origin: [0, 0, 99], size: [55, 3, 89] };
  for (const [path, axis] of [["line", "x"], ["line", "z"], ["circle", "x"]]) {
    const opts = { center: "auto", path, axis, radius: 4 };
    const { center, start } = sp.chooseCenter(opts, welcome(p2));
    const first = sp.pathPoint({ path, axis, center, radius: 4 }, 0);
    assert.ok(dist(first, start) < 1e-9, `a ${path} along ${axis} starts at our own spawn (${dist(first, start).toFixed(2)} m away)`);
  }
  // A guest (the ship is full): round the other player, as before.
  const guest = sp.chooseCenter({ center: "auto", path: "line", axis: "z", radius: 4 }, welcome(null));
  assert.deepEqual(guest.center, [53.5, 1.7, 40.5]);
  // --center given: as asked.
  assert.deepEqual(sp.chooseCenter({ center: [1, 2, 3], path: "line", axis: "x", radius: 4 }, welcome(p2)).center, [1, 2, 3]);

  // The log lines the rig reads: the plot, and who was already there (increment 2: a player
  // standing still sends no updates, so this is how the walker sees them).
  assert.deepEqual(sp.presentLines(welcome(p2)), ['player present: entity 4 "Other" at (53.50, 1.70, 40.50)']);
  assert.equal(sp.homePlotLine(welcome(p2)), `home_plot ${JSON.stringify(p2)}`);
  assert.match(sp.homePlotLine(welcome(null)), /^home_plot null /);
  assert.match(sp.homePlotLine({ type: "game_welcome" }), /^home_plot missing /);
});

// Ship homes 1b, the second review: only a join naming the relay's ship holds a
// plot (one naming none is a guest in the Commons), so the walker asks the
// relay's public /api/server-info which ship it has and names it in its join,
// like the desktop app. Seen red 2026-10-03 with joinMessage ignoring the ship
// (the 65b3e2c0c walker): "the join names the relay's ship:
// undefined".
test("the join names the relay's ship, read from /api/server-info", async () => {
  const ship = { id: "mothership-1", hash: "0123456789abcdef" };
  const join = sp.joinMessage("TestBotWalker", { body: "x" }, ship);
  assert.equal(join.ship_hash, ship.hash, `the join names the relay's ship: ${join.ship_hash}`);
  assert.equal(join.type, "game_join");
  assert.equal(join.home_spawn, undefined, "a scripted player draws no home, so it names no door");
  assert.equal(sp.joinMessage("TestBotWalker", {}, null).ship_hash, undefined, "no ship known: a guest");

  assert.equal(sp.httpBase("ws://127.0.0.1:3210/ws"), "http://127.0.0.1:3210");
  assert.equal(sp.httpBase("wss://example.org/ws"), "https://example.org");

  // A relay's server-info, served from this process (no relay booted).
  const http = require("node:http");
  let answer = { name: "x", ship };
  const server = http.createServer((req, res) => {
    res.setHeader("content-type", "application/json");
    res.end(req.url === "/api/server-info" ? JSON.stringify(answer) : "{}");
  });
  await new Promise((r) => server.listen(0, "127.0.0.1", r));
  try {
    const url = `ws://127.0.0.1:${server.address().port}/ws`;
    assert.deepEqual(await sp.fetchShip(url), ship, "the relay's ship from /api/server-info");
    answer = { name: "x", ship: { id: "", hash: "" } };
    assert.equal(await sp.fetchShip(url), null, "a relay whose ship did not load names none");
    answer = { name: "x" };
    assert.equal(await sp.fetchShip(url), null, "a relay from before 1b names none");
  } finally {
    server.close();
  }
});

// The rig reads where the relay spawned the OTHER players and which of their
// updates it passed on (verify-copresence.js --plots, stepping out and back).
// Seen red 2026-10-03 with logOthers logging every update (no quarter-metre
// rule): the 0.1 m step "saw entity 4 at
// (53.60, 1.70, 40.50)" was logged and the deep-equal failed.
test("other players' comings and moves are logged for the rig, never our own, never 15 a second", () => {
  const listeners = [];
  const client = { onGame: (fn) => (listeners.push(fn), () => listeners.splice(listeners.indexOf(fn), 1)) };
  const lines = [];
  const stop = sp.logOthers(client, 9, (s) => lines.push(s));
  const emit = (g) => listeners.forEach((fn) => fn(g));
  const comes = (entity_id, components, position) => emit({ type: "game_in_view", entity: { entity_id, entity_type: "player", components, position } });
  comes(4, { who: "c0de", name: "Rig", key: "rig" }, [53.5, 1.7, 40.5]);
  const moves = (...rows) => emit({ type: "game_moves", moves: rows.map(([player_id, ...position]) => ({ player_id, position })) });
  moves([4, 53.5, 1.7, 40.5]);
  moves([4, 53.6, 1.7, 40.5]); // 0.1 m: not logged
  moves([9, 1, 2, 3], [4, 53.5, 1.7, 41.5]); // our own: never; 1 m: logged
  comes(9, { who: "c1de", name: "Me", key: "me" }, [1, 2, 3]);
  comes(6, { who: "c2de" }, [0, 0, 0]);
  emit({ type: "game_player_joined", player_id: 7, who: "c3de", position: [1, 0, 0] });
  emit({ type: "game_player_joined", player_id: 9, who: "c1de", name: "Me", position: [1, 2, 3] });
  emit({ type: "game_player_left", player_id: 4 });
  stop();
  emit({ type: "game_player_left", player_id: 5 });
  assert.deepEqual(lines, [
    'in view: entity 4 "Rig" at (53.50, 1.70, 40.50)',
    "saw entity 4 at (53.50, 1.70, 40.50)",
    "saw entity 4 at (53.50, 1.70, 41.50)",
    'in view: entity 6 "" at (0.00, 0.00, 0.00)',
    'in view: entity 7 "" at (1.00, 0.00, 0.00)',
    "player left: entity 4",
  ]);
});

// Ship homes increment 2, "Meet in the Commons": the walker walks from its own
// door, through its corridor, into the Commons, along a route the rig reads off
// the game's door points (`--route`), at a pace of its own (`--route-speed`),
// and then its path. Seen red 2026-10-04 with makeWalk ignoring plan.route (the
// 1b walker, which went straight to the path in about 4 s): "a step of the
// route is the route's pace: 0.580 m in 1/15 s".
test("a route is walked point by point, at its own pace, then the path", () => {
  // p1's door, its corridor's two steps, the Commons; then a line along x.
  const route = [[54, 1.7, 40], [66, 1.7, 40], [67, 1.7, 64]];
  const plan = { path: "line", axis: "x", center: [76, 1.7, 70], radius: 4, speed: 1.4, route, routeSpeed: 3 };
  const door = [53.5, 1.7, 40.5];
  const walk = sp.makeWalk(plan, door, 0);
  assert.equal(walk.onPath(), false, "a route is walked before the path, even from its first point");
  const want = [...route, sp.pathPoint(plan, 0)];
  const lenOf = (pts) => pts.slice(1).reduce((a, p, i) => a + dist(p, pts[i]), 0);
  const track = [door];
  let now = 0;
  let reached = null;
  for (let i = 0; i < 2000 && reached === null; i++) {
    now += 1 / 15;
    const { msg, reachedPath } = walk.next(now);
    const step = dist(msg.position, track[track.length - 1]);
    assert.ok(step <= 3 / 15 + 1e-9, `a step of the route is the route's pace: ${step.toFixed(3)} m in 1/15 s`);
    track.push(msg.position);
    if (reachedPath) reached = now;
  }
  assert.ok(reached !== null && walk.onPath(), "it reaches the path");
  // Through every point of the route, in order: a step that reaches a point walks on past it,
  // so the walk is drawn within one step (0.2 m at 3 m/s and 15 updates a second) of each.
  let from = 0;
  want.forEach((p, k) => {
    let best = Infinity;
    let at = -1;
    for (let i = from; i < track.length; i++) {
      const d = dist(track[i], p);
      if (d < best) [best, at] = [d, i];
    }
    assert.ok(best <= 3 / 15 + 1e-9, `the walk passes through the route's point ${k + 1} of ${want.length} (${best.toFixed(2)} m away at the closest)`);
    from = at;
  });
  assert.ok(Math.abs(walk.approachM - lenOf([door, ...want])) < 1e-9, `the approach is the route's length (${walk.approachM})`);
  // At the route's pace: its length over 3 m/s, to a step.
  assert.ok(Math.abs(reached - walk.approachM / 3) < 1 / 15 + 1e-9, `the route took ${reached.toFixed(2)} s for ${walk.approachM.toFixed(1)} m at 3 m/s`);
  // Then the path, at the walking pace.
  const a = walk.next(now + 1 / 15).msg.position;
  const b = walk.next(now + 2 / 15).msg.position;
  assert.ok(Math.abs(dist(a, b) - 1.4 / 15) < 1e-9, "the path is walked at the walking speed");
  // And a route after a long pause still never steps more than MAX_STEP_M.
  const paused = sp.makeWalk({ ...plan, routeSpeed: 50 }, door, 0);
  const s1 = paused.next(60).msg.position;
  assert.ok(dist(s1, door) <= sp.MAX_STEP_M + 1e-9, `after a pause the step along the route is ${dist(s1, door).toFixed(1)} m`);
});

// Increment 4: the relay corrects a walk faster than anyone can go (25 m/s on foot), so the
// walker's approach, which used to cover any distance in 4 s, keeps under MAX_SPEED_MPS: from 1 km
// away every step is at most MAX_SPEED_MPS / 15. Red check run 2026-10-04: the cap taken out of
// `approachSpeed` (the 1b code, `Math.max(plan.speed, gap / APPROACH_SECONDS)`): FAILED at "a step
// of the approach went 251.0 m/s, over the walker's 20 m/s".
test("no walk outruns the relay's speed check", () => {
  assert.ok(sp.MAX_SPEED_MPS < ON_FOOT_MPS, `the walker's ${sp.MAX_SPEED_MPS} m/s is under the relay's ${ON_FOOT_MPS} m/s on foot`);
  const plan = { path: "line", axis: "x", center: [0, 1.7, 0], radius: 4, speed: 1.4 };
  const far = sp.makeWalk(plan, [1000, 1.7, 0], 0);
  let prev = far.position();
  for (let i = 1; i <= 300 && !far.onPath(); i++) {
    const { msg } = far.next(i / 15);
    const mps = dist(msg.position, prev) * 15;
    assert.ok(mps <= sp.MAX_SPEED_MPS + 1e-6, `a step of the approach went ${mps.toFixed(1)} m/s, over the walker's ${sp.MAX_SPEED_MPS} m/s`);
    prev = msg.position;
  }
});

// Increment 4: a correction from the relay (game_position_correction) stands the walker where the
// relay holds it; every update after it carries the correction's number (`correction`), so the
// relay takes them; and the walk goes on, back to the path, from there. An older correction than
// the last one taken is ignored. Red check run 2026-10-04: `update` without its `correction`
// field: FAILED at its first check, "no correction yet" (the field was undefined, not 0).
test("a correction stands the walker where the relay holds it", () => {
  const plan = { path: "line", axis: "x", center: [76, 1.7, 70], radius: 4, speed: 1.4 };
  const walk = sp.makeWalk(plan, sp.pathPoint(plan, 0), 0);
  for (let i = 1; i <= 30; i++) walk.next(i / 15);
  assert.equal(walk.next(31 / 15).msg.correction, 0, "no correction yet");
  const held = [70, 1.7, 60];
  assert.ok(walk.corrected(1, held), "a correction is taken");
  assert.deepEqual(walk.position(), held, "the walker stands where the relay holds it");
  const after = walk.next(32 / 15).msg;
  assert.equal(after.correction, 1, `the update after the correction says it stood there (${after.correction})`);
  assert.ok(dist(after.position, held) <= sp.MAX_SPEED_MPS / 15 + 1e-9, "and walks on from there");
  assert.equal(walk.corrected(1, [0, 0, 0]), false, "the same correction twice is taken once");
  // Back to the path, never faster than the walker goes.
  let prev = after.position;
  for (let i = 33; i < 400 && !walk.onPath(); i++) {
    const p = walk.next(i / 15).msg.position;
    assert.ok(dist(p, prev) * 15 <= sp.MAX_SPEED_MPS + 1e-6);
    prev = p;
  }
  assert.ok(walk.onPath(), "it reaches the path again");
});

// THE WALKER'S CORRECTION LINE IS THE ONE THE RIG COUNTS (the review of increment 4, R5). A
// correction goes through the walker's own handler (`onCorrection`, what its main() listens with):
// it logs one line, which the rig's pattern finds with every part (scripts/verify-copresence.js
// counts `walker_corrections` with this same CORRECTED_RE), and the walk is told to stand where
// the relay holds it. Before, the rig matched its own /corrected to/ and nothing tied it to the
// line or the handler. Red checks run 2026-10-04, each restored afterwards: the line reworded
// FAILED "the rig's pattern finds the walker's line: the relay put me back at (76.00, 1.70,
// 64.25) (too_fast, number 2)"; the handler without `walk.corrected` FAILED "the walk was told to
// stand where the relay holds it".
test("a correction is logged in the line the rig counts, and the walk stands where held", () => {
  const lines = [];
  const told = [];
  const walk = { corrected: (seq, at) => told.push([seq, at]) };
  const g = { type: "game_position_correction", position: [76, 1.7, 64.25], seq: 2, reason: "too_fast" };
  assert.ok(sp.onCorrection(g, walk, (s) => lines.push(s)), "a correction is handled");
  assert.equal(lines.length, 1, "one line");
  const m = lines[0].match(sp.CORRECTED_RE);
  assert.ok(m, `the rig's pattern finds the walker's line: ${lines[0]}`);
  assert.deepEqual([Number(m[1]), Number(m[2]), Number(m[3]), m[4], Number(m[5])], [76, 1.7, 64.25, "too_fast", 2]);
  assert.deepEqual(told, [[2, [76, 1.7, 64.25]]], "the walk was told to stand where the relay holds it");
  assert.equal(sp.onCorrection({ type: "game_position_update", position: [1, 2, 3] }, walk, (s) => lines.push(s)), false, "anything else is not a correction");
  assert.equal(lines.length, 1);
  // The rig counts the walkers' corrections with exactly this pattern.
  const rig = fs.readFileSync(path.join(__dirname, "..", "verify-copresence.js"), "utf8");
  assert.match(rig, /walker_corrections = walkerOut\.filter\(\(o\) => CORRECTED_RE\.test\(o\.line\)\)/, "verify-copresence.js counts the walkers' corrections with CORRECTED_RE");
  assert.match(rig, /const \{ CORRECTED_RE \} = require\("\.\/second-player\.js"\);/, "and takes it from the walker's own module");
});

// The walker names its door like a desktop player with that home, so the relay
// spawns it there (increment 2), and the new options read cleanly or refuse.
test("--route, --route-speed and --home-spawn, and the door named in the join", () => {
  const ship = { id: "mothership-1", hash: "0123456789abcdef" };
  const join = sp.joinMessage("TestBotWalker", {}, ship, [53.5, 40.5]);
  assert.deepEqual(join.home_spawn, [53.5, 40.5], "the join names our door");
  assert.equal(sp.joinMessage("TestBotWalker", {}, null, [53.5, 40.5]).home_spawn, undefined, "a guest's join names no door");
  const o = sp.parseOptions(["--route", "54,1.7,40; 66,1.7,40", "--route-speed", "3", "--home-spawn", "53.5,40.5"]);
  assert.deepEqual(o.route, [[54, 1.7, 40], [66, 1.7, 40]]);
  assert.equal(o.routeSpeed, 3);
  assert.deepEqual(o.homeSpawn, [53.5, 40.5]);
  const plain = sp.parseOptions([]);
  assert.deepEqual([plain.route, plain.routeSpeed, plain.homeSpawn], [[], null, null], "none given: no route, no door");
  assert.throws(() => sp.parseOptions(["--route", "1,2"]), /--route must be points/);
  assert.throws(() => sp.parseOptions(["--home-spawn", "1"]), /--home-spawn must be two numbers/);
  assert.throws(() => sp.parseOptions(["--route-speed", "0"]), /--route-speed must be/);
});

// The guest order fills a twelve-plot ship with households (2026-10-04), each from an address of
// its own: the relay signs up at most five new accounts an hour from one, read from the header
// nginx writes. The option takes an address and nothing else, since it goes into a header as it
// stands. Seen red 2026-10-04 before the option existed: "unknown option \"--forwarded-for\"
// (try --help)".
test("--forwarded-for takes an address and only an address", () => {
  assert.equal(sp.parseOptions(["--forwarded-for", "10.77.0.3"]).forwardedFor, "10.77.0.3");
  assert.equal(sp.parseOptions(["--forwarded-for", "::1"]).forwardedFor, "::1");
  assert.equal(sp.parseOptions([]).forwardedFor, null, "none given: no header");
  for (const bad of ["10.0.0.1\r\nX-Evil: 1", "not an address", "10.0.0.1, 10.0.0.2", ""]) {
    assert.throws(() => sp.parseOptions(["--forwarded-for", bad]), /--forwarded-for must be an address/, JSON.stringify(bad));
  }
});

// Since 2026-11-21 the relay takes 127.0.0.1 as its own name only from this computer, and a
// connection with X-Forwarded-For is not that: the guest order's extra players were all refused
// (first real run, 2026-12-24). They sign for a name in the relay's PUBLIC_HOSTS, and the rig's
// every use of --forwarded-for gives one, to a relay that has it.
test("--as-host names the server a player signs for, and the rig gives one beside every address", () => {
  assert.equal(sp.parseOptions(["--as-host", "Crowd.Example"]).asHost, "crowd.example");
  assert.equal(sp.parseOptions([]).asHost, null, "none given: the address opened");
  for (const bad of ["https://crowd.example", "crowd.example/ws", "a b", ""]) {
    assert.throws(() => sp.parseOptions(["--as-host", bad]), /--as-host must be a host/, JSON.stringify(bad));
  }
  const rig = require("node:fs").readFileSync(require("node:path").join(__dirname, "..", "verify-copresence.js"), "utf8").split(/\r?\n/).filter((l) => !/^\s*(\/\/|\*)/.test(l)).join("\n");
  const addresses = rig.match(/"--forwarded-for", [^,\]]+,?\s*[^,\]]*/g);
  assert.equal(addresses.length, 3, "the uses this test knows");
  for (const use of addresses) assert.match(use, /"--as-host"/, use);
  assert.equal(rig.match(/PUBLIC_HOSTS: OUTSIDE_HOST/g).length, 2, "the plots relay and the starts relay");
});

// ── Building in the shared world (ship homes increment 5, 2026-10-05) ──────────────────────────
// verify-copresence --build has scripted players build and take down pieces through the relay, so
// the walker sends `game_build` / `game_unbuild` exactly as the contract has them
// (crates/humanity-systems/src/construction/shared.rs `ToRelay`), with a pose the relay's own checks pass: on the
// metre grid, a whole quarter turn as the game's placement makes it, and the blueprint's own size.

const REPO = path.join(__dirname, "..", "..");
const SHARED_RS = fs.readFileSync(path.join(REPO, "crates", "humanity-systems", "src", "construction", "shared.rs"), "utf8");
// The household permit's wire shape lives in the core since the crate split's rung 0 (2026-10-31).
const PERMIT_RS = fs.readFileSync(path.join(REPO, "crates", "humanity-core", "src", "build_permission.rs"), "utf8");
/** The field names of one variant of the wire enums in shared.rs, by its serde type string. */
function contractFields(typeName) {
  const at = SHARED_RS.indexOf(`#[serde(rename = "${typeName}")]`);
  assert.ok(at >= 0, `shared.rs names a ${typeName} message`);
  const open = SHARED_RS.indexOf("{", at);
  const close = SHARED_RS.indexOf("}", open);
  // Field names at the start of a line inside the variant's braces (doc comments and serde
  // attributes are skipped by the pattern).
  return [...SHARED_RS.slice(open + 1, close).matchAll(/^\s*([a-z_]+):/gm)].map((m) => m[1]);
}

// The walker's input commands (a rig writes them, one a line) and the messages they send.
// Red first, 2026-10-05, before the commands existed: "TypeError: sp.parseCommand is not a function".
test("build and unbuild commands parse", () => {
  assert.deepEqual(sp.parseCommand("build wood_foundation@plot:p1:48,0,36,0"), {
    kind: "build",
    blueprint: "wood_foundation",
    frame: "plot:p1",
    local: [48, 0, 36],
    turns: 0,
    permit: null,
  });
  const wall = sp.parseCommand("  build wood_wall@zone:commons:11,0.2,50,1  ");
  assert.deepEqual([wall.frame, wall.local, wall.turns], ["zone:commons", [11, 0.2, 50], 1]);
  assert.deepEqual(sp.parseCommand("unbuild 12"), { kind: "unbuild", pieceId: 12, permit: null });
  assert.deepEqual(sp.parseCommand("stop"), { kind: "stop" });
  assert.equal(sp.parseCommand("   "), null, "an empty line is no command");
  assert.deepEqual(sp.parseCommand("permit p1 did:hum:4dQe1bVHyiHm1Vh8rWbx2F 30"), { kind: "permit", plot: "p1", grantee: "did:hum:4dQe1bVHyiHm1Vh8rWbx2F", days: 30, may: "build" });
  assert.equal(sp.parseCommand("permit p1 did:hum:4dQe1bVHyiHm1Vh8rWbx2F 30 come_in").may, "come_in", "to walk in and build nothing");
  // A permit rides along as the JSON the walker that minted it logged.
  const permit = { issuer: "ab12", aud: "relay.example", plot: "p1", grantee: "did:hum:x", may: "build", serial: "00112233445566778899aabbccddeeff", expiry: 1900000000, sig: "c2ln" };
  assert.deepEqual(sp.parseCommand(`build wood_wall@plot:p1:46,0.2,36,1 permit ${JSON.stringify(permit)}`).permit, permit);
  assert.deepEqual(sp.parseCommand(`unbuild 7 permit ${JSON.stringify(permit)}`), { kind: "unbuild", pieceId: 7, permit });
  for (const [bad, why] of [
    ["build wood_wall@plot:p1:46,0.2,36", /build wants/],
    ["build wood_wall@plot:p1:46,0.2,36,4", /turns must be 0, 1, 2 or 3/],
    ["build wood_wall@plot:p1:46,x,36,1", /build wants/],
    ["build Wood Wall@plot:p1:46,0,36,1", /build wants/],
    ["build wood_wall@site:moon:1,0,1,0", /frame must be plot:<id> or zone:<id>/],
    ["build wood_wall@p1:1,0,1,0", /frame must be plot:<id> or zone:<id>/],
    ["unbuild x", /unbuild wants a piece number/],
    ["unbuild 0", /unbuild wants a piece number/],
    ["build wood_wall@plot:p1:1,0,1,0 permit {not json", /permit must be/],
    ['build wood_wall@plot:p1:1,0,1,0 permit {"issuer":"ab"}', /permit must be/],
    // A permit that names no server (the words before Wave 0's 6e0174cd7) is not one.
    [`unbuild 7 permit ${JSON.stringify({ ...permit, aud: undefined })}`, /permit must be/],
    // Nor one that names no serial (v1, before ship homes 5b).
    [`unbuild 7 permit ${JSON.stringify({ ...permit, serial: undefined })}`, /permit must be/],
    // Nor one that does not say what it allows, or says something no app knows (v4).
    [`unbuild 7 permit ${JSON.stringify({ ...permit, may: undefined })}`, /permit must be/],
    [`unbuild 7 permit ${JSON.stringify({ ...permit, may: "move_in" })}`, /permit must be/],
    ["permit p1 did:hum:x 30 move_in", /permit wants/],
    ["permit plot:p1 did:hum:x 30", /permit wants/],
    ["permit p1 did:hum:x 91", /at most 90 days/],
    ["dance", /unknown command/],
  ]) {
    assert.throws(() => sp.parseCommand(bad), why, bad);
  }

  // The messages: exactly the contract's fields (shared.rs ToRelay), the pose as given, the turn
  // as the game's placement makes it, the size the blueprint's own.
  const blueprints = sp.readBlueprints(fs.readFileSync(path.join(REPO, "data", "blueprints", "basic.ron"), "utf8"));
  const msg = sp.buildMessage(sp.parseCommand("build wood_wall@plot:p1:46,0.2,36,1"), 7, blueprints);
  assert.deepEqual(Object.keys(msg).filter((k) => k !== "type").sort(), contractFields("game_build").filter((k) => k !== "permit").sort());
  assert.equal(msg.type, "game_build");
  assert.equal(msg.req_id, 7);
  assert.equal(msg.blueprint_id, "wood_wall");
  assert.deepEqual(msg.position, [46, 0.2, 36]);
  assert.deepEqual(msg.rotation, sp.quarterTurn(1));
  assert.deepEqual(msg.scale, [4, 3, 0.2], "the wall's own size, read from basic.ron");
  assert.deepEqual(sp.buildMessage(sp.parseCommand(`build wood_wall@plot:p1:46,0.2,36,1 permit ${JSON.stringify(permit)}`), 8, blueprints).permit, permit);
  assert.throws(() => sp.buildMessage(sp.parseCommand("build moon_base@plot:p1:1,0,1,0"), 9, blueprints), /no blueprint "moon_base"/);
  const un = sp.unbuildMessage(sp.parseCommand("unbuild 12"), 10);
  assert.deepEqual(Object.keys(un).filter((k) => k !== "type").sort(), contractFields("game_unbuild").filter((k) => k !== "permit").sort());
  assert.deepEqual(un, { type: "game_unbuild", req_id: 10, piece_id: 12 });
});

// THE TURN IS THE GAME'S OWN (crates/humanity-systems/src/construction/placement.rs `quarter_turn`): the relay
// refuses a turn more than half a degree off a whole quarter, and keeps the one the placement
// makes, so a scripted build turned the other way round would come back as a different turn.
// Red first, 2026-10-05, before the function existed: "TypeError: sp.quarterTurn is not a function".
test("quarter turns match placement::quarter_turn", () => {
  const src = fs.readFileSync(path.join(REPO, "crates", "humanity-systems", "src", "construction", "placement.rs"), "utf8");
  assert.match(
    src,
    /pub fn quarter_turn\(quarter_turns: u8\) -> Quat \{\s*Quat::from_rotation_y\(f32::from\(quarter_turns % 4\) \* std::f32::consts::FRAC_PI_2\)\s*\}/,
    "placement::quarter_turn is still a turn of (quarter_turns % 4) x 90 degrees about +Y; if it changed, change sp.quarterTurn with it",
  );
  // glam's Quat::from_rotation_y(a) is (0, sin(a/2), 0, cos(a/2)), all in f32.
  const f = Math.fround;
  for (let t = 0; t < 8; t++) {
    const a = f(f(t % 4) * f(Math.PI / 2));
    const want = [0, f(Math.sin(f(a * 0.5))), 0, f(Math.cos(f(a * 0.5)))];
    const got = sp.quarterTurn(t);
    assert.equal(got.length, 4);
    got.forEach((v, i) => assert.ok(Math.abs(v - want[i]) <= 1e-7, `quarterTurn(${t})[${i}] = ${v}, glam gives ${want[i]}`));
    assert.equal(sp.turnOf(got), t % 4, `turnOf reads quarterTurn(${t}) back as ${t % 4}`);
    assert.equal(sp.turnOf(got.map((v) => -v)), t % 4, "and the same turn written the other sign round");
  }
  // The way glam turns things: a quarter turn takes +X to -Z (a camera at yaw +90 degrees looks
  // along +X, renderer/camera.rs), so a wall turned once runs along z.
  const rotate = (q, v) => {
    const [x, y, z, w] = q;
    const t = [2 * (y * v[2] - z * v[1]), 2 * (z * v[0] - x * v[2]), 2 * (x * v[1] - y * v[0])];
    return [v[0] + w * t[0] + (y * t[2] - z * t[1]), v[1] + w * t[1] + (z * t[0] - x * t[2]), v[2] + w * t[2] + (x * t[1] - y * t[0])];
  };
  const xTurned = rotate(sp.quarterTurn(1), [1, 0, 0]);
  assert.ok(Math.abs(xTurned[0]) < 1e-6 && Math.abs(xTurned[2] + 1) < 1e-6, `one quarter turn takes +X to -Z, got ${xTurned}`);
});

// THE SIZE IS THE BLUEPRINT'S OWN (the relay refuses a footprint more than a millimetre off it, and
// a height levelling could not make): read from the data the relay reads, data/blueprints/basic.ron,
// never a copy in this script. Red first, 2026-10-05, before the reader existed:
// "TypeError: sp.readBlueprints is not a function".
test("sizes read from basic.ron", () => {
  const text = fs.readFileSync(path.join(REPO, "data", "blueprints", "basic.ron"), "utf8");
  const bps = sp.readBlueprints(text);
  const entries = text.split(/\r?\n/).filter((l) => !/^\s*\/\//.test(l) && l.includes('(id: "')).length;
  assert.equal(bps.size, entries, `every blueprint in basic.ron is read (${bps.size} of ${entries})`);
  const foundation = bps.get("wood_foundation");
  assert.deepEqual(foundation.size, [4, 0.2, 4]);
  assert.equal(foundation.build_time, 5);
  assert.deepEqual(foundation.materials, [["wood_plank_0", 8]]);
  assert.equal(foundation.name, "Wood Foundation");
  assert.equal(foundation.shared, true);
  assert.deepEqual(bps.get("wood_wall").size, [4, 3, 0.2]);
  assert.deepEqual(bps.get("wood_wall_window").materials, [["wood_plank_0", 7], ["glass_pane_0", 1]]);
  assert.equal(bps.get("campfire").shared, false, "a piece with no shared field is not shared");
  // Every blueprint the file marks shared, and only those.
  const sharedInText = [...text.matchAll(/\(id: "([a-z0-9_]+)"[^\n]*\bshared: true/g)].map((m) => m[1]).sort();
  assert.deepEqual([...bps.values()].filter((b) => b.shared).map((b) => b.id).sort(), sharedInText);
  // The seven shell pieces of increment 5, and since 2026-11-13 the low and the privacy fence.
  assert.equal(sharedInText.length, 9, "the seven shell pieces of increment 5 and the two fences");
  // A comment never counts as a blueprint, whatever brackets it holds.
  const tricky = sp.readBlueprints('[\n  // (id: "ghost", size: (9.0, 9.0, 9.0)) and a ) or two (\n  (id: "a", name: "A (x)", size: (1.0, 2.0, 3.0), build_time: 2.5, materials: [("p", 2)], shared: true), // (id: "b")\n]');
  assert.deepEqual([...tricky.keys()], ["a"]);
  assert.deepEqual(tricky.get("a").size, [1, 2, 3]);
  assert.equal(tricky.get("a").name, "A (x)");
});

// THE PERMIT'S SIGNED WORDS ARE THE RELAY'S (crates/humanity-protocol/src/pq_crypto.rs `plot_permit_preimage`),
// read from the Rust test that pins them, so a change there fails here until this script follows.
// A permit the walker mints verifies with the issuer's key over those words, names the server it
// is good on (the relay's own did:hum, /api/server-info `server_did`), and its fields are the
// contract's (shared.rs `Permit`). Red first, 2026-10-05, before the function existed:
// "TypeError: sp.permitPreimage is not a function". Red again the same day, when Wave 0's
// 6e0174cd7 put the server into the relay's words, against the three-field preimage:
//   AssertionError [ERR_ASSERTION]: permitPreimage("did:hum:srv", "p3", "did:hum:abc", 0)
//     actual: 'hum/permit/v1\ndid:hum:srv\np3\ndid:hum:abc',
//     expected: 'hum/permit/v1\ndid:hum:srv\np3\ndid:hum:abc\n0'
// Permit v2 (ship homes 5b, 2026-10-12: a serial, so the giver can take a permit back). Seen red
// 2026-10-12 with this script's PERMIT_DOMAIN left at v1 against the relay's v2 pin:
//   AssertionError [ERR_ASSERTION]: permitPreimage("did:hum:srv", "p3", "did:hum:abc",
//   "00112233445566778899aabbccddeeff", 0)
//     actual: 'hum/permit/v1\ndid:hum:srv\np3\ndid:hum:abc\n00112233445566778899aabbccddeeff\n0',
//     expected: 'hum/permit/v2\ndid:hum:srv\np3\ndid:hum:abc\n00112233445566778899aabbccddeeff\n0'
test("permitPreimage equals the Rust KAT string", async () => {
  const rust = fs.readFileSync(path.join(REPO, "crates", "humanity-protocol", "src", "pq_crypto.rs"), "utf8");
  const pins = [...rust.matchAll(/assert_eq!\(\s*plot_permit_preimage\(([^)]*)\)\s*,\s*"((?:[^"\\]|\\.)*)"\s*\)/g)];
  assert.ok(pins.length >= 1, "pq_crypto.rs pins plot_permit_preimage with a literal");
  const unescape = (s) => s.replace(/\\(.)/g, (_, c) => ({ n: "\n", t: "\t", r: "\r", "\\": "\\", '"': '"' })[c] ?? c);
  for (const [, argText, expected] of pins) {
    const args = argText.split(",").map((a) => a.trim()).map((a) => (a.startsWith('"') ? unescape(a.slice(1, -1)) : Number(a)));
    assert.ok(args.every((a) => typeof a === "string" || Number.isFinite(a)), `the pinned call's arguments are literals: ${argText}`);
    assert.equal(sp.permitPreimage(...args), unescape(expected), `permitPreimage(${argText})`);
  }
  // The fields a permit carries on the wire.
  const at = PERMIT_RS.indexOf("pub struct Permit {");
  const fields = [...PERMIT_RS.slice(at, PERMIT_RS.indexOf("\n}", at)).matchAll(/^\s*pub ([a-z_]+):/gm)].map((m) => m[1]);
  const noble = await sp.loadNoble();
  const issuer = sp.deriveIdentity(noble, sp.masterSeedFrom(noble, "permit issuer", "TestBotIssuer"));
  const expiry = 1900000000;
  const server = "did:hum:7Xq1server2DidHere3Abc";
  // The address the walker opened, which the permit names (v3, 2026-11-21), never the did:hum.
  const aud = "relay.example";
  const permit = sp.mintPermit(issuer, { aud, plot: "p1", grantee: "did:hum:4dQe1bVHyiHm1Vh8rWbx2F", expiry });
  assert.deepEqual(Object.keys(permit), fields, "the contract's fields in its order, the order its words are signed in");
  assert.deepEqual(Object.keys(permit).sort(), fields.sort(), "the permit's fields are the contract's");
  assert.equal(permit.issuer, issuer.publicKeyHex);
  assert.equal(permit.aud, aud);
  assert.match(permit.serial, /^[0-9a-f]{32}$/, "a fresh serial: 16 bytes in lowercase hex");
  assert.equal(permit.may, "build", "to build, when nothing else is said");
  const words = (srv, plot, serial = permit.serial, may = "build") => new TextEncoder().encode(sp.permitPreimage(srv, plot, permit.grantee, may, serial, expiry));
  const pk = new Uint8Array(Buffer.from(issuer.publicKeyHex, "hex"));
  const sig = new Uint8Array(Buffer.from(permit.sig, "base64"));
  assert.ok(noble.ml_dsa65.verify(sig, words(aud, "p1"), pk), "the issuer's signature over the permit's words");
  assert.ok(!noble.ml_dsa65.verify(sig, words(aud, "p2"), pk), "and not over another plot's");
  assert.ok(!noble.ml_dsa65.verify(sig, words("another.example", "p1"), pk), "nor over the same plot on another server");
  assert.ok(!noble.ml_dsa65.verify(sig, words(aud, "p1", "ffeeddccbbaa99887766554433221100"), pk), "nor under another serial");
  const enter = sp.mintPermit(issuer, { aud, plot: "p1", grantee: permit.grantee, may: "come_in", expiry, serial: permit.serial });
  const enterSig = new Uint8Array(Buffer.from(enter.sig, "base64"));
  assert.ok(noble.ml_dsa65.verify(enterSig, words(aud, "p1", permit.serial, "come_in"), pk), "leave to come in is signed as that");
  assert.ok(!noble.ml_dsa65.verify(enterSig, words(aud, "p1"), pk), "and never good for building");
  assert.throws(() => sp.mintPermit(issuer, { aud, plot: "p1", grantee: permit.grantee, may: "move_in", expiry }), /lets its holder come_in or build or live/, "no permit for what no app knows");
  const again = sp.mintPermit(issuer, { aud, plot: "p1", grantee: permit.grantee, expiry });
  assert.notEqual(again.serial, permit.serial, "each permit gets a serial of its own");
  const named = sp.mintPermit(issuer, { aud, plot: "p1", grantee: permit.grantee, expiry, serial: "00112233445566778899aabbccddeeff" });
  assert.equal(named.serial, "00112233445566778899aabbccddeeff", "a serial given is the one signed");
  assert.throws(() => sp.mintPermit(issuer, { aud, plot: "p1", grantee: permit.grantee, expiry, serial: "00112233445566778899AABBCCDDEEFF" }), /serial is 16 bytes/, "never a serial the relay refuses");
  assert.throws(() => sp.mintPermit(issuer, { plot: "p1", grantee: permit.grantee, expiry }), /needs the server's address/, "no permit without the server it is good on");
  assert.throws(() => sp.mintPermit(issuer, { aud: server, plot: "p1", grantee: permit.grantee, expiry }), /needs the server's address/, "nor one naming its did:hum (v2's words)");
  // The server's did:hum, read where the relay shows it (/api/server-info `server_did`), from a
  // stand-in served by this process (no relay booted).
  const http = require("node:http");
  let answer = { name: "x", server_did: server };
  const stand = http.createServer((req, res) => {
    res.setHeader("content-type", "application/json");
    res.end(req.url === "/api/server-info" ? JSON.stringify(answer) : "{}");
  });
  await new Promise((r) => stand.listen(0, "127.0.0.1", r));
  try {
    const url = `ws://127.0.0.1:${stand.address().port}/ws`;
    assert.equal(await sp.fetchServerDid(url), server, "the relay's own did:hum");
    answer = { name: "x", server_did: "" };
    assert.equal(await sp.fetchServerDid(url), null, "a relay that names none");
    answer = { name: "x" };
    assert.equal(await sp.fetchServerDid(url), null, "a relay from before servers had a DID");
  } finally {
    stand.close();
  }
  // The walker's lines a rig reads for the two ids (its own, the server's).
  assert.equal(`second-player: identity: ${server}`.match(sp.DID_RE)[1], server);
  assert.equal(`second-player: server: ${server}`.match(sp.SERVER_DID_RE)[1], server);
  assert.equal(`second-player: server: ${server}`.match(sp.DID_RE), null, "the server's line is never read as the walker's own");
  // The grantee is named by its did:hum, as the relay holds plots (relay/core/did.rs: base58 of the
  // first 16 bytes of BLAKE3 of the Dilithium key, Bitcoin's alphabet).
  assert.equal(sp.base58(Buffer.from("hello world")), "StV1DL6CwTryKyV", "Bitcoin's base58");
  assert.equal(sp.base58([0, 0, 1]), "112", "each leading zero byte is a 1");
  const did = sp.didFor(noble, issuer.publicKeyHex);
  assert.match(did, /^did:hum:[1-9A-HJ-NP-Za-km-z]{11,22}$/);
  const fp = noble.blake3(new Uint8Array(Buffer.from(issuer.publicKeyHex, "hex"))).slice(0, 16);
  assert.equal(did, `did:hum:${sp.base58(fp)}`);
});

// THE LINES A RIG READS (verify-copresence --build): what the relay told this walker about pieces,
// one line each, found with the patterns this module exports, so the rig and the walker share one
// copy of each (as CORRECTED_RE does). Red first, 2026-10-05, before the logger existed:
// "TypeError: sp.logBuilds is not a function".
test("the build lines are logged in the patterns the rig reads", () => {
  const listeners = [];
  const client = { onGame: (fn) => (listeners.push(fn), () => listeners.splice(listeners.indexOf(fn), 1)) };
  const lines = [];
  const stop = sp.logBuilds(client, (s) => lines.push(`second-player: ${s}`));
  const emit = (g) => listeners.forEach((fn) => fn(g));
  const piece = (id, extra = {}) => ({ piece_id: id, blueprint_id: "wood_wall", position: [46, 0.2, 36], rotation: sp.quarterTurn(1), scale: [4, 3, 0.2], placed_at: 1759680000.25, ...extra });
  emit({ type: "game_built", frame: "plot:p1", seq: 3, server_time: 1759680000.3, piece: piece(7, { mine: true }), req_id: 2 });
  emit({ type: "game_built", frame: "plot:p2", seq: 1, server_time: 1759680001, piece: piece(9) });
  emit({ type: "game_unbuilt", frame: "plot:p2", seq: 2, piece_id: 9 });
  emit({ type: "game_unbuilt", frame: "plot:p1", seq: 4, piece_id: 7, req_id: 3 });
  emit({ type: "game_build_refused", req_id: 4, action: "build", reason: "not_allowed", why: "not_your_plot", message: "Wood Wall not built: this is someone else's plot." });
  emit({ type: "game_build_refused", req_id: 5, action: "unbuild", reason: "no_such_piece", message: "Piece not taken down: it is already gone." });
  emit({ type: "game_pieces", frame: "zone:commons", seq: 6, server_time: 1759680002, part: 1, parts: 1, pieces: [piece(11, { mine: true })] });
  emit({ type: "game_view", gone: ["plot:p4"] });
  stop();
  emit({ type: "game_unbuilt", frame: "plot:p1", seq: 5, piece_id: 8 });
  const find = (re) => lines.map((l) => l.match(re)).filter(Boolean);
  const built = find(sp.BUILT_RE);
  assert.equal(built.length, 1, `one own build: ${lines.join(" | ")}`);
  assert.deepEqual(built[0].slice(1), ["7", "wood_wall", "plot:p1", "46.000", "0.200", "36.000", "1", "2", "3", "1759680000.250"]);
  const saw = find(sp.SAW_BUILT_RE);
  assert.deepEqual(saw.map((m) => m.slice(1)), [["9", "wood_wall", "plot:p2", "46.000", "0.200", "36.000", "1", "1"]], "someone else's build is a saw line, never a built one");
  assert.deepEqual(find(sp.SAW_UNBUILT_RE).map((m) => m.slice(1)), [["9", "plot:p2", "2"]]);
  assert.deepEqual(find(sp.TOOK_DOWN_RE).map((m) => m.slice(1)), [["7", "plot:p1", "3", "4"]]);
  const refused = find(sp.REFUSED_RE).map((m) => m.slice(1, 5));
  assert.deepEqual(refused, [["build", "not_allowed", "not_your_plot", "4"], ["unbuild", "no_such_piece", undefined, "5"]]);
  assert.deepEqual(find(sp.SNAPSHOT_PIECE_RE).map((m) => [m[1], m[3], m[8]]), [["11", "zone:commons", " (mine)"]]);
  assert.ok(lines.some((l) => l.includes("frame out of view: plot:p4")));
  assert.ok(!lines.some((l) => l.includes("piece 8")), "nothing after the logger stopped");
  // The welcome's ranks, as the walker logs them on joining.
  assert.equal(sp.ranksLine({ ranks: { can_edit_ship: true, take_down_any: false } }), 'ranks {"can_edit_ship":true,"take_down_any":false}');
  assert.match(sp.ranksLine({}), /^ranks missing/);
  assert.deepEqual(JSON.parse(sp.ranksLine({ ranks: { can_edit_ship: true } }).match(sp.RANKS_RE)[1]), { can_edit_ship: true });
});

// THE WALKER GOES AT THE GAME'S PACE (verify-copresence --build). The relay takes one build and one
// take-down from a player each PERCEPTION_MIN_INTERVAL_MS (src/relay/handlers/msg_handlers.rs
// `perception_rate_allows`) and answers one sooner `rate_limited`, nothing kept. The first --build
// run lost the builder's wall that way (2026-10-05): the rig asks for the wall the moment the
// foundation is kept, the walker sent it a few milliseconds later, and the refusal was the answer
// the rig read, so four checks fell behind it. The walker now does what the game does
// (src/engine/shared_build.rs `send_next`, the contract's SEND_INTERVAL_MS and
// RATE_LIMITED_RETRY_MS): at most one request every 250 ms, and one turned away for pace sent
// again, the same req_id, 500 ms later, that refusal never logged as its answer.
//
// A stand-in relay keeps the relay's own pace rule on a made-up clock, answering each request when
// it gets to it (a little later than it was sent, sometimes later still), and the rig's own reading
// of the walker's lines is done on what the walker logged (verify-copresence.js `command`: the
// first "sent" line after the command; `answer`: the first built, took-down or refused line naming
// that req_id).
//
// Seen red 2026-10-05 before the walker was paced (`makeRequests` sending each request the moment
// it was asked, as main() did):
//   AssertionError [ERR_ASSERTION]: the wall asked for the moment the foundation was kept: the rig
//   reads req 2's answer as "second-player: build refused: rate_limited (req 2): Piece not built:
//   too much was asked at once; it goes again in a moment."
test("builds and take-downs go at the game's pace, and one turned away for pace goes again", () => {
  const handlers = fs.readFileSync(path.join(REPO, "src", "relay", "handlers", "msg_handlers.rs"), "utf8");
  const RELAY_MS = Number(handlers.match(/const PERCEPTION_MIN_INTERVAL_MS: u64 = (\d+);/)[1]);

  // A made-up clock, and timers on it (run in time order; two due together in the order set).
  const clock = { t: 0, timers: [], n: 0 };
  clock.now = () => clock.t;
  clock.setTimer = (fn, ms) => {
    const h = { at: clock.t + Math.max(0, ms), fn, n: clock.n++ };
    clock.timers.push(h);
    return h;
  };
  clock.clearTimer = (h) => {
    const i = clock.timers.indexOf(h);
    if (i >= 0) clock.timers.splice(i, 1);
  };
  clock.run = (until) => {
    for (;;) {
      clock.timers.sort((a, b) => a.at - b.at || a.n - b.n);
      const h = clock.timers[0];
      if (!h || h.at > until) break;
      clock.timers.shift();
      clock.t = Math.max(clock.t, h.at);
      h.fn();
    }
    clock.t = Math.max(clock.t, until);
  };

  // The stand-in relay: it gets to each request `lag(message)` ms after it was sent, takes it when
  // the last one of its kind it took was at least RELAY_MS before (its own clock), else answers
  // `rate_limited` and remembers nothing; `refuse(message)` may turn one away with another reason.
  // Every message sent is kept, with when.
  const stand = { lag: () => 2, refuse: () => null, sent: [], listeners: [], last: new Map(), pieces: 0 };
  const reply = (g) => clock.setTimer(() => stand.listeners.slice().forEach((fn) => fn(g)), 1);
  const handle = (m) => {
    const action = m.type === "game_build" ? "build" : "unbuild";
    const prev = stand.last.get(action);
    const said = stand.refuse(m) || (prev !== undefined && clock.now() - prev < RELAY_MS ? "rate_limited" : null);
    if (said) {
      return reply({ type: "game_build_refused", req_id: m.req_id, action, reason: said, message: "Piece not built: too much was asked at once; it goes again in a moment." });
    }
    stand.last.set(action, clock.now());
    const at = 1759680000 + clock.now() / 1000;
    if (action === "build") {
      stand.pieces += 1;
      reply({ type: "game_built", frame: m.frame, seq: stand.pieces, server_time: at, req_id: m.req_id, piece: { piece_id: stand.pieces, blueprint_id: m.blueprint_id, position: m.position, rotation: m.rotation, scale: m.scale, placed_at: at, mine: true } });
    } else {
      reply({ type: "game_unbuilt", frame: "plot:p1", seq: 99, piece_id: m.piece_id, req_id: m.req_id });
    }
  };
  const client = {
    onGame: (fn) => (stand.listeners.push(fn), () => stand.listeners.splice(stand.listeners.indexOf(fn), 1)),
    send: (m) => {
      const copy = JSON.parse(JSON.stringify(m));
      stand.sent.push({ at: clock.now(), m: copy });
      clock.setTimer(() => handle(copy), stand.lag(copy));
    },
  };

  // The walker as main() wires it.
  const lines = [];
  const log = (s) => lines.push(`second-player: ${s}`);
  const requests = sp.makeRequests({ send: client.send, log, now: clock.now, setTimer: clock.setTimer, clearTimer: clock.clearTimer });
  sp.logBuilds(client, log, requests);
  const blueprints = sp.readBlueprints(fs.readFileSync(path.join(REPO, "data", "blueprints", "basic.ron"), "utf8"));

  // The rig: write a command, find its "sent" line, then the answer naming its req_id, within its
  // BUILD_ANSWER_MS (8 s), as verify-copresence.js `command` and `answer` read them.
  const answerOf = (ls, req) => {
    for (const l of ls) {
      let m = l.match(sp.BUILT_RE);
      if (m && Number(m[8]) === req) return { kind: "built", line: l };
      m = l.match(sp.TOOK_DOWN_RE);
      if (m && Number(m[3]) === req) return { kind: "took", line: l };
      m = l.match(sp.REFUSED_RE);
      if (m && m[4] !== "-" && Number(m[4]) === req) return { kind: "refused", reason: m[2], line: l };
    }
    return null;
  };
  const ask = (text) => {
    const mark = lines.length;
    const cmd = sp.parseCommand(text);
    if (cmd.kind === "build") requests.build(cmd, blueprints);
    else requests.unbuild(cmd);
    let req = null;
    let answer = null;
    for (const t0 = clock.now(); clock.now() - t0 <= 8000 && !answer; ) {
      const sent = lines.slice(mark).map((l) => l.match(sp.SENT_RE)).find(Boolean);
      if (sent) req = Number(sent[2]);
      if (req !== null) answer = answerOf(lines.slice(mark), req);
      if (!answer) clock.run(clock.now() + 5);
    }
    return { req, answer, said: answer ? `"${answer.line}"` : "nothing" };
  };
  const sendsOf = (req) => stand.sent.filter((s) => s.m.req_id === req);

  // 1. The rig's own sequence: the foundation, then the wall the moment the foundation is kept.
  const foundation = ask("build wood_foundation@plot:p1:48,0,36,0");
  assert.equal(foundation.answer && foundation.answer.kind, "built", `the foundation: the rig reads req ${foundation.req}'s answer as ${foundation.said}`);
  const wall = ask("build wood_wall@plot:p1:46,0.2,36,1");
  assert.equal(wall.answer && wall.answer.kind, "built", `the wall asked for the moment the foundation was kept: the rig reads req ${wall.req}'s answer as ${wall.said}`);
  assert.deepEqual([foundation.req, wall.req], [1, 2], "one req_id each, in order");

  // 2. The relay gets to a request late (a busy moment), so the next, sent 250 ms after it, reaches
  // it too soon: turned away for pace, it goes again 500 ms later, the same message, and is kept.
  // The rig reads the piece kept, never the refusal.
  stand.lag = (m) => (m.req_id === 3 ? 150 : 2);
  const late = ask("build wood_wall@plot:p1:50,0.2,36,1");
  assert.equal(late.answer && late.answer.kind, "built", `a request the relay got to late: ${late.said}`);
  const again = ask("build wood_wall@plot:p1:54,0.2,36,1");
  assert.equal(again.answer && again.answer.kind, "built", `the request after it, turned away for pace once: the rig reads req ${again.req}'s answer as ${again.said}`);
  const twice = sendsOf(again.req);
  assert.equal(twice.length, 2, `req ${again.req} went twice (once turned away for pace): ${twice.length}`);
  assert.deepEqual(twice[1].m, twice[0].m, "the same request again, its req_id and all");
  assert.ok(twice[1].at - twice[0].at >= sp.RATE_LIMITED_RETRY_MS, `sent again ${twice[1].at - twice[0].at} ms later, at least RATE_LIMITED_RETRY_MS (the relay's answer comes first)`);
  const too = lines.filter((l) => l.match(sp.TOO_SOON_RE));
  assert.deepEqual(too.map((l) => Number(l.match(sp.TOO_SOON_RE)[2])), [again.req], `the turn-away said in a line of its own: ${too.join(" | ")}`);
  assert.ok(!too.some((l) => sp.REFUSED_RE.test(l) || sp.SENT_RE.test(l)), "never in a line the rig reads as an answer or a first send");
  assert.equal(lines.filter((l) => (l.match(sp.RESENT_RE) || [])[2] === String(again.req)).length, 1, "and the second send said");

  // 3. A take-down goes at the same pace.
  stand.lag = () => 2;
  const down = ask("unbuild 2");
  assert.equal(down.answer && down.answer.kind, "took", `the take-down: ${down.said}`);

  // 4. A request the relay turns away for pace every time: after RATE_LIMITED_TRIES more sends, that
  // refusal is its answer, and nothing more goes.
  stand.refuse = (m) => (m.req_id === 6 ? "rate_limited" : null);
  const never = ask("build wood_wall@plot:p1:58,0.2,36,1");
  assert.equal(never.req, 6);
  assert.deepEqual([never.answer && never.answer.kind, never.answer && never.answer.reason], ["refused", "rate_limited"], `turned away every time: ${never.said}`);
  assert.equal(sendsOf(6).length, 1 + sp.RATE_LIMITED_TRIES, `sent once and again ${sp.RATE_LIMITED_TRIES} times`);
  stand.refuse = (m) => (m.req_id === 7 ? "not_allowed" : null);
  const no = ask("build wood_wall@plot:p1:62,0.2,36,1");
  assert.deepEqual([no.answer && no.answer.kind, no.answer && no.answer.reason], ["refused", "not_allowed"], `any other refusal is the answer at once: ${no.said}`);
  assert.equal(sendsOf(7).length, 1, "and is never sent again");
  clock.run(clock.now() + 5000);
  assert.equal(sendsOf(6).length + sendsOf(7).length, 1 + sp.RATE_LIMITED_TRIES + 1, "nothing more goes for either");

  // 5. Over the whole run: never two requests within SEND_INTERVAL_MS, and each request's first send
  // said once.
  const gaps = stand.sent.slice(1).map((s, i) => s.at - stand.sent[i].at);
  assert.ok(gaps.every((g) => g >= sp.SEND_INTERVAL_MS), `the gaps between sends: ${gaps.join(", ")} ms (at least ${sp.SEND_INTERVAL_MS})`);
  for (let req = 1; req <= 7; req++) {
    assert.equal(lines.filter((l) => (l.match(sp.SENT_RE) || [])[2] === String(req)).length, 1, `req ${req}'s "sent" line, once`);
  }

  // 6. Stopped (the walker leaving), nothing waiting goes: of two asked together, the first went at
  // once and the second never.
  const before = stand.sent.length;
  requests.build(sp.parseCommand("build wood_wall@plot:p1:66,0.2,36,1"), blueprints);
  requests.build(sp.parseCommand("build wood_wall@plot:p1:70,0.2,36,1"), blueprints);
  requests.stop();
  clock.run(clock.now() + 5000);
  assert.equal(stand.sent.length - before, 1, "after stop nothing more went");

  // The pace is the game's own, from the contract, and slower than the relay's.
  const pinned = (name) => Number((SHARED_RS.match(new RegExp(`pub const ${name}: u64 = (\\d+);`)) || [])[1]);
  assert.equal(sp.SEND_INTERVAL_MS, pinned("SEND_INTERVAL_MS"), "the walker's pace is the game's (shared.rs SEND_INTERVAL_MS)");
  assert.equal(sp.RATE_LIMITED_RETRY_MS, pinned("RATE_LIMITED_RETRY_MS"), "and so is its wait before sending again (shared.rs RATE_LIMITED_RETRY_MS)");
  assert.ok(sp.SEND_INTERVAL_MS > RELAY_MS, `${sp.SEND_INTERVAL_MS} ms is slower than the relay's ${RELAY_MS} ms`);
});

// A builder stands still where the relay put it (--path still): it never walks off its plot, and
// every update it sends is the same place, standing still. Red first, 2026-10-05: "--path must be
// circle or line".
test("--path still stands where the relay put it", () => {
  const o = sp.parseOptions(["--path", "still"]);
  assert.equal(o.path, "still");
  const welcome = { player_id: 9, home_plot: { id: "p1" }, world_snapshot: [{ entity_id: 9, entity_type: "player", position: [27.5, 1.7, 44.5] }, { entity_id: 4, entity_type: "player", position: [80, 1.7, 60] }] };
  const { center, start } = sp.chooseCenter({ ...o, center: "auto" }, welcome);
  assert.deepEqual(center, start);
  const guest = sp.chooseCenter({ ...o, center: "auto" }, { ...welcome, home_plot: null });
  assert.deepEqual(guest.center, [27.5, 1.7, 44.5], "a guest standing still stands where it was put, never beside someone else");
  const walk = sp.makeWalk({ path: "still", axis: "x", center, radius: 4, speed: 1.4 }, start, 0);
  for (let i = 1; i <= 30; i++) {
    const { msg } = walk.next(i / 15);
    assert.deepEqual(msg.position, start);
    assert.deepEqual(msg.velocity, [0, 0, 0]);
  }
});

// ── Private messages (ship homes 5b, 2026-10-12) ───────────────────────────────────────────────
// verify-copresence --household (lane 3A) drives the scripted friend Ada through DMs: she befriends
// the game, the game accepts, she gets its pass and its follow, and permits go both ways as sealed
// notes. The sealing itself is scripts/lib/sealed-dm.js, held to src/net/dm_pq.rs by
// scripts/tests/sealed-dm.test.js; here it is the walker's commands, the notes it writes and reads,
// and the lines a rig finds.

const DM = require("../lib/sealed-dm.js");
const FRIEND_PASS = require("../../web/shared/friend-pass.js");
const REACH = require("../../web/shared/reach.js");
const DM_PQ_RS = fs.readFileSync(path.join(REPO, "src", "net", "dm_pq.rs"), "utf8");
const HOUSEHOLD_RS = fs.readFileSync(path.join(REPO, "src", "net", "household.rs"), "utf8");
// The game's own sealed permit note (lane 1A of ship homes 5b; absent until it merges).
const PERMIT_NOTE_FIXTURE = process.env.SEALED_DM_FIXTURE || path.join(__dirname, "fixtures", "permit-note-v1.json");
const SERVER_DID = "did:hum:EyQ6f83mX2rGSTAXfKF6AN";
// The address the walkers opened: what every pass and permit names since v3 (2026-11-21).
const AUD = "relay.example";
const seeded = (b) => new Uint8Array(32).fill(b);

// Red check run 2026-10-12, restored afterwards: both verbs renamed in parseCommand, as before they
// existed. FAILED at the first befriend line:
//   Error: unknown command "befriend 0123456789abcdef0123456789abcdef..." (build, unbuild, permit,
//   befriend, give-permit or stop)
test("befriend and give-permit parse", () => {
  const key = "0123456789abcdef".repeat(244); // 3,904 hex characters, a Dilithium3 key's length
  assert.deepEqual(sp.parseCommand(`befriend ${key}`), { kind: "befriend", key });
  assert.deepEqual(sp.parseCommand(`  befriend ${key.toUpperCase()}  `), { kind: "befriend", key }, "kept in lowercase, as every app writes keys");
  assert.deepEqual(sp.parseCommand("befriend @FootprintRig"), { kind: "befriend", name: "FootprintRig" }, "by display name, looked up when it runs");
  assert.deepEqual(sp.parseCommand(`give-permit ${key} p1 30`), { kind: "give-permit", key, plot: "p1", days: 30, may: "build" });
  assert.deepEqual(sp.parseCommand(`give-permit ${key} p1 30 come_in`), { kind: "give-permit", key, plot: "p1", days: 30, may: "come_in" });
  assert.deepEqual(sp.parseCommand(`give-permit ${key} p12 0.5`), { kind: "give-permit", key, plot: "p12", days: 0.5, may: "build" });
  for (const bad of ["befriend", "befriend abc", "befriend @", "befriend @Ann @Bo", `befriend ${key}0`, `befriend ${key} ${key}`, `befriend did:hum:EyQ6f83mX2rGSTAXfKF6AN`, `befriend ${key.slice(0, 62)}`]) {
    assert.throws(() => sp.parseCommand(bad), /befriend wants/, bad.slice(0, 40));
  }
  for (const bad of [`give-permit ${key} p1 30 move_in`, `give-permit ${key} plot:p1 30`, `give-permit ${key} p1`, `give-permit ${key} p1 thirty`, `give-permit p1 30`, `give-permit ${key.slice(1)} p1 30`]) {
    assert.throws(() => sp.parseCommand(bad), /give-permit wants/, bad.slice(0, 40));
  }
  for (const days of ["0", "91", "-3"]) {
    assert.throws(() => sp.parseCommand(`give-permit ${key} p1 ${days}`), /at most 90 days/, `${days} days`);
  }
  assert.throws(() => sp.parseCommand(`befriend ${key} permit {"issuer":"x"}`), /permit must be the JSON|befriend wants|unknown command/, "a permit never rides a befriend");
  assert.match(sp.HELP,/befriend <key>[\s\S]*give-permit <key> <plot id> <days>/, "--help names both");
});

// THE WALKER'S PERMIT NOTE IS THE GAME'S. The marker is dm_pq.rs's CTL_PERMIT, the body the
// contract's Permit in its field order (net/household.rs `note_text`: serde_json of shared.rs
// `Permit`), and a note is read by household.rs `parse_note`'s rules. Red check run 2026-10-12,
// restored afterwards: sealed-dm.js's CTL_PERMIT spelt "[[hum:permit]]". FAILED at "the marker is
// dm_pq.rs's CTL_PERMIT": actual: '[[hum:permit]]', expected: '[[hum:permit:v1]]'. Its subtest was
// seen red the same day, before lane 1A's fixture existed, against a stand-in note sealed by a
// scratch copy of dm_pq.rs (SEALED_DM_FIXTURE; see sealed-dm.test.js), with permitNoteText escaping
// every "/" as "\/" (some JSON writers do; serde_json does not): every check above still passed,
// and the subtest FAILED at "the walker writes the game's note byte for byte".
test("the walker's permit note is the game's", async (t) => {
  const rustMarker = DM_PQ_RS.match(/pub const CTL_PERMIT: &str = "([^"]*)";/);
  assert.ok(rustMarker, "dm_pq.rs declares CTL_PERMIT");
  assert.equal(DM.CTL_PERMIT, rustMarker[1], "the marker is dm_pq.rs's CTL_PERMIT");
  assert.match(HOUSEHOLD_RS, /pub fn note_text\(p: &Permit\) -> String \{\s*format!\("\{CTL_PERMIT\}\{\}", serde_json::to_string\(p\)/, "household.rs writes the marker, then serde_json of the Permit, nothing between");
  const noble = await sp.loadNoble();
  const game = sp.deriveIdentity(noble, seeded(11));
  const ada = sp.deriveIdentity(noble, seeded(22));
  const permit = sp.mintPermit(game, { aud: AUD, plot: "p2", grantee: sp.didFor(noble, ada.publicKeyHex), expiry: 1900000000 });
  const note = sp.permitNoteText(permit);
  const at = PERMIT_RS.indexOf("pub struct Permit {");
  const fields = [...PERMIT_RS.slice(at, PERMIT_RS.indexOf("\n}", at)).matchAll(/^\s*pub ([a-z_]+):/gm)].map((m) => m[1]);
  assert.ok(note.startsWith(DM.CTL_PERMIT) && note[DM.CTL_PERMIT.length] === "{", "the JSON follows the marker directly");
  assert.deepEqual(Object.keys(JSON.parse(note.slice(DM.CTL_PERMIT.length))), fields, "in the contract's field order");
  const shuffled = Object.fromEntries(Object.entries(permit).reverse());
  assert.equal(sp.permitNoteText(shuffled), note, "whatever order the permit object holds its fields in");
  assert.deepEqual(sp.parsePermitNote(note), permit, "it reads back");
  assert.ok(sp.isPermitNote(note));
  // household.rs parse_note's refusals; every one is still a note (never shown as a message).
  const body = JSON.parse(note.slice(DM.CTL_PERMIT.length));
  const variant = (f) => {
    const v = { ...body };
    f(v);
    return `${DM.CTL_PERMIT}${JSON.stringify(v)}`;
  };
  const bad = {
    "the marker alone": DM.CTL_PERMIT,
    "a body that is not JSON": `${DM.CTL_PERMIT}{not json`,
    "a serial in capitals": variant((v) => (v.serial = v.serial.toUpperCase())),
    "a plot with a line break": variant((v) => (v.plot = "p2\nx")),
    "an issuer that is not hex": variant((v) => (v.issuer = `zz${v.issuer.slice(2)}`)),
    "an empty signature": variant((v) => (v.sig = "")),
    "a server named by a did:hum, not an address": variant((v) => (v.aud = SERVER_DID)),
    "a body over 16,384 bytes": variant((v) => (v.sig = "A".repeat(16400))),
    "no expiry": variant((v) => delete v.expiry),
    "no word of what it allows": variant((v) => delete v.may),
    "a word for what it allows that no app knows": variant((v) => (v.may = "move_in")),
  };
  for (const [what, text] of Object.entries(bad)) {
    assert.equal(sp.parsePermitNote(text), null, what);
    assert.ok(sp.isPermitNote(text), `${what} is still a note`);
  }
  assert.ok(!sp.isPermitNote(`hello ${note}`), "a text that does not START with the marker is not one");
  await t.test("the game's own note (lane 1A's fixture) is the walker's", (st) => {
    if (!fs.existsSync(PERMIT_NOTE_FIXTURE)) {
      st.skip(`${path.relative(REPO, PERMIT_NOTE_FIXTURE)} is not here yet: lane 1A of ship homes 5b writes it. Until it merges, the walker's note is held to the game's by the Rust source above, not by a note the game wrote.`);
      return;
    }
    const fx = JSON.parse(fs.readFileSync(PERMIT_NOTE_FIXTURE, "utf8"));
    const fxNote = [fx.note, fx.note_text, fx.text].find((v) => typeof v === "string");
    const fxPermit = typeof fx.permit === "string" ? JSON.parse(fx.permit) : fx.permit || (fxNote ? sp.parsePermitNote(fxNote) : null);
    assert.ok(typeof fxNote === "string", `the fixture holds the note text (note); it holds: ${Object.keys(fx).join(", ")}`);
    assert.ok(fxPermit, "the fixture holds the permit, or a note that reads as one");
    assert.equal(sp.permitNoteText(fxPermit), fxNote, "the walker writes the game's note byte for byte");
    assert.deepEqual(sp.parsePermitNote(fxNote), sp.parsePermitJson(JSON.stringify(fxPermit)), "and reads it back as the same permit");
  });
});

// Each member's DM key comes only from their key card, checked here (key cards, 2026-10-22):
// the member list carries the card's time, the walker asks for the card, and keeps the key only
// from a card signed by that very member. Red check run 2026-10-22, restored afterwards: the
// `KEY_CARD.cardFor` check in noteKeyCards replaced by `KEY_CARD.shapeOk`. FAILED at "a card
// whose key the server swapped gives no key": actual: the swapped key, expected: undefined.
test("each member's DM key comes only from a key card checked here", async () => {
  const noble = await sp.loadNoble();
  const game = sp.deriveIdentity(noble, sp.masterSeedFrom(noble, "cards game", "Game"));
  const cy = sp.deriveIdentity(noble, sp.masterSeedFrom(noble, "cards cy", "TestBotCy"));
  const handlers = [];
  const fakeWs = { readyState: 1, sent: [], send(s) { this.sent.push(JSON.parse(s)); }, addEventListener: (ev, fn) => ev === "message" && handlers.push(fn), close() {} };
  const client = sp.wrapSocket(fakeWs);
  const deliver = async (m) => { handlers.forEach((fn) => fn({ data: JSON.stringify(m) })); await client.cardsChecked; };
  await deliver({ type: "peer_list", peers: [{ public_key: game.publicKeyHex, display_name: "Game", key_card_at: 5, kyber_public: "KYB-bare" }, { public_key: cy.publicKeyHex, display_name: "Cy" }] });
  assert.deepEqual(fakeWs.sent, [], "a walker that writes to nobody asks for nobody's key (BUG-921)");
  assert.equal(await sp.meet(client, { name: "Game" }, { timeoutMs: 0 }), undefined, "it is known once the list was read");
  await client.cardsChecked;
  assert.equal(await sp.meet(client, { name: "Game" }, { timeoutMs: 0 }), game.publicKeyHex);
  assert.equal(client.kyber.has(game.publicKeyHex), false, "a list's bare key gives nothing");
  const asks = fakeWs.sent.filter((f) => f.type === "key_card_request");
  assert.deepEqual(asks.map((f) => f.keys), [[game.publicKeyHex]], "the card of the member who has one is asked for, once");
  const swapped = { ...sp.keyCardOf(game, 5), kyber: cy.kyberPublicB64 };
  await deliver({ type: "key_cards", to: "me", cards: [swapped], missing: [] });
  assert.equal(client.kyber.get(game.publicKeyHex), undefined, "a card whose key the server swapped gives no key");
  await deliver({ type: "key_cards", to: "me", cards: [sp.keyCardOf(game, 5)], missing: [] });
  assert.equal(client.kyber.get(game.publicKeyHex), game.kyberPublicB64, "the member's own card gives their key");
  assert.deepEqual(fakeWs.sent.filter((f) => f.type === "members_list"), [{ type: "members_list", open: true, search: "", from: 0 }], "the list is opened once");
  // The list names people by an id: their whole key is asked for, and taken only when it has that id.
  const id = (who) => ADD_LINK.idOfKey(who.publicKeyHex, BLAKE3.hash);
  await deliver({ type: "members_page", search: "", from: 0, more: true, total: 3, online: 2, rows: [{ id: id(game), name: "Game", online: true, card: 5 }, { id: id(cy), name: "Cy", online: true, card: 7 }] });
  assert.deepEqual(fakeWs.sent.at(-1), { type: "members_list", open: true, search: "", from: 2 }, "and its next page");
  assert.deepEqual(fakeWs.sent.filter((f) => f.type === "member_key").map((f) => f.id), [id(game), id(cy)], "each one's whole key is asked for");
  await deliver({ type: "member_key", id: id(game), public_key: game.publicKeyHex });
  assert.equal(fakeWs.sent.filter((f) => f.type === "key_card_request").length, 1, "a key once kept is not asked for again");
  await deliver({ type: "member_key", id: id(cy), public_key: game.publicKeyHex });
  assert.equal(client.named.get("cy"), cy.publicKeyHex, "from the sign-in: somebody else's key under Cy's id is not taken");
  assert.equal(client.members.get(id(cy)).key, undefined);
  await deliver({ type: "member_key", id: id(cy), public_key: cy.publicKeyHex });
  assert.deepEqual(fakeWs.sent.filter((f) => f.type === "key_card_request").at(-1).keys, [cy.publicKeyHex], "Cy has a card since: it is asked for");
  // Somebody who comes later.
  const dee = sp.deriveIdentity(noble, sp.masterSeedFrom(noble, "cards dee", "Dee"));
  await deliver({ type: "members", rows: [{ id: id(dee), name: "Dee", online: true }], gone: [], total: 4, online: 3 });
  await deliver({ type: "member_key", id: id(dee), public_key: dee.publicKeyHex });
  assert.equal(client.named.get("dee"), dee.publicKeyHex, "a newcomer is known by name");
});

/** A whole cast for the DM tests: the walker Ada (makeDms, as main() makes her), and the game and
 *  a stranger Cy, built straight from sealed-dm.js and the website's words, the way the desktop app
 *  builds its notes (dm.rs `control_puts`; sealed-dm.test.js holds the two to the same bytes). */
async function dmCast({ nowMs = Date.UTC(2026, 9, 12, 12) } = {}) {
  const noble = await sp.loadNoble();
  const ada = sp.deriveIdentity(noble, sp.masterSeedFrom(noble, "household ada", "TestBotAda"));
  const game = sp.deriveIdentity(noble, sp.masterSeedFrom(noble, "household game", "Game"));
  const cy = sp.deriveIdentity(noble, sp.masterSeedFrom(noble, "household cy", "TestBotCy"));
  const kyber = new Map([[game.publicKeyHex, game.kyberPublicB64], [cy.publicKeyHex, cy.kyberPublicB64]]);
  const sent = [];
  const lines = [];
  let refs = 0;
  const dms = sp.makeDms({
    noble, identity: ada, name: "TestBotAda", serverDid: SERVER_DID, audience: AUD,
    kyberOf: (k) => kyber.get(k) || null, send: (m) => sent.push(m), log: (s) => lines.push(`second-player: ${s}`),
    now: () => nowMs, newRef: () => `${(++refs).toString(16).padStart(32, "0")}`,
  });
  // What one of the others sends Ada: a signed, sealed DM, as the desktop app makes it.
  const dmFrom = (who, text, cert = null, ts = nowMs) => ({ type: "dm_new", id: 1, content: DM.sealV2(noble, ada.kyberPublicB64, DM.signedInner(who, { to: ada.publicKeyHex, ts, text, cert })) });
  // A friendship pass `who` gives Ada on `server` (the relay's own words, /shared/friend-pass.js).
  const passFrom = (who, aud = AUD, serial = "0123456789abcdef0123456789abcdef") => {
    const may = FRIEND_PASS.friendPassMay(FRIEND_PASS.FRIEND_PASS_DEFAULT_MAY);
    const sig = who.sign(new TextEncoder().encode(FRIEND_PASS.friendPassPreimage(aud, who.publicKeyHex, ada.publicKeyHex, serial, may)));
    return FRIEND_PASS.friendPassJson(aud, serial, may, Buffer.from(sig).toString("base64"));
  };
  const open = (who, put) => DM.verifyInner(noble, DM.openV2(noble, who.kyberSecretKey, put.content));
  return { noble, ada, game, cy, dms, sent, lines, dmFrom, passFrom, open, nowMs, nowS: Math.floor(nowMs / 1000) };
}

// THE WHOLE EXCHANGE, as lane 3A's rig will drive it (plan section 6, steps 3, 5 and 8): Ada asks,
// the game accepts (its pass and its follow arrive), each gives the other a permit. Red check run
// 2026-10-12, restored afterwards: givePermit sealing its note with `friendCert: null`. FAILED at
// "friend_cert = the pass the game gave her, so it gets past the game's gate": actual: undefined
// (the game takes messages from friends by default, so the relay would have refused that note).
test("befriended, a pass and a follow arrive, and permits go both ways as the apps send them", async () => {
  const c = await dmCast();
  const k12 = (id) => id.publicKeyHex.slice(0, 12);
  // 1. Ada asks the game: a contact request as the website builds one.
  const asked = c.dms.befriend(c.game.publicKeyHex);
  assert.equal(c.sent.length, 1, "only the copy for the game goes before the server answers");
  const theirs = c.sent[0];
  assert.equal(theirs.type, "dm_put");
  assert.equal(theirs.to, c.game.publicKeyHex);
  assert.equal(theirs.contact_request, true, "flagged as a contact request, which the relay lets through to someone who takes messages from friends");
  assert.equal(theirs.ref, asked.ref);
  assert.equal(theirs.friend_cert, undefined, "no pass from the game yet, so none rides it");
  const req = c.open(c.game, theirs);
  assert.equal(req.from, c.ada.publicKeyHex);
  assert.equal(req.text, REACH.contactRequestText("TestBotAda", asked.cert), "the text /shared/reach.js writes");
  const parsed = REACH.contactRequestParse(req.text);
  const pass = FRIEND_PASS.friendPassParse(parsed.pass);
  assert.equal(pass.may, "give,invite,message,voice_message", "the default pass: everything but calls");
  assert.equal(pass.aud, AUD, "her pass names the address her walker opened");
  const words = new TextEncoder().encode(FRIEND_PASS.friendPassPreimage(AUD, c.ada.publicKeyHex, c.game.publicKeyHex, pass.serial, pass.may));
  assert.ok(c.noble.ml_dsa65.verify(new Uint8Array(Buffer.from(pass.sig, "base64")), words, new Uint8Array(Buffer.from(c.ada.publicKeyHex, "hex"))), "her pass for the game checks out on this server");
  assert.ok(!c.dms.isFollowing(c.game.publicKeyHex), "not counted as sent before the server took it");
  assert.equal(c.dms.received({ type: "dm_put_ok", ref: asked.ref }), true);
  assert.equal(c.sent.length, 2, "then her own copy goes");
  assert.equal(c.sent[1].to, c.ada.publicKeyHex);
  assert.equal(c.open(c.ada, c.sent[1]).text, req.text, "the same message, sealed to herself");
  assert.ok(c.dms.isFollowing(c.game.publicKeyHex));
  assert.equal(c.dms.passGivenTo(c.game.publicKeyHex), asked.cert);
  const sentLine = c.lines.find((l) => sp.REQUEST_SENT_RE.test(l));
  assert.deepEqual(sentLine.match(sp.REQUEST_SENT_RE).slice(1), [k12(c.game), asked.ref]);
  assert.deepEqual(c.lines.find((l) => sp.DM_PUT_OK_RE.test(l)).match(sp.DM_PUT_OK_RE)[1], asked.ref);

  // 2. The game accepts: its pass (dm.rs send_friend_cert) and its follow (CTL_FOLLOW).
  const gamePass = c.passFrom(c.game);
  c.dms.received(c.dmFrom(c.game, DM.CTL_FRIEND_CERT, gamePass));
  c.dms.received(c.dmFrom(c.game, DM.CTL_FOLLOW));
  const passLine = c.lines.find((l) => sp.DM_PASS_RE.test(l));
  assert.ok(passLine, "dm: friend pass from <key12> is logged");
  assert.deepEqual(passLine.match(sp.DM_PASS_RE).slice(1), [k12(c.game), "give,invite,message,voice_message"]);
  assert.equal(c.lines.find((l) => sp.DM_FOLLOW_RE.test(l)).match(sp.DM_FOLLOW_RE)[1], k12(c.game), "dm: follow from <key12> is logged");
  assert.equal(c.dms.passFrom(c.game.publicKeyHex), gamePass, "the game's pass is kept");
  assert.ok(c.dms.isFollower(c.game.publicKeyHex));

  // 3. Ada gives the game a permit for her plot: a sealed note carrying the game's pass.
  const gave = c.dms.givePermit(c.game.publicKeyHex, "p1", 30);
  const put = c.sent[c.sent.length - 1];
  assert.equal(put.to, c.game.publicKeyHex);
  assert.equal(put.friend_cert, gamePass, "friend_cert = the pass the game gave her, so it gets past the game's gate");
  assert.equal(put.ref, gave.ref);
  assert.equal(put.contact_request, undefined);
  const note = c.open(c.game, put);
  assert.equal(note.text, sp.permitNoteText(gave.permit), "[[hum:permit:v1]] then the permit's JSON");
  const p = sp.parsePermitNote(note.text);
  assert.deepEqual([p.issuer, p.aud, p.plot, p.grantee, p.expiry], [c.ada.publicKeyHex, AUD, "p1", sp.didFor(c.noble, c.game.publicKeyHex), c.nowS + 30 * 86400]);
  assert.equal(sp.judgePermit(c.noble, p, { sender: note.from, myDid: sp.didFor(c.noble, c.game.publicKeyHex), nowS: c.nowS }), null, "it checks out as the game will check it");
  const sentPermit = c.lines.find((l) => sp.PERMIT_SENT_RE.test(l)).match(sp.PERMIT_SENT_RE);
  assert.deepEqual(sentPermit.slice(1, 4), [k12(c.game), "p1", gave.ref]);
  assert.deepEqual(JSON.parse(sentPermit[4]), gave.permit, "the sent line carries the permit");
  const before = c.sent.length;
  c.dms.received({ type: "dm_put_refused", ref: gave.ref, reason: "reach" });
  assert.equal(c.sent.length, before, "a refused put sends no copy to herself");
  assert.deepEqual(c.lines.find((l) => sp.DM_PUT_REFUSED_RE.test(l)).match(sp.DM_PUT_REFUSED_RE).slice(1), [gave.ref, "reach"]);
  assert.deepEqual(c.dms.given(), [], "and counts nothing as given");

  // 4. The game gives Ada a permit for its plot.
  const toAda = sp.mintPermit(c.game, { aud: AUD, plot: "p2", grantee: sp.didFor(c.noble, c.ada.publicKeyHex), expiry: c.nowS + 30 * 86400 });
  c.dms.received(c.dmFrom(c.game, sp.permitNoteText(toAda)));
  const got = c.lines.find((l) => sp.PERMIT_RECEIVED_RE.test(l)).match(sp.PERMIT_RECEIVED_RE)[1];
  assert.deepEqual(JSON.parse(got), toAda, "permit received: {json} carries it whole");
  assert.deepEqual(sp.parsePermitJson(got), toAda, "as the JSON a build or an unbuild carries");
  const ok = c.lines.find((l) => sp.PERMIT_OK_RE.test(l));
  assert.ok(ok, "permit checks out is logged");
  assert.deepEqual(ok.match(sp.PERMIT_OK_RE).slice(1), ["p2", toAda.serial, String(toAda.expiry), k12(c.game)]);
  assert.deepEqual(c.dms.held(), [{ from: c.game.publicKeyHex, permit: toAda }]);
  // The lines never read as each other.
  for (const l of c.lines) {
    if (sp.PERMIT_RECEIVED_RE.test(l) || sp.PERMIT_SENT_RE.test(l)) assert.equal(l.match(sp.PERMIT_RE), null, `a minted-permit reader never takes "${l.slice(0, 40)}"`);
  }
  assert.equal(c.lines.filter((l) => /did not open|names someone else/.test(l)).length, 0, "nothing failed to open");
});

// A permit that does not check out is never held: the game's rules in the game's order
// (net/household.rs `judge_arrival`, the eight rows of its own test), plus the walker's friend rule.
// Red check run 2026-10-12, restored afterwards: the issuer-equals-sender line taken out of
// judgePermit. FAILED at "a permit Cy forwarded from the game":
//   actual: 'does_not_check_out', expected: 'not_from_its_issuer'
// (Cy's signature check still refused it, under the wrong reason; with the signature row also
// dropped it would have been kept).
test("a permit that does not check out is refused, saying why, and never held", async () => {
  const c = await dmCast();
  c.dms.received(c.dmFrom(c.game, DM.CTL_FRIEND_CERT, c.passFrom(c.game)));
  c.dms.received(c.dmFrom(c.cy, DM.CTL_FRIEND_CERT, c.passFrom(c.cy)));
  const adaDid = sp.didFor(c.noble, c.ada.publicKeyHex);
  const mint = (who, over = {}) => sp.mintPermit(who, { aud: AUD, plot: "p2", grantee: adaDid, expiry: c.nowS + 7 * 86400, ...over });
  const good = mint(c.game);
  const rows = [
    ["a permit Cy forwarded from the game", c.cy, good, "not_from_its_issuer"],
    ["one moved to another server address after it was signed", c.game, { ...good, aud: "elsewhere.example" }, "does_not_check_out"],
    ["one naming someone else", c.game, mint(c.game, { grantee: sp.didFor(c.noble, c.cy.publicKeyHex) }), "not_for_me"],
    ["one that ran out", c.game, { ...good, expiry: c.nowS - 1 }, "ran_out"],
    ["one 92 days long", c.game, { ...good, expiry: c.nowS + 92 * 86400 }, "too_long"],
    ["one whose signature is not its words'", c.game, { ...good, plot: "p3" }, "does_not_check_out"],
    ["one to come in, made into one to build", c.game, { ...mint(c.game, { may: "come_in" }), may: "build" }, "does_not_check_out"],
  ];
  for (const [what, sender, permit, why] of rows) {
    assert.equal(sp.judgePermit(c.noble, permit, { sender: sender.publicKeyHex, myDid: adaDid, nowS: c.nowS }), why, what);
    const n = c.lines.length;
    c.dms.received(c.dmFrom(sender, sp.permitNoteText(permit)));
    const fresh = c.lines.slice(n);
    assert.ok(fresh.some((l) => sp.PERMIT_RECEIVED_RE.test(l)), `${what}: received`);
    assert.deepEqual(fresh.filter((l) => sp.PERMIT_REFUSED_RE.test(l)).map((l) => l.match(sp.PERMIT_REFUSED_RE)[1]), [why], `${what}: refused as ${why}`);
    assert.ok(!fresh.some((l) => sp.PERMIT_OK_RE.test(l)), `${what}: never "checks out"`);
  }
  assert.equal(sp.judgePermit(c.noble, good, { sender: c.game.publicKeyHex.toUpperCase(), myDid: adaDid, nowS: c.nowS }), null, "the issuer compared as the game compares it, case aside");
  assert.equal(sp.judgePermit(c.noble, { ...good, expiry: c.nowS + 91 * 86400 }, { sender: c.game.publicKeyHex, myDid: adaDid, nowS: c.nowS }), "does_not_check_out", "a day past 90 is within the clock slack, so only its signature refuses it");
  // From someone who gave Ada no pass: a stranger's permit is not kept.
  const stranger = sp.deriveIdentity(c.noble, sp.masterSeedFrom(c.noble, "household stranger", "TestBotStranger"));
  const n = c.lines.length;
  c.dms.received(c.dmFrom(stranger, sp.permitNoteText(mint(stranger))));
  assert.deepEqual(c.lines.slice(n).filter((l) => sp.PERMIT_REFUSED_RE.test(l)).map((l) => l.match(sp.PERMIT_REFUSED_RE)[1]), ["not_a_friend"]);
  // A note that does not read: never shown, never held.
  c.dms.received(c.dmFrom(c.game, `${DM.CTL_PERMIT}{oops`));
  assert.equal(c.lines[c.lines.length - 1].match(sp.PERMIT_REFUSED_RE)[1], "unreadable");
  assert.deepEqual(c.dms.held(), [], "nothing held");
  // And the good one, after all that, is.
  c.dms.received(c.dmFrom(c.game, sp.permitNoteText(good)));
  assert.equal(c.dms.held().length, 1);
});

// What else arrives is read the way the apps read it. Red check run 2026-10-12, restored
// afterwards: an unfollow no longer dropping the pass it came with. FAILED at "an unfollow takes
// their pass with it": actual: '{"v":2,"serial":"0123456789abcdef...', expected: null.
test("a pass that does not check out, an unfollow, a stranger's request, my own copies", async () => {
  const c = await dmCast();
  const k12 = (id) => id.publicKeyHex.slice(0, 12);
  const moved = JSON.stringify({ ...JSON.parse(c.passFrom(c.game)), aud: "elsewhere.example" });
  c.dms.received(c.dmFrom(c.game, DM.CTL_FRIEND_CERT, moved));
  assert.equal(c.dms.passFrom(c.game.publicKeyHex), null, "a pass moved to another server address after signing is not kept");
  assert.ok(c.lines.some((l) => /dm: a friend pass from \w{12} did not check out/.test(l)));
  assert.ok(!c.lines.some((l) => sp.DM_PASS_RE.test(l)), "and never logged as a friend pass");
  c.dms.received(c.dmFrom(c.game, DM.CTL_FRIEND_CERT, c.passFrom(c.game)));
  c.dms.received(c.dmFrom(c.game, DM.CTL_UNFOLLOW));
  assert.equal(c.lines[c.lines.length - 1].match(sp.DM_UNFOLLOW_RE)[1], k12(c.game));
  assert.equal(c.dms.passFrom(c.game.publicKeyHex), null, "an unfollow takes their pass with it");
  // A request from Cy is logged, never answered.
  const sentBefore = c.sent.length;
  c.dms.received(c.dmFrom(c.cy, REACH.contactRequestText("TestBotCy", c.passFrom(c.cy))));
  assert.equal(c.lines[c.lines.length - 1].match(sp.DM_REQUEST_RE)[1], k12(c.cy));
  assert.equal(c.sent.length, sentBefore);
  // A DM sealed to someone else, or forged, or not a DM.
  c.dms.received({ type: "dm_new", id: 2, content: DM.sealV2(c.noble, c.cy.kyberPublicB64, DM.signedInner(c.game, { to: c.cy.publicKeyHex, ts: 1, text: "hi" })) });
  assert.match(c.lines[c.lines.length - 1], /dm: one did not open or check out/);
  const forged = { publicKeyHex: c.game.publicKeyHex, sign: c.cy.sign };
  c.dms.received(c.dmFrom(forged, DM.CTL_FOLLOW));
  assert.match(c.lines[c.lines.length - 1], /dm: one did not open or check out \(the sender's signature/);
  assert.ok(!c.dms.isFollower(c.game.publicKeyHex), "a forged follow counts for nothing");
  // My own copies (what I sent, back from my mailbox) change nothing and say nothing.
  const n = c.lines.length;
  const mine = DM.sealV2(c.noble, c.ada.kyberPublicB64, DM.signedInner(c.ada, { to: c.game.publicKeyHex, ts: 1, text: DM.CTL_FOLLOW }));
  assert.equal(c.dms.received({ type: "dm_new", id: 3, content: mine }), true);
  assert.equal(c.lines.length, n);
  assert.equal(c.dms.received({ type: "dm_put_ok", ref: "not-ours" }), false, "an answer to someone else's put is not ours");
  // A plain message is logged in short.
  c.dms.received(c.dmFrom(c.game, "hello Ada"));
  assert.equal(c.lines[c.lines.length - 1], `second-player: dm: message from ${k12(c.game)}: "hello Ada"`);
  // Nothing goes to someone with no checked key card here, and a sentence says so.
  const nobody = sp.deriveIdentity(c.noble, sp.masterSeedFrom(c.noble, "household nobody", "TestBotNobody"));
  assert.throws(() => c.dms.befriend(nobody.publicKeyHex), /no checked key card for/);
  assert.throws(() => c.dms.givePermit(nobody.publicKeyHex, "p1", 30), /no checked key card for/);
  const noServer = sp.makeDms({ noble: c.noble, identity: c.ada, name: "TestBotAda", serverDid: null, kyberOf: () => c.game.kyberPublicB64, send: () => {}, log: () => {} });
  assert.throws(() => noServer.givePermit(c.game.publicKeyHex, "p1", 30), /named no did:hum/);
  assert.throws(() => noServer.befriend(c.game.publicKeyHex), /named no did:hum/);
});

// The walker's whole key, which the rig hands the game's accept_request (plan section 6, step 3).
// Red check run 2026-10-12, restored afterwards: PUBLIC_KEY_RE loosened to /key:? ([0-9a-f]{16,})/.
// FAILED at the shortened line: it read 'key 8129780826a5bac6' out of "connecting to ... (key
// 8129780826a5bac6...)", expected: null.
test("the walker's public key line is read whole, and never from the shortened one", async () => {
  const noble = await sp.loadNoble();
  const ada = sp.deriveIdentity(noble, sp.masterSeedFrom(noble, "household ada", "TestBotAda"));
  assert.equal(`second-player: public key: ${ada.publicKeyHex}`.match(sp.PUBLIC_KEY_RE)[1], ada.publicKeyHex);
  assert.equal(`second-player: connecting to ws://localhost:3210/ws as "TestBotAda" (key ${ada.publicKeyHex.slice(0, 16)}...)`.match(sp.PUBLIC_KEY_RE), null);
  assert.equal(ada.publicKeyHex.length, 3904, "a Dilithium3 key, whole");
  assert.ok(sp.MEMBER_KEY_RULE.test(ada.publicKeyHex), "and a befriend or give-permit command takes it");
});

// ── Where it lives, and a meal (ship homes increment 6, 2026-10-12) ─────────────────────────────
// verify-copresence --starts has a walker join as a Cabin, ask where it lives, and eat at the mess
// hall (docs/design/ship-homes-increment-6-plan.md section 6, steps 3 and 7). Its messages are the
// contract's: the game_home wire of crates/humanity-ship/src/starts.rs, and the relay's take_meal
// (src/relay/handlers/ship_stores.rs, fleet_ledger.rs).

const STARTS_RS = fs.readFileSync(path.join(REPO, "crates", "humanity-ship", "src", "starts.rs"), "utf8");
const SHIP_STORES_RS = fs.readFileSync(path.join(REPO, "src", "relay", "handlers", "ship_stores.rs"), "utf8");
const MOVES_RS = fs.readFileSync(path.join(REPO, "crates", "humanity-ship", "src", "moves.rs"), "utf8");
// The standing eye height is the body's, in the core, since the crate split's rung 0 (2026-10-31).
const COMPONENTS_RS = fs.readFileSync(path.join(REPO, "crates", "humanity-core", "src", "ecs", "components.rs"), "utf8");
const FLEET_LEDGER_RS = fs.readFileSync(path.join(REPO, "src", "relay", "handlers", "fleet_ledger.rs"), "utf8");
/** A `pub const NAME: &str = "..."` of starts.rs. */
const startsConst = (name) => {
  const m = STARTS_RS.match(new RegExp(`pub const ${name}: &str = "([^"]+)";`));
  assert.ok(m, `starts.rs defines ${name}`);
  return m[1];
};

// The option, the three commands and the join's start. Red check run 2026-10-12, restored
// afterwards: the three tests below against second-player.js as it was before increment 6 (the
// tree's HEAD copy put in place). FAILED here at the first line: "Error: unknown option \"--start\"
// (try --help)"; the next test at "TypeError: sp.homeAnswerLines is not a function"; the meal test
// at "the walker's reach is the relay's" (actual: undefined, expected: 5).
test("--start, home, choose-home and take-meal parse, and the join carries the start", () => {
  assert.equal(sp.parseOptions(["--start", "cabin"]).start, "cabin");
  assert.equal(sp.parseOptions(["--start", " homestead "]).start, "homestead");
  assert.equal(sp.parseOptions([]).start, null, "none given: the relay's default");
  for (const bad of ["Cabin", "", "x".repeat(33), "cab in", "cabin;homestead"]) {
    assert.throws(() => sp.parseOptions(["--start", bad]), /--start must be a start id/, JSON.stringify(bad));
  }
  // The rule is the relay's (starts.rs `is_start_id`: 1 to 32 of a-z, 0-9, - and _).
  assert.match(STARTS_RS, /s\.len\(\) <= 32 && s\.bytes\(\)\.all\(\|b\| b\.is_ascii_lowercase\(\) \|\| b\.is_ascii_digit\(\) \|\| b == b'-' \|\| b == b'_'\)/);
  assert.ok(sp.START_ID_RULE.test("a-b_9") && !sp.START_ID_RULE.test("A") && !sp.START_ID_RULE.test("x".repeat(33)));

  // The join names the start as the game's does, and only when one was asked for.
  const ship = { id: "mothership-1", hash: "0123456789abcdef" };
  assert.equal(sp.joinMessage("TestBotWalker", {}, ship, null, "cabin").start, "cabin", "the join carries the start");
  assert.equal(sp.joinMessage("TestBotWalker", {}, ship, [53.5, 40.5], "cabin").home_spawn.length, 2, "beside its door");
  assert.equal("start" in sp.joinMessage("TestBotWalker", {}, ship, null), false, "none asked: no start field");
  assert.equal("start" in sp.joinMessage("TestBotWalker", {}, ship, null, ""), false);

  // Coming in as somebody who wakes after a death (2026-12-25), as the game's own join says it.
  assert.equal(sp.parseOptions(["--wake", "town-centre"]).wake, "town-centre");
  assert.throws(() => sp.parseOptions(["--wake", "Town Centre"]), /--wake must be/);
  assert.deepEqual(sp.joinMessage("TestBotWalker", {}, ship, null, null, "town-centre").wake, { place: "town-centre" });
  assert.equal("wake" in sp.joinMessage("TestBotWalker", {}, ship), false, "nobody died: no wake");

  // The commands.
  assert.deepEqual(sp.parseCommand("home"), { kind: "home" });
  assert.deepEqual(sp.parseCommand("  choose-home cabin  "), { kind: "choose-home", start: "cabin" });
  assert.deepEqual(sp.parseCommand("move-home r0-20-1"), { kind: "move-home", plot: "r0-20-1" });
  assert.deepEqual(sp.parseCommand("open-home everybody"), { kind: "open-home", who: "everybody" });
  assert.deepEqual(sp.parseCommand("copy-home r0-20-1"), { kind: "copy-home", plot: "r0-20-1" });
  assert.deepEqual(sp.parseCommand("take-meal"), { kind: "take-meal" });
  for (const [bad, why] of [
    ["home now", /home takes nothing/],
    ["choose-home", /choose-home wants/],
    ["choose-home Cabin", /choose-home wants/],
    ["choose-home cabin homestead", /choose-home wants/],
    ["move-home", /move-home wants/],
    ["move-home 3 Street 10", /move-home wants/],
    ["open-home", /open-home wants/],
    ["open-home anybody", /open-home wants "open-home <nobody\|friends\|everybody>"/],
    ["copy-home", /copy-home wants/],
    ["take-meal 2", /take-meal takes nothing/],
    ["eat", /unknown command .*home, choose-home, move-home, open-home, copy-home, take-meal or stop/],
  ]) {
    assert.throws(() => sp.parseCommand(bad), why, bad);
  }

  // The messages are the contract's (starts.rs HOME_REQUEST, CHOOSE_HOME; the answer HOME_ANSWER).
  assert.deepEqual(sp.homeRequestMessage(), { type: startsConst("HOME_REQUEST") });
  assert.match(fs.readFileSync(path.join(REPO, "data", "homes", "starts.ron"), "utf8"), new RegExp(`^\\s*default: "${sp.DEFAULT_START}"`, "m"));
  assert.deepEqual(sp.chooseHomeMessage("cabin"), { type: startsConst("CHOOSE_HOME"), start: "cabin" });
  assert.deepEqual(sp.moveHomeMessage("r0-20-1"), { type: startsConst("MOVE_HOME"), plot: "r0-20-1" });
  assert.deepEqual(sp.homeGuestsMessage("friends"), { type: startsConst("HOME_GUESTS"), who: "friends" });
  const relay = (file) => fs.readFileSync(path.join(REPO, "src", "relay", file), "utf8");
  const seal = fs.readFileSync(path.join(REPO, "crates", "humanity-protocol", "src", "home_seal.rs"), "utf8");
  assert.equal(sp.HOME_COPY, seal.match(/pub const PATH: &str = "([^"]+)"/)[1]);
  assert.equal(sp.TOKEN_HEADER, relay("files.rs").match(/pub const UPLOAD_TOKEN_HEADER: &str = "([^"]+)"/)[1]);
  assert.deepEqual('[1.00s] home copied: r0-20-1, 17102 bytes, 88 machines, name ""'.match(sp.HOME_COPIED_RE).slice(1), ["r0-20-1", "17102", "88", ""]);
  const guests = fs.readFileSync(path.join(REPO, "crates", "humanity-core", "src", "build_permission.rs"), "utf8");
  assert.deepEqual([...guests.matchAll(/HomeGuests::\w+ => "(\w+)"/g)].map((x) => x[1]), sp.GUESTS);
  const said = sp.homeAnswerLines({ type: sp.HOME_ANSWER, plot: { id: "r0-32-0", kind: "homestead" }, starts: [], guests: "everybody" });
  assert.equal(said[said.length - 1].match(sp.HOME_GUESTS_RE)[1], "everybody");
  assert.equal(sp.HOME_ANSWER, startsConst("HOME_ANSWER"));
  assert.match(sp.HELP, /--start ID[\s\S]*\n  home {2,}[\s\S]*choose-home <start>[\s\S]*move-home <plot>[\s\S]*open-home <who>[\s\S]*copy-home <plot>[\s\S]*take-meal/, "--help names the option and the commands");
});

// Each answer one line a rig can read. Red check run 2026-10-12, restored afterwards: freeList
// leaving out a start with none free (`&& s.free > 0`). FAILED at the full refusal's lines: actual
// [..., 'home: none; free homestead 4'], expected [..., 'home: none; free cabin 0, homestead 4'].
test("a game_home answer is logged in the lines a rig reads", () => {
  const offer = (id, offered, free) => ({ id, name: id[0].toUpperCase() + id.slice(1), sentence: `The ${id}.`, offered, ...(offered ? {} : { why_not: "Later." }), free });
  const offers = (cabin, homestead) => [offer("cabin", true, cabin), offer("apartment", false, 0), offer("homestead", true, homestead)];
  const answer = (fields) => ({ type: "game_home", plot: null, starts: [], ...fields });

  // Where it lives: the plan's own line (section 6, step 3).
  const held = sp.homeAnswerLines(answer({ plot: { id: "c1", kind: "cabin", start: "cabin" }, starts: offers(15, 12) }));
  assert.deepEqual(held, ["home: c1 cabin; free cabin 15, homestead 12"]);
  assert.deepEqual(held[0].match(sp.HOME_RE).slice(1), ["c1", "cabin", "cabin 15, homestead 12"]);
  const none = sp.homeAnswerLines(answer({ starts: offers(16, 12) }));
  assert.deepEqual(none, ["home: none; free cabin 16, homestead 12"]);
  assert.deepEqual(none[0].match(sp.HOME_RE).slice(1, 2), ["none"]);

  // A choice made, and each kind of refusal.
  const chose = sp.homeAnswerLines(answer({ plot: { id: "c2", kind: "cabin", start: "cabin" }, starts: offers(14, 12), chose: true }));
  assert.deepEqual(chose, ["home chosen: c2 cabin", "home: c2 cabin; free cabin 14, homestead 12"]);
  assert.deepEqual(chose[0].match(sp.HOME_CHOSEN_RE).slice(1), ["c2", "cabin"]);
  const full = sp.homeAnswerLines(answer({ starts: offers(0, 4), refused: "full", message: "No cabin is free on this ship right now. You can have a homestead instead." }));
  assert.deepEqual(full, ["home refused: full: No cabin is free on this ship right now. You can have a homestead instead.", "home: none; free cabin 0, homestead 4"]);
  assert.deepEqual(full[0].match(sp.HOME_REFUSED_RE).slice(1), ["full", "No cabin is free on this ship right now. You can have a homestead instead."]);
  assert.deepEqual(sp.homeAnswerLines(answer({ refused: "again", message: "The server is busy; try again in a moment." })), [
    "home refused: again: The server is busy; try again in a moment.",
  ]);
  assert.deepEqual(sp.homeAnswerLines({ type: "game_welcome", home_plot: null }), [], "another message is not an answer");
  assert.equal(sp.homeAnswerLines(answer({ starts: offers(1, 1) })).filter((l) => sp.HOME_CHOSEN_RE.test(l) || sp.HOME_REFUSED_RE.test(l)).length, 0, "a plain answer is neither chosen nor refused");

  // A move made.
  const moved = sp.homeAnswerLines(answer({ plot: { id: "r0-20-1", kind: "homestead", start: "homestead" }, starts: offers(14, 12), moved: true }));
  assert.equal(moved[0], "home moved: r0-20-1 homestead");
  assert.deepEqual(moved[0].match(sp.HOME_MOVED_RE).slice(1), ["r0-20-1", "homestead"]);

  // A guest's welcome: why it is a guest, and what is free.
  const guest = { type: "game_welcome", home_plot: null, home_full: "homestead", home_free: { cabin: 16, homestead: 0 } };
  assert.equal(sp.homePlotLine(guest), "home_plot null (no homestead is free on the ship: a guest in the Commons)");
  assert.match(sp.homePlotLine(guest), /^home_plot null /, "the line the rigs read for a guest");
  assert.equal(sp.homeFreeLine(guest), "home free: cabin 16, homestead 0");
  assert.equal(sp.homeFreeLine(guest).match(sp.HOME_FREE_RE)[1], "cabin 16, homestead 0");
  assert.equal(sp.homeFreeLine({ type: "game_welcome", home_plot: { id: "p1" }, home_free: { cabin: 1 } }), null, "a player with a home: no list");
  assert.equal(sp.homeFreeLine({ type: "game_welcome", home_plot: null }), null, "a relay from before increment 6");
  assert.equal(sp.homePlotLine({ type: "game_welcome", home_plot: null }), "home_plot null (the ship is full: a guest in the Commons)");
});

// The nearest store in the relay's reach. Red check run 2026-10-12, restored afterwards:
// nearestStore taking the first store in reach (`if (d <= reach && !best)`). FAILED at "the nearer
// of the two": actual [11, 4], expected [12, 3].
test("take-meal goes to the nearest food store in reach, and its answer is logged", () => {
  // The relay's reach rule (crates/humanity-ship/src/moves.rs `in_reach`, ship homes increment 7): its numbers.
  for (const [name, file, re] of [
    ["INTERACT_REACH_M", MOVES_RS, /pub const INTERACT_REACH_M: f32 = ([0-9.]+);/],
    ["STOREY_M", MOVES_RS, /pub const STOREY_M: f32 = ([0-9.]+);/],
    ["STOREY_BAND_BELOW_M", MOVES_RS, /pub const STOREY_BAND_BELOW_M: f32 = ([0-9.]+);/],
    ["EYE_HEIGHT_M", COMPONENTS_RS, /pub const EYE_HEIGHT_M: f64 = ([0-9.]+);/],
  ]) {
    const m = file.match(re);
    assert.ok(m, `the Rust source defines ${name}`);
    assert.equal(sp[name], Number(m[1]), `the walker's ${name} is the relay's`);
  }

  const welcome = {
    type: "game_welcome",
    player_id: 1,
    world_snapshot: [
      { entity_id: 1, entity_type: "player", position: [0, 1.7, 0] },
      { entity_id: 11, entity_type: "food_store", position: [4, 1.7, 0] },
      { entity_id: 12, entity_type: "food_store", position: [0, 1.7, 3] },
      { entity_id: 13, entity_type: "npc", position: [1, 1.7, 0] },
      { entity_id: 14, entity_type: "food_store" },
    ],
  };
  const stores = sp.foodStoresIn(welcome);
  assert.deepEqual(stores.map((s) => s.id), [11, 12], "the stores with a place, and nothing else");
  const near = sp.nearestStore(stores, [0, 1.7, 0]);
  assert.deepEqual([near.id, near.distance], [12, 3], "the nearer of the two");
  assert.equal(sp.nearestStore(stores, [0, 1.7, -6]), null, "none within 5 m: nothing is sent");
  assert.equal(sp.nearestStore(stores, [9, 1.7, 0]).id, 11, "exactly 5 m is in reach");
  // A store one storey up, right over the walker and inside 5 m, is not on its floor (ship homes
  // increment 7). Red run 2026-10-20 with `onMyStorey` answering true: "a store one storey up" (the
  // store, id 16, came back instead of null).
  const upstairs = [{ id: 16, position: [0, 4.0, 1] }];
  assert.equal(sp.nearestStore(upstairs, [0, 1.7, 0]), null, "a store one storey up");
  assert.equal(sp.nearestStore(upstairs, [0, 4.7, 0]).id, 16, "upstairs, on its floor");
  assert.ok(sp.onMyStorey(1.7, 1.0) && !sp.onMyStorey(1.7, 4.0) && !sp.onMyStorey(4.7, 1.0), "the storey rule");
  assert.ok(sp.isFoodStore({ entity_id: 15, entity_type: "food_store", position: [1, 2, 3] }), "a store coming into view counts");

  // The message the relay's interact handler takes a meal by.
  assert.deepEqual(sp.takeMealMessage(12), { type: "game_interact", entity_id: 12, action: "take_meal" });
  assert.match(SHIP_STORES_RS, /"action": "take_meal", "success": true/, "the relay answers a take_meal by its action");
  assert.match(FLEET_LEDGER_RS, /reply\["meal_item"\] = serde_json::json!\(item\)/, "and names the meal's item");

  // Its answers.
  const taken = sp.mealLine({ type: "game_interact_result", entity_id: 12, action: "take_meal", success: true, meals_left: null, supply: "unlimited", meal_item: "ration_basic_0" });
  assert.equal(taken, "meal taken: ration_basic_0");
  assert.equal(taken.match(sp.MEAL_TAKEN_RE)[1], "ration_basic_0");
  const notYet = sp.mealLine({ type: "game_interact_result", entity_id: 12, action: "take_meal", success: false, error: "not_yet", next_meal_in_s: 28799.2 });
  assert.equal(notYet, "meal refused: not_yet (the next in 28800 game s)");
  assert.equal(notYet.match(sp.MEAL_REFUSED_RE)[1], "not_yet");
  assert.equal(sp.mealLine({ type: "game_interact_result", action: "take_meal", success: false, error: "too_far", distance: 7 }), "meal refused: too_far");
  assert.equal(sp.mealLine({ type: "game_interact_result", action: "inspect", success: true }), null, "another interaction is not a meal");
  assert.equal("meal refused: none_in_reach (no food store within 5 m)".match(sp.MEAL_REFUSED_RE)[1], "none_in_reach");
});
