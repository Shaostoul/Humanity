// capacity.js: how many people the steel ship's two rings can hold, in an emergency and for good
// (README.md beside this file). The operator, 2026-12-23: "What's the max amount of people that the drum
// could house in an emergency? How many could it sustain at peak indefinite capacity?"
//
// Run: node capacity.js. It works out what each limit allows on its own; the lowest is the answer.
// Each input says where it comes from: S a source (README, "Sources"), D derived elsewhere in the project's
// own plans and scripts, J judgement. Change one and run it again. It takes about a second.
const f = (x, d = 0) => x.toLocaleString('en-US', { minimumFractionDigits: d, maximumFractionDigits: d });
const say = require.main === module ? console.log : () => {};       // plans.js takes the sums, not the words
const pad = (x, n) => String(x).padEnd(n), h = (t) => say(`\n--- ${t} ---`), rings = 2;

// ---- The ring ----
const homes = 16577, cells = 18144, cell = 34 * 55;                    // D: ring_plots, home-grid.md 8
const R = 2286, L = 2670, floor = 2 * Math.PI * R * L;                 // D: m2 of ground
const parks = 424, commons = 212, ways = 436;                          // D: home-grid.md 10.1, less the pasture's; stairs, ramps, shafts
const hangars = 252 * 36, hangar = 55 * 55, underH = 13;               // D: one under each pair of facing homes, m2, m high
const ringAir = 2.09e9, co2KgPpm = ringAir * 1.84e-6;                  // D: m3 of air in a ring; kg of carbon dioxide for one part in a million
const green = 1320;                                                    // D: m2 of grass and trees a home, parks and commons shared out (cooling.js)

// ---- A person ----
const kcalFull = 2600, kcalRation = 2100;                              // D: the plan's day; S: the UN's planning ration in an emergency (E1, E2)
const co2 = (kcal) => 1.085 * kcal / (12778 / 4.184);                  // S: NASA's 1.085 kg a day at 12,778 kJ (E3), scaled by food
const o2 = (kcal) => 0.895 * kcal / (12778 / 4.184);                   // S: and 0.895 kg of oxygen
const store = 365.25 * kcalFull;                                       // D: a year of dry food at each home (2026-12-15-one-person-needs section 6)
const garden = 3170;                                                   // D: kcal a day from the crops in a home's four greenhouses, an upper bound; its front garden's beds are left out (home_cell.ron's loop note)
const scrubKwh = 4.35, scrubbers = 19000;                              // D: kWh a kg; kg a day a ring (ship-life-support.md 12)

h('the ring');
say(`${f(homes)} homes a ring, ${f(homes * rings)} on the ship; ${f(floor / 1e6, 2)} km2 of ground a ring; ${f(hangars)} hangars under it, ${f(hangars * hangar / 1e6, 1)} km2`);

// ---- 1. An emergency: the ship works, and people come aboard ----
h('an emergency, the ship working: what each limit allows, people on the ship');
const campHalls = hangars * hangar * rings / 45, lawns = homes * green * rings / 45;   // S: 45 m2 a person, all in (E4 to E6)
const most = homes * rings * 50, onGrass = (most - campHalls) / lawns;   // S: a toilet for 50 in the first days (E4): the homes' own set how many
say(`45 m2 a person with streets, washing, stores and clinics: ${f(campHalls)} in the hangars, ${f(lawns)} on the grass, ${f(campHalls + lawns)} with no house or garden bed touched`);
say(`beds only, 3.7 m2 each (E7), in the hangars: ${f(hangars * hangar * rings / 3.716)}: the beds are never the limit`);
for (const [n, who] of [[50, 'the first days (E4)'], [20, 'from two weeks on (E5, E7)']]) say(`the homes' own toilets, one for ${n} people, ${who}: ${f(homes * rings * n)}`);
const feeds = (days, kcal = kcalRation) => rings * homes * (store / days + garden) / kcal;   // everyone aboard, eating the same ration
say(`food, a year a home shared out at ${f(kcalRation)} kcal, and what the gardens give: ` + [7, 9, 14, 30, 60, 90, 120, 180, 365].map((d) => `${d} days ${f(feeds(d))}`).join('; '));
let last = 1; while (feeds(last + 0.1) > most) last += 0.1; say(`so ${f(most)} people, what the toilets serve at one for 50, eat for ${f(last, 1)} days; ${f(onGrass * 100)}% of the grass is camp`);
let foodDay = 14; while (feeds(foodDay) > homes * rings * 20) foodDay += 0.1; say(`at one toilet for 20 the homes' own serve ${f(homes * rings * 20)}, fewer than the food does until day ${f(foodDay)}: more people than that for two weeks need field toilets`);

