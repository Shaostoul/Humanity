// The co-presence judge (scripts/lib/copresence-judge.js), fed made-up
// samples. Pure node, no game, no relay: runs in `just rig-tests`.
//
// A judge that cannot fail proves nothing, so most of this file is samples
// that MUST fail: round one's stop-go drawing, a figure that never appears,
// one that steps back, snaps, drifts off its line, stops short, or walks
// outside the camera's view. Each is built from the same smooth walk with one
// thing broken, so each failure is that thing and nothing else.
//
// The smooth walk is what src/net/sync.rs draws for scripts/second-player.js
// --path line: an approach from the relay's spawn point to the start of the
// line (at least walking speed, at most 4 s, as makeWalk does), then the line
// at walking speed, drawn 150 ms behind (INTERP_DELAY_S), sampled on frames
// whose times vary the way a background game's do.
//
// TWO SHIPS. The walk and --plots are staged on the generated ring (scripts/lib/copresence-stage.js, tested
// in copresence-stage.test.js on what the game reports of it). The samples here are made up, and the
// routing tests walk a ship on one level whose every number was worked out by hand: the seed ship's
// own report, kept as fixtures/door-points-seed-ship.json when that ship went on the operator's yes of
// 2026-12-18 ("Yes, delete them"). What only the ring has (levels under the deck, a tube a body barely
// fits, a wide opening with a wall in its middle) is tested on the ring's report, at the end. The seed
// acre itself is frozen in fixtures/seed-world.json (the furniture round the parked --household walk).

const { test } = require("node:test");
const assert = require("node:assert");
const { judgeCopresence, LIMITS, figurePixels, isFigureTeal, FIGURE_MIN_PX } = require("../lib/copresence-judge.js");

const SPEED = 1.4; // second-player.js's walking pace, m/s
const SPAWN = [0, 1, 0]; // where the relay puts a new player (handle_game_join)
const A = [27, 1.7, 14]; // the line it walks: 6 m along +X ...
const B = [33, 1.7, 14];
const L = 6;
const CAM = [30, 1.7, 20, 0, -0.05]; // ... 6 m in front of a camera facing -Z (yaw 0)
const WALKER = { id: 2, name: "TestBotCrosser" };
const APPEAR_S = 1.0; // the figure first appears this far into the recording
const DELAY_S = 0.15; // drawn this far behind (sync.rs INTERP_DELAY_S)
const RECORD_S = 16;
const EPOCH0 = 1_790_000_000_000; // the computer's clock when the recording began, ms

/** A seeded random number generator, so every run is identical. */
function rng(seed) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 4294967296;
  };
}

/** Frame times for `seconds`: each 20 to 45 ms, with a 120 ms hitch now and
 *  then, the way a background game's frames really go. */
function frameTimes(seconds, seed = 7) {
  const r = rng(seed);
  const out = [];
  for (let t = 0; t < seconds; ) {
    const dt = r() < 0.03 ? 0.12 : 0.02 + 0.025 * r();
    t += dt;
    out.push(t);
  }
  return out;
}

const lerp = (a, b, x) => a.map((v, i) => v + (b[i] - v) * x);
const GAP = Math.hypot(A[0] - SPAWN[0], A[1] - SPAWN[1], A[2] - SPAWN[2]);
const APPROACH_SPEED = Math.max(SPEED, GAP / 4);
const APPROACH_S = GAP / APPROACH_SPEED;

/** Where the walker really is `tau` seconds after it started: the approach,
 *  then back and forth along the line (second-player.js makeWalk + pathPoint). */
function walkerAt(tau) {
  if (tau <= 0) return SPAWN.slice();
  if (tau < APPROACH_S) return lerp(SPAWN, A, tau / APPROACH_S);
  const s = SPEED * (tau - APPROACH_S);
  const w = s % (2 * L);
  const u = w <= L ? w : 2 * L - w;
  return [A[0] + u, A[1], A[2]];
}

/** Recorder frames, with the walker drawn at `drawnAt(t)` (null = not drawn
 *  that frame). */
function framesFrom(times, drawnAt, { cam = CAM, id = WALKER.id, name = WALKER.name } = {}) {
  return times.map((t) => {
    const pos = drawnAt(t);
    return {
      t,
      epoch_ms: EPOCH0 + t * 1000,
      cam,
      players: pos ? [{ id, name, pos, phase: "Interpolating" }] : [],
    };
  });
}

/** The smooth drawing: the true walk, 150 ms behind. */
const smooth = (t) => (t < APPEAR_S ? null : walkerAt(t - APPEAR_S - DELAY_S));

/** When the walker reached the line (A), by the computer's clock. */
const ON_LINE_EPOCH_MS = EPOCH0 + (APPEAR_S + APPROACH_S) * 1000;

const judge = (frames, extra = {}) =>
  judgeCopresence({ frames, walker: WALKER, line: { start: A, end: B }, speed: SPEED, onLineEpochMs: ON_LINE_EPOCH_MS, ...extra });
const check = (r, id) => r.checks.find((c) => c.id === id) || { ok: undefined, detail: `(no ${id} check)` };
const explain = (r) => r.checks.map((c) => `${c.ok ? "PASS" : "FAIL"} ${c.id}: ${c.detail}`).join("\n");

test("a smooth walk past the camera passes every check", () => {
  const r = judge(framesFrom(frameTimes(RECORD_S), smooth));
  assert.ok(r.pass, explain(r));
  for (const id of ["seen", "only_the_walker", "walked_the_line", "seen_every_frame", "enough_frames", "never_backwards", "steady_speed", "no_jump", "on_the_line", "in_view", "on_time"]) {
    assert.equal(check(r, id).ok, true, `${id}: ${check(r, id).detail}`);
  }
  // Exactly the walker's speed, every frame, however unevenly the frames came.
  assert.ok(Math.abs(r.stats.speed.min - SPEED) < 1e-6 && Math.abs(r.stats.speed.max - SPEED) < 1e-6, explain(r));
  assert.ok(r.stats.pairs >= 80, `pairs judged: ${r.stats.pairs}`);
});

test("a figure whose speed wobbles inside what sync.rs promises (4%) passes", () => {
  // The drawing easing toward a learned clock difference runs a few percent
  // fast or slow for a while (sync.rs STEADY_BAND). Model it as the drawn
  // moment running 4% fast, then 4% slow, alternating every second.
  const warp = (t) => {
    let w = APPEAR_S;
    for (let s = APPEAR_S; s < t; s += 0.001) w += 0.001 * (Math.floor(s) % 2 ? 1.04 : 0.96);
    return w;
  };
  const r = judge(framesFrom(frameTimes(RECORD_S), (t) => (t < APPEAR_S ? null : walkerAt(warp(t) - APPEAR_S - DELAY_S))));
  assert.ok(r.pass, explain(r));
});

test("round one's stop-go (a 50 ms ease to each 15 Hz update, then holding) FAILS on speed", () => {
  // src/net/sync.rs before 2026-10-02: each update that arrived walked the
  // figure to its position over 50 ms on an ease-in-ease-out curve, and the
  // figure then stood still until the next one.
  const updates = [];
  for (let k = 0; k * (1 / 15) < RECORD_S; k++) {
    const sent = APPEAR_S + k / 15;
    updates.push({ arrival: sent + 0.004, pos: walkerAt(k / 15) });
  }
  let next = 0;
  let from = null;
  let to = null;
  let easeStart = 0;
  let drawn = null;
  const times = frameTimes(RECORD_S);
  const frames = framesFrom(times, (t) => {
    while (next < updates.length && updates[next].arrival <= t) {
      from = drawn || updates[next].pos;
      to = updates[next].pos;
      easeStart = t;
      next++;
    }
    if (!to) return null;
    const x = Math.min(1, (t - easeStart) / 0.05);
    drawn = lerp(from, to, x * x * (3 - 2 * x));
    return drawn;
  });
  const r = judge(frames);
  assert.equal(r.pass, false, "the stop-go pattern must fail");
  // It fails on SPEED, on the line it really walked, not on a geometry miss.
  assert.equal(check(r, "seen").ok, true, explain(r));
  assert.equal(check(r, "walked_the_line").ok, true, explain(r));
  assert.equal(check(r, "steady_speed").ok, false, explain(r));
  assert.ok(r.stats.speed.min < 0.5 * SPEED, `its holding frames read near 0 m/s: min ${r.stats.speed.min}`);
});

test("a figure that never appears FAILS", () => {
  const r = judge(framesFrom(frameTimes(RECORD_S), () => null));
  assert.equal(r.pass, false);
  assert.equal(check(r, "seen").ok, false, explain(r));
  assert.match(check(r, "seen").detail, /never drawn/);
});

test("somebody else walking the same line is not the walker: FAILS", () => {
  const r = judge(framesFrom(frameTimes(RECORD_S), smooth, { id: 5, name: "Player 5" }));
  assert.equal(r.pass, false);
  assert.equal(check(r, "seen").ok, false, explain(r));
  assert.match(check(r, "seen").detail, /Player 5 \(id 5\)/);
});

test("one frame drawn back along the line FAILS", () => {
  const times = frameTimes(RECORD_S);
  const mid = APPEAR_S + DELAY_S + APPROACH_S + 2; // two seconds into the line
  const k = times.findIndex((t) => t > mid);
  const r = judge(framesFrom(times, (t) => {
    const p = smooth(t);
    return p && t === times[k] ? [p[0] - 0.12, p[1], p[2]] : p;
  }));
  assert.equal(r.pass, false);
  assert.equal(check(r, "never_backwards").ok, false, explain(r));
});

test("a snap forward in one frame FAILS as a jump", () => {
  const mid = APPEAR_S + DELAY_S + APPROACH_S + 1.5;
  const r = judge(framesFrom(frameTimes(RECORD_S), (t) => {
    const p = smooth(t);
    return p && t > mid ? [p[0] + 0.8, p[1], p[2]] : p;
  }));
  assert.equal(r.pass, false);
  assert.equal(check(r, "no_jump").ok, false, explain(r));
});

test("drifting off the line it walked FAILS, even at the right speed", () => {
  // 0.3 m/s sideways on top of the walk: 2% faster overall, inside the speed
  // band, so only the line check can catch it.
  const start = APPEAR_S + DELAY_S + APPROACH_S;
  const r = judge(framesFrom(frameTimes(RECORD_S), (t) => {
    const p = smooth(t);
    return p && t > start ? [p[0], p[1], p[2] + 0.3 * (t - start)] : p;
  }));
  assert.equal(r.pass, false);
  assert.equal(check(r, "steady_speed").ok, true, explain(r));
  assert.equal(check(r, "on_the_line").ok, false, explain(r));
});

test("stopping halfway along the line FAILS: the pass never ends", () => {
  const r = judge(framesFrom(frameTimes(RECORD_S), (t) => {
    const p = smooth(t);
    return p && p[0] > A[0] + 3 ? [A[0] + 3, A[1], A[2]] : p;
  }));
  assert.equal(r.pass, false);
  assert.equal(check(r, "walked_the_line").ok, false, explain(r));
  assert.match(check(r, "walked_the_line").detail, /never got within/);
});

test("a walk the camera is not facing FAILS the view check", () => {
  const away = [CAM[0], CAM[1], CAM[2], Math.PI, CAM[4]]; // yaw pi looks +Z, away from the line
  const r = judge(framesFrom(frameTimes(RECORD_S), smooth, { cam: away }));
  assert.equal(r.pass, false);
  assert.equal(check(r, "in_view").ok, false, explain(r));
});

test("speeds come from the RECORDED frame times, not an assumed 1/60", () => {
  // The same smooth samples, relabelled as if every frame were 1/60 s: the
  // distances no longer match the times, so a judge that used the recorded
  // times passes the first and fails the second. (A judge that assumed 1/60
  // would do the opposite on a real, uneven run.)
  const frames = framesFrom(frameTimes(RECORD_S), smooth);
  assert.ok(judge(frames).pass);
  const relabelled = frames.map((fr, i) => ({ ...fr, t: (i + 1) / 60 }));
  const r = judge(relabelled);
  assert.equal(check(r, "steady_speed").ok, false, explain(r));
});

// ── Visible in the picture, not just drawn ───────────────────────────────────
// A grey room with the teal body the game draws (lib.rs: [0.15, 0.75, 0.85],
// measured lit at (80, 193, 204)), 40 x 150 px, under a nameplate at (200, 90).
function picture({ cover = false, figureAt = 180 } = {}) {
  const width = 400;
  const height = 400;
  const rgba = new Uint8Array(width * height * 4);
  const paint = (x0, y0, x1, y1, c) => {
    for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) rgba.set([...c, 255], (y * width + x) * 4);
  };
  paint(0, 0, width, height, [181, 186, 192]); // floor
  paint(0, 0, width, 80, [61, 72, 87]); // wall
  paint(figureAt, 100, figureAt + 40, 250, [80, 193, 204]); // the body
  if (cover) paint(120, 60, 300, 300, [12, 12, 14]); // a window drawn over it
  return { width, height, rgba };
}

test("a teal figure under its nameplate counts as visible", () => {
  const f = figurePixels(picture(), [200, 90]);
  assert.equal(f.count, 40 * 150);
  assert.ok(f.count >= FIGURE_MIN_PX);
  assert.ok(Math.abs(f.centroid[0] - 199.5) < 1e-9, `centre x ${f.centroid[0]}`);
});

test("the same figure with a window drawn over it FAILS: nothing teal shows", () => {
  const f = figurePixels(picture({ cover: true }), [200, 90]);
  assert.equal(f.count, 0);
  assert.ok(f.count < FIGURE_MIN_PX);
});

test("teal far from where the nameplate is does not count for it", () => {
  const f = figurePixels(picture({ figureAt: 360 }), [100, 90]);
  assert.equal(f.count, 0, "the box is 150 px either side of the nameplate");
  assert.equal(figurePixels(picture({ figureAt: 360 })).count, 40 * 150, "without a nameplate the whole picture is counted");
});

// Since character animation rung 1 (2026-11-08) the other player is a skinned, clothed body: the
// rig's walker wears teal skin and hair (verify-copresence.js WALKER_LOOK), so only its face, arms,
// hands and hair are teal (1,154 and 1,184 px in the run of 2026-11-15). A clothed figure: a 24 x 28
// px teal head and hair, two 8 x 40 px teal arms, a blue shirt and dark jeans; and the same figure in
// its natural look, the walker's own skin and hair, which is how the check read 0 that morning.
function clothed({ skin = [80, 193, 204] } = {}) {
  const width = 400;
  const height = 400;
  const rgba = new Uint8Array(width * height * 4);
  const paint = (x0, y0, x1, y1, c) => {
    for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) rgba.set([...c, 255], (y * width + x) * 4);
  };
  paint(0, 0, width, height, [181, 186, 192]); // floor
  paint(188, 100, 212, 128, skin); // head and hair
  paint(184, 128, 216, 190, [40, 60, 120]); // shirt
  paint(176, 130, 184, 170, skin); // left arm
  paint(216, 130, 224, 170, skin); // right arm
  paint(186, 190, 214, 260, [30, 35, 60]); // jeans
  return { width, height, rgba };
}

test("a clothed body counts by its teal face, arms and hair; in its natural look it reads nothing", () => {
  const f = figurePixels(clothed(), [200, 90]);
  assert.equal(f.count, 24 * 28 + 2 * 8 * 40);
  assert.ok(f.count >= FIGURE_MIN_PX, `${f.count} teal px against at least ${FIGURE_MIN_PX}`);
  const natural = figurePixels(clothed({ skin: [184, 134, 107] }), [200, 90]);
  assert.equal(natural.count, 0, "the walker's natural skin is not teal: without WALKER_LOOK the check fails");
  assert.ok(natural.count < FIGURE_MIN_PX);
});

// THE NAME IS THE PICTURE'S OWN (2026-11-21). A window capture waits for 16 settled frames, 1 to 3
// s on a busy machine, so a name asked before the capture (and, until that day, again after it) is
// about other frames: on the walker-first meeting of runs 20261121-230950 and -232752 the walk
// turned at its line's end inside the capture, both names stood on one side of the figure, and the
// box between them read 29 and 0 teal px of a figure in plain view (827 and 824 px in the picture).
// The box now stands under where the picture's own frame drew the name (the screenshot request's
// find, src/engine/capture_find.rs): figurePixels takes that one name. Scaled to this 400 px
// picture: the names asked before and after at 390 and 375 (both past the figure, the walk having
// turned), the figure at 180..220, its name in the picture at 200.
test("the box stands under the picture's own nameplate; a name from another frame misses the figure", () => {
  assert.equal(figurePixels(picture(), [390, 90]).count, 0, "the name asked before the capture: 190 px off, missed");
  assert.equal(figurePixels(picture(), [375, 90]).count, 0, "the name asked after it: missed too");
  assert.equal(figurePixels(picture(), [200, 90]).count, 40 * 150, "the picture's own name: the box holds the figure");
  assert.equal(figurePixels(picture({ cover: true }), [200, 90]).count, 0, "a window over it still reads nothing");
});

test("the room itself is not teal", () => {
  assert.equal(isFigureTeal(181, 186, 192), false, "floor");
  assert.equal(isFigureTeal(61, 72, 87), false, "wall");
  assert.equal(isFigureTeal(80, 193, 204), true, "the body, lit");
  assert.equal(isFigureTeal(40, 100, 108), true, "the body in a dimmer light");
});

test("the limits say what the rig was promised", () => {
  // The band is the one documented in the judge; a change to it should be a
  // deliberate edit here too.
  assert.equal(LIMITS.SPEED_BAND, 0.1);
  assert.ok(LIMITS.LINE_TOL_M < LIMITS.WINDOW_TOL_M);
  assert.ok(LIMITS.START_MARGIN_M + LIMITS.END_MARGIN_M < L);
});

// ── The critic's four (2026-10-03): each check below had never been seen to
// fail, or did not exist. Each test breaks one thing and expects exactly that
// check to fail.

