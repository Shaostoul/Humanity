// ── chat-privacy.js ───────────────────────────────────────────────────────
// Privacy levels (2026-08-23, mirrors native src/gui/pages/privacy.rs).
// Every user chooses how visible to be at first connect, and the default is
// maximum privacy. The levels, what each sets and how a choice is kept are
// /shared/privacy-tiers.js (HosPrivacyTiers), shared with Settings > Privacy,
// which can change them later (BUG-237, 2026-11-03: until then the website
// never showed the choice again). A level presets two real switches:
//   - hide_presence  → relay `privacy_update` (server-enforced: never
//     online, no last_seen stored, no join/leave/typing signals)
//   - directory_unlisted → privacy.directory in the profile privacy JSON,
//     "listed" or "unlisted" (only "listed" puts a person in the member
//     directory, BUG-241), applied by merging into the local profile store
//     and pushing via pushProfileToRelay().
// The level last used ('humanity_privacy_tier') and the presence switch
// ('humanity_hide_presence') are kept in this browser; the presence choice is
// told to each server on every fresh connection (the flags are per server),
// and to this one at once when Settings changes it in another tab.
// Depends on: app.js (ws, myKey), chat-profile.js (pushProfileToRelay),
// chat-ui.js (addSystemMessage), /shared/privacy-tiers.js, /shared/i18n.js.
// ─────────────────────────────────────────────────────────────────────────

let _privacyTiers = null;         // loaded tier defs
let _privacyModalShown = false;   // once per page load
// A page (a test harness) that has not loaded /shared/privacy-tiers.js: no levels, no chooser.
const P_MISSING = { defaultTier: 'private', tiers: [] };

async function loadPrivacyTiers() {
  if (_privacyTiers) return _privacyTiers;
  const P = window.HosPrivacyTiers;
  if (!P) return P_MISSING;
  _privacyTiers = await P.loadTiers((url) => fetch(url), window.i18n ? (k) => i18n.has(k) : null);
  return _privacyTiers;
}

/** A level's words, by key (privacy_tiers.json holds keys; a page with no words shows the key). */
function tierWords(key) {
  return window.i18n ? i18n.t(key) : key;
}

/** Tell the connected server the presence choice this browser keeps (none when never chosen). */
function sendPresenceChoice() {
  const frame = window.HosPrivacyTiers ? window.HosPrivacyTiers.reassertFrame(localStorage) : null;
  if (frame && ws && ws.readyState === WebSocket.OPEN) ws.send(JSON.stringify(frame));
}

/** Apply a tier: server presence flag + directory listing + persistence. */
async function applyPrivacyTier(tierId) {
  const { tiers } = await loadPrivacyTiers();
  const P = window.HosPrivacyTiers;
  const tier = P ? P.tierById(tiers, tierId) : null;
  if (!tier) return;
  // 1) Both switches and the level are kept in this browser; the directory choice is recorded
  // as changed in the profile, so the push carries it on top of the server's copy (BUG-195's
  // review: it was never sent once only changes made here went).
  const frame = P.applyTier(localStorage, tier, window.HosProfileChanges || null);
  // 2) Presence (server-enforced).
  if (ws && ws.readyState === WebSocket.OPEN) ws.send(JSON.stringify(frame));
  // 3) The directory, with the profile.
  try {
    if (typeof pushProfileToRelay === 'function') pushProfileToRelay();
  } catch (e) {
    console.warn('privacy tier profile push failed:', e && e.message);
  }
  if (typeof addSystemMessage === 'function') {
    // Settings > Privacy has the levels and both switches since BUG-237 (2026-11-03).
    // (shell.js loads the words before anything here runs; a test page that has not loaded them
    // gets the level's name alone.)
    const name = tierWords(tier.name);
    addSystemMessage(esc(window.i18n ? i18n.t('privacy.web_level_set', { level: name }) : name));
  }
}

/** Re-assert the persisted choice on a fresh connection (flags are
 *  per-server; a new or wiped server learns the choice immediately). */
async function reassertPrivacyTier() {
  sendPresenceChoice();
}

// Settings > Privacy in another tab changed the presence switch (or a level): tell this server
// now, on this tab's signed-in socket. Settings tells the server itself too when it can sign in;
// with the key locked there, this is how the change goes at once.
if (typeof window.addEventListener === 'function') {
  window.addEventListener('storage', (e) => {
    if (e && window.HosPrivacyTiers && e.key === window.HosPrivacyTiers.PRESENCE_KEY) sendPresenceChoice();
  });
}

/**
 * The privacy explanation above the choice. Its second sentence (step D,
 * docs/design/blocking-and-safe-mode.md 10e, REPORT_PRIVACY_SENTENCE in
 * /shared/report.js) is the other side of reports the admins can check: a DM
 * is signed, so whoever receives it can show others who wrote it.
 */
function privacyExplanationText() {
  const signed = typeof REPORT_PRIVACY_SENTENCE === 'string' ? REPORT_PRIVACY_SENTENCE : '';
  // "Direct messages", not "your messages" (2026-11-03): channel posts are public (BUG-223). The
  // scope sentence says Settings > Privacy can change it later (true since BUG-237).
  if (!window.i18n) return signed;
  // Joined as the language joins sentences (Chinese puts no space between them).
  return [signed, i18n.t('privacy.web_modal_scope')].filter(Boolean)
    .reduce((first, second) => i18n.t('common.two_sentences', { first, second }), i18n.t('privacy.web_modal_intro'));
}

/** First-connect chooser. Called from app.js once identity is confirmed. */
async function maybeShowPrivacyTierModal() {
  if (!window.HosPrivacyTiers) return;
  // The presence choice goes to this server on every connect, whether or not a level was ever
  // picked (Settings can set the switch on its own) and after the chooser was shown once here.
  sendPresenceChoice();
  if (_privacyModalShown || localStorage.getItem('humanity_privacy_tier')) return;
  _privacyModalShown = true;
  const { defaultTier, tiers } = await loadPrivacyTiers();
  let selected = defaultTier;

  const overlay = document.createElement('div');
  overlay.id = 'privacy-tier-modal';
  overlay.style.cssText = 'position:fixed;inset:0;z-index:var(--z-shade);background:rgba(0,0,0,0.6);display:flex;align-items:center;justify-content:center;padding:16px;';
  const cards = tiers.map((t) => `
    <label class="privacy-tier-card" data-tier="${esc(t.id)}" style="display:block;border:var(--line);border-radius:10px;padding:10px 12px;margin-bottom:8px;cursor:pointer;background:var(--bg-secondary);">
      <div style="display:flex;align-items:center;gap:8px;">
        <input type="radio" name="privacy-tier" value="${esc(t.id)}"${t.id === defaultTier ? ' checked' : ''}>
        <span style="font-weight:700;">${esc(tierWords(t.name))}</span>
        <span style="color:var(--text-muted);font-size:0.78rem;">${esc(tierWords(t.tagline))}</span>
      </div>
      <div style="margin:4px 0 0 24px;color:var(--text-muted);font-size:0.78rem;line-height:1.4;">${esc(tierWords(t.description))}</div>
    </label>`).join('');
  overlay.innerHTML = `
    <div style="max-width:520px;width:100%;max-height:90vh;overflow-y:auto;background:var(--bg-primary);border:var(--line);border-radius:12px;padding:18px;">
      <h2 style="margin:0 0 6px;font-size:1.05rem;">${esc(tierWords('privacy.modal_title'))}</h2>
      <p style="margin:0 0 12px;color:var(--text-muted);font-size:0.8rem;line-height:1.45;">
        ${esc(privacyExplanationText())}
      </p>
      ${cards}
      <button id="privacy-tier-apply" class="vr-btn" style="width:100%;margin-top:8px;font-size:0.85rem;padding:10px;">${esc(tierWords('privacy.modal_apply'))}</button>
    </div>`;
  document.body.appendChild(overlay);
  overlay.querySelectorAll('input[name="privacy-tier"]').forEach((r) => {
    if (window.i18n) i18n.hint(r, 'privacy.tier_card_hint');
    r.onchange = () => { selected = r.value; };
  });
  const apply = document.getElementById('privacy-tier-apply');
  if (window.i18n) i18n.hint(apply, 'privacy.modal_apply_hint');
  apply.onclick = async () => {
    await applyPrivacyTier(selected);
    overlay.remove();
    // Protection-by-default nudge: if the seed still sits unwrapped in
    // localStorage, walk straight into the key-protection flow (it has
    // its own explanation and can be skipped). A stolen laptop or a
    // malicious extension is the likeliest real-world attack on a user;
    // the passphrase wrap is the defense.
    try {
      if (!HosKey.isProtected() && typeof openKeyProtectionModal === 'function') {
        openKeyProtectionModal();
      }
    } catch {}
  };
}

// (The "Relay my calls" switch that stood here since 2026-08-23 is gone: since
// step E every call and voice room goes through the server for everyone, with
// no direct option to switch to. chat-voice-rooms.js, "Calls go through the
// server".)

// ── Account sovereignty controls (2026-08-23) ────────────────────────────
// Export + erase, injected into the account/identity block so they are
// one click from where the user manages who they are.
//
// The export is an HTTP download as of 2026-09-06. It used to be a WebSocket
// request whose reply arrived as one account_export_data message, which meant
// the relay broadcast the whole export to every connected client's task before
// filtering it down to us, against a 128 KB socket message ceiling. A file
// download is what this always was; now it is served as one.

async function exportMyAccountData() {
  const say = (m) => { if (typeof addSystemMessage === 'function') addSystemMessage(m); };
  // Signed the way every other chat-side REST call is: a signed request (pq.js: hum/request/v2,
  // the purpose, the time) via pqSignMyRequest, never a chat line's shape.
  // pq-relay-auth.js is loaded here only for the Calendar's reminders to open my events
  // (chat-reminders.js, rung 3f); requests from this page are signed through pq.js.
  const timestamp = pqRequestTimestamp();
  const sig = await pqSignMyRequest('account_export', timestamp);
  if (!sig) {
    say(i18n.t('chat.safety.export_no_sign'));
    return;
  }
  const auth = { key: myIdentity.publicKeyHex, timestamp, sig };
  say(i18n.t('chat.safety.export_preparing'));
  try {
    const res = await fetch('/api/account/export', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(auth),
    });
    if (!res.ok) {
      // The server's words, marked as its own (the owner branch's seventh review, H1 (c)).
      const why = await res.text();
      if (why && typeof addServerMessage === 'function') addServerMessage(i18n.t('chat.safety.export_failed', { error: why }));
      else say(i18n.t('chat.safety.export_failed', { error: 'HTTP ' + res.status }));
      return;
    }
    const blob = await res.blob();
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = 'humanityos-account-export-' + new Date().toISOString().slice(0, 10) + '.json';
    document.body.appendChild(a);
    a.click();
    a.remove();
    // Revoke on the next tick: revoking synchronously can cancel the download
    // in some browsers before it has read the blob.
    setTimeout(() => URL.revokeObjectURL(a.href), 10000);
    say(i18n.t('chat.safety.export_done'));
  } catch (e) {
    say(i18n.t('chat.safety.export_failed', { error: e && e.message ? e.message : e }));
  }
}

