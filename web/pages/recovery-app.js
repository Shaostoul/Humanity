// recovery-app.js: the website's Recovery through trusted people page (/recovery), the mirror of
// the desktop app's Settings > Account > "Recovery through trusted people"
// (src/gui/pages/settings/recovery.rs), in the same words. The protocol is /shared/recovery.js,
// the design docs/design/recovery-through-trusted-people.md.
//
// Three parts:
//  1. Your trusted people: choose them from your friends, how many must help, send the pieces;
//     see who keeps them; take them all back. Needs this browser's account (the recovery phrase
//     Chat keeps here, read through /shared/pq-relay-auth.js).
//  2. Help someone get back in: who is asking, the guidance to check it is really them outside
//     the app, the code they read you, and your piece sent to their new device.
//  3. Lost your device? Ask for help: find your account, open a request, read the code to your
//     trusted people, and restore the account when enough pieces arrive (handed to Chat's own
//     "Restore from recovery phrase" in this tab).

import * as R from '/shared/recovery.js';

const API = '/api/v2/recovery';
const POLL_MS = 5000;
let m = null;

async function noble() {
  if (!m) m = await import('/shared/vendor/noble-pq.bundle.js');
  return m;
}

const $ = (id) => document.getElementById(id);
/** The words for a key (data/i18n/en.json), the desktop app's own wherever both say the thing. */
const t = (key, vars) => window.i18n.t(key, vars);
function say(id, text, kind) {
  const el = $(id);
  if (!el) return;
  el.textContent = text || '';
  el.className = 'rec-msg' + (kind ? ' ' + kind : '');
}
/** A line of the page: its words, and how they look ('', 'muted', 'second', 'warn', 'ok'). */
function line(text, look) {
  const p = document.createElement('p');
  p.textContent = text;
  p.className = look ? 'rec-' + look : '';
  return p;
}
/** A shared button with its words and its hint. */
function button(words, hint, look, press) {
  const b = document.createElement('button');
  b.type = 'button';
  b.className = 'hos-button ' + look;
  b.textContent = words;
  window.i18n.hint(b, hint);
  b.addEventListener('click', press);
  return b;
}
function day(ms) {
  const d = new Date(ms);
  return t('settings.recovery.day', { day: d.getDate(), month: t('calendar.month_' + (d.getMonth() + 1)), year: d.getFullYear() });
}
function names(list) {
  if (list.length <= 1) return list.join('');
  return t('common.list_and', { rest: list.slice(0, -1).join(t('common.list_separator')), last: list[list.length - 1] });
}

async function getJson(path) {
  const res = await fetch(path, { credentials: 'same-origin' });
  let body = null;
  try { body = await res.json(); } catch (_) { /* not JSON */ }
  return { status: res.status, body };
}
async function postJson(path, data) {
  const res = await fetch(path, {
    method: 'POST', credentials: 'same-origin',
    headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(data),
  });
  let body = null;
  try { body = await res.json(); } catch (_) { /* not JSON */ }
  return { status: res.status, body };
}
function errorOf(r, fallback) {
  return (r.body && r.body.error) || fallback || t('settings.recovery_net.error_code', { code: r.status });
}

// ── This browser's account ──

let me = null; // { secret, did, dilHex, kyber }

async function myAccount() {
  if (me) return me;
  if (typeof window.getPqRecoverySeed !== 'function') return null;
  const secret = await window.getPqRecoverySeed();
  if (!secret || secret.length !== 32) return null;
  const mm = await noble();
  const dil = R.dilithiumOf(mm, secret);
  me = { secret, did: R.didForPublicKey(mm, dil.publicKey), dilHex: R.hex(dil.publicKey), kyber: R.kyberOf(mm, secret) };
  return me;
}

