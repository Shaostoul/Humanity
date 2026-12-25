/**
 * HumanityOS Server settings (the website's page, named Admin until 2026-12-11): the sign-in, and what
 * the server is doing (System health and the last day's activity). The panels under them are
 * server-settings-console.js and backups-admin.js. The words are the desktop app's, by key
 * (src/gui/pages/server_settings.rs), and the page's own under server_admin_page.
 *
 * Admins only: POST /api/admin/stats, signed with this browser's Dilithium3 key (/chat/pq.js and
 * /shared/pq-relay-auth.js, loaded before this script).
 */
(function () {
  'use strict';

  const t = function (key, vars) { return window.i18n.t(key, vars); };
  const byId = function (id) { return document.getElementById(id); };

  /** An element with a class and words. Everything from the server goes in as text, never as markup. */
  function el(tag, cls, words) {
    const n = document.createElement(tag);
    if (cls) n.className = cls;
    if (words != null) n.textContent = words;
    return n;
  }

  // ── Words for numbers ──

  const bytes = function (n) { return window.HosBackupsAdmin.bytes(n); };
  const count = function (n) { return Number(n || 0).toLocaleString(); };

  /** A server's time ("2026-12-21 20:14:03", in UTC) as this browser says dates; anything else as it came. */
  function when(text) {
    const d = new Date(String(text || '').replace(' ', 'T') + 'Z');
    return isNaN(d) ? String(text || '') : d.toLocaleString([], { dateStyle: 'medium', timeStyle: 'short' });
  }

  // ── The numbers, signed for ──

  /** The stats, or null with the reason shown in the gate. */
  async function fetchStats() {
    if (typeof window.getPqSignedAuth !== 'function') return gate(t('server_admin_page.no_signing'));
    const auth = await window.getPqSignedAuth('admin_stats');
    if (!auth) return gate(t('server_admin_page.gate_no_identity'));
    try {
      // POST, not a query string: the key and signature are about 10 KB together, more than nginx takes in an address.
      const res = await fetch('/api/admin/stats', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ key: auth.key, timestamp: auth.timestamp, sig: auth.sig }),
      });
      if (res.status === 403) { offerClaim(); return gate(t('server_admin_page.gate_not_admin')); }
      if (res.status === 401) return gate(t('server_admin_page.gate_refused'));
      if (!res.ok) return gate(t('server_admin_page.gate_failed', { error: (await res.text()) || res.status }));
      return await res.json();
    } catch (e) {
      return gate(t('server_admin_page.gate_failed', { error: e && e.message ? e.message : e }));
    }
  }

  function gate(why) {
    byId('auth-gate').hidden = false;
    byId('dashboard').hidden = true;
    byId('auth-status').textContent = why;
    return null;
  }

  /** Somebody signed in who is no admin: on a server nobody owns yet, it may be theirs to claim. */
  async function offerClaim() {
    const info = await fetch('/api/server-info').then(function (r) { return r.json(); }).catch(function () { return {}; });
    byId('claim-offer').hidden = info.has_owner !== false;
  }

  // ── System health ──

  function renderHealth(data) {
    const sys = data.system || {}, unknown = t('server_settings.page.health_unknown');
    const rows = [];
    const row = function (key, words, tone) { rows.push([t(key), words, tone]); };
    row('server_settings.page.health_build', sys.version || unknown);
    row('server_settings.page.health_uptime', window.HosAdminActions.adminSpan(data.uptime_seconds || 0));
    row('server_settings.page.health_connected', count(data.online_count));
    row('server_admin_page.row_members', count(data.user_count));
    row('server_admin_page.row_day', count(data.message_count_24h));
    row('server_settings.page.health_messages', count(data.total_messages));
    const db = data.db_size_bytes || 0, uploads = data.upload_size_bytes || 0;
    row('server_admin_page.row_space', t('server_admin_page.space_value', { total: bytes(db + uploads), db: bytes(db), uploads: bytes(uploads) }));
    const d = sys.disk;
    const pct = d && d.used_pct != null ? d.used_pct : null;
    row('server_admin_page.row_disk', d ? t('server_admin_page.disk_value', { pct: pct === null ? unknown : pct, free: bytes(d.avail_bytes), total: bytes(d.total_bytes) }) : unknown, pct === null ? '' : pct >= 90 ? 'err' : pct >= 80 ? 'warn' : 'ok');
    const wd = sys.watchdog_state;
    row('server_admin_page.row_watchdog', wd === 'up' ? t('server_admin_page.watchdog_up') : (!wd || wd === 'unknown' ? unknown : wd), wd === 'up' ? 'ok' : (!wd || wd === 'unknown' ? '' : 'warn'));
    const bk = sys.backup, now = Date.now();
    // Backups run every 30 minutes: an hour old is late.
    row('server_admin_page.row_backup', bk ? t('server_admin_page.backup_value', { ago: window.HosBackupsAdmin.ago(now, now - (bk.newest_age_secs || 0) * 1000 - 1), size: bytes(bk.newest_size_bytes), n: bk.count }) : t('server_admin_page.backup_none'), bk && (bk.newest_age_secs || 0) <= 3600 ? 'ok' : 'warn');
    const cb = data.continuous_backup;
    if (cb) {
      const off = !cb.state || cb.state === 'off';
      row('server_settings.continuous_backup.title', off ? t('server_settings.continuous_backup.state_off') : (cb.words || cb.state), off ? '' : (cb.state === 'up_to_date' || cb.state === 'catching_up' ? 'ok' : 'err'));
    }
    const q = data.queue;
    if (q) row('server_admin_page.row_queue', t('server_admin_page.queue_value', { behind: count(q.behind), size: count(q.size), skips: count(q.skips) }), q.skips > 0 ? 'warn' : '');
    row('server_admin_page.row_world', t('server_admin_page.world_value', { players: count(data.game_players), things: count(data.game_entities), scale: data.game_time_scale || 1 }));
    const lost = data.world_unread;
    if (lost) row('server_admin_page.row_world_unread', lost.what === 'left_out' ? t('server_admin_page.world_unread_some', { count: count(lost.count) }) : t(lost.what === 'older_copy' ? 'server_admin_page.world_unread_older' : 'server_admin_page.world_unread_anew'), 'warn');
    const list = byId('system-health');
    list.textContent = '';
    rows.forEach(function (r) { list.append(el('dt', '', r[0]), el('dd', r[2] || '', r[1])); });
  }

  // ── The last day ──

  function renderActivity(hourly) {
    const buckets = new Array(24).fill(0);
    hourly.forEach(function (e) { const h = Math.floor(e.hour); if (h >= 0 && h < 24) buckets[h] = e.count; });
    const most = Math.max(1, ...buckets);
    const chart = byId('activity-chart');
    chart.textContent = '';
    chart.setAttribute('aria-label', t('server_admin_page.activity_label', { n: count(buckets.reduce(function (a, n) { return a + n; }, 0)), most: count(Math.max(...buckets)) }));
    buckets.forEach(function (n) {
      const bar = el('div', 'srv-bar');
      bar.style.height = Math.max(2, (n / most) * 100) + '%';
      bar.setAttribute('data-count', window.i18n.tn('server_admin_page.activity_bar', n));
      chart.append(bar);
    });
  }

  /** A list of name and facts, or the line for an empty one. */
  function renderList(id, items, none, parts) {
    const list = byId(id);
    list.textContent = '';
    if (!items.length) { list.append(el('li', 'srv-small', none)); return; }
    items.forEach(function (it) {
      const li = el('li', 'srv-row');
      parts(it).forEach(function (words, i) { if (words) li.append(el('span', i ? 'srv-small' : '', words)); });
      list.append(li);
    });
  }

  const ROLES = { owner: 'server_settings.page.role_owner', admin: 'server_settings.page.role_admin', mod: 'server_settings.page.role_moderator', moderator: 'server_settings.page.role_moderator', member: 'server_settings.page.role_member' };

  let consoleStarted = false;

  function render(data) {
    byId('auth-gate').hidden = true;
    byId('dashboard').hidden = false;
    renderHealth(data);
    renderActivity(data.hourly_messages || []);
    renderList('top-channels', data.top_channels || [], t('server_admin_page.channels_none'), function (c) { return ['#' + c.channel, window.i18n.tn('server_admin_page.activity_bar', c.count)]; });
    renderList('recent-joins', data.recent_joins || [], t('server_admin_page.joins_none'), function (j) {
      return [j.name || t('server_admin_page.joins_no_name'), ROLES[j.role || 'member'] ? t(ROLES[j.role || 'member']) : j.role, when(j.joined_at)];
    });
    // The panels start once, when the dashboard is first shown, so a visitor who is not an admin is
    // never asked to sign twice.
    if (!consoleStarted && typeof window.hosAdminConsoleStart === 'function') {
      consoleStarted = true;
      window.hosAdminConsoleStart();
      // The server's books, which only its owner writes (a module of its own, loaded only here).
      import('/pages/server-settings-books.js').then(function (books) { return books.start(byId('books-admin'), data.your_role); })
        .catch(function (e) { byId('books-admin').textContent = t('server_admin_page.gate_failed', { error: e && e.message ? e.message : e }); });
    }
  }

  async function load() {
    const data = await fetchStats();
    if (data) render(data);
  }

  function init() {
    byId('health-intro').textContent = t('server_admin_page.health_intro', { server: location.host });
    [24, 12].forEach(function (n) { byId('hours-' + n).textContent = t('server_settings.admin_api.hours_ago', { n: n }); });
    byId('health-refresh').addEventListener('click', load);
    load();
    setInterval(load, 30000);
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', init);
  else init();
})();
