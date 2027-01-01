// spine-ship.js (2027-01-01): a ship of its own that flies in at the open bow, holds on to the disc and is the spine while it is there. The operator, when the
// spine went: "Or we design a ship that's specifically designed to function as a spine. A role only the spine could fulfill? I don't know." Sums for five jobs, and
// one sheet of the one that is left. An idea, not decided.
// Run: node spine-ship.js [folder for the svg file]
const fs = require('fs'), path = require('path'), { OURS, ring } = require('./ships.js'), { sisters, LONG, ROOF } = require('./middle.js');
const G = 9.80665, YEAR = 365.25 * 86400, SHIP_KG = 973e9, num = (v, d = 0) => v.toLocaleString('en-US', { maximumFractionDigits: d, minimumFractionDigits: d });

// 1. AN ENGINE SHIP that pushes the whole mothership to 1 km a second in a year. J: jets at 50 km a second, as today's finest electric engines.
const push = (() => { const dv = 1000, jet = 50e3, fuel = SHIP_KG * (Math.exp(dv / jet) - 1), flow = fuel / YEAR; return { fuelMt: fuel / 1e9, forceMN: flow * jet / 1e6, powerGW: 0.5 * flow * jet * jet / 1e9 }; })();
// 2. A LAUNCHING TRACK down the whole axis: 3 g for people. A craft's own engines have a jet of 370 s (leaving-the-ship.md 2.2).
const track = (() => { const v = Math.sqrt(2 * 3 * G * LONG), kg = 500e3; return { v, s: v / (3 * G), fuel: Math.exp(v / (370 * G)) - 1, tnt: 0.5 * kg * v * v / 4.184e9, mph: v * 2.23694 }; })();
// 3. A YARD without weight, where the next colony ship of 48 blocks is built inside ours. The yard takes 937 days for a pair of our rings.
const yard = (() => { const r = ring(48, 12), pair = 2 * r.mass / r.len * (sisters[0].long - 80) / 2, ours = 2 * OURS.mass; return { days: 937 * pair / ours, shade: sisters[0].long / LONG }; })();
// 4. A LONG TELESCOPE. How fine it sees goes by how far apart its mirrors stand ACROSS the view; the big leaves reach 31 km across.
const scope = { leaves: 31e3 / LONG };
// 5. THE SHIP'S DAYLIGHT. Two rings take 2 x 8,267 MW of light (cooling.js). J: woven glass film of 100 g a m2, 8 long booms of 20 kg a meter and a hoop of 6 kg a meter
// every 50 m; a way for people 6 m wide along it, 50 kg a m2 of its skin; the ball of glass of plan 1.26 on its front end; 1,500 t of engines, tanks, a crew's rooms and the
// coupling to the disc.
// What reaches the floor: the glass roof passes 72%. So from the axis a ring's day takes 37.8 of its reactors, and from the lamps under the roof, as decided on 2026-12-23,
// 27.4 (../2026-12-18-fleet-train/lamps.js); a ring has 34.
const SUN = { r: 150, light: 2 * 8267e6, roof: 0.72, reactors: { axis: 37.8, lamps: 27.4, has: 34 }, glow: 0.1 };
const sun = (() => {
  const skin = 2 * Math.PI * SUN.r * LONG, t = { film: skin * 0.1, booms: 8 * LONG * 20, hoops: Math.ceil(LONG / 50) * 2 * Math.PI * SUN.r * 6, way: Math.PI * 6 * LONG * 50, ball: 5.1e6, rest: 1.5e6 };
  const kg = Object.values(t).reduce((a, b) => a + b, 0), floor = 2 * Math.PI * OURS.R * 2 * OURS.len;
  // How it bends: 8 booms of carbon composite (1,700 kg a m3, 100 GPa) 150 m out; one end held by the disc, and free.
  const EI = 100e9 * 8 * (20 / 1700) * SUN.r ** 2 / 2, sway = (k) => 2 * Math.PI / ((k / LONG) ** 2 * Math.sqrt(EI / (kg / LONG)));
  return { t: Object.fromEntries(Object.entries(t).map(([k, v]) => [k, v / 1e3])), all: kg / 1e3, skinKW: SUN.light / skin / 1e3, inSuns: SUN.light / (Math.PI * SUN.r ** 2) / 1361, lux: SUN.light / floor * 250 * SUN.roof, glowReactors: SUN.glow * SUN.reactors.axis + (1 - SUN.glow) * SUN.reactors.lamps, glowBright: SUN.glow * SUN.light / skin * 250 / Math.PI * SUN.roof,
    wide: 2 * Math.atan(SUN.r / OURS.R) * 180 / Math.PI, room: ROOF - SUN.r, held: sway(1.875), free: sway(4.73), fuelT: kg * (Math.exp(4 * 5 / (370 * G)) - 1) / 1e3, minutes: LONG / 5 / 60 };
})();
// THE LIGHT WITHOUT A MIRROR. The lamps take 8,116 MW a ring; the big leaves give so much electricity at the Earth's distance from the Sun (cup.js, cells as far as 6.4 km).
const lamps = { GW: 2 * 8.116, leaves: { back: 12.2, out: 16.9, cup: 17.9 } };
// THE JUMP FIELD'S FAR POLE. Plan 1.26 drew it as a drum 60 m across and 20 m long on the mast. The same amount laid round the bow's still ring (still_ring.ron: 70 m long, 48 m thick),
// and how far past it the open and the shut petals reach (armor_lotus.ron; crates/humanity-ship/src/leaves_and_armor/armor.rs, `line`).
const pole = (() => {
  const round = 2 * Math.PI * OURS.R, cut = Math.PI * 30 * 30 * 20 / round, rad = Math.PI / 180, bend = 50 * rad;
  const rows = [[2720, 4, 2404, 44], [2670, 24, 2364, 12], [2620, 44, 2324, -20]], chord = (l) => 2 * l / bend * Math.sin(bend / 2);
  const open = Math.max(...rows.map(([l, a, , ahead]) => ahead + (Math.cos(a * rad) - Math.cos(a * rad + bend)) * l / bend)), shut = Math.max(...rows.map(([l, , out, ahead]) => ahead + Math.sqrt(chord(l) ** 2 - (out - 24) ** 2)));
  const r = ring(48, 12), guest = r.mass / r.len * (sisters[0].long - 80);
  return { round, across: 2 * Math.sqrt(cut / Math.PI), share: cut / (70 * 48.39), steelMt: cut * round * 7.85 / 1e6, open, shut, guestMt: guest * 1000, guestMore: guest * 1000 / 919 };
})();
if (require.main === module) {
  console.log(`1 engine ship: ${num(push.fuelMt, 1)} million t thrown away for 1 km/s, ${num(push.forceMN)} MN, ${num(push.powerGW)} GW of jet`);
  console.log(`2 track: ${num(track.v)} m/s (${num(track.mph)} mph) after ${num(track.s)} s at 3 g; saves ${num(100 * track.fuel)}% of a craft's weight in fuel; 500 t at that speed hit like ${num(track.tnt)} t of TNT`);
  console.log(`3 yard: ${num(yard.days)} days for a 48-block ship, over ${num(100 * yard.shade)}% of our length`);
  console.log(`4 telescope: mirrors on the leaves stand ${num(scope.leaves, 1)} times as far apart as the middle is long`);
  console.log(`5 daylight: ${Object.entries(sun.t).map(([k, v]) => `${k} ${num(v)}`).join(', ')}: ${num(sun.all)} t, 1/${num(18e9 / sun.all / 1e3)} of the spine; skin ${num(sun.skinKW, 1)} kW/m2 of light, ${num(sun.inSuns)} suns where it goes in, ${num(sun.lux)} lux on the floor, ${num(sun.wide, 1)} degrees wide overhead`);
  console.log(`  sways in ${num(sun.held)} s held by the disc, ${num(sun.free)} s free; ${num(sun.room)} m of room round it; out in ${num(sun.minutes)} minutes at 5 m/s, ${num(sun.fuelT)} t of fuel out and back`);
  console.log(`  all the day's light from the axis takes ${SUN.reactors.axis} reactors a ring of ${SUN.reactors.has}, from the lamps under the roof ${SUN.reactors.lamps}; with ${SUN.glow * 100}% from the axis ${num(sun.glowReactors, 1)}, and it looks as bright as ${num(sun.glowBright)} cd/m2 through the roof`);
  console.log(`without a mirror: both rings' lamps take ${num(lamps.GW, 1)} GW; the big leaves give ${lamps.leaves.cup} cupped, ${lamps.leaves.out} straight out, ${lamps.leaves.back} back (${num(100 * lamps.leaves.back / lamps.GW)}%)`);
  console.log(`the far pole as a ring: ${num(pole.round)} m round, a tube ${num(pole.across, 1)} m across, ${num(100 * pole.share, 2)}% of the still ring's section, at most ${num(pole.steelMt, 2)} million t; the petals reach ${num(pole.open)} m ahead of it open, ${num(pole.shut)} shut (from the still ring's middle)`);
  console.log(`a guest of 48 blocks weighs ${num(pole.guestMt)} million t: a jump with it costs ${num(100 * pole.guestMore)}% more`);
}

