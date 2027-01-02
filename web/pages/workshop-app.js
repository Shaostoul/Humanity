// THE WEBSITE'S WORKSHOP: an example of the desktop app's Workshop page (2026-12-24, docs/design/
// top-menu-and-game-pages.md section 11; src/gui/pages/workshop.rs). The operator that day: "Or even the workshop
// that's in ever player home. We could have a communal lab for bigger projects too."
//
// No game runs in a browser, so nothing is made here: every recipe of the game to look up, as the app's page
// shows them with no world open. Two parts, by the switch at the top: Your workshop, what is made by hand and by a
// home's benches; and The colony's laboratory, the machines everyone shares (data/recipes.json's `shared`).
//
// THE COLUMNS are the app's, from the same file (data/gui/workshop.json): the benches, the recipes, and the recipe
// pressed. All three where they fit; with room for two, the bench is picked from a list over the recipes; with room
// for one, one at a time with a button for each.
//
// The recipes come from data/recipes.json, which scripts/gen-recipes-json.js writes from the game's own files. It was
// the Crafting page until 2026-12-19, then a section of Avatar's.
(function () {
  'use strict';

  var pageEl = document.getElementById('ws-columns');
  var panesEl = document.getElementById('game-panes');
  var cols = { benches: byId('ws-benches'), recipes: byId('ws-recipes'), making: byId('ws-making') };
  var benchesEl = byId('ws-bench-list');
  var pickRow = byId('ws-bench-row');
  var benchPick = byId('ws-bench');
  var kindPick = byId('ws-kind');
  var searchEl = byId('recipe-search');
  var countEl = byId('recipe-count');
  var listEl = byId('recipe-list');
  var emptyEl = byId('recipe-empty');
  var cardEl = byId('recipe-card');

  var recipes = [], groups = [], shared = [], columns = [];
  // What is shown: the part ('home' or 'colony'), the bench and the kind chosen ('' for all of them), the words
  // typed, the recipe pressed, and the column a narrow window shows.
  var at = { part: 'home', bench: '', kind: '', words: '', recipe: null, pane: 'benches' };

  function byId(id) { return document.getElementById(id); }
  function t(key, vars) { return i18n.t(key, vars); }
  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined) e.textContent = text;
    return e;
  }

  // ── What the recipes say ──

  // How long a craft takes, in the desktop's words (`time_words`, src/gui/pages/crafting.rs).
  function timeWords(secs) {
    function one(n) { var tenth = Math.round(n * 10) / 10; return n < 10 && tenth % 1 !== 0 ? tenth.toFixed(1) : String(Math.round(n)); }
    if (secs < 120) return t('crafting.seconds', { n: one(Math.max(secs, 0.1)) });
    if (secs < 7200) return t('crafting.minutes', { n: one(secs / 60) });
    return t('crafting.hours', { n: one(secs / 3600) });
  }
  function kindName(c) { var k = 'kinds.' + c.toLowerCase(); return i18n.has(k) ? t(k) : c.replace(/_/g, ' '); }
  function skillName(s) { var k = 'skills.' + s.toLowerCase().replace(/ /g, '_') + '.name'; return i18n.has(k) ? t(k) : s; }
  function withCount(it) { return it.qty !== 1 ? t('crafting.item_count', { item: it.label, n: Amount.badgePart(it.id, it.qty) }) : it.label; }
  /** Its time, its bench and its skill, as a row and the card say them. */
  function facts(r) {
    return [r.craft_time_sec && timeWords(r.craft_time_sec), r.station, r.skill && t('crafting.skill_meta', { skill: r.skill, level: r.skill_level })].filter(Boolean);
  }

  // ── Which are shown ──

  function inPart(r) { return (shared.indexOf(r.station_id) >= 0) === (at.part === 'colony'); }
  /** The part's benches: by hand first, then A to Z (the app's order with no world open), each with its count. */
  function benches() {
    var by = {};
    recipes.filter(inPart).forEach(function (r) {
      var b = by[r.station_id] = by[r.station_id] || { id: r.station_id, name: r.station || t('workshop.by_hand'), recipes: 0 };
      b.recipes++;
    });
    return Object.keys(by).map(function (id) { return by[id]; })
      .sort(function (a, z) { return (a.id !== 'none') - (z.id !== 'none') || a.name.localeCompare(z.name); });
  }
  function shown() {
    var words = at.words.trim().toLowerCase();
    return recipes.filter(function (r) {
      if (!inPart(r) || (at.bench && r.station_id !== at.bench) || (at.kind && r.category !== at.kind)) return false;
      return !words || r.find.indexOf(words) >= 0;
    });
  }

  // ── Drawing ──

  /** A bench's drawing, by what the recipes call it: smelter_0 is data/gui/pictures/bench_smelter.svg. */
  function drawingOf(station) { return station ? 'bench_' + station.replace(/_\d+$/, '') : 'shelf_making_and_repair'; }

  function drawBenches() {
    var all = benches();
    var total = all.reduce(function (n, b) { return n + b.recipes; }, 0);
    // One bench needs no line for all of them.
    var rows = (all.length > 1 ? [{ id: '', name: t('workshop.all'), recipes: total }] : []).concat(all);
    benchesEl.textContent = '';
    benchPick.textContent = '';
    rows.forEach(function (b) {
      var on = at.bench === b.id || rows.length === 1;
      // A card with the bench's drawing (the app's too: workshop.rs `drawing_of`).
      var row = el('button', 'hos-picture-card');
      row.type = 'button';
      row.setAttribute('aria-pressed', String(on));
      var pic = el('span', 'pic'), img = el('img');
      img.src = '/data/gui/pictures/' + drawingOf(b.id) + '.svg';
      img.alt = '';
      pic.appendChild(img);
      row.appendChild(pic);
      row.appendChild(el('strong', null, b.name));
      row.appendChild(el('small', null, i18n.tn('workshop.recipes', b.recipes)));
      i18n.hint(row, b.id ? 'workshop.bench_hint' : 'workshop.all_hint');
      row.addEventListener('click', function () { chooseBench(b.id); show('recipes'); });
      var li = el('li');
      li.appendChild(row);
      benchesEl.appendChild(li);
      var option = el('option', null, b.name);
      option.value = b.id;
      benchPick.appendChild(option);
    });
    // A part with one bench has no line for all of them: that bench is the one shown.
    benchPick.value = rows.length === 1 ? rows[0].id : at.bench;
    byId('ws-lead').textContent = t(at.part === 'home' ? 'workshop.lead_home' : 'workshop.lead_colony');
    byId('ws-note').textContent = t(at.part === 'home' ? 'workshop.stock_note' : 'workshop.projects');
    ['home', 'colony'].forEach(function (p) { byId('ws-part-' + p).setAttribute('aria-pressed', String(at.part === p)); });
  }

  /** The kinds this part's bench has a recipe of, under the app's groups (data/crafting/categories.json). */
  function drawKinds() {
    var have = {};
    recipes.forEach(function (r) { if (inPart(r) && (!at.bench || r.station_id === at.bench)) have[r.category] = true; });
    kindPick.textContent = '';
    var any = el('option', null, t('crafting.all'));
    any.value = '';
    kindPick.appendChild(any);
    groups.forEach(function (g) {
      var kinds = g.categories.map(function (c) { return c.toLowerCase(); }).filter(function (c) { return have[c]; });
      if (!kinds.length) return;
      var group = el('optgroup');
      group.label = g.name;
      kinds.forEach(function (c) { var o = el('option', null, kindName(c)); o.value = c; group.appendChild(o); });
      kindPick.appendChild(group);
    });
    kindPick.value = at.kind;
  }

  function drawList() {
    var some = shown();
    listEl.textContent = '';
    some.forEach(function (r) {
      var row = el('button', 'ws-row');
      row.type = 'button';
      row.setAttribute('aria-pressed', String(at.recipe === r));
      row.appendChild(el('span', 'ws-name', r.name));
      row.appendChild(el('span', 'ws-facts', facts(r).join(' · ')));
      i18n.hint(row, 'crafting.recipe_row_hint');
      row.addEventListener('click', function () {
        listEl.querySelectorAll('[aria-pressed="true"]').forEach(function (b) { b.setAttribute('aria-pressed', 'false'); });
        row.setAttribute('aria-pressed', 'true');
        at.recipe = r;
        drawCard();
        show('making');
        // One column at a time: the row pressed is out of sight now, so the reader and the keyboard go on at the card.
        if (!panesEl.hidden) cardEl.focus({ preventScroll: true });
      });
      var li = el('li');
      li.appendChild(row);
      listEl.appendChild(li);
    });
    emptyEl.hidden = some.length > 0;
    countEl.textContent = t('crafting.count', { shown: some.length, total: recipes.filter(inPart).length });
  }

  /** The recipe pressed: what it takes, what it makes, and how. */
  function drawCard() {
    var r = at.recipe;
    cardEl.textContent = '';
    if (!r) {
      cardEl.appendChild(el('p', 'game-note', t('crafting.select_recipe')));
      return;
    }
    function line(cls, words) { cardEl.appendChild(el('p', cls, words)); }
    function goods(key, list) {
      cardEl.appendChild(el('h4', null, t(key)));
      var ul = el('ul', 'ws-goods');
      list.forEach(function (it) { ul.appendChild(el('li', null, withCount(it))); });
      if (!list.length) ul.appendChild(el('li', null, t('crafting.nothing')));
      cardEl.appendChild(ul);
    }
    cardEl.appendChild(el('h3', null, r.name));
    line('ws-facts', [kindName(r.category)].concat(facts(r)).join(' · '));
    if (r.description) line('game-note', r.description);
    goods('crafting.ingredients', r.inputs);
    if (r.tools && r.tools.length) {
      line('ws-facts', t('crafting.tools_meta', { tools: r.tools.map(function (tool) { return tool.at_home ? t('crafting.tool_kept_at_home', { tool: tool.label }) : tool.label; }).join(', ') }));
    }
    goods('crafting.produces', r.outputs);
    if (r.kept) line('game-note', t('crafting.parts_kept'));
    (r.notes || []).forEach(function (key) { line('game-note', t(key)); });
    if (r.by_machine) line('game-note', t(at.part === 'colony' ? 'crafting.by_shared_machine' : 'crafting.by_machine'));
    if (r.dish) dish(r.dish, line);
    if (r.preserve) preserve(r.preserve, line);
  }

  // A dish (cooking rung 1): its method and safety line, in the desktop cooking card's words.
  function dish(d, line) {
    line('ws-method', t('cooking.method_line', { method: t('cooking.method_' + d.method) }));
    var safe = d.safe;
    if (!safe) return;
    var words = safe.say ? t(safe.say) : safe.core_c != null
      ? t('cooking.safe_core', { c: Math.round(safe.core_c), f: Math.round(safe.core_c * 9 / 5 + 32) }) : t('cooking.safe_boil', { n: safe.boil_min });
    line('ws-hazard', t('cooking.hazard_serious', { line: words }));
  }

  // A preserving procedure (preserving rung 1): what it must reach, and for canning the tested table, in the
  // desktop preserving card's words; the botulism hazard for low-acid food.
  function preserve(p, line) {
    function band(list, unit) {
      if (!list || !list.length) return t('preserving.no_tested_time');
      return list.map(function (b) {
        var v = t(unit, { n: b.value });
        if (b.up_to_ft == null) return t(list.length === 1 ? 'preserving.band_all' : 'preserving.band_above', { v: v });
        return t('preserving.band_upto', { v: v, ft: b.up_to_ft.toLocaleString('en-US') });
      }).join(', ');
    }
    if (p.kind === 'dry') {
      line('ws-method', t('preserving.method_dry'));
      line('ws-method', t(p.class === 'fruit' ? 'preserving.dry_until_fruit' : 'preserving.dry_until_vegetables'));
      return;
    }
    line('ws-method', t(p.acid ? 'preserving.method_can_acid' : 'preserving.method_can_low'));
    if (!p.acid) {
      var danger = el('p', 'ws-danger');
      i18n.fill(danger, 'preserving.hazard_lethal');
      cardEl.appendChild(danger);
    }
    p.tested.forEach(function (row) {
      line('ws-method', t('preserving.row_' + row.canner, { pints: band(row.pints, 'preserving.minutes'), quarts: band(row.quarts, 'preserving.minutes'), psi: band(row.psi, 'preserving.pounds') }));
    });
    line('ws-method', t('preserving.half_pints'));
  }

  // ── The columns ──

  /** Which columns stand side by side in `room` pixels (the app's `Layout::beside`): all, all but the benches, or
   *  the one a narrow window shows. */
  function beside(room) {
    function fits(list) { return room >= list.reduce(function (sum, c) { return sum + c.least; }, 0); }
    if (fits(columns)) return columns;
    var two = columns.filter(function (c) { return c.id !== 'benches'; });
    return fits(two) ? two : [];
  }

  function arrange() {
    var side = beside(document.documentElement.clientWidth);
    var on = side.length ? side : columns.filter(function (c) { return c.id === at.pane; });
    pageEl.classList.toggle('side', side.length > 0);
    pageEl.style.setProperty('--ws-columns', on.map(function (c) { return 'minmax(0, ' + c.least + 'fr)'; }).join(' '));
    columns.forEach(function (c) { cols[c.id].hidden = on.indexOf(c) < 0; });
    pickRow.hidden = side.length === columns.length;
    panesEl.hidden = side.length > 0;
    panesEl.querySelectorAll('button').forEach(function (b) { b.setAttribute('aria-pressed', String(b.dataset.pane === at.pane)); });
    pageEl.style.setProperty('--ws-top', Math.round(pageEl.getBoundingClientRect().top + window.scrollY) + 'px');
  }

  /** Bring a column forward where one shows at a time, and the window to its top (under the banner). */
  function show(id) {
    if (panesEl.hidden) return;
    at.pane = id;
    arrange();
    panesEl.scrollIntoView({ block: 'start' });
  }

  /** Show one bench's recipes, every kind of them (or every bench's); a recipe open that is not among them closes. */
  function chooseBench(id) {
    at.bench = id;
    at.kind = '';
    if (at.recipe && (!inPart(at.recipe) || (id && at.recipe.station_id !== id))) at.recipe = null;
    drawAll();
  }
  function drawAll() { drawBenches(); drawKinds(); drawList(); drawCard(); }

  function start() {
    columns.forEach(function (c) {
      // Put in the layout's order once: a column moved again on a resize would lose its place and the box being typed
      // in, and a phone's keyboard opening is a resize.
      pageEl.appendChild(cols[c.id]);
      var title = cols[c.id].querySelector('h2');
      title.textContent = t(c.title);
      i18n.hint(title, c.hint);
      var pane = el('button', 'game-btn', t(c.title));
      pane.type = 'button';
      pane.dataset.pane = c.id;
      i18n.hint(pane, c.hint);
      pane.addEventListener('click', function () { show(c.id); });
      panesEl.appendChild(pane);
    });
    ['home', 'colony'].forEach(function (p) {
      byId('ws-part-' + p).addEventListener('click', function () {
        at.part = p;
        at.pane = 'recipes';
        chooseBench('');
        arrange();
      });
    });
    benchPick.addEventListener('change', function () { chooseBench(benchPick.value); });
    kindPick.addEventListener('change', function () { at.kind = kindPick.value; drawList(); });
    searchEl.addEventListener('input', function () { at.words = searchEl.value; drawList(); });
    window.addEventListener('resize', arrange);
    drawAll();
    arrange();
  }

  // ── Reading it, the names in the reader's language from the tables they come from ──

  function json(path) { return fetch('/data/' + path, { cache: 'no-cache' }).then(function (r) { if (!r.ok) throw new Error(path + ' ' + r.status); return r.json(); }); }
  Promise.all([
    json('recipes.json'), json('gui/workshop.json'), json('crafting/categories.json'),
    i18n.table('items.csv'), i18n.table('recipes.csv'), i18n.table('asteroids/rock.ron'), i18n.table('machines/catalog.ron'),
    i18n.table('printing/printers.ron'), i18n.table('feedstock/forms.ron'), i18n.table('printing/put_together.ron')
  ]).then(function (got) {
    var item = got[3], recipe = got[4], rock = got[5], machine = got[6], printer = got[7], mill = got[8], kit = got[9];
    // The first table that holds these words: a refinery's recipe is in rock.ron, not recipes.csv, and a machine
    // nobody can carry is in the machines' catalog only.
    function said(english, ways) {
      for (var i = 0; i < ways.length; i++) { var w = ways[i][0](ways[i][1], english); if (w !== english) return w; }
      return english;
    }
    recipes = got[0].recipes;
    shared = got[0].shared;
    columns = got[1].columns;
    groups = got[2].groups;
    recipes.forEach(function (r) {
      // What is worked out is named from its words and the thing: "Print {item}", "Put Together {item}".
      r.name = r.named ? said(r.named, [[printer, 'name'], [mill, 'name'], [kit, 'name']]).replace('{item}', item('name', r.outputs[0].label))
        : said(r.name, [[recipe, 'name'], [rock, 'recipe'], [rock, 'light']]);
      r.description = said(r.description, [[recipe, 'description'], [rock, 'about'], [rock, 'about_light'], [printer, 'about'], [mill, 'about'], [kit, 'about']]);
      r.station = said(r.station, [[item, 'name'], [machine, 'label']]);
      r.skill = r.skill && skillName(r.skill);
      r.inputs.concat(r.outputs, r.tools || []).forEach(function (x) { x.label = item('name', x.label); });
      r.find = [r.name, r.station, r.skill, kindName(r.category)].concat((r.kinds || []).map(kindName), r.inputs.concat(r.outputs).map(function (x) { return x.label; })).join(' ').toLowerCase();
    });
    start();
  }).catch(function (e) {
    console.error('The Workshop could not be drawn:', e);
    emptyEl.hidden = false;
    emptyEl.textContent = t('crafting.load_failed');
  });
})();
