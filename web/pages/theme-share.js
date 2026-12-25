/**
 * A whole look as a theme, on the website: a ready-made one (data/gui/looks/themes.json), one a person keeps
 * under a name in this browser, or one someone sent them. The app reads and writes the same
 * (src/gui/theme/share.rs; docs/design/theme-page.md, step 5).
 *
 *   { "humanityos_theme": 1, "name": "Night garden", "by": "Ada", "values": { "accent": "#44cc66", "text": { "border": 1 } } }
 *
 * It holds names and values and nothing else, only those that differ from the look it starts from: the one
 * the website comes with, or, when its page (bg_primary) is light, the light mode. It may come from anyone,
 * so it is checked before it is used: a number is held to its range, and what is not known here, or cannot
 * be read, is left out and named. What a person set for their own eyes and hands is never in it and never
 * changed by one (ranges.json's "own", OWN_OF_TEXT below, and a set of colours for color-blind eyes).
 *
 *   HosThemeShare.know(file, sets)    data/gui/looks/ranges.json and charts.json, read once before any of the rest
 *   HosThemeShare.shipped(ground)     every value the website draws, as it comes: 'dark' or 'light'
 *   HosThemeShare.valuesOf(kept, ground)   what a person chose (humanity_settings) as a theme's values
 *   HosThemeShare.choicesOf(values)   { ground, choices, left }: the other way round, checked
 *   HosThemeShare.wear(values, kept)  put a theme on; the names of what could not be used come back
 *   HosThemeShare.isOn(theme, now)    are these values the look now
 *   HosThemeShare.colorSet(kept, ground), .setChoices(id)   the set of colours that is on, and the choices of one
 *   HosThemeShare.file(name, by, values), .text(file), .read(text)   a theme as its file holds it
 *   HosThemeShare.partOf(name)        the part of the Theme page a value belongs to
 */