// What the server keeps AFTER an erase, said before the person decides (BUG-135, the
// operator's option 2, 2026-10-04): the server remembers for a limited time that the account
// was erased, so the person's other devices do not sign them up again by themselves. `days`
// is this server's own setting (GET /api/server-info `erased_accounts_ttl_days`); null when it
// could not be read, and then the sentence is empty: nothing is promised about a server whose
// number we do not have (review finding 6). "Up to" because the server forgets the entry
// within that many days, never later (finding 4); the backups clause because a copy rides in
// them until each is deleted (finding 2). The same words as native
// (src/relay/storage/erased_accounts.rs `erase_memory_sentence`).
function eraseMemorySentence(days) {
  if (!(Number.isInteger(days) && days > 0)) return '';
  return i18n.tn('privacy.erase.remembered', days);
}

async function eraseMemoryDays() {
  try {
    const res = await fetch('/api/server-info');
    if (!res.ok) return null;
    const info = await res.json();
    return Number.isInteger(info && info.erased_accounts_ttl_days) ? info.erased_accounts_ttl_days : null;
  } catch (e) {
    return null;
  }
}

async function deleteMyAccount() {
  const remembered = eraseMemorySentence(await eraseMemoryDays());
  // What stays, and why: one text with the desktop app's Settings (BUG-279, 2026-11-07).
  const stays = i18n.t('privacy.erase_what_stays') + '\n\n' + i18n.t('settings.account.erase_key_stays');
  const confirm = i18n.t('privacy.erase.confirm');
  const question = remembered ? i18n.t('privacy.erase.confirm_remembered', { confirm, remembered }) : confirm;
  if (!await holdConfirm(question + '\n\n' + stays, { seconds: 5, confirmLabel: i18n.t('privacy.erase.hold') })) return;
  const typed = prompt(
    i18n.t('privacy.erase.last_warning') + '\n\n'
    + (remembered ? remembered + '\n\n' : '')
    + i18n.t('privacy.erase.type_name'));
  if (!typed || !typed.trim()) return;
  if (!ws || ws.readyState !== WebSocket.OPEN) return;
  // The erase carries the signed withdrawal of my profile's copy on the linked servers
  // (chat-profile.js accountDeleteFrame, BUG-191), so this server takes it off them before it
  // erases. It is sent on the socket the person confirmed on, or not at all: signing takes a
  // moment, and a reconnect meanwhile may be to another server.
  const sock = ws;
  const frame = typeof accountDeleteFrame === 'function'
    ? await accountDeleteFrame(typed.trim())
    : { type: 'account_delete', confirm_name: typed.trim() };
  if (ws !== sock || sock.readyState !== WebSocket.OPEN) {
    if (typeof addSystemMessage === 'function') addSystemMessage(i18n.t('privacy.erase.not_sent'));
    return;
  }
  sock.send(JSON.stringify(frame));
}

function injectAccountDataButtons() {
  const host = document.getElementById('my-identity');
  if (!host || document.getElementById('account-data-controls')) return;
  const div = document.createElement('div');
  div.id = 'account-data-controls';
  div.style.cssText = 'display:flex;gap:6px;margin-top:8px;';
  div.innerHTML =
    '<button class="vr-btn" style="flex:1;font-size:0.7rem;" ' + hosOn.attr('click', 'openSafetyPanel()') + ' title="' + reachEsc(i18n.t('chat.safety.open_hint')) + '">' + reachEsc(i18n.t('settings.sections.safety')) + '</button>'
    + '<button class="vr-btn" style="flex:1;font-size:0.7rem;" ' + hosOn.attr('click', 'exportMyAccountData()') + ' title="' + reachEsc(i18n.t('chat.safety.export_hint')) + '">' + reachEsc(i18n.t('settings.account.export')) + '</button>'
    + '<button class="vr-btn" style="flex:1;font-size:0.7rem;color:var(--danger);" ' + hosOn.attr('click', 'deleteMyAccount()') + ' title="' + reachEsc(i18n.t('privacy.erase.button_hint')) + '">' + reachEsc(i18n.t('privacy.erase.button')) + '</button>';
  host.appendChild(div);
}
setTimeout(injectAccountDataButtons, 500);

// ── Safety: who can reach me (step B, 2026-10-09) ────────────────────────
// docs/design/blocking-and-safe-mode.md 10c, mirroring native Settings >
// Safety. One row per kind of contact (Messages, Voice messages, Calls,
// Gifts; voice messages since 2026-12-08), each with
// one of five audiences; the words, defaults and rules are /shared/reach.js.
// The relay enforces the choice and its `reach_settings` is the source of
// truth for what this page shows: a change goes out as `reach_set` and the
// row shows the relay's answer, not our guess. Also here: the "People I
// choose" list (10c-ii: each friend with a Message, Call and Give tick; a
// change re-issues their pass with the `may` the ticks give, chat-social.js
// setFriendTick), the refusal notice (`reach_refused`) with the contact request
// that goes by itself when the person's own Follow or message was refused
// (2026-12-20), and the Requests list (contact requests, and DMs from people
// these settings refuse, shown by name only).

let reachKnown = null;   // the last `reach_settings` from the relay; null until it says
let reachSaving = null;  // {kind, audience, timer} while a `reach_set` awaits its answer
const REACH_SAVE_WAIT_MS = 8000;
// One refusal notice per person a minute: one refused send is often several
// puts (a follow notice, then the message), and each is refused. A contact
// request that goes by itself always draws one.
const reachNoticeShown = new Map();
const REACH_NOTICE_QUIET_MS = 60000;
// People whose gate refused a message from me this session (`reach_refused`): the desktop app's
// `Refusal::Refused`, without which no contact request goes by itself.
const reachRefused = new Set();
// People whose contact request was refused this session (`reach_refused` with `request: true`):
// they are not taking requests, so none goes to them again.
const reachNotTaking = new Set();
// The refusal notices drawn this session, by person (their elements), so what became of the
// contact request (sent, not confirmed, not taking requests) changes their words in place.
const reachNotices = new Map();
// THE CONTACT REQUEST GOES BY ITSELF (operator, 2026-12-20; the desktop app's engine/reach.rs
// ask_by_itself, which says why): people the person just did something toward that their gate
// may refuse (followed them, or wrote them a message that was refused), and when. A refusal for
// one of them within REACH_ACT_WAIT_MS sends the contact request, once (reachAskIfWanted). Twice
// the 30 s a pass put waits for its answer (chat-social.js PASS_ANSWER_WAIT_MS), as the desktop's
// ACT_WAIT, so a pass on its way when the refusal came still finds the mark when it settles.
const reachWanted = new Map();
const REACH_ACT_WAIT_MS = 60000;
// The contact requests sent this session, by person: 'sending' until the server answers, then
// 'sent'. One not taken is forgotten, so the person's next message sends it again (the desktop
// app's `Refusal::RequestSent`).
const reachAsked = new Map();
// A refused voice message's notice (2026-12-08), once a minute per person and counted apart from
// the offer above, so a refused text after it still offers a contact request (the desktop app's
// engine/reach.rs on_reach_refused: VoiceRefused, then Refused).
const reachVoiceRefusedShown = new Map();

/** The settings in force: the relay's word, or the safe defaults until it has spoken. */
function reachCurrent() {
  return reachKnown || reachSettingsFrom(null);
}

