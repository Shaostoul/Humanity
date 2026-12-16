// R2 industry research: every derived number, with its inputs named.
const H2O_per_H = 18.015 / 2.016;            // kg water per kg H (atomic weights)
const kWh = kj => kj / 3600;
const out = [];
const p = (k, v) => out.push(`${k}: ${v}`);

// D1. Bennu water-equivalent from bulk H (Lauretta et al. 2024: 0.84 to 0.95 wt% H after 120 C drying)
p('Bennu H2O upper bound (all H as water), wt%', [0.84, 0.95].map(h => (h * H2O_per_H).toFixed(1)).join(' to '));
p('Bennu H2O if 81% of H is inorganic like Ryugu, wt%', [0.84, 0.95].map(h => (h * 0.81 * H2O_per_H).toFixed(1)).join(' to '));
p('Ryugu check: 0.94 wt% H x 0.81 x 8.94, wt%', (0.94 * 0.81 * H2O_per_H).toFixed(2), );

// D2. Heat to release clay-bound water. Release at 600 C leaves ~1 of 9 wt% (Murchison), so 0.89 of the water comes out.
const rel = 1 - 1 / 9;
const rocks = { 'CI (Ivuna 12.73)': 12.73, 'CM (Murchison 9)': 9, 'Ryugu 6.84': 6.84 };
const enth = 2800;                            // kJ per kg volatile, Sercel 2016
for (const [name, w] of Object.entries(rocks)) {
  const rec = w / 100 * rel;                  // kg water recovered per kg rock
  const e = [0.8, 1.1].map(cp => cp * 600 / rec + enth); // kJ per kg water, rock heated 0 -> 600 C
  const rock_t = 0.62 / rec;                  // t rock per person-year for 0.62 t make-up water
  p(`water heat ${name}: recovered ${ (rec*100).toFixed(1) } wt%, kWh(th)/kg water`, e.map(x => kWh(x).toFixed(2)).join(' to ') + `; rock per person-year for 0.62 t water: ${rock_t.toFixed(1)} t`);
}
p('dehydration enthalpy alone, kWh(th)/kg water', kWh(enth).toFixed(2));
p('per person 0.62 t/yr at 2 to 3.8 kWh/kg, kWh/yr and average W', [2, 3.8].map(x => `${(620*x).toFixed(0)} kWh = ${(620*x/8760*1000).toFixed(0)} W`).join('; '));

// D3. LUWEX (lunar icy simulant): g/kWh -> kWh/kg
p('LUWEX kWh per kg recovered water', [66.33, 22.88].map(g => (1000 / g).toFixed(1)).join(' to '));
// APIS 8 kW demo: 130 g volatiles, ~15 min combined operation at >8 kW
p('APIS demo rough kWh(solar)/kg volatiles', ((8 * 0.25) / 0.130).toFixed(0));

// D4. Water processing per person: 85 L/day through the processor (1.7 L/day loss at 98%)
const L = 1.7 / 0.02;
p('household water processed per day, L', L.toFixed(0));
p('distillation at 80.5 Wh/L: kWh/day, W', `${(L*80.5/1000).toFixed(1)} kWh, ${(L*80.5/24).toFixed(0)} W`);
p('UPA-class COP 4 on 2,400 kJ/kg latent heat: Wh/kg', (2400 / 4 / 3.6).toFixed(0));
p('MBR 0.4 to 1.15 kWh/m3 on 85 L: Wh/day', [0.4, 1.15].map(x => (x * L).toFixed(0)).join(' to '));
p('seawater RO 2.7 to 4.0 kWh/m3 on 85 L: Wh/day', [2.7, 4.0].map(x => (x * L).toFixed(0)).join(' to '));

// D5. Carbonyl reaction heat from NIST dfH (gas): Ni(CO)4 -601.58, Fe(CO)5 -727.85, CO -110.53 kJ/mol
const dNi = -601.58 - 4 * -110.53, dFe = -727.85 - 5 * -110.53;
p('Ni + 4CO -> Ni(CO)4 dH kJ/mol; decomposition heat kWh/t Ni', `${dNi.toFixed(1)}; ${(kWh(-dNi / 0.058693) * 1000).toFixed(0)}`);
p('Fe + 5CO -> Fe(CO)5 dH kJ/mol; decomposition heat kWh/t Fe', `${dFe.toFixed(1)}; ${(kWh(-dFe / 0.055845) * 1000).toFixed(0)}`);

