// Parse static emoji on page load, skip hub-nav so emoji match other pages
document.addEventListener('DOMContentLoaded', () => {
  if (window.hosEmoji) {
    document.querySelectorAll('#login-screen, #chat-screen').forEach(el => hosEmoji.parse(el));
  }
});

// Device-link import: the page was opened from a scanned device-link QR whose
// URL carries the identity in the FRAGMENT (never sent to a server -- this is the
// fix for the 2026-07-12 leak where a raw-JSON QR was searched by a browser).
// Import that identity onto THIS device after an explicit confirm, and wipe the
// fragment from the URL + history immediately so the seed doesn't linger.
document.addEventListener('DOMContentLoaded', async () => {
  if (location.hash.indexOf('devicelink=') === -1) return;
  const raw = location.hash;
  try { history.replaceState(null, '', location.pathname + location.search); } catch (e) {}
  if (!await holdConfirm(i18n.t('identity.link.confirm_scanned'), { seconds: 5 })) {
    return;
  }
  try {
    const parsed = (typeof decodeDeviceLinkPayload === 'function')
      ? decodeDeviceLinkPayload(raw)
      : JSON.parse(raw);
    const result = await importIdentityBackup(parsed);
    hosNotice(result && result.name ? i18n.t('identity.link.now_named', { name: result.name }) : i18n.t('identity.link.now_unnamed'), 'success');
    setTimeout(() => location.reload(), 2600); // once the notice has been read
  } catch (e) {
    hosNotice(i18n.t('identity.link.scanned_failed', { error: e.message }), 'error');
  }
});

// Open Edit Profile modal when the Account nav button is clicked while already
// on /chat (hash navigation doesn't trigger a page reload, so we need this).
window.addEventListener('hashchange', () => {
  if (location.hash === '#profile') {
    history.replaceState(null, '', location.pathname);
    if (typeof openEditProfileModal === 'function') openEditProfileModal();
  }
});

// ── State ──
let ws = null;
let myKey = '';
let dmFetchSent = false; // one-time mailbox fetch per socket (sealed-sender DMs)
// A conversation to open once the DM store is loaded, from a `/chat#dm=<key>` link (the Market's
// Message Seller, pages/market-app.js messageSeller). Read and cleared from the address at connect.
let pendingDmFromLink = null;
// True from a new socket until its mailbox fetch was read and applied (the
// last dm_batch page carrying this page's own fetch ref, handleDmBatch, 10o
// O1). The friendship-pass sweep waits for it
// (10n N7, chat-social.js sweepFriendPasses): a device that was offline learns
// my notes (a choice, an Unfollow, a Block) before it sends anything.
let dmMailboxUnread = false;
// The ref of this page's mailbox fetch still waiting for its page (10o O1), or
// null when none is. Every device signed in as me receives every dm_batch page
// (we share one mailbox), so a page counts only when it carries this ref:
// another device's page is ignored entirely, and its rows come on mine anyway.
// A fresh random ref goes with every dm_fetch, paging included (sendDmFetch).
let dmFetchRef = null;
let dmFetchAfterId = 0; // where that fetch started (its page's ids lie past it)
let myName = '';
let myIdentity = null; // { publicKeyHex, privateKey, publicKey, canSign }
let reconnectTimer = null;
let reconnectDelay = 1000;
const MAX_RECONNECT_DELAY = 30000;
// The status dot's CSS class for "not connected" (layout.css #status.disconnected).
const STATUS_DOT_OFF = 'disconnected';
// And for "coming back" and "connected" (#status.reconnecting, #status.connected).
const STATUS_DOT_WAIT = 'reconnecting';
const STATUS_DOT_ON = 'connected';
// Last system message text shown, to suppress a repeated identical banner (a reconnect
// storm against the relay's rate limit would otherwise print the same line over and over).
let lastSystemMessageText = '';
let seenTimestamps = new Set(); // Deduplicate messages
// Whether a socket was signed in before this one: a new one reads the open room again (peer_list).
let roomSocketsBefore = false;

// ── Message stripe state ──
// Stripes alternate ONLY when the posting author changes, grouping consecutive
// messages from the same person under one visual block.
let _lastMsgAuthor = null;
let _msgStripe = 0; // 0 = stripe-a, 1 = stripe-b

/** Returns 'msg-stripe-a' or 'msg-stripe-b', toggling only when the author changes. */
function getStripeClass(authorKey) {
  if (authorKey !== _lastMsgAuthor) {
    _msgStripe ^= 1;
    _lastMsgAuthor = authorKey;
  }
  return _msgStripe === 0 ? 'msg-stripe-a' : 'msg-stripe-b';
}

/** Reset stripe on context switch (new channel, DM, or group loaded). */
function resetMsgStripe() {
  _lastMsgAuthor = null;
  _msgStripe = 0;
}

// The key's window (/shared/key-store.js): here it also offers a new account, and it never locks the
// key during a call or in a voice room, which starting the page over would end.
HosKey.offerNew = true;
HosKey.busy = () => (typeof callState !== 'undefined' && callState !== 'idle') || !!window._currentRoomId;

// Persist name across sessions, auto-login if returning user.
const savedName = localStorage.getItem('humanity_name');
// Skip the stale-identity auto-connect when a device-link QR import is pending:
// otherwise the OLD identity connects as its old/default name for a moment (the
// "anonymous flash" a second device saw) before the import + reload swaps in the
// real identity. The device-link handler (below) imports then reloads, and the
// clean reload auto-connects as the new identity.
if (savedName && location.hash.indexOf('devicelink=') === -1) {
  document.getElementById('name-input').value = savedName;
  // Skip login screen immediately, show chat with "Connecting..." status.
  document.getElementById('login-screen').style.display = 'none';
  document.getElementById('chat-screen').style.display = 'flex';
  setStatus(STATUS_DOT_WAIT, i18n.t('chat.status.connecting'));
  // Auto-connect after a tick (let DOM settle).
  setTimeout(() => connect(), 50);
}

// An account this identity erased on this server (BUG-135). The erase removes the saved
// name, so a reload does not sign up again by itself, and this flag keeps the login screen
// saying what pressing Enter does. connect() clears it. Mirrors the native Chat page's
// connect box (src/gui/connections.rs ERASED_CONNECT_NOTE, which names its Connect button).
// The flag holds 'erased', or 'unfinished' when part of the erase failed on the server (the
// relay's `partial`): then the old account may still partly exist, so the note says to erase
// again instead of promising a fresh sign-up (native: ERASE_UNFINISHED_NOTE). It holds
// 'admin' when a server admin erased the account (`by_admin`, 10i of
// docs/design/blocking-and-safe-mode.md): the note then says so in its own words
// (/shared/admin-erase.js ERASED_BY_ADMIN_NOTE) instead of the self-erase words.
const ERASED_FLAG = 'humanity_account_erased';
const ERASED_ENTER_NOTE = i18n.t('chat.login.erased_note');
const ERASE_UNFINISHED_NOTE = i18n.t('chat.login.erase_unfinished_note');
function showErasedNote(kind) {
  const el = document.getElementById('login-note');
  if (!el) return;
  const byAdmin = typeof ERASED_BY_ADMIN_NOTE === 'string' ? ERASED_BY_ADMIN_NOTE : ERASED_ENTER_NOTE;
  const text = kind === 'unfinished' ? ERASE_UNFINISHED_NOTE : kind === 'erased' ? ERASED_ENTER_NOTE : kind === 'admin' ? byAdmin : '';
  el.textContent = text;
  el.style.display = text ? 'block' : 'none';
}

// Whether this connect's identify says `sign_up_again` (BUG-135, the operator's option 2,
// 2026-10-04). The server remembers an erase for a limited time and signs nothing up again
// without it, so an automatic reconnect can never bring an erased account back. Only the
// person pressing Enter (the button, or Enter in the name box: `how` is 'enter') under the
// erase note says it; a reload's auto-connect, a restore or an import connects without it,
// and if the server still remembers the erase it says so and the note comes back. Mirrors
// native src/gui/connections.rs `take_sign_up_again`.
function signUpAgainChoice(how, erasedFlag) {
  return how === 'enter' && (erasedFlag === 'erased' || erasedFlag === 'unfinished' || erasedFlag === 'admin');
}
try {
  if (!savedName) showErasedNote(localStorage.getItem(ERASED_FLAG));
} catch (e) { /* storage blocked: the note is a convenience, the erase already happened */ }

// Closing the socket on purpose (ws.onclose = null) skips the call teardown that
// chat-voice-calls.js hangs on onclose, so a call in progress would be left half open:
// end it first. Used where the client leaves a server by itself (name_taken,
// account_erased; review of BUG-135). callState and cleanupCall live in chat-voice-calls.js,
// which loads after this file, hence the typeof guards.
function endCallBeforeLeaving() {
  if (typeof cleanupCall === 'function' && typeof callState !== 'undefined' && callState !== 'idle') {
    addSystemMessage(i18n.t('chat.call_bar.ended_disconnected'));
    cleanupCall();
  }
}

let pendingLinkCode = null;
let pendingInviteCode = null;
let identityConfirmed = false;
let activeChannel = localStorage.getItem('humanity_channel') || HosChatAccess.MAIN_CHANNEL;
let channelList = [];
let replyTarget = null; // { author, body, fromKey, timestamp, element }

// ── Scratch Pad (local-only channel) ──
const SCRATCH_PAD_ID = '__scratch__';
// What the scratch pad keeps where, said the same way in its header, its
// channel description, its row's tooltip (chat-ui.js) and its empty-pad line
// (10m R10): a note stays in this browser; a file is uploaded, but only as
// ciphertext, and its key is kept only here.
const SCRATCH_PAD_NOTE = i18n.t('chat.scratch_pad.note');
const SCRATCH_PAD_CHANNEL = {
  id: SCRATCH_PAD_ID,
  name: 'scratch-pad',
  description: i18n.t('chat.scratch_pad.description'),
  read_level: 'members',
  post_level: 'members',
  voice_enabled: false,
  federated: false,
};

/** Check if currently viewing the scratch pad. */
function isScratchPad() {
  return activeChannel === SCRATCH_PAD_ID;
}

/**
 * Is the scratch pad the view open now? Not when a DM or a group was opened
 * over it (activeChannel stays '__scratch__' then): the same test as the
 * scratch row's highlight (chat-ui.js refreshScratchActive).
 */
function scratchPadOpen() {
  if (!isScratchPad()) return false;
  return roomViewOpen();
}

/**
 * Is `activeChannel`'s own view on screen? Not when a DM or a group was opened over it:
 * activeChannel keeps the room to go back to, so "a line's room is activeChannel" does not mean
 * the room is shown. A live room line arriving then is not drawn (it would land in the DM's or
 * group's view); going back reads the room again (closeDmView -> switchChannel). 2026-12-08.
 */
function roomViewOpen() {
  if (typeof activeDmPartner !== 'undefined' && activeDmPartner) return false;
  if (typeof activeGroupId !== 'undefined' && activeGroupId) return false;
  // An organisation's chat (rung 3g, chat/chat-orgs.js) is no room either.
  return !(typeof window !== 'undefined' && (window.activeP2pGroup || window.activeOrgChat));
}

// A scratch pad row is a private row (addChatMessage opts): no reaction, edit,
// server pin or delete, each of which would send its words to the server, and
// a file's [[hum:file:v1]] marker is drawn as the file, never as its text,
// which holds the file's key. The desktop app's rule (src/gui/pages/chat.rs
// is_private_channel, 2026-10-10).
const SCRATCH_PAD_ROW = Object.freeze({ privateFiles: true, privateRow: true });

// Where the notes are kept (10n N8, 2026-10-10): in the encrypted DM store
// (chat-dm-store.js scratch), for this identity on this server, newest 500, as
// the desktop app keeps its own. Until then they sat in localStorage under
// `hos_scratch_msgs`, in the clear (a file's key included) and shared by every
// identity in this browser; that key is removed, not read.
try { localStorage.removeItem('hos_scratch_msgs'); } catch (e) { /* storage off */ }
const SCRATCH_PAD_LOADING = i18n.t('chat.scratch_pad.loading');

/** Is the store that keeps the scratch pad's notes loaded (this identity on this server)? */
function scratchPadReady() {
  return !!(window.hosDmStore && hosDmStore.ready && !hosDmStore.readOnly);
}

/**
 * Keep `content` in the scratch pad (this browser only, in the encrypted DM
 * store) and draw it: typed text, or the marker of a file encrypted here
 * (chat-messages.js sendEncryptedAttachment), whose key is then held nowhere
 * but here. `replyTo` ({from, from_name, content, timestamp},
 * replyRefForChannel): the note it answers, kept with it as a quote and drawn
 * the way a reply is (10m R10, as the desktop app shows it). Returns false,
 * keeping nothing, while the store is still loading.
 */
function scratchPadKeep(content, replyTo) {
  if (!scratchPadReady()) {
    addSystemMessage(SCRATCH_PAD_LOADING);
    return false;
  }
  const timestamp = Date.now();
  // Every note is mine: who wrote it is not kept on each (scratchPadAuthor).
  const note = { content, timestamp };
  if (replyTo) note.replyTo = replyTo;
  hosDmStore.addScratchNote(note);
  const by = scratchPadAuthor();
  addChatMessage(by.name, content, timestamp, by.key, false, false, replyTo || null, null, false, null, SCRATCH_PAD_ROW);
  return true;
}

/** Who a scratch pad note is drawn as written by: me. */
function scratchPadAuthor() {
  return { name: myName || i18n.t('chat_find.you'), key: myKey || '__local__' };
}
window.scratchPadKeep = scratchPadKeep;
window.scratchPadReady = scratchPadReady;

/** The scratch pad's notes, oldest first (none while the store is loading). */
function loadScratchPadMessages() {
  return scratchPadReady() ? hosDmStore.scratchNotes() : [];
}

/** Draw the scratch pad: its notes as private rows, or the line for an empty or loading pad. */
function renderScratchPadNotes() {
  const msgsEl = document.getElementById('messages');
  if (msgsEl) msgsEl.innerHTML = '';
  if (typeof resetMsgStripe === 'function') resetMsgStripe();
  if (!scratchPadReady()) {
    addSystemMessage(i18n.t('chat.scratch_pad.opening'));
    return;
  }
  const msgs = loadScratchPadMessages();
  const by = scratchPadAuthor();
  msgs.forEach(m => {
    const replyTo = (m.replyTo && typeof m.replyTo === 'object') ? m.replyTo : null;
    addChatMessage(by.name, m.content, m.timestamp, by.key, false, false, replyTo, null, false, null, SCRATCH_PAD_ROW);
  });
  if (msgs.length === 0) {
    addSystemMessage(i18n.t('chat.scratch_pad.empty'));
  }
}

/**
 * Handle scratch pad slash commands. Returns true if handled. The rows a
 * command writes are scratch pad rows too (SCRATCH_PAD_ROW, 10m R10): no
 * React, Edit, server Pin or Delete, each of which would send their words to
 * the server.
 */
function handleScratchCommand(content) {
  const parts = content.split(/\s+/);
  const cmd = parts[0].toLowerCase();
  const arg = parts.slice(1).join(' ');

  switch (cmd) {
    case '/clear':
      if (!scratchPadReady()) { addSystemMessage(SCRATCH_PAD_LOADING); return true; }
      hosDmStore.clearScratch();
      document.getElementById('messages').innerHTML = '';
      addSystemMessage(i18n.t('chat.scratch_pad.cleared'));
      return true;
    case '/echo':
      addChatMessage(i18n.t('chat.scratch_pad.echo'), arg || i18n.t('server_settings.page.user_mgmt_empty'), Date.now(), '__system__', false, false, null, null, false, null, SCRATCH_PAD_ROW);
      return true;
    case '/time':
      addChatMessage(i18n.t('diagnostics.system'), new Date().toLocaleString(), Date.now(), '__system__', false, false, null, null, false, null, SCRATCH_PAD_ROW);
      return true;
    case '/markdown':
    case '/md':
      addChatMessage(i18n.t('notes.preview'), arg || i18n.t('chat.scratch_pad.markdown_sample'), Date.now(), '__system__', false, false, null, null, false, null, SCRATCH_PAD_ROW);
      return true;
    case '/help':
      addSystemMessage(
        HosChatCommands.lines('scratchpad').join('\n') || i18n.t('chat.commands.list_failed')
      );
      return true;
    case '/count': {
      const msgs = loadScratchPadMessages();
      addSystemMessage(i18n.t('chat.scratch_pad.count', { count: msgs.length }));
      return true;
    }
    case '/export': {
      const msgs = loadScratchPadMessages();
      const by = scratchPadAuthor().name;
      const text = msgs.map(m => '[' + new Date(m.timestamp).toLocaleString() + '] ' + by + ': ' + m.content).join('\n');
      navigator.clipboard.writeText(text).then(() => {
        addSystemMessage(i18n.t('chat.scratch_pad.copied', { count: msgs.length }));
      });
      return true;
    }
    default:
      if (content.startsWith('/')) {
        addSystemMessage(i18n.t('chat.scratch_pad.unknown_command', { command: cmd }));
        return true;
      }
      return false;
  }
}
let peerData = {};
// A top-level `let` is not a property of window, so the `window.peerData && ...`
// name lookups in chat-dms.js and chat-social.js always fell back to a short key.
// The same object, never reassigned (only filled in), so the alias stays true.
window.peerData = peerData;

/**
 * Is this identity key on my block list (step C, 2026-10-09,
 * docs/design/blocking-and-safe-mode.md 10d)? The list is kept in the
 * encrypted local store (chat-dm-store.js); chat-privacy.js keeps it. Every
 * path that shows something from a person asks this, by key, never by name.
 */
function isBlockedKey(key) {
  try {
    return !!(key && window.hosDmStore && hosDmStore.ready && hosDmStore.isBlocked(key));
  } catch { return false; }
}
window.isBlockedKey = isBlockedKey;

function resolveSenderName(rawName, fromKey) {
  const given = (rawName || '').trim();
  if (given && !/^anonymous$/i.test(given)) return given;
  const peer = fromKey ? peerData[fromKey] : null;
  const peerName = (peer && (peer.display_name || peer.name) ? String(peer.display_name || peer.name).trim() : '');
  if (peerName && !/^anonymous$/i.test(peerName)) return peerName;
  return shortKey(fromKey);
}

// ── Reply Bar ──
// A reply belongs to the view it was made in (the batch review, 2026-10-10): a
// reply started on a P2P group's message or in a DM is never attached to a post
// anywhere else, and changing the view takes the reply bar down. It used to
// stay, and the next post in a public channel carried the group's decrypted
// words (a file's marker, key and all) to the server as `reply_to.content`.

/** The view a reply made now belongs to: 'group:<id>', 'dm:<key>' or 'channel:<id>'. */
function replyScopeNow() {
  const ag = window.activeP2pGroup;
  if (ag && ag.id) return 'group:' + ag.id;
  if (window.activeOrgChat && window.activeOrgChat.id) return 'org:' + window.activeOrgChat.id;
  if (typeof activeDmPartner !== 'undefined' && activeDmPartner) return 'dm:' + activeDmPartner;
  if (typeof activeGroupId !== 'undefined' && activeGroupId) return 'legacy-group:' + activeGroupId;
  return 'channel:' + activeChannel;
}

/**
 * The words a reply quotes: never a file's [[hum:file: marker, nor any part of
 * one (it carries the key that opens the file), so a message holding one is
 * quoted with no words at all.
 */
