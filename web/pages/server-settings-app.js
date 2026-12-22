/**
 * HumanityOS Server settings (the website's page, named Admin until 2026-12-11)
 * Requires admin role, authenticates via Dilithium3 signature (was Ed25519
 * pre-v0.266.0; the relay's identity-keyed endpoints all verify Dilithium
 * now, so an Ed25519 sig here silently fails). Inc5c-tail (v0.277.2).
 *
 * Requires `/chat/pq.js` and `/shared/pq-relay-auth.js` to be loaded
 * before this script, they install the `window.getPqSignedAuth` and
 * `window.pqDeriveIdentity` globals we delegate to.
 */
(function() {
  'use strict';

  const authGate = document.getElementById('auth-gate');
  const dashboard = document.getElementById('dashboard');
  const authStatus = document.getElementById('auth-status');

  // ── Identity helpers ──

  // Thin wrapper around the shared Dilithium-signed-auth helper so call
  // sites read the same as the pre-cutover code. Returns null when
  // there's no plaintext identity backup in localStorage (wrapped-only
  // users have to use the chat client; standalone pages cannot re-derive
  // the seed without re-prompting for the vault passphrase, which is a
  // separate scope).
  async function getSignedAuth(purpose) {
    if (typeof window.getPqSignedAuth !== 'function') {
      console.warn('Admin auth: pq-relay-auth.js not loaded');
      return null;
    }
    return await window.getPqSignedAuth(purpose);
  }

  // ── Formatting helpers ──

  function formatBytes(bytes) {
    if (bytes < 1024) return bytes + ' B';
    if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + ' KB';
    if (bytes < 1024 * 1024 * 1024) return (bytes / (1024 * 1024)).toFixed(1) + ' MB';
    return (bytes / (1024 * 1024 * 1024)).toFixed(2) + ' GB';
  }

  function formatUptime(seconds) {
    const d = Math.floor(seconds / 86400);
    const h = Math.floor((seconds % 86400) / 3600);
    const m = Math.floor((seconds % 3600) / 60);
    if (d > 0) return i18n.t('server_settings.web.uptime_days', { d: d, h: h });
    if (h > 0) return i18n.t('server_settings.page.uptime_hours', { h: h, m: m });
    return i18n.t('tasks.time_minutes', { n: m });
  }

  function formatNumber(n) {
    if (n >= 1000000) return (n / 1000000).toFixed(1) + 'M';
    if (n >= 1000) return (n / 1000).toFixed(1) + 'K';
    return String(n);
  }

  // The server's own roles by key; a role a server made itself shows as the server wrote it.
  const ROLE_WORDS = {
    admin: 'server_settings.page.prefill_admin', mod: 'server_settings.page.prefill_mod', verified: 'server_settings.page.prefill_verified',
    member: 'server_settings.web.role_member', donor: 'server_settings.web.role_donor', owner: 'server_settings.web.role_owner',
  };
  /** A word of the server's by key where `keys` has it, else as the server sent it. */
  const wordOf = (keys, id) => (keys[id] ? i18n.t(keys[id]) : id);

  function roleBadge(role) {
    const cls = role === 'admin' ? 'badge-admin'
      : role === 'mod' ? 'badge-mod'
      : role === 'verified' ? 'badge-verified'
      : 'badge-member';
    return `<span class="badge ${cls}">${escapeHtml(wordOf(ROLE_WORDS, role || 'member'))}</span>`;
  }

  function escapeHtml(str) {
    const el = document.createElement('span');
    el.textContent = str || '';
    return el.innerHTML.replace(/"/g, '&quot;').replace(/'/g, '&#39;');
  }

  // ── Fetch admin stats ──

  async function fetchStats() {
    const auth = await getSignedAuth('admin_stats');
    if (!auth) {
      showAuthGate(i18n.t('server_settings.web.auth_no_identity'));
      return null;
    }

    // POST, not a query string: the Dilithium key + signature are ~10KB together,
    // which as URL params exceeded nginx's default header buffer and returned
    // HTTP 414 URI Too Long. The relay accepts the same signed auth in the body.
    try {
      const res = await fetch('/api/admin/stats', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          key: auth.key,
          timestamp: auth.timestamp,
          sig: auth.sig,
        }),
      });
      if (res.status === 403) {
        showAuthGate(i18n.t('server_settings.web.auth_not_admin'));
        return null;
      }
      if (res.status === 401) {
        showAuthGate(i18n.t('server_settings.web.auth_failed'));
        return null;
      }
      if (!res.ok) {
        const text = await res.text();
        console.error('Admin stats error:', text);
        showAuthGate(i18n.t('server_settings.web.auth_stats_failed', { error: text }));
        return null;
      }
      return await res.json();
    } catch (e) {
      console.error('Admin stats fetch error:', e);
      showAuthGate(i18n.t('server_settings.web.auth_network'));
      return null;
    }
  }

  function showAuthGate(msg) {
    authGate.style.display = '';
    dashboard.style.display = 'none';
    authStatus.textContent = msg;
  }

  // ── Render dashboard ──

  function renderDashboard(data) {
    authGate.style.display = 'none';
    dashboard.style.display = '';

    // Overview cards
    document.getElementById('stat-users').textContent = formatNumber(data.user_count);
    document.getElementById('stat-online').textContent = data.online_count;
    document.getElementById('stat-messages-24h').textContent = formatNumber(data.message_count_24h);
    document.getElementById('stat-messages-total').textContent = i18n.t('server_settings.web.messages_total', { n: formatNumber(data.total_messages) });
    document.getElementById('stat-storage').textContent = formatBytes(data.db_size_bytes + (data.upload_size_bytes || 0));
    document.getElementById('stat-storage-detail').textContent =
      i18n.t('server_settings.web.storage_detail', { db: formatBytes(data.db_size_bytes), uploads: formatBytes(data.upload_size_bytes || 0) });
    document.getElementById('stat-uptime').textContent = formatUptime(data.uptime_seconds);

    // Game world
    document.getElementById('stat-game').textContent = i18n.tn('server_settings.web.game_players', data.game_players);
    const world = { entities: data.game_entities, time: (data.game_time || 0).toFixed(0), scale: data.game_time_scale };
    document.getElementById('stat-game-detail').textContent = data.game_time_scale
      ? i18n.t('server_settings.web.game_detail_clock', world)
      : i18n.t('server_settings.web.game_detail', world);

    // Activity chart (24 bars, one per hour)
    renderActivityChart(data.hourly_messages || []);

    // Top channels
    renderTopChannels(data.top_channels || []);

    // Recent joins
    renderRecentJoins(data.recent_joins || []);

    // Federation, alert channels, every admin action and the log: server-settings-console.js,
    // started once, the first time the dashboard is shown.
    if (!consoleStarted && typeof window.hosAdminConsoleStart === 'function') {
      consoleStarted = true;
      window.hosAdminConsoleStart();
    }

    // System health (in-app-ops first slice)
    renderSystem(data.system || null, data.continuous_backup || null);
  }

  // The watchdog's states (src/relay/api.rs `watchdog_state`) by key.
  const WATCHDOG_WORDS = {
    up: 'server_settings.web.watchdog_up', suspect: 'server_settings.web.watchdog_suspect', healing: 'server_settings.web.watchdog_healing',
    'down-critical': 'server_settings.web.watchdog_down', unknown: 'server_settings.page.health_unknown',
  };

  // Render the System Health panel from the admin-stats `system` object.
  // Replaces the operator's SSH for disk / version / watchdog / backup.
  function renderSystem(sys, cb) {
    const el = document.getElementById('system-health');
    if (!el) return;
    if (!sys) { el.innerHTML = '<p style="color:#666">' + escapeHtml(i18n.t('server_settings.web.system_none')) + '</p>'; return; }
    const rows = [];
    rows.push([i18n.t('server_settings.web.relay_version'), sys.version || '?']);
    // Watchdog state with a color cue.
    const wd = sys.watchdog_state || 'unknown';
    const wdColor = wd === 'up' ? '#2ecc71' : (wd === 'unknown' ? '#888' : '#e67e22');
    rows.push([i18n.t('server_settings.web.watchdog'), '<span style="color:' + wdColor + '">' + escapeHtml(wordOf(WATCHDOG_WORDS, wd)) + '</span>']);
    // Disk.
    if (sys.disk) {
      const d = sys.disk;
      const pct = d.used_pct != null ? d.used_pct : '?';
      const pctColor = pct >= 90 ? '#e74c3c' : (pct >= 80 ? '#e67e22' : '#2ecc71');
      rows.push([i18n.t('server_settings.web.disk'), '<span style="color:' + pctColor + '">' + escapeHtml(i18n.t('server_settings.web.disk_used', { pct: pct })) + '</span> ' +
        escapeHtml(i18n.t('server_settings.web.disk_detail', { used: formatBytes(d.used_bytes), total: formatBytes(d.total_bytes), free: formatBytes(d.avail_bytes) }))]);
    } else {
      rows.push([i18n.t('server_settings.web.disk'), '<span style="color:#888">' + escapeHtml(i18n.t('server_settings.web.disk_unavailable')) + '</span>']);
    }
    // Backup freshness.
    if (sys.backup) {
      const b = sys.backup;
      const ageMin = Math.floor((b.newest_age_secs || 0) / 60);
      const ageStr = ageMin < 60 ? i18n.t('notes.minutes_ago', { n: ageMin }) : i18n.t('notes.hours_ago', { n: Math.floor(ageMin / 60) });
      // Backups run every 30 min; flag if the newest is much older.
      const stale = (b.newest_age_secs || 0) > 3600;
      const ageColor = stale ? '#e67e22' : '#2ecc71';
      rows.push([i18n.t('server_settings.web.newest_backup'), '<span style="color:' + ageColor + '">' + escapeHtml(ageStr) + '</span> ' +
        escapeHtml(i18n.t('server_settings.web.newest_backup_detail', { size: formatBytes(b.newest_size_bytes), n: b.count }))]);
    } else {
      rows.push([i18n.t('server_settings.page.backups_title'), '<span style="color:#e67e22">' + escapeHtml(i18n.t('server_settings.web.backups_none_found')) + '</span>']);
    }
    // Continuous backup (2026-10-22): its state in one row; the Backups panel below has the rest.
    if (cb && cb.state && cb.state !== 'off') {
      const good = cb.state === 'up_to_date' || cb.state === 'catching_up';
      rows.push([i18n.t('server_settings.continuous_backup.title'), '<span style="color:' + (good ? 'var(--success)' : 'var(--danger)') + '">' + escapeHtml(cb.words || cb.state) + '</span>']);
    } else if (cb) {
      rows.push([i18n.t('server_settings.continuous_backup.title'), '<span style="color:var(--text-muted)">' + escapeHtml(i18n.t('server_settings.web.continuous_off')) + '</span>']);
    }
    el.innerHTML = '<table style="width:100%;border-collapse:collapse">' +
      rows.map(r => '<tr><td style="padding:4px 12px 4px 0;color:#888;white-space:nowrap">' +
        escapeHtml(r[0]) + '</td><td style="padding:4px 0">' + r[1] + '</td></tr>').join('') +
      '</table>';
  }

  function renderActivityChart(hourlyData) {
    const chart = document.getElementById('activity-chart');
    chart.innerHTML = '';

    // Build 24-hour buckets
    const buckets = new Array(24).fill(0);
    for (const entry of hourlyData) {
      const h = Math.floor(entry.hour);
      if (h >= 0 && h < 24) {
        buckets[h] = entry.count;
      }
    }

    const max = Math.max(1, ...buckets);
    for (let i = 0; i < 24; i++) {
      const bar = document.createElement('div');
      bar.className = 'chart-bar';
      const pct = (buckets[i] / max) * 100;
      bar.style.height = Math.max(2, pct) + '%';
      bar.setAttribute('data-count', i18n.tn('server_settings.web.chart_messages', buckets[i]));
      chart.appendChild(bar);
    }
  }

  function renderTopChannels(channels) {
    const tbody = document.getElementById('top-channels');
    if (!channels.length) {
      tbody.innerHTML = '<tr><td colspan="2" style="color:#666">' + escapeHtml(i18n.t('server_settings.web.no_data')) + '</td></tr>';
      return;
    }
    tbody.innerHTML = channels.map(ch =>
      `<tr><td>#${escapeHtml(ch.channel)}</td><td>${formatNumber(ch.count)}</td></tr>`
    ).join('');
  }

  function renderRecentJoins(joins) {
    const tbody = document.getElementById('recent-joins');
    if (!joins.length) {
      tbody.innerHTML = '<tr><td colspan="3" style="color:#666">' + escapeHtml(i18n.t('server_settings.web.no_data')) + '</td></tr>';
      return;
    }
    tbody.innerHTML = joins.map(j =>
      `<tr><td>${escapeHtml(j.name || i18n.t('market.anonymous'))}</td><td>${roleBadge(j.role)}</td><td style="color:#888;font-size:0.75rem">${escapeHtml(j.joined_at)}</td></tr>`
    ).join('');
  }

  // ── Federation, alert channels, every admin action, the admin log ──
  //
  // Moved to /pages/server-settings-console.js (2026-10-22), rebuilt on the server's
  // action registry (POST /api/admin/actions/run). It starts once this page
  // has shown the dashboard, so a visitor who is not an admin is never asked
  // to sign twice.

  // ── Init ──

  let consoleStarted = false;

  async function init() {
    const data = await fetchStats();
    if (data) {
      renderDashboard(data);
    }

    // Auto-refresh every 30 seconds
    setInterval(async () => {
      const fresh = await fetchStats();
      if (fresh) renderDashboard(fresh);
    }, 30000);
  }

  // Wait for DOM
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
