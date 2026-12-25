// The home's furniture as the walk's footprints (scripts/lib/home-furniture.js): what the storeys
// rig keeps its route clear of (BUG-306).
//
// Run: node --test scripts/tests/home-furniture.test.js   (in `just rig-tests`)
//
// The reader on a small machine home written the way data/machines/home.ron is (comments with
// brackets in them, a URL inside a string, ports nested in a def, an array of beds), the footprint
// of each shape as `Footprint::of_placed` makes it (crates/humanity-ship/src/crowd_nav/mesh.rs),
// the knee-to-eye rule, and the exact clearance of a straight walk; then the real file.

const { test } = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");

const HF = require("../lib/home-furniture.js");

const SMALL = `// A test home (a comment with (brackets) and "quotes" in it)
(
    ship_machines: Some("ship.ron"),
    overrides: {
        "wardrobe": (
            shape: "box",
            size: (1.20, 2.00, 0.60),
            label: "Wardrobe",
            // its maker's page (https://example.org/wardrobe) and a size in a comment: size: (9, 9, 9)
            ports: [
                (
                    utility: Electricity,
                    label: "lamp (5 W, size: (1, 1, 1))",
                    anchor: (0.0, 0.0, 0.0),
                ),
            ],
        ),
        "tank": (
            shape: "cylinder",
            size: (0.40, 1.50, 0.40),
            label: "see https://example.org/tank",
        ),
        "ball": (
            shape: "sphere",
            size: (0.25, 0.25, 0.25),
        ),
        "rug": (
            shape: "box",
            size: (3.00, 0.02, 2.00),
            label: "Rug",
        ),
        "bed_row": (
            shape: "box",
            size: (1.0, 0.5, 2.0),
        ),
    },
    instances: [
        (
            id: "wardrobe_1",
            machine: "wardrobe",
            room: "room-a",
            offset: (10.0, 3.0, 20.0),
            rotation: 90.0,
            zone: "home",
        ),
        (
            id: "tank_1",
            machine: "tank",
            room: "room-a",
            offset: (12.0, 0.0, 20.0),
            rotation: 0.0,
            zone: "home",
        ),
        (
            id: "ball_1",
            machine: "ball",
            room: "room-a",
            offset: (14.0, 0.0, 20.0),
            rotation: 0.0,
            zone: "home",
        ),
        (
            id: "rug_1",
            machine: "rug",
            room: "room-a",
            offset: (10.0, 3.0, 24.0),
            rotation: 0.0,
            zone: "home",
        ),
        (
            id: "ghost_1",
            machine: "not_in_the_catalog",
            room: "room-a",
            offset: (0.0, 0.0, 0.0),
            rotation: 0.0,
            zone: "home",
        ),
    ],
    arrays: [
        (
            machine: "bed_row",
            room: "room-b",
            origin: (30.0, 0.0, 50.0),
            rows: 2,
            cols: 3,
            spacing: (2.5, 3.0),
            id_prefix: "bed",
            zone: "home",
        ),
    ],
    connections: [],
)
`;

const near = (a, b, what) => assert.ok(Math.abs(a - b) < 1e-9, `${what}: ${a} is not ${b}`);

test("the reader reads the overrides, the instances and the arrays, comments and strings aside", () => {
  const h = HF.readMachineHome(SMALL);
  assert.deepStrictEqual(Object.keys(h.catalog), ["wardrobe", "tank", "ball", "rug", "bed_row"]);
  assert.deepStrictEqual(h.catalog.wardrobe, { shape: "box", size: [1.2, 2, 0.6], label: "Wardrobe" }, "the def's own size, not a port's or a comment's");
  assert.strictEqual(h.catalog.tank.label, "see https://example.org/tank", "a URL inside a string is not a comment");
  assert.deepStrictEqual(
    h.placements.map((p) => p.id),
    ["wardrobe_1", "tank_1", "ball_1", "rug_1", "ghost_1", "bed_0", "bed_1", "bed_2", "bed_3", "bed_4", "bed_5"]
  );
  const w = h.placements[0];
  assert.deepStrictEqual([w.machine, w.offset, w.rotation, w.zone, w.room], ["wardrobe", [10, 3, 20], 90, "home", "room-a"]);
  assert.strictEqual(h.placements.find((p) => p.id === "bed_4").room, "room-b", "an array cell keeps its array's room");
  // MachineHome::all_instances: row r, column c at origin + (c * spacing.0, 0, r * spacing.1).
  assert.deepStrictEqual(h.placements.find((p) => p.id === "bed_4").offset, [32.5, 0, 53]);
});

