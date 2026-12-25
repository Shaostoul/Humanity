// ship-data.js: what this folder's sums read from the game's own files, so a changed garden or house shows in
// them the next time they run: the ring's plants (data/ship/air.ron), and what is planted where on a plot
// (data/homes: the recipe that deals houses and gardens, the house designs' rooms, the garden plans).
// Written 2026-12-23, when the homesteads became five houses and the plans took their positions from their
// own room's corner. It does what gardens.rs `for_plot` and `stood` do.
const fs = require('fs'), path = require('path');
const DATA = path.join(__dirname, '../../../../data');
const read = (p) => fs.readFileSync(path.join(DATA, p), 'utf8').replace(/\/\/.*/g, '');

// A field of one row of air.ron's plants, such as m2_per_home of grass_and_trees.
const air = (row, field) => Number(read('ship/air.ron').match(new RegExp(`id: "${row}"[^)]*\\b${field}: ([\\d.]+)`))[1]);

// The options of one choice of a home kind's recipe, each with its share of the homes: [[pick, share], ...].
function dealt(kind, choice) {
  const file = `homes/variety/${kind}.ron`;
  if (!fs.existsSync(path.join(DATA, file))) return [[null, 1]];               // no recipe: the kind's own design, its usual garden
  const part = read(file).split('(choice: ').find((c) => c.startsWith(`"${choice}"`));
  if (!part) return [[null, 1]];
  const all = [...part.matchAll(/\(pick: "(\w+)", weight: ([\d.]+)/g)].map((m) => [m[1], Number(m[2])]);
  const total = all.reduce((a, [, w]) => a + w, 0);
  return all.map(([pick, w]) => [pick, w / total]).filter(([, w]) => w > 0);
}

const plans = fs.readdirSync(path.join(DATA, 'homes/gardens')).filter((n) => n.endsWith('.ron')).sort().map((n) => {
  const t = read('homes/gardens/' + n), num = (m, from, to) => m.slice(from, to).map(Number);
  const beds = [...t.matchAll(/origin: \((-?[\d.]+), (-?[\d.]+)\), rows: (\d+), cols: (\d+), spacing: \((-?[\d.]+), (-?[\d.]+)\)([^\n]*)/g)].flatMap((m) => {
    const [x, z, rows, cols, dx, dz] = num(m, 1, 7), turned = /rotation: (90|270)/.test(m[7]), w = turned ? 1 : 2, d = 3 - w;   // a grow bed is 2 x 1 m
    return Array.from({ length: rows * cols }, (_, i) => ({ x: x + (i % cols) * dx, z: z + Math.floor(i / cols) * dz, w, d }));
  });
  const plants = [...t.matchAll(/\(plant: "(\w+)", at: \((-?[\d.]+), (-?[\d.]+)\)/g)].map((m) => ({ id: m[1], x: Number(m[2]), z: Number(m[3]) }));
  for (const m of t.matchAll(/\(plant: "(\w+)", from: \((-?[\d.]+), (-?[\d.]+)\), to: \((-?[\d.]+), (-?[\d.]+)\), every: ([\d.]+)/g)) {
    const [x0, z0, x1, z1, every] = num(m, 2, 7), L = Math.hypot(x1 - x0, z1 - z0), n = Math.floor(L / every + 1e-4);
    for (let i = 0, d = (L - (n - 1) * every) / 2; i < n; i++, d += every) plants.push({ id: m[1], x: x0 + (x1 - x0) * d / L, z: z0 + (z1 - z0) * d / L });   // gardens.rs: the spare length at both ends
  }
  return { id: n.slice(0, -4), place: (t.match(/place: Some\("([\w-]+)"\)/) || [])[1], zone: t.match(/zone: "([\w-]+)"/)[1], by: [...(t.match(/default_for: \[([^\]]*)\]/) || ['', ''])[1].matchAll(/"(\w+)"/g)].map((m) => m[1]), beds, plants };
});

const rooms = (design) => Object.fromEntries([...read(`homes/shipped/${design}.ron`).matchAll(/\(id: "([\w-]+)", type_id: "\w+", origin: \((-?[\d.]+), -?[\d.]+, (-?[\d.]+)\)[^\n]*?room_type: (?:Some\("(\w+)"\)|None)/g)]
  .map((m) => [m[1], { x: Number(m[2]), z: Number(m[3]), glass: m[4] === 'hydroponics' }]));

// The beds and plants of one plot, in the plot's metres; `glass` says which stand in a greenhouse.
function plot(kind, design, garden) {
  const at = rooms(design), picked = plans.filter((p) => p.id === garden), out = { beds: [], plants: [] }, taken = new Set();
  for (const p of [...picked, ...plans.filter((p) => p.by.includes(kind) || p.by.includes(design))]) {
    if (taken.has(p.zone)) continue;
    taken.add(p.zone);
    const r = at[p.zone]; if (!r) throw new Error(`${design} has no ${p.zone} for ${p.id}`);
    for (const list of ['beds', 'plants']) out[list].push(...p[list].map((q) => ({ ...q, x: q.x + r.x, z: q.z + r.z, glass: r.glass })));
  }
  return out;
}
// Every kind of plot of a home kind, each with its share `w` of them.
const plots = (kind) => dealt(kind, 'design').flatMap(([d, wd]) => dealt(kind, 'garden').map(([g, wg]) => ({ design: d || kind, garden: g, w: wd * wg, ...plot(kind, d || kind, g) })));
const places = plans.filter((p) => p.place);                                   // the plans of the ring's one-of-a-kind shared places (the square, the mall)

module.exports = { air, plots, places };

if (require.main === module) {
  const all = plots('homestead'), mean = (g) => all.reduce((a, p) => a + p.w * g(p), 0);
  console.log(`${all.length} kinds of plot; beds of 2 m2 a home: ${mean((p) => p.beds.filter((b) => !b.glass).length).toFixed(1)} in the open, ${mean((p) => p.beds.filter((b) => b.glass).length).toFixed(1)} under glass`);
  console.log('one a ring: ' + places.map((p) => `${p.id} ${p.plants.length} plants, ${p.beds.length} beds`).join('; '));
  console.log(`grass and trees ${air('grass_and_trees', 'm2_per_home')} m2 a home, garden beds ${air('garden_beds', 'm2_per_home')}`);
}
