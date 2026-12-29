#!/usr/bin/env node
/**
 * climate-grid.js
 *
 * Makes data/environment/earth_climate_grid.csv: how warm the air is at four heights and how much rain falls, for every 2.5 degrees of
 * the Earth and through the year. Read by crates/humanity-systems/src/lasting_snow.rs (where snow lies for weeks; docs/design/snow.md).
 * Its sister climate-fit.js makes the rule by latitude in data/environment/climate.ron from the same source.
 *
 * SOURCE: NCEP/NCAR Reanalysis 1 (Kalnay et al. 1996, Bull. Amer. Meteor. Soc. 77:437-471), long-term monthly means 1991-2020: four
 * files (12 MB) from https://downloads.psl.noaa.gov/Datasets, which are not in the repository. "NCEP-NCAR Reanalysis 1 data provided by the NOAA PSL, Boulder, Colorado, USA, from
 * their website at https://psl.noaa.gov". US government data, public domain.
 *
 *   ncep.reanalysis.derived/pressure/air.mon.ltm.1991-2020.nc            850, 700 and 500 hPa, 2.5 degrees: the air at about 1,500, 3,000
 *                                                                        and 5,500 m
 *   ncep.reanalysis.derived/surface_gauss/air.2m.mon.ltm.1991-2020.nc    T62 Gaussian grid, with the land's height: the air at the sea's
 *   ncep.reanalysis/surface_gauss/hgt.sfc.gauss.nc                       height, 2 m over the ground and brought down 6.5 C a km
 *   ncep.reanalysis.derived/surface_gauss/prate.sfc.mon.ltm.1991-2020.nc rain and snow
 *
 * WHAT IT WRITES: for each cell a mean and a yearly swing (cosine and sine of the time since the northern winter solstice), by a least
 * squares fit to the twelve months. The heights of the three pressure levels are the standard atmosphere's, within some 150 m of the
 * real ones outside the polar night; the same fixed heights are in lasting_snow.rs `AT_M`.
 *
 *   node scripts/climate-grid.js <folder with the four files>
 */
const fs = require('fs');
const path = require('path');
const hdf5 = require('./lib/hdf5');

const FILES = { free: 'air.mon.ltm.1991-2020.nc', near: 'air.2m.mon.ltm.1991-2020.nc', rain: 'prate.sfc.mon.ltm.1991-2020.nc', ground: 'hgt.sfc.gauss.nc' };
const MONTH_MID_DOY = [15.5, 45, 74.5, 105, 135.5, 166, 196.5, 227.5, 258, 288.5, 319, 349.5];
const SOLSTICE_DOY = 355;
const OUT = path.join(__dirname, '..', 'data', 'environment', 'earth_climate_grid.csv');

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

function main() {
  const folder = process.argv[2];
  if (!folder) throw new Error('say in which folder the four files are (the top of this script names them)');
  const [upper, near, wet, land] = Object.values(FILES).map(name => hdf5.open(path.join(folder, name)));
  const levels = [...upper.level.data()];
  const [air, near2m, rains, heights, lat] = [upper.air.data(), near.air.data(), wet.prate.data(), land.hgt.data(), [...near.lat.data()]];
  if (String(upper.air.dims) !== '12,17,73,144' || String(near.air.dims) !== '12,94,192' || upper.lat.data()[0] !== 90 || upper.lon.data()[1] !== 2.5) throw new Error('the grids are not as they were');
  // Kelvin in some of the files, C in others.
  const celsius = v => (v > 150 ? v - 273.15 : v);
  // The Gaussian grid at a place: its rows run from north to south, its columns every 1.875 degrees from 0 eastward.
  const gauss = (grid, month, la, lo) => {
    let j = lat.findIndex(v => v <= la);
    j = j < 0 ? lat.length - 1 : Math.max(j, 1);
    const g = Math.min(Math.max((lat[j - 1] - la) / (lat[j - 1] - lat[j]), 0), 1);
    const x = (((lo % 360) + 360) % 360) / 1.875;
    const i = Math.floor(x), f = x - i;
    const at = (r, c) => grid[(month * 94 + r) * 192 + (c % 192)];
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
      const free = hpa => months.map(m => celsius(air[((m * 17 + levels.indexOf(hpa)) * 73 + r) * 144 + col]));
      const high = Math.max(gauss(heights, 0, la, lo), 0);
      const low = months.map(m => celsius(gauss(near2m, m, la, lo)) + 0.0065 * high);
      const rain = months.map(m => Math.max(gauss(rains, m, la, lo), 0) * 86400 * 365.25);
      const tenths = v => course(v).map(x => Math.round(x * 10));
      lines.push([...tenths(low), ...tenths(free(850)), ...tenths(free(700)), ...tenths(free(500)), ...course(rain).map(Math.round)].join(','));
    }
  }
  fs.writeFileSync(OUT, lines.join('\n') + '\n');
  console.log(`${path.relative(process.cwd(), OUT)}: ${lines.length - 6} places, ${(fs.statSync(OUT).size / 1024).toFixed(0)} KB`);
}

main();
