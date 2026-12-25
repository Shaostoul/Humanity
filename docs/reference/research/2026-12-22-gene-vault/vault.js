// The gene vault: the sums under README.md (2026-12-22). node vault.js
// Operator, 2026-12-22: "We should add a genetic vault to ever mothership ring and disc containing the DNA of
// all the creatures of Earth. Heavily shielded from radiation and damage. Top tier materials"
//
// Every input says where it comes from: [S1] and so on are the README's Sources, "judgement" is mine.
// The dose basis is the fleet train's (../2026-12-18-fleet-train/shield-depth.js): Globus and Strout 2017,
// deep space at the 1977-78 solar minimum, times 1.67 to 3.3 between the stars. One difference, on purpose:
// that script counts floors and hull as water and says the answer may be three times higher for soil and
// steel. This one uses the same table's REGOLITH column for everything that is not rich in hydrogen, so the
// "three times" is already in it.
const f0 = x => Math.round(x).toLocaleString('en-US'), f1 = x => x.toFixed(1), f2 = x => x.toFixed(2);
const sig = x => x >= 100 ? f0(x) : x >= 10 ? f1(x) : f2(x);
const h = t => console.log(`\n--- ${t} ---`);
const YEAR = 365.25;

// ---------------------------------------------------------------- 1. species
h('1. species');
const COL = { animals: 1801150, plants: 408627, fungi: 174643, other: 75709 };           // [S1]
const described = Object.values(COL).reduce((a, b) => a + b, 0);
for (const [k, v] of Object.entries(COL)) console.log(`  ${k.padEnd(8)} ${f0(v).padStart(10)}  ${f1(100 * v / described)}%`);
console.log(`  described ${f0(described)}`);
const VERT = 6736 + 11195 + 12386 + 8863 + 37109;                                        // [S3] Red List Table 1a
console.log(`  vertebrates (Red List Table 1a) ${f0(VERT)}: ${f1(100 * VERT / COL.animals)}% of described animals`);
const MORA = 8740000, GTDB = 136646 + 6968;                                              // [S2] [S5]
console.log(`  estimated: ${f0(MORA)} kinds with a cell nucleus; known microbe clusters ${f0(GTDB)}`);
const GENOMES = 3465;                                                                    // [S6] 1,667 + 1,798, Sept 2024
console.log(`  reference genomes in public by September 2024: ${f0(GENOMES)}, ${f2(100 * GENOMES / described)}% of described`);
const RECAL = 0.08;                                                                      // [S9] Wyse and Dickie 2017
console.log(`  plants whose seeds cannot be dried: 8% of ${f0(COL.plants)} = ${f0(RECAL * COL.plants)}`);

// ------------------------------------------------- 2. how many individuals make a genetic base
h('2. what N individuals keep');
for (const N of [1, 2, 10, 25, 50, 100]) {
  // heterozygosity kept by a founding group = 1 - 1/(2N); the chance of holding a gene version that 5% of
  // the copies in the wild carry = 1 - 0.95^(2N). Both are textbook population genetics.
  console.log(`  ${String(N).padStart(3)} individuals: ${f1(100 * (1 - 1 / (2 * N)))}% of the variety, ${f1(100 * (1 - Math.pow(0.95, 2 * N)))}% chance of a gene version at 5%`);
}