test("the one catalog goes under the file's overrides, and home rows come back from the trunk (minimum-home rung 1)", () => {
  const CATALOG = `// The one catalog (a comment with (brackets))
(
    machines: {
        "tank": (shape: "cylinder", size: (0.5, 2.0, 0.5), label: "Big tank"),
    },
    furniture: {
        "chair": (shape: "box", size: (0.5, 0.9, 0.5), label: "Chair"),
    },
)
`;
  const h = HF.readMachineHome(SMALL, { catalog: HF.readCatalog(CATALOG), trunk: [2.5, 36] });
  assert.deepStrictEqual(h.catalog.chair, { shape: "box", size: [0.5, 0.9, 0.5], label: "Chair" }, "a catalog type the file does not override");
  assert.strictEqual(h.catalog.tank.label, "see https://example.org/tank", "the file's override wins over the catalog's");
  assert.deepStrictEqual(h.placements[0].offset, [12.5, 3, 56], "a home row measured from the trunk comes back from the corner");
  assert.deepStrictEqual(h.placements.find((p) => p.id === "bed_4").offset, [35, 0, 89], "an array cell too");
  assert.deepStrictEqual(HF.readTrunk('(kind: "x", door: (1.0, 2.0), trunk: (2.5, 36.0), body: ())'), [2.5, 36]);
  assert.deepStrictEqual(HF.readTrunk('(kind: "x", door: (1.0, 2.0), body: ())'), [0, 0], "a design with no trunk: the corner");
});

test("each shape's footprint is the one Footprint::of_placed makes", () => {
  const fps = HF.footprints(HF.readMachineHome(SMALL));
  assert.ok(!fps.some((f) => f.id === "ghost_1"), "a machine the catalog does not have is left out, as placements leaves it");
  const by = (id) => fps.find((f) => f.id === id);
  // A box: half its width and depth, turned by its rotation, from its floor to its height.
  const w = by("wardrobe_1");
  assert.deepStrictEqual([w.centre, w.half, w.y0, w.y1], [[10, 20], [0.6, 0.3], 3, 5]);
  near(w.yaw, Math.PI / 2, "turned 90 degrees");
  // Turned 90 degrees, its 1.2 m width runs along z: 0.3 m each way in x, 0.6 m in z.
  near(HF.distance(w, 10.3, 20), 0, "on its east face");
  near(HF.distance(w, 10, 20.6), 0, "on its south face");
  near(HF.distance(w, 11, 20), 0.7, "0.7 m east of it");
  // A cylinder: size.0 is its radius, each way.
  assert.deepStrictEqual([by("tank_1").half, by("tank_1").y1], [[0.4, 0.4], 1.5]);
  // A sphere: its radius each way, standing on the floor (its centre a radius up).
  assert.deepStrictEqual([by("ball_1").half, by("ball_1").y0, by("ball_1").y1], [[0.25, 0.25], 0, 0.5]);
});

test("a piece stops a body only across its knee-to-eye band", () => {
  const fps = HF.footprints(HF.readMachineHome(SMALL));
  const by = (id) => fps.find((f) => f.id === id);
  const [EYE, KNEE] = [1.7, 0.4];
  assert.ok(HF.stopsBody(by("wardrobe_1"), 3, EYE, KNEE), "a wardrobe upstairs stops a body upstairs");
  assert.ok(!HF.stopsBody(by("wardrobe_1"), 0, EYE, KNEE), "and not one on the floor under it");
  assert.ok(!HF.stopsBody(by("rug_1"), 3, EYE, KNEE), "a rug under the knee is walked over");
  assert.ok(HF.stopsBody(by("ball_1"), 0, EYE, KNEE), "a 0.5 m ball reaches over the knee");
});

test("a straight walk's clearance is exact: through a piece 0, past its face the gap, past its corner the corner's", () => {
  const w = HF.footprints(HF.readMachineHome(SMALL)).find((f) => f.id === "wardrobe_1"); // x 9.7..10.3, z 19.4..20.6
  assert.strictEqual(HF.clearance(w, [8, 20], [12, 20]), 0, "straight through it");
  assert.strictEqual(HF.clearance(w, [8, 20], [10, 20]), 0, "into it and stopping inside");
  near(HF.clearance(w, [8, 19], [12, 19]), 0.4, "0.4 m north of its north face, all the way along");
  near(HF.clearance(w, [10.8, 15], [10.8, 25]), 0.5, "0.5 m east of its east face");
  near(HF.clearance(w, [8, 20], [9.2, 20]), 0.5, "stopping 0.5 m short of it");
  // Diagonally past its north-east corner (10.3, 19.4), x - z = -9.1: the line x - z = -8.6 runs
  // 0.5/sqrt 2 off it, and the walk passes the corner's foot on it, (10.55, 19.15).
  near(HF.clearance(w, [10.0, 18.6], [11.4, 20.0]), 0.5 / Math.SQRT2, "past its corner");
  near(HF.clearance(w, [10.8, 19.4], [11.8, 20.4]), 0.5, "a walk that starts past the corner: its start is nearest");
  near(HF.clearance(w, [10.8, 19.4]), 0.5, "a placement 0.5 m east of the corner");
});