function replyQuoteText(body) {
  const s = String(body == null ? '' : body);
  return /\[\[hum:file:/i.test(s) ? '' : s;
}

/**
 * A sentence from the words file with pieces of markup in its places: the sentence is escaped here,
 * each piece is markup its caller escaped. In one pass, so a piece holding "{{...}}" of its own
 * (a name, a message) is never filled in again.
 */
function wordsWithMarkup(words, pieces) {
  return esc(words).replace(/\{\{(\w+)\}\}/g, (all, name) => (name in pieces ? pieces[name] : all));
}

/** The same sentence as its two halves, before and after {{name}}, for a page that writes its own
 *  element between them and escapes each half where it writes it (inner-html-web.test.js reads that
 *  it does). A sentence without the name keeps its element, at its end. */
function wordsAround(words, name) {
  const at = words.indexOf('{{' + name + '}}');
  return at < 0 ? [words, ''] : [words.slice(0, at), words.slice(at + name.length + 4)];
}

function setReplyTarget(author, body, fromKey, timestamp, element) {
  const quoted = replyQuoteText(body);
  const shortBody = quoted.length > 80 ? quoted.substring(0, 80) + '…' : quoted;
  replyTarget = { author, body: quoted, fromKey, timestamp, element, scope: replyScopeNow() };
  const bar = document.getElementById('reply-bar');
  // Native's banner over the box: "↩ Replying to Ada: words" (chat.rs, the input bar).
  document.getElementById('reply-preview').innerHTML =
    '&#x21A9;&#xFE0E; ' + wordsWithMarkup(i18n.t('chat.reply_bar'), { name: `<span class="reply-author">${esc(author)}</span>`, words: esc(shortBody) });
  bar.style.display = 'flex';
  if (window.hosEmoji) hosEmoji.parse(bar);
}

function clearReplyTarget() {
  replyTarget = null;
  const bar = document.getElementById('reply-bar');
  if (bar) bar.style.display = 'none';
  const preview = document.getElementById('reply-preview');
  if (preview) preview.innerHTML = '';
}
window.clearReplyTarget = clearReplyTarget;

/**
 * The `reply_to` a post in public channel `channel` may carry: the reply made
 * in that same channel, its words with no file marker; null for any other
 * reply (made in a group, a DM, or another channel), which is never attached.
 */
function replyRefForChannel(target, channel) {
  if (!target || target.scope !== 'channel:' + channel) return null;
  return {
    from: target.fromKey,
    from_name: target.author,
    content: replyQuoteText(target.body),
    timestamp: target.timestamp,
  };
}

// Click reply preview → scroll to the original message.
document.getElementById('reply-preview').addEventListener('click', () => {
  if (replyTarget && replyTarget.element) {
    replyTarget.element.scrollIntoView({ behavior: 'smooth', block: 'center' });
    // Brief highlight effect.
    replyTarget.element.style.background = 'var(--accent-dim)';
    setTimeout(() => { replyTarget.element.style.background = ''; }, 1500);
  }
});

// Cancel reply.
document.getElementById('reply-cancel').addEventListener('click', (e) => {
  e.stopPropagation();
  clearReplyTarget();
  document.getElementById('msg-input').focus();
});

// ── Link-preview cards ──
// LINK-PREVIEW PICTURES LOAD BY THEMSELVES ONLY FROM THIS SITE (2026-10-09).
// The relay fetches a link's title, description and picture ADDRESS for the
// preview card, but the picture itself used to be loaded by this browser
// straight from the other website. That shows the website your network address
// (a rough location and your internet provider) and when you read the message,
// so someone could post a link to a site they run just to collect the address
// of everyone who scrolled past it. Now a picture this site serves itself shows
// as before; any other waits behind a small "Load picture" button that names
// the site, the same way pictures in messages wait for a click.
// (docs/design/blocking-and-safe-mode.md, section 7.1 item 5; test:
// scripts/tests/link-preview-pictures.test.js)

/**
 * How a link preview's picture may be shown. Returns null when there is no
 * picture to offer, otherwise { url, auto, site }: `url` is the full address,
 * `auto` is true only when `pageOrigin` (this site) serves it, and `site` is the
 * host name to show on the button.
 */
function linkPreviewPicture(preview, pageOrigin) {
  if (!preview || typeof preview.image !== 'string' || !preview.image.trim()) return null;
  // A preview's picture address is written for the page it came from, so a
  // short one ("/img/p.png") belongs to that page's site, not to this one.
  const base = (typeof preview.url === 'string' && /^https?:\/\//i.test(preview.url)) ? preview.url : undefined;
  let u;
  try { u = base ? new URL(preview.image.trim(), base) : new URL(preview.image.trim()); }
  catch { return null; }
  // Only ordinary web addresses; anything else is not offered at all.
  if (u.protocol !== 'https:' && u.protocol !== 'http:') return null;
  return { url: u.href, auto: !!pageOrigin && u.origin === pageOrigin, site: u.hostname };
}

/** This site's origin, or '' when there is no page location (then nothing loads by itself). */
function thisSiteOrigin() {
  try { return (typeof location !== 'undefined' && location.origin) || ''; } catch { return ''; }
}

/** Build one link-preview card element for a preview the relay sent. */
function buildLinkPreviewCard(p) {
  const card = document.createElement('div');
  card.className = 'link-preview';
  let html = '<div class="lp-text">';
  if (p.site_name) html += `<div class="lp-site">${esc(p.site_name)}</div>`;
  if (p.title) html += `<div class="lp-title"><a href="${esc(p.url)}" target="_blank" rel="noopener">${esc(p.title)}</a></div>`;
  if (p.description) html += `<div class="lp-desc">${esc(p.description)}</div>`;
  html += '</div>';
  const pic = linkPreviewPicture(p, thisSiteOrigin());
  if (pic && pic.auto) {
    html += `<img class="lp-thumb" src="${esc(pic.url)}" alt="" loading="lazy" ${hosOn.attr('error', `hosOn.set(this.style, 'display', 'none')`)}>`;
  } else if (pic) {
    // Same 80 by 60 slot as the picture, so the card keeps its shape. Styled
    // inline because the card sits outside the message body, where the
    // .img-placeholder styles in messages.css do not reach.
    html += `<button type="button" class="lp-load-picture" data-lp-picture="${esc(pic.url)}"`
      + ` title="${esc(i18n.t('chat.link_preview.picture_hint', { site: pic.site }))}"`
      + ` style="width:80px;min-height:60px;flex-shrink:0;align-self:center;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:2px;`
      + `padding:var(--space-xs);background:var(--bg-hover);border:var(--line);border-radius:var(--radius-sm);`
      + `color:var(--accent);font-size:var(--text-xs);cursor:pointer;">`
      + `<span>${hosIcon('image', 12)} ${esc(i18n.t('chat.link_preview.load_picture'))}</span>`
      + `<span style="color:var(--text-muted);word-break:break-all;">${esc(pic.site)}</span></button>`;
  }
  card.innerHTML = html;
  card.onclick = (e) => {
    const btn = e && e.target && typeof e.target.closest === 'function' ? e.target.closest('[data-lp-picture]') : null;
    if (btn) { showLinkPreviewPicture(btn); return; }
    card.classList.toggle('collapsed');
  };
  return card;
}

/** The reader asked for it: swap the "Load picture" button for the picture. */
function showLinkPreviewPicture(btn) {
  const img = document.createElement('img');
  img.className = 'lp-thumb';
  img.alt = '';
  img.onerror = () => { img.style.display = 'none'; };
  img.src = btn.dataset.lpPicture;
  btn.replaceWith(img);
}

// Event delegation: handle clicks on image placeholders (data-img-url).
/** A person's name as a mention writes it, folded (/shared/names.js): a bot's spaces are dashes. */
function mentionName(p) {
  return HosNames.folded(String((p && (p.display_name || p.name)) || '').replace(/ /g, '-'));
}

/** The key of the person a mention names, in any capitals; null when nobody here goes by it, so a
 *  mention of a stranger does nothing on click. */
function resolveMentionKey(name) {
  const target = name ? HosNames.folded(name) : '';
  if (!target) return null;
  return Object.keys(peerData).find((key) => mentionName(peerData[key]) === target) || null;
}

/** Whether somebody here goes by `name`, given folded. */
function goesByHere(name) {
  return resolveMentionKey(name) !== null;
}

// On mobile data with Tap to load, a room picture's placeholder says its name and size
// (chat-data-saving.js, 2026-11-30); it already waits for a tap.
if (window.HosDataSaving) {
  let dsStorage = null;
  try { dsStorage = window.localStorage; } catch (e) { dsStorage = null; }
  HosDataSaving.watchRoomPictures(document.getElementById('messages'), dsStorage, navigator);
}

document.getElementById('messages').addEventListener('click', function(e) {
  const placeholder = e.target.closest('[data-img-url]');
  if (placeholder) {
    loadImage(placeholder, placeholder.dataset.imgUrl);
    return;
  }
  // Click an @mention → open that user (native parity: native opens the user's
  // modal). Resolve the name to a known peer; unknown names are inert.
  const mention = e.target.closest('.mention');
  if (mention && mention.dataset.mention) {
    const name = mention.dataset.mention;
    const key = resolveMentionKey(name);
    if (key) {
      showUserContextMenu(e, peerData[key].display_name || peerData[key].name || name, key);
    }
    return;
  }
  // Handle clicks on reaction badges (data-target-from).
  const badge = e.target.closest('[data-target-from]');
  if (badge) {
    sendReaction(badge.dataset.targetFrom, Number(badge.dataset.targetTs), badge.dataset.emoji);
  }
});

// ── Connect ──
// `how` is 'enter' only from the login screen's Enter (index.html, chat-ui.js); see
// signUpAgainChoice.
async function connect(how) {
  myName = HosNames.tidy(document.getElementById('name-input').value) || 'Anonymous';
  pendingLinkCode = document.getElementById('link-code-input').value.trim() || null;
  pendingInviteCode = document.getElementById('invite-code-input').value.trim() || null;

  // What the name itself can say is said here (/shared/names.js); who holds it, the server says.
  const refused = HosNames.check(myName);
  if (refused) {
    const errEl = document.getElementById('login-error');
    errEl.textContent = i18n.t('names.refused.' + refused);
    errEl.style.display = 'block';
    return;
  }

  localStorage.setItem('humanity_name', myName);
  // The server says who this key goes by here, which may be another name (chat-my-name.js).
  if (how === 'enter') nameEntered = myName;
  // Entering after an erase is the person choosing to sign up again (BUG-135): only this
  // connect's first socket tells the server so (openSocket's `signUpAgain`).
  let erasedFlag = null;
  try { erasedFlag = localStorage.getItem(ERASED_FLAG); } catch (e) {}
  const signUpAgain = signUpAgainChoice(how, erasedFlag);
  try { localStorage.removeItem(ERASED_FLAG); } catch (e) {}
  showErasedNote(null);

  // Hide any previous error, show connecting status.
  document.getElementById('login-error').style.display = 'none';
  document.getElementById('crypto-status').textContent = i18n.t('chat.status.connecting');
  document.getElementById('crypto-status').style.color = 'var(--text-muted)';

  // The identity's 32-byte seed (/shared/key-store.js). Every key is derived from it under its own
  // label: Dilithium3 and Kyber768 below, the Solana wallet in web/shared/wallet.js.
  myIdentity = await getOrCreateIdentity();
  if (!myIdentity) {
    // The key is locked and the person chose "Not now": the entry screen, whose Enter asks again
    // and whose restore button brings the account back without the passphrase.
    document.getElementById('login-screen').style.display = 'flex';
    document.getElementById('chat-screen').style.display = 'none';
    document.getElementById('crypto-status').textContent = i18n.t('chat.login.locked');
    return;
  }

  // FULL-PQ cutover: derive Dilithium3 (THE chat identity) + Kyber768
  // (DM) from the same seed and PROMOTE Dilithium to the identity.
  // AWAITED, `public_key` must be the Dilithium key at identify. PQ
  // is mandatory; if it fails we do not connect (no Ed25519 fallback).
  const pqOk = await attachPqIdentity();
  if (!pqOk) {
    hosNotice(i18n.t('chat.login.pq_failed'), 'error');
    return;
  }
  myKey = myIdentity.publicKeyHex; // now the Dilithium3 public-key hex
  // My own fingerprint in the Account and Identity menu, worked out from my own key now, never
  // waiting on a frame from the server (chat-owner.js; the owner branch's sixth review, H1 (a)).
  if (typeof window.hosShowMyFingerprint === 'function') window.hosShowMyFingerprint();

  // Never my recovery phrase (step F, chat-warnings.js): my name goes out with
  // every message and every contact request, so a name made of the phrase's
  // words does not connect.
  if (typeof recoveryPhraseIn === 'function' && await recoveryPhraseIn(myName)) {
    const errEl = document.getElementById('login-error');
    errEl.textContent = i18n.t('chat.login.name_not_used', { why: i18n.t('chat.warnings.guard_line') });
    errEl.style.display = 'block';
    document.getElementById('crypto-status').textContent = '';
    return;
  }

  // Stay on login screen, we switch to chat only after server confirms identity.
  identityConfirmed = false;
  openSocket({ signUpAgain });
}

// ── User Data Sync ──
// --- Encrypted Sync Data (AES-256-GCM) ---
async function deriveSyncKey() {
  try {
    // The seed as the PKCS8 it has always been hashed as, so every browser derives the same key.
    const seed = await identitySeed();
    if (!seed) return null;
    const hash = await crypto.subtle.digest('SHA-256', pkcs8FromSeed(seed));
    return await crypto.subtle.importKey('raw', hash, { name: 'AES-GCM' }, false, ['encrypt', 'decrypt']);
  } catch (e) {
    console.warn('Failed to derive sync encryption key:', e);
    return null;
  }
}

// Sealed, or nothing (BUG-283, 2026-11-07): with no key, or when sealing fails, this returns null
// and the caller sends nothing. Until then it returned the plain text in both cases, so notes,
// to-dos, the garden and settings could reach the server's user_data readable by its operator.
async function encryptSyncData(plaintext) {
  const key = await deriveSyncKey();
  if (!key) return null;
  try {
    const iv = crypto.getRandomValues(new Uint8Array(12));
    const encoded = new TextEncoder().encode(plaintext);
    const ciphertext = await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, encoded);
    return JSON.stringify({
      v: 1,
      key: myKey,
      iv: btoa(String.fromCharCode(...iv)),
      encrypted: btoa(String.fromCharCode(...new Uint8Array(ciphertext)))
    });
  } catch (e) {
    console.warn('Sync sealing failed; nothing sent:', e);
    return null;
  }
}

// Only a sealed blob is opened. Anything else from the server (an unsealed copy from before
// BUG-283, or one that does not open) is never applied: null keeps this device's own copy, and the
// next save replaces the server's with a sealed one.
async function decryptSyncData(data) {
  try {
    const parsed = JSON.parse(data);
    if (!parsed || parsed.v !== 1 || !parsed.encrypted || !parsed.iv) return null;
    if (parsed.key && parsed.key !== myKey) {
      console.warn('Sync data encrypted by different device key:', parsed.key);
      return null; // Can't decrypt, different device
    }
    const key = await deriveSyncKey();
    if (!key) return null;
    const iv = Uint8Array.from(atob(parsed.iv), c => c.charCodeAt(0));
    const ciphertext = Uint8Array.from(atob(parsed.encrypted), c => c.charCodeAt(0));
    const plainBuf = await crypto.subtle.decrypt({ name: 'AES-GCM', iv }, key, ciphertext);
    return new TextDecoder().decode(plainBuf);
  } catch (e) {
    console.warn('Sync data did not open; keeping the copy on this device:', e);
    return null;
  }
}

const SYNC_KEYS = [
  'humanity_settings', 'humanity_notes', 'humanity_todos', 'humanity_garden', 'humanity_garden_v2',
  'humanity_pins', 'humanity_default_tab',
  'humanity_browse', 'humanity_dashboard',
  'footer_collapsed', 'sidebar_tab'
];
let syncDebounceTimer = null;
let syncInitialized = false;
let syncNotSealedSaid = false; // the notice below, once a page load

function getSyncBlob() {
  const blob = {};
  for (const key of SYNC_KEYS) {
    const val = localStorage.getItem(key);
    if (val !== null) blob[key] = val;
  }
  return JSON.stringify(blob);
}

function applySyncBlob(jsonStr) {
  try {
    const blob = JSON.parse(jsonStr);
    for (const key of SYNC_KEYS) {
      if (key in blob) {
        localStorage.setItem(key, blob[key]);
      }
    }
    // Re-apply settings if they changed.
    if (blob.humanity_settings && window.humanitySettings) {
      try {
        const s = JSON.parse(blob.humanity_settings);
        if (typeof applySettings === 'function') applySettings(s);
      } catch (e) {}
    }
  } catch (e) {
    console.warn('Failed to apply sync blob:', e);
  }
}

function scheduleSyncSave() {
  if (!syncInitialized) return;
  clearTimeout(syncDebounceTimer);
  syncDebounceTimer = setTimeout(async () => {
    if (!ws || ws.readyState !== WebSocket.OPEN) return;
    const data = getSyncBlob();
    const now = Date.now();
    localStorage.setItem('sync_updated_at', String(now));
    const encrypted = await encryptSyncData(data);
    if (encrypted === null) {
      // Never unsealed (BUG-283): say plainly why nothing was copied, once.
      if (!syncNotSealedSaid && typeof addNotice === 'function') {
        syncNotSealedSaid = true;
        addNotice(window.i18n ? i18n.t('chat.sync_not_sealed') : '', 'yellow', 20);
      }
      return;
    }
    ws.send(JSON.stringify({ type: 'sync_save', data: encrypted }));
  }, 5000);
}

async function handleSyncData(payload) {
  if (payload === 'null') {
    // No server data, push local data to server.
    syncInitialized = true;
    scheduleSyncSave();
    return;
  }
  try {
    const resp = JSON.parse(payload);
    const serverData = resp.data;
    const serverUpdatedAt = resp.updated_at || 0;
    const localUpdatedAt = parseInt(localStorage.getItem('sync_updated_at') || '0', 10);

    if (!localUpdatedAt || localUpdatedAt < serverUpdatedAt) {
      // Server is newer, decrypt and apply server data.
      const decrypted = await decryptSyncData(serverData);
      if (decrypted) {
        applySyncBlob(decrypted);
        localStorage.setItem('sync_updated_at', String(serverUpdatedAt));
      } else {
        // Can't decrypt (different device key), keep local, re-encrypt on next save.
        console.warn('Could not decrypt sync data from server, keeping local data.');
        setTimeout(() => scheduleSyncSave(), 1000);
      }
    } else {
      // Local is newer or equal, push to server.
      setTimeout(() => scheduleSyncSave(), 1000);
    }
  } catch (e) {
    console.warn('Sync data parse error:', e);
  }
  syncInitialized = true;
}

function requestSyncLoad() {
  if (!ws || ws.readyState !== WebSocket.OPEN) return;
  ws.send(JSON.stringify({ type: 'sync_load' }));
}

// Watch localStorage changes, intercept setItem to detect changes.
(function() {
  const origSetItem = localStorage.setItem.bind(localStorage);
  localStorage.setItem = function(key, value) {
    origSetItem(key, value);
    if (SYNC_KEYS.includes(key)) {
      scheduleSyncSave();
    }
  };
})();

// Called once the server accepts our identity (sends peer_list).
function onIdentityConfirmed() {
  if (identityConfirmed) return;
  identityConfirmed = true;
  // This account's devices, for the words under Unfollow and Block (BUG-437).
  if (typeof requestDeviceList === 'function') requestDeviceList();

  document.getElementById('login-screen').style.display = 'none';
  document.getElementById('chat-screen').style.display = 'flex';

  // Privacy tiers (2026-08-23): first-ever connect asks the user how
  // visible they want to be (default = maximum privacy); later connects
  // just re-assert the stored choice to this server.
  if (typeof window.maybeShowPrivacyTierModal === 'function') {
    window.maybeShowPrivacyTierModal();
  }

  // Show identity in sidebar.
  document.getElementById('my-key-display').textContent = myKey;
  document.getElementById('my-sign-status').innerHTML = myIdentity.canSign
    ? '<span style="color:var(--success)">✓ ' + esc(i18n.t('chat.identity_menu.signing_on')) + '</span>'
    : '<span style="color:var(--warning)">⚠ ' + esc(i18n.t('chat.identity_menu.signing_off')) + '</span>';

  // Update key-protection button to reflect current state.
  const kpBtn = document.getElementById('key-protect-btn');
  if (kpBtn && HosKey.isProtected()) {
    kpBtn.innerHTML = hosIcon('lock', 14) + ' ' + esc(i18n.t('identity.protect.button_on'));
    kpBtn.style.color = 'var(--success)';
  }

  // Launch onboarding wizard for first-time users, explains the identity
  // system in plain language and walks them through the recovery phrase backup.
  if (myIdentity && myIdentity.isNew) {
    myIdentity.isNew = false; // Only trigger once
    setTimeout(async () => {
      // Generate mnemonic first so the wizard can show it on step 2.
      let mnemonic = null;
      try { mnemonic = await generateMnemonic(); } catch(e) {}
      if (typeof showOnboardingWizard === 'function') {
        showOnboardingWizard(mnemonic);
      } else {
        // Fallback: just download the backup file if wizard script didn't load.
        const ok = await downloadIdentityBackup(myName);
        if (ok) addNotice(i18n.t('identity.backup.downloaded_notice'), 'red', 60);
      }
      requestPersistentStorage();
    }, 1200);
  }

  // Request persistent storage to prevent browser eviction of keys.
  requestPersistentStorage();

  // Nudge users who haven't backed up (show once per session, not on first visit)
  if (!sessionStorage.getItem('backup_nudge_shown') && localStorage.getItem('humanity_onboarding_done') && !HosKey.backups().length) {
    sessionStorage.setItem('backup_nudge_shown', '1');
    setTimeout(function() {
      if (!HosKey.backups().length) addNotice(i18n.t('identity.backup.missing_notice'), 'red', 30);
    }, 5000);
  }

  // Request notification permission once.
  requestNotifications();

  // Sync profile to server on connect.
  try { syncProfileOnConnect(); } catch (e) { console.warn('Profile sync error:', e); }

  // If the user arrived via the Account nav button (/chat#profile), open the
  // Edit Profile modal automatically once connected so they land on their profile.
  if (location.hash === '#profile') {
    history.replaceState(null, '', location.pathname); // clean the hash
    setTimeout(() => { if (typeof openEditProfileModal === 'function') openEditProfileModal(); }, 200);
  }

  // Request user data sync from server.
  requestSyncLoad();

  // Proactively load P2P groups now that identity (myKey) is ready, so they
  // appear in the left rail on first load instead of only after the user
  // interacts (create/join). loadP2pGroups self-guards on myKey + sets its
  // own fetched flag; calling it here is the reliable trigger.
  if (typeof window.loadP2pGroups === 'function') window.loadP2pGroups();

  // A conversation link, /chat#dm=<public key hex>: opened when the DM store is loaded (channel_list).
  if (location.hash.indexOf('#dm=') === 0) {
    const dmKey = location.hash.slice(4);
    history.replaceState(null, '', location.pathname); // clean the hash
    if (/^[0-9a-fA-F]{16,8192}$/.test(dmKey) && dmKey !== myKey) pendingDmFromLink = dmKey;
  }

  // A link to a channel, /chat#fire-disciples (2026-11-03): opened once this server's channel
  // list is here (openChannelLink), so it is matched by the channel's id, else its shown name.
  // A visitor who chose a name from the read view comes back with the channel they were reading
  // (read.js, Choose a name to join in), kept for this tab only and read once.
  let linked = window.HosChatLinks ? HosChatLinks.wordOf(location.hash) : '';
  try {
    const carried = sessionStorage.getItem('hos_chat_link');
    if (carried !== null) sessionStorage.removeItem('hos_chat_link');
    if (!linked && carried && window.HosChatLinks) linked = HosChatLinks.wordOf(carried);
  } catch (e) { /* storage off */ }
  if (linked) pendingChannelLink = linked;

  // Don't load history here, wait for channel_list to arrive,
  // then switchChannel will load it.
  // If channel_list already arrived, load now.
  if (channelList.length > 0) {
    if (!openChannelLink(false)) switchChannel(activeChannel);
  } else if (!pendingChannelLink) {
    // Fallback: the current channel's reads (its pins too: until 2026-12-20 a page opened this way
    // never read them).
    loadRoomReads(activeChannel);
  }
}

// ── Links to channels: the address shows the channel open here (2026-11-03) ──
// The operator: "Can we make it so I can link people to specific channels like
// https://united-humanity.us/chat#global or https://united-humanity.us/chat#fire-disciples"
// /chat#<channel> opens that channel (its id, else its shown name, in any case:
// web/shared/chat-links.js), and the address keeps showing the channel open, so the address is
// always a link to it. A direct message, a group and the scratch pad are never in the address
// (docs/design/navigation.md 10.1: the address is seen, shared in screenshots and synced by
// browsers); `#dm=<key>` stays the explicit conversation link it was. Each switch REPLACES the
// address (history.replaceState) for now: navigation rung 5 turns a switch into a step of its own
// through web/shared/history.js (navigation.md 10.3), and syncChatAddress is the one place that
// changes. The desktop's twin: src/gui/pages/chat/channel_link.rs.

/** The channel word a link asked for, waiting for this server's channel list ('' when none). */
let pendingChannelLink = '';

/** The hash the address shows now: '#<channel id>' in one of this server's channels, '' in a
 *  direct message, a group, the scratch pad, or before the channel list has come. */
function chatAddressHash() {
  if (typeof HosChatLinks === 'undefined') return '';
  if (activeDmPartner || (typeof activeGroupId !== 'undefined' && activeGroupId) || window.activeP2pGroup || window.activeOrgChat) return '';
  if (isScratchPad() || !channelList.some((c) => c.id === activeChannel)) return '';
  return HosChatLinks.hashOf(activeChannel);
}

/** Make the address show the view open now (chatAddressHash), replacing it, not adding a step.
 *  While a link waits for the channel list the address keeps the link as it came. */
function syncChatAddress() {
  if (pendingChannelLink || typeof HosChatLinks === 'undefined') return;
  const want = chatAddressHash();
  if ((location.hash || '') === want) return;
  try {
    history.replaceState(history.state, '', location.pathname + location.search + want);
  } catch (e) { /* no history here (a test, an old browser): the address stays as it is */ }
}

/**
 * Open the channel a link asked for (`pendingChannelLink`) once this server's channel list is
 * here: the channel it names, or, when it names none here, say so and stay where I am: a link to a
 * channel that is not here never opens another one in its place without a word. True when it
 * opened the channel. `already` is for a link followed with the chat open
 * (an edited address, a link in a message): naming the channel already open loads nothing again.
 */
function openChannelLink(already) {
  const word = pendingChannelLink;
  if (!word || !channelList.length || typeof HosChatLinks === 'undefined') return false;
  pendingChannelLink = '';
  const ch = HosChatLinks.find(word, channelList);
  if (!ch) {
    addNotice(window.i18n ? i18n.t('chat.link_no_channel', { name: word }) : word, 'yellow', 15);
    syncChatAddress();
    return false;
  }
  if (already && ch.id === activeChannel && chatAddressHash()) {
    syncChatAddress();
    return true;
  }
  switchChannel(ch.id);
  return true;
}

/** Follow a link to this server's chat with the chat already open: a channel opens here, a
 *  conversation link opens the conversation (and leaves the address showing no one). */
function followChatLink(link) {
  if (!link) return;
  if (link.dm) {
    syncChatAddress();
    if (link.dm === myKey) return;
    pendingDmFromLink = link.dm;
    if (identityConfirmed && dmFetchSent && typeof openDmFromLink === 'function') openDmFromLink();
    return;
  }
  pendingChannelLink = link.channel;
  if (identityConfirmed) openChannelLink(true);
}

// Someone edits the address, or follows an in-page #link: the channel it names opens. A hash naming
// no channel (one the Account button's #profile handler above already took, or one cleared by
// hand) puts the channel open back in the address.
window.addEventListener('hashchange', () => {
  if (typeof HosChatLinks === 'undefined') return;
  const link = HosChatLinks.parse(location.origin + '/chat' + location.hash);
  if (link) followChatLink(link);
  else syncChatAddress();
});

// A link in a message to this server's own chat (https://<this server>/chat#<channel>) opens it
// here instead of in a second tab, as the desktop app does with its own servers' links. A click
// with a modifier key, or a link to another server, opens as any link does.
document.getElementById('messages').addEventListener('click', (e) => {
  const a = e.target && e.target.closest ? e.target.closest('a[href]') : null;
  if (!a || e.ctrlKey || e.metaKey || e.shiftKey || e.altKey || (e.button || 0) !== 0) return;
  const link = typeof HosChatLinks !== 'undefined' ? HosChatLinks.parse(a.href) : null;
  if (!link || link.origin !== location.origin) return;
  e.preventDefault();
  followChatLink(link);
}, true);

/**
 * Copy channel `id`'s address on this server, https://<this server>/chat#<id> (the page's own
 * address is the server's), and say what was copied. On a server with no public address
 * (localhost, a home network) it says the link opens only on this computer or its network.
 */
async function copyChannelLink(id) {
  if (typeof HosChatLinks === 'undefined' || !id) return;
  const url = HosChatLinks.link(location.origin, id);
  try {
    await navigator.clipboard.writeText(url);
  } catch (e) {
    window.prompt(window.i18n ? i18n.t('chat.copy_link_prompt') : '', url);
    return;
  }
  const key = HosChatLinks.isPublicHost(location.host) ? 'chat.copy_link_done' : 'chat.copy_link_done_private';
  addNotice(window.i18n ? i18n.t(key, { link: url }) : url, 'green', 8);
}

// ── Reading a channel (chat access levels, 2026-11-02, docs/design/chat-access.md) ──
// A channel that is not open to Anyone is served only to a member's signed request: POST with the
// Dilithium3 signature over HosChatAccess.readPurpose(what, channel) and the time, in the body (a
// key and a signature are about 10 KB, too long for an address). Without a key, or before the
// signing key is ready, it asks as a visitor would, with GET, answered for an Anyone channel only.
async function chatRead(what, channel, params) {
  const q = Object.assign({ channel: channel }, params || {});
  // A signed request (pq.js: hum/request/v2, the server's address, the purpose, the time), each at its own millisecond.
  const ts = (typeof pqRequestTimestamp === 'function') ? pqRequestTimestamp() : Date.now();
  const A = window.HosChatAccess;
  const sig = (myKey && A && typeof pqSignMyRequest === 'function') ? await pqSignMyRequest(A.readPurpose(what, channel), ts) : null;
  if (sig) {
    return fetch('/api/' + what, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(Object.assign({ key: myKey, timestamp: ts, sig: sig }, q)),
    });
  }
  const qs = Object.keys(q).map((k) => encodeURIComponent(k) + '=' + encodeURIComponent(q[k])).join('&');
  return fetch('/api/' + what + '?' + qs);
}

/** The rank of `key` on this server, from what the member list says of them (chat-access.js). */
function chatRankOf(key) {
  const A = window.HosChatAccess;
  if (!A) return 0;
  if (String(key || '').startsWith('bot_')) return A.RANKS.admin; // the server's own bots
  const p = (typeof peerData !== 'undefined' && peerData) ? peerData[key] : null;
  return p ? A.rankForMember(p.role || '', 0) : A.RANKS.member;
}

/** Whether `key`'s links and picture and file addresses show as such here: verified and up, or not a channel. */
function posterShowsLinks(key) {
  const A = window.HosChatAccess;
  if (!A || !roomViewOpen() || isScratchPad()) return true;
  return A.showsLinks(chatRankOf(key));
}

/** The icon of a channel's read level (chat-access.md 6.1): the desktop app paints the same three. */
const CHAT_LEVEL_ICONS = { anyone: 'globe', members: 'users', verified: 'check' };

/** A channel's level badge: its words, its icon's name and its level, for the list and the line above the box. */
function chatLevelBadge(ch) {
  const A = window.HosChatAccess;
  const read = A ? A.readLevel(ch && ch.read_level) : 'members';
  const post = A ? A.normalizedPost(read, ch && ch.post_level) : 'members';
  const word = { anyone: 'chat.level_anyone', members: 'chat.level_members', verified: 'chat.level_verified', mods: 'chat.level_mods' };
  const tip = window.i18n ? i18n.t('chat.badge_hint', { read: i18n.t(word[read]), post: i18n.t(word[post]) }) : '';
  return { tip, icon: CHAT_LEVEL_ICONS[read], read };
}

/** The badge as markup for a list built as a string (chat-ui.js): every word escaped. */
function chatLevelBadgeHtml(ch) {
  const b = chatLevelBadge(ch);
  const svg = typeof hosIcon === 'function' ? hosIcon(b.icon, 11) : '';
  return '<span class="ch-badge ch-level" data-level="' + esc(b.read) + '" role="img" aria-label="' + esc(b.tip) + '" data-tip-desc="' + esc(b.tip) + '">' + svg + '</span>';
}

/**
 * The line above the box you type in: who can read this channel, then why I cannot post here or,
 * below verified, the one-link rule with the Verified glossary card. Empty for a direct message, a
 * group or the scratch pad, which nobody else reads. The desktop app draws the same
 * (src/gui/pages/chat/access.rs).
 */
function renderAudienceLine() {
  const el = document.getElementById('chat-audience');
  const A = window.HosChatAccess;
  if (!el || !A || !window.i18n) return; // the words come by key (shell.js loads i18n.js)
  const ch = !roomViewOpen() || isScratchPad() ? null : channelList.find(c => c.id === activeChannel);
  if (!ch) { el.textContent = ''; el.hidden = true; return; }
  const keys = A.audienceKeys(ch.read_level, ch.post_level, chatRankOf(myKey));
  el.textContent = '';
  // The channel's level badge first, with its hint (6.1).
  const b = chatLevelBadge(ch);
  const badge = document.createElement('span');
  badge.className = 'ch-badge ch-level';
  badge.setAttribute('data-level', b.read);
  badge.setAttribute('role', 'img');
  badge.setAttribute('aria-label', b.tip);
  badge.setAttribute('data-tip-desc', b.tip);
  const svg = typeof hosIcon === 'function' ? hosIcon(b.icon, 12) : '';
  if (svg) badge.innerHTML = svg;
  el.appendChild(badge);
  el.appendChild(document.createTextNode(' '));
  const reads = document.createElement('span');
  reads.textContent = i18n.t(keys.reads);
  el.appendChild(reads);
  if (keys.more) {
    const more = document.createElement('span');
    i18n.fill(more, keys.more);
    el.appendChild(document.createTextNode(' '));
    el.appendChild(more);
  }
  el.hidden = false;
}

/**
 * A linked server's copy as a line (`federated_chat`): under its server's key, the server's name as
 * a badge before the poster's. One drawing for the live case and a room's history
 * (chat-room-history.js roomDrawLine), so the two cannot drift apart again (BUG-590).
 */
function drawFederatedLine(msg, isHistory) {
  const badgeHtml = `<span class="fed-badge" title="${esc(i18n.t('chat.message.from_server_hint', { server: msg.server_name }))}">[${esc(msg.server_name)}]</span> `;
  addChatMessage(badgeHtml + esc(msg.from_name), msg.content, msg.timestamp, 'fed:' + msg.server_id, isHistory, !!msg.signature, null, null, true);
}

/**
 * A room line's key in seenTimestamps: who wrote it and when (the `chat` case's key), and
 * for a linked server's copy (`federated_chat`, which has no `from`) its server and when, as
 * the live `federated_chat` case keys it, so the same copy coming live is not drawn twice.
 */
function roomRowKey(msg) {
  if (msg.type === 'federated_chat') return 'fed:' + msg.server_id + ':' + msg.timestamp;
  return msg.from + ':' + msg.timestamp;
}

/**
 * Draw one line of a room's history (loadHistory, roomPutOlder, takeRoomPage) as the live case of
 * its kind draws it: a line posted here under its poster, a linked server's copy under its server
 * with the server's name beside the poster's (drawFederatedLine, above). Until 2026-12-20 a copy
 * in the history was drawn as a line posted here with no sender (BUG-590).
 */
function roomDrawLine(msg) {
  if (msg.type === 'federated_chat') {
    drawFederatedLine(msg, true);
    return;
  }
  addChatMessage(
    resolveSenderName(msg.from_name, msg.from), msg.content, msg.timestamp, msg.from,
    true, false, msg.reply_to || null, msg.thread_count || null, false, msg.message_id || null
  );
}

/**
 * A room's three reads, as opening it makes them: its pins, its newest lines, then their reactions
 * (switchChannel, the first room of a page, and a read again after a refusal: chat-room-history.js
 * roomOpenFailed).
 */
function loadRoomReads(channelId) {
  // Both live in chat-messages.js, which a page or test may leave out (as the history module is).
  if (typeof loadPinsForChannel === 'function') loadPinsForChannel(channelId);
  return loadHistory().then(() => {
    if (typeof loadReactionsForChannel === 'function') return loadReactionsForChannel(channelId);
  });
}

// ── History ──
async function loadHistory() {
  // Ensure channel context tint on initial load (switchChannel sets this too, but
  // loadHistory can be called directly before any channel switch).
  const _mc = document.getElementById('messages');
  if (_mc && !_mc.dataset.ctx) { _mc.dataset.ctx = 'channel'; }
  // A room the protected setup hides is never loaded, including the one saved
  // from last time before the server's list says what it is (10h,
  // chat-protected.js, which moves to a listed room when the list arrives).
  if (typeof protectedChannelHidden === 'function' && protectedChannelHidden(activeChannel)) return;
  // The scratch pad is kept in this browser; the server is never asked for it.
  if (isScratchPad()) return;
  const channel = activeChannel;
  // This read's ticket (chat-room-history.js, OPENING A ROOM): only the latest read of the room
  // shown draws its answer (BUG-590).
  const ticket = typeof roomOpenBegin === 'function' ? roomOpenBegin(channel) : null;
  let resp = null;
  let data = null;
  try {
    resp = await chatRead('messages', channel, { limit: 100 });
    // A refusal may not be JSON at all (the relay's 429 is a sentence): read as no answer.
    data = await resp.json().catch(() => null);
  } catch (e) {
    console.warn('Failed to load history:', e);
  }
  // Another room opened while this read was on its way, or this one again: not for what is shown.
  if (ticket && !roomOpenCurrent(ticket)) return;
  // A refused or broken answer is said at the top of the list, never an empty room without a word.
  if (!resp || !resp.ok || !data || !Array.isArray(data.messages)) {
    if (ticket) roomOpenFailed(ticket, resp, data);
    return;
  }
  try {
    if (data.messages.length > 0) {
      // "New messages" divider: show where user left off last time.
      const lastSeen = parseInt(localStorage.getItem('humanity_last_seen') || '0');
      let newMsgDividerShown = false;

      let lastDate = '';
      for (const msg of data.messages) {
        const msgDate = new Date(msg.timestamp).toLocaleDateString();
        if (msgDate !== lastDate) {
          addDateSeparator(msgDate);
          lastDate = msgDate;
        }

        // Insert "New messages" divider before first unseen message.
        if (!newMsgDividerShown && lastSeen > 0 && msg.timestamp > lastSeen && msg.from !== myKey) {
          const divider = document.createElement('div');
          divider.className = 'new-messages-divider';
          divider.textContent = i18n.t('chat.message.new_divider');
          document.getElementById('messages').appendChild(divider);
          newMsgDividerShown = true;
        }

        const key = roomRowKey(msg);
        // Each line once: one that came live while this read was on its way is shown already.
        if (seenTimestamps.has(key)) continue;
        seenTimestamps.add(key);
        // Full-PQ: the relay is the authoritative chat verifier, it
        // checks the Dilithium3 `pq_signature` server-side before it
        // stores/replays history (Inc3). The dead Ed25519 client-verify
        // path was removed; no per-message client crypto on the hot path.
        // A linked server's copy is drawn as its live copy is (chat-room-history.js roomDrawLine).
        roomDrawLine(msg);
      }

      // Update last-seen to the newest message timestamp.
      const newest = data.messages[data.messages.length - 1];
      if (newest) localStorage.setItem('humanity_last_seen', String(newest.timestamp));
    }
  } catch (e) {
    console.warn('Failed to draw history:', e);
  }
  // Reading the room back to its first post (BUG-552, chat-room-history.js): what lies before this
  // page, and the top of the list that says a page is coming, failed, or the start. After the lines,
  // so nothing about the top can keep them from being drawn (BUG-590: before the page's words had
  // loaded, the top's words threw here and a room whose history fits one read stayed empty).
  try {
    if (typeof roomReachStart === 'function') roomReachStart(channel, data);
  } catch (e) {
    console.warn('Failed to draw the top of the history:', e);
  }
  try {
    if (data.messages.length > 0) {
      // Scroll: if there's a "New messages" divider, scroll to it; otherwise scroll to bottom.
      const messagesDiv = document.getElementById('messages');
      const newDivider = messagesDiv.querySelector('.new-messages-divider');
      if (newDivider) {
        newDivider.scrollIntoView({ behavior: 'instant', block: 'center' });
      } else {
        messagesDiv.scrollTop = messagesDiv.scrollHeight;
      }
    } else {
      // No history, ensure we're at bottom for new messages.
      document.getElementById('messages').scrollTop = document.getElementById('messages').scrollHeight;
    }
    // A list too short to scroll reads the page before at once (chat-room-history.js).
    if (typeof roomFillScreen === 'function') roomFillScreen();
  } catch (e) {
    console.warn('Failed to load history:', e);
  }
}

// ── WebSocket ──
// `opts.signUpAgain` rides this one socket's identify only (connect() after Enter under the
// erase note, BUG-135). scheduleReconnect calls this with no options, so a reconnect never
// carries it.
function openSocket(opts) {
  if (ws && (ws.readyState === WebSocket.OPEN || ws.readyState === WebSocket.CONNECTING)) {
    return;
  }
  const signUpAgain = !!(opts && opts.signUpAgain);

  // Fresh socket: re-arm the one-time DM mailbox fetch (sealed-sender), and
  // hold the pass sweep until that fetch is read (10n N7).
  dmFetchSent = false;
  if (typeof profileSocketOpened === 'function') profileSocketOpened(); // chat-profile.js
  dmMailboxUnread = true;
  dmFetchRef = null;
  // The relay ends each socket's upload token with the socket (src/relay/features.rs): this
  // socket's own comes with its first peer_list.
  myUploadToken = '';

  const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
  ws = new WebSocket(`${proto}//${location.host}/ws`);
  // My own copy of a message (and every other `dm_put` to my own mailbox but
  // the notes that pair with nothing) leaves a random 20 s to 2 min later, so
  // it never lands beside the recipient's copy on the server (BUG-259,
  // shared/self-mail.js). Copies still waiting go out on this socket.
  if (typeof hosSelfMail !== 'undefined') hosSelfMail.attach(ws, () => myKey);

  ws.onopen = () => {
    // The backoff starts again only once the server has signed this socket in (peer_list below),
    // never on a socket that merely opened: a server failing every sign-in (a database fault) was
    // redialled about every second (2026-11-29, the sixth review).
    clearTimeout(reconnectTimer);

    // Full-PQ: `public_key` IS the Dilithium3 hex (promoted to chat identity
    // by attachPqIdentity()). `myKey` already points at it. There is no
    // Ed25519-as-identity and no ECDH key on the wire anymore.
    const identifyMsg = {
      type: 'identify',
      public_key: myKey,
      display_name: myName,
    };
    // Full-PQ DM: send my key card (2026-10-22): my Kyber768 (ML-KEM-768)
    // key, deterministic from the BIP39 seed (identical on web and native),
    // signed by my Dilithium3 identity, so anyone can check the key they
    // seal to is mine (crypto.js attachPqIdentity signs it).
    if (myKeyCard) {
      identifyMsg.key_card = myKeyCard;
    }
    if (pendingLinkCode) {
      identifyMsg.link_code = pendingLinkCode;
      pendingLinkCode = null;
    }
    if (pendingInviteCode) {
      identifyMsg.invite_code = pendingInviteCode;
      pendingInviteCode = null;
    }
    if (signUpAgain) {
      identifyMsg.sign_up_again = true;
    }
    ws.send(JSON.stringify(identifyMsg));

    // Connected is said, and the box opened, only when the server signs this socket in (its
    // first peer_list, below): until then it drops everything but the sign-in (BUG-446).
  };

  ws.onmessage = (event) => {
    try {
      const msg = JSON.parse(event.data);
      handleMessage(msg);
    } catch (e) {
      console.error('Message handler error:', e, event.data?.slice?.(0, 200));
    }
  };

  ws.onclose = () => {
    setStatus(STATUS_DOT_OFF, i18n.t('chat.disconnected'));
    myUploadToken = ''; // ended with this socket on the server
    // Once signed in, the box stays open while the connection is gone: what is written waits in
    // the outbox and goes when it returns (chat-outbox.js, 2026-11-30). What went without an
    // answer goes again on the next connection.
    if (window.hosOutbox) hosOutbox.socketGone();
    if (!identityConfirmed) {
      document.getElementById('msg-input').disabled = true;
      document.getElementById('send-btn').disabled = true;
    }
    scheduleReconnect();
  };

  ws.onerror = () => {
    // onclose will fire after this.
  };
}

function scheduleReconnect() {
  clearTimeout(reconnectTimer);
  setStatus(STATUS_DOT_WAIT, i18n.t('chat.status.reconnecting_in', { seconds: Math.round(reconnectDelay/1000) }));
  reconnectTimer = setTimeout(() => {
    setStatus(STATUS_DOT_WAIT, i18n.t('chat.status.reconnecting'));
    openSocket();
    reconnectDelay = Math.min(reconnectDelay * 1.5, MAX_RECONNECT_DELAY);
  }, reconnectDelay);
}

// ── Message Handling ──
// Sealed mail is handled one frame at a time, in the order it arrived (10n,
// 2026-10-10): the socket does not wait for one frame before handing over the
// next, and a choice note and the echo of the pass that carries it, or a block
// note and the follow it overrides, must apply in the order they were sent.
let dmQueue = Promise.resolve();
function dmInOrder(fn) {
  const next = dmQueue.then(fn, fn);
  dmQueue = next.catch(() => {});
  return next;
}

/** One sealed-sender envelope, live-delivered (`dm_new`). */
async function handleDmNew(msg) {
  // The wire carries NO sender: decrypt with our own key and trust only the
  // Dilithium-verified inner payload (crypto.js pqOpenDmEnvelope). Door mail (the
  // relay marked it "door":"org": an organisation note through a pass, 2026-12-09)
  // is the Organisations page's, never opened or shown here.
  const inner = msg.door === 'org' ? null : await pqOpenDmEnvelope(msg.content);
  // The read position moves on a live DM only once this connection's own
  // mailbox fetch is finished (10o O1): with a backlog over one page, a live
  // DM's id lies past rows not read yet (choice notes among them), and moving
  // to it would skip them. The DM itself is handled as usual; my fetch brings
  // its row again, and the store keeps it once.
  // And only to the very next number (BUG-466, 2026-12-08; the desktop's
  // net/mailbox_fetch.rs MailboxFetch::live): a socket that falls behind the
  // relay's broadcast channel skips the DMs it missed, so a number past the
  // next one means rows between never reached this page. The DM is handled as
  // usual and the mailbox is fetched again from the read position: its page
  // brings the skipped rows, draws them in place and moves the position past
  // them. A number not past the read position (a duplicate) moves nothing.
  if (window.hosDmStore && hosDmStore.ready && msg.id && !dmMailboxFetching()) {
    const hw = Number(hosDmStore.highWater) || 0;
    const id = Number(msg.id);
    if (id === hw + 1) hosDmStore.setHighWater(id);
    else if (id > hw + 1) sendDmFetch(hw);
  }
  if (!inner) return; // not ours / tampered / spoofed — never rendered
  // Block (step C, 2026-10-09): a note to myself from another of my devices is
  // acted on, never rendered; anything from someone I blocked (a message, a
  // follow notice, a pass, a contact request) is dropped here, before it is
  // stored or notified (chat-privacy.js).
  if (typeof blockScreenDm === 'function' && blockScreenDm(inner)) return;
  // Social control messages (follows removal 2026-08-24): act, never render.
  if (typeof ingestDmControl === 'function' && await ingestDmControl(inner)) return;
  // A contact request (step B, 2026-10-09): its pass checked, listed under Requests by the
  // member list's name for the signed sender (chat-privacy.js), never rendered.
  // A live DM (`true`): a newly listed request may notify (notifications rung 2).
  if (typeof ingestContactRequest === 'function' && await ingestContactRequest(inner, true)) return;
  // A report about a group I created (10j): checked against my copy of the group and kept
  // under Reports about your groups (chat-reports.js), never rendered. Before the reach screen,
  // because a group's members need not be my friends.
  if (typeof ingestGroupReport === 'function' && await ingestGroupReport(inner)) return;
  // From someone my "who can reach me" settings refuse: a request, name only, its text dropped.
  if (typeof reachScreenDm === 'function' && reachScreenDm(inner, true)) return;
  const isNew = (window.hosDmStore && hosDmStore.ready) ? await hosDmStore.insert(inner) : true;
  if (!isNew) return; // duplicate (echo of our own send, refetch, replay)
  const isFromMe = inner.from === myKey;
  const peer = isFromMe ? inner.to : inner.from;
  const peerName = peerData[peer]?.display_name || shortKey(peer);
  // Encrypted-attachment markers show a friendly label in the sidebar
  // and notification, but render as a decrypt card in the thread.
  const previewText = (typeof dmSafePreview === 'function') ? dmSafePreview(inner.text) : inner.text;
  upsertDmConversation(peer, peerName, previewText, inner.ts, !isFromMe);
  if (activeDmPartner === peer) {
    addDmMessage(isFromMe ? myName : peerName, inner.text, inner.ts, inner.from, inner.to, true);
    if (window.hosDmStore && hosDmStore.ready) hosDmStore.markRead(peer, inner.ts);
  }
  if (!isFromMe) {
    // A friend (we follow each other) is what the friends' quiet-hours exception lets through.
    const fromFriend = !!(window.hosDmStore && hosDmStore.ready && hosDmStore.isFriendPeer(peer));
    notifyNewMessage(peerName, previewText, true, { conversation: 'dm:' + peer, from_friend: fromFriend });
  }
}

/**
 * Ask for my mailbox from after `afterId`, with a fresh random ref (10o O1):
 * the relay echoes it on the page it sends back, and only that page is this
 * connection's. Returns the ref, or null when the socket is not open.
 */
function sendDmFetch(afterId) {
  if (!ws || ws.readyState !== WebSocket.OPEN) return null;
  const bytes = crypto.getRandomValues(new Uint8Array(12));
  dmFetchRef = 'fetch-' + Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
  dmFetchAfterId = Number(afterId) || 0;
  ws.send(JSON.stringify({ type: 'dm_fetch', after_id: dmFetchAfterId, ref: dmFetchRef }));
  return dmFetchRef;
}

/**
 * Is this connection's own mailbox fetch unfinished: asked for and its last
 * page not read yet, or (on a new socket) not asked for yet (10o O1)?
 */
function dmMailboxFetching() {
  return dmMailboxUnread || dmFetchRef !== null;
}

/**
 * `resync` (BUG-466): this socket fell behind the relay's broadcast channel and the relay skipped
 * what it missed (relay.rs recv_skipping_lag): a live DM (the last one too, which no later DM
 * would reveal), a page of this connection's fetch, or a put's answer. As the desktop does
 * (engine/mailbox.rs `on_resync`): the mailbox is fetched again from the read position, once this
 * connection has asked for it (it does on its own until then), and every send still waiting for
 * an answer counts as unanswered now. A DM I wrote goes again when that fetch is read, as after a
 * closed socket (chat-outbox.js; the recipient keeps it once), and a friendship pass is settled as
 * unanswered, as 30 seconds of silence would (chat-social.js).
 */
function dmResync() {
  if (window.hosOutbox) hosOutbox.socketGone();
  if (typeof friendPassesUnanswered === 'function') friendPassesUnanswered();
  if (dmFetchSent && window.hosDmStore && hosDmStore.ready) sendDmFetch(Number(hosDmStore.highWater) || 0);
}

/**
 * A page of our sealed mailbox (`dm_batch`, the reply to dm_fetch): decrypt and
 * verify each envelope into the local store, in mailbox order; page until done.
 * The last page means the mailbox was read and applied on this connection, so
 * the friendship-pass sweep may run now (10n N7, chat-social.js).
 *
 * Only a page carrying this connection's own fetch ref counts (10o O1): every
 * device signed in as me receives every page, and a page another device asked
 * for is ignored entirely (nothing ingested, the read position unmoved, the
 * mailbox not counted as read), since my own fetch brings the same rows. The
 * next page is asked for from the last id of my own page, never from a read
 * position something else moved.
 */
async function handleDmBatch(msg) {
  if (!dmFetchRef || typeof msg.ref !== 'string' || msg.ref !== dmFetchRef) return;
  const myRef = dmFetchRef;
  const items = msg.messages || [];
  let lastId = 0;
  let ingested = 0;
  for (const item of items) {
    if (item.id > lastId) lastId = item.id;
    if (!item.content || item.door === 'org') continue; // door mail: the Organisations page's
    const inner = await pqOpenDmEnvelope(item.content);
    if (!inner) continue; // undecryptable/spoofed — skip, high-water still advances
    if (typeof blockScreenDm === 'function' && blockScreenDm(inner)) continue;
    if (typeof ingestDmControl === 'function' && await ingestDmControl(inner)) continue;
    if (typeof ingestContactRequest === 'function' && await ingestContactRequest(inner)) continue;
    if (typeof ingestGroupReport === 'function' && await ingestGroupReport(inner)) continue;
    if (typeof reachScreenDm === 'function' && reachScreenDm(inner)) continue;
    if (window.hosDmStore && hosDmStore.ready) {
      if (await hosDmStore.insert(inner)) ingested++;
    }
  }
  if (window.hosDmStore && hosDmStore.ready) {
    hosDmStore.setHighWater(lastId);
    if (typeof loadDmListFromStore === 'function') loadDmListFromStore();
    // Refresh the open conversation so fetched history appears in place.
    if (activeDmPartner && typeof renderDmConversationFromStore === 'function') {
      renderDmConversationFromStore(activeDmPartner);
    }
  }
  if (ingested > 0) console.log(`DM batch: ${ingested} new message(s)`);
  // A new socket opened while this page was being read: its own fetch has
  // started over, and this page's fetch is no longer this connection's.
  if (dmFetchRef !== myRef) return;
  if (msg.done === false) {
    // The next page, from the last id of this one (10o O1). With the socket
    // gone, the next connection fetches again from the read position.
    if (!sendDmFetch(Math.max(lastId, dmFetchAfterId))) dmFetchRef = null;
    return;
  }
  // My own last page: the mailbox was read and applied on this connection.
  dmFetchRef = null;
  if (dmMailboxUnread) {
    dmMailboxUnread = false;
    if (typeof sweepFriendPasses === 'function') sweepFriendPasses();
  }
  // What was written while the connection was gone goes now, in order, once (chat-outbox.js).
  if (window.hosOutbox) hosOutbox.flush();
}

async function handleMessage(msg) {
  switch (msg.type) {
    case 'chat': {
      // Only show messages for the active channel.
      const msgChannel = msg.channel || HosChatAccess.MAIN_CHANNEL;
      if (msgChannel !== activeChannel) return;
      // While the room is being read again it waits, and comes after what the read brings, so a
      // line the relay skipped is never drawn below a later one (chat-room-history.js, BUG-466).
      if (typeof roomHoldLive === 'function' && roomHoldLive(msg)) return;
      const key = msg.from + ':' + msg.timestamp;
      if (seenTimestamps.has(key)) {
        // My own line coming back from the server: it was posted (2026-10-24).
        if (msg.from === myKey) markLineSent(msg.timestamp);
        return; // Deduplicate
      }
      seenTimestamps.add(key);
      // A DM or group open over the room: not drawn into it (the room is read again on return).
      if (!roomViewOpen()) break;
      // Full-PQ: the relay verifies the Dilithium3 `pq_signature`
      // server-side before broadcasting (Inc3), it is the chat trust
      // boundary. The dead Ed25519 client-verify path was removed.
      addChatMessage(resolveSenderName(msg.from_name, msg.from), msg.content, msg.timestamp, msg.from, false, false, msg.reply_to || null, msg.thread_count || null, false, msg.message_id || null);
      // If this message is a reply, update the parent's thread count badge in the DOM.
      if (msg.reply_to) {
        updateThreadBadge(msg.reply_to.from, msg.reply_to.timestamp);
      }
      break;
    }
    case 'chat_refused':
      // A line that waited, refused for the relay's pace: it goes again (chat-outbox.js).
      if (window.hosOutbox && hosOutbox.lineRefused(msg.timestamp, msg.reason)) break;
      // The server did not post one of my lines (relay ChatRefused, 2026-10-24).
      markLineNotSent(msg.timestamp, msg.reason, msg.limit);
      // A room's own limit (`channel_limit`, GitHub #85) is that room's, never mine everywhere.
      if (msg.reason === 'too_long' && msg.limit && !msg.channel_limit) setMyMaxChars(msg.limit);
      break;
    case 'my_limits':
      // My role's line limit, said on sign-in (2026-10-24): counted against and shown in red.
      setMyMaxChars(msg.max_chars);
      break;
    case 'federated_chat': {
      // Cross-server federated message, display with server badge.
      const fedChannel = msg.channel || HosChatAccess.MAIN_CHANNEL;
      if (fedChannel !== activeChannel || !roomViewOpen()) return;
      const fedKey = roomRowKey(msg);
      if (seenTimestamps.has(fedKey)) return;
      seenTimestamps.add(fedKey);
      drawFederatedLine(msg, false);
      break;
    }
    case 'federation_status': {
      // Update federation server connection states.
      if (msg.servers && typeof updateFederationStatus === 'function') {
        updateFederationStatus(msg.servers);
      }
      break;
    }
    case 'peer_joined':
      // Update peerData with new peer info, sidebar handles visibility. No DM
      // key comes from here any more: only their key card's time, so a newer
      // card is fetched and checked (chat-key-cards.js, 2026-10-22).
      peerData[msg.public_key] = { public_key: msg.public_key, display_name: msg.display_name, role: msg.role || '' };
      if (typeof hosKeyCards !== 'undefined') hosKeyCards.noteListed(msg.public_key, msg.key_card_at);
      updateStats();
      break;
    case 'key_cards':
      // Key cards I asked for: each checked before its key is sealed to (chat-key-cards.js).
      if (typeof hosKeyCards !== 'undefined') await hosKeyCards.onFrame(msg);
      break;
    case 'peer_left':
      if (peerData[msg.public_key]) {
        peerData[msg.public_key]._offline = true;
      }
      updateStats();
      break;
    case 'channel_list':
      // The server sends my own profile, when it has one, before this: by now it has been heard.
      if (typeof ownProfileSettled === 'function') ownProfileSettled();
      updateChannelList(msg.channels || []);
      // Only while a room is the view open: a direct message or a group keeps its own header and box
      // (the list comes again on every reconnect and every change an admin makes to a channel).
      if (roomViewOpen()) {
        updateChannelHeader();
        updateInputForChannel();
      }
      // A link the chat was opened with (/chat#fire-disciples) opens its channel now that the list
      // is here; one naming no channel says so, and the channel open here loads instead.
      if (pendingChannelLink) {
        if (!openChannelLink(false) && identityConfirmed) switchChannel(activeChannel);
      } else {
        syncChatAddress();
      }
      // Sealed-sender DMs: channel_list only arrives on a BOUND socket,
      // so this is the reliable moment to load the local history store
      // and fetch our server mailbox (once per connection).
      if (!dmFetchSent && myKey && window.hosDmStore) {
        dmFetchSent = true;
        hosDmStore.init(myKey, location.host).then((ok) => {
          // The key cards I pinned are loaded with the store: ask for the ones I lack.
          if (ok && typeof hosKeyCards !== 'undefined') hosKeyCards.onStoreReady();
          if (ok && typeof loadDmListFromStore === 'function') loadDmListFromStore();
          if (pendingDmFromLink) openDmFromLink();
          // Social badges come from the local store now (follows
          // removal 2026-08-24).
          if (ok && typeof syncSocialFromStore === 'function') syncSocialFromStore();
          // With a fresh ref (10o O1): only the pages carrying it are this connection's.
          sendDmFetch((ok && hosDmStore.highWater) || 0);
          // Friendship passes owed and withdrawals unconfirmed (chat-social.js
          // sweepFriendPasses) wait for that fetch's last page (10n N7,
          // handleDmBatch), so this device hears my notes before it sends.
          // The block list is loaded: hide what was drawn before it was, and send
          // any note to my other devices that could not go earlier (chat-privacy.js).
          if (ok && typeof onBlockListLoaded === 'function') onBlockListLoaded();
          // The scratch pad's notes are in the store (10n N8): draw them if it is open.
          if (ok && scratchPadOpen()) renderScratchPadNotes();
        });
      }
      break;
    case 'identify_challenge': {
      // Full-PQ Inc3b: relay issued a nonce after our Identify. Sign the
      // canonical preimage with our Dilithium3 secret and return it via
      // identify_response, only then does the relay bind the socket to
      // our claimed key. Closes HIGH-2 (identity spoofing).
      try {
        // The server's own did:hum. Passes are given once it is known, and a
        // changed one voids them (chat-social.js); since v3 (2026-11-21) no pass
        // names it: a pass names the address this page opened (crypto.js).
        window.hosServerDid = msg.server_did || null;
        const nonce = msg.nonce || '';
        if (!nonce || !myDilithiumSecret || typeof window.pqIdentifyResponse !== 'function') {
          console.error('identify_challenge: missing nonce or PQ identity not ready');
          break;
        }
        // Signed for the address THIS socket opened (pq.js pqIdentifyResponse: hum/identify/v2,
        // the audience, the nonce, the key), never one the server names: a server passing another
        // server's challenge through gets nothing that server takes (2026-11-21).
        const sock = ws;
        // Under heavy load the server may ask a newcomer for a short calculation first
        // (/shared/puzzle.js, docs/design/flood-defense.md): solved off the page, with a
        // notice and Cancel; known members are never asked.
        const answerP = (msg.puzzle && window.HosPuzzle) ? window.HosPuzzle.forChallenge(msg) : Promise.resolve(undefined);
        Promise.all([Promise.resolve(window.pqIdentifyResponse(myDilithiumSecret, myKey, sock && sock.url, nonce)), answerP])
          .then(([resp, answer]) => {
            if (answer === null) {
              // Cancel: leave this server for now, without reconnecting on our own.
              if (sock && sock === ws) { sock.onclose = null; sock.close(); ws = null; }
              setStatus(STATUS_DOT_OFF, i18n.t('puzzle.cancelled_web'));
              return;
            }
            if (!resp) {
              console.error('identify_challenge: not signed (not a relay\'s challenge, or no address)');
              return;
            }
            if (answer) resp.puzzle = answer;
            if (sock && sock === ws && sock.readyState === WebSocket.OPEN) {
              sock.send(JSON.stringify(resp));
            }
          })
          .catch(e => console.error('identify_challenge sign failed:', e && e.message));
      } catch (e) {
        console.error('identify_challenge handler error:', e && e.message);
      }
      break;
    }
    case 'peer_list':
      reconnectDelay = 1000; // signed in: the next drop starts the backoff again (see ws.onopen)
      // Auto-reload on server update: if server_version changed, unregister SW and refresh.
      if (msg.server_version) {
        if (!window._serverVersion) {
          window._serverVersion = msg.server_version;
        } else if (window._serverVersion !== msg.server_version) {
          console.log('Server updated, clearing SW cache and reloading…');
          // Persist voice room so we can auto-rejoin after the reload.
          if (window._currentRoomId) {
            sessionStorage.setItem('_rejoin_room', window._currentRoomId);
            console.log('Saved voice room for rejoin after reload:', window._currentRoomId);
          }
          if ('serviceWorker' in navigator) {
            navigator.serviceWorker.getRegistrations().then(regs => {
              regs.forEach(r => r.unregister());
              if ('caches' in window) caches.keys().then(ks => ks.forEach(k => caches.delete(k)));
              setTimeout(() => location.reload(), 200);
            }).catch(() => location.reload());
          } else {
            location.reload();
          }
          return;
        }
      }
      // Server sent peer_list = identity accepted!
      if (!identityConfirmed) {
        onIdentityConfirmed();
      }
      // The FIRST peer_list on each socket is the relay accepting THAT socket's
      // identify (later ones are broadcasts). A reconnect opens a new socket, so
      // this fires once per connection; modules holding a per-socket place on
      // the relay take it again here (voice, chat-voice-rooms.js, 2026-10-02).
      if (ws && !ws._identityAccepted) {
        ws._identityAccepted = true;
        if (window.hos && typeof hos.emit === 'function') hos.emit('socket-identified');
        // A new socket after a lost connection: what was said in the open room meanwhile is read
        // (chat-room-history.js, BUG-466). The first socket's room is loaded when it opens.
        if (roomSocketsBefore && typeof catchUpRoom === 'function') catchUpRoom();
        roomSocketsBefore = true;
      }
      // Always re-enable input and update status (handles reconnects too).
      setStatus(STATUS_DOT_ON, i18n.t('chat.connected'));
      document.getElementById('msg-input').disabled = false;
      document.getElementById('send-btn').disabled = false;
      document.getElementById('msg-input').focus();
      updateStats();
      updatePeerList(msg.peers);
      break;
    case 'full_user_list':
      memberList = msg.users || [];
      updateUserList(memberList);
      // A pass owed to a friend whose key card is pinned can go now.
      if (typeof sweepFriendPasses === 'function') sweepFriendPasses();
      break;
    case 'member_changes':
      // What changed in the member list since (relay: handlers/member_list.rs). The whole list is
      // made here and handed to every script that reads one.
      return handleMessage({ type: 'full_user_list', users: membersAfter(memberList, msg) });
    case 'cert_revoked':
      // The relay confirmed a friendship pass withdrawal (chat-social.js).
      if (typeof friendPassWithdrawn === 'function') friendPassWithdrawn(msg.serial);
      break;
    case 'dm_put_ok':
    case 'dm_put_refused':
      // A direct message I wrote: its sent mark, or "Not sent" and why (chat-outbox.js).
      if (window.hosOutbox && hosOutbox.answer(msg)) break;
      // The relay's answer to a put that gave a friendship pass (10l): only
      // dm_put_ok records it as given (chat-social.js settlePassPut).
      if (typeof friendPassPutAnswered === 'function') friendPassPutAnswered(msg);
      break;
    case 'typing': {
      // Someone I blocked is never shown typing (by key, step C).
      if (isBlockedKey(msg.from)) break;
      // Show "X is typing…" indicator, clear after 3 seconds.
      const typerName = resolveSenderName(msg.from_name, msg.from);
      showTypingIndicator(typerName);
      break;
    }
    case 'reaction': {
      applyReaction(msg.target_from, msg.target_timestamp, msg.emoji, msg.from, msg.from_name);
      break;
    }
    case 'reactions_sync': {
      if (msg.reactions && msg.reactions.length > 0) {
        for (const r of msg.reactions) {
          applyReactionSync(r.target_from, r.target_timestamp, r.emoji, r.reactor_key);
        }
      }
      break;
    }
    case 'delete': {
      // Remove the deleted message from the DOM. A message from a linked server is shown as
      // 'fed:' + its server's key (the federated_chat case), and the relay names that server's
      // key when the server the message came from deletes it (2026-10-22), so both are tried.
      ['', 'fed:'].forEach(prefix => {
        const msgs = document.querySelectorAll('.message[data-from="' + prefix + msg.from + '"][data-timestamp="' + msg.timestamp + '"]');
        msgs.forEach(m => m.remove());
      });
      break;
    }
    case 'message_deleted': {
      // Admin/mod deleted a message by database ID, find and remove by data-message-id.
      if (msg.message_id != null) {
        const el = document.querySelector('.message[data-message-id="' + msg.message_id + '"]');
        if (el) el.remove();
      }
      break;
    }
    case 'edit': {
      // Update the edited message in the DOM (one from a linked server is shown as 'fed:' + its
      // server's key, as in the delete case above).
      applyEditToDOM(msg.from, msg.timestamp, msg.new_content);
      applyEditToDOM('fed:' + msg.from, msg.timestamp, msg.new_content);
      break;
    }
    case 'pins_sync': {
      // Full pin list for a channel.
      if (msg.channel === activeChannel) {
        currentPins = msg.pins || [];
        renderPinBar();
      }
      break;
    }
    case 'pin_added': {
      if (msg.channel === activeChannel) {
        currentPins.push(msg.pin);
        renderPinBar();
      }
      break;
    }
    case 'pin_removed': {
      if (msg.channel === activeChannel) {
        // Remove by 1-based index.
        const idx = msg.index - 1;
        if (idx >= 0 && idx < currentPins.length) {
          currentPins.splice(idx, 1);
        }
        renderPinBar();
      }
      break;
    }
    case 'profile_data': {
      // Cache all profile fields and show the card if we were waiting for this user's profile.
      if (msg.name) {
        profileCache[msg.name.toLowerCase()] = {
          bio:        msg.bio        || '',
          socials:    msg.socials    || '{}',
          // The links they keep for friends (2026-11-29): only on my own copy and on the answer
          // to a request that carried their friendship pass; '{}' on any other copy.
          socials_for_friends: typeof msg.socials_for_friends === 'string' ? msg.socials_for_friends : '{}',
          avatar_url: msg.avatar_url || '',
          banner_url: msg.banner_url || '',
          pronouns:   msg.pronouns   || '',
          location:   msg.location   || '',
          website:    msg.website    || '',
          // Files in messages (2026-10-11): who they accept files from, for the attach step's
          // line in a DM to them (chat-messages.js acceptsFilesLine). '' when the server sent none.
          accepts_files: typeof msg.accepts_files === 'string' ? msg.accepts_files : '',
        };
        // If we have a pending view for this user, show it now.
        if (pendingProfileView && pendingProfileView.name.toLowerCase() === msg.name.toLowerCase()) {
          const c = profileCache[msg.name.toLowerCase()];
          showViewProfileCard(pendingProfileView.name, pendingProfileView.publicKey, c);
          pendingProfileView = null;
        }
        // My own profile. My own complete copy (on connect, and the echo of a save from any of
        // my devices) is taken into the stored profile while no change of mine waits here
        // (chat-profile.js adoptOwnProfile, BUG-195; it used to fill only an empty store, and
        // every connect pushed the store back over a newer change made elsewhere).
        if (HosNames.same(msg.name, myName)) {
          if (typeof adoptOwnProfile === 'function') adoptOwnProfile(msg);
          // "Accept files from" (Files in messages): sent if a choice here is waiting, taken if
          // another device chose (chat-profile.js).
          if (typeof ownProfileArrived === 'function') ownProfileArrived(msg);
        }
      }
      break;
    }
    case 'dm_new':
      await dmInOrder(() => handleDmNew(msg));
      break;
    case 'dm_batch':
      await dmInOrder(() => handleDmBatch(msg));
      break;
    case 'resync':
      // The relay skipped frames this socket fell behind on (BUG-466): the mailbox, in order with
      // the mail, and the open room, its lines, reactions, edits and pins (chat-room-history.js;
      // not in the mail's queue, which its read would hold up).
      if (typeof catchUpRoom === 'function') catchUpRoom();
      await dmInOrder(() => dmResync());
      break;
    // (account_export_data removed 2026-09-06: the export is an authenticated
    // HTTP download now, built in chat-privacy.js. See the note there.)
    case 'notification_prefs_data':
      // The person's synced switches as the server holds them: the answer to our ask once this
      // socket was accepted, and to a change from any of their devices (chat-notify.js).
      if (window.HosChatNotify) HosChatNotify.prefsData(msg);
      break;
    case 'task_notice':
      // A task given to me, or one of mine changed (notifications rung 3): THE rule decides.
      if (window.HosChatNotify) HosChatNotify.onTaskNotice(msg, typeof windowFocused === 'undefined' ? !document.hidden : windowFocused, ('Notification' in window) && Notification.permission === 'granted');
      break;
    case 'dm_purged': {
      // Confirmation of our own server-mailbox scrub.
      const n = Number(msg.count) || 0;
      if (typeof addSystemMessage === 'function') {
        addSystemMessage(i18n.tn('chat.mailbox_cleared', n));
      }
      break;
    }
    case 'link_previews': {
      // Render link previews under the matching message.
      if (msg.channel !== activeChannel) break;
      const msgEl = document.querySelector(`.message[data-from="${msg.from}"][data-timestamp="${msg.timestamp}"]`);
      if (msgEl && msg.previews && msg.previews.length > 0) {
        const bodyEl = msgEl.querySelector('.body');
        if (bodyEl) {
          for (const p of msg.previews.slice(0, 3)) {
            // The protected setup shows no picture from someone who is not a friend (10h).
            const shownPreview = typeof protectedPreviewFor === 'function' ? protectedPreviewFor(p, msg.from) : p;
            bodyEl.after(buildLinkPreviewCard(shownPreview));
          }
        }
      }
      break;
    }
    case 'device_list':
      // Kept for the words under Unfollow and Block (/shared/other-devices.js, BUG-437).
      window.hosOwnDevices = Array.isArray(msg.devices) ? msg.devices : [];
      renderDeviceList(msg.devices);
      break;
    case 'system':
      // The relay's flood defense refused this connection (src/relay/flood.rs): respect what
      // it says instead of the usual 1.5x ramp, which starting at 1s would only refuse again.
      // "No room for newcomers": a few minutes. Only a newcomer hears it (since 2026-11-28 a
      // known member is let into the proving pool and signs in, with a puzzle at worst, and a
      // mark on its address never refuses it), so waiting long costs no member anything.
      // "Full right now" (every place is a signed-in person's, or the server keeps no room for
      // members): a minute. Too many sign-ins for this account, or the owner's own door at its
      // cap (the only socket "Too many connections are opening" is still said to): a little
      // while. The onclose that follows this message uses the new delay.
      if (msg.message && msg.message.includes('no room for newcomers')) {
        reconnectDelay = 180000;
      } else if (msg.message && msg.message.startsWith('This server is full right now')) {
        reconnectDelay = Math.max(reconnectDelay, 60000);
      } else if (msg.message && (msg.message.startsWith('Too many connections are opening')
          || msg.message.startsWith('Too many sign-ins for this account'))) {
        reconnectDelay = Math.max(reconnectDelay, 30000);
      }
      // Handle sync data responses (encoded as system messages with prefix).
      if (msg.message && msg.message.startsWith('__sync_data__:')) {
        const payload = msg.message.slice('__sync_data__:'.length);
        handleSyncData(payload);
        break;
      }
      if (msg.message === 'sync_ack') break; // Silent ack
      // Game-engine traffic (ambient NPC chatter, quest events, world ticks)
      // is broadcast as system-prefixed messages so AI agents subscribed to
      // game state can listen. They must NOT pollute regular chat channels.
      // Forward to any registered game listener and skip rendering.
      // (Bug fix 2026-05-03.)
      if (msg.message && msg.message.startsWith('__game__:')) {
        try {
          const game = JSON.parse(msg.message.slice('__game__:'.length));
          // Game-admin replies ride here too (the relay rewrites its private
          // reply to a system message). game_banned_list = the current bans,
          // game_admin_error = a refusal/error to surface to the admin.
          switch (game.type) {
            case 'game_banned_list':
              // users: [{public_key, character_id, reason, banned_by, banned_at}]
              window.gameBans = Array.isArray(game.users) ? game.users : [];
              if (typeof renderGameAdminList === 'function') renderGameAdminList();
              break;
            case 'game_time_sync':
              // The shared world's clock and how fast it runs (2026-10-04): the Game Admin
              // window's Shared world clock shows the speed.
              if (typeof game.time_scale === 'number') window.worldClockSpeed = game.time_scale;
              if (typeof renderGameAdminClock === 'function') renderGameAdminClock();
              break;
            case 'game_fleet_totals':
              // The fleet's totals for an admin (2026-10-04): every player's ledger summed, no names
              // (held back, `withheld`, while too few players have one).
              window.fleetTotals = game;
              if (typeof renderGameAdminFleet === 'function') renderGameAdminFleet();
              break;
            case 'game_fleet_ledger':
              // This player's own fleet ledger, for the read-only window (chat-fleet.js).
              window.fleetLedger = game;
              if (typeof renderFleetLedger === 'function') renderFleetLedger();
              break;
            case 'game_home':
              // Where I live on this server, or the homes I can choose (ship homes increment 6):
              // to me alone, for the Where you live window (chat-home.js).
              if (typeof renderWhereYouLive === 'function') renderWhereYouLive(game);
              break;
            case 'game_admin_error':
            // A done-and-said from a game-admin action (releasing a plot): the same status line.
            case 'game_admin_notice':
              // The relay's words, marked as the server's (chat-game-admin.js; seventh review, H1 (c)).
              if (typeof showGameAdminError === 'function') showGameAdminError(game.message);
              else console.warn(game.type + ':', game.message);
              break;
            default:
              break;
          }
          // Keep the co-presence hook intact (native/web 3D listeners).
          if (typeof window.onGameMessage === 'function') window.onGameMessage(game);
        } catch (e) { console.warn('Bad __game__ payload', e); }
        break;
      }
      // Skill endorsement counts response.
      if (msg.message && msg.message.startsWith('__skill_endorsements__:')) {
        try {
          const d = JSON.parse(msg.message.slice('__skill_endorsements__:'.length));
          if (typeof window.onSkillEndorsementsReceived === 'function') window.onSkillEndorsementsReceived(d);
        } catch (e) { console.warn('Bad skill_endorsements', e); }
        break;
      }
      // Skill verification request, another peer wants to endorse our skill.
      if (msg.message && msg.message.startsWith('__skill_verify_req__:')) {
        try {
          const d = JSON.parse(msg.message.slice('__skill_verify_req__:'.length));
          handleSkillVerifyRequest(d);
        } catch (e) { console.warn('Bad skill_verify_req', e); }
        break;
      }
      // Skill verification response, our endorsement request was approved.
      if (msg.message && msg.message.startsWith('__skill_verify_resp__:')) {
        try {
          const d = JSON.parse(msg.message.slice('__skill_verify_resp__:'.length));
          handleSkillVerifyResponse(d);
        } catch (e) { console.warn('Bad skill_verify_resp', e); }
        break;
      }
      const handledAdminFeedback = handleChannelAdminFeedback(msg.message);
      // Don't leak a server system notice into an open P2P group / DM view: it
      // would render there and then vanish on the next group refresh (which
      // rebuilds strictly from the group's signed log), the confusing
      // "deploy-bot post appeared in the group then disappeared" the operator
      // hit on native. These notices are server-context, not for a private
      // conversation; the deploy bot also posts to #announcements as a normal
      // chat message, which is preserved + shown there.
      const inPrivateView = !!window.activeP2pGroup || !!window.activeOrgChat
        || (typeof activeDmPartner !== 'undefined' && !!activeDmPartner);
      // The server's own words, drawn marked as the server's, never in the app's own voice (the
      // owner branch's sixth review, H1 (d): a relay wrote "Your fingerprint is <another key's>"
      // into the chat as a system line). Its private lines arrive here too.
      if (!handledAdminFeedback && !inPrivateView) addServerMessage(msg.message);
      break;
    case 'thread_response': {
      // Server sent back the messages in a thread. Pass to chat-messages.js renderer.
      if (typeof renderThreadMessages === 'function') {
        renderThreadMessages(msg.messages || []);
      }
      break;
    }
    case 'my_name':
      takeMyName(msg); // who I am here, at sign-in and after a change (chat-my-name.js)
      break;
    case 'retry_later':
      // A fault that passes on the server (a database error while checking the name, 2026-11-29):
      // the server's words as a notice; the socket closes and redials with the usual backoff, the
      // name kept.
      addNotice(String(msg.message || ''), 'yellow', 15);
      break;
    case 'name_held': {
      // The name cannot be used just now (an admin released it from this identity for a day, or this
      // device lost it while signing in): the server's words on the sign-in screen, the saved name
      // kept, and nothing redials by itself, so the person chooses (2026-11-29, the fifth critic's
      // review; name_taken below forgets the name).
      clearTimeout(reconnectTimer);
      reconnectDelay = 1000;
      document.getElementById('login-screen').style.display = 'flex';
      document.getElementById('chat-screen').style.display = 'none';
      const heldEl = document.getElementById('login-error');
      heldEl.textContent = msg.message;
      heldEl.style.display = 'block';
      document.getElementById('crypto-status').textContent = '';
      identityConfirmed = false;
      endCallBeforeLeaving();
      if (ws) { ws.onclose = null; ws.close(); ws = null; }
      setStatus(STATUS_DOT_OFF, window.i18n ? i18n.t('chat.name_held_status') : '');
      break;
    }
    case 'name_taken': {
      // Stop reconnecting, this is a permanent error, not a transient disconnect.
      clearTimeout(reconnectTimer);
      reconnectDelay = 1000;
      // Clear the saved name so auto-login doesn't loop.
      localStorage.removeItem('humanity_name');
      // Show login screen with error.
      document.getElementById('login-screen').style.display = 'flex';
      document.getElementById('chat-screen').style.display = 'none';
      const errEl = document.getElementById('login-error');
      errEl.textContent = msg.message;
      errEl.style.display = 'block';
      document.getElementById('crypto-status').textContent = '';
      identityConfirmed = false;
      endCallBeforeLeaving();
      if (ws) { ws.onclose = null; ws.close(); ws = null; }
      setStatus(STATUS_DOT_OFF, i18n.t('chat.status.other_name'));
      break;
    }
    case 'server_settings_state':
      // Server-wide settings (v0.200.0). The web keeps what it shows: the shared world
      // clock's speed, for the Game Admin window (2026-10-04).
      if (msg.settings && typeof msg.settings.world_time_scale === 'number') {
        window.worldClockSpeed = msg.settings.world_time_scale;
        if (typeof renderGameAdminClock === 'function') renderGameAdminClock();
      }
      // And the fleet's supply mode (2026-10-04), for the window's Fleet supply section.
      if (msg.settings && typeof msg.settings.fleet_supply_mode === 'string') {
        window.fleetSupplyMode = msg.settings.fleet_supply_mode;
        if (typeof renderGameAdminFleet === 'function') renderGameAdminFleet();
      }
      // And the shared world's gameplay rules (2026-11-21), for the window's Gameplay rules section.
      if (msg.settings && msg.settings.gameplay_rules && typeof msg.settings.gameplay_rules.preset === 'string') {
        window.gameplayRules = msg.settings.gameplay_rules;
        if (typeof renderGameAdminRules === 'function') renderGameAdminRules();
      }
      break;
    case 'account_erased': {
      // BUG-135: this server erased our account (the receipt just before this said what
      // went). Leave it and never come back by ourselves: no reconnect timer, and no saved
      // name, so a reload does not sign in. Every client of this identity gets this, so a
      // second tab stops too. The login screen's Enter is the way back, and says first that
      // it signs up again, or, when part of the erase failed (`partial`), to erase again
      // (showErasedNote). Same steps as name_taken above. `by_admin` (10i): a server admin
      // erased it, and the note says so instead of the self-erase words (erasedKindOf,
      // /shared/admin-erase.js; the fallback below only covers that file failing to load).
      const erasedKind = typeof erasedKindOf === 'function'
        ? erasedKindOf(msg)
        : (msg.partial === true ? 'unfinished' : 'erased');
      clearTimeout(reconnectTimer);
      reconnectDelay = 1000;
      try {
        localStorage.removeItem('humanity_name');
        localStorage.setItem(ERASED_FLAG, erasedKind);
      } catch (e) {}
      identityConfirmed = false;
      // The erase emptied this identity's mailbox here, the marker holding its last number
      // included: read it from the beginning after a sign-up again (BUG-259's review,
      // chat-dm-store.js resetReadPosition), or the same day's new mail would sit below it.
      if (window.hosDmStore && typeof hosDmStore.resetReadPosition === 'function') hosDmStore.resetReadPosition();
      endCallBeforeLeaving();
      if (ws) { ws.onclose = null; ws.close(); ws = null; }
      setStatus(STATUS_DOT_OFF, erasedKind === 'unfinished' ? i18n.t('chat.status.erase_unfinished')
        : erasedKind === 'admin' ? i18n.t('chat.status.erased_by_admin') : i18n.t('chat.status.account_erased'));
      document.getElementById('login-screen').style.display = 'flex';
      document.getElementById('chat-screen').style.display = 'none';
      document.getElementById('login-error').style.display = 'none';
      document.getElementById('crypto-status').textContent = '';
      showErasedNote(erasedKind);
      break;
    }
    case 'admin_erase_done':
      // 10i: the receipt of an erase this admin asked for (chat-ui.js draws it).
      if (typeof showAdminEraseReceipt === 'function') showAdminEraseReceipt(msg);
      break;
  }
}

// ── A /claim typed in the chat (2026-11-20, the owner review's finding 6) ──
//
// The claim code from the server's own log makes its bearer the server's owner, so a line carrying
// it must never reach a person. A line whose first word, once zero-width and other format
// characters are removed and the line trimmed, starts with /claim (any case, followed by a space, a
// colon, the code right after, or nothing) is never a message (the second review, W5): a code of
// letters, digits and dashes alone goes to the server alone as {"type":"owner_claim","code","typed":true}
// (the relay answers in the chat too), whatever room, direct message or group is open; `/claim`
// alone opens Claim ownership (chat-owner.js); anything else shows the claim help. The twin of the
// desktop's net/owner.rs typed_claim. chat-ui.js's composer and its sendComposedContent,
// chat-groups-p2p.js's composer, and the edit path (chat-messages.js) each ask takeTypedClaim FIRST,
// before any routing, and so does this one. Tested by scripts/tests/claim-typed-web.test.js.

/** Zero-width and other format characters (Unicode Cf), which a pasted line can carry unseen. */
const CLAIM_INVISIBLE = /[\u00AD\u061C\u180E\u200B-\u200F\u202A-\u202E\u2060-\u2064\u2066-\u206F\uFEFF\uFFF9-\uFFFB]/g;

/** What a line starting with /claim is: { code } for a well-formed claim (the code may be empty),
 *  { help: true } for any other line starting with /claim, or null for every other line. */
function typedClaim(line) {
  const s = String(line == null ? '' : line).replace(CLAIM_INVISIBLE, '').trim();
  if (s.slice(0, 6).toLowerCase() !== '/claim') return null;
  const code = s.slice(6).replace(/^[\s:]+/, '').trim();
  return /^[A-Za-z0-9-]*$/.test(code) ? { code } : { help: true };
}

/** The code of a typed /claim line, or null for any other line (a malformed one included). */
function typedClaimCode(line) {
  const c = typedClaim(line);
  return c && !c.help ? c.code : null;
}

/** When `line` is a typed /claim: send it to the server alone (or open Claim ownership for a bare
 *  /claim) and answer true, so the caller sends nothing else. False for every other line. */
function takeTypedClaim(line) {
  const c = typedClaim(line);
  if (c === null) return false;
  if (c.help) {
    appLine('owner.claim_help');
    return true;
  }
  const code = c.code;
  if (!code && typeof window.openOwnerClaim === 'function') {
    window.openOwnerClaim();
    return true;
  }
  if (ws && ws.readyState === WebSocket.OPEN) ws.send(JSON.stringify({ type: 'owner_claim', code, typed: true }));
  else appLine('held.not_connected');
  return true;
}

async function sendMessage() {
  const input = document.getElementById('msg-input');
  let content = input.value.trim();
  if (!content) return;
  if (takeTypedClaim(content)) {
    input.value = '';
    input.style.height = 'auto';
    return;
  }

  // ── Scratch Pad: handle locally, never send to server ──
  if (isScratchPad()) {
    // Its notes are kept in the encrypted DM store (10n N8): while that is
    // still loading, the words stay in the composer.
    if (!content.startsWith('/') && !scratchPadReady()) {
      addSystemMessage(SCRATCH_PAD_LOADING);
      return;
    }
    input.value = '';
    input.style.height = 'auto';
    // Check for slash commands first.
    if (handleScratchCommand(content)) return;
    // Otherwise, store and display as a local message. A reply made here is
    // kept on the note as a quote (10m R10): only one made in the scratch pad
    // (replyRefForChannel), its words with no file marker; the reply bar
    // clears either way.
    const replyTo = replyTarget ? replyRefForChannel(replyTarget, SCRATCH_PAD_ID) : null;
    if (replyTarget) clearReplyTarget();
    scratchPadKeep(content, replyTo);
    input.focus();
    return;
  }

  // Not connected: the line waits while the page is open and goes when it returns (below).
  const offline = !ws || ws.readyState !== WebSocket.OPEN;
  if (offline && !window.hosOutbox) return;
  if (!identityConfirmed || !myKey || !myName || myName.toLowerCase() === 'anonymous') {
    addNotice(i18n.t('chat.composer_note.identity_starting'), 'yellow', 6);
    return;
  }

  // Enforce character limit (on user's own text, before adding quote), counted in characters as
  // the server counts them (an emoji is two JavaScript units and one character).
  const charLimit = getMaxMsgLength();
  const charCount = Array.from(content).length;
  if (charCount > charLimit) {
    addSystemMessage(i18n.t('chat.composer_note.too_long', { count: charCount, limit: charLimit }));
    return;
  }

  // Never my recovery phrase (step F, chat-warnings.js): a post, a reply or a
  // command for the server is stopped, and the text and the reply stay to edit.
  if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(content)) return;

  // A command goes to the server as itself, and is never a message (chat-my-name.js).
  if (await takeRoomCommand(content)) {
    input.value = '';
    input.style.height = 'auto';
    input.focus();
    return;
  }

  // Build reply_to reference if replying: only a reply made in this channel
  // (replyRefForChannel), never one made in a group or a DM.
  let replyRef = null;
  if (replyTarget) {
    replyRef = replyRefForChannel(replyTarget, activeChannel);
    clearReplyTarget();
  }

  const timestamp = Date.now();

  // Full-PQ: sign with Dilithium3 (the chat identity). The relay verifies
  // `pq_signature` over `content\ntimestamp` against `public_key` (which
  // IS the Dilithium key now). There is no Ed25519 chat signature anymore.
  const pqSig = await pqSignChatMessage(content, timestamp);

  const msg = {
    type: 'chat',
    from: myKey,
    from_name: myName,
    content: content,
    timestamp: timestamp,
    channel: activeChannel,
  };
  if (pqSig) {
    msg.pq_signature = pqSig;
  }
  if (replyRef) {
    msg.reply_to = replyRef;
  }

  const key = myKey + ':' + timestamp;
  seenTimestamps.add(key);
  if (offline || (window.hosOutbox && !hosOutbox.lineMayGoNow(Date.now()))) {
    // Written while the connection is gone, before it signed in, or behind lines that wait or
    // inside the relay's pace: it waits, "Waiting to send", and goes in turn (chat-outbox.js).
    addChatMessage(myName, content, timestamp, myKey, false, !!pqSig, replyRef, null);
    pendingLines.set(String(timestamp), content);
    hosOutbox.keepLine(activeChannel, timestamp, msg);
    hosOutbox.flush();
    input.value = '';
    input.style.height = 'auto';
    input.focus();
    return;
  }
  ws.send(JSON.stringify(msg));
  if (window.hosOutbox) hosOutbox.lineWentNow(Date.now());
  addChatMessage(myName, content, timestamp, myKey, false, !!pqSig, replyRef, null);
  markLineSending(timestamp, content);
  input.value = '';
  input.style.height = 'auto'; // Reset textarea height after sending.
  input.focus();
}

