#!/usr/bin/env node
/**
 * climate-grid.js
 *
 * Makes data/environment/earth_climate_grid.csv: how warm the air is at four heights and how much rain falls, for every 2.5 degrees of
 * the Earth and through the year. Read by crates/humanity-systems/src/lasting_snow.rs (where snow lies for weeks; docs/design/snow.md).
 * Its sister climate-fit.js makes the rule by latitude in data/environment/climate.ron from the same source.
 *
 * SOURCE: NCEP/NCAR Reanalysis 1 (Kalnay et al. 1996, Bull. Amer. Meteor. Soc. 77:437-471), long-term monthly means 1991-2020, read
 * through NOAA PSL's public OPeNDAP server as text. "NCEP-NCAR Reanalysis 1 data provided by the NOAA PSL, Boulder, Colorado, USA, from
 * their website at https://psl.noaa.gov". US government data, public domain.
 *
 *   air (850, 700, 500 hPa), 2.5 degrees     -> the free air at about 1,500, 3,000 and 5,500 m
 *   air.2m, hgt.sfc, T62 Gaussian grid        -> the air at the sea's height: 2 m over the ground, brought down 6.5 C a km
 *   prate.sfc, T62 Gaussian grid              -> rain and snow
 *
 * WHAT IT WRITES: for each cell a mean and a yearly swing (cosine and sine of the time since the northern winter solstice), by a least
 * squares fit to the twelve months. The heights of the three pressure levels are the standard atmosphere's, within some 150 m of the
 * real ones outside the polar night; the same fixed heights are in lasting_snow.rs `AT_M`.
 *
 *   node scripts/climate-grid.js [folder for the read texts]
 */
const fs = require('fs');
const os = require('os');
const path = require('path');
const https = require('https');

const BASE = 'https://psl.noaa.gov/thredds/dodsC/Datasets';
const SOURCES = {
  level: `${BASE}/ncep.reanalysis.derived/pressure/air.mon.ltm.nc.ascii?level[0:16]`,
  air850: `${BASE}/ncep.reanalysis.derived/pressure/air.mon.ltm.nc.ascii?air[0:11][2:2][0:72][0:143]`,
  air700: `${BASE}/ncep.reanalysis.derived/pressure/air.mon.ltm.nc.ascii?air[0:11][3:3][0:72][0:143]`,
  air500: `${BASE}/ncep.reanalysis.derived/pressure/air.mon.ltm.nc.ascii?air[0:11][5:5][0:72][0:143]`,
  air2m: `${BASE}/ncep.reanalysis.derived/surface_gauss/air.2m.mon.ltm.nc.ascii?air[0:11][0:93][0:191],lat[0:93]`,
  rain: `${BASE}/ncep.reanalysis.derived/surface_gauss/prate.sfc.mon.ltm.nc.ascii?prate[0:11][0:93][0:191]`,
  ground: `${BASE}/ncep.reanalysis/surface_gauss/hgt.sfc.gauss.nc.ascii?hgt[0:0][0:93][0:191]`,
};
const MONTH_MID_DOY = [15.5, 45, 74.5, 105, 135.5, 166, 196.5, 227.5, 258, 288.5, 319, 349.5];
const SOLSTICE_DOY = 355;
const OUT = path.join(__dirname, '..', 'data', 'environment', 'earth_climate_grid.csv');

/** How long a table may take, seconds: the server is known to hang for minutes. */
const PATIENCE_S = 50;

function read(url) {
  return new Promise((resolve, reject) => {
    const asked = https.get(url, res => {
      if (res.statusCode >= 300 && res.statusCode < 400 && res.headers.location) return resolve(read(res.headers.location));
      if (res.statusCode !== 200) return reject(new Error(`${url}: HTTP ${res.statusCode}`));
      let body = '';
      res.setEncoding('utf8');
      res.on('data', c => (body += c));
      res.on('end', () => (res.complete ? resolve(body) : reject(new Error(`${url}: it broke off`))));
    });
    asked.on('error', reject);
    const late = setTimeout(() => asked.destroy(new Error(`${url}: no answer within ${PATIENCE_S} s`)), PATIENCE_S * 1000);
    asked.on('close', () => clearTimeout(late));
  });
}

/** One table's text, and its rows: the numbers behind "[month][row], " (or "[month][level][row], "). */
async function table(name, folder) {
  const file = path.join(folder, `${name}.txt`);
  if (!fs.existsSync(file)) {
    process.stderr.write(`reading ${name} ...\n`);
    fs.writeFileSync(file, await read(SOURCES[name]));
  }
  const text = fs.readFileSync(file, 'utf8');
  const rows = {};
  for (const m of text.matchAll(/^\[(\d+)\](?:\[\d+\])?\[(\d+)\], (.*)$/gm)) rows[`${m[1]},${m[2]}`] = m[3].split(',').map(Number);
  const lat = text.match(/\nlat\[\d+\]\r?\n(.*)/);
  return { text, rows, lat: lat && lat[1].split(',').map(Number) };
}

