#!/usr/bin/env node
// gen-home-pictures.js: the house plans as pictures (2027-01-01), for the Home plans page of both apps. Each plan of
// data/homes/plans.json is drawn from above, FROM THE FILES THE GAME BUILDS: the rooms, walls, doors and glass of
// data/homes/shipped/<design>.ron, and the beds, trees and hedges of data/homes/gardens/, each where it stands. So a
// picture cannot show a home that is not there. No words are in them: they are the same in every language.
//
//   node scripts/gen-home-pictures.js            writes data/gui/pictures/home_<design>.svg
//   node scripts/gen-home-pictures.js --check    says which are out of date (exit 1), writes nothing
//
// scripts/draw-homes.js draws the same files as measured floor plans, for the people who design them. The street is at
// the bottom here. Its test: scripts/tests/home-pictures.test.js.
'use strict';
const fs = require('fs');
const path = require('path');
const { parseRon } = require('./draw-homes.js');

const ROOT = path.resolve(__dirname, '..');
const ron = (...p) => parseRon(fs.readFileSync(path.join(ROOT, 'data', ...p), 'utf8'));
const PX = 12; // one metre
const STREET = 26;
const n = (v) => String(Math.round(v * 10) / 10);

const GROUND = {
  mown_lawn: '#93cd78', meadow: '#79bb62', street_strip: '#a9d790', bed_soil: '#7a5638', flower_bed: '#7a5638', garden_border: '#7a5638',
  garden_path: '#e6dabd', path_edge: '#cdbf9c', paving: '#ddd6c8', paving_dark: '#bdb5a6', under_a_tree: '#74ab5c',
  clover_path: '#a9c284', straw_and_earth: '#e7cf93', greenhouse_floor: '#ece2cb',
};
const ROOM = { studio: '#e6b985', bathroom: '#bfd9e2', storage: '#cf9d68', workshop: '#cf9d68' };
/** How a plant looks from above: how far it reaches from its stem (metres, fully grown), its leaves, its fruit or flowers. */
const PLANT = {
  fig: [1.9, '#4c9a52', '#7b4a86'], orange: [1.7, '#3f8f4c', '#f59a2c'], lemon: [1.6, '#55a04b', '#f7d84a'], apple: [1.9, '#4f9d4f', '#e2483c'],
  banana: [1.5, '#6dbb4d', '#f2d24b'], olive: [1.7, '#8aa57a', null], cherry_blossom: [1.9, '#f4b6cf', '#fbe3ec'], maple: [2.1, '#d9763c', null],
  birch: [1.7, '#9cc86a', null], palm: [1.7, '#5fb35a', null], coffee: [0.9, '#3d8a48', '#d3423a'], raspberry: [0.7, '#4e9a4c', '#d93a5e'],
  gooseberry: [0.7, '#5ea552', '#c4d96b'], sunflower: [0.5, '#f4b92e', '#6b4526'], rose: [0.5, '#e8607a', '#f7b2c0'], lavender: [0.5, '#9b83d6', null],
  dandelion: [0.3, '#f3d548', null], prickly_pear: [0.8, '#6ba368', '#e0567d'],
};
const CROP = {
  tomato: '#e2483c', strawberry: '#e8475a', pumpkin: '#f08a2c', carrot: '#f39a3a', corn: '#f3cf4a', lettuce: '#a8dc6e', bean: '#5fb350', potato: '#7fae58',
  beet: '#a8446e', garlic: '#dfe6c4', sunflower: '#f4b92e', flax: '#7fa4e6', lemongrass: '#b8d86a', watermelon: '#4b9a4a', pineapple: '#e9b63a',
};

