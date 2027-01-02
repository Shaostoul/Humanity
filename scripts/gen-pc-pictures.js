#!/usr/bin/env node
// gen-pc-pictures.js: our own drawings of real products (data/products/, docs/design/real-products.md) and of the parts
// of a computer somebody wishes for (data/donate/parts/<id>.json), 2027-01-01. Each case is drawn to scale from its maker's own measurements,
// seen through its open side, with the board, the card, the cooler and the power supply inside at their real sizes: so
// a person sees which case is large and how much room is left. Drawn by us: a maker's own photos are not ours to use.
// No words are in them: they are the same in every language. Each part keeps one colour, in every picture.
//
//   node scripts/gen-pc-pictures.js            writes data/gui/pictures/pc_*.svg and product_*.svg
//   node scripts/gen-pc-pictures.js --check    says which are out of date (exit 1), writes nothing
//
// Its test: scripts/tests/wish-parts.test.js.
'use strict';
const fs = require('fs');
const path = require('path');

const ROOT = path.resolve(__dirname, '..');
const DIR = path.join(ROOT, 'data', 'donate', 'parts');
const SHELF = path.join(ROOT, 'data', 'products');
const OUT = path.join(ROOT, 'data', 'gui', 'pictures');
const n = (v) => String(Math.round(v * 10) / 10);

/** What goes in, in mm, seen from the side: along the case and up. The makers' measurements (the parts' own pages). */
const BOARD = [305, 330], CARD = [305, 40], RADIATOR = [398, 38], FAN = [120, 25], SUPPLY = [190, 86];
/** One colour for each part, in every picture. */
const TINT = { graphics: '#57b36a', processor: '#f0883e', board: '#2f8f9d', memory: '#9a6be0', drives: '#f2c53d', cooler: '#4f9be8', power: '#e0605e' };
const BACK = '#dfe7f2', STEEL = '#3a4252', INSIDE = '#1d222c', EDGE = '#8a96aa';

const rect = (x, y, w, h, fill, more = '') => `<rect x="${n(x)}" y="${n(y)}" width="${n(w)}" height="${n(h)}" fill="${fill}"${more}/>`;
const dot = (x, y, r, fill, more = '') => `<circle cx="${n(x)}" cy="${n(y)}" r="${n(r)}" fill="${fill}"${more}/>`;
const line = (d, color, wide, more = '') => `<path d="${d}" stroke="${color}" stroke-width="${n(wide)}" stroke-linecap="round" stroke-linejoin="round" fill="none"${more}/>`;

/** A fan from the front: its frame, seven blades and the middle. */
function fan(x, y, size, blade, frame = STEEL) {
  const [cx, cy, r] = [x + size / 2, y + size / 2, size * 0.44];
  const blades = Array.from({ length: 7 }, (_, i) => `<path d="M0 ${n(-r * 0.3)}Q${n(r * 0.62)} ${n(-r * 0.55)} ${n(r * 0.3)} ${n(-r * 0.93)}Q${n(-r * 0.2)} ${n(-r * 0.98)} 0 ${n(-r * 0.3)}" fill="${blade}" transform="rotate(${n(i * 360 / 7)})"/>`);
  return rect(x, y, size, size, frame, ` rx="${n(size * 0.08)}"`) + dot(cx, cy, r, INSIDE)
    + `<g transform="translate(${n(cx)} ${n(cy)})">${blades.join('')}</g>` + dot(cx, cy, r * 0.3, frame);
}

/** The front of each case, as its maker built it: closed, a mesh, or fans behind glass. */
function front(look, x, y, h) {
  if (look === 'closed') return rect(x - 26, y + 6, 26, h - 12, '#2b313d', ' rx="6"') + line(`M${n(x - 13)} ${n(y + 40)}V${n(y + h - 40)}`, '#4b5566', 3);
  const holes = [];
  for (let v = y + 22; v < y + h - 16; v += 16) holes.push(`M${n(x - 20)} ${n(v)}H${n(x - 6)}`);
  return rect(x - 26, y + 6, 26, h - 12, '#2b313d', ' rx="6"') + line(holes.join(''), '#6c7890', 5);
}

