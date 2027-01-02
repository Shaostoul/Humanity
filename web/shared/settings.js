/**
 * How the website looks, as the person chose it on the Theme page (/theme; the text size also in Settings >
 * Basics): put on every page as it opens. The choices are kept in this browser as `humanity_settings`,
 * each only while it differs from how the website comes, so a later change to the theme still reaches it.
 *
 * A theme's values go by the desktop app's names for them (shared/theme-values.js): a number as
 * size_border_radius, a colour as color_dark_accent or color_light_accent, for dark pages and light ones
 * have colours of their own, and those of the words, the lines, the icons and what lies behind the pages as
 * text_border, line_width, icon_glow and ground_file.
 *
 *   hosSettings.load()             every choice, with the website's own where there is none
 *   hosSettings.change(key, value) keep one and show it at once; undefined drops it
 *   hosSettings.changeAll({..})    several at once
 *   hosSettings.ground()           'light' or 'dark': which of the two the page is in now
 *   hosSettings.look(kind)         the look in use of 'text', 'line' or 'ground', each value in its range
 *   hosSettings.looks              what the look of the words, the lines and the ground is made of, with each
 *                                  value's range
 *   hosSettings.isFile(name)       can this be the name of a file behind the pages
 *   hosSettings.hasFont(name)      is a font by that name on this device
 *   hosSettings.readingComfort()   is the text opened out; given true or false, opens or closes it
 */
