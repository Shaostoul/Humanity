// cradle.js: what holds the gene vault up in a ring, and whether homes may keep standing over it (2026-12-23).
// Colony spaceship asked: keep a patch of hull empty round the vault, or make the hull carry both?
//
// An independent check the same day worked all of it out again its own way, and corrected this script.
//
// OVERTAKEN the same evening for the roof now recommended: with a vault over every street no column stands over the gene vault, and it
// rests on the ring's frame (docs/reference/research/2026-12-23-ring-frame/, frame.js). This holds while the columns stand 222 m apart.
//
// Run: node cradle.js (a few seconds). Each input says where it comes from: S sourced, D derived elsewhere (the
// generator's rules, the master plan, vault.js), J judgement.
//
// THE TWO JOBS OF THE HULL, which must not be mixed up:
//  1. THE HOOP. The weight of everything in the ring pulls the hull round and round, like a barrel's hoop. The
//     hull's 0.72 m of steel is sized for that and nothing else (gen_rules.ron, sizing::hull_load_pa).
//  2. THE AIR. It pushes the hull out and the roof in with the same force. The roof's columns tie the two together, so
//     the air is not in the hoop but for a few per cent. Between the columns the hull must carry the air's
//     push sideways to them, like a floor between its pillars. No frame for that is sized or counted yet.
const f = (x, d = 0) => x.toLocaleString('en-US', { minimumFractionDigits: d, maximumFractionDigits: d });
const g = 9.80665, PI = Math.PI;

// ---- The ring ----
const R = 2286, Rh = 2306, L = 2670;                                     // D: steel_ship.ron, the floor and hull radius; m
const P = 101.3e3, SPRING = 30, RISE = 36;                               // D: gen_rules.ron and steel_ship.ron
const FLOOR = 3.974, ROOF = 1.32, AIR = 0.067, GAP = 68;                 // D: t a m2 of floor: floor with soil, homes and deck; roof; the air's weight. m from the hull to the roof's ties
const S = 355e6, E = 210e9, NU = 0.3, RHO = 7.85;                        // D: S690QL's working stress; stiffness (S: Eurocode 3); t/m3
const omega2 = g / R;
const load = (FLOOR + ROOF + AIR) * 1e3 * g + P * GAP / R;               // Pa, what the hoop carries, the roof counted whole
const t = load * Rh / (S - RHO * 1e3 * g * Rh);                          // m, the hull
const N = S * t;                                                         // N a metre, the hoop's pull
const hullT = t * RHO;                                                   // t/m2
console.log('--- the hull ---');
console.log(`it carries ${f(load / g / 1e3, 2)} t/m2 in the hoop (floor ${FLOOR}, roof ${ROOF}, air's weight ${AIR}, air's push left over ${f(P * GAP / R / g / 1e3, 2)}), with ${f(t * 1000)} mm of steel, ${f(hullT, 2)} t/m2; a ring's hull is ${f(2 * PI * Rh * L * hullT / 1e6)} million t`);
console.log(`the air pushes it out with ${f(P / g / 1e3, 2)} t/m2 more, which only the columns hold`);

// ---- One roof column ----
const VALLEY = 222, ROUND = 28.5, COLS = 504, VALLEYS = 11;              // D: sizing.rs round_columns and vault_layout
const roundRoof = ROUND * (R - SPRING) / R, pRoof = P - 0.65e3;          // the air is a little thinner at the roof (material-rings.js)
const pull = pRoof * VALLEY * roundRoof / g / 1e3, roofOn = ROOF * VALLEY * ROUND * (R - SPRING - RISE / 2) / R, own = 1.8 * 50 * RHO;
const net = pull - roofOn - own;                                         // t, inward on the hull
console.log('\n--- one roof column, of ' + f(COLS * VALLEYS) + ' a ring ---');
console.log(`the air under its ${VALLEY} x ${f(ROUND, 1)} m of roof lifts with ${f(pull)} t; the roof (${f(roofOn)} t) and the column itself (${f(own)}) weigh against it: it pulls the hull inward with ${f(net)} t`);