// ------------------------------------------------- 3. three sizes of vault
// Per species (judgement, built on the real standards): 50 individuals, because FAO's floor for a rebuilt
// breed is "at least 50" [S20] and FAO's seed duplicate is 500 seeds [S14].
//   vertebrate:   50 individuals x 4 vials (2 of living cells, 2 of sperm, embryos, ovary or germ cells)
//   other animal: 20 vials (10 of embryos, larvae or sperm pooled from many, 10 of tissue and cells)
//   plant:        3 packets of 500 seeds, one of the three kept in the nitrogen; the 8% as 50 vials of shoot
//                 tips or embryos
//   fungus, microbe: 5 strains x 2 vials frozen (freeze-dried duplicates are counted with the packets)
h('3. three sizes');
const VIALS_FREEZER = 92250, FREEZER_T = 2.179, FREEZER_SIDE = 1.524, FREEZER_D = 1.422, FREEZER_H = 0.876; // [S22] MVE 1892P-190
const LVIAL = Math.PI / 4 * FREEZER_D ** 2 * FREEZER_H / VIALS_FREEZER * 1000;           // litres a vial takes in a real freezer
const LPACK = 9.5 * 27 * 6 / 1.5e6 * 1000;                                               // Svalbard hall [S12]; the 6 m height is judgement
const VIAL_KG = 0.005, PACK_KG = 0.10;                                                   // with a share of box and rack: judgement
console.log(`  a vial takes ${f1(LVIAL * 1000)} mL inside a real freezer; a seed packet ${f2(LPACK)} L of hall at Svalbard, aisles included`);
const kit = {
  small: { // what four real banks already hold: Kew's plants, the Frozen Zoo, DSMZ, plus 5,000 insects and others (judgement)
    vert: 1300, inv: 5000, plants: 40150, fungiMicrobe: 42900 + 10600, vV: 200, vI: 20, vP: 50, vM: 2, packs: 3 },
  middle: { vert: VERT, inv: COL.animals - VERT, plants: COL.plants, fungiMicrobe: COL.fungi + COL.other, vV: 200, vI: 20, vP: 50, vM: 10, packs: 3 },
  // five populations of every species thought to exist (Mora's animals, 2 million fungi [S4], known microbe clusters)
  full: { vert: VERT, inv: 7770000 - VERT, plants: COL.plants, fungiMicrobe: 2000000 + COL.other + GTDB, vV: 1000, vI: 100, vP: 250, vM: 50, packs: 15 },
};
for (const [name, k] of Object.entries(kit)) {
  k.species = k.vert + k.inv + k.plants + k.fungiMicrobe;
  k.vials = k.vert * k.vV + k.inv * k.vI + RECAL * k.plants * k.vP + k.fungiMicrobe * k.vM;
  k.packets = (1 - RECAL) * k.plants * k.packs + k.fungiMicrobe;                         // one freeze-dried ampoule pack a strain or kind
  k.freezers = k.vials / VIALS_FREEZER;
  k.cryoM3 = k.vials * LVIAL / 1000 * 2;                                                 // twice, for the robot's aisle (judgement)
  k.coldM3 = k.packets * LPACK / 1000;
  k.sampleT = (k.vials * VIAL_KG + k.packets * PACK_KG) / 1000;
  console.log(`  ${name.toUpperCase()}: ${f0(k.species)} kinds; ${f1(k.vials / 1e6)} million vials (${f0(k.freezers)} shop freezers, ${f0(k.freezers * FREEZER_T)} t of them, ${f0(k.freezers * FREEZER_SIDE ** 2)} m2 of tank alone);`);
  console.log(`     ${f0(k.packets)} dry packets; purpose-built: nitrogen store ${f0(k.cryoM3)} m3, -18 C store ${f0(k.coldM3)} m3, samples with racks ${f0(k.sampleT)} t`);
}
const M = kit.middle;
console.log(`  middle, vials by kind: vertebrates ${f1(M.vert * M.vV / 1e6)} M, other animals ${f1(M.inv * M.vI / 1e6)} M, undryable plants ${f1(RECAL * M.plants * M.vP / 1e6)} M, fungi and microbes ${f1(M.fungiMicrobe * M.vM / 1e6)} M`);

// ------------------------------------------------- 4. the sequences as data
h('4. the sequences as data');
const GB_SPECIES = 200e12 / 150000;                                                      // [S6] 200 terabases for 150,000 species
const bases = GB_SPECIES * described, PB = bases * 2 / 8 / 1e15;
console.log(`  ${f2(GB_SPECIES / 1e9)} billion bases a species x ${f0(described)} = ${f2(bases / 1e15)} million billion bases = ${f2(PB)} PB at 2 bits a base`);
for (const [n, x] of [['one genome a species', 1], ['50 whole genomes a species', 50]]) {
  const p = PB * x, tapes = p * 1000 / 18;                                               // [S27] LTO-9, 18 TB
  console.log(`  ${n}: ${f1(p)} PB; ${f0(tapes)} LTO-9 tapes (${f0(tapes * 0.2)} kg at 0.2 kg each, judgement); as DNA ${sig(p / 215 * 1000)} mg at 215 PB a gram [S24]`);
}

