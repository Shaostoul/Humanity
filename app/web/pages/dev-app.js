// The website's Dev page (web/pages/dev.html), beside the app's Dev (src/gui/pages/dev.rs): the
// website's own tools, in the app's look since 2026-12-21 (docs/design/web-native-parity.md, rung 4).
// Its lists are read, never typed here: the icons from icons.js, the files from the server, the
// colours and sizes from the style sheet as it is now, and which of those the Theme page changes from
// settings.js itself. Every word is data/i18n/en.json's `dev_page` group.
(function () {
  'use strict';
  var $ = function (id) { return document.getElementById(id); };
  var T = function (key, vars) { return window.i18n.t('dev_page.' + key, vars); };
  /** An element with a class, words, and attributes. */
  function el(tag, cls, text, attrs) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined && text !== null) e.textContent = text;
    Object.keys(attrs || {}).forEach(function (k) { e.setAttribute(k, attrs[k]); });
    return e;
  }
  /** A button that says what it does and has its hint by key. */
  function button(cls, words, hint, press) {
    var b = el('button', cls, words, { type: 'button' });
    window.i18n.hint(b, 'dev_page.' + hint);
    b.addEventListener('click', press);
    return b;
  }

  // What just happened, said over the bottom of the page for two seconds.
  var saidFor = 0;
  function say(words, wrong) {
    var box = $('dev-said');
    box.textContent = words;
    box.className = 'dev-said hos-alert ' + (wrong ? 'danger' : 'success');
    box.hidden = false;
    clearTimeout(saidFor);
    saidFor = setTimeout(function () { box.hidden = true; }, 2000);
  }
  function copy(words) {
    navigator.clipboard.writeText(words).then(function () { say(T('copied')); }, function (e) { say(String(e.message || e), true); });
  }

  // ── The tabs: the address names the one open, so a link and Back reach it ──
  var TABS = ['icons', 'files', 'pieces', 'colours', 'claude'];
  function show(name) {
    TABS.forEach(function (t) {
      $('tab-' + t).hidden = t !== name;
      document.querySelector('#tab-bar [data-tab="' + t + '"]').setAttribute('aria-selected', String(t === name));
    });
    if (name === 'claude') window.DevClaude.open($('claude-panel'));
    if (name === 'pieces') drawPieces();
    if (name === 'colours') drawColours();
  }
  function fromAddress() {
    var name = location.hash.slice(1);
    show(TABS.indexOf(name) >= 0 ? name : 'icons');
  }
  $('tab-bar').addEventListener('change', function (e) { location.hash = TABS[e.detail]; });
  window.addEventListener('hashchange', fromAddress);

  // ── Icons ──
  var icons = window.hosIconNames();
  $('icons-count').textContent = '(' + icons.length + ')';
  icons.forEach(function (name) {
    var b = button('dev-icon', null, 'icon_hint', function () { copy("hosIcon('" + name + "')"); });
    b.insertAdjacentHTML('beforeend', hosIcon(name, 32));
    b.appendChild(el('span', '', name));
    $('all-icons').appendChild(b);
  });
  // The same drawings at one thickness after another; the first row is the slider's.
  var SAMPLES = ['download', 'storefront', 'chat', 'home', 'settings', 'map', 'globe', 'search'].filter(function (n) { return icons.indexOf(n) >= 0; });
  function drawWeights() {
    var size = Number($('weight-size').value), yours = Number($('weight').value);
    $('weight-said').textContent = yours;
    $('weights').textContent = '';
    [yours, 1, 1.5, 2, 2.5, 3, 4].forEach(function (w, i) {
      var row = el('div', 'dev-weight');
      row.appendChild(el('span', '', i ? T('weight_row', { n: w }) : T('weight_live')));
      SAMPLES.forEach(function (name) {
        var one = el('div');
        one.insertAdjacentHTML('beforeend', hosIcon(name, size));
        one.firstChild.style.setProperty('--icon-weight', w); // over the look the person chose
        one.appendChild(el('span', '', name));
        row.appendChild(one);
      });
      $('weights').appendChild(row);
    });
  }
  $('weight').addEventListener('input', drawWeights);
  $('weight-size').addEventListener('change', drawWeights);
  drawWeights();

  // ── Files: what the server lists from the website's own folders (GET /api/asset-manifest) ──
  var files = [], kind = '', type = '', asList = false, playing = null, sound = new Audio();
  var PICTURES = ['png', 'jpg', 'jpeg', 'gif', 'webp', 'svg', 'ico'], SOUNDS = ['ogg', 'flac', 'mp3', 'wav'];
  var FONTS = ['ttf', 'woff2', 'woff', 'otf'], CODE = ['wgsl', 'glsl', 'frag', 'vert'];
  /** A file's size, as the Files page says one. */
  function size(bytes) {
    var units = ['B', 'KB', 'MB', 'GB'], i = 0;
    while (bytes >= 1024 && i < units.length - 1) { bytes /= 1024; i++; }
    return (i ? bytes.toFixed(1) : bytes) + ' ' + units[i];
  }
  /** The address a file opens at: web/ is the website's own root. */
  function address(f) { return f.path.replace(/^\/web\//, '/'); }
  function kindWord(k) {
    var words = window.i18n.t('dev_page.kinds.' + k);
    return words === 'dev_page.kinds.' + k ? k : words;
  }
  /** What a file looks like: its picture, letters in its font, or the icon of its kind. */
  function face(f, big) {
    var box = el('div', 'dev-face'), at = address(f);
    if (PICTURES.indexOf(f.extension) >= 0) {
      box.appendChild(el('img', '', null, { src: at, alt: '', loading: 'lazy' }));
    } else if (big && SOUNDS.indexOf(f.extension) >= 0) {
      box.appendChild(el('audio', '', null, { controls: '', src: at }));
    } else if (big && CODE.indexOf(f.extension) >= 0) {
      var code = el('pre', '', '', { tabindex: '0' });
      fetch(at).then(function (r) { if (!r.ok) throw new Error(String(r.status)); return r.text(); })
        .then(function (t) { code.textContent = t; }, function () { code.textContent = T('no_source'); });
      box.appendChild(code);
    } else if (FONTS.indexOf(f.extension) >= 0) {
      var name = 'dev-' + f.filename.replace(/[^a-zA-Z0-9]/g, '-');
      new FontFace(name, 'url("' + encodeURI(at) + '")').load().then(function (font) { document.fonts.add(font); }, function () {});
      var letters = el('span', '', big ? T('font_sample') : 'AaBb');
      letters.style.fontFamily = '"' + name + '", sans-serif';
      box.appendChild(letters);
    } else {
      box.insertAdjacentHTML('beforeend', hosIcon(SOUNDS.indexOf(f.extension) >= 0 ? 'music' : f.category === 'models' ? 'cube' : 'dev', asList ? 20 : 32));
    }
    return box;
  }
  function chosen() {
    var part = $('file-search').value.trim().toLowerCase();
    return files.filter(function (f) {
      return (!kind || f.category === kind) && (!type || f.extension === type) && (!part || f.path.toLowerCase().indexOf(part) >= 0);
    });
  }
  /** One row of choices: All, then each with how many files it holds. */
  function choices(box, now, of, count, word, hint, pick) {
    box.textContent = '';
    if (of.length < 2) return;
    [''].concat(of).forEach(function (id) {
      var b = button('hos-button sm ' + (id === now ? 'active' : 'ghost'), window.i18n.t('common.aside', { words: id ? word(id) : T('all'), aside: count(id) }), hint, function () { pick(id); });
      b.setAttribute('aria-pressed', String(id === now));
      box.appendChild(b);
    });
  }
  function kinds(list, field) {
    return list.map(function (f) { return f[field]; }).filter(function (v, i, all) { return all.indexOf(v) === i; }).sort();
  }
  function drawFiles() {
    var list = chosen(), inKind = files.filter(function (f) { return !kind || f.category === kind; });
    choices($('file-kinds'), kind, kinds(files, 'category'), function (id) { return id ? files.filter(function (f) { return f.category === id; }).length : files.length; }, kindWord, 'kind_hint', function (id) { kind = id; type = ''; drawFiles(); });
    choices($('file-types'), type, kinds(inKind, 'extension'), function (id) { return inKind.filter(function (f) { return !id || f.extension === id; }).length; }, function (id) { return id.toUpperCase(); }, 'type_hint', function (id) { type = id; drawFiles(); });
    $('file-stats').textContent = window.i18n.tn('dev_page.files_count', list.length, { size: size(list.reduce(function (sum, f) { return sum + f.size_bytes; }, 0)) });
    var grid = $('file-grid');
    grid.className = 'dev-files' + (asList ? ' list' : '');
    grid.style.setProperty('--tile', $('tile-size').value + 'px');
    grid.textContent = '';
    if (!list.length) { grid.appendChild(el('p', 'dev-small', T('files_none'))); return; }
    list.forEach(function (f) {
      var b = button('dev-file', null, 'file_hint', function () { open(f); });
      b.appendChild(face(f));
      b.appendChild(el('span', '', f.filename));
      b.appendChild(el('span', 'dev-small', kindWord(f.category) + ', ' + size(f.size_bytes)));
      grid.appendChild(b);
    });
  }
  // One file, over the page: how it looks, its facts, and what can be done with it.
  var cameFrom = null;
  function close() {
    if ($('file-shade').hidden) return;
    $('file-shade').hidden = true;
    $('file-shade').textContent = '';
    if (cameFrom) cameFrom.focus();
  }
  function open(f) {
    var shade = $('file-shade'), at = address(f), facts = el('dl');
    cameFrom = document.activeElement;
    shade.textContent = '';
    var card = el('div', 'hos-card', null, { role: 'dialog', 'aria-modal': 'true', 'aria-labelledby': 'file-name', tabindex: '-1' });
    card.appendChild(el('h2', '', f.filename, { id: 'file-name' }));
    card.appendChild(face(f, true));
    [['file_path', at], ['file_kind', kindWord(f.category)], ['file_size', size(f.size_bytes)], ['file_changed', new Date(f.modified * 1000).toLocaleString()]].forEach(function (row) {
      facts.appendChild(el('dt', '', T(row[0])));
      facts.appendChild(el('dd', '', row[1]));
    });
    card.appendChild(facts);
    var line = el('div', 'dev-line');
    var link = function (cls, key, attrs) {
      var a = el('a', 'hos-button ' + cls, T(key), attrs);
      window.i18n.hint(a, 'dev_page.' + key + '_hint');
      line.appendChild(a);
    };
    link('primary', 'open_full', { href: at, target: '_blank', rel: 'noopener' });
    link('secondary', 'download', { href: at, download: f.filename });
    line.appendChild(button('hos-button secondary', T('copy_path'), 'copy_path_hint', function () { copy(at); }));
    line.appendChild(button('hos-button ghost', T('close'), 'close_hint', close));
    card.appendChild(line);
    shade.appendChild(card);
    shade.hidden = false;
    card.focus();
  }
  $('file-shade').addEventListener('click', function (e) { if (e.target === e.currentTarget) close(); });
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape') close(); });
  $('file-search').addEventListener('input', drawFiles);
  $('tile-size').addEventListener('input', drawFiles);
  $('file-view').addEventListener('change', function (e) { asList = e.detail === 1; drawFiles(); });
  function drawTree() {
    var folders = {};
    files.forEach(function (f) {
      var folder = f.path.slice(1, f.path.lastIndexOf('/') + 1);
      (folders[folder] = folders[folder] || []).push(f.filename);
    });
    $('file-tree').textContent = '';
    Object.keys(folders).sort().forEach(function (folder) {
      var fold = el('details', 'hos-fold'), row = el('summary', '', window.i18n.t('common.aside', { words: folder, aside: window.i18n.tn('dev_page.tree_count', folders[folder].length) }));
      window.i18n.hint(row, 'dev_page.tree_hint');
      fold.appendChild(row);
      folders[folder].forEach(function (name) { fold.appendChild(el('div', '', name)); });
      $('file-tree').appendChild(fold);
    });
  }
  fetch('/api/asset-manifest').then(function (r) {
    if (!r.ok) throw new Error(String(r.status));
    return r.json();
  }).then(function (d) {
    files = d.assets;
    $('files-count').textContent = '(' + files.length + ')';
    drawFiles();
    drawTree();
  }).catch(function (e) {
    $('file-grid').textContent = '';
    $('file-grid').appendChild(el('p', 'hos-alert danger', T('files_failed', { why: e.message })));
  });

  // ── Shared pieces and colours: the style sheet's own names and values, as they are now ──
  /** Every name the style sheet gives a value, in its order. */
  function names() {
    var out = [];
    Array.prototype.forEach.call(document.styleSheets, function (sheet) {
      if (!/\/shared\/theme\.css/.test(sheet.href || '')) return;
      Array.prototype.forEach.call(sheet.cssRules, function (rule) {
        if (rule.selectorText !== ':root') return;
        Array.prototype.forEach.call(rule.style, function (name) { if (name.indexOf('--') === 0 && out.indexOf(name) < 0) out.push(name); });
      });
    });
    return out;
  }
  /** A name's value now, a long number cut to two places. */
  function now(name) { return getComputedStyle(document.documentElement).getPropertyValue(name).trim().replace(/(\.\d\d)\d+/g, '$1'); }
  function drawPieces() {
    ['gaps', 'corners', 'letters'].forEach(function (id) { $(id).textContent = ''; });
    names().forEach(function (name) {
      var value = now(name), row;
      if (name.indexOf('--space-') === 0) {
        row = el('div', 'dev-line');
        row.appendChild(el('span', '', name.slice(2) + ' (' + value + ')'));
        var bar = el('div', 'dev-bar');
        bar.style.width = 'calc(' + value + ' * 3)';
        row.appendChild(bar);
        $('gaps').appendChild(row);
      } else if (/^--(widget-)?radius/.test(name)) {
        row = el('div', 'dev-round', name.slice(2) + ' ' + value);
        row.style.borderRadius = value;
        $('corners').appendChild(row);
      } else if (/^--text-(xs|sm|base|lg|\d*xl)$/.test(name)) {
        row = el('div', 'dev-type');
        row.appendChild(el('span', '', name.slice(2) + ' (' + value + ')'));
        var words = el('div', '', T('font_sample'));
        words.style.fontSize = value;
        row.appendChild(words);
        $('letters').appendChild(row);
      }
    });
  }
  // The names a person's own choices change (the Theme page sets them), read once: the ones the values of a
  // theme are (/shared/theme-values.js), and each one settings.js writes in single quotes, one ending in a
  // dash standing for every name that starts so.
  var changes = null;
  function drawColours() {
    changes = changes || fetch('/shared/settings.js').then(function (r) { return r.text(); }).then(function (code) {
      var list = (code.match(/'--[\w-]+'/g) || []).map(function (m) { return m.slice(1, -1); });
      Object.keys(HosTheme.colors).map(function (part) { return HosTheme.colors[part]; }).concat(HosTheme.sizes).forEach(function (names) {
        Object.keys(names).forEach(function (name) { HosTheme.variables(name).forEach(function (v) { list.push('--' + v); }); });
      });
      return list;
    });
    $('swatches').textContent = '';
    $('vars').textContent = '';
    names().forEach(function (name) {
      var value = now(name), row = el('tr');
      if (CSS.supports('color', value)) {
        var one = el('div'), patch = el('i');
        patch.style.background = value;
        one.appendChild(patch);
        one.appendChild(document.createTextNode(name.slice(2)));
        one.appendChild(el('span', '', value));
        $('swatches').appendChild(one);
      }
      row.appendChild(el('td', '', name));
      row.appendChild(el('td', '', value));
      var said = el('td', '', '');
      changes.then(function (list) { said.textContent = list.some(function (n) { return n === name || (/-$/.test(n) && name.indexOf(n) === 0); }) ? T('yes') : T('no'); }, function () {});
      row.appendChild(said);
      $('vars').appendChild(row);
    });
  }

  fromAddress();
})();