let channelAdminCmdInFlight = null;

function beginChannelAdminCmd(opLabel) {
  if (channelAdminCmdInFlight) {
    addNotice(i18n.t('chat.composer_note.channel_busy'), 'yellow', 6);
    return false;
  }
  const timeout = setTimeout(() => {
    if (channelAdminCmdInFlight) {
      addNotice(i18n.t('chat.composer_note.channel_timeout'), 'red', 8);
      channelAdminCmdInFlight = null;
    }
  }, 12000);
  channelAdminCmdInFlight = { opLabel, timeout };
  return true;
}

function resolveChannelAdminCmd(successText) {
  if (!channelAdminCmdInFlight) return;
  clearTimeout(channelAdminCmdInFlight.timeout);
  channelAdminCmdInFlight = null;
  if (successText) addNotice(successText, 'green', 6);
}

function failChannelAdminCmd(reasonText) {
  if (!channelAdminCmdInFlight) return;
  clearTimeout(channelAdminCmdInFlight.timeout);
  channelAdminCmdInFlight = null;
  if (reasonText) addNotice(reasonText, 'red', 10);
}

/**
 * The server's answer to a channel action this page asked for. Its words are the SERVER'S, whatever
 * they match (`#.+` takes any text the relay puts in a channel's name), so they are drawn marked
 * "From this server:" (`.server-line`), never in the app's voice (the owner branch's eighth review,
 * M3: "Channel #<a sentence> created." drew under the app's mark).
 */
