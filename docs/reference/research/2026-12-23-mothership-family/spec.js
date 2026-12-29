// spec.js (2026-12-24): writes docs/design/mothership-spec-sheet.md from the sums beside it, and with spec-parts.js the sheets of a ring, the disc and the
// ship's outside, so that no number of a planned ship is typed twice. Run: node spec.js (writes the sheets), node spec.js --check (says whether the sheets on disk are what the sums give; exit 1 if not).
// The "In the game" column is the ship generator's, read from web/shared/sheets/ship.json, which the app's own test writes from data/ship/ (its
// `_generated` line says how), so it follows the ship by itself; the rest of that column is worked out with the same ring() at the
// game's number of blocks and must agree with it.
const fs = require('fs'), path = require('path'), G = require('./ships.js'), N = require('./nested.js'), V = require('./vanguard.js'), C = require('./flower.js'), R = require('./spiral.js'), U = require('./cup.js'), H = require('./still-ring.js'), LINK = require('./link.js'), O = require('../2026-12-18-fleet-train/observatory.js'), { f, S, OURS, BACK: B, WEIGHT: W } = G;
const OUT = path.join(__dirname, '../../../design/mothership-spec-sheet.md'), bad = [], must = (ok, why) => { if (!ok) bad.push(why); };

const BUILT = Object.fromEntries(JSON.parse(fs.readFileSync(path.join(__dirname, '../../../../web/shared/sheets/ship.json'), 'utf8')).groups.flatMap((g) => g.rows).map((r) => [r.label.split('.').pop(), Number(String(r.n || '').replace(/,/g, ''))]));
const GAME = { blocks: BUILT.blocks, homes: BUILT.ring_homes, open: f(BUILT.homes_open), long: 1000 * BUILT.length, disc: BUILT.disc, gt: { hull: BUILT.weight_hull, floor: BUILT.weight_soil, roof: BUILT.weight_roof, frame: BUILT.weight_disc, spine: BUILT.weight_spine, air: BUILT.weight_air }, wall: BUILT.wall, reactors: BUILT.reactors };
const PLAN = { homes: GAME.homes, shared: 1083 };   // the ring of 64 blocks with its eight towns was the plan of 2026-12-24 and stands now, so its homes are the generator's
const old = G.ring(GAME.blocks, 36), gt = Object.values(GAME.gt).reduce((a, b) => a + b, 0);
must(Math.abs(old.wall * 1e3 - GAME.wall) < 2, `the wall of the ring is ${old.wall * 1e3}`); must(Math.abs(old.mass * 1e3 * 2 - (GAME.gt.hull + GAME.gt.floor + GAME.gt.roof + GAME.gt.air)) < 6, `two rings weigh ${old.mass * 2e3}`);

const km = (m) => f(m / 1000, 1), people = (homes) => f(Math.round(homes * 125000 / 33154 / 1000)) + ',000', long = (q) => km(q.long[1] - q.long[0]), jump = (g) => f(Math.round(g / 10) * 10), g = N.ship, F = S.factory;
const { LOOK } = H, ALL = LOOK.all;
const md = [], table = (h, note, cols, rows) => { md.push(`## ${h}`, ''); if (note) md.push(note, ''); md.push(`| ${cols.join(' | ')} |`, `|${cols.map(() => '---').join('|')}|`, ...rows.map((r) => { must(r.length === cols.length, `${h}: ${r[0]} has ${r.length} cells`); return `| ${r.join(' | ')} |`; }), ''); };

md.push('# The mothership: spec sheet', '',
  'Every size of the ship in one place. "In the game" is the newest build, of 28 December 2026; the download is older. "Planned" is decided or drawn up, but not built yet. "Idea" is a study, not decided yet.', '',
  'The why behind each number is in [the master plan](mothership-master-plan.md) (1.14, 1.18, 1.23 to 1.29, 1.31) and in [the study of the family of motherships](../reference/research/2026-12-23-mothership-family/README.md). '
  + 'This page is written by that study\'s `spec.js` from its sums: change a sum or a row there and run it again, never this page by hand.', '',
  'Its parts have sheets of their own: [a ring](ring-spec-sheet.md), [a town](town-spec-sheet.md), [the disc](disc-spec-sheet.md) and [the ship\'s outside](outside-spec-sheet.md).', '',
  '**Checked 2026-12-26** for the ship\'s outside, and 2026-12-24 for the rest: against the ship generator on main (`data/ship/orders/steel_ship.ron`, `gen_rules.ron`, and the tests that pin them), against the generator\'s ring of 64 blocks (branch `claude/ring-centres`), and against the sums of the study.', '');