/** My friends (people I follow who follow me back), read from Chat's store in this browser. */
async function myFriends(acct) {
  if (!window.hosDmStore || typeof window.getPqDmStoreKey !== 'function') return [];
  if (typeof window.getDmStoreKey !== 'function') window.getDmStoreKey = window.getPqDmStoreKey;
  const ok = await window.hosDmStore.init(acct.dilHex, location.host, { readOnly: true }).catch(() => false);
  if (!ok) return [];
  const keys = Array.from(window.hosDmStore.following).filter((k) => window.hosDmStore.followers.has(k));
  const mm = await noble();
  const K = window.HosKeyCard;
  const verify = (pub, msg, sig) => { try { return !!mm.ml_dsa65.verify(sig, msg, pub); } catch (_) { return false; } };
  const out = [];
  for (const key of keys) {
    let name = key.slice(0, 8), kyberB64 = null, changed = false;
    const r = await getJson('/api/members/' + encodeURIComponent(key)).catch(() => ({ status: 0 }));
    if (r.status === 200 && r.body && r.body.name) name = r.body.name;
    // Their Kyber768 key ONLY from a key card checked here (key cards, 2026-10-22): the one
    // Chat pinned in this browser, else their card from the server, signed by their own
    // identity and naming them. A key that changed waits for them to be accepted in Chat.
    if (K && window.hosDmStore.keyChange(key)) {
      changed = true;
    } else if (K && window.hosDmStore.keySealing(key)) {
      kyberB64 = window.hosDmStore.keySealing(key);
    } else if (K) {
      const c = await getJson('/api/key-card/' + encodeURIComponent(key)).catch(() => ({ status: 0 }));
      const card = c.status === 200 ? K.parseCard(c.body) : null;
      if (card && await K.cardFor(card, key, verify)) kyberB64 = card.kyber;
    }
    let kyber = null;
    if (kyberB64) { try { kyber = R.unb64(kyberB64); } catch (_) { kyber = null; } }
    let did = '';
    try { did = R.didForPublicKey(mm, R.unhex(key)); } catch (_) { continue; }
    out.push({ key, did, name, changed, kyberPublic: kyber && kyber.length === R.KYBER_PUBLIC_LEN ? kyber : null });
  }
  out.sort((a, b) => a.name.localeCompare(b.name));
  return out;
}

// ── 1. Your trusted people ──

let friends = [];

async function loadMySetup() {
  const acct = await myAccount();
  const area = $('mine-status');
  if (!acct) {
    area.replaceChildren(line(t('recovery_page.not_signed_in'), 'muted'));
    $('mine-actions').hidden = true;
    return;
  }
  $('mine-actions').hidden = false;
  area.replaceChildren(line(t('settings.recovery.looking_up_keepers'), 'muted'));
  const r = await getJson(API + '/setup/' + encodeURIComponent(acct.did));
  const mm = await noble();
  const shown = [];
  const active = r.status === 200 ? r.body.active : null;
  if (r.status === 404 || (r.status === 200 && !active)) {
    shown.push(line(t('settings.recovery.no_keepers'), 'second'));
  } else if (r.status !== 200) {
    shown.push(line(t('settings.recovery.look_up_failed', { why: errorOf(r) }), 'warn'));
  } else {
    const rows = [];
    for (const p of active.pieces) {
      let who = t('settings.recovery_net.note_unreadable');
      try {
        const sp = await R.servedPiece(mm, p.object);
        const note = sp.holderDid === acct.did ? await R.openNote(mm, acct.kyber.secretKey, sp) : null;
        if (note) who = note.name + ' (' + note.did + ')';
      } catch (_) { /* shown as unread */ }
      rows.push(who);
    }
    const short = rows.map((w) => w.replace(/ \(did:hum:.*\)$/, ''));
    shown.push(line(t('settings.recovery.keepers', { names: names(short), needed: active.needed }), 'second'));
    rows.forEach((w, i) => shown.push(line(t('settings.recovery.piece', { n: i + 1, keeper: w }), 'muted')));
  }
  if (r.status === 200 && r.body.sending) {
    shown.push(line(t('settings.recovery.sending', { have: r.body.sending.have, total: r.body.sending.total }), 'muted'));
  }
  // One button that says what pressing it does now, as the app's.
  $('mine-choose').textContent = t(active ? 'settings.recovery.change_keepers' : 'settings.recovery.choose');
  window.i18n.hint($('mine-choose'), active ? 'settings.recovery.change_keepers_hint' : 'settings.recovery.choose_hint');
  $('mine-withdraw').hidden = !active;
  if (!active) $('mine-sure').hidden = true;
  // Someone asking for help with my own account.
  const asks = await getJson(API + '/asks').catch(() => ({ status: 0 }));
  const mine = asks.status === 200 && Array.isArray(asks.body) ? asks.body.filter((a) => a.holder_did === acct.did) : [];
  if (mine.length) {
    shown.push(line(t('settings.recovery.asked', { day: day(mine[0].opened_at) }), 'warn'));
    const stop = button(t('settings.recovery.not_me'), 'settings.recovery.not_me_hint', 'danger', notMeClicked);
    stop.id = 'mine-not-me';
    shown.push(stop);
  }
  area.replaceChildren(...shown);
}

