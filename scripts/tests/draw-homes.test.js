// The home drawings come from the data (scripts/draw-homes.js, 2026-11-13,
// docs/design/home-room-program.md section 7): the RON reader reads every shipped home design the
// way the game does (zones, walls, slabs), the street is at the top of every drawing whichever wall
// the door is in, and every room's label and size in a drawing is the file's. Pure node, no game:
// runs in `just rig-tests`. The layout CHECKS are Rust tests over the same files
// (crates/humanity-ship/src/home_program_tests.rs).
//
// RED FIRST (2026-11-13): with `frame` mapping a west door to the drawing's left edge instead of
// its top, "the street is at the top of every drawing" failed with 'cabin: the door is drawn at v
// 1.25, not 0'; with the room table reading each zone's label but summing only the
// primary box, "a room drawn as several boxes is sized as one" failed with 'Greenhouse: 544 m2
// drawn, 616 in the file'.
//
// ONE SHIPPED DESIGN (2026-12-18): the cabin went with the seed ship (the operator's "Yes, delete
// them"), and the homestead became one cell of the generated ring, 21 x 34 m, one storey of rooms
// round its lift (data/homes/shipped/homestead.ron). The tests that drew the cabin, or the acre's
// greenhouse and kitchen, draw the homestead or a copy of it. Seen red the same day with the room
// table given only the primary box: 'Warm greenhouse: 78 m2 drawn, 169 in the file'.

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const D = require('../draw-homes.js');

const SHIPPED = path.resolve(__dirname, '..', '..', 'data', 'homes', 'shipped');
const designs = fs
  .readdirSync(SHIPPED)
  .filter((n) => n.endsWith('.ron'))
  .map((n) => D.parseRon(fs.readFileSync(path.join(SHIPPED, n), 'utf8')));

test('every shipped home design reads as the game reads it', () => {
  const kinds = designs.map((d) => d.kind).sort();
  // Every offered start's design is a shipped one (data/homes/starts.ron: `design` is
  // data/homes/shipped/<design>.ron), so the drawings cover every home a player can start in.
  const starts = D.parseRon(fs.readFileSync(path.resolve(SHIPPED, '..', 'starts.ron'), 'utf8')).starts.filter((s) => s.offered);
  assert.ok(starts.length > 0, 'data/homes/starts.ron offers a start');
  for (const s of starts) assert.ok(kinds.includes(s.design), `the ${s.id} start's design, ${s.design}, is read`);
  assert.ok(kinds.includes('homestead'), 'the homestead is read');
  for (const d of designs) {
    assert.ok(d.body.width > 0 && d.body.depth > 0, `${d.kind} has a body`);
    assert.ok(Array.isArray(d.body.zones) && d.body.zones.length > 0, `${d.kind} has zones`);
    for (const w of d.body.walls) assert.ok(Array.isArray(w.a) && w.a.length === 2, `${d.kind}: a wall's corner is an (x, z) pair`);
  }
  const home = designs.find((d) => d.kind === 'homestead');
  assert.deepStrictEqual([home.body.width, home.body.depth], [34, 55], 'the homestead fills one plot of the ring, 34 x 55 m (master plan 1.12)');
  // The house's roof slab, 3 m up inside the 5 m tall plot, bands it in two the way the game's
  // HomeStructure::storeys does (every slab top starts a storey), but every room stands on the
  // ground, so the homestead is one storey of rooms, drawn on one floor.
  assert.deepStrictEqual(D.storeys(home.body), [{ floor: 0, top: 3 }, { floor: 3, top: 5 }], "the house's roof slab bands the cell as the game does");
  assert.deepStrictEqual(home.body.zones.filter((z) => z.origin[1] !== 0).map((z) => z.id), [], 'every room of the homestead stands on the ground');
});

/** A copy of a shipped design, to change for one test. */
const copyOf = (kind) => JSON.parse(JSON.stringify(designs.find((d) => d.kind === kind)));

test('the street is at the top of every drawing', () => {
  for (const d of designs) {
    const f = D.frame(d);
    const [, v] = f.uv(d.door[0], d.door[1]);
    assert.ok(Math.abs(v) < 1e-6, `${d.kind}: the door is drawn at v ${v}, not 0`);
  }
});