/** Mean, cosine and sine of twelve months. */
function course(months) {
  const a = MONTH_MID_DOY.map(d => (2 * Math.PI * (d - SOLSTICE_DOY)) / 365.25);
  const n = Array.from({ length: 3 }, () => [0, 0, 0, 0]);
  months.forEach((v, k) => {
    const b = [1, Math.cos(a[k]), Math.sin(a[k])];
    for (let i = 0; i < 3; i++) {
      for (let j = 0; j < 3; j++) n[i][j] += b[i] * b[j];
      n[i][3] += b[i] * v;
    }
  });
  for (let i = 0; i < 3; i++) {
    for (let k = 0; k < 3; k++) {
      if (k === i) continue;
      const f = n[k][i] / n[i][i];
      for (let j = i; j < 4; j++) n[k][j] -= f * n[i][j];
    }
  }
  return n.map((r, i) => r[3] / r[i]);
}

async function main() {
  const folder = process.argv[2] || fs.mkdtempSync(path.join(os.tmpdir(), 'climate-grid-'));
  const t = {};
  // Side by side; what has come is kept in the folder, so that a second run asks only for the rest.
  const names = Object.keys(SOURCES);
  const came = await Promise.allSettled(names.map(name => table(name, folder)));
  const missing = came.flatMap((c, i) => (c.status === 'rejected' ? [`${names[i]}: ${c.reason.message}`] : []));
  if (missing.length) throw new Error(`not all tables came; run it again with the same folder, ${folder}\n${missing.join('\n')}`);
  names.forEach((name, i) => (t[name] = came[i].value));
  const levels = t.level.text.match(/\nlevel\[\d+\]\r?\n(.*)/)[1].split(',').map(Number);
  if (levels[2] !== 850 || levels[3] !== 700 || levels[5] !== 500) throw new Error(`the pressure levels are ${levels}`);
  // Kelvin in some of the files, C in others.
  const celsius = v => (v > 150 ? v - 273.15 : v);
  // The Gaussian grid at a place: its rows run from north to south, its columns every 1.875 degrees from 0 eastward.
  const lat = t.air2m.lat;
  const gauss = (rows, month, la, lo) => {
    let j = lat.findIndex(v => v <= la);
    j = j < 0 ? lat.length - 1 : Math.max(j, 1);
    const g = Math.min(Math.max((lat[j - 1] - la) / (lat[j - 1] - lat[j]), 0), 1);
    const x = (((lo % 360) + 360) % 360) / 1.875;
    const i = Math.floor(x), f = x - i;
    const at = (r, c) => rows[`${month},${r}`][c % 192];
    return (at(j - 1, i) * (1 - f) + at(j - 1, i + 1) * f) * (1 - g) + (at(j, i) * (1 - f) + at(j, i + 1) * f) * g;
  };
  const lines = [
    '# How warm the air of the Earth is at four heights and how much rain falls, every 2.5 degrees, through the year. Made by scripts/climate-grid.js',
    '# from NCEP/NCAR Reanalysis 1, monthly means 1991 to 2020: "NCEP-NCAR Reanalysis 1 data provided by the NOAA PSL, Boulder, Colorado, USA,',
    '# from their website at https://psl.noaa.gov". US government data, public domain. Read by crates/humanity-systems/src/lasting_snow.rs.',
    '# A line for each place: from 90 north down to 90 south, in each row from 180 west eastward. Its numbers: the air at 0, 1500, 3000 and 5500 m,',
    '# each as its mean, then how it swings with the cosine and the sine of the time since the 21st of December (tenths of a degree C); then the same',
    '# three for rain and snow, mm of water a year. The air anywhere, on a day: mean + cos * cos(a) + sin * sin(a).',
  ];
  for (let r = 0; r < 73; r++) {
    for (let c = 0; c < 144; c++) {
      const la = 90 - 2.5 * r, lo = -180 + 2.5 * c, col = (c + 72) % 144;
      const months = [...Array(12).keys()];
      const free = name => months.map(m => celsius(t[name].rows[`${m},${r}`][col]));
      const high = Math.max(gauss(t.ground.rows, 0, la, lo), 0);
      const low = months.map(m => celsius(gauss(t.air2m.rows, m, la, lo)) + 0.0065 * high);
      const rain = months.map(m => Math.max(gauss(t.rain.rows, m, la, lo), 0) * 86400 * 365.25);
      const tenths = v => course(v).map(x => Math.round(x * 10));
      lines.push([...tenths(low), ...tenths(free('air850')), ...tenths(free('air700')), ...tenths(free('air500')), ...course(rain).map(Math.round)].join(','));
    }
  }
  fs.writeFileSync(OUT, lines.join('\n') + '\n');
  console.log(`${path.relative(process.cwd(), OUT)}: ${lines.length - 6} places, ${(fs.statSync(OUT).size / 1024).toFixed(0)} KB`);
}

main().catch(e => {
  console.error(e.message);
  process.exit(1);
});