async function notMeClicked() {
  const auth = typeof window.getPqSignedAuth === 'function' ? await window.getPqSignedAuth(R.NOT_ME_PURPOSE) : null;
  if (!auth) { say('mine-msg', t('recovery_page.cannot_sign'), 'warn'); return; }
  const r = await postJson(API + '/not-me', auth);
  say('mine-msg', r.status === 200 ? t('settings.recovery_net.stopped') : errorOf(r), r.status === 200 ? 'ok' : 'warn');
  loadMySetup();
}

async function openEditor() {
  const acct = await myAccount();
  if (!acct) return;
  if (!$('editor').hidden) { $('editor').hidden = true; return; }
  $('editor').hidden = false;
  $('editor-list').replaceChildren(line(t('recovery_page.reading_friends'), 'muted'));
  friends = await myFriends(acct);
  $('editor-choice').hidden = !friends.length;
  $('editor-send').disabled = true; // refreshNeeded turns it on once enough are ticked
  if (!friends.length) {
    $('editor-list').replaceChildren(line(t('recovery_page.no_friends'), 'muted'));
    return;
  }
  $('editor-list').replaceChildren(...friends.map((f, i) => {
    const row = document.createElement('label');
    row.className = 'hos-check-row' + (f.kyberPublic ? '' : ' rec-muted');
    const box = document.createElement('input');
    box.type = 'checkbox';
    box.className = 'hos-check';
    box.dataset.i = String(i);
    box.disabled = !f.kyberPublic;
    window.i18n.hint(box, 'settings.recovery.friend_hint');
    box.addEventListener('change', refreshNeeded);
    const words = document.createElement('span');
    words.textContent = f.kyberPublic ? f.name : f.changed ? t('settings.recovery.friend_key_changed', { name: f.name }) : f.name + ' ' + t('recovery_page.friend_no_card');
    row.append(box, words);
    return row;
  }));
  refreshNeeded();
}

function chosenPeople() {
  return Array.from($('editor-list').querySelectorAll('input[type=checkbox]:checked')).map((c) => friends[Number(c.dataset.i)]);
}

function refreshNeeded() {
  const n = chosenPeople().length;
  const sel = $('editor-needed');
  const was = Number(sel.value) || 0;
  sel.replaceChildren();
  for (let k = R.MIN_NEEDED; k <= Math.max(R.MIN_NEEDED, n); k++) {
    const o = document.createElement('option');
    o.value = String(k);
    o.textContent = t('settings.recovery.needed_of', { needed: k, total: Math.max(n, R.MIN_NEEDED) });
    sel.appendChild(o);
  }
  // Suggested: more than half of them (2 of 3, 3 of 5), never fewer than 2.
  sel.value = String(was >= R.MIN_NEEDED && was <= n ? was : Math.max(R.MIN_NEEDED, Math.min(n, Math.floor(n / 2) + 1)));
  const ok = n >= R.MIN_PEOPLE && n <= R.MAX_PEOPLE;
  $('editor-send').disabled = !ok;
  say('editor-msg', ok ? '' : t('settings.recovery.choose_between', { min: R.MIN_PEOPLE, max: R.MAX_PEOPLE }));
}

