/**
 * The Theme page's Panels and backgrounds: what lies behind every page (the app's
 * src/gui/pages/theme_page/panels.rs). shared/ground.js draws it; the page itself is the sample.
 *
 *   HosThemePanels(page)   page: what theme-app.js lends it: t, words, value(key), look(), chooseLook(values),
 *                          change(choices) and ink(name), a colour in use. Returns show(): say again what is chosen.
 */
window.HosThemePanels = function (page) {
  'use strict';
  var G = window.HosGround, H = window.HosTheme, t = page.t, $ = function (id) { return document.getElementById(id); };
  var tiles = [], problem = '';
  var PLAIN = window.hosSettings.looks.ground.standard;

  /** What is behind the pages: a file's name; 'own', the website's own sky; or 'nothing'. */
  function now() { return page.look().file || (page.value('space-bg') ? 'own' : 'nothing'); }
  function pick(what) {
    problem = '';
    if (what === 'own' || what === 'nothing') { page.change({ ground_file: undefined, 'space-bg': what === 'own' ? undefined : false }); return; }
    var look = { file: what }, was = page.look().file;
    // How strong suits a pattern hides a picture, and the other way about.
    if (!was || G.isPattern(was) !== G.isPattern(what)) look.strength = G.isPattern(what) ? PLAIN.strength : 0.5;
    page.chooseLook(look);
  }

  /** One of them, on the panels' own colour, with its name under it. */
  function tile(what, name, hint) {
    var b = page.words('button', '', 'theme-ground'), picture = page.words('span', '', what === 'own' ? 'theme-ground-own' : '');
    b.type = 'button';
    b.setAttribute('data-ground-file', what);
    b.setAttribute('data-tip-desc', t(hint));
    b.appendChild(picture);
    b.appendChild(page.words('small', name));
    b.addEventListener('click', function () { pick(what); });
    return { what: what, button: b, picture: picture };
  }
  function called(file) {
    var stem = file.replace(/\.\w+$/, ''), mine = /^mine-(\d+)$/.exec(stem), key = 'theme_page.panels.names.' + stem, name = t(key);
    return mine ? t('theme_page.panels.mine', { n: mine[1] }) : name === key ? stem : name; // one added before its word
  }
  /** The website's own, nothing, the patterns, then the pictures, each kind A to Z, and the person's last. */
  function draw() {
    // Neither list stops the other: without the folder's, the person's own are there, and the other way about.
    return Promise.all([fetch('/data/gui/backgrounds/index.json').then(function (r) { return r.json(); }).then(function (f) { return f.files; }).catch(function () { return []; }), G.mine().catch(function () { return []; })]).then(function (lists) {
      var files = lists[0].map(function (f) { return { file: f, name: called(f) }; });
      files.sort(function (a, b) { return G.isPattern(b.file) - G.isPattern(a.file) || a.name.localeCompare(b.name, document.documentElement.lang || undefined, { sensitivity: 'base' }); });
      var mine = lists[1].map(function (f) { return { file: f, name: called(f) }; }).sort(function (a, b) { return a.name.localeCompare(b.name, undefined, { numeric: true }); });
      tiles = [tile('own', t('theme_page.web.panels.own'), 'theme_page.web.panels.own_hint'), tile('nothing', t('theme_page.panels.nothing'), 'theme_page.panels.nothing_hint')]
        .concat(files.concat(mine).map(function (f) { return tile(f.file, f.name, 'theme_page.panels.tile_hint'); }));
      var box = $('grounds');
      box.textContent = '';
      tiles.forEach(function (one) { box.appendChild(one.button); });
      painted = '';
      show();
    });
  }

  var painted = '', turn = 0;
  function show() {
    var look = page.look(), chosen = now(), pattern = G.isPattern(look.file);
    tiles.forEach(function (one) { one.button.setAttribute('aria-pressed', String(one.what === chosen)); });
    // Strong enough to tell one from another, whatever the pages have.
    var as = JSON.stringify([look.color, look.strength]);
    if (as !== painted) {
      painted = as;
      tiles.forEach(function (one) {
        if (one.what !== 'own') G.paint(one.picture, Object.assign({}, look, { tint: PLAIN.tint, size: 1, strength: G.isPattern(one.what) ? Math.max(look.strength, 0.35) : 1 }), one.what === 'nothing' ? '' : one.what);
      });
    }
    // What does nothing to the one chosen is not offered.
    document.querySelectorAll('#part-panels [data-needs]').forEach(function (row) { row.hidden = !(row.getAttribute('data-needs') === 'pattern' ? pattern : look.file); });
    $('ground-remove').hidden = !/^mine-/.test(look.file);
    say(problem);
    var mine = ++turn;
    if (look.file && !problem) G.there(look.file).then(function (there) { if (mine === turn && !there) say(t('theme_page.web.panels.missing', { file: look.file })); });
    // A slider that is being dragged asks many times over; the last is the one that counts.
    setTimeout(function () {
      if (mine !== turn) return;
      hard(look).then(function (is) { if (mine === turn) $('ground-hard').hidden = !is; });
    }, 150);
  }
  function say(words) { $('ground-said').hidden = !words; $('ground-said').textContent = words; }
  /** Are the words on the pages hard to read on it: under WCAG's 4.5 to 1 where it is palest or darkest? */
  function hard(look) {
    if (!look.file && !H.parts(look.tint)[3]) return Promise.resolve(false);
    return Promise.all(['bg_primary', 'bg_panel'].map(function (on) { return G.seen(look, page.ink(on)); })).then(function (all) {
      return all.some(function (seen) { return seen.some(function (on) { return ['text_primary', 'text_secondary'].some(function (ink) { return H.contrast(H.parts(page.ink(ink)).slice(0, 3), on) < 4.5; }); }); });
    });
  }

  $('ground-add').addEventListener('click', function () {
    var ask = document.createElement('input'); // hint-exempt: never shown, it only opens the browser's own list of files
    ask.type = 'file';
    ask.accept = '.svg,.jpg,.jpeg,.png,.webp';
    ask.addEventListener('change', function () {
      if (!ask.files[0]) return;
      G.add(ask.files[0]).then(function (name) { return draw().then(function () { pick(name); }); }, function (e) { problem = t(e.message); show(); });
    });
    ask.click();
  });
  window.holdToConfirm($('ground-remove'), { seconds: 1, onConfirm: function () {
    var file = page.look().file;
    G.remove(file).then(function () { pick('own'); return draw(); });
  } });
  draw();
  return show;
};
