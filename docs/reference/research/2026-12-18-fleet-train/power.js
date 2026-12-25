// power.js: how many reactors the steel ship needs, and whether their weight, room, fuel and heat
// fit it (master plan 1.24, 2026-12-22). The rule is the operator's of 2026-12-15 (1.8): "one per
// 500 homesteads", and "every home could be operating at 100% with all machines running".
//
// Run: node power.js. Every figure is derived from the inputs below; each input says where it
// comes from (S sourced, D derived elsewhere in this research, the master plan or the game's own
// files, J judgement).

const { air } = require('./ship-data.js');

// ---- The ship (master plan 1.14, as the generator makes it) ----
const homes = 16577;               // D: homes a ring (17,055 until the pasture belt, 2026-12-23)
const pasture = 927520;            // D: m2 of the herds' grass a ring (data/ship/animal_sections.ron, by the ship generator)
const rings = 2;
const ringR = 2286, hullR = 2306, ringL = 2670;  // D: m
const shipT = 0.89e9;              // D: t
const floor = 2 * Math.PI * ringR * ringL;       // m2 a ring
const skin = 2 * Math.PI * hullR * ringL;        // m2 a ring, the hull's outside, which faces space

// ---- The reactor (data/ship_power.ron, the KLT-40S) ----
const netMW = 30, heatMW = 150;    // S: IAEA status report (data/closed_loop/sources.ron, klt40s-iaea)
const pairT = 3743;                // S: OKBM's table, two reactors in their containment, t (README, Sources)
const pairM3 = 12 * 17.2 * 12;     // S: the same table, m3
const homesAReactor = 500;         // decided 2026-12-15 (master plan 1.8)

// ---- What is switched on ----
const homeAll = 33.3;              // D: kW, every machine on the homestead at once, as the game adds them up (data/machines/home_cell.ron;
                                   // the_ships_reactors_carry_every_home_at_full_power_and_a_floor_in_daylight prints it)
const homeAvg = 1.0;               // D: kW over a day (minimum-home.md, measured)
const grass = air('grass_and_trees', 'm2_per_home'), outBeds = air('garden_beds', 'm2_per_home');   // D: m2 a home (data/ship/air.ron)
const water = (grass + outBeds + pasture / homes) * 2.34;   // D: litres a home a day the ring's plants breathe out (data/ship/air.ron)
const whLitre = 27;                // D: to take a litre back out of the air (closed-loop-test.md 6.3)
const lightH = 13;                 // D: hours of day (data/ship/sunline.ron)
const condAvg = water * whLitre / 24 / 1000, condDay = water * whLitre / lightH / 1000;  // kW a home
const scrub = 3400 / homes;        // D: kW a home (ship-life-support.md 12.5)
const works = 0.5;                 // J: kW a person, workshops and repair (closed-loop-test.md 6.3)
const shipKW = condDay + scrub + works;

// ---- Light, when there is no star ----
const umol = 32000 / 54;           // D: umol/m2/s of the sunline's day (data/ship/sunline.ron)
const lampW = umol / 2.8;          // S: 2.8 umol a joule, the fixtures of closed-loop-test.md 6.3
const garden = outBeds + 124;  // D: m2 a home of beds: in the garden (data/ship/air.ron) and under glass (62 beds of
                                   // 2 x 1 m, data/homes/gardens/under_glass_*.ron; corrected 2026-12-23 from air.ron's 77.4, which is no floor area)
const peopleW = 2.5;               // D: W/m2 of lamp for people to see and wake by (master plan 3.18.1)

// ---- Heat (closed-loop-test.md 6.4): one side of a skin at 290 K and at 300 K, emissivity 0.9 ----
const s = 5.670374e-8, side290 = 0.9 * s * 290 ** 4, side300 = 0.9 * s * 300 ** 4;
const skinFor = (elecMW, sunMW, eff) => ((elecMW + sunMW) * 1e6 / side290 + elecMW * (1 / eff - 1) * 1e6 / side300) / 1e6;
const eff = netMW / heatMW;

const f = (x, d = 0) => x.toLocaleString('en-US', { minimumFractionDigits: d, maximumFractionDigits: d });

console.log('--- one ring, with a star to light it ---');
const need = homes * (homeAll + shipKW) / 1000;
const n = Math.max(Math.ceil(homes / homesAReactor), Math.ceil(need / netMW) + 1);
const usual = homes * (homeAvg + condAvg + works) / 1000;
console.log(`the ship's own machines: ${f(shipKW, 1)} kW a home by day (drying the air ${f(condDay, 1)}, scrubbers ${f(scrub, 1)}, works ${f(works, 1)})`);
console.log(`for cooling.js and lamps.js, MW a ring: ${f(usual, 2)} on an ordinary day, ${f(homes * (homeAvg + shipKW) / 1000, 1)} by day, ${f(homes * condDay / 1000, 1)} of it drying the air`);
console.log(`everything on: ${f(need)} MW, ${Math.ceil(need / netMW)} reactors; on an ordinary day ${f(usual)} MW`);
console.log(`one for every ${homesAReactor} homes: ${n} reactors, ${f(n * netMW)} MW; the ship ${rings * n}, ${f(rings * n * netMW)} MW`);