test("a second, frozen figure (a ghost, or the game drawing itself) fails only_the_walker", () => {
  const frames = framesFrom(frameTimes(RECORD_S), smooth).map((fr) => ({
    ...fr,
    players: [...fr.players, { id: 1, name: "Wanderer", pos: SPAWN.slice(), phase: "Holding" }],
  }));
  const r = judge(frames);
  assert.equal(check(r, "only_the_walker").ok, false, explain(r));
  assert.match(check(r, "only_the_walker").detail, /Wanderer/);
  assert.deepEqual(r.checks.filter((c) => !c.ok).map((c) => c.id), ["only_the_walker"], explain(r));
});

test("a figure that blinks out for three frames mid-pass fails seen_every_frame", () => {
  const times = frameTimes(RECORD_S);
  const mid = times.findIndex((t) => t > APPEAR_S + APPROACH_S + 2.5);
  const blank = new Set([mid, mid + 1, mid + 2]);
  const frames = framesFrom(times, smooth).map((fr, i) => (blank.has(i) ? { ...fr, players: [] } : fr));
  const r = judge(frames);
  assert.equal(check(r, "seen_every_frame").ok, false, explain(r));
  assert.match(check(r, "seen_every_frame").detail, /missing on 3 frame/);
});

test("too few frames in the pass fails enough_frames", () => {
  // Frames 0.25 s apart: the 4.5 m pass holds about 13 pairs, under MIN_PAIRS.
  const times = [];
  for (let t = 0.25; t < RECORD_S; t += 0.25) times.push(t);
  const r = judge(framesFrom(times, smooth));
  assert.equal(check(r, "enough_frames").ok, false, explain(r));
  assert.ok(r.stats.pairs < LIMITS.MIN_PAIRS, `pairs: ${r.stats.pairs}`);
});

test("a frame clock that does not move forward fails enough_frames", () => {
  const times = frameTimes(RECORD_S);
  const mid = times.findIndex((t) => t > APPEAR_S + APPROACH_S + 2.5);
  // One frame stamped with the time of the frame before it.
  const frames = framesFrom(times, smooth).map((fr, i, all) => (i === mid ? { ...fr, t: all[i - 1].t } : fr));
  const r = judge(frames);
  assert.equal(check(r, "enough_frames").ok, false, explain(r));
  assert.match(check(r, "enough_frames").detail, /did not move forward/);
});

test("a figure drawn a second late on the right line at the right speed fails on_time, and only it", () => {
  const late = (t) => (t < APPEAR_S ? null : walkerAt(t - APPEAR_S - 1.0));
  const r = judge(framesFrom(frameTimes(RECORD_S), late));
  assert.equal(check(r, "on_time").ok, false, explain(r));
  assert.deepEqual(r.checks.filter((c) => !c.ok).map((c) => c.id), ["on_time"], explain(r));
  // And the smooth walk's lag is the 150 ms drawing delay, at a walk.
  const ok = judge(framesFrom(frameTimes(RECORD_S), smooth));
  assert.ok(Math.abs(ok.stats.lag_m.min - DELAY_S * SPEED) < 1e-6 && Math.abs(ok.stats.lag_m.max - DELAY_S * SPEED) < 1e-6, explain(ok));
});

test("a game clock running 30% slow fools every frame-clock check; only on_time sees it", () => {
  // The game's frame clock is the code under test: if it ran slow, net::sync
  // would draw the walker slowly AND the recorder would stamp the frames on
  // the same slow clock, so speed measured on that clock still reads exactly
  // walking pace. Only the computer's own clock (epoch_ms, untouched here)
  // shows the figure falling further and further behind the real walker.
  const SLOW = 0.7;
  const frames = frameTimes(RECORD_S).map((t) => {
    const pos = t < APPEAR_S ? null : walkerAt(SLOW * (t - APPEAR_S) - DELAY_S);
    return { t: SLOW * t, epoch_ms: EPOCH0 + t * 1000, cam: CAM, players: pos ? [{ ...WALKER, pos, phase: "Interpolating" }] : [] };
  });
  const r = judge(frames);
  assert.deepEqual(r.checks.filter((c) => !c.ok).map((c) => c.id), ["on_time"], explain(r));
});

test("without the walker's timing, on_time fails rather than passing unchecked", () => {
  const r = judge(framesFrom(frameTimes(RECORD_S), smooth), { onLineEpochMs: undefined });
  assert.equal(check(r, "on_time").ok, false, explain(r));
  const old = framesFrom(frameTimes(RECORD_S), smooth).map(({ epoch_ms, ...fr }) => fr);
  assert.equal(check(judge(old), "on_time").ok, false);
});

// ── Homes on plots (increment 1b, `verify-copresence --plots`) ─────────────
//
// The plot checks judge where things are, not how they move: the two players
// hold different plots by the order they joined, the game's camera is inside
// the plot the game should hold, and every position the game drew for the
// walker is inside the walker's plot. The shapes below are the shipped
// layout (docs/design/ship-homes-and-logistics.md section 2.4). A homestead plot is 6 m tall
// since ship homes increment 7 (two 3 m storeys).

const { judgePlots, forwardLegStart, readShipPlots, inPlot } = require("../lib/copresence-judge.js");
const PLOTS = [
  { id: "p1", kind: "homestead", origin: [0, 0, 0], size: [55, 6, 89] },
  { id: "p2", kind: "homestead", origin: [0, 0, 99], size: [55, 6, 89] },
];
const P1_SPAWN = [53.5, 1.7, 40.5];
const P2_SPAWN = [53.5, 1.7, 139.5];
/** The walker walking its line in its own plot, from its spawn along +Z. */
const walkInPlot = (spawn) => framesFrom(frameTimes(RECORD_S), (t) => (t < APPEAR_S ? null : [spawn[0], spawn[1], spawn[2] + Math.min(8, SPEED * (t - APPEAR_S))]));
/** The home's own things as the recorder reports them, for a home on the
 *  plot at z offset `dz`: the shipped home's numbers (the hologram hangs half
 *  a metre outside the west wall; three animals by the grain field; plants by
 *  the irrigation and the composter). */
const thingsAt = (dz) => ({
  respawn: [53.5, 1.7, 40.5 + dz],
  hologram: [-0.5, 1, 2.5 + dz],
  animals: [[9, 0, 78 + dz], [9, 0, 78 + dz], [15, 0, 78 + dz]],
  plants: [[30, 0, 60 + dz], [12, 0, 20 + dz]],
});
const plotsRun = (extra = {}) =>
  judgePlots({ order: "walker-first", plots: PLOTS, gamePlot: "p2", walkerPlot: "p1", camera: P2_SPAWN, homeThings: thingsAt(99), frames: walkInPlot(P1_SPAWN), walker: WALKER, ...extra });

test("plots: each holds its own by the join order, the camera and the walker inside theirs, passes", () => {
  const r = plotsRun();
  assert.ok(r.pass, explain(r));
  assert.deepEqual(r.checks.map((c) => c.id), ["plot_ids_differ", "plots_by_join_order", "camera_in_p2", "home_things_on_its_plot", "walker_drawn_in_its_plot"]);
  // The ring's report has its parks among its plots, and they are nobody's home: who holds which is
  // counted among the kind a newcomer is given, whatever stands before or between them.
  const parks = [{ id: "park-r23", kind: "park", origin: [-400, 0, 0], size: [70, 6, 27] }, PLOTS[0], { id: "park-r31", kind: "park", origin: [-300, 0, 0], size: [70, 6, 27] }, PLOTS[1]];
  assert.ok(plotsRun({ plots: parks, homeKind: "homestead" }).pass, explain(plotsRun({ plots: parks, homeKind: "homestead" })));
  const none = plotsRun({ plots: parks, homeKind: "cabin" });
  assert.deepEqual(none.checks.map((c) => [c.id, c.ok]), [["plots_known", false]], "no plot of the kind a newcomer is given: nothing to judge by, a failure");
  // A home's number says which is given out first, wherever it stands in the list (2027-01-01: seen red with the list's order, "the
  // game should hold p1 and holds p2").
  const numbered = [{ ...PLOTS[1], number: 2 }, { ...PLOTS[0], number: 1 }];
  assert.ok(plotsRun({ plots: numbered }).pass, explain(plotsRun({ plots: numbered })));
  // The other order swaps who should hold what.
  const g = judgePlots({ order: "game-first", plots: PLOTS, gamePlot: "p1", walkerPlot: "p2", camera: P1_SPAWN, homeThings: thingsAt(0), frames: walkInPlot(P2_SPAWN), walker: WALKER });
  assert.ok(g.pass, explain(g));
  assert.equal(g.checks[2].id, "camera_in_p1");
});

// The red run the design asks for: a build without 1b hands out no plots, so
// the game's home and camera stay on p1 while it should be on p2.
test("plots: the 1a shape (no plots handed out, the game still at p1) FAILS camera_in_p2", () => {
  const r = plotsRun({ gamePlot: "p1", walkerPlot: null, camera: P1_SPAWN });
  const failed = r.checks.filter((c) => !c.ok).map((c) => c.id);
  assert.ok(failed.includes("camera_in_p2"), explain(r));
  assert.ok(failed.includes("plot_ids_differ") && failed.includes("plots_by_join_order"), explain(r));
  assert.match(r.checks.find((c) => c.id === "camera_in_p2").detail, /OUTSIDE p2 \(x 0\.\.55, y 0\.\.6, z 99\.\.188\)/);
});

// The shape the first 1b build left (the critic's findings 1 and 3): the home
// and the camera moved to p2, but the Respawn point, the farm animals, the
// plants and the hologram stayed on p1, somebody else's.
// Seen red 2026-10-03: with the check made to pass anything, this test failed
// "home_things_on_its_plot should fail".
test("plots: the home's own things left on p1 while the home moved to p2 FAIL home_things_on_its_plot", () => {
  const r = plotsRun({ homeThings: thingsAt(0) });
  const c = r.checks.find((x) => x.id === "home_things_on_its_plot");
  assert.equal(c.ok, false, "home_things_on_its_plot should fail");
  assert.match(c.detail, /^7 of 7 of the home's things are not on p2: the Respawn point at \(53\.5, 1\.7, 40\.5\) by p1/);
  // Only the Respawn point left behind is enough to fail.
  const one = thingsAt(99);
  one.respawn = P1_SPAWN;
  assert.equal(plotsRun({ homeThings: one }).checks.find((x) => x.id === "home_things_on_its_plot").ok, false);
  // A build that reports none, or reports no animals and no plants, checks nothing: no pass.
  assert.equal(plotsRun({ homeThings: null }).pass, false);
  assert.equal(plotsRun({ homeThings: { ...thingsAt(99), animals: [], plants: [] } }).pass, false);
});

// What the home comes with must be there to judge (starts.ron `home_content`): the ring's homestead
// comes with its hens and decorates with no plants (2026-12-18), so its plants are not asked for and
// its hens are. Seen red 2026-12-23 with the clause gone (`without = []`): "a home that comes with
// animals and reports none fails".
test("plots: a home is asked for what it comes with, and for nothing it does not", () => {
  const ring = { animals: true, plants: false };
  const of = (homeThings, carries) => plotsRun({ homeThings, carries }).checks.find((x) => x.id === "home_things_on_its_plot");
  assert.equal(of({ ...thingsAt(99), plants: [] }, ring).ok, true, "no plants, in a home that comes with none");
  const c = of({ ...thingsAt(99), animals: [] }, ring);
  assert.equal(c.ok, false, "a home that comes with animals and reports none fails");
  assert.match(c.detail, /comes with animals: they are not there to be judged/);
  // The bug this rig's re-staging found: the hens left on the default plot when the server gave another.
  assert.equal(of({ ...thingsAt(99), plants: [], animals: thingsAt(0).animals }, ring).ok, false, "hens left on somebody else's plot fail");
  // A run that recorded nothing of it is asked for both, as every run was.
  assert.equal(of({ ...thingsAt(99), plants: [] }, null).ok, false);
});

test("plots: two players handed the same plot FAIL plot_ids_differ", () => {
  const r = plotsRun({ gamePlot: "p1", walkerPlot: "p1" });
  assert.equal(r.checks.find((c) => c.id === "plot_ids_differ").ok, false, explain(r));
});

test("plots: the walker drawn outside its plot, even for one frame, FAILS", () => {
  const frames = walkInPlot(P1_SPAWN);
  frames[Math.floor(frames.length / 2)].players = [{ ...WALKER, pos: [53.5, 1.7, 95], phase: "Extrapolating" }];
  const r = plotsRun({ frames });
  const c = r.checks.find((x) => x.id === "walker_drawn_in_its_plot");
  assert.equal(c.ok, false, explain(r));
  assert.match(c.detail, /^1 of \d+ drawn positions OUTSIDE p1/);
  // ...and a walker never drawn at all is no pass either.
  assert.equal(plotsRun({ frames: walkInPlot(P1_SPAWN).map((fr) => ({ ...fr, players: [] })) }).pass, false);
});

test("plots: unknown plots fail rather than pass unchecked", () => {
  assert.equal(plotsRun({ plots: [] }).pass, false);
});

// The reader the parked --starts judge still uses, on made-up text in the ship file's shape: each plot's id, kind, box, in order, the door
// block between them skipped, nothing past default_plot.
test("plots: readShipPlots reads each plot's id, kind and box from text in the ship file's shape", () => {
  const text = `(
    zones: [(id: "commons", origin: (0.0, 0.0, 0.0))],
    plots: [
        (
            id: "p1",
            kind: "homestead",
            origin: (0.0, 0.0, 0.0),
            size: (55.0, 6.0, 89.0),
            door: (zone: "commons", lat: 40.0, width: 3.0),
        ),
        (id: "c1", kind: "cabin", origin: (80.5, 0.0, 88.0), size: (3.15, 3.0, 2.5)),
    ],
    default_plot: "p1",
    other: [(id: "x9", kind: "not-a-plot", origin: (1.0, 2.0, 3.0), size: (4.0, 5.0, 6.0))],`;
  assert.deepEqual(readShipPlots(text), [
    { id: "p1", kind: "homestead", origin: [0, 0, 0], size: [55, 6, 89] },
    { id: "c1", kind: "cabin", origin: [80.5, 0, 88], size: [3.15, 3, 2.5] },
  ]);
  assert.deepEqual(readShipPlots("(zones: [])"), [], "no plots block: no plots");
});

// A walk that goes back and forth: the judged pass is one FORWARD leg,
// picked by the clock. Without `fromEpochMs` the end of a leg walking back is
// taken for the pass and fails never_backwards; with it, the next forward leg
// passes. (The --plots rig records a walker that has been walking since
// before the game joined.)
test("a back-and-forth walk is judged on one forward leg, picked by the clock", () => {
  const r = L / 2; // second-player.js --radius: the line is 2r long
  // It reached the line 6 s before the recording began, so the recording opens
  // on it walking back (a cycle is 4r / speed = 8.57 s, the forward half 4.29 s).
  const onLine = EPOCH0 - 6000;
  const at = (tau) => {
    const s = SPEED * tau;
    const w = ((s % (2 * L)) + 2 * L) % (2 * L);
    const u = w <= L ? w : 2 * L - w;
    return [A[0] + u, A[1], A[2]];
  };
  // Drawn 150 ms behind the real walker, from the first frame.
  const frames = framesFrom(frameTimes(RECORD_S), (t) => at((EPOCH0 + t * 1000 - onLine) / 1000 - DELAY_S));
  const leg = forwardLegStart(onLine, SPEED, r, EPOCH0 + 500);
  assert.ok(leg > EPOCH0, "the next forward leg starts inside the recording");
  assert.equal(Math.round(leg - onLine), Math.round(((4 * r) / SPEED) * 1000), "one full cycle after it reached the line");
  const blind = judge(frames, { onLineEpochMs: onLine });
  assert.equal(check(blind, "never_backwards").ok, false, explain(blind));
  const picked = judge(frames, { onLineEpochMs: leg, fromEpochMs: leg });
  assert.ok(picked.pass, explain(picked));
});

// Increment 2 review, finding 11: with the view asked for and no frame carrying a
// camera (a recorder change that drops or renames `cam`), in_view simply was not
// added, and the run passed with one check fewer. It must FAIL instead. Seen red
// 2026-10-04 on c98c5465b: "a recording with no camera judged the view: (no
// in_view check)".
test("a recording with no camera FAILS in_view when the view is asked for", () => {
  const r = judge(framesFrom(frameTimes(RECORD_S), smooth, { cam: undefined }).map(({ cam, ...f }) => f));
  const c = check(r, "in_view");
  assert.equal(c.ok, false, `a recording with no camera judged the view: ${c.detail}`);
  assert.match(c.detail, /carries no camera/);
});

test("checkView false drops the in-view check and nothing else", () => {
  const away = [30, 1.7, 20, Math.PI, -0.05]; // facing away from the walk
  const r = judge(framesFrom(frameTimes(RECORD_S), smooth, { cam: away }), { checkView: false });
  assert.ok(r.pass, explain(r));
  assert.equal(r.checks.find((c) => c.id === "in_view"), undefined);
  assert.equal(check(judge(framesFrom(frameTimes(RECORD_S), smooth, { cam: away })), "in_view").ok, false);
});

// Since increment 1b the walker joins on its own plot, p2 when the game holds
// p1, and walks from there to the line in front of the camera. Its straight
// approach must never pass for the walk: the rig checks the real path.
test("an approach that crosses to the line is clear; one running back along it is not", () => {
  const { approachClear } = require("../lib/copresence-judge.js");
  const line = { start: A, end: B };
  assert.equal(approachClear([53.5, 1.7, 139.5], line), true, "from p2 spawn, across to the start");
  assert.equal(approachClear(SPAWN, line), true, "from behind the start");
  assert.equal(approachClear([40, 1.7, 14], line), false, "from beyond the end, back along the line");
  assert.equal(approachClear([30, 1.7, 14.2], line), false, "from the middle of the line, 0.2 m off it");
});

// The second review of 1b, finding 3: the pieces the player built aboard and
// their parked vehicles go with the home too. A fresh rig sandbox has none, so
// they are not required, but every one reported must be on the plot. Seen red
// 2026-10-03 with judgePlots ignoring them (the 65b3e2c0c judge): a chest left
// on p1 while the home moved to p2 passed, "a chest left on p1 should fail".
test("plots: a built piece or a vehicle left on p1 while the home moved to p2 FAILS home_things_on_its_plot", () => {
  const chest = { ...thingsAt(99), structures: [[20, 0, 30]], vehicles: [] };
  const c = plotsRun({ homeThings: chest }).checks.find((x) => x.id === "home_things_on_its_plot");
  assert.equal(c.ok, false, "a chest left on p1 should fail");
  assert.match(c.detail, /built piece 1 at \(20\.0, 0\.0, 30\.0\) by p1/);
  const truck = { ...thingsAt(99), structures: [], vehicles: [[40, 0, 70]] };
  assert.equal(plotsRun({ homeThings: truck }).checks.find((x) => x.id === "home_things_on_its_plot").ok, false, "a truck left on p1 fails too");
  const moved = { ...thingsAt(99), structures: [[20, 0, 129]], vehicles: [[40, 0, 169]] };
  const ok = plotsRun({ homeThings: moved }).checks.find((x) => x.id === "home_things_on_its_plot");
  assert.ok(ok.ok, ok.detail);
  assert.match(ok.detail, /1 built pieces and 1 vehicles are all on p2/);
});

// Stepping out of the shared world and back (the second review's finding 1):
// the relay spawns the returning game afresh at its door, wherever the game
// stands; the game must stand there, and its next move must reach the others.
const { judgeRejoin } = require("../lib/copresence-judge.js");
const REJOIN_OK = {
  far: [70, 1.7, 190], // the end of street-1, 150 m from p1's door
  relaySpawn: P1_SPAWN,
  camera: [53.5, 1.7, 40.5],
  nudged: [53.5, 1.7, 41.5],
  seen: [[53.5, 1.7, 41.5]],
};

test("rejoin: standing where the relay holds it, with the next move relayed, passes", () => {
  const r = judgeRejoin(REJOIN_OK);
  assert.ok(r.pass, explain(r));
  assert.deepEqual(r.checks.map((c) => c.id), ["rejoin_far_from_spawn", "rejoin_stands_where_held", "rejoin_moves_reach_others"]);
});

// The 65b3e2c0c shape: the game kept standing where it was (150 m away) and
// every update it sent was refused. Seen red 2026-10-03 with judgeRejoin
// passing anything: "a game left 150 m from where the relay holds it should fail".
test("rejoin: a game left where it stood, its moves refused, FAILS", () => {
  const r = judgeRejoin({ ...REJOIN_OK, camera: [70, 1.7, 190], nudged: [70, 1.7, 191], seen: [] });
  const failed = r.checks.filter((c) => !c.ok).map((c) => c.id);
  assert.deepEqual(failed, ["rejoin_stands_where_held", "rejoin_moves_reach_others"], "a game left 150 m from where the relay holds it should fail");
  assert.match(r.checks[1].detail, /150\.\d+ m from where the relay holds it/);
});

test("rejoin: an experiment that never left the 100 m rule's reach proves nothing, and FAILS", () => {
  const r = judgeRejoin({ ...REJOIN_OK, far: [53.5, 1.7, 100] });
  assert.equal(r.checks[0].ok, false, explain(r));
  assert.equal(judgeRejoin({ ...REJOIN_OK, relaySpawn: null }).pass, false, "never seen joining again: unknown, not a pass");
});

// The third review's finding 16: the tolerances and the "it is the nudge" rule
// were never pinned, so a judge loosened to 5 m, or one taking any relayed
// update as the nudge, passed all 37 tests. Seen red 2026-10-03, each against
// its own loosened judge (scratch copies of copresence-judge.js):
//  - REJOIN_STAND_TOL_M 0.5 -> 5: "a camera 1 m from where the relay holds it
//    passed rejoin_stands_where_held";
//  - REJOIN_NUDGE_TOL_M 0.3 -> 5, and (separately) `hit = seen[0]`: "an update
//    at [[53.5,1.7,40.5]], short of or past the nudge to [53.5,1.7,41.5], passed
//    rejoin_moves_reach_others".
test("rejoin: a camera a few metres off where the relay holds it FAILS", () => {
  for (const off of [1, 2, 4]) {
    const r = judgeRejoin({ ...REJOIN_OK, camera: [53.5 + off, 1.7, 40.5] });
    assert.equal(r.checks.find((c) => c.id === "rejoin_stands_where_held").ok, false, `a camera ${off} m from where the relay holds it passed rejoin_stands_where_held`);
  }
});

test("rejoin: only an update at the nudge itself counts, not one at the standing point before it", () => {
  for (const seen of [[[53.5, 1.7, 40.5]], [[53.5, 1.7, 40.5], [53.5, 1.7, 40.9]], [[53.5, 1.7, 42.2]]]) {
    const r = judgeRejoin({ ...REJOIN_OK, seen });
    assert.equal(
      r.checks.find((c) => c.id === "rejoin_moves_reach_others").ok,
      false,
      `an update at ${JSON.stringify(seen)}, short of or past the nudge to ${JSON.stringify(REJOIN_OK.nudged)}, passed rejoin_moves_reach_others`,
    );
  }
  // The nudge among other updates still counts.
  assert.ok(judgeRejoin({ ...REJOIN_OK, seen: [[53.5, 1.7, 40.5], [53.5, 1.7, 41.5]] }).pass);
});

// The Respawn leg (the third review's finding 10): the same three checks under
// their own ids. Seen red 2026-10-03 on a judge without the prefix option
// (every id read "rejoin_..."): "the respawn leg's checks are its own".
test("respawn: judged like a rejoin, under its own check ids", () => {
  const r = judgeRejoin({ ...REJOIN_OK, far: [70, 1.7, 194] }, { prefix: "respawn", when: "it pressed Respawn" });
  assert.ok(r.pass, explain(r));
  assert.deepEqual(r.checks.map((c) => c.id), ["respawn_far_from_spawn", "respawn_stands_where_held", "respawn_moves_reach_others"], "the respawn leg's checks are its own");
  assert.match(r.checks[0].detail, /when it pressed Respawn/);
  // The pre-fix game: Respawn put the camera at its door, but the relay still held it at
  // the far end of street-1, so nothing new joined and every update was refused.
  const frozen = judgeRejoin({ far: [70, 1.7, 194], relaySpawn: null, camera: P1_SPAWN, nudged: [53.5, 1.7, 41.5], seen: [] }, { prefix: "respawn" });
  assert.equal(frozen.pass, false);
});

// ── Routes through the ship's doors (increment 2, "Meet in the Commons") ─────
//
// The rig walks the game and the walker on the door points the game reports
// (crates/humanity-ship/src/door_points.rs). These tests route on the seed ship's report, seen from
// p1, as the game made it before that ship was deleted (2026-12-18): one level, straight halls, every
// number below worked out by hand. The ring's own report, which a Rust test holds to what the game
// reports today (door_points::the_rigs_fixture_is_what_the_game_reports), is fixtures/door-points-r0-33-0.json:
// copresence-stage.test.js plans every stage on it, and the tests at the end of this file route on it.
const { doorRoute, routeClear, routeWalls, groundWalls, farPlaces, farthestFrom, placeAt, judgeMeet, judgeReboot, inViewM, FAR_VIEW_MARGIN_M, farPlacesAlong, farPlaceInView } = require("../lib/copresence-judge.js");
const DOORS = require("./fixtures/door-points-seed-ship.json");
/** The ground storey's walls of that report: every route here walks the deck. */
const GROUND = groundWalls(DOORS);
/** A report like `DOORS` whose ground storey's walls are `walls` (the door points carry the walls
 *  by storey since ship homes increment 7). */
const withGround = (report, walls) => ({ ...report, storeys: [{ floor: 0, walls }] });
const P2_DOOR = [53.5, 1.7, 139.5];
const MEET_CAM = [76, 1.7, 64];
const MEET_LINE = { start: [72, 1.7, 70], end: [80, 1.7, 70] };
/** On the ship's floor: inside a place, or inside a door's tube. */
const onFloor = (p) =>
  !!placeAt(DOORS, p) || DOORS.doors.some((d) => p[0] >= d.tube[0][0] - 1e-6 && p[0] <= d.tube[1][0] + 1e-6 && p[2] >= d.tube[0][2] - 1e-6 && p[2] <= d.tube[1][2] + 1e-6);
/** Every point of the straight walk between two points, a centimetre apart. */
const along = (a, b) => {
  const n = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[2] - a[2]) * 100));
  return Array.from({ length: n + 1 }, (_, k) => a.map((v, j) => v + ((b[j] - v) * k) / n));
};