// The room program's homestead drew its greenhouse as several boxes (2026-11-13); no shipped design
// does since the draft homes went (2026-12-11), so a copy of the homestead splits its warm
// greenhouse (13 x 13 m) in two: the primary box, 6 m along x, and a part with the same label.
test('a room drawn as several boxes is sized as one', () => {
  const home = copyOf('homestead');
  const zones = home.body.zones;
  const gh = zones.find((z) => z.id === 'room-warm');
  const whole = gh.size[0] * gh.size[2];
  const part = { ...gh, id: 'room-warm-part-1', room_type: null, origin: [gh.origin[0] + 6, gh.origin[1], gh.origin[2]], size: [gh.size[0] - 6, gh.size[1], gh.size[2]] };
  gh.size = [6, gh.size[1], gh.size[2]];
  zones.push(part);
  const room = D.roomTable(home).find((r) => r.id === 'room-warm');
  assert.strictEqual(room.label, 'Warm greenhouse');
  assert.strictEqual(whole, 169, "the warm greenhouse's 13 x 13 m in the file");
  assert.strictEqual(Math.round(room.area), whole, `Warm greenhouse: ${room.area} m2 drawn, ${whole} in the file`);
});

// The hens' coop is 8 m deep from the street and 5 m along it (data/homes/shipped/homestead.ron: x 13
// to 21, z 34 to 39, the street along x = 0; 8 along and 5 deep until the homestead turned onto its
// 34 x 55 m plot on 2026-12-19), so its size reads along the street first: 5 x 8.
test("every room's label and size in a drawing is the file's", () => {
  const home = copyOf('homestead');
  home.body.zones.find((z) => z.id === 'room-coop').label = 'A label only this test writes';
  const svg = D.drawStorey(home, 0, {});
  assert.ok(svg.includes('A label only this test writes'), 'the drawing shows the label in the data');
  assert.ok(svg.includes('5 x 8 m, 40 m2'), "the coop's size is the zone's, along the street first");
});

// OPEN SPANS (2026-11-13, the row houses' open green): a plot's shell is drawn in pieces, the shell
// where it stands and what marks an open span's line where it does not. Seen red the same day with
// `perimeterPieces` reading no open span: "the front garden's and the yard's north lines and the
// back line are mowing strips" (0, not 3). The copy at the end with its open spans taken away keeps
// a negative control in the test: no strip is drawn, and the perimeter is four closed edges. The
// homestead's own shell stands nowhere (2026-12-18: open spans all round, its fences 0.9 m and bare
// lines, no mowing strip), so a copy of it is opened on every edge again: three mowing strips and,
// on its street side, a low garden wall.
test('an open span is drawn as what marks its line, not the shell', () => {
  const real = designs.find((d) => d.kind === 'homestead');
  assert.deepStrictEqual(D.perimeterPieces(real.body).filter((p) => p.height === null), [], "the homestead's shell stands nowhere: its whole perimeter is open spans");
  const row = copyOf('homestead');
  const [w, d] = [row.body.width, row.body.depth];
  row.body.open_shell = [
    { a: [0, 0], b: [w, 0], height: 0.05 },
    { a: [w, 0], b: [w, d], height: 0.05 },
    { a: [w, d], b: [0, d], height: 0.05 },
    { a: [0, d], b: [0, 0], height: 1.0 },
  ];
  const pieces = D.perimeterPieces(row.body);
  const strips = pieces.filter((p) => p.height !== null && p.height > 0 && p.height < 0.5);
  const walls = pieces.filter((p) => p.height !== null && p.height >= 0.5);
  assert.equal(strips.length, 3, 'the three open edges are mowing strips');
  assert.equal(walls.length, 1, 'the street edge is the garden wall');
  const len = pieces.reduce((n, p) => n + Math.hypot(p.b[0] - p.a[0], p.b[1] - p.a[1]), 0);
  assert.ok(Math.abs(len - 2 * (row.body.width + row.body.depth)) < 1e-6, 'the pieces cover the whole perimeter, ' + len + ' m');
  const dashed = (text) => (text.match(/stroke="#3c8d2f" stroke-width="1.2" stroke-dasharray="2 2"/g) || []).length;
  assert.equal(dashed(D.drawStorey(row, 0, {})), 3, 'the drawing has the three strips');
  const closed = { ...row, body: { ...row.body, open_shell: [] } };
  assert.equal(dashed(D.drawStorey(closed, 0, {})), 0, 'with no open span, no strip: the check can fail');
  assert.equal(D.perimeterPieces(closed.body).length, 4, 'and the perimeter is four closed edges');
});
