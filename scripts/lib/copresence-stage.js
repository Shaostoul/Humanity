// WHERE THE COPRESENCE RIG STANDS: the stage of scripts/verify-copresence.js, planned from what the
// game and the tree say, never typed in (2026-12-23).
//
// Until 2026-12-18 the rig's poses were numbers in the script, read off the seed ship: a spot in the
// acre's hall, a clear strip of the old Commons, an aisle of it. When the seed ship's file was
// deleted those numbers named no floor at all, the rig was parked, and for five days nothing proved
// in the real game that two players see each other. So a stage is now PLANNED: from the door points
// the running game reports (its plots, its shared places, its doors and every wall a person walks
// against, crates/humanity-ship/src/door_points.rs), the furniture and the rooms of the home the
// tree ships (lib/home-furniture.js), and what is planted (data/homes/gardens/). Move a home, a wall
// or a bed and the stage moves with it; take the last clear spot away and the rig says so before it
// boots anything.
//
//   planLine        the line a walker crosses in front of a camera
//   clearStage      the clearest place in a box for a camera and its line, or why there is none
//   homeStage       the walk mode's: on the open floor of the game's own plot
//   meetingStage    --plots': the shared place both homes reach, with a clear stage in it
//   crewStage       --plots': where the crew at work in the Commons are seen from
//   farStage        --plots': the far place the walkers still see, for the legs away from the door
//   preflight       every stage planned on the committed door points, before anything boots
//
// Std-only and pure (text and numbers in, numbers out). Tested by
// scripts/tests/copresence-stage.test.js on the shipped ship and on stages spoiled on purpose.

"use strict";

const HF = require("./home-furniture.js");
const J = require("./copresence-judge.js");

/** A standing player's eyes over the floor they stand on, metres (EYE_HEIGHT_M and
 *  SPAWN_EYE_HEIGHT_M, crates/humanity-ship/src/wall_collision.rs and ship_structure.rs; the tests
 *  hold this to the arrivals the door points report). */
const EYE_M = 1.7;

/** How far everything on a stage keeps from what stands on the floor, metres: a body's radius (0.3)
 *  and as much again, so nobody brushes a wall and nothing pokes into the picture beside a figure. */
const STAGE_CLEAR_M = 0.6;

/** Clearance past which more is no better, metres: a stage two metres clear all round is as good as
 *  one ten metres clear, and then the nearer one is taken. */
const STAGE_CLEAR_ENOUGH_M = 2;

/** How far a stage keeps inside its place's box, metres. */
const STAGE_EDGE_M = 1;

/** The four ways second-player.js can walk a line across a camera's view (along X or Z). */
const YAWS = [0, Math.PI / 2, Math.PI, -Math.PI / 2];

const f1 = (p) => `(${p.map((v) => Number(v).toFixed(1)).join(", ")})`;

/** The straight line to walk across the camera's view, or { error }. Pure. */
function planLine(cam, yaw, distance, radius) {
  const fwd = [Math.sin(yaw), 0, -Math.cos(yaw)];
  const center = [cam[0] + fwd[0] * distance, cam[1], cam[2] + fwd[2] * distance];
  let axis;
  if (Math.abs(fwd[0]) < 0.01) axis = "x";
  else if (Math.abs(fwd[2]) < 0.01) axis = "z";
  else return { error: `the camera's yaw ${yaw} is not a quarter turn: second-player.js walks lines along X or Z only, so face north, east, south or west` };
  const dir = axis === "x" ? [1, 0, 0] : [0, 0, 1];
  const start = center.map((v, i) => v - dir[i] * radius);
  const end = center.map((v, i) => v + dir[i] * radius);
  return { center, axis, dir, start, end };
}

/** How close the leg p-q comes to anything on the floor: the walls and the footprints
 *  (home-furniture.js) of `on` ({ walls, pieces }), metres. `enough`: stop looking past this. Pure. */
function legClear(p, q, on, enough = Infinity) {
  let best = enough;
  for (const w of on.walls || []) {
    // A wall whose box is farther than the best so far cannot be nearer.
    if (Math.max(w[0], w[2]) < Math.min(p[0], q[0]) - best || Math.min(w[0], w[2]) > Math.max(p[0], q[0]) + best) continue;
    if (Math.max(w[1], w[3]) < Math.min(p[2], q[2]) - best || Math.min(w[1], w[3]) > Math.max(p[2], q[2]) + best) continue;
    best = Math.min(best, J.legToWall(p, q, w));
    if (best === 0) return 0;
  }
  for (const fp of on.pieces || []) {
    // Nor can a piece whose farthest corner could not reach that near.
    const reach = best + Math.hypot(fp.half[0], fp.half[1]);
    if (J.wallDistXZ([fp.centre[0], 0, fp.centre[1]], [p[0], p[2], q[0], q[2]]) > reach) continue;
    best = Math.min(best, HF.clearance(fp, [p[0], p[2]], [q[0], q[2]]));
    if (best === 0) return 0;
  }
  return best;
}

