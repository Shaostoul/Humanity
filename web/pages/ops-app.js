// The website's Ops (/ops, docs/design/dev-pages.md section 2.5): what this server and this browser
// are, every owner's action and where it is done (the app's Server settings draws the same file,
// data/admin/ops_registry.json, in the same words), and the repository's own commands
// (data/admin/dev_commands.json). Only the website has this page; Servers holds the app's.
(function () {
  'use strict';
  var $ = function (id) { return document.getElementById(id); };
  var T = function (key, vars) { return window.i18n.t('ops_page.' + key, vars); };
  var MAP = function (key, vars) { return window.i18n.t('server_settings.page.map_' + key, vars); };
  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    return e;
  }
  function read(url) {
    return fetch(url).then(function (r) { if (!r.ok) throw new Error('HTTP ' + r.status); return r.json(); });
  }

  // ── This server and this browser ──
  var opened = new Date(), facts = [];
  function runningFor(seconds) {
    var units = [['day', 86400], ['hour', 3600], ['minute', 60], ['second', 1]];
    var u = units.filter(function (x) { return seconds >= x[1]; })[0] || units[3];
    return new Intl.NumberFormat(document.documentElement.lang || 'en', { style: 'unit', unit: u[0], unitDisplay: 'long' }).format(Math.floor(seconds / u[1]));
  }
  function drawFacts(state, stats, health) {
    facts = [
      [T('site_version'), 'v' + (window.__HOS_WEB_VERSION || '')],
      [T('server'), location.origin],
      [T('server_version'), (stats && stats.version) || T('not_said')],
      [T('connection'), state === 'asking' ? T('checking') : stats ? T('connected', { n: stats.connected_peers || 0 }) : T('unreachable'), state === 'asking' ? '' : stats ? 'success' : 'danger'],
      [T('running_for'), health && health.uptime_seconds != null ? runningFor(health.uptime_seconds) : T('not_said')],
      [T('browser'), navigator.userAgent],
      [T('screen'), screen.width + ' × ' + screen.height + ' × ' + (window.devicePixelRatio || 1)],
      [T('opened'), opened.toLocaleString()],
    ];
    var box = $('ops-facts');
    box.textContent = '';
    facts.forEach(function (f) {
      var dd = el('dd', '', f[2] ? null : f[1]);
      if (f[2]) dd.appendChild(el('span', 'hos-badge ' + f[2], f[1]));
      box.append(el('dt', '', f[0]), dd);
    });
  }
  function ask() {
    drawFacts('asking');
    var none = function () { return null; };
    Promise.all([read('/api/stats').catch(none), read('/health').catch(none)]).then(function (got) { drawFacts('', got[0], got[1]); });
  }
  $('ops-refresh').addEventListener('click', ask);
  $('ops-copy').addEventListener('click', function () {
    var words = facts.map(function (f) { return window.i18n.t('common.label_value', { label: f[0], value: f[1] }); }).join('\n');
    navigator.clipboard.writeText(words).then(function () { $('ops-said').textContent = T('copied'); }, function () { $('ops-said').textContent = T('copy_failed'); });
  });
  ask();

  // ── The admin map, as the app's Server settings draws it (server_settings.rs draw_admin_map) ──
  function fold(box, title, intro, rows) {
    if (!rows.length) return;
    var d = el('details', 'hos-fold'), s = el('summary', '', title), body = el('div');
    window.i18n.hint(s, 'ops_page.map_row_hint');
    if (intro) body.appendChild(el('p', '', intro));
    rows.forEach(function (r) {
      body.appendChild(el('h3', '', r.name));
      r.lines.forEach(function (l) { body.appendChild(el('p', l[1] || '', l[0])); });
    });
    d.append(s, body);
    box.appendChild(d);
  }
  read('/data/admin/ops_registry.json').then(function (reg) { return window.i18n.texts('admin/ops_registry.json', reg); }).then(function (reg) {
    var box = $('ops-map');
    box.textContent = '';
    Object.keys(reg.surfaces).forEach(function (where) {
      var acts = reg.actions.filter(function (a) { return a.where === where; });
      fold(box, window.i18n.t('common.aside', { words: MAP('where_' + where.replace(/-/g, '_')), aside: acts.length }), reg.surfaces[where], acts.map(function (a) {
        return { name: a.name, lines: [[a.what], [MAP('how', { how: a.how }), 'how']].concat((a.also_available || []).map(function (alt) { return [MAP('also', { alt: alt })]; })) };
      }));
    });
    fold(box, MAP('planned', { n: reg.planned.length }), MAP('planned_intro'), reg.planned.map(function (p) {
      return { name: p.name + ' [' + p.effort + ']', lines: [[MAP('today', { today: p.today, planned: p.proposal })]] };
    }));
    fold(box, MAP('vps', { n: reg.vps_only.length }), MAP('vps_intro'), reg.vps_only.map(function (v) { return { name: v.name, lines: [[v.reason]] }; }));
  }).catch(function (e) { $('ops-map').textContent = T('map_failed', { error: e.message }); });

  // ── The repository's commands ──
  read('/data/admin/dev_commands.json').then(function (list) { return window.i18n.texts('admin/dev_commands.json', list); }).then(function (list) {
    list.groups.forEach(function (g) {
      var part = el('div'), dl = el('dl');
      g.commands.forEach(function (c) { dl.append(el('dt', '', c.run), el('dd', '', c.what)); });
      part.append(el('h3', '', g.name), dl);
      $('ops-commands').appendChild(part);
    });
  }).catch(function (e) { $('ops-commands').textContent = T('commands_failed', { error: e.message }); });
})();
