/* market-trades.js: Play's Market (pages/game-market.html), the trades and sell orders of game
 * items between players; the website's twin of src/gui/pages/game_market.rs and market_trades.rs.
 *
 * PLAY'S MARKET (2026-12-20). The Trade page joined the one Market on 2026-11-27; on 2026-12-20 the
 * operator's four Play pages (Avatar, Home, Colony, Market) gave the game's trading a page of its own
 * under Play, and Life's Market kept the real listings (two realities: docs/design/two-realities.md).
 * The operator: "I feel like we should incorporate the market already. That way we can start testing
 * trading between players." On the page:
 *   - your trades in progress at the top (the band, renderTradeBand), with the one Trade with
 *     someone button (the start form);
 *   - an open trade in a box over the page (the trade box, viewTrade);
 *   - a finished trade drops into your trade history, folded under the band;
 *   - sell orders (the order book, /api/trade/*): game items at a price per unit, and what you
 *     bought and sold from them.
 * Items move only in the desktop app (market_trades.rs settle_completed): what you offer here is
 * written as text, which the other person's game shows them.
 *
 * ONE SIGNED-IN SOCKET (/shared/market-session.js, shared with Life's Market): the relay binds a
 * socket to a person only after the page signs its identify challenge with the person's Dilithium3
 * key (Inc3b), and until then drops every trade message. The key is the one Chat keeps in this
 * browser (getPqIdentity in /shared/pq-relay-auth.js); no key is ever made up.
 *
 * Who can reach me (docs/design/blocking-and-safe-mode.md 10c): a trade request reaches someone
 * only if their Trades audience lets the sender through, Friends by default, which the relay checks
 * with the friendship pass they gave the sender, carried as `friend_cert`. Chat keeps the passes in
 * its encrypted local store (/chat/chat-dm-store.js); this page opens it read-only with the key
 * Chat derives from the same seed (getPqDmStoreKey) and sends the pass. A refusal (`reach_refused`,
 * kind "trade") shows the chat's own sentence (REACH_REFUSED_TRADE in /shared/reach.js).
 *
 * Every word comes from data/i18n/en.json (market.trades.*, market.orders.*); every control is
 * built with createElement and carries its hint (data-i18n-tip); nothing is written as markup. */

var mtTrades = [];
var mtActive = null;          // the trade shown in the trade box
var mtPendingTarget = '';     // who the last request or offer went to, until the server answers
var mtOpenNextWith = '';      // whose new trade opens by itself when it arrives (a request you sent)
var mtLastOrderSearch = '';

/** The longest note an offer on a listing carries: the relay keeps a trade note to one short line
 *  (80 characters) for people who have not befriended the sender (msg_handlers.rs
 *  TRADE_NOTE_MAX_CHARS_NON_FRIEND); the native twin is market_trades.rs OFFER_NOTE_MAX. */
var MT_NAME_RE = /^[A-Za-z0-9_-]{1,24}$/;
// A public key as the relay holds it: lowercase hex (a Dilithium3 key is 3904 characters).
var MT_KEY_RE = /^[0-9a-f]{64,}$/;

// ── Small builders: every word by key, every control with its hint ──

function mtEl(tag, cls, text) {
  var e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text != null) e.textContent = text;
  return e;
}

/** A button: its words by key, its hint by key, what it does. */
function mtButton(cls, key, tipKey, onClick) {
  var b = document.createElement('button');
  b.type = 'button';
  b.className = cls;
  b.textContent = i18n.t(key);
  b.setAttribute('data-i18n-tip', tipKey);
  b.dataset.tipDesc = i18n.t(tipKey);
  b.addEventListener('click', onClick);
  return b;
}

/** A text or number box: its name and hint by key. */
function mtInput(type, cls, labelKey, tipKey, placeholderKey) {
  var input = document.createElement('input');
  input.type = type;
  if (cls) input.className = cls;
  input.setAttribute('aria-label', i18n.t(labelKey));
  input.setAttribute('data-i18n-tip', tipKey);
  input.dataset.tipDesc = i18n.t(tipKey);
  if (placeholderKey) input.placeholder = i18n.t(placeholderKey);
  return input;
}

function mtSignedIn() {
  return typeof marketSignedIn === 'function' && marketSignedIn();
}

function mtSend(frame) {
  return typeof marketSend === 'function' && marketSend(frame);
}

function mtShort(key, n) {
  var k = String(key || '');
  return k.length > n ? k.slice(0, n) + '...' : k;
}

function mtPartner(t) {
  return t.initiator_key === marketMyKey ? t.recipient_key : t.initiator_key;
}

function mtInProgress(t) {
  return t.status === 'pending' || t.status === 'active';
}

