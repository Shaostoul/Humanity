// The furniture and machines placed in a home, as the footprints the player's walk stops at
// (2026-11-14, BUG-306: the storeys rig walked its bedroom and wall legs through a shelf and a
// wardrobe, which the walk has stopped at since 2026-11-13).
//
// The game turns every placed machine into a turned box on the floor
// (crates/humanity-ship/src/crowd_nav/mesh.rs `Footprint::of_placed`): a box its size, a cylinder
// or a sphere its radius (size.0) each way, a pyramid its base; and a piece stops a body when it
// stands across the body's knee-to-eye band (`Footprint::stops_body`, the walls' rule). Since
// v0.1559.0 the player's walk stops at those boxes the way the crowd's does (src/engine/
// crowd_walk.rs `furniture_walls_near`), so a rig that plans a walk through a home must keep its
// route a body's radius clear of them, or the walk stops where the rig expected it to pass.
//
// This reads data/machines/<home>.ron (its `instances` and its `arrays`, expanded as
// `MachineHome::all_instances` does, over the shapes and sizes of the one catalog,
// data/machines/catalog.ron, with the file's own `overrides` on top) and gives each placement's
// footprint in the home's own metres: since minimum-home rung 1 (2026-12-12) a row in the home's
// zone is measured from the design's trunk, so the reader adds the trunk back
// (`machines::zone_world_pos`, less its 0.3 m clamp, which no piece inside the house reaches). A
// screen resized in the build editor (`screen_size_m`) is read at its catalog size; the homes in
// data/ have none.
//
// Each reader takes a file's text, except `readShippedHome`, which reads its files from the tree
// (the default start in data/homes/starts.ron names the design and the household). Tested in
// scripts/tests/home-furniture.test.js.

"use strict";

const fs = require("node:fs");
const path = require("node:path");

/** The text with its `//` and block comments taken out, leaving strings whole (a URL in a label). */
function stripComments(text) {
  const s = String(text || "");
  let out = "";
  let i = 0;
  while (i < s.length) {
    const c = s[i];
    if (c === '"') {
      let j = i + 1;
      while (j < s.length && s[j] !== '"') j += s[j] === "\\" ? 2 : 1;
      out += s.slice(i, j + 1);
      i = j + 1;
    } else if (c === "/" && s[i + 1] === "/") {
      while (i < s.length && s[i] !== "\n") i++;
    } else if (c === "/" && s[i + 1] === "*") {
      const end = s.indexOf("*/", i + 2);
      i = end < 0 ? s.length : end + 2;
    } else {
      out += c;
      i++;
    }
  }
  return out;
}

/** The index of the bracket that closes the one at `open`, skipping strings; -1 if none. */
function closer(s, open) {
  let depth = 0;
  for (let i = open; i < s.length; i++) {
    const c = s[i];
    if (c === '"') {
      i++;
      while (i < s.length && s[i] !== '"') i += s[i] === "\\" ? 2 : 1;
    } else if (c === "(" || c === "[" || c === "{") depth++;
    else if (c === ")" || c === "]" || c === "}") {
      if (--depth === 0) return i;
    }
  }
  return -1;
}

/** Where `key:` stands at the top level of `body` (outside every bracket and string): the index
 *  just past its colon, or -1. */
function topKey(body, key) {
  const re = new RegExp(`^${key}\\s*:`);
  let depth = 0;
  for (let i = 0; i < body.length; i++) {
    const c = body[i];
    if (c === '"') {
      i++;
      while (i < body.length && body[i] !== '"') i += body[i] === "\\" ? 2 : 1;
    } else if (c === "(" || c === "[" || c === "{") depth++;
    else if (c === ")" || c === "]" || c === "}") depth--;
    else if (depth === 0 && /\w/.test(c) && !/\w/.test(body[i - 1] || "")) {
      const m = re.exec(body.slice(i, i + key.length + 8));
      if (m) return i + m[0].length;
    }
  }
  return -1;
}

