// Where the co-presence rig stands (scripts/lib/copresence-stage.js), on the ship the game ships and on
// stages spoiled on purpose. Pure node, no game, no relay: runs in `just rig-tests`.
//
// The ship here is fixtures/door-points-r0-33-0.json: what the running game reports of it from the first home
// plot, written by the game's own code (crates/humanity-ship door_points::write_the_rigs_fixture) and held
// to it by a Rust test (the_rigs_fixture_is_what_the_game_reports). The homes, the furniture, the crew and
// their chores are the tree's own files. So when a home, a wall, a bed or a square changes and takes the
// rig's last clear spot away, this file says so in seconds, where the numbers typed into the script
// before 2026-12-23 said it by naming a floor that was gone.
//
// Every planner here is also given a ship it must refuse, or must stage somewhere else on. The planners'
// answers are judged by plain sums written out again below, not by the planners' own helpers.

const { test } = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");
const CS = require("../lib/copresence-stage.js");
const J = require("../lib/copresence-judge.js");

const REPO = path.resolve(__dirname, "..", "..");
const RING = require("./fixtures/door-points-r0-33-0.json");
// The homes; the parks and commons after them are nobody's. The relay gives out the nearest to the town hall first: the game's own, then
// the one back to back with it.
const HOMES = RING.places.filter((p) => /^plot:r\d+-\d+-\d+$/.test(p.id)).map((p) => p.id);
const FIRST = RING.places.find((p) => p.kind === "plot" && p.own).id;
const SECOND = HOMES.find((id) => id !== FIRST);
const TREE = CS.readTree(REPO);
/** The rig's own line: 6 m in front of the camera, 4 m each way, at walking pace; the walk it is judged
 *  on in one recording. */
const LINE = { distance: 6, radius: 4 };
const VIEW_M = J.inViewM(fs.readFileSync(path.join(REPO, "data", "ship", "shared_world.ron"), "utf8"));
const FAR_M = VIEW_M - J.FAR_VIEW_MARGIN_M;
const ALLOWANCE_M = J.bankedAllowanceM(fs.readFileSync(path.join(REPO, "data", "ship", "shared_world.ron"), "utf8"));
const place = (id) => RING.places.find((p) => p.id === id);
const inside = (p, box, slack = 0) => [0, 2].every((k) => p[k] >= box.min[k] - slack && p[k] <= box.max[k] + slack);
const across = (a, b) => Math.hypot(a[0] - b[0], a[2] - b[2]);
/** The ring's report as the game in another home gives it: which plot is its own. The walls are every
 *  home's, so nothing else of it changes. */
const seenFrom = (id) => ({ ...RING, places: RING.places.map((p) => (p.kind === "plot" ? { ...p, own: p.id === id } : p)) });
/** The report with more walls on the deck. */
const walled = (report, walls) => ({ ...report, storeys: report.storeys.map((s) => (Number(s.floor) === 0 ? { ...s, walls: [...s.walls, ...walls] } : s)) });
/** A closed box of walls round a point, `r` metres each way. */
const boxed = ([x, , z], r) => [
  [x - r, z - r, x + r, z - r],
  [x + r, z - r, x + r, z + r],
  [x + r, z + r, x - r, z + r],
  [x - r, z + r, x - r, z - r],
];
/** The nearest wall to anything on a stage, worked out by walking it: points 5 cm apart along the line
 *  and along the look at each, against every wall of the deck. */
function nearestWall(cam, plan, report) {
  const walls = J.groundWalls(report);
  const walk = (a, b) => Array.from({ length: Math.ceil(across(a, b) / 0.05) + 1 }, (_, k, n = Math.ceil(across(a, b) / 0.05)) => a.map((v, i) => v + ((b[i] - v) * k) / Math.max(1, n)));
  const pts = [...walk(plan.start, plan.end), ...walk(plan.start, plan.end).filter((_, k) => k % 20 === 0).flatMap((p) => walk(cam, p))];
  return Math.min(...pts.map((p) => Math.min(...walls.map((w) => J.wallDistXZ(p, w)))));
}

