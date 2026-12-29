// ── chat-dms.js ───────────────────────────────────────────────────────────
// DM state, conversation list, and DM message rendering, and how a file in a
// private conversation (a DM or a P2P group) is drawn (10k, privateFileHtml).
// Depends on: app.js (ws, myKey, myName, activeChannel, esc, formatBody,
//   appendMessage, formatTime, generateIdenticon, shortKey, switchChannel,
//   renderChannelList, fillFileCards, fileCautionFill)
// chat-ui.js (isMobile, closeSidebars, switchSidebarTab)
// crypto.js (pqParseFileMarker, pqDecryptFile), chat-protected.js
//   (protectedHidesPicturesFrom, protectedPictureHiddenHtml)
// ─────────────────────────────────────────────────────────────────────────

// ── DM State ──
let activeDmPartner = null; // Public key of active DM partner, or null for channel view.
let activeDmPartnerName = '';
let dmConversations = []; // Array of { partner_key, partner_name, last_message, last_timestamp, unread_count }

function upsertDmConversation(partnerKey, partnerName, lastMessage, lastTimestamp, incoming) {
  if (!partnerKey) return;
  const idx = dmConversations.findIndex(c => c.partner_key === partnerKey);
  if (idx >= 0) {
    const row = dmConversations[idx];
    row.partner_name = partnerName || row.partner_name;
    row.last_message = String(lastMessage || row.last_message || '');
    row.last_timestamp = Number(lastTimestamp || row.last_timestamp || Date.now());
    if (incoming && activeDmPartner !== partnerKey) {
      row.unread_count = Number(row.unread_count || 0) + 1;
    }
  } else {
    dmConversations.push({
      partner_key: partnerKey,
      partner_name: partnerName || shortKey(partnerKey),
      last_message: String(lastMessage || ''),
      last_timestamp: Number(lastTimestamp || Date.now()),
      unread_count: (incoming && activeDmPartner !== partnerKey) ? 1 : 0,
    });
  }
  dmConversations.sort((a, b) => Number(b.last_timestamp || 0) - Number(a.last_timestamp || 0));
  renderDmList();
  // Persist recent DMs summary for dashboard widget.
  try {
    const recent = dmConversations.slice(0, 10).map(c => ({
      name: c.partner_name,
      preview: dmSafePreview(c.last_message).slice(0, 80),
      time: c.last_timestamp ? new Date(Number(c.last_timestamp) * (c.last_timestamp < 1e12 ? 1000 : 1)).toLocaleTimeString('en-US', { hour: '2-digit', minute: '2-digit' }) : '',
      unread: c.unread_count || 0,
    }));
    localStorage.setItem('hos_dm_recent', JSON.stringify(recent));
  } catch {}
}

/** Switch to DM conversation view. */
/** Open the conversation a `/chat#dm=<key>` link asked for (app.js `pendingDmFromLink`), with the
 *  first line the Market left in sessionStorage for that same key (pages/market-app.js
 *  `messageSeller`), so a buyer starts with "About your listing ..." as in the app. */
function openDmFromLink() {
  const key = pendingDmFromLink;
  pendingDmFromLink = null;
  if (!key) return;
  openDmConversation(key);
  let prefill = null;
  try {
    prefill = JSON.parse(sessionStorage.getItem('hos_dm_prefill') || 'null');
    sessionStorage.removeItem('hos_dm_prefill');
  } catch (e) { prefill = null; }
  const input = document.getElementById('msg-input');
  if (input && prefill && prefill.key === key && typeof prefill.text === 'string' && !input.value.trim()) {
    input.value = prefill.text.slice(0, 500);
    input.focus();
  }
}

function openDmConversation(partnerKey, partnerName) {
  if (!partnerKey) return;
  // Resolve best display name: passed arg > peerData > short key
  const resolvedName = partnerName ||
    (window.peerData && window.peerData[partnerKey]?.display_name) ||
    (typeof shortKey === 'function' ? shortKey(partnerKey) : partnerKey.slice(0, 8));
  // A reply belongs to the view it was made in: a new view starts without one (app.js).
  if (typeof clearReplyTarget === 'function') clearReplyTarget();
  activeDmPartner = partnerKey;
  activeDmPartnerName = resolvedName;
  // Clear group context so sendMessage doesn't accidentally route to the active group.
  if (typeof activeGroupId !== 'undefined') { activeGroupId = null; activeGroupName = ''; }

  // Ensure conversation appears in DM list immediately, even before server confirms.
  // (A brand-new conversation won't be in dm_list yet, so we seed it locally.)
  upsertDmConversation(partnerKey, resolvedName, '', Date.now(), false);

  // Switch to DMs tab in sidebar.
  if (typeof switchSidebarTab === 'function') switchSidebarTab('dms', true);

  // Clear unread for this conversation and update sidebar highlighting.
  const row = dmConversations.find(c => c.partner_key === partnerKey);
  if (row) row.unread_count = 0;
  renderDmList();
  renderChannelList(); // Deselect server channels
  if (typeof renderGroupList === 'function') renderGroupList(); // Deselect groups

  // What belongs to the room left behind goes: its pins, and who can read it (chat-messages.js).
  if (typeof leaveRoomForPrivateView === 'function') leaveRoomForPrivateView();

  // Update channel header.
  renderDmHeader();
  // The address names no one (app.js syncChatAddress, docs/design/navigation.md 10.1): /chat.
  if (typeof syncChatAddress === 'function') syncChatAddress();

  // Clear messages area and set DM context (crimson tint + red stripes).
  const msgsEl = document.getElementById('messages');
  msgsEl.innerHTML = '';
  msgsEl.dataset.ctx = 'dm';
  if (typeof resetMsgStripe === 'function') resetMsgStripe();

  // Enable input.
  const input = document.getElementById('msg-input');
  input.disabled = false;
  input.placeholder = i18n.t('chat.composer_hint.dm', { name: partnerName }); // native: "Message Ada"
  document.getElementById('send-btn').disabled = false;
  // The attach button follows Files in messages (chat-messages.js).
  if (typeof updateAttachButton === 'function') updateAttachButton();

  // History renders from the LOCAL encrypted store — the relay keeps no
  // DM history any more (sealed-sender: its mailbox is a sender-less
  // delivery window that expires).
  renderDmConversationFromStore(partnerKey);

  // Their key card: asked for now, so it is here by the time a message is typed;
  // a key change waiting for me to accept is shown (chat-key-cards.js, 2026-10-22).
  if (typeof hosKeyCards !== 'undefined') hosKeyCards.onConversationOpened(partnerKey);

  if (isMobile()) closeSidebars();
}

/**
 * The open conversation's header: Back, their name, Block (Unblock while they
 * are blocked; step C, 2026-10-09) and Report (step D: their messages here can
 * go to the admins as evidence, chat-reports.js). Redrawn by chat-privacy.js
 * when a block changes.
 */