/** Where a trade stands, in words from my side (the native status_words). */
function mtStatusWords(t) {
  if (t.status === 'pending') return i18n.t(t.initiator_key === marketMyKey ? 'market.trades.status_waiting_them' : 'market.trades.status_asked_you');
  if (t.status === 'active') return i18n.t('market.trades.status_active');
  if (t.status === 'completed') return i18n.t('market.trades.status_completed');
  if (t.status === 'rejected') return i18n.t('market.trades.status_rejected');
  return i18n.t('market.trades.status_cancelled');
}

function mtStatusPill(t) {
  var known = { pending: 1, active: 1, completed: 1, cancelled: 1, rejected: 1 };
  return mtEl('span', 'status status-' + (known[t.status] ? t.status : 'cancelled'), mtStatusWords(t));
}

function mtSides(t) {
  var mine = t.initiator_key === marketMyKey;
  return {
    myItems: (mine ? t.initiator_items : t.recipient_items) || [],
    theirItems: (mine ? t.recipient_items : t.initiator_items) || [],
    myConfirmed: !!(mine ? t.initiator_confirmed : t.recipient_confirmed),
    theirConfirmed: !!(mine ? t.recipient_confirmed : t.initiator_confirmed),
  };
}

// ── Where the page stands: signing in, why it cannot, what the server said ──

/** One line above the trades saying where the page stands. `warn` colours it; `retry` adds Try again. */
function mtSay(text, opts) {
  var el = document.getElementById('mt-status');
  if (!el) return;
  el.textContent = text || '';
  el.className = 'mt-status' + (opts && opts.warn ? ' mt-status-warn' : '');
  el.style.display = text ? '' : 'none';
  if (text && opts && opts.retry) {
    el.appendChild(document.createTextNode(' '));
    el.appendChild(mtButton('btn btn-sm mt-retry', 'market.trades.try_again', 'market.trades.try_again_hint', function() {
      if (typeof marketRetry === 'function') marketRetry();
    }));
  }
}

/** Where this person's trade list stands (BUG-599, GitHub #54): 'waiting' from the moment it is
 *  asked for until it arrives, 'loaded' once it has (holding none counts), 'late' when it has not come
 *  within MT_LIST_WAIT_MS. Before, the page showed "Loading your trades..." whenever the socket
 *  was signed in and held no trades, so for someone with none the next change of the socket's
 *  state (the server's settings answer right after sign-in) put Loading back over "No trades in
 *  progress" for good, and a list that never came was waited on for ever. */
var mtListState = 'waiting';
var mtListTimer = null;
/** How long the list may take before the page says it did not come and offers Try again, ms. */
var MT_LIST_WAIT_MS = 10000;

/** The page's socket changed (market-session.js passes relay-session.js's state): say so, and show
 *  what needs the signed-in socket only while it is signed in. */
function mtSessionState(st) {
  var bound = st.status === 'bound';
  if (st.status === 'connecting') mtSay(i18n.t('market.trades.signing_in'));
  else if (st.status === 'no_identity') mtSay(i18n.t('market.trades.sign_in_no_identity'), { warn: true, retry: true });
  else if (st.status === 'refused') mtSay(i18n.t('market.trades.sign_in_refused', { why: st.refusal || '' }), { warn: true, retry: true });
  else if (st.status === 'closed') mtSay(i18n.t('market.trades.lost_connection', { n: st.retryInSeconds || 5 }), { warn: true });
  else if (bound && !mtPendingTarget) mtSay('');
  var start = document.getElementById('mt-start-btn');
  if (start) start.style.display = bound ? '' : 'none';
  var create = document.getElementById('ob-create-section');
  if (create) create.style.display = bound ? '' : 'none';
  // The list says where it stands too: signing in, signed out, or the list (GitHub #54).
  if (bound) mtShowList();
  else if (st.status === 'connecting') mtEmpty(i18n.t('market.trades.signing_in'));
  else mtEmpty(i18n.t('market.trades.list_signed_out'));
}

/** The person's own trades and order history, asked for once the socket is signed in. */
function mtSignedInNow() {
  mtAskForList();
  loadOrderHistory();
}

/** Ask the server for this person's trades, and say so until they come or MT_LIST_WAIT_MS passes. */
function mtAskForList() {
  mtListState = 'waiting';
  if (mtListTimer) clearTimeout(mtListTimer);
  mtListTimer = setTimeout(function() {
    mtListTimer = null;
    if (mtListState !== 'waiting') return;
    mtListState = 'late';
    if (mtSignedIn()) mtShowList();
  }, MT_LIST_WAIT_MS);
  mtSend({ type: 'trade_list_request' });
  if (mtSignedIn()) mtShowList();
}

/** The trades band as the list stands: the trades (or "No trades in progress") once it has come,
 *  "Loading" while it is on its way, and "did not arrive" with Try again when it is late. */