// THE DEFAULT HOUSEHOLD (2026-12-18): `readShippedHome` reads the household a new player is given,
// the default start's first, on that start's design, from data/homes/starts.ron, the file the game
// reads it from. Until then it named the acre's family home (home.ron) itself, and when the ship
// generator's one start put the one-person cell's household on a 21 x 34 m homestead, home.ron's
// rows measured from the new design's trunk landed out in the grass and past the cell's edge.
test("the default start is read as the game reads it: its design, its first household", () => {
  const STARTS = `// starts (a comment with (brackets) and "default: \\"x\\"" in it)
(
    default: "flat",
    starts: [
        (id: "bunk", name: "Bunk (a bed)", design: "bunk", households: [(id: "solo", name: "Just you", machines: "bunk.ron")]),
        (
            id: "flat",
            name: "Flat",
            sentence: "Two rooms (and a balcony), machines: \\"none\\".",
            design: "flat_design",
            plot_kind: "terrace",
            home_content: [Herd, Decorations],
            households: [
                (id: "family", name: "A family of three", machines: "flat_family.ron"),
                (id: "solo", name: "Just you", machines: "flat_solo.ron"),
            ],
        ),
    ],
)
`;
  const flat = { id: "flat", design: "flat_design", plot_kind: "terrace", machines: "flat_family.ron", home_content: ["Herd", "Decorations"] };
  assert.deepStrictEqual(HF.readDefaultStart(STARTS), flat, "the default, not the first start; its first household");
  assert.deepStrictEqual(HF.readDefaultStart(STARTS.replace("            home_content: [Herd, Decorations],\n", "")).home_content, [], "a start that says nothing of its content comes with none");
  assert.strictEqual(HF.readDefaultStart(STARTS.replace('default: "flat"', 'default: "loft"')), null, "a default no start has");
  const read = [];
  const files = { "starts.ron": STARTS, "catalog.ron": "(machines: {}, furniture: {})", "flat_family.ron": "(instances: [(id: \"a_1\", machine: \"a\", room: \"r\", offset: (1.0, 0.0, 2.0), rotation: 0.0, zone: \"home\")])", "flat_design.ron": '(kind: "flat_design", door: (0.0, 1.0), trunk: (3.0, 4.0), body: ())' };
  const h = HF.readShippedHome("R", (p) => {
    read.push(path.basename(p));
    return files[path.basename(p)];
  });
  assert.deepStrictEqual(read, ["starts.ron", "flat_family.ron", "catalog.ron", "flat_design.ron"], "the default start names the files read");
  assert.deepStrictEqual([h.placements[0].offset, h.placements[0].room], [[4, 0, 6], "r"], "the row measured back from the start design's trunk, its room kept");
});

// What the co-presence rig's stage is planned round (lib/copresence-stage.js, 2026-12-23): a home's rooms,
// the rooms of the ship's shared places, the crew and their chores, and which rooms have beds in them.
test("the rooms, the shared places, the rows and the gardens read, and a row that is not one is left out", () => {
  const room = '(id: "hall", label: "The hall", origin: (1.0, 0.0, 2.0), size: (3.0, 2.5, 4.0))';
  const hall = { id: "hall", label: "The hall", origin: [1, 0, 2], size: [3, 2.5, 4] };
  // One room with no size: not a room.
  assert.deepStrictEqual(HF.readRooms(`(kind: "x", body: (zones: [${room}, (id: "ghost", origin: (0.0, 0.0, 0.0))]))`), [hall]);
  assert.deepStrictEqual(HF.readRooms('(kind: "x", body: ())'), [], "a design with no zones has no rooms");
  assert.deepStrictEqual(HF.readSharedRooms(`(places: [(zone: (id: "square", body: (zones: [${room}]))), (zone: (id: "lawn", body: ())), (note: "no zone")])`), { square: [hall], lawn: [] });
  const rows = HF.readRows('[ // the crew\n (id: "a", place: "square", spot: (1.0, -2.5), roles: ["cook", "medic"]), (id: "b", place: "lawn") ]', ["id", "place"], { spot: "numbers", roles: "words" });
  assert.deepStrictEqual(rows[0], { id: "a", place: "square", spot: [1, -2.5], roles: ["cook", "medic"] });
  assert.deepStrictEqual([rows.length, rows[1].place, rows[1].roles], [2, "lawn", []], "a row with less said still reads");
  assert.deepStrictEqual(HF.readGardenPlan('(zone: "bed-1", beds: [(x: 1), (x: 2)], plants: [], rows: [(crop: "oat")])'), { zone: "bed-1", plants: 3 });
  assert.strictEqual(HF.readGardenPlan('(zone: "path", beds: [])').plants, 0, "a plan with nothing in it plants nothing");
});

