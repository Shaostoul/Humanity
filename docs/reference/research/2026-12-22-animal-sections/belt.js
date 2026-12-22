// One pasture belt round a ring: how many animals it feeds, how they walk it, and what it gives.
// Written for ship-life-support.md section 14 (the plan); not game code. Run: node belt.js
const f = (x, d = 0) => x.toFixed(d);

// ---- The ring (data/ship/gen_rules.ron, home-grid.md section 8) ----------------------------
const blocks = 63, cellsRound = 4, cellRound = 55, cellAlong = 34, homes = 17055;
const cells = blocks * cellsRound * 2;              // one row pair, both rows
const sharedShare = 0.06;                           // cells that are shared places, not homes
const waysShare = sharedShare * 4 / 10;             // of those, stairs, ramps and shafts, which stay
const homesLost = cells * (1 - sharedShare);
const grassHa = cells * (1 - waysShare) * cellRound * cellAlong / 1e4;
console.log(`One row pair: ${cells} cells, about ${f(homesLost)} homes (${f(100 * homesLost / homes, 1)}% of the ring's), ${f(grassHa)} ha of grass once the stairs, ramps and shafts keep theirs`);

// ---- What it feeds --------------------------------------------------------------------------
const growth = 20;                                  // t of dry matter a ha a year, roots and all (12.4)
const eaten = 0.40;                                 // the share animals eat (12.4, assumed)
const feedDay = grassHa * growth * eaten * 1000 / 365;
const sheep = 440, goats = 60, cattle = 40;         // the proposed herds
const eats = { sheep: 1.6, goat: 2.1 };             // kg a day (data/livestock/care.ron)
const cattleUnitHa = 1.2;                           // a cow, her calf and a steer (12.4)
const smallDay = sheep * eats.sheep + goats * eats.goat;
const cattleDay = cattle * cattleUnitHa * growth * eaten * 1000 / 365;
console.log(`Grass to eat: ${f(feedDay)} kg a day. ${sheep} sheep and ${goats} goats eat ${f(smallDay)}, ${cattle} cows with their young ${f(cattleDay)}: ${f(100 * (smallDay + cattleDay) / feedDay)}% of it`);

// ---- The walk -------------------------------------------------------------------------------
const flocks = 3, stay = 4.5;                       // three flocks side by side, a block each
const lap = blocks / flocks * stay;
console.log(`Three flocks, a block each, ${stay} days a stop: once round in ${lap} days, so ground rests ${lap - stay} days from sheep and goats`);
console.log(`The cows, half a lap behind, take a block every ${lap / blocks} days; each block has about ${f(lap / 2 - stay)} days without any animal between the two`);
const perBlock = grassHa / blocks;
const grownBetween = perBlock * growth * 1000 / 365 * lap;
console.log(`A block (${f(perBlock, 2)} ha) grows ${f(grownBetween * eaten / 1000, 2)} t to eat in a lap; the flock takes ${f(smallDay / flocks * stay / 1000, 2)} t and the cows ${f(cattleDay * lap / blocks / 1000, 2)} t`);
console.log(`Distance walked: ${f(2 * Math.PI * 2286 / 1000, 1)} km in ${lap} days, ${f(2 * Math.PI * 2286 / lap)} m a day`);

// ---- What it gives --------------------------------------------------------------------------
const cowMilk = 18, goatMilk = 3;                   // L a day (data/creatures.csv renewable_product)
const milk = cattle * cowMilk + goats * goatMilk;
const kcalL = 630;                                  // whole cow's milk, about 61 kcal in 100 g
console.log(`Milk ${milk} L a day: ${f(milk / homes * 1000)} mL a person, ${f(milk * kcalL / 2200)} people's food energy (${f(100 * milk * kcalL / 2200 / homes, 1)}% of the ring)`);
console.log(`Milk for a glass (250 mL) each: ${f(homes * 0.25 / milk, 1)} belts like this one`);
console.log(`Wool ${f(sheep * 8 / 1000, 1)} t a year at the game's 8 kg a sheep: ${f(sheep * 8 / homes * 1000)} g a person`);

// ---- What it does to the air ---------------------------------------------------------------
const co2 = (sheep * 0.94 + goats * 0.76 + cattle * 13.8 * cattleUnitHa / 0.87) / 1000;  // young by their feed
const ch4 = (sheep * 9 + goats * 9) / 365 + cattle * 215 / 500;
console.log(`CO2 ${f(co2, 1)} t a day beside the plants' and soil's 710; methane ${f(ch4)} kg a day, ${f(39 * ch4 / 15)} ppm in ten years with none removed`);
