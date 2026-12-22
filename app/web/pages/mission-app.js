/* The Mission page's live numbers (web/pages/mission.html, 2026-12-17): this server's GET
   /api/civilization, drawn as the desktop's Mission page draws them (src/gui/pages/mission.rs
   `tiles` and `activity`): the same eight tiles in the same order, the same activity lines, the same
   words by key (`civilization.*`). Refresh asks again. Until 2026-12-17 these numbers were the
   website's /civilization page (civilization-app.js), which this page took in.

   Built with textContent, so a channel's name from the server can never become markup. Works in the
   browser (it starts itself) and under Node for scripts/tests/mission-web.test.js (module.exports). */
(function (root) {
  'use strict';

  var NODE = typeof module === 'object' && module && module.exports;

  function num(o, a, b) {
    var v = o && o[a] && o[a][b];
    return typeof v === 'number' && isFinite(v) ? v : 0;
  }

  /** The answer read the way the desktop's GuiCivStats::from_relay_json reads it. */
  function read(j) {
    var act = (j && j.activity) || {};
    return {
      total_members: num(j, 'population', 'total_members'),
      online_now: num(j, 'population', 'online_now'),
      new_this_week: num(j, 'population', 'new_this_week'),
      channels: num(j, 'infrastructure', 'channels'),
      voice_channels: num(j, 'infrastructure', 'voice_channels'),
      projects: num(j, 'infrastructure', 'projects'),
      total_messages: num(j, 'infrastructure', 'total_messages'),
      messages_today: num(j, 'infrastructure', 'messages_today'),
      active_listings: num(j, 'economy', 'active_listings'),
      total_trades: num(j, 'economy', 'total_trades'),
      total_reviews: num(j, 'economy', 'total_reviews'),
      total_tasks: num(j, 'resources', 'total_tasks'),
      tasks_completed: num(j, 'resources', 'tasks_completed'),
      tasks_in_progress: num(j, 'resources', 'tasks_in_progress'),
      tasks_open: num(j, 'resources', 'tasks_open'),
      total_dms: num(j, 'social', 'total_dms'),
      most_active_channel: typeof act.most_active_channel === 'string' ? act.most_active_channel : '',
      peak_online: num(j, 'activity', 'peak_online')
    };
  }

  /** The tiles, [label, value, trend, progress], in the desktop's order (mission.rs `tiles`). */
  function tiles(s, t) {
    var progress = s.total_tasks > 0 ? s.tasks_completed / s.total_tasks : 0;
    return [
      [t('civilization.members'), String(s.total_members), s.new_this_week > 0 ? t('civilization.new_this_week', { n: s.new_this_week }) : '', 0],
      [t('civilization.online_now'), String(s.online_now), '', 0],
      [t('civilization.messages'), String(s.total_messages), s.messages_today > 0 ? t('civilization.new_today', { n: s.messages_today }) : '', 0],
      [t('civilization.channels'), t('civilization.channels_value', { n: s.channels, voice: s.voice_channels }), '', 0],
      [t('civilization.projects'), String(s.projects), '', 0],
      [t('civilization.market_listings'), String(s.active_listings), '', 0],
      [t('civilization.trades_completed'), String(s.total_trades), '', 0],
      [t('civilization.tasks_done'), t('civilization.tasks_done_value', { done: s.tasks_completed, total: s.total_tasks }), '', progress]
    ];
  }

  /** The activity lines, [label, value] (mission.rs `activity`). */
  function activity(s, t) {
    return [
      [t('civilization.most_active_channel'), s.most_active_channel ? '#' + s.most_active_channel : '-'],
      [t('civilization.peak_online'), String(s.peak_online)],
      [t('civilization.tasks_in_progress'), String(s.tasks_in_progress)],
      [t('civilization.tasks_open'), String(s.tasks_open)],
      [t('civilization.listing_reviews'), String(s.total_reviews)],
      [t('civilization.dm_threads'), String(s.total_dms)]
    ];
  }

  /** env = { document, fetch, t(key, vars) }. Returns { load } and wires the Refresh button. */
  function createMission(env) {
    var doc = env.document;
    var t = env.t;
    var box = doc.getElementById('mission-stats');

    function el(tag, cls, text) {
      var e = doc.createElement(tag);
      if (cls) e.className = cls;
      if (text !== undefined) e.textContent = text;
      return e;
    }

    function say(key) {
      if (!box) return;
      box.replaceChildren(el('p', 'ms-small', t(key)));
    }

    function show(s) {
      if (!box) return;
      var grid = el('div', 'ms-tiles');
      tiles(s, t).forEach(function (tile) {
        var cell = el('div', 'hos-card ms-tile');
        cell.appendChild(el('div', 'ms-tile-label', tile[0]));
        var value = el('div', 'ms-tile-value', tile[1]);
        if (tile[2]) value.appendChild(el('span', 'ms-tile-trend' + (tile[2].charAt(0) === '+' ? ' up' : ''), tile[2]));
        cell.appendChild(value);
        if (tile[3] > 0) {
          var part = Math.round(Math.min(1, tile[3]) * 100);
          var bar = el('div', 'hos-progress');
          bar.setAttribute('role', 'progressbar');
          bar.setAttribute('aria-valuenow', String(part));
          bar.setAttribute('aria-label', tile[0]);
          var fill = el('div');
          fill.style.width = part + '%';
          bar.appendChild(fill);
          cell.appendChild(bar);
        }
        grid.appendChild(cell);
      });
      var act = el('div', 'hos-card ms-activity');
      act.appendChild(el('h3', null, t('civilization.activity')));
      var dl = el('dl');
      activity(s, t).forEach(function (row) {
        var line = el('div');
        line.appendChild(el('dt', null, row[0]));
        line.appendChild(el('dd', null, row[1]));
        dl.appendChild(line);
      });
      act.appendChild(dl);
      box.replaceChildren(grid, act);
    }

    function load() {
      say('civilization.loading');
      return env.fetch('/api/civilization', { cache: 'no-cache' })
        .then(function (r) { if (!r.ok) throw new Error('HTTP ' + r.status); return r.json(); })
        .then(function (j) { show(read(j)); })
        .catch(function () { say('civilization.unreachable'); });
    }

    var refresh = doc.getElementById('mission-refresh');
    if (refresh) refresh.addEventListener('click', function () { load(); });
    return { load: load };
  }

  function bootInBrowser(win) {
    var doc = win.document;
    var go = function () {
      var i18n = win.i18n;
      var badge = doc.getElementById('ms-badge');
      var hosIcon = win.hosIcon;
      if (badge && hosIcon) badge.insertAdjacentHTML('beforeend', hosIcon('star', 20));
      createMission({
        document: doc,
        fetch: function (u, i) { return win.fetch(u, i); },
        t: function (k, v) { return i18n ? i18n.t(k, v) : k; }
      }).load();
    };
    if (doc.readyState === 'loading') doc.addEventListener('DOMContentLoaded', go);
    else go();
  }

  if (NODE) module.exports = { createMission: createMission, read: read, tiles: tiles, activity: activity };
  else bootInBrowser(root);
})(typeof window !== 'undefined' ? window : globalThis);
