// The words of the game's CSV and RON data files (items, recipes, plants, quests), read out for
// scripts/i18n-translate.js and laid over again the way the desktop app does it as it loads a file:
// `table` in crates/humanity-core/src/i18n_texts.rs. Both are held to the "tables" cases of
// scripts/tests/fixtures/i18n-texts.json. docs/design/words-i18n.md, section 10.
'use strict';

/** The text of a CSV or RON file with each string `each(field, string)` answers for replaced. */
function layTable(file, text, each) {
  return file.endsWith('.csv') ? layCsv(text, each) : layRon(text, each);
}

function csvCells(record) {
  const cells = [];
  let start = 0;
  let quoted = false;
  for (let i = 0; i < record.length; i++) {
    if (record[i] === '"') quoted = !quoted;
    else if (record[i] === ',' && !quoted) { cells.push(record.slice(start, i)); start = i + 1; }
  }
  cells.push(record.slice(start));
  return cells;
}

function csvWords(cell) {
  const s = cell.trim();
  return s.length > 1 && s.startsWith('"') && s.endsWith('"') ? s.slice(1, -1).replace(/""/g, '"').trim() : s;
}

function layCsv(text, each) {
  let out = '';
  let header = null;
  let record = '';
  for (const line of text.split(/(?<=\n)/)) {
    if (!record && (!line.trim() || line.replace(/^\ufeff/, '').trimStart().startsWith('#'))) { out += line; continue; }
    record += line;
    if ((record.match(/"/g) || []).length % 2) continue;
    const body = record.replace(/[\r\n]+$/, '');
    const cells = csvCells(body);
    if (!header) {
      header = cells.map((c) => csvWords(c.replace(/^\ufeff/, '')));
      out += body;
    } else {
      out += cells.map((cell, i) => {
        const said = header[i] === undefined ? undefined : each(header[i], csvWords(cell));
        return typeof said === 'string' ? '"' + said.replace(/"/g, '""') + '"' : cell;
      }).join(',');
    }
    out += record.slice(body.length);
    record = '';
  }
  return out + record;
}

/**
 * What kind of thing each row of a CSV is, by its name: `name/Vest` is "clothing, top". A translator
 * who reads a name alone guesses ("Nut" is food or hardware). Two rows of one name give both kinds.
 */
function kindsOf(file, text) {
  const kinds = new Map();
  if (!file.endsWith('.csv')) return kinds;
  let row = {};
  const done = () => {
    const kind = [row.category, row.subcategory, row.type].filter(Boolean).join(', ').replace(/_/g, ' ');
    if (!row.name || !kind) return;
    const key = 'name/' + row.name;
    if (!kinds.has(key)) kinds.set(key, kind);
    else if (!kinds.get(key).split('; ').includes(kind)) kinds.set(key, kinds.get(key) + '; ' + kind);
  };
  layCsv(text, (field, words) => {
    if (field === 'id') { done(); row = {}; }
    row[field] = words;
  });
  done();
  return kinds;
}

/** What a RON string says, or null for one with an escape this does not know (left in English). */
function ronWords(quoted) {
  let known = quoted.length > 1 && quoted.endsWith('"');
  const said = quoted.slice(1, -1).replace(/\\([\s\S])/g, (_, c) => {
    if (c === 'n') return '\n';
    if (c !== '"' && c !== '\\' && c !== "'") known = false;
    return c;
  });
  return known ? said : null;
}

function layRon(text, each) {
  const token = /\/\/[^\n]*|\/\*[\s\S]*?(?:\*\/|$)|"(?:\\[\s\S]|[^"\\])*(?:"|$)|[A-Za-z0-9_]+/g;
  let field = '';
  return text.replace(token, (found, at) => {
    const first = found[0];
    if (first === '/') return found;
    const named = text.slice(at + found.length).trimStart().startsWith(':');
    if (first !== '"') {
      if (named) field = found;
      return found;
    }
    const words = named ? null : ronWords(found);
    const said = words === null ? undefined : each(field, words);
    return typeof said === 'string' ? '"' + said.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/\n/g, '\\n') + '"' : found;
  });
}

module.exports = { layTable, kindsOf };