function mtShowList() {
  if (mtListState === 'loaded' || mtTrades.length) { renderTradeBand(); return; }
  if (mtListState === 'late') {
    var list = document.getElementById('mt-list');
    if (!list) return;
    list.textContent = '';
    var p = mtEl('p', 'mt-empty', i18n.t('market.trades.list_late'));
    p.appendChild(document.createTextNode(' '));
    p.appendChild(mtButton('btn btn-sm mt-retry', 'market.trades.try_again', 'market.trades.list_try_again_hint', mtAskForList));
    list.appendChild(p);
    return;
  }
  mtEmpty(i18n.t('market.trades.loading'));
}

function mtEmpty(text) {
  var list = document.getElementById('mt-list');
  if (!list) return;
  list.textContent = '';
  list.appendChild(mtEl('p', 'mt-empty', text));
}

// ── Messages (signed-in socket only) ──

function handleTradeMessage(msg) {
  // "Who can reach me" refused the request: the chat's own sentence.
  if (msg.type === 'reach_refused') {
    if (msg.kind === 'trade') {
      mtPendingTarget = '';
      mtOpenNextWith = '';
      mtSay(typeof REACH_REFUSED_TRADE === 'string' ? REACH_REFUSED_TRADE : i18n.t('market.trades.refused'), { warn: true });
    }
    return;
  }
  if (msg.type !== 'system' || !msg.message) return;
  var text = String(msg.message);
  if (text.startsWith('__trade_data__:')) {
    try {
      var payload = JSON.parse(text.slice('__trade_data__:'.length));
      if (payload.trade) {
        var t = payload.trade;
        if (mtPendingTarget && t.initiator_key === marketMyKey && t.recipient_key === mtPendingTarget) {
          mtPendingTarget = '';
          mtSay(i18n.t('market.trades.sent'));
        }
        upsertTrade(t);
        if (mtOpenNextWith && t.status === 'pending' && t.initiator_key === marketMyKey && t.recipient_key === mtOpenNextWith) {
          mtOpenNextWith = '';
          viewTrade(t.id);
        }
      }
    } catch (e) { /* not a trade record */ }
    return;
  }
  if (text.startsWith('__trade_list__:')) {
    try {
      var list = JSON.parse(text.slice('__trade_list__:'.length));
      if (Array.isArray(list.trades)) {
        mtListState = 'loaded';
        if (mtListTimer) { clearTimeout(mtListTimer); mtListTimer = null; }
        mtTrades = list.trades;
        renderTradeBand();
      }
    } catch (e) { /* not a trade list */ }
    return;
  }
  if (text.startsWith('__trade_complete__:')) {
    mtSend({ type: 'trade_list_request' });
    return;
  }
  // The server's own words about a trade (not online, too many trades, the daily limit for people
  // who have not befriended you, a shortened note).
  if (!text.startsWith('__') && /trade|items format/i.test(text)) {
    mtPendingTarget = '';
    mtSay(text, { warn: true });
  }
}

function upsertTrade(trade) {
  var idx = mtTrades.findIndex(function(t) { return t.id === trade.id; });
  if (idx >= 0) mtTrades[idx] = trade;
  else mtTrades.unshift(trade);
  renderTradeBand();
  if (mtActive && mtActive.id === trade.id) {
    mtActive = trade;
    renderTradeDetail();
  }
}

/** My trade in progress with `key`, if there is one (a listing's box opens it instead of offering
 *  a second one). */
function mtInProgressWith(key) {
  return mtTrades.find(function(t) { return mtInProgress(t) && mtPartner(t) === key; }) || null;
}

// ── The band: your trades in progress, and your history ──

function renderTradeBand() {
  var list = document.getElementById('mt-list');
  if (!list) return;
  var live = mtTrades.filter(mtInProgress);
  var done = mtTrades.filter(function(t) { return !mtInProgress(t); });
  var count = document.getElementById('mt-count');
  if (count) {
    count.textContent = live.length ? String(live.length) : '';
    count.style.display = live.length ? '' : 'none';
  }
  list.textContent = '';
  if (!live.length) {
    list.appendChild(mtEl('p', 'mt-empty', i18n.t(mtSignedIn() ? 'market.trades.none' : 'market.trades.none_offline')));
  }
  live.forEach(function(t) { list.appendChild(tradeCard(t)); });

  var summary = document.getElementById('mt-history-summary');
  if (summary) summary.textContent = i18n.t('market.trades.history', { n: done.length });
  var hist = document.getElementById('mt-history-list');
  if (!hist) return;
  hist.textContent = '';
  if (!done.length) hist.appendChild(mtEl('p', 'mt-empty', i18n.t('market.trades.history_empty')));
  done.forEach(function(t) {
    var row = mtEl('div', 'mt-history-row');
    row.appendChild(mtEl('span', 'mt-card-title', i18n.t('market.trades.with', { name: mtShort(mtPartner(t), 12) })));
    row.appendChild(mtStatusPill(t));
    var s = mtSides(t);
    row.appendChild(mtEl('span', 'mt-card-counts', i18n.t('market.trades.counts', { give: s.myItems.length, get: s.theirItems.length })));
    row.appendChild(mtButton('btn btn-sm', 'market.trades.open', 'market.trades.open_hint', function() { viewTrade(t.id); }));
    hist.appendChild(row);
  });
}

