// THE CELL HOMESTEAD'S WALK (2026-12-18, the ship generator's goal 3 and its home pod): the route
// the headless walk walks (`HumanityOS --sim walk --route FILE`: CI's "Headless walk" step, and the
// route check `just verify` runs, scripts/sim-walk-route.js). The storeys rig's own plan
// (storeys-judge.js `buildPlan`) was staged in the two-storey homestead of the 55 x 89 m acre, which
// went with the seed ship on 2026-12-18; it stays parked until a home with a stair, a ladder and an
// upper floor stands on the ring (storeys-judge.js PARKED). This plan walks what the one-person
// homestead on its cell has (docs/design/home-grid.md sections 3 and 4):
//
// - into the house from its front door, through the living room into the wet corner;
// - a hold into the house's street wall from inside (the body must stay on its side of it);
// - a jump under the house's roof slab, and one on the open grass under no slab;
// - the home lift: the car waits 18 m down in the home pod, so standing at its landing in the warm
//   greenhouse calls it, and the hold toward its shut door must not cross the door's line while the
//   car is away (an open shaft is an 18 m fall); then into the car, Shift down to the pod, out, a
//   walk round the shaft to the pod's stores and back, into the car, Space up, out.
//
// Every point is in the home's metres (the pod's walls, lift and furniture with its file's `at`
// added: data/ship/home_pod.ron) and is checked against the tree's data the way buildPlan checks the
// storeys route: no straight leg walks into a wall of the floor it is on except through a door with
// the body's radius to spare, none comes within the body's radius and FURNITURE_SLACK_M of a piece of
// furniture on that floor, each landing is within the lift's call reach and outside its car, each
// leg ends in the zone it is meant to, and the jumps stand under a slab and under none. A problem
// names what moved, so the route is re-staged before the walk is run.
//
// Usage: const CW = require("./cell-walk"); const { plan, problems } = CW.buildCellPlan(CW.readCellTree(repo));
//        CW.routeLegs(plan) -> the legs scripts/sim-walk-route.js writes.

"use strict";
const path = require("path");
const SJ = require("./storeys-judge");
const HF = require("./home-furniture");

/** The route's choices, in the home's metres (the pod's points too: its corner is at the file's `at`). */
const CELL_ROUTE = {
  // In at the front door (the design's spawn, just inside it), between the bed and the table's
  // pushed-in chair, across the living room and through the wet corner's door (its 0.8 m opening is x 31.7 to
  // 32.5 in the wall at z 39; the homestead turned onto the 34 x 55 m plot on 2026-12-19).
  studio_walk: [[31.675, 37.0], [32.1, 37.8], [32.1, 40.5]],
  studio_zone: "room-living",
  walk_ends_in: "room-wet",
  // The hold into the street wall, from inside the living room, south of the front door (z 23 to 24).
  wall: { a: [34.0, 34.05], b: [29.0, 34.05] },
  wall_from: [30.4, 34.6],
  wall_yaw: 0,
  // The jumps: under the house's roof slab, and on the open grass.
  jump_under: [32.6, 37.6],
  jump_open: [6.0, 44.0],
  jump_open_zone: "room-grass",
  // The home lift: the pod's structure "lift", its landings in front of its door on each floor.
  lift: "lift",
  landing: [31.6, 43.28],
  landing_zone: "room-warm",
  pod_landing_zone: "pod-works",
  // Round the shaft, between the rolling mill at its back and the trunk, to the stores' aisle in front of
  // their shelves, and back.
  pod_walk: [[31.6, 40.6], [27.7, 40.6]],
  pod_walk_ends_in: "pod-stores",
};

/// The lift's call reach past its car's footprint, metres (engine/footing.rs CALL_REACH_M).
const CALL_REACH_M = 1.0;
/// How long after a press or a call the walk waits for the car, past the ride's own time, seconds:
/// the car's speed-up and slow-down and the doors (engine/footing.rs).
const RIDE_SLACK_S = 4.0;