// ------------------------------------------------- 5. radiation
h('5a. dose allowed each year (mSv a year, a gray counted as a sievert)');
const LIMITS = [ // [name, gray, basis]
  ['frozen embryos and animal cells', 2, 'tested to 2 Gy with no harm seen [S28]'],
  ['frozen embryos, half killed', 4.3, '3.9 to 4.7 Gy, embryos not frozen [S29]'],
  ['freeze-dried mouse sperm', 30, 'young born after 30 Gy [S30]'],
  ['dry seeds, a third of LD50', 33, 'judgement on LD50s from about 100 Gy up [S32]'],
  ['bacterial spores, 90% killed', 780, 'air-dried B. subtilis [S33]'],
];
for (const [n, gy, why] of LIMITS) console.log(`  ${n.padEnd(34)} ${String(gy).padStart(4)} Gy: 100 y ${sig(gy * 10).padStart(6)}, 1,000 y ${sig(gy).padStart(5)}, 10,000 y ${sig(gy / 10).padStart(5)}   (${why})`);

// Globus and Strout 2017, Table 2 [S35]: mSv a year behind 0, 1, 2 ... t/m2
const PE = [462, 194, 137, 91, 57, 35, 21.0, 12.3];
const WATER = [462, 200, 147, 101, 67, 43, 26.5, 16.1];
const REG = [462, 281, 275, 240, 194, 149, 109, 77, 52, 34.9, 22.8, 14.5];
const curve = (T, d) => { // log-linear between rows, and past the last row at the last step's ratio
  const n = T.length - 1;
  if (d >= n) return T[n] * Math.pow(T[n] / T[n - 1], d - n);
  const i = Math.floor(d), t = d - i; return T[i] * Math.pow(T[i + 1] / T[i], t);
};
const depth = (T, dose) => { let a = 0, b = 60; for (let i = 0; i < 80; i++) { const m = (a + b) / 2; curve(T, m) > dose ? a = m : b = m; } return (a + b) / 2; };
// Nuclear interaction lengths (g/cm2) and densities (t/m3), Particle Data Group 2024 [S36]
const MAT = {
  'polyethylene': [78.5, 0.89, 'PE'], 'lithium hydride': [68.1, 0.82, 'PE'], 'graphite': [85.8, 2.21, 'REG'], 'rock or regolith': [101.3, 2.65, 'REG'],
  'aluminium': [107.2, 2.699, 'REG'], 'steel (iron)': [132.1, 7.874, 'REG'], 'tungsten': [191.9, 19.30, 'REG'], 'lead': [199.6, 11.35, 'REG'],
};
// The published curve stretched by interaction length (DERIVED): x t/m2 of a material does what
// x * (reference length / its length) t/m2 of the reference does. For lead and tungsten this flatters them.
const doseBehind = (m, x) => { const [L, , ref] = MAT[m]; return ref === 'PE' ? curve(PE, x * 78.5 / L) : curve(REG, x * 101.3 / L); };
const need = (m, dose) => { const [L, , ref] = MAT[m]; return ref === 'PE' ? depth(PE, dose) * L / 78.5 : depth(REG, dose) * L / 101.3; };
h('5b. mSv a year behind a closed shell, deep space, solar minimum');
console.log('  t/m2              ' + [1, 2, 3, 5, 7, 10, 15, 20].map(x => String(x).padStart(6)).join(''));
for (const m in MAT) console.log('  ' + m.padEnd(18) + [1, 2, 3, 5, 7, 10, 15, 20].map(x => sig(doseBehind(m, x)).padStart(6)).join(''));