/** HTML-escape for the strings this section builds (pure: no DOM needed). */
function reachEsc(s) {
  return String(s == null ? '' : s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
}

function reachSay(text) {
  if (typeof addSystemMessage === 'function') addSystemMessage(text);
}

/** A word from data/i18n/en.json (web/shared/i18n.js), its {{placeholders}} filled from `vars`. */
function reachT(key, vars) {
  return (window.i18n && typeof i18n.t === 'function') ? i18n.t(key, vars) : key;
}

function reachPeers() {
  return (typeof peerData !== 'undefined' && peerData) ? peerData : {};
}

function reachDisplayName(key) {
  const p = reachPeers()[key];
  // A name from the member list, written into the app's own lines: an honest name, or the
  // refused-name words (app.js shownName; the owner branch's seventh review, H1 (c)).
  if (p && p.display_name) return typeof shownName === 'function' ? shownName(p.display_name) : String(p.display_name);
  return typeof shortKey === 'function' ? shortKey(key) : String(key).slice(0, 8);
}

function reachStore() {
  return (window.hosDmStore && hosDmStore.ready) ? hosDmStore : null;
}

/**
 * Would my settings let `peer` reach me for `kind`? The relay's rule, applied
 * with what this client knows, to something the relay already let through (a
 * DM's text, reachScreenDm; a call's ring, chat-voice-calls.js callerAllowed).
 * A pass sent whose answer has not come counts (10l): the relay honours it if
 * it stored it.
 *
 * Group membership is the server's call (10m R8): under "Friends and people in
 * my groups" someone it let through counts as sharing a group, because it
 * checked their membership against its own records. This page's own list of
 * groups (window._p2pGroups) loads on connect and after my own group changes,
 * so someone who joined a group since was dropped: their allowed ring never
 * rang, their DM became a request with its text gone. The other audiences do
 * not look at groups.
 */
function reachAllowsFrom(peer, kind) {
  const store = reachStore();
  return reachAllows(reachCurrent()[kind], kind, {
    passMay: store ? store.passMayHeld(peer) : null,
    sharesGroup: true,
  });
}

/** The relay's answer: what the settings are now (after identify and after every reach_set). */
function onReachSettings(settings) {
  reachKnown = reachSettingsFrom(settings);
  if (reachSaving) {
    clearTimeout(reachSaving.timer);
    reachSaving = null;
  }
  renderSafetyPanel();
}

/** A row's choice changed: ask the relay; the row shows the answer when it comes. */
function chooseReachAudience(kind, audience) {
  const frame = reachSetFrame({ [kind]: audience });
  if (!frame || !reachKnown) return false;
  // With the protected setup on, a row needs the PIN (10h, /shared/protected.js):
  // the row is drawn back as it was, and the change goes out once the PIN is given.
  if (typeof protectedTake === 'function' && !protectedTake('reach_row')) {
    protectedAskThen('reach_row', () => chooseReachAudience(kind, audience));
    renderSafetyPanel();
    return false;
  }
  if (!ws || ws.readyState !== WebSocket.OPEN) {
    reachSay(i18n.t('chat.safety.not_changed'));
    renderSafetyPanel();
    return false;
  }
  ws.send(JSON.stringify(frame));
  if (reachSaving) clearTimeout(reachSaving.timer);
  // No answer in time: show what the relay last said again.
  reachSaving = { kind, audience, timer: setTimeout(() => { reachSaving = null; renderSafetyPanel(); }, REACH_SAVE_WAIT_MS) };
  renderSafetyPanel();
  return true;
}

// ── Contact requests ──

/**
 * List someone under Requests: from a contact request whose pass checked
 * ({key, pass, ts}) or a DM my settings refuse ({key, ts}). Shown by the name
 * the member list has for that key, never a name they claimed. Returns true
 * when it is listed (a "nobody" setting lists nothing). `live`: it came in a
 * live DM (dm_new, a direct connection), so a new one may notify; one found in
 * a mailbox page never does (notifications rung 2: history never notifies).
 */
function receiveContactRequest(req, live) {
  const store = reachStore();
  if (!store || !req || !req.key || req.key === myKey) return false;
  if (store.isBlocked(req.key)) return false; // never listed (step C)
  if (reachCurrent().message === 'nobody') return false;
  const name = reachDisplayName(req.key);
  if (store.addContactRequest({ key: req.key, name, pass: req.pass || null, ts: Number(req.ts) || Date.now() })) {
    reachSay(i18n.t('chat.safety.request_came', { name }));
    // Its own kind (notifications rung 2): who, never what, through THE rule (chat-notify.js).
    if (live && typeof notifyNewMessage === 'function') notifyNewMessage(name, '', true, { kind: 'contact_request', conversation: 'dm:' + req.key });
  }
  renderRequestsEverywhere();
  return true;
}

/**
 * A DM (opened, its signature checked) whose text is a contact request:
 * returns true when it was one, and then the caller neither stores nor shows
 * it. From someone else, its pass must have been given to me, on this server,
 * by the signed sender; one that does not check is dropped, and one from
 * somebody I follow makes us friends. My own, echoed
 * from another of my devices, records the pass I gave and that I follow them.
 * `live`: as receiveContactRequest's.
 */
async function ingestContactRequest(inner, live) {
  if (!inner || !isContactRequestText(inner.text)) return false;
  const req = contactRequestParse(inner.text);
  const store = reachStore();
  if (inner.from === myKey) {
    const pass = req ? friendPassParse(req.pass) : null;
    // Sent from a device that had not heard I blocked them yet: the pass is
    // withdrawn at once and the follow is not taken up (step C).
    if (store && inner.to && store.isBlocked(inner.to)) {
      if (pass) store.recordPassSent(inner.to, pass.serial, pass.may);
      if (typeof withdrawPassesTo === 'function') withdrawPassesTo(inner.to);
      return true;
    }
    if (store && pass && inner.to) {
      // A pass this device is already withdrawing (10m R5: I unfollowed them
      // here) brings nothing back, not even the follow (10o O7, the desktop
      // app's order).
      if (store.withdrawalsPending.includes(pass.serial)) return true;
      // An echo of my own pass, like any other (10n N4): standing, unless it
      // grants beyond my choice for them (then withdrawn at once).
      if (store.adoptEchoedPass(inner.to, pass.serial, pass.may).length && typeof sendPendingWithdrawals === 'function') sendPendingWithdrawals();
      store.setFollowing(inner.to, true);
    }
    if (inner.to && typeof myFollowing !== 'undefined') myFollowing.add(inner.to);
    return true;
  }
  if (!req || !await pqVerifyFriendCert(inner.from, myKey, req.pass)) return true;
  if (requestSettlesItself(inner.from)) {
    takeRequestAsFollow(inner.from, req.pass);
    if (typeof sendFriendCertTo === 'function') await sendFriendCertTo(inner.from); // when they hold none from me
    if (typeof updateFriendIndicators === 'function') updateFriendIndicators();
    renderRequestsEverywhere();
    return true;
  }
  receiveContactRequest({ key: inner.from, pass: req.pass, ts: inner.ts }, live);
  return true;
}

/**
 * Does a request from `peer` make us friends with nothing to accept (BUG-748; the desktop app's
 * settles_itself in engine/reach.rs)? When I follow them already: I asked them too, so their request
 * is their answer. Not somebody I blocked, and not while my pass to them is held back: by the
 * protected setup, or by my other device having withdrawn theirs (10m R3). That would leave half a
 * friend, so such a request is listed, and its Accept asks for the PIN (10h) or clears the mark.
 */
function requestSettlesItself(peer) {
  const store = reachStore();
  return !!store && store.following.has(peer) && !store.isBlocked(peer) && !store.passChangedOnOtherDevice(peer)
    && (typeof protectedPassAllowed !== 'function' || protectedPassAllowed(peer));
}

/** The requests that waited though I follow who sent them, from before that rule or from while my pass
 *  was held back: settled on each connection, before the passes owed go (chat-social.js sweepFriendPasses). */
async function settleWaitingRequests() {
  const store = reachStore();
  for (const peer of store ? Object.keys(store.contactRequests) : []) if (requestSettlesItself(peer)) await takeListedRequest(peer);
}

/** `peer`'s contact request is their follow: it leaves the list, and the pass it carried (checked by
 *  the caller) is kept (chat-social.js keepPassFrom), so everything I send them presents it. */
function takeRequestAsFollow(peer, pass) {
  const store = reachStore();
  if (store) store.removeContactRequest(peer);
  if (typeof keepPassFrom === 'function') keepPassFrom(peer, pass);
}

/**
 * Following somebody who asked me is accepting them, whichever button it was (BUG-748): their listed
 * request, when it carries a pass, is taken as their follow. One that is only a message my settings
 * refused carries none and stays. chat-social.js setFollowLocal calls this before anything goes to them.
 */
async function takeListedRequest(peer) {
  const store = reachStore();
  const req = store && store.contactRequests[peer];
  if (!req || !req.pass || !await pqVerifyFriendCert(peer, myKey, req.pass)) return;
  takeRequestAsFollow(peer, req.pass);
  if (typeof updateFriendIndicators === 'function') updateFriendIndicators();
  renderRequestsEverywhere();
}

/**
 * A DM (opened and checked) from someone my settings refuse is shown as a
 * contact request, name only: its text is dropped, never stored or shown, so
 * a modified client gains nothing by skipping the flag (10c). Returns true
 * when it was screened out; the caller then neither stores nor shows it.
 * `live`: as receiveContactRequest's.
 */
function reachScreenDm(inner, live) {
  if (!inner || !inner.from || inner.from === myKey) return false;
  const admitsText = reachAllowsFrom(inner.from, 'message');
  // A voice message (2026-12-08) also meets my voice-message row: one it refuses is dropped here,
  // never stored or played, whatever flag the sender's app put on it. Someone my message row lets
  // in is not listed as a request for it: they can write to me already (the desktop app's
  // engine/reach.rs file_if_refused_in). Under "Nobody" receiveContactRequest lists no one.
  if (typeof pqFileMarkerVoiceMs === 'function' && pqFileMarkerVoiceMs(inner.text) !== null
      && !reachAllowsFrom(inner.from, 'voice_message')) {
    if (!admitsText) receiveContactRequest({ key: inner.from, ts: inner.ts }, live);
    return true;
  }
  if (admitsText) return false;
  receiveContactRequest({ key: inner.from, ts: inner.ts }, live);
  return true;
}

/**
 * Accept: their request counts as their follow, and following back makes us
 * friends. The pass their request carried is kept first, so every put to them
 * from here (the follow notice, my pass) presents it as `friend_cert`
 * (crypto.js pqBuildDmPuts) and their relay's gate lets my reply in.
 */
async function acceptContactRequest(id) {
  const store = reachStore();
  const req = store && store.contactRequests[id];
  if (!req || !req.key) return false;
  const key = req.key;
  // Accepting makes a friend: with the protected setup on it needs the PIN
  // (10h), and the request stays listed until it is given.
  if (typeof protectedBefriendAllowed === 'function' && !protectedBefriendAllowed(key)) {
    return protectedAskThen('befriend', () => acceptContactRequest(id));
  }
  store.removeContactRequest(id);
  // Accepting is the person's own word about them (10m R3, R7): a pass to them
  // is no longer held back (setFollowLocal below says so too).
  if (typeof passPersonChoseFor === 'function') passPersonChoseFor(key);
  if (req.pass && await pqVerifyFriendCert(key, myKey, req.pass)) store.storeCertFrom(key, req.pass);
  store.setFollower(key, true);
  if (typeof myFollowers !== 'undefined') myFollowers.add(key);
  if (typeof setFollowLocal === 'function') await setFollowLocal(key, true);
  renderRequestsEverywhere();
  return true;
}

/** Ignore: the request (and the pass it carried) goes; nothing is sent and no one is told. */
function ignoreContactRequest(id) {
  const store = reachStore();
  if (store) store.removeContactRequest(id);
  renderRequestsEverywhere();
}

/**
 * The person just did something toward `peer` that their gate may refuse: followed them
 * (chat-social.js setFollowLocal: Follow, Follow back, a friend code), or wrote them a message that
 * was refused (onReachRefused). A refusal for `peer` within REACH_ACT_WAIT_MS sends the contact
 * request by itself (reachAskIfWanted). The desktop app's engine/reach.rs wants_request.
 */
function reachWantRequest(peer) {
  if (peer && peer !== myKey) reachWanted.set(peer, Date.now());
}

/** An Unfollow asks for nothing: a refusal after it sends no contact request. */
function reachForgetWant(peer) {
  reachWanted.delete(peer);
}

/** The refusal notice's words for `to` as things stand: not taking requests, a request sent, or none yet. */
function reachNoticeWords(to) {
  const name = reachDisplayName(to);
  if (reachNotTaking.has(to)) return reachT('chat.reach.not_taking_requests', { name });
  return reachT(reachAsked.has(to) ? 'chat.reach.request_sent' : 'chat.reach.refused', { name });
}

/** Every refusal notice drawn for `to` says what stands now. */
function reachNoticesSay(to) {
  for (const el of reachNotices.get(to) || []) el.textContent = reachNoticeWords(to);
}

/**
 * THE CONTACT REQUEST GOES BY ITSELF (operator, 2026-12-20: "it seems silly to have this extra
 * step. Obviously I want to send the request."; docs/design/blocking-and-safe-mode.md 10c,
 * "Changed 2026-12-20"; the desktop app's engine/reach.rs ask_by_itself). When `peer`'s gate
 * refused something and the person's own act is behind it (reachWantRequest, fresh), the request
 * goes, as the card's Add sends it: only my name and a pass, which they accept or ignore, so
 * nothing about their protection changes. Once per person: never while a pass or request to them
 * waits for its answer (10m R6; chat-social.js settlePassPut runs this again when it comes), never
 * once one was sent this session, never to someone not taking requests. With the protected setup
 * on, the request needs the PIN, so the prompt opens as the old button's tap did. True when one
 * went now.
 */
function reachAskIfWanted(peer) {
  const at = reachWanted.get(peer);
  const fresh = !!at && Date.now() - at < REACH_ACT_WAIT_MS;
  // One went already, or none may: the person's act is answered, and nothing is kept for later
  // (so a request the server then does not confirm waits for their next message, as the notice
  // says, instead of going again on an older act).
  if (!fresh || reachAsked.has(peer) || reachNotTaking.has(peer)) {
    reachWanted.delete(peer);
    return false;
  }
  if (!reachRefused.has(peer)) return false; // nothing of theirs refused yet: kept for the refusal
  if (typeof passPutInFlight === 'function' && passPutInFlight(peer)) return false; // kept for settlePassPut
  reachWanted.delete(peer);
  // Marked before the first await, so a second refusal arriving meanwhile sends no second request.
  reachAsked.set(peer, 'sending');
  reachNoticesSay(peer);
  Promise.resolve(sendContactRequest(peer)).then((ok) => {
    const onItsWay = typeof passPutInFlight === 'function' && passPutInFlight(peer);
    if (ok !== true && reachAsked.get(peer) === 'sending' && !onItsWay) {
      reachAsked.delete(peer); // it did not go: the next message tries again
      reachNoticesSay(peer);
    }
  });
  return true;
}

/**
 * Send `peer` a contact request (crypto.js pqBuildContactRequest): a signed,
 * sealed DM flagged `contact_request`, carrying my name and my pass for them
 * with the default `may`, plus the self-copy that tells my other devices. Once
 * the server takes it (10l: `dm_put_ok` for its ref, chat-social.js
 * holdPassPut) I follow them and they hold my pass, so their acceptance gets
 * through and completes the friendship; the self-copy goes then too. The card's
 * Add (chat-people.js) and reachAskIfWanted send it. Returns true when it was
 * sent; `opts.onAnswer({taken, outcome, reason})` hears how it went (the card's
 * Add uses it).
 */
async function sendContactRequest(peer, opts) {
  if (!peer || peer === myKey) return false;
  if (!ws || ws.readyState !== WebSocket.OPEN) {
    reachSay(i18n.t('chat.safety.request_offline'));
    return false;
  }
  // They asked me first, and now I ask them: both have said yes, so this is my Accept (BUG-748),
  // and no request goes.
  const kept = reachStore();
  if (kept && kept.contactRequests[peer] && kept.contactRequests[peer].pass) {
    await acceptContactRequest(peer);
    return false;
  }
  // A request carries my pass for them and follows them: it makes a friend
  // once they accept, so with the protected setup on it needs the PIN (10h).
  if (typeof protectedBefriendAllowed === 'function' && !protectedBefriendAllowed(peer)) {
    return protectedAskThen('befriend', () => sendContactRequest(peer));
  }
  // A request carries my name: never my recovery phrase (step F, chat-warnings.js).
  if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(myName, i18n.t('chat.safety.request_not_sent'))) return false;
  // One pass on its way to someone at a time (10l): a request while one is
  // waiting for the server's answer would be a second pass for them.
  if (typeof passPutInFlight === 'function' && passPutInFlight(peer)) {
    reachSay(i18n.t('chat.safety.request_waiting'));
    return false;
  }
  const built = await pqBuildContactRequest(peer, myName);
  if (!built) {
    reachSay(i18n.t('chat.safety.request_no_key'));
    return false;
  }
  // Recorded only when the server takes it; the self-copy is held until then.
  const held = typeof holdPassPut === 'function' && holdPassPut(peer, built, {
    serial: built.serial, may: built.may, kind: 'request',
    onAnswer: (answer) => contactRequestAnswered(peer, answer, opts),
  });
  if (!held) {
    reachSay(i18n.t('chat.safety.request_loading'));
    return false;
  }
  ws.send(JSON.stringify(built.recipientPut));
  // Sent, by Add or by itself: no refusal sends another while it waits (the desktop app's
  // RequestSent, which its notice reads).
  reachAsked.set(peer, 'sending');
  reachNoticesSay(peer);
  return true;
}

