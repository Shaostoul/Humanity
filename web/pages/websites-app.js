// The Websites page (web/pages/websites.html), the mirror of src/gui/pages/websites.rs: the websites
// database as cards by topic. Its own beside the app's: the search box, and websites a person adds,
// kept in this browser. Every word is by key (websites_page); a website's own words come from the file
// or from the person, and are written as text, never as markup.
//
// ONE list for both clients: the desktop page reads the same file (src/gui/loaders.rs), and
// tests/page_parity_lint.rs fails if either side stops reading it. Before 2026-09-16 this page carried
// its own list and the two had drifted apart.
(function () {
  'use strict';
  var SITES_URL = '/data/web/sites.json';
  // The websites a person added: [{ name, url, desc, category }], category a topic's id or 'custom'.
  var KEPT = 'hos_bookmarks_v1';
  var YOURS = 'custom';
  var topics = [], sites = [], topic = '';
  var at = function (id) { return document.getElementById(id); };
  var say = function (key, vars) { return window.i18n.t('websites_page.' + key, vars); };

  function make(tag, cls, words) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (words !== undefined) e.textContent = words;
    return e;
  }

  // Kept in this browser; a private window keeps them for the visit.
  var visit = null;
  function yours() {
    if (visit) return visit;
    try {
      var kept = JSON.parse(localStorage.getItem(KEPT) || '[]');
      return Array.isArray(kept) ? kept.filter(function (s) { return s && typeof s.name === 'string' && typeof s.url === 'string'; }) : [];
    } catch (e) { return []; }
  }
  function keep(list) {
    try { localStorage.setItem(KEPT, JSON.stringify(list)); visit = null; } catch (e) { visit = list; }
  }

  function topicName(id) {
    var found = topics.find(function (c) { return c.id === id; });
    return found ? found.name : say('yours');
  }
  /** Every website, the person's own after the file's, each under a topic there is. */
  function all() {
    return sites.concat(yours().map(function (s) {
      var known = topics.some(function (c) { return c.id === s.category; });
      return { name: s.name, url: s.url, description: s.desc || '', category: known ? s.category : YOURS, own: s };
    }));
  }
  /** The topics holding a website, in the file's order, the person's own last. */
  function held(list) {
    return topics.map(function (c) { return c.id; }).concat(YOURS).filter(function (id) { return list.some(function (s) { return s.category === id; }); });
  }

  /** What resting on a card says: its address, where it opens, and whether it may be shown elsewhere. */
  function about(s) {
    var e = s.embed || {}, keys = { allowed: 'review_allowed', forbidden: 'review_forbidden', unknown: 'review_unknown' };
    return [s.url, say('opens_window'), s.own ? say('yours_card') : say(keys[e.status] || 'review_waiting', { basis: e.basis || '' })].join('\n');
  }

  function card(s) {
    var li = make('li'), a = make('a', 'site-card hos-card');
    // Only a web address becomes a link, whatever was kept.
    if (/^https?:\/\//i.test(s.url)) { a.href = s.url; a.target = '_blank'; a.rel = 'noopener'; }
    a.title = about(s);
    var icon = make('span', 'site-icon', s.icon || undefined);
    icon.setAttribute('aria-hidden', 'true');
    if (!s.icon) icon.innerHTML = window.hosIcon('globe', 22);
    a.append(icon, make('span', 'site-name', s.name), make('span', 'site-desc', s.description), make('span', 'site-url', s.url.replace(/^https?:\/\//i, '').replace(/\/.*$/, '')));
    li.append(a);
    if (s.own) {
      var b = make('button', 'site-remove hos-button ghost sm', say('remove'));
      b.type = 'button';
      window.i18n.hint(b, 'websites_page.remove_hint');
      b.addEventListener('click', function () {
        keep(yours().filter(function (k) { return !(k.url === s.url && k.name === s.name); }));
        draw();
        at('site-search').focus();
      });
      li.append(b);
    }
    return li;
  }

  function drawTopics() {
    var row = at('topics'), list = held(all());
    if (topic && list.indexOf(topic) < 0) topic = '';
    row.replaceChildren.apply(row, [''].concat(list).map(function (id) {
      var b = make('button', 'hos-button secondary' + (topic === id ? ' active' : ''), id ? topicName(id) : say('all'));
      b.type = 'button';
      b.setAttribute('aria-pressed', String(topic === id));
      window.i18n.hint(b, id ? 'websites_page.topic_hint' : 'websites_page.all_hint');
      b.addEventListener('click', function () {
        topic = id;
        draw();
        // The row is drawn again: the keyboard stays on the button pressed.
        row.children[1 + list.indexOf(id)].focus();
      });
      return b;
    }));
  }

  function draw() {
    drawTopics();
    var typed = at('site-search').value.trim().toLowerCase();
    var list = all().filter(function (s) {
      return (!topic || s.category === topic) && (!typed || [s.name, s.description, s.url, topicName(s.category)].join('\n').toLowerCase().indexOf(typed) >= 0);
    });
    var out = [];
    held(list).forEach(function (id) {
      var part = make('section'), found = topics.find(function (c) { return c.id === id; });
      if (found) part.style.setProperty('--topic', 'var(--' + (/^(info|success|warning|danger)$/.test(found.color) ? found.color : 'accent') + ')');
      var ul = make('ul', 'sites');
      ul.append.apply(ul, list.filter(function (s) { return s.category === id; }).map(card));
      part.append(make('h2', 'sites-title', topicName(id)), ul);
      out.push(part);
    });
    if (!sites.length) out.unshift(make('p', '', say('none_loaded')));
    else if (!out.length) out.push(make('p', '', say('no_match')));
    at('site-list').replaceChildren.apply(at('site-list'), out);
  }

  // Add a website: a card under the search box, closed by Cancel or Escape.
  function form(open) {
    at('add-site').hidden = !open;
    at('add-open').setAttribute('aria-expanded', String(open));
    at('add-says').hidden = true;
    if (!open) { at('add-open').focus(); return; }
    ['add-name', 'add-address', 'add-about'].forEach(function (id) { at(id).value = ''; });
    at('add-topic').replaceChildren.apply(at('add-topic'), [{ id: YOURS, name: say('yours') }].concat(topics).map(function (c) {
      var o = make('option', '', c.name);
      o.value = c.id;
      return o;
    }));
    at('add-name').focus();
  }
  function save(ev) {
    ev.preventDefault();
    var name = at('add-name').value.trim(), url = at('add-address').value.trim();
    if (!name || !url) {
      at('add-says').textContent = say('add_needs');
      at('add-says').hidden = false;
      at(name ? 'add-address' : 'add-name').focus();
      return;
    }
    if (!/^https?:\/\//i.test(url)) url = 'https://' + url;
    keep(yours().concat({ name: name, url: url, desc: at('add-about').value.trim(), category: at('add-topic').value }));
    topic = '';
    at('site-search').value = '';
    form(false);
    draw();
  }

  at('site-search').addEventListener('input', draw);
  at('add-open').addEventListener('click', function () { form(at('add-site').hidden); });
  at('add-cancel').addEventListener('click', function () { form(false); });
  at('add-site').addEventListener('submit', save);
  at('add-site').addEventListener('keydown', function (ev) { if (ev.key === 'Escape') { ev.stopPropagation(); form(false); } });
  // The topics', cards' and form's words are drawn here, so another language draws them again.
  window.addEventListener('languagechange', draw);

  fetch(SITES_URL, { cache: 'no-cache' })
    .then(function (r) { if (!r.ok) throw new Error('HTTP ' + r.status); return r.json(); })
    .then(function (db) { return window.i18n.texts('web/sites.json', db); }) // in the reader's language
    .then(function (db) { topics = db.categories || []; sites = db.sites || []; })
    .catch(function (e) { console.warn('websites: could not load ' + SITES_URL + ': ' + e.message); })
    .then(draw);
})();