function renderDmHeader() {
  const header = document.getElementById('channel-header');
  if (!header || !activeDmPartner) return;
  const blocked = typeof isBlockedKey === 'function' && isBlockedKey(activeDmPartner);
  const blockHint = blocked ? 'chat.dm_web.unblock_hint' : 'chat.dm_web.block_hint';
  // Native's DM header (chat.rs draw_center_panel): a Back button, then "DM: Ada" in the DM ink
  // at the heading size, then Report and Block.
  // Call, as the phone app's direct-message menu has it (2026-12-01, BUG-453): the operator could
  // not find a way to start a call on the website, whose only Call was a small icon beside an
  // online person in the people list. On a phone the room bar's menu lists this button too
  // (chat-phone.js reads the header's buttons).
  header.innerHTML = `<button type="button" class="hos-button ghost ch-back" ${hosOn.attr('click', `closeDmView()`)} data-tip-desc="${i18n.html('chat.dm_web.back_hint')}">${i18n.html('chat.page.back')}</button><span class="ch-name ch-dm">${i18n.html('chat.phone.dm_title', { name: activeDmPartnerName })}</span>`
    + `<button type="button" class="vr-btn dm-call-btn" ${hosOn.attr('click', `callActiveDm()`)} title="${i18n.html('chat.phone.call_hint')}" data-tip-desc="${i18n.html('chat.phone.call_hint')}" style="float:right;font-size:0.7rem;margin-left:var(--space-xs);">${i18n.html('chat.phone.call')}</button>`
    + `<button class="vr-btn dm-block-btn" ${hosOn.attr('click', `toggleBlockActiveDm()`)} title="${i18n.html(blockHint)}" style="float:right;font-size:0.7rem;${blocked ? '' : 'color:var(--danger);'}">${i18n.html(blocked ? 'chat.blocking.unblock' : 'chat.block')}</button>`
    + `<button class="vr-btn dm-report-btn" ${hosOn.attr('click', `reportActiveDm()`)} title="${i18n.html('chat.dm_web.report_hint')}" style="float:right;font-size:0.7rem;margin-right:var(--space-xs);color:var(--danger);">${i18n.html('chat.report')}</button>`;
  header.style.display = 'block';
}

/** The header's Call: ring the person this conversation is with (chat-voice-calls.js `startCall`,
 *  which says so when a call is already going). It rings only if they allowed calls from me. */
function callActiveDm() {
  if (!activeDmPartner || typeof startCall !== 'function') return;
  startCall(activeDmPartner, activeDmPartnerName);
}

/** The header's Block / Unblock button. */
function toggleBlockActiveDm() {
  const key = activeDmPartner;
  if (!key) return;
  if (typeof isBlockedKey === 'function' && isBlockedKey(key)) {
    if (typeof unblockKey === 'function') unblockKey(key);
  } else if (typeof blockKey === 'function') {
    blockKey(key);
  }
}

// The messages drawn in the conversation on screen (who, when, what), so none is drawn twice: one is kept
// first and drawn a moment later, and the conversation may have been drawn from the store in between, as the
// mailbox was read or the person opened it (BUG-752).
const dmDrawn = new Set();

/** Render a DM conversation from the LOCAL history store into #messages. */
function renderDmConversationFromStore(partnerKey) {
  const msgsEl = document.getElementById('messages');
  msgsEl.innerHTML = '';
  dmDrawn.clear();
  const banner = document.createElement('div');
  banner.style.cssText = 'text-align:center;font-size:0.7rem;padding:var(--space-sm);color:var(--text-muted);';
  banner.innerHTML = hosIcon('lock', 14) + ' ' + esc(i18n.t('chat.dm_web.banner'));
  msgsEl.appendChild(banner);
  if (!(window.hosDmStore && hosDmStore.ready)) {
    if (typeof renderFileTransferRows === 'function') renderFileTransferRows(partnerKey);
    return;
  }
  const msgs = hosDmStore.conversation(partnerKey);
  if (msgs.length > 0) {
    const notice = document.createElement('div');
    notice.id = 'history-notice';
    notice.textContent = `── ${i18n.tn('chat.dm_web.earlier', msgs.length)} ──`;
    msgsEl.appendChild(notice);
  }
  for (const m of msgs) {
    const isMe = m.from === myKey;
    const name = isMe
      ? myName
      : ((window.peerData && peerData[m.from]?.display_name) || activeDmPartnerName || shortKey(m.from));
    addDmMessage(name, m.text, m.ts, m.from, m.to, true);
    // Mine: waiting, on its way, refused, or with the server (its mark; chat-outbox.js).
    if (isMe && window.hosOutbox) hosOutbox.showDm(partnerKey, m.ts);
  }
  const last = msgs[msgs.length - 1];
  if (last) hosDmStore.markRead(partnerKey, last.ts);
  // Device-to-device big files between us (2026-10-11): a row each, after the messages
  // (chat-file-transfer.js).
  if (typeof renderFileTransferRows === 'function') renderFileTransferRows(partnerKey);
}

/** The server has said who these `people` are (chat-members.js): the conversations with them say so. */
function dmNamesLearned(people) {
  let changed = false;
  for (const p of people) {
    const row = dmConversations.find((c) => c.partner_key === p.public_key);
    if (row && row.partner_name !== p.name) { row.partner_name = p.name; changed = true; }
    if (p.public_key === activeDmPartner && activeDmPartnerName !== p.name) { activeDmPartnerName = p.name; renderDmHeader(); }
  }
  if (changed) renderDmList();
}

/** Rebuild the sidebar conversation list from the local store. */
function loadDmListFromStore() {
  if (!(window.hosDmStore && hosDmStore.ready)) return;
  const summaries = hosDmStore.summaries();
  const known = new Set(summaries.map(s => s.peer));
  // Preserve locally-seeded entries (brand-new, still-empty conversations).
  const localOnly = dmConversations.filter(c => !known.has(c.partner_key));
  dmConversations = summaries.map(s => ({
    partner_key: s.peer,
    partner_name: (window.peerData && peerData[s.peer]?.display_name)
      || dmConversations.find(c => c.partner_key === s.peer)?.partner_name
      || shortKey(s.peer),
    last_message: s.lastFromMe ? i18n.t('chat.dm_web.preview_you', { text: dmSafePreview(s.lastText) }) : dmSafePreview(s.lastText),
    last_timestamp: s.lastTs,
    unread_count: s.unread ? 1 : 0,
  })).concat(localOnly);
  dmConversations.sort((a, b) => Number(b.last_timestamp || 0) - Number(a.last_timestamp || 0));
  renderDmList();
}

/** Sealed-sender privacy control: delete every envelope currently queued
 *  for us server-side (they auto-expire after the server TTL anyway; this
 *  is the immediate scrub). Local history on this device is untouched. */
function purgeServerMailbox() {
  // No confirm() dialog: the press-and-HOLD on the button IS the confirmation
  // (see holdToConfirm / the .purge-mailbox-row wiring), so this only fires
  // after a deliberate ~1.5s hold, never a stray click.
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: 'dm_purge' }));
    if (typeof addSystemMessage === 'function') addSystemMessage(i18n.t('chat.dm_web.clearing_mailbox'));
  }
}

/** Close DM view and return to channel view. */
function closeDmView() {
  activeDmPartner = null;
  activeDmPartnerName = '';
  renderDmList();
  switchChannel(activeChannel);
}