// THE REAL HOME: the default start's household (since 2026-12-18 the one-person cell's,
// data/machines/home_cell.ron, on the homestead of data/homes/shipped/homestead.ron). Every row's
// machine is in the catalog, and every piece, measured back from the design's trunk, stands inside
// the room its row names (the design's zone of that id): a reader that dropped the trunk, a trunk
// read from another design, or a household laid out for another home puts pieces outside their
// rooms. Until 2026-12-18 this checked the acre's shelf_6 against the bedroom's skirting upstairs
// and wardrobe_3 upstairs; both went with the acre. Seen red 2026-12-18 two ways: with the acre's
// household (home.ron) on the cell's design, the old default, every piece names a room the cell does
// not have (the first, 'shelf_1: its room "room-entry" is not a zone of homestead'); and with the
// cell's household read without the trunk added back, all 59 pieces stand outside their rooms (the
// first, bed_1, outside room-living).
test("the real homestead's furniture reads: the default start's household, each piece inside the room its row names", () => {
  const repo = path.join(__dirname, "..", "..");
  const start = HF.readDefaultStart(fs.readFileSync(path.join(repo, "data", "homes", "starts.ron"), "utf8"));
  assert.ok(start && start.design && start.machines, "data/homes/starts.ron names a default start with a design and a household");
  const h = HF.readShippedHome(repo);
  assert.deepStrictEqual(h, HF.readShippedHome(repo, undefined, start.machines, start.design), `the default is ${start.machines} on ${start.design}`);
  const fps = HF.footprints(h);
  assert.ok(Object.keys(h.catalog).length > 100 && fps.length > 0, `${Object.keys(h.catalog).length} catalog entries, ${fps.length} pieces`);
  assert.strictEqual(fps.length, h.placements.length, "every placement's machine is in the catalog");
  const design = require("../draw-homes.js").parseRon(fs.readFileSync(path.join(repo, "data", "homes", "shipped", `${start.design}.ron`), "utf8"));
  const zones = Object.fromEntries(design.body.zones.map((z) => [z.id, z]));
  // The rows in the home pod under the plot (zone "home-pod", 2026-12-18: home-grid.md section 3)
  // are measured from the pod's corner, inside data/ship/home_pod.ron's areas.
  const pod = require("../draw-homes.js").parseRon(fs.readFileSync(path.join(repo, "data", "ship", "home_pod.ron"), "utf8"));
  const podZones = Object.fromEntries(pod.body.zones.map((z) => [z.id, z]));
  const inPod = new Set(h.placements.filter((p) => p.zone === "home-pod").map((p) => p.id));
  assert.ok(inPod.size > 0, `${start.machines} furnishes the home pod`);
  const outside = [];
  for (const f of fps) {
    const z = (inPod.has(f.id) ? podZones : zones)[f.room];
    if (!z) {
      outside.push(`${f.id}: its room "${f.room}" is not a zone of ${inPod.has(f.id) ? "the home pod" : start.design}`);
      continue;
    }
    const [x0, z0, x1, z1] = [z.origin[0], z.origin[2], z.origin[0] + z.size[0], z.origin[2] + z.size[2]];
    const off = HF.corners(f).find(([x, zz]) => x < x0 - 1e-6 || x > x1 + 1e-6 || zz < z0 - 1e-6 || zz > z1 + 1e-6);
    if (off) outside.push(`${f.id}: its corner (${off.map((v) => v.toFixed(2)).join(", ")}) is outside ${f.room} (x ${x0} to ${x1}, z ${z0} to ${z1})`);
  }
  assert.deepStrictEqual(outside, [], `every piece of ${start.machines} inside its room`);
});
