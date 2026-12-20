// open-end.js: one disc a train, and what its open end can face (master plan 1.19, 2026-12-20).
//
// The operator, 2026-12-20: "Also, let's only have one disc. That way one side of the ship is
// always open with a place to see stars or the planet. Like Earth orbit it'd be cool to have the
// open side facing the planet. Or the sun."
//
// Run: node open-end.js. Every figure is derived from the inputs below; each input says where it
// comes from (S sourced, D derived elsewhere in this research or the master plan, J judgement).

const g = 9.80665;

// ---- The steel ship (master plan 1.14, 1.16, 1.18) ----
const R = 2286;            // D: ring radius, m (1.14)
const v = 151;             // D: rim speed, m/s (1.14: 1 g at R)
const ringLen = 2670;      // D: ring length, m (1.14)
const gap = 80;            // D: open gap between rings, m (1.16)
const wallH = 66;          // D: a ring's edge wall above its floor, m (3.21.1, the band roof)
const ringMass = 0.35e12;  // D: one bare steel ring, kg (1.16: rings 0.70 Gt for two)
const shipMass = 0.72e12;  // D: the steel ship with one disc, kg (1.18)
const omega = v / R;       // spin, rad/s
const spinPeriod = 2 * Math.PI / omega;

// ---- The spine (master plan 3.22.4 and 3.22.5) ----
const spineR = 150;        // D: spine tube radius, m
const spineT = 0.025;      // D: wall, m, sized for a 30-day spin-up: 3.60e11 N m of torsion
const spinUpTorque = 3.60e11;
const rhoCarbon = 1600;    // S: carbon fibre composite, kg/m3 (typical CFRP 1,550 to 1,600)
// The stress the spin-up sizing works the wall to (torsion, thin tube: T / (2 pi r^2 t)); the
// bending capacity below is taken at the same stress, a judgement that keeps the same margin.
const designStress = spinUpTorque / (2 * Math.PI * spineR ** 2 * spineT);
const bendCapacity = (t) => designStress * Math.PI * spineR ** 2 * t;  // thin tube: M = s pi r^2 t
const spineLenLoaded = 2 * ringLen + gap;   // D: the couple runs between the pair's far bearings

// One ring's angular momentum, its mass taken at the rim (an upper bound: the spokes and roof sit
// inside it; within a few percent, since the floor, soil and hull are most of a ring's mass).
const L = ringMass * R * v;

console.log('=== The steel ship ===');
console.log(`spin ${omega.toFixed(4)} rad/s, one turn in ${spinPeriod.toFixed(0)} s`);
console.log(`one ring's angular momentum ${L.toExponential(3)} kg m2/s`);
console.log(`spine wall works to ${(designStress / 1e6).toFixed(0)} MPa at its spin-up; bending capacity at 25 mm ${bendCapacity(spineT).toExponential(2)} N m`);

// ---- 1. What the open end shows from a ring's floor ----
// A person on the floor at radius R, a distance d from the open end. The aperture is the circle of
// radius R at the end. Straight ahead along the floor is the vanishing point (the axis direction,
// elevation 0); the aperture's far rim is at elevation atan(2R / d). The ring's own end wall hides
// everything below atan(wallH / d).
console.log('\n=== 1. The view out of the open end ===');
for (const [where, d] of [['middle of the bow ring', ringLen / 2], ['far end of the bow ring', ringLen], ['middle of the stern ring', ringLen * 1.5 + gap]]) {
  const top = Math.atan(2 * R / d) * 180 / Math.PI;
  const bottom = Math.atan(wallH / d) * 180 / Math.PI;
  console.log(`${where} (${d.toFixed(0)} m from the open end): open sky from ${bottom.toFixed(1)} to ${top.toFixed(0)} degrees up`);
}
console.log('Anything on the axis (the star when the axis points at it) sits at 0 degrees: just under the end wall.');

// ---- 2. Facing the star: the train turns once a year at 1 AU ----
const year = 365.25 * 86400;
const omegaStar = 2 * Math.PI / year;
console.log('\n=== 2. Facing the star ===');
console.log(`turning once a year: each ring's couple ${(L * omegaStar).toExponential(2)} N m, ${(100 * L * omegaStar / bendCapacity(spineT)).toFixed(1)}% of the 25 mm spine's`);

// The collector for the crops (3.22.9: 39 km2 a ring at 1 AU) and where it would sit in the view.
const collectorA = 2 * 39e6;               // D: two rings, m2
const collectorR = Math.sqrt(collectorA / Math.PI);
console.log(`the steel ship's collector: ${(collectorA / 1e6).toFixed(0)} km2, ${(collectorR / 1000).toFixed(1)} km in radius`);
for (const ahead of [10e3, 20e3, 40e3]) {
  // seen from the middle of the bow ring: centre on the axis at distance D, offset R sideways
  const D = ahead + ringLen / 2;
  const lo = Math.atan((R - collectorR) / D) * 180 / Math.PI;
  const hi = Math.atan((R + collectorR) / D) * 180 / Math.PI;
  console.log(`  on the axis ${ahead / 1000} km ahead of the bow: it fills the view from the end wall to ${hi.toFixed(0)} degrees up${lo < 0 ? "" : " (from " + lo.toFixed(0) + ")"}`);
}

