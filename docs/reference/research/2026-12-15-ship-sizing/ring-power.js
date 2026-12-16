// One sector ring (250 x 300 m, 496 homes): what it draws, average and all-on, by what is lit how.
// Inputs and their sources (R1 = research/R1-utilities.md, 2026-12-15):
const homes = 496, floor = 2 * Math.PI * 250 * 300;            // calc.js
const garden = 181 * homes, grass = 313 * homes;               // home-grid.md section 2
const other = floor - garden - grass;                          // roofs, paths, commons
const PPE = 2.8;                                               // umol/J, closed-loop-test.md 6.3
const cropDLI = 28, cropHours = 16;                            // decided DLI; 16 h photoperiod assumed
const lawnDLI = 11, pastureDLI = 18;                           // R1 F33 (zoysia/St Augustine 10.3-11.8), F35 (forages fine at ~16-20)
const dayLux = 397, lmW = 158, dayHours = 14;                  // R1 F31: 250 lux melanopic at 4000 K = 397 lux; F29 158 lm/W
const W = (dli, h) => ({ peak: dli * 1e6 / (h * 3600) / PPE, avg: dli * 1e6 / 86400 / PPE }); // W per m2
const crop = W(cropDLI, cropHours), lawn = W(lawnDLI, dayHours), past = W(pastureDLI, dayHours);
const day = { peak: dayLux / lmW, avg: dayLux / lmW * dayHours / 24 };
const homesAll = homes * 21.915 / 1000, homesAvg = homes * 24.942 / 24 / 1000; // MW, measured rung 2
const services = homes * 1.0 / 1000; // MW, closed-loop-test.md 6.3: air and water 0.5 kW plus industry 0.5 kW (the household 0.4 kW is inside the measured home)
const mw = (a, w) => a * w / 1e6;
function show(name, grassW) {
  const peak = homesAll + mw(garden, crop.peak) + mw(grass, grassW.peak) + mw(other, day.peak) + services;
  const avg = homesAvg + mw(garden, crop.avg) + mw(grass, grassW.avg) + mw(other, day.avg) + services;
  console.log(`${name}: all-on ${peak.toFixed(1)} MW, average ${avg.toFixed(1)} MW (${(avg * 1000 / homes).toFixed(1)} kW a person average)`);
  return { peak, avg };
}
console.log(`W/m2 peak/avg: crop ${crop.peak.toFixed(0)}/${crop.avg.toFixed(0)}, lawn ${lawn.peak.toFixed(0)}/${lawn.avg.toFixed(0)}, pasture ${past.peak.toFixed(0)}/${past.avg.toFixed(0)}, daylight ${day.peak.toFixed(2)}/${day.avg.toFixed(2)}`);
console.log(`areas km2: floor ${(floor/1e6).toFixed(3)}, gardens ${(garden/1e6).toFixed(3)}, grass ${(grass/1e6).toFixed(3)}, other ${(other/1e6).toFixed(3)}`);
console.log(`parts MW all-on: homes ${homesAll.toFixed(1)}, gardens ${mw(garden, crop.peak).toFixed(1)}, lawn ${mw(grass, lawn.peak).toFixed(1)} (pasture ${mw(grass, past.peak).toFixed(1)}), daylight ${mw(other, day.peak).toFixed(2)}, services ${services.toFixed(2)}`);
const a = show("A. grass as lawn (11 mol)", lawn);
const b = show("B. grass as pasture (18 mol)", past);
const none = { peak: day.peak, avg: day.avg };
const c = show("C. grass only at daylight level (moss or groundcover, no lawn)", none);
// everything at crop light (the old 'the sunline lights it anyway' between the stars)
const allCrop = homesAll + mw(floor, crop.peak) + services, allCropAvg = homesAvg + mw(floor, crop.avg) + services;
console.log(`D. the whole floor at crop light: all-on ${allCrop.toFixed(1)} MW, average ${allCropAvg.toFixed(1)} MW (${(allCropAvg*1000/homes).toFixed(1)} kW a person)`);
console.log(`E. near a star, sunlight piped in: all-on ${(homesAll + services).toFixed(1)} MW, average ${(homesAvg + services).toFixed(1)} MW`);
// grid: no diversity
const kva = homes * 66 / 1000;
console.log(`\nhome services: ${kva.toFixed(1)} MVA undiversified (66 kVA each); with UK ADMD 1.7 kW: ${(homes * 1.7 / 1000).toFixed(2)} MW -> ratio ${(66/1.7).toFixed(0)}x`);
console.log(`block substations of 16 homes: ${Math.ceil(homes/16)} x ${(16*66)} kVA (a 1,000-1,250 kVA unit each), about ${(Math.ceil(homes/16) * 1.056 * 7).toFixed(0)} m2 of packaged substations at 7 m2/MVA`);
console.log(`11 kV feeders at ~8 MVA (300 mm2 Al, buried) for ${a.peak.toFixed(0)} MW: ${Math.ceil(a.peak / 8)}; at 33 kV ~25 MVA: ${Math.ceil(a.peak / 25)}`);
// batteries: Megapack 2 XL 3.916 MWh, 8.8 x 1.65 m
const critical = homesAvg + services + mw(other, day.peak);
console.log(`critical load (homes average, services, daylight): ${critical.toFixed(2)} MW; 4 h of it: ${(critical*4).toFixed(1)} MWh = ${Math.ceil(critical*4/3.916)} Megapacks`);
console.log(`a day of the whole average load A: ${(a.avg*24).toFixed(0)} MWh = ${Math.ceil(a.avg*24/3.916)} Megapacks, ${(Math.ceil(a.avg*24/3.916) * 8.8 * 1.65).toFixed(0)} m2 of enclosures`);
// reactors and radiators
const radPerKW = (15 + 52) / 10.8; // closed-loop-test.md 6.4
for (const [n, p] of [["A", a.peak], ["B", b.peak], ["C", c.peak], ["D", allCrop]]) console.log(`${n}: radiators at all-on ${(p * 1000 * radPerKW / 1e6).toFixed(3)} km2`);
// data
console.log(`\ndata: XGS-PON 10 Gb/s; a 1:16 splitter a block of 16 homes = ${(10000/16).toFixed(0)} Mb/s each with all pulling; ${Math.ceil(homes/16)} PON ports = ${Math.ceil(Math.ceil(homes/16)/16)} 16-port OLT cards at 89 W`);
