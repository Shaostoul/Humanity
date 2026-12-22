/* The People page (web/pages/people.html, 2026-12-19), the desktop's People page mirrored
   (src/gui/pages/people.rs): the same parts in the same order, the same words by key, from the same
   answers of this server.

   - On this server: GET /api/server-info's member_count, users_online and game_players, the
     desktop's `count_tiles` in its order.
   - Who looks after this server: GET /api/server-operator (who the owner said runs it) and
     GET /api/members?staff=true (the listed admins and moderators, owners and admins first).
   - The member directory: GET /api/members?limit=50&search=..., the members who chose to be listed.
     A row's Look up puts their DID in Look someone up and asks.
   - Look someone up: this browser's own DID, then the four questions the desktop's
     identity_lookup.rs asks about a DID (/api/v2/did, /trust, /ai-status, /credentials), each read
     the way it reads them: a 404 is "nothing known", anything else unreadable says why.
   - Who builds HumanityOS: /data/contributions.json, newest first (the desktop's
     credits::load_contributions order), and a link to Credits and Thanks in the Library.

   Built with textContent only, so nothing a person typed into their name can become markup. Works in
   the browser (it starts itself) and under Node for scripts/tests/people-web.test.js
   (module.exports). Until 2026-12-19 the look-up was the website's /identity page
   (identity-app.js) and the directory was a link to nowhere; this page took both in. */
