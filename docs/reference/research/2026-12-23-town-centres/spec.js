// spec.js (2026-12-24): writes docs/design/town-spec-sheet.md from the sums beside it and from the rooms that stand in data/ship/shared_places.ron, so that no
// number of a town is typed twice. Run: node spec.js (writes the sheet), node spec.js --check (says whether the sheet on disk is what they give; exit 1 if not).
const fs = require('fs'), path = require('path'), C = require('./centres.js'), T = require('./trips.js'), { f } = C, root = path.join(__dirname, '../../../..');
const OUT = path.join(root, 'docs/design/town-spec-sheet.md'), bad = [], must = (ok, why) => { if (!ok) bad.push(why); };

// ---- what stands: every room of the town centre and the mall
const ron = fs.readFileSync(path.join(root, 'data/ship/shared_places.ron'), 'utf8'), room = (id) => { const m = ron.match(new RegExp(`\\(id: "${id}", type_id: "([^"]+)", origin: \\([^)]*\\), size: \\(([\\d.]+), [\\d.]+, ([\\d.]+)\\)`)); must(m, `no room ${id} in shared_places.ron`); return m ? { type: m[1], along: +m[2], round: +m[3], m2: m[2] * m[3] } : { along: 0, round: 0, m2: 0 }; };
const square = room('town-square'), bunks = room('gs-barracks'), shops = [...ron.matchAll(/\(id: "(shop-[^"]+)", type_id: "shop"/g)].length, WORDS = ['no', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight'];
for (const id of ['town-foyer', 'council-chamber', 'town-offices', 'meeting-room', 'mall-cafe', 'mall-food-hall', 'provisions-market', 'gs-medbay']) room(id);
const WIDE = 2 * 68 + 6;                                                                                          // two pairs of rows and the middle street between them
// ---- what is planned
const PER = C.CENTRES, HOMES = 16841, PLOTS = 40, CELLS = 256 * 70, SHARED = 0.06, COMMONS = 2 / 10, FED = 3.77;       // homes: the generator's trial; the centres' plots; cells without the herds' belt; gen_rules.ron's share and weight; people a home feeds (master plan 1.27)
const homes = Math.round((HOMES - PLOTS) / PER / 100) * 100, commons = Math.round(CELLS * SHARED * COMMONS / PER), people = Math.round(homes * FED / 100) * 100, lines = C.ROUND / T.LINE / PER, stops = lines * 10, far = Math.max(...T.homes.map((h) => T.nearest(h.z, T.SETS[PER])));
const trip = (way) => { const r = T.look(way, T.SETS[PER]); return `${f(r.max)} minutes | ${f(r.mean)} minutes`; }, cells = T.homes.reduce((a, h) => a + h.plots, 0), table = (head, rows) => [`| ${head.join(' | ')} |`, `|${head.map(() => '---').join('|')}|`, ...rows.map((r) => `| ${r.join(' | ')} |`)].join('\n');
must(cells === 256 * 72, `the ring has ${cells} plots`); must(lines === 2, `${lines} tram lines a town`); must(Math.abs(homes * PER - (HOMES - PLOTS)) < 50, `${homes} homes a town`); must(C.bad.length === 0, C.bad.join('; ')); must(square.along * square.round + 1 > 1870 && shops === 6, `the square is ${square.m2} m2 and ${shops} shops stand`);

const text = `# A town on the mothership: spec sheet

A town is one eighth of a ring: its homes, streets, parks and one center where everybody meets. "In the game" is what v0.1600.0 builds. "Planned" is decided or drawn up, but not built yet.

The why behind each number is in [home-grid.md](home-grid.md) (11, 12.6 and 12.12) and in [the study of the eight towns](../reference/research/2026-12-23-town-centres/README.md). This page is written by that study's \`spec.js\`, from its sums and from the rooms in \`data/ship/shared_places.ron\`: change those and run it again, never this page by hand. The ship the towns are in: [the mothership's spec sheet](mothership-spec-sheet.md).

**Checked 2026-12-24** against \`data/ship/shared_places.ron\` and \`data/ship/barracks.ron\`, against home-grid.md 11 and 12.12, and against the study's sums for the ring of 64 blocks.

## The town

${table(['', 'In the game', 'Planned'], [
  ['Towns', 'one', `16: eight on each ring, evenly spaced`],
  ['From one center to the next', 'only one stands', `${f(C.apart)} m round the ring`],
  ['Its ground', 'no borders yet', `${f(C.apart)} x ${f(2670)} m: ${f(C.apart * 2670 / 1e6, 1)} square km`],
  ['Homes', '112 can be lived in, along Main Street', `about ${f(homes)}, one for each person`],
  ['People, if every plot grows food', 'not counted per town', `about ${f(people)}`],
  ['Neighborhood commons, each with a mess hall', 'two, near the center', `about ${commons}, within 5 minutes' walk of every home`],
  ['Name and look', 'no name yet', 'its people vote on its name, colors and art']
])}