/**
 * The server's answer to my contact request (10l). Taken: the pass I gave
 * them is recorded (chat-social.js settlePassPut) and from here I follow them;
 * the refusal notice already says it went, so only a request from the card's
 * Add, with no notice, says so here. Refused or unanswered: nothing is recorded
 * and I do not follow them, the notice goes back to saying the next message
 * sends one, and the person is told, except for a reach refusal, which
 * onReachRefused already explains (they are not taking requests).
 */
function contactRequestAnswered(peer, answer, opts) {
  if (answer && answer.taken) {
    const store = reachStore();
    if (store) store.setFollowing(peer, true);
    if (typeof myFollowing !== 'undefined') myFollowing.add(peer);
    if (typeof updateFriendIndicators === 'function') updateFriendIndicators();
    if (!reachNotices.has(peer)) reachSay(i18n.t('chat.safety.request_sent'));
    reachAsked.set(peer, 'sent');
  } else {
    reachAsked.delete(peer);
    reachNoticesSay(peer);
    const unconfirmed = answer && ((answer.outcome === 'refused' && answer.reason !== 'reach') || answer.outcome === 'timeout');
    if (unconfirmed) reachSay(reachT('chat.reach.request_not_confirmed', { name: reachDisplayName(peer) }));
  }
  if (opts && typeof opts.onAnswer === 'function') opts.onAnswer(answer);
}

/**
 * The relay refused a send. A message: the notice, and the contact request by itself when the
 * person's own Follow or message was what their gate refused (reachAskIfWanted, 2026-12-20).
 */
function onReachRefused(msg) {
  const to = msg && msg.to;
  if (!to) return;
  // A refused voice message (2026-12-08): its own words, with no contact request (they may well
  // take my texts) and the way that does work, typing.
  if (msg.kind === 'voice_message') {
    const last = reachVoiceRefusedShown.get(to) || 0;
    if (Date.now() - last < REACH_NOTICE_QUIET_MS) return;
    reachVoiceRefusedShown.set(to, Date.now());
    reachSay(reachT('voice_note.refused'));
    return;
  }
  if (msg.kind !== 'message') return;
  // A refused contact request (only "Nobody" refuses one; the relay marks it `request: true`,
  // 2026-10-10): say they are not taking requests, once, and never send one to them again this
  // session (the desktop app does the same).
  if (msg.request === true) {
    reachWanted.delete(to);
    const first = !reachNotTaking.has(to);
    reachNotTaking.add(to);
    // Every notice already on screen for them says so too (the desktop app replaces its one
    // notice with these words the same way).
    reachNoticesSay(to);
    if (first) reachSay(reachNoticeWords(to));
    return;
  }
  if (reachNotTaking.has(to)) return;
  reachRefused.add(to);
  // A message I wrote to them on its way (chat-outbox.js, waiting for its answer, which comes
  // right after this): this refusal is that message's.
  if (window.hosOutbox && Array.isArray(hosOutbox.went) && hosOutbox.went.some((w) => w.peer === to)) reachWantRequest(to);
  const asked = reachAskIfWanted(to);
  const last = reachNoticeShown.get(to) || 0;
  if (!asked && Date.now() - last < REACH_NOTICE_QUIET_MS) return;
  reachNoticeShown.set(to, Date.now());
  // No button since 2026-12-20: the notice only says what happened and what becomes of what the
  // person writes (a refused message stays on this device, marked Not sent, chat-outbox.js).
  const el = document.createElement('div');
  el.className = 'message system reach-refused';
  el.style.cssText = 'padding:var(--space-sm) var(--space-md);border-left:3px solid var(--warning);color:var(--text);';
  el.textContent = reachNoticeWords(to);
  if (!reachNotices.has(to)) reachNotices.set(to, []);
  reachNotices.get(to).push(el);
  if (typeof appendMessage === 'function') appendMessage(el);
}

// ── Drawing ──

/** The Requests list (name only, Accept, Ignore and Block), shared by the Safety page and the DMs tab. */
function contactRequestsHtml(requests, opts) {
  const compact = !!(opts && opts.compact);
  if (!requests.length) {
    return compact ? '' : '<div style="color:var(--text-muted);font-size:var(--text-sm);">' + reachEsc(i18n.t('chat.safety.no_requests')) + '</div>';
  }
  // In the narrow DMs rail the name takes its own line and the buttons sit under it.
  // With the protected setup on, Accept says it needs the PIN (10h).
  const accept = (typeof protectedAcceptLabel === 'function' && protectedAcceptLabel()) || i18n.t('chat.transfer_rows.accept');
  return requests.map((r) =>
    `<div class="reach-request${compact ? ' dm-item' : ''}" data-req-id="${reachEsc(r.id)}" style="display:flex;align-items:center;gap:var(--space-sm);padding:var(--space-xs) ${compact ? 'var(--space-md);flex-wrap:wrap' : '0'};">`
    + `<span class="dm-name" style="flex:1 1 ${compact ? '100%' : '0'};min-width:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${reachEsc(r.key ? reachDisplayName(r.key) : r.name)}</span>`
    + `<button class="vr-btn" data-req-accept="${reachEsc(r.id)}" style="font-size:0.7rem;">${reachEsc(accept)}</button>`
    + `<button class="vr-btn" data-req-ignore="${reachEsc(r.id)}" style="font-size:0.7rem;">${reachEsc(i18n.t('chat.safety.ignore'))}</button>`
    + `<button class="vr-btn" data-req-block="${reachEsc(r.id)}" title="${reachEsc(i18n.t('chat.safety.block_hint'))}" style="font-size:0.7rem;color:var(--danger);">${reachEsc(i18n.t('chat.block'))}</button>`
    + '</div>').join('');
}

/** The Requests block at the top of the DMs tab (empty when there are none). */
function contactRequestsSidebarHtml() {
  const store = reachStore();
  const list = store ? store.contactRequestList() : [];
  if (!list.length) return '';
  return '<div class="dm-requests" style="border-bottom:var(--line);padding-bottom:var(--space-xs);margin-bottom:var(--space-xs);">'
    + '<div style="font-size:0.6rem;color:var(--text-muted);font-weight:600;letter-spacing:0.05em;padding:var(--space-sm) var(--space-md) 0;">' + reachEsc(i18n.t('chat.safety.requests_caps')) + '</div>'
    + contactRequestsHtml(list, { compact: true })
    + '</div>';
}

/** Hook the Accept and Ignore buttons inside `container`. */
function wireContactRequestButtons(container) {
  if (!container || typeof container.querySelectorAll !== 'function') return;
  container.querySelectorAll('[data-req-accept]').forEach((b) => {
    b.onclick = (e) => { if (e) e.stopPropagation(); acceptContactRequest(b.dataset.reqAccept); };
  });
  container.querySelectorAll('[data-req-ignore]').forEach((b) => {
    b.onclick = (e) => { if (e) e.stopPropagation(); ignoreContactRequest(b.dataset.reqIgnore); };
  });
  container.querySelectorAll('[data-req-block]').forEach((b) => {
    b.onclick = (e) => { if (e) e.stopPropagation(); blockContactRequest(b.dataset.reqBlock); };
  });
}

function renderRequestsEverywhere() {
  if (typeof renderDmList === 'function') {
    try { renderDmList(); } catch (e) { /* the DMs tab is not drawn yet */ }
  }
  renderSafetyPanel();
}