// ── The numbers the planner takes from the game ──────────────────────────────

test("the eyes, the recording and the crew's names are the game's own numbers", () => {
  const rs = (...p) => fs.readFileSync(path.join(REPO, ...p), "utf8");
  const num = (text, name) => Number((text.match(new RegExp(`const ${name}\\s*:\\s*f(?:32|64)\\s*=\\s*([\\d.]+)`)) || [])[1]);
  assert.equal(CS.EYE_M, num(rs("crates", "humanity-ship", "src", "ship_structure.rs"), "SPAWN_EYE_HEIGHT_M"), "a player spawns with its eyes this high");
  for (const p of RING.places.filter((x) => x.kind === "plot" && x.door)) assert.equal(p.door[1] - p.min[1], CS.EYE_M, `${p.id}'s arrival is at eye height`);
  const cap = num(rs("src", "engine", "ipc.rs"), "REMOTE_RECORD_MAX_S");
  assert.ok(CS.RECORD_MAX_S < cap, `${CS.RECORD_MAX_S} s is asked for of the ${cap} s the game records at most: more comes back cut short`);
});

test("what the tree says of the home a new player is given", () => {
  assert.equal(TREE.home.plotKind, "homestead");
  assert.deepEqual(TREE.home.carries, { animals: true, plants: false }, "starts.ron home_content: the hens, and no potted plants");
  assert.ok(TREE.home.rooms.length > 5 && TREE.home.pieces.length > 10, "its rooms and its furniture");
  assert.ok(TREE.home.planted.length > 0, "its beds");
  assert.equal(TREE.crew.length, 6, "the crew aboard");
  for (const c of CS.crewSites(RING, TREE.crew, TREE.shared)) assert.ok(c.sites.length > 0, `${c.name}'s places of work stand on the ship the game reports`);
});

// ── The walk at home ─────────────────────────────────────────────────────────

test("the walk: a clear stage on the open ground of the game's own plot", () => {
  const t = CS.preflight(RING, TREE, { ...LINE, viewM: FAR_M });
  assert.deepEqual(t.errors, []);
  const { cam, plan, clear } = t.home;
  const own = RING.places.find((p) => p.own);
  for (const [what, p] of [["the camera", cam], ["the line's start", plan.start], ["the line's end", plan.end]]) assert.ok(inside(p, own), `${what} ${p} is on ${own.id}`);
  assert.equal(across(cam, plan.center), LINE.distance, "the line is as far in front as asked");
  const near = nearestWall(cam, plan, RING);
  assert.ok(clear >= CS.STAGE_CLEAR_M && near >= CS.STAGE_CLEAR_M - 1e-6, `everything on it is ${near.toFixed(2)} m from a wall, at least ${CS.STAGE_CLEAR_M}`);
  // The walker comes from the middle of the next home plot, on a line the walk cannot be mistaken for.
  assert.ok(J.approachClear(CS.plotMiddle(place(SECOND)), plan), "its way in never runs along the line");
  // The rig stands the camera there with one `cam` from the arrival, which the relay must let through.
  assert.ok(across(cam, own.door) < ALLOWANCE_M, `${across(cam, own.door).toFixed(1)} m from the arrival, under the relay's ${ALLOWANCE_M.toFixed(1)}`);
});