const sheet = () => {
  const W = 2560, H = 1440, m = 0.17, BG = '#0a0f18', SOFT = '#c4cfdf', STEEL = '#aab4c2', GRASS = '#57b665', LIGHT = '#ffe2a0', OTHER = '#7fd0ff', n = (v) => v.toFixed(1);
  const t = (s, x, y, z, c = '#fff', a = 'start') => `<text x="${n(x)}" y="${n(y)}" font-size="${z}" fill="${c}" text-anchor="${a}">${s}</text>`;
  const box = (x, y, w, h, c, more = '') => `<rect x="${n(x)}" y="${n(y)}" width="${n(w)}" height="${n(h)}" fill="${c}" ${more}/>`;
  const X = 620, len = OURS.len * m, gap = 80 * m, L = LONG * m;
  // Our ship cut along its middle: two rings, the still ring, the disc.
  const ours = (Y, k) => { let b = ''; for (const s of [-1, 1]) for (const x of [0, len + gap]) { const y0 = s < 0 ? -OURS.hull : ROOF; b += box(X + x, Y + y0 * k, len, (OURS.hull - ROOF) * k, STEEL, 'opacity="0.4"') + box(X + x, Y + (s < 0 ? -OURS.R : OURS.R - 14) * k, len, 14 * k + 2, GRASS); }
    for (const s of [-1, 1]) b += box(X + len, Y + s * 2325 * k - 6, gap, 12, STEEL);
    return b + box(X + L + 30 * m, Y - 2377 * k, 12, 2 * 2377 * k, STEEL); };
  const k = 0.085, Y1 = 400, Y2 = 1060;
  let b = `<defs><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${LIGHT}" stop-opacity="0.05"/><stop offset="0.5" stop-color="${LIGHT}" stop-opacity="0.55"/><stop offset="1" stop-color="${LIGHT}" stop-opacity="0.05"/></linearGradient></defs>` + `<rect width="${W}" height="${H}" fill="${BG}"/>`;
  b += t('A ship that is the spine, and our Sun', 60, 90, 56);
  // By day.
  b += t('By day', 60, Y1 - 130, 42) + ['It lies in the middle,', 'held by the disc. Every', 'home sees it shine', 'straight above.'].map((s, i) => t(s, 60, Y1 - 76 + 40 * i, 30, SOFT)).join('');
  b += box(X, Y1 - ROOF * k, L, 2 * ROOF * k, 'url(#g)') + ours(Y1, k) + box(X + 14, Y1 - SUN.r * k, L + 30 * m - 14, 2 * SUN.r * k, '#fff6dc') + `<circle cx="${n(X + 10)}" cy="${Y1}" r="11" fill="#bfe3ff"/>`;
  b += t('glass ball, 50 m', X - 16, Y1 + 10, 26, '#bfe3ff', 'end') + t('disc', X + L + 30, Y1 - 150, 28, STEEL) + t(`${num(LONG / 1000, 1)} km long, 300 m across`, X + L * 0.25, Y1 - 28, 28, '#fff', 'middle') + t(`${num(sun.room)} m clear all round it`, X + L * 0.25, Y1 + 110, 28, '#fff', 'middle');
  // By night.
  const s48 = sisters[0], out = 430;
  b += t('By night', 60, Y2 - 130, 42) + ['It flies out at the bow in', `${num(sun.minutes)} minutes. Nothing stays`, 'in the middle, and a colony', 'ship 3.5 km across comes in.'].map((s, i) => t(s, 60, Y2 - 76 + 40 * i, 30, SOFT)).join('');
  b += ours(Y2, k); const x48 = X + (LONG - s48.long) / 2 * m, l48 = (s48.long - 80) / 2 * m;
  for (const s of [-1, 1]) for (const x of [0, l48 + gap]) b += box(x48 + x, Y2 + (s < 0 ? -s48.hull : s48.roof) * k, l48, (s48.hull - s48.roof) * k, OTHER, 'opacity="0.55"');
  b += box(x48 + s48.long * m + 5, Y2 - s48.hull * k, 8, 2 * s48.hull * k, OTHER, 'opacity="0.8"') + t('another colony ship', x48 + s48.long * m / 2, Y2 + 10, 30, OTHER, 'middle');
  b += box(60, Y2 + 268, L, 2 * SUN.r * k, '#8d8466') + `<circle cx="60" cy="${n(Y2 + 268 + SUN.r * k)}" r="11" fill="#bfe3ff"/>` + t('it waits outside, dark', 60 + L / 2, Y2 + 268 + 62, 28, SOFT, 'middle');
  // Along the axis: everybody is as far from it as everybody else.
  const C = [2130, 690], R = 330; b += `<circle cx="${C[0]}" cy="${C[1]}" r="${R + 8}" fill="none" stroke="${STEEL}" stroke-width="10" opacity="0.6"/><circle cx="${C[0]}" cy="${C[1]}" r="${R}" fill="#1a2233" stroke="${GRASS}" stroke-width="7"/>`;
  for (let i = 0; i < 24; i++) { const a = i / 24 * 2 * Math.PI, p = (r) => `${n(C[0] + r * Math.cos(a))} ${n(C[1] + r * Math.sin(a))}`; b += `<path d="M${p(40)}L${p(R - 26)}" stroke="${LIGHT}" stroke-width="5" opacity="0.55"/>`; const h = `transform="rotate(${n(a * 180 / Math.PI + 90)} ${p(R - 12)})"`; b += `<rect x="${n(C[0] + (R - 12) * Math.cos(a) - 9)}" y="${n(C[1] + (R - 12) * Math.sin(a) - 8)}" width="18" height="16" fill="#f0e6d2" ${h}/>`; }
  b += `<circle cx="${C[0]}" cy="${C[1]}" r="${n(SUN.r / OURS.R * R)}" fill="#fff6dc"/>` + t('Looking along the ship', C[0], C[1] - R - 50, 36, '#fff', 'middle') + t('Every home is as far from it', C[0], C[1] + R + 64, 30, SOFT, 'middle') + t('as every other.', C[0], C[1] + R + 104, 30, SOFT, 'middle');
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" font-family="'Segoe UI',sans-serif" font-weight="600">${b}</svg>`;
};
if (require.main === module && process.argv[2]) fs.writeFileSync(path.join(process.argv[2], 'spine-ship.svg'), sheet());
module.exports = { push, track, yard, scope, sun, lamps, pole };