// Seen red 2026-10-04 with doorRoute walking straight to its target
// (`waypoints = [to]`, the shape of the walk before door points): "from p1's
// door the walk leaves the ship's floor at (55.06, 1.70, 42.12)".
test("routes: from each door into the Commons, through the doors, every step on the floor", () => {
  for (const [door, doors] of [
    [P1_SPAWN, ["plot:p1->zone:commons"]],
    [P2_DOOR, ["plot:p2->zone:street-1", "zone:commons->zone:street-1"]],
  ]) {
    const r = doorRoute(DOORS, door, MEET_CAM, 40);
    assert.equal(r.error, null);
    assert.deepEqual(r.doors, doors, `from ${door} the walk goes through ${doors.join(", ")}`);
    assert.deepEqual(r.points[r.points.length - 1], MEET_CAM, "it ends where it was asked to");
    let at = door;
    for (const p of r.points) {
      assert.ok(Math.hypot(p[0] - at[0], p[2] - at[2]) <= 40 + 1e-9, `a step from ${at} to ${p} is longer than 40 m`);
      const off = along(at, p).find((q) => !onFloor(q));
      assert.equal(off, undefined, `from ${door[2] > 90 ? "p2" : "p1"}'s door the walk leaves the ship's floor at (${off && off.map((v) => v.toFixed(2)).join(", ")})`);
      at = p;
    }
  }
  // p2's way: out of its home at its door's step, along First Street, into the Commons.
  assert.deepEqual(doorRoute(DOORS, P2_DOOR, MEET_CAM).waypoints, [[54, 1.7, 139], [66, 1.7, 139], [70, 1.7, 86], [70, 1.7, 74], MEET_CAM]);
  // A point in no place (in a corridor) starts from the place nearest it.
  assert.equal(doorRoute(DOORS, [60, 1.7, 40], MEET_CAM).error, null);
  assert.match(doorRoute({ places: DOORS.places, doors: [] }, P2_DOOR, MEET_CAM).error, /no doors lead from plot:p2 to zone:commons/);
});

// The walker's route into the meeting must never pass for the walk: no leg of
// it may run along the line. Both doors' routes to the meeting line are clear;
// a route along the line is not.
test("routes: the walker's way to the meeting line never runs along it", () => {
  for (const door of [P1_SPAWN, P2_DOOR]) {
    const r = doorRoute(DOORS, door, MEET_LINE.start);
    assert.ok(routeClear([door, ...r.waypoints], MEET_LINE), `the route from ${door} is clear of the line`);
  }
  assert.equal(routeClear([[70, 1.7, 70], [75, 1.7, 70], MEET_LINE.start], MEET_LINE), false, "a leg back along the line is not clear");
});

// The far places, from the report: each shared zone's corners a metre in. Since
// the twelve plots (2026-10-04) First Street runs to z 1185, so its far corner
// is more than a kilometre from either door, past every walker's view. Since
// ship homes increment 6 the shared zones are four: the Commons, First Street,
// the cabin block's hall and the South Commons.
test("routes: the far places are the shared zones' corners", () => {
  const far = farPlaces(DOORS);
  // Five since 2026-11-21: General Services (game-setting-and-intro.md rung 2). (Row Street, its five
  // alleys and its green made twelve from 2026-11-13 until the draft homes went on 2026-12-11.)
  assert.equal(far.length, 20, "four corners of each of the five shared zones");
  assert.deepEqual(far[0], [66, 1.7, 21]);
  assert.deepEqual(farthestFrom(far, P1_SPAWN), [74, 1.7, 1184]);
  assert.deepEqual(farthestFrom(far, P2_DOOR), [74, 1.7, 1184]);
});

// THE FAR PLACE THE WALKERS SEE (the twelve plots along First Street, 2026-10-04).
// The rig's far legs judge what a walker logged the relay passing on, and the relay
// sends a move only to the players within its view (increment 4, data/ship/
// shared_world.ron in_view_m). The far place is the farthest point of the shared
// zones' floors (corners, and every 5 m along their sides) still within the view,
// less a margin, of both ends of the watching walker's line; from either door it is
// well past the 100 m the rejoin, Respawn and editor legs need, and far down First
// Street. Seen red 2026-10-04 with farPlaceInView returning the farthest corner
// whatever the watchers (`farthestFrom(farPlaces(report), from)`, the rig before):
// "the far place [74,1.7,1184] is 1114.0 m from the walker at [72,1.7,70], past the
// 225 m it may be".
test("far places: the farthest shared place every watching walker still has in view", () => {
  const view = inViewM(require("fs").readFileSync(require("path").join(__dirname, "..", "..", "data", "ship", "shared_world.ron"), "utf8"));
  assert.equal(view, 250, "the shipped view");
  const within = view - FAR_VIEW_MARGIN_M;
  const line = [MEET_LINE.start, MEET_LINE.end];
  for (const door of [P1_SPAWN, P2_DOOR]) {
    const far = farPlaceInView(DOORS, door, line, within);
    assert.ok(Array.isArray(far), `a far place from ${door}`);
    for (const w of line) {
      const d = Math.hypot(far[0] - w[0], far[2] - w[2]);
      assert.ok(d <= within + 1e-9, `the far place ${JSON.stringify(far)} is ${d.toFixed(1)} m from the walker at ${JSON.stringify(w)}, past the ${within} m it may be`);
    }
    const fromDoor = Math.hypot(far[0] - door[0], far[2] - door[2]);
    assert.ok(fromDoor > 100, `the far place is ${fromDoor.toFixed(1)} m from ${door}: past the 100 m the rejoin legs need`);
    // A shared place the doors reach: First Street (from 2026-11-13 until the draft homes went on
    // 2026-12-11, the green behind Row Street).
    assert.ok(placeAt(DOORS, far) && placeAt(DOORS, far).id.startsWith("zone:"), `it stands on a shared place: ${JSON.stringify(far)}`);
    assert.ok(far[2] > 250, `well down the ship: ${JSON.stringify(far)}`);
  }
  // The guest's: from the Commons arrival, seen by the walker at home on p1.
  const home = [P1_SPAWN, [P1_SPAWN[0], P1_SPAWN[1], P1_SPAWN[2] + 8]];
  const g = farPlaceInView(DOORS, [87.5, 1.7, 67.5], home, within);
  assert.ok(g && home.every((w) => Math.hypot(g[0] - w[0], g[2] - w[2]) <= within + 1e-9), `the guest's far place ${JSON.stringify(g)} is in view of p1's door`);
  assert.ok(Math.hypot(g[0] - 87.5, g[2] - 67.5) > 100, "and more than 100 m from where a guest arrives");
  // Along a zone's sides, not only its corners; nobody in view of anything: none.
  assert.ok(farPlacesAlong(DOORS).length > 400, "points along First Street's 1.1 km");
  assert.equal(farPlaceInView(DOORS, P1_SPAWN, [[5000, 1.7, 5000]], within), null);
  assert.equal(farPlaceInView(DOORS, P1_SPAWN, line, NaN), null, "no view read: none");
});

// The meeting itself, beyond the walk (judgeCopresence and the pictures judge
// that). A run that met: the game moved in short steps from p1's door into the
// Commons, held there by the relay; the walker drawn out of p2's corridor, along
// First Street and into the Commons; the walker saw the game where it stands.
const COMMONS_BOX = DOORS.places[0];
// Where a guest wakes after a death since respawners (game-setting-and-intro.md rung 2): General
// Services' public respawner, a step outside its door (the game's respawners::wake_floor).
const SERVICES_BOX = DOORS.places.find((p) => p.id === "zone:town-centre");
const SERVICES_WAKE = [183.6, 1.7, 133];
// p2's door corridor, found by its place: the report's door order changes as the ship grows
// (since ship homes increment 6 the street's corridors to the cabin block and the South Commons
// come before the plots' doors).
const P2_DOOR_ROW = DOORS.doors.find((d) => d.from === "plot:p2");
const P2_TUBE = { min: P2_DOOR_ROW.tube[0], max: P2_DOOR_ROW.tube[1] };
const MEET_OK = {
  place: COMMONS_BOX,
  gameFrom: P1_SPAWN,
  // Round the Commons' room block by its west side (doorRoute's detour), as the rig plans it.
  gameSteps: [[54, 1.7, 40], [66, 1.7, 40], [66, 1.7, 64], MEET_CAM, MEET_CAM],
  // What the walker at home logged the relay passing on, in order (the door first: the game
  // stood there when the walk began).
  gameRelayed: [P1_SPAWN, [54, 1.7, 40], [66, 1.7, 40], [66, 1.7, 64], [76, 1.7, 64.02]],
  gameCamera: MEET_CAM,
  gameHeld: [76, 1.7, 64.02],
  line: MEET_LINE,
  walls: GROUND,
  walkerDoor: P2_DOOR,
  walker: { start: P2_DOOR },
  walker_route: [P2_DOOR, ...doorRoute(DOORS, P2_DOOR, MEET_LINE.start).waypoints],
  walkerTube: P2_TUBE,
  walkerDrawn: [P2_DOOR, [54, 1.7, 139], [60, 1.7, 139], [66, 1.7, 139], [70, 1.7, 100], [70, 1.7, 80], [70, 1.7, 74], [72, 1.7, 70]],
  walkerSawGame: [MEET_CAM],
};
test("meet: a meeting in a shared place passes", () => {
  const r = judgeMeet(MEET_OK);
  assert.ok(r.pass, explain(r));
  assert.deepEqual(r.checks.map((c) => c.id), [
    "meet_game_steps_planned_short",
    "meet_game_steps_relayed",
    "meet_game_in_place",
    "meet_relay_holds_game_there",
    "meet_routes_clear_of_walls",
    "meet_walker_from_its_door",
    "meet_walker_through_its_corridor",
    "meet_walker_into_place",
    "meet_walker_sees_game",
  ]);
});

