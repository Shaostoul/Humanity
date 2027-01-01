#!/usr/bin/env node
// data/stars-named.json: every star of the HYG catalog (data/stars.csv) that has a name, where it really stands, for the
// website's Galaxy view and for the app's when data/stars-map.bin is not there.
//
//   node scripts/build-stars-named.js            write it
//   node scripts/build-stars-named.js --check    fail when the file is not what the catalog and the notes give today
//
// A row: [name, x, y, z, type, magnitude, light years from Sol, its name in the catalog, key, temperature in K]. x, y, z are
// light years in the galactic frame of scripts/build-stars-map-bin.js (+x to the galactic center, +z to the galactic north).
// Our own names, the words' keys and the temperatures come from data/maps/star_notes.json; both last columns are null for a
// star that has none. Nearest first. (Until 2026-12-31 the website and the app each had a list with positions nobody could
// place: Sirius stood 6.5 light years away, 58 degrees from where it is.)
'use strict';
const fs = require('fs');
const path = require('path');
const { toGalacticLy, equatorialXyzFromRaDec, num, strip, CSV_PATH } = require('./build-stars-map-bin.js');

const ROOT = path.join(__dirname, '..');
const OUT = path.join(ROOT, 'data', 'stars-named.json');
const NOTES = path.join(ROOT, 'data', 'maps', 'star_notes.json');
/** HYG writes this distance, parsecs, where it knows none. */
const UNKNOWN_PC = 100000;

function build() {
  const lines = fs.readFileSync(CSV_PATH, 'utf8').split(/\r?\n/);
  const cols = lines[0].split(',').map(strip);
  const I = Object.fromEntries(['hip', 'proper', 'ra', 'dec', 'dist', 'mag', 'spect', 'x', 'y', 'z'].map((c) => [c, cols.indexOf(c)]));
  for (const [c, i] of Object.entries(I)) if (i < 0) throw new Error(`data/stars.csv has no column ${c}`);
  const notes = JSON.parse(fs.readFileSync(NOTES, 'utf8')).stars.map((n) => ({ ...n, used: false }));
  const round = (v) => Number(v.toFixed(3));
  const rows = [];
  for (const line of lines.slice(1)) {
    const c = line.split(',').map(strip);
    const proper = c[I.proper];
    const note = notes.find((n) => (n.hip ? String(n.hip) === c[I.hip] : n.catalog === proper));
    const pc = num(c[I.dist], 0);
    if ((!proper && !note) || !(pc > 0) || pc >= UNKNOWN_PC) continue;
    let at = [num(c[I.x], 0), num(c[I.y], 0), num(c[I.z], 0)];
    if (!at.some((v) => v !== 0)) at = equatorialXyzFromRaDec(num(c[I.ra], 0), num(c[I.dec], 0), pc);
    const ly = toGalacticLy(...at);
    if (note) note.used = true;
    const name = note ? note.name : proper;
    rows.push([name, ...ly.map(round), c[I.spect], num(c[I.mag], null), round(Math.hypot(...ly)), proper || name, note ? note.key : null, note ? note.temp_k : null]);
  }
  const lost = notes.filter((n) => !n.used).map((n) => n.name);
  if (lost.length) throw new Error(`data/maps/star_notes.json names stars the catalog does not have: ${lost.join(', ')}`);
  rows.sort((a, b) => a[6] - b[6] || (a[0] < b[0] ? -1 : 1));
  return '[\n' + rows.map((r) => ' ' + JSON.stringify(r)).join(',\n') + '\n]\n';
}

if (require.main === module) {
  const text = build();
  if (process.argv.includes('--check')) {
    const have = fs.existsSync(OUT) ? fs.readFileSync(OUT, 'utf8').replace(/\r\n/g, '\n') : '';
    if (have !== text) { console.error('data/stars-named.json is not what the catalog gives: node scripts/build-stars-named.js'); process.exit(1); }
    console.log('data/stars-named.json is current');
  } else {
    fs.writeFileSync(OUT, text);
    console.log(`data/stars-named.json: ${JSON.parse(text).length} stars, ${text.length} bytes`);
  }
}

module.exports = { build, OUT };