async function sendPieces() {
  const acct = await myAccount();
  const people = chosenPeople();
  const needed = Number($('editor-needed').value);
  if (!acct || people.length < R.MIN_PEOPLE) return;
  $('editor-send').disabled = true;
  say('editor-msg', t('recovery_page.locking'));
  let n = 0, total = 0;
  try {
    const mm = await noble();
    const { submissions } = await R.buildSetup(mm, { secret: acct.secret, people, needed, createdAt: Date.now() });
    total = submissions.length;
    for (let i = 0; i < submissions.length; i++) {
      n = i + 1;
      say('editor-msg', t('recovery_page.sending_piece', { n, total }));
      const r = await postJson('/api/v2/objects', submissions[i]);
      if (r.status !== 200) throw new Error(errorOf(r));
    }
    say('mine-msg', t('settings.recovery_net.sent', { names: names(people.map((p) => p.name)) }), 'ok');
    say('editor-msg', '');
    $('editor').hidden = true;
    loadMySetup();
  } catch (e) {
    const why = e.message || e;
    say('editor-msg', n ? t('settings.recovery_net.piece_refused', { n, total, why }) : t('recovery_page.nothing_sent', { why }), 'warn');
  } finally {
    $('editor-send').disabled = false;
  }
}

/** Taking every piece back asks first, on a line of its own under the buttons, as the app does. */
async function withdrawAll() {
  $('mine-sure').hidden = true;
  const auth = typeof window.getPqSignedAuth === 'function' ? await window.getPqSignedAuth(R.WITHDRAW_PURPOSE) : null;
  if (!auth) { say('mine-msg', t('recovery_page.cannot_sign'), 'warn'); return; }
  const r = await postJson(API + '/withdraw', auth);
  say('mine-msg', r.status === 200 ? t('settings.recovery_net.withdrawn') : errorOf(r), r.status === 200 ? 'ok' : 'warn');
  loadMySetup();
}

// ── 2. Help someone get back in ──

/** The piece I keep for `holderDid`, opened: { piece, opened } or null. */
async function myPieceFor(acct, holderDid) {
  const r = await getJson(API + '/setup/' + encodeURIComponent(holderDid));
  if (r.status !== 200 || !r.body || !r.body.active) return null;
  const mm = await noble();
  for (const p of r.body.active.pieces) {
    let sp;
    try { sp = await R.servedPiece(mm, p.object); } catch (_) { continue; }
    if (sp.holderDid !== holderDid) continue;
    const opened = await R.openPiece(mm, acct.kyber.secretKey, sp);
    if (opened) return { piece: sp, opened, needed: r.body.active.needed };
  }
  return null;
}

let friendNames = null;
async function nameOf(acct, did) {
  if (!friendNames) {
    friendNames = {};
    for (const f of await myFriends(acct)) friendNames[f.did] = f.name;
  }
  return friendNames[did] || did;
}

async function checkAsking() {
  const acct = await myAccount();
  const area = $('help-asking');
  if (!acct) {
    area.replaceChildren(line(t('recovery_page.help_not_signed_in'), 'muted'));
    $('help-form').hidden = true;
    return;
  }
  $('help-form').hidden = false;
  area.replaceChildren(line(t('settings.recovery.checking_asking'), 'muted'));
  const asks = await getJson(API + '/asks').catch(() => ({ status: 0 }));
  const lines = [];
  if (asks.status === 200 && Array.isArray(asks.body)) {
    const seen = new Set();
    for (const a of asks.body) {
      if (seen.has(a.holder_did) || a.holder_did === acct.did) continue;
      seen.add(a.holder_did);
      if (await myPieceFor(acct, a.holder_did)) {
        lines.push(line(t('settings.recovery.is_asking_since', { name: await nameOf(acct, a.holder_did), day: day(a.opened_at) }), 'asking'));
      }
    }
  }
  area.replaceChildren(...(lines.length ? lines : [line(t('settings.recovery.nobody_asking'), 'muted')]));
}