// What must fail, one broken thing at a time. Seen red 2026-10-04 with judgeMeet
// passing anything: "one 130 m jump from the end of First Street should fail
// meet_game_steps_planned_short; failed: nothing". The increment 2 review's cases
// (findings 12 to 14) were seen red 2026-10-04 on c98c5465b's judge, which had
// none of their checks: "the relay passed on none of the middle steps should
// fail meet_game_steps_relayed; failed: nothing", and the same for
// meet_walker_from_its_door and meet_routes_clear_of_walls.
test("meet: each broken meeting FAILS its own check", () => {
  const across = (p, q) => [[(p[0] + q[0]) / 2, (p[2] + q[2]) / 2 - 1, (p[0] + q[0]) / 2, (p[2] + q[2]) / 2 + 1]];
  for (const [what, bad, id] of [
    ["one 130 m jump from the end of First Street", { gameSteps: [MEET_CAM], gameFrom: [70, 1.7, 194] }, "meet_game_steps_planned_short"],
    ["the relay passed on none of the middle steps", { gameRelayed: [P1_SPAWN, [76, 1.7, 64.02]] }, "meet_game_steps_relayed"],
    ["the relay passed on nothing (an empty walker log)", { gameRelayed: [] }, "meet_game_steps_relayed"],
    ["the relay passed the steps on out of order", { gameRelayed: [P1_SPAWN, [66, 1.7, 40], [54, 1.7, 40], [66, 1.7, 64], MEET_CAM] }, "meet_game_steps_relayed"],
    ["no record of what the relay passed on", { gameRelayed: undefined }, "meet_game_steps_relayed"],
    ["the relay spawned the walker in the middle of its plot", { walker: { start: [27.5, 1.7, 143.5] } }, "meet_walker_from_its_door"],
    ["a wall moved across the game's way in", { walls: [...GROUND, ...across([54, 1.7, 40], [66, 1.7, 40])] }, "meet_routes_clear_of_walls"],
    ["a wall moved across the walker's way out", { walls: [...GROUND, [60, 135, 60, 143]] }, "meet_routes_clear_of_walls"],
    ["a wall between the camera and the line", { walls: [...GROUND, [70, 67, 82, 67]] }, "meet_routes_clear_of_walls"],
    ["no record of the walls", { walls: undefined }, "meet_routes_clear_of_walls"],
    ["the game left in First Street", { gameCamera: [70, 1.7, 120], gameHeld: [70, 1.7, 120], walkerSawGame: [[70, 1.7, 120]] }, "meet_game_in_place"],
    ["the relay refused the last move", { gameHeld: [66, 1.7, 40] }, "meet_relay_holds_game_there"],
    ["the walker drawn walking through the wall, never in its corridor", { walkerDrawn: [P2_DOOR, [60, 1.7, 120], [70, 1.7, 74], [72, 1.7, 70]] }, "meet_walker_through_its_corridor"],
    ["the walker never drawn in the Commons", { walkerDrawn: MEET_OK.walkerDrawn.slice(0, 5) }, "meet_walker_into_place"],
    ["the walker never saw the game", { walkerSawGame: [] }, "meet_walker_sees_game"],
    ["the walker saw the game somewhere else", { walkerSawGame: [P1_SPAWN] }, "meet_walker_sees_game"],
  ]) {
    const r = judgeMeet({ ...MEET_OK, ...bad });
    const failed = r.checks.filter((c) => !c.ok).map((c) => c.id);
    assert.ok(failed.includes(id), `${what} should fail ${id}; failed: ${failed.join(", ") || "nothing"}`);
  }
  assert.equal(judgeMeet(null).pass, false, "a meeting nobody recorded fails");
});

// Increment 2 review, finding 14: inside a zone a route is a straight line, and
// nothing checked it against the zone's walls (the walker from p1 passes 1.2 m from
// the room block's corner). The door points now carry every wall a person walks
// against (everyone's, a neighbour's way home included), and on the shipped ship
// the meeting's routes from both doors, and the camera's view of the line, cross
// none of them. A wall a Dev edit moved across one is found. (It found one at
// once: the game's way in from p1 went straight through the room block, in every
// green run of the branch, since the `cam` verb stands the camera anywhere; doorRoute
// now goes round by one corner.) Seen red 2026-10-04
// with routeWalls finding nothing (the c98c5465b judge had no wall check): "the
// room block's wall moved across p1's way in was not found".
test("routes: the shipped meeting's routes and view cross no wall; a wall moved across one is found", () => {
  assert.ok(Array.isArray(GROUND) && GROUND.length > 50, "the door points carry the ship's walls");
  for (const door of [P1_SPAWN, P2_DOOR]) {
    const game = doorRoute(DOORS, door, MEET_CAM, 40);
    assert.equal(routeWalls([door, ...game.points], GROUND), null, `the game's way in from ${door} crosses a wall`);
    const walker = doorRoute(DOORS, door, MEET_LINE.start);
    assert.equal(routeWalls([door, ...walker.waypoints], GROUND), null, `the walker's way out from ${door} crosses a wall`);
  }
  const mid = MEET_LINE.start.map((v, k) => (v + MEET_LINE.end[k]) / 2);
  for (const p of [MEET_LINE.start, mid, MEET_LINE.end]) assert.equal(routeWalls([MEET_CAM, p], GROUND), null, `a wall between the camera and ${p}`);
  // The room block's south wall stretched west to x 65.5 by a Dev edit, across p1's way in as it
  // was planned before the edit: found.
  const moved = [...GROUND, [65.5, 49, 72, 49]];
  const hit = routeWalls([P1_SPAWN, ...doorRoute(DOORS, P1_SPAWN, MEET_CAM, 40).points], moved);
  assert.ok(hit, "the room block's wall moved across p1's way in was not found");
  assert.deepEqual(hit.wall, [65.5, 49, 72, 49]);
  // Planned on the edited walls, there is no way round by one corner (the block on one side,
  // the stretched wall on the other): since the review of increment 4 the planner finds one on a
  // grid that keeps clear of every wall (clearPath), round the block, where the route used to stay
  // straight into the wall (and a walk there stopped at it).
  const round = doorRoute(withGround(DOORS, moved), P1_SPAWN, MEET_CAM, 40);
  assert.equal(routeWalls([P1_SPAWN, ...round.points], moved), null, `a way in round the stretched wall crosses one: ${JSON.stringify(round.waypoints)}`);
  assert.ok(round.waypoints.length > 4, `more than one corner: ${JSON.stringify(round.waypoints)}`);
  // On the shipped walls the way in goes round the room block by its west side, while the
  // straight way the rig planned before doorRoute knew the walls goes through it.
  assert.deepEqual(doorRoute(DOORS, P1_SPAWN, MEET_CAM).waypoints, [[54, 1.7, 40], [66, 1.7, 40], [66, 1.7, 64], MEET_CAM]);
  assert.ok(routeWalls([P1_SPAWN, [54, 1.7, 40], [66, 1.7, 40], MEET_CAM], GROUND), "the straight way through the room block was not found");
  // Touching a wall's end, or running along one, is no crossing.
  assert.equal(routeWalls([[0, 0, 0], [10, 0, 0]], [[10, 0, 10, 5], [2, 0, 8, 0]]), null);
});

// SHIP HOMES INCREMENT 7 (2026-10-21): the homestead's upper floor. Its upper hall's south wall
// (U3, base 3.0) runs along z 40.5, over the middle of the ground hall a player walks in from the
// door, and the door points flattened every storey's walls into one plan, so the rig's map put
// that wall across the ground hall. The report now carries the walls by storey (crates/humanity-ship/src/
// door_points.rs `StoreyWalls`, by the game's own knee-to-eye rule), and a ground route reads the
// ground storey's. Seen red 2026-10-21 with the readers as they were (the flattened list, the
// report before storeys): "a ground route across the hall crossed [32,40.5,55,40.5]".
test("routes: a wall upstairs is no wall of a ground route; each storey has its own walls", () => {
  const { groundWalls, storeyWalls } = require("../lib/copresence-judge.js");
  // Across p1's ground hall, north to south at x 45, under the upper hall's south wall.
  const acrossHall = [[45, 1.7, 39.6], [45, 1.7, 41.5]];
  const hit = routeWalls(acrossHall, groundWalls(DOORS));
  assert.equal(hit, null, `a ground route across the hall crossed ${JSON.stringify(hit && hit.wall)}`);
  // Upstairs, on the same line, the wall stands.
  const up = routeWalls(acrossHall.map((p) => [p[0], 4.7, p[2]]), storeyWalls(DOORS, 3));
  assert.deepEqual(up && up.wall, [32, 40.5, 55, 40.5], "upstairs the upper hall's south wall is not across that line");
  // The storeys, lowest first; a floor picks the storey under the feet.
  assert.deepEqual(DOORS.storeys.map((s) => s.floor), [0, 3]);
  assert.strictEqual(groundWalls(DOORS), DOORS.storeys[0].walls);
  assert.strictEqual(storeyWalls(DOORS, 3), DOORS.storeys[1].walls);
  assert.strictEqual(storeyWalls(DOORS, 1.2), DOORS.storeys[0].walls, "half way up the stairs: the ground's");
  assert.strictEqual(storeyWalls(DOORS, -0.01), DOORS.storeys[0].walls, "a hair under the deck: the ground's");
  assert.equal(groundWalls({ places: [], doors: [] }), null, "a report with no walls says so (the judges then say the walls were not recorded)");
  // The ground keeps every wall that stands on the deck: today's ground answers. The stair's
  // enclosure (wall A, base 0) is the ground's; the stairwell's guard (G1, base 3.0) is not.
  const has = (ws, w) => ws.some((x) => x.every((v, k) => Math.abs(v - w[k]) < 1e-3));
  assert.ok(has(groundWalls(DOORS), [36.5, 39.3, 41, 39.3]) && !has(groundWalls(DOORS), [36.5, 39.3, 40.5, 39.3]));
  assert.ok(has(storeyWalls(DOORS, 3), [36.5, 39.3, 40.5, 39.3]) && !has(storeyWalls(DOORS, 3), [36.5, 39.3, 41, 39.3]));
});

// THE REVIEW OF INCREMENT 4, R4: a walk with no clear corner. Once the rig checked that every walk
// arrives, the Respawn walk from p2 to the Commons' far corner stopped at the room block's wall:
// neither single corner was clear, so the planner went straight at it (a low frame rate had let the
// game tunnel through before). Red check run 2026-10-04: with clearPath answering null (the old
// straight fallback), FAILED "a way round the wall crosses it: [[9,0,1]]".
test("routes: with no clear corner, a grid path round the walls, aboard, clear of them", () => {
  const { clearPath } = require("../lib/copresence-judge.js");
  // A wall across the way, wide enough that neither single corner gets round it.
  const walls = [[2, 5, 10, 5]];
  const report = withGround({ places: [{ id: "zone:a", kind: "zone", min: [0, 0, 0], max: [12, 3, 12] }], doors: [] }, walls);
  const from = [5, 0, 9];
  const to = [9, 0, 1];
  const path = doorRoute(report, from, to).waypoints;
  assert.equal(routeWalls([from, ...path], walls), null, `a way round the wall crosses it: ${JSON.stringify(path)}`);
  assert.deepEqual(path[path.length - 1], to);
  for (let i = 1; i < path.length - 1; i++) assert.ok(walls.every((w) => wallDistXZ(path[i], w) >= 0.75 - 1e-9), `a corner of the path is too near a wall: ${path[i]}`);
  // Never out of the places: with the only way round outside the zone's box, no path.
  const boxed = { places: [{ id: "zone:a", kind: "zone", min: [0, 0, 0], max: [12, 3, 12] }], doors: [], walls: [[0, 5, 12, 5]] };
  assert.equal(clearPath([5, 0, 9], [5, 0, 1], boxed.walls, { inside: (q) => q[0] >= 0 && q[0] <= 12 && q[2] >= 0 && q[2] <= 12 }), null, "a wall from side to side: no way round aboard");
});

// The second boot against the same relay (the remembered plot): the home built
// on the held plot before joining, the welcome a Stay. Seen red 2026-10-04 with
// judgeReboot passing anything: the 1b game's case failed nothing (expected
// reboot_built_on_its_plot and reboot_welcome_confirms).
test("reboot: a home built on its remembered plot, confirmed by a Stay, passes; the default plot FAILS", () => {
  const P2 = { id: "p2", origin: [0, 0, 99], size: [55, 3, 89] };
  const ok = { heldPlot: "p2", defaultPlot: "p1", bootPlot: "p2", lastWelcome: "stay", camera: P2_DOOR, plot: P2 };
  const r = judgeReboot(ok);
  assert.ok(r.pass, explain(r));
  // The 1b game: built on the default plot, moved by the welcome.
  const old = judgeReboot({ ...ok, bootPlot: "p1", lastWelcome: "move" });
  assert.deepEqual(old.checks.filter((c) => !c.ok).map((c) => c.id), ["reboot_built_on_its_plot", "reboot_welcome_confirms"]);
  // Holding the default plot, the run cannot tell, and says so.
  assert.match(judgeReboot({ ...ok, heldPlot: "p1", bootPlot: "p1", plot: { ...P2, id: "p1", origin: [0, 0, 0] }, camera: P1_SPAWN }).checks[0].detail, /cannot tell a remembered plot from the default/);
  assert.equal(judgeReboot(null).pass, false, "a reboot nobody recorded fails");
});
// How the game came into the world (round 4 of the 1b review, finding 1): a
// returning player's game identifies on the title screen and only then is Enter
// World pressed, so the join gate runs before the world loads. A menu-entry
// run proves something only when that race really ran. Seen red 2026-10-03
// with judgeEntry passing every menu entry (`raced = true`): "the socket had
// not identified: expected false".
const { judgeEntry } = require("../lib/copresence-judge.js");
test("entry: a menu entry passes only when the socket identified before the world loaded", () => {
  const RACED = { kind: "menu", identified: true, world_loaded: false, page_after_click: "None", world_loaded_after_click: false };
  const ok = judgeEntry(RACED);
  assert.ok(ok.pass, explain(ok));
  assert.deepEqual(ok.checks.map((c) => c.id), ["entered_from_menu_after_identify"]);
  for (const [what, bad] of [
    ["the socket had not identified", { ...RACED, identified: false }],
    ["a press after the world had loaded did not race", { ...RACED, world_loaded: true }],
    ["a press that left the menu up did not enter", { ...RACED, page_after_click: "Title" }],
    ["the world loaded on the press's own frame", { ...RACED, world_loaded_after_click: true }],
  ]) {
    assert.equal(judgeEntry(bad).pass, false, `${what}: expected false`);
  }
  assert.ok(judgeEntry({ kind: "autopilot" }).pass, "the autopilot path is recorded, not failed");
  assert.equal(judgeEntry(null).pass, false, "an entry nobody recorded fails");
});

// Shutting the build editor far from the build spot (round 5 of the 1b review,
// finding 1): the relay holds the game at the far end of street-1, its build
// spot is at its door, 154 m away. Shutting the editor must leave it where the
// relay holds it, and its next move must reach the others.
const { judgeEditorClose } = require("../lib/copresence-judge.js");
const EDITOR_OK = {
  buildSpot: P1_SPAWN,
  held: [70, 1.7, 194],
  camera: [70, 1.7, 194],
  nudged: [70, 1.7, 195],
  seen: [[70, 1.7, 195]],
};

test("editor: shut far from the build spot, standing where the relay holds it, with the next move relayed, passes", () => {
  const r = judgeEditorClose(EDITOR_OK);
  assert.ok(r.pass, explain(r));
  assert.deepEqual(r.checks.map((c) => c.id), ["editor_far_from_build_spot", "editor_stands_where_held", "editor_moves_reach_others"]);
});

// The c8b3a8d54 game: shutting the editor put it at its build spot, 154 m from
// where the relay holds it, and every update it sent was refused. Seen red
// 2026-10-04 with judgeEditorClose passing anything: "a game put at its build
// spot 154 m from where the relay holds it should fail" (no check failed), and
// "a build spot 74 m away proves nothing".
test("editor: a game put back at its build spot, its moves refused, FAILS", () => {
  const r = judgeEditorClose({ ...EDITOR_OK, camera: P1_SPAWN, nudged: [53.5, 1.7, 41.5], seen: [] });
  const failed = r.checks.filter((c) => !c.ok).map((c) => c.id);
  assert.deepEqual(failed, ["editor_stands_where_held", "editor_moves_reach_others"], "a game put at its build spot 154 m from where the relay holds it should fail");
  assert.match(r.checks[1].detail, /154\.\d+ m from where the relay holds it/);
});

test("editor: a build spot inside the 100 m rule's reach proves nothing, and a check without its evidence FAILS", () => {
  assert.equal(judgeEditorClose({ ...EDITOR_OK, buildSpot: [60, 1.7, 120] }).checks[0].ok, false, "a build spot 74 m away proves nothing");
  assert.equal(judgeEditorClose({ ...EDITOR_OK, held: null }).pass, false, "never seen held: unknown, not a pass");
  assert.equal(judgeEditorClose({ ...EDITOR_OK, buildSpot: null }).pass, false, "no build spot measured: unknown, not a pass");
  assert.equal(judgeEditorClose({ ...EDITOR_OK, camera: [71.5, 1.7, 194] }).checks[1].ok, false, "a camera 1.5 m off where the relay holds it");
  assert.equal(judgeEditorClose({ ...EDITOR_OK, seen: [[70, 1.7, 194]] }).checks[2].ok, false, "only an update at the nudge itself counts");
});