/** One case to scale, its side open, and what goes in. `mm`: depth, width, height. */
function inside(c, { px = 0.45, wide = 800, high = 760, look = 'mesh', lights = null, second = false } = {}) {
  const [depth, , height] = c.mm, feet = 16, skin = 9;
  const x = (wide - depth) / 2, y = high - 18 - feet - height;
  const out = [];
  out.push(`<ellipse cx="${n(wide / 2)}" cy="${n(high - 14)}" rx="${n(depth * 0.52)}" ry="9" fill="#0e1420" opacity=".22"/>`);
  for (const at of [x + 50, x + depth - 110]) out.push(rect(at, y + height, 60, feet, '#20252f', ' rx="4"'));
  out.push(rect(x, y, depth, height, STEEL, ' rx="12"'), rect(x + skin, y + skin, depth - 2 * skin, height - 2 * skin, INSIDE, ' rx="6"'));
  // The back of the case is on the left, its front on the right.
  const floor = y + height - skin, top = y + skin;
  const shelf = floor - SUPPLY[1] - 14;
  out.push(rect(x + skin, shelf, depth - 2 * skin, 5, '#485266'));
  out.push(rect(x + skin + 4, floor - SUPPLY[1] - 3, SUPPLY[0], SUPPLY[1], TINT.power, ' rx="4"'));
  out.push(dot(x + skin + 4 + SUPPLY[0] * 0.55, floor - SUPPLY[1] / 2 - 3, 32, '#8f3533'), dot(x + skin + 4 + SUPPLY[0] * 0.55, floor - SUPPLY[1] / 2 - 3, 10, TINT.power));
  // The radiator under the roof, its three fans below it.
  const rx = x + Math.min(depth - 2 * skin - RADIATOR[0] - 4, 60) + skin, ry = top + 4;
  out.push(rect(rx, ry, RADIATOR[0], RADIATOR[1], TINT.cooler, ' rx="4"'));
  const fins = [];
  for (let f = rx + 12; f < rx + RADIATOR[0] - 8; f += 9) fins.push(`M${n(f)} ${n(ry + 7)}v${n(RADIATOR[1] - 14)}`);
  out.push(line(fins.join(''), '#cfe5fb', 2, ' opacity=".7"'));
  for (let i = 0; i < 3; i++) out.push(rect(rx + 18 + i * (FAN[0] + 1), ry + RADIATOR[1], FAN[0] - 2, FAN[1], '#27567f', ' rx="3"'));
  // The board, against the back.
  const room = shelf - (ry + RADIATOR[1] + FAN[1]);
  const bx = x + skin + 10, by = ry + RADIATOR[1] + FAN[1] + Math.max(4, (room - BOARD[1]) / 2);
  out.push(rect(bx, by, BOARD[0], BOARD[1], TINT.board, ' rx="5"'), rect(bx, by, 22, 130, '#8fa0b5', ' rx="2"'));
  // Four sticks of memory on each side of the processor, and the cooler's block on it.
  const [cx, cy] = [bx + 158, by + 82];
  for (const side of [-1, 1]) for (let i = 0; i < 4; i++) out.push(rect(cx + side * (56 + i * 13) - 4, by + 14, 8, 138, TINT.memory, ' rx="2"'));
  out.push(rect(cx - 42, cy - 50, 84, 100, TINT.processor, ' rx="6"'), rect(cx - 33, cy - 38, 66, 76, '#22405e', ' rx="8"'), dot(cx, cy, 20, TINT.cooler));
  out.push(line(`M${n(cx + 12)} ${n(cy - 34)}C${n(cx + 60)} ${n(by - 30)} ${n(rx + RADIATOR[0] - 60)} ${n(by + 30)} ${n(rx + RADIATOR[0] - 22)} ${n(ry + RADIATOR[1])}`, '#10151e', 13),
    line(`M${n(cx + 26)} ${n(cy - 26)}C${n(cx + 90)} ${n(by - 6)} ${n(rx + RADIATOR[0] - 40)} ${n(by + 60)} ${n(rx + RADIATOR[0] - 8)} ${n(ry + RADIATOR[1])}`, '#10151e', 13));
  // The fast drives lie on the board, the card in its first place, over them.
  for (let i = 0; i < 4; i++) out.push(rect(bx + 180 + (i % 2) * 60, by + 226 + Math.floor(i / 2) * 60, 52, 20, TINT.drives, ' rx="2"'));
  for (const s of [226, 262, 298]) out.push(rect(bx + 24, by + s, 130, 7, '#14505a'));
  const gy = by + 172;
  out.push(rect(bx + 2, gy, CARD[0], CARD[1], TINT.graphics, ' rx="5"'), rect(bx + 2, gy, CARD[0], 9, '#8ed39b', ' rx="4"'), rect(bx - 6, gy - 6, 8, CARD[1] + 14, '#b9c4d4'));
  for (const at of [0.3, 0.72]) out.push(rect(bx + 2 + CARD[0] * at - 46, gy + 17, 92, 15, '#2b6a39', ' rx="7"'));
  // How much longer a card could be: a thin line to where this case ends it.
  const end = Math.min(bx + c.card_mm, x + depth - skin);
  out.push(line(`M${n(bx + CARD[0] + 12)} ${n(gy + CARD[1] / 2)}H${n(end - 6)}`, '#7f8ca3', 3, ' stroke-dasharray="2 9"'), line(`M${n(end - 4)} ${n(gy + 2)}V${n(gy + CARD[1] - 2)}`, '#7f8ca3', 3));
  if (second) {
    // The second, smaller computer this case has room for: dashed, because we would leave it out.
    const sy = shelf - 4;
    out.push(line(`M${n(x + depth - 210)} ${n(sy)}v-170h180v170z`, '#7f8ca3', 3, ' stroke-dasharray="8 8"'));
  }
  if (lights) out.push(line(`M${n(x + depth - skin - 8)} ${n(y + 40)}V${n(y + height - 40)}`, lights, 6));
  const shown = `<g transform="translate(${n(2 * x + depth)} 0) scale(-1 1)">${front(look, x, y, height)}</g>`;
  return `<g transform="scale(${px})">${shown}${out.join('\n')}</g>`;
}