let lookup = null; // { code, holderDid, key, name, slot, share, token, needed }

/** Look up the code a person read me: the request, a check that its key is the one the code
 *  names, and my piece for its account. Nothing is sent yet. */
async function lookUpCode() {
  const acct = await myAccount();
  if (!acct) return;
  lookup = null;
  $('help-found').hidden = true;
  $('help-confirm').checked = false;
  $('help-send').disabled = true;
  const code = R.normalizeCode($('help-code').value);
  if (!code) { say('help-msg', t('settings.recovery_net.not_a_code'), 'warn'); return; }
  say('help-msg', t('settings.recovery.looking_up_request'));
  try {
    const r = await getJson(API + '/ask/' + encodeURIComponent(code));
    if (r.status !== 200) { say('help-msg', r.status === 404 ? t('settings.recovery_net.no_request') : errorOf(r), 'warn'); return; }
    const mm = await noble();
    const key = R.unb64(r.body.one_time_key_b64);
    if (R.askCode(mm, r.body.holder_did, key) !== code) {
      say('help-msg', t('settings.recovery_net.mismatch'), 'warn');
      return;
    }
    const mine = await myPieceFor(acct, r.body.holder_did);
    if (!mine) { say('help-msg', t('settings.recovery_net.no_piece'), 'warn'); return; }
    const name = await nameOf(acct, r.body.holder_did);
    lookup = { code, holderDid: r.body.holder_did, key, name, slot: mine.piece.payload.slot, share: mine.opened.share, token: mine.opened.token, needed: mine.needed };
    $('help-who').textContent = t('settings.recovery.is_asking', { name });
    $('help-confirm-words').textContent = t('settings.recovery.spoke_to', { name });
    $('help-found').hidden = false;
    say('help-msg', '');
  } catch (e) {
    say('help-msg', t('settings.recovery.look_up_failed', { why: e.message || e }), 'warn');
  }
}

/** Send my piece to the device that asked, sealed to its one-time key. */
async function sendMyPiece() {
  if (!lookup || !$('help-confirm').checked) return;
  $('help-send').disabled = true;
  try {
    const mm = await noble();
    const sealed = await R.sealAnswer(mm, lookup.key, lookup.code, lookup.holderDid, lookup.slot, lookup.share);
    const a = await postJson(API + '/answer', { code: lookup.code, slot: lookup.slot, token_b64: R.b64(lookup.token), sealed_b64: R.b64(sealed) });
    if (a.status !== 200) { say('help-msg', errorOf(a), 'warn'); $('help-send').disabled = false; return; }
    say('help-msg', t('settings.recovery_net.piece_sent', { name: lookup.name, needed: lookup.needed, arrived: a.body.answered }), 'ok');
    lookup = null;
    $('help-found').hidden = true;
    $('help-code').value = '';
  } catch (e) {
    say('help-msg', t('recovery_page.nothing_sent', { why: e.message || e }), 'warn');
    $('help-send').disabled = false;
  }
}

async function piecesIKeep() {
  const acct = await myAccount();
  if (!acct) return;
  const area = $('help-kept');
  area.replaceChildren(line(t('recovery_page.checking_friends'), 'muted'));
  const kept = [];
  for (const f of await myFriends(acct)) {
    if (await myPieceFor(acct, f.did)) kept.push(f.name);
  }
  area.replaceChildren(kept.length ? line(t('settings.recovery.keep_for', { names: names(kept) })) : line(t('settings.recovery.keep_none'), 'muted'));
}

