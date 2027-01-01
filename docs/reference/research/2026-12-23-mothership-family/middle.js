// middle.js (2026-12-31): what may stand in the middle of our ship if smaller colony ships are to fly in there. The operator, 2026-12-29: "No ships
// could fly through that with the nested colony spaceships". Sums, and one sheet to scale with three ways. An idea, not decided.
// Run: node middle.js <folder for the svg file>
const fs = require('fs'), path = require('path'), { OURS, ring } = require('./ships.js');
// Ours: two rings, the still ring between them (data/ship/still_ring.ron: its inner edge 22 m inside the floor), and the disc 30 m behind (gen_rules.ron).
const GAP = 80, LONG = 2 * OURS.len + GAP, ROOF = OURS.crown, SPINE = 150, BEAM = [300, 850], DISC = { x: LONG + 30, deep: 60, r: OURS.R + 55 };
// A sister ship of the even nest (spiral.js): as long for its size as ours, its own open middle, its own disc.
const sister = (blocks) => { const r = ring(blocks, 12), long = 2 * OURS.len * blocks / 64 + GAP; return { blocks, hull: r.hull, roof: r.crown, long, room: ROOF - r.hull }; };
// The day's light without a spine: a tube of thin film on the axis as wide as the spine, lit from inside from the disc, that draws back into the disc. J: woven glass,
// 100 g a square metre with its lines, and 1 part in 100 of the light stays in it as heat. Two rings by day take 2 x 8,267 MW of light (cooling.js, as in nested.js).
const FILM = { r: SPINE, kg_m2: 0.1, keeps: 0.01 }, filmArea = 2 * Math.PI * FILM.r * LONG, filmT = filmArea * FILM.kg_m2 / 1000, filmHeat = 2 * 8267e6 * FILM.keeps / filmArea, filmC = (filmHeat / (2 * 5.67e-8 * 0.8)) ** 0.25 - 273;
const sisters = [48, 32, 16].map(sister), num = (v) => Math.round(v).toLocaleString('en-US');
if (require.main === module) {
  console.log(`our middle is open to ${num(ROOF)} m from the axis and ${num(LONG)} m long; beside the spine's light a lane ${num(ROOF - BEAM[1])} to ${num(ROOF - BEAM[0])} m wide`);
  for (const s of sisters) console.log(`${s.blocks} blocks: ${num(s.hull)} m out to its hull, ${num(s.long)} m long, ${num(s.room)} m of room all round; its own middle clears our light by ${num(s.roof - BEAM[1])} m`);
  console.log(`the film tube: ${(filmArea / 1e6).toFixed(1)} km2, ${num(filmT)} t, ${num(filmHeat)} W a m2 stay in it, ${num(filmC)} degrees C from that alone`);
  console.log(`in at 5 m/s: ${num(LONG / 5 / 60)} minutes`);
}
const sheet = () => {
  const m = 0.078, W = 2560, H = 1440, SOFT = '#9fb0c8', STEEL = '#aab4c2', GRASS = '#57b665', LIGHT = '#ffe2a0', OTHER = '#7fd0ff', n = (v) => v.toFixed(1);
  const t = (s, x, y, z, c, a = 'start') => `<text x="${n(x)}" y="${n(y)}" font-size="${z}" fill="${c}" text-anchor="${a}">${s}</text>`;
  const box = (x, y, w, h, c, more = '') => `<rect x="${n(x)}" y="${n(y)}" width="${n(w)}" height="${n(h)}" fill="${c}" ${more}/>`;
  // One ship cut along its middle: its rings above and below, its disc; `off` how far the disc stands from its place.
  const ship = (X, Y, { R, roof, hull, len, color, floor = GRASS, spine, off = 0, discR }) => { let b = '';
    for (const x of [0, len + GAP]) for (const s of [-1, 1]) { b += box(X + x * m, s < 0 ? Y - hull * m : Y + roof * m, len * m, (hull - roof) * m, color, 'opacity="0.35"') + box(X + x * m, Y + s * R * m - 2.5, len * m, 5, floor); }
    for (const s of [-1, 1]) b += box(X + len * m, Y + s * (R + 2) * m - 5, GAP * m, 10, STEEL);
    b += box(X + (2 * len + GAP + 30 + off) * m, Y - discR * m, Math.max(6, 60 * m), 2 * discR * m, STEEL);
    return b + (spine ? box(X - 1700 * m, Y - 20 * m * 1.5, 1700 * m, 60 * m, STEEL) + box(X, Y - SPINE * m, (2 * len + GAP + 30) * m, 2 * SPINE * m, '#dfe6ef') : ''); };
  const ours = (X, Y, more) => ship(X, Y, { R: OURS.R, roof: ROOF, hull: OURS.hull, len: OURS.len, color: STEEL, discR: DISC.r, ...more });
  const other = (X, Y, k) => { const s = sisters[k], R = s.hull - 20; return ship(X, Y, { R, roof: s.roof, hull: s.hull, len: (s.long - GAP) / 2, color: OTHER, floor: OTHER, discR: R + 40 }); };
  const arrow = (x0, x1, y, c) => `<path d="M${n(x0)} ${n(y)}H${n(x1)}M${n(x1 + (x1 < x0 ? 16 : -16))} ${n(y - 11)}L${n(x1)} ${n(y)}L${n(x1 + (x1 < x0 ? 16 : -16))} ${n(y + 11)}" fill="none" stroke="${c}" stroke-width="5"/>`;
  const X = 1000, Y = [350, 790, 1230]; let b = `<rect width="${W}" height="${H}" fill="#0a0f18"/>` + t('The middle of the ship, cut open from the side', 60, 84, 54, '#fff') + t('To scale. An idea, not decided. Green: the homes of our ship. Blue: another colony ship, and ways to fly. Gray and white: what stands still.', 60, 126, 28, SOFT);
  const row = (k, head, lines) => t(head, 60, Y[k] - 110, 40, '#fff') + lines.map((l, i) => t(l, 60, Y[k] - 60 + i * 38, 28, '#c4cfdf')).join('');
  const beam = `<path d="M${X} ${n(Y[0] - BEAM[0] * m)}L${n(X + LONG * m)} ${n(Y[0] - BEAM[1] * m)}V${n(Y[0] + BEAM[1] * m)}L${X} ${n(Y[0] + BEAM[0] * m)}Z" fill="${LIGHT}" opacity="0.28"/>`;
  b += row(0, '1. As it is drawn today', ['A spine runs down the middle, with the daylight round it.', `Small craft have a lane ${num(ROOF - BEAM[1])} m wide beside it.`, 'Another colony ship cannot get in whole.']) + beam + ours(X, Y[0], { spine: true });
  for (const s of [-1, 1]) b += arrow(X - 190, X + 120, Y[0] + s * 1500 * m, OTHER);
  const mid = sisters[0], X1 = X + (LONG - mid.long) / 2 * m;
  b += row(1, '2. Nothing in the middle', ['The still ring between the drums holds the ship together.', `A ship of ${mid.blocks} blocks comes in at the bow`, `and has ${num(mid.room)} m of room all round.`, 'The daylight draws back into the disc ahead of it.']) + ours(X, Y[1], {}) + other(X1, Y[1], 0) + arrow(X - 190, X - 30, Y[1], OTHER);
  b += row(2, '3. Right through the ship', ['The disc lets go and moves off first. It can fly alone.', `Then the other ship goes out behind: ${num((LONG + mid.long) / 5 / 60)} minutes`, 'at the speed of a bicycle, 5 m a second.']) + ours(X, Y[2], { off: 7600 }) + other(X + 3600 * m, Y[2], 0) + arrow(X + 7950 * m, X + 9900 * m, Y[2], OTHER) + t('our disc', X + (LONG + 7600 + 200) * m, Y[2] - 150, 26, STEEL);
  b += t('spine', X + LONG * m + 22, Y[0] + 10, 26, '#dfe6ef') + t('disc', X + (LONG + 120) * m, Y[0] - 150, 26, STEEL) + t('bow', X - 62, Y[0] - 150, 26, SOFT);
  b += t('Room all round for each size', 1700, 250, 32, '#fff') + sisters.map((s, i) => t(`${s.blocks} blocks, ${(2 * s.hull / 1000).toFixed(1)} km across`, 1700, 300 + i * 40, 28, '#c4cfdf') + t(`${num(s.room)} m`, 2420, 300 + i * 40, 28, OTHER, 'end')).join('');
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" font-family="'Segoe UI',sans-serif" font-weight="600">${b}</svg>`; };
if (require.main === module && process.argv[2]) fs.writeFileSync(path.join(process.argv[2], 'middle.svg'), sheet());
module.exports = { sisters, LONG, ROOF };