// ---- The block ----
const V = 50200, B = 31.4, H = 13;                                       // D: vault.js: t, m, m
const W = V * (Rh - 2 - H / 2) / R;                                      // t at the hull's gravity
console.log('\n--- the vault ---');
console.log(`${f(V)} t, ${f(W)} where it stands; ${f(W / B / B, 1)} t/m2 on its ${B} x ${B} m`);
console.log(`under a column: ${f(net)} in, ${f(W)} out: the hull is left with ${f(net - W)} t inward. Without the air: ${f(W + roofOn + own)} t outward, ${f(((W + roofOn + own) / net - 1) * 100)}% more than any column pulls with it`);
const off = 3.35, fore = ((net - W) + net * off / (B / 2)) / 2, aft = (net - W) - fore;   // the column stands off m fore of the block's middle
console.log(`the column stands ${off} m fore of its middle: the fore wall's foot pulls ${f(fore)} t inward, the aft wall's ${f(aft)}: ${f(fore * g * 1e3 / B / S * 1000, 0)} mm of steel along the fore wall`);
console.log(`the feet through the 2 m floor zone, without the air: ${f((W + roofOn + own) * g * 1e3 / S, 2)} m2 of steel in all, in plates stiff enough not to buckle`);
const slope = Math.hypot(5, B / 2 - 1.2) / 5;                              // the column split into legs in the deck's 5 m, landing on the middles of the walls (J)
console.log(`the column's pull split in the deck's 5 m into legs down to the walls: ${f(net * g * 1e3 / S * slope, 1)} m2 of steel, about ${f(net * g * 1e3 / S * slope * slope * 5 * RHO)} t, and the vault's own roof carries none of it`);

// ---- Where it stands (sizing.rs cell_s, round_columns; gen_rules.ron underside_ways) ----
const blocks = 63, blockP = 2 * PI * R / blocks, path = blockP - 220, colP = blockP / 8;
let shut = []; for (let i = 0; i < 4; i++) { const a = path / 2 + 55 * i + 17.5 - 1, w = 17; const l = a % colP; shut.push([l, l + w]); if (l + w > colP) shut.push([0, l + w - colP]); }
shut.sort((a, b) => a[0] - b[0]); let end = shut[0][1], gap = null; for (const [a, b] of shut) { if (a > end && (!gap || a - end > gap[1] - gap[0])) gap = [end, a]; end = Math.max(end, b); }
const first = (gap[0] + gap[1]) / 2, at = [...Array(9).keys()].map((k) => first + k * colP);
console.log('\n--- round the ring, metres from Main Street\'s middle ---');
console.log(`columns at ${at.slice(0, 4).map((x) => f(x, 2)).join(', ')} ...; the first plot's cell runs from ${f(path / 2, 2)} to ${f(path / 2 + 55, 2)}`);
const c = at[1];
console.log(`the block centred on the second column: ${f(c - B / 2, 2)} to ${f(c + B / 2, 2)}, inside that cell; the nearest other columns ${f(colP - B / 2, 1)} m from its walls`);
const twin = c + COLS / 2 * colP, inBlock = twin % blockP, cell = Math.floor((inBlock - path / 2) / 55);
console.log(`its twin, ${COLS / 2} columns on, stands on a column too: in plot ${cell + 1} of a block, ${f(inBlock - path / 2 - 55 * cell - B / 2, 2)} to ${f(inBlock - path / 2 - 55 * cell + B / 2, 2)} m of its 55`);
const freeA = -27.5 + 14, freeB = 27.5 - 7.3;
console.log(`along the ring the hall's street is 0: free from ${freeA} to ${freeB}; the block from ${f((freeA + freeB) / 2 - B / 2, 2)} to ${f((freeA + freeB) / 2 + B / 2, 2)}, its middle ${f((freeA + freeB) / 2, 2)} aft`);