/** How clear a stage is, metres: the least any of these comes to a wall or a piece: the camera, the
 *  line, and nine looks from the camera to points along the line (the whole fan the walker is seen
 *  through). Pure. */
function stageClear(cam, plan, on, enough = STAGE_CLEAR_ENOUGH_M) {
  let best = legClear(plan.start, plan.end, on, enough);
  for (let k = 0; k <= 8 && best > 0; k++) {
    const at = plan.start.map((v, i) => v + ((plan.end[i] - v) * k) / 8);
    best = Math.min(best, legClear(cam, at, on, best));
  }
  return best;
}

/** Those of `on`'s walls and pieces that stand in the box, or within `m` metres of it: a search of one
 *  place has no use for the rest of the ship. Pure. */
function within(box, on, m = STAGE_CLEAR_ENOUGH_M) {
  const [x0, x1, z0, z1] = [box.min[0] - m, box.max[0] + m, box.min[2] - m, box.max[2] + m];
  return {
    walls: on.walls.filter((w) => Math.max(w[0], w[2]) >= x0 && Math.min(w[0], w[2]) <= x1 && Math.max(w[1], w[3]) >= z0 && Math.min(w[1], w[3]) <= z1),
    pieces: (on.pieces || []).filter((fp) => {
      const r = Math.hypot(fp.half[0], fp.half[1]);
      return fp.centre[0] >= x0 - r && fp.centre[0] <= x1 + r && fp.centre[1] >= z0 - r && fp.centre[1] <= z1 + r;
    }),
  };
}

/**
 * The clearest stage in a place: where the game's camera stands, which way it looks, and the line a
 * walker crosses in front of it.
 *   box       { min, max }: the place, ship metres; everything keeps `edgeM` inside it
 *   on        { walls, pieces }: every wall ([ax, az, bx, bz]) and every footprint on that floor
 *   near      [x, y, z] to stand near when several places are as clear (its middle by default)
 *   distance, radius   how far ahead the line lies and half its length (the rig's)
 *   ok(cam, plan)      a further condition of the caller's, or nothing: true, false, or NO_WAY when no
 *                      walk reaches the spot, which after WAYS_LOST of them ends the search
 *   pose      { cam, yaw }: judge this one spot, somebody's own choice, instead of looking for one
 * Tries every half metre of the floor and each way to face; of those at least `clearM` clear, takes
 * the clearest (past STAGE_CLEAR_ENOUGH_M none is better), then the nearest to `near`. Returns
 * { cam, yaw, plan, clear } or { error }. Pure.
 */
function clearStage({ box, on, near = null, distance, radius, clearM = STAGE_CLEAR_M, edgeM = STAGE_EDGE_M, gridM = 0.5, yaws = YAWS, ok = null, pose = null }) {
  if (!box || !on || !Array.isArray(on.walls)) return { error: "no place, or its walls were not reported" };
  const y = Number(box.min[1]) + EYE_M;
  const here = within(box, on);
  const [x0, x1, z0, z1] = [box.min[0] + edgeM, box.max[0] - edgeM, box.min[2] + edgeM, box.max[2] - edgeM];
  const spots = [];
  if (pose) spots.push([pose.cam, [pose.yaw]]);
  else for (let x = x0; x <= x1 + 1e-9; x += gridM) for (let z = z0; z <= z1 + 1e-9; z += gridM) spots.push([[x, y, z], yaws]);
  const inside = (p) => p[0] >= x0 - 1e-9 && p[0] <= x1 + 1e-9 && p[2] >= z0 - 1e-9 && p[2] <= z1 + 1e-9;
  const to = near || [(box.min[0] + box.max[0]) / 2, y, (box.min[2] + box.max[2]) / 2];
  const found = [];
  let fits = 0;
  let best = 0;
  for (const [cam, ways] of spots) {
    for (const [turn, yaw] of ways.entries()) {
      const plan = planLine(cam, yaw, distance, radius);
      if (plan.error || !inside(cam) || !inside(plan.start) || !inside(plan.end)) continue;
      fits++;
      const clear = stageClear(cam, plan, here);
      best = Math.max(best, clear);
      if (clear >= clearM) found.push({ cam, yaw, plan, clear, turn, far: Math.hypot(plan.center[0] - to[0], plan.center[2] - to[2]) });
    }
  }
  found.sort((a, b) => b.clear - a.clear || a.far - b.far || a.turn - b.turn);
  let lost = 0;
  for (const s of found) {
    const good = ok ? ok(s.cam, s.plan) : true;
    if (good === true) return { cam: s.cam, yaw: s.yaw, plan: s.plan, clear: s.clear };
    if (good === NO_WAY && ++lost >= WAYS_LOST) return { error: `no walk reaches it: of its ${found.length} clear spots the ${lost} tried cannot be walked to` };
  }
  if (!fits) return { error: `a camera and a ${2 * radius} m line ${distance} m ahead of it do not fit in a place ${(x1 - x0 + 2 * edgeM).toFixed(1)} x ${(z1 - z0 + 2 * edgeM).toFixed(1)} m` };
  if (!found.length) return { error: `nowhere in it is clear: the best spot comes ${best.toFixed(2)} m from a wall or a piece of furniture (a stage keeps ${clearM} m)` };
  return { error: `${found.length} clear spots, and none the walk can be judged on` };
}