table('The mothership', 'A home that travels between the stars: two rings that turn, one still spine through the middle, a disc behind and a mast in front. A lotus of steel guards its open bow, and big leaves of colored film stand cupped round it.', ['', 'In the game', 'Planned, with eight towns a ring'], [
  ['Length, tip to tip', `${km(GAME.long)} km`, `${long(S.ours)} km`],
  ['Across', `${km(GAME.disc)} km`, `${km(S.ours.wide)} km, and ${km(2 * Math.max(...C.CROWNS.map((c, i) => U.arc(c, c.L, U.TURN.cup[i]).r)))} km with its leaves cupped`],
  ['Homes', `${f(2 * GAME.homes)}, of which ${GAME.open} can be lived in`, f(2 * PLAN.homes)],
  ['People, if every plot grows food', `about ${people(2 * GAME.homes)}`, `about ${people(2 * PLAN.homes)}`],
  ['Weight', `${f(gt / 1e3, 2)} billion tonnes`, `${f(ALL / 1e3, 2)} billion tonnes, its tanks full`],
  ['Built of', 'S690QL, a strong structural steel', 'the same'],
  ['Towns', '16 places for them, eight on each ring; the first has its square, library and town hall', `${2 * OURS.centres}, eight on each ring, evenly spaced`],
  ['Travel', 'not yet', 'hops of 1 light-year, with about a week\'s stop between them: five hops to the nearest star'],
  ['Controls', 'not yet', 'every system of the ship is wired and shielded, so that nobody outside can take it over; wireless only sparingly'],
]);

table('What it weighs', '', ['Million tonnes', 'In the game', 'Planned'], [
  ['The two rings', f(gt - GAME.gt.frame - GAME.gt.spine), f(W.rings)], ['The spine', f(GAME.gt.spine), f(W.spine)], ['The disc', f(GAME.gt.frame), f(W.disc)], ['The lotus of armor, with its still ring', 'stands, not weighed yet', f(LOOK.armor)], ['The big leaves, with their still ring', 'stands, not weighed yet', f(LOOK.leaves)], ['Water and liquid air in the disc\'s tanks', 'none yet', f(W.tanks)], ['**All of it**', `**${f(gt)}**`, `**${f(ALL)}**`],
]);

table('Its ring', 'Two of them, turning opposite ways, 80 m apart.', ['', 'In the game', 'Planned'], [
  ['Across, floor to floor', `${f(2 * old.R)} m`, `${f(2 * OURS.R)} m`], ['Across, over the hull', `${f(2 * old.hull)} m`, `${f(2 * OURS.hull)} m`], ['Along the ship', `${f(old.len)} m`, `${f(OURS.len)} m`],
  ['Blocks around it', f(GAME.blocks), f(OURS.blocks)], ['One turn', `${f(old.turn)} seconds`, `${f(OURS.turn)} seconds`], ['Weight you feel on the floor', 'the same as on Earth', 'the same'],
  ['Speed of the floor', `about ${f(old.w * old.R)} m a second (${f(Math.round(old.w * old.R * 3.6 / 10) * 10)} km an hour)`, `about ${f(OURS.w * OURS.R)} m a second`],
  ['Walking with the spin', `makes you ${f(old.walk * 100, 1)}% heavier`, 'the same'], ['Hull', `${GAME.wall} mm of steel`, `${f(OURS.wall * 1e3)} mm of steel`], ['Homes', f(GAME.homes), f(PLAN.homes)],
  ['Plot for one person', '34 x 55 m', 'the same, with a 55 x 55 m hangar below that it shares with the home across the street'],
  ['Power', 'every home draws on the ship\'s reactors', `${GAME.reactors} helium reactors of 302 MW on each ring; 28 of them give the whole ring an ordinary day between the stars, gardens, lawns and streets`],
]);

table('Ring sizes', 'All of them give full Earth weight at the floor. Each ring has a twin turning the other way.', ['Blocks around', 'Across, over the hull', 'One turn', 'Walking with the spin adds', 'Hull', 'Used by'],
  [[8, 'the factory ship'], [16, 'nothing yet'], [24, 'the growing ship, the nested ship'], [40, 'the port, the growing ship, the nested ship'], [64, 'our ship, the growing ship, the nested ship']].map(([n, by]) => { const r = G.ring(n, 3); return [f(n), `${f(2 * r.hull)} m`, `${f(r.turn)} s`, `${f(r.walk * 100, 1)}%`, `${f(r.wall * 1e3)} mm`, by]; }));

table('The disc', 'It stands still behind the rings. It carries the docks, the yard, the main engines and the jump, and it can leave the rings and jump alone. In the game its docks, tanks, engines and yard stand as plain shapes, and nobody can go there yet.', ['', 'Planned', 'Idea: a stronger disc'], [
  ['Across', `${f(2 * S.ours.disc.R / 1e3, 2)} km`, 'the same'], ['Deep', `${G.DISC.deep} m`, `${V.V.core.h} m in the middle, then ${V.V.shoulder.h}, then ${V.V.skirt.h} at the rim`], ['Weight', `${W.disc} million tonnes, and ${f(W.tanks)} in its tanks`, `${f(V.mass)} million tonnes`],
  ['Berths for ships 400 m long', `${2 * B.piers.n}, outside on ${B.piers.n} piers of ${B.piers.r1 - B.piers.r0} m`, `${V.HAS.docks}, inside`], ['Cranes', `${B.cranes.n}, each reaching ${B.cranes.reach} m`, 'not drawn'], ['Repair bay', `${B.bay.long} x ${B.bay.deep} m and ${B.bay.h} m high, with air`, 'not drawn'],
  ['Reactors', '3', f(V.HAS.reactors)], ['Main engines', `${B.drives.n} banks of electric engines, ${B.drives.size} m across`, `${V.HAS.engines} banks`], ['Water', `${B.water.n} tanks, ${B.water.d} m across: ${f(G.dumpT / 1e6, 1)} million tonnes`, `a skin of it ${f(V.jacket)} m thick`],
  ['Air', `${B.air.n} tanks, ${B.air.d} m across: enough to fill one ring again`, 'not drawn'], ['Yard', '64 folding arms at the rim, which build the next ring', 'not drawn'], ['People', 'a crew, in homes without weight', `up to ${f(V.crewN)}, in two small rings with full weight`],
  ['One jump of 1 light-year', `about ${jump(G.JUMP * ALL / W.all)} million kWh for the whole ship`, `about ${jump(V.hop(V.ship + LOOK.armor + LOOK.leaves))} million for the whole ship, ${f(V.hop(V.mass))} million for the disc alone`],
]);