/** One trade in progress as a card in the band: who with, where it stands, what each side offers,
 *  its note, and what you can do now. */
function tradeCard(t) {
  var card = mtEl('div', 'mt-card');
  card.appendChild(mtEl('div', 'mt-card-title', i18n.t('market.trades.with', { name: mtShort(mtPartner(t), 12) })));
  card.appendChild(mtStatusPill(t));
  var s = mtSides(t);
  card.appendChild(mtEl('div', 'mt-card-counts', i18n.t('market.trades.counts', { give: s.myItems.length, get: s.theirItems.length })));
  if (t.message) card.appendChild(mtEl('div', 'mt-card-msg', '"' + t.message + '"'));
  var actions = mtEl('div', 'mt-card-actions');
  if (t.status === 'pending' && t.initiator_key !== marketMyKey) {
    actions.appendChild(mtButton('btn btn-clickable btn-sm', 'market.trades.accept', 'market.trades.accept_hint', function() { respondToTrade(t.id, true); }));
    actions.appendChild(mtButton('btn btn-sm', 'market.trades.decline', 'market.trades.decline_hint', function() { respondToTrade(t.id, false); }));
  }
  actions.appendChild(mtButton('btn btn-sm', 'market.trades.open', 'market.trades.open_hint', function() { viewTrade(t.id); }));
  card.appendChild(actions);
  return card;
}

// ── The trade box: one trade, what each side offers, what is left to do ──

function viewTrade(tradeId) {
  var t = mtTrades.find(function(x) { return x.id === tradeId; });
  if (!t) return;
  mtActive = t;
  var modal = document.getElementById('trade-detail-modal');
  if (modal) modal.style.display = '';
  renderTradeDetail();
}

function closeTradeDetail() {
  mtActive = null;
  var modal = document.getElementById('trade-detail-modal');
  if (modal) modal.style.display = 'none';
}

function renderTradeDetail() {
  var box = document.getElementById('trade-detail-content');
  if (!box || !mtActive) return;
  var t = mtActive;
  var s = mtSides(t);
  var editable = t.status === 'active';
  box.textContent = '';
  box.appendChild(mtButton('detail-close', 'market.trades.back', 'market.trades.close_hint', closeTradeDetail));
  var head = mtEl('div', 'mt-detail-head');
  head.appendChild(mtEl('h3', 'detail-title', i18n.t('market.trades.detail_title', { name: mtShort(mtPartner(t), 16) })));
  head.appendChild(mtStatusPill(t));
  box.appendChild(head);
  if (t.message) box.appendChild(mtEl('p', 'mt-card-msg', '"' + t.message + '"'));

  var view = mtEl('div', 'trade-view');
  view.appendChild(tradeColumn('market.trades.your_offer', s.myItems, s.myConfirmed, 'market.trades.you_confirmed', editable));
  view.appendChild(tradeColumn('market.trades.their_offer', s.theirItems, s.theirConfirmed, 'market.trades.they_confirmed', false));
  box.appendChild(view);

  var actions = mtEl('div', 'trade-actions');
  if (t.status === 'pending' && t.initiator_key === marketMyKey) {
    box.appendChild(mtEl('p', 'mt-empty', i18n.t('market.trades.waiting_accept')));
    actions.appendChild(mtButton('btn-cancel', 'market.trades.cancel_request', 'market.trades.cancel_request_hint', function() { cancelTrade(t.id); }));
  } else if (t.status === 'pending') {
    actions.appendChild(mtButton('btn-confirm', 'market.trades.accept', 'market.trades.accept_hint', function() { respondToTrade(t.id, true); }));
    actions.appendChild(mtButton('btn-cancel', 'market.trades.decline', 'market.trades.decline_hint', function() { respondToTrade(t.id, false); }));
  } else if (editable) {
    if (!s.myConfirmed) {
      actions.appendChild(mtButton('btn-confirm', 'market.trades.confirm', 'market.trades.confirm_hint', function() { confirmTrade(t.id); }));
    } else {
      box.appendChild(mtEl('p', 'mt-empty', i18n.t('market.trades.waiting_them_confirm')));
    }
    actions.appendChild(mtButton('btn-cancel', 'market.trades.cancel_trade', 'market.trades.cancel_trade_hint', function() { cancelTrade(t.id); }));
  } else {
    box.appendChild(mtEl('p', 'mt-empty', i18n.t('market.trades.finished', { status: mtStatusWords(t) })));
  }
  if (actions.children.length) box.appendChild(actions);
}