h('5c. shield for a dose, one material alone, and its mass round a cube with 15 m inside');
// a cube so the comparison is fair: a thin dense shield also has a smaller outside
const shell = (a, t) => (a + 2 * t) ** 3 - a ** 3;
for (const dose of [20, 2, 0.5]) {
  console.log(`  ${dose} mSv a year:`);
  for (const m in MAT) { const x = need(m, dose), t = x / MAT[m][1]; console.log(`    ${m.padEnd(18)} ${f1(x).padStart(5)} t/m2 = ${f2(t).padStart(5)} m; ${f0(shell(15, t) * MAT[m][1]).padStart(8)} t`); }
}
console.log(`  each further cut by e: steel ${f1(221 * 132.1 / 101.3 / 7.874)} cm, rock ${f1(221 / 2.65)} cm, polyethylene ${f1(187 / 0.89)} cm`);
console.log(`  check: behind the mass of Earth's air (10.3 t/m2) the water row gives ${f1(curve(WATER, 10.3))} mSv a year from all round, half that from above only; measured at sea level 0.30 [S38]. So the basis errs high.`);

// ------------------------------------------------- 6. the chosen shield
h('6. the chosen shield: steel outside, 1 m of polyethylene inside');
const lam = (t, m) => t * 100 / MAT[m][0];                                               // t/m2 to interaction lengths
const PE_M = 1.0, peL = lam(PE_M * 0.89, 'polyethylene');
const overL = lam(1.0, 'rock or regolith') + lam(3.27, 'steel (iron)'), hullL = lam(4.65, 'steel (iron)'), hullNew = lam(5.67, 'steel (iron)');
console.log(`  already there on the underside: overhead 4.27 t/m2 (${f2(overL)} lengths, 1 t of it soil), hull 4.65 t/m2 (${f2(hullL)}; ${f2(hullNew)} at the 5.67 of the newer count)`);
const steelT = (dose, credit) => Math.max(0, (depth(REG, dose) / 1.013 - peL - credit) * 1.321);
const HULL_H = 13;                                                                       // m, underside height
function vault(k, dose, inRing) { // returns the whole block; a square plan
  const wall = steelT(dose, 0), top = inRing ? steelT(dose, overL) : wall, bot = inRing ? steelT(dose, hullL) : wall;
  const ins = 0.5, extra = 1.15;                                                         // 0.5 m of insulation; 15% for the airlock, robots and tanks (judgement)
  const vol = (k.cryoM3 + k.coldM3 + k.tank) * extra;
  let clear = inRing ? HULL_H - (top + bot) / 7.874 - 2 * PE_M - 2 * ins : Math.cbrt(vol);
  const side = Math.sqrt(vol / clear);
  const inPE = side + 2 * ins, inPEh = clear + 2 * ins, outPE = inPE + 2 * PE_M, outPEh = inPEh + 2 * PE_M;
  const w = wall / 7.874, tT = top / 7.874, tB = bot / 7.874, out = outPE + 2 * w, outH = outPEh + tT + tB;
  const steel = (out * out * outH - outPE * outPE * outPEh) * 7.874, pe = (outPE * outPE * outPEh - inPE * inPE * inPEh) * 0.89;
  return { wall, top, bot, clear, side, out, outH, steel, pe, total: steel + pe + k.sampleT + k.tank * 0.808 };
}
kit.small.tank = 10; kit.middle.tank = 100; kit.full.tank = 1000;                        // m3 of spare nitrogen (judgement)
for (const [n, k, ring] of [['MIDDLE in a ring', kit.middle, true], ['MIDDLE in a disc', kit.middle, false], ['SMALL in a disc', kit.small, false], ['FULL in a ring', kit.full, true]])
  for (const dose of [20, 2]) {
    const v = vault(k, dose, ring);
    console.log(`  ${n}, ${dose} mSv a year: walls ${f1(v.wall)} t/m2 of steel = ${f2(v.wall / 7.874)} m, top ${f2(v.top / 7.874)} m, bottom ${f2(v.bot / 7.874)} m; room ${f1(v.side)} x ${f1(v.side)} x ${f1(v.clear)} m, outside ${f1(v.out)} x ${f1(v.out)} x ${f1(v.outH)} m;`);
    console.log(`     steel ${f0(v.steel)} t, polyethylene ${f0(v.pe)} t, all ${f0(v.total)} t = ${f1(v.total / v.out ** 2)} t/m2 on its footprint`);
  }