(function () {
  'use strict';
  var H = window.HosTheme, S = window.hosSettings;
  /** The largest text read as a theme, and the longest name kept (share.rs). */
  var MOST_BYTES = 256 * 1024, MOST_LETTERS = 60;
  var has = function (o, k) { return Object.prototype.hasOwnProperty.call(o, k); };
  var plain = function (o) { return !!o && typeof o === 'object' && !Array.isArray(o); };

  // The colours by the part of the page they are on, and the numbers' ranges once ranges.json is read.
  var COLORS = Object.assign({}, ...Object.values(H.colors)), ranges = {}, own = [], sets = [];
  function know(file, ofColors) { ranges = file.ranges; own = file.own; sets = ofColors; }
  function partOf(name) {
    if (has(COLORS, name)) return has(H.colors.corners, name) || has(H.colors.categories, name) ? 'corners' : has(H.colors.lines, name) ? 'lines' : has(H.colors.pointed, name) ? 'controls' : has(H.colors.charts, name) || has(H.colors.maps, name) ? 'charts' : 'colors';
    if (/^attack_|_animation/.test(name)) return 'movement';
    if (/^(nav|realm)_/.test(name)) return 'corners';
    if (/^map_/.test(name)) return 'charts';
    if (/^border_radius|^(badge|pill)_radius$/.test(name)) return 'lines';
    return name === 'emoji_outline_width' || /^person_/.test(name) ? 'colors' : 'controls';
  }

  // ── The looks a theme holds as a set: a theme's name for each, the name its choices are kept by, its values ──
  var SETS = {
    text: { key: 'text_', of: S.looks.text },
    lines: { key: 'line_', of: S.looks.line },
    icons: { key: 'icon_', of: { standard: window.hosIconStandard, ranges: window.hosIconRanges } },
    ground: { key: 'ground_', of: S.looks.ground },
  };
  // The look of the 3D game's screen (src/gui/theme/game_look.rs) is the app's alone: carried here as it
  // came, so a theme from the app goes back whole, and checked where it is drawn.
  var GAME = 'game_';
  function carried(name, v) {
    var well = /^[a-z_]{1,40}$/.test(name) && (typeof v === 'number' ? isFinite(v) : typeof v === 'string' && (H.parts(v) || /^[a-z_]{1,40}$/.test(v)));
    return well ? (H.parts(v) ? short(v) : v) : undefined;
  }
  var OWN_OF_TEXT = ['letters', 'lines'], FONT = ['font', 'weight'];
  /** A value of a set as it is kept; undefined for what cannot be. */
  function fit(set, name, v) {
    if (!has(set.standard, name)) return undefined;
    var range = set.ranges[name], was = set.standard[name];
    if (range) return typeof v === 'number' && isFinite(v) ? Math.min(range[1], Math.max(range[0], v)) : undefined;
    if (typeof was === 'boolean') return typeof v === 'boolean' ? v : undefined;
    if (typeof v !== 'string') return undefined;
    if (name === 'font') return tidy(v);
    if (name === 'file') return S.isFile(v) ? v : undefined;
    if (set.patterns && name === 'pattern') return set.patterns.indexOf(v) >= 0 ? v : undefined;
    return H.parts(v) ? short(v) : undefined;
  }
  /** A colour one way only: small letters, and no "ff" for one that is not see-through. */
  function short(hex) { return hex.toLowerCase().replace(/^(#.{6})ff$/, '$1'); }

  // ── What the website comes with ──
  /** Every value the website draws, as shared/theme.css has it, whatever a person's choices put over it. */
  function read(light) {
    var found = {}, out = {};
    Array.prototype.forEach.call(document.styleSheets, function (sheet) {
      if (!sheet.href || !/\/shared\/theme\.css/.test(sheet.href)) return;
      var rules;
      try { rules = sheet.cssRules; } catch (e) { return; }
      [':root'].concat(light ? ':root[data-theme="light"]' : []).forEach(function (sel) {
        Array.prototype.forEach.call(rules, function (r) {
          if (r.selectorText !== sel) return;
          for (var i = 0; i < r.style.length; i++) if (r.style[i].slice(0, 2) === '--') found[r.style[i]] = r.style.getPropertyValue(r.style[i]).trim();
        });
      });
    });
    Object.keys(COLORS).concat(Object.keys(H.sizes)).forEach(function (name) {
      var first = H.variables(name)[0], v = first && found['--' + first] ? H.read(name, found['--' + first]) : undefined;
      if (v !== undefined) out[name] = v;
    });
    return { variables: found, values: out };
  }
  // The sheet does not change while the page is open, so it is read once.
  var SHIPPED = { dark: read(false), light: read(true) };
  function shipped(ground) { return SHIPPED[ground].values; }
  /** A variable of theme.css as it comes. */
  function variable(name, ground) { return SHIPPED[ground].variables[name]; }

  // ── The sets of colours for color-blind eyes (the app's eyes.rs) ──
  // A set is the person's, like the size of their words. It is on when every colour of it that the website
  // draws is the one in use; those it does not draw stay out of the choices.
  function drawn(values) { return Object.keys(values).filter(function (name) { return H.variables(name).length; }); }
  function ofASet(name) { return sets.some(function (s) { return has(s.dark, name) || has(s.light, name); }); }
  function colorSet(kept, ground) {
    var now = function (name) { var v = kept['color_' + ground + '_' + name]; return v === undefined ? shipped(ground)[name] : v; };
    var on = sets.find(function (s) { return drawn(s[ground]).length && drawn(s[ground]).every(function (name) { return now(name) === short(s[ground][name]); }); });
    return on ? on.id : null;
  }
  /** The choices of the set by this id, for dark pages and light ones; null: none, so those colours are the
   *  website's own. */
  function setChoices(id) {
    var out = {}, set = sets.find(function (s) { return s.id === id; });
    ['dark', 'light'].forEach(function (ground) {
      sets.forEach(function (s) { drawn(s[ground]).forEach(function (name) { out['color_' + ground + '_' + name] = undefined; }); });
      if (set) drawn(set[ground]).forEach(function (name) { out['color_' + ground + '_' + name] = short(set[ground][name]); });
    });
    return out;
  }

  // ── A look as a theme's values, and back ──
  var SPACES = ['spacing_xs', 'spacing_sm', 'spacing_md', 'spacing_lg', 'spacing_xl'];
  /** What differs from the look a theme on this ground starts from, by name, A to Z; always the page of a
   *  light one, which says that it is. */
  function valuesOf(kept, ground) {
    var start = shipped(ground), colors = 'color_' + ground + '_', out = {}, set = colorSet(kept, ground);
    var add = function (name, v) { if (v !== undefined && v !== start[name] && !(set && ofASet(name))) out[name] = v; };
    Object.keys(kept).forEach(function (key) {
      var name = key.slice(key.indexOf(colors) === 0 ? colors.length : 5);
      if (key.indexOf(colors) === 0 && has(COLORS, name)) add(name, H.parts(kept[key]) ? short(kept[key]) : undefined);
      if (key.indexOf('size_') === 0 && mayHold(name)) add(name, held(name, kept[key]));
    });
    // Space between things opens or closes the five spaces together: a theme names each.
    var room = (kept.spacingScale || 100) / 100;
    if (room !== 1) SPACES.forEach(function (name) { add(name, held(name, +(((name in out ? out[name] : start[name]) * room).toFixed(2)))); });
    if (ground === 'light') out.bg_primary = out.bg_primary || start.bg_primary;
    Object.keys(SETS).forEach(function (name) {
      var set = SETS[name], values = {};
      Object.keys(set.of.standard).forEach(function (k) {
        var v = fit(set.of, k, kept[set.key + k]);
        if (v !== undefined && v !== set.of.standard[k] && !(name === 'text' && OWN_OF_TEXT.indexOf(k) >= 0)) values[k] = v;
      });
      if (Object.keys(values).length) out[name] = sorted(values);
    });
    var game = {};
    Object.keys(kept).forEach(function (key) { if (key.indexOf(GAME) === 0 && carried(key.slice(GAME.length), kept[key]) !== undefined) game[key.slice(GAME.length)] = kept[key]; });
    if (Object.keys(game).length) out.game = sorted(game);
    var alone = plain(kept.icon_looks_own) ? kept.icon_looks_own : {}, looks = {};
    Object.keys(alone).filter(iconName).forEach(function (icon) {
      looks[icon] = {};
      Object.keys(SETS.icons.of.standard).forEach(function (k) {
        var v = fit(SETS.icons.of, k, (alone[icon] || {})[k]);
        if (v !== undefined && v !== SETS.icons.of.standard[k]) looks[icon][k] = v;
      });
    });
    if (Object.keys(looks).length) out.icons_own = sorted(looks);
    return sorted(out);
  }
  function sorted(o) { var out = {}; Object.keys(o).sort().forEach(function (k) { out[k] = o[k]; }); return out; }
  /** A number a theme may hold: one with a range, which is not a person's own. */
  function mayHold(name) { return has(ranges, name) && own.indexOf(name) < 0; }
  function held(name, v) { return typeof v === 'number' && isFinite(v) ? Math.min(ranges[name][1], Math.max(ranges[name][0], v)) : undefined; }
  function iconName(name) { return /^[a-z0-9-]{1,60}$/.test(name); }

  /** A theme's values as the choices kept for them, every one checked, and the names of those left out. */
  function choicesOf(values) {
    var ground = typeof values.bg_primary === 'string' && H.isLight(values.bg_primary) ? 'light' : 'dark', start = shipped(ground);
    var choices = {}, left = [];
    Object.keys(values).forEach(function (name) {
      var v = values[name], set = has(SETS, name) && SETS[name];
      if (set) {
        if (!plain(v)) { left.push(name); return; }
        Object.keys(v).forEach(function (k) {
          var good = name === 'text' && OWN_OF_TEXT.indexOf(k) >= 0 ? undefined : fit(set.of, k, v[k]);
          if (good === undefined) left.push(name + '.' + k);
          else if (good !== set.of.standard[k]) choices[set.key + k] = good;
        });
      } else if (name === 'game') {
        if (!plain(v)) { left.push(name); return; }
        Object.keys(v).forEach(function (k) { var good = carried(k, v[k]); if (good === undefined) left.push(name + '.' + k); else choices[GAME + k] = good; });
      } else if (name === 'icons_own') {
        if (!plain(v)) { left.push(name); return; }
        var looks = {};
        Object.keys(v).forEach(function (icon) {
          if (!iconName(icon) || !plain(v[icon])) { left.push(name + '.' + icon); return; }
          looks[icon] = Object.assign({}, SETS.icons.of.standard);
          Object.keys(v[icon]).forEach(function (k) {
            var good = fit(SETS.icons.of, k, v[icon][k]);
            if (good === undefined) left.push(name + '.' + icon + '.' + k); else looks[icon][k] = good;
          });
        });
        if (Object.keys(looks).length) choices.icon_looks_own = looks;
      } else {
        var good = has(COLORS, name) ? (typeof v === 'string' && H.parts(v) ? short(v) : undefined) : mayHold(name) ? held(name, v) : undefined;
        if (good === undefined) left.push(name);
        else if (good !== start[name]) choices[has(COLORS, name) ? 'color_' + ground + '_' + name : 'size_' + name] = good;
      }
    });
    return { ground: ground, choices: choices, left: left };
  }

  function namesFont(values) { return plain(values.text) && FONT.some(function (k) { return has(values.text, k); }); }

  /** Put these values on: the look they start from, with them over it. The colours chosen for the other
   *  ground stay for when it is on again, and so does what is no part of a theme, a set of colours for the
   *  person's eyes too. */
  function wear(values, kept) {
    var worn = choicesOf(values), changes = {}, colors = 'color_' + worn.ground + '_', font = namesFont(values), set = colorSet(kept, S.ground());
    Object.keys(kept).forEach(function (key) {
      var mine = /^text_(letters|lines)$/.test(key) || (!font && /^text_(font|weight)$/.test(key));
      if (!mine && (key === 'spacingScale' || key.indexOf(colors) === 0 || /^(size|text|line|icon|ground|game)_/.test(key))) changes[key] = undefined;
    });
    Object.assign(changes, worn.choices, set && setChoices(set));
    // One that follows the device stays so while the device already asks for this ground.
    if (kept.theme !== 'system' || S.ground() !== worn.ground) changes.theme = worn.ground === 'light' ? 'light' : undefined;
    S.changeAll(changes);
    return worn.left;
  }

  /** Are these values the look now? The font is the person's unless the theme names one, and so is a set of
   *  colours for their eyes, so neither makes a theme look as if it were off (share.rs is_on). */
  function isOn(theme, now) {
    if (colorSet(S.load(), S.ground())) theme = Object.fromEntries(Object.entries(theme).filter(function (v) { return !ofASet(v[0]); }));
    if (!namesFont(theme) && namesFont(now)) {
      var text = Object.assign({}, now.text);
      FONT.forEach(function (k) { delete text[k]; });
      now = Object.assign({}, now, { text: text });
      if (!Object.keys(text).length) delete now.text;
    }
    return JSON.stringify(sorted(theme)) === JSON.stringify(sorted(now));
  }

  // ── A theme as its file holds it ──
  /** A name as it is shown: one line, no invisible marks that would turn the words round it about. */
  function tidy(name) {
    return Array.from(String(name).replace(/[\u0000-\u001f\u007f-\u009f\u200b-\u200f\u2028-\u202e\u2066-\u2069\ufeff]/g, '')).slice(0, MOST_LETTERS).join('').trim();
  }
  function file(name, by, values) {
    var out = { humanityos_theme: 1, name: tidy(name) };
    if (tidy(by)) out.by = tidy(by);
    out.values = values;
    return out;
  }
  function text(theme) { return JSON.stringify(theme, null, 2); }
  /** The theme a text holds, or { why }: the key of what to say. */
  function readText(words) {
    if (new Blob([words]).size > MOST_BYTES) return { why: 'theme_page.themes.too_big' };
    var t;
    try { t = JSON.parse(words.trim().replace(/^\ufeff/, '')); } catch (e) { return { why: 'theme_page.themes.not_a_theme' }; }
    if (!plain(t) || typeof t.humanityos_theme !== 'number' || !plain(t.values) || (has(t, 'name') && typeof t.name !== 'string') || (has(t, 'by') && typeof t.by !== 'string')) return { why: 'theme_page.themes.not_a_theme' };
    if (t.humanityos_theme !== 1) return { why: 'theme_page.themes.newer' };
    return file(t.name || '', t.by || '', t.values);
  }

  window.HosThemeShare = { know: know, partOf: partOf, shipped: shipped, variable: variable, ranges: function () { return ranges; }, valuesOf: valuesOf, choicesOf: choicesOf, wear: wear, isOn: isOn, colorSet: colorSet, setChoices: setChoices, tidy: tidy, file: file, text: text, read: readText, short: short, MOST_BYTES: MOST_BYTES };
})();
