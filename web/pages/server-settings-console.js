/**
 * The Server settings page's console on the server's action registry (2026-10-22;
 * docs/design/in-app-ops.md). Four panels, the web mirror of the desktop
 * app's Server Settings (src/gui/pages/server_settings/):
 *
 *  - Alert channels: where this server's warnings go (alerts.*). The first
 *    panel that writes. An address or token is typed once and never shown
 *    whole again: the server answers with its host and last characters.
 *  - Federation: peers, trust, paused or linked, when last heard from, and
 *    which channels travel (federation.*).
 *  - Every admin action: drawn from the server's own list
 *    (GET /api/admin/actions), so an action added to the registry appears
 *    here with no change to this file. Runs through the registry, or types
 *    the chat command for one that is still a command.
 *  - The admin log (log.recent).
 *
 * The words are the desktop panels', by key, and the controls the shared ones (web/shared/theme.css).
 * Every action goes through HosAdminActions.adminRun (/shared/admin-actions.js):
 * POST /api/admin/actions/run, signed with this browser's Dilithium3 key.
 * Everything from the server is put in the page as text, never as markup.
 */
(function () {
  'use strict';

  const A = window.HosAdminActions;
  const t = function (key, vars) { return window.i18n.t(key, vars); };
  const hint = function (node, key) { return window.i18n.hint(node, key); };

  // ── Small DOM helpers (text only) ──

  function el(tag, attrs, kids) {
    const n = document.createElement(tag);
    for (const k in (attrs || {})) {
      if (k === 'text') n.textContent = attrs[k];
      else if (k === 'cls') n.className = attrs[k];
      else n.setAttribute(k, attrs[k]);
    }
    for (const c of (kids || [])) if (c) n.appendChild(c);
    return n;
  }
  /** A shared button: its look, its words and its hint by key, what it does. */
  function btn(kind, key, hintKey, onClick) {
    const n = hint(el('button', { type: 'button', cls: 'hos-button ' + kind, text: t(key) }), hintKey);
    n.addEventListener('click', onClick);
    return n;
  }
  /** A text box, its placeholder and hint by key. */
  function box(type, placeholder, hintKey) {
    return hint(el('input', { type: type, cls: 'hos-text', placeholder: placeholder, 'aria-label': placeholder, autocomplete: 'off' }), hintKey);
  }
  /** What a button that asks first is asking, kept while its panel is drawn again. */
  let asking = null;
  /** A button that asks once more before it acts: pressed, it gives way to the question and Cancel. */
  function askFirst(id, words, really, cancelHint, onYes) {
    const span = el('span', { cls: 'srv-row' });
    const draw = function () {
      span.textContent = '';
      if (asking !== id) { span.appendChild(btn('ghost', words[0], words[1], function () { asking = id; draw(); span.lastChild.focus(); })); return; }
      span.appendChild(btn('danger', really[0], really[1], function () { asking = null; onYes(); }));
      span.appendChild(btn('secondary', 'common.cancel', cancelHint, function () { asking = null; draw(); }));
    };
    draw();
    return span;
  }
  function small(words) { return el('p', { cls: 'srv-small', text: words }); }
  function status(id, words, ok) {
    const s = document.getElementById(id);
    if (!s) return;
    s.textContent = words || '';
    s.className = 'srv-status' + (words ? (ok ? ' ok' : ' err') : '');
  }
  /** Run an action, put its sentence in `statusId`, hand the answer to `then`. */
  async function run(action, inputs, statusId, then, confirm) {
    status(statusId, t('server_admin_page.working'), true);
    try {
      const res = await A.adminRun(action, inputs, confirm);
      // A list answers with what the panel then draws, so its sentence would only repeat it.
      status(statusId, action.endsWith('.list') ? '' : (res.message || t('server_settings.admin_api.done')), true);
      if (then) then(res);
      if (logOpen && !action.endsWith('.list') && action !== 'log.recent') loadLog();
      return res;
    } catch (e) {
      status(statusId, e && e.message ? e.message : String(e), false);
      return null;
    }
  }

  // ── Alert channels ──

  const KINDS = ['ntfy', 'discord', 'webhook', 'telegram'];
  /** A kind as people read it: each service's own name, a webhook in words (alerts.rs kind_words). */
  function kindWords(kind) {
    return { discord: 'Discord', telegram: 'Telegram', webhook: t('server_settings.alerts.kind_webhook') }[kind] || kind;
  }
  /** What an address of each kind looks like. */
  function addressHint(kind) {
    if (kind === 'telegram') return t('server_settings.alerts.telegram_placeholder');
    return { ntfy: 'https://ntfy.sh/a-long-random-name', discord: 'https://discord.com/api/webhooks/...' }[kind] || 'https://hooks.example.com/...';
  }

  /** Which channel's change form is open. */
  let editing = null;
  let alertsView = null;

  function renderAlerts(view) {
    const list = document.getElementById('alerts-list');
    if (!list) return;
    alertsView = view;
    list.textContent = '';
    const channels = (view && view.channels) || [];
    if (!channels.length) list.appendChild(small(t('server_settings.alerts.none_yet')));
    const drawn = function (r) { renderAlerts(r.data); };
    channels.forEach(function (ch) {
      const i = ch.index;
      const on = hint(el('input', { type: 'checkbox', cls: 'hos-check', 'aria-label': ch.label }), 'server_settings.alerts.enabled_hint');
      on.checked = !!ch.enabled;
      on.addEventListener('change', function () { run('alerts.set_enabled', { index: i, enabled: on.checked }, 'alerts-status', drawn); });
      let where = A.adminMaskedWords(ch.address);
      if (ch.kind === 'telegram') where = t('server_settings.alerts.telegram_where', { address: where, chat: A.adminMaskedWords(ch.chat_id) });
      list.appendChild(el('div', { cls: 'srv-row' }, [
        on,
        el('span', { cls: 'srv-name', text: ch.label }),
        el('span', { cls: 'srv-small', text: kindWords(ch.kind) }),
        el('span', { cls: 'srv-small', text: where }),
        btn('ghost', 'server_settings.alerts.send_test', 'server_settings.alerts.send_test_hint', function () { run('alerts.test', { index: i }, 'alerts-status'); }),
        btn('ghost', 'server_settings.alerts.change', 'server_settings.alerts.change_hint', function () { editing = i; renderAlerts(alertsView); }),
        askFirst('alerts.remove:' + i, ['server_settings.alerts.remove', 'server_settings.alerts.remove_hint'], ['server_settings.alerts.really_remove', 'server_settings.alerts.really_remove_hint'], 'server_settings.alerts.cancel_hint', function () {
          run('alerts.remove', { index: i }, 'alerts-status', drawn);
        }),
      ]));
      if (editing !== i) return;
      const label = box('text', t('server_settings.alerts.new_name'), 'server_settings.alerts.new_name_hint');
      const addr = box('password', t('server_settings.alerts.new_address'), 'server_settings.alerts.new_address_hint');
      const chat = ch.kind === 'telegram' ? box('text', t('server_settings.alerts.new_chat'), 'server_settings.alerts.new_chat_hint') : null;
      list.appendChild(el('div', { cls: 'srv-row srv-under' }, [
        label, addr, chat,
        btn('primary', 'common.save', 'server_settings.alerts.save_hint', function () {
          const inputs = { index: i };
          if (label.value.trim()) inputs.label = label.value.trim();
          if (addr.value.trim()) inputs.address = addr.value.trim();
          if (chat && chat.value.trim()) inputs.chat_id = chat.value.trim();
          run('alerts.update', inputs, 'alerts-status', function (r) { editing = null; drawn(r); });
        }),
        btn('secondary', 'common.cancel', 'server_settings.alerts.cancel_edit_hint', function () { editing = null; renderAlerts(alertsView); }),
      ]));
    });
  }

  function wireAlertsAdd() {
    const kind = document.getElementById('alert-add-kind');
    const label = document.getElementById('alert-add-label');
    const addr = document.getElementById('alert-add-address');
    const chat = document.getElementById('alert-add-chat');
    if (!kind) return;
    KINDS.forEach(function (k) { kind.appendChild(el('option', { value: k, text: kindWords(k) })); });
    const sync = function () {
      addr.placeholder = addressHint(kind.value);
      chat.hidden = kind.value !== 'telegram';
    };
    kind.addEventListener('change', sync);
    sync();
    document.getElementById('alert-add-btn').addEventListener('click', function () {
      const inputs = { kind: kind.value, address: addr.value.trim(), enabled: true };
      if (label.value.trim()) inputs.label = label.value.trim();
      if (kind.value === 'telegram' && chat.value.trim()) inputs.chat_id = chat.value.trim();
      if (!inputs.address) { status('alerts-status', t('server_admin_page.address_needed'), false); return; }
      run('alerts.add', inputs, 'alerts-status', function (r) {
        addr.value = '';
        label.value = '';
        chat.value = '';
        renderAlerts(r.data);
      });
    });
    document.getElementById('alerts-refresh').addEventListener('click', loadAlerts);
  }

  function loadAlerts() {
    run('alerts.list', {}, 'alerts-status', function (r) { renderAlerts(r.data); });
  }

  // ── Flood defense (2026-11-27, docs/design/flood-defense.md; the desktop's twin is
  // src/gui/pages/server_settings/flood.rs, the same fields in the same order) ──

  const FLOOD_LIMITS = ['reserved_percent', 'opening_per_address', 'sign_ins_per_minute_per_address', 'known_after_days', 'attack_sign_ins_per_minute', 'puzzle_bits', 'puzzle_max_bits', 'new_accounts_per_hour', 'new_accounts_most_per_hour'];
  // The owner's allowance is no limit, always, and has no row (flood.rs Tier::SETTABLE).
  const FLOOD_TIERS = ['new', 'member', 'verified', 'mod', 'admin'];

  /** A number box showing the server's number in grey; empty keeps it. */
  function floodBox(now, hintKey) {
    return hint(el('input', { type: 'number', min: '0', cls: 'hos-text srv-number', placeholder: now === undefined || now === null ? '' : String(now) }), hintKey);
  }

  /** The typed boxes as registry inputs: only whole numbers, by name. */
  function floodTyped(boxes) {
    const out = {};
    for (const name in boxes) {
      const v = boxes[name].value.trim();
      if (/^\d+$/.test(v)) out[name] = Number(v);
    }
    return out;
  }

  /** How many can be connected: what the server found by itself, and the owner's own number in its place. */
  function floodRoom(box, view, drawn) {
    const room = view.room || {}, fixed = view.settings.connections || 0, found = room.found || 0;
    const n = function (v) { return Number(v || 0).toLocaleString('en-US'); };
    const by = t('flood.room_by_' + (['memory', 'open_files'].indexOf(room.by) < 0 ? 'not_known' : room.by));
    const send = function (most) { run('flood.connections', { most: most }, 'flood-status', drawn); };
    box.appendChild(hint(el('h3', { text: t('flood.room_title') }), 'flood.room_hint'));
    box.appendChild(small(t(fixed ? 'flood.room_fixed' : 'flood.room_found', { connected: n(room.connected), most: n(fixed), found: n(found), by: by })));
    if (fixed > found) box.appendChild(el('p', { cls: 'srv-status err', text: t('flood.room_over') }));
    const boxes = { most: floodBox(fixed || found, 'flood.room_most_hint') };
    const other = fixed ? btn('secondary', 'flood.room_let_it', 'flood.room_let_it_hint', function () { send(0); })
      : btn('secondary', 'flood.room_fix_found', 'flood.room_fix_found_hint', function () { send(found); });
    if (!fixed) other.textContent = t('flood.room_fix_found', { found: n(found) });
    box.appendChild(el('div', { cls: 'srv-row' }, [
      el('label', { cls: 'srv-row' }, [el('span', { text: t('flood.room_most') }), boxes.most]),
      btn('primary', 'flood.room_fix', 'flood.room_fix_hint', function () { const typed = floodTyped(boxes); if ('most' in typed) send(typed.most); }),
      other,
    ]));
  }

  function renderFlood(view) {
    const box = document.getElementById('flood-view');
    if (!box || !view || !view.settings) return;
    box.textContent = '';
    const a = view.attack || {}, s = view.slots || {}, c = view.counts || {}, set = view.settings;
    box.appendChild(el('p', { cls: a.on ? 'srv-status err' : 'srv-small', text: a.on ? t('flood.on', { bits: a.puzzle_bits }) : t('flood.off') }));
    if (a.why) box.appendChild(small(a.why));
    box.appendChild(small(t('flood.slots', { newcomers: s.newcomers || 0, known: s.known || 0, opening: s.opening || 0, max: s.max || 0, reserved: s.reserved || 0 })));
    box.appendChild(small(t('flood.counts', { asked: c.puzzles_asked || 0, answered: c.puzzles_answered || 0, refused: c.puzzles_refused || 0, no_room: c.refused_no_room || 0, held: c.messages_held || 0 })));
    const drawn = function (r) { renderFlood(r.data); };
    floodRoom(box, view, drawn);
    // The attack switch.
    const sw = el('div', { cls: 'srv-row' }, [el('span', { text: t('flood.switch_label') })]);
    ['auto', 'on', 'off'].forEach(function (k) {
      const b = btn('secondary' + (set.attack === k ? ' active' : ''), 'flood.switch_' + k, 'flood.switch_' + k + '_hint', function () { run('flood.attack', { switch: k }, 'flood-status', drawn); });
      b.setAttribute('aria-pressed', String(set.attack === k));
      sw.appendChild(b);
    });
    box.appendChild(sw);
    // The shared limits.
    box.appendChild(el('h3', { text: t('flood.limits_title') }));
    box.appendChild(small(t('flood.limits_hint')));
    const crowd = hint(el('input', { type: 'checkbox', cls: 'hos-check' }), 'flood.crowd_at_one_address_hint');
    crowd.checked = set.crowd_at_one_address === true;
    crowd.addEventListener('change', function () { run('flood.limits', { crowd_at_one_address: crowd.checked }, 'flood-status', drawn); });
    box.appendChild(el('label', { cls: 'srv-row' }, [crowd, el('span', { text: t('flood.crowd_at_one_address') })]));
    const limitBoxes = {};
    const limits = el('div', { cls: 'srv-fields' });
    FLOOD_LIMITS.forEach(function (name) {
      limitBoxes[name] = floodBox(set[name], 'flood.' + name + '_hint');
      limits.appendChild(el('label', {}, [el('span', { text: t('flood.' + name) }), limitBoxes[name]]));
    });
    box.appendChild(limits);
    box.appendChild(el('div', { cls: 'srv-row' }, [btn('primary', 'flood.save_limits', 'flood.save_limits_hint', function () { run('flood.limits', floodTyped(limitBoxes), 'flood-status', drawn); })]));
    // Each tier's allowance.
    box.appendChild(el('h3', { text: t('flood.allowances_title') }));
    box.appendChild(small(t('flood.allowances_intro')));
    const allowances = set.allowances || {};
    FLOOD_TIERS.forEach(function (tier) {
      const now = allowances[tier] || {};
      const boxes = { sign_ins_per_minute: floodBox(now.sign_ins_per_minute, 'flood.sign_ins_hint'), messages_per_minute: floodBox(now.messages_per_minute, 'flood.messages_hint') };
      box.appendChild(el('div', { cls: 'srv-row srv-tier' }, [
        el('span', { cls: 'srv-name', text: t('flood.tier_' + tier) }),
        el('label', { cls: 'srv-row' }, [el('span', { cls: 'srv-small', text: t('flood.col_sign_ins') }), boxes.sign_ins_per_minute]),
        el('label', { cls: 'srv-row' }, [el('span', { cls: 'srv-small', text: t('flood.col_messages') }), boxes.messages_per_minute]),
        btn('secondary', 'flood.save_tier', 'flood.save_tier_hint', function () {
          const inputs = floodTyped(boxes);
          inputs.tier = tier;
          run('flood.allowance', inputs, 'flood-status', drawn);
        }),
      ]));
    });
  }

  function loadFlood() {
    run('flood.status', {}, 'flood-status', function (r) { status('flood-status', '', true); renderFlood(r.data); });
  }

  // ── The line for the shared world (2026-12-23, docs/design/flood-defense.md section 15; the desktop's
  // twin is src/gui/pages/server_settings/world_line.rs, the same fields in the same order) ──

  const LINE_NUMBERS = ['people', 'visitors_share_percent', 'sent_out_minutes', 'address_share_percent', 'friends_share_percent', 'turn_seconds', 'kept_minutes', 'app_minutes', 'idle_minutes_in_line', 'idle_minutes_always'];
  const LINE_SWITCHES = ['staff_go_ahead', 'members_go_ahead'];
  const LINE_WHO = ['verified', 'visitors', 'everybody', 'nobody'];

  /** Who asks to be let in (src/relay/world_asks.rs `list`): name, when and what they wrote, with what an admin can do about each. */
  function lineAsks(asks, drawn) {
    const first = (asks && asks.first) || [], of = (asks && asks.of) || 0;
    if (!first.length) return [small(t('line_admin.asks_none'))];
    const rows = first.map(function (ask) {
      const act = function (action, key) { return btn('secondary', key, key + '_hint', function () { run(action, { who: ask.who }, 'line-status', drawn); }); };
      return el('div', { cls: 'srv-row' }, [el('strong', { text: ask.name || t('line_admin.ask_nameless') }), small(A.adminTimeAgo(ask.at * 1000)), el('span', { text: ask.found }),
        act('line.let_in', 'line_admin.ask_let_in'), act('line.ask_away', 'line_admin.ask_away')]);
    });
    return [el('p', { text: t('line_admin.asks_title', { n: of }) }), ...rows, of > first.length ? small(t('line_admin.asks_more', { n: of - first.length })) : null];
  }

  function renderLine(view) {
    const box = document.getElementById('line-view');
    if (!box || !view || !view.rules) return;
    const drawn = function (r) { renderLine(r.data); };
    const boxes = {};
    const numbers = el('div', { cls: 'srv-fields' }, LINE_NUMBERS.map(function (name) {
      boxes[name] = floodBox(view.rules[name], 'line_admin.' + name + '_hint');
      return el('label', {}, [el('span', { text: t('line_admin.' + name) }), boxes[name]]);
    }));
    const switches = LINE_SWITCHES.map(function (name) {
      const on = hint(el('input', { type: 'checkbox', cls: 'hos-check' }), 'line_admin.' + name + '_hint');
      on.checked = view.rules[name] === true;
      on.addEventListener('change', function () { run('line.set', { [name]: on.checked }, 'line-status', drawn); });
      return el('label', { cls: 'srv-row' }, [on, el('span', { text: t('line_admin.' + name) })]);
    });
    const save = btn('primary', 'line_admin.save', 'line_admin.save_hint', function () { run('line.set', floodTyped(boxes), 'line-status', drawn); });
    const room = view.full === true ? [small(t('line_admin.room_full'))] : Number.isInteger(view.room_now) ? [small(t('line_admin.room', { people: view.room_now }))] : [];
    const getting = view.getting_app > 0 ? [small(t('line_admin.getting_app', { people: view.getting_app }))] : [];
    const fewer = Number.isInteger(view.people_now) ? [small(t('line_admin.traffic_fewer', { people: view.people_now }))] : [];
    const asks = ['verified', 'visitors'].includes(view.rules.who) ? lineAsks(view.asks, drawn).filter(Boolean) : [];
    const otherShip = view.other_ship ? [el('p', { cls: 'warn', text: t('line_admin.other_ship', { version: view.other_ship }) })] : [];
    const visitors = view.visitors > 0 ? [small(t('line_admin.visitors_now', { n: view.visitors }))] : [];
    const choice = hint(el('select', { cls: 'hos-select' }, LINE_WHO.map(function (who) {
      const one = el('option', { text: t('line_admin.who_' + who) });
      one.value = who;
      return one;
    })), 'line_admin.who_hint');
    choice.value = view.rules.who;
    choice.addEventListener('change', function () { run('line.set', { who: choice.value }, 'line-status', drawn); });
    const who = [el('label', { cls: 'srv-row' }, [el('span', { text: t('line_admin.who') }), choice]), small(t('line_admin.who_' + view.rules.who + '_is'))];
    box.replaceChildren(...otherShip, el('p', { text: t('line_admin.now', { inside: view.in_world || 0, waiting: view.waiting || 0 }) }), ...visitors, ...getting, ...room, ...fewer, ...who, ...asks, small(t('line_admin.cost')),
      numbers, ...switches, small(t('line_admin.empty_keeps')), el('div', { cls: 'srv-row' }, [save]));
  }

  function loadLine() {
    run('line.status', {}, 'line-status', function (r) { status('line-status', '', true); renderLine(r.data); });
  }

  // ── Traffic this month (2026-12-23, docs/design/flood-defense.md section 17; the desktop's twin is
  // src/gui/pages/server_settings/traffic.rs, the same sentences and fields in the same order) ──

  const TRAFFIC_NUMBERS = ['allowance_gb', 'begins_on', 'used_gb'];

  /** What the server says of its month, in sentences: how much is used, how long it lasts, what it does about it. */
  function trafficSentences(view) {
    const date = window.HosWorldLine.dateWords.bind(null, window.i18n), ends = date(view.ends);
    const says = [];
    if (typeof view.percent === 'number') {
      says.push(t('traffic_admin.used_of', { used: view.used_gb, allowed: view.rules.allowance_gb, percent: view.percent, date: ends }));
      says.push(view.lasts === 'until' ? t('traffic_admin.lasts_until', { date: date(view.until) }) : t(view.lasts ? 'traffic_admin.lasts_month' : 'traffic_admin.lasts_unknown'));
    } else says.push(t('traffic_admin.used', { used: view.used_gb, date: ends }));
    if (view.people === 0) says.push(t('traffic_admin.closed', { date: ends }));
    else if (view.people) says.push(t('traffic_admin.fewer', { people: view.people }));
    if (typeof view.person_kb_s === 'number') says.push(t('traffic_admin.person', { kb: view.person_kb_s }));
    says.push(t(view.counts === 'machine' ? 'traffic_admin.counts_machine' : 'traffic_admin.counts_server'));
    return says;
  }

  function renderTraffic(view) {
    const box = document.getElementById('traffic-view');
    if (!box || !view || !view.rules) return;
    const drawn = function (r) { renderTraffic(r.data); };
    const boxes = {};
    const numbers = el('div', { cls: 'srv-fields' }, TRAFFIC_NUMBERS.map(function (name) {
      boxes[name] = floodBox(name === 'used_gb' ? Math.round(view.used_gb) : view.rules[name], 'traffic_admin.' + name + '_hint');
      return el('label', {}, [el('span', { text: t('traffic_admin.' + name) }), boxes[name]]);
    }));
    const incoming = hint(el('input', { type: 'checkbox', cls: 'hos-check' }), 'traffic_admin.count_incoming_hint');
    incoming.checked = view.rules.count_incoming === true;
    incoming.addEventListener('change', function () { run('traffic.set', { count_incoming: incoming.checked }, 'traffic-status', drawn); });
    const save = btn('primary', 'line_admin.save', 'line_admin.save_hint', function () { run('traffic.set', floodTyped(boxes), 'traffic-status', drawn); });
    box.replaceChildren(...trafficSentences(view).map(function (words, n) { return n ? small(words) : el('p', { text: words }); }),
      numbers, el('label', { cls: 'srv-row' }, [incoming, el('span', { text: t('traffic_admin.count_incoming') })]), small(t('line_admin.empty_keeps')), el('div', { cls: 'srv-row' }, [save]));
  }

  function loadTraffic() {
    run('traffic.status', {}, 'traffic-status', function (r) { status('traffic-status', '', true); renderTraffic(r.data); });
  }

  // ── All our servers (2027-01-01; the desktop's twin is src/gui/pages/server_settings/all_servers.rs: the same columns, the
  // same numbers from which something counts as a fault, the same sentences). A browser may not ask another server, so what
  // one tells only its own admins is a dash here, and its name leads to its own page. ──

  const DISK_FULL = 90, MEMORY_FULL = 92, CERTIFICATE_DAYS = 14, BACKUP_S = 7 * 60 * 60;

  /** A time gone by in round words: "40 minutes", "2 hours", "3 days" (overview.rs `age_words`). */
  function ageWords(secs) {
    const m = Math.max(1, Math.floor(secs / 60));
    return window.HosKeepTime.words(m < 60 ? m : m < 2880 ? Math.floor(m / 60) * 60 : Math.floor(m / 1440) * 1440);
  }

  /** One server of `system.servers`, as far as it was told; null is "nobody told", and never a zero. */
  function serverLine(row) {
    const s = row.system || {}, memory = s.memory, days = row.certificate_days;
    const number = function (n) { return typeof n === 'number' ? n : null; };
    return { name: row.name, here: row.here === true, does: row.does || '', up: row.up === true, people: number(row.people), version: s.version || null, disk: number(s.disk && s.disk.used_pct),
      memory: memory && memory.total_mb ? Math.floor(memory.used_mb * 100 / memory.total_mb) : null, certificate: number(days) === null ? null : Math.max(0, days),
      names: row.names || 0, astray: row.astray || [], backup: number(s.backup && s.backup.newest_age_secs), told: !!row.system };
  }

  /** What is wrong with a server, a sentence each. */
  function serverFaults(l) {
    const server = l.name;
    if (!l.up) return [t('all_servers.wrong_down', { server: server })];
    const out = l.astray.map(function (name) { return t('all_servers.wrong_name', { name: name, server: server }); });
    if (l.certificate !== null && l.certificate < CERTIFICATE_DAYS) out.push(i18n.tn('all_servers.wrong_certificate', l.certificate, { server: server }));
    if (l.disk !== null && l.disk >= DISK_FULL) out.push(t('all_servers.wrong_disk', { n: l.disk, server: server }));
    if (l.memory !== null && l.memory >= MEMORY_FULL) out.push(t('all_servers.wrong_memory', { n: l.memory, server: server }));
    if (l.backup !== null && l.backup > BACKUP_S) out.push(t('all_servers.wrong_backup', { age: ageWords(l.backup), server: server }));
    if (l.backup === null && l.told) out.push(t('all_servers.wrong_no_backup', { server: server }));
    return out;
  }

  function renderServers(rows) {
    const box = document.getElementById('all-servers-view');
    if (!box) return;
    if (!rows.length) { box.replaceChildren(small(t('all_servers.in_no_list'))); return; }
    const lines = rows.map(serverLine);
    const cell = function (words, bad) { return el('td', { cls: bad ? 'err' : '', text: words === null ? '-' : String(words) }); };
    const percent = function (n) { return n === null ? null : n + '%'; };
    const head = el('tr', {}, ['server', 'up', 'people', 'version', 'disk', 'memory', 'certificate', 'names', 'backup'].map(function (k) { return el('th', { scope: 'col', text: t('all_servers.' + k) }); }));
    const body = lines.map(function (l) {
      const name = l.here ? el('span', { text: l.name }) : hint(el('a', { href: 'https://' + l.name + '/server-settings', text: l.name }), 'all_servers.open_hint');
      return el('tr', {}, [el('td', {}, [name]), cell(t(l.up ? 'all_servers.yes' : 'all_servers.no'), !l.up), cell(l.people), cell(l.version && 'v' + l.version), cell(percent(l.disk), l.disk !== null && l.disk >= DISK_FULL),
        cell(percent(l.memory), l.memory !== null && l.memory >= MEMORY_FULL), cell(l.certificate === null ? null : i18n.tn('all_servers.days', l.certificate), l.certificate !== null && l.certificate < CERTIFICATE_DAYS),
        cell(t('all_servers.names_right', { n: l.names - l.astray.length, all: l.names }), l.astray.length > 0), cell(l.backup === null ? null : ageWords(l.backup), l.backup === null ? l.told : l.backup > BACKUP_S)]);
    });
    const faults = [].concat.apply([], lines.map(serverFaults));
    box.replaceChildren(el('div', { cls: 'data-table-wrap' }, [el('table', { cls: 'data-table' }, [el('thead', {}, [head]), el('tbody', {}, body)])]),
      ...(faults.length ? faults.map(function (words) { return el('p', { cls: 'err', text: words }); }) : [el('p', { text: t('all_servers.all_well') })]),
      ...lines.map(function (l) { return small(t('all_servers.what_it_does', { server: l.name, does: l.does })); }),
      ...(lines.some(function (l) { return !l.told; }) ? [small(t('all_servers.ask_there'))] : []));
  }

  function loadServers() {
    run('system.servers', {}, 'all-servers-status', async function (r) {
      // What a server is for is words of the list, which is translated.
      const data = await i18n.texts('admin/servers.json', r.data || {});
      renderServers(data.servers || []);
    });
  }

  // ── Homes: open or not, the map of them, how long one is kept, whom one is held for and the numbers kept aside (2026-12-24,
  // docs/design/ship-homes-and-logistics.md questions 19 and 20; the desktop's twin is src/gui/pages/server_settings/homes.rs, the same fields) ──

  /** A held home as a person reads it: "2 Street 18, home 1"; what was typed for one this ship does not have. */
  function heldHome(h) {
    if (!h.number) return t('homes_admin.no_such_home', { home: h.home });
    return t(h.ring > 1 ? 'home_map.address_ring_home' : 'home_map.address_home', { address: h.address, ring: h.ring, n: h.number });
  }

  function renderHomes(view) {
    const box = document.getElementById('homes-view');
    if (!box || !view || !view.rules) return;
    const drawn = function (r) { renderHomes(r.data); };
    const switches = ['open', 'may_reset', 'map'].map(function (name) {
      const on = hint(el('input', { type: 'checkbox', cls: 'hos-check' }), 'homes_admin.' + name + '_hint');
      on.checked = view.rules[name] === true;
      on.addEventListener('change', function () { run('homes.set', { [name]: on.checked }, 'homes-status', drawn); });
      return el('label', { cls: 'srv-row' }, [on, el('span', { text: t('homes_admin.' + name) })]);
    });
    const boxes = { away_days: floodBox(view.rules.away_days, 'homes_admin.away_days_hint') };
    const save = btn('primary', 'line_admin.save', 'line_admin.save_hint', function () { run('homes.set', floodTyped(boxes), 'homes-status', drawn); });
    const hold = function (inputs) { run('homes.hold', inputs, 'homes-status', drawn); };
    const held = (view.held || []).map(function (h) {
      const words = t('homes_admin.held_row', { home: heldHome(h), person: h.person });
      return el('div', { cls: 'srv-row' }, [el('span', { text: words }), btn('secondary', 'homes_admin.let_go', 'homes_admin.let_go_hint', function () { hold({ home: h.home }); })]);
    });
    const who = {};
    const fields = el('div', { cls: 'srv-fields' }, ['home', 'person'].map(function (name) {
      who[name] = hint(el('input', { type: 'text', cls: 'hos-text' }), 'homes_admin.' + name + '_hint');
      return el('label', {}, [el('span', { text: t('homes_admin.' + name) }), who[name]]);
    }));
    const give = btn('secondary', 'homes_admin.hold', 'homes_admin.hold_hint', function () {
      const inputs = { home: who.home.value.trim(), person: who.person.value.trim() };
      if (inputs.home && inputs.person) hold(inputs);
    });
    const aside = hint(el('textarea', { cls: 'hos-text', rows: '3', 'aria-label': t('homes_admin.aside_title') }), 'homes_admin.aside_hint');
    aside.value = view.aside || '';
    const keep = btn('secondary', 'homes_admin.aside_keep', 'homes_admin.aside_keep_hint', function () { run('homes.aside', { numbers: aside.value.trim() }, 'homes-status', drawn); });
    box.replaceChildren(...switches, small(t(view.fixed ? 'homes_admin.numbers_stay' : 'homes_admin.numbers_may_change')), small(t('homes_admin.away_rule')),
      el('div', { cls: 'srv-fields' }, [el('label', {}, [el('span', { text: t('homes_admin.away_days') }), boxes.away_days])]), el('div', { cls: 'srv-row' }, [save]),
      el('h3', { text: t('homes_admin.held_title') }), small(t('homes_admin.held_intro')), ...held, fields, el('div', { cls: 'srv-row' }, [give]),
      el('h3', { text: t('homes_admin.aside_title') }), small(t('homes_admin.aside_intro')), aside, el('div', { cls: 'srv-row' }, [keep]));
  }

  function loadHomes() {
    run('homes.status', {}, 'homes-status', function (r) { status('homes-status', '', true); renderHomes(r.data); });
  }

  // ── Federation ──

  function renderFederation(view) {
    const list = document.getElementById('federation-list');
    if (!list) return;
    list.textContent = '';
    const peers = (view && view.peers) || [];
    const key = view && view.own_key;
    const drawn = function (r) { renderFederation(r.data); };
    const keyBox = document.getElementById('fed-own-key');
    if (keyBox) {
      keyBox.textContent = '';
      if (key) {
        keyBox.appendChild(el('span', { cls: 'srv-small', text: t('server_settings.federation.own_key') }));
        keyBox.appendChild(el('code', { text: key.slice(0, 12) + '...' + key.slice(-6) }));
        keyBox.appendChild(btn('ghost', 'common.copy', 'server_settings.federation.copy_hint', function () {
          navigator.clipboard.writeText(key).then(function () { status('fed-status', t('server_admin_page.key_copied'), true); }, function (e) { status('fed-status', String(e), false); });
        }));
      }
    }
    if (!peers.length) list.appendChild(small(t('server_settings.federation.no_peers')));
    peers.forEach(function (p) {
      const id = p.server_id;
      const sel = hint(el('select', { cls: 'hos-select', 'aria-label': (p.name || id) + ': ' + t('server_settings.federation.trust_selected', { tier: p.trust_tier || 0 }) }), 'server_settings.federation.trust_hint');
      [0, 1, 2, 3].forEach(function (n) {
        const o = el('option', { value: String(n), text: t('server_settings.federation.tier_' + n) });
        if (n === (p.trust_tier || 0)) o.selected = true;
        sel.appendChild(o);
      });
      sel.addEventListener('change', function () { run('federation.trust', { server_id: id, tier: sel.value }, 'fed-status', drawn); });
      const row = el('div', { cls: 'srv-row' }, [
        el('span', { cls: 'srv-dot ' + (p.linked ? 'ok' : p.paused ? 'warn' : 'muted') }),
        el('span', { cls: 'srv-name', text: p.name || id }),
        el('span', { cls: 'srv-small', text: p.by_key ? t('server_settings.federation.added_by_key') : p.url }),
        el('span', { cls: 'srv-small' + (p.paused ? ' warn' : ''), text: A.adminPeerState(p) }),
        p.accord_compliant ? el('span', { cls: 'srv-small ok', text: t('server_settings.federation.accord') }) : null,
        sel,
      ]);
      if (p.paused) {
        row.appendChild(btn('ghost', 'server_settings.federation.resume', 'server_settings.federation.resume_hint', function () { run('federation.resume', { server_id: id }, 'fed-status', drawn); }));
      } else {
        row.appendChild(askFirst('federation.pause:' + id, ['server_settings.federation.pause', 'server_settings.federation.pause_hint'], ['server_settings.federation.really_pause', 'server_settings.federation.really_pause_hint'], 'server_settings.federation.cancel_hint', function () {
          run('federation.pause', { server_id: id }, 'fed-status', drawn);
        }));
        if (!p.by_key) row.appendChild(btn('ghost', 'server_settings.federation.recheck', 'server_settings.federation.recheck_hint', function () { run('federation.recheck', { server_id: id }, 'fed-status', drawn); }));
      }
      row.appendChild(askFirst('federation.remove:' + id, ['server_settings.federation.remove', 'server_settings.federation.remove_hint'], ['server_settings.federation.really_remove', 'server_settings.federation.really_remove_hint'], 'server_settings.federation.cancel_hint', function () {
        run('federation.remove', { server_id: id }, 'fed-status', drawn);
      }));
      list.appendChild(row);
      const link = A.adminPeerLink(p);
      if (link) list.appendChild(small(link));
    });

    const chans = document.getElementById('fed-channels');
    if (chans) {
      chans.textContent = '';
      ((view && view.channels) || []).forEach(function (c) {
        const can = c.can_federate !== false;
        const tick = el('input', { type: 'checkbox', cls: 'hos-check' });
        tick.checked = !!c.federated;
        tick.disabled = !can && !c.federated;
        tick.addEventListener('change', function () { run('federation.channel', { channel: c.id, federated: tick.checked }, 'fed-status', drawn); });
        chans.appendChild(hint(el('label', { cls: 'hos-radio-row' }, [tick, el('span', { text: '#' + c.name })]), can ? 'server_settings.federation.channel_hint' : 'server_settings.federation.channel_local_hint'));
      });
    }
    renderSeedServers(peers);
  }

  /**
   * Suggested first peers, read from data/admin/servers.json (`as_first_peer`). The
   * list is DATA, and nothing here joins itself: each entry is a button. A
   * seed list that auto-peered would quietly make whoever ships it the root
   * of the network. A suggestion already in the peer table, or this server itself, is hidden.
   */
  async function renderSeedServers(existing) {
    const box = document.getElementById('fed-seed-list');
    if (!box) return;
    let data = null;
    try {
      const res = await fetch('/data/admin/servers.json', { cache: 'no-cache' });
      if (res.ok) data = await i18n.texts('admin/servers.json', await res.json());
    } catch (e) { /* handled below */ }
    box.textContent = '';
    if (!data || !Array.isArray(data.servers)) {
      box.appendChild(small(t('server_admin_page.suggested_none')));
      return;
    }
    const have = new Set((existing || []).map(function (s) { return String(s.url || '').replace(/\/+$/, ''); }));
    have.add(location.origin);
    const rows = data.servers
      .filter(function (s) { return s.as_first_peer; })
      .map(function (s) { return { name: s.name, url: 'https://' + s.name, operator: s.run_by, description: s.as_first_peer }; })
      .filter(function (s) { return !have.has(s.url); });
    if (!rows.length) {
      box.appendChild(small(t('server_admin_page.suggested_all')));
      return;
    }
    rows.forEach(function (s) {
      box.appendChild(el('div', { cls: 'srv-row' }, [
        el('span', { cls: 'srv-name', text: s.name || s.url }),
        el('span', { cls: 'srv-small', text: s.operator ? t('server_admin_page.suggested_run_by', { url: s.url, name: s.operator }) : s.url }),
        btn('ghost', 'server_settings.federation.add', 'server_settings.federation.add_hint', function () {
          run('federation.add', { url: s.url, name: s.name || '' }, 'fed-status', function (r) { renderFederation(r.data); });
        }),
      ]));
      if (s.description) box.appendChild(small(s.description));
    });
  }

  function wireFederationAdd() {
    const urlBtn = document.getElementById('fed-add-url-btn');
    if (urlBtn) {
      urlBtn.addEventListener('click', function () {
        const url = (document.getElementById('fed-add-url').value || '').trim();
        if (!/^https?:\/\/.+/.test(url)) { status('fed-status', t('server_admin_page.url_needed'), false); return; }
        const inputs = { url: url };
        const name = (document.getElementById('fed-add-url-name').value || '').trim();
        if (name) inputs.name = name;
        run('federation.add', inputs, 'fed-status', function (r) {
          document.getElementById('fed-add-url').value = '';
          document.getElementById('fed-add-url-name').value = '';
          renderFederation(r.data);
        });
      });
    }
    const keyBtn = document.getElementById('fed-add-key-btn');
    if (keyBtn) {
      keyBtn.addEventListener('click', function () {
        const key = (document.getElementById('fed-add-key').value || '').trim().toLowerCase();
        // A server key is Dilithium3 since 2026-09-06: 3,904 hex characters (handlers/federation.rs SERVER_KEY_HEX_LEN).
        if (!/^[0-9a-f]{3904}$/.test(key)) { status('fed-status', t('server_settings.federation.key_length', { n: 3904 }), false); return; }
        const inputs = { key: key };
        const name = (document.getElementById('fed-add-key-name').value || '').trim();
        if (name) inputs.name = name;
        run('federation.add_key', inputs, 'fed-status', function (r) {
          document.getElementById('fed-add-key').value = '';
          document.getElementById('fed-add-key-name').value = '';
          renderFederation(r.data);
        });
      });
    }
    const refresh = document.getElementById('fed-refresh');
    if (refresh) refresh.addEventListener('click', loadFederation);
    const connect = document.getElementById('fed-connect');
    if (connect) connect.addEventListener('click', function () {
      run('federation.connect', {}, 'fed-status', function (r) { renderFederation(r.data); });
    });
  }

  function loadFederation() {
    run('federation.list', {}, 'fed-status', function (r) { renderFederation(r.data); });
  }

  // ── Channels: who can read and who can post (docs/design/chat-access.md) ──
  // The web mirror of the desktop app's Server Settings > Channels pickers (gui/pages/chat/access.rs).

  const LEVEL_WORDS = { anyone: 'chat.level_anyone', members: 'chat.level_members', verified: 'chat.level_verified', mods: 'chat.level_mods' };
  const LEVEL_HINTS = { anyone: 'chat.level_anyone_hint', members: 'chat.level_members_hint', verified: 'chat.level_verified_hint', mods: 'chat.level_mods_hint' };

  /** A picker of `levels`, `chosen` selected, with its hint by key. */
  function levelPicker(levels, chosen, hintKey) {
    const sel = hint(el('select', { cls: 'hos-select' }), hintKey);
    for (const l of levels) {
      const o = el('option', { text: window.i18n.t(LEVEL_WORDS[l]) });
      o.value = l;
      o.setAttribute('data-i18n-tip', LEVEL_HINTS[l]);
      if (l === chosen) o.selected = true;
      sel.appendChild(o);
    }
    return sel;
  }

  // The table (2026-12-19, the operator: "Can we change this channel section to a single save
  // button. We can put the save button at the end of the row with the column titles. Also you see
  // the column displacement from admins and moderators? We should fix that."). One grid holds the
  // column titles and every row (each row a `display: contents` group, server-settings.html), so a
  // column is as wide as its widest cell: every picker as wide as its longest choice, under its
  // title. One Save at the end of the titles' row, greyed while nothing has changed, saves every
  // changed row and says, row by row, what it saved or what failed and why; a row that failed
  // keeps what was picked. The desktop app's Server Settings > Channels table is the same
  // (src/gui/pages/server_settings.rs `draw_channels_admin`).

  /** The view last drawn, so a Save with nothing back from the server can draw it again. */
  let channelsView = null;

  /** Lines under the table, one per row a Save touched, each green or red. */
  function channelLines(lines) {
    const s = document.getElementById('channels-status');
    if (!s) return;
    s.textContent = '';
    s.className = 'srv-status channel-access-lines';
    for (const l of lines) s.appendChild(el('p', { cls: l.ok ? 'ok' : 'err', text: l.text }));
  }

  /**
   * Draw the table from the server's `view`. `kept` maps a channel id to the levels picked for it
   * that a Save could not set ({ read, post }), shown again so nothing picked is lost.
   */
  /**
   * The "Keep messages" line under a room's row, or under the table for the server's own time:
   * the picker, and before Save what a shorter time deletes. `then(minutes)` is how long messages
   * would be kept, `warn(minutes)` the words when that is less than `now`.
   */
  function keepLine(label, name, own, server, hintKey, now, warn, changed) {
    const K = window.HosKeepTime;
    const said = el('span', { cls: 'channel-keep-warn' });
    const pick = K.picker(own, server, name, hintKey, function () { say(); changed(); });
    const say = function () {
      const then = K.kept(pick.value(), server === null ? 0 : server);
      said.textContent = K.shortens(now, then) ? warn(K.words(then)) : '';
    };
    say();
    return { value: pick.value, el: el('div', { cls: 'channel-keep' }, [el('span', { cls: 'srv-small', text: label }), pick.el, said]) };
  }

  function renderChannels(view, kept) {
    const list = document.getElementById('channels-list');
    if (!list || !window.i18n) return;
    const t = window.i18n.t;
    channelsView = view;
    list.textContent = '';
    const channels = (view && view.channels) || [];
    if (!channels.length) {
      list.appendChild(small(t('admin.channels_none')));
      return;
    }
    const reads = (view && view.read_levels) || ['anyone', 'members', 'verified'];
    const posts = (view && view.post_levels) || ['members', 'verified', 'mods'];
    // A channel's own longest line (GitHub #85, 2026-12-21): 0 keeps each poster's role limit; the
    // relay keeps nothing above the ceiling it names (the desktop app's Longest line column).
    const ceiling = Number(view && view.max_chars_ceiling) || 10000;
    const save = el('button', { type: 'button', cls: 'hos-button primary', text: t('admin.channels_save') });
    window.i18n.hint(save, 'admin.channels_save_hint');
    const grid = el('div', { cls: 'channel-access-grid', role: 'table' }, [
      el('div', { cls: 'channel-access-row channel-access-titles', role: 'row' }, [
        el('span', { cls: 'channel-access-head', role: 'columnheader', text: t('server_settings.page.col_name') }),
        el('span', { cls: 'channel-access-head', role: 'columnheader', text: t('chat.level_read_label') }),
        el('span', { cls: 'channel-access-head', role: 'columnheader', text: t('chat.level_post_label') }),
        window.i18n.hint(el('span', { cls: 'channel-access-head', role: 'columnheader', text: t('server_settings.page.col_max_chars') }), 'server_settings.page.col_max_chars_hint'),
        el('span', { cls: 'channel-access-head', role: 'columnheader' }, [save]),
      ]),
    ]);
    const rows = [];
    const refresh = function () { save.disabled = !rows.some(function (r) { return r.changed(); }); };
    const serverKeeps = Number(view && view.server_keep_minutes) || 0;
    channels.forEach(function (c) {
      const read = levelPicker(reads, c.read_level, 'admin.channels_read_hint');
      const post = levelPicker(posts, c.post_level, 'admin.channels_post_hint');
      read.setAttribute('aria-label', '#' + c.name + ': ' + t('chat.level_read_label'));
      post.setAttribute('aria-label', '#' + c.name + ': ' + t('chat.level_post_label'));
      const own = Math.max(0, Number(c.max_chars) || 0);
      const length = el('input', { type: 'number', cls: 'hos-text srv-number', min: '0', max: String(ceiling), step: '1', inputmode: 'numeric' });
      window.i18n.hint(length, 'server_settings.page.channel_max_chars_box_hint');
      length.setAttribute('aria-label', '#' + c.name + ': ' + t('server_settings.page.col_max_chars'));
      length.value = String(own);
      // The text pinned at the channel's top (2026-12-24): a line of its own under the row, as the
      // desktop app's, the whole table wide.
      const pinned = el('textarea', { cls: 'hos-text channel-pinned-text', rows: '2', maxlength: String((view && view.pinned_text_ceiling) || 1000), placeholder: t('server_settings.page.pinned_text') });
      window.i18n.hint(pinned, 'server_settings.page.pinned_text_hint');
      pinned.setAttribute('aria-label', '#' + c.name + ': ' + t('server_settings.page.pinned_text'));
      const text = String(c.pinned_text || '');
      pinned.value = text;
      // The heading it stands under in the list of rooms (2026-12-24, /shared/room-headings.js).
      const heading = el('input', { type: 'text', cls: 'hos-text channel-heading', maxlength: String((view && view.heading_ceiling) || 40) });
      window.i18n.hint(heading, 'server_settings.page.heading_hint');
      heading.setAttribute('aria-label', '#' + c.name + ': ' + t('server_settings.page.heading'));
      const under = String(c.heading || '');
      heading.value = under;
      const k = kept && kept[c.id];
      if (k) { read.value = k.read; post.value = k.post; pinned.value = k.pinned; heading.value = k.heading; if (k.max != null) length.value = String(k.max); }
      const maxChars = function () { return Math.max(0, Math.min(ceiling, Math.floor(Number(length.value) || 0))); };
      // How long it keeps its messages (2026-12-24): a time of its own, forever, or the server's.
      const keeps = typeof c.keep_minutes === 'number' ? c.keep_minutes : null;
      const keep = keepLine(t('keep_time.label'), '#' + c.name + ': ' + t('keep_time.label'), k ? k.keep : keeps, serverKeeps, 'keep_time.room_hint',
        window.HosKeepTime.kept(keeps, serverKeeps), function (time) { return t('keep_time.shorter_room', { name: c.name, time: time }); }, refresh);
      const row = {
        c: c, read: read, post: post, maxChars: maxChars, keep: keep.value,
        pinned: function () { return pinned.value.trim(); }, heading: function () { return heading.value.trim(); },
        changed: function () { return read.value !== c.read_level || post.value !== c.post_level || maxChars() !== own || pinned.value.trim() !== text || keep.value() !== keeps || heading.value.trim() !== under; },
      };
      rows.push(row);
      read.addEventListener('change', refresh);
      post.addEventListener('change', refresh);
      length.addEventListener('input', refresh);
      length.addEventListener('change', refresh);
      pinned.addEventListener('input', refresh);
      heading.addEventListener('input', refresh);
      grid.appendChild(el('div', { cls: 'channel-access-row', role: 'row', 'data-channel': c.id }, [
        el('span', { cls: 'srv-name', role: 'cell', text: '#' + c.name }),
        el('span', { role: 'cell' }, [read]),
        el('span', { role: 'cell' }, [post]),
        el('span', { role: 'cell' }, [length]),
        el('span', { role: 'cell' }),
      ]));
      grid.appendChild(el('div', { cls: 'channel-pinned-row', role: 'row' }, [el('span', { role: 'cell' }, [
        pinned, keep.el, el('div', { cls: 'channel-under' }, [el('span', { cls: 'srv-small', text: t('server_settings.page.heading') }), heading]),
      ])]));
    });
    // The server's own time, for every room without one: `c` is null for it.
    const all = keepLine(t('keep_time.server_label'), t('keep_time.server_label'), kept && '' in kept ? kept[''].keep : serverKeeps, null, 'keep_time.server_hint',
      serverKeeps, function (time) { return t('keep_time.shorter_server', { time: time }); }, refresh);
    rows.push({ c: null, keep: all.value, changed: function () { return all.value() !== serverKeeps; } });
    grid.appendChild(el('div', { cls: 'channel-pinned-row', role: 'row' }, [el('span', { role: 'cell' }, [all.el])]));
    save.addEventListener('click', function () { saveChannels(rows); });
    refresh();
    list.appendChild(grid);
  }

  /** Save every changed row, one channels.access each, then draw the server's answer and a line per row. */
  async function saveChannels(rows) {
    const t = window.i18n.t;
    const changed = rows.filter(function (r) { return r.changed(); });
    if (!changed.length) return;
    status('channels-status', t('server_admin_page.working'), true);
    const lines = [];
    const kept = {};
    let latest = null;
    for (const r of changed) {
      const keep = r.keep();
      if (!r.c) {
        try {
          const res = await A.adminRun('channels.keep', { minutes: keep });
          if (res && res.data) latest = res.data;
          lines.push({ ok: true, text: t('keep_time.server_saved', { time: window.HosKeepTime.words(keep) }) });
        } catch (e) {
          kept[''] = { keep: keep };
          lines.push({ ok: false, text: t('keep_time.server_not_saved', { why: e && e.message ? e.message : String(e) }) });
        }
        continue;
      }
      const read = r.read.value;
      const post = r.post.value;
      const max = r.maxChars();
      const levels = read !== r.c.read_level || post !== r.c.post_level;
      const length = max !== Math.max(0, Number(r.c.max_chars) || 0);
      const what = [];
      if (read !== r.c.read_level) what.push(t('chat.level_read_label'));
      if (post !== r.c.post_level) what.push(t('chat.level_post_label'));
      if (length) what.push(t('server_settings.page.col_max_chars'));
      const text = r.pinned();
      const pinned = text !== String(r.c.pinned_text || '');
      if (pinned) what.push(t('server_settings.page.pinned_text'));
      const keeps = keep !== (typeof r.c.keep_minutes === 'number' ? r.c.keep_minutes : null);
      if (keeps) what.push(t('keep_time.label'));
      const heading = r.heading();
      const moved = heading !== String(r.c.heading || '');
      if (moved) what.push(t('server_settings.page.heading'));
      try {
        if (levels) {
          const res = await A.adminRun('channels.access', { channel: r.c.id, read: read, post: post });
          if (res && res.data) latest = res.data;
        }
        if (length) {
          const res = await A.adminRun('channels.length', { channel: r.c.id, max_chars: max });
          if (res && res.data) latest = res.data;
        }
        if (pinned) {
          const res = await A.adminRun('channels.pinned_text', { channel: r.c.id, text: text });
          if (res && res.data) latest = res.data;
        }
        if (keeps) {
          const res = await A.adminRun('channels.keep', { channel: r.c.id, minutes: keep === null ? window.HosKeepTime.AS_SERVER : keep });
          if (res && res.data) latest = res.data;
        }
        if (moved) {
          const res = await A.adminRun('channels.heading', { channel: r.c.id, heading: heading });
          if (res && res.data) latest = res.data;
        }
        lines.push({ ok: true, text: t('server_settings.page.channels_saved_row', { name: r.c.name, what: what.join(t('common.list_separator')) }) });
      } catch (e) {
        kept[r.c.id] = { read: read, post: post, max: max, pinned: text, keep: keep, heading: heading };
        lines.push({ ok: false, text: t('server_settings.page.channels_not_saved_row', { name: r.c.name, why: e && e.message ? e.message : String(e) }) });
      }
    }
    renderChannels(latest || channelsView, kept);
    channelLines(lines);
    if (logOpen) loadLog();
  }

  function loadChannels() {
    run('channels.list', {}, 'channels-status', function (r) { renderChannels(r.data); });
  }

  // ── Every admin action ──

  /** Who may do it, and what it risks, in the app's words (all_actions.rs). */
  const ROLE_WORDS = { owner: 'server_settings.all_actions.role_owner', admin: 'server_settings.all_actions.role_admin', mod: 'server_settings.all_actions.role_mod', member: 'server_settings.all_actions.role_anyone' };
  const DANGER_WORDS = { destructive: ['server_settings.all_actions.danger_destructive', 'err'], caution: ['server_settings.all_actions.danger_caution', 'warn'], read: ['server_settings.all_actions.danger_read', ''] };

  function actionForm(a) {
    const form = el('div', { cls: 'srv-under' });
    const grid = el('div', { cls: 'srv-fields' });
    const fields = {};
    (a.inputs || []).forEach(function (i) {
      let input;
      if (i.kind === 'bool') {
        input = hint(el('input', { type: 'checkbox', cls: 'hos-check' }), 'server_settings.all_actions.bool_hint');
      } else if (i.kind === 'choice') {
        input = hint(el('select', { cls: 'hos-select' }), 'server_settings.all_actions.choice_hint');
        input.appendChild(el('option', { value: '', text: t('server_settings.all_actions.choose') }));
        (i.choices || []).forEach(function (c) { input.appendChild(el('option', { value: c, text: c })); });
      } else {
        input = hint(el('input', { type: i.kind === 'secret' ? 'password' : 'text', cls: 'hos-text', placeholder: i.hint || '', autocomplete: 'off' }), 'server_settings.all_actions.input_hint');
      }
      fields[i.name] = input;
      grid.appendChild(el('label', {}, [el('span', { text: i.required ? i.label : t('server_settings.all_actions.input_optional', { label: i.label }) }), input]));
    });
    let confirmBox = null;
    if (A.adminNeedsConfirm(a)) {
      confirmBox = hint(el('input', { type: 'text', cls: 'hos-text', autocomplete: 'off' }), 'server_settings.all_actions.confirm_hint');
      grid.appendChild(el('label', {}, [el('span', { cls: 'err', text: t('server_settings.all_actions.confirm_type', { word: a.confirm_word }) }), confirmBox]));
    }
    form.appendChild(grid);
    const result = el('p', { cls: 'srv-status', role: 'status' });
    const values = function () {
      const v = {};
      for (const n in fields) v[n] = fields[n].type === 'checkbox' ? fields[n].checked : fields[n].value;
      return v;
    };
    const say = function (words, ok) { result.textContent = words; result.className = 'srv-status ' + (ok ? 'ok' : 'err'); };
    /** The form's inputs, or null with the reason said. */
    const ready = function () {
      if (confirmBox && !A.adminConfirmOk(a, confirmBox.value)) { say(t('server_admin_page.confirm_needed', { word: a.confirm_word }), false); return null; }
      const f = A.adminInputsFromForm(a, values());
      if (!f.ok) { say(f.error, false); return null; }
      return f.inputs;
    };
    let go;
    if (a.run === 'here') {
      go = btn('primary', 'server_settings.all_actions.run', 'server_settings.all_actions.run_hint', async function () {
        const inputs = ready();
        if (!inputs) return;
        say(t('server_admin_page.working'), true);
        try {
          const res = await A.adminRun(a.id, inputs, confirmBox ? a.confirm_word : undefined);
          say(res.message || t('server_settings.admin_api.done'), true);
          if (a.id.startsWith('alerts.') && res.data && res.data.channels) renderAlerts(res.data);
          if (a.id.startsWith('federation.') && res.data && res.data.peers) renderFederation(res.data);
          if (a.id === 'log.recent' && res.data) renderLog(res.data.entries || []);
          if (logOpen && a.danger !== 'read') loadLog();
        } catch (e) { say(e.message || String(e), false); }
      });
    } else if (a.chat) {
      go = btn('primary', 'server_admin_page.copy_command', 'server_admin_page.copy_command_hint', function () {
        const inputs = ready();
        if (!inputs) return;
        const text = A.adminChatText(a, inputs);
        navigator.clipboard.writeText(text).then(function () { say(t('server_admin_page.command_copied', { text: text }), true); }, function (e) { say(String(e), false); });
      });
    } else {
      go = el('span', { cls: 'srv-small', text: a.run === 'device' ? t('orgs.registry_device') : t('server_settings.all_actions.runs_at', { route: a.route }) });
    }
    form.appendChild(el('div', { cls: 'srv-row' }, [go]));
    form.appendChild(result);
    return form;
  }

  function renderRegistry(reg) {
    const box = document.getElementById('actions-list');
    if (!box) return;
    const filter = (document.getElementById('actions-filter').value || '').trim().toLowerCase();
    box.textContent = '';
    (reg.categories || []).forEach(function (cat) {
      const actions = (reg.actions || []).filter(function (a) {
        return a.category === cat.id && (!filter || a.label.toLowerCase().includes(filter) || (a.description || '').toLowerCase().includes(filter) || a.id.includes(filter));
      });
      if (!actions.length) return;
      const body = el('div', {}, [small(cat.description || '')]);
      const fold = el('details', { cls: 'hos-fold' }, [hint(el('summary', { text: cat.label + ' (' + actions.length + ')' }), 'server_settings.all_actions.category_hint'), body]);
      if (filter) fold.open = true;
      actions.forEach(function (a) {
        const row = el('div', { cls: 'srv-action' });
        const danger = DANGER_WORDS[a.danger];
        const slot = el('span', {});
        let form = null;
        const toggle = function () {
          if (form) { form.remove(); form = null; } else { form = actionForm(a); row.appendChild(form); }
          button();
          slot.firstChild.focus();
        };
        const button = function () {
          slot.textContent = '';
          slot.appendChild(form ? btn('ghost', 'common.close', 'server_settings.all_actions.close_hint', toggle) : btn('ghost', 'server_settings.all_actions.open', 'server_settings.all_actions.open_hint', toggle));
          slot.firstChild.setAttribute('aria-label', slot.firstChild.textContent + ': ' + a.label);
          slot.firstChild.setAttribute('aria-expanded', String(!!form));
        };
        button();
        row.appendChild(el('div', { cls: 'srv-row' }, [
          el('span', { cls: 'srv-name', text: a.label }),
          ROLE_WORDS[a.role] ? el('span', { cls: 'srv-small', text: t('server_settings.all_actions.for_role', { role: t(ROLE_WORDS[a.role]) }) }) : null,
          danger ? el('span', { cls: 'srv-small ' + danger[1], text: t(danger[0]) }) : null,
          slot,
        ]));
        row.appendChild(small(a.description || ''));
        body.appendChild(row);
      });
      box.appendChild(fold);
    });
  }

  let registry = null;
  async function loadRegistry() {
    try {
      registry = await A.adminFetchRegistry();
      renderRegistry(registry);
      status('actions-status', '', true);
    } catch (e) {
      status('actions-status', e.message || String(e), false);
    }
  }

  // ── The admin log ──

  let logOpen = false;
  function renderLog(entries) {
    const body = document.getElementById('adminlog-rows');
    if (!body) return;
    document.getElementById('adminlog-table').hidden = false;
    const show = document.getElementById('adminlog-show');
    show.textContent = t('common.refresh');
    hint(show, 'server_settings.all_actions.log_refresh_hint');
    body.textContent = '';
    if (!entries.length) {
      body.appendChild(el('tr', {}, [el('td', { colspan: '4', text: t('server_settings.all_actions.log_empty') })]));
    }
    entries.slice(0, 50).forEach(function (e) {
      body.appendChild(el('tr', { cls: e.ok === false ? 'err' : '' }, [
        el('td', { text: A.adminTimeAgo(e.at) }),
        el('td', { text: e.who || '' }),
        el('td', { text: e.label || e.action }),
        el('td', { text: e.summary || '' }),
      ]));
    });
  }
  function loadLog() {
    logOpen = true;
    run('log.recent', {}, 'adminlog-status', function (r) { renderLog((r.data && r.data.entries) || []); });
  }

  // ── Start ──

  function init() {
    if (!A || !document.getElementById('alerts-panel')) return;
    wireAlertsAdd();
    wireFederationAdd();
    const filter = document.getElementById('actions-filter');
    if (filter) filter.addEventListener('input', function () { if (registry) renderRegistry(registry); });
    const logBtn = document.getElementById('adminlog-show');
    if (logBtn) logBtn.addEventListener('click', loadLog);
    loadAlerts();
    loadFlood();
    const floodRefresh = document.getElementById('flood-refresh');
    if (floodRefresh) floodRefresh.addEventListener('click', loadFlood);
    loadLine();
    const lineRefresh = document.getElementById('line-refresh');
    if (lineRefresh) lineRefresh.addEventListener('click', loadLine);
    loadTraffic();
    const trafficRefresh = document.getElementById('traffic-refresh');
    if (trafficRefresh) trafficRefresh.addEventListener('click', loadTraffic);
    loadServers();
    const serversRefresh = document.getElementById('all-servers-refresh');
    if (serversRefresh) serversRefresh.addEventListener('click', loadServers);
    loadHomes();
    loadFederation();
    loadChannels();
    loadRegistry();
  }

  // The dashboard is revealed once the stats sign-in works (server-settings-app.js); the
  // console starts when it is shown, so a non-admin is not asked to sign twice.
  window.hosAdminConsoleStart = init;
  window.hosAdminChannels = { renderChannels: renderChannels, loadChannels: loadChannels };
})();