const svg = (w, h, body, from) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${n(w)} ${n(h)}" width="${n(w)}" height="${n(h)}">
<!-- Drawn by scripts/gen-pc-pictures.js from ${from}: change those, then run it. -->
${rect(0, 0, w, h, BACK, ' rx="12"')}
${body}
</svg>
`;

/** Each part by itself, in a frame of 320 by 150. */
const PART = {
  pc_graphics: () => {
    const t = TINT.graphics, out = [rect(28, 30, 10, 96, '#aeb9c9', ' rx="2"'), rect(38, 36, 254, 84, t, ' rx="10"'), rect(38, 36, 254, 84, 'none', ` rx="10" stroke="#3c8a4d" stroke-width="3"`)];
    for (const x of [58, 196]) out.push(fan(x, 40, 76, '#8ed39b', '#2b6a39'));
    return out.concat(rect(142, 52, 46, 52, '#2b6a39', ' rx="6"'), rect(70, 120, 120, 9, '#e9c65a', ' rx="1"')).join('');
  },
  pc_processor: () => {
    const pads = [];
    for (let i = 0; i < 13; i++) pads.push(rect(91 + i * 10.6, 14, 6, 5, '#e9c65a'), rect(91 + i * 10.6, 131, 6, 5, '#e9c65a'));
    return [rect(84, 10, 152, 130, '#3f6b52', ' rx="6"'), ...pads, rect(98, 24, 124, 102, '#c9d1dc', ' rx="10"'), rect(98, 24, 124, 102, 'none', ` rx="10" stroke="${TINT.processor}" stroke-width="5"`),
      ...Array.from({ length: 96 }, (_, i) => rect(114 + (i % 12) * 7.8, 41 + Math.floor(i / 12) * 8.8, 5, 6, TINT.processor, ' rx="1"'))].join('');
  },
  pc_board: () => [rect(92, 8, 136, 134, TINT.board, ' rx="6"'), rect(92, 14, 10, 52, '#aeb9c9'), rect(146, 20, 34, 42, '#c9d1dc', ' rx="4"'),
    ...[0, 1, 2, 3].flatMap((i) => [rect(122 + i * 5.4, 16, 3.4, 50, TINT.memory), rect(184 + i * 5.4, 16, 3.4, 50, TINT.memory)]),
    ...[0, 1, 2, 3, 4, 5, 6].map((i) => rect(104, 76 + i * 9, 62, 4.5, '#14505a', ' rx="1"')), ...[0, 1, 2, 3].map((i) => rect(176 + (i % 2) * 24, 82 + Math.floor(i / 2) * 20, 20, 9, TINT.drives, ' rx="1.5"'))].join(''),
  pc_memory: () => Array.from({ length: 8 }, (_, i) => {
    const x = 16 + (i % 2) * 148, y = 14 + Math.floor(i / 2) * 31, chips = Array.from({ length: 6 }, (__, k) => rect(x + 7 + k * 21.6, y + 5, 16, 11, '#3b2a5c', ' rx="1.5"'));
    return rect(x, y, 140, 25, TINT.memory, ' rx="3"') + chips.join('') + rect(x + 5, y + 20, 58, 5, '#e9c65a') + rect(x + 69, y + 20, 66, 5, '#e9c65a');
  }).join(''),
  pc_drives: () => Array.from({ length: 4 }, (_, i) => {
    const y = 14 + i * 31;
    return rect(60, y, 200, 25, TINT.drives, ' rx="3"') + rect(60, y + 3, 7, 19, '#b88a1a') + [80, 132, 184].map((x) => rect(x, y + 4, x === 80 ? 34 : 42, 17, '#5b4710', ' rx="2"')).join('') + dot(252, y + 12.5, 4.5, BACK);
  }).join(''),
  pc_cooler: () => [line('M226 60C270 60 262 96 268 104', '#10151e', 8), line('M226 74C254 74 246 100 254 108', '#10151e', 8), rect(20, 18, 210, 78, TINT.cooler, ' rx="6"'),
    ...[0, 1, 2].map((i) => fan(26 + i * 66, 24, 66, '#9cc8f5', '#27567f')), rect(236, 94, 56, 42, '#22405e', ' rx="7"'), dot(264, 115, 11, TINT.cooler)].join(''),
  pc_power: () => [rect(70, 18, 160, 112, TINT.power, ' rx="8"'), dot(150, 74, 46, '#8f3533'), fan(112, 36, 76, '#f0a3a1', '#8f3533'),
    line('M230 52C264 52 252 84 290 84', '#2b313d', 7), line('M230 74C256 74 250 104 290 104', '#2b313d', 7), line('M230 96C250 96 248 124 290 124', '#2b313d', 7),
    ...[84, 104, 124].map((y) => rect(284, y - 7, 18, 14, '#2b313d', ' rx="2"'))].join(''),
};

/** How each case's front looks, and what it has more than the others. */
const LOOK = { pc_case_define: { look: 'closed' }, pc_case_enthoo: {}, pc_case_corsair: { lights: '#67d5f5' }, pc_case_lianli: { second: true }, pc_case_haf: {} };

/** Things that are no computer case, in their true proportions. */
const THING = {
  // One millimeter is one point: an open laptop from the front, and the four cards that slide into its sides.
  product_framework_laptop_13: ({ mm: [deep, wide] }) => {
    const x = (360 - wide) / 2, lid = 22, hinge = lid + deep - 14, front = hinge + 76;
    const screen = [wide - 285, lid + 8, 285, 190];
    const [sx, sy] = [x + screen[0] / 2, screen[1]];
    const edge = (y) => x - 22 * (y - hinge) / 70; // the base widens toward us
    const card = (y, left, tint) => rect(left ? edge(y) - 9 : 360 - edge(y) - 9, y, 18, 10, tint, ' rx="2"');
    return [`<ellipse cx="180" cy="${n(front + 12)}" rx="172" ry="7" fill="#0e1420" opacity=".22"/>`,
      rect(x, lid, wide, deep - 14, '#c3cbd8', ' rx="10"'), rect(x + 3, lid + 3, wide - 6, deep - 22, '#14171e', ' rx="8"'),
      rect(sx, sy, 285, 190, '#2a4a7c', ' rx="3"'), dot(sx + 205, sy + 74, 26, '#f6b73c'),
      `<path d="M${n(sx)} ${n(sy + 128)}Q${n(sx + 70)} ${n(sy + 78)} ${n(sx + 150)} ${n(sy + 126)}T${n(sx + 285)} ${n(sy + 112)}V${n(sy + 190)}H${n(sx)}Z" fill="#3f8f5d"/>`,
      `<path d="M${n(sx)} ${n(sy + 160)}Q${n(sx + 120)} ${n(sy + 118)} ${n(sx + 285)} ${n(sy + 158)}V${n(sy + 190)}H${n(sx)}Z" fill="#57b36a"/>`,
      rect(80, hinge, 200, 7, '#7d8798'),
      card(hinge + 20, true, TINT.processor), card(hinge + 46, true, TINT.graphics), card(hinge + 20, false, TINT.cooler), card(hinge + 46, false, TINT.memory),
      `<path d="M${n(x)} ${n(hinge + 6)}H${n(360 - x)}L${n(360 - edge(front))} ${n(front)}H${n(edge(front))}Z" fill="#d5dbe5"/>`,
      rect(edge(front), front - 1, 360 - 2 * edge(front), 8, '#aab4c4', ' rx="4"'),
      `<path d="M${n(x + 18)} ${n(hinge + 12)}H${n(342 - x)}L${n(350 - x)} ${n(hinge + 46)}H${n(x + 10)}Z" fill="#2b313d"/>`,
      ...[0, 1, 2, 3].map((i) => line(`M${n(x + 24 - i * 2)} ${n(hinge + 18 + i * 7.6)}H${n(336 - x + i * 2)}`, '#5a6579', 4, ' stroke-dasharray="9 7"')),
      `<path d="M138 ${n(hinge + 50)}H222L226 ${n(front - 5)}H134Z" fill="#bcc5d3"/>`].join('');
  },
};

/** A product by the name others call it by, "<maker>/<id>", with the room in it as numbers. */
function product(name) {
  const [maker, id] = name.split('/');
  const p = JSON.parse(fs.readFileSync(path.join(SHELF, maker + '.json'), 'utf8')).products.find((x) => x.id === id);
  const room = (what) => (p.facts.find((f) => f.id === what) || {}).mm;
  return { ...p, maker, card_mm: room('card_room'), cooler_mm: room('cooler_room') };
}
const products = () => JSON.parse(fs.readFileSync(path.join(SHELF, 'makers.json'), 'utf8')).makers
  .flatMap((m) => JSON.parse(fs.readFileSync(path.join(SHELF, m + '.json'), 'utf8')).products.map((p) => product(m + '/' + p.id)));

/** The drawings of the products that are ours to draw. */
function shelf() {
  const out = {};
  for (const p of products()) {
    const body = LOOK[p.picture.file] ? inside(p, LOOK[p.picture.file]) : THING[p.picture.file] && THING[p.picture.file](p);
    if (body) out[p.picture.file] = svg(360, 342, body, `the measurements in data/products/${p.maker}.json`);
  }
  return out;
}

/** Every picture of one list of parts: { file name without .svg: its text }. */
function pictures(list, file) {
  const out = {};
  for (const p of list.parts) if (PART[p.picture]) out[p.picture] = svg(320, 150, PART[p.picture](), `its own drawing of ${p.part.toLowerCase()}`);
  const first = (list.cases || [])[0];
  if (first) out[list.picture] = svg(480, 440, inside(product(first.product), { px: 0.7, wide: 480 / 0.7, high: 440 / 0.7, look: 'closed' }), `the measurements in data/donate/parts/${file}`);
  return out;
}

const all = () => Object.assign(shelf(), ...fs.readdirSync(DIR).filter((f) => f.endsWith('.json')).sort().map((f) => pictures(JSON.parse(fs.readFileSync(path.join(DIR, f), 'utf8')), f)));

function main(argv) {
  const check = argv.includes('--check'), stale = [];
  for (const [name, text] of Object.entries(all())) {
    const file = path.join(OUT, name + '.svg');
    const was = fs.existsSync(file) ? fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n') : '';
    if (was === text) continue;
    if (check) stale.push(name); else fs.writeFileSync(file, text);
  }
  if (stale.length) { console.error(`pictures out of date: ${stale.join(', ')}. Run node scripts/gen-pc-pictures.js`); process.exit(1); }
}
if (require.main === module) main(process.argv.slice(2));
module.exports = { all, product, products };
