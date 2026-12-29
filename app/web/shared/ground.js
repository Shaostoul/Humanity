/**
 * What lies behind the pages, drawn: a pattern or a picture under every panel, a tint over it, and the boxes
 * on it as solid as the person likes (the Theme page's Panels and backgrounds). shared/settings.js has the
 * values and brings this file in once one of them is chosen, so a page that has none pays nothing for it.
 * The app's twin is src/gui/theme/ground.rs.
 *
 * HOW. The page itself, and each panel, is given three layers over its own colour, all held to the window, so
 * the piece on one panel meets the piece on the next: the file; the panel's own colour over it, the more solid
 * the weaker the look is (a browser cannot draw a background picture in part); and the tint. A panel is any
 * rule of a stylesheet that fills with one of the panels' colours. What stands above a page (a window, a menu,
 * a hint) keeps its plain colour.
 *
 * The files are data/gui/backgrounds/'s, the app's own: an SVG is a pattern, laid tile by tile, any other a
 * picture that covers the window. A picture the person adds is kept in this browser and never sent.
 *
 *   HosGround.put(look)            draw every page of this tab on it; null: as the website comes
 *   HosGround.aside()              the panels' rules as their sheets have them, until the next put
 *   HosGround.paint(el, look, file)   that file in one box, for its tile on the Theme page
 *   HosGround.seen(look, color)    the palest and the darkest of a panel of this colour with the look on it
 *   HosGround.there(file)          can the file be read
 *   HosGround.mine(), .add(file), .remove(name)   the person's own pictures, by name
 */
