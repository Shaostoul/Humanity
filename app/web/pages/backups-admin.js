// ── backups-admin.js ──────────────────────────────────────────────────────
// The Server settings page's Backups panel (2026-10-22): the web mirror of the desktop
// app's Server Settings > ADMIN > Backups (src/gui/pages/server_settings/
// continuous_backup.rs). Both talk to the relay's one endpoint,
// POST /api/admin/backups (src/relay/backup_stream/api.rs), so they show and do
// the same things:
//
// - the copies in the server's backups folder, and Back up now (a sealed copy
//   there, and a fresh full copy to the continuous backup's destination);
// - continuous backup: where the copies go, how far behind, what the
//   destination can restore (from when to when), its size, the history kept,
//   the backup key's fingerprint, and the Restore drill (the server restores
//   from the destination into a scratch file and compares it with the live
//   database, which it only reads);
// - the destination editor: a folder, an S3-compatible bucket, or another
//   HumanityOS server, tested before it is saved. A secret left empty keeps the
//   saved one; the server never sends a secret back;
// - which other servers may keep their backups here, with the space each gets.
//
// Every request is signed with the admin's identity (getPqSignedAuth, from
// /shared/pq-relay-auth.js) over `admin_backups\n<action>\n<SHA-256 hex of the
// params text>`, so a signature for one request cannot carry other settings.
// The params go in the JSON body, never in the address.
// The words are the desktop panel's, by key (server_settings.continuous_backup, server_settings.page.backup*).
(function (root) {
  'use strict';

  const T = function (key, vars) { return root.i18n.t('server_settings.continuous_backup.' + key, vars); };

  function hex(buf) {
    return Array.from(new Uint8Array(buf)).map(function (b) { return b.toString(16).padStart(2, '0'); }).join('');
  }

  /** SHA-256 of a text, hex. */
  async function sha256Hex(text) {
    const subtle = (root.crypto && root.crypto.subtle) || (typeof require === 'function' ? require('crypto').webcrypto.subtle : null);
    return hex(await subtle.digest('SHA-256', new TextEncoder().encode(text)));
  }

  /** The words the admin signs for one request (the relay's `api::purpose`). */
  async function purpose(action, params) {
    return 'admin_backups\n' + action + '\n' + (await sha256Hex(params || ''));
  }

  /** The destination as the form holds it, in the relay's shape (null when Off). */
  function destinationFromForm(f) {
    switch (f.kind) {
      case 'folder':
        return { kind: 'folder', path: (f.path || '').trim() };
      case 's3':
        return {
          kind: 's3',
          endpoint: (f.endpoint || '').trim(),
          region: (f.region || '').trim(),
          bucket: (f.bucket || '').trim(),
          prefix: (f.prefix || '').trim(),
          access_key_id: (f.access_key_id || '').trim(),
          secret_access_key: f.secret_access_key || '',
          path_style: f.path_style !== false,
        };
      case 'server':
        return { kind: 'server', url: (f.url || '').trim() };
      default:
        return null;
    }
  }

  /** The settings text a Save sends; null and a reason when a number is not a whole number. */
  function settingsParams(f) {
    const n = function (v) { return /^\s*\d+\s*$/.test(String(v)) ? parseInt(v, 10) : null; };
    const r = n(f.retention_hours), s = n(f.snapshot_every_hours), a = n(f.alert_after_minutes);
    if (r === null || s === null || a === null) return { error: T('numbers_needed') };
    return {
      params: JSON.stringify({
        enabled: f.kind !== 'off',
        // Off sends no destination: the relay keeps the saved one for next time.
        destination: destinationFromForm(f),
        retention_hours: r,
        snapshot_every_hours: s,
        alert_after_minutes: a,
      }),
    };
  }

  function utc(ms) {
    if (!ms) return T('never');
    return new Date(ms).toISOString().replace('T', ' ').replace(/\.\d+Z$/, ' UTC');
  }

  function ago(now, then) {
    if (!then) return T('never');
    const s = Math.max(0, Math.floor((now - then) / 1000));
    if (s < 90) return T('ago_seconds', { n: s });
    if (s < 90 * 60) return T('ago_minutes', { n: Math.floor(s / 60) });
    if (s < 48 * 3600) return T('ago_hours', { n: Math.floor(s / 3600) });
    return root.i18n.tn('server_settings.continuous_backup.ago_days', Math.floor(s / 86400));
  }

  /** How far behind, as the relay words it: seconds under two minutes, then minutes, then hours. */
  function lagWords(s) {
    if (!s) return T('behind_nothing');
    if (s < 120) return T('behind_seconds', { n: s });
    if (s < 7200) return T('behind_minutes', { n: Math.floor(s / 60) });
    return T('behind_hours', { n: Math.floor(s / 3600) });
  }

  function bytes(n) {
    n = n || 0;
    if (n >= 1073741824) return (n / 1073741824).toFixed(1) + ' GB';
    if (n >= 1048576) return (n / 1048576).toFixed(1) + ' MB';
    if (n >= 1024) return Math.round(n / 1024) + ' KB';
    return root.i18n.tn('files.api.size_bytes', n);
  }

  // Each state's word, by key, and its tone.
  const STATES = {
    up_to_date: ['state_up_to_date', 'ok'],
    catching_up: ['state_sending', 'info'],
    starting: ['state_starting', 'info'],
    failing: ['state_failing', 'warn'],
    behind: ['state_behind', 'err'],
    refused: ['state_refused', 'err'],
    off: ['state_off', 'muted'],
  };

  /** What the panel shows for a status: whether it is off, the label, its tone and the detail rows. */
  function describe(status, now) {
    const st = (status && status.stream) || {};
    const word = STATES[st.state] ? st.state : 'off';
    const rows = [];
    if (word !== 'off') {
      const dest = status.config && status.config.destination;
      const n = function (k) { return st[k] || 0; };
      rows.push([T('row_where'), dest && dest.summary ? dest.summary : T('nowhere_yet')]);
      rows.push([T('row_newest'), st.restorable_to_ms ? root.i18n.t('common.aside', { words: utc(st.restorable_to_ms), aside: ago(now, st.restorable_to_ms) }) : T('none_yet')]);
      rows.push([T('row_behind'), lagWords(st.lag_secs)]);
      rows.push([T('row_can_restore'), st.restorable_from_ms ? T('can_restore_value', { from: utc(st.restorable_from_ms), to: utc(st.restorable_to_ms) }) : T('not_yet')]);
      rows.push([T('row_destination'), T('dest_value', { size: bytes(st.dest_bytes), objects: n('dest_objects'), copies: n('snapshots') })]);
      rows.push([T('row_waiting'), T('pending_value', { parts: n('pending_objects'), size: bytes(st.pending_bytes) })]);
      rows.push([T('row_history'), T('history_value', { hours: n('retention_hours'), every: n('snapshot_every_hours'), alert: n('alert_after_minutes') })]);
      rows.push([T('row_last_copy'), ago(now, st.last_copy_ms)]);
      rows.push([T('row_backup_key'), st.key_fingerprint || '']);
      if (st.last_alert) rows.push([T('row_last_alert'), root.i18n.t('common.aside', { words: st.last_alert, aside: ago(now, st.last_alert_ms) })]);
    }
    return { state: word, label: T(STATES[word][0]), tone: STATES[word][1], words: st.words || '', rows: rows };
  }

  const api = { sha256Hex, purpose, destinationFromForm, settingsParams, describe, utc, ago, bytes };
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = api;
    return;
  }
  root.HosBackupsAdmin = api;

  // ── The page ──────────────────────────────────────────────────────────────

  let last = null;
  let busy = false;
  let timer = null;
  let editorLoaded = false;
  /** The server whose Stop is asking what to do with its copies, kept while the panel refreshes. */
  let stopping = null;

  function $(id) { return document.getElementById(id); }

  /** An element with a class and words. Everything from the server goes in as text, never as markup. */
  function el(tag, cls, words) {
    const n = document.createElement(tag);
    if (cls) n.className = cls;
    if (words != null) n.textContent = words;
    return n;
  }

  /** A shared button: its words and hint by key, what it does. */
  function button(kind, key, hint, run) {
    const b = el('button', 'hos-button ' + kind, root.i18n.t(key));
    b.type = 'button';
    root.i18n.hint(b, hint);
    b.addEventListener('click', run);
    return b;
  }

  function say(msg, ok) {
    const line = $('bk-message');
    if (!line) return;
    line.textContent = msg || '';
    line.className = 'srv-status' + (msg ? (ok ? ' ok' : ' err') : '');
  }

  async function call(action, params, working) {
    if (typeof root.getPqSignedAuth !== 'function') {
      say(root.i18n.t('server_admin_page.no_signing'), false);
      return null;
    }
    params = params || '';
    const auth = await root.getPqSignedAuth(await purpose(action, params));
    if (!auth) {
      say(root.i18n.t('server_admin_page.gate_no_identity'), false);
      return null;
    }
    busy = true;
    setButtons();
    if (working) say(working, true);
    try {
      const res = await fetch('/api/admin/backups', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ key: auth.key, timestamp: auth.timestamp, sig: auth.sig, action: action, params: params }),
      });
      let data = null;
      try { data = await res.json(); } catch (e) { data = null; }
      if (!data) {
        say(res.status === 404 ? T('no_update') : T('answered_http', { code: res.status }), false);
        return null;
      }
      if (data.status) render(data.status);
      if (data.message) say(data.message, !!data.ok);
      else if (working) say('', true);
      return data;
    } catch (e) {
      say(T('unreachable', { error: e && e.message ? e.message : e }), false);
      return null;
    } finally {
      busy = false;
      setButtons();
    }
  }

  function setButtons() {
    document.querySelectorAll('#backups-panel button').forEach(function (b) { b.disabled = busy; });
  }

  function form() {
    const kind = (document.querySelector('input[name="bk-kind"]:checked') || {}).value || 'off';
    return {
      kind: kind,
      path: $('bk-path').value,
      endpoint: $('bk-endpoint').value,
      region: $('bk-region').value,
      bucket: $('bk-bucket').value,
      prefix: $('bk-prefix').value,
      access_key_id: $('bk-keyid').value,
      secret_access_key: $('bk-secret').value,
      path_style: $('bk-pathstyle').checked,
      url: $('bk-url').value,
      retention_hours: $('bk-retention').value,
      snapshot_every_hours: $('bk-snapshot').value,
      alert_after_minutes: $('bk-alert').value,
    };
  }

  function showKind() {
    const kind = form().kind;
    ['folder', 's3', 'server', 'off'].forEach(function (k) { $('bk-fields-' + k).hidden = k !== kind; });
    $('bk-test').hidden = kind === 'off';
  }

  function loadEditor(status) {
    const c = status.config || {};
    const d = c.destination || {};
    const kind = c.enabled && d.kind ? d.kind : 'off';
    const radio = document.querySelector('input[name="bk-kind"][value="' + kind + '"]');
    if (radio) radio.checked = true;
    if (d.kind === 'folder') $('bk-path').value = d.path || '';
    if (d.kind === 's3') {
      $('bk-endpoint').value = d.endpoint || '';
      $('bk-region').value = d.region || 'us-east-1';
      $('bk-bucket').value = d.bucket || '';
      $('bk-prefix').value = d.prefix || '';
      $('bk-pathstyle').checked = d.path_style !== false;
      $('bk-keyid').placeholder = d.access_key_hint ? T('key_id_saved', { hint: d.access_key_hint }) : T('key_id_placeholder');
      $('bk-secret').placeholder = d.secret_set ? T('secret_saved') : T('secret_placeholder');
    }
    if (d.kind === 'server') $('bk-url').value = d.url || '';
    if (c.retention_hours) $('bk-retention').value = c.retention_hours;
    if (c.snapshot_every_hours) $('bk-snapshot').value = c.snapshot_every_hours;
    if (c.alert_after_minutes) $('bk-alert').value = c.alert_after_minutes;
    showKind();
    editorLoaded = true;
  }

  function render(status) {
    last = status;
    const now = Date.now();
    const d = describe(status, now);
    const state = $('bk-state');
    state.textContent = '';
    state.append(el('span', 'srv-dot ' + d.tone), el('span', d.tone, d.label), el('span', 'srv-small', d.words));
    const rows = $('bk-rows');
    rows.textContent = '';
    d.rows.forEach(function (r) { rows.append(el('dt', '', r[0]), el('dd', '', r[1])); });
    const on = d.state !== 'off';
    $('bk-key-note').hidden = !on;
    const drill = (status.stream && status.stream.drill) || {};
    const line = $('bk-drill');
    line.textContent = drill.words ? T('drill_line', { words: drill.words }) : '';
    line.className = 'srv-status' + (drill.ok === true ? ' ok' : drill.ok === false ? ' err' : '');
    $('bk-drill-btn').hidden = !on;
    // The backups folder.
    const local = status.local_backups || [];
    const note = $('bk-local-note'), kept = String(status.manual_kept || 10);
    if (note.dataset.kept !== kept) { // once: its glossary words keep their cards while the panel refreshes
      root.i18n.fill(note, 'server_admin_page.backups_intro', { kept: kept });
      note.dataset.kept = kept;
      if (root.glossary) root.glossary.rescan();
    }
    $('bk-local-count').textContent = root.i18n.tn('server_settings.page.backups_count', local.length);
    const files = $('bk-local');
    files.textContent = '';
    if (!local.length) files.append(el('li', 'srv-small', root.i18n.t('server_settings.page.backups_none')));
    local.forEach(function (b) {
      const li = el('li', 'srv-row');
      li.append(el('span', '', b.file), el('span', 'srv-small', bytes(b.size_bytes)), el('span', 'srv-small', ago(now, b.modified_epoch * 1000)));
      files.append(li);
    });
    // Whose backups this server keeps.
    const key = status.sending_key || '';
    $('bk-sending-row').hidden = !key;
    $('bk-sending').textContent = key ? T('sending_key_shown', { start: key.slice(0, 16), end: key.slice(-16), n: key.length }) : '';
    const senders = (status.host && status.host.senders) || [];
    const list = $('bk-senders');
    list.textContent = '';
    if (!senders.length) list.append(el('p', 'srv-small', T('host_none')));
    senders.forEach(function (s) { list.append(senderRow(s)); });
    if (!editorLoaded) loadEditor(status);
    setButtons();
    schedule();
  }

  /** A server whose backups are kept here. Stop asks what to do with the copies it already sent. */
  function senderRow(s) {
    const row = el('div', 'srv-row');
    const remove = function (del) { call('host_remove', JSON.stringify({ fingerprint: s.fingerprint, delete_copies: del }), T('removing')); stopping = null; };
    const ask = function (yes) { stopping = yes ? s.fingerprint : null; draw(); };
    const draw = function () {
      row.textContent = '';
      row.append(el('span', '', s.label), el('span', 'srv-small', T('host_used', { used: bytes(s.used_bytes), quota: bytes(s.quota_bytes), objects: s.objects })));
      if (stopping !== s.fingerprint) {
        row.append(button('secondary', 'server_settings.continuous_backup.host_stop', 'server_settings.continuous_backup.host_stop_hint', function () { ask(true); row.lastElementChild.focus(); }));
        return;
      }
      row.append(
        button('secondary', 'server_settings.continuous_backup.host_keep', 'server_settings.continuous_backup.host_keep_hint', function () { remove(false); }),
        button('danger', 'server_settings.continuous_backup.host_delete', 'server_settings.continuous_backup.host_delete_hint', function () { remove(true); }),
        button('ghost', 'common.cancel', 'server_settings.continuous_backup.cancel_hint', function () { ask(false); })
      );
    };
    draw();
    return row;
  }

  function schedule() {
    if (timer) clearTimeout(timer);
    const drilling = last && last.stream && last.stream.drill && last.stream.drill.running;
    timer = setTimeout(function () {
      if (document.visibilityState === 'visible' && !busy) call('status', '', '');
      else schedule();
    }, drilling ? 2000 : 10000);
  }

  function wire() {
    $('bk-refresh').addEventListener('click', function () { call('status', '', T('refreshing')); });
    $('bk-now').addEventListener('click', function () { call('back_up_now', '', root.i18n.t('server_admin_page.working')); });
    $('bk-drill-btn').addEventListener('click', function () { call('restore_drill', '', T('starting_drill')); });
    document.querySelectorAll('input[name="bk-kind"]').forEach(function (r) { r.addEventListener('change', showKind); });
    $('bk-test').addEventListener('click', function () {
      call('test_destination', JSON.stringify({ destination: destinationFromForm(form()) }), T('testing'));
    });
    $('bk-save').addEventListener('click', function () {
      const p = settingsParams(form());
      if (p.error) { say(p.error, false); return; }
      $('bk-secret').value = '';
      $('bk-keyid').value = '';
      editorLoaded = false;
      call('set_destination', p.params, T('saving'));
    });
    $('bk-copy').addEventListener('click', function () {
      const key = last && last.sending_key;
      if (!key) return;
      navigator.clipboard.writeText(key).then(function () { say(T('copied'), true); }, function (e) { say(String(e), false); });
    });
    $('bk-allow').addEventListener('click', function () {
      const gb = parseFloat($('bk-host-gb').value);
      if (!(gb > 0)) { say(T('gb_needed'), false); return; }
      const params = JSON.stringify({ label: $('bk-host-label').value.trim(), public_key: $('bk-host-key').value.trim(), quota_gb: gb });
      $('bk-host-key').value = '';
      call('host_allow', params, T('adding'));
    });
  }

  function init() {
    if (!$('backups-panel')) return;
    wire();
    showKind();
    call('status', '', '');
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', init);
  else init();
})(typeof window !== 'undefined' ? window : this);
