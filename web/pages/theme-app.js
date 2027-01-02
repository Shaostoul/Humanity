// The website's Theme page (pages/theme.html): how the website looks, in one place, and every icon it shares
// with the desktop app. The app's twin is src/gui/pages/theme_page/ (docs/design/theme-page.md). Each control
// names the choice it sets (data-look); shared/settings.js keeps it in this browser and puts it on every page.
// A whole look as a theme, to keep or to share, is theme-share.js's, and what lies behind the pages
// theme-panels.js's.
// The numbers' ranges and the sets of colours for color-blind eyes are the app's too (data/gui/looks/): the
// page is made once they are read, and without those when they cannot be.
Promise.all(['ranges', 'charts'].map(function (file) {
  return fetch('/data/gui/looks/' + file + '.json').then(function (r) { return r.json(); }).catch(function () { return { ranges: {}, own: [], sets: [] }; });
})).then(function (files) {
  'use strict';
  var SETS = files[1].sets;
  window.HosThemeShare.know(files[0], SETS);
  var S = window.hosSettings, D = window.HOS_DEFAULTS, KEY = window.HOS_STORAGE_KEY, H = window.HosTheme, T = window.HosThemeShare;
  var t = function (key, vars) { return window.i18n.t(key, vars); };
  var $ = function (id) { return document.getElementById(id); };
  var all = function (sel) { return Array.prototype.slice.call(document.querySelectorAll(sel)); };

  // ── The theme's own values: its colours and its numbers ──
  // A control names one as color_accent or size_border_radius. Each starts as the theme's (theme.css, made
  // from theme.ron by gen-theme-css.js), the same as the app's, so a person's choice is kept only while it
  // differs from it. Dark pages and light ones have colours of their own: a colour is kept for the ground the
  // page is in, as color_dark_accent.
  function themed(key) { var m = /^(color|size)_(\w+)$/.exec(key); return m ? { color: m[1] === 'color', name: m[2] } : null; }
  function keptAs(key) { var its = themed(key); return its && its.color ? 'color_' + S.ground() + '_' + its.name : key; }
  /** What a choice is with nothing chosen. */
  function own(key) {
    var its = themed(key), part = lookValue(key);
    return its ? T.shipped(S.ground())[its.name] : part ? part.kind.standard[part.name] : D[key];
  }

  // ── How the icons (shared/icons.js), the words, the lines and the ground (shared/settings.js) are drawn ──
  // One way for the four: a look is values by the app's names for them, each kept as <kind>_<name>.
  var KINDS = {
    icon: { standard: window.hosIconStandard, ranges: window.hosIconRanges, file: 'icons', keeps: [] },
    // The font stays the one chosen: a ready-made look is about how it is drawn.
    text: { standard: S.looks.text.standard, ranges: S.looks.text.ranges, file: 'text', keeps: ['font', 'weight'] }, // i18n-exempt: names of values, not words
    line: { standard: S.looks.line.standard, ranges: S.looks.line.ranges, file: 'lines', keeps: [] },
    ground: { standard: S.looks.ground.standard, ranges: S.looks.ground.ranges }, // its files are what is ready-made (theme-panels.js)
  };
  /** Which look, and which value of it, a control changes; null for any other control. */
  function lookValue(key) {
    var m = /^(icon|text|line|ground)_(\w+)$/.exec(key);
    return m && m[2] in KINDS[m[1]].standard ? { of: m[1], kind: KINDS[m[1]], name: m[2] } : null;
  }
  /** The look every icon, all the words or every line has now. */
  function lookOf(of) {
    if (of !== 'icon') return S.look(of);
    var look = {};
    Object.keys(KINDS.icon.standard).forEach(function (k) { var v = kept()['icon_' + k]; look[k] = v === undefined || v === '' ? KINDS.icon.standard[k] : v; });
    return look;
  }
  // One icon may have been given a look of its own: the icons' rows show and change that one alone while it
  // is open.
  var OWN_LOOKS = 'icon_looks_own', chosen = null;
  function ownLooks() { return kept()[OWN_LOOKS] || {}; }
  function ownLook() { return chosen ? ownLooks()[chosen] : undefined; }
  function keepOwn(name, look) {
    var all = ownLooks();
    if (look) all[name] = look; else delete all[name];
    S.change(OWN_LOOKS, Object.keys(all).length ? all : undefined);
  }

  // ── Keeping a choice ──
  function kept() { try { return JSON.parse(localStorage.getItem(KEY)) || {}; } catch (e) { return {}; } }
  /** Reduce Motion is the accessibility module's own (shared/accessibility.js), the same one as Settings':
   *  true, false, or null while the person has not chosen and the device says. */
  function motion() { var v = localStorage.getItem('a11y_reduced_motion'); return v === null ? null : v === 'true'; }
  function setMotion(on) {
    if (window.a11y) window.a11y.setReducedMotion(on);
    else if (on === null) localStorage.removeItem('a11y_reduced_motion');
    else localStorage.setItem('a11y_reduced_motion', String(on));
  }
  function value(key) {
    if (key === 'reduce-motion') return document.documentElement.hasAttribute('data-reduced-motion');
    var part = lookValue(key), alone = part && part.of === 'icon' && ownLook(), v = alone ? alone[part.name] : kept()[keptAs(key)];
    return v === undefined || v === '' ? own(key) : v;
  }
  /** Keep a choice, or drop it when it is what the website comes with. */
  function choose(key, v) {
    var part = lookValue(key), look = {};
    if (part) { look[part.name] = v; chooseLook(part.of, begun(part, look)); return; }
    if (key === 'reduce-motion') setMotion(!!v);
    var values = {};
    values[keptAs(key)] = v === undefined || v === own(key) ? undefined : v;
    // Another accent brings its shade along, so what is pointed at stays its colour (theme.rs shade_accent). The
    // theme's own accent has one of its own.
    if (key === 'color_accent') values[keptAs('color_accent_hover')] = v === own(key) ? undefined : H.accentShade(v, S.ground() === 'light');
    if (key === 'color_hover_glow_color' && !value('size_hover_glow')) values.size_hover_glow = 6; // seen at once, as every glow (begun)
    S.changeAll(values);
    if (window.hosApplyA11yToggles) window.hosApplyA11yToggles();
    show();
  }
  /** Keep these values of a look; of the icons', the chosen icon's own when it has one. */
  function chooseLook(of, values) {
    var alone = of === 'icon' && ownLook(), common = {};
    if (alone) keepOwn(chosen, Object.assign(alone, values));
    else {
      Object.keys(values).forEach(function (k) { common[of + '_' + k] = values[k] === KINDS[of].standard[k] || values[k] === '' ? undefined : values[k]; });
      S.changeAll(common);
    }
    show();
  }
  /** A colour or a fade picked for what is not there yet puts it there, so a person sees what they picked
   *  (the app's begin, in icon_rows.rs, text.rs and lines.rs). */
  function begun(part, look) {
    var now = (part.of === 'icon' && ownLook()) || lookOf(part.of), picked = part.name, icon = part.of === 'icon';
    if (picked === 'color') look.one_color = true;
    if (picked === 'hover_color') look.hover_colored = true;
    if (picked === 'chosen_color') look.chosen_colored = true;
    if ((picked === 'border_color' || picked === 'border_fade') && !now.border) look.border = icon ? 2 : 1;
    if (picked === 'glow_color' && !now.glow) look.glow = icon ? 4 : 6;
    if (picked === 'shadow_color' && !now.shadow_x && !now.shadow_y && !now.shadow_blur) look.shadow_y = 2;
    if (picked === 'tint' && !solidity(now.tint) && look.tint.slice(0, 7) !== now.tint.slice(0, 7)) look.tint = look.tint.slice(0, 7) + '4d'; // three tenths
    return look;
  }

  function words(tag, text, cls) { var e = document.createElement(tag); if (cls) e.className = cls; e.textContent = text; return e; }

  // ── The rows of the theme's colours and numbers ──
  /** What a value is called: the app's words for it. */
  function called(name) {
    var corner = /^realm_(life|play|system|society)(?:_(bright|deep))?$/.exec(name);
    if (corner) return t('theme_page.corners.realm_' + (corner[2] || 'middle'), { corner: t('realm.' + corner[1]) });
    if (/^nav_cat_/.test(name)) return t('nav.' + (name === 'nav_cat_play' ? 'game' : name.slice(8))); // the menu calls Play's first entry Game
    if (name === 'emoji_outline') return t('theme_page.colors.emoji_outline_colour');
    var part = T.partOf(name), group = { controls: 'controls', corners: 'corners', lines: 'lines', colors: name in H.sizes ? 'colors' : 'colors.names', charts: name in H.sizes ? 'charts' : 'colors.names' }[part];
    return t('theme_page.' + (name === 'nav_active_border_width' ? 'controls' : group) + '.' + name);
  }
  function input(type, cls, key, hint) {
    var e = document.createElement('input');
    e.type = type; e.className = cls; e.id = 'look-' + key;
    e.setAttribute('data-look', key);
    e.setAttribute('data-tip-desc', t(hint));
    return e;
  }
  function row(key, name) {
    // What it changes in its own words where the app has them (controls.rs), else what every one like it says.
    var hint = 'theme_page.controls.' + name + '_hint', hinted = function (every) { return t(hint) === hint ? every : hint; };
    var label = words('label', '', 'theme-row'), color = key.indexOf('color_') === 0;
    label.htmlFor = 'look-' + key;
    label.appendChild(words('span', called(name)));
    if (color) {
      label.appendChild(input('color', 'setting-color', key, hinted('theme_page.web.swatch_hint')));
      // One that may be seen through has a second control, for how solid it is.
      if (['dark', 'light'].some(function (g) { return T.shipped(g)[name].length > 7; })) {
        var solid = input('range', 'hos-slider', key, 'theme_page.web.solid_hint');
        solid.id += '-solid';
        solid.min = 0; solid.max = 100;
        solid.setAttribute('data-solid', '');
        solid.setAttribute('aria-label', t('theme_page.web.solid', { name: called(name) }));
        label.appendChild(solid);
      }
    } else {
      var range = T.ranges()[name], slider = input('range', 'hos-slider', key, hinted('theme_page.web.slider_hint')), share = !H.sizes[name][0];
      slider.min = range[0] * (share ? 100 : 1); slider.max = range[1] * (share ? 100 : 1);
      slider.step = !share && range[1] <= 6 ? 0.5 : 1;
      slider.setAttribute('data-unit', share ? '%' : 'px');
      label.appendChild(slider);
      label.appendChild(words('span', '', 'setting-value'));
    }
    return label;
  }
  // Which card of Buttons and sizes a number is on (controls.rs); the other parts have one card each.
  function cardOf(name) { if (/^person_/.test(name)) return 'people'; var part = T.partOf(name); return part !== 'controls' ? part : /^(hover_|off_solid|button_fill)/.test(name) ? 'pointed' : /^slider_/.test(name) ? 'sliders' : /^(spacing_|card_padding|button_pad|row_gap|section_gap|item_padding)/.test(name) ? 'space' : 'sizes'; }
  all('[data-rows]').forEach(function (box) {
    var of = box.getAttribute('data-rows').split(':'), card = of[1], seen = function (name) { return H.variables(name).length && H.unseen.indexOf(name) < 0; };
    if (of[0] === 'color') Object.keys(H.colors[card]).filter(seen).forEach(function (name) { box.appendChild(row('color_' + name, name)); });
    else Object.keys(H.sizes).filter(function (name) { return seen(name) && cardOf(name) === card && T.ranges()[name]; }).forEach(function (name) { box.appendChild(row('size_' + name, name)); });
  });

  // A few people, from every part of the colour circle, to see their colours on (colors.rs `people`).
  all('[data-people]').forEach(function (box) {
    [[20, 'Ada'], [65, 'Ben'], [110, 'Chidi'], [155, 'Dana'], [200, 'Emil'], [245, 'Fatima'], [290, 'Goran'], [335, 'Hana']].forEach(function (one) { // i18n-exempt: sample people's names
      var who = words('span', one[1], 'theme-person');
      who.style.setProperty('--picture', window.HosPersonColor.ink(one[0], 'picture'));
      who.style.color = window.HosPersonColor.ink(one[0]);
      box.appendChild(who);
    });
  });

  // ── The controls ──
  var CONTROLS = all('[data-look]');
  /** A share of one, shown in percent: the looks and the numbers have a few. */
  function isShare(el) { var key = el.getAttribute('data-look'); return !!(lookValue(key) || themed(key)) && el.getAttribute('data-unit') === '%'; }
  function solidity(color) { return Math.round((color.length > 7 ? parseInt(color.slice(7), 16) / 255 : 1) * 100); }
  function read(el) {
    if (el.type === 'checkbox') return el.checked;
    var key = el.getAttribute('data-look'), its = themed(key);
    if (el.hasAttribute('data-solid')) {
      // How solid a colour is: the end of its #rrggbbaa, the theme's own to the digit.
      var part = parseFloat(el.value), now = value(key), was = own(key);
      return T.short(now.slice(0, 7) + (solidity(was) === part ? was.slice(7) : Math.round(part * 2.55).toString(16).padStart(2, '0')));
    }
    if (el.type === 'range' && its) {
      // The step nearest the theme's own number is that number (7.69 on a slider of whole steps).
      var many = isShare(el) ? 100 : 1, at = parseFloat(el.value) / many, start = own(key);
      return Math.abs(at - start) <= parseFloat(el.step) / 2 / many ? start : at;
    }
    if (el.type === 'range') return isShare(el) ? Math.round(parseFloat(el.value)) / 100 : parseFloat(el.value);
    if (el.type === 'color') return el.value.toLowerCase() + value(key).slice(7); // as solid as it was
    return el.type === 'text' ? el.value.trim() : el.value;
  }
  function said(key, v, unit) {
    if (key === 'contentWidth' && v === 0) return t('theme_page.web.width_full');
    // A size is said as a person would say it: 16px for the theme's own 15.78, a tenth only where it shows.
    if (unit === 'px' && typeof v === 'number') return (Math.abs(v) < 10 ? +v.toFixed(1) : Math.round(v)) + unit;
    return (typeof v === 'number' ? +v.toFixed(2) : v) + unit;
  }
  /** Every control says what is chosen now, and the samples are looked at again. */
  function show() {
    CONTROLS.forEach(function (el) {
      var key = el.getAttribute('data-look'), v = value(key);
      if (isShare(el)) v = Math.round(v * 100);
      if (el.hasAttribute('data-solid')) v = solidity(v);
      if (el.type === 'color') v = v.slice(0, 7);
      if (el.type === 'checkbox') el.checked = !!v; else el.value = v;
      var words = el.parentNode.querySelector('.setting-value');
      if (words) words.textContent = said(key, v, el.getAttribute('data-unit') || '');
    });
    var accent = value('color_accent');
    all('.theme-accent').forEach(function (b) { b.setAttribute('aria-pressed', String(b.getAttribute('data-colour') === accent)); });
    if (window.HosWidgets) window.HosWidgets.fillAll();
    $('theme-hard').hidden = !hard();
    $('theme-hard-icons').hidden = !hardIcons();
    showLooks();
    showFont();
    showThemes();
    showSets();
    if (showPanels) showPanels();
    startLooksTheSame();
  }
  CONTROLS.forEach(function (el) {
    el.addEventListener(el.type === 'range' || el.type === 'color' ? 'input' : 'change', function () { choose(el.getAttribute('data-look'), read(el)); });
  });
  // The size chosen on the top bar's button (shell.js).
  window.addEventListener('hos-size', function () { show(); });
  // The ready-made accents (data/gui/looks/accents.json), the app's too.
  fetch('/data/gui/looks/accents.json').then(function (r) { return r.json(); }).then(function (file) {
    file.accents.forEach(function (a) {
      var b = document.createElement('button'), key = 'theme_page.accents.names.' + a.id, name = t(key);
      b.type = 'button';
      b.className = 'theme-accent';
      b.style.background = a.color;
      b.setAttribute('data-colour', a.color.toLowerCase());
      b.setAttribute('aria-label', name === key ? a.id : name); // one added to the file before its word
      b.setAttribute('data-tip', b.getAttribute('aria-label'));
      b.setAttribute('data-tip-desc', t('theme_page.accents.hint'));
      b.setAttribute('aria-pressed', String(a.color.toLowerCase() === value('color_accent')));
      b.addEventListener('click', function () { choose('color_accent', a.color.toLowerCase()); });
      $('accents').appendChild(b);
    });
  }).catch(function () { /* the row below picks any colour without them */ });

  // ── Whether the words can be read ──
  /** How far apart two colours are, 1 to 21 (WCAG's contrast). */
  function apart(a, b) { return H.contrast(H.parts(a).slice(0, 3), H.parts(b).slice(0, 3)); }
  /** The words too close to what they are written on (WCAG's 4.5 to 1, as the app's strip.rs), or a chosen
   *  colour too close to the page (3 to 1, the least for the parts of a control). The website's own are never
   *  complained of. */
  function hard() {
    var of = function (name) { return value('color_' + name); }, chosen = function (name) { return of(name) !== own('color_' + name); };
    return ['text_primary', 'text_secondary'].some(function (ink) { return ['bg_panel', 'bg_card'].some(function (on) { return (chosen(ink) || chosen(on)) && apart(of(ink), of(on)) < 4.5; }); })
      || ['accent', 'success', 'danger', 'warning'].some(function (ink) { return chosen(ink) && apart(of(ink), of('bg_primary')) < 3; });
  }

  /** The icons all one colour too close to the page, with no border that stands out (icon_rows.rs). */
  function hardIcons() {
    var look = lookOf('icon'), shows = function (c) { return apart(c, value('color_bg_primary')) >= 3; };
    if (!look.one_color) return false;
    return !shows(look.color) && !(look.border && shows(look.border_color));
  }

  // ── The ways back ──
  // Which top bar and how its buttons show are kept by the shell (window.hosNav) in the same place.
  var BAR = ['nav_display_mode', 'nav_separator', 'nav_top_bar'];
  var opened = kept(), openedStill = motion();
  /** The part of the page a kept choice belongs to; undefined for one that is none of this page's. */
  function partOfKey(key) {
    var m = /^(?:color_(?:dark|light)|size)_(\w+)$/.exec(key), el;
    if (m) return T.partOf(m[1]);
    if (BAR.indexOf(key) >= 0) return 'corners';
    if (key === OWN_LOOKS) return 'icons';
    if (key === 'space-bg' || key === 'ground_file') return 'panels';
    el = CONTROLS.find(function (e) { return e.getAttribute('data-look') === key; });
    return el && el.closest('.settings-section').id.slice(5);
  }
  /** Put one part's choices, or every part's, back to what `from` holds of them. A top bar chosen again needs
   *  the page drawn again. */
  function back(part, from, still) {
    var now = kept(), values = {};
    Object.keys(now).concat(Object.keys(from)).forEach(function (k) { var of = partOfKey(k); if (of && (!part || of === part)) values[k] = from[k]; });
    var bar = BAR.some(function (k) { return k in values && now[k] !== from[k]; });
    if (!part || part === 'movement') { setMotion(still); values['reduce-motion'] = still || undefined; }
    S.changeAll(values);
    if (window.hosApplyA11yToggles) window.hosApplyA11yToggles();
    if (bar) location.reload(); else show();
  }
  $('theme-undo').addEventListener('click', function () { back(null, opened, openedStill); });
  $('theme-start').addEventListener('click', function () { back(null, {}, null); });
  all('[data-start-part]').forEach(function (b) { b.addEventListener('click', function () { back(b.getAttribute('data-start-part'), {}, null); }); });
  /** Back to the start is always drawn as the website comes, so it can be found whatever was chosen. */
  function startLooksTheSame() {
    var b = $('theme-start');
    ['--accent', '--bg-card', '--bg-hover', '--bg-input', '--bg-secondary', '--border', '--radius', '--text', '--text-secondary'].forEach(function (name) {
      var v = T.variable(name, S.ground());
      if (v) b.style.setProperty(name, v);
    });
  }

  // ── The parts: the list A to Z in the language shown, each with an address of its own ──
  var list = $('theme-parts'), parts = all('#theme-parts .s-nav');
  parts.sort(function (a, b) { return a.textContent.localeCompare(b.textContent, document.documentElement.lang || undefined, { sensitivity: 'base' }); })
    .forEach(function (b) {
      list.appendChild(b);
      b.addEventListener('click', function () { location.hash = b.getAttribute('data-part'); });
    });
  function open() {
    var id = location.hash.slice(1), known = parts.some(function (b) { return b.getAttribute('data-part') === id; });
    if (!known) id = 'icons'; // what the page opens on, as the app's
    parts.forEach(function (b) {
      var on = b.getAttribute('data-part') === id;
      b.classList.toggle('active', on);
      if (on) b.setAttribute('aria-current', 'true'); else b.removeAttribute('aria-current');
    });
    all('#theme-app .settings-section').forEach(function (s) { s.classList.toggle('active', s.id === 'part-' + id); });
    document.querySelector('#theme-app .s-main').scrollTop = 0;
  }
  window.addEventListener('hashchange', open);

  // ── Every icon ──
  var SIZES = [14, 18, 24, 32, 48, 64, 96]; // a line of text's, a button's, a corner's, and larger (icons.rs)
  var names = window.hosIconNames();
  function picture(name, size) { var s = document.createElement('span'); s.insertAdjacentHTML('beforeend', hosIcon(name, size)); return s.firstChild; }
  var tiles = names.map(function (name) {
    var b = document.createElement('button');
    b.type = 'button';
    b.className = 'theme-icon';
    b.setAttribute('aria-pressed', 'false');
    b.setAttribute('data-tip-desc', t('theme_page.icons.tile_hint'));
    b.appendChild(picture(name, 36));
    b.appendChild(words('span', name));
    b.addEventListener('click', function () { one(chosen === name ? null : name); });
    $('icon-list').appendChild(b);
    return b;
  });
  /** One icon at every size, with its file; none closes it. */
  function one(name) {
    chosen = name;
    show();
    tiles.forEach(function (b, i) { b.setAttribute('aria-pressed', String(names[i] === name)); });
    var card = $('icon-one');
    card.hidden = !name;
    card.textContent = '';
    if (!name) return;
    card.appendChild(words('h2', name));
    var row = words('div', '', 'theme-sizes');
    SIZES.forEach(function (size) { var s = document.createElement('span'); s.appendChild(picture(name, size)); s.appendChild(words('small', String(size))); row.appendChild(s); });
    card.appendChild(row);
    card.appendChild(words('p', t('theme_page.web.icon_file', { file: 'data/gui/icons/' + name + '.svg' }), 'theme-small'));
    var alone = words('button', t(ownLook() ? 'theme_page.icons.look.own_drop' : 'theme_page.icons.look.own_give'), 'hos-button secondary');
    alone.type = 'button';
    alone.setAttribute('data-tip-desc', t(ownLook() ? 'theme_page.icons.look.own_drop_hint' : 'theme_page.icons.look.own_give_hint'));
    alone.addEventListener('click', function () { keepOwn(name, ownLook() ? null : lookOf('icon')); one(name); });
    card.appendChild(alone);
    card.appendChild(document.createTextNode(' '));
    var copy = words('button', t('theme_page.icons.copy_name'), 'hos-button secondary');
    copy.type = 'button';
    copy.setAttribute('data-tip-desc', t('theme_page.icons.copy_name_hint'));
    copy.addEventListener('click', function () { navigator.clipboard.writeText(name).then(function () { copy.textContent = t('theme_page.icons.copied'); }); });
    card.appendChild(copy);
    card.scrollIntoView({ block: 'nearest' });
  }
  // ── The ready-made looks (data/gui/looks/, the app's too), and whose the icons' rows are ──
  var ready = [];
  function showLooks() {
    var look = ownLook();
    $('icon-look-title').textContent = look ? t('theme_page.icons.look.title_one', { name: chosen }) : t('theme_page.icons.look.title_all');
    $('icon-look-note').textContent = t(look ? 'theme_page.icons.look.note_one' : 'theme_page.icons.look.note_all');
    ready.forEach(function (r) {
      var now = (r.of === 'icon' && look) || lookOf(r.of), on = Object.keys(r.look).every(function (k) { return r.look[k] === now[k]; });
      r.button.classList.toggle('active', on);
      r.button.setAttribute('aria-pressed', String(on));
    });
  }
  Object.keys(KINDS).filter(function (of) { return KINDS[of].file; }).forEach(function (of) {
    var kind = KINDS[of];
    fetch('/data/gui/looks/' + kind.file + '.json').then(function (r) { return r.json(); }).then(function (file) {
      file.looks.map(function (l) {
        var key = 'theme_page.' + kind.file + '.looks.' + l.id, name = t(key), look = {};
        Object.keys(kind.standard).forEach(function (k) { if (kind.keeps.indexOf(k) < 0) look[k] = l[k] === undefined ? kind.standard[k] : l[k]; });
        var b = words('button', name === key ? l.id : name, 'hos-button secondary'); // a look added before its word
        b.type = 'button';
        b.setAttribute('data-tip-desc', t('theme_page.icons.look.ready_hint'));
        b.addEventListener('click', function () { chooseLook(of, look); });
        return { of: of, button: b, look: look, plain: Object.keys(l).length === 1 };
      }).sort(function (a, b) { return b.plain - a.plain || a.button.textContent.localeCompare(b.button.textContent, document.documentElement.lang || undefined, { sensitivity: 'base' }); })
        .forEach(function (r) { ready.push(r); $('ready-' + kind.file).appendChild(r.button); });
      showLooks();
    }).catch(function () { /* the rows below do everything without them */ });
  });
  CONTROLS.forEach(function (el) {
    var part = lookValue(el.getAttribute('data-look')), range = part && part.kind.ranges[part.name], many = isShare(el) ? 100 : 1;
    if (range) { el.min = range[0] * many; el.max = range[1] * many; }
  });

  // ── The font: any by its name, and the well-known ones this device has in the list ──
  // A browser does not say which fonts a device has, so each of these is asked for by name.
  fetch('/data/gui/known_fonts.json').then(function (r) { return r.json(); }).then(function (known) {
    known.fonts.filter(S.hasFont).forEach(function (name) { $('fonts-here').appendChild(document.createElement('option')).value = name; });
  }).catch(function () { /* the list stays empty; a name can still be typed */ });
  function showFont() {
    var name = value('text_font'), here = !name || S.hasFont(name), said = $('font-not-here');
    said.hidden = here;
    if (!here) said.textContent = t('theme_page.web.font_not_here', { font: name });
  }

  // ── Maps and charts: the sets of colours for color-blind eyes, and a sample as such eyes see it (charts.rs) ──
  var setButtons = [], EYES = ['full', 'protan', 'deutan', 'tritan', 'none'];
  function choice(name, hint, press) {
    var b = words('button', name, 'hos-button secondary');
    b.type = 'button';
    b.setAttribute('data-tip-desc', hint);
    b.addEventListener('click', press);
    return b;
  }
  function pressed(b, on) { b.classList.toggle('active', on); b.setAttribute('aria-pressed', String(on)); }
  [null].concat(SETS.map(function (s) { return s.id; })).forEach(function (id) {
    var key = 'theme_page.charts.sets.' + id, name = t(key), hint = t(key + '_hint'); // a set added before its words
    var b = choice(id ? (name === key ? id : name) : t('theme_page.web.font_own'), t(!id ? 'theme_page.web.charts.own_hint' : hint === key + '_hint' ? 'theme_page.charts.sets.any_hint' : key + '_hint'), function () { S.changeAll(T.setChoices(id)); show(); });
    setButtons.push({ id: id, button: b });
    $('color-sets').appendChild(b);
  });
  function showSets() { var on = T.colorSet(kept(), S.ground()); setButtons.forEach(function (s) { pressed(s.button, s.id === on); }); }
  EYES.forEach(function (eyes) {
    var key = 'theme_page.charts.eyes.' + eyes, b = choice(t(key), t(key + '_hint'), function () {
      all('#seen-by .hos-button').forEach(function (other) { pressed(other, other === b); });
      $('eyes-sample').style.filter = eyes === 'full' ? '' : 'url(#eyes-' + eyes + ')';
    });
    pressed(b, eyes === 'full');
    $('seen-by').appendChild(b);
  });

  // ── Panels and backgrounds ──
  var showPanels = window.HosThemePanels({
    t: t, words: words, value: value, look: function () { return lookOf('ground'); }, chooseLook: function (values) { chooseLook('ground', values); },
    change: function (choices) { S.changeAll(choices); if (window.hosApplyA11yToggles) window.hosApplyA11yToggles(); show(); },
    ink: function (name) { return value('color_' + name).slice(0, 7); },
  });

  // ── Themes: a whole look in one press (the app's themes.rs) ──
  var OWN = 'humanity_themes', made = [], mine = [];
  /** A theme's colours and lines as its tile shows them, worked out once. */
  function dress(theme) {
    var worn = T.choicesOf(theme.values), shipped = T.shipped(worn.ground);
    return { values: T.valuesOf(worn.choices, worn.ground), of: function (name) {
      var c = worn.choices, v = c['color_' + worn.ground + '_' + name]; if (v === undefined) v = c['size_' + name];
      return v === undefined ? shipped[name] : v;
    }, line: worn.choices.line_width === undefined ? 1 : worn.choices.line_width };
  }
  /** One theme in its own colours: its name on its panel, and a box on it with its button, its quiet words and
   *  its colours for done, careful and danger. */
  function tile(theme, name) {
    var b = words('button', '', 'theme-tile'), look = dress(theme), box = words('span', '', 'theme-tile-box'), button = words('span', 'Aa', 'theme-tile-button'), quiet = words('span', 'Aa'); // i18n-exempt: letters to see the ink by, in every language
    b.type = 'button';
    b.setAttribute('aria-label', name);
    b.setAttribute('data-tip-desc', t('theme_page.themes.tile_hint'));
    b.style.background = look.of('bg_panel');
    b.appendChild(words('strong', name)).style.color = look.of('text_primary');
    Object.assign(box.style, { background: look.of('bg_card'), border: Math.min(3, look.line) + 'px solid ' + look.of('border'), borderRadius: Math.min(12, look.of('border_radius')) + 'px' });
    Object.assign(button.style, { background: look.of('accent'), color: look.of('text_on_accent'), borderRadius: Math.min(12, look.of('border_radius_widget')) + 'px' });
    quiet.style.color = look.of('text_secondary');
    box.appendChild(button); box.appendChild(quiet);
    ['danger', 'warning', 'success'].forEach(function (c) { box.appendChild(document.createElement('i')).style.background = look.of(c); });
    b.appendChild(box);
    b.addEventListener('click', function () { T.wear(theme.values, kept()); say('theirs-said', ''); show(); });
    return { button: b, values: look.values };
  }
  function say(where, words, wrong) { $(where).textContent = words; $(where).classList.toggle('theme-warn', !!wrong); }
  /** Which tile is the look now, and whether the name typed is one that is kept already. */
  function showThemes() {
    var now = T.valuesOf(kept(), S.ground());
    made.concat(mine).forEach(function (m) { m.button.setAttribute('aria-pressed', String(T.isOn(m.values, now))); });
    var name = T.tidy($('theme-name').value), there = keptThemes().some(function (o) { return o.name === name; }), keep = $('theme-keep');
    keep.disabled = !name;
    keep.textContent = t(there ? 'theme_page.themes.replace' : 'theme_page.themes.keep');
    keep.setAttribute('data-tip-desc', t(there ? 'theme_page.themes.replace_hint' : 'theme_page.themes.keep_hint'));
  }
  /** The person's own, A to Z. One that does not read is left where it is and not shown. */
  function keptThemes() {
    var list;
    try { list = JSON.parse(localStorage.getItem(OWN)); } catch (e) { /* nothing readable kept */ }
    return (Array.isArray(list) ? list : []).map(function (o) { return T.read(JSON.stringify(o)); }).filter(function (o) { return !o.why && o.name; })
      .sort(function (a, b) { return a.name.localeCompare(b.name, document.documentElement.lang || undefined, { sensitivity: 'base' }); });
  }
  function keepThemes(list) { try { localStorage.setItem(OWN, JSON.stringify(list)); return true; } catch (e) { return false; } }
  function small(key, hint, press) {
    var b = words('button', t(key), 'hos-button secondary');
    b.type = 'button';
    b.setAttribute('data-tip-desc', t(hint));
    b.addEventListener('click', press);
    return b;
  }
  function drawOwn() {
    var list = keptThemes(), box = $('themes-own');
    box.textContent = '';
    $('themes-none').hidden = !!list.length;
    mine = list.map(function (theme) {
      var one = tile(theme, theme.name), cell = words('div', '', 'theme-own'), row = words('div', '', 'theme-own-row');
      row.appendChild(small('theme_page.themes.copy', 'theme_page.themes.copy_hint', function () { navigator.clipboard.writeText(T.text(theme)).then(function () { say('own-said', t('theme_page.themes.copied')); }); }));
      row.appendChild(small('theme_page.web.themes.file', 'theme_page.web.themes.file_hint', function () {
        var a = document.createElement('a'); // hint-exempt: never shown, it only starts the browser's own download
        a.href = URL.createObjectURL(new Blob([T.text(theme)], { type: 'application/json' }));
        a.download = theme.name.replace(/[<>:"/\\|?*]/g, '_') + '.json';
        a.click();
        setTimeout(function () { URL.revokeObjectURL(a.href); }, 1000);
      }));
      var hold = words('button', '', 'hos-hold');
      hold.type = 'button';
      hold.setAttribute('data-tip-desc', t('theme_page.web.themes.remove_hint'));
      hold.appendChild(words('span', '', 'hold-ring')); hold.appendChild(words('span', t('theme_page.web.themes.remove')));
      var gone = function () { keepThemes(keptThemes().filter(function (o) { return o.name !== theme.name; })); drawOwn(); showThemes(); say('own-said', t('theme_page.themes.removed')); $('theme-name').focus(); };
      window.holdToConfirm(hold, { seconds: 1, onConfirm: gone });
      row.appendChild(hold);
      cell.appendChild(one.button); cell.appendChild(row); box.appendChild(cell);
      return one;
    });
  }
  $('theme-name').addEventListener('input', showThemes);
  $('theme-keep').addEventListener('click', function () {
    var file = T.file($('theme-name').value, $('theme-by').value, T.valuesOf(kept(), S.ground()));
    var well = keepThemes(keptThemes().filter(function (o) { return o.name !== file.name; }).concat(file));
    drawOwn(); showThemes();
    say('own-said', t(well ? 'theme_page.themes.kept' : 'theme_page.web.themes.not_kept'), !well);
  });
  /** Put on a theme someone made, and say what it was and what of it could not be used. */
  function putOn(theme) {
    if (theme.why) { say('theirs-said', t(theme.why), true); return false; }
    // Their picture 1 is not this person's picture 1.
    var g = theme.values.ground, theirs = g && /^mine-/.test(g.file);
    var left = T.wear(theirs ? Object.assign({}, theme.values, { ground: Object.assign({}, g, { file: '' }) }) : theme.values, kept()), name = theme.name || t('theme_page.themes.unnamed');
    if (theirs) left.push('ground.file');
    var said = theme.by ? t('theme_page.themes.put_on_by', { name: name, by: theme.by }) : t('theme_page.themes.put_on', { name: name });
    // Named, so it can be put right by whoever made it; a few of them say enough.
    if (left.length) said += ' ' + t('theme_page.themes.left_out', { n: left.length, names: left.slice(0, 8).map(function (n) { return n.slice(0, 60); }).join(', ') });
    $('theme-name').value = theme.name; $('theme-by').value = theme.by || '';
    say('theirs-said', said);
    show();
    return true;
  }
  $('theme-open').addEventListener('click', function () {
    var pick = document.createElement('input'); // hint-exempt: never shown, it only opens the browser's own list of files
    pick.type = 'file';
    pick.accept = '.json,application/json';
    pick.addEventListener('change', function () {
      var file = pick.files[0];
      if (!file) return;
      if (file.size > T.MOST_BYTES) { say('theirs-said', t('theme_page.themes.too_big'), true); return; }
      file.text().then(function (words) { putOn(T.read(words)); }, function () { say('theirs-said', t('theme_page.themes.unreadable'), true); });
    });
    pick.click();
  });
  $('theme-pasted').addEventListener('input', function () { $('theme-use').disabled = !this.value.trim(); });
  $('theme-use').addEventListener('click', function () { if (putOn(T.read($('theme-pasted').value))) { $('theme-pasted').value = ''; this.disabled = true; } });
  fetch('/data/gui/looks/themes.json').then(function (r) { return r.json(); }).then(function (file) {
    var list = file.themes.map(function (theme) { var key = 'theme_page.themes.names.' + theme.id, name = t(key); return { theme: theme, name: name === key ? theme.id : name, plain: !Object.keys(theme.values).length }; });
    list.sort(function (a, b) { return b.plain - a.plain || a.name.localeCompare(b.name, document.documentElement.lang || undefined, { sensitivity: 'base' }); });
    made = list.map(function (l) { var one = tile(l.theme, l.name); $('themes-ready').appendChild(one.button); return one; });
    showThemes();
  }).catch(function () { /* a person's own, and anyone else's, are there without them */ });
  drawOwn();

  function find() {
    var wanted = $('icon-search').value.trim().toLowerCase().split(/\s+/).filter(Boolean), shown = 0;
    tiles.forEach(function (b, i) {
      var on = wanted.every(function (w) { return names[i].indexOf(w) >= 0; });
      b.hidden = !on;
      if (on) shown++;
    });
    $('icon-count').textContent = t('theme_page.icons.count', { shown: shown, all: names.length });
  }
  $('icon-search').addEventListener('input', find);
  ['home', 'settings', 'chat'].forEach(function (name) { $('sample-icons').appendChild(picture(name, 24)); $('sample-icons').appendChild(document.createTextNode(' ')); });

  find();
  open();
  show();
  // Chosen in another tab, or Settings: said here too.
  window.addEventListener('storage', function (e) { if (e.key === OWN) drawOwn(); if (e.key === KEY || e.key === OWN || e.key === 'a11y_reduced_motion') show(); });
  $('theme-app').setAttribute('data-made', ''); // for the tests: every row is there
});
