// Settings as it opens (2027-01-01, docs/design/settings-page.md, section 7), as the app's (src/gui/pages/settings/front.rs,
// groups.rs). The operator: "It's a wall of text. It is very overwhelming". So the page opens on a few pictures instead of a
// list of sixteen sections. Each is drawn from the setting itself (how loud it is, your colours) and says in one line how it
// stands now; a press opens that part. What stands under which picture is data/gui/settings_groups.json, the app's own file;
// a section in no group goes to the last one, and without the file every section is in the row at the top, so none is lost.
//
// An address names what is open: /settings the pictures, /settings#privacy the section, so the browser's Back works and the
// People page's "Your listing" and the chat's notifications link go where they mean to.
(function () {
  'use strict';
  const byId = (id) => document.getElementById(id);
  const app = byId('settings-app'), body = byId('settings-body'), front = byId('settings-front'), nav = byId('settings-sections');
  const title = byId('settings-title'), back = byId('settings-back'), about = byId('settings-about');
  if (!app || !front || !nav || !title) return;
  const say = (key, vars) => window.i18n.t(key, vars);
  const navs = Array.from(nav.querySelectorAll('.s-nav[data-sec]'));
  const ids = navs.map((n) => n.dataset.sec);
  let groups = null; // until the file is read
  let shown = null; // the section in sight, or null for the pictures

  // ── What the pictures show: how things are set now (front.rs Facts) ──

  function facts() {
    const get = (k) => { try { return localStorage.getItem(k) || ''; } catch (e) { return ''; } };
    let kept = {};
    try { kept = JSON.parse(get('humanity_settings')) || {}; } catch (e) { /* nothing readable kept */ }
    const s = Object.assign({}, window.HOS_DEFAULTS || {}, kept);
    const code = window.i18n.getLanguage();
    const all = window.i18n.languages();
    const language = (all.find((l) => l.code === code) || {}).name || 'English';
    const tier = document.querySelector('#privacy-tier-cards input:checked');
    const tierName = tier && tier.closest('.tier-head') && tier.closest('.tier-head').querySelector('.tier-name');
    return {
      loud: Math.max(0, Math.min(1, Number(s['speaker-vol']) / 100)) || 0,
      size: Number(s.sizePercent) || 100,
      language,
      quiet: get('hos_dnd_start') && get('hos_dnd_end') ? { from: get('hos_dnd_start'), to: get('hos_dnd_end') } : null,
      name: get('humanity_name').trim(),
      privacy: tierName ? tierName.textContent.trim() : '',
      version: (/v\d[\d.]*/.exec((byId('version-tag') || {}).textContent) || [''])[0],
    };
  }

  /** The line under a picture's name. */
  function standing(g, f) {
    switch (g.id) {
      case 'sound': return say('settings.front.loud', { percent: Math.round(f.loud * 100) });
      case 'look': return say('settings.front.size', { percent: f.size, language: f.language });
      case 'notifications': return f.quiet ? say('settings.front.quiet', f.quiet) : say('settings.front.never_quiet');
      case 'privacy': if (f.privacy) return f.privacy; break;
      case 'account': return f.name || say('settings.front.no_name');
    }
    // Nothing set to tell of: what is behind it, so "Settings > AI" in a help text is found at a look.
    return g.web.length > 1 ? g.web.map((id) => navs[ids.indexOf(id)].textContent.trim()).join(', ') : '';
  }

  // ── The drawings: the app's, on a ground 100 high round its middle (front.rs paint) ──

  const SVG = 'http://www.w3.org/2000/svg';
  function draw(name, attrs, words) {
    const e = document.createElementNS(SVG, name);
    Object.keys(attrs).forEach((k) => e.setAttribute(k, attrs[k]));
    if (words !== undefined) e.textContent = words;
    return e;
  }
  /** A dial's arc, open at the bottom: `share` of it from its left end. */
  function arc(x, y, r, share, cls) {
    const at = (turn) => { const a = (135 + 270 * turn) * Math.PI / 180; return (x + r * Math.cos(a)).toFixed(2) + ' ' + (y + r * Math.sin(a)).toFixed(2); };
    return draw('path', { class: cls, 'stroke-width': 6, d: share <= 0 ? 'M0 0' : 'M' + at(0) + ' A' + r + ' ' + r + ' 0 ' + (share * 270 > 180 ? 1 : 0) + ' 1 ' + at(Math.min(1, share)) });
  }
  const box = (x, y, w, h, r, cls) => draw('rect', { x: x - w / 2, y: y - h / 2, width: w, height: h, rx: r, class: cls });
  const word = (x, y, size, cls, words, anchor) => draw('text', { x, y, 'font-size': size, class: cls, 'text-anchor': anchor || 'middle' }, words);

  const PICTURES = {
    sound: (f) => [
      arc(-38, 0, 24, 1, 'p-line p-border'), arc(-38, 0, 24, f.loud, 'p-line p-ink-line'),
      word(-38, 6, 17, 'p-strong', String(Math.round(f.loud * 100))),
      ...[0.3, 0.5, 0.8, 0.55, 0.7, 1, 0.6, 0.4, 0.75, 0.45].map((h, i) => {
        const tall = Math.max(4, 6 + 50 * h * f.loud);
        return draw('rect', { x: 4 + 7.5 * i, y: 25 - tall, width: 4.5, height: tall, rx: 2, class: 'p-ink' });
      }),
    ],
    look: () => [
      ...[[-62, 16], [-45, 26], [-20, 42]].map(([x, size]) => word(x, 14, size, 'p-strong', say('settings.front.letter'))),
      ...['accent', 'info', 'success', 'nav-dev', 'danger', 'warning'].map((c, i) => {
        const dot = draw('circle', { cx: 18 + 21 * (i % 3), cy: -11 + 21 * Math.floor(i / 3), r: 8 });
        dot.style.fill = 'var(--' + c + ')';
        return dot;
      }),
      draw('circle', { cx: 18, cy: -11, r: 10.5, class: 'p-line p-strong-line', 'stroke-width': 1.5 }),
    ],
    controls: () => [
      ...[[-36, -14, 0], [-57, 9, 270], [-36, 9, 180], [-15, 9, 90]].flatMap(([x, y, turn]) => [
        box(x, y + 2, 19, 19, 4, 'p-under'), box(x, y, 19, 19, 4, 'p-card'),
        draw('path', { d: 'M0 -5 L3.9 3.2 L-3.9 3.2 Z', transform: 'translate(' + x + ' ' + y + ') rotate(' + turn + ')', class: 'p-strong' }),
      ]),
      box(40, -1, 28, 44, 14, 'p-card'), draw('path', { d: 'M40 -23 V-5', class: 'p-line p-quiet-line', 'stroke-width': 1 }), box(40, -13, 5, 10, 2.5, 'p-ink'),
    ],
    notifications: () => ['settings.front.sample_message', 'settings.front.sample_ripe'].flatMap((key, i) => {
      const [wide, y] = i ? [117, 13] : [131, -16];
      const g = draw('g', i ? { opacity: 0.6 } : {});
      g.append(box(0, y, wide, 22, 4, 'p-bubble'), draw('rect', { x: -wide / 2, y: y - 11, width: 2.5, height: 22, rx: 1, class: 'p-ink' }),
        word(-wide / 2 + 9, y + 3.4, 9.5, 'p-strong', say(key), 'start'));
      return [g];
    }),
    // Two people talking: the app has no such part, its chat's settings stand in the chat.
    chat: () => [
      box(-22, -14, 86, 26, 9, 'p-bubble'), ...[-46, -34, -22].map((x) => draw('circle', { cx: x, cy: -14, r: 3, class: 'p-quiet' })),
      box(26, 18, 78, 26, 9, 'p-ink'), draw('path', { d: 'M2 15 H48 M2 22 H34', class: 'p-line p-on-line', 'stroke-width': 3 }),
    ],
    privacy: () => [
      draw('path', { d: 'M0 -32 L26 -23 V2 L19 17 L0 31 L-19 17 L-26 2 V-23 Z', class: 'p-shield', 'stroke-width': 2 }),
      draw('path', { d: 'M-11 0 L-3 8 L13 -10', class: 'p-line p-strong-line', 'stroke-width': 4 }),
    ],
    account: (f) => [
      draw('circle', { cx: 0, cy: -2, r: 28, class: 'p-ink' }),
      ...(f.name ? [word(0, 9.5, 32, 'p-on', Array.from(f.name)[0].toUpperCase())] : [draw('circle', { cx: 0, cy: -9, r: 9, class: 'p-on' }), box(0, 11, 30, 16, 8, 'p-on')]),
    ],
    computer: (f) => [
      box(0, -6, 78, 46, 4, 'p-card p-thick'), box(0, 22, 10, 10, 0, 'p-quiet'), box(0, 27.5, 36, 3, 1.5, 'p-quiet'), word(0, -1.5, 13, 'p-strong', f.version),
    ],
  };

  /** The pictures, drawn anew: what they show may have changed since. */
  function drawFront() {
    const f = facts();
    front.replaceChildren(...groups.map((g) => {
      const card = document.createElement('button');
      card.type = 'button';
      card.className = 'hos-picture-card';
      card.dataset.group = g.id;
      card.dataset.tipDesc = say('settings.section_option_hint');
      card.style.setProperty('--section', getComputedStyle(navs[ids.indexOf(g.web[0])]).getPropertyValue('--section'));
      const pic = document.createElement('span');
      pic.className = 'pic';
      const svg = draw('svg', { viewBox: '-89 -50 178 100', 'aria-hidden': 'true' });
      svg.append(...(PICTURES[g.picture] || PICTURES.computer)(f));
      pic.append(svg);
      const name = document.createElement('strong'), note = document.createElement('small');
      name.textContent = say(g.name);
      note.textContent = standing(g, f);
      card.append(pic, name, note);
      card.addEventListener('click', () => { window.showSection(g.web[0]); title.focus({ preventScroll: true }); });
      return card;
    }));
    if (window.HosLively) window.HosLively.wire(front);
  }

  // ── What is open ──

  const groupOf = (id) => groups.find((g) => g.web.includes(id)) || groups[groups.length - 1];

  /** Puts the page as `shown` says; until the groups are read, a section an address names stands alone. */
  function show() {
    if (!groups) {
      front.hidden = nav.hidden = back.hidden = true;
      about.hidden = !shown;
      document.querySelectorAll('.settings-section').forEach((s) => s.classList.toggle('active', s.id === 'sec-' + shown));
      return;
    }
    const g = shown && groupOf(shown);
    document.querySelectorAll('.settings-section').forEach((s) => s.classList.toggle('active', s.id === 'sec-' + shown));
    if (g) nav.append(...g.web.map((id) => navs[ids.indexOf(id)])); // in the group's order
    navs.forEach((n) => {
      n.hidden = !g || !g.web.includes(n.dataset.sec);
      n.classList.toggle('active', n.dataset.sec === shown);
      if (n.dataset.sec === shown) n.setAttribute('aria-current', 'true'); else n.removeAttribute('aria-current');
    });
    nav.hidden = !g || g.web.length < 2;
    front.hidden = !!g;
    back.hidden = !g || groups.length < 2;
    about.hidden = !g;
    title.textContent = say(g ? g.name : 'nav.settings');
    if (!g) drawFront();
  }

  /** At once, whether the page under the title scrolls or, on a phone, all of it. */
  function toTop() {
    body.scrollTop = 0;
    window.scrollTo({ top: 0, behavior: 'instant' });
  }

  /** Opens a section, a step of the browser's history. */
  window.showSection = function (id) {
    if (!ids.includes(id)) return;
    if (location.hash !== '#' + id) history.pushState(null, '', '#' + id);
    shown = id;
    show();
    toTop();
  };

  /** What the address names: a section, or the first one of a group ("#sound"). Anything else: the pictures. */
  function showFromAddress() {
    const id = String(location.hash || '').replace(/^#/, '');
    const g = groups && groups.find((x) => x.id === id);
    // Without the file there is one group: its picture would say nothing, so it opens.
    const next = ids.includes(id) ? id : g ? g.web[0] : groups && groups.length === 1 ? groups[0].web[0] : null;
    if (next !== shown) toTop();
    shown = next;
    show();
  }

  back.addEventListener('click', () => {
    const was = groupOf(shown).id;
    history.pushState(null, '', location.pathname + location.search);
    shown = null;
    show();
    toTop();
    const card = front.querySelector('[data-group="' + was + '"]');
    if (card) card.focus({ preventScroll: true });
  });
  // What this part is for, in its one line, when somebody asks.
  about.addEventListener('click', () => about.setAttribute('aria-expanded', String(app.classList.toggle('s-says'))));
  window.addEventListener('hashchange', showFromAddress);
  window.addEventListener('popstate', showFromAddress);
  window.addEventListener('languagechange', (e) => { if (e.detail) show(); });
  showFromAddress();

  /** The groups, each with its sections that are on this page; what is in none goes to the last. */
  function use(all) {
    const read = all.map((g) => ({ id: g.id, name: g.name, picture: g.picture, web: g.web.filter((id) => ids.includes(id)) })).filter((g) => g.web.length);
    if (!read.length) read.push({ id: 'all', name: 'nav.settings', picture: '', web: [] });
    read[read.length - 1].web.push(...ids.filter((id) => !read.some((g) => g.web.includes(id))));
    groups = read;
    showFromAddress();
  }
  fetch('/data/gui/settings_groups.json', { cache: 'no-cache' })
    .then((r) => (r.ok ? r.json() : Promise.reject(new Error(r.status))))
    .then((file) => use(file.groups))
    .catch((e) => { console.warn('Settings: what stands under each picture could not be read:', e); use([]); });
})();