## Getting to the center

For the planned eight towns a ring. The bicycles can't be ridden yet, and there are no cabs.

${table(['', 'Longest', 'Average'], [
  ['By electric bicycle', trip('ebike')], ['By a driverless cab from under your house', trip('cab')], ['By tram', trip('tram')]].map(([a, b]) => [a, b]))}

Nobody lives more than ${f(far)} m round the ring from a center.

## The center

${table(['', 'In the game', 'Planned'], [
  ['Size', `${WIDE} x ${C.CELL} m: two blocks and the street between`, `the same in every town; two on each ring grow to ${WIDE} x ${2 * C.CELL} m`],
  ['The square', `${square.along} x ${square.round} m, room for about ${f(square.m2)} people`, 'the same, with the map of all homes on its floor and a fountain'],
  ['Town hall', 'a hall, a council chamber, offices and a meeting room', 'one in every town'],
  ['Shops', `${WORDS[shops]} shops, a provisions market, a food hall and a café`, 'they show things with their build codes, and nothing costs money'],
  ['Health', 'a medbay', 'a family doctor in every town; the clinic is shared by the two big centers'],
  ['Tram', "a station under the square, and one tram with three stops that runs the ring's length", `two lines along the ship and one round the ring: about ${stops} stops in each town`],
  ['Only in the two big centers', 'nothing yet', "in the first, the ring's hall for 1,000 people; in the second, the library, the sports hall, the court and the faith rooms"]
])}

## Below the two big centers

Planned, 18 m under the square. In the game there is a barracks room of ${f(bunks.m2)} m² beside the town hall.

${table(['', ''], [
  ['Hangar', `${WORDS[C.berths.length]} berths for visitors' small craft, caught by an arm as the ring turns`],
  ['Barracks', '144 bunks under each, and room for 676 more people in an emergency'],
  ['Windows', 'screens that show the space outside']
])}

Nothing like this has ever been built.
`;
const barracks = fs.readFileSync(path.join(root, 'data/ship/barracks.ron'), 'utf8'); must(/\n\s*bunks: 144,/.test(barracks) && /\n\s*emergency_more: 676,/.test(barracks), 'the bunks differ from barracks.ron');
if (bad.length) { console.error('NOT WRITTEN:\n  ' + bad.join('\n  ')); process.exit(1); }
const same = (s) => s.replace(/\r\n/g, '\n');
if (process.argv[2] === '--check') { const ok = fs.existsSync(OUT) && same(fs.readFileSync(OUT, 'utf8')) === text; console.log(ok ? "the town's sheet is what the sums give" : "the town's sheet differs from the sums: run node spec.js"); process.exit(ok ? 0 : 1); }
fs.writeFileSync(OUT, text); console.log(`${path.relative(root, OUT)}: ${homes} homes, ${people} people, ${commons} commons, ${stops} stops a town; ${f(far)} m at the farthest`);