function tradeColumn(titleKey, items, confirmed, confirmedKey, editable) {
  var col = mtEl('div', 'trade-column');
  col.appendChild(mtEl('h4', 'mt-col-title', i18n.t(titleKey)));
  if (!items.length) col.appendChild(mtEl('p', 'mt-empty', i18n.t('market.trades.nothing_yet')));
  items.forEach(function(item, idx) {
    var row = mtEl('div', 'trade-item');
    row.appendChild(mtEl('span', 'item-name', i18n.t('market.trades.item_line', { name: item.name, n: Amount.badge(item.reference_id, item.quantity || 1) })));
    if (editable) row.appendChild(mtButton('btn btn-sm', 'market.trades.remove', 'market.trades.remove_hint', function() { removeMyItem(idx); }));
    col.appendChild(row);
  });
  if (confirmed) col.appendChild(mtEl('p', 'mt-confirmed', i18n.t(confirmedKey)));
  if (editable) {
    var form = mtEl('div', 'add-item-form');
    var name = mtInput('text', 'mt-item-name', 'market.trades.item_name_placeholder', 'market.trades.item_name_hint', 'market.trades.item_name_placeholder');
    var qty = mtInput('number', 'qty', 'market.trades.item_qty_label', 'market.trades.qty_hint', null);
    qty.value = '1';
    qty.min = '1';
    qty.max = '9999';
    var kind = document.createElement('select');
    kind.className = 'item-type';
    kind.setAttribute('aria-label', i18n.t('market.trades.item_kind_label'));
    kind.setAttribute('data-i18n-tip', 'market.trades.item_kind_hint');
    kind.dataset.tipDesc = i18n.t('market.trades.item_kind_hint');
    ['goods', 'service', 'currency', 'digital', 'other'].forEach(function(k) {
      var o = mtEl('option', null, i18n.t('market.trades.kind_' + k));
      o.value = k;
      kind.appendChild(o);
    });
    form.appendChild(name);
    form.appendChild(qty);
    form.appendChild(kind);
    form.appendChild(mtButton('btn btn-clickable btn-sm', 'market.trades.add', 'market.trades.add_hint', function() { addMyItem(name, qty, kind); }));
    col.appendChild(form);
  }
  return col;
}

// ── Actions ──

function respondToTrade(tradeId, accepted) {
  mtSend({ type: 'trade_response', trade_id: tradeId, accepted: accepted });
}

function confirmTrade(tradeId) {
  mtSend({ type: 'trade_confirm', trade_id: tradeId });
}

async function cancelTrade(tradeId) {
  if (typeof holdConfirm === 'function' && !await holdConfirm(i18n.t('market.trades.cancel_confirm'), { seconds: 3 })) return;
  mtSend({ type: 'trade_cancel', trade_id: tradeId });
}

function addMyItem(nameEl, qtyEl, kindEl) {
  if (!mtActive || mtActive.status !== 'active') return;
  var name = (nameEl.value || '').trim();
  if (!name) { nameEl.focus(); return; }
  var items = mtSides(mtActive).myItems.slice();
  items.push({ item_type: kindEl.value || 'goods', name: name, quantity: parseInt(qtyEl.value, 10) || 1, description: '' });
  if (mtSend({ type: 'trade_update_items', trade_id: mtActive.id, items: items })) {
    nameEl.value = '';
    qtyEl.value = '1';
  }
}

function removeMyItem(idx) {
  if (!mtActive || mtActive.status !== 'active') return;
  var items = mtSides(mtActive).myItems.slice();
  items.splice(idx, 1);
  mtSend({ type: 'trade_update_items', trade_id: mtActive.id, items: items });
}

// ── Starting a trade: with a person, or as an offer on a listing ──

function openTradeRequestModal() {
  if (!mtSignedIn()) return;
  document.getElementById('trade-request-modal').style.display = 'flex';
  document.getElementById('trade-target-input').value = '';
  document.getElementById('trade-message-input').value = '';
  tradeRequestSay('');
  document.getElementById('trade-target-input').focus();
}

function closeTradeRequestModal() {
  document.getElementById('trade-request-modal').style.display = 'none';
}

/** A line inside the start form (a missing partner, a name not found). */
function tradeRequestSay(text) {
  var el = document.getElementById('trade-request-msg');
  if (!el) return;
  el.textContent = text || '';
  el.style.display = text ? '' : 'none';
}

/**
 * The key of the person a trade request is for: {key}, or {error} saying why not. A key is taken
 * as given (in lowercase); a name is looked up in this server's member list, and only a single
 * exact match counts. The relay itself takes keys only, so a name is never sent as one.
 */