/** Add a DM message to the message area, unless it is there already. */
function addDmMessage(author, body, timestamp, fromKey, toKey, isEncrypted) {
  const key = JSON.stringify([fromKey, Number(timestamp), body]);
  if (dmDrawn.has(key)) return null;
  dmDrawn.add(key);
  const el = document.createElement('div');
  const stripe = (typeof getStripeClass === 'function') ? getStripeClass(fromKey || author) : '';
  el.className = 'message dm-message' + (stripe ? ' ' + stripe : '');
  el.dataset.from = fromKey;
  el.dataset.timestamp = timestamp;

  // Native-parity sender grouping (mirrors the main-channel builder).
  const isContinuation = (typeof isMessageContinuation === 'function') && isMessageContinuation(fromKey, timestamp);
  if (isContinuation) el.classList.add('continuation');

  const isMe = fromKey === myKey;

  const isBotMsg2 = fromKey && fromKey.startsWith('bot_');
  const identiconSrc = (!isBotMsg2 && fromKey) ? generateIdenticon(fromKey, 32) : '';
  const identiconHtml = isBotMsg2 ? '<span class="identicon" style="font-size:calc(var(--avatar-size) * 0.75);line-height:var(--avatar-size);text-align:center;">🤖</span>' : (identiconSrc ? `<img src="${identiconSrc}" class="identicon"${HosPersonColor.style(HosPersonColor.hueOfKey(fromKey), 'picture')} alt="">` : '');
  const e2eeBadge = isEncrypted ? '<span class="dm-e2ee" title="' + esc(i18n.t('chat.dm_web.encrypted')) + '" style="opacity:0.6;margin-left:var(--space-xs);">' + hosIcon('lock', 12) + '</span>' : '';

  const metaHtml = `<div class="meta"><span class="author${isMe ? ' you' : ''}"${HosPersonColor.style(HosPersonColor.hueOfKey(fromKey))}>${esc(author)}</span></div>`;

  // Encrypted attachment (2026-08-24): a [[hum:file:v1]] marker renders as a
  // card, never as its text (the text holds the file's key). The file's
  // ciphertext is public but useless; the key rode in this sealed message.
  // Drawn the same way as one in a P2P group (10k, privateFileHtml below);
  // with the protected setup on, one from someone who is not a friend is not
  // shown and never fetched or opened: one line in its place (10h).
  const fileMeta = (typeof pqParseFileMarker === 'function') ? pqParseFileMarker(body) : null;
  // An invitation to a group sent from a person's card (chat-people.js): its name and Join, never
  // its ticket as words.
  const invite = (!fileMeta && typeof hosPeople !== 'undefined') ? hosPeople.parseInvite(body) : null;

  // A Media item's address on this site: its card under the words, the address out of them
  // (chat-files-card.js).
  const plan = (!fileMeta && typeof filesCardsPlan === 'function') ? filesCardsPlan(body, fromKey) : null;
  const media = plan && plan.ids.length ? plan : null;
  // Step F (2026-10-10, chat-warnings.js): a stranger's links are held until
  // the line under the message's Open is pressed, and the warnings the message
  // matches show under it. Never on my own messages. Held when the text holds a
  // link, or the words drawn from it do (2026-10-17, review: taking a card's
  // address out must never make a link the text did not hold).
  const received = !!fromKey && !isMe;
  const holdLinks = received && !fileMeta && !invite && typeof dmLinksHeld === 'function' && typeof holdLinksHtml === 'function'
    && (dmLinksHeld(fromKey, timestamp, body) || (!!media && dmLinksHeld(fromKey, timestamp, media.words)));
  // The body as drawn with its links live: the card's addresses out of the words.
  const liveHtml = fileMeta ? privateFileHtml(fileMeta, fromKey) : invite ? hosPeople.inviteHtml(invite, fromKey) : formatBody(media ? media.words : body, fromKey);
  // Held: the text as it came, every link in it held (a Media address too) and no card, until Open.
  const bodyHtml = holdLinks ? holdLinksHtml(formatBody(body, fromKey)) : liveHtml;

  el.innerHTML = messageRowHTML({
    isContinuation,
    identiconHtml,
    metaHtml,
    pillHtml: timestampPillHTML({ time: formatTimePill(timestamp), extra: e2eeBadge }),
    bodyHtml,
  });

  appendMessage(el);
  if (received && typeof addMessageSafetyLines === 'function') {
    addMessageSafetyLines(el, {
      text: body, from: fromKey, ts: timestamp, context: 'dm', name: author, liveBodyHtml: holdLinks ? liveHtml : null,
      // Open on the held links: the words without the card's addresses (liveHtml), and the cards at once.
      opened: holdLinks && media ? () => filesCardsPut(el, media.ids, fromKey, timestamp) : null,
    });
  }
  if (fileMeta) hydratePrivateFile(el, fileMeta, fromKey);
  else if (invite) hosPeople.wireInvite(el, invite);
  // A file's address in the words: its card's size and what kind of file it is (app.js).
  else if (typeof fillFileCards === 'function') fillFileCards(el);
  if (media && !holdLinks) filesCardsPut(el, media.ids, fromKey, timestamp);
  if (window.hosEmoji) hosEmoji.parse(el);
  return el;
}

// ── Files in private conversations (10k, 2026-10-10) ────────────────────────
// docs/design/blocking-and-safe-mode.md 10k. A [[hum:file:v1]] marker in a
// direct message (addDmMessage above) or in a P2P group message (app.js
// addChatMessage, for chat-groups-p2p.js) is drawn the same way, here:
//  - with the protected setup hiding pictures from someone who is not a
//    friend (10h, chat-protected.js), its one line, and nothing is fetched or
//    opened;
//  - a picture (by its `mime`: png, jpeg, gif or webp) is fetched, opened with
//    the key from the marker and shown inline: at once when it is mine or a
//    friend's (a mutual follow, the test the warnings use), and after a click
//    on "Image (click to load)" when the sender is not a friend, as any picture
//    link from them is (app.js formatBody);
//  - anything else is a card with its name and size and a Save button, which
//    fetches and opens it only when pressed;
//  - by size (round 3, review 7): a picture is shown in place only up to
//    16 MB (larger, it is a Save card saying so), Save opens a file up to
//    512 MB, and a larger file is a card saying to open it in the desktop app,
//    with nothing fetched; a picture opened once is kept for this page, so a
//    conversation drawn again does not download it again;
//  - a fetch or an opening that fails says "This file could not be opened.",
//    and the ciphertext is never shown.
// Only a file on this server is fetched (a `/uploads/` path, which is what the
// encrypted upload answers): a marker naming any other address is not
// followed, so a message cannot make this device reach another site.
//
// Files in messages (2026-10-11, docs/design/files-showcase.md, "Files on the
// sender's device and in messages, exact", parts 2 to 4; the settings and
// their words are /shared/files-in-messages.js, drawn in Safety by
// chat-privacy.js). THIS app enforces them, never the server:
//  - "Accept files from" (Nobody / Friends / Anyone I talk to, default
//    Friends): a file from someone it does not allow is not fetched at all;
//    its card says "Ann sent a file. You accept files only from friends.
//    Accept this one?", and Accept lets that one file through (a picture is
//    then fetched and shown; any other file gets its Save);
//  - "Show pictures without asking from" (Friends / Nobody; the protected
//    setup is always Nobody) is the click-to-load rule above, made a setting;
//    my own pictures always show;
//  - a file whose marker says `"unchecked": true` (its sender's app could not
//    check it for hidden location, and they sent it anyway) carries one line
//    under its name saying so;
//  - a file opened here is kept on this device, encrypted with the DM
//    history's key (/shared/kept-files.js through chat-dm-store.js), and
//    opening a file looks there first, so it still opens after the server
//    removes its copy.
// Without /shared/files-in-messages.js loaded, every file but mine asks first.
// Sending is chat-messages.js (sendEncryptedAttachment).
// Test: scripts/tests/private-files-web.test.js

