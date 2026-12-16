// The derived arithmetic of F-glass-roof.md (2026-12-16). All inputs labelled. Run: node glass-roof-panes.js
const p = 101325;            // Pa, 1 atm (brief)
const g = 9.80665;
const R = 7765, W = 9318;    // ring radius and axial width, m (brief)
const f = (x, d = 3) => Number(x.toPrecision(d));
console.log('1 atm as mass per m2 at 1 g:', f(p / g), 'kg/m2');
const area = 2 * Math.PI * R * W; console.log('Floor area 2 pi R W:', f(area, 4), 'm2');
// Pope & Fry 1997 absorption (1/cm) from omlc pope97.txt
const pf = { 420: 0.0000454, 450: 0.0000922, 475: 0.000114, 500: 0.000204, 525: 0.000417, 550: 0.000565, 575: 0.000772, 600: 0.002224, 625: 0.002834, 650: 0.0034, 675: 0.00448, 700: 0.00624 };
for (const [l, a] of Object.entries(pf)) { const am = a * 100; console.log(`  ${l} nm: a=${f(am)} /m; T(10 m)=${f(Math.exp(-am * 10))}; T(5 m)=${f(Math.exp(-am * 5))}; T(20 m)=${f(Math.exp(-am * 20))}`); }
// Plate / strip bending
const sp413 = { t: 0.028, b: 0.5, p: 50e3 };
console.log('SP-413 implied glass stress, clamped strip p b^2/(2t^2):', f(sp413.p * sp413.b ** 2 / (2 * sp413.t ** 2) / 1e6), 'MPa; simply supported 3pb^2/(4t^2):', f(3 * sp413.p * sp413.b ** 2 / (4 * sp413.t ** 2) / 1e6), 'MPa');
console.log('SP-413 2.8 cm scaled to 1 atm (t ~ sqrt p):', f(2.8 * Math.sqrt(p / 50e3)), 'cm');
// Cupola: a = 0.40 m, t = 0.025 m, clamped circular 3pa^2/(4t^2); SS 3(3+nu)pa^2/(8t^2), nu assumed 0.17
const a = 0.40, t = 0.025, nu = 0.17;
console.log('Cupola 80 cm, 25 mm pane at 1 atm: clamped', f(3 * p * a * a / (4 * t * t) / 1e6), 'MPa; simply supported', f(3 * (3 + nu) * p * a * a / (8 * t * t) / 1e6), 'MPa');
console.log('  ratio of 80 MPa (Salem) to these:', f(80 / (3 * p * a * a / (4 * t * t) / 1e6)), f(80 / (3 * (3 + nu) * p * a * a / (8 * t * t) / 1e6)));
// Required thickness for a clamped long strip at 1 atm, for working stresses
for (const sw of [8e6, 80e6 / 3]) {
  const k = Math.sqrt(p / (2 * sw));
  const row = [0.25, 0.5, 1, 2, 4, 8].map(b => `${b} m -> ${f(k * b * 1000)} mm`).join('; ');
  console.log(`Clamped strip, working stress ${f(sw / 1e6)} MPa: t/b=${f(k)}: ${row}`);
  console.log(`   glass mass per pane per m2 at 1 m span: ${f(k * 1 * 2200)} kg/m2; two pressure panes over floor area: ${f(2 * k * 2200 * area / 1000, 3)} t`);
}
// simply supported strip for comparison at 80/3
{ const sw = 80e6 / 3; const k = Math.sqrt(3 * p / (4 * sw)); console.log('Simply supported strip at 26.7 MPa t/b =', f(k)); }
// Churaumi 10 m seawater
console.log('10 m seawater (1025 kg/m3) at bottom:', f(1025 * g * 10), 'Pa =', f(1025 * g * 10 / p), 'atm');
console.log('Sentosa panel: 27 ft tall =', f(27 * 0.3048), 'm; 28 in =', f(28 * 0.0254), 'm; 118 ft =', f(118 * 0.3048), 'm');
console.log('Avia Park: 75 ft =', f(75 * 0.3048), 'm water column ->', f(1025 * g * 75 * 0.3048 / p), 'atm at base if seawater; 20 ft dia =', f(20 * 0.3048), 'm; 8 in =', f(8 * 0.0254), 'm');
// Hoop force, drum vs tied band
console.log('Drum hoop force p R:', f(p * R / 1e6), 'MN/m; axial p R/2:', f(p * R / 2e6), 'MN/m');
for (const h of [30, 100, 300]) console.log(`Tied roof at h=${h} m: net outward on floor p*h/R = ${f(p * h / R)} Pa (${f(100 * h / R)}% of p)`);
// Flat vs domed caps (illustrative allowable S)
for (const S of [500e6, 1000e6]) {
  const tc = p * R / S, th = p * R / (2 * S);
  for (const C of [3 / 16, 0.3]) { const tf = 2 * R * Math.sqrt(C * p / S); console.log(`S=${S / 1e6} MPa C=${f(C)}: cylinder pR/S=${f(tc)} m, hemisphere pR/2S=${f(th)} m, flat d*sqrt(CP/S)=${f(tf)} m, flat/hemi=${f(tf / th)}`); }
}
// Pressure ratios
console.log('ratio 1 atm / Biosphere 2 150 Pa:', f(p / 150), '; / Tokyo Dome 30 kgf/m2 =', f(30 * g), 'Pa ->', f(p / (30 * g)), '; / ETFE 250-300 Pa:', f(p / 300), '-', f(p / 250));
// Biosphere 2 hole-equivalent (orifice law, assumption)
{ const V = 180000, frac = 0.65, Q = V * frac / (365.25 * 86400); const v = Math.sqrt(2 * 150 / 1.2); const A = Q / (0.6 * v); console.log('B2 forced leak 65%/yr of 180000 m3:', f(Q), 'm3/s; equivalent orifice (Cd 0.6, rho 1.2) area', f(A * 1e4), 'cm2 over 16000 m2 glazing; per m2', f(A / 16000), 'm2/m2'); }
// Fresnel loss
{ const n = 1.46, Rr = ((n - 1) / (n + 1)) ** 2; console.log('Fresnel per surface n=1.46:', f(Rr), '; 4 panes (8 surfaces):', f((1 - Rr) ** 8), '; 2 panes:', f((1 - Rr) ** 4)); }
// glass as shield
console.log('10 t/m2 of fused silica (2.2 t/m3):', f(10 / 2.2), 'm');
// SP-413 glass melting energy: 890 kW for 40 t/day
const ekg = 890e3 * 86400 / 40000; console.log('SP-413 silica glass heat per kg:', f(ekg / 1e6), 'MJ/kg');
// ETFE fluorine fraction (CH2-CH2-CF2-CF2): C4H4F4
const mC = 12.011, mH = 1.008, mF = 18.998, mO = 15.999; const etfe = 4 * mC + 4 * mH + 4 * mF; console.log('ETFE F mass fraction:', f(4 * mF / etfe), '; CI rock per t ETFE at F=92 ppm, 100% recovery:', f(4 * mF / etfe / 92e-6), 't');
const pmma = 5 * mC + 8 * mH + 2 * mO; console.log('PMMA C5H8O2 mass fractions C,H,O:', f(5 * mC / pmma), f(8 * mH / pmma), f(2 * mO / pmma));
// shield as ballast on roof
for (const h of [30, 100, 300]) { const w = 10000 * g * (1 - h / R); console.log(`10 t/m2 at roof h=${h}: weight ${f(w)} Pa vs air ${p}: net toward axis ${f(p - w)} Pa = ${f((p - w) / g)} kg/m2`); }
// water depth whose weight at 1 g equals 1 atm
console.log('Fresh water depth for 1 atm at 1 g:', f(p / (1000 * g), 4), 'm');