/** Which plot of the report is the game's own, or null. */
const ownPlot = (report) => ((report && report.places) || []).find((p) => p.kind === "plot" && p.own) || null;

/** Footprints given in a place's own metres, moved to where its corner `at` is. */
const onPlot = (pieces, at) => (pieces || []).map((fp) => ({ ...fp, centre: [fp.centre[0] + at[0], fp.centre[1] + at[2]], y0: fp.y0 + at[1], y1: fp.y1 + at[1] }));

/** Whether the home on `plot` stands turned half round, as every home of an odd row does (crates/humanity-ship/src/half_turn.rs):
 *  its front door is then as far from the plot's far corner as the design has it from the near one. */
const turnedHome = (plot) => !!(plot.door && plot.door_local) && [0, 1].every((k) => Math.abs(Number(plot.max[2 * k]) - Number(plot.door_local[k]) - Number(plot.door[2 * k])) < 0.05);

/** A home's furniture on its plot, turned with the home. A footprint is the same seen from both sides of its middle, so only the
 *  middle moves. */
const homeOnPlot = (pieces, plot) => {
  const [lo, hi] = [plot.min.map(Number), plot.max.map(Number)];
  if (!turnedHome(plot)) return onPlot(pieces, lo);
  return onPlot((pieces || []).map((fp) => ({ ...fp, centre: [-fp.centre[0], -fp.centre[1]] })), [hi[0], lo[1], hi[2]]);
};

/** A home's room on its plot, turned with the home: { min, max } in ship metres. */
const roomOnPlot = (r, plot) => {
  const [lo, hi] = [plot.min.map(Number), plot.max.map(Number)];
  const far = r.origin.map((v, k) => v + r.size[k]);
  if (!turnedHome(plot)) return { min: r.origin.map((v, k) => lo[k] + v), max: far.map((v, k) => lo[k] + v) };
  return { min: [hi[0] - far[0], lo[1] + r.origin[1], hi[2] - far[2]], max: [hi[0] - r.origin[0], lo[1] + far[1], hi[2] - r.origin[2]] };
};

/**
 * What the tree says stands in the home a new player is given (data/homes/starts.ron's default start):
 *   rooms    the design's rooms, { id, label, origin, size } in the home's metres
 *   pieces   the household's machines and furniture on the plot's own floor, as footprints
 *   planted  the ids of the rooms where something is planted (data/homes/gardens/<plan>.ron: a plan
 *            of this kind of home with beds, plants or rows)
 *   kind     the design's id, and `plotKind` the kind of plot it stands on
 *   carries  { animals, plants }: what the home comes with (starts.ron `home_content`), which must
 *            then be on the home's plot wherever the server puts it
 *   teleporters  how many teleporters the design has: a home with a pair must report the link
 * Throws when a file cannot be read, naming it.
 */
function readHome(repo, readFile) {
  const fs = require("node:fs");
  const path = require("node:path");
  const read = readFile || ((p) => fs.readFileSync(p, "utf8"));
  const rd = (...p) => read(path.join(repo, ...p));
  const start = HF.readDefaultStart(rd("data", "homes", "starts.ron"));
  if (!start || !start.design || !start.plot_kind) throw new Error("data/homes/starts.ron names no default start with a design and a plot_kind");
  const home = HF.readShippedHome(repo, read);
  // Only what stands on the plot: a row of the home's pod is 18 m below it (zone "home-pod").
  const pieces = HF.footprints({ catalog: home.catalog, placements: home.placements.filter((p) => p.zone === "home" || p.zone === "") });
  const planted = new Set();
  for (const f of fs.readdirSync(path.join(repo, "data", "homes", "gardens")).filter((n) => n.endsWith(".ron"))) {
    const plan = HF.readGardenPlan(rd("data", "homes", "gardens", f));
    if (plan.zone && plan.plants) planted.add(plan.zone);
  }
  const design = rd("data", "homes", "shipped", `${start.design}.ron`);
  return {
    kind: start.design,
    plotKind: start.plot_kind,
    rooms: HF.readRooms(design),
    pieces,
    planted: [...planted],
    carries: { animals: start.home_content.includes("Herd"), plants: start.home_content.includes("Decorations") },
    teleporters: (HF.stripComments(design).match(/type_id:\s*"[^"]*teleporter[^"]*"/g) || []).length,
  };
}

/**
 * The walk mode's stage: the open floor of the game's own plot, where no room of the house stands and
 * nothing is planted. Every unplanted room of the design big enough is tried, the largest first; the
 * walls are the ones the game reports for the plot's floor, the furniture the tree's.
 *   from   where the walker joins: its straight way to the line must never run along it (approachClear)
 *   pose   { cam, yaw }: this one spot instead of a search (--pose), anywhere on the plot
 * Returns { cam, yaw, plan, clear, room } or { error }. Pure.
 */