(function (root) {
  'use strict';

  var NODE = typeof module === 'object' && module && module.exports;

  /** How many directory rows one question asks for, and how many staff: the desktop's
      DIRECTORY_PAGE and STAFF_MOST. */
  var DIRECTORY_PAGE = 50;
  var STAFF_MOST = 50;
  /** How many credentials one look-up shows: identity_lookup.rs CREDENTIALS_SHOWN. */
  var CREDENTIALS_SHOWN = 50;

  /** The directory's address for what was typed: the page's size always, and the words made safe
      for an address (the desktop's `directory_url`). */
  function directoryUrl(search) {
    var url = '/api/members?limit=' + DIRECTORY_PAGE;
    var s = String(search || '').trim();
    if (s) url += '&search=' + encodeURIComponent(s).replace(/%20/g, '+');
    return url;
  }

  /** The three counts, [label key, number, hint key], in the desktop's order (`count_tiles`). */
  function countTiles(info) {
    function n(v) { return typeof v === 'number' && isFinite(v) ? v : 0; }
    return [
      ['people.count_directory', n(info && info.member_count), 'people.count_directory_hint'],
      ['people.count_connected', n(info && info.users_online), 'people.count_connected_hint'],
      ['people.count_in_world', n(info && info.game_players), 'people.count_in_world_hint']
    ];
  }

  /** A role's name, as the desktop's server_settings::role_label gives it. */
  function roleKey(role) {
    if (role === 'owner') return 'server_settings.page.role_owner';
    if (role === 'admin') return 'server_settings.page.role_admin';
    if (role === 'mod' || role === 'moderator') return 'server_settings.page.role_moderator';
    if (role === 'member' || !role) return 'server_settings.page.role_member';
    return null;
  }

  /** "2026-11-02 10:00:00" -> "2026-11-02": the day someone joined (the desktop's `joined_day`). */
  function joinedDay(at) {
    return String(at || '').split(' ')[0];
  }

  /** A Unix millisecond time as its day, YYYY-MM-DD in UTC (the desktop's item_view::day_words). */
  function dayWords(ms) {
    return new Date(ms).toISOString().slice(0, 10);
  }

  /** "abcd" -> Uint8Array; null when it is empty or not hex. */
  function hexBytes(hex) {
    if (typeof hex !== 'string' || !hex || hex.length % 2 || /[^0-9a-f]/i.test(hex)) return null;
    var out = new Uint8Array(hex.length / 2);
    for (var i = 0; i < out.length; i++) out[i] = parseInt(hex.substr(i * 2, 2), 16);
    return out;
  }

  /** The contributions log newest first, as the desktop's credits::load_contributions sorts it. */
  function contributionsNewestFirst(file) {
    var log = (file && Array.isArray(file.contributions)) ? file.contributions.slice() : [];
    log.sort(function (a, b) {
      var x = String(b.taken_in || '').localeCompare(String(a.taken_in || ''));
      return x || String(b.id || '').localeCompare(String(a.id || ''));
    });
    return log;
  }

  /** A contribution's two lines, as the desktop's credits::by_line and detail_line write them. */
  function contributionLines(c, t) {
    var name = String(c.name || '').trim() ? c.name : t('credits.contributors_unnamed');
    var by = t('credits.contributors_by', { title: c.title || '', name: name });
    var line = t('credits.contributors_when', { date: c.taken_in || '' });
    if (c.release) line += ' ' + t('credits.contributors_release', { version: String(c.release).replace(/^v/, '') });
    line += ' ' + (c.via === 'github' ? t('credits.contributors_from_github') : t('credits.contributors_from_app'));
    return [by, line];
  }

  /* ── Reading the look-up's answers the way identity_lookup.rs reads them ── */

  function resolutionOf(v) {
    if (!v || typeof v.current_pubkey_b64 !== 'string') return null;
    return {
      crypto_suite: String(v.crypto_suite || ''),
      key_head: v.current_pubkey_b64.slice(0, 32),
      source: String(v.source || ''),
      first_seen: typeof v.first_seen === 'number' ? v.first_seen : null,
      last_seen: typeof v.last_seen === 'number' ? v.last_seen : null,
      object_count: typeof v.object_count === 'number' ? v.object_count : null
    };
  }

  function trustOf(v) {
    if (!v || typeof v.total !== 'number') return null;
    var parts = [];
    var sub = v.sub_scores && typeof v.sub_scores === 'object' ? v.sub_scores : {};
    Object.keys(sub).forEach(function (k) { if (typeof sub[k] === 'number') parts.push([k, sub[k]]); });
    parts.sort(function (a, b) { return a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0; });
    return { total: v.total, parts: parts };
  }

  function aiOf(v) {
    if (!v || typeof v.subject_class !== 'string') return null;
    return { subject_class: v.subject_class, operator_did: v.operator_did ? String(v.operator_did) : null, compliant: !!v.compliant };
  }

  function credentialsOf(v) {
    if (!Array.isArray(v)) return null;
    return v.slice(0, CREDENTIALS_SHOWN).map(function (c) {
      return { schema_id: String(c.schema_id || ''), issuer_did: String(c.issuer_did || ''), ended: !!(c.revoked || c.withdrawn) };
    });
  }

  /** One answer read with `read`: { found }, { nothing } (a 404) or { failed: words }. */
  function part(fetchFn, url, read, t) {
    return fetchFn(url, { cache: 'no-cache' }).then(function (r) {
      if (r.status === 404) return { nothing: true };
      if (!r.ok) return { failed: t('identity.lookup_server_said', { code: r.status }) };
      return r.json().then(function (j) {
        var v = read(j);
        return v ? { found: v } : { failed: t('identity.lookup_unreadable') };
      }, function () { return { failed: t('identity.lookup_unreadable') }; });
    }, function () { return { failed: t('identity.lookup_unreachable') }; });
  }

  /** A did:hum, in shape: the prefix and base58 that decodes to 16 bytes (the desktop's
      parse_did_hum). */
  function isDid(did) {
    var m = /^did:hum:([1-9A-HJ-NP-Za-km-z]+)$/.exec(String(did || ''));
    if (!m) return false;
    var alphabet = '123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz';
    var n = 0n;
    for (var i = 0; i < m[1].length; i++) n = n * 58n + BigInt(alphabet.indexOf(m[1][i]));
    var bytes = 0;
    for (var x = n; x > 0n; x >>= 8n) bytes++;
    var lead = 0;
    while (lead < m[1].length && m[1][lead] === '1') lead++;
    return bytes + lead === 16;
  }

  /** env = { document, fetch, t(key, vars), didForPubkey(bytes) -> Promise<did>, myKeyHex() ->
      Promise<hex|null>, copy(text) -> Promise, location }. Returns the page's loaders. */
  function createPeople(env) {
    var doc = env.document;
    var t = env.t;
    var $ = function (id) { return doc.getElementById(id); };

    function el(tag, cls, text) {
      var e = doc.createElement(tag);
      if (cls) e.className = cls;
      if (text !== undefined) e.textContent = text;
      return e;
    }

    /** What went wrong, as the desktop's widgets::alert says it. */
    function warn(words) { return el('div', 'hos-alert warning', words); }

    function say(box, words, wrong) {
      if (box) box.replaceChildren(wrong ? warn(words) : el('p', 'pp-muted', words));
    }

    function getJson(url) {
      return env.fetch(url, { cache: 'no-cache' }).then(function (r) {
        if (r.status === 404) throw { words: t('people.old_server') };
        if (!r.ok) throw { words: t('people.no_answer') };
        return r.json().catch(function () { throw { words: t('people.unreadable') }; });
      }, function () { throw { words: t('people.no_answer') }; });
    }

    function failed(box) {
      return function (e) { say(box, (e && e.words) || t('people.no_answer'), true); };
    }

    function asking(box) { say(box, t('people.asking', { server: env.location.host })); }

    /* On this server */
    function loadCounts() {
      var box = $('people-counts');
      asking(box);
      return getJson('/api/server-info').then(function (info) {
        var grid = el('div', 'pp-tiles');
        countTiles(info).forEach(function (tile) {
          var cell = el('div', 'hos-card pp-tile');
          cell.appendChild(el('div', 'pp-label', t(tile[0])));
          cell.appendChild(el('div', 'pp-tile-value', String(tile[1])));
          if (root.i18n && root.i18n.hint) root.i18n.hint(cell, tile[2]);
          grid.appendChild(cell);
        });
        box.replaceChildren(grid);
      }, failed(box));
    }

    /* One person: their name, their role, when they joined, and optionally Look up. On the desktop
       the name opens the chat's person card (Add, Follow, Message); that card needs the chat's
       connection, which this page does not open, so here the name is words and Look up shows what
       the server knows of them. */
    function personRow(m, withLookUp) {
      var li = el('li', 'pp-row');
      var name = m.name && String(m.name).trim() ? String(m.name) : t('people.no_name');
      li.appendChild(el('span', 'pp-name', name));
      var rk = roleKey(m.role);
      li.appendChild(el('span', 'pp-role', rk ? t(rk) : String(m.role)));
      var day = joinedDay(m.joined_at);
      if (day) li.appendChild(el('span', 'pp-muted', t('people.joined', { date: day })));
      if (withLookUp) {
        var b = el('button', 'hos-button secondary sm', t('people.look_up_row'));
        b.type = 'button';
        if (root.i18n && root.i18n.hint) root.i18n.hint(b, 'people.look_up_row_hint');
        b.addEventListener('click', function () { lookUpKey(m.public_key); });
        li.appendChild(b);
      }
      return li;
    }

    /* Who looks after this server */
    function loadStaff() {
      var runs = $('people-runs-it');
      var box = $('people-staff');
      asking(box);
      var a = env.fetch('/api/server-operator', { cache: 'no-cache' })
        .then(function (r) { return r.ok ? r.json() : null; }, function () { return null; })
        .then(function (j) {
          var who = j && j.operator && String(j.operator.responsible || '').trim();
          if (runs) runs.textContent = who || t('server_operator.not_said');
        }, function () { if (runs) runs.textContent = t('server_operator.not_said'); });
      var b = getJson('/api/members?staff=true&limit=' + STAFF_MOST).then(function (j) {
        var list = (j && Array.isArray(j.members)) ? j.members : [];
        if (!list.length) return say(box, t('people.staff_none'));
        var ul = el('ul', 'pp-rows');
        list.forEach(function (m) { ul.appendChild(personRow(m, false)); });
        box.replaceChildren(ul);
      }, failed(box));
      return Promise.all([a, b]);
    }

    /* The member directory */
    var searched = '';
    function loadDirectory(search) {
      var box = $('people-directory');
      searched = String(search || '').trim();
      asking(box);
      return getJson(directoryUrl(searched)).then(function (j) {
        var list = (j && Array.isArray(j.members)) ? j.members : [];
        var total = j && typeof j.total === 'number' ? j.total : list.length;
        if (!list.length) {
          return say(box, searched ? t('people.directory_none_match', { search: searched }) : t('people.directory_empty'));
        }
        var ul = el('ul', 'pp-rows');
        list.forEach(function (m) { ul.appendChild(personRow(m, true)); });
        var parts = [ul];
        if (total > list.length) parts.push(el('p', 'pp-muted', t('people.directory_more', { shown: list.length, total: total })));
        box.replaceChildren.apply(box, parts);
      }, failed(box));
    }

    /* Look someone up */
    function kv(dl, k, v) {
      dl.appendChild(el('span', 'k', k));
      dl.appendChild(el('span', 'v', v));
    }

    function card(title) {
      var c = el('div', 'hos-card');
      c.appendChild(el('h3', null, title));
      return c;
    }

    function showFound(did, f) {
      var box = $('people-found');
      var grid = el('div', 'pp-found');

      var res = card(t('identity.resolution'));
      if (f.resolution.found) {
        var r = f.resolution.found;
        var dl = el('div', 'pp-kv');
        kv(dl, 'DID', did); // i18n-exempt: the name of the identifier, the same in every language
        kv(dl, t('identity.suite'), r.crypto_suite);
        kv(dl, t('identity.key_start'), r.key_head + '\u2026');
        kv(dl, t('identity.found_by'), r.source === 'membership' ? t('identity.found_by_membership') : t('identity.found_by_objects'));
        if (r.first_seen != null) kv(dl, t('identity.first_seen'), dayWords(r.first_seen));
        if (r.last_seen != null) kv(dl, t('identity.last_seen'), dayWords(r.last_seen));
        if (r.object_count != null) kv(dl, t('identity.object_count'), String(r.object_count));
        res.appendChild(dl);
      } else {
        var dl0 = el('div', 'pp-kv');
        kv(dl0, 'DID', did); // i18n-exempt: the name of the identifier, the same in every language
        res.appendChild(dl0);
        res.appendChild(f.resolution.failed ? warn(f.resolution.failed) : el('p', 'pp-muted', t('identity.not_known')));
      }
      grid.appendChild(res);

      var tr = card(t('identity.trust'));
      if (f.trust.found) {
        tr.appendChild(el('div', 'pp-total', f.trust.found.total.toFixed(2)));
        var tdl = el('div', 'pp-kv');
        f.trust.found.parts.forEach(function (p) { kv(tdl, p[0].replace(/_/g, ' '), p[1].toFixed(2)); });
        tr.appendChild(tdl);
        tr.appendChild(el('p', 'pp-muted', t('identity.trust_parts')));
      } else {
        tr.appendChild(f.trust.failed ? warn(f.trust.failed) : el('p', 'pp-muted', t('identity.nothing_said')));
      }
      grid.appendChild(tr);

      var ai = card(t('identity.ai'));
      if (f.ai.found) {
        var a = f.ai.found;
        ai.appendChild(el('div', 'pp-class', a.subject_class));
        if (a.operator_did) {
          var adl = el('div', 'pp-kv');
          kv(adl, t('identity.ai_operator'), a.operator_did);
          ai.appendChild(adl);
        } else if (a.subject_class === 'ai_agent') {
          ai.appendChild(warn(t('identity.ai_no_operator')));
        } else {
          ai.appendChild(el('p', 'pp-muted', t('identity.ai_unbound')));
        }
      } else {
        ai.appendChild(f.ai.failed ? warn(f.ai.failed) : el('p', 'pp-muted', t('identity.nothing_said')));
      }
      grid.appendChild(ai);

      var list = f.credentials.found;
      var count = list ? String(list.length) : (f.credentials.nothing ? '0' : '?');
      var cr = card(t('identity.credentials', { count: count }));
      if (list && list.length) {
        list.forEach(function (c) {
          var e = el('div', 'pp-entry');
          e.appendChild(el('div', c.ended ? 'pp-muted' : 'pp-class', c.schema_id));
          e.appendChild(el('div', 'pp-muted', t('identity.credential_from', { issuer: c.issuer_did })));
          if (c.ended) e.appendChild(el('div', 'pp-ended', t('identity.credential_ended')));
          cr.appendChild(e);
        });
      } else if (f.credentials.failed) {
        cr.appendChild(warn(f.credentials.failed));
      } else {
        cr.appendChild(el('p', 'pp-muted', t('identity.no_credentials')));
      }
      grid.appendChild(cr);

      box.replaceChildren(grid);
    }

    function lookUp(typed) {
      var box = $('people-found');
      var did = String(typed || '').trim();
      if (!isDid(did)) { say(box, t('identity.lookup_not_a_did'), true); return Promise.resolve(); }
      say(box, t('identity.asking', { server: env.location.host }));
      var e = encodeURIComponent(did);
      return Promise.all([
        part(env.fetch, '/api/v2/did/' + e, resolutionOf, t),
        part(env.fetch, '/api/v2/trust/' + e, trustOf, t),
        part(env.fetch, '/api/v2/ai-status/' + e, aiOf, t),
        part(env.fetch, '/api/v2/credentials?subject=' + e + '&limit=' + CREDENTIALS_SHOWN, credentialsOf, t)
      ]).then(function (got) {
        showFound(did, { resolution: got[0], trust: got[1], ai: got[2], credentials: got[3] });
      });
    }

    /** A directory row's Look up: their DID into the box, and ask. */
    function lookUpKey(hex) {
      var bytes = hexBytes(hex);
      if (!bytes) return Promise.resolve();
      return env.didForPubkey(bytes).then(function (did) {
        var input = $('people-did');
        if (input) input.value = did;
        var section = $('look-up');
        if (section && section.scrollIntoView) section.scrollIntoView({ block: 'start' });
        return lookUp(did);
      });
    }

    function showMyDid() {
      return env.myKeyHex().then(function (hex) {
        var bytes = hexBytes(hex || '');
        if (!bytes) return;
        return env.didForPubkey(bytes).then(function (did) {
          $('people-my-did-value').textContent = did;
          $('people-my-did').hidden = false;
          var btn = $('people-my-did-copy');
          btn.addEventListener('click', function () {
            env.copy(did).then(function () { btn.textContent = t('identity.copied'); });
          });
        });
      }, function () { /* no key in this browser: the box stays hidden */ });
    }

    /* Who builds HumanityOS */
    function loadContributions() {
      var box = $('people-contributions');
      return env.fetch('/data/contributions.json', { cache: 'no-cache' })
        .then(function (r) { if (!r.ok) throw new Error('HTTP ' + r.status); return r.json(); })
        .then(function (file) {
          var log = contributionsNewestFirst(file);
          if (!log.length) return say(box, t('credits.contributors_none'));
          var parts = log.map(function (c) {
            var lines = contributionLines(c, t);
            var e = el('div', 'pp-entry');
            e.appendChild(el('div', 'pp-entry-by', lines[0]));
            e.appendChild(el('div', 'pp-muted', lines[1]));
            return e;
          });
          box.replaceChildren.apply(box, parts);
        })
        .catch(function () { say(box, t('people.no_answer'), true); });
    }

    var form = $('people-search-form');
    if (form) form.addEventListener('submit', function (ev) { ev.preventDefault(); loadDirectory($('people-search').value); });
    var lookForm = $('people-look-up-form');
    if (lookForm) lookForm.addEventListener('submit', function (ev) { ev.preventDefault(); lookUp($('people-did').value); });
    var didInput = $('people-did');
    if (didInput) didInput.placeholder = 'did:hum:...'; // i18n-exempt: the shape of every DID, the same in every language

    return {
      loadAll: function () {
        return Promise.all([loadCounts(), loadStaff(), loadDirectory(''), showMyDid(), loadContributions()]);
      },
      loadCounts: loadCounts, loadStaff: loadStaff, loadDirectory: loadDirectory,
      lookUp: lookUp, lookUpKey: lookUpKey, loadContributions: loadContributions,
      searched: function () { return searched; }
    };
  }

  function bootInBrowser(win) {
    var doc = win.document;
    var go = function () {
      var i18n = win.i18n;
      createPeople({
        document: doc,
        fetch: function (u, i) { return win.fetch(u, i); },
        t: function (k, v) { return i18n ? i18n.t(k, v) : k; },
        didForPubkey: function (bytes) { return win.HumOS.pq.did_for_pubkey(bytes); },
        myKeyHex: function () {
          if (typeof win.getPqIdentity !== 'function') return Promise.resolve(null);
          return Promise.resolve(win.getPqIdentity()).then(function (id) { return id && id.dilithiumPublicHex; });
        },
        copy: function (text) { return win.navigator.clipboard.writeText(text); },
        location: win.location
      }).loadAll();
    };
    if (doc.readyState === 'loading') doc.addEventListener('DOMContentLoaded', go);
    else go();
  }

  if (NODE) {
    module.exports = {
      createPeople: createPeople, directoryUrl: directoryUrl, countTiles: countTiles, roleKey: roleKey,
      joinedDay: joinedDay, contributionsNewestFirst: contributionsNewestFirst, contributionLines: contributionLines,
      isDid: isDid, resolutionOf: resolutionOf, trustOf: trustOf, aiOf: aiOf, credentialsOf: credentialsOf,
      DIRECTORY_PAGE: DIRECTORY_PAGE
    };
  } else {
    bootInBrowser(root);
  }
})(typeof window !== 'undefined' ? window : globalThis);