table('The spine and the mast', 'Both stand still. Both are in the game.', ['', 'Size'], [
  ['Spine', `300 m across, through both rings; its wall is 350 mm of steel in the game and ${f(1e3 * 0.46)} mm in the plan`], ['Mast', '785 m long and 40 m across, ahead of the open bow'],
  ['Mirror', '600 x 849 m at 45 degrees, with a hole for the mast. It is there to send sunlight down the middle of the ship; in the game it sends none yet. Planned: 600 x ' + f(U.FOUND.mirror.long) + ' m, for past the open petals of the armor the light comes in from ' + U.FOUND.light + ' degrees ahead of square'], ['Observatory', `a glass ball 50 m across on the tip; planned for ${O.usual} people at once, ${O.event} at an event`],
]);

table('Its outside', 'The look, chosen on 2026-12-26. It stands in the newest build: the petals, the armor, the still rings and the bare steel. It makes no power and shields nothing yet. All of it is on [its own sheet](outside-spec-sheet.md).', ['', 'What it is'], [
  ['The lotus of armor', `${U.BOW.rows.length * U.BOW.n} petals of steel round the open bow, open in peace, that shut in ${U.BOW.minutes} minutes`],
  ['The big leaves', `${C.CROWNS.length * 13} leaves of colored solar film before the disc. Every day they stand cupped round the rings, hide ${U.FOUND.hides.cup}% of them from the side and give ${U.FOUND.GW.cup} GW near a star like the Sun`],
  ['The still rings', 'three of the same kind: at the bow, between the two rings, and before the disc. They hold what turns with magnets, without spokes or cables'],
  ['The dark side', 'glows along its edges and veins, with stripes and large numbers'],
]);

table('Ideas for our ship', 'From the study. Not decided yet.', ['', 'What it is'], [
  ['Two spiral roads', `one up and one down, from a ring's end to the still middle: ${f(R.OUR.L / 1609.34)} miles and ${f(R.OUR.phi / 2 / Math.PI, 1)} times round, in a car that gives you your full weight all the way`],
]);

const cols = [S.growing, S.port, F, g];
table('The other motherships (ideas)', 'Made from the same rings as ours.', ['', 'Growing ship', 'Port', 'Factory ship', 'Nested ship'], [
  ['For', 'a yard that never stops', 'loading, trading, repairs', 'turning an asteroid into ring parts', 'rings within rings'], ['Rings', '2 of 24, 2 of 40, 2 of 64 blocks', '2 of 40, short', '2 of 8', '2 of 64, 4 of 40, 4 of 24'],
  ['Long', ...cols.map((q) => `${long(q)} km`)], ['Across', ...cols.map((q, i) => `${km(q.wide)} km${['', '', ' with its wings', ' with its cooling ring'][i]}`)], ['Homes', ...cols.map((q) => f(q.homes))],
  ['People, if every plot grows food', ...cols.map((q) => q === F ? f(Math.round(q.homes * 125000 / 33154 / 100) * 100) : people(q.homes))], ['Its rings weigh', ...cols.map((q) => `${f(q.mass * 1e3)} million t`)],
]);
md.push('Nothing like this has ever been built. The steel, the reactors and the magnets are real or designed today. The jump is made up for the story.', '');

const sheets = [[OUT, md.join('\n')], ...require('./spec-parts.js')(GAME, PLAN, must)];
if (bad.length) { console.log('DOES NOT FIT:\n  ' + bad.join('\n  ')); process.exit(1); }
if (process.argv[2] === '--check') { const off = sheets.filter(([p, text]) => !fs.existsSync(p) || fs.readFileSync(p, 'utf8').replace(/\r\n/g, '\n') !== text).map(([p]) => path.basename(p)); console.log(off.length ? `not what the sums give: ${off.join(', ')}. Run node spec.js` : `the ${sheets.length} spec sheets are what the sums give`); process.exit(off.length ? 1 : 0); }
for (const [p, text] of sheets) { fs.writeFileSync(p, text); console.log(`written: ${path.basename(p)}`); }