// ── The guest (the increment 2 review, finding 2) ────────────────────────────
//
// With both plots of the shipped ship held by two scripted players, the game
// comes in third, a guest. A run that went right: the home put away with none of
// its things on a plot, the guest in the Commons and refused the build editor,
// Respawn standing it in the Commons, stepping out bringing the home back on the
// default plot with all it holds, and a dropped connection, with the home back on
// p1 and the camera walked into it, coming back inside the grace to stand the
// guest off the plot where the relay holds it.
const { judgeGuest, onPlotGround, GUEST_NO_EDITOR_START, GUEST_ARRIVAL_START } = require("../lib/copresence-judge.js");
// Two homesteads and a cabin (increment 6): the scripted players, asking for no start, take the
// homesteads; the cabin stands free and the game is still a guest.
const PLOTS2 = [
  { id: "p1", kind: "homestead", origin: [0, 0, 0], size: [55, 3, 89] },
  { id: "p2", kind: "homestead", origin: [0, 0, 99], size: [55, 3, 89] },
  { id: "p3", kind: "homestead", origin: [0, 0, 900], size: [55, 3, 89] },
  { id: "c1", kind: "cabin", origin: [80.5, 0, 88], size: [3.15, 3, 2.5] },
];
const GUEST_ARRIVAL = [82, 1.7, 47.5];
const AWAY = [-1000, -200, 0];
const THINGS_AWAY = { respawn: GUEST_ARRIVAL, hologram: [-990, -199, 10], animals: [[-970, -200, 30]], plants: [[-960, -199, 40]], structures: [], vehicles: [[-950, -200, 50]] };
// The hologram hangs half a metre outside the home's west wall, as the game reports it.
const THINGS_BACK = { respawn: P1_SPAWN, hologram: [-0.5, 1, 2.5], animals: [[30, 0, 30]], plants: [[40, 1, 40]], structures: [], vehicles: [[50, 0, 50]] };
const GUEST_OK = {
  plots: PLOTS2,
  doors: DOORS.doors,
  commons: COMMONS_BOX,
  defaultPlot: "p1",
  kind: "homestead",
  walkers: [{ name: "TestBotPlots", id: 1, plot: "p1" }, { name: "TestBotPlotsTwo", id: 2, plot: "p2" }],
  arrived: { lastWelcome: "guest", homePlot: null, homeAway: true, camera: GUEST_ARRIVAL, homeThings: THINGS_AWAY, notices: [`${GUEST_ARRIVAL_START}, so you cannot build.`] },
  editor: { open: false, notices: [`${GUEST_NO_EDITOR_START}, so your home is not aboard to build on.`] },
  generalServices: SERVICES_BOX,
  respawn: { far: [74, 1.7, 194], relaySpawn: SERVICES_WAKE, camera: SERVICES_WAKE, nudged: [184.6, 1.7, 133], seen: [[184.6, 1.7, 133]] },
  back: { homeAway: false, homePlot: { id: "p1" }, homeThings: THINGS_BACK },
  again: { lastWelcome: "guest", homeAway: true, camera: GUEST_ARRIVAL },
  reconnect: {
    held: [83, 1.7, 47.5],
    during: { joined: false, homeAway: false, homePlot: "p1" },
    before: P1_SPAWN,
    after: { lastWelcome: "guest", rejoin: true, homeAway: true, camera: [83, 1.7, 47.5] },
    nudged: [84, 1.7, 47.5],
    seen: [[84, 1.7, 47.5]],
  },
};
void AWAY;

test("guest: a run that went right passes, every check its own", () => {
  const r = judgeGuest(GUEST_OK);
  assert.ok(r.pass, explain(r));
  assert.deepEqual(r.checks.map((c) => c.id), [
    "guest_others_at_home",
    "guest_welcome",
    "guest_told",
    "guest_in_commons",
    "guest_respawn_point",
    "guest_nothing_on_plots",
    "guest_no_editor",
    "guest_respawn_far_from_spawn",
    "guest_respawn_stands_where_held",
    "guest_respawn_moves_reach_others",
    "guest_respawn_in_general_services",
    "guest_home_back",
    "guest_away_again",
    "guest_reconnect_setup",
    "guest_reconnect_off_plot",
    "guest_reconnect_moves_reach_others",
  ]);
});

// Plot ground: a plot's box, or a plot's door corridor (from the door points);
// the Commons and a ship corridor are not. Seen red 2026-10-04 with onPlotGround
// reading the boxes only: "p1's door corridor is plot ground: false".
test("guest: plot ground is a plot's box or its door corridor", () => {
  assert.equal(onPlotGround(P1_SPAWN, PLOTS2, DOORS.doors), true);
  assert.equal(onPlotGround([60, 1.7, 40], PLOTS2, DOORS.doors), true, "p1's door corridor is plot ground: false");
  assert.equal(onPlotGround(GUEST_ARRIVAL, PLOTS2, DOORS.doors), false, "the Commons");
  assert.equal(onPlotGround([70, 1.7, 80], PLOTS2, DOORS.doors), false, "the Commons-to-street corridor");
  assert.equal(onPlotGround(null, PLOTS2, DOORS.doors), false);
});

// What must fail, one broken thing at a time, each its own check. Seen red
// 2026-10-04 with judgeGuest passing everything: "the camera left in p1 after
// the reconnect (finding 1) should fail guest_reconnect_off_plot; failed:
// nothing".
test("guest: each broken guest run FAILS its own check", () => {
  const w = (o) => ({ ...GUEST_OK, ...o });
  for (const [what, bad, id] of [
    ["the camera left in p1 after the reconnect (finding 1)", w({ reconnect: { ...GUEST_OK.reconnect, after: { ...GUEST_OK.reconnect.after, camera: P1_SPAWN } } }), "guest_reconnect_off_plot"],
    ["the camera left in p1's corridor after the reconnect", w({ reconnect: { ...GUEST_OK.reconnect, after: { ...GUEST_OK.reconnect.after, camera: [60, 1.7, 40] } } }), "guest_reconnect_off_plot"],
    ["the reconnect's home left on p1", w({ reconnect: { ...GUEST_OK.reconnect, after: { ...GUEST_OK.reconnect.after, homeAway: false } } }), "guest_reconnect_off_plot"],
    // guest_reconnect_off_plot asks two things, and each case below breaks ONE of them (the
    // two above break both, so deleting either half of the check left this test green). Seen
    // red 2026-10-04 with `!onPlot(af.camera)` deleted from the check: "the relay holding the
    // guest ON p1, the camera standing there should fail guest_reconnect_off_plot; failed:
    // nothing"; with `gap <= REJOIN_STAND_TOL_M` deleted: "the camera off every plot but 1 m
    // from where the relay holds the guest should fail guest_reconnect_off_plot; failed: nothing".
    ["the relay holding the guest ON p1, the camera standing there", w({ reconnect: { ...GUEST_OK.reconnect, held: P1_SPAWN, after: { ...GUEST_OK.reconnect.after, camera: P1_SPAWN } } }), "guest_reconnect_off_plot"],
    ["the camera off every plot but 1 m from where the relay holds the guest", w({ reconnect: { ...GUEST_OK.reconnect, after: { ...GUEST_OK.reconnect.after, camera: GUEST_ARRIVAL } } }), "guest_reconnect_off_plot"],
    ["a reconnect after the grace ran out (a fresh spawn)", w({ reconnect: { ...GUEST_OK.reconnect, after: { ...GUEST_OK.reconnect.after, rejoin: false } } }), "guest_reconnect_setup"],
    ["the home never came back when the connection dropped", w({ reconnect: { ...GUEST_OK.reconnect, during: { ...GUEST_OK.reconnect.during, homeAway: true } } }), "guest_reconnect_setup"],
    ["the camera never walked into the home", w({ reconnect: { ...GUEST_OK.reconnect, before: GUEST_ARRIVAL } }), "guest_reconnect_setup"],
    ["the reconnected guest's move refused", w({ reconnect: { ...GUEST_OK.reconnect, seen: [] } }), "guest_reconnect_moves_reach_others"],
    ["one of the two got no home", w({ walkers: [GUEST_OK.walkers[0]] }), "guest_others_at_home"],
    ["both said to hold one home", w({ walkers: [GUEST_OK.walkers[0], { ...GUEST_OK.walkers[1], plot: "p1" }] }), "guest_others_at_home"],
    ["no home left that the game could have picked", w({ plots: PLOTS2.filter((p) => p.id !== "p3") }), "guest_others_at_home"],
    ["no plot kind recorded (every plot of the ship would be judged)", w({ kind: undefined }), "guest_others_at_home"],
    ["the kind is the cabin's, which nobody holds", w({ kind: "cabin" }), "guest_others_at_home"],
    ["the welcome moved the home onto a plot", w({ arrived: { ...GUEST_OK.arrived, lastWelcome: "move", homePlot: { id: "p2" }, homeAway: false } }), "guest_welcome"],
    // Told on arriving (engine/home_plot.rs GUEST_ARRIVAL, the first-hour audit's Blocker 1).
    // Seen red 2026-10-05 before judgeGuest had the check: "a guest told nothing on arriving
    // should fail guest_told; failed: nothing".
    ["a guest told nothing on arriving", w({ arrived: { ...GUEST_OK.arrived, notices: [] } }), "guest_told"],
    ["only the build editor's refusal on screen", w({ arrived: { ...GUEST_OK.arrived, notices: [`${GUEST_NO_EDITOR_START}.`] } }), "guest_told"],
    ["the arrival's notices never recorded", w({ arrived: { ...GUEST_OK.arrived, notices: undefined } }), "guest_told"],
    ["the guest left at its old door", w({ arrived: { ...GUEST_OK.arrived, camera: P1_SPAWN } }), "guest_in_commons"],
    ["Respawn still the old door", w({ arrived: { ...GUEST_OK.arrived, homeThings: { ...THINGS_AWAY, respawn: P1_SPAWN } } }), "guest_respawn_point"],
    ["an animal left on p1", w({ arrived: { ...GUEST_OK.arrived, homeThings: { ...THINGS_AWAY, animals: [[30, 0, 30]] } } }), "guest_nothing_on_plots"],
    ["no record of the home's things", w({ arrived: { ...GUEST_OK.arrived, homeThings: null } }), "guest_nothing_on_plots"],
    ["the build editor opened for a guest", w({ editor: { open: true, notices: [] } }), "guest_no_editor"],
    ["the editor shut with nothing said", w({ editor: { open: false, notices: [] } }), "guest_no_editor"],
    ["Respawn stood the guest at its old door", w({ respawn: { ...GUEST_OK.respawn, relaySpawn: P1_SPAWN, camera: P1_SPAWN } }), "guest_respawn_in_general_services"],
    ["Respawn stood the guest in the Commons, where it arrives", w({ respawn: { ...GUEST_OK.respawn, relaySpawn: GUEST_ARRIVAL, camera: GUEST_ARRIVAL, nudged: [82, 1.7, 48.5], seen: [[82, 1.7, 48.5]] } }), "guest_respawn_in_general_services"],
    ["stepping out left the home away", w({ back: { ...GUEST_OK.back, homeAway: true, homePlot: null } }), "guest_home_back"],
    ["the home came back on p2, not the default", w({ back: { ...GUEST_OK.back, homePlot: { id: "p2" } } }), "guest_home_back"],
    ["a vehicle left where the home was kept", w({ back: { ...GUEST_OK.back, homeThings: { ...THINGS_BACK, vehicles: [[-950, -200, 50]] } } }), "guest_home_back"],
    ["back in, the home not put away again", w({ again: { ...GUEST_OK.again, homeAway: false } }), "guest_away_again"],
  ]) {
    const r = judgeGuest(bad);
    const failed = r.checks.filter((c) => !c.ok).map((c) => c.id);
    assert.ok(failed.includes(id), `${what} should fail ${id}; failed: ${failed.join(", ") || "nothing"}`);
  }
  assert.equal(judgeGuest(null).pass, false, "a guest run nobody recorded fails");
});

// ── The crew (ship homes increment 3) ──────────────────────────────────────
// The relay's crew work the Commons and its mess hall; the recorder lists each crew figure the
// game drew, every frame. Made-up recordings of the shipped crew where they work, and one
// broken thing at a time.

const { judgeCrew, crewDrawnPixels, crewPictureControl, CREW_MIN_PX, CREW_DIFF_MIN, CREW_SHIFT_PX, CREW_OUTSIDE_MAX, CREW_WALL_CLEAR_M, wallDistXZ } = require("../lib/copresence-judge.js");

const CREW_PLOTS = [
  { id: "p1", origin: [0, 0, 0], size: [55, 3, 89] },
  { id: "p2", origin: [0, 0, 99], size: [55, 3, 89] },
];
const CREW_COMMONS = { min: [65, 0, 20], max: [99, 8, 75] };
// The walls of the Commons' room block (ship x 69..85, z 29..49), as the door points carry
// walls: [ax, az, bx, bz] across the floor.
const CREW_WALLS = [
  [69, 29, 85, 29],
  [85, 29, 85, 49],
  [69, 49, 85, 49],
  [69, 29, 69, 49],
];
// The shipped crew at their first sites (data/npc/chores.ron), standing 1 m up.
const CREW_AT = [
  [1, "Helm Officer Vex", [90, 1, 33]],
  [2, "Dr. Kel", [90, 1, 43]],
  [3, "Chief Tan", [90, 1, 61]],
  [4, "CB-7", [68, 1, 24]],
  [5, "Botanist Yara", [88, 1, 45]],
  [6, "Crewmate Nia", [92, 1, 56]],
];
const LOOK_CAM = [91, 1.7, 58, 0, 0]; // the rig's crew look: up the east aisle, north
function crewFrames(n, at = CREW_AT) {
  const out = [];
  for (let k = 0; k < n; k++) out.push({ t: k / 30, crew: at.map(([id, name, p]) => ({ id, name, pos: [p[0], p[1], p[2] - k * 0.01] })) });
  return out;
}
const CREW_OK = {
  recordings: [
    { name: "samples.json", frames: crewFrames(60) },
    { name: "meet_samples.json", frames: crewFrames(60) },
    { name: "crew_samples.json", frames: crewFrames(30) },
    { name: "rejoin_crew_samples.json", frames: crewFrames(20), after: "the step back in" },
    { name: "respawn_crew_samples.json", frames: crewFrames(20), after: "Respawn" },
  ],
  plots: CREW_PLOTS,
  commons: CREW_COMMONS,
  walls: CREW_WALLS,
  expectCrew: 6,
  look: {
    cam: LOOK_CAM,
    // Where the camera stood for the picture without the crew: the same place (2026-11-21).
    cam_without: LOOK_CAM,
    frames: crewFrames(30),
    // `rect`: the box its figure filled on the screen; `drawn`: the pixels inside it the two
    // pictures differ by (crewDrawnPixels).
    seen: [
      { name: "Dr. Kel", found: true, pos_px: [1280, 600], rect: [1255, 610, 1305, 790], drawn: 900 },
      { name: "Chief Tan", found: false, pos_px: null, rect: null, drawn: null },
    ],
    // Outside every box, the two pictures differ by a shadow and the HUD's clock.
    control: { changed: 4000, total: 3500000 },
  },
};

test("crew: a run that went right passes, every check its own", () => {
  const r = judgeCrew(CREW_OK);
  assert.ok(r.pass, explain(r));
  assert.deepEqual(r.checks.map((c) => c.id), ["crew_recorded", "crew_drawn", "crew_never_on_a_plot", "crew_clear_of_walls", "crew_back_after_rejoin", "crew_in_the_commons", "crew_seen"]);
});

