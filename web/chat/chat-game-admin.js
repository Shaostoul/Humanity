// Game Admin overlay (web mirror of the native Game Admin page, v0.477.x).
//
// Game-world bans are STRUCTURALLY SEPARATE from chat moderation. Operator
// directive: "The comms is the most important aspect of HumanityOS, I want to
// guarantee free speech. Being able to play video games with each other on the
// official MMO server is a privilege." So this surface issues GAME bans only:
// they block a player from the shared 3D world and never touch chat. It is a
// deliberately separate overlay (not folded into chat moderation), reached from
// the admin-only "Game Admin" command-palette item.
//
// Transport: the same authenticated chat WS the rest of the client uses. Sends
// game_ban / game_unban / game_banned_list_request (the global helpers in
// app.js); receives game_banned_list / game_admin_error (decoded in app.js's
// system/__game__ block, which calls renderGameAdminList / showGameAdminError).
// The Shared world clock section sends server_settings_update with world_time_scale and
// shows the speed app.js last heard (server_settings_state, game_time_sync).
// The relay is the authoritative admin gate; the client checks below only hide
// the UI. See src/gui/pages/game_admin.rs for the native original.

(function () {
  'use strict';

  // Defense-in-depth role gate (the relay is authoritative). Mirrors native
  // current_game_admin_role: admin or owner only.
  function gameAdminAmAdmin() {
    var r = (typeof peerData !== 'undefined' && peerData[myKey] && peerData[myKey].role) ||
            window.myPeerRole || '';
    return HosRoles.isAdminRole(r);
  }

  // Build the overlay DOM once, on first open. Static structure only (no user
  // content), so innerHTML here is safe; dynamic rows are built with
  // createElement + textContent in renderGameAdminList.
  function buildOverlay() {
    var overlay = document.createElement('div');
    overlay.id = 'gameadmin-overlay';
    overlay.className = 'profile-modal-overlay';
    overlay.innerHTML =
      '<div class="profile-modal" role="dialog" data-i18n-aria-label="chat.game_admin.title">' +
      '  <button class="close-btn" id="gameadmin-close" data-i18n-aria-label="common.close">&times;</button>' +
      '  <h2 data-i18n="chat.game_admin.title"></h2>' +
      '  <div class="gameadmin-disclaimer">' +
      '    <h3 data-i18n="chat.game_admin.no_chat_title"></h3>' +
      '    <p data-i18n="chat.game_admin.no_chat_note"></p>' +
      '  </div>' +
      '  <h3 class="gameadmin-section" data-i18n="chat.game_admin.ban_title"></h3>' +
      '  <p class="gameadmin-hint" data-i18n="chat.game_admin.ban_intro"></p>' +
      '  <input type="text" id="gameadmin-key" data-i18n-placeholder="chat.game_admin.key_placeholder" autocomplete="off" spellcheck="false">' +
      '  <input type="text" id="gameadmin-reason" data-i18n-placeholder="chat.game_admin.reason_placeholder" autocomplete="off">' +
      '  <button class="gameadmin-danger-btn" id="gameadmin-ban-btn" data-i18n="chat.game_admin.ban_button"></button>' +
      '  <h3 class="gameadmin-section" data-i18n="chat.game_admin.banned_title"></h3>' +
      '  <div class="gameadmin-toolbar">' +
      '    <button class="gameadmin-refresh-btn" id="gameadmin-refresh" data-i18n="common.refresh"></button>' +
      '    <span class="gameadmin-count" id="gameadmin-count"></span>' +
      '  </div>' +
      '  <div id="gameadmin-list"></div>' +
      '  <h3 class="gameadmin-section" data-i18n="chat.game_admin.homes_title"></h3>' +
      '  <p class="gameadmin-hint" data-i18n="chat.game_admin.homes_intro"></p>' +
      '  <input type="text" id="gameadmin-plot-key" data-i18n-placeholder="chat.game_admin.plot_placeholder" autocomplete="off" spellcheck="false">' +
      '  <button class="gameadmin-refresh-btn" id="gameadmin-release-btn" data-i18n="chat.game_admin.release"></button>' +
      '  <h3 class="gameadmin-section" data-i18n="world_clock.title"></h3>' +
      '  <p class="gameadmin-hint" data-i18n="world_clock.intro"></p>' +
      '  <p class="gameadmin-hint" id="gameadmin-clock-now"></p>' +
      '  <div class="gameadmin-toolbar gameadmin-clock-presets" id="gameadmin-clock-presets"></div>' +
      '  <div class="gameadmin-toolbar">' +
      '    <label for="gameadmin-clock-speed" class="gameadmin-hint" data-i18n="settings.time.custom_speed"></label>' +
      '    <input type="number" id="gameadmin-clock-speed" min="1" max="1000" step="1">' +
      '  </div>' +
      '  <p class="gameadmin-clock-if" id="gameadmin-clock-if"></p>' +
      '  <button class="gameadmin-refresh-btn" id="gameadmin-clock-apply" data-i18n="world_clock.apply"></button>' +
      '  <p class="gameadmin-hint" id="gameadmin-date-now"></p>' +
      '  <div class="gameadmin-toolbar">' +
      '    <label for="gameadmin-date" class="gameadmin-hint" data-i18n="world_clock.date"></label>' +
      '    <input type="date" id="gameadmin-date" min="1800-01-01" max="2200-12-31" data-i18n-tip="world_clock.date_hint">' +
      '    <button class="gameadmin-refresh-btn" id="gameadmin-date-apply" data-i18n="world_clock.date_apply" data-i18n-tip="world_clock.date_apply_hint"></button>' +
      '  </div>' +
      '  <h3 class="gameadmin-section" data-i18n="chat.game_admin.fleet_title"></h3>' +
      '  <p class="gameadmin-hint" data-i18n="chat.game_admin.fleet_intro"></p>' +
      '  <p class="gameadmin-hint" id="gameadmin-fleet-now"></p>' +
      '  <div class="gameadmin-toolbar" id="gameadmin-fleet-modes"></div>' +
      '  <button class="gameadmin-refresh-btn" id="gameadmin-fleet-apply" data-i18n="chat.game_admin.fleet_apply"></button>' +
      '  <p class="gameadmin-hint" data-i18n="chat.game_admin.totals_note"></p>' +
      '  <div class="gameadmin-toolbar">' +
      '    <button class="gameadmin-refresh-btn" id="gameadmin-fleet-totals-btn" data-i18n="chat.game_admin.totals_button"></button>' +
      '    <span class="gameadmin-hint" id="gameadmin-fleet-totals"></span>' +
      '  </div>' +
      '  <h3 class="gameadmin-section" data-i18n="server_rules.title"></h3>' +
      '  <p class="gameadmin-hint" data-i18n="server_rules.explainer"></p>' +
      '  <p class="gameadmin-hint" id="gameadmin-rules-now"></p>' +
      '  <div id="gameadmin-rules-apart"></div>' +
      '  <div class="gameadmin-toolbar" id="gameadmin-rules-presets"></div>' +
      '  <p class="gameadmin-hint" id="gameadmin-rules-says"></p>' +
      '  <div id="gameadmin-rules-custom"></div>' +
      '  <button class="gameadmin-refresh-btn" id="gameadmin-rules-apply" data-i18n="server_rules.apply" data-i18n-aria-label="server_rules.apply" data-i18n-tip="server_rules.apply_hint"></button>' +
      '  <div class="gameadmin-status" id="gameadmin-status"></div>' +
      '</div>';
    document.body.appendChild(overlay);

    // Close on backdrop click + close button (no inline handlers, CSP-safe).
    overlay.addEventListener('click', function (e) {
      if (e.target === overlay) closeGameAdminModal();
    });
    overlay.querySelector('#gameadmin-close').addEventListener('click', closeGameAdminModal);
    overlay.querySelector('#gameadmin-refresh').addEventListener('click', function () {
      sendGameBannedListRequest();
      setStatus(T('chat.game_admin.list_asked'));
    });
    overlay.querySelector('#gameadmin-ban-btn').addEventListener('click', submitBan);
    overlay.querySelector('#gameadmin-release-btn').addEventListener('click', submitRelease);
    buildClockControls(overlay);
    buildFleetControls(overlay);
    buildRulesControls(overlay);
    return overlay;
  }

  // ── Gameplay rules (2026-11-21; the native original is src/gui/pages/gameplay_rules_admin.rs, the
  // design docs/design/server-rules.md). The operator: "Let's make sure the first server we have setup,
  // via united-humanity is the forgiving game mode. I think realistic will be too much for most
  // people." The relay keeps the server setting gameplay_rules, {preset, levels}: a preset of
  // data/gameplay/presets.json (Forgiving on a new server, or Realistic) or "custom", a level for each
  // setting of data/gameplay/levels.json. Everyone in the shared world plays by it; each person's own
  // levels play when they play alone. An admin changes it here with server_settings_update, and the
  // relay tells every game at once. The rules shown come from server_settings_state (app.js keeps them
  // in window.gameplayRules). Every word is a key of data/i18n/en.json.
  var rulesFiles = null; // {presets, levels}: the two data files, read once
  var rulesDraft = null; // the admin's unapplied pick; null follows the server's rules

  function T(key, vars) { return window.i18n ? i18n.t(key, vars) : ''; }
  function Tn(key, n, vars) { return window.i18n ? i18n.tn(key, n, vars) : ''; }

  function buildRulesControls(overlay) {
    if (window.i18n) i18n.apply(overlay);
    overlay.querySelector('#gameadmin-rules-apply').addEventListener('click', submitRules);
    Promise.all([
      fetch('/data/gameplay/presets.json', { cache: 'no-cache' }).then(function (r) { return r.json(); }),
      fetch('/data/gameplay/levels.json', { cache: 'no-cache' }).then(function (r) { return r.json(); })
    ]).then(function (f) {
      rulesFiles = { presets: f[0], levels: f[1] };
      renderGameAdminRules();
    }).catch(function () { /* the section stays empty; the native app shows the rules */ });
  }

  function rulesPreset(id) {
    var list = rulesFiles ? rulesFiles.presets.presets : [];
    for (var i = 0; i < list.length; i++) if (list[i].id === id) return list[i];
    return null;
  }
  // The settings an admin picks beside the preset, whichever it is: Peaceful or Combat (2026-12-23).
  function rulesApart() { return (rulesFiles.levels.settings || []).filter(function (s) { return s.apart; }); }
  function rulesLevel(levels, s) { return s.levels.filter(function (l) { return l.id === (levels || {})[s.id]; })[0] || s.levels.filter(function (l) { return l.id === s.default; })[0]; }
  function rulesKept(r) {
    var kept = {};
    rulesApart().forEach(function (s) { if ((r.levels || {})[s.id]) kept[s.id] = r.levels[s.id]; });
    return kept;
  }
  // "Peaceful, Forgiving".
  function rulesName(r) {
    var p = rulesPreset(r.preset);
    return rulesApart().map(function (s) { return T(rulesLevel(r.levels, s).words); }).concat([T(p ? p.words : 'gameplay.preset.custom')]).join(T('common.list_separator'));
  }
  // The levels a ruleset plays: a preset's own with those that stand apart, or Custom's (a setting not named plays at its default).
  function rulesLevels(r) { var p = rulesPreset(r.preset); return Object.assign({}, p ? (p.levels || {}) : {}, r.levels || {}); }
  function rulesKey(r) {
    var lv = r.levels || {};
    return (rulesPreset(r.preset) ? r.preset : 'custom') + ':' + Object.keys(lv).sort().map(function (k) { return k + '=' + lv[k]; }).join(',');
  }

  // One setting of the chosen rules: its name, and a button for each of its levels.
  function rulesRow(box, chosen, s) {
    var name = document.createElement('p');
    name.className = 'gameadmin-hint';
    name.textContent = T(s.words);
    box.appendChild(name);
    var row = document.createElement('div');
    row.className = 'gameadmin-toolbar';
    var at = rulesLevel(chosen.levels, s);
    s.levels.forEach(function (l) {
      var b = document.createElement('button');
      b.className = 'gameadmin-refresh-btn';
      b.textContent = T(l.words);
      b.dataset.tipDesc = T(l.says);
      b.classList.toggle('active', at === l);
      b.addEventListener('click', function () {
        var next = Object.assign({}, chosen.levels || {});
        next[s.id] = l.id;
        rulesDraft = { preset: rulesPreset(chosen.preset) ? chosen.preset : 'custom', levels: next };
        renderGameAdminRules();
      });
      row.appendChild(b);
    });
    box.appendChild(row);
    return at;
  }

  // Paint the rules section: the server's rules, the admin's pick, Custom's levels.
  function renderGameAdminRules() {
    var now = document.getElementById('gameadmin-rules-now');
    if (!now || !rulesFiles) return; // window not built, or the files not read yet
    var cur = window.gameplayRules && typeof window.gameplayRules.preset === 'string' ? window.gameplayRules : null;
    if (rulesDraft && cur && rulesKey(rulesDraft) === rulesKey(cur)) rulesDraft = null;
    now.textContent = cur ? T('server_rules.now', { preset: rulesName(cur) }) : T('server_rules.not_connected');
    var chosen = rulesDraft || cur || { preset: rulesFiles.presets.default, levels: {} };
    // What stands apart from every preset, first, each saying what it changes.
    var apart = document.getElementById('gameadmin-rules-apart');
    apart.textContent = '';
    rulesApart().forEach(function (s) {
      var says = document.createElement('p');
      says.className = 'gameadmin-hint';
      says.textContent = T(rulesRow(apart, chosen, s).says);
      apart.appendChild(says);
    });
    var box = document.getElementById('gameadmin-rules-presets');
    box.textContent = '';
    var picks = rulesFiles.presets.presets.map(function (p) { return [p.id, p.words]; }).concat([['custom', 'gameplay.preset.custom']]);
    picks.forEach(function (pick) {
      var b = document.createElement('button');
      b.className = 'gameadmin-refresh-btn';
      b.textContent = T(pick[1]);
      b.dataset.tipDesc = T('server_rules.preset_hint');
      b.classList.toggle('active', (rulesPreset(chosen.preset) ? chosen.preset : 'custom') === pick[0]);
      b.addEventListener('click', function () {
        // Custom starts from the levels in play, so it changes nothing until a level is picked.
        rulesDraft = pick[0] === 'custom' ? { preset: 'custom', levels: rulesLevels(chosen) } : { preset: pick[0], levels: rulesKept(chosen) };
        renderGameAdminRules();
      });
      box.appendChild(b);
    });
    var p = rulesPreset(chosen.preset);
    document.getElementById('gameadmin-rules-says').textContent = T(p ? p.says : 'gameplay.preset.custom_says');
    var custom = document.getElementById('gameadmin-rules-custom');
    custom.textContent = '';
    if (!p) {
      (rulesFiles.levels.settings || []).filter(function (s) { return !s.personal && !s.apart; }).forEach(function (s) { rulesRow(custom, chosen, s); });
      var note = document.createElement('p');
      note.className = 'gameadmin-hint';
      note.textContent = T('server_rules.personal_note');
      custom.appendChild(note);
    }
    document.getElementById('gameadmin-rules-apply').disabled = cur !== null && rulesKey(chosen) === rulesKey(cur);
  }
  window.renderGameAdminRules = renderGameAdminRules;

  // Ask the relay to play the chosen rules. It checks the sender is an admin, saves them and tells
  // every game in the shared world; only a message that went out is reported as asked.
  function submitRules() {
    var cur = window.gameplayRules && typeof window.gameplayRules.preset === 'string' ? window.gameplayRules : null;
    var chosen = rulesDraft || cur;
    if (!chosen) return;
    if (typeof ws === 'undefined' || !ws || ws.readyState !== WebSocket.OPEN) { setStatus(T('server_rules.not_sent')); return; }
    var rules = rulesPreset(chosen.preset) ? { preset: chosen.preset, levels: rulesKept(chosen) } : { preset: 'custom', levels: chosen.levels || {} };
    ws.send(JSON.stringify({ type: 'server_settings_update', gameplay_rules: rules }));
    setStatus(T('server_rules.asked', { preset: rulesName(chosen) }));
  }

  // ── Fleet supply (2026-10-04; the native original is draw_admin in
  // src/gui/pages/fleet_ledger.rs). The operator: "we'll say the fleet has unlimited of everything and
  // just track what they player uses and contributes." The relay keeps the server setting
  // fleet_supply_mode ("unlimited" by default, or "stocked", the stores that can run empty); an admin
  // changes it here with server_settings_update, and the running world follows at once. The mode shown
  // comes from server_settings_state (app.js keeps it in window.fleetSupplyMode). The totals are the
  // relay's game_fleet_totals: every player's ledger summed, naming no one (app.js keeps them in
  // window.fleetTotals), held back while fewer than three other players have a ledger. A player's
  // own ledger has its own read-only window (chat-fleet.js, "Your fleet ledger").
  var FLEET_MODES = [['unlimited', 'chat.game_admin.fleet_unlimited'], ['stocked', 'chat.game_admin.fleet_stocked']]; // [the mode sent, its name's key]
  var fleetDraft = null; // the admin's unapplied pick; null follows the server's mode

  function fleetModeName(m) {
    for (var i = 0; i < FLEET_MODES.length; i++) if (FLEET_MODES[i][0] === m) return T(FLEET_MODES[i][1]);
    return T(FLEET_MODES[0][1]);
  }
  // One side of the fleet's two balances, as the native totals_sentence says them: "12 kg, 40 kWh".
  function fleetSide(balances, side) {
    return (balances || []).map(function (b) {
      var v = b[side] || 0;
      return b.measure === 'kg' ? Amount.massWords(v * 1000) : (Math.abs(v - Math.round(v)) < 0.05 ? String(Math.round(v)) : v.toFixed(1)) + ' ' + b.measure;
    }).join(', ');
  }

  function buildFleetControls(overlay) {
    var box = overlay.querySelector('#gameadmin-fleet-modes');
    FLEET_MODES.forEach(function (m) {
      var b = document.createElement('button');
      b.className = 'gameadmin-refresh-btn';
      b.textContent = T(m[1]);
      b.setAttribute('data-mode', m[0]);
      b.addEventListener('click', function () { fleetDraft = m[0]; renderGameAdminFleet(); });
      box.appendChild(b);
    });
    overlay.querySelector('#gameadmin-fleet-apply').addEventListener('click', submitFleet);
    overlay.querySelector('#gameadmin-fleet-totals-btn').addEventListener('click', function () {
      if (typeof ws === 'undefined' || !ws || ws.readyState !== WebSocket.OPEN) { setStatus(T('world_clock.not_connected')); return; }
      ws.send(JSON.stringify({ type: 'game_fleet_totals_request' }));
    });
  }

  // Paint the fleet section: the server's mode, the admin's pick, the totals when asked.
  function renderGameAdminFleet() {
    var now = document.getElementById('gameadmin-fleet-now');
    if (!now) return; // window not built yet
    var cur = typeof window.fleetSupplyMode === 'string' ? window.fleetSupplyMode : null;
    if (fleetDraft !== null && fleetDraft === cur) fleetDraft = null;
    now.textContent = cur === null ? T('chat.game_admin.fleet_no_server') : T('world_clock.now', { what: fleetModeName(cur) });
    var chosen = fleetDraft !== null ? fleetDraft : (cur !== null ? cur : 'unlimited');
    Array.prototype.forEach.call(document.querySelectorAll('#gameadmin-fleet-modes button'), function (b) {
      b.classList.toggle('active', b.getAttribute('data-mode') === chosen);
    });
    document.getElementById('gameadmin-fleet-apply').disabled = cur !== null && chosen === cur;
    var t = window.fleetTotals;
    var tot = document.getElementById('gameadmin-fleet-totals');
    if (t && typeof t.players === 'number') {
      // Held back while too few other players have a ledger (native totals_sentence).
      tot.textContent = t.withheld
        ? Tn('chat.game_admin.totals_withheld', t.players, { needed: t.others_needed || 3 })
        : Tn('chat.game_admin.totals', t.players, { used: fleetSide(t.balances, 'used'), given: fleetSide(t.balances, 'contributed') });
    }
  }

  // Ask the relay to run the fleet's stores in the chosen mode. It checks the sender is an admin,
  // saves it and changes the running world; only a message that went out is reported as asked.
  function submitFleet() {
    var cur = typeof window.fleetSupplyMode === 'string' ? window.fleetSupplyMode : null;
    var chosen = fleetDraft !== null ? fleetDraft : cur;
    if (chosen === null) { setStatus(T('chat.game_admin.fleet_pick_mode')); return; }
    if (typeof ws === 'undefined' || !ws || ws.readyState !== WebSocket.OPEN) { setStatus(T('world_clock.not_connected')); return; }
    ws.send(JSON.stringify({ type: 'server_settings_update', fleet_supply_mode: chosen }));
    setStatus(T(chosen === 'stocked' ? 'chat.game_admin.fleet_asked_stocked' : 'chat.game_admin.fleet_asked_unlimited'));
  }

  // ── Shared world clock (2026-10-04; the native original is src/gui/pages/world_clock_admin.rs).
  // The operator: "let's do 72x but, make sure there's admin tools for me to adjust it from inside
  // the app." That evening the default became real time: "For normal mode, especially for my MMO
  // server, let's have everything be real time, not the 72x." The relay runs the shared world's
  // clock at the server setting world_time_scale (1, real time, on a new server); an admin changes
  // it here with server_settings_update, and the relay tells every connected game at once. The
  // speed shown comes from server_settings_state and game_time_sync (app.js keeps the latest in
  // window.worldClockSpeed).
  //
  // The speeds offered, as the native's systems::time::TIME_SPEED_PRESETS: each speed and its
  // name's key (a Rust test, world_clock_admin.rs, checks the two lists agree).
  var CLOCK_PRESETS = [[1, 'settings.time.preset.realistic'], [24, 'settings.time.preset.a_day_an_hour'],
    [72, 'settings.time.preset.simplified'], [720, 'settings.time.preset.garden_testing']];
  // The speed shown with no server to ask, a new server's (the relay's default_world_time_scale),
  // and what a speed that is not a number reads as (the native's clamp_time_speed): real time. The
  // same Rust test fails if it ever differs from the native section's.
  var CLOCK_DEFAULT = 1;
  // A lettuce's growing time in days, data/plants.csv growth_days: the website serves only the JSON
  // under data/, so the number is here, and the same Rust test fails if it ever differs from the CSV.
  var LETTUCE_GROWTH_DAYS = 45;
  var CLOCK_MIN = 1, CLOCK_MAX = 1000, SHARED_DAY_HOURS = 24;
  var clockDraft = null; // the admin's unapplied pick; null follows the server's speed

  function clampClock(v) {
    v = Number(v);
    if (!isFinite(v)) return CLOCK_DEFAULT;
    return Math.min(CLOCK_MAX, Math.max(CLOCK_MIN, v));
  }
  function numberText(v) { return Math.abs(v - Math.round(v)) < 0.05 ? String(Math.round(v)) : v.toFixed(1); }
  // How long a day of `hours` takes in real time at `speed` (native settings_time::day_in_real_time).
  function dayInRealTime(hours, speed) {
    var secs = hours * 3600 / Math.max(speed, 0.001);
    if (secs >= 2 * 3600) return Tn('settings.time.real_hours', Math.round(secs / 3600));
    if (secs >= 90) return Tn('settings.time.real_minutes', Math.round(secs / 60));
    return Tn('settings.time.real_seconds', Math.round(secs));
  }
  // A real stretch of time in the largest unit worth saying (native real_duration).
  function realDuration(secs) {
    if (secs >= 2 * 86400) return Tn('settings.time.real_days', Math.round(secs / 86400));
    if (secs >= 2 * 3600) return Tn('settings.time.real_hours', Math.round(secs / 3600));
    if (secs >= 90) return Tn('settings.time.real_minutes', Math.round(secs / 60));
    return Tn('settings.time.real_seconds', Math.round(secs));
  }
  // What a speed means, in words (native world_clock_admin::explainer, same sentences).
  function clockExplainer(speed) {
    speed = clampClock(speed);
    var crop = T('world_clock.crop_days', { n: numberText(LETTUCE_GROWTH_DAYS) });
    if (Math.abs(speed - 1) < 1e-3) return T('world_clock.explain_real_crop', { crop: crop });
    return T('world_clock.explain_crop', {
      speed: numberText(speed), day: dayInRealTime(SHARED_DAY_HOURS, speed),
      real: realDuration(LETTUCE_GROWTH_DAYS * 86400 / speed), crop: crop
    });
  }
  function currentClockSpeed() {
    return typeof window.worldClockSpeed === 'number' ? window.worldClockSpeed : null;
  }

  function buildClockControls(overlay) {
    var box = overlay.querySelector('#gameadmin-clock-presets');
    CLOCK_PRESETS.forEach(function (p) {
      var b = document.createElement('button');
      b.className = 'gameadmin-refresh-btn';
      b.textContent = T('settings.time.preset_label', { name: T(p[1]), speed: numberText(p[0]) });
      b.setAttribute('data-speed', String(p[0]));
      b.addEventListener('click', function () { clockDraft = p[0]; renderGameAdminClock(); });
      box.appendChild(b);
    });
    var input = overlay.querySelector('#gameadmin-clock-speed');
    input.addEventListener('input', function () {
      if (input.value === '') return;
      clockDraft = clampClock(Math.round(Number(input.value)));
      renderGameAdminClock();
    });
    overlay.querySelector('#gameadmin-clock-apply').addEventListener('click', submitClock);
    overlay.querySelector('#gameadmin-date-apply').addEventListener('click', submitDate);
  }

  // A date written "2026-12-24" in words, "24 December 2026" (native where_you_live::dated).
  function dateWords(text) {
    var p = String(text || '').split('-').map(Number);
    if (p.length !== 3 || !p.every(isFinite) || p[1] < 1 || p[1] > 12) return '';
    return T('settings.recovery.day', { day: p[2], month: T('calendar.month_' + p[1]), year: p[0] });
  }

  // Paint the clock section: the server's speed now, the admin's pick, what the pick would mean.
  function renderGameAdminClock() {
    var now = document.getElementById('gameadmin-clock-now');
    if (!now) return; // window not built yet
    var cur = currentClockSpeed();
    // An applied pick is done once the server says it back.
    if (clockDraft !== null && cur !== null && Math.abs(clockDraft - cur) < 1e-3) clockDraft = null;
    now.textContent = cur === null ? T('world_clock.no_server') : T('world_clock.now', { what: clockExplainer(cur) });
    var chosen = clockDraft !== null ? clockDraft : (cur !== null ? cur : CLOCK_DEFAULT);
    Array.prototype.forEach.call(document.querySelectorAll('#gameadmin-clock-presets button'), function (b) {
      b.classList.toggle('active', Math.abs(Number(b.getAttribute('data-speed')) - chosen) < 1e-3);
    });
    var input = document.getElementById('gameadmin-clock-speed');
    if (document.activeElement !== input) input.value = numberText(chosen);
    var differs = cur === null || Math.abs(cur - chosen) >= 1e-3;
    document.getElementById('gameadmin-clock-if').textContent = differs ? T('world_clock.if_applied', { what: clockExplainer(chosen) }) : '';
    document.getElementById('gameadmin-clock-apply').disabled = !differs;
    // The date it is there now (game_time_sync; app.js keeps the latest in window.sharedWorldDate).
    var date = dateWords(window.sharedWorldDate);
    document.getElementById('gameadmin-date-now').textContent = date ? T('world_clock.date_now', { date: date }) : '';
  }

  // Ask the relay to put the shared world on the date written: the world's one calendar, which its
  // sky, seasons, weather and outdoor crops follow (native world_clock_admin::draw_date).
  function submitDate() {
    var date = document.getElementById('gameadmin-date').value;
    if (!date) return;
    if (typeof ws === 'undefined' || !ws || ws.readyState !== WebSocket.OPEN) { setStatus(T('world_clock.not_connected')); return; }
    ws.send(JSON.stringify({ type: 'server_settings_update', world_date: date }));
    setStatus(T('world_clock.date_asked', { date: dateWords(date) }));
  }

  // Ask the relay to run the shared world at the chosen speed. It checks the sender is an admin,
  // saves it, changes the running world and tells every game; only a message that went out is
  // reported as asked.
  function submitClock() {
    var cur = currentClockSpeed();
    var chosen = clockDraft !== null ? clockDraft : cur;
    if (chosen === null) { setStatus(T('chat.game_admin.pick_speed')); return; }
    if (typeof ws === 'undefined' || !ws || ws.readyState !== WebSocket.OPEN) { setStatus(T('world_clock.not_connected')); return; }
    ws.send(JSON.stringify({ type: 'server_settings_update', world_time_scale: chosen }));
    setStatus(T('world_clock.asked', { speed: numberText(chosen) }));
  }

  // Give back a plot on the ship (ship homes increment 1b; the native original is
  // draw_plot_release in src/gui/pages/game_admin.rs), named by its id (p1) or by the public
  // key of the player who holds it. The relay is the authoritative admin gate, tells the two
  // apart, refuses while the holder is in the world, and answers with a game_admin_notice or
  // game_admin_error shown in the status line.
  function submitRelease() {
    var keyEl = document.getElementById('gameadmin-plot-key');
    var key = (keyEl.value || '').trim();
    if (!key) { setStatus(T('chat.game_admin.release_needs_plot')); return; }
    if (typeof ws === 'undefined' || !ws || ws.readyState !== WebSocket.OPEN) { setStatus(T('world_clock.not_connected')); return; }
    ws.send(JSON.stringify({ type: 'game_release_plot', target: key }));
    keyEl.value = '';
    setStatus(key.length > 16
      ? T('chat.game_admin.release_asked_player', { key: shortKey(key) })
      : T('chat.game_admin.release_asked_plot', { plot: key }));
  }

  async function submitBan() {
    var keyEl = document.getElementById('gameadmin-key');
    var reasonEl = document.getElementById('gameadmin-reason');
    var key = (keyEl.value || '').trim();
    var reason = (reasonEl.value || '').trim();
    if (!key) { setStatus(T('chat.game_admin.ban_needs_key')); return; }
    // Not sent (not connected, or the reason held my recovery phrase, step F):
    // the fields stay so it can be fixed and sent again.
    if (!await sendGameBan(key, reason)) { setStatus(T('chat.game_admin.ban_not_sent')); return; }
    keyEl.value = '';
    reasonEl.value = '';
    setStatus(T('chat.game_admin.ban_sent', { key: shortKey(key) }));
  }

  function setStatus(msg) {
    var el = document.getElementById('gameadmin-status');
    if (el) el.textContent = msg || '';
  }

  function shortKey(k) {
    return (k && k.length > 20) ? (k.slice(0, 20) + '...') : (k || '');
  }

  // Unix ms -> "YYYY-MM-DD HH:MM" UTC (matches native format_ban_date).
  function fmtDate(ms) {
    var n = Number(ms);
    if (!n || n <= 0) return T('chat.game_admin.date_unknown');
    try { return new Date(n).toISOString().slice(0, 16).replace('T', ' '); }
    catch (e) { return T('chat.game_admin.date_unknown'); }
  }

  // Render window.gameBans into the list. createElement + textContent only, so a
  // hostile reason/key string can never inject HTML.
  function renderGameAdminList() {
    var list = document.getElementById('gameadmin-list');
    if (!list) return; // overlay not open
    var bans = Array.isArray(window.gameBans) ? window.gameBans : [];
    var countEl = document.getElementById('gameadmin-count');
    if (countEl) countEl.textContent = T('chat.game_admin.banned_count', { n: bans.length });
    list.textContent = '';
    if (!bans.length) {
      var empty = document.createElement('p');
      empty.className = 'gameadmin-hint';
      empty.textContent = T('chat.game_admin.banned_none');
      list.appendChild(empty);
      return;
    }
    bans.forEach(function (b) {
      var row = document.createElement('div');
      row.className = 'gameadmin-row';

      var key = document.createElement('span');
      key.className = 'ga-key';
      key.textContent = shortKey(b.public_key);
      key.title = b.public_key || '';
      row.appendChild(key);

      var reason = document.createElement('span');
      reason.className = 'ga-reason';
      reason.textContent = (b.reason && b.reason.trim()) ? b.reason : T('chat.game_admin.no_reason');
      row.appendChild(reason);

      var date = document.createElement('span');
      date.className = 'ga-date';
      date.textContent = fmtDate(b.banned_at);
      row.appendChild(date);

      var unban = document.createElement('button');
      unban.className = 'gameadmin-unban-btn';
      unban.textContent = T('server_settings.page.unban');
      unban.setAttribute('data-key', b.public_key || '');
      unban.addEventListener('click', function () {
        sendGameUnban(b.public_key);
        setStatus(T('chat.game_admin.unban_sent'));
      });
      row.appendChild(unban);

      list.appendChild(row);
    });
  }

  // The relay's game_admin_error and game_admin_notice words, marked as the server's on every route:
  // in this window's status line and in the chat alike, never the app's own voice (the owner
  // branch's seventh review, H1 (c): a system frame "__game__:{game_admin_error}" drew the relay's
  // text unmarked for anyone, admin or not). Nothing is drawn for an empty message.
  function showGameAdminError(msg) {
    var words = String(msg == null ? '' : msg).replace(/\s+/g, ' ').trim();
    if (!words) { console.warn('game admin frame with no words'); return; }
    var el = document.getElementById('gameadmin-status');
    if (el) { el.textContent = i18n.t('chat.from_server', { text: words }); }
    else if (typeof addServerMessage === 'function') { addServerMessage(words); }
    else { console.warn('game_admin_error:', words); }
  }

  function openGameAdminModal() {
    // Never build the panel for a non-admin, so ban data never enters the DOM.
    if (!gameAdminAmAdmin()) {
      if (typeof addSystemMessage === 'function') addSystemMessage(T('chat.game_admin.admins_only'));
      return;
    }
    var overlay = document.getElementById('gameadmin-overlay') || buildOverlay();
    overlay.classList.add('open');
    setStatus('');
    renderGameAdminList();          // paint whatever we already have
    renderGameAdminClock();
    renderGameAdminFleet();
    sendGameBannedListRequest();    // then refresh from the relay
    // The server's settings, for the clock's speed (the relay answers with server_settings_state).
    if (typeof ws !== 'undefined' && ws && ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify({ type: 'server_settings_request' }));
    }
  }

  function closeGameAdminModal() {
    var overlay = document.getElementById('gameadmin-overlay');
    if (overlay) overlay.classList.remove('open');
  }

  // Expose the hooks app.js + the command palette call.
  window.openGameAdminModal = openGameAdminModal;
  window.closeGameAdminModal = closeGameAdminModal;
  window.renderGameAdminList = renderGameAdminList;
  window.renderGameAdminClock = renderGameAdminClock;
  window.renderGameAdminFleet = renderGameAdminFleet;
  window.showGameAdminError = showGameAdminError;
})();
