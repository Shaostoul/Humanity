// The Library's catalog of things, on the website (2026-12-08, docs/design/library-catalog.md,
// rung 1): the twin of the desktop app's src/gui/pages/library/things.rs (the model),
// things_view.rs (the list in three views) and things_entry.rs (one thing's entry). It reads the
// SAME files, data/things/categories.csv and data/things/columns.csv and then every list's own
// CSV, by the same rules, and lists the same things in the same order: the small catalog in
// tests/fixtures/catalog/ and its expected.json hold both apps to one answer
// (scripts/tests/library-things-web.test.js and the native things_tests.rs).
//
// Nothing here writes a word about a thing: an entry shows the data's values and the data's
// sentence. The words around them are keys in data/i18n/en.json (things.*). The DOM is built with
// createElement and textContent only, never innerHTML.
(function (root) {
  'use strict';

  var CATEGORIES_FILE = 'things/categories.csv';
  var COLUMNS_FILE = 'things/columns.csv';

  // ── Reading a table, as the game reads it ──────────────────────────────────────────────────

  /** A data CSV as {headers, rows}: a byte-order mark dropped, `#` lines and blank lines skipped,
   *  quoted cells unquoted, every cell trimmed, a short row padded (humanity_core's parse_csv). */
  function parseCsv(text) {
    text = String(text || '').replace(/^﻿/, '');
    var kept = text.split(/\r?\n/).filter(function (l) { return l.trim() && !/^\s*#/.test(l); }).join('\n');
    var records = [];
    var row = [];
    var cell = '';
    var quoted = false;
    for (var i = 0; i < kept.length; i++) {
      var c = kept[i];
      if (quoted) {
        if (c === '"') {
          if (kept[i + 1] === '"') { cell += '"'; i++; } else { quoted = false; }
        } else {
          cell += c;
        }
      } else if (c === '"') {
        quoted = true;
      } else if (c === ',') {
        row.push(cell.trim()); cell = '';
      } else if (c === '\n') {
        row.push(cell.trim()); records.push(row); row = []; cell = '';
      } else {
        cell += c;
      }
    }
    if (cell.length || row.length) { row.push(cell.trim()); records.push(row); }
    if (!records.length || records[0].every(function (h) { return !h; })) return null;
    var headers = records[0];
    var rows = records.slice(1).map(function (r) {
      var out = r.slice(0, headers.length);
      while (out.length < headers.length) out.push('');
      return out;
    });
    return { headers: headers, rows: rows };
  }

  function col(table, name) { return table ? table.headers.indexOf(name) : -1; }

  /** `column=value | column=start* | column=*` conditions. */
  function conds(cellText) {
    return String(cellText || '').split('|').map(function (c) {
      var at = c.indexOf('=');
      return at < 0 ? null : { field: c.slice(0, at).trim(), pattern: c.slice(at + 1).trim() };
    }).filter(function (c) { return c && c.field; });
  }
  function holds(cond, value) {
    if (cond.pattern === '*') return value !== '';
    if (cond.pattern.slice(-1) === '*') return value.indexOf(cond.pattern.slice(0, -1)) === 0;
    return value === cond.pattern;
  }

  /** A number in a cell, when it is one (Rust's f64 parse, finite only). */
  function number(cellText) {
    var c = String(cellText || '').trim();
    if (!/^[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?$/.test(c)) return null;
    var v = Number(c);
    return isFinite(v) ? v : null;
  }

  /** The Library's sort key for a name: lower case, a leading The, A or An set aside. */
  function titleSortKey(title) {
    var t = String(title || '').trim().toLowerCase();
    var arts = ['the ', 'a ', 'an '];
    for (var i = 0; i < arts.length; i++) {
      if (t.indexOf(arts[i]) === 0) return t.slice(arts[i].length).replace(/^\s+/, '');
    }
    return t;
  }

  function cmp(a, b) { return a < b ? -1 : a > b ? 1 : 0; }

  /** A column's values: a link's ids (the `part`th piece of each `id:amount` value), a list's
   *  words, else the cell itself; empty pieces left out. */
  function values(column, cellText) {
    var c = String(cellText || '').trim();
    if (!c) return [];
    var pieces = column.split ? c.split(column.split) : [c];
    return pieces.map(function (p) {
      if (column.kind === 'link' && column.split !== ':') {
        var parts = p.split(':');
        return parts[column.part] !== undefined ? parts[column.part] : '';
      }
      return p;
    }).map(function (p) { return p.trim(); }).filter(function (p) { return p; });
  }

  // ── The catalog ────────────────────────────────────────────────────────────────────────────

  /** Read the catalog through `read(rel)` (a path under data/ to its text, or null). `say[rel]`, where
   *  a file has words in the reader's language, turns (column, English) into them (i18n.table). */
  function load(read, say) {
    var out = { categories: [], index: [], back: {}, problems: [] };
    function inLanguage(rel, table) {
      var words = say && say[rel];
      if (words && table) table.rows = table.rows.map(function (r) { return r.map(function (c, i) { return c && words(table.headers[i], c); }); });
      return table;
    }
    var catText = read(CATEGORIES_FILE);
    var cats = catText == null ? null : parseCsv(catText);
    if (!cats) { out.problems.push('data/' + CATEGORIES_FILE); return out; }
    var colText = read(COLUMNS_FILE);
    var cols = colText == null ? { headers: [], rows: [] } : (inLanguage(COLUMNS_FILE, parseCsv(colText)) || { headers: [], rows: [] });
    function get(t, r, name) { var i = col(t, name); return i >= 0 && r[i] !== undefined ? r[i] : ''; }
    cats.rows.forEach(function (r) {
      var id = get(cats, r, 'id');
      if (!id || out.categories.some(function (c) { return c.id === id; })) return;
      var file = get(cats, r, 'file');
      var text = read(file);
      var table = text == null ? null : inLanguage(file, parseCsv(text));
      var problem = table ? null : 'data/' + file;
      if (problem) out.problems.push(problem);
      var columns = cols.rows.filter(function (c) { return get(cols, c, 'category') === id; }).map(function (c) {
        var kind = get(cols, c, 'kind');
        var pair = get(cols, c, 'pair');
        var dot = pair.indexOf('.');
        var side = get(cols, c, 'side');
        return {
          field: get(cols, c, 'field'),
          unit: get(cols, c, 'unit'),
          kind: ['number', 'flag', 'list', 'link'].indexOf(kind) >= 0 ? kind : 'text',
          link: get(cols, c, 'link') || null,
          linkCat: null,
          split: get(cols, c, 'split').charAt(0) || null,
          part: parseInt(get(cols, c, 'part'), 10) || 0,
          table: get(cols, c, 'table') === 'y',
          side: side === 'real' || side === 'game' ? side : 'either',
          inherit: get(cols, c, 'inherit') === 'y',
          pair: dot >= 0 ? [pair.slice(0, dot), pair.slice(dot + 1)] : null,
        };
      });
      if (table) {
        columns.forEach(function (c) {
          if (col(table, c.field) < 0) out.problems.push('data/' + COLUMNS_FILE + ': ' + id + '.' + c.field);
        });
      }
      out.categories.push({
        id: id,
        shelf: get(cats, r, 'shelf'),
        file: file,
        key: get(cats, r, 'key') || 'id',
        name: get(cats, r, 'name'),
        text: get(cats, r, 'text'),
        group: get(cats, r, 'group'),
        sub: get(cats, r, 'sub'),
        listed: get(cats, r, 'listed') !== 'no',
        joins: get(cats, r, 'joins') || null,
        skipWhen: conds(get(cats, r, 'skip_when')),
        madeUpWhen: conds(get(cats, r, 'made_up_when')),
        columns: columns,
        table: table || { headers: [], rows: [] },
        things: [],
        problem: problem,
      });
    });
    buildThings(out);
    resolveLinks(out);
    markMadeUp(out);
    buildBackLinks(out);
    return out;
  }

  function category(things, id) {
    for (var i = 0; i < things.categories.length; i++) if (things.categories[i].id === id) return i;
    return -1;
  }
  function rowCell(cat, row, name) {
    var i = col(cat.table, name);
    return i >= 0 && cat.table.rows[row] ? cat.table.rows[row][i] || '' : '';
  }
  function thing(things, r) { return things.categories[r.cat].things[r.thing]; }
  function cell(things, r, field) {
    var cat = things.categories[r.cat];
    return rowCell(cat, cat.things[r.thing].row, field);
  }
  function find(things, catId, key) {
    var c = category(things, catId);
    if (c < 0) return null;
    var t = things.index[c][key];
    return t === undefined ? null : { cat: c, thing: t };
  }
  function column(cat, field) {
    for (var i = 0; i < cat.columns.length; i++) if (cat.columns[i].field === field) return cat.columns[i];
    return null;
  }

  function buildThings(things) {
    things.categories.forEach(function (cat) {
      var keyCol = col(cat.table, cat.key);
      var list = [];
      var index = Object.create(null);
      if (keyCol < 0 && !cat.problem) things.problems.push('data/' + cat.file + ': ' + cat.key);
      cat.table.rows.forEach(function (row, ri) {
        var at = function (name) { var i = col(cat.table, name); return i >= 0 ? row[i] || '' : ''; };
        if (cat.skipWhen.some(function (c) { return holds(c, at(c.field)); })) return;
        var key = keyCol >= 0 ? row[keyCol] : '';
        if (!key) return;
        if (index[key] !== undefined) { things.problems.push('data/' + cat.file + ': ' + key); return; }
        index[key] = list.length;
        list.push({
          row: ri,
          key: key,
          name: cat.name.indexOf('.') >= 0 ? '' : at(cat.name),
          text: cat.text.indexOf('.') >= 0 ? '' : at(cat.text),
          group: at(cat.group),
          sub: at(cat.sub),
          madeUp: cat.madeUpWhen.some(function (c) { return holds(c, at(c.field)); }),
          hay: '',
          sortName: '',
        });
      });
      cat.things = list;
      things.index.push(index);
    });
    things.categories.forEach(function (cat) {
      [true, false].forEach(function (isName) {
        var spec = isName ? cat.name : cat.text;
        var dot = spec.indexOf('.');
        if (dot < 0) return;
        var src = category(things, spec.slice(0, dot));
        if (src < 0) return;
        var field = spec.slice(dot + 1);
        cat.things.forEach(function (t) {
          var i = things.index[src][t.key];
          var v = i === undefined ? '' : rowCell(things.categories[src], things.categories[src].things[i].row, field);
          if (isName) t.name = v; else t.text = v;
        });
      });
      cat.things.forEach(function (t) {
        if (!t.name) t.name = t.key;
        t.hay = (t.name + ' ' + t.key + ' ' + t.group + ' ' + t.sub + ' ' + valueWord(cat.group, t.group) + ' ' + valueWord(cat.sub, t.sub) + ' ' + t.text).toLowerCase();
        t.sortName = titleSortKey(t.name);
      });
    });
  }

  function resolveLinks(things) {
    things.categories.forEach(function (cat) {
      cat.columns.forEach(function (c) {
        var i = c.link ? category(things, c.link) : -1;
        c.linkCat = i >= 0 ? i : null;
        if (c.kind === 'link' && c.linkCat === null) things.problems.push('data/' + COLUMNS_FILE + ': ' + cat.id + '.' + c.field);
      });
    });
  }

  function markMadeUp(things) {
    for (var pass = 0; pass < 4; pass++) {
      var namers = Object.create(null);
      things.categories.forEach(function (cat) {
        cat.columns.filter(function (c) { return c.inherit && c.kind === 'link' && c.linkCat !== null; }).forEach(function (c) {
          cat.things.forEach(function (t) {
            values(c, rowCell(cat, t.row, c.field)).forEach(function (id) {
              var ti = things.index[c.linkCat][id];
              if (ti === undefined) return;
              var k = c.linkCat + '/' + ti;
              namers[k] = (namers[k] === undefined ? true : namers[k]) && t.madeUp;
            });
          });
        });
      });
      var changed = false;
      Object.keys(namers).forEach(function (k) {
        var p = k.split('/');
        var t = things.categories[+p[0]].things[+p[1]];
        if (namers[k] && !t.madeUp) { t.madeUp = true; changed = true; }
      });
      if (!changed) break;
    }
    things.categories.forEach(function (cat) {
      var base = cat.joins ? category(things, cat.joins) : -1;
      if (base < 0) return;
      cat.things.forEach(function (t) {
        var bi = things.index[base][t.key];
        if (bi !== undefined) t.madeUp = things.categories[base].things[bi].madeUp;
      });
    });
  }

  function refKey(r) { return r.cat + '/' + r.thing; }

  function buildBackLinks(things) {
    var back = Object.create(null);
    things.categories.forEach(function (cat, ci) {
      cat.columns.forEach(function (c, k) {
        if (c.linkCat === null) return;
        cat.things.forEach(function (t, ti) {
          var seen = Object.create(null);
          values(c, rowCell(cat, t.row, c.field)).forEach(function (id) {
            var to = things.index[c.linkCat][id];
            if (to === undefined || seen[to]) return;
            seen[to] = true;
            var key = c.linkCat + '/' + to;
            (back[key] = back[key] || []).push({ from: { cat: ci, thing: ti }, column: k });
          });
        });
      });
    });
    things.back = back;
  }

  /** A link cell's ids, each with the entry it opens (null: no list holds it). */
  function links(things, r, c) {
    return values(c, cell(things, r, c.field)).map(function (id) {
      var t = c.linkCat === null ? undefined : things.index[c.linkCat][id];
      return { id: id, to: t === undefined ? null : { cat: c.linkCat, thing: t } };
    });
  }

  /** The same thing in every list sharing its ids, itself first. */
  function sameThing(things, r) {
    var key = thing(things, r).key;
    var joins = things.categories[r.cat].joins;
    var base = joins && category(things, joins) >= 0 ? category(things, joins) : r.cat;
    var out = [r];
    things.categories.forEach(function (cat, ci) {
      if (ci === r.cat) return;
      var shares = ci === base || (cat.joins && category(things, cat.joins) === base);
      if (shares && things.index[ci][key] !== undefined) out.push({ cat: ci, thing: things.index[ci][key] });
    });
    return out;
  }

  /** Every row naming this thing (or the same thing in a list sharing its ids). */
  function backLinks(things, r) {
    var out = [];
    sameThing(things, r).forEach(function (s) { (things.back[refKey(s)] || []).forEach(function (b) { out.push(b); }); });
    return out;
  }

  /** The paired list's rows whose paired column names any id this row's column names. */
  function pairs(things, r, c) {
    if (!c.pair) return [];
    var pc = category(things, c.pair[0]);
    if (pc < 0) return [];
    var pcol = column(things.categories[pc], c.pair[1]);
    if (!pcol) return [];
    var mine = values(c, cell(things, r, c.field));
    if (!mine.length) return [];
    var cat = things.categories[pc];
    var out = [];
    cat.things.forEach(function (t, ti) {
      if (pc === r.cat && ti === r.thing) return;
      if (values(pcol, rowCell(cat, t.row, c.pair[1])).some(function (v) { return mine.indexOf(v) >= 0; })) out.push({ cat: pc, thing: ti });
    });
    out.sort(function (a, b) { return cmp(thing(things, a).sortName, thing(things, b).sortName); });
    return out;
  }

  /** A number's place among others of its kind (same list, same kind), or null. */
  function range(things, r, field) {
    var value = number(cell(things, r, field));
    if (value === null) return null;
    var cat = things.categories[r.cat];
    var group = thing(things, r).group;
    var min = Infinity, max = -Infinity, count = 0;
    cat.things.forEach(function (t) {
      if (group && t.group !== group) return;
      var v = number(rowCell(cat, t.row, field));
      if (v === null) return;
      min = Math.min(min, v); max = Math.max(max, v); count++;
    });
    return count >= 2 && max > min ? { value: value, min: min, max: max, count: count } : null;
  }

  function groups(things, ci, madeUp) {
    var out = [];
    things.categories[ci].things.forEach(function (t) {
      if (t.madeUp !== madeUp || !t.group) return;
      var hit = out.filter(function (g) { return g[0] === t.group; })[0];
      if (hit) hit[1]++; else out.push([t.group, 1]);
    });
    return out;
  }

  function count(things, ci, madeUp) {
    return things.categories[ci].things.filter(function (t) { return t.madeUp === madeUp; }).length;
  }

  function shownWithBase(things, ci, t) {
    var joins = things.categories[ci].joins;
    var base = joins ? category(things, joins) : -1;
    return base >= 0 && things.categories[base].listed && things.index[base][t.key] !== undefined;
  }

  /** How many things "All" shows, real or made up: every listed list, a joined row once. */
  function countAll(things, madeUp) {
    var n = 0;
    things.categories.forEach(function (c, ci) {
      if (!c.listed) return;
      c.things.forEach(function (t) { if (t.madeUp === madeUp && !shownWithBase(things, ci, t)) n++; });
    });
    return n;
  }

  function refCmp(a, b) { return a.cat - b.cat || a.thing - b.thing; }

  /** THE ORDER EVERY VIEW SHOWS (Things::visible): `q` is {text, category (index or null),
   *  group, madeUp, sort ('best' | 'name' | 'list' | 'kind' | 'field:<column>'), descending}. */
  function visible(things, q) {
    var full = String(q.text || '').trim().toLowerCase();
    var words = full.split(/\s+/).filter(function (w) { return w; });
    var madeUp = !!q.madeUp;
    var hasCat = q.category !== null && q.category !== undefined;
    var out = [];
    things.categories.forEach(function (cat, ci) {
      if (hasCat ? q.category !== ci : !cat.listed) return;
      cat.things.forEach(function (t, ti) {
        if (t.madeUp !== madeUp) return;
        if (!hasCat && shownWithBase(things, ci, t)) return;
        if (hasCat && q.group && t.group !== q.group) return;
        if (!words.every(function (w) { return t.hay.indexOf(w) >= 0; })) return;
        out.push({ cat: ci, thing: ti });
      });
    });
    function score(r) {
      if (!full) return 0;
      var n = thing(things, r).name.toLowerCase();
      if (n === full) return 0;
      if (n.indexOf(full) === 0) return 1;
      if (n.indexOf(full) >= 0) return 2;
      if (words.every(function (w) { return n.indexOf(w) >= 0; })) return 3;
      return 4;
    }
    function byName(a, b) { return cmp(thing(things, a).sortName, thing(things, b).sortName) || refCmp(a, b); }
    var sort = q.sort || 'best';
    var field = sort.indexOf('field:') === 0 ? sort.slice(6) : null;
    if (sort === 'best') {
      out.sort(function (a, b) { return score(a) - score(b) || byName(a, b); });
    } else if (sort === 'name') {
      out.sort(byName);
    } else if (sort === 'list') {
      out.sort(function (a, b) { return a.cat - b.cat || byName(a, b); });
    } else if (sort === 'kind') {
      out.sort(function (a, b) {
        var ga = thing(things, a).group, gb = thing(things, b).group;
        return (!ga - !gb) || cmp(ga.toLowerCase(), gb.toLowerCase()) || byName(a, b);
      });
    } else if (field) {
      var c = hasCat ? column(things.categories[q.category], field) : null;
      if (c && c.kind === 'number') {
        out.sort(function (a, b) {
          var x = number(cell(things, a, field)), y = number(cell(things, b, field));
          if (x !== null && y !== null) return (x - y) || byName(a, b);
          if (x !== null) return -1;
          if (y !== null) return 1;
          return byName(a, b);
        });
      } else {
        out.sort(function (a, b) {
          var x = cell(things, a, field).toLowerCase(), y = cell(things, b, field).toLowerCase();
          return (!x - !y) || cmp(x, y) || byName(a, b);
        });
      }
    }
    if (q.descending) {
      var keepLast = function (r) {
        if (field) return !cell(things, r, field).trim();
        if (sort === 'kind') return !thing(things, r).group;
        return false;
      };
      var have = out.filter(function (r) { return !keepLast(r); }).reverse();
      out = have.concat(out.filter(keepLast));
    }
    return out;
  }

  // ── Words ──────────────────────────────────────────────────────────────────────────────────

  function w(key, vars) { return root.i18n && root.i18n.t ? root.i18n.t(key, vars) : key; }
  function has(key) { return !!(root.i18n && root.i18n.has && root.i18n.has(key)); }
  function hint(el, key) {
    if (root.i18n && root.i18n.hint) root.i18n.hint(el, key);
    return el;
  }
  function catWord(id) { return has('things.cat.' + id) ? w('things.cat.' + id) : id; }
  function fieldWord(cat, field) {
    if (has('things.field.' + cat + '.' + field)) return w('things.field.' + cat + '.' + field);
    return has('things.field.' + field) ? w('things.field.' + field) : field;
  }
  function fieldHint(cat, field) {
    var own = 'things.field.' + cat + '.' + field + '_hint';
    var shared = 'things.field.' + field + '_hint';
    return has(own) ? own : has(shared) ? shared : null;
  }

  /** A value a list's file writes as an id ("root_fill", "wetland"), as words, by the rule the app
   *  uses (src/gui/pages/library/things.rs value_word): things.value.<column>.<id>, else the kind's own
   *  (kinds.<id>) or a skill's name, else the id with spaces; a cell that is no id is shown as the file writes it. */
  function valueWord(field, value) {
    if (!/^[a-z][a-z0-9_-]*$/.test(value)) return value;
    var id = value.replace(/-/g, '_');
    var shared = ['kinds.' + id, 'skills.' + id + '.name'];
    if (field.indexOf('skill') === 0) shared.reverse();
    var key = ['things.value.' + field + '.' + id].concat(shared).filter(has)[0];
    if (key) return w(key);
    if (value.indexOf('_') < 0) return value;
    return value.charAt(0).toUpperCase() + value.slice(1).replace(/_/g, ' ');
  }
  /** A thing's kind within its list and its narrower kind, as words. */
  function kindWords(things, r) {
    var cat = things.categories[r.cat], t = thing(things, r);
    return [[cat.group, t.group], [cat.sub, t.sub]].filter(function (k) { return k[1]; }).map(function (k) { return valueWord(k[0], k[1]); });
  }

  function cellWords(things, r, c) {
    var v = cell(things, r, c.field), comma = root.i18n ? w('common.list_separator') : ', ';
    if (c.kind === 'link') return links(things, r, c).map(function (l) { return l.to ? thing(things, l.to).name : l.id; }).join(comma);
    if (c.kind === 'list') return values(c, v).map(function (x) { return valueWord(c.field, x); }).join(comma);
    if (c.kind === 'flag') return v === 'true' ? w('things.yes') : v === 'false' ? w('things.no') : v;
    return c.kind === 'text' ? valueWord(c.field, v.trim()) : v.trim();
  }
  function fact(things, r, c) {
    var words = cellWords(things, r, c);
    if (!words) return null;
    var value = c.unit && c.kind === 'number' ? words + ' ' + c.unit : words;
    return w('things.fact', { label: fieldWord(things.categories[r.cat].id, c.field), value: value });
  }
  function facts(things, r, n) {
    var cat = things.categories[r.cat];
    var out = [];
    cat.columns.forEach(function (c) {
      if (!c.table || c.field === cat.group || c.field === cat.sub || out.length >= n) return;
      var f = fact(things, r, c);
      if (f) out.push(f);
    });
    return out;
  }
  function whereLine(things, r, withList) {
    return (withList ? [catWord(things.categories[r.cat].id)] : []).concat(kindWords(things, r)).join('  ·  ');
  }

  // ── Drawing ────────────────────────────────────────────────────────────────────────────────

  function el(doc, tag, cls, text) {
    var e = doc.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined && text !== null) e.textContent = text;
    return e;
  }
  function button(doc, cls, text, hintKey, onClick) {
    var b = el(doc, 'button', cls, text);
    b.type = 'button';
    hint(b, hintKey);
    b.addEventListener('click', onClick);
    return b;
  }
  function chip(doc, text, on, hintKey, onClick) {
    var b = button(doc, 'lib-tag' + (on ? ' active' : ''), text, hintKey, onClick);
    b.setAttribute('aria-pressed', on ? 'true' : 'false');
    return b;
  }
  function madeUpMark(doc) {
    var m = el(doc, 'span', 'status-badge tone-warning', w('things.made_up_mark'));
    return hint(m, 'things.made_up_mark_hint');
  }

  var VIEWS = ['cards', 'list', 'table'];
  var PAGE = 300;

  /** The catalog drawn into `host`. `opts.onPlace(place, push)` when the place changes (the
   *  address), `opts.onWord(term)` for a Dictionary word, `opts.glossary()` the glossary terms. */
  function Catalog(host, opts) {
    this.host = host;
    this.opts = opts || {};
    this.things = null;
    this.q = { text: '', category: null, group: null, madeUp: false, sort: 'best', descending: false };
    this.view = 'cards';
    try { this.view = VIEWS.indexOf(root.localStorage.getItem('hos_view_things')) >= 0 ? root.localStorage.getItem('hos_view_things') : 'cards'; } catch (e) { /* private window */ }
    this.open = null;
    this.shown = PAGE;
  }

  Catalog.prototype.place = function () {
    if (this.open) return 'thing/' + this.open[0] + '/' + this.open[1];
    if (this.q.category !== null && this.things) return 'things/' + this.things.categories[this.q.category].id;
    return 'things';
  };

  /** Open `things`, `things/<list>` or `thing/<list>/<id>`. */
  Catalog.prototype.go = function (frag) {
    var p = String(frag || 'things').split('/');
    if (p[0] === 'thing' && p.length === 3) {
      this.open = [p[1], p[2]];
    } else {
      this.open = null;
      this.q.category = p[1] && this.things && category(this.things, p[1]) >= 0 ? category(this.things, p[1]) : null;
      this.q.group = null;
    }
    this.draw();
  };

  /** Fetch the two catalog files and every list's file, then draw. */
  Catalog.prototype.read = function (then) {
    var self = this;
    var texts = Object.create(null);
    var say = Object.create(null);
    var get = function (rel) {
      var words = root.i18n && root.i18n.table ? root.i18n.table(rel) : Promise.resolve(null);
      return Promise.all([words, fetch('/data/' + rel, { cache: 'no-cache' })
        .then(function (r) { return r.ok ? r.text() : null; })
        .catch(function () { return null; })]).then(function (got) { say[rel] = got[0]; texts[rel] = got[1]; });
    };
    Promise.all([get(CATEGORIES_FILE), get(COLUMNS_FILE)]).then(function () {
      var cats = texts[CATEGORIES_FILE] ? parseCsv(texts[CATEGORIES_FILE]) : null;
      var files = cats ? cats.rows.map(function (r) { return r[col(cats, 'file')]; }).filter(function (f) { return f; }) : [];
      return Promise.all(files.map(get));
    }).then(function () {
      self.things = load(function (rel) { return texts[rel] === undefined ? null : texts[rel]; }, say);
      if (then) then();
    });
  };

  Catalog.prototype.setPlace = function (push) {
    if (this.opts.onPlace) this.opts.onPlace(this.place(), push);
  };

  Catalog.prototype.draw = function () {
    var doc = this.host.ownerDocument;
    this.host.textContent = '';
    if (!this.things) {
      this.host.appendChild(el(doc, 'div', 'lib-empty', w('common.loading')));
      return;
    }
    if (this.open) {
      var r = find(this.things, this.open[0], this.open[1]);
      if (r) { this.drawEntry(doc, r); return; }
      this.open = null;
    }
    this.drawList(doc);
  };

  Catalog.prototype.drawList = function (doc) {
    var self = this;
    var things = this.things;
    var q = this.q;
    var wrap = el(doc, 'div', 'things');
    var head = el(doc, 'div', 'things-head');
    head.appendChild(el(doc, 'h2', 'things-title', w('things.title')));
    head.appendChild(button(doc, 'hos-button secondary', w('things.reload'), 'things.reload_hint', function () {
      self.read(function () { self.draw(); });
    }));
    wrap.appendChild(head);
    var intro = el(doc, 'p', 'things-intro');
    if (root.i18n && root.i18n.fill) root.i18n.fill(intro, 'things.intro'); else intro.textContent = w('things.intro');
    wrap.appendChild(intro);

    var search = el(doc, 'input', 'hos-text things-search');
    search.type = 'search';
    search.value = q.text;
    search.placeholder = w('things.search');
    hint(search, 'things.search_hint');
    search.addEventListener('input', function () {
      q.text = search.value;
      self.shown = PAGE;
      var pos = search.selectionStart;
      self.draw();
      var again = self.host.querySelector('.things-search');
      if (again) { again.focus(); again.setSelectionRange(pos, pos); }
    });
    wrap.appendChild(search);

    var sides = el(doc, 'div', 'lib-tag-group');
    [[false, 'things.real'], [true, 'things.made_up']].forEach(function (s) {
      sides.appendChild(chip(doc, w(s[1]), q.madeUp === s[0], s[1] + '_hint', function () {
        if (q.madeUp === s[0]) return;
        q.madeUp = s[0]; q.group = null; self.shown = PAGE; self.draw();
      }));
    });
    wrap.appendChild(sides);

    var total = countAll(things, q.madeUp);
    var shelves = [];
    things.categories.forEach(function (c) {
      if (c.listed && shelves.indexOf(c.shelf) < 0) shelves.push(c.shelf);
    });
    var pick = function (ci) {
      if (q.category === ci) return;
      q.category = ci; q.group = null; self.shown = PAGE;
      if (q.sort.indexOf('field:') === 0 || (ci !== null && (q.sort === 'list' || q.sort === 'kind'))) { q.sort = 'best'; q.descending = false; }
      self.setPlace(false);
      self.draw();
    };
    var allRow = el(doc, 'div', 'lib-tag-group');
    allRow.appendChild(chip(doc, w('things.cat_count', { name: w('things.all'), n: total }), q.category === null, 'things.all_hint', function () { pick(null); }));
    wrap.appendChild(allRow);
    shelves.forEach(function (shelf) {
      var row = el(doc, 'div', 'lib-tag-group');
      row.appendChild(el(doc, 'span', 'lib-tag-label', has('things.shelf.' + shelf) ? w('things.shelf.' + shelf) : shelf));
      things.categories.forEach(function (c, ci) {
        if (!c.listed || c.shelf !== shelf) return;
        var n = count(things, ci, q.madeUp);
        if (!n && !c.problem) return;
        var h = has('things.cat.' + c.id + '_hint') ? 'things.cat.' + c.id + '_hint' : 'things.cat_hint';
        row.appendChild(chip(doc, w('things.cat_count', { name: catWord(c.id), n: n }), q.category === ci, h, function () {
          pick(q.category === ci ? null : ci);
        }));
      });
      wrap.appendChild(row);
    });

    if (q.category !== null) {
      var gs = groups(things, q.category, q.madeUp);
      if (gs.length > 1) {
        var kinds = el(doc, 'div', 'lib-tag-group');
        kinds.appendChild(chip(doc, w('things.every_kind'), !q.group, 'things.every_kind_hint', function () { q.group = null; self.shown = PAGE; self.draw(); }));
        gs.forEach(function (g) {
          kinds.appendChild(chip(doc, w('things.cat_count', { name: valueWord(things.categories[q.category].group, g[0]), n: g[1] }), q.group === g[0], 'things.kind_hint', function () {
            q.group = q.group === g[0] ? null : g[0]; self.shown = PAGE; self.draw();
          }));
        });
        wrap.appendChild(kinds);
      }
    }

    var order = visible(things, q);
    var bar = el(doc, 'div', 'things-bar');
    var toggle = el(doc, 'div', 'view-toggle');
    toggle.setAttribute('role', 'group');
    VIEWS.forEach(function (v) {
      var seg = button(doc, 'view-toggle-seg view-' + v, null, 'things.view_' + v + '_hint', function () {
        if (self.view === v) return;
        self.view = v;
        try { root.localStorage.setItem('hos_view_things', v); } catch (e) { /* private window */ }
        self.draw();
      });
      var icon = el(doc, 'span', 'view-toggle-icon');
      icon.setAttribute('aria-hidden', 'true');
      seg.appendChild(icon);
      seg.appendChild(el(doc, 'span', null, w('things.view_' + v)));
      seg.setAttribute('aria-pressed', self.view === v ? 'true' : 'false');
      toggle.appendChild(seg);
    });
    bar.appendChild(toggle);
    if (this.view !== 'table') {
      var sel = el(doc, 'select', 'things-sort');
      hint(sel, 'things.sort_hint');
      var opts = [['best', w('things.sort_best')], ['name', w('things.sort_name')]];
      if (q.category === null) {
        opts.push(['list', w('things.sort_list')], ['kind', w('things.sort_kind')]);
      } else {
        var cat = things.categories[q.category];
        cat.columns.forEach(function (c) { if (c.table) opts.push(['field:' + c.field, fieldWord(cat.id, c.field)]); });
      }
      opts.forEach(function (o) {
        var op = el(doc, 'option', null, w('things.sort_by', { by: o[1] }));
        op.value = o[0];
        if (o[0] === q.sort) op.selected = true;
        sel.appendChild(op);
      });
      sel.addEventListener('change', function () { q.sort = sel.value; self.draw(); });
      bar.appendChild(sel);
      bar.appendChild(button(doc, 'hos-button ghost', q.descending ? w('things.descending') : w('things.ascending'), 'things.direction_hint', function () {
        q.descending = !q.descending; self.draw();
      }));
    }
    bar.appendChild(el(doc, 'span', 'things-count', root.i18n && root.i18n.tn ? root.i18n.tn('things.count', order.length) : String(order.length)));
    wrap.appendChild(bar);

    if (things.problems.length) {
      var fold = el(doc, 'details', 'fold');
      var sum = el(doc, 'summary', null, root.i18n && root.i18n.tn ? root.i18n.tn('things.problems', things.problems.length) : '');
      hint(sum, 'things.problems_hint');
      fold.appendChild(sum);
      things.problems.forEach(function (p) { fold.appendChild(el(doc, 'div', 'things-problem', p)); });
      wrap.appendChild(fold);
    }

    if (!order.length) {
      wrap.appendChild(el(doc, 'div', 'lib-empty', w('things.empty')));
    } else {
      var page = order.slice(0, this.shown);
      var openRef = function (r) {
        self.open = [things.categories[r.cat].id, thing(things, r).key];
        self.setPlace(true);
        self.draw();
        if (self.host.scrollIntoView) self.host.scrollIntoView({ block: 'start' });
      };
      if (this.view === 'cards') wrap.appendChild(this.tiles(doc, page, openRef));
      else if (this.view === 'list') wrap.appendChild(this.rows(doc, page, openRef));
      else wrap.appendChild(this.table(doc, page, openRef));
      if (order.length > this.shown) {
        wrap.appendChild(button(doc, 'hos-button secondary things-more', w('things.more', { n: Math.min(PAGE, order.length - this.shown) }), 'things.more_hint', function () {
          self.shown += PAGE; self.draw();
        }));
      }
    }
    this.host.appendChild(wrap);
  };

  Catalog.prototype.tiles = function (doc, order, openRef) {
    var things = this.things;
    var grid = el(doc, 'div', 'card-grid things-tiles');
    order.forEach(function (r) {
      var t = thing(things, r);
      var b = button(doc, 'card-cell things-tile', null, 'things.open_hint', function () { openRef(r); });
      b.appendChild(el(doc, 'div', 'card-name clamp-2', t.name));
      b.appendChild(el(doc, 'div', 'things-where', whereLine(things, r, true)));
      facts(things, r, 2).forEach(function (f) { b.appendChild(el(doc, 'div', 'things-fact', f)); });
      if (t.madeUp) b.appendChild(madeUpMark(doc));
      grid.appendChild(b);
    });
    return grid;
  };

  Catalog.prototype.rows = function (doc, order, openRef) {
    var things = this.things;
    var withList = this.q.category === null;
    var list = el(doc, 'div', 'things-rows');
    order.forEach(function (r) {
      var t = thing(things, r);
      var b = button(doc, 'things-row', null, 'things.open_hint', function () { openRef(r); });
      var top = el(doc, 'div', 'things-row-top');
      top.appendChild(el(doc, 'span', 'card-name', t.name));
      if (t.madeUp) top.appendChild(madeUpMark(doc));
      top.appendChild(el(doc, 'span', 'things-where', whereLine(things, r, withList)));
      b.appendChild(top);
      if (t.text) b.appendChild(el(doc, 'div', 'things-text', t.text));
      var line = facts(things, r, 5).join('   ');
      if (line) b.appendChild(el(doc, 'div', 'things-fact', line));
      list.appendChild(b);
    });
    return list;
  };

  Catalog.prototype.table = function (doc, order, openRef) {
    var self = this;
    var things = this.things;
    var q = this.q;
    var heads = [{ sort: 'name', words: w('things.col_name'), hint: null }];
    var cols = [];
    if (q.category === null) {
      heads.push({ sort: 'list', words: w('things.col_list'), hint: null }, { sort: 'kind', words: w('things.col_kind'), hint: null });
    } else {
      var cat = things.categories[q.category];
      cols = cat.columns.filter(function (c) { return c.table; });
      cols.forEach(function (c) {
        var words = c.unit ? w('things.with_unit', { label: fieldWord(cat.id, c.field), unit: c.unit }) : fieldWord(cat.id, c.field);
        heads.push({ sort: 'field:' + c.field, words: words, hint: fieldHint(cat.id, c.field), number: c.kind === 'number' });
      });
    }
    var box = el(doc, 'div', 'things-table-box');
    var table = el(doc, 'table', 'data-table things-table');
    var thead = el(doc, 'thead');
    var hr = el(doc, 'tr');
    heads.forEach(function (h) {
      var th = el(doc, 'th');
      var on = q.sort === h.sort;
      th.setAttribute('aria-sort', on ? (q.descending ? 'descending' : 'ascending') : 'none');
      var key = h.hint && !on ? h.hint : on ? 'things.sorted_hint' : 'things.sort_column_hint';
      th.appendChild(button(doc, 'things-th' + (on ? ' on' : ''), h.words + (on ? (q.descending ? ' ▾' : ' ▴') : ''), key, function () {
        if (q.sort === h.sort) q.descending = !q.descending; else { q.sort = h.sort; q.descending = false; }
        self.draw();
      }));
      hr.appendChild(th);
    });
    thead.appendChild(hr);
    table.appendChild(thead);
    var tbody = el(doc, 'tbody');
    order.forEach(function (r) {
      var t = thing(things, r);
      var tr = el(doc, 'tr');
      var name = el(doc, 'td');
      name.appendChild(button(doc, 'things-name', t.name, 'things.open_hint', function () { openRef(r); }));
      if (t.madeUp) name.appendChild(madeUpMark(doc));
      tr.appendChild(name);
      if (q.category === null) {
        tr.appendChild(el(doc, 'td', null, catWord(things.categories[r.cat].id)));
        tr.appendChild(el(doc, 'td', null, valueWord(things.categories[r.cat].group, t.group)));
      } else {
        cols.forEach(function (c) { tr.appendChild(el(doc, 'td', c.kind === 'number' ? 'num' : null, cellWords(things, r, c))); });
      }
      tbody.appendChild(tr);
    });
    table.appendChild(tbody);
    box.appendChild(table);
    return box;
  };

  Catalog.prototype.drawEntry = function (doc, r) {
    var self = this;
    var things = this.things;
    var t = thing(things, r);
    var cat = things.categories[r.cat];
    var go = function (to) {
      self.open = [things.categories[to.cat].id, thing(things, to).key];
      self.setPlace(true);
      self.draw();
      if (self.host.scrollIntoView) self.host.scrollIntoView({ block: 'start' });
    };
    var linkChip = function (to) { return chip(doc, thing(things, to).name, false, 'things.open_hint', function () { go(to); }); };
    var wrap = el(doc, 'article', 'things-entry');
    wrap.appendChild(button(doc, 'hos-button secondary', w('things.back_to_list'), 'things.back_to_list_hint', function () {
      self.open = null; self.setPlace(true); self.draw();
    }));
    var h = el(doc, 'h2', 'things-entry-name', t.name);
    if (t.madeUp) { h.appendChild(doc.createTextNode(' ')); h.appendChild(madeUpMark(doc)); }
    wrap.appendChild(h);
    var kinds = [catWord(cat.id)].concat(kindWords(things, r));
    wrap.appendChild(el(doc, 'div', 'things-where', kinds.join('  ·  ')));
    if (t.madeUp) wrap.appendChild(el(doc, 'p', 'things-made-up-note', w('things.made_up_note')));
    if (t.text) wrap.appendChild(el(doc, 'p', 'things-text-big', t.text));

    var section = function (title) { wrap.appendChild(el(doc, 'h3', 'things-section', title)); };
    var fieldRow = function (ref, c) {
      var v = cell(things, ref, c.field);
      if (!v.trim()) return;
      var cid = things.categories[ref.cat].id;
      var row = el(doc, 'div', 'things-field');
      var label = el(doc, 'span', 'things-label', fieldWord(cid, c.field));
      var fh = fieldHint(cid, c.field);
      if (fh) hint(label, fh);
      row.appendChild(label);
      if (c.kind === 'link') {
        links(things, ref, c).forEach(function (l) {
          if (l.to) row.appendChild(linkChip(l.to));
          else row.appendChild(hint(el(doc, 'span', 'things-unlisted', w('things.not_listed', { id: l.id })), 'things.not_listed_hint'));
        });
      } else {
        var words = cellWords(things, ref, c);
        row.appendChild(el(doc, 'span', 'things-value', c.unit && c.kind === 'number' ? words + ' ' + c.unit : words));
      }
      wrap.appendChild(row);
      if (c.kind === 'number') {
        var rg = range(things, ref, c.field);
        if (rg) {
          var line = el(doc, 'div', 'things-range');
          var track = el(doc, 'span', 'things-range-track');
          var fill = el(doc, 'span', 'things-range-fill');
          var span = rg.max - rg.min;
          fill.style.width = Math.round(100 * (span > 0 ? (rg.value - rg.min) / span : 1)) + '%';
          track.appendChild(fill);
          line.appendChild(track);
          line.appendChild(hint(el(doc, 'span', null, w('things.range', { min: rg.min, max: rg.max, n: rg.count })), 'things.range_hint'));
          wrap.appendChild(line);
        }
      }
    };

    [['real', 'things.side_real'], ['game', 'things.side_game'], ['either', 'things.side_details']].forEach(function (s) {
      var cs = cat.columns.filter(function (c) { return c.side === s[0] && c.field !== cat.group && c.field !== cat.sub; });
      if (!cs.some(function (c) { return cell(things, r, c.field).trim(); })) return;
      section(w(s[1]));
      cs.forEach(function (c) { fieldRow(r, c); });
    });

    sameThing(things, r).slice(1).forEach(function (o) {
      var ocat = things.categories[o.cat];
      var cs = ocat.columns.filter(function (c) { return cell(things, o, c.field).trim(); });
      var text = thing(things, o).text;
      if (!cs.length && !text) return;
      section(w('things.also_in', { list: catWord(ocat.id) }));
      if (text && text !== t.text) wrap.appendChild(el(doc, 'p', 'things-text', text));
      cs.forEach(function (c) { fieldRow(o, c); });
    });

    sameThing(things, r).forEach(function (s) {
      var scat = things.categories[s.cat];
      scat.columns.filter(function (c) { return c.pair; }).forEach(function (c) {
        var found = pairs(things, s, c);
        if (!found.length) return;
        var key = 'things.pair.' + scat.id + '.' + c.field;
        section(has(key) ? w(key) : fieldWord(scat.id, c.field));
        var row = el(doc, 'div', 'lib-tag-group');
        found.forEach(function (p) { row.appendChild(linkChip(p)); });
        wrap.appendChild(row);
      });
    });

    section(w('things.used'));
    var back = backLinks(things, r);
    if (!back.length) wrap.appendChild(el(doc, 'p', 'things-muted', w('things.no_links')));
    var grouped = [];
    back.forEach(function (b) {
      var gk = b.from.cat + '/' + b.column;
      var g = grouped.filter(function (x) { return x.key === gk; })[0];
      if (!g) {
        var bcat = things.categories[b.from.cat];
        var field = bcat.columns[b.column].field;
        var lk = 'things.back.' + bcat.id + '.' + field;
        g = { key: gk, label: has(lk) ? w(lk) : w('things.back_named', { list: catWord(bcat.id), field: fieldWord(bcat.id, field) }), refs: [] };
        grouped.push(g);
      }
      if (!g.refs.some(function (x) { return refCmp(x, b.from) === 0; })) g.refs.push(b.from);
    });
    grouped.forEach(function (g) {
      wrap.appendChild(el(doc, 'div', 'things-label', g.label));
      var row = el(doc, 'div', 'lib-tag-group');
      g.refs.sort(function (a, b) { return cmp(titleSortKey(thing(things, a).name), titleSortKey(thing(things, b).name)); });
      g.refs.forEach(function (x) { row.appendChild(linkChip(x)); });
      wrap.appendChild(row);
    });

    var terms = glossaryWordsIn(this.opts.glossary ? this.opts.glossary() : null, t.name + ' ' + t.text);
    if (terms.length) {
      section(w('things.words'));
      var wr = el(doc, 'div', 'lib-tag-group');
      terms.forEach(function (term) {
        wr.appendChild(chip(doc, term, false, 'things.word_hint', function () { if (self.opts.onWord) self.opts.onWord(term); }));
      });
      wrap.appendChild(wr);
    }

    var every = el(doc, 'details', 'fold');
    var es = el(doc, 'summary', null, w('things.every_value'));
    hint(es, 'things.every_value_hint');
    every.appendChild(es);
    sameThing(things, r).forEach(function (s) {
      var scat = things.categories[s.cat];
      every.appendChild(el(doc, 'div', 'things-muted', w('things.from_file', { file: scat.file })));
      var tb = el(doc, 'table', 'data-table');
      var row = scat.table.rows[thing(things, s).row] || [];
      scat.table.headers.forEach(function (hd, i) {
        var tr = el(doc, 'tr');
        tr.appendChild(el(doc, 'th', null, hd));
        tr.appendChild(el(doc, 'td', null, row[i] || ''));
        tb.appendChild(tr);
      });
      every.appendChild(tb);
    });
    wrap.appendChild(every);
    wrap.appendChild(el(doc, 'div', 'things-muted', w('things.from_file', { file: cat.file })));
    this.host.appendChild(wrap);
  };

  /** The Dictionary's terms in `text` (runs of three, two, then one word), each once. */
  function glossaryWordsIn(glossary, text) {
    var terms = glossary && glossary.terms ? glossary.terms : null;
    if (!terms) return [];
    var byLower = Object.create(null);
    // Looked up by the glossary's own keys, lower case, as the app's glossary does.
    Object.keys(terms).forEach(function (k) { byLower[k.toLowerCase()] = terms[k].term || k; });
    var words = String(text).split(/[^A-Za-z0-9À-￿'-]+/).filter(function (x) { return x.length > 1; });
    var out = [];
    [3, 2, 1].forEach(function (n) {
      for (var i = 0; i + n <= words.length; i++) {
        var hit = byLower[words.slice(i, i + n).join(' ').toLowerCase()];
        if (hit && !out.some(function (o) { return o.toLowerCase() === hit.toLowerCase(); })) out.push(hit);
      }
    });
    return out;
  }

  var api = {
    CATEGORIES_FILE: CATEGORIES_FILE,
    COLUMNS_FILE: COLUMNS_FILE,
    parseCsv: parseCsv,
    load: load,
    visible: visible,
    links: links,
    sameThing: sameThing,
    backLinks: backLinks,
    pairs: pairs,
    range: range,
    countAll: countAll,
    find: find,
    thing: thing,
    column: column,
    category: category,
    titleSortKey: titleSortKey,
    Catalog: Catalog,
  };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else root.HosThings = api;
})(typeof window !== 'undefined' ? window : this);