// One thing in the way at a time. Seen red 2026-12-23: with `legClear` skipping the furniture, "a bench
// along the line moves the stage"; skipping the walls, "a wall across the stage moves it".
test("the walk: what stands on the stage moves it, and a plot with no room left is refused", () => {
  const plan = (report, home = TREE.home) => CS.homeStage(report, home, { ...LINE, from: CS.plotMiddle(place(SECOND)) });
  const was = plan(RING);
  const [x, , z] = was.plan.center;
  const wall = plan(walled(RING, [[x, z - 1, x, z + 1]]));
  assert.ok(!wall.error && nearestWall(wall.cam, wall.plan, walled(RING, [[x, z - 1, x, z + 1]])) >= CS.STAGE_CLEAR_M - 1e-6, "a wall across the stage moves it");
  // A bench: a piece of furniture, which no wall of the report shows.
  // In the home's own metres, and home number 1 stands turned half round, so measured back from the far corner.
  const { max } = RING.places.find((p) => p.own);
  const bench = { ...TREE.home.pieces[0], centre: [max[0] - x, max[2] - z], half: [1.5, 0.4], quat: undefined };
  assert.deepEqual(CS.homeOnPlot([bench], RING.places.find((p) => p.own))[0].centre, [x, z]);
  const moved = plan(RING, { ...TREE.home, pieces: [...TREE.home.pieces, bench] });
  assert.ok(!moved.error, moved.error);
  assert.notDeepEqual([moved.cam, moved.yaw], [was.cam, was.yaw], "a bench along the line moves the stage");
  // Walls every metre across the whole plot: nowhere to stand, and it says how near it came.
  const own = RING.places.find((p) => p.own);
  const fence = Array.from({ length: 56 }, (_, k) => [own.min[0], own.min[2] + k, own.max[0], own.min[2] + k]);
  assert.match(plan(walled(RING, fence)).error, /no room of the homestead without plants holds a clear stage/);
  // Everything planted: nobody walks through the beds.
  assert.match(plan(RING, { ...TREE.home, planted: TREE.home.rooms.map((r) => r.id) }).error, /without plants/);
  assert.match(CS.homeStage(seenFrom("none"), TREE.home, LINE).error, /no plot of its own/);
});

test("a home of an odd row stands turned half round, its rooms and furniture with it", () => {
  const plot = (id) => RING.places.find((p) => p.id === `plot:${id}`);
  const [as, turned] = [plot("r0-32-0"), plot("r0-33-0")];
  const piece = { centre: [3, 5], half: [1, 0.5], y0: 0, y1: 1 };
  assert.deepEqual([as, turned].map((p) => CS.homeOnPlot([piece], p)[0].centre), [[3, 5], [65, 50]]);
  const room = { origin: [2, 0, 4], size: [10, 3, 20] };
  assert.deepEqual(CS.roomOnPlot(room, as), { min: [2, 0, 4], max: [12, 3, 24] });
  assert.deepEqual(CS.roomOnPlot(room, turned), { min: [56, 0, 31], max: [66, 3, 51] });
  // The front doors as the game reports them agree: the design's door, turned with its home.
  for (const p of RING.places.filter((q) => q.kind === "plot" && q.door)) {
    const door = CS.homeOnPlot([{ ...piece, centre: p.door_local }], p)[0].centre;
    assert.ok(Math.hypot(door[0] - p.door[0], door[1] - p.door[2]) < 0.05, `${p.id}: ${door} and ${p.door}`);
  }
});

test("the walk: a spot named by hand is judged, not trusted", () => {
  const at = (cam, yaw) => CS.preflight(RING, TREE, { ...LINE, viewM: FAR_M, asked: { pose: { cam, yaw } } });
  const good = CS.preflight(RING, TREE, { ...LINE, viewM: FAR_M }).home;
  assert.deepEqual(at(good.cam, good.yaw).errors, [], "the planned one, named by hand");
  // The seed ship's, in this rig until 2026-12-18: it is not open ground on any home of the ring.
  assert.equal(at([30, 1.7, 20], 0).errors.length, 1, "the seed ship's vehicle bay is no stage here");
  assert.equal(at(good.cam, 0.4).errors.length, 1, "a yaw no walker can cross is refused");
});

// ── The meeting ──────────────────────────────────────────────────────────────