const V = vault(kit.middle, 2, true), RING_T = 0.89e9 / 2;
console.log(`  one middle vault is ${f2(100 * V.total / RING_T)}% of a ring's 0.445 Gt; alone it pulls the ring's balance point ${f1(100 * V.total * 2290 / RING_T)} cm off the axle, so two go on opposite sides`);
console.log(`  it stands on a hull sized for 4.27 t/m2, so it loads its own patch ${f0(V.total / V.out ** 2 / 4.27)} times what that hull carries: it stands on the ring's own frame, with thicker hull round it (2026-12-23-ring-frame)`);
const DISC = vault(kit.middle, 2, false), all = 4 * V.total + DISC.total;
console.log(`  five full copies (two in each of two rings, one in the disc): ${f0(all)} t, ${f2(100 * all / 0.89e9)}% of the 0.89 Gt ship; at the 2.0 kWh a kg the fleet sums use for steel, ${f2(all * 1000 * 2 / 1e9)} TWh`);
console.log(`  between the stars: 2 mSv becomes ${f1(2 * 1.67)} to ${f1(2 * 3.3)} at most (the extra rays are the slow ones a thick shield stops best)`);
h('6b. how long the samples last behind it');
for (const [n, gy] of LIMITS) console.log(`  ${n.padEnd(34)} ${f0(gy * 1000 / 2).padStart(8)} years near a star, ${f0(gy * 1000 / 6.6)} at the worst between them`);

// ------------------------------------------------- 7. cold
h('7. staying cold');
const LN2 = { rho: 808.4, L: 199 }, MJ_M3 = LN2.rho * LN2.L / 1000;                       // [S23] kg/m3, kJ/kg
const KWH_L = 122 / 97;                                                                  // [S25] StirLIN-8: 97 L/h for 122 kW
console.log(`  a litre of nitrogen takes up ${f2(LN2.rho * LN2.L / 1e6)} MJ boiling; making it costs ${f2(KWH_L)} kWh, ${f0(KWH_L * 3.6 / (LN2.rho * LN2.L / 1e6))} W of power for each W of cold`);
const DAY_L = 296 / 25;                                                                  // [S22] 296 L under the platform, 25 days to -135 C
for (const [n, k] of Object.entries(kit)) console.log(`  ${n} in shop freezers: at most ${f1(DAY_L)} L a day each, ${f0(DAY_L * k.freezers)} L a day, ${f0(DAY_L * k.freezers * KWH_L / 24)} kW`);
console.log('  purpose-built, the nitrogen store standing inside the -18 C store, the whole shield kept at -18 C and insulated outside:');
for (const [n, k, ring] of [['small', kit.small, false], ['middle', kit.middle, true], ['full', kit.full, true]]) {
  const v = vault(k, 2, ring), cs = Math.sqrt(k.cryoM3 * 1.15 / v.clear), aC = 2 * cs * cs + 4 * cs * v.clear;
  const qC = aC * 0.0015 * (255 - 77) / 0.5 * 2;                                         // W: evacuated perlite 1.5 mW/m-K [S26], 0.5 m, doubled for lids and racks (judgement)
  const aO = 2 * v.out ** 2 + 4 * v.out * v.outH, UA = aO * 0.021 / 0.5 * 1.5;           // W/K: foam 21 mW/m-K [S26], 0.5 m, plus half for feet and doors (judgement)
  const q18 = UA * 38;
  const kw = qC * 28 / 1000 + q18 / 2 / 1000;                                            // -18 C plant gives 2 W of cold a W (judgement)
  const perDay = qC * 86400 / 1e6 / MJ_M3, tankDays = k.tank / perDay;
  const warmDays = k.vials * VIAL_KG * 0.8 * (138 - 83) * 1000 / (qC * 0.85) / 86400;    // -190 to -135 C at 0.8 kJ/kg-K (judgement), leak falling as it warms
  const C = v.steel * 1e6 * 0.46 + v.pe * 1e6 * 1.9, tau = C / UA / 86400 / YEAR;         // J/K, textbook heat capacities
  const t = T => tau * Math.log(38 / (20 - T));
  console.log(`  ${n}: nitrogen store leaks ${f0(qC)} W (${f0(perDay * 1000)} L a day), cold store ${f1(q18 / 1000)} kW, plant ${f0(kw)} kW of power`);
  console.log(`     no power: ${k.tank} m3 of spare nitrogen lasts ${f0(tankDays)} days, then ${f0(warmDays)} days to -135 C; the -18 C mass reaches -10 C in ${f1(t(-10))} years, -3 C in ${f1(t(-3))}, 0 C in ${f1(t(0))}`);
}
console.log(`  a radiator facing dark sky at -18 C sheds ${f0(5.67e-8 * 255 ** 4)} W/m2, at -196 C ${f1(5.67e-8 * 77 ** 4)} W/m2`);
const leakSphere = 4 * Math.PI * 9.6 * 9.6;                                              // check on a real tank, below
console.log(`  check: NASA's 3,200 m3 hydrogen sphere loses 800 L a day [S26], ${f3(800 / 3.2e6 * 100)}% ; as heat ${f0(800 * 0.0317e6 / 86400)} W over about ${f0(leakSphere)} m2, ${f2(800 * 0.0317e6 / 86400 / leakSphere)} W/m2`);
function f3(x) { return x.toFixed(3); }