function handleChannelAdminFeedback(message) {
  if (!message || !channelAdminCmdInFlight) return false;
  const m = String(message);
  const said = () => i18n.t('chat.from_server', { text: serverWords(m) });
  if (/^Channel #.+ created\.$/i.test(m) || /^Channel #.+ deleted\.$/i.test(m) || /^Channel #.+ renamed to #.+\.$/i.test(m)) {
    resolveChannelAdminCmd(null);
    addNotice(said(), 'green', 6, 'server-line');
    return true;
  }
  if (/(Only admins|Only admins and mods|Cannot delete|Cannot rename|not found|Invalid channel name|Unable to rename|Usage: \/channel-)/i.test(m)) {
    failChannelAdminCmd(null);
    addNotice(said(), 'red', 10, 'server-line');
    return true;
  }
  return false;
}

/**
 * A peer's request, relayed by the server, that I endorse their skill. Drawn in the chat as the
 * SERVER'S words (marked "From this server:", `.server-line`), with a note field, Endorse and Not
 * now: never a browser confirm() or prompt() holding the relay's text, which drew it in the
 * browser's own dialog (the owner branch's seventh review, H1 (c)). Endorse sends a
 * skill_verify_response back through the relay; Not now sends nothing.
 * @param {{from_key, from_name, skill_id, level}} d
 */