// Both join orders: the game holds the first home plot, or the second.
for (const [order, game, walker] of [["game-first", FIRST, SECOND], ["walker-first", SECOND, FIRST]]) {
  test(`${order}: both can walk to a clear stage in one shared place, and every later leg has its place`, () => {
    const report = seenFrom(game);
    const t = CS.preflight(report, TREE, { ...LINE, viewM: FAR_M, plots: true });
    assert.deepEqual(t.errors, []);
    const { meet, crew, far } = t;
    const [g, w] = [place(game).door, place(walker).door];
    const walls = J.groundWalls(report);
    assert.ok(meet.place.id.startsWith("zone:") && Number(meet.place.min[1]) === 0, `${meet.place.id} is a shared place on the deck the homes open onto`);
    for (const p of [meet.cam, meet.plan.start, meet.plan.end]) assert.ok(inside(p, meet.place), `${p} is in ${meet.place.id}`);
    assert.ok(nearestWall(meet.cam, meet.plan, report) >= CS.STAGE_CLEAR_M - 1e-6, "nothing stands on the stage");
    // Both walks: from the door, round every wall, wide enough for a body, ending where they should.
    for (const [who, from, route, to] of [["the game", g, meet.game, meet.cam], ["the walker", w, meet.walker, meet.plan.start]]) {
      assert.deepEqual(route.waypoints[route.waypoints.length - 1], to, `${who} ends where it is wanted`);
      assert.equal(J.routeWalls([from, ...route.waypoints], walls), null, `${who}'s way crosses no wall`);
      assert.ok(J.bodyFits([from, ...route.waypoints], walls), `${who}'s way is wide enough for a body`);
      assert.ok(route.doors.length > 0, `${who} goes out through its own door`);
    }
    assert.ok(J.routeClear([w, ...meet.walker.waypoints], meet.plan), "the walker's way in never runs along the line it is judged on");
    // Nobody walks through the camera.
    const legs = [w, ...meet.walker.waypoints];
    for (let k = 1; k < legs.length; k++) assert.ok(J.wallDistXZ(meet.cam, [legs[k - 1][0], legs[k - 1][2], legs[k][0], legs[k][2]]) >= CS.CAMERA_KEEP_M - 1e-6, "the walker keeps clear of the camera");
    // In one recording, at no more than a run.
    const pace = CS.meetPace(meet.walker.length, { speed: 3, maxSpeed: 6, radius: LINE.radius, lineSpeed: 1.4 });
    assert.equal(pace.error, undefined, pace.error);
    assert.ok(pace.recordS <= CS.RECORD_MAX_S);
    // The walker, still at the meeting, sees every leg judged by its log: the far place, and the game's door.
    for (const end of [meet.plan.start, meet.plan.end]) {
      assert.ok(across(far, end) <= FAR_M + 1e-9, `the far place is ${across(far, end).toFixed(1)} m from the walker's line`);
      assert.ok(across(g, end) <= VIEW_M, `the game's door is ${across(g, end).toFixed(1)} m from the walker's line`);
    }
    assert.ok(across(far, g) > 100, `the far place is ${across(far, g).toFixed(0)} m from the door: the rejoin legs need over 100`);
    assert.ok(across(far, meet.cam) > ALLOWANCE_M, "and a jump there from the meeting is past the relay's one-update allowance");
    // The nudge after each arrival, then the walk away from there.
    const on = CS.furnished(report, TREE);
    const step = CS.clearStep(g, J.groundWalls(on.route));
    assert.ok(Math.abs(across(step, g) - 1) < 1e-9 && inside(step, place(game)), "the step after an arrival is a metre, on the plot");
    const away = J.doorRoute(on.route, step, far);
    assert.ok(!away.error && J.bodyFits([step, ...away.waypoints], J.groundWalls(on.route)), "there is a way from there to the far place");
    // The editor's leg: a walk of its own past the allowance, inside what an editor close may jump.
    const ej = J.editorJumpTarget(on.route, step, ALLOWANCE_M);
    assert.equal(ej.error, undefined, ej.error);
    // The crew: named within what the HUD names, and most of them.
    assert.ok(inside(crew.cam, CS.crewPlace(report, TREE.crew)), "the crew look stands in the place the crew work in");
    assert.ok(crew.who >= 4, `${crew.who} of the crew work in view of it`);
    assert.equal(J.routeWalls([meet.cam, ...crew.waypoints], walls), null, "the way there crosses no wall");
    // Where the crew are looked for after the game came back, the relay tells of some of them by name, never of nobody. Both
    // homes handed out first are near enough to see them from the door. (Until the ring had 64 blocks, 2026-12-24, the second
    // stood 307 m from where they work.) With a view too short for that the game walks towards them first.
    const sites = CS.crewSites(report, TREE.crew, TREE.shared);
    const reach = (p) => sites.filter((c) => c.sites.length).map((c) => Math.max(...c.sites.map((s) => Math.hypot(s[0] - p[0], s[1] - p[1], s[2] - p[2])))).sort((a, b) => a - b)[2];
    assert.ok(reach(crew.cam) < reach(step), "three of them work nearer the crew look than the door");
    for (const [viewM, walks] of [[VIEW_M, false], [(reach(crew.cam) + reach(step)) / 2, true]]) {
      const watch = CS.crewWatch(on.route, step, crew.cam, sites, viewM);
      assert.equal(watch.error, undefined, watch.error);
      const told = CS.crewInView(sites, watch.at, viewM);
      assert.ok(told.length >= 3, `where it looks for them the game is told of ${told.length} of the crew: ${told.join(", ")}`);
      assert.equal(watch.points.length > 0, walks, `with a view of ${viewM.toFixed(0)} m, three of them being within ${reach(step).toFixed(0)} m of the door`);
      for (const way of [[step, ...watch.points], [watch.at, ...watch.back]]) {
        assert.ok(J.routeWalls(way, walls) === null && J.bodyFits(way, walls), "the way there and back crosses no wall and a body fits");
      }
      assert.deepEqual(watch.back[watch.back.length - 1] || step, step, "and it ends where it began");
    }
  });
}