/** The bracketed value (its inside) that follows top-level `key:`, past an optional `Some(`, or null. */
function bracketed(body, key) {
  let at = topKey(body, key);
  if (at < 0) return null;
  const rest = body.slice(at);
  const some = /^\s*Some\s*\(/.exec(rest);
  if (some) at += some[0].length;
  const open = body.slice(at).search(/[([{]/);
  if (open < 0) return null;
  const start = at + open;
  const end = closer(body, start);
  return end < 0 ? null : body.slice(start + 1, end);
}
const numbers = (inside) => (inside === null ? null : inside.split(",").map((v) => Number(v.trim())).filter((v) => Number.isFinite(v)));
function scalar(body, key) {
  const at = topKey(body, key);
  if (at < 0) return null;
  const m = /^\s*(?:Some\s*\(\s*)?("(?:[^"\\]|\\.)*"|-?[\d.]+)/.exec(body.slice(at));
  if (!m) return null;
  return m[1][0] === '"' ? m[1].slice(1, -1) : Number(m[1]);
}

/** The top-level `( ... )` items of a list's inside, strings skipped. */
function items(inside) {
  const out = [];
  const s = inside || "";
  for (let i = 0; i < s.length; i++) {
    if (s[i] === '"') {
      i++;
      while (i < s.length && s[i] !== '"') i += s[i] === "\\" ? 2 : 1;
    } else if (s[i] === "(") {
      const end = closer(s, i);
      if (end < 0) break;
      out.push(s.slice(i + 1, end));
      i = end;
    }
  }
  return out;
}

/** The definitions of a `{ "id": (...), ... }` block: { id: { shape, size, label, model?, model_yaw? } }. */
function readDefs(block) {
  const out = {};
  const cat = block || "";
  const entry = /"([^"]+)"\s*:\s*\(/g;
  let m;
  while ((m = entry.exec(cat))) {
    const open = m.index + m[0].length - 1;
    const end = closer(cat, open);
    if (end < 0) break;
    const def = cat.slice(open + 1, end);
    // `model`: the row's 3D model, when it draws one (the model inspector, scripts/inspect-model.js).
    out[m[1]] = { shape: scalar(def, "shape") || "box", size: numbers(bracketed(def, "size")), label: scalar(def, "label") || "" };
    const model = scalar(def, "model");
    if (model) out[m[1]].model = model;
    // `model_yaw`: the turn the model gets inside its box (model inspector rung 2), degrees.
    const yaw = scalar(def, "model_yaw");
    if (typeof yaw === "number" && yaw !== 0) out[m[1]].model_yaw = yaw;
    entry.lastIndex = end + 1;
  }
  return out;
}

/** The text inside a RON file's outermost brackets, comments stripped. */
function rootOf(text) {
  const t = stripComments(text);
  return t.slice(t.indexOf("(") + 1, closer(t, t.indexOf("(")));
}

/**
 * The one machine catalog (data/machines/catalog.ron, minimum-home rung 1, 2026-12-12): every type,
 * its `machines` and its `furniture`, { id: def } as `readDefs` reads them.
 */
function readCatalog(text) {
  const root = rootOf(text);
  return { ...readDefs(bracketed(root, "machines")), ...readDefs(bracketed(root, "furniture")) };
}

/**
 * What each type is, in words: { id: { label, category, furniture } } for the `{ "id": (...) }` blocks
 * named in `blocks` at a RON file's top level (`[["machines", false], ["furniture", true]]` for the
 * catalog, `[["overrides", false]]` for a home's own rows). `category` is the row's (Power, Water,
 * Food, ...; "" when it names none, as the catalog's furniture rows do), `furniture` whether it came
 * from a furniture block. Read by the website's example home (scripts/gen-game-example.js).
 */
function readKinds(text, blocks) {
  const root = rootOf(text);
  const out = {};
  for (const [block, furniture] of blocks) {
    const cat = bracketed(root, block) || "";
    const entry = /"([^"]+)"\s*:\s*\(/g;
    let m;
    while ((m = entry.exec(cat))) {
      const open = m.index + m[0].length - 1;
      const end = closer(cat, open);
      if (end < 0) break;
      const def = cat.slice(open + 1, end);
      out[m[1]] = { label: scalar(def, "label") || "", category: scalar(def, "category") || "", furniture };
      entry.lastIndex = end + 1;
    }
  }
  return out;
}