function homeStage(report, home, { distance, radius, from, pose = null }) {
  const plot = ownPlot(report);
  if (!plot) return { error: "the game reports no plot of its own" };
  const walls = J.groundWalls(report);
  if (!walls) return { error: "the game reported no walls" };
  const at = plot.min.map(Number);
  const on = { walls, pieces: homeOnPlot(home.pieces, plot) };
  const ok = (cam, plan) => !from || J.approachClear(from, plan);
  if (pose) {
    const s = clearStage({ box: { min: at, max: plot.max.map(Number) }, on, distance, radius, ok, pose });
    return s.error ? { error: `the pose ${f1(pose.cam)}: ${s.error}` } : { ...s, room: "a spot named by hand" };
  }
  const open = home.rooms.filter((r) => !home.planted.includes(r.id)).sort((a, b) => b.size[0] * b.size[2] - a.size[0] * a.size[2]);
  const why = [];
  for (const r of open) {
    const s = clearStage({ box: roomOnPlot(r, plot), on, distance, radius, ok });
    if (!s.error) return { ...s, room: r.label || r.id };
    why.push(`${r.label || r.id}: ${s.error}`);
  }
  return { error: `no room of the ${home.kind} without plants holds a clear stage. ${why.slice(0, 3).join(". ")}` };
}

/** The edges of footprints ([ax, az, bx, bz] each): walls to a route planner, which knows no pieces.
 *  Only those a body walks into on a floor at `floorY` (its knees to its eyes). Pure. */
function pieceWalls(pieces, floorY, kneeM = 0.5) {
  const out = [];
  for (const fp of (pieces || []).filter((x) => HF.stopsBody(x, floorY, EYE_M, kneeM))) {
    const c = HF.corners(fp);
    for (let k = 0; k < c.length; k++) out.push([...c[k], ...c[(k + 1) % c.length]]);
  }
  return out;
}

/** The furniture of the shared places on the deck (`readShared`), as footprints in ship metres. The
 *  door points carry what the ship BUILDS there (walls, planters, lamp posts), not what is placed. */
function sharedPieces(report, shared) {
  return J.deckZones(report).flatMap((z) => onPlot((shared && shared.pieces[zoneName(z)]) || [], z.min.map(Number)));
}

/** A shared place's id in the ship's files ("zone:commons" in the door points is "commons"). */
const zoneName = (z) => String(z.id).replace(/^zone:/, "");

/** The report a ROUTE is planned on: its walls and the furniture that stops a walk (since 2026-11-13,
 *  src/engine/crowd_walk.rs `furniture_walls_near`): the shared places' and the game's own home's. The
 *  judge's own wall checks keep the report as the game gave it. Pure. */
function reportWithFurniture(report, { home, shared = null }) {
  if (!Array.isArray(report.storeys)) return report;
  const plot = ownPlot(report);
  const pieces = [...(plot ? homeOnPlot(home.pieces, plot) : []), ...sharedPieces(report, shared)];
  return { ...report, storeys: report.storeys.map((s) => ({ ...s, walls: [...s.walls, ...pieceWalls(pieces, Number(s.floor))] })) };
}

/**
 * What the tree says stands in the ship's shared places:
 *   pieces  { <place id>: [footprints in that place's metres] }, from data/machines/ship.ron
 *   rooms   { <place id>: [its rooms] }, from data/ship/shared_places.ron
 */
function readShared(repo, readFile) {
  const fs = require("node:fs");
  const path = require("node:path");
  const read = readFile || ((p) => fs.readFileSync(p, "utf8"));
  const rd = (...p) => read(path.join(repo, "data", ...p));
  const ship = HF.readMachineHome(rd("machines", "ship.ron"), { catalog: HF.readCatalog(rd("machines", "catalog.ron")) });
  const pieces = {};
  for (const zone of new Set(ship.placements.map((p) => p.zone))) pieces[zone] = HF.footprints({ catalog: ship.catalog, placements: ship.placements.filter((p) => p.zone === zone) });
  return { pieces, rooms: HF.readSharedRooms(rd("ship", "shared_places.ron")) };
}

/**
 * The crew and where each one works: [{ name, role, post, sites: [{ place, at: [x, z] }] }], `at` in the
 * metres of the shared place or of the room of one that `place` names (data/npc/crew.ron and
 * chores.ron). Throws when a member has nowhere to work, naming them.
 */
function readCrew(repo, readFile) {
  const fs = require("node:fs");
  const path = require("node:path");
  const read = readFile || ((p) => fs.readFileSync(p, "utf8"));
  const crew = HF.readRows(read(path.join(repo, "data", "npc", "crew.ron")), ["post", "name", "role"]);
  const chores = HF.readRows(read(path.join(repo, "data", "npc", "chores.ron")), ["id", "place"], { spot: "numbers", roles: "words" });
  return crew.map((c) => {
    const sites = chores.filter((h) => (h.roles || []).includes(c.role) && h.spot).map((h) => ({ place: h.place, at: h.spot }));
    if (!sites.length) throw new Error(`data/npc/chores.ron gives ${c.name} (${c.role}) no place to work`);
    return { ...c, sites };
  });
}