// Beside the bow instead, with a turning mirror on the bow mast sending a narrow beam down the axis.
// The beam: an annulus round the spine, outer radius rb; its concentration over the collector.
const sunAtEdge = 1 / Math.sin(0.2666 * Math.PI / 180) ** 2;   // S: the Sun's angular radius 0.2666 deg; the 3D limit of concentration
for (const rb of [300, 600, 1000]) {
  const beamA = Math.PI * (rb ** 2 - spineR ** 2);
  const conc = collectorA / beamA;
  // The mast mirror at the bow end, seen from the middle of the bow ring: centre at elevation
  // atan(R / d), angular width about 2 rb / distance.
  const d = ringLen / 2 + gap;            // J: the mast mirror a gap's width beyond the bow ring
  const elev = Math.atan(R / d) * 180 / Math.PI;
  const width = 2 * Math.atan(rb / Math.hypot(R, d)) * 180 / Math.PI;
  console.log(`  a beam ${rb} m in radius: ${conc.toFixed(0)} suns (limit ${sunAtEdge.toFixed(0)}); the mast's mirror shows ${elev.toFixed(0)} degrees up, ${width.toFixed(0)} degrees across`);
}
// The light pressure on the collector, which its tether to the mast holds.
const solarP = 1361 / 299792458;           // S: solar constant 1,361 W/m2 over c
console.log(`  the sunlight's push on the film: about ${(2 * solarP * collectorA * Math.cos(Math.PI / 4) ** 2).toFixed(0)} N at 45 degrees (a tether holds it)`);

// ---- 3. Facing a planet: the train turns once an orbit ----
const muEarth = 3.986004e14;               // S: Earth's GM, m3/s2
const rEarth = 6.371e6;                    // S: Earth's mean radius, m
const moonDeg = 0.52;                      // S: the full Moon from Earth, about 0.52 degrees
const orbitR = (T) => Math.cbrt(muEarth * T ** 2 / (4 * Math.PI ** 2));
const periodFor = (Om) => 2 * Math.PI / Om;
console.log('\n=== 3. Facing a planet (Earth) ===');
const cases = [];
// (a) the spine as sized
const OmMax = bendCapacity(spineT) / L;
cases.push(['the spine as sized (25 mm)', periodFor(OmMax), spineT]);
// (b) a one-day orbit; (c) a low orbit of about 92 minutes
for (const [name, T] of [['a one-day orbit', 86164], ['a low orbit (ISS-like)', 92.7 * 60]]) {
  const Om = 2 * Math.PI / T;
  cases.push([name, T, L * Om / (designStress * Math.PI * spineR ** 2)]);
}
for (const [name, T, t] of cases) {
  const Om = 2 * Math.PI / T;
  const r = orbitR(T);
  const ang = 2 * Math.asin(Math.min(1, rEarth / r)) * 180 / Math.PI;
  const extra = Math.max(0, 2 * Math.PI * spineR * (t - spineT) * spineLenLoaded * rhoCarbon);
  const sway = 2 * v * Om;                  // the Coriolis push on the rim as the ring turns
  const tilt = Math.atan(sway / g) * 180 / Math.PI;
  const bearing = L * Om / ringLen;         // J: the couple taken out at the ring's two ends
  console.log(`${name}: period ${(T / 86400).toFixed(2)} days, ${(r / 1000).toFixed(0)} km from Earth's centre, Earth ${ang.toFixed(1)} degrees across (${(ang / moonDeg).toFixed(1)} full Moons)`);
  console.log(`   spine wall ${t < 1 ? (t * 1000).toFixed(0) + ' mm' : t.toFixed(1) + ' m'}, ${(extra / 1e9).toFixed(1)} Mt more carbon (${(100 * extra / shipMass).toFixed(1)}% of the ship); each bearing ${(bearing / g / 1000).toFixed(0)} t-force`);
  console.log(`   the floors feel a sideways push of ${(100 * sway / g).toPrecision(2)}% g, "down" leaning ${tilt.toPrecision(2)} degrees one way and back each ${spinPeriod.toFixed(0)} s turn`);
}

// ---- 4. The one-day orbit, decided 2026-12-20 ("Yes, one-day orbit"): which spine ----
// Corrected the same day: section 3 thickens the carbon wall at the low stress the spin-up sizing
// works it to (102 MPa), and quotes only its mass. Carbon composite costs 163.7 kWh a kg with its
// precursor (material-rings.js, from build-pace.js), so that 1.2 m wall would cost more energy than
// the whole steel ship. Each material at its own working stress for a load that never lets up
// (material-rings.js's table): S690QL steel 355 MPa, 7,850 kg/m3, 2.0 kWh/kg; T700S carbon
// composite 1,275 MPa, 1,560 kg/m3, 163.7 kWh/kg. While the ship holds its open end on the planet
// the couple is steady, so the permanent-load figures apply.
console.log('\n=== 4. The one-day orbit: the spine where the couple runs ===');
const shipTWh = 1051;                       // D: the steel ship with one disc (1.18)
const Mday = L * 2 * Math.PI / 86164;
const C_KWH = 0.692 * (148 + 70.7) + 0.308 * 40;
for (const [name, s, rho, kwh] of [
  ['carbon at 102 MPa (section 3, withdrawn)', designStress, rhoCarbon, C_KWH],
  ['carbon composite T700S at 1,275 MPa', 1275e6, 1560, C_KWH],
  ['S690QL steel at 355 MPa', 355e6, 7850, 2.0],
]) {
  const t = Mday / (s * Math.PI * spineR ** 2);
  const kg = 2 * Math.PI * spineR * t * spineLenLoaded * rho;
  const twh = kg * kwh / 1e9;
  console.log(`${name}: wall ${(t * 1000).toFixed(0)} mm, ${(kg / 1e9).toFixed(1)} Mt (${(100 * kg / shipMass).toFixed(1)}% of the ship), ${twh.toFixed(0)} TWh (${(100 * twh / shipTWh).toFixed(1)}% of its energy)`);
}