// ---- What the hoop feels: the hull as a thin tube under its own pull (Donnell's shell with the hoop's pull in it) ----
// Two equal loads opposite each other, each spread evenly over a x b m (round x along), half-way along the ring. Written as a sum of
// waves round (n even) and along (m). For each wave, stiffness = the plate's bending + the tube's own + the pull's straightening.
// The ends are free to move: the edge walls give under a hundredth of what would hold them round (the check's estimate), and the spokes stand
// at one end only and are not sized.
const force = W * 1e3 * g, mass = (FLOOR + ROOF + AIR + hullT) * 1e3;
function hull(a, b) {
  const tp = t;
  const D = E * tp ** 3 / (12 * (1 - NU * NU)), q = force / (a * b);
  const nMax = Math.min(4000, Math.ceil(2 * PI * Rh / 4)), mMax = Math.min(1400, Math.ceil(2 * L / 4));
  let w = 0, wOval = 0, dN = 0, dM = 0, dNx = 0, dMx = 0;
  const qx = []; for (let m = 0; m <= mMax; m++) {                          // the load along, at the middle x = L/2: only even m count
    const lam = m * PI / L, mid = m * PI / 2;
    const shape = Math.cos(mid);
    if (Math.abs(shape) < 1e-9) continue;
    qx.push([lam, m === 0 ? b / L : shape * shape * 2 / L * (2 * Math.sin(lam * b / 2) / lam)]);
  }
  for (let n = 0; n <= nMax; n += 2) {
    const k = n / Rh, cn = n === 0 ? 2 * a / (2 * PI * Rh) : 2 / (PI * Rh) * 2 * Math.sin(k * a / 2) / k;   // two loads, at 0 and half-way
    for (const [lam, cm] of qx) {
      const k2 = k * k + lam * lam, tube = k2 === 0 ? 1 : (lam * lam / k2) ** 2;
      const geo = n === 0 ? 0 : N * (n * n - 2 + 1 / n / n) / Rh ** 2 - mass * omega2 * (1 + 1 / n / n);
      const bend = n === 0 ? D * lam ** 4 : D * (lam * lam + (n * n - 1) / Rh ** 2) ** 2;
      const K = bend + E * tp / Rh ** 2 * (n === 0 ? 1 : tube) + geo;
      const u = q * cn * cm / K;
      w += u; if (lam === 0 && n === 2) wOval = u;
      dN += E * tp / Rh * (n === 0 ? 1 : tube) * u; dNx += n === 0 ? 0 : E * tp / Rh * lam * lam * k * k / (k2 * k2) * u;
      dM += D * (k * k + NU * lam * lam) * u; dMx += D * (lam * lam + NU * k * k) * u;
    }
  }
  const hoop = dN / tp / 1e6, bendS = 6 * dM / tp ** 2 / 1e6, along = dNx / tp / 1e6, bendX = 6 * dMx / tp ** 2 / 1e6;
  return { w, wOval, hoop, bendS, along, bendX };
}
console.log('\n--- the bare hull plate, 355 MPa of hoop already in it: what one vault adds under its middle, MPa ---');
for (const [what, a, b] of [['its own feet alone', B, B], ["a column's share, 28.5 m round and 222 along", ROUND, VALLEY], ['two columns\' share round', 2 * ROUND, VALLEY], ['four columns\' share round', 4 * ROUND, VALLEY]]) {
    const r = hull(a, b);
    console.log(`${what}: moves out ${f(r.w, 2)} m (the whole ring's oval ${f(r.wOval, 2)}); round: pull ${f(r.hoop, 1)}, bending ${f(r.bendS, 1)}; along: pull ${f(r.along, 1)}, bending ${f(r.bendX, 1)}; ${f((r.hoop + r.bendS) / 3.55, 1)}% over`);
  }