/** What the Safety page shows, from the relay's settings and the passes this client gave. */
function safetyModel() {
  const settings = reachCurrent();
  const known = !!reachKnown;
  const rows = REACH_KINDS.map((kind) => {
    const saving = !!(reachSaving && reachSaving.kind === kind);
    const audience = saving ? reachSaving.audience : settings[kind];
    return {
      kind,
      label: REACH_KIND_LABELS[kind],
      audience,
      explain: reachExplain(kind, audience),
      saving,
      disabled: !known,
      options: REACH_AUDIENCES.map((a) => ({ value: a, label: REACH_AUDIENCE_LABELS[a] })),
    };
  });
  const store = reachStore();
  // "People I choose" (10c-ii): each friend I have given a pass (or one on its
  // way, or a choice of mine, chat-dm-store.js passFriends), once, with the
  // ticks I chose for them (10n: the choice kept per friend, the same on all
  // my devices, chat-dm-store.js choiceMay), so a refused pass never puts the
  // ticks back. The rows' audiences as shown (a choice being saved included)
  // decide which rows the ticks count for.
  const given = store ? store.passFriends() : [];
  const shown = {};
  for (const r of rows) shown[r.kind] = r.audience;
  // A friend whose pass another of my devices withdrew (10m R3) is drawn
  // "(updating their pass)" too, with no tick given (chat-social.js
  // friendTicks), but their ticks stay free: a tick made here is the person's
  // own choice, and clears the mark. Only a pass being minted or waiting for
  // the server's answer holds the ticks still (`held`).
  const chosen = given.map((key) => {
    const held = typeof friendPassUpdating === 'function' && friendPassUpdating(key);
    const elsewhere = typeof friendPassChangedElsewhere === 'function' && friendPassChangedElsewhere(key);
    return {
      key,
      name: reachDisplayName(key),
      ticks: typeof friendTicks === 'function' ? friendTicks(key) : reachTicksFromMay(store.choiceMay(key)),
      updating: held || elsewhere,
      held,
    };
  }).sort((a, b) => a.name.localeCompare(b.name));
  return {
    known,
    rows,
    chosen,
    ticksInUse: reachTicksInUse(shown),
    requests: store ? store.contactRequestList() : [],
    // Reports about my groups (10j, chat-reports.js); null when there is nothing to show.
    groupReports: typeof groupReportsModel === 'function' ? groupReportsModel() : null,
    // Blocked people (step C): newest first, by the member list's name (or short key).
    blocked: store ? store.blockedList().map((b) => ({ key: b.key, name: reachDisplayName(b.key), ts: b.ts, date: blockDateLabel(b.ts) })) : [],
    // Warnings on messages (step F, chat-warnings.js): On by default; the
    // switch waits for the local store, where it is kept.
    warningsOn: typeof messageWarningsOn === 'function' ? messageWarningsOn() : true,
    warningsReady: !!store,
  };
}

const SAFETY_H3 = 'font-size:0.85rem;margin:var(--space-lg) 0 var(--space-xs);color:var(--text);';
const SAFETY_NOTE = 'color:var(--text-muted);font-size:var(--text-sm);line-height:1.4;margin:0 0 var(--space-sm);';

/** The Safety page's HTML for a model (pure, so it can be checked without a browser). */
function safetyPanelHtml(model) {
  let html = '<div style="display:flex;align-items:center;justify-content:space-between;gap:var(--space-sm);">'
    + '<h2 style="margin:0;">' + reachEsc(i18n.t('settings.sections.safety')) + '</h2>'
    + '<button class="vr-btn" data-safety-close style="font-size:0.75rem;">' + reachEsc(i18n.t('common.close')) + '</button></div>';
  // The protected setup's always-visible line, at the top while it is on (10h).
  if (typeof protectedStatusLineHtml === 'function') html += protectedStatusLineHtml('safety');
  // What is protected, and what is not (2026-12-08): first, as on the desktop.
  html += protectedPageSafetyHtml();
  html += `<h3 style="${SAFETY_H3}">${reachEsc(i18n.t('chat.my_code.who_can_reach'))}</h3>`
    + `<p style="${SAFETY_NOTE}">${reachEsc(i18n.t('chat.safety.reach_intro'))}</p>`;
  if (!model.known) {
    html += `<p class="safety-waiting" style="${SAFETY_NOTE}">${reachEsc(i18n.t('chat.safety.reach_waiting'))}</p>`;
  }
  for (const row of model.rows) {
    html += `<div class="safety-row" data-kind="${row.kind}" style="padding:var(--space-sm) 0;border-top:var(--line);">`
      + '<div style="display:flex;align-items:center;justify-content:space-between;gap:var(--space-sm);">'
      + `<span style="font-weight:600;color:var(--text);">${reachEsc(row.label)}</span>`
      + `<select data-reach-kind="${row.kind}" aria-label="${reachEsc(i18n.t('chat.safety.reach_kind', { kind: row.label }))}"${row.disabled ? ' disabled' : ''} style="background:var(--bg-input);color:var(--text);border:var(--line);border-radius:var(--radius-sm);padding:var(--space-xs);">`
      + row.options.map((o) => `<option value="${o.value}"${o.value === row.audience ? ' selected' : ''}>${reachEsc(o.label)}</option>`).join('')
      + '</select></div>'
      + `<div class="safety-explain" style="${SAFETY_NOTE}margin-top:var(--space-xs);">${reachEsc(row.explain)}${row.saving ? ' ' + reachEsc(i18n.t('chat.safety.saving')) : ''}</div>`
      + '</div>';
  }
  // "People I choose" (10c-ii): one line saying what the ticks are for, one
  // saying which rows use them now, then each friend once with three ticks.
  // A row wraps on a narrow screen: the name above, the ticks under it.
  html += `<h3 style="${SAFETY_H3}">${reachEsc(i18n.t('reach.audience.chosen'))}</h3>`
    + `<p class="safety-ticks-note" style="${SAFETY_NOTE}">${reachEsc(REACH_TICKS_NOTE)}</p>`
    + `<p class="safety-ticks-use" style="${SAFETY_NOTE}">${reachEsc(model.ticksInUse)}</p>`;
  if (model.chosen.length) {
    html += model.chosen.map((c) =>
      `<div class="safety-chosen" data-chosen-key="${reachEsc(c.key)}" style="display:flex;flex-wrap:wrap;align-items:center;gap:var(--space-xs) var(--space-md);padding:var(--space-xs) 0;border-top:var(--line);">`
      + `<span style="flex:1 1 8rem;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;color:var(--text);">${reachEsc(c.name)}`
      + (c.updating ? ` <span style="color:var(--text-muted);font-size:var(--text-sm);">${reachEsc(i18n.t('chat.safety.updating_pass'))}</span>` : '')
      + '</span>'
      // A tick for Message, Call and Give (voice messages ride on Message: REACH_TICK_KINDS).
      + REACH_TICK_KINDS.map((kind) =>
        '<label style="display:inline-flex;align-items:center;gap:var(--space-xs);color:var(--text);cursor:pointer;">'
        + `<input type="checkbox" data-tick-key="${reachEsc(c.key)}" data-tick-kind="${kind}"`
        + ` aria-label="${reachEsc(c.name)}: ${reachEsc(REACH_TICK_LABELS[kind])}"`
        + `${c.ticks[kind] ? ' checked' : ''}${c.held ? ' disabled' : ''}>`
        + `<span>${reachEsc(REACH_TICK_LABELS[kind])}</span></label>`).join('')
      + '</div>').join('');
  } else {
    html += `<p style="${SAFETY_NOTE}">${reachEsc(i18n.t('chat.safety.no_friends'))}</p>`;
  }
  // Files in messages (2026-10-11), beside "Who can reach me": drawn into this
  // place with createElement by drawFilesInMessages (renderSafetyPanel).
  if (window.HosFilesInMessages) html += '<div class="safety-files" data-files-in-messages></div>';
  // Calls and voice rooms (10p, 2026-10-22): how they connect, drawn by drawCallConnection.
  if (window.HosCallConnection) html += '<div class="safety-calls" data-call-connection></div>';
  html += `<h3 style="${SAFETY_H3}">${reachEsc(i18n.t('chat.safety.requests'))}</h3>`
    + `<p style="${SAFETY_NOTE}">${reachEsc(i18n.t('chat.safety.requests_note'))}</p>`
    + contactRequestsHtml(model.requests);
  // Reports about your groups (10j, chat-reports.js): when there are any, or I created a group.
  if (model.groupReports && typeof groupReportsSafetyHtml === 'function') html += groupReportsSafetyHtml(model.groupReports);
  html += `<h3 style="${SAFETY_H3}">${reachEsc(i18n.t('chat.safety.blocked'))}</h3>`
    + `<p style="${SAFETY_NOTE}">${reachEsc(i18n.t('chat.safety.blocked_note'))}</p>`;
  if (model.blocked.length) {
    html += model.blocked.map((b) =>
      `<div class="safety-blocked" data-blocked-key="${reachEsc(b.key)}" style="display:flex;align-items:center;gap:var(--space-sm);padding:var(--space-xs) 0;">`
      + '<div style="flex:1;min-width:0;">'
      + `<div style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;color:var(--text);">${reachEsc(b.name)}</div>`
      + `<div style="color:var(--text-muted);font-size:var(--text-sm);">${reachEsc(i18n.t('chat.safety.blocked_on', { date: b.date }))}</div></div>`
      + `<button class="vr-btn" data-unblock="${reachEsc(b.key)}" style="font-size:0.7rem;flex:none;">${reachEsc(i18n.t('chat.blocking.unblock'))}</button></div>`).join('');
  } else {
    html += `<p style="${SAFETY_NOTE}">${reachEsc(i18n.t('chat.safety.nobody_blocked'))}</p>`;
  }
  html += safetyWarningsHtml(model);
  // The protected setup (10h, chat-protected.js): its own section.
  if (typeof protectedSafetyHtml === 'function') html += protectedSafetyHtml();
  // What is not allowed, and how to report it (2026-11-20): last, as on the desktop.
  html += contentPolicySafetyHtml();
  return html;
}

/**
 * The content policy, one press away (2026-11-20): docs/legal/content-policy.md in the Library
 * (slug content-policy), the Digital Public Goods Standard's indicator 9b. A short section and a
 * link that opens the policy in a new tab, so the chat stays where it was. Words and the hint by
 * key from data/i18n/en.json; the desktop's twin is src/gui/pages/safety_content_policy.rs, and
 * scripts/tests/content-policy-web.test.js checks what this draws.
 */
function contentPolicySafetyHtml() {
  const T = (key) => (window.i18n ? i18n.t(key) : key);
  return '<div class="safety-content-policy" data-content-policy>'
    + `<h3 style="${SAFETY_H3}" data-i18n="content_policy.heading">${reachEsc(T('content_policy.heading'))}</h3>`
    + `<p style="${SAFETY_NOTE}">${reachEsc(T('content_policy.body'))}</p>`
    + `<a class="vr-btn" href="/library#content-policy" target="_blank" rel="noopener" data-i18n="content_policy.open"`
    + ` data-i18n-tip="content_policy.open_hint" data-tip-desc="${reachEsc(T('content_policy.open_hint'))}"`
    + ` style="display:inline-block;font-size:0.75rem;text-decoration:none;">${reachEsc(T('content_policy.open'))}</a>`
    + '</div>';
}