/** Each crew member's sites in ship metres, [{ name, sites: [[x, y, z]] }], at a standing body's eyes:
 *  a site's place is a shared place, or a room in one (the first that has it, as the relay takes it).
 *  A site whose place the report or the files do not know is left out. Pure. */
function crewSites(report, crew, shared) {
  const zones = J.deckZones(report);
  const corner = (place) => {
    const own = zones.find((z) => zoneName(z) === place);
    if (own) return own.min.map(Number);
    for (const z of zones) {
      const room = ((shared.rooms || {})[zoneName(z)] || []).find((r) => r.id === place);
      if (room) return z.min.map((v, k) => Number(v) + room.origin[k]);
    }
    return null;
  };
  return (crew || []).map((c) => ({
    name: c.name,
    sites: c.sites
      .map((s) => ({ s, at: corner(s.place) }))
      .filter((x) => x.at)
      .map(({ s, at }) => [at[0] + s.at[0], at[1] + EYE_M, at[2] + s.at[1]]),
  }));
}

/** The crew members the relay tells a player standing at `at` about wherever they are working: every
 *  site of theirs is within `viewM` (the relay's `in_view_m`). From the far end of the ship that is
 *  fewer than all of them. Returns their names. Pure. */
function crewInView(sites, at, viewM) {
  return sites.filter((c) => c.sites.length && c.sites.every((s) => Math.hypot(s[0] - at[0], s[1] - at[1], s[2] - at[2]) <= viewM)).map((c) => c.name);
}

/** Where the crew are looked for after the game came back at `from` (2026-12-24): there, when at least `least` of them
 *  work in view of it; else the first place on the way to `to` (the crew look) from which that many are. A home may
 *  stand too far from where they work for a recording made at its door to show any of them, and then nothing would
 *  have been asked for. { at, points (the walk there, empty when it is `from`), back (the same
 *  way home) } or { error }. Pure. */
function crewWatch(report, from, to, sites, viewM, least = 3) {
  const named = (p) => crewInView(sites, p, viewM).length;
  if (named(from) >= least) return { at: from, points: [], back: [] };
  const route = J.doorRoute(report, from, to, 20);
  if (route.error) return { error: route.error };
  const k = route.points.findIndex((p) => named(p) >= least);
  if (k < 0) return { error: `nowhere on the way are ${least} of the crew in view` };
  const points = route.points.slice(0, k + 1);
  return { at: points[k], points, back: [...points.slice(0, k).reverse(), from] };
}

/** The longest recording asked of the game, seconds: its own cap (REMOTE_RECORD_MAX_S, src/engine/ipc.rs)
 *  less a margin, so what is asked for is what comes back. */
const RECORD_MAX_S = 115;

/** The meeting's recording and the walker's pace on its way there, for a route `lengthM` long: signing
 *  in, the route, the first pass (the pictures), back, and the whole forward leg after it that the walk
 *  is judged on, with margins. A long way round is hurried from `speed` just enough to fit in one
 *  recording. { recordS, speed }, or { error } when even `maxSpeed` does not fit: a leg cut off by the
 *  recording's end would judge nothing. `radius`, `lineSpeed`: the line it then walks. Pure. */
function meetPace(lengthM, { speed, maxSpeed, radius, lineSpeed }) {
  const rest = 10 + (4 * radius) / lineSpeed + (2 * radius) / lineSpeed + 8;
  const need = Math.max(speed, lengthM / (RECORD_MAX_S - rest));
  if (need > maxSpeed) return { error: `the walker's ${lengthM.toFixed(0)} m way to the meeting does not fit in one ${RECORD_MAX_S} s recording at ${maxSpeed} m/s` };
  return { recordS: Math.min(RECORD_MAX_S, Math.ceil(lengthM / need + rest)), speed: need };
}

/** What a `clearStage` condition answers for a spot no walk reaches (see its `ok`). */
const NO_WAY = "no way";

/** How many spots nobody can walk to are looked at before a place is given up, and how many far places:
 *  finding that there is NO way searches everything round it, about a second a spot, and a ship with no
 *  stage must be refused in seconds, before a boot, not after an hour. */
const WAYS_LOST = 8;

/** The walk from `from` to `to` on the report routes are planned on: { waypoints, doors, length }, or
 *  null when there is none a body fits along without crossing a wall. Pure. */
function wayTo(on, from, to) {
  const walls = J.groundWalls(on.route) || [];
  const r = J.doorRoute(on.route, from, to, Infinity);
  const all = [from, ...r.waypoints];
  if (r.error || J.routeWalls(all, walls) || !J.bodyFits(all, walls)) return null;
  return { waypoints: r.waypoints, doors: r.doors, length: lengthOf(from, r.waypoints) };
}

/** True when a body can walk from `from` out of the first door on its way to `to`: asked once for a
 *  whole place, so a player shut in at home is not looked for a way out of it again for every spot. Pure. */