function handleSkillVerifyRequest(d) {
  const el = document.createElement('div');
  el.className = 'message system server-line skill-verify';
  const words = document.createElement('div');
  words.textContent = '• ' + i18n.t('chat.from_server', { text: serverWords(i18n.t('skill_verify.request', {
    name: String(d.from_name == null ? '' : d.from_name), skill: String(d.skill_id == null ? '' : d.skill_id), level: String(d.level == null ? '' : d.level),
  })) });
  el.appendChild(words);
  const note = document.createElement('input');
  note.type = 'text';
  note.maxLength = 200;
  note.className = 'skill-verify-note';
  note.setAttribute('aria-label', i18n.t('skill_verify.note_label'));
  note.placeholder = i18n.t('skill_verify.note_label');
  i18n.hint(note, 'skill_verify.note_hint');
  el.appendChild(note);
  const status = document.createElement('div');
  const done = (key) => { endorse.disabled = true; later.disabled = true; note.disabled = true; status.textContent = i18n.t(key); };
  const endorse = document.createElement('button');
  endorse.type = 'button';
  endorse.className = 'vr-btn';
  endorse.textContent = i18n.t('skill_verify.endorse');
  i18n.hint(endorse, 'skill_verify.endorse_hint');
  endorse.addEventListener('click', async () => {
    const text = note.value.trim();
    // Never my recovery phrase (step F, chat-warnings.js).
    if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(text, i18n.t('skill_verify.not_sent'))) return;
    if (!(ws && ws.readyState === WebSocket.OPEN)) { status.textContent = i18n.t('skill_verify.not_sent'); return; }
    ws.send(JSON.stringify({ type: 'skill_verify_response', skill_id: d.skill_id, to_key: d.from_key, approved: true, note: text }));
    done('skill_verify.sent');
  });
  const later = document.createElement('button');
  later.type = 'button';
  later.className = 'vr-btn';
  later.textContent = i18n.t('skill_verify.decline');
  i18n.hint(later, 'skill_verify.decline_hint');
  later.addEventListener('click', () => done('skill_verify.declined'));
  el.appendChild(endorse);
  el.appendChild(later);
  el.appendChild(status);
  appendMessage(el);
}

/**
 * A peer endorsed my skill: the relay's words, marked as the server's (seventh review, H1 (c)).
 * @param {{from_name, skill_id, approved, note}} d
 */
function handleSkillVerifyResponse(d) {
  if (d && d.approved === true) {
    addServerMessage(i18n.t('skill_verify.endorsed', {
      name: String(d.from_name == null ? '' : d.from_name), skill: String(d.skill_id == null ? '' : d.skill_id), note: String(d.note == null ? '' : d.note),
    }));
  }
}

/**
 * Send a skill verification request to another peer via the relay.
 * Called from the peer profile modal.
 * @param {string} peerName - Display name of the peer to ask
 * @param {string} skillId - Skill ID to request verification for
 * @param {number} level - Current level of the skill
 */
function requestSkillEndorsement(peerName, skillId, level) {
  if (!ws || ws.readyState !== WebSocket.OPEN) { hosNotice(i18n.t('chat.composer_note.not_connected'), 'error'); return; }
  ws.send(JSON.stringify({ type: 'skill_verify_request', to_name: peerName, skill_id: skillId, level }));
  // The name is the relay's to list: shown only when honest (the eighth review's low finding).
  addSystemMessage(i18n.t('chat.composer_note.endorsement_asked', { name: shownName(peerName), skill: skillId }));
}

/**
 * Request endorsement counts for a user (defaults to self) from the relay.
 * The response triggers window.onSkillEndorsementsReceived(data).
 * @param {string} [userKey] - Public key of user to query; omit for self
 */
function requestSkillEndorsements(userKey) {
  if (!ws || ws.readyState !== WebSocket.OPEN) return;
  ws.send(JSON.stringify({ type: 'skill_endorsements_request', user_key: userKey || myKey }));
}

// ── Game-world admin (game bans, STRUCTURALLY SEPARATE from chat bans) ──
// These hit the relay's disjoint game_banned_keys table: a game ban blocks a
// player from the shared 3D world only and never touches chat (free speech is a
// right; MMO play is a privilege). The relay admin-gates every message on the
// socket's already-authenticated identity and replies privately, so a non-admin
// who sends these is ignored. Payloads are byte-identical to the native Game
// Server settings page (src/gui/pages/game_admin.rs). The UI lives in chat-game-admin.js.

/**
 * Ban a player from the game world only. Chat is unaffected.
 * @param {string} targetKey Player public key (their identity), NOT a display name.
 * @param {string} reason    Operator-visible reason (may be empty).
 */
async function sendGameBan(targetKey, reason) {
  if (!ws || ws.readyState !== WebSocket.OPEN) return false;
  // Never my recovery phrase (step F, chat-warnings.js): the reason is something I wrote.
  if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(reason || '', i18n.t('chat.composer_note.ban_not_sent'))) return false;
  ws.send(JSON.stringify({ type: 'game_ban', target: targetKey, reason: reason || '' }));
  return true;
}

/**
 * Lift a game-world ban for a player. Admin-gated server-side.
 * @param {string} targetKey Player public key.
 */
function sendGameUnban(targetKey) {
  if (!ws || ws.readyState !== WebSocket.OPEN) return;
  ws.send(JSON.stringify({ type: 'game_unban', target: targetKey }));
}

/** Request the current game-ban list. The relay replies privately (admins only). */
function sendGameBannedListRequest() {
  if (!ws || ws.readyState !== WebSocket.OPEN) return;
  ws.send(JSON.stringify({ type: 'game_banned_list_request' }));
}

async function sendChatCommand(command, channelOverride) {
  if (!command) return false;
  if (!identityConfirmed || !myKey || !myName || myName.toLowerCase() === 'anonymous') {
    // A passing notice, as drawSystemLine makes of "please wait" in English, whatever the language.
    addNotice(i18n.t('chat.composer_note.identity_not_ready'), 'cyan', 15);
    return false;
  }
  if (!ws || ws.readyState !== WebSocket.OPEN) {
    addSystemMessage(i18n.t('chat.composer_note.reconnect_first'));
    return false;
  }
  // Never my recovery phrase (step F): a channel's new name is something I wrote.
  if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(command)) return false;

  const timestamp = Date.now();
  const msg = {
    type: 'chat',
    from: myKey,
    from_name: myName,
    content: command,
    timestamp,
    channel: channelOverride || activeChannel || HosChatAccess.MAIN_CHANNEL,
  };

  try {
    // Full-PQ: Dilithium3 sign over `command\ntimestamp`.
    const pqSig = await pqSignChatMessage(command, timestamp);
    if (pqSig) msg.pq_signature = pqSig;
  } catch (e) {
    console.warn('sendChatCommand: pq signature failed, sending unsigned command', e);
  }

  try {
    ws.send(JSON.stringify(msg));
    return true;
  } catch (e) {
    console.error('sendChatCommand: ws.send failed', e);
    addSystemMessage(i18n.t('chat.composer_note.command_failed'));
    return false;
  }
}

/** A word on a chat line, escaped. Nothing when the words are not here: the line is drawn all the
 *  same (BUG-590). */
function lineWord(ask) {
  return window.i18n ? esc(ask()) : '';
}

// ── Rendering ──
// `opts.privateFiles` (a P2P group's messages, chat-groups-p2p.js): a body that
// is a file's [[hum:file:v1]] marker is drawn as a DM's is (10k, chat-dms.js
// privateFileHtml), never as its text, which holds the file's key.
function addChatMessage(author, body, timestamp, fromKey, isHistory, signed, replyTo, threadCount, isFederated, messageId, opts) {
  // Posts, replies and group messages from someone I blocked are never drawn
  // (by key, step C; chat-privacy.js hides the ones already on screen).
  if (fromKey && isBlockedKey(fromKey)) return;

  const el = document.createElement('div');
  const stripe = getStripeClass(fromKey || author);
  el.className = 'message ' + stripe + (isFederated ? ' federated-msg' : '');
  el.dataset.from = fromKey;
  el.dataset.timestamp = timestamp;
  if (messageId != null) el.dataset.messageId = messageId;

  // Native-parity sender grouping: continuation rows drop the avatar + name.
  const isContinuation = isMessageContinuation(fromKey, timestamp);
  if (isContinuation) el.classList.add('continuation');

  const timePill = formatTimePill(timestamp);
  const isMe = fromKey === myKey;
  const isBot = fromKey && fromKey.startsWith('bot_');
  const isFed = fromKey && fromKey.startsWith('fed:');

  let authorClass = '';
  if (isMe) {
    authorClass = ' you';
  } else if (isBot) {
    authorClass = ' bot';
  }

  // signed can be: true (verified), 'invalid' (sig present but failed), false/falsy (unsigned)
  const sigBadge = signed === true
    ? '<span class="sig-badge" title="' + lineWord(() => i18n.t('chat.message.signed_ok')) + '">✓</span>'
    : signed === 'invalid'
      ? '<span class="sig-badge invalid" title="⚠ ' + lineWord(() => i18n.t('chat.message.signed_bad')) + '">⚠</span>'
      : signed // legacy truthy (history, unverified-yet)
        ? '<span class="sig-badge unverified" title="' + lineWord(() => i18n.t('chat.message.signed_unchecked')) + '">~</span>'
        : '';

  // Action buttons: react, reply, edit (own), pin (admin/mod), delete (own).
  const myRole = (peerData[myKey] && peerData[myKey].role) ? peerData[myKey].role : '';
  const isStaff = HosRoles.isStaffRole(myRole); // the owner too (/shared/roles.js)
  // A P2P group's row (opts.privateRow) is encrypted end to end: no reaction, edit, server pin
  // or delete, each of which sends the message's text or who reacted to it to the server
  // (BUG-178, 2026-10-10). Nor Pin for me (the batch review, 2026-10-10): it kept the
  // decrypted words, a file's marker and key included, in this browser's storage under the
  // PUBLIC channel's name, so they showed in that channel's pin bar. Reply stays: it belongs
  // to the group's view and is never attached to a post anywhere else (replyRefForChannel).
  // The relay refuses the server-side ones too.
  const privateRow = !!(opts && opts.privateRow);
  let actions = '<div class="msg-actions">';
  if (!privateRow) actions += '<button class="react-btn" title="' + lineWord(() => i18n.t('chat.message.react')) + '">😀</button>';
  actions += '<button class="reply-btn" title="' + lineWord(() => i18n.t('chat.reply')) + '">&#x21A9;&#xFE0E;</button>';
  if (isMe && !privateRow) {
    actions += '<button class="edit-btn" title="' + lineWord(() => i18n.t('common.edit')) + '">✏️</button>';
  }
  if (isStaff && !privateRow) {
    actions += '<button class="pin-btn" title="' + lineWord(() => i18n.t('chat.message.pin_server')) + '">' + hosIcon('pin', 14) + '</button>';
  }
  if (!privateRow) actions += '<button class="mypin-btn" title="' + lineWord(() => i18n.t('chat.message.pin_mine')) + '">⭐</button>';
  if (privateRow) {
    // nothing: see above
  } else if (isMe) {
    actions += '<button class="delete-btn" title="' + lineWord(() => i18n.t('common.delete')) + '">✕</button>';
  } else if (isStaff) {
    // Moderators/admins can delete others' messages (native parity). The relay
    // authorizes this when the sent `from` is the ORIGINAL sender's key and the
    // caller's role is admin/mod; the send site below picks the right `from`.
    actions += '<button class="delete-btn" title="' + lineWord(() => i18n.t('chat.message.delete_moderator')) + '">✕</button>';
  }
  actions += '</div>';

  const isBotMsg = fromKey && fromKey.startsWith('bot_');
  const identiconSrc = (!isBotMsg && fromKey) ? generateIdenticon(fromKey, 32) : '';
  const identiconHtml = isBotMsg ? '<span class="identicon" style="font-size:calc(var(--avatar-size) * 0.75);line-height:var(--avatar-size);text-align:center;">🤖</span>' : (identiconSrc ? `<img src="${identiconSrc}" class="identicon" alt="">` : '');

  // Look up role for author badge.
  const peerRole = (peerData[fromKey] && peerData[fromKey].role) ? peerData[fromKey].role : '';
  const badge = roleBadge(peerRole);

  // Check for todo-channel special rendering.
  let bodyHtml;
  const isTodoChannel = activeChannel === 'todo';
  const isHeronBot = fromKey && fromKey.startsWith('bot_') && (author === 'Heron 🪶' || author === 'Heron');
  const fileMeta = (opts && opts.privateFiles && typeof pqParseFileMarker === 'function') ? pqParseFileMarker(body) : null;
  // A Media item's address on this site: its card under the words, the address out of them
  // (chat-files-card.js, 2026-10-17).
  const media = (!fileMeta && !(isTodoChannel && isHeronBot) && typeof filesCardsPlan === 'function') ? filesCardsPlan(body, fromKey) : null;
  if (fileMeta) {
    bodyHtml = privateFileHtml(fileMeta, fromKey);
  } else if (isTodoChannel && isHeronBot) {
    const todoHtml = formatTodoMessage(body);
    bodyHtml = todoHtml || formatBody(body, fromKey);
  } else {
    bodyHtml = formatBody(media ? media.words : body, fromKey);
  }

  // Reply indicator HTML.
  let replyIndicatorHtml = '';
  if (replyTo) {
    // A reply quoting someone I blocked shows neither their name nor their words.
    const quotesBlocked = isBlockedKey(replyTo.from);
    const replyPreview = quotesBlocked ? ''
      : (replyTo.content || '').substring(0, 60) + ((replyTo.content || '').length > 60 ? '…' : '');
    const replyAuthor = quotesBlocked ? lineWord(() => i18n.t('chat.message.author_blocked')) : (esc(replyTo.from_name) || lineWord(() => i18n.t('chat.message.author_unknown')));
    replyIndicatorHtml = `<div class="reply-indicator" data-reply-from="${esc(replyTo.from)}" data-reply-ts="${replyTo.timestamp}">
      <span>&#x21A9;&#xFE0E;</span>
      <span class="reply-indicator-author">${replyAuthor}</span>
      <span class="reply-indicator-preview">${esc(replyPreview)}</span>
    </div>`;
    el.classList.add('has-reply');
  }

  // Thread count badge HTML.
  let threadBadgeHtml = '';
  if (threadCount && threadCount > 0) {
    threadBadgeHtml = `<div class="thread-badge" data-thread-from="${esc(fromKey)}" data-thread-ts="${timestamp}">${hosIcon('chat', 16)} ${lineWord(() => i18n.tn('chat.message.replies', threadCount))}</div>`;
  }

  const metaHtml = `<div class="meta">
        <span class="author${authorClass}" data-username="${isFed ? '' : esc(author)}" data-pubkey="${esc(fromKey)}" style="cursor:pointer;">${isFed ? author : esc(author)}</span>${badge}
        ${sigBadge}
      </div>`;
  // The reactions ride INSIDE the timestamp pill, after its Þ, as native paints them
  // (paint_timestamp_pill); renderReactions (chat-messages.js) fills them by these data attributes.
  const sentAt = new Date(Number(timestamp));
  el.innerHTML = messageRowHTML({
    isContinuation,
    identiconHtml,
    metaHtml,
    pillHtml: timestampPillHTML({
      time: timePill,
      iso: isFinite(sentAt.getTime()) ? sentAt.toISOString() : '',
      thorn: true,
      reactionsHtml: `<span class="reactions" data-from="${esc(fromKey)}" data-ts="${timestamp}"></span>`,
    }),
    bodyHtml,
    replyIndicatorHtml,
    threadBadgeHtml,
    actionsHtml: actions,
  });

  // Context menu on author name click. It knows the message it was opened on,
  // so its Report can name this post (or, in a P2P group, carry the words seen):
  // chat-reports.js, step D. In a group it also knows which group, and the
  // message's signed-object id, which chat-groups-p2p.js puts on the row once
  // it is drawn: a report to the group's creator names the message by it (10j).
  const authorEl = el.querySelector('.author');
  if (authorEl) {
    const ag = window.activeP2pGroup;
    const menuMessage = { timestamp, text: body, group: !!ag, groupId: ag ? ag.id : '', groupName: ag ? (ag.name || '') : '' };
    authorEl.addEventListener('click', (e) => {
      e.stopPropagation();
      if (menuMessage.group) menuMessage.id = (el.dataset && el.dataset.groupObjectId) || '';
      showUserContextMenu(e, author, fromKey, menuMessage);
    });
  }

  // The Þ in the timestamp pill opens the expanded pill (view/pillPopup.js, native's
  // `pill_expand`): Reply, Pin (the people the server lets pin), Edit (mine), the quick
  // reactions and all of them, and the full date and time. A private row's offers Reply alone:
  // no reaction, pin or edit, each of which tells the server what the message says or who
  // reacted to it (BUG-178).
  if (typeof wirePillPopup === 'function') {
    wirePillPopup(el, {
      ts: timestamp,
      privateRow,
      canPin: isStaff,
      canEdit: isMe,
      top: () => (typeof REACTION_EMOJIS !== 'undefined' ? REACTION_EMOJIS : []),
      all: () => (typeof REACTION_ALL !== 'undefined' ? REACTION_ALL : []),
      onReply: () => {
        setReplyTarget(author, body, fromKey, timestamp, el);
        document.getElementById('msg-input').focus();
      },
      onPin: () => pinMessageFromUI(fromKey, author, body, timestamp),
      onEdit: () => startEditMode(el, body, fromKey, timestamp),
      onReact: (emoji) => sendReaction(fromKey, timestamp, emoji),
    });
  }

  // The touch bar's React (.msg-actions, shown when a row is tapped) opens the same expanded
  // pill. A private row has none. Each control is looked up before it is hooked: in a browser a
  // button the row does not have is null, and hooking null threw, so no group message was drawn
  // at all.
  const reactBtn = privateRow ? null : el.querySelector('.react-btn');
  if (reactBtn) {
    reactBtn.addEventListener('click', (e) => {
      e.stopPropagation();
      if (typeof openPillPopup === 'function') openPillPopup(el, 'click');
    });
  }

  // Right-click (or the Menu key) on the row: native's message menu (view/messageMenu.js). Its
  // Reply, Pin, Pin for me, Edit and Delete press this row's own buttons below, so it offers
  // only what they do; Report and Block name the sender, never me, a bot or a bridged line.
  if (typeof wireMessageMenu === 'function') {
    const menuPerson = (!isMe && fromKey && !isFed && !isBot) ? {
      report: () => {
        const ag = window.activeP2pGroup;
        const message = { timestamp, text: body, group: !!ag, groupId: ag ? ag.id : '', groupName: ag ? (ag.name || '') : '' };
        if (message.group) message.id = (el.dataset && el.dataset.groupObjectId) || '';
        if (typeof openReportDialog === 'function') {
          openReportDialog({ target: fromKey, name: author, context: message.group ? 'group' : 'post', message });
        }
      },
      block: () => { if (typeof blockKey === 'function') blockKey(fromKey); },
    } : null;
    // A file's marker holds its key: Copy text never copies that, only words.
    wireMessageMenu(el, { text: fileMeta ? '' : (media ? media.words : body), person: menuPerson });
  }

  // Click reply button → show reply preview bar above input.
  const replyBtn = el.querySelector('.reply-btn');
  if (replyBtn) {
    replyBtn.addEventListener('click', (e) => {
      e.stopPropagation();
      setReplyTarget(author, body, fromKey, timestamp, el);
      document.getElementById('msg-input').focus();
    });
  }

  // Click edit button → inline edit mode.
  const editBtn = privateRow ? null : el.querySelector('.edit-btn');
  if (editBtn) {
    editBtn.addEventListener('click', (e) => {
      e.stopPropagation();
      startEditMode(el, body, fromKey, timestamp);
    });
  }

  // Click pin button → server pin (admin/mod).
  const pinBtn = privateRow ? null : el.querySelector('.pin-btn');
  if (pinBtn) {
    pinBtn.addEventListener('click', (e) => {
      e.stopPropagation();
      pinMessageFromUI(fromKey, author, body, timestamp);
    });
  }

  // Click ⭐ button → personal pin (never on a private row: see the actions above).
  const mypinBtn = privateRow ? null : el.querySelector('.mypin-btn');
  if (mypinBtn) {
    mypinBtn.addEventListener('click', (e) => {
      e.stopPropagation();
      toggleMyPin(fromKey, author, body, timestamp);
    });
  }

  // Click delete button → send delete request.
  const delBtn = privateRow ? null : el.querySelector('.delete-btn');
  if (delBtn) {
    delBtn.addEventListener('click', (e) => {
      e.stopPropagation();
      // Never from a private view (a P2P group, the scratch pad): the delete
      // names the message to the server (chat-messages.js privateViewOpen).
      if (typeof privateViewOpen === 'function' && privateViewOpen()) return;
      if (ws && ws.readyState === WebSocket.OPEN) {
        // Own delete → from: myKey (unchanged). Moderator delete of someone
        // else's message → from: the ORIGINAL sender's key (fromKey), which is
        // how the relay recognizes an authorized mod/admin delete and how
        // native does it. For own messages fromKey === myKey already.
        const deleteFrom = isMe ? myKey : fromKey;
        ws.send(JSON.stringify({ type: 'delete', from: deleteFrom, timestamp: Number(timestamp) }));
        el.remove(); // Remove locally immediately.
      }
    });
  }

  // Click reply indicator → scroll to original message or show inline.
  const replyInd = el.querySelector('.reply-indicator');
  if (replyInd) {
    replyInd.addEventListener('click', (e) => {
      e.stopPropagation();
      const rFrom = replyInd.dataset.replyFrom;
      const rTs = replyInd.dataset.replyTs;
      // Find the original message in DOM.
      const origEl = document.querySelector(`.message[data-from="${rFrom}"][data-timestamp="${rTs}"]`);
      if (origEl) {
        origEl.scrollIntoView({ behavior: 'smooth', block: 'center' });
        origEl.style.background = 'var(--accent-dim, rgba(88,166,255,0.15))';
        setTimeout(() => { origEl.style.background = ''; }, 1500);
      }
    });
  }

  // The words it was drawn from, for a thread opened on it by a reply count that comes later
  // (chat-messages.js updateThreadBadge): its Media card shows in the thread too (2026-10-18).
  // A channel's post only: never a private row's words, nor a file's marker (it holds the key).
  if (!privateRow && !fileMeta && typeof rememberThreadParent === 'function') rememberThreadParent(el, body);

  // Click thread badge → open thread panel.
  const threadBadge = el.querySelector('.thread-badge');
  if (threadBadge) {
    threadBadge.addEventListener('click', (e) => {
      e.stopPropagation();
      openThreadPanel(fromKey, timestamp, author, body);
    });
  }

  appendMessage(el);
  // A file: shown, offered or held back as its sender allows (chat-dms.js).
  if (fileMeta) hydratePrivateFile(el, fileMeta, fromKey);
  // A public file's card: its size and what kind of file it is (fillFileCards above).
  else fillFileCards(el);
  // A Media item's card under the words (chat-files-card.js).
  if (media && media.ids.length) filesCardsPut(el, media.ids, fromKey, timestamp);
  if (window.hosEmoji) hosEmoji.parse(el);
  // A line of mine the server sent back as history: the server has it, its sent mark (never a
  // P2P group's line, which the server does not hold this way; chat-outbox.js).
  if (isHistory && fromKey === myKey && !window.activeP2pGroup && window.hosOutbox) hosOutbox.mark(el);
  // The row, so a P2P group can put its warnings under it (chat-groups-p2p.js, step F).
  return el;
}

