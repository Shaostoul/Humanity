/* Searching in plain words (docs/design/front-door.md, section 7.4): a person types what is wrong in
   their own words ("my basil is dying"), and the guides are written in one spelling. This file is
   the matching every search of guides on the website shares: the front page's (front-door.js), the
   Library's (library-app.js) and the How-to page's (how-to-app.js). The desktop's copy is
   crates/humanity-core/src/plain_words.rs, and both are held to the same examples
   (tests/fixtures/plain-search-cases.json).

   The words are data/front_door/search_words.json: rows of words that a person is in danger, which
   decide alone, rows of words that mean the same, the small words to drop, and the tables whose names stand for something (a plant's name, from data/plants.csv,
   stands for "my plant"). A guide's own words for what it answers are its `search` in
   data/library/catalog.json.

   Works as a browser script (window.HosPlainWords) and as a Node module (module.exports). */
(function (root) {
  'use strict';

  /** Chinese and Japanese letters: written without spaces, and one alone can be a word (water, fire). */
  var UNSPACED = /[\u3040-\u30ff\u3400-\u9fff]/;

  /** `text` as it is searched: lower case, its letters without their accents, because people leave
      them out ("mi papa no esta respirando"). What is typed, the words here and the guides all go
      through it. A letter with an accent stays one letter, so a place in the result is the same
      place in `text`. */
  function plain(text) {
    return String(text || '').toLowerCase().replace(/[\u00c0-\u024f\u1e00-\u1eff]/g, function (c) { return c.normalize('NFD'); }).replace(/[\u0300-\u036f]/g, '');
  }

  /** A name and its plural: tomato and tomatoes, strawberry and strawberries, radish and radishes. */
  function forms(name) {
    if (!/[a-z]$/.test(name)) return [name];
    if (/[^aeiou]y$/.test(name)) return [name, name.slice(0, -1) + 'ies'];
    return [name, name + (/(s|x|z|ch|sh|o)$/.test(name) ? 'es' : 's')];
  }

  /** What each row of a table (CSV text whose first two columns are id and name) is called: its id's
      words, its name, and its name in the reader's language by `said(field, english)`. */
  function tableNames(csv, said) {
    var lines = String(csv || '').replace(/^\ufeff/, '').split(/\r?\n/).filter(function (l) { return l.trim() && l[0] !== '#'; });
    if (!/^id,name\b/.test(lines[0] || '')) return [];
    return lines.slice(1).map(function (l) {
      var cells = l.match(/^("(?:[^"]|"")*"|[^,]*),("(?:[^"]|"")*"|[^,]*)/);
      if (!cells) return [];
      var name = cells[2].replace(/^"|"$/g, '').replace(/""/g, '"').trim();
      var all = [cells[1].replace(/_/g, ' '), name, said ? said('name', name) : name].map(function (n) { return plain(n).trim(); });
      return all.filter(function (n, i) { return n && all.indexOf(n) === i; });
    }).filter(function (names) { return names.length; });
  }

  /** The words a search reads: the file's rows, and one more for each name of its tables, holding the
      name's forms and what such a name stands for. `tables` holds each table's names by its file. */
  function read(file, tables) {
    function rows(list) { return (list || []).map(function (row) { return row.map(plain); }); }
    var same = rows(file && file.same);
    ((file && file.names) || []).forEach(function (from) {
      ((tables && tables[from.table]) || []).forEach(function (names) {
        var row = [];
        names.forEach(function (n) { row = row.concat(forms(n)); });
        same.push(row.concat([from.means]));
      });
    });
    var sounds = (file && file.sounds) || [];
    return { dangers: dangers(rows(file && file.alone), plain(file && file.people), sounds), sounds: sounds, same: same, ignore: ((file && file.ignore) || []).map(plain) };
  }

  /** The words, read from this site: `net.json(url)` and `net.text(url)` are promises, `net.table(file)`
      gives a table's words in the reader's language (i18n.js), `net.spaced` cuts a language written
      without spaces. A table that does not arrive leaves its names out; the rest still works. */
  function load(net) {
    return net.json('/data/front_door/search_words.json').then(function (file) {
      var tables = {};
      return Promise.all((file.names || []).map(function (from) {
        return Promise.all([net.text('/data/' + from.table), net.table ? net.table(from.table) : null])
          .then(function (got) { tables[from.table] = tableNames(got[0], got[1]); })
          .catch(function () { tables[from.table] = []; });
      })).then(function () {
        var words = read(file, tables);
        words.spaced = net.spaced;
        return words;
      });
    });
  }

  /** Letters that sound alike, written one way, for words of danger only: people in a hurry write what
      they hear ("corason", "balaso"). `sounds` is the language's own list of [as written, as heard],
      done in its order. */
  function heard(text, sounds) {
    return (sounds || []).reduce(function (t, s) { return t.split(s[0]).join(s[1]); }, text);
  }

  /** The lines of the danger rows, cut into words: each word as all it may be. `...` stands for any words
      or none, a/b for either, someone (or someone's) for any of `people`; apostrophes do not count.
      Where a language has no spaces, a line is the pieces between its `...`; a space at an end of one is
      where the sentence begins or ends. */
  function dangers(rows, people, sounds) {
    var anyone = heard(String(people || 'someone'), sounds).split('/').reduce(function (all, p) { return all.concat([p, p + 's']); }, []);
    return rows.map(function (row) {
      return { row: row, lines: row.map(function (line) {
        if (UNSPACED.test(line)) return { pieces: line.split('...') };
        return { words: line.replace(/'/g, '').split(' ').map(function (w) { return w.split('/').reduce(function (all, one) { return all.concat(one === 'someone' ? anyone : [heard(one, sounds)]); }, []); }) };
      }) };
    });
  }

  /** Whether a danger's line fits what was typed: its words, or its pieces, in their order. */
  function fits(text, said, line) {
    if (line.pieces) {
      var from = 0;
      return line.pieces.every(function (p) { var at = text.indexOf(p, from); from = at + p.length; return at >= 0; });
    }
    function on(i, j) {
      if (j === line.words.length) return true;
      if (line.words[j][0] === '...') { for (var k = i; k <= said.length; k++) if (on(k, j + 1)) return true; return false; }
      return i < said.length && line.words[j].indexOf(said[i]) >= 0 && on(i + 1, j + 1);
    }
    return said.some(function (_, i) { return on(i, 0); });
  }

  /** What was typed as groups of words, any one of which may match: "throwing up" becomes the vomit
      row, "basil" the plant's own; the small words are dropped. Every group must match. Words that a
      person is in danger ("wants to die") are the only group, whatever else was typed. */
  function groupsOf(q, words) {
    // A phone types ’ where the words here have '.
    var text = ' ' + plain(q).replace(/\u2019/g, "'").replace(/[^\p{L}\p{N}'\s-]/gu, ' ').replace(/\s+/g, ' ').trim() + ' ';
    function typed(p) { return text.indexOf(UNSPACED.test(p) ? p : ' ' + p + ' ') >= 0; }
    var said = heard(text.replace(/'/g, ''), words.sounds).trim().split(/\s+/);
    var danger = (words.dangers || []).filter(function (d) { return d.lines.some(function (line) { return fits(text, said, line); }); })[0];
    if (danger) return [danger.row];
    var groups = [];
    var phrases = [];
    words.same.forEach(function (row) { row.forEach(function (p) { if (p.indexOf(' ') >= 0 || UNSPACED.test(p)) phrases.push({ p: p.trim(), row: row }); }); });
    phrases.sort(function (a, b) { return b.p.length - a.p.length; });
    phrases.forEach(function (x) {
      if (typed(x.p)) { groups.push(x.row); text = text.replace(UNSPACED.test(x.p) ? x.p : ' ' + x.p + ' ', ' '); }
    });
    if (words.spaced) text = words.spaced(text).replace(/\s+/g, ' ');
    text.trim().split(' ').forEach(function (w) {
      if ((w.length < 2 && !UNSPACED.test(w)) || words.ignore.indexOf(w) >= 0) return;
      var alts = [w];
      words.same.forEach(function (row) { if (row.indexOf(w) >= 0) alts = alts.concat(row); });
      groups.push(alts);
    });
    return groups;
  }

  var LETTER = /[\p{L}\p{N}]/u;
  /** Where in `text` (as `plain` gives it) `word` begins a word, or -1: "seal" is in "seals", "rice" is not in
      "price" nor "peas" in "appeases". A space after `word` makes it the whole word: "menta " (mint, in
      Spanish) is not in "mental". A language without spaces is looked for anywhere. */
  function wordAt(text, word) {
    var whole = word.slice(-1) === ' ';
    if (whole) word = word.slice(0, -1);
    for (var at = text.indexOf(word); at >= 0; at = text.indexOf(word, at + 1)) {
      if (whole && LETTER.test(text[at + word.length] || ' ')) continue;
      if (at === 0 || UNSPACED.test(word[0]) || UNSPACED.test(text[at - 1]) || !LETTER.test(text[at - 1])) return at;
    }
    return -1;
  }
  /** Whether `text` (as `plain` gives it) holds any word of `group`. */
  function holds(text, group) { return group.some(function (w) { return wordAt(text, w) >= 0; }); }
  /** Whether `text` (as `plain` gives it) answers every group. Nothing typed is answered by nothing. */
  function found(text, groups) { return groups.length > 0 && groups.every(function (g) { return holds(text, g); }); }

  /** Whether one line of what a document says it answers (its `search`, lines apart by ;) holds every
      group: "basil dying" is "my plant is dying", not "my plants from seed; seedlings dying". */
  function oneLine(search, groups) { return plain(search).split(';').some(function (line) { return found(line, groups); }); }

  /** How well a Library document answers, 0 when a group is nowhere in it. Its title counts most, then
      its own words for what it answers (more when one line of them says it all), its headings, its tags, and its text least: someone typing
      "botulism" wants the guide about it, not one that names it once.
      `doc` = { title, search, tags, headings, text }, the two lists as arrays. */
  function rank(doc, groups) {
    if (!groups.length) return 0;
    var parts = [[doc.title, 10], [doc.search, 8], [(doc.headings || []).join('\n'), 5], [(doc.tags || []).join('\n'), 3], [doc.text, 1]]
      .map(function (p) { return [plain(p[0]), p[1]]; });
    var score = oneLine(doc.search, groups) ? 8 : 0;
    for (var i = 0; i < groups.length; i++) {
      var here = 0;
      parts.forEach(function (p) { if (holds(p[0], groups[i])) here += p[1]; });
      if (!here) return 0;
      score += here;
    }
    return score;
  }

  /** The best passage: which of `passages` (texts, in order) answers the most groups, the first of
      equals; -1 when none answers any. */
  function bestPassage(passages, groups) {
    var best = -1, most = 0;
    passages.forEach(function (text, i) {
      var low = plain(text);
      var n = groups.filter(function (g) { return holds(low, g); }).length;
      if (n > most) { most = n; best = i; }
    });
    return best;
  }

  var api = { UNSPACED: UNSPACED, plain: plain, forms: forms, tableNames: tableNames, read: read, load: load, groupsOf: groupsOf, wordAt: wordAt, holds: holds, found: found, oneLine: oneLine, rank: rank, bestPassage: bestPassage };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.HosPlainWords = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