console.log('\n--- do they fit ---');
const N = rings * n;
console.log(`weight: ${f(N / 2 * pairT)} t, ${f(N / 2 * pairT / shipT * 100, 3)}% of the ship; ${f(N / 2 * pairT / (rings * homes), 1)} t a home`);
console.log(`room: ${f(pairM3 / 2)} m3 each; ${f(n * 2000)} m2 a ring with their turbines (space_program.toml's 4,000 m2 a pair), ${f(n * 2000 / floor * 100, 2)}% of its underside`);
const fuel = (mw) => mw / eff * 365.25 * 1.05 / 1000;   // kg fissioned a year (S: 1.05 g a megawatt-day, U-235)
console.log(`fuel split: ${f(fuel(rings * usual))} kg a year on ordinary days`);
const sunMW = floor * umol * 0.217 / 1e6 * lightH / 24; // S: 0.217 J a umol (Bugbee and Salisbury 1988); visible light only
console.log(`skin a ring has: ${f(skin / 1e6, 1)} km2. Needs, star-lit with every reactor flat out: ${f(skinFor(n * netMW, sunMW * 2, eff), 1)} km2 ` +
  `(the light ${f(sunMW / 1000, 1)} GW, doubled for the infrared and what the glass loses)`);

console.log('\n--- a stop between the stars: lamps instead of a star, one ring ---');
const all = floor * lampW / 1e6, beds = homes * garden * lampW / 1e6, dim = (floor - homes * garden) * peopleW / 1e6;
const dimDry = condDay * (1 - outBeds / (grass + pasture / homes + outBeds));   // kW a home of drying saved: only lit plants breathe out water
const day = beds + dim + homes * (homeAvg + shipKW - dimDry) / 1000;
console.log(`the sunline as the game draws it, by lamps: ${f(all)} MW by day, ${f(all * lightH / 24)} MW on average, ${Math.ceil(all / netMW)} more reactors`);
console.log(`  skin it needs: ${f(skinFor(all * lightH / 24 + usual, 0, eff), 1)} km2 of ${f(skin / 1e6, 1)}; with a 29% reactor (RITM-200N) ${f(skinFor(all * lightH / 24 + usual, 0, 0.29), 1)}`);
console.log(`gardens and greenhouses at full light, the rest bright enough to see and wake by: ${f(beds)} + ${f(dim)} MW; with the ship's machines and ordinary homes ${f(day)} of ${f(n * netMW)} MW`);
console.log(`  skin it needs: ${f(skinFor(day * lightH / 24 + usual * (1 - lightH / 24), 0, eff), 1)} km2`);

console.log('\n--- what is left for the jump ---');
const hopGWh = shipT * 0.354 / 1e6;
const night = rings * (n * netMW - homes * (homeAvg + scrub + works) / 1000) * (24 - lightH) / 1000;
console.log(`a 1 light-year hop: ${f(hopGWh)} GWh; the rings' reactors give ${f(night, 1)} GWh a night`);
const discSkin = Math.PI * 2350 ** 2 / 1e6;
for (const k of [0, 30, 60]) {
  const own = k * netMW * 24 / 1000;
  console.log(`${k} reactors on the disc: ${f(hopGWh / (night + own), 1)} days a stop; their heat takes ${f(k * netMW * 4 * 1e6 / side300 / 1e6, 1)} km2, one face of the disc is ${f(discSkin, 1)}` +
    (k ? `; the disc alone (0.026 Gt) is ready in ${f(0.026e9 * 0.354 / 1e6 / (k * netMW / 1000))} h` : ''));
}

console.log('\n--- a week a stop (decided 2026-12-22), for a ship of any length ---');
const ringT = (shipT - 0.026e9) / rings, week = 7;                  // t a ring, the disc left out; days
const aRing = (ringT * 0.354 / 1e6 / week - night / rings) / 24 * 1000 / netMW;
console.log(`a ring adds ${f(ringT * 0.354 / 1e6)} GWh to a hop and gives ${f(night / rings * week)} GWh of it in a week's nights; the rest takes ${f(aRing, 1)} reactors`);
const faceHolds = Math.floor(discSkin / (netMW * 4 * 1e6 / side300 / 1e6));
console.log(`one face of the disc sheds the heat of ${faceHolds}, enough for ${Math.floor(faceHolds / Math.ceil(aRing))} rings`);
const spare = skin / 1e6 - skinFor(n * netMW, sunMW * 2, eff);
console.log(`in the rings instead: ${f(Math.ceil(aRing) * netMW * 4 * 1e6 / side300 / 1e6, 1)} km2 a ring, where ${f(spare, 1)} is free near a star and ${f(skin / 1e6 - skinFor(day * lightH / 24 + usual * (1 - lightH / 24), 0, eff), 1)} at a stop`);

console.log('\n--- the yard (data/ship/yard.ron) ---');
const yardGW = 348e6 * 1440 / (365.25 * 24) / 1e6;
console.log(`348 million t at 1,440 kWh a tonne in a year: ${f(yardGW, 1)} GW`);
console.log(`by these reactors: ${f(yardGW * 1000 / netMW)} of them, ${f(yardGW * 1000 / netMW / 2 * pairT / 1e6, 1)} Mt, their heat ${f(yardGW * 4e9 / side300 / 1e6)} km2 of skin, against ${f(rings * skin / 1e6)} on both rings`);
console.log(`by sunlight at 1 AU, a quarter of it turned to work: a mirror ${f(Math.sqrt(yardGW * 1e9 / (1361 * 0.25) / Math.PI) / 1000, 1)} km in radius`);