// The air. cooling.js's ring of plants, with more people breathing: their food comes from the stores, so all
// the carbon they breathe out is new to the air. More of it makes the plants grow faster, and rot gives that back later.
function air(people, days, scrub = scrubbers, camped = 0) {             // camped: the share of the grass under the camp, taken to stop growing
  const law = (c) => Math.max(0, Math.min(1, (1 + 0.476 * Math.log(c / 330)) / (1 + 0.476 * Math.log(1100 / 330))));
  const tau = 4.33, rotDays = 15 * 365, breath = 0.78 + 0.34, dt = 1 / 96, extra = Math.max(0, people / homes - 1) * co2(kcalRation);
  const kinds = [[green * 0.0244, 400, 0.625], [145.5 * 0.0565, 1100, 0.5], [77.4 * 0.0565, 1100, 0.5]];   // D: grass and trees, beds, greenhouses
  const rate = (k, c) => k[0] * law(c) / law(k[1]), fresh = kinds.map((k) => rate(k, 400) * tau), out = [];
  let c = 400, rot = (kinds.reduce((a, k) => a + rate(k, 400) * (1 - k[2]), 0) - breath) * rotDays, mean = 0;
  for (let i = 0; i < (40 + days) * 96; i++) {
    const t = i * dt, day = t % 1 >= 0.25 && t % 1 < 19 / 24 ? 24 / 13 : 0, back = rot * (1 - Math.exp(-dt / rotDays));
    rot -= back + breath * dt; let d = breath * dt + back + (t >= 40 ? extra * dt : 0);
    kinds.forEach((k, j) => { const took = rate(k, c) * (j === 0 && t >= 40 ? 1 - camped : 1) * dt * day, used = fresh[j] * (1 - Math.exp(-dt / tau)); fresh[j] += took - used; d += used * k[2] - took; rot += used * (1 - k[2]); });
    if (c > 1000) d -= Math.min(scrub * c / 2636, scrub * 4) / homes * dt;
    c += d / (co2KgPpm / homes); mean += c / 96; if ((i + 1) % 96 === 0) { out.push(mean); mean = 0; }
  }
  return out.slice(39);                                                // the first is the last ordinary day
}
const half = most / 2, breathT = half * co2(kcalRation) / 1000, ppmDay = breathT * 1000 / co2KgPpm;
say(`\nthe air, ${f(half)} in each ring: each breathes out ${f(co2(kcalRation), 2)} kg a day, ${f(breathT)} t together, ${f(ppmDay)} ppm a day if nothing took it up`);
const a = air(half, 30, scrubbers, onGrass), at = (line, run) => { const d = run.findIndex((x) => x > line); return d < 0 ? 'never' : `day ${d}`; };
say(`with the plants, less what the camp covers, and the planned scrubbers: after 3, 7, 9, 14, 21 days ${[3, 7, 9, 14, 21].map((d) => f(a[d])).join(', ')} ppm; past 1,000 on ${at(1000, a)}, NASA's 3,300 ${at(3300, a)}, headaches at 3,700 ${at(3700, a)}`);
for (const d of [30, 90, 120]) { const n = feeds(d) / 2, r = air(n, d); say(`  the ${f(n * 2)} its food keeps for ${d} days: ${f(r[d])} ppm on the last of them, ${f(Math.max(...r))} at most`); }
say(`taking it all out: ${f(breathT / 19)} times the plan's scrubbers, ${f(breathT * 1000 * scrubKwh / 24 / 1000)} MW a ring of the 10,268 its reactors make`);
say(`oxygen: ${f(half * o2(kcalRation) / 1000)} t a day of the ${f(ringAir * 0.2095 * 1.33 / 1e3)} t in a ring's air: ${f(half * o2(kcalRation) / (ringAir * 0.2095 * 1.33) * 100 * last, 1)}% of it in those days`);
say(`water: 20 litres each (E5) is ${f(half * 0.02)} t a day a ring; its condensers already return about ${f(homes * 3.5)}`);
say(`heat: ${f(half * 126 * kcalRation / kcalFull / 1e6)} MW a ring, beside the ordinary day's 91 and the lamps' 8,116`);

