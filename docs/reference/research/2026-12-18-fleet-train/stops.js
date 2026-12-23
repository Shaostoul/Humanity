// stops.js: the stops between two stars, now that the ship crosses in several hops
// (master plan 1.23, 2026-12-22).
//
// The operator, 2026-12-22: "They wouldn't make the full jump in one go. It'd be some arbitrary
// distance so that we have stops between stars for gathering material and a recharge time for the
// jump."
//
// Run: node stops.js. Every figure is derived from the inputs below; each input says where it
// comes from (S sourced, D derived elsewhere in this research or the master plan, J judgement).

// ---- The leg ----
const legLy = 4.2;            // D: neighbouring stars are this far apart on average (build-pace.js)
const hopLy = [0.5, 1, 2];    // J: the hop's length; 1 light-year is the starting reach

// ---- What drifts between the stars ----
const perAu3 = [0.1, 0.2];    // S: objects like 1I/'Oumuamua a cubic AU (game-setting-and-intro.md 3.2)
const reachAu = 3;            // J: a drone's jump reach to start (drone-mining.md section 2)
const bodyM = 200;            // J: a typical body's width, "a few hundred metres across"
const bodyDensity = 1000;     // J: kg/m3, about water ice

// ---- The ship and its jump ----
const shipT = 0.89e9;         // D: the steel ship as the generator makes it, t (master plan 1.14)
const trainT = 5.0e9;         // D: a ten-ring train, t (1.16)
const c = 0.354;              // J: kWh a tonne a light-year (README section 7)
const reactorsGW = 20;        // J: the plant that section 7 charges the jump with
const ringT = 348e6;          // D: one more steel ring, t (1.14)

// ---- Its lamps, on whenever there is no star ----
const cropLampGW = 10.6;      // D: lamps for crop light on the whole of ring D's floor (3.22.9)
const ringDFloor = 2 * Math.PI * 7765 * 1878;
const steelFloor = 2 * (2 * Math.PI * 2286 * 2670);
const lampsGW = cropLampGW * steelFloor / ringDFloor;

const f = (x, d = 0) => x.toLocaleString('en-US', { minimumFractionDigits: d, maximumFractionDigits: d });

console.log('--- hops and stops ---');
for (const h of hopLy) {
  const hops = Math.ceil(legLy / h);
  console.log(`a ${h} light-year hop: ${hops} hops between neighbouring stars, ${hops - 1} stops between them`);
}

console.log('\n--- the recharge for a 1 light-year hop, distance term only ---');
for (const [name, t] of [['the steel ship', shipT], ['a ten-ring train', trainT]]) {
  const gwh = t * c / 1e6;
  console.log(`${name}: ${f(gwh)} GWh; ${f(gwh / reactorsGW)} h with all of ${reactorsGW} GW, ` +
    `${f(gwh / (reactorsGW / 2) / 24, 1)} days with half of it`);
}
console.log(`the steel ship's lamps at crop light on every floor: ${f(lampsGW, 1)} GW; with them on, ` +
  `${reactorsGW} GW leaves ${f(reactorsGW - lampsGW, 1)} GW and the recharge takes ${f(shipT * c / 1e6 / (reactorsGW - lampsGW))} h`);

console.log('\n--- what is in reach at one stop ---');
const vol = 4 / 3 * Math.PI * reachAu ** 3;
const bodyMt = Math.PI / 6 * bodyM ** 3 * bodyDensity / 1e9;
const near = perAu3.map((n) => 0.554 * n ** (-1 / 3));
const count = perAu3.map((n) => n * vol);
console.log(`the nearest body: ${near.map((x) => f(x, 2)).join(' to ')} AU away on average`);
console.log(`inside ${reachAu} AU (${f(vol)} cubic AU): ${count.map((x) => f(x)).join(' to ')} bodies, about ${f(bodyMt, 1)} Mt each, ` +
  `${count.map((x) => f(x * bodyMt)).join(' to ')} Mt in all`);
const stops = Math.ceil(legLy / 1) - 1;
console.log(`a leg's ${stops} stops: ${count.map((x) => f(stops * x * bodyMt)).join(' to ')} Mt, against ${f(ringT / 1e6)} Mt for one more steel ring`);
console.log(`one such body is ${f(bodyMt * 1e9 / (2 * 17055))} kg for each of the steel ship's ${f(2 * 17055)} homes`);
