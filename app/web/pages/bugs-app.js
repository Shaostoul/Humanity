/**
 * The website's Bugs page, beside the app's (src/gui/pages/bugs.rs): a report goes to POST /api/bugs,
 * the list is what this server holds (GET /api/bugs), in the app's look and words since 2026-12-21
 * (docs/design/web-native-parity.md rung 4). Every word is data/i18n/en.json's `bugs` group.
 */
(function () {
  'use strict';
  var $ = function (id) { return document.getElementById(id); };
  var T = function (key, vars) { return window.i18n.t('bugs.' + key, vars); };
  /** An element with a class and words (never markup: a report's words are someone else's). */
  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined) e.textContent = text;
    return e;
  }

  // The server's values in the person's language: a word by key when there is one, else as it came.
  function word(kind, value) {
    var key = 'bugs.' + kind + '_' + value;
    return window.i18n.has(key) ? window.i18n.t(key) : String(value || '');
  }
  // The severity and category menus, form and filters alike, are filled from
  // data/bugs/taxonomy.json, the one list the desktop page and the relay also use (2026-10-24). An
  // entry's id is its word in lower case.
  function fill(kind, box, list, first) {
    (list || []).forEach(function (entry) {
      var id = String(entry).trim().toLowerCase();
      [['bug-' + box, id === first], ['filter-' + box, false]].forEach(function (to) {
        var o = el('option', '', window.i18n.has('bugs.' + kind + '_' + id) ? word(kind, id) : entry);
        o.value = id;
        o.selected = to[1];
        $(to[0]).appendChild(o);
      });
    });
  }
  fetch('/data/bugs/taxonomy.json').then(function (r) { return r.json(); }).then(function (t) {
    fill('sev', 'severity', t.severities, 'medium');
    fill('cat', 'category', t.categories, 'other');
  }).catch(function (e) { console.error('Could not read data/bugs/taxonomy.json:', e); });

  var version = window.__HOS_WEB_VERSION || '';
  $('bug-version').textContent = T('version', { version: version });

  // ── Sending a report ──
  function said(words, wrong) {
    $('form-status').textContent = words;
    $('form-status').style.color = wrong ? 'var(--danger)' : '';
  }
  /** Who is sending: this device's key and name when Chat has been opened here, else nothing. */
  function me() {
    var name = '';
    try { name = (localStorage.getItem('humanity_name') || '').trim(); } catch (e) { /* storage off: no name */ }
    if (typeof window.getPqIdentity !== 'function') return Promise.resolve({ key: '', name: name });
    return window.getPqIdentity().then(function (id) { return { key: id ? id.dilithiumPublicHex : '', name: name }; }, function () { return { key: '', name: name }; });
  }
  $('bug-form').addEventListener('submit', function (e) {
    e.preventDefault();
    var title = $('bug-title').value.trim(), description = $('bug-description').value.trim();
    if (!title) { said(T('title_required'), true); $('bug-title').focus(); return; }
    if (!description) { said(T('description_required'), true); $('bug-description').focus(); return; }
    $('btn-submit').disabled = true;
    said(T('sending_to_server'));
    // A report is public: one holding this person's recovery phrase is not sent. With no phrase on
    // this device there is none to find (null), and a first-time visitor can still report.
    var guard = typeof window.pqRecoveryPhraseIn === 'function' ? window.pqRecoveryPhraseIn([title, description]) : Promise.resolve(null);
    guard.then(function (held) {
      if (held) throw new Error(window.i18n.t('chat.warnings.guard_line'));
      return me();
    }).then(function (who) {
      return fetch('/api/bugs', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          title: title, description: description, severity: $('bug-severity').value, category: $('bug-category').value,
          reporter_key: who.key, reporter_name: who.name, page_url: location.href, version: version,
          browser_info: navigator.userAgent + ' | ' + window.innerWidth + 'x' + window.innerHeight
        })
      });
    }).then(function (r) {
      return r.text().then(function (t) {
        if (!r.ok) throw new Error(T('submit_failed_code', { code: r.status, message: t }));
        said(T('saved', { id: JSON.parse(t).id }));
        $('bug-title').value = $('bug-description').value = ''; // only once the server has it
        load();
      });
    }).catch(function (err) { said(err.message, true); }).then(function () { $('btn-submit').disabled = false; });
  });

  // ── What this server holds ──
  //
  // The list everyone gets is what was reported, never who sent it or from where (BUG-280,
  // 2026-11-07). An admin or a moderator presses "Show who sent each report": the page signs
  // 'bug_details' (getPqSignedAuth, as a vote does) and asks POST /api/bugs/details, a POST because
  // a key and a signature in an address would pass nginx's 8 KB limit on a request line. From then
  // on this page load keeps asking that way, until it is refused.
  var details = false;
  function notice(words) {
    $('bug-said').textContent = words || '';
    $('bug-said').hidden = !words;
  }
  function answer(r) {
    if (r.ok) return r.json();
    return r.text().then(function (t) { throw new Error(t || 'HTTP ' + r.status); });
  }
  function ask(want) {
    if (!details) return fetch('/api/bugs?' + new URLSearchParams(want)).then(answer);
    return window.getPqSignedAuth('bug_details').then(function (auth) {
      if (!auth) throw new Error(T('details_no_identity'));
      return fetch('/api/bugs/details', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(Object.assign({}, want, { limit: 100, key: auth.key, timestamp: auth.timestamp, sig: auth.sig }))
      });
    }).then(function (r) {
      if (r.status === 403) throw new Error(T('details_staff_only'));
      return answer(r);
    });
  }
  function load() {
    var want = { limit: '100' }, asked = details, list = $('bug-list');
    ['status', 'severity', 'category'].forEach(function (k) { if ($('filter-' + k).value) want[k] = $('filter-' + k).value; });
    if (!list.children.length) list.appendChild(el('p', 'bug-small', T('loading')));
    return ask(want).then(function (d) {
      var narrowed = Object.keys(want).length > 1;
      list.textContent = '';
      (d.bugs || []).forEach(function (b) { list.appendChild(card(b)); });
      if (!list.children.length) list.appendChild(el('p', 'bug-small', T(narrowed ? 'none_match' : 'none_yet')));
    }, function (e) {
      if (asked) { // refused, or no identity here: say why, and back to the list everyone gets
        details = false;
        notice(e.message);
        return load();
      }
      list.textContent = '';
      list.appendChild(el('p', 'hos-alert danger', T('load_failed', { error: e.message })));
    });
  }
  function badge(kind, value) {
    var tones = { critical: 'danger', medium: 'warning', open: 'warning', in_progress: 'info', fixed: 'success' };
    return el('span', 'hos-badge ' + (tones[value] || String(value).replace(/[^\w-]/g, '')), word(kind, value));
  }
  function card(b) {
    var box = el('div', 'hos-card bug-card'), head = el('div', 'bug-line'), meta = el('p', 'bug-small'), foot = el('div', 'bug-line');
    head.appendChild(el('span', 'bug-title', b.title));
    head.appendChild(badge('sev', b.severity));
    head.appendChild(badge('status', b.status || 'open'));
    box.appendChild(head);
    var drawMeta = function () {
      meta.textContent = [word('cat', b.category), b.version ? 'v' + b.version.replace(/^v/, '') : '', b.reporter_name || '', ago(b.created_at),
        b.votes > 0 ? window.i18n.tn('bugs.votes', b.votes) : ''].filter(Boolean).join(' | ');
    };
    drawMeta();
    box.appendChild(meta);
    if (b.description) box.appendChild(el('p', 'bug-words', b.description));
    if (b.browser_info || b.page_url) box.appendChild(el('p', 'bug-small', T('sent_by', { name: b.reporter_name || '?', browser: b.browser_info || '?', page: b.page_url || '?' })));
    var vote = el('button', 'hos-button secondary sm', T('vote'));
    vote.type = 'button';
    vote.setAttribute('aria-label', window.i18n.t('common.label_value', { label: T('vote_label'), value: b.title }));
    window.i18n.hint(vote, 'bugs.vote_hint');
    vote.addEventListener('click', function () {
      vote.disabled = true;
      castVote(b.id).then(function (d) {
        b.votes = d.votes;
        drawMeta();
        vote.textContent = T('voted'); // counted now or before: either way this person's vote is in
        notice('');
      }, function (e) { vote.disabled = false; notice(e.message); });
    });
    foot.appendChild(vote);
    box.appendChild(foot);
    return box;
  }

  // POST /api/bugs/{id}/vote takes { voter_key, timestamp, sig }: a signature by voter_key over
  // "bug_vote\n<bug>" (src/relay/signed_request.rs), which getPqSignedAuth (web/shared/pq-relay-auth.js,
  // with /chat/pq.js) builds from the key Chat keeps on this device; null when there is none.
  function castVote(id) {
    return window.getPqSignedAuth('bug_vote\n' + id).then(function (auth) {
      if (!auth) throw new Error(T('no_identity'));
      return fetch('/api/bugs/' + id + '/vote', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ voter_key: auth.key, timestamp: auth.timestamp, sig: auth.sig })
      }).then(answer).catch(function (e) { throw new Error(T('vote_failed', { error: e.message })); });
    });
  }

  function ago(ms) {
    var m = Math.floor((Date.now() - ms) / 60000);
    if (m < 1) return T('just_now');
    if (m < 60) return T('minutes_ago', { n: m });
    if (m < 1440) return T('hours_ago', { n: Math.floor(m / 60) });
    if (m < 43200) return T('days_ago', { n: Math.floor(m / 1440) });
    return T('months_ago', { n: Math.floor(m / 43200) });
  }

  ['status', 'severity', 'category'].forEach(function (k) { $('filter-' + k).addEventListener('change', load); });
  $('btn-refresh').addEventListener('click', load);
  $('btn-details').addEventListener('click', function () { notice(''); details = true; load(); });
  load();
})();
