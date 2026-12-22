// THE MARKET CARD of the website's Colony page (2026-12-21, docs/design/colonies.md rung 3): what
// things cost in a colony and how much of each is made in a year, drawn as the desktop app draws it
// (src/gui/pages/colony/market.rs) from the same file, the one the colony names (Earth:
// data/market/earth.json, real numbers read at their sources by scripts/market-data.js).
//
// A table for each kind of good, A to Z, as many side by side as fit, each next one under the
// shortest column. A row is a good, its price, what the world made and what the United States made.
// Pressing a row opens its details right under it (one at a time): what each number counts, how its
// source prints it, the source and its table, the day it was read, and a link to it. Where a table is
// narrow (a phone) the United States is left to the details.
//
// The words are earth_market.* in data/i18n/en.json. scripts/tests/fixtures/market/shown.json holds
// this page and the app to the same way of saying a number (scripts/tests/market-data.test.js here).
(function () {
  'use strict';

  // The app's TABLE_WIDTH and NARROW (market.rs).
  var TABLE_WIDTH = 560;
  var NARROW = 480;
  var PARTS = [['price', 'price'], ['world', 'world'], ['usa', 'usa']];

  function commas(n) {
    return String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ',');
  }

  // `n` to three figures, with commas from a thousand up and no trailing zeros after the point.
  function figures(n) {
    if (n >= 999.5) {
      var step = Math.pow(10, Math.floor(Math.log10(n)) - 2);
      return commas(Math.round(Math.round(n / step) * step));
    }
    return String(Number(n.toFixed(n >= 99.95 ? 0 : n >= 9.995 ? 1 : 2)));
  }

  // A number to three figures, in words from a million up. Which powers of ten have a word is the
  // language's own (earth_market.steps, largest first): English 12, 9 and 6, Chinese 12, 8 and 4.
  function big(n) {
    var steps = i18n.t('earth_market.steps').split(' ').map(Number);
    for (var i = 0; i < steps.length; i++) {
      var at = Math.pow(10, steps[i]);
      // From the point where three figures round up to the word, so nothing says "1000 million".
      if (n >= at * 0.9995) return i18n.t('earth_market.step.' + steps[i], { n: figures(n / at) });
    }
    return figures(n);
  }

  // Dollars as a person writes them: cents under a hundred, none on a whole number or from a hundred up.
  function dollars(usd) {
    if (usd >= 99.995 || Math.abs(usd - Math.round(usd)) < 1e-9) return commas(Math.round(usd));
    return usd >= 0.1 ? usd.toFixed(2) : usd.toFixed(4).replace(/0+$/, '');
  }

  // A source's own number, with commas in its whole part from a thousand up.
  function printedNumber(n) {
    var s = String(n).split('.');
    return commas(s[0]) + (s[1] ? '.' + s[1] : '');
  }

  // A number's line: "about" before an estimate, and the year after it when it is not the newest.
  function said(part, e, newest) {
    var line = part === 'price'
      ? i18n.t('earth_market.price_of', { n: dollars(e.usd), per: i18n.t('earth_market.per.' + e.per) })
      : i18n.t('earth_market.unit.' + e.unit, { n: big(e.amount) });
    if (e.estimate) line = i18n.t('earth_market.about', { line: line });
    return e.year === newest ? line : i18n.t('earth_market.in_year', { line: line, year: e.year });
  }

  // Where a number comes from, in lines.
  function originLines(e, sources) {
    var out = [i18n.t(e.what)];
    if (e.printed) out.push(i18n.t('earth_market.printed_as', { printed: i18n.t('earth_market.printed.' + e.printed.unit, { n: printedNumber(e.printed.value) }) }));
    if (e.months) out.push(i18n.t('earth_market.months', { n: e.months }));
    out.push(i18n.t('earth_market.from', { source: sources[e.source] || e.source, table: e.table, read: e.read }));
    return out;
  }

  function newestYear(m) {
    return Math.max.apply(null, m.goods.map(function (g) {
      return Math.max.apply(null, PARTS.map(function (p) { return g[p[0]] ? g[p[0]].year : 0; }));
    }));
  }

  // The goods by kind, both A to Z as they read.
  function tables(m) {
    var byWords = function (a, b) { return a.words.toLowerCase() < b.words.toLowerCase() ? -1 : 1; };
    var kinds = m.goods.map(function (g) { return g.kind; }).filter(function (k, i, all) { return all.indexOf(k) === i; });
    return kinds.map(function (k) {
      return {
        words: i18n.t('earth_market.kind.' + k),
        goods: m.goods.filter(function (g) { return g.kind === k; }).map(function (g) { return { words: i18n.t(g.name), good: g }; }).sort(byWords),
      };
    }).sort(byWords);
  }

  // Which of `across` columns each table goes in: the next under the shortest so far, counted in rows.
  function columns(rows, across) {
    var out = [];
    var tall = [];
    for (var i = 0; i < across; i++) { out.push([]); tall.push(0); }
    rows.forEach(function (n, i) {
      var c = tall.indexOf(Math.min.apply(null, tall));
      out[c].push(i);
      tall[c] += n + 2;
    });
    return out;
  }

  function el(tag, cls, words) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (words !== undefined) e.textContent = words;
    return e;
  }

  // A good's details: its three numbers side by side where there is room.
  function details(g, m, newest) {
    var box = el('div', 'market-details');
    PARTS.forEach(function (p) {
      var part = el('div');
      part.appendChild(el('div', 'market-part', i18n.t('earth_market.' + p[1])));
      var e = g[p[0]];
      if (!e) {
        part.appendChild(el('p', 'market-none', i18n.t('earth_market.none_why')));
        box.appendChild(part);
        return;
      }
      part.appendChild(el('div', 'market-line', said(p[0], e, newest)));
      originLines(e, m.sources).forEach(function (l) { part.appendChild(el('p', '', l)); });
      var a = el('a', '', i18n.t('earth_market.open_source'));
      a.href = e.url;
      a.target = '_blank';
      a.rel = 'noopener noreferrer';
      part.appendChild(i18n.hint(a, 'earth_market.open_source_hint'));
      box.appendChild(part);
    });
    return box;
  }

  // One kind's table; pressing a row opens its details under it and closes any other's.
  function table(t, m, newest, closeOpen, span) {
    var wrap = el('div', 'data-table-wrap');
    var tab = el('table', 'data-table opens');
    var head = el('tr');
    // The kind's name heads the first column, so no heading stands over a table that has one.
    [t.words, i18n.t('earth_market.price'), i18n.t('earth_market.world'), i18n.t('earth_market.usa')].forEach(function (w, i) {
      var th = el('th', i === 3 ? 'market-usa' : '', w);
      th.scope = 'col';
      head.appendChild(th);
    });
    tab.appendChild(el('thead')).appendChild(head);
    var body = tab.appendChild(el('tbody'));
    t.goods.forEach(function (row, n) {
      var tr = el('tr', 'row-opens' + (n % 2 ? ' striped' : ''));
      var name = el('button', 'row-name', row.words);
      name.type = 'button';
      name.setAttribute('aria-expanded', 'false');
      tr.appendChild(el('td')).appendChild(i18n.hint(name, 'earth_market.row_hint'));
      PARTS.forEach(function (p) {
        var e = row.good[p[0]];
        tr.appendChild(el('td', (p[0] === 'usa' ? 'market-usa' : '') + (e ? '' : ' market-none'), e ? said(p[0], e, newest) : i18n.t('earth_market.none')));
      });
      tr.addEventListener('click', function () {
        var was = name.getAttribute('aria-expanded') === 'true';
        closeOpen();
        if (was) return;
        var d = el('tr', 'row-detail');
        var td = el('td');
        td.colSpan = span();
        td.appendChild(details(row.good, m, newest));
        d.appendChild(td);
        tr.after(d);
        tr.classList.add('open');
        name.setAttribute('aria-expanded', 'true');
      });
      body.appendChild(tr);
    });
    wrap.appendChild(tab);
    return wrap;
  }

  // The card's body for the market `m`, into `b`.
  function draw(b, m) {
    var newest = newestYear(m);
    b.appendChild(el('p', 'game-note', i18n.t('earth_market.lead', { year: newest })));
    var grid = el('div', 'market-tables');
    b.appendChild(grid);
    var kinds = tables(m);
    var closeOpen = function () {
      Array.prototype.forEach.call(grid.querySelectorAll('.row-detail'), function (d) { d.remove(); });
      Array.prototype.forEach.call(grid.querySelectorAll('tr.open'), function (r) {
        r.classList.remove('open');
        r.querySelector('.row-name').setAttribute('aria-expanded', 'false');
      });
    };
    // How many columns a table shows: details span them all, and only them.
    var span = function () { return grid.classList.contains('narrow') ? 3 : 4; };
    var drawn = kinds.map(function (t) { return table(t, m, newest, closeOpen, span); });
    var had = 0;
    // The tables placed again when a different number of them fits side by side.
    var place = function () {
      var w = grid.clientWidth;
      if (!w) return;
      var gap = parseFloat(getComputedStyle(grid).columnGap) || 0;
      var across = Math.min(kinds.length, Math.max(1, Math.floor((w + gap) / (TABLE_WIDTH + gap))));
      grid.classList.toggle('narrow', (w - gap * (across - 1)) / across < NARROW);
      Array.prototype.forEach.call(grid.querySelectorAll('.row-detail > td'), function (td) { td.colSpan = span(); });
      if (across === had) return;
      had = across;
      grid.textContent = '';
      grid.style.setProperty('--across', across);
      columns(kinds.map(function (t) { return t.goods.length; }), across).forEach(function (held) {
        var col = el('div', 'market-column');
        held.forEach(function (i) { col.appendChild(drawn[i]); });
        grid.appendChild(col);
      });
    };
    new ResizeObserver(place).observe(grid);
    place();
  }

  // The card's body: the colony's market file (its path under data/), fetched when it is shown.
  function card(b, rel) {
    fetch('/data/' + rel, { cache: 'no-cache' })
      .then(function (r) {
        if (!r.ok) throw new Error(r.status);
        return r.json();
      })
      .then(function (m) { draw(b, m); })
      .catch(function () { b.appendChild(el('p', 'game-note', i18n.t('earth_market.unread_web'))); });
  }

  window.ColonyMarket = { card: card, big: big, dollars: dollars, printedNumber: printedNumber, columns: columns };
})();
