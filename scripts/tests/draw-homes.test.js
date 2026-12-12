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
  for (const k of ['cabin', 'homestead']) assert.ok(kinds.includes(k), `${k} is read`);
  for (const d of designs) {
    assert.ok(d.body.width > 0 && d.body.depth > 0, `${d.kind} has a body`);
    assert.ok(Array.isArray(d.body.zones) && d.body.zones.length > 0, `${d.kind} has zones`);
    for (const w of d.body.walls) assert.ok(Array.isArray(w.a) && w.a.length === 2, `${d.kind}: a wall's corner is an (x, z) pair`);
  }
  const home = designs.find((d) => d.kind === 'homestead');
  assert.deepStrictEqual(D.storeys(home.body), [{ floor: 0, top: 3 }, { floor: 3, top: 6 }], 'the homestead has two storeys');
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
// does since the draft homes went (2026-12-11), so a copy of the homestead splits its greenhouse
// (45 x 22 m) in two: the primary box and a part with the same label.
test('a room drawn as several boxes is sized as one', () => {
  const home = copyOf('homestead');
  const zones = home.body.zones;
  const gh = zones.find((z) => z.id === 'room-greenhouse');
  const part = { ...gh, id: 'room-greenhouse-part-1', room_type: null, origin: [gh.origin[0] + 20, gh.origin[1], gh.origin[2]], size: [gh.size[0] - 20, gh.size[1], gh.size[2]] };
  gh.size = [20, gh.size[1], gh.size[2]];
  zones.push(part);
  const room = D.roomTable(home).find((r) => r.id === 'room-greenhouse');
  assert.strictEqual(room.label, 'Greenhouse');
  assert.strictEqual(Math.round(room.area), 990, `Greenhouse: ${room.area} m2 drawn, 990 in the file`);
});

test("every room's label and size in a drawing is the file's", () => {
  const home = copyOf('homestead');
  home.body.zones.find((z) => z.id === 'room-kitchen').label = 'A label only this test writes';
  const svg = D.drawStorey(home, 0, {});
  assert.ok(svg.includes('A label only this test writes'), 'the drawing shows the label in the data');
  assert.ok(svg.includes('5 x 8 m, 40 m2'), "the kitchen's size is the zone's");
});

// OPEN SPANS (2026-11-13, the row houses' open green): a plot's shell is drawn in pieces, the shell
// where it stands and what marks an open span's line where it does not. Seen red the same day with
// `perimeterPieces` reading no open span: "the front garden's and the yard's north lines and the
// back line are mowing strips" (0, not 3). The copy at the end with its open spans taken away keeps
// a negative control in the test: no strip is drawn, and the perimeter is four closed edges. No
// shipped design has an open span since the row houses went (2026-12-11), so a copy of the cabin
// is opened on every edge: three mowing strips and, on its street side, a low garden wall.
test('an open span is drawn as what marks its line, not the shell', () => {
  const row = copyOf('cabin');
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