// One broken thing at a time, each its own check and no other. Seen red 2026-10-04 with
// judgeCrew passing everything: "the Pioneer's crew drawn inside the home on p1 should fail
// crew_never_on_a_plot (only); failed: nothing".
test("crew: each broken crew run FAILS its own check and no other", () => {
  const w = (o) => ({ ...CREW_OK, ...o });
  const recs = (frames) => [{ ...CREW_OK.recordings[0], frames }, ...CREW_OK.recordings.slice(1)];
  // The Pioneer's crew, as the previous relay put them: the bridge and the engine room, which
  // lie inside the home on p1 (one row of each frame of the walk at home).
  const pioneer = CREW_AT.map(([id, name, p], i) => [id, name, i < 2 ? [3, 5, 2.5] : p]);
  for (const [what, bad, id] of [
    ["the Pioneer's crew drawn inside the home on p1", w({ recordings: recs(crewFrames(60, pioneer)) }), "crew_never_on_a_plot"],
    ["one crew figure drawn on p2 for one frame", w({ recordings: recs([...crewFrames(59), { t: 2, crew: [{ id: 1, name: "Helm Officer Vex", pos: [20, 1, 120] }] }]) }), "crew_never_on_a_plot"],
    ["a recorder from before increment 3 (no crew list)", w({ recordings: [{ name: "samples.json", frames: crewFrames(10).map(({ t }) => ({ t })) }, ...CREW_OK.recordings.slice(1)] }), "crew_recorded"],
    // Never drawn at all is never drawn after the step back in either: the two checks go together.
    ["one crew member never drawn", w({ expectCrew: 7 }), ["crew_drawn", "crew_back_after_rejoin"]],
    ["a crew figure on First Street during the look", w({ look: { ...CREW_OK.look, frames: crewFrames(30, CREW_AT.map(([id, n, p], i) => [id, n, i === 3 ? [70, 1, 120] : p])) } }), "crew_in_the_commons"],
    ["no nameplate on screen during the look", w({ look: { ...CREW_OK.look, seen: CREW_OK.look.seen.map((s) => ({ ...s, found: false })) } }), "crew_seen"],
    ["the named crew member's figure not in the picture", w({ look: { ...CREW_OK.look, seen: [{ ...CREW_OK.look.seen[0], drawn: CREW_MIN_PX - 1 }] } }), "crew_seen"],
    // The picture pair (2026-11-21): a moved camera, or a changed light, differs everywhere, and
    // every box would count a figure that is not there; a run with no second picture or no box
    // (one from before) counts nothing.
    ["the camera moved 5 cm between the two pictures", w({ look: { ...CREW_OK.look, cam_without: [91.05, 1.7, 58, 0, 0] } }), "crew_seen"],
    ["the camera turned between the two pictures", w({ look: { ...CREW_OK.look, cam_without: [91, 1.7, 58, 0.01, 0] } }), "crew_seen"],
    ["the camera after the second picture not recorded", w({ look: { ...CREW_OK.look, cam_without: null } }), "crew_seen"],
    ["the two pictures differ everywhere (the light changed)", w({ look: { ...CREW_OK.look, control: { changed: 3000000, total: 3500000 } } }), "crew_seen"],
    ["6% of the picture outside the boxes differs", w({ look: { ...CREW_OK.look, control: { changed: 210000, total: 3500000 } } }), "crew_seen"],
    ["no picture without the crew", w({ look: { ...CREW_OK.look, control: null } }), "crew_seen"],
    ["no box for the named crew member (a run from before 2026-11-21)", w({ look: { ...CREW_OK.look, seen: [{ ...CREW_OK.look.seen[0], rect: null, drawn: null }] } }), "crew_seen"],
    ["the camera facing away from the crew", w({ look: { ...CREW_OK.look, cam: [91, 1.7, 58, Math.PI, 0] } }), "crew_seen"],
    // The review of increment 3, findings 13 to 16: guards no case above could fail.
    // A crew member named and in front, with a crew figure under the name, but drawn NORTH of the
    // Commons (outside its box): not seen in the Commons.
    ["the named crew member drawn outside the Commons, in front of the camera", w({ look: { ...CREW_OK.look, seen: [{ ...CREW_OK.look.seen[0], pos: [91, 1, 15] }] } }), "crew_seen"],
    // The ship's plots unknown: nothing can be judged against them.
    ["the ship's plots unknown", w({ plots: [] }), "crew_never_on_a_plot"],
    // One crew figure 1 m outside the Commons (x 100, its box ends at 99) for ONE frame in the
    // middle of the look: judged over every frame, with a centimetre of slack, not the last frame.
    [
      "a crew figure 1 m outside the Commons for one middle frame of the look",
      w({ look: { ...CREW_OK.look, frames: crewFrames(30).map((fr, k) => (k === 15 ? { ...fr, crew: fr.crew.map((c, i) => (i === 2 ? { ...c, pos: [100, 1, 50] } : c)) } : fr)) } }),
      "crew_in_the_commons",
    ],
    // As few changed pixels in the box as a moving name leaves: not a figure. Pinned as a number,
    // not as CREW_MIN_PX - 1, so lowering the constant fails here.
    ["20 changed pixels in the box (a name moving, no figure)", w({ look: { ...CREW_OK.look, seen: [{ ...CREW_OK.look.seen[0], drawn: 20 }] } }), "crew_seen"],
    // A crew figure drawn 0.1 m from the room block's east wall, in one frame of the walk at home:
    // in the Commons, on no plot, and only this check sees it (finding 15).
    [
      "a crew figure drawn in the room block's wall",
      w({ recordings: recs(crewFrames(60).map((fr, k) => (k === 30 ? { ...fr, crew: fr.crew.map((c, i) => (i === 4 ? { ...c, pos: [85.1, 1, 40] } : c)) } : fr))) }),
      "crew_clear_of_walls",
    ],
    ["the ship's walls unknown", w({ walls: null }), "crew_clear_of_walls"],
    // After the step back in, net::sync stood only five of the six crew again (finding 16).
    [
      "one crew member never drawn again after the step back in",
      w({ recordings: CREW_OK.recordings.map((r) => (r.after === "the step back in" ? { ...r, frames: crewFrames(20, CREW_AT.slice(0, 5)) } : r)) }),
      "crew_back_after_rejoin",
    ],
    ["nothing recorded after the step back in or Respawn", w({ recordings: CREW_OK.recordings.filter((r) => !r.after) }), "crew_back_after_rejoin"],
    // From one end of the ship the relay tells of the crew at work within its view (2026-12-23): five
    // are asked for and five drawn, but one of them is not one of the five.
    [
      "a crew member in view never drawn again after the step back in, another in its place",
      w({ recordings: CREW_OK.recordings.map((r) => (r.after === "the step back in" ? { ...r, frames: crewFrames(20, CREW_AT.slice(1)), expect: CREW_AT.slice(0, 5).map((c) => c[1]) } : r)) }),
      "crew_back_after_rejoin",
    ],
    [
      "nobody in view after the step back in, so nothing was asked for",
      w({ recordings: CREW_OK.recordings.map((r) => (r.after === "the step back in" ? { ...r, frames: crewFrames(20, []), expect: [] } : r)) }),
      "crew_back_after_rejoin",
    ],
  ]) {
    const r = judgeCrew(bad);
    const failed = r.checks.filter((c) => !c.ok).map((c) => c.id);
    const ids = Array.isArray(id) ? id : [id];
    assert.deepEqual(failed, ids, `${what} should fail ${ids.join(" and ")} (only); failed: ${failed.join(", ") || "nothing"}`);
  }
  assert.equal(judgeCrew({ recordings: [], plots: CREW_PLOTS, commons: CREW_COMMONS, expectCrew: 6, look: null }).pass, false, "a run that recorded nothing fails");
});

// The far end of the mess hall is past the relay's view from the first home on the ring, so the crew
// drawn there are the ones within it: five of the six, by name, is a pass where the relay tells of five.
test("crew: after the step back in, the crew asked for are the ones in the relay's view of there", () => {
  const five = { frames: crewFrames(20, CREW_AT.slice(0, 5)), expect: CREW_AT.slice(0, 5).map((c) => c[1]) };
  const r = judgeCrew({ ...CREW_OK, recordings: CREW_OK.recordings.map((x) => (x.after ? { ...x, ...five } : x)) });
  assert.ok(r.pass, explain(r));
  assert.match(r.checks.find((c) => c.id === "crew_back_after_rejoin").detail, /5 crew drawn over 20 frames, 5 at work within the relay's view of there/);
});

// The review of increment 3, finding 13: guards of judgeCrew that survived every case above (a
// scratch copy stayed green with each removed). Seen red 2026-10-04 by putting each mutation back
// into a copy of the judge and running this file against it; every one now fails a case here or
// in the table above, e.g. (a) crew_seen without its in-the-Commons term: "the named crew member
// drawn outside the Commons, in front of the camera should fail crew_seen (only); failed:
// nothing"; (e) CREW_MIN_PX = 1: "20 crew-amber pixels under the name (stray pixels, no figure)
// should fail crew_seen (only); failed: nothing" (the same case counts changed pixels since
// 2026-11-21); (f) no rows passing: "with no crew drawn,
// crew_never_on_a_plot passed". The two new checks went red the same way with their guards out
// ("a crew figure drawn in the room block's wall should fail crew_clear_of_walls (only); failed:
// nothing", "nothing recorded after the step back in or Respawn should fail
// crew_back_after_rejoin (only); failed: nothing").
test("crew: no crew drawn at all still fails crew_never_on_a_plot on its own", () => {
  const empty = CREW_OK.recordings.map((r) => ({ ...r, frames: r.frames.map((fr) => ({ ...fr, crew: [] })) }));
  const r = judgeCrew({ ...CREW_OK, recordings: empty });
  const failed = r.checks.filter((c) => !c.ok).map((c) => c.id);
  assert.ok(failed.includes("crew_never_on_a_plot"), `with no crew drawn, crew_never_on_a_plot passed: failed ${failed.join(", ")}`);
  assert.ok(failed.includes("crew_clear_of_walls"), `with no crew drawn, crew_clear_of_walls passed: failed ${failed.join(", ")}`);
});

test("crew: the picture's thresholds are pinned (20 changed pixels fail, 150 pass; 2% outside the boxes)", () => {
  const at = (drawn) => judgeCrew({ ...CREW_OK, look: { ...CREW_OK.look, seen: [{ ...CREW_OK.look.seen[0], drawn }] } }).checks.find((c) => c.id === "crew_seen").ok;
  assert.equal(at(20), false, "20 changed pixels counted as a crew figure seen");
  assert.equal(at(150), true, "150 changed pixels (a figure 35 m away is over 400) not counted as a crew figure seen");
  assert.equal(CREW_MIN_PX, 150);
  assert.equal(CREW_DIFF_MIN, 24);
  assert.equal(CREW_SHIFT_PX, 2);
  assert.equal(CREW_OUTSIDE_MAX, 0.05);
});

test("crew: a wall's distance is across the floor, to the nearest point of the segment", () => {
  assert.equal(CREW_WALL_CLEAR_M, 0.3);
  assert.ok(Math.abs(wallDistXZ([85.1, 1, 40], [85, 29, 85, 49]) - 0.1) < 1e-9);
  assert.ok(Math.abs(wallDistXZ([85, 1, 52], [85, 29, 85, 49]) - 3) < 1e-9, "past the wall's end, the distance is to its end");
  assert.ok(Math.abs(wallDistXZ([3, 7, 4], [0, 0, 0, 0]) - 5) < 1e-9, "a wall of no length is a point");
});

// WHAT THE CREW'S FIGURES CHANGE IN THE PICTURE (2026-11-21): the crew wear people's clothes
// now (crew.png of 20261121-180656: blue tops, dark trousers, skin), so the judge counts the
// pixels inside each crew member's box that the picture with the crew and the same view without
// them differ by, whatever the colour, and the same count outside every box as a control.
// Seen red 2026-11-21 with the amber judge on that run's crew.png (crew_seen in the walker-first
// and game-first orders): "NO crew figure visible ... Crewmate Nia named on screen at x 1642,
// drawn (92.0, 1.0, 56.0) 26 deg off the view, 0 crew-amber px under the name (fewer than 150)",
// with Nia two metres from the camera filling the picture; and the new count's own red, with
// no crew in either picture: 0 px in every box (below), and on a real run (20261121-224935
// walker-first, re-judged with crew_without.png standing in for crew.png): "NO crew figure seen
// ... 0 px changed in its box (fewer than 150)" for all six. The first real runs also failed the
// pixel-for-pixel control (6.75% and 3.08% of the picture outside the boxes differing, every edge
// moved a pixel or two), which is why a pixel is matched within CREW_SHIFT_PX.
test("crew: a figure is what the two pictures differ by inside its box, whatever it wears", () => {
  const W = 400;
  const H = 300;
  const blank = () => {
    const img = { width: W, height: H, rgba: new Uint8Array(W * H * 4) };
    // A grey deck and a slate wall, as the Commons draws them.
    for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) img.rgba.set(y < 150 ? [90, 96, 112, 255] : [181, 186, 192, 255], (y * W + x) * 4);
    return img;
  };
  const paint = (img, [x0, y0, x1, y1], c) => {
    for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) img.rgba.set([...c, 255], (y * W + x) * 4);
  };
  const without = blank();
  // Today's crew member: a blue top over dark trousers, skin above; and an old amber box figure.
  const withBlue = blank();
  paint(withBlue, [100, 60, 130, 90], [200, 160, 140]);
  paint(withBlue, [95, 90, 135, 150], [35, 55, 160]);
  paint(withBlue, [98, 150, 132, 220], [25, 25, 30]);
  const withAmber = blank();
  paint(withAmber, [95, 60, 135, 220], [176, 151, 71]);
  const box = [90, 55, 140, 225];
  assert.equal(crewDrawnPixels(withBlue, without, box).count, 30 * 30 + 40 * 60 + 34 * 70, "the blue-clad figure's every pixel counts");
  assert.equal(crewDrawnPixels(withAmber, without, box).count, 40 * 160, "an amber box figure counts too");
  // No crew in the picture: nothing changed, in the box or out of it (the new count's red).
  assert.equal(crewDrawnPixels(without, blank(), box).count, 0, "a picture with no crew in it counted a figure");
  assert.equal(crewDrawnPixels(withBlue, without, [300, 55, 350, 225]).count, 0, "nothing counted in a box where no figure stands");
  assert.equal(crewDrawnPixels(withBlue, without, null).count, 0, "no box, nothing counted");
  assert.equal(crewDrawnPixels(withBlue, { ...without, width: 399 }, box).count, 0, "pictures of two sizes compare nothing");
  // A grey a few levels off (the same view drawn twice) is not a change.
  const nudged = blank();
  for (let i = 0; i < nudged.rgba.length; i += 4) nudged.rgba[i] += CREW_DIFF_MIN;
  assert.equal(crewDrawnPixels(nudged, without, box).count, 0, `${CREW_DIFF_MIN} levels counted as a change`);
  // The same view drawn twice moves its edges by a pixel or two (the first real runs): a deck
  // grid of thin dark lines drawn 2 px over counts nothing, in the box or out of it, and the figure
  // still counts all but its outermost pixels.
  const grid = (off) => {
    const img = blank();
    for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) if ((x + off) % 16 < 2 || (y + off) % 16 < 2) img.rgba.set([30, 34, 40, 255], (y * W + x) * 4);
    return img;
  };
  const jittered = grid(2);
  assert.ok(crewDrawnPixels(grid(0), jittered, box).count === 0, "an edge 2 px over counted as a figure");
  // (Only the picture's own border, where the line moved out of the frame, keeps a few.)
  const edges = crewPictureControl(grid(0), jittered, [box]);
  assert.ok(edges.changed / edges.total < 0.02, "edges 2 px over counted outside the boxes: " + edges.changed + " of " + edges.total);
  // The control: outside the box, the figure picture is the same view; a light that changed (every
  // pixel 40 levels brighter) is not.
  const ctl = crewPictureControl(withBlue, without, [box]);
  assert.deepEqual(ctl, { changed: 0, total: W * H - 50 * 170 });
  const brighter = blank();
  for (let i = 0; i < brighter.rgba.length; i += 4) for (let c = 0; c < 3; c++) brighter.rgba[i + c] = Math.min(255, brighter.rgba[i + c] + 40);
  const lit = crewPictureControl(withBlue, brighter, [box]);
  assert.ok(lit.changed / lit.total > CREW_OUTSIDE_MAX, `a changed light passed as one view: ${lit.changed} of ${lit.total}`);
  assert.equal(crewPictureControl(withBlue, null, [box]), null);
});

// ── Increment 4: the relay's speed check ────────────────────────────────────────────────────

const { judgeJump, judgeHonestMoves, bankedAllowanceM } = require("../lib/copresence-judge.js");

// The relay's allowance, read from its own rules file: 25 m/s x 1.25 x 1.5 s + 1 m.
test("jump: the allowance is read from the relay's rules file", () => {
  const ron = require("fs").readFileSync(require("path").join(__dirname, "..", "..", "data", "ship", "shared_world.ron"), "utf8");
  assert.ok(Math.abs(bankedAllowanceM(ron) - (25 * 1.25 * 1.5 + 1)) < 1e-9, `the shipped rules allow ${bankedAllowanceM(ron)} m`);
  assert.equal(bankedAllowanceM("( moving: ( on_foot_mps: 25.0 ) )"), null, "a number missing reads as unknown");
});

// What a good run of the jump leg records: the game stood at the crew look, jumped 138 m to the
// far end of First Street, was corrected back, and its nudge reached the walker.
const goodJump = () => ({
  from: [91, 1.7, 58],
  held: [91, 1.7, 58],
  target: [66, 1.7, 194],
  allowance_m: 47.875,
  before: { count: 0, applied: 0, last: null, walking: false },
  after: { count: 1, applied: 1, last: { seq: 1, at: [91, 1.7, 58], from: [66, 1.7, 194], reason: "too_fast" }, walking: false },
  camera: [91, 1.7, 58],
  relayedAfterJump: [[91, 1.7, 58]],
  nudged: [90, 1.7, 58],
  seen: [[90.4, 1.7, 58], [90, 1.7, 58]],
  notices: ["The server put you back where it last saw you: that move was faster than anyone can go aboard."],
});
const jumpCheck = (j, id) => judgeJump(j).checks.find((c) => c.id === id);

test("jump: a good run passes every check", () => {
  const r = judgeJump(goodJump());
  assert.ok(r.pass, r.checks.filter((c) => !c.ok).map((c) => `${c.id}: ${c.detail}`).join("\n"));
  assert.deepEqual(r.checks.map((c) => c.id), ["jump_far_enough", "jump_corrected", "jump_corrected_once", "jump_said_once", "jump_stands_where_held", "jump_never_relayed", "jump_moves_reach_others"]);
});

// Each way a broken build shows, failing its own check and no other where the record allows.
test("jump: the old relay's silent refusal FAILS: no correction, and frozen", () => {
  const j = goodJump();
  // The 100 m rule refused the 138 m jump without a word: no correction, the game left standing
  // at the jump's target, and every update after it refused.
  j.after = { count: 0, applied: 0, last: null, walking: false };
  j.camera = j.target.slice();
  j.seen = [];
  const r = judgeJump(j);
  assert.equal(jumpCheck(j, "jump_corrected").ok, false, jumpCheck(j, "jump_corrected").detail);
  assert.equal(jumpCheck(j, "jump_stands_where_held").ok, false);
  assert.equal(jumpCheck(j, "jump_moves_reach_others").ok, false);
  assert.equal(jumpCheck(j, "jump_never_relayed").ok, true, "nothing leaked: the relay refused it");
  assert.equal(r.pass, false);
});

test("jump: a game that ignores the correction FAILS where it stands and frozen", () => {
  const j = goodJump();
  j.after = { count: 0, applied: 0, last: null, walking: false };
  j.camera = [66, 1.7, 194];
  j.seen = [];
  assert.equal(jumpCheck(j, "jump_corrected").ok, false);
  assert.equal(jumpCheck(j, "jump_stands_where_held").ok, false);
  assert.equal(jumpCheck(j, "jump_moves_reach_others").ok, false);
});

test("jump: a relay that passes the jump on FAILS never_relayed", () => {
  const j = goodJump();
  j.relayedAfterJump = [[91, 1.7, 58], [66.2, 1.7, 193.8]];
  assert.equal(jumpCheck(j, "jump_never_relayed").ok, false, jumpCheck(j, "jump_never_relayed").detail);
  assert.equal(judgeJump(j).checks.filter((c) => !c.ok).length, 1, "and nothing else");
});

