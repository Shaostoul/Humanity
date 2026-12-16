// The light budget near the end of this script used placeholders (3 W/m2 of daylight-level light,
// turf at 15 mol); ring-power.js replaces it with the sourced figures of A-power-and-data.md.
// Ship sizing arithmetic for the homestead grid (2026-12-15). Every input is named with its source.
const g = 9.81;
const fmt = (x, d = 0) => Number(x).toLocaleString("en-US", { maximumFractionDigits: d, minimumFractionDigits: d });
// home-grid.md section 8: cell 34 m around x 21 m along, blocks of 4 around, path >= 6 m around;
// rows back to back in pairs with a 6 m path between pairs.
const CELL_AROUND = 34, CELL_ALONG = 21, PATH = 6, BLOCK = 4;
const UNDERSIDE = 20;          // home-grid.md section 7: 5 m deck + 13 m clear + 2 m floor zone; hull at R + 20
const SHIELD_T_M2 = 10;        // master plan 1.5: 10 t/m2 of water, 5 mSv a year
const FLOOR_STRUCT_T_M2 = 1.374 + 2.6; // sizes research 6: 17.5 cm steel (7,850 kg/m3) + 2.6 t/m2 soil and buildings
const SHARED_CELLS = 0.06;     // assumption: 6% of cells are commons, civic, stairs, ramps, shafts
const DLI = 28, PPE = 2.8;     // survival-garden.md (decided 2026-11-07) and closed-loop-test.md 6.3
const cropWm2 = DLI * 1e6 / PPE / 86400; // average W per m2 of floor at crop light
const HOME_AVG_KW = 24.942 / 24, HOME_FULL_KW = 21.915, HOME_SERVICE_KVA = 66; // measured rung 2; home-grid 5
const GARDEN_M2 = 181;          // home-grid section 2: garden 145 to 181 m2 under glass
console.log("crop light, average W/m2 of floor:", cropWm2.toFixed(1), " kWh/m2/day:", (cropWm2 * 24 / 1000).toFixed(2));

function ring(R, L) {
  const w = Math.sqrt(g / R), rpm = w * 60 / (2 * Math.PI), v = w * R;
  const C = 2 * Math.PI * R;
  const blocks = Math.floor(C / (BLOCK * CELL_AROUND + PATH));
  const around = blocks * BLOCK, pathAround = (C - around * CELL_AROUND) / blocks;
  const pairs = Math.floor((L - PATH) / (2 * CELL_ALONG + PATH));
  const rows = pairs * 2;
  const cells = around * rows, homes = Math.floor(cells * (1 - SHARED_CELLS));
  const floor = C * L, hullR = R + UNDERSIDE;
  const hullCyl = 2 * Math.PI * hullR * L, cap = Math.PI * hullR * hullR;
  // rotating mass: floor structure and contents at R; the underside's deck counted inside FLOOR_STRUCT
  const mFloor = floor * FLOOR_STRUCT_T_M2 * 1000;
  const IFloor = mFloor * R * R;
  // attached shield (a detachable ring carries its own): cylinder at hullR, two end discs
  const mShCyl = hullCyl * SHIELD_T_M2 * 1000, mShCaps = 2 * cap * SHIELD_T_M2 * 1000;
  const IShield = mShCyl * hullR * hullR + mShCaps * 0.5 * hullR * hullR;
  const out = (attached) => {
    const I = IFloor + (attached ? IShield : 0);
    const Lm = I * w, E = 0.5 * I * w * w;
    return { I, Lm, E };
  };
  return { R, L, w, rpm, v, C, around, pathAround, rows, cells, homes, floor, hullR, hullCyl, cap, mFloor, mShCyl, mShCaps, bare: out(false), shielded: out(true) };
}