test("the meeting: a spoiled square is not met in, and a ship with no way there is refused", () => {
  const meet = (report, extra = {}) => {
    const on = CS.furnished(report, TREE);
    return CS.meetingStage(report, on, { gameDoor: place(FIRST).door, walkerDoor: place(SECOND).door, ...LINE, ...extra });
  };
  const was = meet(RING);
  // Walls every metre across the place met in: another place, or another spot, never through them.
  const z = was.place;
  const fence = Array.from({ length: Math.ceil(z.max[2] - z.min[2]) - 3 }, (_, k) => [z.min[0] + 1, z.min[2] + 2 + k, z.max[0] - 1, z.min[2] + 2 + k]);
  const spoiled = meet(walled(RING, fence));
  assert.ok(spoiled.error || spoiled.place.id !== z.id, `the meeting left ${z.id}, which is walled up: ${spoiled.place && spoiled.place.id}`);
  // The walker shut in its home.
  const shut = meet(walled(RING, boxed(place(SECOND).door, 1)));
  assert.match(shut.error, /the walker cannot walk out of its home/, "no way out of the second home: no meeting, said at once");
  assert.match(meet({ ...RING, doors: [] }).error, /./, "no doors: no meeting");
  // Named by hand: nowhere, and in the wall.
  assert.match(meet(RING, { pose: { cam: [0, 1.7, 5000], yaw: 0 } }).error, /in no shared place on the deck/);
  // The seed ship's own meeting pose, in this rig until 2026-12-18.
  assert.match(meet(RING, { pose: { cam: [76, 1.7, 64], yaw: Math.PI } }).error, /./);
});