/** data/ship/home_pod.ron: { at [x, y, z], body (readHomeDesign's), lift { id, type_id, pos, rot_deg } }. */
function readPod(text) {
  const t = HF.stripComments(text);
  const at = t.match(/\bat\s*:\s*\(([^)]*)\)/);
  const lift = [...t.matchAll(/\(\s*id\s*:\s*"([^"]+)"\s*,\s*type_id\s*:\s*"([^"]+)"\s*,\s*pos\s*:\s*\(([^)]*)\)\s*(?:,\s*rot_deg\s*:\s*([-\d.]+))?/g)].map((m) => ({
    id: m[1],
    type_id: m[2],
    pos: m[3].split(",").map((v) => Number(v.trim())),
    rot_deg: m[4] === undefined ? 0 : Number(m[4]),
  }));
  return { at: at ? at[1].split(",").map((v) => Number(v.trim())) : null, body: SJ.readHomeDesign(text), structures: lift };
}

/** Everything the cell walk needs from the tree: the storeys plan's tree (the house, the structure
 *  types, the body's constants) with the pod's walls, zones and lift added in the home's metres,
 *  and the household's furniture, the pod's rows moved by the pod's `at`. `readFile` is injectable. */
function readCellTree(repo, readFile = (p) => require("fs").readFileSync(p, "utf8")) {
  const tree = SJ.readTreeData(repo, readFile);
  const pod = readPod(readFile(path.join(repo, "data", "ship", "home_pod.ron")));
  const at = pod.at || [NaN, NaN, NaN];
  const moved = (p) => (p.zone === "home-pod" ? { ...p, offset: [p.offset[0] + at[0], p.offset[1] + at[1], p.offset[2] + at[2]] } : p);
  const household = HF.readShippedHome(repo, readFile);
  const furniture = HF.footprints({ ...household, placements: household.placements.map(moved) });
  return {
    ...tree,
    furniture,
    pod_at: pod.at,
    pod_walls: pod.body.walls.map((w) => ({ ...w, a: [w.a[0] + at[0], w.a[1] + at[2]], b: [w.b[0] + at[0], w.b[1] + at[2]], base: (w.base || 0) + at[1] })),
    pod_zones: pod.body.zones.map((z) => ({ ...z, origin: [z.origin[0] + at[0], z.origin[1] + at[1], z.origin[2] + at[2]] })),
    pod_structures: pod.structures.map((s) => ({ ...s, pos: [s.pos[0] + at[0], s.pos[1] + at[1], s.pos[2] + at[2]] })),
  };
}

const fmtPt = (p) => `(${p.map((v) => Number(v).toFixed(2)).join(", ")})`;
const inZone = (zn, x, y, z) =>
  !!zn && x >= zn.origin[0] && x <= zn.origin[0] + zn.size[0] && z >= zn.origin[2] && z <= zn.origin[2] + zn.size[2] && y >= zn.origin[1] - 1e-6 && y < zn.origin[1] + zn.size[1];
const slabContains = (s, x, z) => x >= Math.min(s.a[0], s.b[0]) && x <= Math.max(s.a[0], s.b[0]) && z >= Math.min(s.a[1], s.b[1]) && z <= Math.max(s.a[1], s.b[1]);

/**
 * The cell walk, read from the tree: { plan, problems }. The plan is every point the legs use and
 * the floors and waits they need; each problem names what the layout no longer has where the route
 * expects it. `route` is CELL_ROUTE unless a test hands it another.
 */
