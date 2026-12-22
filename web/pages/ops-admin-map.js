// Moved out of web/pages/ops.html (2026-11-20) so the site's Content-Security-Policy can refuse
// inline script (docs/PRIORITIES.md item 6b). It runs at the same place in the page as before.
(function () {
  var ORDER = ['native-app', 'web-page', 'chat-command', 'config-file', 'vps-shell'];
  // Each surface's heading, a key of data/i18n/en.json with how many actions it holds.
  var LABEL = {
    'native-app': 'ops.map_in_app', 'web-page': 'ops.map_on_website',
    'chat-command': 'ops.map_chat_commands', 'config-file': 'ops.map_config_file',
    'vps-shell': 'ops.map_vps_shell'
  };
  function esc(s) {
    return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;');
  }
  fetch('/data/admin/ops_registry.json')
    .then(function (r) { if (!r.ok) throw new Error('HTTP ' + r.status); return r.json(); })
    .then(function (reg) { return i18n.texts('admin/ops_registry.json', reg); })
    .then(function (reg) {
      var el = document.getElementById('ops-admin-map');
      var h = '';
      ORDER.forEach(function (surface) {
        var acts = reg.actions.filter(function (a) { return a.where === surface; });
        if (!acts.length) return;
        h += '<details><summary><strong>' + esc(i18n.t(LABEL[surface], { n: acts.length })) + '</strong>';
        if (reg.surfaces && reg.surfaces[surface]) h += ' <small>' + esc(reg.surfaces[surface]) + '</small>';
        h += '</summary><ul>';
        acts.forEach(function (a) {
          h += '<li><strong>' + esc(a.name) + '</strong><br><small>' + esc(a.what) +
               '</small><br><small><em>' + esc(i18n.t('server_settings.page.map_how', { how: a.how })) + '</em></small></li>';
        });
        h += '</ul></details>';
      });
      if (reg.planned && reg.planned.length) {
        h += '<details><summary><strong>' + esc(i18n.t('server_settings.page.map_planned', { n: reg.planned.length })) + '</strong></summary><ul>';
        reg.planned.forEach(function (p) {
          h += '<li><strong>' + esc(p.name) + '</strong> [' + esc(p.effort) + ']<br><small>' +
               esc(i18n.t('server_settings.page.map_today', { today: p.today, planned: p.proposal })) + '</small></li>';
        });
        h += '</ul></details>';
      }
      if (reg.vps_only && reg.vps_only.length) {
        h += '<details><summary><strong>' + esc(i18n.t('server_settings.page.map_vps', { n: reg.vps_only.length })) + '</strong></summary><ul>';
        reg.vps_only.forEach(function (v) {
          h += '<li><strong>' + esc(v.name) + '</strong><br><small>' + esc(v.reason) + '</small></li>';
        });
        h += '</ul></details>';
      }
      el.innerHTML = h;
    })
    .catch(function (e) {
      document.getElementById('ops-admin-map').innerHTML =
        '<em>' + esc(i18n.t('ops.map_failed', { error: e.message })) + '</em>';
    });
})();
