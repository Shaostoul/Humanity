/* The start page, /start (web/pages/start.html, docs/design/front-door.md, adopted by the operator on
   2026-11-02: "Let's do it."; it was the front page until 2026-12-28). A title screen with tools in it: the mission in a line, what
   HumanityOS is, one search, one question ("What brought you here?", its choices shown at once), the
   buttons to the in-depth areas and one row of update cards from this server (a signed release's
   card dressed its own way). No chat on this page (the operator, 2026-11-02: "Let's exclude it from the front
   page. It's not worth the hassle."): the Chat button opens the chat.

   What it reads, all of it read-only:
     - /data/front_door/config.json, destinations.json and goals.json (rows, not code: a button or
       a goal is a line of data) and, for the search, search_words.json.
     - GET /api/front-door (src/relay/front_door.rs): the newest releases, each with `signed`. Once
       per visit, and again only when the tab comes back after config.refresh_after_ms, never on a
       timer. This server only: a visitor's address never goes to GitHub.
     - On the first key in the search box (never on load): /data/how_to/index.json,
       /data/how_to/planned.json and /data/library/index.json (titles and tags, about 90 KB with
       the words file; never the Library's 9.5 MB full-text index). "Search the whole Library"
       hands the words to /library?q=.
     - /data/onboarding/quests.json for a choice's steps, with the Tasks page's own progress
       (localStorage humanity_quest_progress), so a tick here is a tick there.
   Kept on this device, in try/catch so a private window still works: the goal picked
   (hos_front_door_goal). Nothing is sent anywhere.

   Works in the browser (it starts itself) and under Node for scripts/tests/front-door-web.test.js
   (module.exports.createFrontDoor, with the document, the network and the words handed in). */
