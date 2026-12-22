// READERS FOR EARTH'S REAL MARKET DATA (2026-12-21, docs/design/colonies.md rung 2). Each reader takes
// one source's published table and a recipe saying which number to pick, and gives the number with its
// year, or throws saying what it could not find. Nothing here fetches: scripts/market-data.js
// downloads, and these only read, so the tests can feed them the sources' own text
// (scripts/tests/market-data.test.js). The recipes are data: scripts/market-recipes.json.
//
// The rule they serve: a number in data/market/ was read at the source it names, on the day it says,
// never typed by hand or remembered. So a reader refuses rather than guesses: a row it cannot find, a
// cell that is not a number, two rows where one was expected, or a unit that is no longer the one the
// recipe names.

'use strict';

// ── Numbers and years ───────────────────────────────────────────────────────

/** A number as the sources print it: "1,900", "20.6", "0.1". Anything else (W for withheld, NA,
 *  "--", ">140") is not a number and gives null. Commas must part the digits in threes: the USGS
 *  PDFs glue a footnote's mark onto the number beside it ("8222,000" is footnote 8, then 222,000), and
 *  a number grouped wrongly is how that shows. */
function number(token) {
  const t = String(token).trim();
  if (!/^-?(\d{1,3}(,\d{3})+|\d+)?(\.\d+)?$/.test(t) || !/\d/.test(t)) return null;
  const n = Number(t.replace(/,/g, ''));
  return Number.isFinite(n) ? n : null;
}

/** A year as a table heads its column: "2024", or "2025e" for an estimate. */
function year(token) {
  const m = /^((?:19|20)\d\d)(e?)$/.exec(String(token).trim());
  return m ? { year: Number(m[1]), estimate: m[2] === 'e' } : null;
}

/** Whether a year's figure is a finished one on the day it is read, `months` after that year began: 12
 *  for a calendar year, 20 for a crop year that runs into the next August. The sources print
 *  projections for the years still running, and those are not what happened. */
function finished(y, months, today) {
  return new Date(today) >= new Date(Date.UTC(y, months, 1));
}

// ── Units ───────────────────────────────────────────────────────────────────

// Every measure a source prints, as how many of its kind's own unit it holds. The pound (avoirdupois),
// the troy ounce, the US gallon and the 42-gallon barrel are exact by definition; a bushel is a weight
// set per crop (corn 56 lb, wheat and soybeans 60 lb).
const LB = 0.45359237;
const GAL = 3.785411784;
const FT3 = 28.316846592;
const MEASURES = {
  // Mass, in kilograms.
  g: ['mass', 0.001], kg: ['mass', 1], t: ['mass', 1000], thousand_t: ['mass', 1e6], million_t: ['mass', 1e9],
  lb: ['mass', LB], million_lb: ['mass', 1e6 * LB], cwt: ['mass', 100 * LB], short_ton: ['mass', 2000 * LB],
  thousand_short_tons: ['mass', 2e6 * LB], ozt: ['mass', 0.0311034768], corn_bushel: ['mass', 56 * LB],
  wheat_bushel: ['mass', 60 * LB], soybean_bushel: ['mass', 60 * LB], thousand_bags_60kg: ['mass', 60000],
  // Volume, in litres.
  l: ['volume', 1], m3: ['volume', 1000], gal: ['volume', GAL], bbl: ['volume', 42 * GAL],
  thousand_bbl: ['volume', 42000 * GAL], thousand_ft3: ['volume', 1000 * FT3], billion_ft3: ['volume', 1e9 * FT3],
  billion_m3: ['volume', 1e12],
  // Energy, in kilowatt hours.
  kwh: ['energy', 1], billion_kwh: ['energy', 1e9],
  // Things counted.
  each: ['count', 1], dozen: ['count', 12], million: ['count', 1e6], million_dozen: ['count', 12e6],
};

/** `value` of the measure `from`, as the measure `to` ("lb" to "kg"). */
function convert(value, from, to) {
  const a = MEASURES[from];
  const b = MEASURES[to];
  if (!a || !b) throw new Error(`no measure called "${a ? to : from}"`);
  if (a[0] !== b[0]) throw new Error(`${from} is a ${a[0]} and ${to} a ${b[0]}: one cannot become the other`);
  return (value * a[1]) / b[1];
}

/** A price printed as `unit` ("cents_lb", "usd_t"), as US dollars per the measure `per`. */
function dollars(value, unit, per) {
  const m = /^(usd|cents)_(.+)$/.exec(unit);
  if (!m) throw new Error(`"${unit}" is not a price unit (usd_... or cents_...)`);
  // A price is per measure, so it converts the other way round.
  return ((m[1] === 'cents' ? value / 100 : value) / convert(1, m[2], per));
}