// ---- 2. A new harvest ----
h('until the lawns bear food');
const bridge = 120, kept = feeds(bridge);                              // J: 90 days for a field's potatoes, 100 for soybeans (survival-garden.md), and a month to dig and sow
say(`${bridge} days on the stores: ${f(kept)} people aboard, ${f(kept - homes * rings)} of them taken in`);

// ---- 3. The air is lost ----
h('the air is lost: the refuge at the foot of every home\'s lift');
const room = 25, canisters = 13.8, bottle = 10, clear = 3.5 * 2.6;     // D: data/ship/refuge.ron, home_pod.ron: m3; kg of carbon dioxide; kg of oxygen; m2
const lasts = (n) => { const kc = 2200, c = (canisters + room * 0.03 * 1.84) / (n * co2(kc)), o = (bottle + room * 0.025 * 1.33) / (n * o2(kc)); return [c, o]; };   // to 3% carbon dioxide (ship-life-support.md 13.4); oxygen from 21% to 18.5% (E8)
for (const n of [1, 2, 3, 4, 6, 10]) { const [c, o] = lasts(n); say(`${pad(n + ' to a refuge', 15)}${pad(f(n * homes * rings), 9)}people: ${f(Math.min(c, o), 1)} days (canisters ${f(c, 1)}, oxygen ${f(o, 1)}), ${f(clear / n, 1)} m2 each; the mining rule asks 1.4 m2 and 4 days (E8)`); }

// ---- 4. For good ----
h('for good: what grows aboard feeds everyone');
const day = (m2, kcal) => m2 * kcalFull / kcal, leaner = 0.69;            // to the plan's day; D: what is left of NASA's yields in the ring's own air, 400 ppm, not the 1,100 they were grown in (data/life_support.ron)
const share = 0.8, plot = cell * share;                                // J: of a plot that can be beds, the rest home, paths and water
const diets = [                                                        // m2 of beds a person at 2,600 kcal
  ["Ecology Action's book, soil beds", day(372, 2400)],                  // S: E9: 372 m2; its page gives no calories, so its staff's 2,400 is taken
  ['Biosphere 2, measured', day(250 / 0.8, 2200)],                       // S: E10: 250 m2 grew 80% of a diet of 2,200
  ["Ecology Action's staff, 2019, soil beds", day(232, 2400)],           // S: E9: 232 m2 with its paths at 2,400: a gardener's best, not yet shown for a whole diet over years
  ["water-fed greenhouses, NASA's yields in the ring's own air", 157.9 / leaner],   // D: 94 m2 of leaf with wide paths (survival-garden.md)
  ["the same, shut and kept at 1,100 ppm", 157.9],
];
say(`as the crops stand: ${f(garden)} kcal a home, for ${f(kcalFull)} a day each: ${f(homes * rings * garden / kcalFull)} people, ${f(homes * rings * (garden / kcalFull - 1))} more than the homes`);
const parkM2 = (parks + commons) * cell;
for (const [name, m2] of diets) {
  const n = plot / m2, p = n * homes, [c, o] = lasts(n);
  say(`${pad(name, 60)}${f(m2)} m2 each, ${f(n, 1)} to a plot: ${pad(f(p * rings), 8)}people; parks ${f(parkM2 / p, 1)} m2 each; refuge ${f(Math.min(c, o), 1)} days; backup scrubbing ${f(p * (co2(kcalFull) + 0.34 / n) / 1000)} t a day a ring`);
}
say(`other limits: the refuges for the mining rule's 4 days, four to a home: ${f(homes * rings * 4)}; the planning rule of 10 m2 of open ground each (master plan 3.13), from parks and commons: ${f(parkM2 / 10 * rings)}`);