/**
 * A system line in the PLAIN style: no mark, so it reads as anyone's words, whatever it says (the
 * owner branch's eighth review, 2026-11-22). Eight reviews in a row each found one more caller
 * that put relay text into the app's voice, so the default is flipped: this function never draws
 * the app's mark, whoever calls it with whatever text. The ONE way to the mark is `appLine` below.
 * Text the server wrote goes through addServerMessage.
 */
function addSystemMessage(text) { drawSystemLine(text, ''); }

/**
 * A line in the APP'S OWN VOICE, the ONLY way to the app's mark (the `.app-line` class: an accent
 * bar and a diamond, web/chat/messages.css; the desktop app's twin is
 * src/gui/state_types/app_voice.rs, a type no relay text can reach). The words are i18n `key`'s;
 * each `{{placeholder}}` is filled from `args` by its type: a number as written, or an `appArg`
 * (`appArg.name(x)` a name through shownName, `appArg.quote(x)` other relay text as one short
 * server-marked quotation, `appArg.words(key)` more of the app's words). A plain string argument is
 * refused (a TypeError, and nothing is drawn): no caller can put a relay's text in the app's voice.
 * `opts.className` adds classes to the line; `opts.notice` ({ color, seconds }) draws it as a
 * notice. Returns the drawn element, so a caller can put its own button under the words.
 *
 * `key` is written in the code as a literal that is in data/i18n/en.json (scripts/tests/
 * app-line-key-web.test.js, the ninth review), or APP_PINNED_REFUSAL: one of the sentences both apps
 * pin (/shared/key-card.js refusalText, the fixture key-card-v1.json) for why nothing was sent to
 * someone, with `{ why, name }`, `why` one of its three kinds and `name` an appArg.name (the desktop
 * app's AppVoice::pinned; round 10 made the website's "not sent" line the app's voice to match).
 *
 * A `const`, not a function declaration (the round-10 critic): a top-level const is shared by the
 * page's scripts but is NO property of `window`, so `window['appLine']`, `self['app' + 'Line']`
 * and `globalThis.appLine` find nothing (scripts/tests/app-voice-sweep-web.test.js checks), and
 * the lint has only the bare name to hold to literal keys. appArg is a const for the same reason.
 */
const appLine = function (key, args, opts) {
  const vars = {};
  let pinned = null;
  if (key === APP_PINNED_REFUSAL) {
    const why = args && args.why;
    if (!['no_card', 'fetching', 'changed'].includes(why)) throw new TypeError('a pinned refusal names one of its three kinds');
    pinned = HosKeyCard.refusalText(why, appArgText(args.name));
  } else {
    for (const name of Object.keys(args || {})) vars[name] = appArgText(args[name]);
  }
  const text = pinned !== null ? pinned : i18n.t(key, vars);
  const o = opts || {};
  const marked = pinned === null && (!args || !Object.keys(args).length);
  if (o.notice) return drawNotice(text, o.notice.color, o.notice.seconds, 'app-line');
  const el = document.createElement('div');
  el.className = 'message system app-line' + (o.className ? ' ' + o.className : '');
  const words = document.createElement('span');
  words.className = 'app-line-words';
  // Glossary marks ([[term]]) where the words have no arguments to fill.
  if (marked && typeof i18n.fill === 'function') i18n.fill(words, key);
  else words.textContent = text;
  el.appendChild(words);
  appendMessage(el);
  return el;
};


/** appLine's key for the sentences both apps pin on why nothing was sent (see appLine). */
const APP_PINNED_REFUSAL = 'key_card.refusal';

/**
 * Every quotation mark and lookalike `appArg.quote` makes one plain apostrophe (a run of them one):
 * Unicode general categories Pi and Pf, the Quotation_Mark property, and the lookalikes (accents,
 * primes, modifier-letter apostrophes, the Hebrew geresh and gershayim, the heavy ornaments, the
 * ditto mark, the saltillo), closed under Unicode normalization (U+0374, U+1FEF and U+1FFD are canonical
 * twins of members: the round-10 critic). Round 9 caught six marks; the ninth review closed a quotation with
 * U+FF02, U+201F, U+2033, U+301E and U+275E. Exactly scripts/tests/fixtures/quote-marks.json, the
 * set the desktop app's src/gui/state_types/app_voice.rs `quote_like` matches too.
 */
const APP_QUOTE_LIKE = /["'`\u00A8\u00AB\u00B4\u00BB\u02B9-\u02BD\u02C8\u02DD\u02EE\u02F6\u0374\u05F3\u05F4\u1FEF\u1FFD\u2018-\u201F\u2032-\u2037\u2039\u203A\u2057\u275B-\u2760\u2E02-\u2E05\u2E09\u2E0A\u2E0C\u2E0D\u2E1C\u2E1D\u2E20\u2E21\u2E42\u3003\u300C-\u300F\u301D-\u301F\uA78B\uA78C\uFE41-\uFE44\uFF02\uFF07\uFF40\uFF62\uFF63\u{1F676}-\u{1F678}]+/gu;

/** The arguments `appLine` takes besides numbers: each made only here, each safe by construction. */
const appArg = (() => {
  const made = new WeakSet();
  const make = (text) => { const a = Object.freeze({ text: String(text) }); made.add(a); return a; };
  return Object.freeze({
    /** A name from the network: itself only when honest (shownName), else the refused-name words. */
    name: (x) => make(shownName(x)),
    /** Other text from the network: one line, at most 80 characters, every quotation mark and lookalike in it one plain apostrophe (a run of them one), marked as the server's. */
    quote: (x) => {
      let s = serverWords(x).replace(APP_QUOTE_LIKE, "'");
      if (s.length > 80) s = s.slice(0, 80) + '…';
      return make(i18n.t('chat.server_quote', { text: s }));
    },
    /** More of the app's own words, by key. */
    words: (key) => make(i18n.t(key)),
    _is: (a) => made.has(a),
  });
})();

/** One `appLine` argument as text, or a TypeError for anything that is not a number or an appArg. */
function appArgText(a) {
  if (typeof a === 'number' && Number.isFinite(a)) return String(a);
  if (a && typeof a === 'object' && appArg._is(a)) return a.text;
  throw new TypeError('appLine takes numbers and appArg values only, never plain text');
}

/** One system line, routed as a notice or a line, carrying `kind` ('' or 'server-line'). */
function drawSystemLine(text, kind) {
  // Suppress an immediately-repeated identical banner (a reconnect storm against the
  // relay's per-IP rate limit would otherwise print the same line again and again).
  if (text === lastSystemMessageText) return;
  lastSystemMessageText = text;
  // Route certain messages as ephemeral notices instead of permanent system messages.
  const lower = text.toLowerCase();
  // Link codes, ephemeral yellow, 5 minutes (matches server expiry)
  if (lower.includes('link code:')) {
    return addNotice(text, 'yellow', 300, kind);
  }
  // Invite codes, ephemeral yellow, 24h display for 60s (code lasts 24h, notice fades)
  if (lower.includes('invite code:')) {
    return addNotice(text, 'yellow', 120, kind);
  }
  // Rate limiting / slow mode / connection throttle, ephemeral cyan, 15s. "Too many
  // connection attempts" is the relay's per-IP identify throttle -- make it a transient
  // notice, not a permanent message that piles up during a reconnect storm.
  if (lower.includes('rate limit') || lower.includes('please wait') || lower.includes('slow mode')
      || lower.includes('too many connection attempts') || lower.includes('try again in a minute')) {
    return addNotice(text, 'cyan', 15, kind);
  }
  // Kick/ban/mute, important red, 30s
  if (lower.includes('kicked') || lower.includes('banned') || lower.includes('muted')) {
    return addNotice(text, 'red', 30, kind);
  }
  // Lockdown, red, 30s
  if (lower.includes('lockdown')) {
    return addNotice(text, 'red', 30, kind);
  }
  // Pin actions, green, 20s
  if (lower.includes('pinned a message')) {
    return addNotice(text, 'green', 20, kind);
  }
  // Verified/donor, green, 20s
  if (lower.includes('verified') || lower.includes('donor')) {
    return addNotice(text, 'green', 20, kind);
  }
  // Everything else, regular system message
  const el = document.createElement('div');
  el.className = 'message system' + (kind === 'server-line' ? ' server-line' : '');
  el.textContent = `• ${text}`;
  appendMessage(el);
}

/**
 * A line the SERVER wrote (a `system` frame, which is also how its private lines arrive), drawn
 * marked "From this server:" before anything it wrote, so it never reads as the app's own words
 * (the owner branch's sixth review, H1 (d), 2026-11-21). The desktop app's twin is
 * src/engine/friend_code.rs `server_line`. Routed like any system line (a notice or a line).
 */
function addServerMessage(text) {
  // No unmarked fallback: without the words (i18n.js not loaded) this throws and draws nothing,
  // rather than drawing the server's text in the app's own voice. Its line breaks and runs of
  // space are one space, so nothing it wrote can start a line of its own below the mark, and the
  // line never carries the app's mark (`.server-line`, never `.app-line`: the seventh review, H1 (a)).
  drawSystemLine(i18n.t('chat.from_server', { text: serverWords(text) }), 'server-line');
}

/**
 * A name from the network, for the app's own words ("Ada hung up"): shown as sent only when an
 * honest relay could have listed it (/shared/names.js check: letters of one alphabet, digits, _ or
 * -, and none of the app's or the server's own names), else the refused-name words, so no relay can
 * write a sentence into the app's voice through a name (the owner branch's seventh review, H1 (c)).
 */
function shownName(name) {
  const N = window.HosNames;
  return N && N.check(name) === '' ? String(name) : i18n.t('owner.name_refused');
}

/** Text the server wrote, as one line: every run of white space (a line break included) one space. */
function serverWords(text) { return String(text == null ? '' : text).replace(/\s+/g, ' ').trim(); }

function formatCountdown(secs) {
  if (secs >= 60) {
    const m = Math.floor(secs / 60);
    const s = secs % 60;
    return s > 0 ? `${m}m ${s}s` : `${m}m`;
  }
  return `${secs}s`;
}

/**
 * Add an ephemeral notice with countdown timer.
 * @param {string} text - Notice text
 * @param {string} color - red|yellow|green|blue|cyan|magenta
 * @param {number} seconds - Auto-dismiss after N seconds
 */
function addNotice(text, color, seconds, kind) {
  // Plain unless it is the server's (the eighth review: every caller without `kind` used to get the
  // app's mark, and channel-admin feedback and group errors carried relay text under it). Only
  // `appLine` draws a notice with the app's mark.
  return drawNotice(text, color, seconds, kind === 'server-line' ? 'server-line' : '');
}

/** A notice with its countdown, `cls` its one style class ('', 'server-line', or appLine's mark). */
function drawNotice(text, color, seconds, cls) {
  const el = document.createElement('div');
  el.className = `notice notice-${color}` + (cls ? ' ' + cls : '');
  const textSpan = document.createElement('span');
  textSpan.className = 'notice-text';
  textSpan.textContent = text;
  const timerSpan = document.createElement('span');
  timerSpan.className = 'notice-timer';
  let remaining = seconds;
  timerSpan.textContent = formatCountdown(remaining);
  el.appendChild(textSpan);
  el.appendChild(timerSpan);
  appendMessage(el);

  const interval = setInterval(() => {
    remaining--;
    if (remaining <= 0) {
      clearInterval(interval);
      el.classList.add('fading');
      setTimeout(() => el.remove(), 500);
    } else {
      timerSpan.textContent = formatCountdown(remaining);
    }
  }, 1000);
}

function addDateSeparator(dateStr) {
  const el = document.createElement('div');
  el.className = 'date-separator';
  el.textContent = dateStr;
  messageList().appendChild(el);
}

// ── Is my line really posted? (2026-10-24) ──
// The page shows my own line at once. Until then it looked posted even when the server refused
// it (too long for my role, sent too fast, a new account's wait): the operator's screenshot showed
// a refused line beside the one that went through. Now my copy reads "Sending..." until the
// server's copy of it comes back (markLineSent), or is marked "Not sent", with the reason and a
// button that puts the words back in the box, when the server says it refused it (markLineNotSent).
const pendingLines = new Map(); // timestamp -> the words, for Edit and send again
function ownLineEl(timestamp) {
  return document.querySelector('.message[data-from="' + myKey + '"][data-timestamp="' + timestamp + '"]');
}
function lineStatusEl(el) {
  let s = el.querySelector(':scope > .line-status');
  if (!s) { s = document.createElement('div'); s.className = 'line-status'; el.appendChild(s); }
  return s;
}
function markLineSending(timestamp, content) {
  const el = ownLineEl(timestamp);
  if (!el) return;
  pendingLines.set(String(timestamp), content);
  el.classList.add('line-sending');
  lineStatusEl(el).textContent = i18n.t('chat.line_sending');
  setTimeout(function () {
    const still = ownLineEl(timestamp);
    if (still && still.classList.contains('line-sending')) {
      lineStatusEl(still).textContent = i18n.t('chat.line_unconfirmed');
    }
  }, 20000);
}
function markLineSent(timestamp) {
  const el = ownLineEl(timestamp);
  pendingLines.delete(String(timestamp));
  // A line that waited was answered: the next may go, at the relay's pace (chat-outbox.js).
  if (typeof hosOutbox !== 'undefined') hosOutbox.lineAnswered(timestamp);
  if (!el) return;
  el.classList.remove('line-sending');
  el.classList.remove('line-waiting');
  const s = el.querySelector(':scope > .line-status');
  if (s) s.remove();
  // The server has it: its quiet mark (chat-outbox.js, 2026-11-30).
  if (typeof hosOutbox !== 'undefined') hosOutbox.mark(el);
}
function markLineNotSent(timestamp, reason, limit) {
  const el = ownLineEl(timestamp);
  if (!el) return;
  el.classList.remove('line-sending');
  el.classList.add('line-not-sent');
  const words = reason === 'too_long' ? i18n.t('chat.line_not_sent_too_long', { limit: limit || '?' })
    : reason === 'too_fast' ? i18n.t('chat.line_not_sent_too_fast')
    : reason === 'new_account_wait' ? i18n.t('chat.line_not_sent_new_account')
    : reason === 'post_level' ? i18n.t('chat.line_not_sent_post_level')
    : reason === 'mass_mention' ? i18n.t('chat.line_not_sent_mass_mention')
    : reason === 'too_many_links' ? i18n.t('chat.line_not_sent_links')
    : reason === 'attachment' ? i18n.t('chat.line_not_sent_attachment')
    : i18n.t('chat.line_not_sent');
  const s = lineStatusEl(el);
  s.textContent = words + ' ';
  const content = pendingLines.get(String(timestamp));
  if (content != null) {
    const again = document.createElement('button');
    again.type = 'button';
    again.className = 'line-send-again';
    again.textContent = i18n.t('chat.line_edit_again');
    again.setAttribute('data-i18n-tip', 'chat.line_edit_again_hint');
    again.setAttribute('data-tip-desc', i18n.t('chat.line_edit_again_hint'));
    again.addEventListener('click', function () {
      const box = document.getElementById('msg-input');
      if (box) { box.value = content; box.focus(); box.dispatchEvent(new Event('input')); }
    });
    s.appendChild(again);
  }
  pendingLines.delete(String(timestamp));
}

// Where rows go as they are drawn: the message list, or while a page read back is drawn a holder
// that goes in above the list once it is drawn (chat-room-history.js roomPutOlder, BUG-552), so
// each row's sender grouping and date are decided among its own page's rows, as in the list.
let messagesTarget = null;
function messageList() {
  return messagesTarget || document.getElementById('messages');
}

function appendMessage(el) {
  if (messagesTarget) { messagesTarget.appendChild(el); return; }
  const container = document.getElementById('messages');
  const isNearBottom = container.scrollHeight - container.scrollTop - container.clientHeight < 100;
  container.appendChild(el);
  if (isNearBottom) {
    container.scrollTop = container.scrollHeight;
  }
}

let myUploadToken = '';
function updatePeerList(peers) {
  // Update peerData from peer_list (online peers only, for backwards compat).
  for (const p of peers) {
    peerData[p.public_key] = p;
    // Their key card's time: fetch the card when newer than the pinned one (chat-key-cards.js).
    if (typeof hosKeyCards !== 'undefined') hosKeyCards.noteListed(p.public_key, p.key_card_at);
    // M-4: Capture our upload token.
    if (p.public_key === myKey && p.upload_token) {
      myUploadToken = p.upload_token;
    }
    // And my own upload limit on this server (my role's, from Server
    // Settings; 2026-10-10), so a file is checked against what the server
    // will take, not a fixed 6 MB (chat-messages.js attachmentTooLarge).
    if (p.public_key === myKey && Number.isFinite(p.upload_limit_mb) && p.upload_limit_mb > 0) {
      window.myUploadLimitBytes = p.upload_limit_mb * 1024 * 1024;
    }
    // And the largest file my role may send in a private conversation (a DM or
    // a group: an encrypted upload), which the server holds encrypted uploads
    // to (its role field max_private_file_mb, 2026-10-11): chat-messages.js
    // attachmentLimit uses it instead of the built-in 6 MB once it is said.
    if (p.public_key === myKey && Number.isFinite(p.private_limit_mb) && p.private_limit_mb > 0) {
      window.myPrivateLimitBytes = p.private_limit_mb * 1024 * 1024;
    }
    // Track our role for UI rendering (federation admin buttons, etc.).
    if (p.public_key === myKey && p.role) {
      window.myPeerRole = p.role;
    }
  }
}

/** Every member as the server last told it: `full_user_list` at sign-in, then `member_changes`. */
let memberList = [];

/**
 * `members` after a `member_changes`: each `changed` row takes the place of the row of that name
 * (the list has one row a name), the names in `gone` (lowercase) go, and the rest stay as they
 * were, in the order of their names, as the server sends them.
 */
function membersAfter(members, { changed = [], gone = [] }) {
  const rows = new Map(members.map((u) => [u.name.toLowerCase(), u]));
  for (const name of gone) rows.delete(name);
  for (const u of changed) rows.set(u.name.toLowerCase(), u);
  return Array.from(rows).sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0)).map((row) => row[1]);
}

function updateUserList(users) {
  const list = document.getElementById('peer-list');

  // Update peerData from full user list.
  for (const u of users) {
    // "Streaming live now" (2026-11-29): the server puts the "I'm live" time of a person's PUBLIC
    // links on their row (`live`); shown while it is under 12 hours old (/shared/profile-links.js).
    // `streaming_live` is what the LIVE badge in the people list reads (chat-ui.js streamingBadge).
    u.streaming_live = !!(window.HosProfileLinks && HosProfileLinks.liveShown(u.live, Date.now()));
    peerData[u.public_key] = { public_key: u.public_key, display_name: u.name, role: u.role || '', live: typeof u.live === 'number' ? u.live : null, streaming_live: u.streaming_live };
    // No DM key comes from the list (key cards, 2026-10-22): only the card's time.
    if (typeof hosKeyCards !== 'undefined') hosKeyCards.noteListed(u.public_key, u.key_card_at);
  }

  const online = users.filter(u => u.online);
  const offline = users.filter(u => !u.online);

  function renderUser(u) {
    const isMe = u.name === myName;
    const isBot = u.public_key && u.public_key.startsWith('bot_');
    const icon = isBot ? '<span style="font-size:14px;vertical-align:middle;">🤖</span>' : (u.public_key ? `<img src="${generateIdenticon(u.public_key, 16)}" class="identicon" style="width:14px;height:14px;">` : '');
    // The feather, drawn by hosEmoji.parse(list) below from our own copy (it was the one Twemoji
    // picture fetched from cdn.jsdelivr.net @latest; 10px text makes the 1.2em picture 12px).
    const badge = isBot ? ' <span style="font-size:10px;vertical-align:middle;">🪶</span> ' : roleBadge(u.role);
    const escapedName = esc(u.name);
    const escapedKey = esc(u.public_key);
    const deviceCount = (!isBot && u.key_count > 1) ? ` <span style="font-size:0.6rem;color:var(--text-muted)">${esc(i18n.t('chat.member_list.devices', { count: u.key_count }))}</span>` : '';
    const blocked = isBlockedKey(u.public_key);
    const blockIndicator = blocked ? ' <span class="block-indicator" title="' + esc(i18n.t('chat.people.blocked')) + '" style="font-size:0.65rem;">' + hosIcon('block', 14) + '</span>' : '';
    const dimStyle = u.online ? (blocked ? ' style="opacity:0.5;text-decoration:line-through"' : '') : (blocked ? ' style="opacity:0.5;text-decoration:line-through"' : ' style="opacity:0.5"');
    const botClass = isBot ? ' is-bot' : '';
    return `<div class="peer${isMe ? ' is-you' : ''}${botClass}" data-username="${escapedName}" data-pubkey="${escapedKey}"${dimStyle}>
      ${icon} ${escapedName}${badge}${isMe ? ' ' + esc(i18n.t('chat.left_panel.voice_you')) : ''}${deviceCount}${blockIndicator}
    </div>`;
  }

  let html = '';
  html += `<div style="font-size:0.6rem;text-transform:uppercase;color:var(--text-muted);letter-spacing:0.08em;margin-bottom:var(--space-sm);">${esc(i18n.t('chat.member_list.online', { count: online.length }))}</div>`;
  html += online.map(renderUser).join('');
  if (offline.length > 0) {
    html += `<div style="height:1px;background:var(--border);margin:var(--space-md) 0;"></div>`;
    html += `<div style="font-size:0.6rem;text-transform:uppercase;color:var(--text-muted);letter-spacing:0.08em;margin-bottom:var(--space-sm);">${esc(i18n.t('chat.member_list.offline', { count: offline.length }))}</div>`;
    html += offline.map(renderUser).join('');
  }

  list.innerHTML = html;
  if (window.hosEmoji) hosEmoji.parse(list);
}

function updateChannelList(channels) {
  channelList = channels;
  renderChannelList();
  landIfRoomGone();
}

/**
 * The server's channel list just arrived: when the room open here is not in it (an admin deleted
 * it, or the server renamed it, as #general became #global on 2026-11-02, while this browser kept
 * the old name as its last room), land in #global, else in the first room listed. A DM, a group
 * and the scratch pad are not this server's rooms. The desktop's twin: chat.rs land_if_room_gone.
 * What any deleted room does, not a mapping from an old name.
 */