// ---- How far the overload reaches, and the steel that ends it ----
// The hoop's stress over the ground round the vault (pull and bending, at the worse face), for a hull thickened over a patch.
// The same waves as above, summed place by place; thicker steel over the whole tube here, which errs little (its pull hardly moves).
// The even spread over a column's share is right with the air in: the column's pull is met by the block, so on that share the air's push is left
// to the hoop, and it is even. Without the air the frames have to spread the block: with frames 18 m deep the check found 14 + 45 MPa, 12
// less for the air that has gone, and with frames 2 m deep 32 + 81: 400 to 455 MPa in a holed ring, under the steel's 650 to 690 of yield.
function map(a, b, xs, ss, tp) {
  const D = E * tp ** 3 / (12 * (1 - NU * NU)), q = force / (a * b), out = xs.map(() => ss.map(() => [0, 0]));
  const ms = []; for (let m = 1; m <= 700; m += 2) { const lam = m * PI / L; ms.push([lam, 2 / L * 2 * Math.sin(lam * b / 2) / lam]); }   // about the middle: cosines of the distance from it, ends held
  for (let n = 0; n <= 2400; n += 2) {
    const k = n / Rh, cn = n === 0 ? 2 * a / (2 * PI * Rh) : 2 / (PI * Rh) * 2 * Math.sin(k * a / 2) / k;
    const geo = n === 0 ? 0 : N * (n * n - 2 + 1 / n / n) / Rh ** 2 - mass * omega2 * (1 + 1 / n / n);
    const row = xs.map(() => [0, 0]);
    for (const [lam, cm] of ms) {
      const tube = n === 0 ? 1 : (lam * lam / (k * k + lam * lam)) ** 2;
      const u = q * cn * cm / (D * (lam * lam + k * k) ** 2 + E * tp / Rh ** 2 * tube + geo);
      const p = E * tp / Rh * tube * u, M = D * (k * k + NU * lam * lam) * u;
      for (let i = 0; i < xs.length; i++) { const c = Math.cos(lam * xs[i]); row[i][0] += p * c; row[i][1] += M * c; }
    }
    for (let j = 0; j < ss.length; j++) { const c = Math.cos(k * ss[j]); for (let i = 0; i < xs.length; i++) { out[i][j][0] += row[i][0] * c; out[i][j][1] += row[i][1] * c; } }
  }
  return out;
}
const xs = [...Array(41).keys()].map((i) => i * 10), ss = [...Array(241).keys()].map((i) => i * 5);       // m along and round from the vault, one quarter of the ground 800 x 2,400 m round it
console.log("\n--- a column's share: the extra hoop stress, MPa (pull + bending at the worse face), by metres round and along ---");
{
  const M = map(ROUND, VALLEY, xs, ss, t), over = (v, tp) => (v[0] / tp + 6 * Math.abs(v[1]) / tp ** 2) / 1e6;
  console.log('along \\ round ' + [0, 10, 15, 20, 30, 50, 100, 200].map((s) => String(s).padStart(6)).join(''));
  for (const x of [0, 50, 100, 110, 120, 150, 200, 300, 400]) console.log(String(x).padStart(13) + [0, 10, 15, 20, 30, 50, 100, 200].map((s) => f(over(M[x / 10][s / 5], t), 1).padStart(6)).join(''));
  for (const line of [5, 10]) { let area = 0, steel = 0; xs.forEach((x, i) => ss.forEach((s, j) => { const v = over(M[i][j], t), dA = 4 * (i ? 10 : 5) * (j ? 5 : 2.5); if (v > line) { area += dA; steel += dA * v / 355 * hullT * 2; } })); console.log(`more than ${line} MPa over: ${f(area)} m2, ${f(steel)} t a vault to bring all of it back to 355 (twice over, since half of steel's strength here holds itself)`); }
  for (const more of [0.05, 0.1, 0.15, 0.2]) {                              // the thicker steel's own weight counted over 200 m round and a valley's 222 along, all as thick as at the middle (errs high)
    const tp = t * (1 + more), at = [0, 25, 50, 75], v = map(ROUND, VALLEY, at, [0], tp), own2 = map(200, VALLEY, at, [0], tp), share = more * hullT * 200 * VALLEY / W;
    console.log(`${f(more * 100)}% thicker (${f(tp * 1000)} mm): ${f(Math.max(...at.map((_, i) => (N + v[i][0][0] + share * own2[i][0][0]) / tp / 1e6 + 6 * (v[i][0][1] + share * own2[i][0][1]) / tp ** 2 / 1e6)))} MPa at the worst place`);
  }
}

// ---- The frames between the columns, which the hull needs with or without a vault (J, a first size) ----
{
  console.log("\n--- the frames that carry the air's push on the hull to the columns, a beam along the ring at each column, valley to valley, fixed at both ---");
  for (const deep of [18, 2]) {
  const w = P * ROUND, M0 = w * VALLEY ** 2 / 12, Q = w * VALLEY / 2, flange = M0 / deep / S, web = Q / (S / Math.sqrt(3));
  const kgm2 = (2 * 0.385 * flange + 0.5 * web) * RHO * 1e3 / ROUND;
  console.log(`${f(deep)} m deep (${deep > 2 ? 'hull to deck, across every hangar hall' : 'inside the floor zone'}): ${f(M0 / g / 1e6)} thousand t-m at a column, flanges of ${f(flange, 2)} m2, web of ${f(web, 2)} m2; on average at least ${f(kgm2)} kg a m2 of hull, ${f(kgm2 * 2 * PI * Rh * L / 1e9)} million t a ring, ${f(kgm2 / 10 / hullT)}% of the hull, and the hoop would have to carry that too. Not in the generator's weight.`);
  }
}
console.log('\n--- the steel ---');
console.log(`spread evenly round the whole ring, two vaults ask the hoop for ${f(2 * V * hullT / (load / g / 1e3))} t more steel, ${f(100 * 2 * V * hullT / (load / g / 1e3) / (2 * PI * Rh * L * hullT), 2)}% of its hull: ${f(1000 * 2 * V / (2 * PI * Rh * L) / (load / g / 1e3) * t, 2)} mm`);