/** A year's amount printed as `unit`, as the measure `to`. A unit ending "_a_day" is a year's daily
 *  average, so it is multiplied by that year's days. */
function amount(value, unit, to, y) {
  const daily = /^(.+)_a_day$/.exec(unit);
  const days = daily ? (Date.UTC(y + 1, 0, 1) - Date.UTC(y, 0, 1)) / 86400000 : 1;
  return convert(value * days, daily ? daily[1] : unit, to);
}

/** Four significant figures: more than any of these averages is good for, and enough to check one. */
function rounded(n) {
  return Number(n.toPrecision(4));
}

// ── USGS Mineral Commodity Summaries (PDF text) ─────────────────────────────

/**
 * One chapter's text as `pdftotext -raw` gives it (each row on one line, in order). The recipe:
 *   data_in   a phrase the chapter's "(Data in ...)" line must hold, such as "million metric tons": the
 *             unit the recipe assumes; a chapter that changed its unit is refused.
 *   table     the heading the row comes after: "Salient Statistics", "World Mine Production".
 *   under     for a row whose words appear more than once ("Platinum"): the line it comes after.
 *   row       the start of the row's line: "World total (rounded)", "Price, dollars per troy ounce".
 *   column    which year column, 1 first; "last" for the last.
 *   footnote  the footnote's digits the PDF glues to the front of the row's numbers, if it does.
 * Gives { value, year, estimate, line }, the year from the column's heading. A number more than twice
 * or less than half its neighbour (the same row, the year beside it) is refused: that is what a glued
 * footnote looks like when the digits still group in threes ("925,000,000").
 */