function landIfRoomGone() {
  if (activeDmPartner || (typeof activeGroupId !== 'undefined' && activeGroupId) || isScratchPad()) return;
  if (!channelList.length || channelList.some((c) => c.id === activeChannel)) return;
  const main = HosChatAccess.MAIN_CHANNEL;
  switchChannel(channelList.some((c) => c.id === main) ? main : channelList[0].id);
}

function renderChannelList() {
  // Legacy hidden channel-list (kept for compatibility)
  const list = document.getElementById('channel-list');
  // The protected setup lists only read-only rooms (10h, /shared/protected.js).
  const shown = (typeof protectedChannelsShown === 'function' && typeof protectedCurrent === 'function')
    ? protectedChannelsShown(channelList, protectedCurrent()).shown : channelList;
  list.innerHTML = shown.map(ch => {
    const isActive = ch.id === activeChannel && !activeDmPartner;
    const title = ch.description ? ` title="${esc(ch.description)}"` : ''; // i18n-exempt: markup around the channel's own description
    const lock = HosChatAccess.staffOnly(ch) ? ' ' + hosIcon('lock', 14) : '';
    const fedIcon = ch.federated ? '<span class="fed-icon" title="' + esc(i18n.t('chat.channel_list.federated')) + '">🌐</span>' : '';
    return `<div class="channel-item${isActive ? ' active' : ''}"${title} data-channel-id="${esc(ch.id)}" ${hosOn.attr('click', `switchChannel(${hosArg(ch.id)})`)}>${esc(ch.name)}${lock}${fedIcon}</div>`; // i18n-exempt: markup, a class name and the channel's own name
  }).join('');
  if (window.hosEmoji) hosEmoji.parse(list);
  // Re-apply unread dots after re-rendering.
  if (typeof renderUnreadDots === 'function') renderUnreadDots();
  // Also update the server list in the Servers tab
  if (typeof renderServerList === 'function') renderServerList();
}

function switchChannel(channelId) {
  // A reply belongs to the view it was made in: a new view starts without one.
  clearReplyTarget();
  // Clear DM view if active.
  activeDmPartner = null;
  activeDmPartnerName = '';
  renderDmList();

  // Switch to Servers tab in sidebar.
  if (typeof switchSidebarTab === 'function') switchSidebarTab('servers', true);

  activeChannel = channelId;
  localStorage.setItem('humanity_channel', channelId);
  const msgsEl = document.getElementById('messages');
  msgsEl.innerHTML = '';
  msgsEl.dataset.ctx = 'channel';
  resetMsgStripe();
  seenTimestamps.clear();
  // A read of the room left behind, still on its way, draws nothing here (chat-room-history.js).
  if (typeof roomCatchUpCancel === 'function') roomCatchUpCancel();
  // Clear local reaction state for old channel messages.
  Object.keys(messageReactions).forEach(k => delete messageReactions[k]);
  renderChannelList();
  if (typeof renderGroupList === 'function') renderGroupList(); // Deselect active group
  updateChannelHeader();
  updateInputForChannel();
  syncChatAddress(); // the address shows this channel (the scratch pad: no channel, so /chat)

  // ── Scratch Pad: drawn from the encrypted DM store, never the server (10n N8) ──
  if (channelId === SCRATCH_PAD_ID) {
    leaveRoomForPrivateView(); // chat-messages.js
    renderScratchPadNotes();
    return;
  }

  // Close pin list when switching channels.
  document.getElementById('pin-list').classList.remove('open');
  // Its pins, its newest lines, then their reactions once the lines are drawn.
  loadRoomReads(channelId);
}

// What the box says before the first room opens: the main room's hint.
document.getElementById('msg-input').placeholder = i18n.t('chat.composer_hint.room', { room: 'global' });

function updateInputForChannel() {
  const input = document.getElementById('msg-input');
  const sendBtn = document.getElementById('send-btn');
  // The attach button follows Files in messages in a DM or a group (chat-messages.js).
  if (typeof updateAttachButton === 'function') updateAttachButton();

  // Scratch pad is always writable with a custom placeholder.
  if (isScratchPad()) {
    input.disabled = false;
    input.placeholder = i18n.t('chat.scratch_pad.placeholder');
    sendBtn.disabled = false;
    return;
  }

  const ch = channelList.find(c => c.id === activeChannel);
  // Who can read this channel and what I may post here, above the box (chat-access.js).
  renderAudienceLine();

  if (ch && !HosChatAccess.mayPost(ch.read_level, ch.post_level, chatRankOf(myKey))) {
    input.disabled = true;
    input.placeholder = window.i18n ? i18n.t('chat.access_cannot_post_here') : '';
    sendBtn.disabled = true;
  } else {
    input.disabled = false;
    // Native's hint names where the message goes ("Message #global", chat.rs, the input bar).
    // And who it goes as, so nobody posts under a name they did not know they had (GitHub #89).
    const room = ch ? ch.name : activeChannel;
    input.placeholder = identityConfirmed && myName ? i18n.t('chat.composer_hint.room_as', { room, name: myName }) : i18n.t('chat.composer_hint.room', { room });
    sendBtn.disabled = false;
  }
}

function updateChannelHeader() {
  const header = document.getElementById('channel-header');
  // Scratch pad gets a special header.
  // Native's header (chat.rs draw_center_panel): "# name" at the heading size, then
  // "|  description" small and muted (the bar comes from sidebar.css .ch-desc::before).
  if (isScratchPad()) {
    header.innerHTML = '<span class="ch-name">' + esc(i18n.t('chat.left_panel.scratchpad')) + '</span><span class="ch-desc">' + esc(SCRATCH_PAD_NOTE) + '</span>';
    header.style.display = 'block';
    return;
  }
  const ch = channelList.find(c => c.id === activeChannel);
  if (ch) {
    const lock = HosChatAccess.staffOnly(ch) ? ' ' + hosIcon('lock', 14) : '';
    // Copy link at the header's end, as native's (chat.rs, the channel header): the channel's
    // address on this server, to send to someone (copyChannelLink).
    const T = (k) => (window.i18n ? i18n.t(k) : '');
    const copy = `<button type="button" class="hos-button ghost ch-copy-link" data-i18n="chat.copy_link" data-i18n-tip="chat.copy_link_hint" data-tip-desc="${esc(T('chat.copy_link_hint'))}">${esc(T('chat.copy_link'))}</button>`;
    header.innerHTML = `${copy}<span class="ch-name"># ${esc(ch.name)}${lock}</span>${ch.description ? `<span class="ch-desc">${esc(ch.description)}</span>` : ''}`;
    const copyBtn = header.querySelector('.ch-copy-link');
    if (copyBtn) copyBtn.onclick = () => copyChannelLink(ch.id);
    header.style.display = 'block';
    if (window.hosEmoji) hosEmoji.parse(header);
  } else {
    header.style.display = 'none';
  }
  updateRulesBanner();
}

// ── #rules agree/disagree banner ──
function updateRulesBanner() {
  let banner = document.getElementById('rules-agree-banner');
  if (activeChannel !== 'rules' || !roomViewOpen()) { if (banner) banner.style.display = 'none'; return; }
  if (!banner) {
    banner = document.createElement('div');
    banner.id = 'rules-agree-banner';
    banner.style.cssText = 'padding:var(--space-xl) var(--space-xl);border-top:var(--line);background:var(--bg-panel,#141414);display:flex;align-items:center;gap:var(--space-xl);flex-wrap:wrap;flex-shrink:0;';
    const inputArea = document.getElementById('input-area');
    if (inputArea && inputArea.parentNode) inputArea.parentNode.insertBefore(banner, inputArea);
  }
  banner.style.display = 'flex';
  const agreed = localStorage.getItem('humanity_rules_agreed');
  // The rules text used to be messages posted into this channel, and the live
  // channel is now empty, so this banner was asking people to agree to nothing
  // visible. The rules live at /rules since 2026-09-06 (with the moderator
  // powers and the appeals route alongside them), so every state of this banner
  // carries the link. Agreeing to unreadable rules is not consent.
  const readLink = ' <a href="/rules" target="_blank" rel="noopener" style="color:var(--accent);font-size:0.82rem;">' + esc(i18n.t('chat.rules_banner.read')) + '</a>';
  if (agreed === 'true') {
    banner.innerHTML = '<span style="color:var(--success);font-size:0.85rem;">' + hosIcon('check', 14) + ' ' + esc(i18n.t('chat.rules_banner.agreed')) + '</span>' + readLink +
      '<button ' + hosOn.attr('click', 'rulesDisagree()') + ' style="margin-left:auto;background:rgba(220,50,50,0.15);border:1px solid rgba(220,50,50,0.4);color:var(--danger);padding:var(--space-sm) var(--space-xl);border-radius:var(--radius);cursor:pointer;font-size:0.78rem;">' + hosIcon('close', 14) + ' ' + esc(i18n.t('chat.rules_banner.withdraw')) + '</button>';
  } else if (agreed === 'false') {
    banner.innerHTML = '<span style="color:var(--danger);font-size:0.85rem;">' + hosIcon('close', 14) + ' ' + esc(i18n.t('chat.rules_banner.not_agreed')) + '</span>'+ readLink +
      '<button ' + hosOn.attr('click', 'rulesAgree()') + ' style="background:rgba(34,170,102,0.15);border:var(--line-edge) var(--line-style) var(--success);color:var(--success);padding:var(--space-sm) var(--space-xl);border-radius:var(--radius);cursor:pointer;font-size:0.78rem;">' + hosIcon('check', 14) + ' ' + esc(i18n.t('chat.rules_banner.agree')) + '</button>';
  } else {
    banner.innerHTML = '<span style="font-size:0.85rem;font-weight:600;">' + esc(i18n.t('chat.rules_banner.ask')) + '</span>' + readLink +
      '<button ' + hosOn.attr('click', 'rulesAgree()') + ' style="background:rgba(34,170,102,0.9);border:none;color:#fff;padding:var(--space-sm) var(--space-2xl);border-radius:var(--radius);cursor:pointer;font-size:0.85rem;font-weight:600;">' + hosIcon('check', 14) + ' ' + esc(i18n.t('chat.rules_banner.agree')) + '</button>' +
      '<button ' + hosOn.attr('click', 'rulesDisagree()') + ' style="background:rgba(220,50,50,0.15);border:1px solid rgba(220,50,50,0.4);color:var(--danger);padding:var(--space-sm) var(--space-xl);border-radius:var(--radius);cursor:pointer;font-size:0.85rem;">' + hosIcon('close', 14) + ' ' + esc(i18n.t('chat.rules_banner.disagree')) + '</button>';
  }
}

function rulesAgree() {
  localStorage.setItem('humanity_rules_agreed', 'true');
  updateRulesBanner();
  addSystemMessage(i18n.t('chat.rules_banner.agreed_line'));
}

function rulesDisagree() {
  localStorage.setItem('humanity_rules_agreed', 'false');
  updateRulesBanner();
  addSystemMessage(i18n.t('chat.rules_banner.not_agreed_line'));
}
function setStatus(cls, text) {
  const el = document.getElementById('status');
  el.className = cls;
  el.title = text; // on phones the dot is all that shows (layout.css)
  document.getElementById('status-text').textContent = text;
  // Reflect connection state on the nav Chat tab for visibility from any scroll position
  updateNavDot(cls);
}

// A language chosen while this page is open (the first-run guide asks for one): the page's marked
// words follow it by themselves (i18n.apply); what this file wrote by hand is written again here.
function redrawInLanguage() {
  if (!identityConfirmed || !ws || ws.readyState !== WebSocket.OPEN) return;
  setStatus(STATUS_DOT_ON, i18n.t('chat.connected'));
  renderChannelList();
  // A direct message or a group has its own header and its own hint in the box.
  if (activeDmPartner || (typeof activeGroupId !== 'undefined' && activeGroupId)) return;
  updateChannelHeader();
  updateInputForChannel();
}
if (typeof window.addEventListener === 'function') window.addEventListener('languagechange', redrawInLanguage);

function updateNavDot(cls) {
  let dot = document.getElementById('hos-ws-dot');
  if (!dot) {
    // Inject a small dot into the Chat nav tab
    const chatTab = document.querySelector('.hub-nav .tab[href="/chat"]');
    if (!chatTab) return;
    dot = document.createElement('span');
    dot.id = 'hos-ws-dot';
    dot.style.cssText = 'position:absolute;top:3px;right:3px;width:6px;height:6px;border-radius:50%;transition:background 0.4s';
    chatTab.appendChild(dot);
  }
  dot.style.background = cls === 'connected' ? 'var(--success)' : cls === 'reconnecting' ? '#f0c040' : 'var(--danger)';
  dot.title = cls === STATUS_DOT_ON ? i18n.t('chat.connected') : cls === STATUS_DOT_WAIT ? i18n.t('chat.status.reconnecting') : i18n.t('chat.disconnected');
}

function formatTime(ts) {
  const d = new Date(ts);
  const now = new Date();
  const time = d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  if (d.toDateString() !== now.toDateString()) {
    return d.toLocaleDateString([], { month: 'short', day: 'numeric' }) + ' ' + time;
  }
  return time;
}

// The time on the message timestamp pill (native parity): the format and zone the settings say
// (view/timestampPill.js formatStamp; 24-hour, 17:42 by default), written tight as native's pill
// writes it (widgets/row.rs drops " UTC"); the expanded pill gives the full time with its zone.
function formatTimePill(ts) {
  const s = timestampSettings();
  return formatStamp(ts, s.format, s.zone).replace(/ UTC$/, '');
}

// Decide whether a new message should visually GROUP with the one above it:
// same sender, within 5 minutes, and the previous DOM node is an actual
// message (not a date-separator / notice). Native collapses these so the
// avatar + name show once and continuations show just the time pill.
function isMessageContinuation(fromKey, timestamp) {
  if (!fromKey) return false;
  const mc = messageList();
  const prev = mc && mc.lastElementChild;
  if (!prev || !prev.classList || !prev.classList.contains('message')) return false;
  if (prev.classList.contains('system')) return false;
  if (prev.dataset.from !== fromKey) return false;
  const dt = Math.abs((Number(timestamp) || 0) - (Number(prev.dataset.timestamp) || 0));
  return dt < 5 * 60 * 1000;
}

// ── File cards (2026-10-17) ──
// A file posted in a public room is just its address (`/uploads/<ms>_<name>.<ext>`,
// from either app). formatBody turns each address of a kind below into a card:
// a sound or a video gets its player; each card shows the file's type (its
// badge, just before its name, which took the place of an emoji icon on
// 2026-10-17: fileBadgeSlotHtml below), the file's name, its size (filled in
// once the row is drawn, fillFileCards),
// what kind of file it is when that deserves a word (/shared/file-risk.js), and
// Download. A video or a sound this browser cannot play says so on its card
// (fileMediaTrouble) instead of leaving an empty player. Until 2026-10-17 a
// sound or a video was a bare player with no name, size or Download, and one
// the browser could not decode failed silently: a member saw an empty player.
//
// The kinds are the desktop app's (src/net/protected.rs FILE_LINK_EXTS), kept in
// step: pictures the apps draw in place (png, jpg, gif, webp) are not here, they
// are the click-to-load picture. The card's shape is matched as one unit by
// /shared/protected.js protectedHidePicturesHtml: it starts with
// `<div class="file-card` and ends with its Download, `</a></div>`, the only
// `</a></div>` in it.
const FILE_CARD_SOUND = ['mp3', 'ogg', 'wav'];
const FILE_CARD_VIDEO = ['mp4', 'webm'];
const FILE_CARD_ARCHIVE = ['zip', 'tar.gz', 'gz'];
const FILE_CARD_PICTURE = ['heic', 'heif', 'avif'];
const FILE_CARD_MODEL = ['blend', 'stl', 'obj', 'gltf', 'glb'];
const FILE_LINK_EXTS = FILE_CARD_SOUND.concat(FILE_CARD_VIDEO, ['pdf', 'txt', 'md', 'json'], FILE_CARD_ARCHIVE, FILE_CARD_PICTURE, FILE_CARD_MODEL);
// An address (a web address, or a file on this server) whose path ends in one of
// the kinds, with any query after it. Matched on the escaped message text. The
// path must END there (the desktop's file_urls): `a.mp4x` or `a.mp4/b` is no file.
const FILE_LINK_RE = new RegExp(
  '((?:https?:\\/\\/[^\\s<]+|\\/uploads\\/[^\\s<]+)\\.(' + FILE_LINK_EXTS.map((e) => e.replace(/\./g, '\\.')).join('|') + ')(?:\\?[^\\s<]*)?)(?![A-Za-z0-9_\\/-])',
  'gi'
);
// The same for a picture, drawn as one: its path must end there too (the desktop's is_image_url), so
// an address on a site named like `www.webpages.example` is a link, not a picture cut short.
const IMAGE_LINK_RE = /((?:https?:\/\/[^\s<]+|\/uploads\/[^\s<]+)\.(?:png|jpe?g|gif|webp)(?:\?[^\s<]*)?)(?![A-Za-z0-9_\/-])/gi;

// What a video or a sound card says when this browser cannot play it.
const FILE_VIDEO_CANNOT_PLAY = i18n.t('chat.message.video_cannot_play');
const FILE_SOUND_CANNOT_PLAY = i18n.t('chat.message.sound_cannot_play');

/** `s` with the five escapes esc() writes turned back into their characters. */
function fileUnescape(s) {
  return String(s == null ? '' : s)
    .replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&amp;/g, '&');
}

/**
 * The name a file's address is shown under: its last path part, without its query, and without
 * the time the server put in front of the name it stores (`1760000000000_WH40K_Marriah_Carey.mp4`
 * shows as `WH40K_Marriah_Carey.mp4`; a name that would then start with a dot is kept whole), with
 * `%20` and the like read as what they spell. `address` is plain text (not escaped). The desktop
 * app's twin: src/gui/pages/chat/public_files.rs `shown_name`.
 */