test("the meeting's pace: a long way round is hurried just enough, and one that cannot fit is refused", () => {
  const pace = (m) => CS.meetPace(m, { speed: 3, maxSpeed: 6, radius: 4, lineSpeed: 1.4 });
  assert.equal(pace(100).speed, 3, "a short way is walked briskly, no faster");
  // 10 to sign in, there and back and the leg judged on (24 m at 1.4), 8 in hand.
  const rest = 10 + 24 / 1.4 + 8;
  for (const m of [100, 239, 260, 400]) {
    const p = pace(m);
    assert.ok(m / p.speed + rest <= p.recordS + 1e-6 && p.recordS <= CS.RECORD_MAX_S, `${m} m at ${p.speed.toFixed(2)} m/s and the walk after it fit in ${p.recordS} s`);
  }
  assert.ok(pace(400).speed > 3 && pace(400).speed <= 6);
  assert.match(pace(1000).error, /does not fit in one 115 s recording at 6 m\/s/);
});

// ── The crew, and the far place ──────────────────────────────────────────────

test("the crew look: moved when a wall stands before the crew, refused when nobody works in view", () => {
  const report = RING;
  const on = CS.furnished(report, TREE);
  const at = CS.crewPlace(report, TREE.crew);
  const sites = CS.crewSites(report, TREE.crew, TREE.shared);
  const from = [116, 1.7, 7];
  const was = CS.crewStage(report, on, sites, { place: at, from });
  assert.ok(was.who >= 4, was.error);
  assert.match(CS.crewStage(report, on, [], { place: at, from }).error, /./, "no crew: no look");
  const [x, , z] = was.cam;
  const blind = walled(report, boxed([x, 0, z], 2.5));
  const moved = CS.crewStage(blind, CS.furnished(blind, TREE), sites, { place: at, from });
  assert.ok(moved.error || across(moved.cam, was.cam) > 1, "a box of walls round the spot moves the look out of it");
});

test("the crew in view: only those whose every place of work the relay tells of", () => {
  const sites = [
    { name: "Near", sites: [[10, 1.7, 0], [0, 1.7, 240]] },
    { name: "Half", sites: [[10, 1.7, 0], [0, 1.7, 260]] },
    { name: "Far", sites: [[0, 1.7, 400]] },
    { name: "Nowhere", sites: [] },
  ];
  assert.deepEqual(CS.crewInView(sites, [0, 1.7, 0], 250), ["Near"]);
});

test("the far place: clear, in view, and somewhere a walk can go", () => {
  const on = CS.furnished(RING, TREE);
  const door = place(FIRST).door;
  const watchers = [[112, 1.7, 1], [120, 1.7, 1]];
  const far = CS.farStage(RING, on, { from: door, watchers, viewM: FAR_M, walkFrom: [door] });
  assert.ok(Array.isArray(far));
  // Shut in, it goes to the next farthest; nobody in view of anything, or no way out: none.
  const shut = walled(RING, boxed(far, 1));
  const next = CS.farStage(shut, CS.furnished(shut, TREE), { from: door, watchers, viewM: FAR_M, walkFrom: [door] });
  assert.ok(next && across(next, far) > 1, `a far place walled in is left for another: ${next}`);
  assert.equal(CS.farStage(RING, on, { from: door, watchers: [[5000, 1.7, 0]], viewM: FAR_M }), null);
  const locked = walled(RING, boxed(door, 0.8));
  assert.equal(CS.farStage(locked, CS.furnished(locked, TREE), { from: door, watchers, viewM: FAR_M, walkFrom: [door] }), null, "a player shut in at its door can walk nowhere");
});

// ── A ship of more than one level ───────────────────────────────────────────