// The picture types shown inline, the ones formatBody shows from a link. Any
// other type (an SVG, which can carry a script) is a card with Save instead.
const PRIVATE_FILE_PICTURE_TYPES = ['image/png', 'image/jpeg', 'image/gif', 'image/webp'];
// The files the reader chose to load, by address, for this page only, so a
// conversation drawn again (a group redraws on each new message) keeps them.
const privateFilesLoaded = new Set();

// What a browser can hold (docs/design/files-showcase.md round 3, review 7). A
// private file is fetched whole and opened at once (WebCrypto's AES-GCM takes
// the whole ciphertext and gives the whole file), so the page holds it about
// twice while it opens: pictures are shown in place up to 16 MB, any file is
// saved up to 512 MB, and a larger one is a card saying to open it in the
// desktop app, which reads it in pieces. The sizes are the marker's (the
// sender's word), and the server's own length is held to them as well.
const PRIVATE_PICTURE_INLINE_MAX = 16 * 1024 * 1024;
const PRIVATE_FILE_SAVE_MAX = 512 * 1024 * 1024;
// AES-GCM adds its 16-byte tag; a little more is allowed for nothing else.
const PRIVATE_FILE_SEAL_BYTES = 1024;
// Opened pictures kept for redraws, at most this much of them.
const PRIVATE_OPENED_KEEP_BYTES = 128 * 1024 * 1024;
const _mbWords = (n) => Math.round(n / (1024 * 1024)) + ' MB';

/** The file's size as its marker says it, 0 when it does not. */
function privateFileSize(meta) {
  const n = Number(meta && meta.size);
  return Number.isFinite(n) && n > 0 ? n : 0;
}

/**
 * How a private file is offered: 'picture' (shown in place, at once for a
 * friend, else on a click), 'save' (a card with Save: any other file, and a
 * picture over 16 MB) or 'desktop' (over 512 MB: a card saying to open it in
 * the desktop app, nothing fetched).
 */
function privateFileWay(meta) {
  const size = privateFileSize(meta);
  if (size > PRIVATE_FILE_SAVE_MAX) return 'desktop';
  if (privateFileIsPicture(meta) && size <= PRIVATE_PICTURE_INLINE_MAX) return 'picture';
  return 'save';
}

/** The card's note for a file too large to show or to open here, or ''. */
function privateFileNote(meta) {
  const way = privateFileWay(meta);
  if (way === 'desktop') {
    return i18n.t('chat.dm_web.too_large_browser', { size: _fmtBytes(privateFileSize(meta)), limit: _mbWords(PRIVATE_FILE_SAVE_MAX) });
  }
  if (way === 'save' && privateFileIsPicture(meta)) {
    return i18n.t('chat.dm_web.picture_too_large', { size: _fmtBytes(privateFileSize(meta)), limit: _mbWords(PRIVATE_PICTURE_INLINE_MAX) });
  }
  return '';
}

function _fmtBytes(n) {
  n = Number(n) || 0;
  if (n < 1024) return n + ' B';
  if (n < 1024 * 1024) return (n / 1024).toFixed(0) + ' KB';
  return (n / 1024 / 1024).toFixed(1) + ' MB';
}

/** Is this file a picture shown inline? */
function privateFileIsPicture(meta) {
  return PRIVATE_FILE_PICTURE_TYPES.includes(String((meta && meta.mime) || '').toLowerCase());
}

/**
 * Is a file from `fromKey` shown without a click: mine, or a friend's? A
 * friend here is the desktop app's: a mutual follow who also holds a pass from
 * me (someone I let through under "Friends"), not a mutual follow alone. Before
 * the local store loads nobody is, so nothing from anyone opens early.
 */
function privateFileFromFriend(fromKey) {
  if (!fromKey || typeof fromKey !== 'string') return false;
  if (typeof myKey === 'string' && myKey && fromKey.toLowerCase() === myKey.toLowerCase()) return true;
  const store = (window.hosDmStore && hosDmStore.ready) ? hosDmStore : null;
  if (!store) return false;
  return !!(store.isFriendPeer(fromKey) && store.certSentTo(fromKey));
}

/** Are files from `fromKey` not shown now (the protected setup's pictures rule)? */
function privateFileHidden(fromKey) {
  return typeof protectedHidesPicturesFrom === 'function' && protectedHidesPicturesFrom(fromKey);
}

// ── Files in messages (part 3) ──
// The files the person pressed Accept on, by address, for this page.
const privateFilesAccepted = new Set();

/** This device's Files in messages settings, or null when /shared/files-in-messages.js is not loaded. */
function privateFilesSettings() {
  const F = window.HosFilesInMessages;
  if (!F) return null;
  let storage = null;
  try { storage = window.localStorage; } catch (e) { storage = null; }
  return F.readSettings(storage);
}

/** The sender as the Files in messages rules see them: me, or a friend (privateFileFromFriend). */
function privateFileSender(fromKey) {
  const isMe = typeof myKey === 'string' && !!myKey && typeof fromKey === 'string' && fromKey.toLowerCase() === myKey.toLowerCase();
  return { isMe, isFriend: isMe || privateFileFromFriend(fromKey) };
}

/**
 * What the sender's profile card chose for files from them (per-person controls,
 * /shared/person-controls.js fileVerdict): {id: 'mine' | 'accept' | 'ask_always' | 'ask_over' |
 * 'never', mb}. My own files are never asked about.
 */
function privateFilePersonVerdict(meta, fromKey) {
  const P = window.HosPersonControls;
  if (!P || privateFileSender(fromKey).isMe) return { id: 'mine' };
  let storage = null;
  try { storage = window.localStorage; } catch (e) { storage = null; }
  const prot = typeof protectedIsOn === 'function' && protectedIsOn();
  return P.fileVerdict(P.get(storage, myKey, fromKey), Number(meta && meta.size) || 0, prot);
}

/**
 * Is this file downloaded without asking ("Accept files from", or Accept pressed here)? The
 * sender's profile card comes first: Never refuses even a file Accept was pressed on (there is no
 * Accept then), Always ask and a size over "Up to N MB" wait for Accept, and a size within it is
 * taken past "Accept files from".
 */
function privateFileAccepted(meta, fromKey) {
  const person = privateFilePersonVerdict(meta, fromKey).id;
  if (person === 'never') return false;
  if (meta && privateFilesAccepted.has(meta.url)) return true;
  if (person === 'ask_always' || person === 'ask_over') return false;
  if (person === 'accept') return true;
  const who = privateFileSender(fromKey);
  const settings = privateFilesSettings();
  if (!settings) return who.isMe;
  return HosFilesInMessages.acceptsFrom(settings, who);
}

/** Do pictures wait for a tap now: "Pictures on mobile data: Tap to load", on mobile data? */
function privateFileOnMobileData() {
  let storage = null;
  try { storage = window.localStorage; } catch (e) { storage = null; }
  return !!window.HosDataSaving && HosDataSaving.picturesWait(storage, typeof navigator !== 'undefined' ? navigator : null);
}