/**
 * What is protected, and what is not (2026-12-08, gap F3 of docs/design/mobile-pilot.md): the short
 * page in plain words, docs/user/what_is_protected.md in the Library (slug what-is-protected), one
 * press away and opened in a new tab, so the chat stays where it was. Words and the hint by key; the
 * desktop's twin is src/gui/pages/safety_what_is_protected.rs, and
 * scripts/tests/what-is-protected-web.test.js checks what this draws.
 */
function protectedPageSafetyHtml() {
  const T = (key) => (window.i18n ? i18n.t(key) : key);
  return '<div class="safety-protected-page" data-protected-page>'
    + `<h3 style="${SAFETY_H3}" data-i18n="protected_page.heading">${reachEsc(T('protected_page.heading'))}</h3>`
    + `<p style="${SAFETY_NOTE}">${reachEsc(T('protected_page.body'))}</p>`
    + `<a class="vr-btn" href="/library#what-is-protected" target="_blank" rel="noopener" data-i18n="protected_page.open"`
    + ` data-i18n-tip="protected_page.open_hint" data-tip-desc="${reachEsc(T('protected_page.open_hint'))}"`
    + ` style="display:inline-flex;align-items:center;min-height:var(--touch-target);font-size:0.75rem;text-decoration:none;">${reachEsc(T('protected_page.open'))}</a>`
    + '</div>';
}

/**
 * Warnings on messages (step F, 2026-10-10, blocking-and-safe-mode.md 10g):
 * the switch, what it does, that it runs on this device only (6.5), and the
 * two rules that have no switch. Empty when /shared/warnings.js is not loaded.
 */
function safetyWarningsHtml(model) {
  if (typeof WARNINGS_SWITCH_LABEL !== 'string') return '';
  return `<h3 style="${SAFETY_H3}">${reachEsc(WARNINGS_SWITCH_LABEL)}</h3>`
    + '<label class="safety-warnings" style="display:flex;align-items:center;gap:var(--space-sm);color:var(--text);cursor:pointer;">'
    + `<input type="checkbox" data-warnings-switch aria-label="${reachEsc(WARNINGS_SWITCH_LABEL)}"${model.warningsOn ? ' checked' : ''}${model.warningsReady ? '' : ' disabled'}>`
    + `<span>${reachEsc(WARNINGS_SWITCH_LABEL)}</span></label>`
    + (model.warningsReady ? '' : `<p style="${SAFETY_NOTE}margin-top:var(--space-xs);">${reachEsc(i18n.t('chat.safety.warnings_waiting'))}</p>`)
    + `<p style="${SAFETY_NOTE}margin-top:var(--space-xs);">${reachEsc(WARNINGS_SWITCH_HELP)}</p>`
    + `<p style="${SAFETY_NOTE}">${reachEsc(WARNINGS_ON_DEVICE_SENTENCE)}</p>`
    + `<p style="${SAFETY_NOTE}">${reachEsc(i18n.t('chat.safety.links_note'))}</p>`
    + `<p style="${SAFETY_NOTE}">${reachEsc(i18n.t('chat.safety.phrase_note'))}</p>`;
}

/**
 * A tick on the "People I choose" list changed: it is my new choice for that
 * friend (chat-social.js setFriendTick, 10n), kept here and sent to my other
 * devices, and their pass follows it. The page is drawn again at once, so the
 * friend's ticks are held still while their pass is minted and while it waits
 * for the server's answer (10l), and again when that comes (chat-social.js
 * settlePassPut), showing my choice: a pass the server refused is sent again
 * by the next sweep, and the ticks stay as chosen meanwhile. With no server
 * connected the choice is kept and goes on the next connection. Returns true
 * when the choice was made.
 */
async function chooseFriendTick(peer, kind, on) {
  // With the protected setup on, the PIN first (10h): a cancelled prompt puts
  // the tick back as it was and says nothing else. The PIN opens this one
  // change only: setFriendTick takes it, and it is gone when this returns.
  if (typeof protectedNeedsPin === 'function' && protectedNeedsPin('reach_tick')) {
    let asked = false;
    const done = await protectedAskThen('reach_tick', () => { asked = true; return chooseFriendTick(peer, kind, on); });
    if (!asked) renderSafetyPanel();
    return done;
  }
  const pending = setFriendTick(peer, kind, on);
  renderSafetyPanel();
  const ok = await pending.catch(() => false);
  // (Since 10n a choice is kept even when their pass cannot go yet: their key
  // not known here, one still waiting for an answer, or no server connected;
  // the sweep sends it. Only a page whose settings have not loaded refuses.)
  if (!ok) reachSay(i18n.t('chat.safety.tick_not_changed'));
  renderSafetyPanel();
  return ok;
}

/** Open Settings > Safety. */
function openSafetyPanel() {
  let overlay = document.getElementById('safety-overlay');
  if (!overlay) {
    overlay = document.createElement('div');
    overlay.id = 'safety-overlay';
    overlay.className = 'profile-modal-overlay';
    overlay.style.zIndex = 'var(--z-shade)';
    overlay.onclick = (e) => { if (e.target === overlay) overlay.classList.remove('open'); };
    const card = document.createElement('div');
    card.id = 'safety-card';
    card.className = 'profile-modal';
    card.setAttribute('role', 'dialog');
    card.setAttribute('aria-label', i18n.t('settings.sections.safety'));
    card.onclick = (e) => e.stopPropagation();
    overlay.appendChild(card);
    document.body.appendChild(overlay);
  }
  const menu = document.getElementById('identity-menu');
  if (menu) menu.style.display = 'none';
  overlay.classList.add('open');
  renderSafetyPanel();
}

/** Redraw the Safety page when it is open. */
function renderSafetyPanel() {
  const overlay = typeof document.getElementById === 'function' ? document.getElementById('safety-overlay') : null;
  const card = overlay && document.getElementById('safety-card');
  if (!card || !overlay.classList || !overlay.classList.contains('open')) return;
  card.innerHTML = safetyPanelHtml(safetyModel());
  const close = card.querySelector('[data-safety-close]');
  if (close) close.onclick = () => overlay.classList.remove('open');
  card.querySelectorAll('select[data-reach-kind]').forEach((sel) => {
    sel.onchange = () => chooseReachAudience(sel.dataset.reachKind, sel.value);
  });
  card.querySelectorAll('input[data-tick-key]').forEach((box) => {
    box.onchange = () => chooseFriendTick(box.dataset.tickKey, box.dataset.tickKind, box.checked);
  });
  wireContactRequestButtons(card);
  if (typeof wireGroupReportButtons === 'function') wireGroupReportButtons(card);
  card.querySelectorAll('[data-unblock]').forEach((b) => {
    b.onclick = () => { b.disabled = true; unblockKey(b.dataset.unblock); };
  });
  const warningsSwitch = card.querySelector('[data-warnings-switch]');
  if (warningsSwitch && typeof setMessageWarningsOn === 'function') {
    warningsSwitch.onchange = () => setMessageWarningsOn(warningsSwitch.checked);
  }
  const filesBox = window.HosFilesInMessages ? card.querySelector('[data-files-in-messages]') : null;
  if (filesBox) drawFilesInMessages(filesBox);
  const callsBox = window.HosCallConnection ? card.querySelector('[data-call-connection]') : null;
  if (callsBox) drawCallConnection(callsBox);
  if (typeof wireProtectedSafety === 'function') wireProtectedSafety(card);
}

// ── Files in messages (2026-10-11) ───────────────────────────────────────
// docs/design/files-showcase.md, "Files on the sender's device and in
// messages, exact", part 3: three settings for files sent in DMs and groups,
// kept on this device (/shared/files-in-messages.js holds them, their words
// and the rules; chat-dms.js applies them to every file received; the attach
// button follows the third, chat-messages.js updateAttachButton). "Accept
// files from" is also published in my profile (`accepts_files`,
// chat-profile.js), so the other person's app can tell them before they send.
// With the protected setup on, making "Accept files from" more open needs the
// PIN (the same gate as a "Who can reach me" row), and pictures always wait
// for a click, so that row is a line instead of a choice.

/** This device's storage, or null. */
function filesSettingsStorage() {
  try { return window.localStorage; } catch (e) { return null; }
}

/** Keep a changed Files in messages setting, and follow it: the profile and the attach button. */
function chooseFilesSetting(change) {
  const F = window.HosFilesInMessages;
  if (!F) return false;
  const storage = filesSettingsStorage();
  const before = F.readSettings(storage);
  const next = Object.assign({}, before, change);
  // A more open "Accept files from" needs the PIN while the protected setup is on.
  if (change.accept && F.acceptLooser(before.accept, next.accept)
      && typeof protectedTake === 'function' && !protectedTake('reach_row')) {
    protectedAskThen('reach_row', () => chooseFilesSetting(change));
    renderSafetyPanel();
    return false;
  }
  if (!F.writeSettings(storage, next)) {
    reachSay(i18n.t('chat.safety.not_kept'));
    renderSafetyPanel();
    return false;
  }
  // Published in my profile, with the whole of it, and marked as chosen on this device, so a server
  // that never got it is sent it rather than this device taking that server's word (chat-profile.js
  // filesAcceptChanged, BUG-200).
  if (change.accept && change.accept !== before.accept && typeof filesAcceptChanged === 'function') filesAcceptChanged();
  if (typeof updateAttachButton === 'function') updateAttachButton();
  renderSafetyPanel();
  return true;
}