const rows = [];
for (const [R, L] of [[250, 300], [250, 325], [500, 600], [1000, 1200], [1000, 1300]]) rows.push(ring(R, L));
console.log("\nRING TRADE (1 g at the floor, L about 1.2 to 1.3 R)");
for (const r of rows) {
  const coriolisWalk = 2 * r.w * 1.4 / g * 100;  // walking 1.4 m/s around the drum, % of g
  const coriolisLift = 2 * r.w * 2.5 / g * 100;  // a lift moving 2.5 m/s radially
  const gradient = (1.8 / r.R) * 100;           // head (1.8 m) vs feet
  console.log(`R ${r.R} m L ${r.L} m: ${r.rpm.toFixed(2)} rpm, rim ${r.v.toFixed(1)} m/s, head-to-foot -${gradient.toFixed(2)}%, Coriolis walk ${coriolisWalk.toFixed(1)}% g, lift ${coriolisLift.toFixed(1)}% g`);
  console.log(`   floor ${fmt(r.floor / 1e6, 3)} km2, cells ${r.around} around (path ${r.pathAround.toFixed(2)} m) x ${r.rows} rows = ${r.cells}, homes ${r.homes} (= sectors ${(r.homes / 500).toFixed(2)}), floor a person ${fmt(r.floor / r.homes)} m2`);
  const shieldT = (r.mShCyl + r.mShCaps) / 1000, floorT = r.mFloor / 1000;
  console.log(`   rotating floor+contents ${fmt(floorT / 1e6, 2)} Mt; shield cylinder+caps ${fmt(shieldT / 1e6, 2)} Mt (caps ${fmt(r.mShCaps / 1e9, 2)} Mt); per person: floor ${fmt(floorT / r.homes)} t, shield ${fmt(shieldT / r.homes)} t`);
  for (const k of ["bare", "shielded"]) {
    const o = r[k];
    const tau90day = o.Lm * (Math.PI / 2) / 86400, tau90hr = o.Lm * (Math.PI / 2) / 3600;
    console.log(`   ${k}: I ${o.I.toExponential(2)} kg m2, L ${o.Lm.toExponential(2)} kg m2/s, spin energy ${fmt(o.E / 3.6e12, 2)} GWh; turn 90 deg in a day: torque ${tau90day.toExponential(2)} N m = ${fmt(tau90day / r.hullR / 9.81 / 1000)} t-force at the hull; in an hour ${fmt(tau90hr / r.hullR / 9.81 / 1000)} t-force`);
  }
  // power per ring
  const lightAll = r.floor * cropWm2 / 1e6; // MW
  const gardens = r.homes * GARDEN_M2;
  const lightGardens = gardens * cropWm2 / 1e6;
  console.log(`   power: homes avg ${fmt(r.homes * HOME_AVG_KW / 1000, 2)} MW, homes all-on ${fmt(r.homes * HOME_FULL_KW / 1000, 1)} MW, services (home lines) ${fmt(r.homes * HOME_SERVICE_KVA / 1000, 1)} MVA; sunline at crop light everywhere ${fmt(lightAll, 1)} MW, on gardens only ${fmt(lightGardens, 1)} MW (${fmt(gardens / 1e6, 3)} km2)`);
}

// Drum 1 as decided, for comparison: 250 m x 2,000 m, home-grid's 2,816 homes
const d1 = { floor: 2 * Math.PI * 250 * 2000, homes: 2816 };
console.log(`\nDrum 1 (250 x 2,000 m, 2,816 homes): sunline crop light everywhere ${fmt(d1.floor * cropWm2 / 1e6, 0)} MW = ${fmt(d1.floor * cropWm2 / d1.homes / 1000, 0)} kW a person; homes all-on ${fmt(d1.homes * HOME_FULL_KW / 1000, 1)} MW; gardens only ${fmt(d1.homes * GARDEN_M2 * cropWm2 / 1e6, 1)} MW`);
// static shell around the whole 2 km drum vs six detachable rings
const shellR = 270 + 5;
const shell = 2 * Math.PI * shellR * 2000 + 2 * Math.PI * shellR * shellR;
console.log(`  one static shell around Drum 1 (r ${shellR} m): ${fmt(shell / 1e6, 2)} km2, ${fmt(shell * SHIELD_T_M2 / 1e6, 1)} Mt, ${fmt(shell * SHIELD_T_M2 / d1.homes)} t a person`);