/** Is this picture shown at once ("Show pictures without asking from", or a click here)? */
function privateFilePictureNow(meta, fromKey) {
  if (meta && privateFilesLoaded.has(meta.url)) return true;
  // On mobile data with Tap to load every picture waits, mine too (chat-data-saving.js).
  if (privateFileOnMobileData()) return false;
  const who = privateFileSender(fromKey);
  const settings = privateFilesSettings();
  if (!settings) return who.isMe;
  const prot = typeof protectedIsOn === 'function' && protectedIsOn();
  return HosFilesInMessages.picturesWithoutAsking(settings, who, prot);
}

/** The words on a file that was not downloaded: "Ann sent a file. You accept files only from friends. Accept this one?" */
function privateFileAskWords(fromKey, meta) {
  const name = typeof reachDisplayName === 'function' ? reachDisplayName(fromKey)
    : ((typeof peerData !== 'undefined' && peerData && peerData[fromKey] && peerData[fromKey].display_name) || i18n.t('add_page.someone'));
  // The sender's profile card's own words first (always ask, over its size, never).
  const T = (k, v) => (window.i18n && typeof i18n.t === 'function' ? i18n.t(k, v) : k);
  const personLine = window.HosPersonControls ? HosPersonControls.verdictLine(privateFilePersonVerdict(meta, fromKey), name, T) : null;
  if (personLine) return personLine;
  const settings = privateFilesSettings();
  // The words of /shared/files-in-messages.js askWords, by their keys.
  if (!settings) return i18n.t('chat.dm_web.file_accept', { name });
  return i18n.t(settings.accept === 'nobody' ? 'files_policy.not_accepted_nobody' : 'files_policy.not_accepted_friends', { sender: name });
}

/** The body of a message that is a file: the protected setup's line, or the card. */
function privateFileHtml(meta, fromKey) {
  if (privateFileHidden(fromKey) && typeof protectedPictureHiddenHtml === 'function') return protectedPictureHiddenHtml();
  // A voice message (2026-12-08): a player row, not a file card, drawn by hydratePrivateFile
  // (chat-voice-notes.js drawPlayer, createElement and textContent only).
  if (privateFileVoiceMs(meta) !== null) return '<div class="voice-note" data-voice-note="1"></div>';
  // The line under a file its sender's app could not check, written by hydratePrivateFile with textContent.
  const unchecked = meta && meta.unchecked === true ? '<div class="enc-attach-unchecked"></div>' : '';
  // What kind of file it is, when that deserves a word (a program, a script, an archive, a file
  // named like a picture over a program's bytes: /shared/file-risk.js). Written by
  // hydratePrivateFile with textContent, by its name, and again with its first bytes once it is
  // opened. The file is encrypted end to end, so the server never saw its real name or contents:
  // this check, on the receiving side, is the only one.
  const caution = '<div class="file-caution enc-attach-caution" hidden></div>';
  // Its type, just before its name, always (app.js fileBadgeSlotHtml): by its name, or from its
  // first bytes when it was opened here before; drawn again by privateFileCaution once it is opened.
  const named = (meta && meta.name) || 'file';
  const badge = fileBadgeSlotHtml(named, privateFileHeads.get(privateFileHeadKey(meta)) || null, 'enc-attach-badge');
  return `<div class="enc-attach" data-enc="1">
    <div class="enc-attach-head">${hosIcon('lock', 12)} ${badge}<span class="enc-attach-name">${esc(named)}</span>
      <span class="enc-attach-size">${_fmtBytes(meta.size)}</span></div>
    ${caution}${unchecked}<div class="enc-attach-body">${privateFileBodyHtml(meta, fromKey)}</div>
  </div>`;
}

// The first bytes of each private file opened on this page (address + key -> up to 16 bytes),
// so its caution line can be said again from what is inside it, not only its name.
const privateFileHeads = new Map();
const PRIVATE_FILE_HEAD_BYTES = 16;
const privateFileHeadKey = (meta) => String(meta && meta.url) + '\n' + String(meta && meta.k);

/** Keep the first bytes of a private file just opened (`bytes`: its plain bytes, a Uint8Array). */
function privateFileKeepHead(meta, bytes) {
  try {
    if (bytes && typeof bytes.length === 'number') {
      privateFileHeads.set(privateFileHeadKey(meta), new Uint8Array(bytes.slice(0, PRIVATE_FILE_HEAD_BYTES)));
    }
  } catch (e) { /* no head: the name's word stands */ }
}

/**
 * Say on a private file's card what kind of file it is: its type's badge, just before its name
 * (app.js fileBadgeFill), and its word of caution when it deserves one (app.js fileCautionFill). By
 * its name, and with its first bytes once it has been opened here, so a file whose name says a
 * picture over the bytes of a program shows red and is called out as disguised.
 */
function privateFileCaution(card, meta) {
  if (!card || typeof card.querySelector !== 'function') return;
  const head = privateFileHeads.get(privateFileHeadKey(meta)) || null;
  if (typeof fileBadgeFill === 'function') fileBadgeFill(card.querySelector('.enc-attach-badge'), (meta && meta.name) || 'file', head);
  const line = card.querySelector('.enc-attach-caution');
  if (!line || typeof fileCautionFill !== 'function') return;
  fileCautionFill(line, (meta && meta.name) || '', head);
}

/** The inside of a file card: Accept (a file not allowed yet), the note, Save, the picture or its click. */
function privateFileBodyHtml(meta, fromKey) {
  // Not allowed by "Accept files from": nothing is fetched until Accept. Its words are written
  // by hydratePrivateFile with textContent.
  if (!privateFileAccepted(meta, fromKey)) {
    // Never, from the sender's profile card: the line alone, nothing to press.
    if (privateFilePersonVerdict(meta, fromKey).id === 'never') return '<div class="enc-attach-ask"></div>';
    return '<div class="enc-attach-ask"></div><button type="button" class="enc-attach-accept">' + esc(i18n.t('chat.transfer_rows.accept')) + '</button>';
  }
  const way = privateFileWay(meta);
  const now = way === 'picture' && privateFilePictureNow(meta, fromKey);
  // The note's words (a picture too large to show here, a file too large for a browser) are
  // written by hydratePrivateFile with textContent.
  const note = privateFileNote(meta) ? '<div class="enc-attach-note"></div>' : '';
  return way === 'desktop'
    ? note
    : way === 'save'
      ? note + '<button type="button" class="enc-attach-dl">' + esc(i18n.t('common.save')) + '</button>'
      : now
        ? '<div class="enc-attach-loading">' + esc(i18n.t('chat.dm_web.opening_picture')) + '</div>'
        : privateFileOnMobileData()
          // On mobile data: its name, its size and Load (chat-data-saving.js; escaped words).
          ? '<span class="enc-attach-data">' + esc(HosDataSaving.waitingWords(meta.name || 'picture', Number(meta.size) || null)) + '</span> '
            + '<button type="button" class="enc-attach-load" data-tip-desc="' + esc(i18n.t('chat.picture_load_hint')) + '">' + esc(i18n.t('chat.picture_load')) + '</button>'
          : '<button type="button" class="enc-attach-load">' + hosIcon('image', 14) + ' ' + esc(i18n.t('chat.dm_web.picture_load')) + '</button>';
}