function getsOut(on, from, to) {
  const r = J.doorRoute(on.route, from, to, Infinity);
  if (r.error) return false;
  if (!r.crossings.length) return true;
  const step = r.crossings[0][0];
  const n = r.waypoints.findIndex((p) => p[0] === step[0] && p[2] === step[2]);
  const out = [from, ...r.waypoints.slice(0, n + 1)];
  const walls = J.groundWalls(on.route) || [];
  return !J.routeWalls(out, walls) && J.bodyFits(out, walls);
}

/** How far everything that walks past the meeting's camera keeps from it, metres. */
const CAMERA_KEEP_M = 1.5;

/** A `clearStage` search of a whole square is coarser than one of a room, metres. */
const PLACE_GRID_M = 1;

/**
 * --plots' meeting: the shared place both players walk to, and the stage in it. Of the shared zones on
 * the deck that hold a clear stage both can reach, the one whose longer walk is the shortest (the
 * design's own rule for "meet halfway"); in it, the clear spot nearest where the two come in.
 *   report    the door points (`walls` as the game gave them)
 *   on        { route: the report routes are planned on (`reportWithFurniture`), pieces: the shared
 *             places' furniture (`sharedPieces`) }
 *   gameDoor, walkerDoor   where each sets out from
 *   distance, radius       the rig's
 *   pose      { cam, yaw }: this one spot instead of a search (--meet-pose)
 * Returns { place, cam, yaw, plan, clear, game: { waypoints, doors, length }, walker: { ... } } or
 * { error }. Pure.
 */
function meetingStage(report, on, { gameDoor, walkerDoor, distance, radius, pose = null }) {
  const walls = J.groundWalls(report);
  if (!walls) return { error: "the game reported no walls" };
  const gap = (z, p) => Math.hypot(Math.max(z.min[0] - p[0], 0, p[0] - z.max[0]), Math.max(z.min[2] - p[2], 0, p[2] - z.max[2]));
  const near = (z) => Math.max(gap(z, gameDoor), gap(z, walkerDoor));
  const why = [];
  let best = null;
  for (const [who, from] of [["the game", gameDoor], ["the walker", walkerDoor]]) {
    const out = J.deckZones(report)[0];
    if (!out || !getsOut(on, from, [Number(out.min[0]) + 1, from[1], Number(out.min[2]) + 1])) return { error: `${who} cannot walk out of its home from its door ${f1(from)}` };
  }
  const zones = pose ? J.deckZones(report).filter((z) => J.placeAt({ places: [z] }, pose.cam)) : J.deckZones(report);
  if (pose && !zones.length) return { error: `the pose ${f1(pose.cam)} stands in no shared place on the deck` };
  for (const z of zones.sort((a, b) => near(a) - near(b))) {
    // No walk is shorter than the straight line to the place: past the best walk found, stop looking.
    if (best && near(z) >= Math.max(best.game.length, best.walker.length)) break;
    const box = { min: z.min.map(Number), max: z.max.map(Number) };
    // Where the two come in: the last door of each one's way to the middle of the place.
    const middle = [(box.min[0] + box.max[0]) / 2, box.min[1] + EYE_M, (box.min[2] + box.max[2]) / 2];
    const ways = [gameDoor, walkerDoor].map((from) => ({ from, way: J.doorRoute(on.route, from, middle, Infinity) }));
    const lost = ways.find((w) => w.way.error);
    if (lost) {
      why.push(`${zoneName(z)}: ${lost.way.error}`);
      continue;
    }
    const last = (w) => (w.way.crossings.length ? w.way.crossings[w.way.crossings.length - 1][1] : middle);
    const enter = last(ways[0]);
    const toDoor = (w) => lengthOf(w.from, w.way.waypoints.slice(0, 1 + w.way.waypoints.findIndex((p) => p[0] === last(w)[0] && p[2] === last(w)[2])));
    // Farther to its door than the whole of the best walk found: no better.
    if (best && Math.max(...ways.map(toDoor)) >= Math.max(best.game.length, best.walker.length)) continue;
    let game = null;
    let walker = null;
    const ok = (cam, plan) => {
      const line = { start: plan.start, end: plan.end };
      walker = wayTo(on, walkerDoor, plan.start);
      if (!walker) return NO_WAY;
      if (!J.routeClear([walkerDoor, ...walker.waypoints], line)) return false;
      if (legsNear([walkerDoor, ...walker.waypoints], cam) < CAMERA_KEEP_M) return false;
      game = wayTo(on, gameDoor, cam);
      return game ? true : NO_WAY;
    };
    const s = clearStage({ box, on: { walls, pieces: on.pieces }, near: enter, distance, radius, gridM: PLACE_GRID_M, ok, pose });
    if (s.error) {
      why.push(`${zoneName(z)}: ${s.error}`);
      continue;
    }
    if (!best || Math.max(game.length, walker.length) < Math.max(best.game.length, best.walker.length)) best = { place: z, ...s, game, walker };
  }
  return best || { error: `no shared place on the deck holds a stage both can walk to. ${why.join(". ")}` };
}

/** How near the walk through `points` comes to `p`, metres across the floor. */
const legsNear = (points, p) => points.slice(1).reduce((m, q, i) => Math.min(m, J.wallDistXZ(p, [points[i][0], points[i][2], q[0], q[2]])), Infinity);