test("jump: a correction to the wrong place, or for another reason, FAILS corrected", () => {
  const wrong = goodJump();
  wrong.after.last.at = [70, 1.7, 100];
  assert.equal(jumpCheck(wrong, "jump_corrected").ok, false);
  const reason = goodJump();
  reason.after.last.reason = "link_unknown";
  assert.equal(jumpCheck(reason, "jump_corrected").ok, false);
});

test("jump: a jump the relay would have taken anyway means nothing: FAILS far_enough", () => {
  const j = goodJump();
  j.after.last.from = [91, 1.7, 98]; // the game's own record: 40 m, inside the 47.9 m a player can bank
  assert.equal(jumpCheck(j, "jump_far_enough").ok, false, jumpCheck(j, "jump_far_enough").detail);
  const unknown = goodJump();
  unknown.allowance_m = null;
  assert.equal(jumpCheck(unknown, "jump_far_enough").ok, false, "an allowance not recorded fails");
});

test("jump: nothing recorded fails", () => {
  const r = judgeJump({});
  assert.equal(r.pass, false);
  assert.ok(r.checks.every((c) => c.ok === false), r.checks.map((c) => `${c.id} ${c.ok}`).join(", "));
});

test("honest moves: only the jump's correction, and no walker's, passes", () => {
  assert.ok(judgeHonestMoves({ gameTotal: 1, fromJump: 1, relaySent: 1, walkerLines: [] }).pass);
  const extra = judgeHonestMoves({ gameTotal: 2, fromJump: 1, relaySent: 2, walkerLines: [] });
  assert.equal(extra.pass, false, "a correction of an honest move of the game");
  assert.match(extra.checks[0].detail, /1 time\(s\) for moves that were not the jump/);
  const walker = judgeHonestMoves({ gameTotal: 1, fromJump: 1, relaySent: 1, walkerLines: ["[TestBotPlots] second-player: corrected to (70.00, 1.70, 60.00) (too_fast, correction 1)"] });
  assert.equal(walker.checks.find((c) => c.id === "moves_walkers_never_corrected").ok, false, "a walker corrected");
  assert.equal(judgeHonestMoves({}).pass, false, "nothing recorded fails");
  assert.ok(judgeHonestMoves({ gameTotal: 0, fromJump: 0, relaySent: 0, walkerLines: [] }).pass, "the guest order: no jump, no correction");
});

// THE REVIEW OF INCREMENT 4, R7: the jump and the run's honest moves are judged on what the game
// itself recorded and on what the relay sent, not on where the rig aimed or on the game's word
// alone. Red checks run 2026-10-04 on the judge, each restored afterwards:
//  - the jump's correction taken whatever the count did: FAILED "a correction left over from
//    before the jump" (the check passed on the stale one, "correction 1 (too_fast) stood the game at
//    (91.00, 1.70, 58.00)");
//  - corrected_once always true: FAILED "two corrections for one jump", "the jump drew 2
//    correction(s)";
//  - said_once always true: FAILED "no sentence on screen, or two", "0 correction notice(s) on
//    screen after it (exactly one sentence)";
//  - far_enough and the leak measured from the rig's target: FAILED far_enough's test and
//    "measured where the game says it landed" ("... 138.3 m across the floor ...");
//  - the relay's count never compared: FAILED "the relay sent the game 2 correction(s) but the
//    game applied 1: a correction was dropped";
//  - a resend counted as a new correction: FAILED "three new corrections; the one sent again is
//    not one".
test("jump: a correction left over from before the jump FAILS corrected", () => {
  const j = goodJump();
  j.before = { count: 1, applied: 1, last: j.after.last, walking: false };
  j.after = { count: 1, applied: 1, last: { seq: 1, at: [91, 1.7, 58], from: [66, 1.7, 194], reason: "too_fast" }, walking: false };
  assert.equal(jumpCheck(j, "jump_corrected").ok, false, jumpCheck(j, "jump_corrected").detail);
  assert.equal(jumpCheck(j, "jump_corrected_once").ok, false, "and no correction this time");
});

test("jump: two corrections for one jump FAIL corrected_once", () => {
  const j = goodJump();
  j.after.count = 2;
  j.after.last.seq = 2;
  assert.equal(jumpCheck(j, "jump_corrected_once").ok, false, jumpCheck(j, "jump_corrected_once").detail);
  assert.equal(jumpCheck(j, "jump_corrected").ok, true);
});

test("jump: no sentence on screen, or two, FAIL said_once", () => {
  const none = goodJump();
  none.notices = [];
  assert.equal(jumpCheck(none, "jump_said_once").ok, false, jumpCheck(none, "jump_said_once").detail);
  const two = goodJump();
  two.notices = [two.notices[0], two.notices[0]];
  assert.equal(jumpCheck(two, "jump_said_once").ok, false);
  const other = goodJump();
  other.notices = ["Saved your home.", other.notices[0]];
  assert.equal(jumpCheck(other, "jump_said_once").ok, true, "other notices do not count");
  const unknown = goodJump();
  delete unknown.notices;
  assert.equal(jumpCheck(unknown, "jump_said_once").ok, false, "not recorded fails");
});

test("jump: measured where the game says it landed, not where the rig aimed", () => {
  // The rig aimed at the far end of First Street, but the game only got 30 m (its own record).
  const short = goodJump();
  short.after.last.from = [91, 1.7, 88];
  assert.equal(jumpCheck(short, "jump_far_enough").ok, false, jumpCheck(short, "jump_far_enough").detail);
  // The jump reached the walker where the game really stood, far from where the rig aimed.
  const leak = goodJump();
  leak.target = [10, 1.7, 10];
  leak.relayedAfterJump = [[66.1, 1.7, 193.9]];
  assert.equal(jumpCheck(leak, "jump_never_relayed").ok, false, jumpCheck(leak, "jump_never_relayed").detail);
});

test("honest moves: a correction the relay sent and the game dropped FAILS", () => {
  const dropped = judgeHonestMoves({ gameTotal: 1, fromJump: 1, relaySent: 2, walkerLines: [] });
  const c = dropped.checks.find((x) => x.id === "moves_relay_sent_what_the_game_took");
  assert.equal(c.ok, false, c.detail);
  assert.match(c.detail, /dropped/);
  const unknown = judgeHonestMoves({ gameTotal: 1, fromJump: 1, walkerLines: [] });
  assert.equal(unknown.checks.find((x) => x.id === "moves_relay_sent_what_the_game_took").ok, false, "not recorded fails");
});

test("the relay's corrections are counted from its log, new ones only, walkers apart", () => {
  const { relayCorrections } = require("../lib/copresence-judge.js");
  const log = [
    "\u001b[2m2026-10-04T23:33:09Z\u001b[0m WARN msg_handlers: Game: corrected ce376ca5469f7fa6.. (correction 1, too_fast): [91.0,1.7,58.0]",
    "WARN msg_handlers: Game: corrected ce376ca5469f7fa6.. (correction 1 sent again, too_fast): [91.0,1.7,58.0]",
    "WARN msg_handlers: Game: corrected b56a11f1cc7ee551.. (correction 1, too_fast): [70.0,1.7,60.0]",
    "WARN msg_handlers: Game: corrected ce376ca5469f7fa6.. (correction 2, editor_off_plot): [91.0,1.7,58.0]",
    "INFO something else",
  ].join("\n");
  assert.equal(relayCorrections(log).total, 3, "three new corrections; the one sent again is not one");
  const game = relayCorrections(log, ["b56a11f1cc7ee551aaaa"]);
  assert.equal(game.total, 2, "the walker's left out by its key");
  assert.deepEqual(game.byKey, { ce376ca5469f7fa6: 2 });
});

// ── The review of increment 4: R1 and R4 ──────────────────────────────────────────────────────
//
// R1: the rig now walks the game onto its home's own teleporter and shuts the build editor away
// from the build spot, each a jump only its declaration explains; R4: every walk of the rig must
// arrive, and a turn in place is never sent from anywhere else. Red checks run 2026-10-04 on the
// judge, each restored afterwards:
//  - a walk that never arrived passing: FAILED "1 of 3 walks never arrived; the first, crew, to
//    (91.00, 1.70, 58.00), stopped at (81.30, 1.70, 48.90)";
//  - a turn from anywhere passing: FAILED "4.5 m off is a teleport, not a turn";
//  - the editor jump's correction count, or the close's place, never compared: FAILED "the relay
//    corrected the game 1 time(s) between the walk and the shut", and at_build_spot "true == false";
//  - the teleporter's arrival, its correction count, or what the walker saw never compared: FAILED
//    each ("the relay corrected the game 1 time(s) from the step onto the pad ...");
//  - the editor target ignoring the allowance: FAILED "no point past a 500 m allowance aboard:
//    says why".

const { turnInPlace, judgeWalks, padApproach, editorJumpTarget, judgeEditorJump, judgeTeleporter } = require("../lib/copresence-judge.js");

test("walks: a turn in place is only one where the camera already stands", () => {
  assert.ok(turnInPlace([76, 1.7, 64.05], "76,1.7,64,3.14159,-0.05").ok, "5 cm off: a turn");
  const far = turnInPlace([74, 1.7, 60], "76,1.7,64,3.14159,-0.05");
  assert.equal(far.ok, false, "4.5 m off is a teleport, not a turn");
  assert.ok(Math.abs(far.off - Math.hypot(2, 4)) < 1e-9);
  assert.equal(turnInPlace(null, "76,1.7,64,0,0").ok, false, "no camera: no turn");
});

test("walks: every walk arrived and every turn was in place, or FAIL", () => {
  const walks = [{ label: "meet", to: [66, 1.7, 40], at: [66, 1.7, 40], ok: true }, { label: "crew", to: [91, 1.7, 58], at: [91, 1.7, 58], ok: true }];
  const turns = [{ pose: "76,1.7,64,3.14,-0.05", at: [76, 1.7, 64], off: 0, ok: true }];
  assert.ok(judgeWalks(walks, turns).pass);
  const short = judgeWalks([...walks, { label: "crew", to: [91, 1.7, 58], at: [81.3, 1.7, 48.9], ok: false }], turns);
  assert.equal(short.checks.find((c) => c.id === "walks_all_arrived").ok, false, short.checks[0].detail);
  assert.match(short.checks[0].detail, /stopped at \(81\.30, 1\.70, 48\.90\)/);
  const refused = judgeWalks(walks, [...turns, { pose: "91,1.7,58,0,-0.05", at: [81.3, 1.7, 48.9], off: 13.7, ok: false }]);
  assert.equal(refused.checks.find((c) => c.id === "walks_turns_in_place").ok, false);
  assert.equal(judgeWalks(null, null).pass, false, "not recorded fails");
  assert.equal(judgeWalks([], []).checks[0].ok, false, "no walk recorded fails");
});

// BUG-165: the game walks a route the way a person does, facing each leg, and turns to the facing
// the rig asked for only at the route's end. FAILED on main (every point of a route was asked the
// end's facing, so at every door the camera turned to it and back again).
const { walkYaw, routeFacings } = require("../lib/copresence-judge.js");

test("walks: a route faces along its legs and turns to the asked facing only at its end", () => {
  assert.deepEqual(routeFacings(3, 3.14159, -0.05), [{ yaw: null, pitch: 0 }, { yaw: null, pitch: 0 }, { yaw: 3.14159, pitch: -0.05 }], "the doors on the way are walked to facing the leg, level");
  assert.deepEqual(routeFacings(1, 0.5, 0.1), [{ yaw: 0.5, pitch: 0.1 }], "a one-point route is its end");
  assert.deepEqual(routeFacings(0, 0.5, 0.1), []);
});

test("walks: the way a leg looks is the camera's yaw along it", () => {
  // The camera looks along (sin yaw, 0, -cos yaw) (renderer/camera.rs forward).
  assert.equal(walkYaw([0, 1.7, 0], [0, 1.7, -5]), 0, "north (-z) is yaw 0");
  assert.ok(Math.abs(walkYaw([0, 1.7, 0], [5, 1.7, 0]) - Math.PI / 2) < 1e-12, "east (+x) a quarter turn");
  assert.ok(Math.abs(Math.abs(walkYaw([0, 1.7, 0], [0, 1.7, 5])) - Math.PI) < 1e-12, "south (+z) a half turn");
  assert.ok(Math.abs(walkYaw([1, 0, 1], [-4, 9, 1]) + Math.PI / 2) < 1e-12, "west, whatever the height");
  assert.equal(walkYaw([3, 1.7, 3], [3.01, 1.7, 3.02], 0.7), 0.7, "a leg of 2 cm has no way to look: as the camera was");
});

const shipReport = () => ({
  places: [
    { id: "zone:commons", kind: "zone", purpose: "commons", min: [65, 0, 20], max: [99, 8, 75], door: null, own: false },
    { id: "zone:street-1", kind: "zone", purpose: "street", min: [65, 0, 85], max: [75, 4, 195], door: null, own: false },
    { id: "plot:p1", kind: "plot", purpose: "home", min: [0, 0, 0], max: [55, 3, 89], door: [53.5, 1.7, 40.5], own: true },
  ],
  doors: [
    { from: "zone:commons", to: "zone:street-1", axis: "z", lat: 70, mouths: [[70, 0, 75], [70, 0, 85]], steps: [[70, 1.7, 74], [70, 1.7, 86]], tube: [[69, 0, 75], [71, 3, 85]] },
    { from: "plot:p1", to: "zone:commons", axis: "x", lat: 40, mouths: [[55, 0, 40], [65, 0, 40]], steps: [[54, 1.7, 40], [66, 1.7, 40]], tube: [[55, 0, 39], [65, 3, 41]] },
  ],
  // The walls by storey (ship homes increment 7): this made-up ship has only the deck.
  storeys: [
    {
      floor: 0,
      walls: [[65, 20, 99, 20], [99, 20, 99, 75], [65, 75, 69, 75], [71, 75, 99, 75], [65, 20, 65, 39], [65, 41, 65, 75], [65, 85, 65, 195], [75, 85, 75, 195], [65, 195, 75, 195], [65, 85, 69, 85], [71, 85, 75, 85]],
    },
  ],
});

test("editor jump: the walk goes past one update's allowance, inside the 90 m, through the doors", () => {
  const r = shipReport();
  const t = editorJumpTarget(r, [53.5, 1.7, 40.5], 47.875);
  assert.ok(!t.error, t.error);
  assert.ok(t.dist > 47.875 + 5 && t.dist < 80, `${t.dist.toFixed(1)} m from the build spot`);
  assert.ok(Math.abs(t.dist - 60) < 2, "about 60 m");
  assert.ok(r.storeys[0].walls.every((w) => wallDistXZ(t.at, w) >= 1), "clear of every wall");
  assert.deepEqual(t.route[t.route.length - 1], t.at, "the route ends there");
  assert.ok(editorJumpTarget(r, [53.5, 1.7, 40.5], 500).error, "no point past a 500 m allowance aboard: says why");
});

test("teleporter: the approach is beside the pad, out of its footprint, on its clearest side", () => {
  const a = padApproach([22.5, 0, 20], [[0, 22, 9, 22], [10.6, 22, 25, 22], [20, 0, 20, 10], [20, 11.6, 20, 22]]);
  assert.deepEqual(a.p, [22.5, 1.7, 18.5], "south of the pad, away from the wall 2 m north");
  assert.ok(a.clear >= 1.5);
});

const goodEditorJump = () => ({
  buildSpot: [53.5, 1.7, 40.5],
  walkedTo: [72.5, 1.7, 97.5],
  toggled: true,
  camera: [53.5, 1.7, 40.5],
  seen: [[53.5, 1.7, 40.5]],
  before: { count: 1, applied: 1 },
  after: { count: 1, applied: 1 },
  allowance_m: 47.875,
});
const ejCheck = (e, id) => judgeEditorJump(e).checks.find((c) => c.id === id);

test("editor jump: a good run passes every check", () => {
  const r = judgeEditorJump(goodEditorJump());
  assert.ok(r.pass, r.checks.filter((c) => !c.ok).map((c) => `${c.id}: ${c.detail}`).join("\n"));
  assert.deepEqual(r.checks.map((c) => c.id), ["editorjump_far_enough", "editorjump_toggled", "editorjump_at_build_spot", "editorjump_relayed", "editorjump_never_corrected"]);
});

test("editor jump: a relay that corrects the declared close FAILS, and so does every way it shows", () => {
  // The declaration lost: the relay corrects the 60 m close; the game stands back where it walked.
  const lost = goodEditorJump();
  lost.after = { count: 2, applied: 2 };
  lost.camera = lost.walkedTo.slice();
  lost.seen = [];
  assert.equal(ejCheck(lost, "editorjump_never_corrected").ok, false, ejCheck(lost, "editorjump_never_corrected").detail);
  assert.equal(ejCheck(lost, "editorjump_at_build_spot").ok, false);
  assert.equal(ejCheck(lost, "editorjump_relayed").ok, false);
  const near = goodEditorJump();
  near.walkedTo = [70, 1.7, 60];
  assert.equal(ejCheck(near, "editorjump_far_enough").ok, false, "a close the allowance would have taken means nothing");
  const shut = goodEditorJump();
  shut.toggled = false;
  assert.equal(ejCheck(shut, "editorjump_toggled").ok, false);
  assert.equal(judgeEditorJump({}).pass, false, "nothing recorded fails");
});

const goodTele = () => ({
  link: { zone: "home", from: "teleporter-1", to: "teleporter-2", from_at: [22.5, 0, 20], to_at: [31, 0, 80], reach_m: 0.79 },
  camera: [31, 1.7, 80],
  seen: [[31, 1.7, 80]],
  before: { count: 1, applied: 1 },
  after: { count: 1, applied: 1 },
  allowance_m: 47.875,
});
const teleCheck = (t, id) => judgeTeleporter(t).checks.find((c) => c.id === id);

test("teleporter: a good run passes every check", () => {
  const r = judgeTeleporter(goodTele());
  assert.ok(r.pass, r.checks.filter((c) => !c.ok).map((c) => `${c.id}: ${c.detail}`).join("\n"));
  assert.deepEqual(r.checks.map((c) => c.id), ["tele_far_enough", "tele_arrived", "tele_relayed", "tele_never_corrected"]);
});