/** A home design's trunk (data/homes/<kind>.ron `trunk: (x, z)`), [x, z]; [0, 0] when it has none. */
function readTrunk(designText) {
  const m = /\btrunk:\s*\(\s*([-\d.]+)\s*,\s*([-\d.]+)\s*\)/.exec(stripComments(designText));
  return m ? [Number(m[1]), Number(m[2])] : [0, 0];
}

/** One room row of a design or a shared place, { id, label, origin: [x, y, z], size: [w, h, d] }, or
 *  null for a row without a place on the floor. */
function readRoom(row) {
  const [id, origin, size] = [scalar(row, "id"), numbers(bracketed(row, "origin")), numbers(bracketed(row, "size"))];
  if (!id || !origin || origin.length !== 3 || !size || size.length !== 3) return null;
  return { id, label: scalar(row, "label") || "", origin, size };
}

/**
 * The rooms a home design names (data/homes/<kind>.ron, its body's `zones`), each { id, label, origin,
 * size } in the home's own metres. Read by the rigs that stand somebody in a room by what the design
 * says it is (scripts/lib/copresence-stage.js: the open grass).
 */
function readRooms(designText) {
  return items(bracketed(bracketed(rootOf(designText), "body") || "", "zones")).map(readRoom).filter(Boolean);
}

/**
 * The ship's shared places (data/ship/shared_places.ron): { <place id>: [rooms] }, each room { id,
 * label, origin, size } in the place's own metres (`readRooms`).
 */
function readSharedRooms(text) {
  const out = {};
  for (const place of items(bracketed(rootOf(text), "places"))) {
    const zone = bracketed(place, "zone");
    const id = zone && scalar(zone, "id");
    if (id) out[id] = items(bracketed(bracketed(zone, "body") || "", "zones")).map(readRoom).filter(Boolean);
  }
  return out;
}

/**
 * The rows of a file that is one list (`[ ( id: "...", ... ), ... ]`, as data/npc/crew.ron and chores.ron
 * are): each row's `fields` as scalars, and `more`'s as "numbers" (a tuple) or "words" (a list of
 * strings).
 */
function readRows(text, fields, more = {}) {
  return items(stripComments(text)).map((row) => {
    const out = {};
    for (const k of fields) out[k] = scalar(row, k);
    for (const [k, kind] of Object.entries(more)) {
      const inner = bracketed(row, k);
      out[k] = kind === "numbers" ? numbers(inner) : [...String(inner || "").matchAll(/"([^"]*)"/g)].map((m) => m[1]);
    }
    return out;
  });
}

/**
 * A garden plan (data/homes/gardens/<plan>.ron): { zone, plants }.
 *   zone     the room it fills
 *   plants   how many rows of beds, plants and planted lines it has: 0 for a plan that only says what
 *            the grass is laid in
 */
function readGardenPlan(text) {
  const root = rootOf(text);
  const count = (key) => items(bracketed(root, key)).length;
  return { zone: scalar(root, "zone"), plants: count("beds") + count("plants") + count("rows") };
}

/**
 * A machine home (data/machines/<home>.ron): { catalog: { name: { shape, size, label, model?, model_yaw? } },
 * placements: [{ id, machine, offset: [x, y, z], rotation, zone, room }] } with its arrays expanded
 * (`MachineHome::all_instances`: row r, column c at origin + (c * spacing.0, 0, r * spacing.1),
 * id `<prefix>_<index>`, unturned).
 *
 * `ctx.catalog` is the one catalog (`readCatalog`), which the file's own `overrides` go over, as
 * `MachineHome::resolve_catalog` does; without it the catalog is the overrides alone. `ctx.trunk` is
 * the design's trunk (`readTrunk`): a row in the "home" zone is measured from it since rung 1, and
 * comes back measured from the home's corner, the metres a room's box is given in.
 */