(function () {
  'use strict';
  const FOLDER = '/data/gui/backgrounds/', MINE = /^mine-(\d+)\./, KINDS = ['svg', 'jpg', 'jpeg', 'png', 'webp'];
  const MOST_BYTES = 40 * 1024 * 1024; // the app's (ground.rs)
  const isPattern = (file) => /\.svg$/i.test(file);

  // ── The person's own pictures ──
  const STORE = 'pictures';
  /** One thing done with the store of them. */
  function stored(mode, act) {
    return new Promise((done, fail) => {
      const open = indexedDB.open('humanity_backgrounds', 1);
      open.onupgradeneeded = () => open.result.createObjectStore(STORE);
      open.onerror = () => fail(open.error);
      open.onsuccess = () => {
        const db = open.result, turn = db.transaction(STORE, mode), asked = act(turn.objectStore(STORE));
        turn.oncomplete = () => { db.close(); done(asked.result); };
        turn.onerror = turn.onabort = () => { db.close(); fail(turn.error); };
      };
    });
  }
  const mine = () => stored('readonly', (all) => all.getAllKeys());
  /** Keep a copy of a picture; the name it has here. A failure's message is the key of what to say. */
  async function add(file) {
    if (file.size > MOST_BYTES) throw new Error('theme_page.panels.too_big');
    // Its kind, by its name, or by what the browser takes it for.
    const end = [/\.(\w+)$/.exec(file.name || ''), /\/(\w+)/.exec(file.type || '')].map((m) => m && m[1].toLowerCase()).find((e) => KINDS.includes(e));
    if (!end || !(await read(end, file).then(() => true, () => false))) throw new Error('theme_page.panels.no_picture');
    // A number and nothing of its own name: a theme that is sent names its file.
    let number = 1;
    const there = await mine().then((names) => names.map((n) => (MINE.exec(n) || [])[1]), () => []);
    while (there.includes(String(number))) number++;
    const name = 'mine-' + number + '.' + end;
    await stored('readwrite', (all) => all.put(file, name)).catch(() => { throw new Error('theme_page.web.themes.not_kept'); });
    delete files[name];
    return name;
  }
  async function remove(name) {
    await stored('readwrite', (all) => all.delete(name));
    delete files[name];
  }

  // ── Reading a file ──
  const files = {}; // by name, what each was read as: a page asks for the one or two it shows
  function file(name) {
    if (!files[name]) files[name] = (MINE.test(name) ? stored('readonly', (all) => all.get(name)) : fetch(FOLDER + encodeURIComponent(name)).then((r) => (r.ok ? r.blob() : null)))
      .then((blob) => { if (!blob) throw new Error(name + ' is not there'); return read(name.split('.').pop(), blob); });
    return files[name];
  }
  function image(url) { const it = new Image(); it.src = url; return it.decode().then(() => it); }
  /** { picture, url } or { pattern: true, w, h, url(ink) }, the size in pixels. */
  async function read(end, blob) {
    if (end !== 'svg') { const url = URL.createObjectURL(blob); return { url: () => url, picture: await image(url) }; }
    const words = await blob.text(), svg = new DOMParser().parseFromString(words, 'image/svg+xml').documentElement;
    const box = (svg.getAttribute('viewBox') || '').trim().split(/[\s,]+/).map(Number), side = (name, i) => parseFloat(svg.getAttribute(name)) || box[i];
    const it = { pattern: true, w: side('width', 2), h: side('height', 3) };
    if (svg.nodeName !== 'svg' || !(it.w > 0) || !(it.h > 0)) throw new Error('no picture');
    svg.setAttribute('width', it.w); svg.setAttribute('height', it.h);
    if (!svg.hasAttribute('fill')) svg.setAttribute('fill', '#000');
    // Drawn in black, it takes the look's colour; one with colours of its own keeps them.
    const drawn = new XMLSerializer().serializeToString(svg), black = /#000(?:000)?\b|\bblack\b|currentColor/gi;
    const own = /#[0-9a-f]{3,8}\b|\b(?:rgb|hsl)a?\(|<(?:image|style)\b|(?:fill|stroke)\s*[=:]\s*["']?(?!none\b|url)[a-z]/i.test(drawn.replace(black, ' ').replace(/(?:fill|stroke)\s*[=:]\s*["']?\s+["']?/gi, ' '));
    it.url = (ink) => 'data:image/svg+xml,' + encodeURIComponent(own ? drawn : drawn.replace(black, ink));
    await image(it.url('#000'));
    return it;
  }

  // ── The layers ──
  /** What a box filled with `color` is filled with; `held`: to the window, and not to the box. */
  const layers = (color, held) => ['var(--ground-tint)', 'linear-gradient(color-mix(in srgb, ' + color + ' var(--ground-veil), transparent) 0 0)', 'var(--ground-file) var(--ground-at) / var(--ground-size) var(--ground-repeat)']
    .map((l) => l + (held ? ' fixed' : '')).join(', ') + ', ' + color;
  const PLAIN = { '--ground-tint': 'none', '--ground-file': 'none', '--bg-card': 'var(--bg-card-solid)', '--card-ground': 'var(--bg-card-solid)' };
  /** The variables the layers are made of. */
  function variables(look, it) {
    const url = it && 'url("' + it.url(look.color) + '")';
    return {
      '--ground-tint': /00$/.test(look.tint) && look.tint.length > 7 ? 'none' : 'linear-gradient(' + look.tint + ' 0 0)',
      '--ground-veil': +((1 - look.strength) * 100).toFixed(1) + '%',
      '--ground-file': url || 'none',
      '--ground-at': it && it.pattern ? '0 0' : 'center',
      '--ground-size': it && it.pattern ? Math.max(1, Math.round(it.w * look.size)) + 'px ' + Math.max(1, Math.round(it.h * look.size)) + 'px' : 'cover',
      '--ground-repeat': it && it.pattern ? 'repeat' : 'no-repeat',
    };
  }
  const give = (style, all) => Object.keys(all).forEach((name) => style.setProperty(name, all[name]));

  // ── Every panel of a page ──
  const COLOR = 'var\\(--bg(?:-panel|-sidebar|-sidebar-dark)?(?:, *var\\(--[\\w-]+\\))?\\)';
  // A panel's colour, or a part's tint mixed into it (shared/sections.css).
  const PANEL = new RegExp('^(?:' + COLOR + '|color-mix\\(.+, *' + COLOR + '\\))$'), ABOVE = /--z-(?:shade|popup|tooltip|urgent|menu)/;
  // Each rule that is given something: { style, name, to, how }, and the property it had for it, with its value.
  const laid = [], known = new WeakSet();
  function lay() {
    const each = (rules) => Array.from(rules || []).forEach((r) => {
      if (r.cssRules && r.cssRules.length) each(r.cssRules);
      if (!r.style || !r.selectorText || known.has(r.style)) return;
      known.add(r.style);
      const give = (name, to, had) => laid.push({ style: r.style, name, to, had, was: r.style.getPropertyValue(had), how: r.style.getPropertyPriority(had) });
      if (ABOVE.test(r.style.getPropertyValue('z-index'))) { Object.keys(PLAIN).forEach((name) => give(name, PLAIN[name], name)); return; }
      const had = ['background', 'background-color'].find((n) => PANEL.test(r.style.getPropertyValue(n).trim()));
      // The page's own colour is under the layer that covers the window (own, below).
      if (had && !/(?:^|,)\s*(?:html|body|:root)(?:\[[^\]]*\])*\s*(?:,|$)/.test(r.selectorText)) give('background', layers(r.style.getPropertyValue(had).trim(), true), had);
    });
    Array.from(document.styleSheets).forEach((sheet) => { if (sheet.ownerNode !== own) try { each(sheet.cssRules); } catch (e) { /* another site's sheet: not ours to read */ } });
    laid.forEach((l) => l.style.setProperty(l.name, l.to, l.how));
  }
  // settings.js gives some of the same rules their lines, and puts back whole what it had found: it is to find
  // each as its sheet has it.
  function aside() {
    laid.forEach((l) => { l.style.removeProperty(l.name); if (l.was) l.style.setProperty(l.had, l.was, l.how); });
  }

  // The page itself, under everything on it and over the website's own sky; and what is above a page by an
  // attribute of its own, or by being in the browser's top layer.
  const own = document.createElement('style');
  own.textContent = ':root[data-ground]::before { content: ""; position: fixed; inset: 0; z-index: calc(var(--z-page) - 1); pointer-events: none; background: ' + layers('var(--bg)') + '; }'
    + ' :root[data-ground] .hos-corners-ground::after { content: ""; position: absolute; inset: 0; background: ' + layers('var(--bg)') + '; }'
    + ' :root[data-ground="file"] .hos-space { display: none; }'
    + ' :root[data-ground] :is(dialog, [popover], [role="dialog"], [style*="--z-"]) { ' + Object.keys(PLAIN).map((name) => name + ': ' + PLAIN[name]).join('; ') + '; }';

  const NAMES = ['--ground-tint', '--ground-veil', '--ground-file', '--ground-at', '--ground-size', '--ground-repeat', '--bg-card-solid'];
  let turn = 0;
  async function put(look) {
    const now = ++turn, root = document.documentElement;
    if (!look) {
      if (!root.hasAttribute('data-ground')) return;
      root.removeAttribute('data-ground');
      NAMES.forEach((name) => root.style.removeProperty(name));
      aside();
      own.remove();
      return;
    }
    if (root.hasAttribute('data-ground')) lay(); // the look before it stays until the new file is read
    const it = look.file ? await file(look.file).catch(() => null) : null;
    if (now !== turn) return; // another look was chosen meanwhile
    give(root.style, variables(look, it));
    // The box's own colour, unless what is there now is this file's.
    if (!/--bg-card-solid/.test(root.style.getPropertyValue('--bg-card'))) root.style.setProperty('--bg-card-solid', getComputedStyle(root).getPropertyValue('--bg-card').trim());
    if (look.boxes < 1) root.style.setProperty('--bg-card', 'color-mix(in srgb, var(--bg-card-solid) ' + Math.round(look.boxes * 100) + '%, transparent)');
    if (!own.isConnected) document.head.appendChild(own);
    root.setAttribute('data-ground', it ? 'file' : '');
    lay();
  }

  // ── For the Theme page ──
  async function paint(el, look, name) {
    give(el.style, variables(look, name ? await file(name).catch(() => null) : null));
    el.style.background = layers('var(--bg-panel)');
  }
  const there = (name) => file(name).then(() => true, () => false);

  /** The palest and the darkest of a panel of this colour with the look on it, which words must stand out
   *  from, as [red, green, blue] each: of a picture without its few brightest and darkest points (stars). */
  async function seen(look, color) {
    const it = look.file ? await file(look.file).catch(() => null) : null, side = 160;
    const canvas = Object.assign(document.createElement('canvas'), { width: side, height: side }), pen = canvas.getContext('2d', { willReadFrequently: true });
    const fill = (c) => { pen.fillStyle = c; pen.fillRect(0, 0, side, side); };
    fill(color);
    pen.globalAlpha = look.strength;
    if (it && it.pattern) {
      const tile = await image(it.url(look.color)), w = it.w * look.size, h = it.h * look.size;
      for (let y = 0; y < side; y += h) for (let x = 0; x < side; x += w) pen.drawImage(tile, x, y, w, h);
    } else if (it) pen.drawImage(it.picture, 0, 0, side, side);
    pen.globalAlpha = 1;
    fill(look.tint);
    const data = pen.getImageData(0, 0, side, side).data, all = [];
    for (let i = 0; i < data.length; i += 4) all.push([data[i], data[i + 1], data[i + 2]]);
    const light = (c) => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2], skip = it && !it.pattern ? 0.02 : 0;
    all.sort((a, b) => light(b) - light(a));
    return [all[Math.floor(all.length * skip)], all[Math.ceil(all.length * (1 - skip)) - 1]];
  }

  window.HosGround = { put, aside, paint, seen, there, mine, add, remove, isPattern };
})();