// What the seed ship never had: pods and a station 18 m under the deck, a front door a body barely fits,
// and a square open along a whole side with a wall's end at its middle. The judge's own reading of a ship
// has to know them, or a route is planned on the pods' walls and through a jamb.
test("the ring: the deck is the floor the homes open onto, not the lowest one", () => {
  assert.ok(Math.min(...RING.storeys.map((s) => Number(s.floor))) < -10, "the ship has a level under the deck");
  assert.equal(J.deckFloor(RING), 0);
  assert.equal(J.groundWalls(RING), RING.storeys.find((s) => Number(s.floor) === 0).walls, "every walk is judged against the deck's walls");
  const zones = J.deckZones(RING);
  assert.ok(zones.length > 1 && zones.every((z) => Number(z.min[1]) > -1), `the shared places on the deck: ${zones.map((z) => z.id).join(", ")}`);
  assert.ok(RING.places.some((p) => p.id.startsWith("zone:") && Number(p.min[1]) < -10), "there are shared places under it");
  assert.ok(J.farPlacesAlong(RING).every((p) => p[1] === CS.EYE_M), "no far place is down there");
  // Standing on the deck over a pod is standing in the home, not in the pod.
  const mid = CS.plotMiddle(place(FIRST));
  assert.equal(J.placeAt(RING, mid).id, FIRST);
  const under = J.placeAt(RING, [mid[0], -18 + CS.EYE_M, mid[2]]);
  assert.ok(!under || under.id !== FIRST, "nor is the pod under it the home");
});

// The first two homes the relay hands out, and the nearest and the farthest of the others that stand as themselves round
// yours. Every home past those is a picture of one until you walk near (crates/humanity-ship/src/home_cells.rs), its
// street shut, so no way leads out of it in this report.
test("the ring: from a home a body fits all the way to the square", () => {
  const walls = J.groundWalls(RING);
  const to = [116, 1.7, 7];
  const opens = (id) => RING.doors.some((d) => (d.from === id || d.to === id) && J.routeWalls(d.steps, walls) === null);
  const away = (id) => Math.hypot(place(id).door[0] - to[0], place(id).door[2] - to[2]);
  const others = HOMES.filter((id) => id !== FIRST && id !== SECOND && opens(id)).sort((a, b) => away(a) - away(b));
  assert.ok(others.length >= 10, `${others.length} more homes stand as themselves round the first`);
  for (const p of [FIRST, SECOND, others[0], others[others.length - 1]].map((id) => place(id))) {
    const r = J.doorRoute(RING, p.door, to);
    assert.equal(r.error, null, p.id);
    const all = [p.door, ...r.waypoints];
    assert.equal(J.routeWalls(all, walls), null, `from ${p.id} the way crosses no wall`);
    assert.ok(J.bodyFits(all, walls), `from ${p.id} a body fits all the way`);
  }
  // The straight way out of the front door, which the rig took before: it scrapes the jamb.
  const own = place(FIRST);
  const door = RING.doors.find((d) => d.from === own.id || d.to === own.id);
  const step = door.from === own.id ? door.steps[0] : door.steps[1];
  assert.equal(J.bodyFits([own.door, step], walls), false, "straight at the corridor is no way out");
});

// ── The guest ────────────────────────────────────────────────────────────────

test("the guest: from the Commons, a far place the walker at home still sees", () => {
  const on = CS.furnished(RING, TREE);
  const mid = CS.plotMiddle(place(FIRST));
  const watchers = [mid, [mid[0], mid[1], mid[2] + 2 * LINE.radius]];
  const commons = RING.places.find((p) => p.purpose === "commons");
  // Where the ship stands a guest (the arrival is the ship's own; anywhere clear in the Commons serves here).
  const stands = CS.crewStage(RING, on, CS.crewSites(RING, TREE.crew, TREE.shared), { place: commons, from: place(FIRST).door }).cam;
  const far = CS.farStage(RING, on, { from: stands, watchers, viewM: FAR_M, walkFrom: [stands] });
  assert.ok(far && watchers.every((w) => across(w, far) <= FAR_M + 1e-9), `${far} is in view of the walker at home`);
  assert.ok(across(far, stands) > 100, "more than 100 m from where the guest stands");
  assert.ok(RING.places.some((p) => p.id === "zone:town-centre"), "the ship has the place a guest wakes in");
});