(function () {
  const DEFAULTS = window.HOS_DEFAULTS || {}, THEME = window.HosTheme;
  const STORAGE_KEY = window.HOS_STORAGE_KEY || 'humanity_settings';

  function load() {
    try { return Object.assign({}, DEFAULTS, JSON.parse(localStorage.getItem(STORAGE_KEY))); }
    catch { return Object.assign({}, DEFAULTS); }
  }

  function save(settings) {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
    window.dispatchEvent(new CustomEvent('hos-settings')); // the chat carries it to the person's other devices
  }

  function hexToRgb(hex) {
    const r = parseInt(hex.slice(1, 3), 16);
    const g = parseInt(hex.slice(3, 5), 16);
    const b = parseInt(hex.slice(5, 7), 16);
    return { r, g, b };
  }

  // ── How the words and the lines are drawn, and what is behind the pages (the Theme page's Text, Lines and
  // borders, and Panels and backgrounds) ──
  // The app's values by the app's names (src/gui/theme/text_look.rs, line_look.rs and ground_look.rs): kept
  // here as text_letters, line_width and so on. scripts/tests/theme-page-web.test.js holds the two together.
  const LOOKS = {
    text: {
      standard: { font: '', weight: 400, letters: 0, lines: 0, border: 0, border_color: '#000000', shadow_x: 0, shadow_y: 0, shadow_blur: 0, shadow_color: '#000000' },
      ranges: { weight: [100, 900], letters: [0, 0.2], lines: [0, 1], border: [0, 3], shadow_x: [-6, 6], shadow_y: [-6, 6], shadow_blur: [0, 8] },
    },
    line: {
      standard: { width: 1, pattern: 'solid', fade: 0, glow: 0, glow_color: '#ed8c24' },
      ranges: { width: [0, 6], fade: [0, 1], glow: [0, 16] },
      patterns: ['solid', 'dashed', 'dotted'],
    },
    ground: {
      standard: { file: '', color: '#ffffff', size: 1, strength: 0.15, tint: '#00000000', boxes: 0.5 },
      ranges: { size: [0.5, 6], strength: [0.05, 1], boxes: [0.3, 1] },
    },
  };
  /** A file's name and nothing that leads out of its folder. */
  function aFile(name) { return typeof name === 'string' && name.length <= 200 && !/^\.|[\u0000-\u001f/\\:]/.test(name); }
  /** The look the person chose, each value in its range: nothing kept reaches the page but a number, a colour,
   *  a pattern it knows, or the name of a font or a file. */
  function lookOf(kind, settings) {
    const { standard, ranges, patterns } = LOOKS[kind], look = {};
    Object.keys(standard).forEach((name) => {
      const v = settings[kind + '_' + name], range = ranges[name];
      let good;
      if (range) good = typeof v === 'number' && isFinite(v) ? Math.min(range[1], Math.max(range[0], v)) : undefined;
      else if (name === 'font') good = typeof v === 'string' ? v.replace(/["\\\n\r\f{};]/g, '').trim() : undefined;
      else if (name === 'file') good = aFile(v) ? v : undefined;
      else if (name === 'pattern') good = patterns.indexOf(v) >= 0 ? v : undefined;
      else good = THEME.parts(v) ? v : undefined;
      look[name] = good === undefined ? standard[name] : good;
    });
    return look;
  }
  /** How much the room between words rises with the room between letters (text_look.rs WORDS_PER_LETTER). */
  const WORDS_PER_LETTER = 4 / 3;
  // What Reading Comfort asks for at the least: WCAG 2.2's 0.12 em between letters, and lines the page draws
  // at 1.6 a tenth further apart (docs/design/typography.md).
  const COMFORT = { text_letters: 0.12, text_lines: 0.1 };

  /** How far the border's colour has to be from a word's to be drawn round it (text_look.rs BORDER_APART). */
  const BORDER_APART = 0.45;

  function applyText(doc, look) {
    const set = (name, v) => { if (v) doc.style.setProperty(name, v); else doc.style.removeProperty(name); };
    const mark = (name, v) => { if (v) doc.setAttribute(name, v === true ? '' : v); else doc.removeAttribute(name); };
    set('--font', look.font && '"' + look.font + '", var(--font-own)');
    set('--text-weight', look.weight !== LOOKS.text.standard.weight && String(look.weight));
    set('--text-letters', look.letters && look.letters + 'em');
    set('--text-words', look.letters && +(look.letters * WORDS_PER_LETTER).toFixed(3) + 'em');
    set('--line-room', look.lines && String(+(1 + look.lines).toFixed(3)));
    mark('data-text-room', !!look.letters);
    mark('data-text-lines', !!look.lines);
    mark('data-text-comfort', comfortable(look));
    // The border lies half inside the letter and is covered by it, so twice the width shows as much as asked.
    set('-webkit-text-stroke', look.border && look.border * 2 + 'px ' + look.border_color);
    if (look.border) {
      // A border of the words' own colour only smears them (black ones on an orange button, in a black
      // border), so it is seen only where the two are apart. A browser that cannot say so draws it everywhere.
      const { r, g, b } = hexToRgb(look.border_color);
      const off = (ch, v) => 'max(' + ch + ' - ' + v + ', ' + v + ' - ' + ch + ')';
      doc.style.setProperty('-webkit-text-stroke-color', 'rgb(from currentColor ' + [r, g, b].join(' ') + ' / clamp(0, (' + [off('r', r), off('g', g), off('b', b)].join(' + ') + ' - ' + BORDER_APART * 255 + ') * 99, 1))');
    }
    set('paint-order', look.border && 'stroke fill');
    const shadow = look.shadow_x || look.shadow_y || look.shadow_blur;
    set('text-shadow', shadow && look.shadow_x + 'px ' + look.shadow_y + 'px ' + look.shadow_blur + 'px ' + look.shadow_color);
    mark('data-text-shadow', !!shadow);
  }
  function comfortable(look) { return look.letters >= COMFORT.text_letters && look.lines >= COMFORT.text_lines; }

  function applyLines(doc, look) {
    const plain = LOOKS.line.standard, faded = look.fade > 0 && look.width > 1, dashed = !faded && look.pattern !== plain.pattern;
    if (look.width !== plain.width) doc.style.setProperty('--line-width', look.width + 'px'); else doc.style.removeProperty('--line-width');
    // A line that fades is one soft band: it has no dashes (line_look.rs).
    if (dashed) { doc.style.setProperty('--line-style', look.pattern); doc.setAttribute('data-line-pattern', ''); } else { doc.style.removeProperty('--line-style'); doc.removeAttribute('data-line-pattern'); }
    dressBoxes(look, faded);
  }
  // A fade and a glow are shadows, which a line cannot name for itself: every rule that draws a box with the
  // theme's line (theme.css --line, --line-edge) is given them in place, and gets its own words back after.
  let dressed = [];
  function dressBoxes(look, faded) {
    dressed.forEach(([style, was]) => { style.cssText = was; });
    dressed = [];
    const glow = look.glow > 0 && '0 0 ' + look.glow + 'px ' + look.glow_color;
    if (!faded && !glow) return;
    const soft = (color) => 'inset 0 0 ' + (look.width * look.fade).toFixed(2) + 'px ' + (look.width * (1 - look.fade / 2)).toFixed(2) + 'px ' + color;
    const color = (line) => (line === 'var(--line)' ? 'var(--border)' : (/var\(--line-style\)\s*(.+)$/.exec(line) || [])[1]);
    // What a rule is about: the last part of each of its selectors, without what it is pressed or held as.
    const about = (sel) => sel.split(/,(?![^(]*\))/).map((s) => (s.replace(/\[[^\]]*\]|::?[\w-]+(\([^)]*\))?/g, '').trim().split(/[\s>+~]+/).pop().match(/[.#]?[\w-]+/g) || []));
    const lined = []; // what has the theme's line round it
    const dress = (style, sel) => {
      const get = (name) => style.getPropertyValue(name).trim(), was = style.cssText, own = get('box-shadow');
      const boxed = color(get('border')), inside = (/var\(--line-edge\)\s*(.+)$/.exec(own) || [])[1]; // drawn inside it: .hos-button.secondary
      const dashes = get('outline').startsWith('var(--line-edge)'); // its dashes, drawn as an outline
      // An edge that only changes colour (under the pointer, chosen) changes the fade's.
      const other = faded && !boxed && !inside && !get('border-style') && !get('border-width') && get('border-color');
      const recoloured = !!other && other !== 'transparent' && about(sel).some((parts) => lined.some((l) => l.every((p) => parts.includes(p))));
      if (boxed || inside || recoloured || (glow && dashes)) {
        const shadows = [faded && (boxed || inside || recoloured) ? soft(boxed || inside || other) : inside && own, own && own !== 'none' && !inside && own, glow];
        if (faded && boxed) style.setProperty('border-width', '0', style.getPropertyPriority('border'));
        style.setProperty('box-shadow', shadows.filter(Boolean).join(', '), style.getPropertyPriority('box-shadow'));
      }
      // A line on one side has no inside to fade to: as faint as the faded one is on the whole.
      if (faded && !boxed) ['top', 'right', 'bottom', 'left'].forEach((side) => {
        if (get('border-' + side) === 'var(--line)') style.setProperty('border-' + side + '-color', 'color-mix(in srgb, var(--border) ' + Math.round(100 - 50 * look.fade) + '%, transparent)');
      });
      if (style.cssText !== was) dressed.push([style, was]);
    };
    const each = (rules, what) => Array.from(rules || []).forEach((r) => { if (r.style && r.selectorText) what(r.style, r.selectorText); if (r.cssRules) each(r.cssRules, what); });
    const sheets = (what) => Array.from(document.styleSheets || []).forEach((sheet) => { try { each(sheet.cssRules, what); } catch (e) { /* another site's sheet: not ours to read */ } });
    sheets((style, sel) => { if (/var\(--line(-edge)?\)/.test(style.getPropertyValue('border') + style.getPropertyValue('box-shadow'))) lined.push(...about(sel).filter((parts) => parts.length)); });
    sheets(dress);
  }
  // A sheet that comes later (a page's own, a window's when it first opens) is dressed as it arrives; no more
  // than that is done again, for the icons' look is a sheet too and would come round for ever.
  document.addEventListener('load', (e) => {
    if ((dressed.length || window.HosGround) && /^(STYLE|LINK)$/.test(e.target.tagName)) applyBoxes(document.documentElement, load());
  }, true);

  // ── What lies behind the pages: shared/ground.js draws it, brought in once there is something to draw ──
  function applyGround(settings) {
    const look = lookOf('ground', settings), solid = THEME.parts(look.tint)[3];
    // High contrast is a palette of its own, on a plain page.
    const some = (look.file || solid > 0) && !highContrast();
    // Over the website's own sky the boxes are theme.css's (--card-ground), as solid as this says.
    document.documentElement.style.setProperty('--boxes-solid', Math.round(look.boxes * 100) + '%');
    if (window.HosGround) window.HosGround.put(some ? look : null);
    else if (some && !document.getElementById('hos-ground-script')) {
      const script = document.createElement('script');
      script.id = 'hos-ground-script';
      script.src = '/shared/ground.js';
      script.onload = () => window.hosApplySettings();
      document.head.appendChild(script);
    }
  }
  /** The lines, then what is behind them: both change the rules that draw a panel or a box. */
  function applyBoxes(doc, settings) {
    if (window.HosGround) window.HosGround.aside();
    applyLines(doc, lookOf('line', settings));
    applyGround(settings);
  }

  /** Whether the page is a light one now. */
  function ground() { return document.documentElement.getAttribute('data-theme') === 'light' ? 'light' : 'dark'; }

  /** High contrast (shared/accessibility.js) is a palette of its own: no colour is laid under it. */
  function highContrast() { try { return localStorage.getItem('a11y_high_contrast') === 'true'; } catch (e) { return false; } }

  let painted = []; // the variables the person's own values are in
  /** The theme's values the person changed: the numbers, and the colours of the ground the page is in. */
  function applyValues(doc, settings) {
    painted.concat('--bg-card').forEach((name) => doc.style.removeProperty(name)); // ground.js makes a box see-through
    const values = {}, colors = 'color_' + ground() + '_', plain = highContrast();
    Object.keys(settings).forEach((key) => {
      if (key.startsWith('size_')) values[key.slice(5)] = settings[key];
      else if (key.startsWith(colors) && !plain) values[key.slice(colors.length)] = settings[key];
    });
    const css = THEME.css(values, (name) => getComputedStyle(doc).getPropertyValue('--' + THEME.variables(name)[0]).trim());
    painted = Object.keys(css);
    painted.forEach((name) => doc.style.setProperty(name, css[name]));
    if (values.hover_glow > 0) doc.setAttribute('data-hover-glow', ''); else doc.removeAttribute('data-hover-glow');
  }

  function applySettings(settings) {
    const doc = document.documentElement;

    // Dark, light, or as the device is set: one choice, settings.theme. shell.js owns it (data-theme="light"
    // on <html>, and theme.css's light palette).
    //
    // Nothing of the palette is written inline but what the person chose: an inline variable on <html>
    // outranks every stylesheet rule, and until 2026-10-19 the dark palette was written on every page load, so
    // choosing the light theme recoloured only the top menu while every page stayed dark.
    if (typeof window.hosApplyTheme === 'function') window.hosApplyTheme(settings.theme);
    applyValues(doc, settings);

    // The size of everything: a share of the browser's own text size, everything else measured from it. Another
    // one is told to whatever says it: the top bar's button (shell.js), Settings and the Theme page.
    const size = settings.sizePercent;
    doc.style.setProperty('--font-size-base', '1rem');
    if (size && size !== DEFAULTS.sizePercent) doc.style.setProperty('font-size', size + '%');
    else doc.style.removeProperty('font-size');
    // The names under the menu's icons follow it, and the letters' look, once all of it stands (shell.js navLayoutCorners).
    if (window.requestAnimationFrame) requestAnimationFrame(function () { if (window.hosNav && window.hosNav.layout) window.hosNav.layout(); });
    if (size !== applySettings.size) {
      applySettings.size = size;
      window.dispatchEvent(new CustomEvent('hos-size', { detail: { percent: size } }));
    }

    // How the icons are drawn (shared/icons.js), and how large the top menu's are
    if (window.hosIconLook) window.hosIconLook(settings);
    doc.style.setProperty('--icon-size', (settings.menuIconSize ?? DEFAULTS.menuIconSize) + 'px');

    // Content width
    const cw = settings.contentWidth ?? 0;
    doc.style.setProperty('--content-width', cw === 0 ? 'none' : cw + 'px');

    // The words, the lines round and between things, and what is behind them
    applyText(doc, lookOf('text', settings));
    applyBoxes(doc, settings);

    // The space between things, all of it larger or smaller by the chosen percent (theme.css --room)
    const room = (settings.spacingScale ?? 100) / 100;
    if (room === 1) doc.style.removeProperty('--room'); else doc.style.setProperty('--room', String(room));

    // Compact mode
    if (settings.compact) doc.setAttribute('data-compact', '');
    else doc.removeAttribute('data-compact');

    // Expose settings globally for other scripts
    window.humanitySettings = settings;
  }

  /** Keep these choices (undefined: none, the website's own) and show them at once. */
  function changeAll(values) {
    let kept = {};
    try { kept = JSON.parse(localStorage.getItem(STORAGE_KEY)) || {}; } catch (e) { /* nothing readable kept */ }
    Object.keys(values).forEach((key) => { if (values[key] === undefined) delete kept[key]; else kept[key] = values[key]; });
    save(kept);
    window.hosApplySettings();
  }
  function change(key, value) { changeAll({ [key]: value }); }

  /** Is there a font by this name on this device? Its letters are then as wide as no other family's: a name
   *  the browser does not know is drawn in the family after it. */
  function hasFont(name) {
    const pen = document.createElement('canvas').getContext('2d'), words = 'mmmWWWilil1 The quick brown fox';
    const wide = (family) => { pen.font = '72px ' + family; return pen.measureText(words).width; };
    const quoted = '"' + String(name).replace(/["\\]/g, '') + '"';
    return !!String(name).trim() && ['monospace', 'serif'].some((other) => wide(quoted + ', ' + other) !== wide(other));
  }

  /** Reading Comfort (Settings > Accessibility): on, the text is at least as open as the research asks for;
   *  off, as the page comes. */
  function readingComfort(on) {
    const now = load();
    if (on !== undefined) {
      const values = {};
      Object.keys(COMFORT).forEach((key) => { values[key] = on ? Math.max(COMFORT[key], now[key] || 0) : undefined; });
      changeAll(values);
    }
    return comfortable(lookOf('text', load()));
  }

  // ── Sync: listen for chat's sound toggle changes ──
  function observeChatSoundToggle() {
    const chatCb = document.getElementById('sound-enabled');
    if (!chatCb || chatCb._settingsObserved) return;
    chatCb._settingsObserved = true;
    chatCb.addEventListener('change', () => {
      const settings = load();
      settings.soundEnabled = chatCb.checked;
      save(settings);
    });
  }
  // Check periodically since chat elements load dynamically
  const _syncInterval = setInterval(() => {
    observeChatSoundToggle();
    if (document.getElementById('sound-enabled')) clearInterval(_syncInterval);
  }, 2000);

  // ── Migration: merge old hos_settings_v1 into humanity_settings ──
  (function() {
    try {
      var old = localStorage.getItem('hos_settings_v1');
      if (!old) return;
      var oldData = JSON.parse(old);
      var current = JSON.parse(localStorage.getItem(STORAGE_KEY) || '{}');
      Object.keys(oldData).forEach(function(k) {
        if (current[k] === undefined) current[k] = oldData[k];
      });
      localStorage.setItem(STORAGE_KEY, JSON.stringify(current));
      localStorage.removeItem('hos_settings_v1');
    } catch(e) {}
  })();

  // ── Init ──
  // shell.js calls this when the theme changes in another tab or on the device.
  window.hosApplySettings = () => applySettings(load());
  window.hosSettings = { load, change, changeAll, ground, looks: LOOKS, look: (kind) => lookOf(kind, load()), isFile: aFile, hasFont, readingComfort };
  applySettings(load());
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', observeChatSoundToggle);
  else observeChatSoundToggle();
})();
