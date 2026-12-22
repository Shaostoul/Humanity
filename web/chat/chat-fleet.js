// Your fleet ledger (2026-10-04): the web's read-only mirror of the game's Inventory > The fleet
// (the native original is src/gui/pages/fleet_ledger.rs draw_section).
//
// The operator: "we'll say the fleet has unlimited of everything and just track what they player
// uses and contributes. That way they can be in the red or black so they can gauge what they're
// actually using/contributing." The server keeps each player's ledger: meals taken from the ship's
// stores and power from the ship's reactor (used), items given at a fleet store and power sent
// back (given). The ledger is the server's record, so this browser, signed in as the player, can
// show it with no game world. Taking a meal and giving stay in the game, because they happen at a
// store in the shared world. (The review of 2026-10-04, finding 14: the reason given before, that
// the web has no game world, was true of giving and never of reading.)
//
// Transport: the chat's own signed-in socket. Sends game_fleet_ledger_request; app.js hands the
// relay's game_fleet_ledger (a __game__ private message) to renderFleetLedger. The relay builds the
// ledger from the socket's own key alone, so only the player's own ledger is ever shown here.
// Reached from the command palette ("Your fleet ledger", data/commands.json openFleetLedger).

(function () {
  'use strict';

  // The same sentences as the native panel, by key (chat.fleet_ledger in data/i18n/en.json): a
  // native test reads those words, and this file for the keys. Each supply mode's sentence:
  var SUPPLY = { unlimited: 'chat.fleet_ledger.unlimited', stocked: 'chat.fleet_ledger.stocked' };

  // Credits as the game writes them (native credits()): whole numbers bare, else one decimal.
  function credits(v) { return (Math.abs(v - Math.round(v)) < 0.05 ? String(Math.round(v)) : v.toFixed(1)) + ' CR'; }

  // The headline, as native standing_sentence: a difference that prints as 0 CR reads even.
  // {words, tone}: the tone ('black', 'red' or '') colours it, decided here and never read back
  // out of the words, which are in the person's own language.
  function standingLine(l) {
    var used = l.used_value || 0, given = l.contributed_value || 0;
    var diff = Math.abs(given - used);
    if (used === 0 && given === 0) return { words: i18n.t('chat.fleet_ledger.nothing_yet'), tone: '' };
    if (credits(diff) !== '0 CR' && l.standing === 'black') return { words: i18n.t('chat.fleet_ledger.black', { amount: credits(diff) }), tone: 'black' };
    if (credits(diff) !== '0 CR' && l.standing === 'red') return { words: i18n.t('chat.fleet_ledger.red', { amount: credits(diff) }), tone: 'red' };
    return { words: i18n.t('chat.fleet_ledger.even'), tone: '' };
  }

  // How many of a thing, as native amount_text (a material counted in grams by its weight).
  function amountText(q, unit, name, id) {
    if (name && Amount.inGrams(id)) return Amount.amount(id, q) + ' ' + name;
    var n = Math.abs(q - Math.round(q)) < 1e-6 ? String(Math.round(q)) : q.toFixed(2);
    if (name) return n + ' ' + name;
    var one = Math.abs(q - 1) < 1e-6;
    if (unit === 'meal') return i18n.tn('chat.fleet_ledger.meals', one ? 1 : n);
    if (unit === '') return i18n.tn('chat.fleet_ledger.items', one ? 1 : n);
    return n + ' ' + unit;
  }

  // "Day N (YYYY-MM-DD)": the game day and the real date, no finer (the server keeps no finer).
  function whenText(gameTime, realDay) {
    var day = Math.floor((gameTime || 0) / 86400) + 1;
    var date = new Date((realDay || 0) * 86400000).toISOString().slice(0, 10);
    return i18n.t('chat.fleet_ledger.when', { day: day, date: date });
  }

  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined) e.textContent = text;
    return e;
  }

  // Static structure only (no user content), so innerHTML here is safe; the ledger's rows are
  // built with createElement + textContent in renderFleetLedger.
  function buildOverlay() {
    var overlay = document.createElement('div');
    overlay.id = 'fleet-overlay';
    overlay.className = 'profile-modal-overlay';
    overlay.innerHTML =
      '<div class="profile-modal" role="dialog" data-i18n-aria-label="chat.fleet_ledger.title">' +
      '  <button class="close-btn" id="fleet-close" data-i18n-aria-label="common.close">&times;</button>' +
      '  <h2 data-i18n="chat.fleet_ledger.title"></h2>' +
      '  <p class="gameadmin-hint" id="fleet-intro" data-i18n="chat.fleet_ledger.intro"></p>' +
      '  <p class="gameadmin-hint" id="fleet-power-note" data-i18n="chat.fleet_ledger.power_note"></p>' +
      '  <div id="fleet-body"></div>' +
      '  <p class="gameadmin-hint" data-i18n="chat.fleet_ledger.in_game_note"></p>' +
      '  <div class="gameadmin-toolbar"><button class="gameadmin-refresh-btn" id="fleet-refresh" data-i18n="common.refresh"></button></div>' +
      '  <div class="gameadmin-status" id="fleet-status"></div>' +
      '</div>';
    document.body.appendChild(overlay);
    i18n.apply(overlay);
    overlay.querySelector('#fleet-close').addEventListener('click', closeFleetLedger);
    overlay.addEventListener('click', function (e) { if (e.target === overlay) closeFleetLedger(); });
    overlay.querySelector('#fleet-refresh').addEventListener('click', requestLedger);
    return overlay;
  }

  function setStatus(t) { var s = document.getElementById('fleet-status'); if (s) s.textContent = t || ''; }

  function requestLedger() {
    if (typeof ws === 'undefined' || !ws || ws.readyState !== WebSocket.OPEN) { setStatus(i18n.t('world_clock.not_connected')); return; }
    ws.send(JSON.stringify({ type: 'game_fleet_ledger_request' }));
    setStatus(i18n.t('chat.fleet_ledger.asking'));
  }

  // Paint the ledger app.js last received (window.fleetLedger): the headline, the totals, power's
  // share, the supply mode, each kind, the newest lines.
  function renderFleetLedger() {
    var body = document.getElementById('fleet-body');
    if (!body) return; // window not built yet
    var l = window.fleetLedger;
    body.textContent = '';
    if (!l) { body.appendChild(el('p', 'gameadmin-hint', i18n.t('chat.fleet_ledger.no_server'))); return; }
    if (l.error) { setStatus(i18n.t('chat.fleet_ledger.not_read')); return; }
    setStatus('');
    var head = standingLine(l);
    body.appendChild(el('h3', 'fleet-headline ' + head.tone, head.words));
    body.appendChild(el('p', 'fleet-totals', i18n.t('chat.fleet_ledger.totals', { used: credits(l.used_value || 0), given: credits(l.contributed_value || 0) })));
    var pu = 0, pg = 0;
    (l.kinds || []).forEach(function (k) {
      if (String(k.kind).indexOf('power') !== 0) return;
      if (k.direction === 'used') pu += k.value || 0; else pg += k.value || 0;
    });
    if (pu > 0 || pg > 0) body.appendChild(el('p', 'gameadmin-hint', i18n.t('chat.fleet_ledger.power', { used: credits(pu), given: credits(pg) })));
    var supply = typeof window.fleetSupplyMode === 'string' ? window.fleetSupplyMode : l.supply;
    body.appendChild(el('p', 'gameadmin-hint', i18n.t(SUPPLY[supply] || SUPPLY.unlimited)));
    if ((l.kinds || []).length) {
      body.appendChild(el('h3', 'gameadmin-section', i18n.t('chat.fleet_ledger.by_kind')));
      var t = el('table', 'fleet-table');
      l.kinds.forEach(function (k) {
        var tr = el('tr');
        tr.appendChild(el('td', '', k.label));
        tr.appendChild(el('td', 'fleet-muted', amountText(k.quantity || 0, k.unit || '', null)));
        var used = k.direction === 'used';
        tr.appendChild(el('td', used ? 'fleet-used' : 'fleet-given', i18n.t(used ? 'chat.fleet_ledger.used' : 'chat.fleet_ledger.given', { worth: credits(k.value || 0) })));
        t.appendChild(tr);
      });
      body.appendChild(t);
    }
    if ((l.recent || []).length) {
      body.appendChild(el('h3', 'gameadmin-section', i18n.t('chat.fleet_ledger.newest')));
      var r = el('table', 'fleet-table');
      l.recent.forEach(function (line) {
        var tr = el('tr');
        var used = line.direction === 'used';
        tr.appendChild(el('td', 'fleet-muted', whenText(line.game_time, line.real_day)));
        tr.appendChild(el('td', '', line.label));
        tr.appendChild(el('td', 'fleet-muted', amountText(line.quantity || 0, line.unit || '', line.item_name, line.item_id)));
        tr.appendChild(el('td', used ? 'fleet-used' : 'fleet-given', (used ? '-' : '+') + credits(line.value || 0)));
        r.appendChild(tr);
      });
      body.appendChild(r);
    }
  }

  function openFleetLedger() {
    var overlay = document.getElementById('fleet-overlay') || buildOverlay();
    overlay.classList.add('open');
    renderFleetLedger();
    requestLedger();
  }

  function closeFleetLedger() {
    var overlay = document.getElementById('fleet-overlay');
    if (overlay) overlay.classList.remove('open');
  }

  window.openFleetLedger = openFleetLedger;
  window.closeFleetLedger = closeFleetLedger;
  window.renderFleetLedger = renderFleetLedger;
})();
