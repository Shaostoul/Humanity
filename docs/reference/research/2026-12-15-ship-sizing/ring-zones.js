// Per-ring areas from data/ship/space_program.toml's [[space]] rows (per person rows times 496;
// unit rows as ceil(people/people_per_unit) at least 1, noting the unit size).
const fs = require('fs');
const t = fs.readFileSync(process.argv[2], 'utf8').split(/\r?\n/);
const rows = []; let cur = null;
for (const l of t) {
  if (/^\[\[space\]\]/.test(l)) { cur = {}; rows.push(cur); continue; }
  if (/^\[/.test(l)) { cur = null; continue; }
  if (!cur) continue;
  const m = l.match(/^(\w+)\s*=\s*(.+)$/); if (!m) continue;
  let v = m[2].trim(); if (v.startsWith('"')) v = v.replace(/^"|"\s*(#.*)?$/g, ''); else v = parseFloat(v);
  cur[m[1]] = v;
}
const N = +process.argv[3] || 496;
let tot = {};
for (const r of rows) {
  let a;
  if (r.m2_per_person != null) a = r.m2_per_person * N;
  else if (r.unit_m2 != null) a = r.unit_m2 * Math.max(r.min_units || 1, Math.ceil(N / (r.people_per_unit || 1e12)));
  else a = NaN;
  tot[r.zone] = (tot[r.zone] || 0) + (a || 0);
  console.log(`${(r.zone || '?').padEnd(8)} ${r.id.padEnd(20)} ${String(r.m2_per_person ?? ('unit ' + r.unit_m2 + '/' + r.people_per_unit)).padEnd(18)} ${isNaN(a) ? '-' : Math.round(a).toLocaleString().padStart(9)} m2  lv ${r.levels ?? ''}`);
}
console.log(tot);