/** Draw the Files in messages settings into `box` (createElement and textContent only). */
function drawFilesInMessages(box) {
  const F = window.HosFilesInMessages;
  const W = F.WORDS;
  const s = F.readSettings(filesSettingsStorage());
  const prot = typeof protectedIsOn === 'function' && protectedIsOn();
  const mk = (tag, css, text) => {
    const el = document.createElement(tag);
    if (css) el.style.cssText = css;
    if (text != null) el.textContent = text;
    return el;
  };
  const select = (name, label, choices, words, value) => {
    const sel = document.createElement('select');
    sel.dataset.filesSetting = name;
    sel.setAttribute('aria-label', label);
    sel.style.cssText = 'background:var(--bg-input);color:var(--text);border:var(--line);border-radius:var(--radius-sm);padding:var(--space-xs);';
    for (const c of choices) {
      const opt = document.createElement('option');
      opt.value = c;
      opt.textContent = words[c];
      if (c === value) opt.selected = true;
      sel.appendChild(opt);
    }
    sel.value = value;
    return sel;
  };
  const row = (label, control, explain) => {
    const r = mk('div', 'padding:var(--space-sm) 0;border-top:var(--line);');
    r.className = 'safety-files-row';
    const top = mk('div', 'display:flex;align-items:center;justify-content:space-between;gap:var(--space-sm);');
    top.appendChild(mk('span', 'font-weight:600;color:var(--text);', label));
    if (control) top.appendChild(control);
    r.appendChild(top);
    if (explain) r.appendChild(mk('div', SAFETY_NOTE + 'margin-top:var(--space-xs);', explain));
    return r;
  };
  if (typeof box.replaceChildren === 'function') box.replaceChildren();
  box.appendChild(mk('h3', SAFETY_H3, W.group));
  box.appendChild(mk('p', SAFETY_NOTE, W.intro));

  const accept = select('accept', W.accept, F.ACCEPT_CHOICES, W.acceptChoices, s.accept);
  accept.onchange = () => chooseFilesSetting({ accept: accept.value });
  box.appendChild(row(W.accept, accept, W.acceptExplain[s.accept]));
  box.appendChild(mk('p', SAFETY_NOTE, W.published));

  if (prot) {
    box.appendChild(row(W.pictures, null, W.picturesProtected));
  } else {
    const pictures = select('pictures', W.pictures, F.PICTURE_CHOICES, W.pictureChoices, s.pictures);
    pictures.onchange = () => chooseFilesSetting({ pictures: pictures.value });
    box.appendChild(row(W.pictures, pictures, W.picturesExplain[s.pictures]));
  }

  const attach = document.createElement('input');
  attach.type = 'checkbox';
  attach.checked = s.attach !== false;
  attach.dataset.filesSetting = 'attach';
  attach.setAttribute('aria-label', W.attach);
  attach.onchange = () => chooseFilesSetting({ attach: !!attach.checked });
  box.appendChild(row(W.attach, attach, s.attach === false ? W.attachOffExplain : null));

  // Device-to-device big files (2026-10-11): whether a file with a friend may go straight between
  // our devices rather than through the server's call relay (chat-file-transfer.js; off by default).
  if (typeof drawFileDirectRow === 'function') drawFileDirectRow(box, row);

  // Pictures on mobile data (2026-11-30, chat-data-saving.js): Load them, or Tap to load.
  if (window.HosDataSaving) HosDataSaving.drawSettingRow(box, row, select, filesSettingsStorage());

  // Voice messages (2026-12-08, chat-voice-notes.js): the level this browser records at, each
  // with what a minute of it costs (the levels are data/chat/voice_messages.json).
  if (window.HosVoiceNotes) HosVoiceNotes.drawSettingRow(box, row, select, filesSettingsStorage());
}

// ── Calls and voice rooms (10p, 2026-10-22) ──────────────────────────────
// How this person's calls and voice rooms connect, kept on this device
// (/shared/call-connection.js; the desktop app's Settings > Privacy has the
// same choice in the same words, both from /data/net/call_connection.json):
// Private (the default: only the server's call relay is offered, nobody in a
// call sees my address), Direct (my own addresses too), or Direct also asking
// a public service I pick. Each mode's summary, which says who can see my
// address, is always shown under it. With the protected setup on, every call
// is Private and the others cannot be picked here. A change applies to calls
// and rooms started after it (chat-voice-rooms.js callRtcConfig).

/** Keep a changed call connection setting ({mode} or {publicStun}). */
function chooseCallConnection(change) {
  const C = window.HosCallConnection;
  if (!C) return false;
  const storage = filesSettingsStorage();
  const ok = (change.mode === undefined || C.writeMode(storage, change.mode))
    && (change.publicStun === undefined || C.writePublic(storage, change.publicStun));
  if (!ok) reachSay(i18n.t('chat.safety.not_kept'));
  renderSafetyPanel();
  return ok;
}

/** Draw the Calls and voice rooms choice into `box` (createElement and textContent only). */
function drawCallConnection(box) {
  const C = window.HosCallConnection;
  const words = C.words();
  // The words come from the data file, fetched the first time; drawn again once they are here.
  if (!words) C.loadWords().then((w) => { if (w) renderSafetyPanel(); });
  const W = words || {};
  const prot = typeof protectedIsOn === 'function' && protectedIsOn();
  const storage = filesSettingsStorage();
  const mode = C.effective(C.readMode(storage), prot);
  const mk = (tag, css, text) => {
    const el = document.createElement(tag);
    if (css) el.style.cssText = css;
    if (text != null) el.textContent = text;
    return el;
  };
  if (typeof box.replaceChildren === 'function') box.replaceChildren();
  box.appendChild(mk('h3', SAFETY_H3, W.heading || i18n.t('settings.calls.heading')));
  if (W.intro) box.appendChild(mk('p', SAFETY_NOTE, W.intro));
  if (prot && W.protected_line) box.appendChild(mk('p', SAFETY_NOTE, W.protected_line));
  for (const m of C.MODES) {
    const mw = C.modeWords(W, m);
    const r = mk('div', 'padding:var(--space-sm) 0;border-top:var(--line);');
    r.className = 'safety-calls-row';
    const label = mk('label', 'display:flex;align-items:center;gap:var(--space-sm);font-weight:600;color:var(--text);cursor:pointer;');
    const radio = document.createElement('input');
    radio.type = 'radio';
    radio.name = 'call-connection';
    radio.value = m;
    radio.checked = m === mode;
    radio.disabled = prot && m !== 'private';
    radio.dataset.callConnection = m;
    radio.setAttribute('aria-label', mw.label);
    radio.onchange = () => { if (radio.checked) chooseCallConnection({ mode: m }); };
    label.appendChild(radio);
    label.appendChild(mk('span', null, mw.label));
    r.appendChild(label);
    if (mw.summary) r.appendChild(mk('div', SAFETY_NOTE + 'margin-top:var(--space-xs);color:var(--text);', mw.summary));
    if (mw.detail) r.appendChild(mk('div', SAFETY_NOTE, mw.detail));
    box.appendChild(r);
  }
  // The third mode: which public service, named, so the person knows who sees the address.
  const services = Array.isArray(W.public_stun) ? W.public_stun : [];
  if (mode === 'direct_public_stun' && services.length) {
    const picked = C.publicStunOf(W, C.readPublic(storage));
    const sel = document.createElement('select');
    sel.dataset.callPublicStun = '1';
    sel.setAttribute('aria-label', W.public_stun_label || i18n.t('settings.calls.which_service'));
    sel.style.cssText = 'background:var(--bg-input);color:var(--text);border:var(--line);border-radius:var(--radius-sm);padding:var(--space-xs);';
    for (const s of services) {
      const opt = document.createElement('option');
      opt.value = s.id;
      opt.textContent = s.name;
      if (picked && s.id === picked.id) opt.selected = true;
      sel.appendChild(opt);
    }
    if (picked) sel.value = picked.id;
    sel.onchange = () => chooseCallConnection({ publicStun: sel.value });
    const r = mk('div', 'display:flex;align-items:center;justify-content:space-between;gap:var(--space-sm);padding:var(--space-sm) 0;border-top:var(--line);');
    r.appendChild(mk('span', 'font-weight:600;color:var(--text);', W.public_stun_label || i18n.t('settings.calls.which_service')));
    r.appendChild(sel);
    box.appendChild(r);
  }
}

// ── Block (step C, 2026-10-09) ───────────────────────────────────────────
// docs/design/blocking-and-safe-mode.md 10d, mirroring the desktop app. A
// block is kept on my own devices only (section 4.4, option A); the relay
// does its part because blocking withdraws every pass I gave them, so under
// the safe defaults it refuses their messages, calls and gifts from then on.
//
// Block, at once and without a confirmation (it is undoable):
//   1. puts their identity key (never a name) on the list, with the date;
//   2. withdraws every pass I gave them (`cert_revoke` for each serial, to the
//      relay) and unfollows them here, telling them nothing;
//   3. hides everything from them: DMs, knocks, follow notices, passes and
//      contact requests are dropped before they are stored or notified
//      (blockScreenDm, called by app.js and chat-p2p.js); channel posts,
//      replies, group messages, reactions and typing are hidden by key
//      (app.js, chat-messages.js, and blockScreenFrame below); a ring is
//      ignored with no reject sent (chat-voice-calls.js); a direct-connection
//      offer is not answered (chat-p2p.js mayAnswerDirectOffer);
//   4. tells my other devices with a sealed note to myself only,
//      [[hum:block:v1]]<key> (/shared/block.js), and shows one line.
// Unblock takes them off the list and sends [[hum:unblock:v1]]<key> the same
// way. It does not follow them again or give them a pass: being friends again
// is a fresh follow or contact request.

function blockSameKey(a, b) {
  return typeof a === 'string' && typeof b === 'string' && a !== '' && a.toLowerCase() === b.toLowerCase();
}