// ── 3. Lost your device? Ask for help ──

let ask = null; // { holderDid, name, code, oneTime, needed, total, timer }

async function findAccount() {
  const typed = $('ask-who').value.trim();
  const area = $('ask-found');
  area.replaceChildren();
  if (!typed) return;
  if (R.accountIdOk(typed)) { chooseAccount(typed, typed); return; }
  const r = await getJson('/api/members?search=' + encodeURIComponent(typed) + '&limit=20');
  const mm = await noble();
  const matches = (r.body && r.body.members ? r.body.members : []).filter((x) => x.name && x.name.toLowerCase() === typed.toLowerCase());
  if (!matches.length) { area.replaceChildren(line(t('settings.recovery_net.no_one_named', { name: typed }), 'warn')); return; }
  const picks = [];
  for (const x of matches) {
    let did = '';
    try { did = R.didForPublicKey(mm, R.unhex(x.public_key)); } catch (_) { continue; }
    picks.push(button(x.name + ' (' + did + ')', 'recovery_page.pick_account_hint', 'secondary', () => chooseAccount(did, x.name)));
  }
  area.replaceChildren(...picks);
  if (matches.length === 1 && picks.length) picks[0].click();
}

async function chooseAccount(did, name) {
  const r = await getJson(API + '/setup/' + encodeURIComponent(did));
  if (r.status !== 200 || !r.body.active) {
    $('ask-found').replaceChildren(line(t('settings.recovery_net.no_trusted'), 'warn'));
    return;
  }
  ask = { holderDid: did, name, needed: r.body.active.needed, total: r.body.active.total };
  const open = button(t('settings.recovery.ask_help'), 'settings.recovery.ask_help_hint', 'primary', openAsk);
  open.id = 'ask-open';
  $('ask-found').replaceChildren(line(t('settings.recovery.found', { name, did, needed: ask.needed, total: ask.total })), open);
}

async function openAsk() {
  const mm = await noble();
  const one = R.newOneTimeAsk(mm);
  const r = await postJson(API + '/ask', { holder_did: ask.holderDid, one_time_key_b64: R.b64(one.publicKey), close_hash: R.closeHash(mm, one.closeSecret) });
  if (r.status !== 200) { $('ask-found').append(line(errorOf(r), 'warn')); return; }
  const code = R.askCode(mm, ask.holderDid, one.publicKey);
  if (r.body.code !== code) { $('ask-found').append(line(t('settings.recovery_net.other_code'), 'warn')); return; }
  Object.assign(ask, { code, oneTime: one, needed: r.body.needed, total: r.body.total });
  $('ask-step1').hidden = true;
  $('ask-step2').hidden = false;
  $('ask-code').textContent = R.showCode(code);
  const link = location.origin + '/recovery#help=' + code;
  drawQr($('ask-qr'), link);
  pollAnswers();
}

function drawQr(canvas, text) {
  if (typeof window.qrcode !== 'function' || !canvas) return;
  const qr = window.qrcode(0, 'M');
  qr.addData(text);
  qr.make();
  const n = qr.getModuleCount();
  const cell = Math.max(2, Math.floor(200 / n));
  canvas.width = canvas.height = n * cell + 2 * cell;
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = '#fff'; // theme-exempt: a QR code is dark on light whatever the theme
  ctx.fillRect(0, 0, canvas.width, canvas.height);
  ctx.fillStyle = '#000'; // theme-exempt: as above
  for (let r = 0; r < n; r++) for (let c = 0; c < n; c++) if (qr.isDark(r, c)) ctx.fillRect((c + 1) * cell, (r + 1) * cell, cell, cell);
}