(function (root) {
  'use strict';

  var NODE = typeof module === 'object' && module && module.exports;
  var GOAL_KEY = 'hos_front_door_goal';
  var QUEST_KEY = 'humanity_quest_progress';

  /** env = { document, fetch, storage, t, hint, icon, fd (web/shared/front-door.js),
      pw (web/shared/plain-words.js), table, spaced (i18n.js, for the search), location,
      scrollTo(el), inView(el), now(), onWidth(el, f) }. */
  function createFrontDoor(env) {
    var doc = env.document;
    var FD = env.fd;
    var T = env.t;
    var state = { cfg: null, updates: [], layout: null, idx: null, idxLoading: null, goals: [], chains: {}, loadedAt: 0 };

    function byId(id) { return doc.getElementById(id); }
    function el(tag, cls, words) {
      var e = doc.createElement(tag);
      if (cls) e.className = cls;
      if (words != null) e.textContent = words;
      return e;
    }
    function hasClass(e, c) { return (' ' + e.className + ' ').indexOf(' ' + c + ' ') >= 0; }
    function setClass(e, c, on) {
      var list = e.className.split(/\s+/).filter(function (x) { return x && x !== c; });
      if (on) list.push(c);
      e.className = list.join(' ');
    }
    function setVar(e, name, value) {
      if (e.style && typeof e.style.setProperty === 'function') e.style.setProperty(name, value);
      else e.style[name] = value;
    }
    function clear(e) { while (e.firstChild || (e.childNodes && e.childNodes.length)) e.removeChild(e.firstChild || e.childNodes[0]); }
    function icon(name, size) {
      var s = el('span', 'pg-ico');
      s.setAttribute('aria-hidden', 'true');
      var svg = env.icon ? env.icon(name, size) : '';
      if (svg && s.insertAdjacentHTML) s.insertAdjacentHTML('beforeend', svg);
      return s;
    }
    function getJson(url) {
      return env.fetch(url, { cache: 'no-cache' }).then(function (r) {
        if (!r.ok) throw new Error(url + ': ' + r.status);
        return r.json();
      }).then(function (j) { return env.texts ? env.texts(url.replace('/data/', ''), j) : j; });
    }
    function getText(url) {
      return env.fetch(url, { cache: 'no-cache' }).then(function (r) {
        if (!r.ok) throw new Error(url + ': ' + r.status);
        return r.text();
      });
    }
    function store(key, value) {
      try { if (value == null) env.storage.removeItem(key); else env.storage.setItem(key, value); } catch (e) { /* private window */ }
    }
    function stored(key) {
      try { return env.storage ? env.storage.getItem(key) : null; } catch (e) { return null; }
    }
    function query() {
      var s = (env.location && env.location.search) || '';
      var out = {};
      s.replace(/^\?/, '').split('&').forEach(function (kv) {
        if (!kv) return;
        var at = kv.indexOf('=');
        var k = decodeURIComponent(at < 0 ? kv : kv.slice(0, at));
        out[k] = at < 0 ? '' : decodeURIComponent(kv.slice(at + 1).replace(/\+/g, ' '));
      });
      return out;
    }

    // ── The welcome step (?welcome=1, from the chat) ──
    function wireWelcome() {
      var q = query();
      var sec = byId('fd-welcome');
      if (!sec || q.welcome !== '1') return;
      sec.hidden = false;
      var input = byId('fd-welcome-name');
      var join = byId('fd-welcome-join');
      var err = byId('fd-welcome-error');
      var saved = stored('humanity_name');
      if (saved) input.value = saved;
      // Sent back by the chat (app.js `name_taken`): the name they chose, and why it did not go.
      var taken = '';
      try { taken = env.session ? env.session.getItem('hum_name_taken') || '' : ''; if (taken) env.session.removeItem('hum_name_taken'); } catch (e) { /* nothing kept */ }
      // Sent back by the chat (chat-my-name.js): their account is here again, and has no name on this server.
      var unnamed = '';
      try { unnamed = env.session ? env.session.getItem('hum_name_wanted') || '' : ''; if (unnamed) env.session.removeItem('hum_name_wanted'); } catch (e) { /* nothing kept */ }
      if (unnamed) { input.value = ''; err.textContent = T('front_door.welcome_unnamed'); }
      if (taken) {
        input.value = taken;
        env.names.ask(taken, env.fetch).then(function (said) { err.textContent = whyNot(taken, said && said.refused ? said : { refused: 'taken' }); });
      }
      // "Maria Lopez" goes as "Maria-Lopez": said while it is typed, not found out afterwards.
      input.addEventListener('input', function () {
        var name = env.names.tidy(input.value);
        var other = name && name !== input.value.trim() && !env.names.check(name);
        err.className = other ? 'fd-welcome-says' : 'fd-welcome-error';
        err.textContent = other ? T('names.will_be', { name: name }) : '';
      });
      if (input.focus) input.focus();
      /** Why somebody new cannot go by `name` here. */
      function whyNot(name, said) {
        if (said.refused === 'taken') return T('names.new_taken', { name: name });
        if (said.refused === 'alike') return T('names.new_alike', { name: name, other: said.close_to });
        return T('names.refused.' + said.refused);
      }
      // Who goes by the name here is asked first, and nothing is kept until the answer: a name that
      // was taken used to be learnt in the chat, with the account already made (2027-01-01).
      function go() {
        if (join.disabled) return;
        err.className = 'fd-welcome-error';
        var name = env.names.tidy(input.value);
        var refused = env.names.check(name);
        input.value = name;
        if (refused) { err.textContent = T('names.refused.' + refused); return; }
        err.textContent = '';
        join.disabled = true;
        join.textContent = T('front_door.welcome_joining');
        // An account that is not new here may well go by this name already: the chat's sign-in knows.
        if ((stored('humanity_key_backup') || stored('humanity_key_wrapped')) && stored('humanity_account_new') !== '1') { handOver(name); return; }
        env.names.ask(name, env.fetch).then(function (said) {
          // A server that takes nobody new: the chat's own sign-in has the box for an invite code.
          if (!said || !said.refused || said.refused === 'locked') return handOver(name);
          err.textContent = whyNot(name, said);
          join.disabled = false;
          join.textContent = T('front_door.welcome_join');
          if (input.focus) input.focus();
        });
      }
      function handOver(name) {
        // Keep ONLY the chosen name and hand over. The chat makes the account itself, and its line
        // over the message box stays until the 24 words are saved (chat-save-words.js).
        try {
          env.storage.setItem('humanity_name', name);
          // The sentence over the box: joining is the yes (/shared/age.js).
          if (env.age) env.age.yes();
          var ret = q['return'] || '/chat';
          // Only a page of this site: the welcome step must never send someone elsewhere.
          if (!/^\/[A-Za-z0-9_\-\/]*$/.test(ret) || ret.indexOf('//') === 0) ret = '/chat';
          if (env.location.replace) env.location.replace(ret + '#joined');
        } catch (e) {
          err.textContent = T('front_door.welcome_error_storage');
          join.disabled = false;
          join.textContent = T('front_door.welcome_join');
        }
      }
      join.addEventListener('click', go);
      input.addEventListener('keydown', function (e) { if (e.key === 'Enter') go(); });
      if (env.scrollTo) env.scrollTo(sec);
    }

    // ── The title screen's buttons (destinations.json) ──
    function drawMenu(list) {
      var nav = byId('fd-menu');
      clear(nav);
      list.forEach(function (d) {
        var a = el('a', 'fd-tile hos-card clickable');
        a.setAttribute('href', d.href);
        env.hint(a, d.hint);
        a.appendChild(icon(d.icon, 26));
        var words = el('span', '');
        words.appendChild(el('span', 'fd-tile-name', T(d.name)));
        words.appendChild(el('span', 'fd-tile-line', T(d.line)));
        a.appendChild(words);
        nav.appendChild(a);
      });
    }

    // ── The update cards ──
    function drawCards(force) {
      var row = byId('fd-cards');
      var width = env.widthOf ? env.widthOf(row) : row.clientWidth;
      var lay = FD.cardLayout(width || 0, state.cfg);
      var n = Math.min(lay.n, state.updates.length);
      var key = (lay.swipe ? 's' : 'g') + n;
      if (!force && state.layout === key) return;
      state.layout = key;
      setClass(row, 'fd-swipe', lay.swipe);
      setVar(row, '--fd-n', String(Math.max(n, 1)));
      if (lay.swipe) setVar(row, '--fd-swipe-w', lay.w + 'px');
      clear(row);
      var deps = { document: doc, t: T, hint: env.hint, icon: env.icon, now: env.now ? env.now() : Date.now() };
      state.updates.slice(0, n).forEach(function (u) { row.appendChild(FD.updateCard(u, deps)); });
    }

    function note(words) {
      var p = byId('fd-cards-note');
      p.textContent = words || '';
      p.hidden = !words;
    }

    function loadUpdates() {
      state.loadedAt = env.now ? env.now() : Date.now();
      return getJson(state.cfg.updates_url)
        .then(function (j) {
          // The server keeps only release cards; a card that is not one is dropped here too.
          state.updates = (j.updates || []).filter(function (u) { return u && typeof u.title === 'string'; }).slice(0, state.cfg.card_max);
          note(state.updates.length ? '' : T('front_door.updates_none'));
        })
        .catch(function () { state.updates = []; note(T('front_door.updates_offline')); })
        .then(function () { drawCards(true); });
    }

    // ── The search ──
    function loadIndex() {
      if (state.idxLoading) return state.idxLoading;
      state.idxLoading = Promise.all([
        getJson('/data/how_to/index.json'),
        getJson('/data/how_to/planned.json'),
        getJson('/data/library/index.json'),
        env.pw.load({ json: getJson, text: getText, table: env.table, spaced: env.spaced })
      ]).then(function (g) {
        state.idx = FD.buildIndex(g[0], g[1], g[2], g[3]);
        return state.idx;
      }, function (e) { state.idxLoading = null; throw e; });
      return state.idxLoading;
    }

    function resultLink(href, title, sub, cls, hintKey) {
      var li = el('li', '');
      var a = el('a', '');
      a.setAttribute('href', href);
      env.hint(a, hintKey);
      a.appendChild(el('span', cls || '', title));
      if (sub) a.appendChild(el('span', 'fd-r-sub', sub));
      li.appendChild(a);
      return li;
    }
    function group(box, headKey, items) {
      if (!items.length) return;
      box.appendChild(el('h3', '', T(headKey)));
      var ul = el('ul', '');
      items.forEach(function (li) { ul.appendChild(li); });
      box.appendChild(ul);
    }

    function search(q) {
      var box = byId('fd-results');
      clear(box);
      q = String(q || '').trim();
      if (!q) { box.hidden = true; return null; }
      box.hidden = false;
      if (!state.idx) { box.appendChild(el('span', 'fd-r-none', T('front_door.search_loading'))); return null; }
      var r = FD.search(state.idx, q);
      group(box, 'front_door.search_howtos', r.howtos.map(function (h) { return resultLink('/how-to#' + encodeURIComponent(h.id), h.title, h.summary, '', 'front_door.result_hint'); }));
      // What is written comes before what is only planned: someone may be bleeding.
      group(box, 'front_door.search_library', r.docs.map(function (d) { return resultLink('/library#' + d.slug, d.title, d.where, '', 'front_door.result_hint'); }));
      group(box, 'front_door.search_planned', r.planned.map(function (h) { return resultLink('/how-to', h.title, h.summary, 'fd-r-planned', 'front_door.planned_hint'); }));
      if (!r.howtos.length && !r.planned.length && !r.docs.length) box.appendChild(el('span', 'fd-r-none', T('front_door.search_none', { q: q })));
      var more = el('a', 'fd-r-more', T('front_door.search_more', { q: q }));
      more.setAttribute('href', '/library?q=' + encodeURIComponent(q));
      env.hint(more, 'front_door.search_more_hint');
      box.appendChild(more);
      return r;
    }

    /** Type `q` into the box as a person would: the index loads on the first key. */
    function typeQuery(q) {
      var input = byId('fd-q');
      input.value = q;
      if (state.idx) { search(q); return Promise.resolve(); }
      search(q);
      return loadIndex().then(function () { search(input.value); }, function () { /* offline: the box says so on the next key */ });
    }

    function wireSearch() {
      var input = byId('fd-q');
      var timer = null;
      input.addEventListener('input', function () {
        if (timer && env.clearTimeout) env.clearTimeout(timer);
        var q = input.value;
        if (!state.idx) { typeQuery(q); return; }
        if (env.setTimeout) timer = env.setTimeout(function () { search(q); }, 120);
        else search(q);
      });
      input.addEventListener('keydown', function (e) {
        if (e.key === 'Escape') { input.value = ''; search(''); }
      });
      // The suggestions float over the page (index.html's .fd-results), so a press outside the
      // search closes them, and going back into the box brings them back.
      if (doc.addEventListener) {
        doc.addEventListener('pointerdown', function (e) {
          var area = input.closest ? input.closest('.fd-search') : null;
          var box = byId('fd-results');
          if (box && area && e.target && !area.contains(e.target)) box.hidden = true;
        });
      }
      input.addEventListener('focus', function () { if (input.value && state.idx) search(input.value); });
    }

    // ── What brought you here? ──
    function progress() {
      try { return JSON.parse(stored(QUEST_KEY) || '{}') || {}; } catch (e) { return {}; }
    }

    function drawAnswer(goal) {
      var box = byId('fd-answer');
      clear(box);
      if (!goal) { box.hidden = true; return; }
      box.hidden = false;
      var left = el('div', '');
      left.appendChild(el('h3', '', T('front_door.goal_first')));
      if (goal.emergency) left.appendChild(el('p', 'hos-alert danger', T('front_door.goal_emergency')));
      left.appendChild(el('p', '', T(goal.answer)));
      var open = el('a', 'fd-open hos-button primary', T(goal.first.label));
      open.setAttribute('href', FD.firstHref(goal.first));
      env.hint(open, 'front_door.goal_open_hint');
      left.appendChild(open);
      // A second line for someone already in trouble with it, not starting out (goals.json `also`).
      if (goal.also) {
        left.appendChild(el('p', 'fd-also', T(goal.also.line)));
        var also = el('a', 'fd-open hos-button secondary', T(goal.also.label));
        also.setAttribute('href', FD.firstHref(goal.also));
        env.hint(also, 'front_door.goal_also_hint');
        left.appendChild(also);
      }
      box.appendChild(left);

      var chain = goal.chain && state.chains[goal.chain];
      setClass(box, 'fd-one', !chain);
      if (!chain) return;
      var right = el('div', '');
      right.appendChild(el('h3', '', T('front_door.goal_then')));
      var p = progress();
      var st = FD.progressOf(chain, p);
      var line = el('p', '');
      line.appendChild(el('span', '', chain.title));
      line.appendChild(el('span', 'fd-chain-count', st.next < 0 ? T('quests.state_done') : T('quests.step_count', { n: st.next + 1, total: chain.steps.length })));
      right.appendChild(line);
      var meter = el('span', 'fd-meter');
      meter.setAttribute('aria-hidden', 'true');
      chain.steps.forEach(function (s) { meter.appendChild(el('i', p[chain.id + ':' + s.id] ? 'done' : '')); });
      right.appendChild(meter);
      if (st.next >= 0) right.appendChild(el('p', 'fd-chain-next', chain.steps[st.next].title));
      var steps = el('a', 'fd-chain-link', T('quests.see_chain'));
      steps.setAttribute('href', '/tasks');
      env.hint(steps, 'front_door.goal_steps_hint');
      right.appendChild(steps);
      box.appendChild(right);
    }

    function pick(id, remember) {
      var goal = state.goals.filter(function (g) { return g.id === id; })[0] || null;
      byId('fd-goals').querySelectorAll('.fd-goal').forEach(function (b) {
        b.setAttribute('aria-pressed', String(!!goal && b.dataset.goal === goal.id));
      });
      if (remember) store(GOAL_KEY, goal ? goal.id : null);
      // "Welcome back" is for someone who chose on an earlier visit. Shown on a fresh choice, it was the wrong
      // words, and it pushed the choices down under the finger that had just pressed one.
      byId('fd-back').hidden = !goal || remember;
      byId('fd-back-words').textContent = goal ? T('front_door.start_back', { goal: T(goal.name) }) : '';
      drawAnswer(goal);
      return goal;
    }

    function drawGoals(list) {
      state.goals = list;
      var grid = byId('fd-goals');
      clear(grid);
      list.forEach(function (g) {
        var b = el('button', 'fd-goal fd-tile hos-card clickable');
        b.setAttribute('type', 'button');
        b.dataset.goal = g.id;
        b.setAttribute('aria-pressed', 'false');
        env.hint(b, 'front_door.goal_hint');
        b.appendChild(icon(g.icon, 24));
        var words = el('span', '');
        words.appendChild(el('span', 'fd-tile-name', T(g.name)));
        words.appendChild(el('span', 'fd-tile-line', T(g.line)));
        b.appendChild(words);
        b.addEventListener('click', function () {
          pick(g.id, true);
          // On a phone the choices start near the foot of the first screen and the answer opens under them,
          // out of sight: a press that shows nothing reads as nothing happening.
          if (env.scrollTo && env.inView && !env.inView(byId('fd-answer'))) env.scrollTo(byId('start'));
        });
        grid.appendChild(b);
      });
      var saved = stored(GOAL_KEY);
      if (saved) pick(saved, false);
    }

    /** The address ends in #start (a shared link, or typed with the page already open): stop at the question,
     *  clear of the menu. */
    function startByAddress() {
      if (env.location && env.location.hash === '#start' && env.scrollTo) env.scrollTo(byId('start'));
    }

    /** The tab came back: ask for the updates again, if it was away long enough. */
    function visible() {
      if (!state.cfg) return Promise.resolve(false);
      var now = env.now ? env.now() : Date.now();
      if (now - state.loadedAt < state.cfg.refresh_after_ms) return Promise.resolve(false);
      return loadUpdates().then(function () { return true; });
    }

    function start() {
      wireWelcome();
      startByAddress(); // before anything is fetched: a slow or failed feed must not hold it up
      return getJson('/data/front_door/config.json').then(function (cfg) {
        state.cfg = cfg;
        wireSearch();
        byId('fd-change').addEventListener('click', function () { pick(null, true); });
        return Promise.all([
          getJson('/data/front_door/destinations.json').then(function (d) { drawMenu(d.destinations || []); }),
          loadUpdates(),
          Promise.all([getJson('/data/front_door/goals.json'), getJson('/data/onboarding/quests.json').catch(function () { return { chains: [] }; })])
            .then(function (g) { (g[1].chains || []).forEach(function (c) { state.chains[c.id] = c; }); drawGoals(g[0].goals || []); startByAddress(); })
        ]);
      }).then(function () {
        if (env.onWidth) env.onWidth(byId('fd-cards'), function () { drawCards(false); });
      });
    }

    return { start: start, state: state, search: search, typeQuery: typeQuery, pick: pick, drawCards: drawCards, visible: visible, startByAddress: startByAddress, hasClass: hasClass };
  }

  function bootInBrowser(win) {
    var doc = win.document;
    var i18n = win.i18n;
    var go = function () {
      var storage = null;
      try { storage = win.localStorage; } catch (e) { storage = null; }
      // Somebody new who never picked a language meets the welcome step in their own, where there is a
      // file for it; the button at the top changes it. (Until 2027-01-01 the chat's guide did this.)
      if (/[?&]welcome=1(&|$)/.test(win.location.search) && i18n && storage && !storage.getItem('humanity_language')) {
        var mine = i18n.deviceChoice();
        if (mine && mine !== i18n.getLanguage()) { i18n.setLanguage(mine).then(function () { win.location.reload(); }); return; }
      }
      var session = null;
      try { session = win.sessionStorage; } catch (e) { session = null; }
      doc.querySelectorAll('.pg-ico[data-icon]').forEach(function (e) {
        if (win.hosIcon) e.insertAdjacentHTML('beforeend', win.hosIcon(e.dataset.icon, parseInt(e.dataset.size, 10) || 20));
      });
      var reduce = doc.documentElement.hasAttribute('data-reduced-motion'); // shell.js: the person's choice, or the device's
      var page = createFrontDoor({
        document: doc, fetch: function (u, i) { return win.fetch(u, i); }, storage: storage, session: session, age: win.HosAge,
        t: function (k, v) { return i18n ? i18n.t(k, v) : k; },
        hint: function (e, k) { if (i18n) i18n.hint(e, k); },
        // Each data file in the reader's language where it is translated, and a search's words apart.
        texts: function (file, j) { return i18n ? i18n.texts(file, j) : j; },
        table: function (file) { return i18n ? i18n.table(file) : null; },
        spaced: function (q) { return i18n ? i18n.spaced(q) : q; },
        icon: win.hosIcon ? function (n, s) { return win.hosIcon(n, s); } : null,
        fd: win.HosFrontDoor, pw: win.HosPlainWords, names: win.HosNames, location: win.location,
        now: function () { return Date.now(); },
        setTimeout: function (f, ms) { return win.setTimeout(f, ms); }, clearTimeout: function (t) { win.clearTimeout(t); },
        // Stops just under the fixed top menu, measured (it is taller when its rows wrap), so a
        // section's heading is never hidden behind it (2026-11-04, the question).
        scrollTo: function (e) {
          if (!e || !e.getBoundingClientRect) return;
          var nav = doc.querySelector('.hub-nav');
          var under = nav ? nav.getBoundingClientRect().bottom : 0;
          var top = e.getBoundingClientRect().top + win.scrollY - Math.max(0, under) - 12;
          win.scrollTo({ top: Math.max(0, top), behavior: reduce ? 'auto' : 'smooth' });
        },
        // Whether an element's foot can be seen: on the screen, and under none of the bars fixed to its edge.
        inView: function (e) {
          var r = e.getBoundingClientRect();
          var at = doc.elementFromPoint(r.left + 12, r.bottom - 4);
          return !!at && e.contains(at);
        },
        widthOf: function (e) { return e.clientWidth; },
        onWidth: function (e, f) {
          if (win.ResizeObserver) new win.ResizeObserver(f).observe(e);
          else win.addEventListener('resize', f);
        }
      });
      doc.addEventListener('visibilitychange', function () { if (doc.visibilityState === 'visible') page.visible(); });
      // Going to /start#start with this page already open loads nothing: only the address's end changes.
      win.addEventListener('hashchange', function () { page.startByAddress(); });
      page.start().catch(function (e) { if (win.console) win.console.error('front door:', e); });
    };
    if (doc.readyState === 'loading') doc.addEventListener('DOMContentLoaded', go);
    else go();
  }

  if (NODE) module.exports = { createFrontDoor: createFrontDoor };
  else bootInBrowser(root);
})(typeof window !== 'undefined' ? window : globalThis);