/** The date a person was blocked, as the Safety page shows it. */
function blockDateLabel(ts) {
  const d = new Date(Number(ts) || 0);
  try { return d.toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' }); }
  catch { return d.toISOString().slice(0, 10); }
}

/** The member list's mark on a person: dimmed and struck through while blocked. */
function markPeerBlocked(el, blocked) {
  if (!el || !el.style) return;
  let indicator = typeof el.querySelector === 'function' ? el.querySelector('.block-indicator') : null;
  if (blocked && !indicator && typeof document.createElement === 'function') {
    const span = document.createElement('span');
    span.className = 'block-indicator';
    span.title = i18n.t('chat.people.blocked');
    span.style.fontSize = '0.65rem';
    span.innerHTML = ' ' + (typeof hosIcon === 'function' ? hosIcon('block', 14) : '');
    el.appendChild(span);
  } else if (!blocked && indicator) {
    indicator.remove();
  }
  el.style.textDecoration = blocked ? 'line-through' : '';
  el.style.opacity = blocked ? '0.5' : '';
}

/**
 * Hide (or show again) what is already on screen from `key`: posts, replies
 * and group messages, their reactions, the member list's mark, the open DM's
 * header. What arrives while they are blocked is never drawn at all, so after
 * an Unblock it appears the next time the channel is opened.
 */
function applyBlockToView(key, hidden) {
  if (typeof document === 'undefined' || typeof document.querySelectorAll !== 'function') return;
  document.querySelectorAll('.message[data-from]').forEach((el) => {
    if (el && el.dataset && blockSameKey(el.dataset.from, key)) el.style.display = hidden ? 'none' : '';
  });
  if (typeof messageReactions !== 'undefined' && messageReactions && typeof renderReactions === 'function') {
    for (const rKey of Object.keys(messageReactions)) {
      const at = rKey.lastIndexOf(':');
      if (at > 0) renderReactions(rKey.slice(0, at), Number(rKey.slice(at + 1)));
    }
  }
  document.querySelectorAll('.peer[data-pubkey]').forEach((el) => {
    if (el && el.dataset && blockSameKey(el.dataset.pubkey, key)) markPeerBlocked(el, hidden);
  });
  if (typeof activeDmPartner !== 'undefined' && blockSameKey(activeDmPartner, key) && typeof renderDmHeader === 'function') {
    renderDmHeader();
  }
}

/** Redraw every list a block touches. */
function renderBlockEverywhere() {
  // The member list as the page draws it (chat-voice-rooms.js), with its marks.
  if (typeof renderPresenceSidebarForActiveContext === 'function') {
    try { renderPresenceSidebarForActiveContext(); } catch (e) { /* the member list is not drawn yet */ }
  }
  if (typeof updateFriendIndicators === 'function') {
    try { updateFriendIndicators(); } catch (e) { /* the member list is not drawn yet */ }
  }
  renderRequestsEverywhere();
}

/**
 * Block `key` on this device: the list, my passes withdrawn, the follow
 * dropped here (no notice to them), any request from them gone, and the
 * screen. Shared by Block and by a block note from another of my devices.
 * Returns false when they were already blocked.
 */
function blockLocally(key, ts) {
  const store = reachStore();
  if (!store || !store.setBlocked(key, true, ts)) return false;
  // Block never needs the PIN; with the protected setup on, being friends again needs it (10h).
  if (typeof protectedForget === 'function') protectedForget(key);
  store.setFollowing(key, false);
  if (typeof myFollowing !== 'undefined' && myFollowing) myFollowing.delete(key);
  // An Unfollow of them still waiting to go is dropped, never sent (10o O3):
  // nothing goes to someone I blocked, and the block note tells my other devices.
  store.dropQueuedUnfollow(key);
  // My choice for them is cleared whatever its time (10n N3; a choice note
  // about someone I blocked is ignored, so every device ends cleared).
  if (typeof withdrawPassesTo === 'function') withdrawPassesTo(key, ts, true);
  store.removeContactRequest(key);
  applyBlockToView(key, true);
  renderBlockEverywhere();
  return true;
}

/** Unblock `key` on this device. Returns false when they were not blocked. */
function unblockLocally(key) {
  const store = reachStore();
  if (!store || !store.setBlocked(key, false)) return false;
  applyBlockToView(key, false);
  renderBlockEverywhere();
  return true;
}

/**
 * Send the notes to myself that have not gone yet (queued by Block and
 * Unblock, and on every connection). A note goes to my own mailbox only, so
 * my other devices learn of it; the blocked person is sent nothing. One send
 * runs at a time, so a quick Block then Unblock go out once each, in order.
 */
let blockNotesSending = Promise.resolve();
function flushBlockNotes() {
  blockNotesSending = blockNotesSending.then(sendPendingBlockNotes, sendPendingBlockNotes);
  return blockNotesSending;
}

async function sendPendingBlockNotes() {
  const store = reachStore();
  if (!store || !ws || ws.readyState !== WebSocket.OPEN) return;
  for (const note of store.blockNotesPending.slice()) {
    const text = blockNoteText(note.action, note.key);
    if (!text) { store.blockNoteSent(note.action, note.key); continue; }
    // Signed with the time it was made (one sent late keeps its own), which is
    // the date my other devices show and the time they clear my choice for
    // them as of (10n).
    const built = typeof pqBuildSelfNote === 'function' ? await pqBuildSelfNote(text, note.at) : null;
    if (!built || !ws || ws.readyState !== WebSocket.OPEN) return; // tried again on the next connection
    // At once: a block note pairs with nothing (nothing goes to the person blocked), and it stays
    // marked unsent until it has gone (shared/self-mail.js, BUG-259).
    if (typeof hosSelfMailSendNow === 'function') hosSelfMailSendNow(ws, JSON.stringify(built.put));
    else ws.send(JSON.stringify(built.put));
    store.blockNoteSent(note.action, note.key);
  }
}

/** Block someone (the button and the command). Returns true when they are blocked now. */
async function blockKey(rawKey) {
  const key = blockKeyNorm(rawKey);
  if (!key) { reachSay(i18n.t('chat.safety.block_nobody')); return false; }
  if (blockSameKey(key, myKey)) { reachSay(i18n.t('chat.safety.block_self')); return false; }
  const store = reachStore();
  if (!store) { reachSay(i18n.t('chat.safety.block_loading')); return false; }
  if (store.isBlocked(key)) { reachSay(i18n.t('chat.safety.already_blocked', { name: reachDisplayName(key) })); return true; }
  const at = Date.now();
  blockLocally(key, at);
  store.queueBlockNote('block', key, at);
  await flushBlockNotes();
  reachSay(BLOCKED_LINE);
  sayOtherDevicesKeepPasses();
  return true;
}

/** After an Unfollow or a Block: when this account has other devices, say that what they gave
 *  stays until the person does the same there (/shared/other-devices.js, BUG-437). */
function sayOtherDevicesKeepPasses() {
  const note = (window.HosOtherDevices && window.i18n) ? HosOtherDevices.note(window.hosOwnDevices, i18n.t) : '';
  if (note) reachSay(note);
}

/** Unblock someone. Returns true when they are not blocked now. */
async function unblockKey(rawKey) {
  const key = blockKeyNorm(rawKey);
  const store = reachStore();
  if (!key || !store) return false;
  if (!store.isBlocked(key)) { reachSay(i18n.t('chat.safety.not_blocked', { name: reachDisplayName(key) })); return true; }
  unblockLocally(key);
  store.queueBlockNote('unblock', key, Date.now());
  await flushBlockNotes();
  reachSay(UNBLOCKED_LINE);
  return true;
}

/** Block the person behind a contact request (Block instead of Ignore). */
function blockContactRequest(id) {
  const store = reachStore();
  const req = store && store.contactRequests[id];
  return blockKey((req && req.key) || id);
}

/**
 * The key for a name typed after /block or /unblock: the member list's name
 * (letter case aside), a whole key, or, for /unblock, the name or short key
 * a blocked person is listed under. Null when there is no such person.
 */
function blockKeyForName(name, blockedOnly) {
  const want = String(name || '').trim().replace(/^@/, '');
  if (!want) return null;
  const asKey = blockKeyNorm(want);
  if (asKey && asKey.length >= 64) return asKey;
  const lower = want.toLowerCase();
  const store = reachStore();
  if (blockedOnly && store) {
    for (const b of store.blockedList()) {
      if (HosNames.same(reachDisplayName(b.key), want) || b.key.startsWith(lower)) return b.key;
    }
    return null;
  }
  for (const [key, p] of Object.entries(reachPeers())) {
    if (p && typeof p.display_name === 'string' && HosNames.same(p.display_name, want)) return key;
  }
  return null;
}

/** `/block <name>`. */
function blockByName(name) {
  const key = blockKeyForName(name, false);
  if (!key) { reachSay(i18n.t('chat.safety.no_such_member', { name })); return Promise.resolve(false); }
  return blockKey(key);
}

/** `/unblock <name>`. */
function unblockByName(name) {
  const key = blockKeyForName(name, true);
  if (!key) { reachSay(i18n.t('chat.safety.no_such_blocked', { name })); return Promise.resolve(false); }
  return unblockKey(key);
}

/** `/blocklist`: who is blocked, and where to change it. */
function showBlockList() {
  const store = reachStore();
  const list = store ? store.blockedList() : [];
  if (!list.length) { reachSay(i18n.t('chat.safety.none_blocked')); return; }
  const people = list.map((b) => i18n.t('chat.safety.block_list_person', { name: reachDisplayName(b.key), date: blockDateLabel(b.ts) }));
  reachSay(i18n.t('chat.safety.block_list', { people: people.join(i18n.t('common.list_separator')) }));
}

/**
 * Apply a note I sent myself (from another of my devices, or this one's own
 * coming back). A block note's date is when it was written, so every device
 * shows the same one.
 */
function applyBlockNote(note, ts) {
  if (!note || !note.key) return;
  if (note.action === 'block') blockLocally(note.key, Number(ts) || Date.now());
  else if (note.action === 'unblock') unblockLocally(note.key);
}

/**
 * Screen an opened, signature-checked DM (app.js dm_new and dm_batch,
 * chat-p2p.js). Returns true when the caller must neither store nor show it:
 * a block note (acted on only when I sent it to myself; a note addressed to
 * anyone else is ignored), or anything at all from someone I blocked.
 */
function blockScreenDm(inner) {
  if (!inner) return false;
  // Notifications rung 3: a note to myself about the always-allow list is applied (chat-notify.js),
  // never stored or shown; one from anyone else is dropped unread.
  if (window.HosChatNotify && HosChatNotify.screenAllowNote(inner)) return true;
  // (Guarded: on the DM path a missing /shared/block.js must not stop mail.)
  if (typeof isBlockNoteText === 'function' && isBlockNoteText(inner.text)) {
    const note = blockNoteFromSelf(inner, myKey);
    if (note) applyBlockNote(note, inner.ts);
    return true;
  }
  return !!(inner.from && !blockSameKey(inner.from, myKey) && isBlockedKey(inner.from));
}

/**
 * Screen a frame from the relay before anything else sees it: a post, typing,
 * a reaction or a ring from someone I blocked is dropped whole, so no handler
 * draws it and no notification fires. (Each handler also checks the key
 * itself, so the order of the handleMessage wrappers is not load-bearing.)
 */
function blockScreenFrame(msg) {
  if (!msg || typeof msg.from !== 'string' || !msg.from) return false;
  switch (msg.type) {
    case 'chat':
    case 'typing':
    case 'reaction':
      return isBlockedKey(msg.from);
    case 'voice_call':
      return msg.action === 'ring' && isBlockedKey(msg.from);
    case 'webrtc_signal':
      return msg.signal_type === 'dc_offer' && isBlockedKey(msg.from);
    default:
      return false;
  }
}

/** The store has loaded (app.js): hide what was drawn before, and send notes owed. */
function onBlockListLoaded() {
  const store = reachStore();
  if (!store) return;
  for (const b of store.blockedList()) applyBlockToView(b.key, true);
  // Warnings drawn before the store loaded used the default (On): follow the kept switch (step F).
  if (typeof applyWarningsSwitchToView === 'function') applyWarningsSwitchToView();
  renderBlockEverywhere();
  flushBlockNotes();
}

// The relay's frames for this section.
const _origHandleMessageReach = handleMessage;
handleMessage = function (msg) {
  if (blockScreenFrame(msg)) return;
  if (msg && msg.type === 'reach_settings') { onReachSettings(msg.settings); return; }
  if (msg && msg.type === 'reach_refused') { onReachRefused(msg); return; }
  return _origHandleMessageReach(msg);
};

window.openSafetyPanel = openSafetyPanel;
window.receiveContactRequest = receiveContactRequest;
window.ingestContactRequest = ingestContactRequest;
window.reachScreenDm = reachScreenDm;
window.acceptContactRequest = acceptContactRequest;
window.ignoreContactRequest = ignoreContactRequest;
window.sendContactRequest = sendContactRequest;
window.reachWantRequest = reachWantRequest; // chat-social.js setFollowLocal
window.reachForgetWant = reachForgetWant; // chat-social.js setFollowLocal (Unfollow)
window.reachAskIfWanted = reachAskIfWanted; // chat-social.js settlePassPut
window.chooseReachAudience = chooseReachAudience;
window.blockKey = blockKey;
window.unblockKey = unblockKey;
window.blockByName = blockByName;
window.unblockByName = unblockByName;
window.showBlockList = showBlockList;
window.blockContactRequest = blockContactRequest;
window.blockScreenDm = blockScreenDm;
window.onBlockListLoaded = onBlockListLoaded;
window.flushBlockNotes = flushBlockNotes;

window.maybeShowPrivacyTierModal = maybeShowPrivacyTierModal;
window.applyPrivacyTier = applyPrivacyTier;
window.reassertPrivacyTier = reassertPrivacyTier;
window.exportMyAccountData = exportMyAccountData;
window.deleteMyAccount = deleteMyAccount;
window.eraseMemorySentence = eraseMemorySentence;