async function tradeResolveTarget(raw) {
  var text = String(raw || '').trim();
  if (!text) return { error: i18n.t('market.trades.need_key') };
  if (MT_KEY_RE.test(text.toLowerCase())) return { key: text.toLowerCase() };
  if (!MT_NAME_RE.test(text)) return { error: i18n.t('market.trades.not_name_or_key') };
  var data = null;
  try {
    var r = await fetch('/api/members?search=' + encodeURIComponent(text) + '&limit=50');
    if (!r.ok) throw new Error('HTTP ' + r.status);
    data = await r.json();
  } catch (e) {
    return { error: i18n.t('market.trades.lookup_failed') };
  }
  var want = text.toLowerCase();
  var keys = [];
  ((data && data.members) || []).forEach(function(m) {
    if (!m || typeof m.name !== 'string' || typeof m.public_key !== 'string') return;
    var key = m.public_key.toLowerCase();
    if (m.name.toLowerCase() === want && keys.indexOf(key) < 0) keys.push(key);
  });
  if (keys.length === 1) return { key: keys[0] };
  if (keys.length === 0) return { error: i18n.t('market.trades.no_one_named', { name: text }) };
  return { error: i18n.t('market.trades.many_named', { name: text }) };
}

/**
 * The friendship pass `peer` gave this person, read from Chat's store in this browser, or null.
 * Read afresh for each request, so a pass Chat received after this page opened counts. Read-only:
 * this page never writes Chat's store.
 */
async function tradePassFor(peer) {
  var me = typeof marketMe === 'function' ? marketMe() : null;
  if (!me || !window.hosDmStore || typeof window.getPqDmStoreKey !== 'function') return null;
  // chat-dm-store.js asks window.getDmStoreKey for its key. Chat's crypto.js defines it; this page
  // does not load crypto.js and hands it the same key, derived from the same seed.
  if (typeof window.getDmStoreKey !== 'function') window.getDmStoreKey = window.getPqDmStoreKey;
  try {
    var ok = await window.hosDmStore.init(me, location.host, { readOnly: true });
    return ok ? window.hosDmStore.certFor(peer) : null;
  } catch (e) {
    return null;
  }
}

/** Ask `key` to trade with `note`, the friendship pass riding along when Chat holds one. Returns
 *  false, sending nothing, when the page is not signed in. */
async function mtRequest(key, note) {
  var frame = { type: 'trade_request', target_key: key, message: note };
  var pass = await tradePassFor(key);
  if (pass) frame.friend_cert = pass;
  if (!mtSend(frame)) return false;
  mtPendingTarget = key;
  mtOpenNextWith = key;
  return true;
}

async function sendTradeRequest() {
  var sendBtn = document.getElementById('trade-send-btn');
  if (!mtSignedIn()) { tradeRequestSay(i18n.t('market.trades.not_signed_in')); return; }
  var message = document.getElementById('trade-message-input').value.trim();
  if (sendBtn) sendBtn.disabled = true;
  try {
    var target = await tradeResolveTarget(document.getElementById('trade-target-input').value);
    if (target.error) { tradeRequestSay(target.error); return; }
    if (target.key === marketMyKey) { tradeRequestSay(i18n.t('market.trades.own_key')); return; }
    if (!await mtRequest(target.key, message)) { tradeRequestSay(i18n.t('market.trades.not_signed_in')); return; }
    closeTradeRequestModal();
    mtSay(i18n.t('market.trades.sending'));
  } finally {
    if (sendBtn) sendBtn.disabled = false;
  }
}

// ── Sell orders (the order book, /api/trade/*): game items at a price per unit ──

/**
 * Sign an order book request the way the relay checks it (src/relay/signed_request.rs): a signed
 * request over `content` as its purpose (pq.js pqSignRequest: hum/request/v2, the purpose, the
 * time), the signature in hex. Null when this page is not signed in or signing failed.
 */
async function tradeRestAuth(content) {
  var id = typeof marketIdentity === 'function' ? marketIdentity() : null;
  if (!mtSignedIn() || !id || typeof window.pqSignRequest !== 'function') return null;
  var signed = await window.pqSignRequest(id.dilithiumSecret, content);
  if (!signed) return null;
  return { key: id.dilithiumPublicHex, timestamp: signed.timestamp, signature: signed.sig };
}

function mtOrdersSay(text) {
  var box = document.getElementById('ob-orders-container');
  if (!box) return;
  box.textContent = '';
  box.appendChild(mtEl('p', 'ob-empty', text));
}

function searchOrderBook() {
  var input = document.getElementById('ob-search-item');
  var itemType = (input.value || '').trim();
  if (!itemType) { input.focus(); return; }
  mtLastOrderSearch = itemType;
  fetch('/api/trade/orders?item_type=' + encodeURIComponent(itemType))
    .then(function(r) { return r.json(); })
    .then(function(data) { renderOrderBook(data.orders || [], data.item_type || itemType, data.market_price); })
    .catch(function() { mtOrdersSay(i18n.t('market.orders.load_failed')); });
}