async function pollAnswers() {
  if (!ask || !ask.code) return;
  const r = await getJson(API + '/ask/' + encodeURIComponent(ask.code)).catch(() => ({ status: 0 }));
  if (r.status === 404) { say('ask-progress', t('settings.recovery.ended', { days: R.ASK_DAYS }), 'warn'); return; }
  if (r.status === 200) {
    const mm = await noble();
    const shares = [];
    for (const a of r.body.answers || []) {
      const s = await R.openAnswer(mm, ask.oneTime.secretKey, ask.code, ask.holderDid, a.slot, R.unb64(a.sealed_b64));
      if (s) shares.push(s);
    }
    say('ask-progress', t('settings.recovery.arrived', { arrived: shares.length, needed: r.body.needed }));
    if (r.body.needed && shares.length >= r.body.needed) {
      const secret = R.rebuild(mm, shares, r.body.needed, ask.holderDid);
      if (secret) { await rebuilt(secret); return; }
      say('ask-progress', t('settings.recovery.do_not_fit', { arrived: shares.length }), 'warn');
    }
  }
  ask.timer = setTimeout(pollAnswers, POLL_MS);
}

async function rebuilt(secret) {
  const words = typeof window.pqPhraseWords === 'function' && Array.isArray(window.BIP39_ENGLISH)
    ? await window.pqPhraseWords(secret, window.BIP39_ENGLISH) : null;
  await postJson(API + '/close', { code: ask.code, close_secret_b64: R.b64(ask.oneTime.closeSecret) }).catch(() => null);
  $('ask-step2').hidden = true;
  $('ask-step3').hidden = false;
  if (!words) { say('ask-done-msg', t('recovery_page.not_a_phrase'), 'warn'); return; }
  $('ask-restore').onclick = () => {
    try {
      sessionStorage.setItem('hum_restore_words', words.join(' '));
      sessionStorage.setItem('hum_restore_name', ask.name && !R.accountIdOk(ask.name) ? ask.name : '');
    } catch (_) { /* the restore box will be empty; the words are not shown here */ }
    location.href = '/chat';
  };
}

async function stopAsking() {
  if (ask && ask.code) {
    clearTimeout(ask.timer);
    await postJson(API + '/close', { code: ask.code, close_secret_b64: R.b64(ask.oneTime.closeSecret) }).catch(() => null);
  }
  ask = null;
  $('ask-step2').hidden = true;
  $('ask-step1').hidden = false;
  $('ask-found').replaceChildren();
}

// ── Wiring ──

function wire() {
  $('mine-choose').addEventListener('click', openEditor);
  $('mine-again').addEventListener('click', loadMySetup);
  $('mine-withdraw').addEventListener('click', () => { $('mine-sure').hidden = false; });
  $('mine-sure-yes').addEventListener('click', withdrawAll);
  $('mine-sure-no').addEventListener('click', () => { $('mine-sure').hidden = true; });
  $('editor-send').addEventListener('click', sendPieces);
  $('editor-cancel').addEventListener('click', () => { $('editor').hidden = true; });
  $('help-look').addEventListener('click', lookUpCode);
  $('help-code').addEventListener('keydown', (e) => { if (e.key === 'Enter') lookUpCode(); });
  $('help-confirm').addEventListener('change', () => { $('help-send').disabled = !($('help-confirm').checked && lookup); });
  $('help-send').addEventListener('click', sendMyPiece);
  $('help-check').addEventListener('click', checkAsking);
  $('help-kept-btn').addEventListener('click', piecesIKeep);
  $('ask-find').addEventListener('click', findAccount);
  $('ask-who').addEventListener('keydown', (e) => { if (e.key === 'Enter') findAccount(); });
  $('ask-stop').addEventListener('click', stopAsking);
  const help = /[#&]help=([0-9A-Za-z-]+)/.exec(location.hash);
  if (help) {
    $('help-code').value = help[1];
    $('help').scrollIntoView();
  }
  loadMySetup().catch((e) => say('mine-msg', String(e && e.message || e), 'warn'));
  checkAsking().catch((e) => say('help-msg', String(e && e.message || e), 'warn'));
}

if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', wire); else wire();
