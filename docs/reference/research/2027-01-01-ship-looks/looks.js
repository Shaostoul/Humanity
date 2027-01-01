// looks.js (2027-01-01): the ten looks as data, in the form a look's file will have (docs/design/ship-looks.md). Nothing here is a
// program: a list of layers from the painter's kinds, each with its sizes in metres. Colors are written as on a screen.
const h = (s) => [1, 3, 5].map((i) => (parseInt(s.slice(i, i + 2), 16) / 255) ** 2.2), hs = (...s) => s.map(h), GOLD = { metal: 1, rough: 0.28 }, gold = h('#e2a94a');
module.exports = [
  { id: 'butterfly', ground: h('#1a2c8c'), rough: 0.35, pearl: 0.5, clear: 0.5, stand: [520, 5600], layers: [
    { kind: 'wash', by: 'along', crowns: [0], colors: hs('#123fb8', '#1b6fe8', '#6a2fd8'), size: 2600, warp: 0.35 },
    { kind: 'wash', by: 'along', crowns: [1], colors: hs('#0d7f5e', '#17b48c', '#1180c8'), size: 2600, warp: 0.35 },
    { kind: 'wash', by: 'along', crowns: [2], colors: hs('#e8a51c', '#ea5a20', '#c81e4a'), size: 2600, warp: 0.35 },
    { kind: 'scales', size: [3.6, 5.2], differs: 0.5, shifts: 0.34, lean: 0.10, ridge: 0.3, seams: 0.6 },
    { kind: 'scales', size: [0.0052, 0.0105], seed: 9, differs: 0.55, shifts: 0.35, lean: 0.22, ridge: 0.0006, seams: 0.6 },
    { kind: 'veins', every: 1150, wide: 34, slope: 1.25, bend: 0.35, levels: 2, keel_m: 62, color: h('#0b0a14'), pearl: 0.1, rough: 0.6 },
    { kind: 'rim', wide: 0.30, wave: 210, waves: 0.35, soft: 0.55, color: h('#0a0812'), pearl: 0.15, every: 560, spots: h('#fbe9c0'), spots_are: { rough: 0.4, pearl: 0.4, glow: [0.05, 0.04, 0.02] } },
    { kind: 'eye', at: 0.60, size: 0.52, rings: [[1, h('#0a0812'), { pearl: 0.1 }], [0.86, gold, { ...GOLD, pearl: 0 }], [0.74, h('#101a5c'), { metal: 0, rough: 0.3, pearl: 0.9 }], [0.5, h('#08060f'), { pearl: 0.2 }]] },
  ] },
  { id: 'lagoon', ground: h('#0d5f86'), rough: 0.25, clear: 1, stand: [380, 6100], layers: [
    { kind: 'wash', by: 'out', colors: hs('#f2dfae', '#7fe0cf', '#22b3c4', '#0b6fb0', '#08407f', '#062a5c'), size: 2100, warp: 0.55, on: 'whole' },
    { kind: 'cells', size: 420, warp: 0.5, share: 0.34, colors: hs('#0b5a66', '#1d6a5c', '#5a4a62', '#0a4b73'), amount: 0.45, on: 'whole' },
    { kind: 'cells', size: 26, warp: 0.6, share: 0.42, colors: hs('#c9566a', '#d98a4a', '#3f8f62', '#8a5fb0', '#2f7f92'), amount: 0.55, dome: 0.02 },
    { kind: 'cells', size: 2.1, warp: 0.5, share: 0.36, colors: hs('#e0637a', '#eda25a', '#58b084', '#a070cc', '#e8d9a8'), amount: 0.5, dome: 0.03 },
    { kind: 'cells', size: 0.0135, warp: 0.12, loose: 0.6, colors: hs('#d8486a', '#e88a4a', '#c93f74'), amount: 0.95, dome: 0.16, line: 0.0007, line_color: h('#7c2f5a'), rays: 8, ray_color: h('#ffe9b0'), mouth: h('#3b6f6a') },
    { kind: 'light_net', size: 1900, amount: 0.8, color: h('#dffcf2'), deep: 0.26, on: 'whole' }, { kind: 'light_net', size: 260, amount: 0.8, color: h('#dffcf2'), deep: 0.27, waves: 0.008 }, { kind: 'light_net', size: 21, amount: 0.9, color: h('#dffcf2'), deep: 0.28, waves: 0.008 }, { kind: 'light_net', size: 2.6, amount: 1.3, color: h('#eafff6'), deep: 0.30, waves: 0.010 }, { kind: 'light_net', size: 0.11, amount: 0.4, color: h('#eafff6'), deep: 0.28, waves: 0.004 },
    { kind: 'points', sizes: [0.031, 0.017], radius: 0.13, share: 0.22, colors: hs('#f4ffff'), dome: 1, amount: 0.35, rough: 0.05 },
  ] },
  { id: 'pearl', ground: h('#efe6dc'), rough: 0.28, pearl: 0.55, clear: 1.3, layers: [
    { kind: 'wash', by: 'along', colors: hs('#cfd6dc', '#f3ebe2', '#f0dcd8', '#dfe6e6'), size: 3000, warp: 0.5 },
    { kind: 'bands', size: 5200, lines: 9, edge: 0.34, shifts: 0.55, differs: 0.16, rise: 0.02, line_color: h('#d8a8b8'), line_amount: 0.3 },
    { kind: 'bands', size: 260, lines: 7, shifts: 0.35, differs: 0.09, rise: 0.02, line_color: h('#c8b8d8'), line_amount: 0.25, seed: 31 },
    { kind: 'bands', size: 9, lines: 8, shifts: 0.5, differs: 0.12, rise: 0.022, line_color: h('#d9b6c6'), line_amount: 0.25, seed: 41 },
    { kind: 'bands', size: 0.5, lines: 9, shifts: 0.35, differs: 0.10, rise: 0.022, seed: 47 },
    { kind: 'cells', size: 0.0082, loose: 0.55, differs: 0.14, shifts: 0.28, steps: 5, line: 0.0003, line_color: h('#9d90a8'), line_amount: 0.8, lean: 0.03 },
  ] },
  { id: 'meadow', ground: h('#0a1f33'), rough: 0.7, sun: 0.40, petal: 2, stand: [300, 3300], hand: [300.4, 3302.1], layers: [
    { kind: 'wash', by: 'along', only: ['petal', 'armor'], colors: hs('#041c14', '#07302c', '#103f58', '#2a4484', '#56408c'), size: 3000, warp: 0.25 }, { kind: 'wash', by: 'along', only: ['hull'], colors: hs('#07261f', '#0a3030') },
    { kind: 'points', sizes: [900, 420], radius: 0.022, share: 0.3, colors: hs('#cfe0ff', '#ffffff'), glows: 0.35 },
    { kind: 'stems', beds: [
      { lane: 330, tall: 9800, wide: 26, head: 560, seed: 5, colors: hs('#15745a', '#58c096'), heads: hs('#9fd0f4', '#b08cf0', '#f0a0c8'), hearts: h('#e8d070'), head_glows: 0.30 },
      { lane: 210, tall: 3900, wide: 20, head: 360, seed: 75, colors: hs('#167a4a', '#68cc84'), heads: hs('#ffd76a', '#ff9ac0', '#fff4dc', '#c0a0ff'), hearts: h('#fff08a'), head_glows: 0.38 },
      { lane: 250, tall: 6900, wide: 22, head: 420, seed: 15, colors: hs('#167a4a', '#5cc482'), heads: hs('#fff0c8', '#ff7fae', '#8fccff', '#ffbe4a'), hearts: h('#fff08a'), head_glows: 0.38 },
      { lane: 74, tall: 4200, wide: 25, blade: 1, seed: 25, colors: hs('#0a3a26', '#2f9a56') }] },
    { kind: 'stems', beds: [{ lane: 5, tall: 60, rows: 42, wide: 0.9, blade: 1, seed: 35, colors: hs('#05251a', '#14573a') }, { lane: 0.34, tall: 4.4, rows: 1.3, wide: 0.085, blade: 1, seed: 45, colors: hs('#06301d', '#37a060') }, { lane: 0.5, tall: 3.2, rows: 1.5, wide: 0.07, blade: 1, seed: 65, colors: hs('#0b4a2c', '#62c070') }, { lane: 0.95, tall: 3.4, rows: 1.9, wide: 0.035, head: 0.30, seed: 55, colors: hs('#0e4a30', '#48a468'), heads: hs('#f2ead0', '#ea94b4', '#9fd4f4', '#f4c766'), hearts: h('#f7e08a'), head_glows: 0.25 }] },
    { kind: 'veins', every: 0.0125, wide: 0.0006, slope: 0, levels: 2, rise: 0.5, color: h('#3c8a58') }, { kind: 'cells', size: 0.0016, differs: 0.35, dome: 0.16 },
    { kind: 'points', sizes: [1300, 610], radius: 0.030, share: 0.30, colors: hs('#eaff8a', '#ffe27a', '#b8ffb0'), glows: 1.5, halo: 2.6 },
    { kind: 'points', sizes: [34, 7.1], radius: 0.030, share: 0.30, colors: hs('#eaff8a', '#ffe27a', '#b8ffb0'), glows: 1.6, halo: 2.4 },
    { kind: 'points', sizes: [0.037, 0.021, 0.012], radius: 0.24, share: 0.40, colors: hs('#9fe0c0', '#c8f4e0'), dome: 1.1, amount: 0.25, rough: 0.03, glows: 0.02 },
  ] },
  { id: 'mended', ground: h('#93c4a8'), rough: 0.22, clear: 1, stand: [300, 7800], layers: [
    { kind: 'wash', by: 'along', colors: hs('#6fa890', '#93c4a8', '#b2d6bd', '#7fb59c'), size: 2500, warp: 0.5 },
    { kind: 'grain', sizes: [0.9, 0.07, 0.004], amount: 0.07, rise: 0.01 },
    { kind: 'cells', size: 640, warp: 0.25, line: 5, line_color: h('#4d4a3c'), line_amount: 0.8, differs: 0.08, on: 'whole' },
    { kind: 'cells', size: 92, warp: 0.2, line: 0.55, line_color: h('#7a5a34'), line_amount: 0.75, differs: 0.06 },
    { kind: 'cells', size: 7.5, warp: 0.2, line: 0.045, line_color: h('#4d4a3c'), differs: 0.07, lean: 0.006 }, { kind: 'cells', size: 1.05, warp: 0.2, line: 0.007, line_color: h('#8a6a3c'), differs: 0.06, lean: 0.004 },
    { kind: 'cells', size: 0.026, warp: 0.2, line: 0.00028, line_color: h('#4a4334'), differs: 0.08, lean: 0.01, halo: h('#8f8a64'), halo_m: 0.0011 },
    { kind: 'points', sizes: [0.0052, 0.0023], radius: 0.13, share: 0.45, colors: hs('#d6ead9', '#c4dccb'), dome: 0.5, amount: 0.5, rough: 0.05 },
    { kind: 'cells', size: 5200, warp: 0.34, loose: 1, line: 74, ragged: 0.4, line_color: gold, line_is: GOLD, line_rise: 0.12, halo: h('#5d8a70'), halo_m: 70, on: 'whole', seed: 4 },
    { kind: 'cells', size: 1700, warp: 0.34, loose: 1, line: 20, ragged: 0.3, line_color: gold, line_is: GOLD, line_rise: 0.12, on: 'whole', seed: 14 },
    { kind: 'cells', size: 3.4, still: 1, warp: 0.34, loose: 1, line: 0.06, ragged: 0.3, line_color: gold, line_is: GOLD, line_rise: 0.25, seed: 24 },
    { kind: 'cells', size: 0.16, warp: 0.34, loose: 1, line: 0.0034, ragged: 0.3, line_color: gold, line_is: GOLD, line_rise: 0.3, seed: 34 },
  ] },
  { id: 'feathers', ground: h('#c22a1c'), rough: 0.5, pearl: 0.16, layers: [
    { kind: 'wash', by: 'along', crowns: [0], colors: hs('#c81f1c', '#e2541c', '#f0a91e', '#1fa08a', '#155fc0', '#16308e'), size: 1900, warp: 0.16 }, { kind: 'wash', by: 'along', crowns: [1], colors: hs('#b0161c', '#e0461c', '#f2b024', '#f6d35a', '#2f9f5c'), size: 1900, warp: 0.16 }, { kind: 'wash', by: 'along', crowns: [2], colors: hs('#8c0f1e', '#d0281e', '#e8621e', '#f5b52a'), size: 1900, warp: 0.16 },
    { kind: 'wash', by: 'along', only: ['hull'], colors: hs('#16308e', '#1a74b8', '#1fa08a') },
    { kind: 'barbs', slope: 0.95, every: [62, 2.9, 0.034], splits: 1750 },
    { kind: 'rim', wide: 0.16, wave: 300, waves: 0.3, soft: 0.1, color: h('#0d1230'), pearl: 0.5 },
    { kind: 'eye', at: 0.72, size: 0.62, rings: [[1, h('#12204e'), { pearl: 0.5 }], [0.82, h('#f2b428'), {}], [0.66, h('#0f8f86'), { pearl: 0.6 }], [0.42, h('#101a5c'), { pearl: 0.7 }]] },
    { kind: 'veins', every: 1e7, wide: 0.0001, slope: 1, keel_m: 52, color: h('#f4e6c8'), rough: 0.4, pearl: 0 },
  ] },
  { id: 'starmap', ground: h('#0d1c5c'), rough: 0.3, clear: 0.9, stand: 'star', layers: [
    { kind: 'wash', by: 'out', colors: hs('#0a1c84', '#08156a', '#060e4e', '#040932'), size: 2400, warp: 0.4, on: 'whole' },
    { kind: 'cells', size: 380, warp: 0.5, colors: hs('#0a1860', '#102678', '#08124a'), amount: 0.4 }, { kind: 'cells', size: 11, warp: 0.6, colors: hs('#122a8a', '#1b3fa8', '#0c1b60'), amount: 0.5 }, { kind: 'cells', size: 0.55, warp: 0.6, colors: hs('#15309a', '#2450c0', '#0c1b60'), amount: 0.55 }, { kind: 'cells', size: 0.006, warp: 0.6, colors: hs('#1a3cb0', '#2c62d8', '#0d1d6a', '#4a7be0'), amount: 0.65, differs: 0.3, lean: 0.05 },
    { kind: 'bands', size: 0.19, lines: 2, line_color: h('#dfe6f2'), line_amount: 0.55, rise: 0, shifts: 0, differs: 0 }, { kind: 'bands', size: 30, lines: 3, line_color: h('#aebbe0'), line_amount: 0.3, rise: 0, shifts: 0, differs: 0 },
    { kind: 'points', sizes: [0.021, 0.008, 1.3, 9], radius: 0.10, share: 0.26, colors: hs('#f0c468', '#e2a94a', '#f7dc94'), metal: 1, rough: 0.2, dome: 0.5 },
    { kind: 'stars', gold: gold, gold_is: GOLD, milky: h('#9fb0e8'), milky_amount: 0.42 },
  ] },
  { id: 'seasons', ground: h('#5f9a3a'), rough: 0.45, clear: 0.35, petal: 10, stand: [560, 7000], hand: [548.3, 7006.2], layers: [
    { kind: 'wash', by: 'round', each: 1, colors: hs('#e6f0f6', '#bcd8c0', '#f2b6c8', '#9fd05a', '#4fa83a', '#2f8a34', '#3f8f2c', '#a8b428', '#f0b020', '#e86a18', '#c4281c', '#7c3a2a', '#e6f0f6'), size: 2100, warp: 0.06, edge_ahead: 0.055 },
    { kind: 'cells', size: 210, warp: 0.3, differs: 0.26, dome: 0.03, line: 3.5, line_color: h('#f3ecc4'), line_amount: 0.35 }, { kind: 'cells', size: 34, warp: 0.3, differs: 0.22, dome: 0.05, line: 0.9, line_color: h('#f3ecc4'), line_amount: 0.35 },
    { kind: 'cells', size: 1.5, warp: 0.35, differs: 0.3, dome: 0.05, line: 0.03, line_color: h('#f3ecc4'), line_amount: 0.5 }, { kind: 'cells', size: 0.19, warp: 0.3, differs: 0.12, dome: 0.05, line: 0.004, line_color: h('#f3ecc4'), line_amount: 0.5 }, { kind: 'cells', size: 0.0062, warp: 0.9, differs: 0.5, dome: 0.07, line: 0.00022, line_color: h('#fbe6a0'), line_amount: 0.6 },
    { kind: 'veins', every: 1020, wide: 30, slope: 0.85, bend: 0.3, levels: 3, keel_m: 66, color: h('#f6efcf'), rise: 0.35 },
    { kind: 'points', sizes: [0.055, 0.024], radius: 0.20, share: 0.3, colors: hs('#ffffff'), dome: 1.1, amount: 0.12, rough: 0.03 },
  ] },
  { id: 'quilt', ground: h('#e9dec6'), rough: 0.95, stand: [330, 4790], hand: [331.31, 4792.43], layers: [
    { kind: 'patches', size: 690, ringed: 1, puff: 0.003, patterns: ['cabin', 'basket', 'diamonds', 'zigzag', 'checks', 'stripes', 'twill'], sets: [hs('#a8231f', '#f0e0bc', '#1f3a7a', '#f0b43a'), hs('#d2551f', '#1f3f6e', '#f6e6c0', '#7a1f2c'), hs('#eeb02c', '#a8231f', '#15686c', '#f6ead0'), hs('#f3e6c6', '#15686c', '#c8452a', '#eeb02c'), hs('#127274', '#f6d98a', '#f3e6c6', '#b8302a'), hs('#1c3c86', '#f0e4c8', '#e07a2a', '#f2c04a'), hs('#3a2a6e', '#f2c04a', '#c83a5c', '#8fc8c0'), hs('#f3e6c6', '#3a2a6e', '#b8302a', '#1c6a86')], stitch: 2.2, thread: h('#fffdf2') },
    { kind: 'patches', size: 9.5, tones: [1, 0.62, 1.45, 0.8], patterns: ['cabin', 'basket', 'diamonds', 'zigzag', 'checks', 'stripes', 'twill'], sets: [hs('#ffffff')], stitch: 0.034, thread: h('#fffdf2') },
    { kind: 'patches', size: 0.13, tones: [1, 0.55, 1.6, 0.8], patterns: ['basket', 'diamonds', 'checks', 'cabin'], sets: [hs('#ffffff')], stitch: 0.0011, thread: h('#fffdf2'), puff: 0.03 },
    { kind: 'weave', sizes: [0.0017], twill: 1, on: 'aslant' }, { kind: 'grain', sizes: [0.0006], amount: 0.3, rise: 0.15, stretch: 4 },
  ] },
  { id: 'flowers', ground: h('#1c1247'), rough: 0.3, clear: 0.6, pearl: 0.12, stand: [455, 7230], layers: [
    { kind: 'wash', by: 'out', colors: hs('#35105c', '#1c1247', '#0d2a5e', '#0a4a5a'), size: 2600, warp: 0.3, on: 'whole' },
    { kind: 'flowers', petals: 13, sizes: [2415, 185.8, 14.29, 1.099, 0.0846, 0.0065], ring: hs('#f6b93a', '#ee6a34', '#d22466', '#8a2aa8', '#2f49c4', '#1690b8'), colors: hs('#c21e6a', '#e86a3a', '#1f8fa8', '#f0b33c', '#120b3a'), light: h('#ffe3c0'), gold: gold, gold_is: GOLD },
  ] },
];
// Where the person stands on the star map: beside a small star of the sixth magnitude.
module.exports.find((l) => l.id === 'starmap').beside = 5.9;