function renderOrderBook(orders, itemType, marketPrice) {
  var priceEl = document.getElementById('ob-market-price');
  if (marketPrice != null) {
    priceEl.textContent = i18n.t('market.orders.last_price', { item: itemType, price: Number(marketPrice).toFixed(2) });
    priceEl.style.display = '';
  } else {
    priceEl.style.display = 'none';
  }
  if (!orders.length) { mtOrdersSay(i18n.t('market.orders.none_for', { item: itemType })); return; }
  var table = mtEl('table', 'ob-table');
  var head = mtEl('tr');
  ['col_seller', 'col_item', 'col_qty', 'col_price', 'col_currency', 'col_total', null].forEach(function(k) {
    head.appendChild(mtEl('th', null, k ? i18n.t('market.orders.' + k) : ''));
  });
  var thead = mtEl('thead');
  thead.appendChild(head);
  table.appendChild(thead);
  var body = mtEl('tbody');
  orders.forEach(function(o) {
    var mine = !!marketMyKey && o.seller_key === marketMyKey;
    var row = mtEl('tr');
    row.appendChild(mtEl('td', null, mine ? i18n.t('common.aside', { words: mtShort(o.seller_key, 12), aside: i18n.t('market.orders.you') }) : mtShort(o.seller_key, 12)));
    row.appendChild(mtEl('td', null, o.item_id ? i18n.t('common.aside', { words: o.item_type, aside: o.item_id }) : o.item_type));
    row.appendChild(mtEl('td', null, o.remaining_qty + '/' + o.quantity));
    row.appendChild(mtEl('td', null, Number(o.price_per_unit).toFixed(2)));
    row.appendChild(mtEl('td', null, o.currency));
    row.appendChild(mtEl('td', null, (o.remaining_qty * o.price_per_unit).toFixed(2)));
    var act = mtEl('td');
    if (mine) act.appendChild(mtButton('cancel-order-btn', 'market.orders.cancel', 'market.orders.cancel_hint', function() { cancelOrder(o.id); }));
    else if (mtSignedIn()) act.appendChild(mtButton('buy-btn', 'market.orders.buy', 'market.orders.buy_hint', function() { promptBuyOrder(o.id, o.remaining_qty, o.price_per_unit); }));
    row.appendChild(act);
    body.appendChild(row);
  });
  table.appendChild(body);
  var box = document.getElementById('ob-orders-container');
  box.textContent = '';
  box.appendChild(table);
}

function promptBuyOrder(orderId, maxQty, pricePerUnit) {
  var qty = prompt(i18n.t('market.orders.buy_prompt', { max: maxQty, price: Number(pricePerUnit).toFixed(2) }), maxQty);
  if (qty === null) return;
  qty = parseInt(qty, 10);
  if (!qty || qty <= 0 || qty > maxQty) { alert(i18n.t('market.orders.bad_quantity')); return; }
  fillOrder(orderId, qty);
}

/** What the server said, or that it could not be reached. */
async function mtOrderAnswer(resp) {
  var data = null;
  try { data = await resp.json(); } catch (e) { data = null; }
  return (data && data.message) || resp.status;
}

async function fillOrder(orderId, quantity) {
  if (!mtSignedIn()) { alert(i18n.t('market.orders.not_signed_in')); return; }
  var auth = await tradeRestAuth('fill_order\n' + orderId + '\n' + quantity);
  if (!auth) { alert(i18n.t('market.orders.sign_failed')); return; }
  try {
    var resp = await fetch('/api/trade/orders/' + orderId + '/fill', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ public_key: auth.key, timestamp: auth.timestamp, signature: auth.signature, quantity: quantity }),
    });
    if (resp.ok) {
      // The server only records the sale (storage/trading.rs fill_trade_order): no items or money
      // move, so the words say so and what to do next, never just "Bought." (2026-11-28).
      alert(i18n.t('market.orders.sale_recorded', { n: quantity }));
      searchOrderBook();
      loadOrderHistory();
    } else {
      alert(i18n.t('market.orders.error', { why: await mtOrderAnswer(resp) }));
    }
  } catch (e) { alert(i18n.t('market.orders.network_error')); }
}

async function createSellOrder() {
  if (!mtSignedIn()) { alert(i18n.t('market.orders.not_signed_in')); return; }
  var itemType = (document.getElementById('ob-create-item').value || '').trim();
  var qty = parseInt(document.getElementById('ob-create-qty').value, 10) || 0;
  var price = parseFloat(document.getElementById('ob-create-price').value) || 0;
  var currency = document.getElementById('ob-create-currency').value || 'credits';
  if (!itemType) { document.getElementById('ob-create-item').focus(); return; }
  if (qty <= 0) { alert(i18n.t('market.orders.qty_positive')); return; }
  if (price <= 0) { alert(i18n.t('market.orders.price_positive')); return; }
  // The relay's api_market.rs trade_order_purpose: every field the order carries (the item, its id,
  // none here, the quantity, the price, the currency), so a signature is for exactly this order.
  var auth = await tradeRestAuth('trade_order\n' + itemType + '\n\n' + qty + '\n' + price + '\n' + currency);
  if (!auth) { alert(i18n.t('market.orders.sign_failed')); return; }
  try {
    var resp = await fetch('/api/trade/orders', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        public_key: auth.key, timestamp: auth.timestamp, signature: auth.signature,
        item_type: itemType, quantity: qty, price_per_unit: price, currency: currency,
      }),
    });
    if (resp.ok) {
      alert(i18n.t('market.orders.posted'));
      document.getElementById('ob-search-item').value = itemType;
      searchOrderBook();
    } else {
      alert(i18n.t('market.orders.error', { why: await mtOrderAnswer(resp) }));
    }
  } catch (e) { alert(i18n.t('market.orders.network_error')); }
}

