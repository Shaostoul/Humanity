#!/usr/bin/env node
// EARTH'S REAL MARKET DATA, FETCHED AGAIN (2026-12-21, docs/design/colonies.md section 3.2).
//
//   node scripts/market-data.js                   every good, from the sources (about 350 MB, 5 minutes)
//   node scripts/market-data.js --only milk,steel  just those goods; the rest stay as they are
//   node scripts/market-data.js --folder <dir>     keep the downloads there, and read again any that
//                                                  are there already (a run that failed halfway)
//   node scripts/market-data.js --check            fetches nothing: is data/market/earth.json whole?
//
// It reads scripts/market-recipes.json (which number, in which table, in which unit), downloads each
// document once, reads it with scripts/lib/market-read.js, and writes data/market/earth.json, which
// the Colony page shows. A number it cannot read is NOT guessed: the good keeps the number it had, the
// reason is printed, and the script ends with an error so it is not missed.
//
// What it needs: curl (Windows, Mac and Linux carry it) and pdftotext for the two sources that publish
// only PDFs (Git for Windows has it; on Linux, the poppler-utils package). Each source's robots.txt was
// read before it was used (docs/reference/research/2026-12-21-real-market-data/), and requests to one
// site are three seconds apart, which is what the Census Bureau asks. When a source brings out a new
// edition (the USGS every February), change its address in the recipes and run this again.

'use strict';

const fs = require('fs');
const os = require('os');
const path = require('path');
const { spawnSync } = require('child_process');
const read = require('./lib/market-read.js');
const { readZip } = require('./intake-contribution.js');

const ROOT = path.resolve(__dirname, '..');
const RECIPES = path.join(__dirname, 'market-recipes.json');
const REGISTRY = path.join(ROOT, 'data', 'sources', 'registry.json');
const OUT = path.join(ROOT, 'data', 'market', 'earth.json');
const PARTS = ['price', 'world', 'usa'];

const json = (p) => JSON.parse(fs.readFileSync(p, 'utf8').replace(/^\uFEFF/, ''));

/** A recipe with its document's defaults under it, and its address filled in. */
function whole(recipe, documents) {
  const doc = documents[recipe.from];
  if (!doc) throw new Error(`no document "${recipe.from}"`);
  return { ...doc, ...recipe, url: doc.url.replace('{part}', recipe.part || ''), file: `${recipe.from}${recipe.part ? `-${recipe.part}` : ''}.${doc.form}` };
}

/** Where in the document the number is, for a person checking: the recipe's own words, or for the USGS
 *  the table, the line it is under and the row. */
function where(r) {
  return r.reader === 'usgs' ? [r.table, r.under, r.row].filter(Boolean).join(': ') : r.table;
}

/** The number a recipe reads (`got`), as data/market/earth.json holds it. */
function entry(part, r, got, day) {
  const e = part === 'price'
    ? { usd: read.rounded(read.dollars(got.value, r.unit, r.per)), per: r.per }
    : { amount: read.rounded(read.amount(got.value, r.unit, r.to, got.year)), unit: r.to };
  e.year = got.year;
  if (got.estimate) e.estimate = true;
  // An average of the year's months, when the source has no number for one of them.
  if (got.months) e.months = got.months;
  e.what = `earth_market.what.${r.what}`;
  // The number as the source prints it, so a person can find it there. A sum of countries, an average
  // of months or a value divided by a weight is worked out here, not printed; `table` says from what.
  if (!r.many && r.reader !== 'censusSteel') e.printed = { value: Number(got.value.toPrecision(9)), unit: r.unit };
  return { ...e, source: r.source, url: r.url, table: where(r), read: day };
}

/** The names of the sources `goods` name, by id, A to Z: the registry's own, so the page can say where a
 *  number comes from without reading the whole registry. */
function sourceNames(goods, registry) {
  const ids = new Set(goods.flatMap((g) => PARTS.filter((p) => g[p]).map((p) => g[p].source)));
  const named = registry.sources.filter((s) => ids.has(s.id)).sort((a, b) => (a.id < b.id ? -1 : 1));
  return Object.fromEntries(named.map((s) => [s.id, s.name]));
}