/**
 * Fetch a file's ciphertext from this server and open it with the key in its
 * marker. A Blob of the opened bytes, or null when the address is not a file
 * on this server, the fetch fails, the file is larger than `max` (the marker's
 * size is the sender's word, so the server's own length is checked too), or the
 * bytes do not open (a wrong key or altered bytes): the caller then says the
 * file could not be opened. The ciphertext is let go as soon as it is opened.
 */
async function openPrivateFile(meta, max) {
  try {
    const url = meta && typeof meta.url === 'string' ? meta.url : '';
    if (!/^\/uploads\/[^\s?#\\]+$/.test(url) || url.includes('..')) return null;
    const type = privateFileWay(meta) === 'picture' ? String(meta.mime).toLowerCase() : 'application/octet-stream';
    // A copy kept on this device (part 4) opens without asking the server, which may have let
    // the file go: the DM mailbox's lifetime, 30 days by default.
    const store = (window.hosDmStore && hosDmStore.ready) ? hosDmStore : null;
    if (store && typeof store.keptFileGet === 'function') {
      const kept = await store.keptFileGet(meta);
      if (kept && kept.length <= (Number(max) || PRIVATE_FILE_SAVE_MAX)) {
        privateFileKeepHead(meta, kept);
        return new Blob([kept], { type });
      }
    }
    const limit = (Number(max) || PRIVATE_FILE_SAVE_MAX) + PRIVATE_FILE_SEAL_BYTES;
    const resp = await fetch(url);
    if (!resp || !resp.ok) return null;
    const said = resp.headers && typeof resp.headers.get === 'function' ? Number(resp.headers.get('content-length')) : NaN;
    if (Number.isFinite(said) && said > limit) {
      try { if (resp.body && typeof resp.body.cancel === 'function') resp.body.cancel(); } catch (e) { /* already closed */ }
      return null;
    }
    let ct = new Uint8Array(await resp.arrayBuffer());
    if (ct.length > limit) return null;
    const plain = await pqDecryptFile(ct, meta.k, meta.n);
    ct = null;
    if (!plain) return null;
    // Its first bytes, for the card's caution line (privateFileCaution).
    privateFileKeepHead(meta, plain);
    // Opened: kept on this device for when the server no longer has it (within the cap,
    // Settings > Storage). Never waited for: the file is shown or saved at once.
    if (store && typeof store.keptFilePut === 'function') store.keptFilePut(meta, plain).catch(() => {});
    return new Blob([plain], { type });
  } catch (e) {
    return null;
  }
}

/**
 * A picture opened once is kept for this page (its object URL, by address and
 * key), so a conversation drawn again (a group redraws on every new message,
 * a DM on every open) shows it without downloading it again. At most
 * PRIVATE_OPENED_KEEP_BYTES of them; the oldest beyond that are let go.
 */
const privateFilesOpened = new Map(); // address + '\n' + key -> {url, size} or {pending: Promise}
let privateOpenedBytes = 0;

async function openPrivatePicture(meta) {
  const key = String(meta.url) + '\n' + String(meta.k);
  const have = privateFilesOpened.get(key);
  if (have && have.pending) return have.pending;
  if (have) {
    // Kept as the newest: the one just shown is the last to go.
    privateFilesOpened.delete(key);
    privateFilesOpened.set(key, have);
    return have.url;
  }
  const pending = (async () => {
    const blob = await openPrivateFile(meta, PRIVATE_PICTURE_INLINE_MAX);
    if (!blob) { privateFilesOpened.delete(key); return null; }
    const url = URL.createObjectURL(blob);
    // Taken out and put back, so it is the newest: a Map keeps a key where it was first set, and
    // its placeholder was set when it was asked for. Left there, a picture that finished after
    // later ones sat before them, the sweep below stopped at it, and nothing was let go (round 4,
    // W4-4: 20 pictures finishing in reverse kept 320 MB against the 128 MB bound).
    privateFilesOpened.delete(key);
    privateFilesOpened.set(key, { url, size: blob.size });
    privateOpenedBytes += blob.size;
    for (const [k, v] of privateFilesOpened) {
      if (privateOpenedBytes <= PRIVATE_OPENED_KEEP_BYTES || k === key) break;
      if (v.pending) continue;
      privateFilesOpened.delete(k);
      privateOpenedBytes -= v.size;
      try { URL.revokeObjectURL(v.url); } catch (e) { /* already gone */ }
    }
    return url;
  })();
  privateFilesOpened.set(key, { pending });
  return pending;
}

/**
 * Wire a drawn file card: the unchecked line, Accept (a file "Accept files from" does not
 * allow yet), then a picture (now, or on its click) or Save. Never runs while the file is hidden.
 */
async function hydratePrivateFile(el, meta, fromKey) {
  if (privateFileHidden(fromKey)) return;
  const voiceMs = privateFileVoiceMs(meta);
  if (voiceMs !== null) {
    hydrateVoiceNote(el && el.querySelector('.voice-note'), meta, fromKey, voiceMs);
    return;
  }
  const card = el && el.querySelector('.enc-attach');
  const bodyEl = card && card.querySelector('.enc-attach-body');
  if (!bodyEl) return;
  if (meta && meta.unchecked === true) {
    const line = card.querySelector('.enc-attach-unchecked');
    if (line) line.textContent = i18n.t('files_policy.unchecked_line'); // /shared/upload-clean.js's recipientLine
  }
  // What kind of file it is, by its name (and its first bytes, when it was opened here before).
  privateFileCaution(card, meta);
  if (!privateFileAccepted(meta, fromKey)) {
    const ask = bodyEl.querySelector('.enc-attach-ask');
    if (ask) ask.textContent = privateFileAskWords(fromKey, meta);
    const accept = bodyEl.querySelector('.enc-attach-accept');
    if (!accept) return;
    accept.onclick = async (e) => {
      if (e && typeof e.stopPropagation === 'function') e.stopPropagation();
      // This one file, for this page. Accept is the person's own click, so a picture is
      // fetched and shown now; any other file gets its Save, which fetches it.
      privateFilesAccepted.add(meta.url);
      if (privateFileWay(meta) === 'picture') privateFilesLoaded.add(meta.url);
      bodyEl.innerHTML = privateFileBodyHtml(meta, fromKey);
      await hydratePrivateFileBody(bodyEl, meta, fromKey, card);
    };
    return;
  }
  await hydratePrivateFileBody(bodyEl, meta, fromKey, card);
}

/**
 * Wire a card's body once the file is allowed: the note, Save, or the picture (now, or on its
 * click). `card`: the whole card, whose caution line is said again from the file's first bytes
 * once it is opened.
 */
async function hydratePrivateFileBody(bodyEl, meta, fromKey, card) {
  const failed = () => { bodyEl.innerHTML = '<div class="enc-attach-failed">' + esc(i18n.t('chat.attach_view.cannot_open')) + '</div>'; };
  const way = privateFileWay(meta);
  const words = privateFileNote(meta);
  if (words) {
    const note = bodyEl.querySelector('.enc-attach-note');
    if (note) note.textContent = words;
  }

  // Too large for a browser to open: the note says where it can be opened, and nothing is fetched.
  if (way === 'desktop') return;

  if (way === 'save') {
    const btn = bodyEl.querySelector('.enc-attach-dl');
    if (!btn) return;
    btn.onclick = async (e) => {
      if (e && typeof e.stopPropagation === 'function') e.stopPropagation();
      btn.disabled = true;
      btn.textContent = i18n.t('chat.attach_view.saving');
      const blob = await openPrivateFile(meta, PRIVATE_FILE_SAVE_MAX);
      if (!blob) { failed(); return; }
      // Opened: what is inside it may say more than its name did (a "picture" that is a program).
      privateFileCaution(card, meta);
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = meta.name || 'file';
      document.body.appendChild(a);
      a.click();
      a.remove();
      setTimeout(() => URL.revokeObjectURL(url), 4000);
      btn.disabled = false;
      btn.textContent = i18n.t('common.save');
    };
    return;
  }

  const show = async () => {
    bodyEl.innerHTML = '<div class="enc-attach-loading">' + esc(i18n.t('chat.dm_web.opening_picture')) + '</div>';
    const url = await openPrivatePicture(meta);
    if (!url) { failed(); return; }
    privateFileCaution(card, meta);
    const img = document.createElement('img');
    img.src = url;
    img.alt = meta.name || i18n.t('server_settings.page.new_role_image');
    img.className = 'enc-attach-img';
    img.loading = 'lazy';
    img.onclick = () => window.open(url, '_blank');
    bodyEl.innerHTML = '';
    bodyEl.appendChild(img);
  };
  if (privateFilePictureNow(meta, fromKey)) {
    await show();
    return;
  }
  const load = bodyEl.querySelector('.enc-attach-load');
  if (!load) return;
  load.onclick = async (e) => {
    if (e && typeof e.stopPropagation === 'function') e.stopPropagation();
    privateFilesLoaded.add(meta.url);
    await show();
  };
}

// ── Voice messages (2026-12-08, docs/design/voice-messages.md) ──
// A voice message is a private file whose marker says `"voice":{"ms":N}` (crypto.js
// pqFileMetaVoiceMs). It is drawn as a player row (chat-voice-notes.js drawPlayer), held to the
// same Files in messages rules as any file: Never on the sender's profile card shows the line
// alone; a file not accepted asks first and fetches nothing until the click; and Play fetches and
// opens it as any private file (openPrivateFile: this device's kept copy first).

/** A voice message's length in milliseconds when this file is one, else null. */
function privateFileVoiceMs(meta) {
  return typeof pqFileMetaVoiceMs === 'function' ? pqFileMetaVoiceMs(meta) : null;
}

/** Who sent it, by name: mine is my name; anyone else's as the member list has it. */
function privateFileSenderName(fromKey) {
  const mine = typeof myKey === 'string' && !!myKey && typeof fromKey === 'string' && fromKey.toLowerCase() === myKey.toLowerCase();
  if (mine && typeof myName === 'string' && myName) return myName;
  return typeof reachDisplayName === 'function' ? reachDisplayName(fromKey) : String(fromKey || '').slice(0, 8);
}

/** Wire a voice message's row: the line, the question, or the player. */
function hydrateVoiceNote(box, meta, fromKey, ms) {
  if (!box || !window.HosVoiceNotes) return;
  const draw = () => HosVoiceNotes.drawPlayer(box, {
    meta, ms, sender: privateFileSenderName(fromKey), open: (max) => openPrivateFile(meta, max),
  });
  if (privateFileAccepted(meta, fromKey)) {
    draw();
    return;
  }
  const never = privateFilePersonVerdict(meta, fromKey).id === 'never';
  HosVoiceNotes.drawAsk(box, privateFileAskWords(fromKey, meta), never ? null : () => {
    // This one voice message, for this page: the person's own click.
    privateFilesAccepted.add(meta.url);
    draw();
  });
}

window.privateFileHtml = privateFileHtml;
window.hydratePrivateFile = hydratePrivateFile;

// DM previews loaded from the zero-knowledge relay arrive as the raw E2EE
// envelope ({"v":1,"r":{...}}), the relay can't decrypt them. Never show that
// ciphertext; collapse it to a lock placeholder (matches the incoming-DM
// handler in app.js and native's clean DM list).
function dmSafePreview(raw) {
  raw = String(raw || '');
  if (/^\s*\{\s*"v"\s*:\s*\d/.test(raw) || raw.includes('"ek_ct') || /"r"\s*:\s*\{/.test(raw)) {
    return '🔒 ' + i18n.t('chat.dm_web.preview_encrypted');
  }
  // Encrypted attachment marker: show a friendly label, never the base64.
  const fm = (typeof pqParseFileMarker === 'function') ? pqParseFileMarker(raw) : null;
  // A voice message: "(a voice message)", as the desktop app's list and footer say it (rows.rs preview).
  if (fm && privateFileVoiceMs(fm) !== null && window.i18n && typeof i18n.t === 'function') return i18n.t('chat.preview_voice_message');
  if (fm) return ((fm.mime || '').startsWith('image/') ? '🔒 ' + i18n.t('chat.dm_web.preview_photo') : '🔒 ' + (fm.name || i18n.t('chat.reply_preview.file')));
  // An invitation to a group: its name, never its ticket (chat-people.js).
  const inv = typeof hosPeople !== 'undefined' ? hosPeople.parseInvite(raw) : null;
  if (inv) return window.i18n ? i18n.t('chat.invite.preview', { group: inv.groupName || i18n.t('chat.invite.unnamed') }) : inv.groupName;
  return raw;
}

/** Render the DM conversation list in the sidebar. */
function renderDmList() {
  const list = document.getElementById('dm-list');
  // Delete my server mailbox is in the DMs cog's menu, as the desktop's (toggleDmSettingsMenu).
  // Contact requests ("who can reach me", step B): name only, Accept and
  // Ignore, above the conversations (chat-privacy.js draws and wires them).
  // Above them, while the protected setup is on, its always-visible line
  // (10h, chat-protected.js): the person it protects is told.
  const statusHtml = (typeof protectedStatusLineHtml === 'function') ? protectedStatusLineHtml('dm') : '';
  const requestsHtml = statusHtml + ((typeof contactRequestsSidebarHtml === 'function') ? contactRequestsSidebarHtml() : '');
  if (dmConversations.length === 0) {
    // The desktop's one line (left_panel.rs: small, muted, 16 px in).
    const none = i18n.t('chat.left_panel.no_dms');
    list.innerHTML = requestsHtml + '<div class="section-empty">' + esc(none) + '</div>';
    if (typeof wireContactRequestButtons === 'function') wireContactRequestButtons(list);
    if (typeof window.refreshUnifiedLeftHeaderCounts === 'function') window.refreshUnifiedLeftHeaderCounts();
    return;
  }

  list.innerHTML = requestsHtml + dmConversations.map(c => {
    const isActive = activeDmPartner === c.partner_key;
    const unread = c.unread_count > 0 ? '<span class="dm-unread"></span>' : '';
    const timeStr = formatTime(c.last_timestamp);
    // Web keeps name-only (+ unread dot) with a right-aligned time, NO
    // message preview: the relay-stored DM body is an opaque E2EE envelope
    // here, so a sidebar preview would mostly render the lock placeholder
    // (original decision: operator, 2026-05-27). NOTE the native app DOES
    // show a decrypted last-message preview under each DM name as of
    // v0.715 (operator-approved, 2026-07-06) — it decrypts on arrival, so
    // its preview is real text. Don't "fix" native back to name-only for
    // parity; the two clients intentionally differ until web can decrypt
    // at list-render time.
    // The conversation's bell (notifications rung 2, chat-notify.js): Mute conversation, as the
    // desktop's right-click; a right-click on the row opens the same menu.
    const dmBell = window.HosChatNotify ? HosChatNotify.dmBellHtml(c.partner_key) : '';
    // Unread, its name in the primary text colour, as the desktop's (sidebar.css; left_panel.rs).
    const rowClass = isActive ? 'dm-item active' : 'dm-item'; // i18n-exempt: a CSS class, not words
    return `<div class="${rowClass}" data-unread="${c.unread_count > 0 ? 1 : 0}" data-dm-key="${esc(c.partner_key)}" ${hosOn.attr('click', `openDmConversation(${hosArg(c.partner_key)}, ${hosArg(c.partner_name)})`)}>
      <span class="dm-name"${HosPersonColor.style(HosPersonColor.hueOfKey(c.partner_key), 'dm')}>${esc(c.partner_name)} ${unread}</span>
      <span class="dm-time">${timeStr}</span>${dmBell}
    </div>`;
  }).join('');
  if (window.hosEmoji) hosEmoji.parse(list);
  if (typeof wireContactRequestButtons === 'function') wireContactRequestButtons(list);
  if (typeof window.refreshUnifiedLeftHeaderCounts === 'function') window.refreshUnifiedLeftHeaderCounts();
  // The chat button's dot counts unread DMs too (chat-notify.js unreadChats, 2026-12-18).
  if (window.HosChatNotify && window.HosChatNotify.refreshCounts) window.HosChatNotify.refreshCounts();
}

// ── The DMs cog's menu (2026-12-19, the website looks like the app) ──
// As the desktop's DM settings popup (left_panel.rs): its title, a line, Clear all DMs and Delete
// my server mailbox (each held 5 s, never a click: operator 2026-08-24 and 2026-08-25;
// hold-confirm.js, the twin of chat.rs hold_to_confirm_button), and the DM notification switch,
// which waits for the server's answer (chat-notify.js toggleDm). The desktop's "How much of each
// message" choice is left out: this list shows names only (renderDmList says why). It sits where the
// desktop's does: 100 px left of the cog, 4 px below it; a press outside it or Esc closes it.

/** Open the menu under the cog `anchor`, or close it when it is open. */
function toggleDmSettingsMenu(anchor) {
  if (document.getElementById('dm-settings-menu')) { closeDmSettingsMenu(); return; }
  const T = (k) => ((window.i18n && i18n.t) ? i18n.t(k) : k);
  const menu = document.createElement('div');
  menu.id = 'dm-settings-menu';
  menu.className = 'hos-popup';
  menu.setAttribute('role', 'menu');
  const title = document.createElement('div');
  title.className = 'hos-popup-title';
  title.textContent = T('chat.left_panel.dm_settings');
  menu.appendChild(title);
  menu.appendChild(document.createElement('hr'));
  const hold = (id, idle, holding, tip, onConfirm) => {
    const row = document.createElement('div');
    row.id = id;
    row.className = 'hos-hold';
    row.setAttribute('role', 'button');
    row.setAttribute('data-tip-desc', T(tip));
    const ring = document.createElement('span');
    ring.className = 'hold-ring';
    ring.setAttribute('aria-hidden', 'true');
    const before = document.createElement('span');
    before.className = 'hold-idle';
    before.textContent = T(idle);
    const during = document.createElement('span');
    during.className = 'hold-held';
    during.textContent = T(holding);
    row.appendChild(ring);
    row.appendChild(before);
    row.appendChild(during);
    if (window.holdToConfirm) holdToConfirm(row, { seconds: 5, onConfirm: () => { closeDmSettingsMenu(); onConfirm(); } });
    menu.appendChild(row);
  };
  hold('dm-clear-hold', 'chat.left_panel.clear_dms', 'chat.left_panel.clear_dms_holding', 'chat.left_panel.clear_dms_tip', clearAllDms);
  hold('purge-mailbox-btn', 'chat.left_panel.purge_mailbox', 'chat.left_panel.purge_mailbox_holding', 'chat.left_panel.purge_mailbox_tip', purgeServerMailbox);
  const sw = document.createElement('button');
  sw.type = 'button';
  sw.id = 'dm-notify-switch';
  sw.className = 'hos-button secondary';
  sw.addEventListener('click', () => {
    if (sw.getAttribute('aria-disabled') === 'true') return;
    closeDmSettingsMenu();
    if (window.HosChatNotify) HosChatNotify.toggleDm();
  });
  menu.appendChild(sw);
  document.body.appendChild(menu);
  refreshDmSettingsMenu();
  // The desktop asks for the stored switches the first time the menu opens.
  if (window.HosChatNotify && !HosChatNotify.prefsLoaded() && HosChatNotify.askPrefs) HosChatNotify.askPrefs();
  const r = anchor && anchor.getBoundingClientRect ? anchor.getBoundingClientRect() : { left: 104, bottom: 0 };
  menu.style.left = Math.max(4, Math.round(r.left - 100)) + 'px';
  menu.style.top = Math.round(r.bottom + 4) + 'px';
  dmMenuAnchor = anchor || null;
  document.addEventListener('pointerdown', dmMenuOutside, true);
  document.addEventListener('keydown', dmMenuKey, true);
}

/** The switch's words as the server holds it; it waits, greyed, until the server has answered. */
function refreshDmSettingsMenu() {
  const sw = document.getElementById('dm-notify-switch');
  if (!sw) return;
  const T = (k) => ((window.i18n && i18n.t) ? i18n.t(k) : k);
  const n = window.HosChatNotify;
  const loaded = !!(n && n.prefsLoaded());
  sw.textContent = T(!loaded ? 'notifications.dm_wait' : (n.dmOn() ? 'notifications.dm_on' : 'notifications.dm_off'));
  sw.setAttribute('aria-disabled', loaded ? 'false' : 'true');
  sw.setAttribute('data-tip-desc', T(loaded ? 'notifications.kind_dm_hint' : 'notifications.dm_wait_hint'));
}
window.refreshDmSettingsMenu = refreshDmSettingsMenu;

let dmMenuAnchor = null;
function closeDmSettingsMenu() {
  const menu = document.getElementById('dm-settings-menu');
  if (menu) menu.remove();
  dmMenuAnchor = null;
  document.removeEventListener('pointerdown', dmMenuOutside, true);
  document.removeEventListener('keydown', dmMenuKey, true);
}
/** A press outside the menu closes it; the cog's own press is left to the cog (it toggles). */
function dmMenuOutside(e) {
  const menu = document.getElementById('dm-settings-menu');
  if (!menu || menu.contains(e.target) || (dmMenuAnchor && dmMenuAnchor.contains(e.target))) return;
  closeDmSettingsMenu();
}
function dmMenuKey(e) { if (e.key === 'Escape') closeDmSettingsMenu(); }

/** Clear all DMs, held in the cog's menu as the desktop's: this browser's copy of every
 *  conversation is erased (the tip says so: only another device's copy remains). */
async function clearAllDms() {
  if (window.hosDmStore && hosDmStore.ready && !hosDmStore.readOnly) {
    for (const peer of [...hosDmStore.conversations.keys()]) await hosDmStore.deleteConversation(peer);
  }
  if (activeDmPartner && typeof closeDmView === 'function') closeDmView();
  dmConversations = [];
  renderDmList();
}