function buildCellPlan(tree, route = CELL_ROUTE) {
  const problems = [];
  const eye = tree.eye_m;
  const radius = tree.radius_m;
  const knee = tree.knee_m;
  if (!(eye > 0) || !(radius > 0) || !(knee > 0)) problems.push("could not read EYE_HEIGHT_M, PLAYER_RADIUS and KNEE_M (crates/humanity-ship/src/wall_collision.rs)");
  if (!Array.isArray(tree.pod_at) || tree.pod_at.some((v) => !Number.isFinite(v))) problems.push("data/ship/home_pod.ron has no `at` (where the pod stands under its plot)");
  if (!Array.isArray(tree.furniture) || tree.furniture.length === 0) problems.push("read no furniture from the default start's household: the route could not be checked against what the walk stops at");
  const home = tree.home;
  const walls = { walls: [...home.walls, ...(tree.pod_walls || [])] };
  const zone = (id, list, file) => {
    const z = list.find((x) => x.id === id);
    if (!z) problems.push(`${file} has no zone "${id}"`);
    return z || null;
  };
  const houseZone = (id) => zone(id, home.zones, "data/homes/homestead.ron");
  const podZone = (id) => zone(id, tree.pod_zones || [], "data/ship/home_pod.ron");
  const slabAt = (x, z) => home.floors.filter((s) => slabContains(s, x, z)).sort((a, b) => b.top - a.top)[0] || null;
  const need = radius + SJ.LIMITS.FURNITURE_SLACK_M;
  /** Each straight leg of `pts` on `floor` (home metres): through no wall but by a door, clear of the furniture. */
  const walkOk = (what, floor, pts) => {
    for (let i = 1; i < pts.length; i++) {
      for (const w of SJ.wallsCrossed(walls, floor, eye, radius, pts[i - 1], pts[i])) {
        problems.push(`${what}: the straight leg ${fmtPt(pts[i - 1])} to ${fmtPt(pts[i])} walks into the wall ${fmtPt(w.a)} to ${fmtPt(w.b)} (base ${w.base})`);
      }
      for (const fp of SJ.furnitureNear(tree.furniture, floor, eye, knee, need, pts[i - 1], pts[i])) {
        problems.push(`${what}: the straight leg ${fmtPt(pts[i - 1])} to ${fmtPt(pts[i])} comes ${HF.clearance(fp, pts[i - 1], pts[i]).toFixed(2)} m from the ${fp.label} "${fp.id}" (the route keeps ${need.toFixed(2)} m clear)`);
      }
    }
    return pts;
  };
  const placeOk = (what, floor, p) => {
    for (const fp of SJ.furnitureNear(tree.furniture, floor, eye, knee, need, p, null)) {
      problems.push(`${what} ${fmtPt(p)} is ${HF.clearance(fp, p, p).toFixed(2)} m from the ${fp.label} "${fp.id}" (the route keeps ${need.toFixed(2)} m clear)`);
    }
  };

  // In at the front door: the design's spawn, inside it, in the living room.
  const front = Array.isArray(home.spawn) && home.spawn.length === 2 ? home.spawn : null;
  if (!front) problems.push("data/homes/homestead.ron has no spawn (where the first leg starts, inside the front door)");
  const studio = houseZone(route.studio_zone);
  if (front && studio && !inZone(studio, front[0], 0, front[1])) problems.push(`the spawn ${fmtPt(front)} is not in zone "${route.studio_zone}"`);
  const studioWalk = front ? walkOk("the front door into the wet corner", 0, [front, ...route.studio_walk]) : null;
  const walkEnd = route.studio_walk[route.studio_walk.length - 1];
  const wet = houseZone(route.walk_ends_in);
  if (wet && !inZone(wet, walkEnd[0], 0, walkEnd[1])) problems.push(`the walk in ends at ${fmtPt(walkEnd)}, outside zone "${route.walk_ends_in}"`);

  // The hold into the street wall: the wall stands on the ground, no door in it, the body inside.
  const wall = home.walls.find((w) => w.a && w.b && (w.base || 0) === 0 && Math.hypot(w.a[0] - route.wall.a[0], w.a[1] - route.wall.a[1]) < 1e-3 && Math.hypot(w.b[0] - route.wall.b[0], w.b[1] - route.wall.b[1]) < 1e-3);
  if (!wall) problems.push(`no ground wall from ${fmtPt(route.wall.a)} to ${fmtPt(route.wall.b)}: pick another wall for the wall leg`);
  else {
    const t = SJ.sideOf(route.wall.a, route.wall.b, route.wall_from[0], route.wall_from[1]);
    const ahead = [route.wall_from[0] + Math.sin(route.wall_yaw) * 3, route.wall_from[1] - Math.cos(route.wall_yaw) * 3];
    const hits = (() => {
      const r = [ahead[0] - route.wall_from[0], ahead[1] - route.wall_from[1]];
      const s = [route.wall.b[0] - route.wall.a[0], route.wall.b[1] - route.wall.a[1]];
      const den = r[0] * s[1] - r[1] * s[0];
      if (Math.abs(den) < 1e-9) return null;
      const u = ((route.wall.a[0] - route.wall_from[0]) * r[1] - (route.wall.a[1] - route.wall_from[1]) * r[0]) / den;
      const tt = ((route.wall.a[0] - route.wall_from[0]) * s[1] - (route.wall.a[1] - route.wall_from[1]) * s[0]) / den;
      return tt >= 0 && tt <= 1 && u >= 0 && u <= 1 ? u * Math.hypot(s[0], s[1]) : null;
    })();
    if (hits === null) problems.push(`the wall leg from ${fmtPt(route.wall_from)} does not face the wall ${fmtPt(route.wall.a)} to ${fmtPt(route.wall.b)} within 3 m`);
    else if (wall.openings.some((o) => o.kind !== "Window" && hits >= o.at - radius && hits <= o.at + o.width + radius)) problems.push(`the wall leg meets the wall ${hits.toFixed(2)} m along it, at a door`);
    if (Math.abs(t) < radius) problems.push(`the wall leg starts ${Math.abs(t).toFixed(2)} m from the wall: inside the body's radius`);
  }
  if (studio && !inZone(studio, route.wall_from[0], 0, route.wall_from[1])) problems.push(`the wall leg starts at ${fmtPt(route.wall_from)}, outside zone "${route.studio_zone}"`);
  placeOk("the wall leg's start", 0, route.wall_from);

  // The jumps: one under a slab, one under none on the open grass.
  if (!slabAt(route.jump_under[0], route.jump_under[1])) problems.push(`no floor slab over the jump point ${fmtPt(route.jump_under)}`);
  if (slabAt(route.jump_open[0], route.jump_open[1])) problems.push(`a floor slab stands over the open jump point ${fmtPt(route.jump_open)}`);
  const grass = houseZone(route.jump_open_zone);
  if (grass && !inZone(grass, route.jump_open[0], 0, route.jump_open[1])) problems.push(`the open jump point ${fmtPt(route.jump_open)} is outside zone "${route.jump_open_zone}"`);
  placeOk("the jump point under the roof", 0, route.jump_under);
  placeOk("the open jump point", 0, route.jump_open);

  // The home lift: the pod's car, its two stops (the pod's floor and the house's, 18 m up), and its
  // landings, one in front of its door on each floor, within its call reach and outside the car.
  const s = (tree.pod_structures || []).find((x) => x.id === route.lift);
  const ty = s && tree.types[s.type_id];
  let lift = null;
  if (!s) problems.push(`data/ship/home_pod.ron has no structure "${route.lift}"`);
  else if (!ty || ty.kind !== "Elevator" || !Array.isArray(ty.size)) problems.push(`"${route.lift}" is not an Elevator the structure types know (type "${s.type_id}")`);
  else {
    lift = { pos: s.pos, yaw: (s.rot_deg * Math.PI) / 180, w: ty.size[0], h: ty.size[1], d: ty.size[2], speed_m_s: ty.speed_m_s || 1.5 };
    if (!(s.pos[1] + ty.size[1] >= -1e-6)) problems.push(`the lift's frame, ${ty.size[1]} m from ${s.pos[1]}, does not reach the house's floor`);
  }
  const bottom = lift ? lift.pos[1] : NaN;
  const car = lift ? [lift.pos[0], lift.pos[2]] : null;
  const landingAt = (what, floor, p, zn) => {
    if (!lift) return;
    if (!SJ.inReach(lift, p[0], p[1], CALL_REACH_M)) problems.push(`${what} ${fmtPt(p)} is beyond the lift's call reach (1 m past its car)`);
    if (SJ.outsideFootprint(lift, p[0], p[1]) < radius) problems.push(`${what} ${fmtPt(p)} is within a body's radius of the car`);
    if (zn && !inZone(zn, p[0], floor, p[1])) problems.push(`${what} ${fmtPt(p)} is outside zone "${zn.id}"`);
    placeOk(what, floor, p);
    walkOk(`${what} into the car`, floor, [p, car]);
  };
  landingAt("the house's landing", 0, route.landing, houseZone(route.landing_zone));
  landingAt("the pod's landing", bottom, route.landing, podZone(route.pod_landing_zone));
  const podWalk = Number.isFinite(bottom) ? walkOk("round the shaft to the pod's stores", bottom, [route.landing, ...route.pod_walk]) : null;
  const podEnd = route.pod_walk[route.pod_walk.length - 1];
  const stores = podZone(route.pod_walk_ends_in);
  if (stores && Number.isFinite(bottom) && !inZone(stores, podEnd[0], bottom, podEnd[1])) problems.push(`the pod walk ends at ${fmtPt(podEnd)}, outside zone "${route.pod_walk_ends_in}"`);
  // The door the landing faces on the house's floor: the line the call's hold must not cross.
  const door = (() => {
    if (!lift) return null;
    const ahead = [route.landing, car];
    const w = home.walls.find((x) => x.a && x.b && (x.base || 0) <= 0 && (x.base || 0) + x.height > 0.4 && x.openings.some((o) => o.kind === "Door") && SJ.wallsCrossed({ walls: [{ ...x, openings: [] }] }, 0, eye, radius, ahead[0], ahead[1]).length);
    if (!w) problems.push(`no wall with a door between the house's landing ${fmtPt(route.landing)} and the car ${fmtPt(car)}`);
    return w ? { a: w.a, b: w.b } : null;
  })();
  const rise = lift ? 0 - bottom : NaN;
  const wait = lift ? rise / lift.speed_m_s + RIDE_SLACK_S : NaN;

  return {
    problems,
    plan: {
      eye_m: eye,
      front,
      studio_walk: studioWalk,
      wall: route.wall,
      wall_from: route.wall_from,
      wall_yaw: route.wall_yaw,
      jump_under: route.jump_under,
      jump_open: route.jump_open,
      landing: route.landing,
      car,
      door,
      pod_walk: podWalk,
      pod_floor: bottom,
      ride_wait_s: wait,
    },
  };
}