/** The file as text: one good to a paragraph, one number to a line, so Notepad shows it plainly. */
function text(data) {
  const goods = data.goods.map((g) => {
    const head = Object.entries(g).filter(([k]) => !PARTS.includes(k)).map(([k, v]) => `${JSON.stringify(k)}: ${JSON.stringify(v)}`).join(', ');
    const parts = PARTS.filter((p) => g[p]).map((p) => `      ${JSON.stringify(p)}: ${JSON.stringify(g[p]).replace(/":/g, '": ').replace(/,"/g, ', "')}`);
    return `    {\n      ${[head, ...parts.map((p) => p.trimStart())].join(',\n      ')}\n    }`;
  });
  return `{\n  "_comment": ${JSON.stringify(data._comment)},\n  "kinds": ${JSON.stringify(data.kinds).replace(/,/g, ', ')},\n  "sources": ${JSON.stringify(data.sources, null, 4).replace(/\}$/, '  }')},\n  "goods": [\n${goods.join(',\n')}\n  ]\n}\n`;
}

const COMMENT = "Earth's real market, for the Colony page (docs/design/colonies.md section 3.2). Every number was read at the source named beside it, on the day it says, by node scripts/market-data.js; its recipes are scripts/market-recipes.json. usd: US dollars per the measure in per. world and usa: what was produced in that year. printed: the number as the source prints it, where it does (a sum of countries, or an average of months, is worked out from the table named). estimate: the source calls it an estimate. months: how many of the year's months the average is of, when some are missing. source: an id in data/sources/registry.json, whose name is in sources. You can change any of these in Notepad; the next run of the script writes the real ones back. A good with no number for something has none we could find free to use.";

// ── Fetching ────────────────────────────────────────────────────────────────

const lastAsk = new Map();

/** Downloads `r` into the folder unless it is there, and gives its path. */
function fetched(r, folder) {
  const file = path.join(folder, r.file);
  if (fs.existsSync(file) && fs.statSync(file).size > 0) return file;
  const host = new URL(r.url).host;
  const wait = (lastAsk.get(host) || 0) + 3000 - Date.now();
  if (wait > 0) Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, wait);
  console.log(`  fetching ${r.url}`);
  // curl's own name in the request: www.eia.gov refuses one it does not know.
  const got = spawnSync('curl', ['--silent', '--show-error', '--fail', '--location', '--max-time', '900', '--output', `${file}.part`, r.url], { encoding: 'utf8' });
  lastAsk.set(host, Date.now());
  if (got.status !== 0) throw new Error(`could not fetch ${r.url}: ${(got.stderr || String(got.error || '')).trim()}`);
  fs.renameSync(`${file}.part`, file);
  return file;
}

/** Each line of a file without holding the whole of it: the biggest is 108 MB. */
function eachLine(file, line) {
  const fd = fs.openSync(file, 'r');
  const buf = Buffer.alloc(1 << 22);
  let rest = Buffer.alloc(0);
  try {
    for (;;) {
      const n = fs.readSync(fd, buf, 0, buf.length, null);
      const chunk = Buffer.concat([rest, buf.subarray(0, n)]);
      const end = n === 0 ? chunk.length : chunk.lastIndexOf(10) + 1;
      for (const l of chunk.toString('utf8', 0, end).split('\n')) if (l.trim()) line(l.replace(/\r$/, ''));
      rest = Buffer.from(chunk.subarray(end));
      if (n === 0) return;
    }
  } finally {
    fs.closeSync(fd);
  }
}