// D6. DOE aluminium bandwidth: Btu per lb Al -> kWh per kg
const btulb = x => x * 2.20462 / 3412.14;
p('Al electrolysis CT / SOA / TM kWh per kg', [23388, 18109, 9271].map(x => btulb(x).toFixed(2)).join(' / '));
p('alumina refining CT, kWh-equivalent per kg Al', btulb(8660).toFixed(2));

// D7. Hydrogen-limited energy of carbon products, at 55 kWh per kg H2 (DOE, in the repo's J2)
const eH2 = 55;
const h = { 'CH4 (Sabatier, 4 H2)': 4 * 2.016 / 16.043, 'CH3OH (3 H2)': 3 * 2.016 / 32.042, '-CH2- (FT or PE, 3 H2 per C)': 3 * 2.016 / 14.027 };
for (const [k, v] of Object.entries(h)) p(`H2 per kg ${k}; kWh electrolysis per kg`, `${v.toFixed(3)} kg; ${(v * eH2).toFixed(1)}`);
const meoh = 3 * 2.016 / 32.042 * eH2;
p('olefins via MTO 2.9 to 3.2 t MeOH/t: kWh per kg (electrolysis only)', [2.9, 3.2].map(r => (r * meoh).toFixed(1)).join(' to '));
p('CO2 per kg olefin via MTO, kg', [2.9, 3.2].map(r => (r * 44.01 / 32.042).toFixed(1)).join(' to '));
p('FT 69 MJ per litre diesel-equivalent: kWh/L', (69 / 3.6).toFixed(1));
p('PlasticsEurope HDPE 83.9 MJ/kg primary: kWh/kg', (83.9 / 3.6).toFixed(1));

// D8. Per person at Earth averages (population 8.2 billion, the closed-loop doc's figure)
const pop = 8.2e9;
p('plastics 430.9 Mt / 8.2 bn, kg/person', (430.9e9 / pop).toFixed(1));
p('plastics from CO2 at 30 to 33 kWh/kg: kWh/yr, W', [30, 33].map(x => `${(52.5 * x).toFixed(0)} kWh, ${(52.5 * x / 8.76).toFixed(0)} W`).join('; '));
p('materials 39 kg/day -> t/yr', (39 * 365 / 1000).toFixed(1));
p('crude steel 1,849 Mt / 8.2 bn, kg', (1849e9 / pop).toFixed(0));
p('cement 3.8 Gt / 8.2 bn, kg', (3.8e12 / pop).toFixed(0));
p('steel 209 kg at 0.18 / 3.48 MWh/t, kWh/yr', [0.18, 3.48].map(x => (0.209 * x * 1000).toFixed(0)).join(' / '));
p('aluminium: if 10 kg/person/yr at 15.1 kWh/kg, kWh/yr', (10 * 15.11).toFixed(0));

// D9. Krausmann stocks and flows (2010), population 6.9 bn (assumption)
p('stock turnover 14.5/792 per yr, %', (14.5 / 792 * 100).toFixed(2));
p('replacement share of stock inflows 14.5/(36+4.8), %', (14.5 / 40.8 * 100).toFixed(0));
p('end-of-life outflow per person 2010, t/yr', (14.5e12 / 6.9e9 / 1000).toFixed(1));
p('industrial stock 335 t/cap x 1.83%/yr, t/yr', (335 * 14.5 / 792).toFixed(1));

// D10. US manufacturing floor, MECS 2022, population 333 million (assumption)
const sqft = 0.09290304, usp = 333e6;
for (const [k, v] of Object.entries({ total: 12387, 'primary metals': 669, chemicals: 1124, 'petroleum and coal': 133 }))
  p(`US manufacturing floor ${k}: m2/person`, (v * 1e6 * sqft / usp).toFixed(3));

// D11. ISS reserve per person (crew of 7 assumed)
p('ISS reserve per person, L (818 and 1413 over 7)', [818, 1413].map(x => (x / 7).toFixed(0)).join(' and '));
// D12. UFC: storage 120% of demand x duration; hose stream example
p('UFC hose stream only, light hazard 950 L/min x 60 min x 1.2, m3', (950 * 60 * 1.2 / 1000).toFixed(1));
p('UFC hose stream only, extra hazard 1900 L/min x 90 min x 1.2, m3', (1900 * 90 * 1.2 / 1000).toFixed(1));
// D13. MIT SMF
p('MIT SMF 100,000 t/yr / 440 crew, t per worker-year', (100000 / 440).toFixed(0));
console.log(out.join('\n'));