// Farming the underside too, by lamp, in farms shut off and kept at 1,100 ppm.
const hull = 38.7e6, perKw = 48.0e6 / 10268e3;                         // D: m2 of hull a ring; m2 to shed one kW used at room warmth and its reactor's waste (cooling.js)
const daylight = 4396, usual = 91;                                     // D: MW, the ground's daylight over a day; the ordinary day
const foodKw = 10.8 - 9.4 + 94 * 28 / 2.8 / 86.4;                      // D: kW a person: closed-loop-test.md 6.3 with its 50 m2 of leaf made the garden's 94, at 28 mol of light a day and 2.8 umol a joule
const spare = hull / perKw / 1000 - daylight - usual, extra = spare * 1000 / foodKw;
say(`by lamp below: the hull can shed ${f(hull / perKw / 1000)} MW a ring, the ground's light and the ordinary day are ${f(daylight + usual)}; the other ${f(spare)} would light food for ${f(extra)} more a ring at ${f(foodKw, 1)} kW each`);
say(`its beds with their paths: ${f(extra * 122.2 / 1e6, 1)} km2 of the underside's ${f(2 * Math.PI * 2304 * L / 1e6, 1)}, lit at night while the ground is dark; ship and all ${f((plot / diets[3][1] * homes + extra) * rings)}, with the hull at its limit all day and nothing spare`);

// ---- 5. One ring takes in the other: what to keep ready ----
h('one ring takes in the other');
const unit = 500, units = Math.ceil(homes / unit);                     // J: people to a shelter hall
const bed = 3.716, seat = 1.4;                                         // S: 40 square feet (E7); m2 a seat (home-grid.md 11.3, S27)
const parts = { beds: unit * bed, tables: unit / 2 * seat, washing: 160, aid: 94, stores: 66, road: 55 * 7.32 };   // J: washing for 25 toilets, 25 basins and 12 showers; first aid 10 beds of 10 m2; D: the hall's road, kept clear
const used = Object.values(parts).reduce((x, y) => x + y, 0);
say(`${units} halls of ${unit} a ring; in one hangar of ${f(hangar)} m2: ${Object.entries(parts).map(([k, v]) => `${k} ${f(v)}`).join(', ')}: ${f(used)}, ${f(hangar - used)} over for the ways between`);
say(`toilets one for 20: ${unit / 20}; showers one for 48: ${Math.ceil(unit / 48)}; basins one for 20: ${unit / 20} (E7)`);
const kg = unit * co2(kcalRation), flow = kg / 1.84 / (600e-6) / 86400;
say(`fresh air to stay at 1,000 ppm with the ring at 400: ${f(flow, 1)} m3 a second, ${f(flow / unit * 1000, 1)} litres each; with none, ${f(kg / 1.84 / (hangar * underH) * 1e6)} ppm a day more`);
const both = homes * 2;
say(`food for everyone in one ring, on its own stores and gardens at the full ${f(kcalFull)} kcal: ${f(homes * store / (both * kcalFull - homes * garden))} days`);
say(`its scrubbers: ${f(both * co2(kcalFull) / 1000)} t a day breathed out, 19 planned; the air after 30, 120, 240 days: ${[30, 120, 240].map((d) => f(air(both, 240)[d])).join(', ')} ppm`);

module.exports = { feeds, most, homes, rings, foodDay };