function usgs(text, recipe) {
  const lines = String(text).replace(/\r/g, '').split('\n').map((l) => l.trim());
  const dataIn = lines.find((l) => /^\[?\(?Data in /.test(l));
  if (!dataIn) throw new Error('no "(Data in ...)" line: is this a Mineral Commodity Summaries chapter?');
  if (recipe.data_in && !dataIn.includes(recipe.data_in)) {
    throw new Error(`the chapter's unit line says ${JSON.stringify(dataIn)}, not "${recipe.data_in}": its unit changed`);
  }
  const start = lines.findIndex((l) => l.startsWith(recipe.table));
  if (start < 0) throw new Error(`no table headed "${recipe.table}"`);
  // The years head the table: on its heading line (Salient Statistics) or on the first line below it
  // that is years and nothing else (World Production's "2024 2025e 2024 2025e", after a few lines on
  // what was revised), sometimes with the reserves' headings after them.
  let years = [];
  let at = start;
  for (let i = start; i < Math.min(lines.length, start + 14) && !years.length; i++) {
    const tokens = lines[i].split(/\s+/);
    const found = tokens.map(year);
    if (i === start) years = found.filter(Boolean).length >= 2 && /:\d*$/.test(tokens[found.findIndex(Boolean) - 1] || '') ? found.filter(Boolean) : [];
    else if (found[0] && found[1]) years = found.slice(0, found.findIndex((y) => !y) < 0 ? found.length : found.findIndex((y) => !y));
    at = i;
  }
  if (!years.length) throw new Error(`no years heading the table "${recipe.table}"`);
  // Some chapters put the "e" for estimated on the column's heading ("Mine productione") and not on its
  // year.
  if (lines.slice(start, at).some((l) => /productione\b/i.test(l))) years = years.map((y) => ({ ...y, estimate: true }));
  if (recipe.under) {
    const u = lines.findIndex((l, i) => i > at && l.startsWith(recipe.under));
    if (u < 0) throw new Error(`no line "${recipe.under}" in the table "${recipe.table}"`);
    at = u;
  }
  const rowAt = lines.findIndex((l, i) => i > at && l.startsWith(recipe.row));
  if (rowAt < 0) throw new Error(`no row "${recipe.row}" in the table "${recipe.table}"`);
  let line = lines[rowAt];
  let tokens = line.slice(recipe.row.length).trim().split(/\s+/).filter(Boolean);
  // A long label pushes its numbers onto the next line (lithium's price).
  if (tokens.length < years.length) {
    line = `${line} ${lines[rowAt + 1] || ''}`.trim();
    tokens = line.slice(recipe.row.length).trim().split(/\s+/).filter(Boolean);
  }
  if (tokens.length < years.length) throw new Error(`the row "${line}" has fewer cells than the ${years.length} years heading it`);
  // The world's rows go on past the years (reserves), so they read from the left; the US rows can have a
  // footnote's mark after the label ("cents per pound5 138.5 ..."), so they read from the right.
  const cells = recipe.table.startsWith('Salient') ? tokens.slice(-years.length) : tokens.slice(0, years.length);
  const read = (i) => {
    let t = cells[i];
    if (recipe.footnote) {
      if (!t.startsWith(recipe.footnote)) throw new Error(`the row "${line}" no longer has footnote ${recipe.footnote} glued to "${t}": read the chapter again`);
      t = t.slice(recipe.footnote.length);
    }
    const e = /^e(?=\d)/.test(t);
    return { value: number(e ? t.slice(1) : t), estimate: e };
  };
  const col = recipe.column === 'last' ? years.length : Number(recipe.column);
  if (!(col >= 1 && col <= years.length)) throw new Error(`column ${recipe.column} is outside the table's ${years.length} columns`);
  const got = read(col - 1);
  if (got.value === null) throw new Error(`the row "${line}" has no number in column ${col} ("${cells[col - 1]}")`);
  const beside = col > 1 && years[col - 2].year === years[col - 1].year - 1 ? read(col - 2).value : null;
  if (beside !== null && (got.value > beside * 2 || got.value < beside / 2)) {
    throw new Error(`the row "${line}" jumps from ${beside} to ${got.value} in a year: a footnote's mark is probably glued to one of them`);
  }
  return { value: got.value, year: years[col - 1].year, estimate: got.estimate || years[col - 1].estimate, line };
}

// ── Tables of comma-separated values ────────────────────────────────────────

/** One line of a CSV as its cells: quotes round a cell, "" for a quote inside one. */
function cells(line) {
  const out = [];
  let cell = '';
  let quoted = false;
  for (let i = 0; i < line.length; i++) {
    const c = line[i];
    if (quoted) {
      if (c !== '"') cell += c;
      else if (line[i + 1] === '"') { cell += '"'; i++; } else quoted = false;
    } else if (c === '"') quoted = true;
    else if (c === ',') { out.push(cell); cell = ''; } else cell += c;
  }
  out.push(cell);
  return out;
}

/**
 * Picks one number out of a CSV fed to it a line at a time (the biggest is 202 MB, so several pickers
 * share one pass). The recipe:
 *   where      the cells a row must hold, exactly: { "Commodity_Code": "0410000", ... }. The unit's
 *              column belongs here, so a source that changes its unit is refused, not misread.
 *   not        cells a row must not hold: { "Country_Code": ["US"] }.
 *   year       the column holding the year; year_like: a pattern whose first group is the year in it.
 *   value      the column holding the number.
 *   finished   months after a year begins before its figure is final (12, or 20 for a crop year).
 *   many       "sum" adds a year's rows (one per country); "months" averages the year's months, of
 *              which one may be missing (no shop prices were gathered in October 2025) and the
 *              answer then says how many there were. Without it a year must have exactly one row.
 * done() gives { value, year } for the newest finished year, and months where some are missing.
 */
function csvPicker(recipe, today) {
  let at = null;
  const byYear = new Map();
  // The longest wanted cell is looked for in the raw line first: most lines are not wanted, and parsing
  // two million of them twenty times is what would be slow.
  const needle = Object.values(recipe.where).filter((v) => !v.includes('"')).sort((a, b) => b.length - a.length)[0];
  const like = recipe.year_like ? new RegExp(recipe.year_like) : /^(\d{4})$/;
  return {
    line(raw) {
      if (at === null) {
        const head = cells(raw.replace(/^\uFEFF/, ''));
        at = Object.fromEntries(head.map((h, i) => [h, i]));
        for (const c of [...Object.keys(recipe.where), recipe.year, recipe.value]) {
          if (at[c] === undefined) throw new Error(`the table has no column "${c}" (it has ${head.join(', ')})`);
        }
        return;
      }
      if (needle && !raw.includes(needle)) return;
      const row = cells(raw);
      for (const [c, v] of Object.entries(recipe.where)) if (row[at[c]] !== v) return;
      for (const [c, vs] of Object.entries(recipe.not || {})) if (vs.includes(row[at[c]])) return;
      const y = like.exec(row[at[recipe.year]]);
      const v = number(row[at[recipe.value]]);
      if (!y || v === null || !finished(Number(y[1]), recipe.finished || 12, today)) return;
      const k = Number(y[1]);
      if (!byYear.has(k)) byYear.set(k, []);
      byYear.get(k).push(v);
    },
    done() {
      if (!byYear.size) throw new Error(`no finished year has a row with ${JSON.stringify(recipe.where)}`);
      const newest = Math.max(...byYear.keys());
      const vs = byYear.get(newest);
      const total = vs.reduce((a, b) => a + b, 0);
      if (recipe.many === 'sum') return { value: total, year: newest };
      if (recipe.many === 'months') {
        if (vs.length < 11 || vs.length > 12) throw new Error(`${newest} has ${vs.length} months of ${JSON.stringify(recipe.where)}, not 11 or 12`);
        return { value: total / vs.length, year: newest, ...(vs.length < 12 ? { months: vs.length } : {}) };
      }
      if (vs.length !== 1) throw new Error(`${newest} has ${vs.length} rows with ${JSON.stringify(recipe.where)}, not one: say more in the recipe's "where"`);
      return { value: vs[0], year: newest };
    },
  };
}

/** csvPicker over a whole text. */
function csv(text, recipe, today) {
  const p = csvPicker(recipe, today);
  for (const l of String(text).split(/\r?\n/)) if (l) p.line(l);
  return p.done();
}

// ── Spreadsheets ────────────────────────────────────────────────────────────

const ENTITIES = { '&amp;': '&', '&lt;': '<', '&gt;': '>', '&quot;': '"', '&apos;': "'" };
const plain = (s) => s.replace(/&(?:amp|lt|gt|quot|apos);/g, (e) => ENTITIES[e]);
const texts = (xml) => plain([...xml.matchAll(/<t(?:\s[^>]*)?>([^<]*)<\/t>/g)].map((m) => m[1]).join(''));

/** One sheet of an .xlsx (its zip entries, as intake-contribution.js's readZip gives them) as rows of
 *  { A: "text", B: "2025" }, the row's number as `row`. */
function sheet(entries, name) {
  const file = (n) => {
    const e = entries.find((x) => x.name === n);
    return e ? e.read().toString('utf8') : null;
  };
  const book = file('xl/workbook.xml');
  if (!book) throw new Error('not a spreadsheet (no xl/workbook.xml)');
  const sheets = [...book.matchAll(/<sheet ([^>]*)\/?>/g)].map((m) => ({ name: plain(/name="([^"]*)"/.exec(m[1])[1]), id: /r:id="([^"]*)"/.exec(m[1])[1] }));
  const it = sheets.find((s) => s.name === name);
  if (!it) throw new Error(`no sheet "${name}" (it has ${sheets.map((s) => s.name).join(', ')})`);
  const rel = [...file('xl/_rels/workbook.xml.rels').matchAll(/<Relationship ([^>]*)>/g)].map((m) => m[1]).find((a) => a.includes(`Id="${it.id}"`));
  const target = /Target="\/?(?:xl\/)?([^"]*)"/.exec(rel)[1];
  const shared = [...(file('xl/sharedStrings.xml') || '').matchAll(/<si>([\s\S]*?)<\/si>/g)].map((m) => texts(m[1]));
  return [...file(`xl/${target}`).matchAll(/<row ([^>]*)>([\s\S]*?)<\/row>/g)].map(([, attrs, body]) => {
    const row = { row: Number(/(?:^|\s)r="(\d+)"/.exec(attrs)[1]) };
    for (const [, col, a, inner] of body.matchAll(/<c r="([A-Z]+)\d+"([^>]*?)(?:\/>|>([\s\S]*?)<\/c>)/g)) {
      if (inner === undefined) continue;
      const v = /<v>([^<]*)<\/v>/.exec(inner);
      const text = /t="s"/.test(a) && v ? shared[Number(v[1])] : /t="inlineStr"/.test(a) ? texts(inner) : v ? plain(v[1]) : '';
      if (text !== '') row[col] = text;
    }
    return row;
  });
}

/**
 * Picks one number out of a spreadsheet's sheet. The recipe:
 *   sheet     its name; expect: cells that must hold these words ({ "G2": "dollars per bushel" }), so a
 *             moved column or a changed unit is refused.
 *   where     the cells a row must hold, by column letter ({ "A": "All wheat" }).
 *   year      the column holding the year (year_like as csvPicker's), or year_cell for a sheet whose
 *             columns are the years ("B3").
 *   value     the column holding the number; finished as csvPicker's.
 */
function xlsx(entries, recipe, today) {
  const rows = sheet(entries, recipe.sheet);
  const cell = (ref) => {
    const m = /^([A-Z]+)(\d+)$/.exec(ref);
    return (rows.find((r) => r.row === Number(m[2])) || {})[m[1]] || '';
  };
  for (const [ref, words] of Object.entries(recipe.expect || {})) {
    if (!cell(ref).includes(words)) throw new Error(`cell ${ref} says ${JSON.stringify(cell(ref))}, not "${words}": the sheet changed`);
  }
  const like = recipe.year_like ? new RegExp(recipe.year_like) : /^(\d{4})$/;
  let best = null;
  for (const r of rows) {
    if (Object.entries(recipe.where || {}).some(([c, v]) => r[c] !== v)) continue;
    const y = like.exec(recipe.year_cell ? cell(recipe.year_cell) : r[recipe.year] || '');
    const v = number(r[recipe.value] === undefined ? '' : String(Number(r[recipe.value])));
    if (!y || v === null || !finished(Number(y[1]), recipe.finished || 12, today)) continue;
    if (best && best.year === Number(y[1])) throw new Error(`${best.year} has two rows in "${recipe.sheet}"`);
    if (!best || Number(y[1]) > best.year) best = { value: v, year: Number(y[1]) };
  }
  if (!best) throw new Error(`no finished year in the sheet "${recipe.sheet}" has a number in column ${recipe.value}`);
  return best;
}

// ── Two reports with their own shapes ───────────────────────────────────────

/** The Federal Reserve's G.17 release, "Table 3 Motor Vehicle Assemblies" (a web page): vehicles put
 *  together in the United States, in millions, by kind. Its first column of numbers is last year's
 *  average ("2025 Average") of the monthly rates, each already a rate for a whole year. Gives the row
 *  `recipe.row` names. */
function fedAssemblies(html, recipe, today) {
  const text = (s) => s.replace(/<[^>]*>/g, ' ').replace(/&nbsp;/g, ' ').replace(/\s+/g, ' ').trim();
  const start = String(html).search(/<h\d[^>]*>Table 3 Motor Vehicle Assemblies</);
  const table = start < 0 ? '' : String(html).slice(start, String(html).indexOf('</table>', start));
  if (!table) throw new Error('no "Table 3 Motor Vehicle Assemblies"');
  if (!text(table).includes('Millions of units, seasonally adjusted annual rate')) throw new Error('Table 3 no longer says "Millions of units, seasonally adjusted annual rate"');
  const rows = table.split(/<tr[^>]*>/).slice(1).map((r) => [...r.matchAll(/<t[hd][^>]*>([\s\S]*?)<\/t[hd]>/g)].map((c) => text(c[1])));
  const head = /^(\d{4}) Average$/.exec(rows[0][1] || '');
  if (!head) throw new Error(`the first column of numbers is "${rows[0][1]}", not a year's average`);
  const y = Number(head[1]);
  if (!finished(y, 12, today)) throw new Error(`${y} is not over`);
  const found = rows.filter((r) => r[0] === recipe.row);
  if (found.length !== 1) throw new Error(`${found.length} rows called "${recipe.row}"`);
  const value = number(found[0][1]);
  if (value === null) throw new Error(`"${recipe.row}" has "${found[0][1]}" for ${y}, not a number`);
  return { value, year: y };
}

/** The Census Bureau's FT-900A for December, Exhibit 1: the year's steel imports, in tonnes and in
 *  thousands of dollars. Gives { value: dollars a tonne, year }, the one divided by the other. */
function censusSteel(text) {
  const lines = String(text).replace(/\r/g, '').split('\n').map((l) => l.trim());
  const unit = lines.findIndex((l) => l.startsWith('Quantity in metric tons/value in thousands of dollars'));
  if (unit < 0) throw new Error('Exhibit 1 no longer says "Quantity in metric tons/value in thousands of dollars"');
  const m = /((?:19|20)\d\d) Final ((?:19|20)\d\d) Final$/.exec(lines.slice(unit, unit + 4).find((l) => / Final$/.test(l) && /\d{4} Final/.test(l)) || '');
  if (!m) throw new Error('Exhibit 1 has no whole year marked "Final": only December\'s report does');
  const row = lines.slice(unit).find((l) => l.startsWith('Total Selected Commodities'));
  if (!row) throw new Error('Exhibit 1 has no row "Total Selected Commodities"');
  const last = row.split(/\s+/).slice(-4).map(number);
  if (last.some((n) => n === null)) throw new Error(`the row "${row}" does not end in four numbers`);
  return { value: (last[1] * 1000) / last[0], year: Number(m[1]), line: row };
}

module.exports = {
  number, year, finished, MEASURES, convert, dollars, amount, rounded, usgs, cells, csvPicker, csv, sheet, xlsx, fedAssemblies, censusSteel,
};