/** Reads every recipe that shares one file, in one pass. Gives a result or an error for each. */
function readAll(recipes, file, today) {
  const results = recipes.map(() => ({}));
  const each = (fn) => recipes.forEach((r, i) => {
    if (results[i].error) return;
    try { fn(r, i); } catch (e) { results[i].error = e.message; }
  });
  const { form, reader, member } = recipes[0];
  if (reader === 'csv') {
    const pickers = recipes.map((r) => read.csvPicker(r, today));
    const line = (l) => each((_, i) => pickers[i].line(l));
    if (form === 'zip') {
      const e = readZip(fs.readFileSync(file)).entries.find((x) => x.name === member);
      if (!e) throw new Error(`no ${member} in ${path.basename(file)}`);
      for (const l of e.read().toString('utf8').split('\n')) if (l.trim()) line(l.replace(/\r$/, ''));
    } else eachLine(file, line);
    each((_, i) => { results[i].got = pickers[i].done(); });
  } else if (reader === 'xlsx') {
    const { entries } = readZip(fs.readFileSync(file));
    each((r, i) => { results[i].got = read.xlsx(entries, r, today); });
  } else if (form === 'htm') {
    const page = fs.readFileSync(file, 'utf8');
    each((r, i) => { results[i].got = read[reader](page, r, today); });
  } else {
    const p = spawnSync('pdftotext', ['-raw', '-enc', 'UTF-8', file, '-'], { encoding: 'utf8', maxBuffer: 1 << 26 });
    if (p.status !== 0) throw new Error(`pdftotext could not read ${path.basename(file)}: ${p.error ? 'is it installed? (Git for Windows has it; on Linux, poppler-utils)' : p.stderr.trim()}`);
    each((r, i) => { results[i].got = read[reader](p.stdout, r); });
  }
  return results;
}

// ── Checking ────────────────────────────────────────────────────────────────

/** What is wrong with the file, as plain lines: an unknown source, a good without a recipe, a unit the
 *  app has no words for. Used by --check and the test. */