// ------------------------------------------------- 8. the work, and the copies
h('8. the work of keeping it');
const lots = (1 - RECAL) * COL.plants * 3;
console.log(`  middle: ${f0(lots)} seed lots; one germination test each 40 years (FAO's longest gap [S14]) is ${f0(lots / 40)} tests a year, ${f0(lots / 40 / YEAR)} a day`);
for (const life of [100, 200, 500]) console.log(`    if a lot lasts ${life} years before it must be regrown: ${f0(lots / life)} plots a year`);
console.log(`  a check of one vial in 1,000 every 10 years: ${f0(M.vials / 1000 / 10)} thaws a year`);
h('8b. copies');
console.log(`  Aleppo's genebank drew ${f0(38071 + 54356 + 24049)} samples back from Svalbard (38,071 in 2015, 54,356 in 2017, 24,049 in 2019) and had returned 71,229 by October 2019, ${f0(100 * 71229 / 116476)}% [S19]`);
for (const n of [1, 2, 5]) console.log(`  ${n} vault${n > 1 ? 's' : ''}, each with a 1 in 100 chance of loss in the time it takes to refill one: all lost ${(Math.pow(0.01, n)).toExponential(0)} (only if their accidents are unrelated; the 1 in 100 is an example)`);

// ------------------------------------------------- 9. loose sums the README quotes
h('9. loose sums');
console.log(`  one species an hour, day and night: ${f0(described / (24 * YEAR))} years to collect them all`);
console.log(`  small animals are ${f0(100 * M.inv * M.vI / M.vials)}% of the middle version's vials`);
console.log(`  radiator to hold the middle vault: ${f0(8600 / 240)} m2 at -18 C, ${f0(1088 / 2)} m2 at -196 C if it met no other warmth`);
console.log(`  seeds for 1,000 years (33 mSv a year) want ${f1(need('steel (iron)', 33))} t/m2 of steel = ${f2(need('steel (iron)', 33) / 7.874)} m; for 100 years (330) ${f1(need('steel (iron)', 330))} t/m2`);
const twice = { ...kit.middle, cryoM3: 2 * kit.middle.cryoM3, sampleT: 2 * kit.middle.sampleT };
console.log(`  twice the vials: ${f0(100 * (vault(twice, 2, true).total / V.total - 1))}% more vault by weight`);
const rate = 584 / 1000;                                                                 // m3 a day, section 7
console.log(`  each further 100 m3 of nitrogen: ${f0(100 / rate)} days, ${f0(100 * 0.8084)} t`);
