// What a tonne of asteroid holds, and how much rock ordinary things take.
//
//   node docs/reference/research/2026-12-22-ore-and-printing/rock-to-things.js
//
// The element table is Lodders 2021, Table 1 (Space Science Reviews 217:44; the accepted
// manuscript, https://par.nsf.gov/servlets/purl/10642789, read 2026-12-22): parts per million by
// mass, which is grams per tonne. CI and CM stand for carbonaceous (C) asteroids, H for the
// richest common stony (S) kind, L and LL for the poorer ones. The metallic (M) column is an
// average iron meteorite at the rich end for precious metals (Sanchez et al. 2021, Table 5; entry
// A5 of ../2026-11-13-slag/A-composition-and-extraction.md).
const g = {
  //      CI      CM      H       L       LL      iron
  H:  [18600, 11500, 800, 1260, 1700, 0], C: [41300, 23200, 2350, 2500, 3920, 0],
  N:  [2500, 1120, 34, 50, 70, 0], O: [453840, 424100, 337400, 368400, 383700, 0],
  Na: [5100, 4000, 6100, 6900, 6900, 0], Mg: [95170, 119000, 139400, 148600, 153000, 0],
  Al: [8370, 11400, 11100, 11700, 11800, 0], Si: [107740, 132000, 170400, 184600, 189000, 0],
  P:  [978, 980, 1190, 1030, 980, 0], S: [53600, 30000, 20000, 22000, 21000, 0],
  Cl: [717, 470, 87, 99, 126, 0], K: [539, 410, 760, 880, 860, 0],
  Ca: [8840, 12000, 12400, 13000, 13200, 0], Ti: [450, 610, 630, 690, 680, 0],
  V:  [53.6, 72, 72, 75, 76, 0], Cr: [2610, 3090, 3500, 3660, 3680, 0],
  Mn: [1896, 1700, 2340, 2580, 2600, 0], Fe: [185620, 211000, 271500, 218450, 198000, 906000],
  Co: [508, 560, 805, 600, 480, 5000], Ni: [10950, 12500, 17100, 12700, 10200, 79000],
  Cu: [130, 129, 90, 95, 83, 150], Zn: [311, 177, 47, 54, 55, 0], Li: [1.51, 1.63, 1.7, 1.9, 2, 0],
  B:  [0.744, 0.46, 0.45, 0.5, 0.56, 0], Ag: [0.204, 0.13, 0.06, 0.08, 0.065, 0],
  Sn: [1.63, 0.93, 0.39, 0.4, 0.33, 0], W: [0.102, 0.13, 0.17, 0.15, 0.1, 0],
  Pt: [0.931, 1.1, 1.58, 1.08, 0.88, 28.8], Au: [0.147, 0.152, 0.22, 0.16, 0.14, 0.6],
  Pd: [0.558, 0.63, 0.845, 0.62, 0.51, 2.6], Ir: [0.474, 0.59, 0.76, 0.52, 0.36, 14.0],
  Pb: [2.64, 1.76, 0.14, 0.06, 0.06, 0],
};
const cls = ['CI', 'CM', 'H', 'L', 'LL', 'iron'];
const pad = (s, n) => String(s).padStart(n);
console.log('grams in a tonne of rock\n' + pad('', 4) + cls.map(c => pad(c, 9)).join(''));
for (const [e, v] of Object.entries(g)) console.log(pad(e, 4) + v.map(x => pad(x, 9)).join(''));

// Tonnes of rock for a kilogram of each metal, best common class first.
console.log('\ntonnes of rock for one kilogram');
for (const e of ['Fe', 'Ni', 'Al', 'Cr', 'Ti', 'Cu', 'Zn', 'Sn', 'Pb', 'Li', 'Pt', 'Au', 'Ag', 'W'])
  console.log(pad(e, 4) + g[e].map(x => pad(x ? (1000 / x).toPrecision(3) : '-', 10)).join(''));

// The same table against today's mines (kitco/Metals Focus: gold 1.29 and 4.15 g/t in 2021; Elvis
// 2014, entry A8: good platinum mines up to 2 to 6 g/t; Fresnillo's silver near 170 g/t).
console.log('\ngold: H rock holds', g.Au[2], 'g a tonne against 1.29 open pit:', (1.29 / g.Au[2]).toFixed(1), 'times poorer');
console.log('platinum group and gold together in iron:', (20.7 + 3.9 + 2.6 + 14.1 + 14.0 + 28.8 + 0.6).toFixed(1), 'g a tonne');
console.log('silver: CI rock holds', g.Ag[0], 'g a tonne against 170:', Math.round(170 / g.Ag[0]), 'times poorer');

// A sphere's mass: the 100 m metal-rich asteroid, and the 135 m rock of a sector.
const ball = (d, t) => Math.PI / 6 * d ** 3 * t;
console.log('\n100 m asteroid, tonnes: 4.0 t/m3', Math.round(ball(100, 4)), ' 7.8 t/m3', Math.round(ball(100, 7.8)));
const irons = ball(100, 4);
console.log('  at 4.0 t/m3 and the iron column: iron', Math.round(irons * 0.906), 't, nickel', Math.round(irons * 0.079),
  't, copper', Math.round(irons * 150e-6), 't, platinum', Math.round(irons * 28.8e-6), 't, gold', (irons * 0.6e-6).toFixed(1), 't');