function fileCardName(address) {
  const last = String(address == null ? '' : address).split(/[?#]/)[0].split('/').pop() || '';
  // The server's time, then its 128 random bits (BUG-282), taken off the name shown.
  const bare = last.replace(/^\d+_(?!\.)(?=.)/, '').replace(/^[0-9a-f]{32}_(?!\.)(?=.)/, '');
  let name = bare || last || 'file';
  try { name = decodeURIComponent(name); } catch (e) { /* not percent-encoded text: as it stands */ }
  return name;
}

/** Is `address` (plain text) a file on this server, `/uploads/...` on this page's own origin? */
function fileOnThisServer(address) {
  try {
    const here = typeof location !== 'undefined' && location && location.origin ? String(location.origin) : '';
    if (!here) return false;
    const u = new URL(String(address), here);
    return u.origin === here && u.pathname.startsWith('/uploads/');
  } catch (e) {
    return false;
  }
}

/**
 * A file's card, for its address `url` as it stands in the ESCAPED message text, and `ext` its kind.
 * The name, the size, the caution and the note are empty lines written with textContent later.
 */
function fileCardHtml(url, ext) {
  const kind = String(ext || '').toLowerCase();
  const address = fileUnescape(url);
  const name = esc(fileCardName(address));
  const sound = FILE_CARD_SOUND.includes(kind);
  const video = FILE_CARD_VIDEO.includes(kind);
  const what = sound ? 'sound' : video ? 'video' : 'document';
  // A video on this server has its poster picture beside it (rung 2, /shared/video-poster.js
  // posterUrlOf): named on the card, and put on its player once the card is on screen
  // (filePosterWatch). Never a video on another website (nothing is fetched there before a click).
  const posterAt = video && fileOnThisServer(address) && typeof window !== 'undefined' && window.HosVideoPoster ? window.HosVideoPoster.posterUrlOf(address) : null;
  const poster = posterAt ? ` data-file-poster="${esc(posterAt)}"` : '';
  const head = `<div class="file-card${sound || video ? ' file-card-media' : ''}" data-file-url="${url}" data-file-name="${name}" data-file-kind="${what}"${poster}>`;
  // Its type, just before its name, always (fileBadgeSlotHtml): the drawing, word and colour that
  // took the place of the card's old emoji icon.
  const info = '<div class="file-info">'
    + `<div class="file-title">${fileBadgeSlotHtml(fileCardName(address), null)}<div class="file-name">${name}</div></div>`
    + '<div class="file-size"></div>'
    + '<div class="file-caution" hidden></div>'
    + (sound || video ? '<div class="file-note" hidden></div>' : '')
    + '</div>';
  const download = `<a href="${url}" download="${name}" target="_blank" rel="noopener" class="file-download">${lineWord(() => i18n.t('nav.download'))}</a>`;
  if (sound || video) {
    // A sound on this server is read before its player is pressed (its length), never another
    // website before a click. A VIDEO is never read before Play (2026-11-06, the inline player:
    // "Can we make the videos show in chat and playable in chat?"): preload="none" on every one, so
    // a chat full of videos fetches nothing as it loads (`metadata` read part of every video row).
    // It plays inline (playsinline: a phone does not take it full screen), one at a time
    // (fileMediaOnePlaying). Its poster picture, made when it was posted, is set once the card is
    // on screen (filePosterWatch; docs/design/media-player.md, "Rung 2: the poster picture"); a
    // video from before keeps the player's own black box. The desktop app's twin:
    // chat/inline_video.rs.
    const preload = fileOnThisServer(address) ? 'metadata' : 'none';
    const player = sound
      ? `<audio controls preload="${preload}" src="${url}"></audio>`
      : `<video controls playsinline preload="none" src="${url}"></video>`;
    return head + player + info + download + '</div>';
  }
  return head + info + download + '</div>';
}

// ── A file's type, always (2026-10-17) ──
// The operator: "highlight the file type so people ALWAYS know what file type they're looking
// at ... protect people inexperienced with technology and possibly illiterate people." Every file
// the chat shows (a public file's card, a private file's card, a device-to-device row, the attach
// step) has a badge just before its name: a drawing, a word and a colour (/shared/file-risk.js
// HosFileRisk.badgeHtml, styled by /shared/file-badge.css; the desktop app's
// gui/widgets/file_badge.rs). It is drawn in a slot that holds only the badge, so it can be drawn
// again: the moment the list of kinds is in (before that it is a plain grey "File"), and with the
// file's first bytes once they are known (a private file opened, a big file arrived, a file picked
// to send), which turns a file named like a picture over the bytes of a program red.

// The words a badge slot was last asked to show: slot -> {name, head}. A slot asked again before
// the list is in shows the newest.
const fileBadgeWanted = new WeakMap();

/**
 * A badge slot's HTML for a file named `name` (plain text), its first bytes `head` or null;
 * `cls`: a further class for the slot (a fixed word, never text from a message).
 */
function fileBadgeSlotHtml(name, head, cls) {
  const R = typeof window !== 'undefined' ? window.HosFileRisk : null;
  const badge = R && typeof R.badgeHtml === 'function' ? R.badgeHtml(String(name == null ? '' : name), head || null) : '';
  return '<span class="file-badge-slot' + (cls ? ' ' + cls : '') + '">' + badge + '</span>';
}

/**
 * Draw the badge of a file named `name` (plain text; its first bytes `head`, a Uint8Array, or null)
 * into `slot`, an element holding only its badge (HosFileRisk.badgeHtml escapes every text in it).
 * Drawn now, and again the moment the list of kinds is in when it is not yet.
 */
function fileBadgeFill(slot, name, head) {
  const R = typeof window !== 'undefined' ? window.HosFileRisk : null;
  if (!slot || !R || typeof R.badgeHtml !== 'function') return;
  const want = { name: String(name == null ? '' : name), head: head || null };
  fileBadgeWanted.set(slot, want);
  slot.innerHTML = R.badgeHtml(want.name, want.head);
  if (R.ready()) return;
  Promise.resolve(R.load()).then(() => {
    const w = fileBadgeWanted.get(slot);
    if (w && R.ready()) slot.innerHTML = R.badgeHtml(w.name, w.head);
  }).catch(() => { /* no list: the grey "File" stays */ });
}

/** A size in words for a card ("3.2 MB"), as a private file's card says it (chat-dms.js). */
function fileSizeWords(n) {
  if (typeof _fmtBytes === 'function') return _fmtBytes(n);
  return Number(n) + ' B';
}

// The words a caution line was last asked to say: line -> {name, head}. A line asked
// again before the list is in says the newest (a private file's Save asks with its bytes).
const fileCautionWanted = new WeakMap();

/** Write the checker's answer `a` into a caution line (textContent only), or hide the line. */
function fileCautionWrite(line, a) {
  line.textContent = a ? a.words : '';
  line.hidden = !a;
  if (a && a.disguised) line.classList.add('disguised');
  else line.classList.remove('disguised');
}

/**
 * Say under a file what kind of thing it is when it deserves a word (/shared/file-risk.js):
 * a program, a script, an archive, a file named like one kind over the bytes of another. `line`
 * is the card's `.file-caution` element, `name` the file's name and `head` its first bytes (a
 * Uint8Array) when they are known, else null. When the list is not in yet, the line is filled
 * the moment it is. Answers the checker's answer now, or null.
 */
function fileCautionFill(line, name, head) {
  const R = typeof window !== 'undefined' ? window.HosFileRisk : null;
  if (!line || !R || typeof R.assess !== 'function') return null;
  fileCautionWanted.set(line, { name: String(name == null ? '' : name), head: head || null });
  if (!R.ready()) {
    Promise.resolve(R.load()).then(() => {
      const w = fileCautionWanted.get(line);
      if (w && R.ready()) fileCautionWrite(line, R.assess(w.name, w.head));
    }).catch(() => { /* no list: no word */ });
    return null;
  }
  const a = R.assess(String(name == null ? '' : name), head || null);
  fileCautionWrite(line, a);
  return a;
}

/** The cards in a drawn row (or any element holding formatBody's HTML). */
const FILE_CARD_SELECTOR = '.file-card[data-file-url]';

/**
 * Fill each file card under `root` once it is drawn: its caution, by its name, and its size, read
 * with a HEAD request ONLY for a file on this server (another website is never contacted before a
 * click). Written with textContent.
 */
function fillFileCards(root) {
  if (!root || typeof root.querySelectorAll !== 'function') return;
  for (const card of Array.from(root.querySelectorAll(FILE_CARD_SELECTOR))) fillFileCard(card);
}

// ── A video's poster picture, once its card is on screen (rung 2, 2026-11-06) ──
// docs/design/media-player.md, "Rung 2: the poster picture". A video card on this server names its
// poster picture (`data-file-poster`, fileCardHtml); its <video> gets `poster="..."` only when the
// card comes within a screen's height of the view, so a chat full of videos fetches only the
// pictures of the cards near the screen, like a small picture each, and never the videos
// (preload="none" stays). A browser without an IntersectionObserver sets it at once. A video
// posted before poster pictures answers 404 there, and its player shows its own black box.
let filePosterSeen = null;

/** Put a card's poster picture on its player (once). */
function filePosterShow(card) {
  const at = card && card.dataset ? card.dataset.filePoster : '';
  const player = at && typeof card.querySelector === 'function' ? card.querySelector('video') : null;
  if (!player || player.getAttribute('poster')) return;
  player.setAttribute('poster', at);
}

/** The IntersectionObserver's answer: a card near the screen gets its poster picture, and is let go. */
function filePosterNear(entries) {
  for (const entry of entries || []) {
    if (!entry || !entry.isIntersecting || !entry.target) continue;
    filePosterShow(entry.target);
    if (filePosterSeen) { try { filePosterSeen.unobserve(entry.target); } catch (e) { /* not watched */ } }
  }
}

/** Watch a video card that names a poster picture until it is near the screen. */
function filePosterWatch(card) {
  if (!card || !card.dataset || !card.dataset.filePoster) return;
  if (typeof IntersectionObserver !== 'function') { filePosterShow(card); return; }
  if (!filePosterSeen) filePosterSeen = new IntersectionObserver(filePosterNear, { rootMargin: '100% 0px' });
  filePosterSeen.observe(card);
}

function fillFileCard(card) {
  if (!card || !card.dataset || card.dataset.fileFilled === '1') return;
  card.dataset.fileFilled = '1';
  // A card drawn again for the video in the dock (its channel opened again): its line takes the
  // new player's place, and the docked video goes back there once it is in view.
  const line = fileDock ? fileDock.adopt(card) : null;
  if (line && fileMediaSeen && fileDock.line() === line) fileMediaSeen.observe(line);
  filePosterWatch(card);
  // Its type, drawn again once the list of kinds is in (by its name: nothing is read before a click).
  fileBadgeFill(card.querySelector('.file-badge-slot'), card.dataset.fileName || '', null);
  fileCautionFill(card.querySelector('.file-caution'), card.dataset.fileName || '', null);
  const address = card.dataset.fileUrl || '';
  const size = card.querySelector('.file-size');
  if (!size || !fileOnThisServer(address) || typeof fetch !== 'function') return;
  Promise.resolve(fetch(address, { method: 'HEAD' })).then((res) => {
    const said = res && res.ok && res.headers && typeof res.headers.get === 'function' ? res.headers.get('content-length') : null;
    const n = said == null || said === '' ? NaN : Number(said);
    if (Number.isFinite(n) && n >= 0) size.textContent = fileSizeWords(n);
  }).catch(() => { /* no size: the line stays empty */ });
}

/**
 * A video or a sound in a file card that this browser cannot play: its card says so and the empty
 * player goes. Heard on the messages' container in the CAPTURE phase (a media element's `error`
 * and `loadedmetadata` do not bubble): an `error`, or a video whose picture has no width once its
 * details are read (a video track the browser cannot decode, with only its sound left).
 */
function fileMediaTrouble(e) {
  const media = e && e.target;
  const tag = media && media.tagName ? String(media.tagName).toLowerCase() : '';
  if (tag !== 'video' && tag !== 'audio') return;
  if (e.type === 'loadedmetadata' && !(tag === 'video' && media.videoWidth === 0)) return;
  const card = typeof media.closest === 'function' ? media.closest('.file-card-media') : null;
  if (!card) return;
  const note = card.querySelector('.file-note');
  if (note) {
    note.textContent = tag === 'video' ? FILE_VIDEO_CANNOT_PLAY : FILE_SOUND_CANNOT_PLAY;
    note.hidden = false;
  }
  media.hidden = true;
}

// ── One player at a time, and none playing off screen (2026-11-06) ──
// The chat's videos play inline in their cards. Starting one pauses the one that played before, so
// a chat full of videos never plays two at once (a sound counts too: one thing at a time). A playing
// VIDEO scrolled out of view moves into the dock at the top right of the list, the same element
// playing on (rung 3, /shared/video-dock.js); a sound, or a video where the dock is not loaded, is
// paused (an IntersectionObserver, where the browser has one). The desktop app's twin:
// src/gui/pages/chat/inline_video.rs and video_dock.rs. Heard in the CAPTURE phase on the
// containers, as `error` is above: `play` and `pause` do not bubble.
let fileMediaPlaying = null;
let fileMediaSeen = null;
let fileDock = null;

/** The chat's video dock (/shared/video-dock.js), made the first time a video goes into it. */
function fileVideoDock() {
  if (fileDock || typeof window === 'undefined' || !window.HosVideoDock) return fileDock;
  const messages = document.getElementById('messages');
  fileDock = window.HosVideoDock.create({
    document,
    host: document.getElementById('chat-area') || document.body,
    messages,
    i18n: window.i18n,
    narrow: () => !!(window.matchMedia && window.matchMedia('(max-width: 640px)').matches),
    // Go to message: its channel, when another is open.
    onGoTo: (origin) => { if (origin && origin.channel && origin.channel !== activeChannel) switchChannel(origin.channel); },
    findCard: (url) => (messages ? Array.from(messages.querySelectorAll(FILE_CARD_SELECTOR)).find((c) => c.dataset && c.dataset.fileUrl === url) : null) || null,
    // Back in its card (scrolled back, or Go to message): its line no longer watched, the video
    // watched again while it plays, so a scroll away docks it again.
    onBack: (video, line) => {
      if (!fileMediaSeen) return;
      try { fileMediaSeen.unobserve(line); } catch (e) { /* not watched */ }
      if (video && !video.paused) fileMediaSeen.observe(video);
    },
  });
  if (typeof window.addEventListener === 'function') window.addEventListener('resize', () => fileDock.place());
  return fileDock;
}

/**
 * A playing video in a card of the channel's messages, scrolled out of view: into the dock, the
 * same element (/shared/video-dock.js), its card's line watched for coming back. False when it is
 * not one (a sound, a paused one, the thread panel's, a DM's, no dock), which is paused as before.
 */
function fileDockTake(media) {
  const tag = media && media.tagName ? String(media.tagName).toLowerCase() : '';
  if (tag !== 'video' || media.paused || media.ended) return false;
  const card = typeof media.closest === 'function' ? media.closest('.file-card-media') : null;
  const messages = document.getElementById('messages');
  if (!card || !messages || messages.dataset.ctx === 'dm' || typeof messages.contains !== 'function' || !messages.contains(card)) return false;
  const dock = fileVideoDock();
  if (!dock) return false;
  const ch = channelList.find((c) => c.id === activeChannel);
  const channel = '#' + (ch ? ch.name : activeChannel);
  const line = dock.take(media, card, { channel: activeChannel }, window.i18n ? i18n.t('chat_video_dock.from_here', { channel }) : channel);
  if (!line) return false;
  if (fileMediaSeen) { try { fileMediaSeen.unobserve(media); } catch (e) { /* not watched */ } fileMediaSeen.observe(line); }
  return true;
}

/** The IntersectionObserver's answer: a playing video out of view goes into the dock (any other
 *  player is paused), and a docked video's line back in view gives it back (watched again: onBack). */
function fileMediaOffScreen(entries) {
  for (const entry of entries || []) {
    const el = entry && entry.target;
    if (!el) continue;
    if (el.classList && el.classList.contains('file-video-away')) {
      if (entry.isIntersecting && fileDock && fileDock.line() === el) fileDock.giveBack();
      continue;
    }
    if (entry.isIntersecting || typeof el.pause !== 'function') continue;
    if (fileDockTake(el)) continue;
    el.pause();
  }
}

/** A file card's player started: the one that played before is paused, and this one is watched. */
function fileMediaOnePlaying(e) {
  const media = e && e.target;
  const tag = media && media.tagName ? String(media.tagName).toLowerCase() : '';
  if (tag !== 'video' && tag !== 'audio') return;
  const card = typeof media.closest === 'function' ? media.closest('.file-card-media') : null;
  if (!card) return;
  // The one before pauses; when it is the docked one, the dock closes too and it goes back into
  // its card, paused (rung 3: the new one plays inline).
  if (fileMediaPlaying && fileMediaPlaying !== media) {
    if (fileDock && fileDock.held() === fileMediaPlaying) {
      const line = fileDock.line();
      if (line && fileMediaSeen) { try { fileMediaSeen.unobserve(line); } catch (e) { /* not watched */ } }
      fileDock.close();
    } else if (typeof fileMediaPlaying.pause === 'function') fileMediaPlaying.pause();
  }
  fileMediaPlaying = media;
  if (!fileMediaSeen && typeof IntersectionObserver === 'function') fileMediaSeen = new IntersectionObserver(fileMediaOffScreen, { threshold: 0 });
  if (fileMediaSeen) fileMediaSeen.observe(media);
}

/** A file card's player paused or ended: no longer watched (a paused one off screen costs nothing). */
function fileMediaStopped(e) {
  const media = e && e.target;
  if (!media) return;
  if (fileMediaSeen) { try { fileMediaSeen.unobserve(media); } catch (err) { /* never watched */ } }
  if (fileMediaPlaying === media && e.type === 'ended') fileMediaPlaying = null;
}

/** Hear the file cards' players under `container` (the messages, the thread panel). */
function listenForFileTrouble(container) {
  if (!container || typeof container.addEventListener !== 'function') return;
  container.addEventListener('error', fileMediaTrouble, true);
  container.addEventListener('loadedmetadata', fileMediaTrouble, true);
  container.addEventListener('play', fileMediaOnePlaying, true);
  container.addEventListener('pause', fileMediaStopped, true);
  container.addEventListener('ended', fileMediaStopped, true);
}
listenForFileTrouble(document.getElementById('messages'));
listenForFileTrouble(document.getElementById('thread-panel-messages'));

// ── A members-only room's files (BUG-282, 2026-11-07) ──
// The relay serves a file posted in a room that does not read at Anyone only to that room's
// readers (src/relay/upload_rooms.rs). A picture, a player or a Download link cannot send a header,
// so the page asks for the room's ticket once (POST /api/uploads/room-ticket, with this session's
// upload token in its header, never in an address) and adds it, ?t=, to the address of every
// /uploads/ file the room's messages show, as each one is drawn or set later (a poster picture, a
// picture clicked open), through one watcher on the message lists. A ticket says when it runs out
// and is asked for again a minute before then; the desktop app sends the upload token instead.
const roomFileTickets = new Map(); // room -> { ticket, until (ms), asking }

/** The ticket for the open room's files, or null: none needed (the room reads at Anyone, a DM, a
 *  group, the scratch pad), or not here yet (then it is asked for, and the lists redrawn with it). */
function roomFileTicket() {
  if (activeDmPartner || isScratchPad() || (typeof activeP2pGroup !== 'undefined' && activeP2pGroup) || window.activeOrgChat) return null;
  const room = activeChannel;
  const ch = channelList.find((c) => c.id === room);
  const read = window.HosChatAccess ? HosChatAccess.readLevel(ch && ch.read_level) : 'members';
  if (read === 'anyone') return null;
  const held = roomFileTickets.get(room);
  if (held && held.ticket && held.until - 60000 > Date.now()) return held.ticket;
  if (!(held && held.asking) && myUploadToken) {
    roomFileTickets.set(room, { ticket: held && held.ticket, until: held ? held.until : 0, asking: true });
    fetch('/api/uploads/room-ticket', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', 'X-Upload-Token': myUploadToken },
      body: JSON.stringify({ channel: room }),
    })
      .then((r) => (r.ok ? r.json() : null))
      .then((d) => {
        if (!d || !d.ticket) { roomFileTickets.delete(room); return; }
        roomFileTickets.set(room, { ticket: d.ticket, until: Date.now() + (d.expires_in_s || 3600) * 1000, asking: false });
        if (room === activeChannel) ticketRoomFileLists();
      })
      .catch(() => roomFileTickets.delete(room));
  }
  return held && held.ticket && held.until > Date.now() ? held.ticket : null;
}

/** `address` with the room's ticket, when it is one of this server's /uploads/ files without one. */
function withRoomTicket(address, ticket) {
  if (!ticket || typeof address !== 'string') return address;
  let u;
  try { u = new URL(address, location.href); } catch (e) { return address; }
  if (u.origin !== location.origin || !u.pathname.startsWith('/uploads/') || u.searchParams.has('t')) return address;
  u.searchParams.set('t', ticket);
  return u.origin === location.origin && !/^https?:/i.test(address) ? u.pathname + u.search + u.hash : u.href;
}

/** The message lists a room's files are drawn in. */
function ticketRoomFileLists() {
  for (const id of ['messages', 'thread-panel-messages']) ticketRoomFiles(document.getElementById(id));
}

const ROOM_FILE_ATTRS = ['src', 'href', 'poster', 'data-img-url'];

/** Give every /uploads/ address under `root` the open room's ticket. */
function ticketRoomFiles(root) {
  if (!root || typeof root.querySelectorAll !== 'function') return;
  const found = root.querySelectorAll('[src*="/uploads/"],[href*="/uploads/"],[poster*="/uploads/"],[data-img-url*="/uploads/"]');
  // A room with no files shown asks for no ticket.
  if (!found.length) return;
  const ticket = roomFileTicket();
  if (!ticket) return;
  for (const el of found) {
    for (const a of ROOM_FILE_ATTRS) {
      const v = el.getAttribute(a);
      const w = v && withRoomTicket(v, ticket);
      if (w && w !== v) el.setAttribute(a, w);
    }
  }
}

if (typeof MutationObserver === 'function') {
  const watchRoomFiles = new MutationObserver(() => ticketRoomFileLists());
  for (const id of ['messages', 'thread-panel-messages']) {
    const el = document.getElementById(id);
    if (el) watchRoomFiles.observe(el, { childList: true, subtree: true, attributes: true, attributeFilter: ROOM_FILE_ATTRS });
  }
}

function formatBody(text, fromKey) {
  // A poster below verified on this server: links, pictures and files stay plain words
  // (chat-access.js; the desktop app draws them the same, src/gui/pages/chat/access.rs).
  const plainLinks = typeof posterShowsLinks === 'function' && !posterShowsLinks(fromKey);
  // Step 1: Extract code blocks BEFORE escaping (they get special treatment).
  const codeBlocks = [];
  const CODE_PLACEHOLDER = '\x00CB';
  let processedText = text.replace(/```(\w*)\n?([\s\S]*?)```/g, (match, lang, code) => {
    codeBlocks.push({ lang: lang || '', code: code.replace(/\n$/, '') });
    return CODE_PLACEHOLDER + (codeBlocks.length - 1) + CODE_PLACEHOLDER;
  });

  // Links (/shared/message-links.js, the desktop app's rules): a named link is its words, then the
  // site it opens beside them (where links stay plain words, its whole address); an address on its
  // own is itself. Each is set aside behind a placeholder until the markdown below is done, so a
  // `__`, `*` or `@` in an address stays part of it. A picture's or a file's own address waits for
  // step 3.
  const links = [];
  const holdLink = (html) => '\x00LK' + (links.push(html) - 1) + '\x00LK';
  const linkHtml = (url, words) => `<a href="${esc(url)}" target="_blank" rel="noopener" style="color:var(--accent)">${esc(words)}</a>`;
  processedText = HosMessageLinks.parts(processedText).map((p) => {
    if (typeof p === 'string') return p;
    if (plainLinks) return p.words ? p.words + ' (' + holdLink(esc(p.url)) + ')' : holdLink(esc(p.url));
    if (p.words) return holdLink(linkHtml(p.url, p.words) + ` <span class="link-site">(${esc(p.site)})</span>`);
    return p.url.search(IMAGE_LINK_RE) !== -1 || p.url.search(FILE_LINK_RE) !== -1 ? p.url : holdLink(linkHtml(p.url, p.url));
  }).join('');

  // Step 2: Escape HTML for the non-code parts.
  let safe = esc(processedText);

  // Step 3: File URLs → file cards (fileCardHtml): a sound or a video with its
  // player, any other file kind with its icon, each with its name and Download.
  // Each card is set aside behind a placeholder until the markdown below is done,
  // so `__`, `*` or `@` in a file's name or address never reaches inside it.
  const fileCards = [];
  const FILE_CARD_PLACEHOLDER = '\x00FC';
  if (!plainLinks) safe = safe.replace(FILE_LINK_RE, (match, url, ext) => {
    fileCards.push(fileCardHtml(url, ext));
    return FILE_CARD_PLACEHOLDER + (fileCards.length - 1) + FILE_CARD_PLACEHOLDER;
  });

  // Image URLs → collapsed image placeholders, set aside like the links: `__` or `@name` in a
  // picture's address broke it in two until 2026-12-22, and the picture never loaded.
  if (!plainLinks) safe = safe.replace(IMAGE_LINK_RE, (match, url) => holdLink(
    '<span class="img-placeholder" data-img-url="' + url + '">' + hosIcon('image', 14) + ' ' + lineWord(() => i18n.t('chat.message.image_click')) + '</span>'));

  // Step 4: Markdown formatting.
  // __bold__ or **bold**
  safe = safe.replace(/__(.+?)__/g, '<strong>$1</strong>');
  safe = safe.replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>');
  // *italic* or _italic_ (single, not inside words)
  safe = safe.replace(/\*(.+?)\*/g, '<em>$1</em>');
  // ~~strikethrough~~
  safe = safe.replace(/~~(.+?)~~/g, '<del>$1</del>');
  // `inline code` (but not inside code blocks)
  safe = safe.replace(/`([^`\n]+)`/g, '<code>$1</code>');

  // @mentions, highlight usernames. The data-mention carries the raw name so a
  // delegated click handler (see the #messages listener) can open that user,
  // matching native (native opens the user's modal on mention click).
  // Before the list of people has come, each is taken at its longest.
  const me = HosNames.folded(myName || '');
  const listed = Object.keys(peerData).length > 0;
  for (const m of HosNames.mentions(safe, (n) => !listed || n === me || goesByHere(n)).reverse()) {
    const cls = HosNames.folded(m.name) === me ? 'mention mention-me' : 'mention';
    safe = safe.slice(0, m.start) + `<span class="${cls}" data-mention="${esc(m.name)}">@${esc(m.name)}</span>` + safe.slice(m.end);
  }

  // Step 5: Process line-level formatting (quotes, lists).
  const lines = safe.split('\n');
  let result = [];
  let quoteLines = [];
  let listItems = [];

  function flushQuote() {
    if (quoteLines.length > 0) {
      const full = quoteLines.join('<br>');
      const plainLen = quoteLines.join(' ').length;
      if (plainLen > 120 || quoteLines.length > 2) {
        // The first line's words, without their markup: cut inside a tag, or before its end, the
        // markup would run on over what follows.
        const previewWords = quoteLines[0].replace(/<[^>]*>/g, '');
        const previewText = previewWords.slice(0, 80).replace(/&[^;]*$/, '') + (previewWords.length > 80 || quoteLines.length > 1 ? '…' : '');
        result.push(
          '<div class="quote-block" ' + hosOn.attr('click', 'this.classList.toggle(\'expanded\')') + '>' +
            '<span class="quote-preview">' + previewText +
              '<span class="quote-expand">▸ ' + lineWord(() => i18n.t('chat.message.show_more')) + '</span>' +
            '</span>' +
            '<span class="quote-full">' + full +
              '<br><span class="quote-expand">▴ ' + lineWord(() => i18n.t('chat.message.show_less')) + '</span>' +
            '</span>' +
          '</div>'
        );
      } else {
        result.push('<div class="quote-block">' + full + '</div>');
      }
      quoteLines = [];
    }
  }

  function flushList() {
    if (listItems.length > 0) {
      result.push('<ul class="md-list">' + listItems.map(li => '<li>' + li + '</li>').join('') + '</ul>');
      listItems = [];
    }
  }

  for (const line of lines) {
    if (line.startsWith('&gt; ')) {
      flushList();
      quoteLines.push(line.substring(5));
    } else if (/^[-*] /.test(line)) {
      flushQuote();
      listItems.push(line.substring(2));
    } else {
      flushQuote();
      flushList();
      result.push(line);
    }
  }
  flushQuote();
  flushList();

  // A quote or a list is a block of its own, so the line break after it would draw an empty line
  // under it (the body keeps its line breaks, white-space: pre-wrap); native has none. At this
  // point the only </div> and </ul> in the text are the quotes' and lists' own: everything the
  // person wrote is escaped, and code and file cards are still placeholders.
  safe = result.join('\n').replace(/(<\/div>|<\/ul>)\n/g, '$1');

  // Step 6: Restore code blocks with styled rendering.
  safe = safe.replace(new RegExp(CODE_PLACEHOLDER.replace(/\0/g, '\\0') + '(\\d+)' + CODE_PLACEHOLDER.replace(/\0/g, '\\0'), 'g'), (match, idx) => {
    const block = codeBlocks[parseInt(idx)];
    if (!block) return match;
    const escapedCode = esc(block.code);
    const langLabel = block.lang ? `<span class="code-lang">${esc(block.lang)}</span>` : '';
    return `<div class="code-block-wrapper">${langLabel}<button class="code-copy" ${hosOn.attr('click', `copyCodeBlock(this)`)}>${hosIcon('copy', 14)} ${lineWord(() => i18n.t('chat.code_copy'))}</button><pre><code>${escapedCode}</code></pre></div>`;
  });
  // And the links, and the file cards set aside in step 3 (a long quote's short preview may hold
  // only part of one: that part goes, and the whole of it shows in the quote's full text).
  safe = safe.replace(/\x00LK(\d+)\x00LK/g, (match, idx) => links[parseInt(idx, 10)] || '')
    .replace(/\x00FC(\d+)\x00FC/g, (match, idx) => fileCards[parseInt(idx, 10)] || '')
    .replace(/\x00(?:FC|LK)\d*/g, '');

  // Step 7: with the protected setup on, pictures and files from someone who is
  // not a friend are not shown at all, one line in place of each (10h,
  // chat-protected.js). Only when the caller says who wrote it.
  if (fromKey && typeof protectedBodyHtml === 'function') safe = protectedBodyHtml(safe, fromKey);

  return safe;
}

/**
 * Format todo-channel messages from Heron bot.
 * Detects [ACTIVE], [COMPLETED], [INACTIVE] section markers and renders
 * them as collapsible <details> elements with color-coded backgrounds.
 */
function formatTodoMessage(text) {
  const sectionRegex = /\[(ACTIVE|COMPLETED|INACTIVE)\]/g;
  const parts = [];
  let lastIndex = 0;
  let match;
  const matches = [];

  while ((match = sectionRegex.exec(text)) !== null) {
    matches.push({ type: match[1], index: match.index, end: match.index + match[0].length });
  }

  if (matches.length === 0) return null; // Not a todo message

  // Text before first section
  const preamble = text.substring(0, matches[0].index).trim();
  if (preamble) {
    parts.push('<div style="margin-bottom:var(--space-md);">' + esc(preamble) + '</div>');
  }

  for (let i = 0; i < matches.length; i++) {
    const m = matches[i];
    const nextStart = (i + 1 < matches.length) ? matches[i + 1].index : text.length;
    const sectionContent = text.substring(m.end, nextStart).trim();
    const cssClass = 'todo-' + m.type.toLowerCase();
    const label = m.type === 'ACTIVE' ? i18n.t('chat.todo.active') : m.type === 'COMPLETED' ? i18n.t('chat.todo.completed') : i18n.t('chat.todo.inactive');
    const icon = m.type === 'ACTIVE' ? '🔵' : m.type === 'COMPLETED' ? hosIcon('check', 14) : hosIcon('dot-red', 10);
    parts.push(
      '<details class="todo-section ' + cssClass + '" open>' +
        '<summary>' + icon + ' ' + esc(label) + '</summary>' +
        '<div class="todo-items">' + esc(sectionContent) + '</div>' +
      '</details>'
    );
  }

  return parts.join('');
}

// The Copy button on a code block in a message (was an inline onclick): copies the code, says
// so for a moment, then reads Copy again.
function copyCodeBlock(btn) {
  navigator.clipboard.writeText(btn.parentElement.querySelector('code').textContent);
  btn.innerHTML = '✓ ' + (window.i18n ? i18n.html('chat.code_copied') : '');
  setTimeout(() => { btn.innerHTML = hosIcon('copy', 14) + ' ' + (window.i18n ? i18n.html('chat.code_copy') : ''); }, 1500);
}

// Your public key under your name in the sidebar (was an inline onclick): a press copies it, and
// it shows in the accent colour for a moment.
function copyMyKeyDisplay(el) {
  navigator.clipboard.writeText(el.textContent).then(() => {
    el.style.color = 'var(--accent)';
    setTimeout(() => { el.style.color = ''; }, 800);
  });
}

function shortKey(hex) {
  if (!hex) return '???';
  return hex.substring(0, 8) + '…';
}

function esc(str) {
  const d = document.createElement('div');
  d.textContent = str || '';
  return d.innerHTML.replace(/'/g, '&#39;').replace(/"/g, '&quot;');
}

// ── Identicon Generator ──
// Creates a 5x5 symmetric pixel art from a hex key string.
// WHY: Visual identity at a glance, unique per key, no upload needed.
const identiconCache = {};
function generateIdenticon(hexKey, size) {
  size = size || 24;
  const cacheKey = hexKey + ':' + size;
  if (identiconCache[cacheKey]) return identiconCache[cacheKey];

  const canvas = document.createElement('canvas');
  canvas.width = size;
  canvas.height = size;
  const ctx = canvas.getContext('2d');

  // Parse first 15 bytes from hex for the 5x5 grid (only need half, mirror for symmetry).
  const bytes = [];
  for (let i = 0; i < 30 && i < hexKey.length; i += 2) {
    bytes.push(parseInt(hexKey.substr(i, 2), 16) || 0);
  }

  // Color from bytes 0-2 (ensure visible on dark bg by keeping values 80-220).
  const r = 80 + (bytes[0] % 140);
  const g = 80 + (bytes[1] % 140);
  const b = 80 + (bytes[2] % 140);
  const color = `rgb(${r},${g},${b})`;
  const bg = '#1a1a1a';

  const cellSize = size / 5;
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, size, size);
  ctx.fillStyle = color;

  // 5x5 grid, horizontally symmetric (columns 0-2 mirror to 4-2).
  for (let row = 0; row < 5; row++) {
    for (let col = 0; col < 3; col++) {
      const byteIdx = 3 + row * 3 + col;
      if (byteIdx < bytes.length && bytes[byteIdx] % 2 === 0) {
        ctx.fillRect(col * cellSize, row * cellSize, cellSize, cellSize);
        // Mirror: column 4-col.
        if (col < 2) {
          ctx.fillRect((4 - col) * cellSize, row * cellSize, cellSize, cellSize);
        }
      }
    }
  }

  const dataUrl = canvas.toDataURL();
  identiconCache[cacheKey] = dataUrl;
  return dataUrl;
}