function problems(data, recipes, registry, words) {
  const out = [];
  const known = new Set(registry.sources.map((s) => s.id));
  const has = (key) => key.split('.').reduce((o, k) => (o === undefined ? o : o[k]), words) !== undefined;
  const want = (id, key) => { if (!has(key)) out.push(`${id}: no words for ${key}`); };
  const byId = new Map(recipes.goods.map((g) => [g.id, g]));
  for (const k of data.kinds) want('kinds', `earth_market.kind.${k}`);
  for (const g of data.goods) {
    if (!data.kinds.includes(g.kind)) out.push(`${g.id}: its kind "${g.kind}" is not in "kinds"`);
    want(g.id, g.name);
    if (!byId.has(g.id)) out.push(`${g.id}: no recipe in scripts/market-recipes.json says where its numbers come from`);
    if (!PARTS.some((p) => g[p])) out.push(`${g.id}: it has no number at all`);
    for (const p of PARTS.filter((x) => g[x])) {
      const e = g[p];
      const n = p === 'price' ? e.usd : e.amount;
      if (!(n > 0)) out.push(`${g.id}.${p}: ${n} is not an amount`);
      if (!known.has(e.source)) out.push(`${g.id}.${p}: the source "${e.source}" is not in data/sources/registry.json`);
      if (!/^https:\/\//.test(e.url || '')) out.push(`${g.id}.${p}: no address to check it at`);
      if (!/^\d{4}-\d\d-\d\d$/.test(e.read || '')) out.push(`${g.id}.${p}: no day it was read`);
      if (!(e.year > 1990)) out.push(`${g.id}.${p}: no year`);
      want(`${g.id}.${p}`, e.what);
      want(`${g.id}.${p}`, p === 'price' ? `earth_market.per.${e.per}` : `earth_market.unit.${e.unit}`);
      if (e.printed) want(`${g.id}.${p}`, `earth_market.printed.${e.printed.unit}`);
    }
  }
  if (JSON.stringify(data.sources) !== JSON.stringify(sourceNames(data.goods, registry))) out.push('sources: not the names data/sources/registry.json gives the sources its numbers name');
  for (const g of recipes.goods) if (!data.goods.some((x) => x.id === g.id)) out.push(`${g.id}: in the recipes, but not in the file: run node scripts/market-data.js --only ${g.id}`);
  return out;
}

function main(argv) {
  const arg = (n) => (argv.includes(n) ? argv[argv.indexOf(n) + 1] : null);
  const recipes = json(RECIPES);
  const old = fs.existsSync(OUT) ? json(OUT) : { goods: [] };
  if (argv.includes('--check')) {
    const bad = problems(old, recipes, json(REGISTRY), json(path.join(ROOT, 'data', 'i18n', 'en.json')));
    for (const b of bad) console.error(`  ${b}`);
    console.log(bad.length ? `data/market/earth.json: ${bad.length} things to fix` : `data/market/earth.json: ${old.goods.length} goods, whole`);
    return bad.length ? 1 : 0;
  }
  const only = arg('--only') ? arg('--only').split(',') : null;
  for (const id of only || []) if (!recipes.goods.some((g) => g.id === id)) throw new Error(`no good "${id}" in scripts/market-recipes.json`);
  const folder = arg('--folder') ? path.resolve(arg('--folder')) : fs.mkdtempSync(path.join(os.tmpdir(), 'humanity-market-'));
  fs.mkdirSync(folder, { recursive: true });
  const today = new Date().toISOString().slice(0, 10);

  // Every number wanted, grouped by the file it is in.
  const files = new Map();
  for (const g of recipes.goods) {
    if (only && !only.includes(g.id)) continue;
    for (const part of PARTS.filter((p) => g[p])) {
      const r = whole(g[part], recipes.documents);
      if (!files.has(r.file)) files.set(r.file, []);
      files.get(r.file).push({ id: g.id, part, r });
    }
  }
  const news = new Map();
  const failed = [];
  for (const wants of files.values()) {
    let results;
    let day = today;
    try {
      const file = fetched(wants[0].r, folder);
      // The day it was read is the day it was downloaded, which a kept folder remembers.
      day = new Date(fs.statSync(file).mtimeMs).toLocaleDateString('sv');
      results = readAll(wants.map((w) => w.r), file, today);
    } catch (e) {
      results = wants.map(() => ({ error: e.message }));
    }
    wants.forEach((w, i) => {
      const { got, error } = results[i];
      if (error) failed.push(`${w.id}.${w.part}: ${error}`);
      else news.set(`${w.id}.${w.part}`, entry(w.part, w.r, got, day));
    });
  }

  // The goods in the recipes' order; a number not asked for, or not readable today, stays as it was.
  const goods = recipes.goods.map((g) => {
    const was = old.goods.find((x) => x.id === g.id) || {};
    const now = { id: g.id, name: `earth_market.good.${g.id}`, kind: g.kind };
    for (const p of PARTS) if (g[p] && (news.get(`${g.id}.${p}`) || was[p])) now[p] = news.get(`${g.id}.${p}`) || was[p];
    return now;
  }).filter((g) => PARTS.some((p) => g[p]));
  fs.mkdirSync(path.dirname(OUT), { recursive: true });
  fs.writeFileSync(OUT, text({ _comment: COMMENT, kinds: recipes.kinds, sources: sourceNames(goods, json(REGISTRY)), goods }));

  let changed = 0;
  for (const [key, e] of news) {
    const [id, p] = key.split('.');
    const was = ((old.goods.find((x) => x.id === id) || {})[p]) || {};
    const n = p === 'price' ? e.usd : e.amount;
    const o = p === 'price' ? was.usd : was.amount;
    if (n !== o || e.year !== was.year) {
      changed++;
      console.log(`  ${key}: ${o === undefined ? '' : `${o} (${was.year}) -> `}${n} ${p === 'price' ? `dollars per ${e.per}` : e.unit} (${e.year})`);
    }
  }
  if (!arg('--folder')) fs.rmSync(folder, { recursive: true, force: true });
  console.log(`data/market/earth.json: ${goods.length} goods; ${news.size} numbers read, ${changed} changed, ${failed.length} not readable`);
  for (const f of failed) console.error(`  NOT READ ${f}`);
  return failed.length ? 1 : 0;
}

module.exports = { whole, entry, text, problems, sourceNames, PARTS, COMMENT };

if (require.main === module) {
  try {
    process.exitCode = main(process.argv.slice(2));
  } catch (e) {
    console.error(e.message);
    process.exitCode = 1;
  }
}