// radiators, closed-loop-test.md 6.4: 15 m2 habitat radiator + 52 m2 reactor radiator per 10.8 kW person
const habM2perKW = 15 / 10.8, reactM2perKW = 52 / 10.8;
for (const [name, mw] of [["one sector, gardens lit", 0], ]) {}
const radiator = (mw) => mw * 1000 * (habM2perKW + reactM2perKW) / 1e6; // km2
console.log(`\nradiator area: ${(habM2perKW + reactM2perKW).toFixed(2)} m2 a kW of electricity used (closed-loop ratios); 10 MW -> ${radiator(10).toFixed(3)} km2, 100 MW -> ${radiator(100).toFixed(2)} km2, 364 MW -> ${radiator(364).toFixed(2)} km2`);

// counter-rotating flywheel to cancel a shielded 250 m ring's angular momentum, at the hub
const r250 = rows[0];
for (const [rf, vtip] of [[20, 500], [25, 700]]) {
  const wf = vtip / rf; const mf = r250.shielded.Lm / (wf * rf * rf); // thin rim flywheel
  const Ef = 0.5 * mf * rf * rf * wf * wf;
  console.log(`hub flywheel r ${rf} m, rim ${vtip} m/s: ${fmt(mf / 1000)} t to cancel the shielded ring's spin; it stores ${fmt(Ef / 3.6e12, 1)} GWh`);
}

// ---- Drum 1 as three counter-rotating pair modules (2026-12-15 proposal) ----
{
  const ringL = 300, gapCap = 10, hubL = 40;
  const modL = 2 * ringL + 2 * gapCap + hubL;
  const shellR2 = 280;
  const shellA = 2 * Math.PI * shellR2 * modL + 2 * Math.PI * shellR2 * shellR2;
  const homes = 2 * 496;
  console.log(`\nPAIR MODULE: length ${modL} m, ${homes} homes; static shell r ${shellR2} m: ${fmt(shellA / 1e6, 3)} km2, ${fmt(shellA * SHIELD_T_M2 / 1e6, 1)} Mt, ${fmt(shellA * SHIELD_T_M2 / homes)} t a person`);
  console.log(`  Drum 1 as 3 modules: ${3 * modL} m, ${3 * homes} homes`);
  // bearing load in a 0.02 g manoeuvre: the ring's rotating mass pushed through the hub bearing
  const ringMass = 1.87e9; // kg, from the 250 x 300 ring above (floor structure and contents)
  console.log(`  bearing axial load at 0.02 g: ${fmt(ringMass * 0.02 * g / 9.81 / 1000)} t-force; at 0.05 g: ${fmt(ringMass * 0.05 * g / 9.81 / 1000)} t-force`);
  const rb = 30, w = Math.sqrt(g / 250);
  console.log(`  bearing at r ${rb} m slides at ${(w * rb).toFixed(1)} m/s; the hull at 270 m passes the static shell at ${(w * 270).toFixed(1)} m/s`);
  console.log(`  spin-up of one bare ring (0.64 GWh) by a 33 MW sector reactor: ${(0.64e3 / 33).toFixed(0)} h; with its shield attached (3.57 GWh): ${(3.57e3 / 33).toFixed(0)} h`);
}
// ---- light budget per person, by what is lit at crop level ----
{
  const plot = 714, garden = 181, grass = 313, floorPP = 950;
  const humanWm2 = 3.0 * 14 / 24; // assumption: ~3 W/m2 of LED for daylight-level light over a 14 h day (to be replaced by R1)
  const turfFrac = 15 / 28;       // assumption: turf at ~15 mol/day (to be replaced by R1)
  const all = floorPP * cropWm2 / 1000;
  const gardensOnly = (garden * cropWm2 + (floorPP - garden) * humanWm2) / 1000;
  const gardensGrass = (garden * cropWm2 + grass * cropWm2 * turfFrac + (floorPP - garden - grass) * humanWm2) / 1000;
  console.log(`\nLIGHT a person (950 m2 of floor): crop light everywhere ${all.toFixed(1)} kW; gardens at crop light, the rest daylight-level ${gardensOnly.toFixed(1)} kW; plus grass at turf light ${gardensGrass.toFixed(1)} kW`);
}