function readMachineHome(text, ctx = {}) {
  const root = rootOf(text);
  const catalog = { ...(ctx.catalog || {}), ...readDefs(bracketed(root, "overrides")) };
  const [tx, tz] = ctx.trunk || [0, 0];
  const home = (zone, [x, y, z]) => (zone === "home" || zone === "" ? [x + tx, y, z + tz] : [x, y, z]);
  const placements = items(bracketed(root, "instances")).map((it) => ({
    id: scalar(it, "id"),
    machine: scalar(it, "machine"),
    offset: home(scalar(it, "zone") || "", numbers(bracketed(it, "offset"))),
    rotation: scalar(it, "rotation") || 0,
    zone: scalar(it, "zone") || "",
    room: scalar(it, "room") || "",
  }));
  for (const arr of items(bracketed(root, "arrays"))) {
    const origin = numbers(bracketed(arr, "origin"));
    const spacing = numbers(bracketed(arr, "spacing"));
    const rows = scalar(arr, "rows") || 0;
    const cols = scalar(arr, "cols") || 0;
    let idx = 0;
    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        placements.push({
          id: `${scalar(arr, "id_prefix")}_${idx++}`,
          machine: scalar(arr, "machine"),
          offset: home(scalar(arr, "zone") || "", [origin[0] + c * spacing[0], origin[1], origin[2] + r * spacing[1]]),
          rotation: 0,
          zone: scalar(arr, "zone") || "",
          room: scalar(arr, "room") || "",
        });
      }
    }
  }
  return { catalog, placements };
}

/**
 * The default start of data/homes/starts.ron, as a new player gets it: { id, design, machines },
 * `design` the home design it builds (data/homes/shipped/<design>.ron) and `machines` its FIRST
 * household's machine file (data/machines/<machines>), the household a new player is given
 * (crates/humanity-ship/src/starts.rs). Null when the file names no default or the default is not
 * among its starts.
 */
function readDefaultStart(text) {
  const root = rootOf(text);
  const id = scalar(root, "default");
  const start = items(bracketed(root, "starts")).find((s) => scalar(s, "id") === id);
  if (!start) return null;
  const first = items(bracketed(start, "households"))[0];
  const content = (bracketed(start, "home_content") || "").split(",").map((w) => w.trim()).filter(Boolean);
  return { id, design: scalar(start, "design"), plot_kind: scalar(start, "plot_kind"), machines: first ? scalar(first, "machines") : null, home_content: content };
}

/**
 * A shipped household's machines as the game resolves them: data/machines/<file> over the one
 * catalog, its rows measured from the home's corner (the trunk of data/homes/shipped/<kind>.ron
 * added back). By default the household a new player is given, the default start's first
 * (data/homes/starts.ron, `readDefaultStart`), on that start's design: what the walking rigs keep
 * clear of. Until 2026-12-18 the default was named here, the acre's family home (home.ron); the
 * ship generator's one start put the one-person cell's household (home_cell.ron) on a homestead
 * design 21 x 34 m, and home.ron's rows measured from the new design's trunk landed nowhere near its
 * rooms, so the default is read from the file the game reads it from.
 * `readFile(path)` reads one file (fs.readFileSync by default, as the judges' tree readers take it).
 */
function readShippedHome(repo, readFile = (p) => fs.readFileSync(p, "utf8"), file = null, kind = null) {
  const rd = (...p) => readFile(path.join(repo, ...p));
  if (!file || !kind) {
    const start = readDefaultStart(rd("data", "homes", "starts.ron"));
    if (!start || !start.design || !start.machines) throw new Error("data/homes/starts.ron names no default start with a design and a household");
    file = file || start.machines;
    kind = kind || start.design;
  }
  return readMachineHome(rd("data", "machines", file), { catalog: readCatalog(rd("data", "machines", "catalog.ron")), trunk: readTrunk(rd("data", "homes", "shipped", `${kind}.ron`)) });
}

/**
 * Each placement's footprint, `Footprint::of_placed`: { id, machine, label, room, centre: [x, z],
 * half: [hx, hz], yaw, y0, y1 } in the home's metres (`room`: the zone id its row names). A
 * placement whose machine the catalog does not have is left out, as `MachineHome::placements`
 * leaves it.
 */