/** The picture of one plan, as SVG. */
function picture(plan) {
  const body = ron('homes', 'shipped', plan.design + '.ron').body;
  const gardens = fs.readdirSync(path.join(ROOT, 'data', 'homes', 'gardens')).filter((f) => f.endsWith('.ron')).sort()
    .map((f) => ({ file: f.replace('.ron', ''), ...ron('homes', 'gardens', f) }));
  const W = body.depth * PX, H = body.width * PX;
  // Home-local metres to the picture: along the street to the right, from the street upward.
  const P = (x, z) => [z * PX, H - x * PX];
  const box = (x0, z0, x1, z1, fill, more = '') => {
    const [a, b] = [P(x0, z0), P(x1, z1)];
    return `<rect x="${n(Math.min(a[0], b[0]))}" y="${n(Math.min(a[1], b[1]))}" width="${n(Math.abs(a[0] - b[0]))}" height="${n(Math.abs(a[1] - b[1]))}" fill="${fill}"${more}/>`;
  };
  const dot = (x, z, r, fill, more = '') => { const [u, v] = P(x, z); return `<circle cx="${n(u)}" cy="${n(v)}" r="${n(r * PX)}" fill="${fill}"${more}/>`; };
  const ground = (look) => GROUND[look] || GROUND.mown_lawn;
  const under = [], plants = [], trees = [], over = [], crops = new Set();

  const plant = (name, x, z, growth = 1, most = 9) => {
    const [reach, leaves, fruit] = PLANT[name] || [0.5, '#5fae55', null];
    const r = Math.min(reach * (0.6 + 0.4 * growth), most), out = reach >= 1.4 && most > 2 ? trees : plants;
    if (r >= 1) out.push(dot(x - 0.25, z + 0.25, r, '#000', ' opacity=".14"'));
    out.push(dot(x, z, r, leaves));
    if (r >= 1) out.push(dot(x + r * 0.25, z - r * 0.25, r * 0.55, '#fff', ' opacity=".16"'));
    if (fruit) (r >= 1 ? [[0.45, 0.3], [-0.5, 0.25], [0.05, -0.55], [-0.15, 0.1]] : [[0, 0]]).forEach(([a, b]) => out.push(dot(x + a * r, z + b * r, r >= 1 ? 0.17 : r * 0.45, fruit)));
  };
  /** What grows in one zone: the plan of data/homes/gardens/ for it. Under glass a tree is kept to its bed's width. */
  const grow = (g, ox, oz, most) => {
    for (const q of g.ground || []) under.push(box(ox + q.from[0], oz + q.from[1], ox + q.to[0], oz + q.to[1], ground(q.look)));
    for (const b of g.borders || []) {
      under.push(box(ox + b.from[0], oz + b.from[1], ox + b.to[0], oz + b.to[1], GROUND.garden_border, ' rx="3"'));
      const [lx, lz] = [b.to[0] - b.from[0], b.to[1] - b.from[1]], step = Math.max(0.8, Math.min(b.every || 1, 1.2));
      for (let i = 0, x = step / 2; x < lx; x += step) for (let z = Math.min(step, lz) / 2; z < lz; z += step, i++) plant(b.plants[i % b.plants.length], ox + b.from[0] + x, oz + b.from[1] + z, b.growth);
    }
    for (const bed of g.beds || []) for (let r = 0; r < bed.rows; r++) for (let c = 0; c < bed.cols; c++) {
      const [x, z] = [ox + bed.origin[0] + c * bed.spacing[0], oz + bed.origin[1] + r * bed.spacing[1]];
      const crop = bed.crops[(r * bed.cols + c) % bed.crops.length], [u, v] = P(x, z);
      crops.add(crop);
      plants.push(`<use href="#${crop}" transform="translate(${n(u)} ${n(v)})${bed.rotation ? ` rotate(${bed.rotation})` : ''}"/>`);
    }
    for (const p of g.plants || []) plant(p.plant, ox + p.at[0], oz + p.at[1], p.growth, most);
    for (const row of g.rows || []) {
      const [dx, dz] = [row.to[0] - row.from[0], row.to[1] - row.from[1]], many = Math.max(1, Math.round(Math.hypot(dx, dz) / row.every));
      for (let i = 0; i <= many; i++) plant(row.plant, ox + row.from[0] + (dx * i) / many, oz + row.from[1] + (dz * i) / many, row.growth);
    }
  };

  const glass = (body.floors || []).filter((f) => f.greenhouse);
  for (const z of body.zones.filter((q) => q.origin[1] < 0.01)) {
    const [x0, , z0] = z.origin, [sx, , sz] = z.size, x1 = x0 + sx, z1 = z0 + sz;
    const id = z.id.replace(/-part-.*/, '');
    const g = id === 'room-garden' ? gardens.find((q) => q.file === plan.garden)
      : gardens.find((q) => q.zone === id && (q.default_for || []).includes(plan.design)) || gardens.find((q) => q.zone === id && (q.default_for || []).includes('homestead'));
    const outside = z.type_id === 'room_garden';
    under.push(box(x0, z0, x1, z1, outside ? ground(g && g.floor) : ROOM[z.room_type] || '#d3d6dc'));
    if (g && z.id === id) grow(g, x0, z0, glass.some((q) => Math.min(q.a[0], q.b[0]) < x0 + 1 && Math.max(q.a[0], q.b[0]) > x0 + 1 && Math.min(q.a[1], q.b[1]) < z0 + 1 && Math.max(q.a[1], q.b[1]) > z0 + 1) ? 0.8 : undefined);
    if (id === 'room-coop') {
      over.push(box(x0 + 0.4, z0 + 0.4, x0 + 2.6, z0 + 2.2, '#b5683f', ' rx="2"'), box(x0 + 1.45, z0 + 0.4, x0 + 1.55, z0 + 2.2, '#8d4c2b'));
      for (const [a, b] of [[0.55, 0.3], [0.7, 0.62], [0.35, 0.75], [0.86, 0.42]]) over.push(dot(x0 + a * sx, z0 + b * sz, 0.34, '#fffaf0'), dot(x0 + a * sx + 0.3, z0 + b * sz, 0.2, '#fffaf0'), dot(x0 + a * sx + 0.42, z0 + b * sz, 0.09, '#e2483c'));
    }
    if (z.room_type === 'studio') {
      // Its bed, where the house has no bedroom of its own (the tower's is upstairs).
      if (!body.zones.some((q) => q.room_type === 'bedroom')) over.push(box(x1 - 2.4, z1 - 1.9, x1 - 0.4, z1 - 0.4, '#f6efe2', ' rx="3"'), box(x1 - 0.95, z1 - 1.75, x1 - 0.5, z1 - 0.55, '#ffffff', ' rx="2"'), box(x1 - 2.4, z1 - 1.9, x1 - 1.3, z1 - 0.4, '#5b84c4', ' rx="3"'));
      over.push(dot(x0 + 1.4, z0 + 1.6, 0.6, '#9a6a42'), dot(x0 + 0.55, z0 + 1.6, 0.24, '#7a5032'), dot(x0 + 2.25, z0 + 1.6, 0.24, '#7a5032'));
    }
  }
  const walls = [];
  for (const q of glass) {
    const [x0, z0, x1, z1] = [Math.min(q.a[0], q.b[0]), Math.min(q.a[1], q.b[1]), Math.max(q.a[0], q.b[0]), Math.max(q.a[1], q.b[1])];
    walls.push(box(x0, z0, x1, z1, '#bfe9f5', ' fill-opacity=".28" stroke="#5aa9c9" stroke-width="3"'));
    const lines = [], across = q.greenhouse.ridge === 'X';
    for (let t = 2; t < (across ? x1 - x0 : z1 - z0) - 0.5; t += 2) {
      const [a, b] = across ? [P(x0 + t, z0), P(x0 + t, z1)] : [P(x0, z0 + t), P(x1, z0 + t)];
      lines.push(`M${n(a[0])} ${n(a[1])}L${n(b[0])} ${n(b[1])}`);
    }
    walls.push(`<path d="${lines.join('')}" stroke="#fff" stroke-opacity=".55" stroke-width="1.5"/>`);
  }
  for (const w of body.walls.filter((q) => !q.base && q.height >= 2.5 && q.part !== 'Fence')) {
    const len = Math.hypot(w.b[0] - w.a[0], w.b[1] - w.a[1]);
    const isGlass = glass.some((q) => [w.a, w.b].every((p) => p[0] >= Math.min(q.a[0], q.b[0]) - 0.2 && p[0] <= Math.max(q.a[0], q.b[0]) + 0.2 && p[1] >= Math.min(q.a[1], q.b[1]) - 0.2 && p[1] <= Math.max(q.a[1], q.b[1]) + 0.2));
    const at = (t) => P(w.a[0] + ((w.b[0] - w.a[0]) * t) / len, w.a[1] + ((w.b[1] - w.a[1]) * t) / len);
    const piece = (s, e, color, wide) => { const [a, b] = [at(s), at(e)]; return `<path d="M${n(a[0])} ${n(a[1])}L${n(b[0])} ${n(b[1])}" stroke="${color}" stroke-width="${wide}"/>`; };
    if (!isGlass) walls.push(piece(0, len, '#4d3b30', 4));
    for (const o of w.openings || []) walls.push(piece(o.at, o.at + o.width, o.kind === 'Window' ? '#a9dcf0' : '#f3dcae', o.kind === 'Window' ? 3 : 5));
  }
  // One bed of each crop, 2 m by 1 m (data/machines/catalog.ron, grow_bed), set down wherever one stands.
  const [long, wide] = [2 * PX, PX];
  const beds = [...crops].map((c) => `<g id="${c}"><rect x="${-wide / 2}" y="${-long / 2}" width="${wide}" height="${long}" rx="2" fill="#6d4a30"/>${[-8, 0, 8].map((y) => `<circle cy="${y}" r="4.300" fill="#5aa84f"/><circle cy="${y}" r="2.400" fill="${CROP[c] || '#6fbf5b'}"/>`).join('')}</g>`.replace(/\.(\d)00/g, '.$1'));
  const street = `<rect y="${n(H)}" width="${n(W)}" height="${STREET}" fill="#c9c5bd"/><path d="M0 ${n(H + 3)}H${n(W)}" stroke="#e9e5db" stroke-width="6"/>`;
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${n(W)} ${n(H + STREET)}" width="${n(W)}" height="${n(H + STREET)}">
<!-- Drawn from data/homes/shipped/${plan.design}.ron and data/homes/gardens/ by scripts/gen-home-pictures.js: change those, then run it. -->
<defs>${beds.join('\n')}</defs>
<clipPath id="frame"><rect width="${n(W)}" height="${n(H + STREET)}" rx="12"/></clipPath>
<g clip-path="url(#frame)" fill="none">
${[box(0, 0, body.width, body.depth, GROUND.mown_lawn), ...under, ...plants, ...over, ...walls, ...trees, street].join('\n')}
</g>
</svg>
`;
}

function main(argv) {
  const check = argv.includes('--check'), stale = [];
  for (const plan of JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'homes', 'plans.json'), 'utf8')).plans) {
    const file = path.join(ROOT, 'data', 'gui', 'pictures', `home_${plan.design}.svg`), svg = picture(plan);
    const was = fs.existsSync(file) ? fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n') : '';
    if (was === svg) continue;
    if (check) stale.push(path.basename(file)); else fs.writeFileSync(file, svg);
  }
  if (stale.length) { console.error(`home pictures out of date: ${stale.join(', ')}. Run node scripts/gen-home-pictures.js`); process.exit(1); }
}
if (require.main === module) main(process.argv.slice(2));
module.exports = { picture };