/** How far away the game still writes a crew member's name over them, less five metres, so one at work
 *  there is named for sure (the HUD's 40 m, src/gui/pages/hud.rs). */
const CREW_NAMED_M = 35;
/** How near a crew member may stand to the camera, metres: nearer, one body fills the picture. */
const CREW_NEAR_M = 3;
/** Half the width of the view the crew look counts on, radians (35 degrees, inside the 50 the judge
 *  allows and the picture shows). */
const CREW_VIEW_RAD = (35 * Math.PI) / 180;
/** A piece of furniture this tall hides a person behind it, metres. */
const CREW_HIDES_M = 1.3;

/**
 * --plots' crew look: where to stand in the place the crew work in, and which way to look, to see as many
 * of them at work as can be seen from one spot. Each spot is judged by the crew members seen from it,
 * each counted by the share of their work places in view: within the distance the game names people at,
 * inside the picture, with no wall and no tall piece between. Of the best spots, the clearest.
 *   report, on   as `meetingStage`
 *   sites        `crewSites`
 *   from         where the game walks there from
 *   pose         { cam, yaw }: this one spot instead of a search (--crew-pose)
 * Returns { place, cam, yaw, sees (crew members seen, whole ones), waypoints, length } or { error }. Pure.
 */
function crewStage(report, on, sites, { place, from, pose = null }) {
  const walls = J.groundWalls(report);
  if (!walls) return { error: "the game reported no walls" };
  if (!place) return { error: "the game reports no place the crew work in" };
  if (!sites.some((c) => c.sites.length)) return { error: "no work place of the crew was found on the ship" };
  const [lo, hi] = [place.min.map(Number), place.max.map(Number)];
  const { walls: near, pieces } = within({ min: lo, max: hi }, { walls, pieces: on.pieces });
  const tall = pieces.filter((fp) => fp.y1 - lo[1] >= CREW_HIDES_M);
  const stands = [];
  if (pose) stands.push(pose.cam);
  else for (let x = lo[0] + STAGE_EDGE_M; x <= hi[0] - STAGE_EDGE_M + 1e-9; x++) for (let z = lo[2] + STAGE_EDGE_M; z <= hi[2] - STAGE_EDGE_M + 1e-9; z++) stands.push([x, lo[1] + EYE_M, z]);
  const turns = pose ? [pose.yaw] : Array.from({ length: 24 }, (_, k) => (k * Math.PI) / 12);
  const spots = [];
  for (const cam of stands) {
    const clear = legClear(cam, cam, { walls: near, pieces }, STAGE_CLEAR_ENOUGH_M);
    if (clear < STAGE_CLEAR_M) continue;
    const seen = [];
    let close = false;
    for (const [i, c] of sites.entries()) {
      for (const s of c.sites) {
        const d = Math.hypot(s[0] - cam[0], s[2] - cam[2]);
        if (d < CREW_NEAR_M) close = true;
        if (d < CREW_NEAR_M || d > CREW_NAMED_M || J.routeWalls([cam, s], near) || legClear(cam, s, { walls: [], pieces: tall }, 0.3) < 0.3) continue;
        seen.push({ i, share: 1 / c.sites.length, yaw: Math.atan2(s[0] - cam[0], -(s[2] - cam[2])) });
      }
    }
    if (close || !seen.length) continue;
    for (const yaw of turns) {
      const ahead = seen.filter((s) => Math.abs(Math.atan2(Math.sin(s.yaw - yaw), Math.cos(s.yaw - yaw))) <= CREW_VIEW_RAD);
      if (ahead.length) spots.push({ cam, yaw: Math.atan2(Math.sin(yaw), Math.cos(yaw)), clear, sees: ahead.reduce((a, s) => a + s.share, 0), who: new Set(ahead.map((s) => s.i)).size });
    }
  }
  spots.sort((a, b) => b.who - a.who || b.sees - a.sees || b.clear - a.clear);
  // Each spot once: the ways to face at it are tried on the way there, not walked to again.
  const lost = new Set();
  for (const s of spots) {
    if (lost.has(s.cam)) continue;
    const way = wayTo(on, from, s.cam);
    if (way) return { place, cam: s.cam, yaw: s.yaw, sees: s.sees, who: s.who, waypoints: way.waypoints, length: way.length };
    lost.add(s.cam);
    if (lost.size >= WAYS_LOST) break;
  }
  return { error: spots.length ? "the crew can be seen from no spot the game can walk to" : "from no clear spot in the place is any crew member's work place in view" };
}

/** One step a person can take from `at` (a nudge the relay must pass on), `stepM` along the way with the
 *  most room round it: [x, y, z]. The rig used to step along +Z whatever stood there, and the ring
 *  home's living room is five metres across with a couch in it. Pure. */
function clearStep(at, walls, stepM = 1) {
  const ways = [[0, 1], [1, 0], [0, -1], [-1, 0]].map(([dx, dz]) => {
    const to = [at[0] + dx * stepM, at[1], at[2] + dz * stepM];
    return { to, clear: legClear(at, to, { walls: walls || [] }, STAGE_CLEAR_ENOUGH_M) };
  });
  return ways.reduce((a, b) => (b.clear > a.clear + 1e-6 ? b : a)).to;
}