function footprints(machineHome) {
  const out = [];
  for (const p of machineHome.placements) {
    const def = machineHome.catalog[p.machine];
    if (!def || !Array.isArray(def.size) || def.size.length < 3 || !Array.isArray(p.offset)) continue;
    const [sx, sy, sz] = def.size;
    const [x, y, z] = p.offset;
    const [half, y0, y1] =
      def.shape === "sphere" ? [[sx, sx], y, y + 2 * sx] : def.shape === "cylinder" ? [[sx, sx], y, y + sy] : def.shape === "pyramid" ? [[sx / 2, sx / 2], y, y + sy] : [[sx / 2, sz / 2], y, y + sy];
    out.push({ id: p.id, machine: p.machine, label: def.label || p.machine, room: p.room || "", centre: [x, z], half, yaw: (p.rotation * Math.PI) / 180, y0, y1 });
  }
  return out;
}

/** The floor point in the footprint's own frame (`Footprint::local`). */
function local(fp, x, z) {
  const dx = x - fp.centre[0];
  const dz = z - fp.centre[1];
  const s = Math.sin(fp.yaw);
  const c = Math.cos(fp.yaw);
  return [c * dx - s * dz, s * dx + c * dz];
}
/** The footprint's frame point in the home (glam's turn about +Y, `Footprint::walls`). */
function world(fp, lx, lz) {
  const s = Math.sin(fp.yaw);
  const c = Math.cos(fp.yaw);
  return [fp.centre[0] + c * lx + s * lz, fp.centre[1] - s * lx + c * lz];
}

/** The footprint's four corners in the home, [x, z] each. */
function corners(fp) {
  const [hx, hz] = fp.half;
  return [
    world(fp, -hx, -hz),
    world(fp, hx, -hz),
    world(fp, hx, hz),
    world(fp, -hx, hz),
  ];
}

/** How far (x, z) is from the footprint's edge: 0 on it, below 0 inside (`Footprint::distance`). */
function distance(fp, x, z) {
  const [lx, lz] = local(fp, x, z);
  const qx = Math.abs(lx) - fp.half[0];
  const qz = Math.abs(lz) - fp.half[1];
  return Math.hypot(Math.max(qx, 0), Math.max(qz, 0)) + Math.min(Math.max(qx, qz), 0);
}

/** Whether the piece stands across the knee-to-eye band of a body with its feet at `feet`
 *  (`Footprint::stops_body`): a rug under the knee is walked over, a lamp over the head under. */
const stopsBody = (fp, feet, eye, knee) => fp.y0 < feet + eye && fp.y1 > feet + knee;

/** Distance from (x, z) to the segment a..b. */
function segPoint(a, b, x, z) {
  const dx = b[0] - a[0];
  const dz = b[1] - a[1];
  const t = Math.max(0, Math.min(1, ((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz || 1)));
  return Math.hypot(x - (a[0] + t * dx), z - (a[1] + t * dz));
}

/**
 * How close the straight walk p->q (or a body placed at p, with no q) comes to the footprint: 0
 * when it crosses it, else the least distance. Exact: the segment is clipped against the box in the box's frame (a crossing), and two
 * convex shapes that do not meet are closest at a corner of one of them (the segment's ends, or
 * the box's four corners against the segment).
 */
function clearance(fp, p, q = p) {
  const [px, pz] = local(fp, p[0], p[1]);
  const [qx, qz] = local(fp, q[0], q[1]);
  let t0 = 0;
  let t1 = 1;
  const clip = (d, lo, hi, o) => {
    if (Math.abs(d) < 1e-12) return o >= lo && o <= hi;
    let a = (lo - o) / d;
    let b = (hi - o) / d;
    if (a > b) [a, b] = [b, a];
    t0 = Math.max(t0, a);
    t1 = Math.min(t1, b);
    return t0 <= t1;
  };
  const [hx, hz] = fp.half;
  if (clip(qx - px, -hx, hx, px) && clip(qz - pz, -hz, hz, pz)) return 0;
  let best = Math.min(Math.max(distance(fp, p[0], p[1]), 0), Math.max(distance(fp, q[0], q[1]), 0));
  for (const [x, z] of corners(fp)) best = Math.min(best, segPoint(p, q, x, z));
  return best;
}

module.exports = { stripComments, readCatalog, readKinds, readTrunk, readDefaultStart, readMachineHome, readRooms, readSharedRooms, readRows, readGardenPlan, readShippedHome, footprints, corners, distance, stopsBody, clearance };
