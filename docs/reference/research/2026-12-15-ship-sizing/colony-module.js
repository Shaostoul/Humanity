// The colony module: one pair of rings plus its locomotive, sized for N people (2026-12-15).
// Inputs and sources as in ring-sizes.js and ring-power.js (the 2026-12-15 ship-sizing research).
const g = 9.80665, PI = Math.PI;
const CELL_AROUND = 34, CELL_ALONG = 21, PATH = 6, SHARED = 0.06;  // home-grid.md section 8; 6% shared cells
const SHIELD = 10, FLOOR_T = 1.374 + 2.6;                            // t/m2: 1.5 decision 8; sizes research 6
function homes(R, L) {
  const C = 2 * PI * R;
  const blocks = Math.floor(C / (4 * CELL_AROUND + PATH));          // blocks of four cells with a path >= 6 m
  const around = blocks * 4;
  const pairs = Math.floor((L - PATH) / (2 * CELL_ALONG + PATH));    // back-to-back pairs of rows, as ring-sizes.js
  return Math.floor(around * pairs * 2 * (1 - SHARED));
}
const rpm = R => 60 / (2 * PI) * Math.sqrt(g / R);
// hull wall t = q R / (sigma - rho g R), drum-limits finding; steel 350 MPa working, carbon composite 1,275
const mats = { steel: [350e6, 7850], carbon: [1275e6, 1560] };
function hull(Rh, q, m) { const [s, rho] = mats[m]; const t = q * Rh / (s - rho * g * Rh); return t * rho / 1000; } // t/m2
const qStill = 101.3e3 + FLOOR_T * 1000 * g, qOn = qStill + SHIELD * 1000 * g;
const show = (R, L) => {
  const h = homes(R, L), Rh = R + 20, cyl = 2 * PI * Rh * L, cap = PI * Rh * Rh;
  const shieldOn = (cyl + 2 * cap) * SHIELD / 1e6;                  // Mt a ring, shield on the ring
  const pairLen = 2 * L + 2 * 10 + 60, Rs = Rh + 10;               // ring, 10 m gap, 60 m hub, 10 m gap, ring
  const shieldStill = (2 * PI * Rs * pairLen + 2 * PI * Rs * Rs) * SHIELD / 1e6; // Mt around the pair
  const floorMt = 2 * PI * R * L * FLOOR_T / 1e6;
  const w = Math.sqrt(g / R);
  const I = (m) => m * 1e9 * Rh * Rh;                               // thin shell at the hull (rough)
  const Ebare = 0.5 * I(floorMt) * w * w / 3.6e12, Eon = 0.5 * I(floorMt + shieldOn) * w * w / 3.6e12; // GWh
  console.log(`R ${R} m x L ${L} m: ${rpm(R).toFixed(2)} rpm, ${h} homes a ring, ${2*h} a pair; L/R ${(L/R).toFixed(2)}; walking Coriolis ${(2*w*1.4/g*100).toFixed(1)}% g`);
  console.log(`  floor ${(2*PI*R*L/1e6).toFixed(2)} km2 a ring; floor+contents ${floorMt.toFixed(1)} Mt a ring`);
  console.log(`  shield on each ring ${shieldOn.toFixed(1)} Mt (${(shieldOn*1e6/h).toFixed(0)} t a person); still shell round the pair ${shieldStill.toFixed(1)} Mt (${(shieldStill*1e6/(2*h)).toFixed(0)} t a person); pair length ${pairLen} m`);
  for (const m of ['steel', 'carbon']) console.log(`  ${m} hull: shield still ${hull(Rh, qStill, m).toFixed(2)} t/m2, shield on ring ${hull(Rh, qOn, m).toFixed(2)} t/m2`);
  console.log(`  spin energy a ring: bare ${Ebare.toFixed(1)} GWh, with shield ${Eon.toFixed(1)} GWh; hull speed ${(w*Rh).toFixed(0)} m/s`);
  // power per home from ring-power.js (one 496-home ring): case A all-on 39.6 MW, avg 18.8; near a star 11.4 / 1.0;
  // gardens' crop light all-on 15.6 MW; homes all-on 10.9; services 0.5
  const k = 2 * h / 496;
  console.log(`  pair power: near a star all-on ${(11.4*k).toFixed(0)} MW, avg ${(1.0*k).toFixed(0)}; mirrors lost, food under lamps all-on ${((10.9+15.6+0.5+0.57)*k).toFixed(0)} MW; all under lamps (case A) all-on ${(39.6*k).toFixed(0)} MW, avg ${(18.8*k).toFixed(0)}`);
  console.log(`  radiators (6.2 m2/kW): near a star all-on ${(11.4*k*6.2/1000).toFixed(2)} km2; food under lamps ${((10.9+15.6+0.5+0.57)*k*6.2/1000).toFixed(2)} km2`);
  return 2 * h;
};
for (const [R, L] of [[250, 300], [895, 1074], [895, 1160], [1000, 1200], [1000, 1300]]) show(R, L);
// bow (locomotive) rows from data/ship/space_program.toml, for N people, x1.4 circulation x1.1 structure
function bow(N) {
  const unit = (m2, per, min = 1) => m2 * Math.max(min, Math.ceil(N / per));
  const rows = {
    bridge: 800, arrivals: 1500, shuttle: unit(1140, 2000), ferry: unit(1520, 5000), freighter: unit(3290, 10000),
    heavy: unit(5950, 10000), parking: unit(200, 20), mech: unit(600, 2000), drone: unit(300, 500),
  };
  const bare = Object.values(rows).reduce((a, b) => a + b, 0);
  return { rows, bare, gross: bare * 1.4 * 1.1 };
}
for (const N of [10000, 12700, 17200]) {
  const b = bow(N);
  const deck = PI * 60 * 60 * 0.7;                                  // the bow's 120 m decks, 70% usable
  console.log(`\nbow for ${N}: bare ${Math.round(b.bare).toLocaleString()} m2 (parking ${b.rows.parking.toLocaleString()}), gross ${Math.round(b.gross).toLocaleString()} m2 = ${(b.gross/deck).toFixed(0)} decks of 120 m at 70% usable (15 m apart: ${(b.gross/deck*15).toFixed(0)} m long)`);
  // works: water make-up 0.62 t a person a year from 5.5 to 10 t of rock; heat 140 to 270 W a person (B)
  console.log(`  works: water ${(0.62*N).toFixed(0)} t/yr from ${(5.5*N/1000).toFixed(0)}k to ${(10*N/1000).toFixed(0)}k t of rock/yr; heat ${(0.14*N/1000).toFixed(1)} to ${(0.27*N/1000).toFixed(1)} MW; plastics at Earth rate ${(52.5*N/1000).toFixed(0)} t/yr, ${(0.19*N/1000).toFixed(1)} MW`);
}