/** The legs scripts/sim-walk-route.js writes for `HumanityOS --sim walk` (its format: that file's header). */
function routeLegs(P) {
  const walk = (to) => ({ do: "walk", to });
  const hold = (keys, s, after) => ({ do: "hold", keys, s, after });
  const guide = (to, s) => ({ do: "guide", to, s });
  const back = [...P.pod_walk].reverse();
  return [
    { id: "in_at_the_front_door", place: P.front, floor: 0, yaw: SJ.yawTo(P.front, P.studio_walk[1]), steps: [walk(P.studio_walk.slice(1))] },
    { id: "wall", place: P.wall_from, floor: 0, yaw: P.wall_yaw, steps: [hold("forward", 1.6, 1.0)], wall: { a: P.wall.a, b: P.wall.b } },
    { id: "jump_under_roof", place: P.jump_under, floor: 0, yaw: 0, steps: [hold("jump", 0.1, 2.4)] },
    { id: "jump_open", place: P.jump_open, floor: 0, yaw: 0, steps: [hold("jump", 0.1, 2.4)] },
    // Standing at the landing calls the car up from the pod; the hold toward its shut door must not
    // cross the door's line while the car is away.
    { id: "lift_call", place: P.landing, floor: 0, yaw: SJ.yawTo(P.landing, P.car), steps: [hold("forward", 0.6, P.ride_wait_s)], wall: P.door },
    { id: "lift_down", steps: [walk([P.car]), hold("sprint", 0.15, P.ride_wait_s)] },
    { id: "lift_out_in_the_pod", steps: [walk([P.landing])] },
    { id: "pod_to_the_stores", steps: [walk(P.pod_walk.slice(1))] },
    { id: "pod_back_to_the_lift", steps: [walk(back.slice(1))] },
    { id: "lift_up", steps: [walk([P.car]), hold("jump", 0.15, P.ride_wait_s)] },
    { id: "lift_out_at_home", steps: [walk([P.landing])] },
    // "Guide me" (Maps increment 4, rung 3), followed blind from the front door: out to the Commons, and
    // down the home lift to the pod's workbench and back up. The walk heads only for the guide's ring.
    { id: "guided_to_the_commons", place: P.front, floor: 0, yaw: 0, steps: [guide("zone:commons", 90)] },
    // And home again from there, as the button "Take me home" leads (gui/pages/your_home.rs).
    { id: "taken_home", steps: [guide("home:r0-32-0", 90)] },
    { id: "guided_down_to_the_pod", place: P.front, floor: 0, yaw: 0, steps: [guide("thing:pod_workbench", 90)] },
    { id: "guided_back_up", steps: [guide("home:r0-32-0", 90)] },
    // THE LINE (docs/design/ship-network.md, rung 1): from the front door down the home's lift, out at the pod's roller door and along the
    // lowest floor to the cargo hall; from there up through the tram's stop into the town; and home.
    { id: "guided_to_the_cargo_hall", place: P.front, floor: 0, yaw: 0, steps: [guide("hall:cargo", 300)] },
    { id: "guided_up_into_the_town", steps: [guide("zone:town-centre", 300)] },
    { id: "guided_down_to_the_cargo_hall", steps: [guide("hall:cargo", 300)] },
    { id: "guided_home_along_the_line", steps: [guide("home:r0-32-0", 300)] },
  ];
}

module.exports = { CELL_ROUTE, RIDE_SLACK_S, readPod, readCellTree, buildCellPlan, routeLegs };