async function cancelOrder(orderId) {
  if (typeof holdConfirm === 'function' && !await holdConfirm(i18n.t('market.orders.cancel_confirm'), { seconds: 3 })) return;
  if (!mtSignedIn()) { alert(i18n.t('market.orders.not_signed_in')); return; }
  var auth = await tradeRestAuth('cancel_order\n' + orderId);
  if (!auth) { alert(i18n.t('market.orders.sign_failed')); return; }
  try {
    // The signed fields ride in the body: in the address they make about 10 KB, which nginx refuses
    // with 414 (BUG-518).
    var resp = await fetch('/api/trade/orders/' + orderId, {
      method: 'DELETE',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ key: auth.key, timestamp: auth.timestamp, sig: auth.signature }),
    });
    if (resp.ok) {
      if (mtLastOrderSearch) searchOrderBook();
    } else {
      alert(i18n.t('market.orders.error', { why: await mtOrderAnswer(resp) }));
    }
  } catch (e) { alert(i18n.t('market.orders.network_error')); }
}

/** What the person bought and sold from sell orders, folded under the sell orders. */
function loadOrderHistory() {
  if (!mtSignedIn() || !marketMyKey) return;
  fetch('/api/trade/history?key=' + encodeURIComponent(marketMyKey) + '&limit=20')
    .then(function(r) { return r.json(); })
    .then(function(history) { renderOrderHistory(history); })
    .catch(function() { /* the history just stays as it was */ });
}

function renderOrderHistory(history) {
  var box = document.getElementById('ob-history-container');
  if (!box) return;
  box.textContent = '';
  if (!history || !history.length) {
    box.appendChild(mtEl('p', 'mt-empty', i18n.t('market.orders.history_empty')));
    return;
  }
  var table = mtEl('table', 'ob-table');
  var head = mtEl('tr');
  ['col_date', 'col_item', 'col_count', 'col_price', 'col_total', 'col_role'].forEach(function(k) {
    head.appendChild(mtEl('th', null, i18n.t('market.orders.' + k)));
  });
  var thead = mtEl('thead');
  thead.appendChild(head);
  table.appendChild(thead);
  var body = mtEl('tbody');
  history.forEach(function(h) {
    var row = mtEl('tr');
    row.appendChild(mtEl('td', null, new Date(h.timestamp).toLocaleDateString()));
    row.appendChild(mtEl('td', null, h.item_type));
    row.appendChild(mtEl('td', null, String(h.quantity)));
    row.appendChild(mtEl('td', null, Number(h.price_per_unit).toFixed(2)));
    row.appendChild(mtEl('td', null, Number(h.total_price).toFixed(2)));
    row.appendChild(mtEl('td', null, i18n.t(h.buyer_key === marketMyKey ? 'market.orders.role_bought' : 'market.orders.role_sold')));
    body.appendChild(row);
  });
  table.appendChild(body);
  box.appendChild(table);
}

/** The sell-order form's currencies from data/market/order_currencies.json (the desktop reads the
 *  same file, game_market/orders.rs): what an order carries, and its words by key, or the id as it
 *  is (SOL is a name). The page's own options stay when the file does not load. */
function fillOrderCurrencies() {
  fetch('/data/market/order_currencies.json', { cache: 'no-cache' })
    .then(function(r) { return r.json(); })
    .then(function(j) {
      var list = j && Array.isArray(j.currencies) ? j.currencies.filter(function(c) { return c && typeof c.id === 'string'; }) : [];
      var select = document.getElementById('ob-create-currency');
      if (!list.length || !select) return;
      select.textContent = '';
      list.forEach(function(c) {
        var opt = document.createElement('option');
        opt.value = c.id;
        opt.textContent = c.label ? i18n.t(c.label) : c.id;
        select.appendChild(opt);
      });
    })
    .catch(function() { /* the page's own options stay */ });
}

// ── The page's start ──

// What Play's Market does with the one signed-in socket (/shared/market-session.js): reads the trade
// frames, asks for this person's trades and sales once signed in, and says how signing in goes.
marketOn('frame', handleTradeMessage);
marketOn('bound', mtSignedInNow);
marketOn('state', mtSessionState);
document.addEventListener('DOMContentLoaded', function() {
  fillOrderCurrencies();
  marketConnect();
});
