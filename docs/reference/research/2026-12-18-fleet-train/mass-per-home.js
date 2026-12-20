// The mass a home, and how to share it out (2026-12-19). node mass-per-home.js
//
// The operator: "I guess at this point we can also calculate the weight/mass allotment per home? Should it
// be like the rule of thirds? 1/3 is mother structure. 1/3 is static stuff like reactors, machines, homes.
// The 1/3 is mobile stuff like spaceships, tanks, mechs, gear, power armor, etc. Unless there's a better way
// to calculate that allotment?"
//
// The 10-ring train of train.js with no shield water anywhere (master plan 1.16, 2026-12-19: "Let's go
// ahead and get rid of it. Since we got rid of the main shields."): bare rings, no collars or skirts, and
// the discs their frames and machinery, kept at the size they had for 10 t/m2 of water (an upper bound
// until the discs' own pass). Until then the discs, collars and skirts held that water: 4,464 t of a home's
// 9,433 (47%), the train 9.5 Gt. The floor's
// 3.974 t/m2 is 17.5 cm of steel deck (1.374 t) and 2.6 t of contents, which the sizes research took as
// 1 m of soil at 1.6 t/m3 plus 1 t/m2 of buildings and water (a judgement, 2026-11-13-mothership-sizes,
// section 6). Every mass is derived (D) from those scripts.
const PI = Math.PI;
const f0 = x => Math.round(x).toLocaleString('en-US'), f1 = x => x.toFixed(1), pc = x => (x * 100).toFixed(1) + '%';

const N = 10, HOMES_RING = 100595, HOMES = N * HOMES_RING, FLOOR = 2 * PI * 7765 * 1878;   // m2 a ring
const M2_HOME = FLOOR / HOMES_RING;
const RING = { hull: 40.45e6, roof: 30e6, deck: 1.374 * FLOOR, soil: 1.6 * FLOOR, contents: 1.0 * FLOOR, air: 7.66e6 }; // t
const R_FACE = 7765 + 20 + 10 + 15 + 10, DISC_WATER = 10 * PI * R_FACE ** 2, DISC_FRAME = 0.15 * DISC_WATER;           // train.js
const COLLAR = 10 * 2 * PI * (7765 + 20 + 25 + 5) * 120, SKIRT = COLLAR;
const parts = [
  // name, tonnes in the train, its class in the operator's three (structure / static / mobile) or what it really is
  ['hull (carbon)', N * RING.hull, 'structure'],
  ['roof and edge walls (glass, ribs)', N * RING.roof, 'structure'],
  ['steel deck', N * RING.deck, 'structure'],
  ['the discs\' frames and machinery (reactors, yard, docks, jump core)', 2 * DISC_FRAME, 'structure and static'],
  ['soil, 1 m deep', N * RING.soil, 'soil'],
  ['buildings, water and everything in them, 1 t/m2', N * RING.contents, 'static and mobile, on the floor'],
  ['air', N * RING.air, 'air'],
];
const total = parts.reduce((a, p) => a + p[1], 0);
const T = name => parts.find(p => p[0].startsWith(name))[1];   // a part's tonnes in the train, by its name
const WAS = 2 * DISC_WATER + (N - 1) * COLLAR + 2 * SKIRT;     // the shield water before 1.16
console.log(`--- 1. the mass a home today: a 10-ring train of ${f0(HOMES)} homes, ${f1(total / 1e9)} Gt, ${f0(total / HOMES)} t a home (${f0(M2_HOME)} m2 of floor a home) ---`);
for (const [n, t, c] of parts) console.log(`${n}: ${f0(t / HOMES)} t a home, ${pc(t / total)} (${c})`);
console.log(`(before 1.16 the discs, collars and skirts held ${f0(WAS / HOMES)} t a home of water, and the train was ${f1((total + WAS) / 1e9)} Gt, ${f0((total + WAS) / HOMES)} t a home)`);

// 2. The thirds, by mass
// Kept whole, today's train is the other two thirds, so the mobile third weighs half of it, on top.
const thirdT = total / 2, third = thirdT / HOMES;
const KWH = { steel: 2.0, carbon: 163.7 };   // kWh a kg: steel (J), carbon composite with its feedstock (C_KWH, material-rings.js)
console.log(`\n--- 2. the rule of thirds by mass ---`);
console.log(`what the train is made of, in his three: structure (hull, roof, deck, the discs' frames) ${pc((T('hull') + T('roof') + T('steel deck') + T('the discs')) / total)}, ` +
  `what sits on the floor ${pc(T('buildings') / total)}, and neither: soil and air ${pc((T('soil') + T('air')) / total)}`);
console.log(`a mobile third on top of today's train is ${f0(third)} t a home, ${f1(thirdT / 1e9)} Gt. As mobile things that is ${f0(third / 60)} main battle tanks of about 60 t a home (J); ` +
  `all the cars and trucks on Earth are about 2 Gt (D: 1.32 billion at the end of 2016, WardsAuto, at the EU's 1.4 t average of 2015, ITF), about 0.25 t a person`);