test("teleporter: a relay that corrects the declared jump FAILS, and so does every way it shows", () => {
  // The declaration lost: the relay corrects the 60.6 m jump and stands the game back at the west pad.
  const lost = goodTele();
  lost.after = { count: 2, applied: 2 };
  lost.camera = [22.5, 1.7, 19.8];
  lost.seen = [];
  assert.equal(teleCheck(lost, "tele_never_corrected").ok, false, teleCheck(lost, "tele_never_corrected").detail);
  assert.equal(teleCheck(lost, "tele_arrived").ok, false);
  assert.equal(teleCheck(lost, "tele_relayed").ok, false);
  const never = goodTele();
  never.camera = [22.5, 1.7, 18.5];
  assert.equal(teleCheck(never, "tele_arrived").ok, false, "a pad that never jumped");
  const near = goodTele();
  near.link = { ...near.link, to_at: [22.5, 0, 50] };
  near.camera = [22.5, 1.7, 50];
  near.seen = [[22.5, 1.7, 50]];
  assert.equal(teleCheck(near, "tele_far_enough").ok, false, "a jump the allowance would have taken means nothing");
  assert.equal(judgeTeleporter({}).pass, false, "nothing recorded fails");
});

// ── A STARVED MACHINE IS NOT A REGRESSION (BUG-161) ─────────────────────────
//
// v0.1459.0's first --plots runs, with ten agents compiling, drew the game at 6 to 16 fps with
// single frames of 160 to 488 ms, and three of six orders FAILED steady_speed or
// meet_steady_speed (1.1 to 2.4 m/s for 1.4). Rerun with the builds held at BelowNormal, 88/88.
// A check that fails on a busy machine teaches people to rerun it until it is green, so the
// judge now tells the two apart: an out-of-band frame that comes right after a frame longer than
// the drawing keeps in hand is the machine (the drawing catching up), and when EVERY
// out-of-band frame is one of those, steady_speed is CONTAMINATED: not judged, and never a pass.
// One out-of-band frame away from every stall, and it is still a FAIL.
//
// Red, run 2026-10-20 against the judge before the fix, each test exactly as it stands:
//   "a capture with 400 ms frames" FAILED: "a starved capture must read contaminated, not FAIL:
//     per-frame speed 1.190 to 2.154 m/s (median 1.410), walker 1.400 m/s, allowed 1.260 to
//     1.540; 19 of 66 frames outside, ..." (undefined == true)
//   "the real starved captures of 2026-10-05" FAILED: "20261005-055745-plots-game-first home:
//     contaminated, not FAIL: per-frame speed 1.157 to 2.448 m/s (median 1.468), ...; 12 of 31
//     frames outside, ..."
//   "the stall limits are src/net/sync.rs's own numbers" FAILED: "a stall is a frame longer than
//     the drawing keeps in hand" (undefined == 0.15)
//   "what a verdict adds up to" FAILED: "TypeError: outcomeOf is not a function"
//   The two that guard the other direction failed then only on what did not exist yet
//   (outcomeOf, the "did not: the drawing" wording); their steady_speed assertions (ok false,
//   not contaminated) held, as they must.
// Red against the FIX, with the limits sabotaged through a --require preload (source untouched):
//   STALL_RECOVERY_S = Infinity: "a starved capture whose speed is wrong away from every stall"
//     FAILED "a real regression on a busy machine must still FAIL, not hide as contaminated:
//     NOT JUDGED, ... every one of the 63 frames outside the band came within Infinity s ..."
//   STALL_FRAME_S = 0: "a normal capture with a genuinely wrong speed" FAILED "a real regression
//     on a quiet machine must FAIL, not read contaminated: NOT JUDGED, ... 100 frame(s) over the
//     0 ms the drawing keeps in hand ..."
//   (and the sync.rs test with each: the judge's numbers no longer the drawing's.)

const { outcomeOf, OUTCOME_EXIT, checkWord, outcomeLine } = require("../lib/copresence-judge.js");

/** Frame times like `frameTimes` (20 to 45 ms), but with a `stallS` frame every `everyS`
 *  seconds from `fromS` on: a machine starved by a dozen builds, the way the 2026-10-05
 *  recordings go (frames of 160 to 488 ms between runs of ordinary ones). */
function starvedTimes(seconds, { fromS = APPEAR_S + 1, everyS = 0.9, stallS = 0.4, seed = 11 } = {}) {
  const r = rng(seed);
  const out = [];
  let next = fromS;
  for (let t = 0; t < seconds; ) {
    let dt = 0.02 + 0.025 * r();
    if (t >= next) {
      dt = stallS;
      next = t + stallS + everyS;
    }
    t += dt;
    out.push(t);
  }
  return out;
}

/** What src/net/sync.rs draws across a stall of the whole machine: the buffer runs dry, the
 *  figure walks on for at most MAX_EXTRAPOLATION_S and then holds, so the frame that ends the
 *  stall shows it `catchS` of walking behind; the frames after it blend that back with
 *  BLEND_BACK_S (0.1 s), running fast while they do. `rate` scales the whole drawing (1 = the
 *  walker's real speed): a real regression on top of the stalls. */
function drawnAcrossStalls(times, { catchS = 0.06, rate = 1 } = {}) {
  const ends = [];
  for (let i = 1; i < times.length; i++) if (times[i] - times[i - 1] > 0.15) ends.push(times[i]);
  const lag = (t) => ends.filter((e) => e <= t).reduce((acc, e) => acc + catchS * Math.exp(-(t - e) / 0.1), 0);
  return (t) => (t < APPEAR_S ? null : walkerAt(rate * (t - APPEAR_S) - DELAY_S - lag(t)));
}

test("RED: a capture with 400 ms frames (a starved machine) is CONTAMINATED, not FAIL", () => {
  const times = starvedTimes(RECORD_S);
  const r = judge(framesFrom(times, drawnAcrossStalls(times)));
  const c = check(r, "steady_speed");
  assert.equal(c.contaminated, true, `a starved capture must read contaminated, not FAIL: ${c.detail}`);
  assert.equal(c.ok, false, "contaminated is never a pass");
  assert.equal(r.pass, false, "the run is not a pass");
  assert.equal(r.contaminated, true, explain(r));
  // Only the speed was disturbed: the other checks still judge, and pass.
  assert.deepEqual(r.checks.filter((x) => !x.ok).map((x) => x.id), ["steady_speed"], explain(r));
  // The reader is told why, in the machine's own numbers: the frame rate and the longest frame.
  assert.match(c.detail, /frames a second/, c.detail);
  assert.match(c.detail, /longest frame 400 ms/, c.detail);
  assert.match(c.detail, /^NOT JUDGED/, c.detail);
  assert.equal(outcomeOf(r.checks), "contaminated");
  assert.notEqual(OUTCOME_EXIT[outcomeOf(r.checks)], 0, "a contaminated run never exits 0");
});

test("a normal capture with a genuinely wrong speed still FAILS steady_speed (never contaminated)", () => {
  // The drawing 15% fast, on the ordinary frames of a background game (none over 150 ms):
  // exactly what steady_speed exists to catch.
  const r = judge(framesFrom(frameTimes(RECORD_S), (t) => (t < APPEAR_S ? null : walkerAt(1.15 * (t - APPEAR_S) - DELAY_S))));
  const c = check(r, "steady_speed");
  assert.equal(c.ok, false, c.detail);
  assert.ok(!c.contaminated, `a real regression on a quiet machine must FAIL, not read contaminated: ${c.detail}`);
  assert.equal(outcomeOf(r.checks), "fail");
});

test("a starved capture whose speed is wrong away from every stall still FAILS", () => {
  // The same 400 ms stalls, and the drawing 15% fast everywhere: most of its out-of-band frames
  // are nowhere near a stall, so this is the drawing, whatever the machine was doing.
  const times = starvedTimes(RECORD_S);
  const r = judge(framesFrom(times, drawnAcrossStalls(times, { rate: 1.15 })));
  const c = check(r, "steady_speed");
  assert.equal(c.ok, false, c.detail);
  assert.equal(!!c.contaminated, false, `a real regression on a busy machine must still FAIL, not hide as contaminated: ${c.detail}`);
  assert.match(c.detail, /did not: the drawing, not the machine/, c.detail);
  assert.equal(outcomeOf(r.checks), "fail");
});

test("a starved capture whose drawing kept the walker's speed still PASSES", () => {
  // Contamination only ever stands in for a FAIL: frames that stayed in the band through the
  // stalls passed the harder test, and a pass is a pass.
  const times = starvedTimes(RECORD_S);
  const r = judge(framesFrom(times, smooth));
  assert.equal(check(r, "steady_speed").ok, true, explain(r));
  assert.ok(!check(r, "steady_speed").contaminated);
  assert.ok(r.pass, explain(r));
});

test("RED: the real starved captures of 2026-10-05 are contaminated; the rerun with builds held passes", () => {
  // scripts/tests/fixtures/copresence-starved-2026-10-05.json: the four legs that failed
  // steady_speed while ten builds compiled (the BUG-161 report), and the rerun with every build
  // held at BelowNormal, cut from the rig's own recordings and judged exactly as the rig does.
  const fx = JSON.parse(require("node:fs").readFileSync(require("node:path").join(__dirname, "fixtures", "copresence-starved-2026-10-05.json"), "utf8"));
  assert.equal(fx.legs.length, 5);
  for (const leg of fx.legs) {
    const r = judgeCopresence({ frames: leg.frames, walker: leg.walker, line: leg.line, speed: leg.speed, onLineEpochMs: leg.leg_start_epoch_ms, fromEpochMs: leg.leg_start_epoch_ms, checkView: leg.check_view });
    const c = check(r, "steady_speed");
    const name = `${leg.run} ${leg.leg}`;
    if (leg.note === "starved") {
      assert.equal(c.contaminated, true, `${name}: contaminated, not FAIL: ${c.detail}`);
      assert.equal(c.ok, false, `${name}: never a pass`);
      assert.deepEqual(r.checks.filter((x) => !x.ok).map((x) => x.id), ["steady_speed"], `${name}\n${explain(r)}`);
      assert.match(c.detail, /frames a second, longest frame \d+ ms/, `${name}: ${c.detail}`);
    } else {
      assert.ok(r.pass, `${name} (builds held at BelowNormal) passes\n${explain(r)}`);
    }
  }
});

test("RED: the stall limits are src/net/sync.rs's own numbers", () => {
  // The judge's idea of "a frame long enough to break the interpolation" is the drawing's own
  // numbers, read from the Rust source, so a change there turns this red instead of leaving the
  // judge measuring against a buffer that no longer exists.
  const src = require("node:fs").readFileSync(require("node:path").join(__dirname, "..", "..", "src", "net", "sync.rs"), "utf8");
  const num = (name) => {
    const m = src.match(new RegExp(`const ${name}: f(?:32|64) = ([0-9.]+);`));
    assert.ok(m, `src/net/sync.rs no longer declares ${name}`);
    return Number(m[1]);
  };
  assert.equal(LIMITS.STALL_FRAME_S, num("INTERP_DELAY_S"), "a stall is a frame longer than the drawing keeps in hand");
  assert.ok(Math.abs(LIMITS.STALL_RECOVERY_S - (num("MAX_EXTRAPOLATION_S") + 3 * num("BLEND_BACK_S"))) < 1e-9, "the recovery is the extrapolation cap plus three blend-back time constants");
});

test("RED: what a verdict adds up to: contaminated is shown as such and is never a pass", () => {
  const ok = { id: "seen", ok: true, detail: "" };
  const bad = { id: "on_time", ok: false, detail: "" };
  const starved = { id: "steady_speed", ok: false, contaminated: true, detail: "NOT JUDGED ..." };
  assert.equal(outcomeOf([ok]), "pass");
  assert.equal(outcomeOf([ok, starved]), "contaminated");
  assert.equal(outcomeOf([ok, starved, bad]), "fail", "a real failure beside a starved check is a failure");
  assert.equal(outcomeOf([]), "fail", "no checks at all is not a pass");
  assert.deepEqual(OUTCOME_EXIT, { pass: 0, fail: 2, contaminated: 3 });
  assert.equal(checkWord(ok), "PASS");
  assert.equal(checkWord(bad), "FAIL");
  assert.equal(checkWord(starved), "CONTAMINATED");
  const line = outcomeLine("RESULT: ", [ok, starved], "co-presence checks");
  assert.match(line, /^RESULT: CONTAMINATED {2}1\/2 passed/);
  assert.match(line, /NOT a pass/);
  assert.match(line, /steady_speed/);
  assert.doesNotMatch(line, /PASS {2}/, "never printed as a pass");
  assert.match(outcomeLine("RESULT: ", [ok], "co-presence checks"), /^RESULT: PASS {2}1\/1 co-presence checks passed$/);
  const both = outcomeLine("RESULT: ", [ok, starved, bad], "co-presence checks");
  assert.match(both, /^RESULT: FAIL {2}1\/3 passed; failed: on_time; not judged \(machine starved\): steady_speed$/);
});

// THE FURNITURE AT A WALK'S END (2026-11-14, after BUG-306): the walk stops at every placed piece, so
// the household run refuses before its boots when a piece stands where its walk into her home ends
// (HOUSE_INSIDE, (49, 44) in a homestead's great room, ground floor). RED first: with
// `furnitureNearTargets` returning [] the crate on the spot below is not named. Since 2026-12-18
// (PARKED, the header) the great room is the seed acre's, frozen in scripts/tests/fixtures/
// seed-world.json: the live homestead is a 21 x 34 m cell, so (49, 44) is off it and would be clear
// of anything, a check that could not fail.
const { furnitureNearTargets } = require("../lib/copresence-judge.js");
const HF = require("../lib/home-furniture.js");
const { readBody } = require("../lib/falls-judge.js");
// What re-staging --household must make pass again: its walk's end inside the live home, clear.
test.skip("the --household walk's end stands inside the live homestead, clear of its furniture (PARKED 2026-12-18: the acre's great room went with the seed ship, and --household waits for a spot on the generated ring)", () => {
  const fs = require("node:fs");
  const path = require("node:path");
  const repo = path.join(__dirname, "..", "..");
  const body = readBody(fs.readFileSync(path.join(repo, "crates", "humanity-ship", "src", "wall_collision.rs"), "utf8"));
  const furniture = HF.footprints(HF.readShippedHome(repo));
  const spot = { what: "the walk into her home's end", at: [49, 44], floor: 0 };
  assert.ok(furniture.some((f) => Math.abs(f.centre[0] - spot.at[0]) < 8 && Math.abs(f.centre[1] - spot.at[1]) < 8), "the spot is inside the home, among its furniture");
  assert.deepStrictEqual(furnitureNearTargets([spot], furniture, body), [], "the spot is clear of the homestead's furniture");
});
test("RED: furniture where a walk ends refuses before the boot; the seed acre's spot was clear", () => {
  const fs = require("node:fs");
  const path = require("node:path");
  const repo = path.join(__dirname, "..", "..");
  const body = readBody(fs.readFileSync(path.join(repo, "crates", "humanity-ship", "src", "wall_collision.rs"), "utf8"));
  const furniture = JSON.parse(fs.readFileSync(path.join(__dirname, "fixtures", "seed-world.json"), "utf8")).storeys_tree.furniture;
  assert.ok(furniture.length > 250, `the seed acre's furniture: ${furniture.length} pieces`);
  const spot = { what: "the walk into her home's end", at: [49, 44], floor: 0 };
  assert.deepStrictEqual(furnitureNearTargets([spot], furniture, body), [], "the great room's spot is clear of the homestead's furniture");
  const crate = { id: "crate_test", machine: "crate", label: "Crate", centre: [49.2, 44], half: [0.3, 0.3], yaw: 0, y0: 0, y1: 0.6 };
  const caught = furnitureNearTargets([spot], [...furniture, crate], body);
  assert.strictEqual(caught.length, 1, caught.join("\n"));
  assert.match(caught[0], /^the walk into her home's end: standing at \(49\.00, 44\.00\) comes 0\.00 m from the Crate "crate_test"/);
  assert.deepStrictEqual(furnitureNearTargets([{ ...spot, floor: 3 }], [...furniture, crate], body).filter((p) => p.includes("crate_test")), [], "upstairs, the ground crate is under the knees");
  assert.match(furnitureNearTargets([spot], [], body)[0], /read no furniture/);
  assert.match(furnitureNearTargets([spot], furniture, {})[0], /could not read PLAYER_RADIUS/);
});

// ── Somebody far away is told of less often (2026-12-24, the first run on the ring) ────────────
// Two homes stand 110 m apart there, and the relay sends a row about somebody that far off every
// 0.6 s. The plain rule called the drawing late and backwards at each turn; near by it still holds.
test("near by the plain rule holds; far off the walker may be drawn as much later as the relay is slower", () => {
  const judge = require("../lib/copresence-judge.js");
  const ron = "// within_m: 1.0, every_s: 9.0\npaces: [\n (nearest: 8, within_m: 25.0, every_s: 0.0),\n (nearest: 24, within_m: 80.0, every_s: 0.133),\n],\nothers_every_s: 0.6,";
  assert.deepEqual([5, 25, 26, 80, 81].map((m) => judge.toldEveryS(m, ron)), [0, 0, 0.133, 0.133, 0.6]);
  assert.throws(() => judge.toldEveryS(5, "paces: []"), /no paces/);
  const near = judge.farWalk(6, 1.4);
  assert.equal(near.waitMs, 0);
  assert.equal(near.limits.MAX_LAG_S, judge.LIMITS.MAX_LAG_S);
  assert.equal(near.limits.END_MARGIN_M, judge.LIMITS.END_MARGIN_M);
  const far = judge.farWalk(110, 1.4);
  assert.ok(far.lateS > 0 && far.limits.MAX_LAG_S === judge.LIMITS.MAX_LAG_S + far.lateS, "later by the relay's own pace, no more");
  assert.equal(judge.offTheWay([1, 0, 1], [0, 0, 0], [2, 0, 0]), 1);
});