/**
 * Where a leg that must be SEEN goes: the shared place farthest from `from` that every one of `watchers`
 * has in view (copresence-judge.js `farPlaceInView`), clear of what stands there, and, when `walkFrom`
 * is given, with a way from each of those points that a body fits along. [x, y, z] or null. Pure.
 */
function farStage(report, on, { from, watchers, viewM, walkFrom = [] }) {
  const walls = J.groundWalls(on.route) || [];
  let lost = 0;
  const fits = (p) => {
    if (lost >= WAYS_LOST || legClear(p, p, { walls }, STAGE_CLEAR_M) < STAGE_CLEAR_M) return false;
    if (walkFrom.every((a) => getsOut(on, a, p) && wayTo(on, a, p))) return true;
    lost++;
    return false;
  };
  return J.farPlaceInView(report, from, watchers, viewM, { fits });
}

/** Everything the stage is planned from in the tree: { home, shared, crew }. */
const readTree = (repo, readFile) => ({ home: readHome(repo, readFile), shared: readShared(repo, readFile), crew: readCrew(repo, readFile) });

/** `report` with what stands in it, ready to plan on: { route, pieces }. */
const furnished = (report, tree) => ({ route: reportWithFurniture(report, tree), pieces: sharedPieces(report, tree.shared) });

/** Where the relay stands a player whose join names no door: the middle of their plot, at eye height
 *  (crates/humanity-ship/src/ship_structure.rs `Plot::arrival`). `plot` is a place of the report. */
const plotMiddle = (plot) => [(Number(plot.min[0]) + Number(plot.max[0])) / 2, Number(plot.min[1]) + EYE_M, (Number(plot.min[2]) + Number(plot.max[2])) / 2];

/**
 * Every stage the run needs, planned before anything boots on a report of the shipped ship (the
 * committed fixture, which a Rust test holds to what the game reports): a stage the data no longer has
 * is said in seconds, not after a boot. `plots`: the --plots run's stages, not the walk's. `asked`: the
 * spots named on the command line, { pose, meet, crew }. Returns
 * { home, meet, crew, far, errors }. `viewM`: how far a walker watching sees, less the margin
 * (`farPlaceInView`). Pure.
 */
function preflight(report, tree, { distance, radius, viewM, plots = false, asked = {} }) {
  const errors = [];
  const own = ownPlot(report);
  const second = (report.places || []).find((p) => p.kind === "plot" && !p.own);
  if (!own || !second) return { errors: ["the report names no plot of the game's own, or no second one"] };
  if (!plots) {
    const home = homeStage(report, tree.home, { distance, radius, from: plotMiddle(second), pose: asked.pose || null });
    if (home.error) errors.push(`the walk at home: ${home.error}`);
    return { home, errors };
  }
  const on = furnished(report, tree);
  const meet = meetingStage(report, on, { gameDoor: own.door, walkerDoor: second.door, distance, radius, pose: asked.meet || null });
  if (meet.error) return { meet, errors: [`the meeting: ${meet.error}`] };
  const place = crewPlace(report, tree.crew);
  const crew = crewStage(report, on, crewSites(report, tree.crew, tree.shared), { place, from: meet.cam, pose: asked.crew || null });
  if (crew.error) errors.push(`the crew look: ${crew.error}`);
  const far = farStage(report, on, { from: own.door, watchers: [meet.plan.start, meet.plan.end], viewM, walkFrom: [own.door] });
  if (!far) errors.push(`the legs far from the door: no shared place within ${viewM} m of the walker at the meeting can be walked to`);
  return { meet, crew, far, errors };
}

/** The shared place on the deck the crew are posted to, or null. */
const crewPlace = (report, crew) => J.deckZones(report).find((z) => (crew || []).some((c) => c.post === zoneName(z))) || null;

/** How long a walk through `points` from `from` is, metres across the floor. */
const lengthOf = (from, points) => points.reduce((a, p, i) => a + Math.hypot(p[0] - (i ? points[i - 1] : from)[0], p[2] - (i ? points[i - 1] : from)[2]), 0);

module.exports = {
  EYE_M,
  STAGE_CLEAR_M,
  STAGE_CLEAR_ENOUGH_M,
  STAGE_EDGE_M,
  CAMERA_KEEP_M,
  CREW_NAMED_M,
  planLine,
  legClear,
  stageClear,
  clearStage,
  ownPlot,
  onPlot,
  homeOnPlot,
  roomOnPlot,
  readHome,
  homeStage,
  pieceWalls,
  reportWithFurniture,
  sharedPieces,
  readShared,
  readCrew,
  readTree,
  crewSites,
  crewInView,
  crewWatch,
  crewPlace,
  meetingStage,
  crewStage,
  clearStep,
  farStage,
  meetPace,
  RECORD_MAX_S,
  furnished,
  plotMiddle,
  preflight,
  lengthOf,
};