console.log(`making that third: ${f0(thirdT * 1000 * KWH.steel / 1e9)} TWh in steel, ${f0(thirdT * 1000 * KWH.carbon / 1e9)} TWh in carbon composite; a bare ring D is 6,960 TWh`);
console.log(`carried: ${pc(1 / 3 / (2 / 3))} more to charge for every jump than the other two thirds alone, and the push ${pc(1 / 3)} weaker`);

// 3. The floor: what the hull is built to carry
const ASCE_HOME = 40 * 0.04788, ASCE_HEAVY = 250 * 0.04788;   // psf to kPa (ASCE 7, as excerpted for 7-05 and 7-10)
const kpaToT = k => k * 1000 / 9.80665 / 1000;                // t/m2 at 1 g
console.log(`\n--- 3. the floor's budget, the one the hull is sized to ---`);
console.log(`a home's ${f0(M2_HOME)} m2 of floor is built to carry 2.6 t/m2 on its deck: ${f0(1.6 * M2_HOME)} t of soil and ${f0(1.0 * M2_HOME)} t of buildings, water, furniture, machines, people and parked things`);
console.log(`for scale, building codes: a home's floor ${f1(ASCE_HOME)} kPa (${kpaToT(ASCE_HOME).toFixed(2)} t/m2) of people, furniture and goods; heavy storage ${f1(ASCE_HEAVY)} kPa (${kpaToT(ASCE_HEAVY).toFixed(2)} t/m2)`);
// Every extra tonne a square metre on a ring's floor needs more hull: at ring D (T700S, 7,785 m) the hull is 10.4% of what it carries.
{ const s = 1275e6, rho = 1560, g = 9.80665, Rh = 7785, ratio = rho * g * Rh / (s - rho * g * Rh);
  console.log(`each extra tonne on ring D's floor needs ${ratio.toFixed(3)} t more hull (the hull's share of what it carries at 7,785 m in T700S, D)`);
  console.log(`a zone rated for heavy storage on top of a home's load (+${kpaToT(ASCE_HEAVY).toFixed(2)} t/m2) needs its strip of hull ${pc(kpaToT(ASCE_HEAVY) / 4.274)} thicker`); }

// 4. The still bays: mobile things kept in the discs, the hub or the bore cost no hull, only the jump and the push
console.log(`\n--- 4. mobile things kept still (discs, hub, bore): no hull, only the jump's charge and the push ---`);
for (const t of [10, 100, 1000, third]) {
  const add = t * HOMES / total;
  console.log(`${f0(t)} t a home: ${f1(t * HOMES / 1e6)} Mt for the train, ${pc(add)} more to charge for every jump and ${pc(1 - 1 / (1 + add))} less push`);
}

// 5. The thirds as shares of the fleet's output (energy and fabricator hours a leg): where section 9 put combat
console.log(`\n--- 5. the thirds as shares of the fleet's output ---`);
const YARD_TW = 0.79;   // build-pace.js: a bare ring D in a 365-day leg
for (const share of [1, 2 / 3, 1 / 3]) console.log(`the yard's share ${pc(share)}: a ring every ${f0(365 / share)} days on ${YARD_TW} TW, or ${(YARD_TW / share).toFixed(2)} TW of output for a ring a year`);
console.log(`a third of the output on mobile things is about what the United States spent on arms at the peak of the Second World War, 35.8% of its GDP in 1945 (S, CRS RS22926); the world spent 2.5% in 2024 (S, SIPRI)`);

// 6. The allotment, by where a thing sits (decided 2026-12-19, master plan question 33: "Yes, adopt it")
const FLOOR_T = 1.0, BERTH_T = 100;   // t/m2 above the soil (the sizes research, J); t a home in the still bays (J)
const shipShare = (total - T('buildings')) / HOMES;
console.log(`\n--- 6. the allotment by where a thing sits (decided 2026-12-19) ---`);
console.log(`the ship's share, set by physics from what the homes carry: ${f0(shipShare)} t a home (hull, roof, deck, the discs, soil, air)`);
console.log(`on the floor, spinning: ${FLOOR_T} t/m2 above the soil, ${f0(FLOOR_T * M2_HOME)} t a home's share of the floor, for whatever is built and kept there; the hull is sized to it`);
console.log(`in the still bays: ${BERTH_T} t a home, ${f1(BERTH_T * HOMES / 1e6)} Mt for the train, ${pc(BERTH_T * HOMES / total)} more jump charge; making it ${f0(BERTH_T * 1000 * KWH.steel / 1e3)} MWh in steel, ` +
  `${f1(BERTH_T * 1000 * KWH.carbon / 1e6)} GWh in carbon (a home's share of ring D is 69 GWh)`);
