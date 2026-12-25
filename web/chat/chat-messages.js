// ── chat-messages.js ──────────────────────────────────────────────────────
// Reactions, message editing, pins, typing indicator, image upload, threads.
// Depends on: app.js globals (ws, myKey, myName, activeChannel, esc, formatBody,
//   addChatMessage, appendMessage)
// ─────────────────────────────────────────────────────────────────────────

// ── Emoji Reactions ──
// The palette lives in data/reactions.json (one source shared with the native
// picker and the relay allowlist; served by nginx at /data/reactions.json):
// `top` is the expanded pill's quick row, `all` its ∞ panel (view/pillPopup.js,
// native's pill_expand). The literals below are only the offline fallback.
// Entries are BARE (no U+FE0F) to match the relay's canonical stored form.
let REACTION_EMOJIS = ['❤', '👍', '👎', '😂', '🤣', '😢', '😡', '🔥', '💯', '⭐'];
let REACTION_ALL = REACTION_EMOJIS.slice();
fetch('/data/reactions.json')
  .then(function (r) { return r.ok ? r.json() : null; })
  .then(function (d) {
    if (d && Array.isArray(d.top) && d.top.length) REACTION_EMOJIS = d.top;
    if (d && Array.isArray(d.all) && d.all.length) REACTION_ALL = d.all;
  })
  .catch(function () { /* offline: keep the fallback */ });
// Track reactions: key = "fromKey:timestamp", value = { emoji: Set(reactorKeys) }
const messageReactions = {};

/**
 * A P2P group is open (BUG-178), or the scratch pad (10m R10, the desktop
 * app's is_private_channel, which counts "scratchpad"): nothing that sends a
 * message's text or reactions to the server (a reaction, an edit, a server
 * pin, a delete).
 */
function privateViewOpen() {
  if (typeof window !== 'undefined' && (window.activeP2pGroup || window.activeOrgChat)) return true;
  return typeof scratchPadOpen === 'function' && scratchPadOpen();
}

function sendReaction(targetFrom, targetTs, emoji) {
  if (!ws || ws.readyState !== WebSocket.OPEN) return;
  if (privateViewOpen()) return;
  ws.send(JSON.stringify({
    type: 'reaction',
    target_from: targetFrom,
    target_timestamp: Number(targetTs),
    emoji: emoji,
    from: myKey,
    from_name: myName,
    channel: activeChannel,
  }));
  // Not applied here: the server sends every reaction back to everyone, the sender too, and a
  // reaction is a toggle, so applying it here as well took it straight back off (seen
  // 2026-10-22: a reaction showed for a moment and vanished until the page was reloaded). The
  // desktop app waits for the server's copy the same way (chat.rs, pending_reactions).
}

/** Is this key someone I blocked (app.js isBlockedKey, step C)? Their reactions and thread replies are not shown. */
function fromBlockedKey(reactorKey) {
  return typeof isBlockedKey === 'function' && isBlockedKey(reactorKey);
}

function applyReaction(targetFrom, targetTs, emoji, reactorKey, reactorName) {
  if (fromBlockedKey(reactorKey)) return;
  const rKey = targetFrom + ':' + targetTs;
  if (!messageReactions[rKey]) messageReactions[rKey] = {};
  if (!messageReactions[rKey][emoji]) messageReactions[rKey][emoji] = new Set();

  const set = messageReactions[rKey][emoji];
  if (set.has(reactorKey)) {
    set.delete(reactorKey); // Toggle off.
    if (set.size === 0) delete messageReactions[rKey][emoji];
  } else {
    set.add(reactorKey); // Toggle on.
  }
  renderReactions(targetFrom, targetTs);
}

function renderReactions(targetFrom, targetTs) {
  const rKey = targetFrom + ':' + targetTs;
  const reactions = messageReactions[rKey] || {};
  // Find the reactions div in the DOM.
  const msgEl = document.querySelector(`.reactions[data-from="${targetFrom}"][data-ts="${targetTs}"]`);
  if (!msgEl) return;

  // Inside the timestamp pill, as native paints them (view/timestampPill.js), counted without
  // anyone I blocked (a reaction from before the block too).
  msgEl.innerHTML = reactionBadgesHTML(reactions, { myKey, from: targetFrom, ts: targetTs, esc, hidden: fromBlockedKey });
  if (window.hosEmoji) hosEmoji.parse(msgEl);
  // An open expanded pill sits at the pill's right edge, which just moved.
  if (typeof repositionPillPopup === 'function') repositionPillPopup();
}

// Apply a reaction from sync (add-only, no toggle).
function applyReactionSync(targetFrom, targetTs, emoji, reactorKey) {
  if (fromBlockedKey(reactorKey)) return;
  const rKey = targetFrom + ':' + targetTs;
  if (!messageReactions[rKey]) messageReactions[rKey] = {};
  if (!messageReactions[rKey][emoji]) messageReactions[rKey][emoji] = new Set();
  messageReactions[rKey][emoji].add(reactorKey);
  renderReactions(targetFrom, targetTs);
}

/**
 * The room's reactions as the server holds them (`list`, newest first), read again after this
 * socket fell behind (chat-room-history.js, BUG-466 (1); the desktop's room_history.rs
 * take_reactions). When the answer holds them all (fewer than `asked`), each line shows exactly
 * these, so one taken back while the socket was behind is gone too; when it may have been cut
 * short, they are only added, as on opening the room, since a line it leaves out may have some.
 */
function takeRoomReactions(list, asked) {
  if (list.length >= asked) {
    for (const r of list) applyReactionSync(r.target_from, r.target_timestamp, r.emoji, r.reactor_key);
    return;
  }
  // A line bridged from another server is left as it is (the desktop leaves it too).
  const before = Object.keys(messageReactions).filter((k) => !k.startsWith('fed:'));
  for (const k of before) delete messageReactions[k];
  // Oldest first, so each emoji lists its reactors in the order they reacted.
  for (const r of list.slice().reverse()) {
    if (!r || !r.emoji || fromBlockedKey(r.reactor_key)) continue;
    const rKey = r.target_from + ':' + r.target_timestamp;
    if (!messageReactions[rKey]) messageReactions[rKey] = {};
    if (!messageReactions[rKey][r.emoji]) messageReactions[rKey][r.emoji] = new Set();
    messageReactions[rKey][r.emoji].add(r.reactor_key);
  }
  // Every line whose reactions may have changed is drawn again: those that had some, and those
  // that have some now.
  const lines = new Set(before.concat(Object.keys(messageReactions)));
  for (const rKey of lines) {
    const at = rKey.lastIndexOf(':');
    renderReactions(rKey.slice(0, at), rKey.slice(at + 1));
  }
}

// Load reactions from the API for the current channel and apply them.
async function loadReactionsForChannel(channelId) {
  try {
    const resp = await chatRead('reactions', channelId, { limit: 500 }); // signed for a member (app.js)
    const data = await resp.json();
    // Another room opened while this read was on its way: its reactions are not for the rows shown
    // (BUG-590, as loadHistory's answer: chat-room-history.js, OPENING A ROOM).
    if (channelId !== activeChannel) return;
    if (data.reactions && data.reactions.length > 0) {
      for (const r of data.reactions) {
        applyReactionSync(r.target_from, r.target_timestamp, r.emoji, r.reactor_key);
      }
    }
  } catch (e) {
    console.warn('Failed to load reactions:', e);
  }
}

// ── Message Editing ──
function startEditMode(msgEl, originalBody, fromKey, timestamp) {
  const bodyEl = msgEl.querySelector('.body');
  if (!bodyEl || msgEl.querySelector('.edit-area')) return; // Already editing.

  // Strip quote lines from the original body for editing (quotes are read-only context).
  const lines = originalBody.split('\n');
  const editableLines = [];
  let pastQuotes = false;
  for (const line of lines) {
    if (!pastQuotes && line.startsWith('> ')) continue;
    pastQuotes = true;
    editableLines.push(line);
  }
  const editableText = editableLines.join('\n').trim() || originalBody;

  const savedHtml = bodyEl.innerHTML;
  bodyEl.innerHTML = '';

  const editArea = document.createElement('div');
  editArea.className = 'edit-area';

  const textarea = document.createElement('textarea');
  textarea.value = editableText;
  textarea.rows = Math.min(5, editableText.split('\n').length + 1);

  const buttons = document.createElement('div');
  buttons.className = 'edit-buttons';

  const saveBtn = document.createElement('button');
  saveBtn.className = 'edit-save';
  saveBtn.textContent = i18n.t('common.save');
  saveBtn.onclick = async (e) => {
    e.stopPropagation();
    const newContent = textarea.value.trim();
    if (!newContent || newContent.length > getMaxMsgLength()) return;
    // Never my recovery phrase (step F, chat-warnings.js): the edit stays open to fix.
    if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(newContent, i18n.t('chat.message_web.edit_not_saved'))) return;
    // An edit that is a /claim line never reaches the room: the claim goes to the server alone, or
    // the claim help shows, and the message stays as it was (the second review, W5).
    if (typeof takeTypedClaim === 'function' && takeTypedClaim(newContent)) return;
    // Send edit via WebSocket; never from a group, whose text is encrypted (BUG-178).
    if (privateViewOpen()) return;
    if (ws && ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify({
        type: 'edit',
        from: myKey,
        timestamp: Number(timestamp),
        new_content: newContent,
        channel: activeChannel,
      }));
    }
    // Apply locally immediately, its Media cards with it (chat-files-card.js).
    const media = typeof filesCardsPlan === 'function' ? filesCardsPlan(newContent, fromKey) : null;
    bodyEl.innerHTML = formatBody(media ? media.words : newContent);
    if (typeof fillFileCards === 'function') fillFileCards(bodyEl);
    if (media) filesCardsPut(msgEl, media.ids, fromKey, timestamp);
    if (!bodyEl.querySelector('.edited-marker')) {
      const marker = document.createElement('span');
      marker.className = 'edited-marker';
      marker.textContent = i18n.t('chat.message_web.edited');
      bodyEl.appendChild(marker);
    }
    if (window.hosEmoji) hosEmoji.parse(bodyEl);
  };

  const cancelBtn = document.createElement('button');
  cancelBtn.className = 'edit-cancel';
  cancelBtn.textContent = i18n.t('common.cancel');
  cancelBtn.onclick = (e) => {
    e.stopPropagation();
    bodyEl.innerHTML = savedHtml;
    if (window.hosEmoji) hosEmoji.parse(bodyEl);
  };

  // Escape to cancel, Ctrl+Enter to save.
  textarea.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') { cancelBtn.click(); }
    if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { saveBtn.click(); }
  });

  buttons.appendChild(cancelBtn);
  buttons.appendChild(saveBtn);
  editArea.appendChild(textarea);
  editArea.appendChild(buttons);
  bodyEl.appendChild(editArea);
  textarea.focus();
  textarea.setSelectionRange(textarea.value.length, textarea.value.length);
}

/** Draw the words of the line `msgEl` again. Who wrote them goes along, so an edit cannot bring back a
 *  picture the protected setup does not show (10h). Its Media cards follow it (chat-files-card.js). */
function drawBody(msgEl, words) {
  const bodyEl = msgEl.querySelector('.body');
  const from = msgEl.dataset.from;
  const media = typeof filesCardsPlan === 'function' ? filesCardsPlan(words, from) : null;
  bodyEl.innerHTML = formatBody(media ? media.words : words, from);
  if (typeof fillFileCards === 'function') fillFileCards(bodyEl);
  if (media) filesCardsPut(msgEl, media.ids, from, msgEl.dataset.timestamp);
}

/** Draw the badge of a line's writer again, as their role is now. */
function badgeAgain(el) {
  const author = el.querySelector('.meta .author');
  if (!author) return;
  el.querySelectorAll('.meta .role-badge').forEach((badge) => badge.remove());
  const badge = roleBadgeElement(el.dataset.role);
  if (badge) author.after(badge);
}

/** An admin gave a role another name or colour, or the server's list has just come (chat-ui.js onRoleList). */
function roleBadgesChanged() {
  document.querySelectorAll('#messages .message[data-role]').forEach(badgeAgain);
}

/**
 * The server has said who these `people` are (chat-members.js). Lines of theirs drawn before that get
 * their role's letter beside the name, and their links, when the role shows links.
 */
function writersLearned(people) {
  const roles = new Map(people.map((p) => [p.public_key, p.role || '']));
  const links = (role) => !!window.HosChatAccess && HosChatAccess.showsLinks(HosChatAccess.rankForMember(role, 0));
  for (const el of document.querySelectorAll('#messages .message[data-role]')) {
    const role = roles.get(el.dataset.from);
    if (role === undefined || role === el.dataset.role) continue;
    const before = el.dataset.role;
    el.dataset.role = role;
    badgeAgain(el);
    const words = threadParentWords.get(el);
    if (words === undefined || links(before) === links(role) || el.querySelector('.edit-area')) continue;
    const edited = el.querySelector('.body .edited-marker');
    drawBody(el, words);
    if (edited) el.querySelector('.body').appendChild(edited);
    if (window.hosEmoji) hosEmoji.parse(el.querySelector('.body'));
  }
}

function applyEditToDOM(fromKey, timestamp, newContent) {
  const msgEl = document.querySelector(`.message[data-from="${fromKey}"][data-timestamp="${timestamp}"]`);
  if (!msgEl) return;
  const bodyEl = msgEl.querySelector('.body');
  if (!bodyEl) return;
  drawBody(msgEl, newContent);
  // Add (edited) marker if not present.
  if (!bodyEl.querySelector('.edited-marker')) {
    const marker = document.createElement('span');
    marker.className = 'edited-marker';
    marker.textContent = i18n.t('chat.message_web.edited');
    bodyEl.appendChild(marker);
  }
  if (window.hosEmoji) hosEmoji.parse(bodyEl);
  // Its words are the edited ones now, for a thread opened on it and a room read again (below).
  if (threadParentWords.has(msgEl)) rememberThreadParent(msgEl, newContent);
}

// ── Pin System ──
let currentPins = []; // Array of pin objects for the active channel.

function togglePinList() {
  const list = document.getElementById('pin-list');
  list.classList.toggle('open');
}

/**
 * A DM, a group, an organisation's chat or the scratch pad opens: what belongs to the room left
 * behind goes. Its line above the box saying who can read it (GitHub #93: the scratch pad, opened
 * from #global, said "Anyone can read this, even without signing up."), the #rules banner, and its
 * pins, which a private view has none of (a pin would carry its words to the server, BUG-178): the
 * pinned text, the list and the composer's count (seen 2026-10-22: "📌 1" from #global in a DM with Ada).
 * Called once the new view is the one open (app.js roomViewOpen, isScratchPad).
 */
function leaveRoomForPrivateView() {
  renderAudienceLine(); // app.js, and the next
  updateRulesBanner();
  renderPinnedText();
  const list = document.getElementById('pin-list');
  if (list) list.classList.remove('open');
  const count = document.getElementById('composer-pin-count');
  if (count) count.textContent = '';
  for (const id of ['server-pins-section', 'my-pins-section']) {
    const s = document.getElementById(id);
    if (s) s.style.display = 'none';
  }
  const empty = document.getElementById('pins-empty');
  if (empty) empty.style.display = 'block';
}
window.leaveRoomForPrivateView = leaveRoomForPrivateView;

/** The text pinned at the open room's top (pinned-text.js), or nothing over a private view. */
function renderPinnedText() {
  const box = document.getElementById('room-pinned');
  if (!box || !window.HosPinnedText) return;
  const ch = !roomViewOpen() || isScratchPad() ? null : channelList.find((c) => c.id === activeChannel);
  HosPinnedText.draw(box, ch, currentPins, () => {
    document.getElementById('pin-list').classList.add('open');
  });
}

function renderPins() {
  renderPinnedText();
  const serverSection = document.getElementById('server-pins-section');
  const serverContainer = document.getElementById('server-pins');
  const mySection = document.getElementById('my-pins-section');
  const myContainer = document.getElementById('my-pins');
  const myPins = getMyPins();
  const total = currentPins.length + myPins.length;
  // The composer's pin button carries the count, as native's "📌 N"; its list says so when there is
  // nothing pinned.
  const composerCount = document.getElementById('composer-pin-count');
  if (composerCount) composerCount.textContent = total ? String(total) : '';
  const empty = document.getElementById('pins-empty');
  if (empty) empty.style.display = total ? 'none' : 'block';

  if (total === 0) {
    document.getElementById('pin-list').classList.remove('open');
    serverSection.style.display = 'none';
    mySection.style.display = 'none';
    return;
  }

  // Determine if user is admin/mod for showing server unpin buttons.
  const myRole = (peerData[myKey] && peerData[myKey].role) ? peerData[myKey].role : '';
  const isStaff = HosRoles.isStaffRole(myRole); // the owner too (/shared/roles.js)

  // Server pins.
  if (currentPins.length > 0) {
    serverSection.style.display = 'block';
    let html = '';
    currentPins.forEach((pin, i) => {
      const time = formatTime(pin.original_timestamp);
      const unpinBtn = isStaff
        ? `<button class="pin-unpin" ${hosOn.attr('click', `event.stopPropagation();unpinServer(${hosNum(i + 1)})`)} title="${esc(i18n.t('chat.modals.unpin'))}">✕</button>`
        : '';
      html += `<div class="pin-card" ${hosOn.attr('click', `this.classList.toggle('expanded')`)}>${unpinBtn}
        <div class="pin-card-author"${HosPersonColor.style(HosPersonColor.hueOfKey(pin.from_key))}>${esc(pin.from_name)}</div>
        <div class="pin-card-body">${esc(pin.content)}</div>
        <div class="pin-expand-hint"><span class="hint-expand">▸ ${esc(i18n.t('chat.message_web.expand'))}</span><span class="hint-collapse">▴ ${esc(i18n.t('chat.message_web.collapse'))}</span></div>
        <div class="pin-card-meta">${esc(i18n.t('chat.message_web.pinned_by', { name: pin.pinned_by || '', time }))}</div>
      </div>`;
    });
    serverContainer.innerHTML = html;
  } else {
    serverSection.style.display = 'none';
    serverContainer.innerHTML = '';
  }

  // Personal pins.
  if (myPins.length > 0) {
    mySection.style.display = 'block';
    let html = '';
    myPins.forEach((pin, i) => {
      const time = formatTime(pin.original_timestamp);
      html += `<div class="pin-card" ${hosOn.attr('click', `this.classList.toggle('expanded')`)}><button class="pin-unpin" ${hosOn.attr('click', `event.stopPropagation();removeMyPin(${hosNum(i)})`)} title="${esc(i18n.t('chat.transfer_rows.remove'))}">✕</button>
        <div class="pin-card-author"${HosPersonColor.style(HosPersonColor.hueOfKey(pin.from_key))}>${esc(pin.from_name)}</div>
        <div class="pin-card-body">${esc(pin.content)}</div>
        <div class="pin-expand-hint"><span class="hint-expand">▸ ${esc(i18n.t('chat.message_web.expand'))}</span><span class="hint-collapse">▴ ${esc(i18n.t('chat.message_web.collapse'))}</span></div>
        <div class="pin-card-meta">${time}</div>
      </div>`;
    });
    myContainer.innerHTML = html;
  } else {
    mySection.style.display = 'none';
    myContainer.innerHTML = '';
  }

  if (window.hosEmoji) { hosEmoji.parse(serverContainer); hosEmoji.parse(myContainer); }
}

function unpinServer(index) {
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: 'chat', from: myKey, from_name: myName, content: '/unpin ' + index, timestamp: Date.now(), channel: activeChannel }));
  }
}

function removeMyPin(index) {
  let pins = getMyPins();
  pins.splice(index, 1);
  setMyPins(pins);
  renderPins();
}

async function loadPinsForChannel(channelId) {
  try {
    const resp = await chatRead('pins', channelId); // signed for a member (app.js)
    const data = await resp.json();
    // Another room opened while this read was on its way: its pins never replace the open room's
    // (BUG-590, as loadHistory's answer: chat-room-history.js, OPENING A ROOM).
    if (channelId !== activeChannel) return;
    currentPins = data.pins || [];
    renderPins();
  } catch (e) {
    console.warn('Failed to load pins:', e);
    if (channelId !== activeChannel) return;
    currentPins = [];
    renderPins();
  }
}

function pinMessageFromUI(fromKey, fromName, content, timestamp) {
  if (privateViewOpen()) return; // a group message's text never goes to the server (BUG-178)
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({
      type: 'pin_request',
      from_key: fromKey,
      from_name: fromName,
      content: content,
      timestamp: Number(timestamp),
      channel: activeChannel,
    }));
  }
}

// ── Personal Pins (client-side, localStorage) ──
function getMyPins() {
  try { return JSON.parse(localStorage.getItem('my_pins_' + activeChannel) || '[]'); }
  catch { return []; }
}
function setMyPins(pins) {
  localStorage.setItem('my_pins_' + activeChannel, JSON.stringify(pins));
}
function toggleMyPin(fromKey, fromName, content, timestamp) {
  let pins = getMyPins();
  const idx = pins.findIndex(p => p.from_key === fromKey && p.original_timestamp === Number(timestamp));
  if (idx >= 0) {
    pins.splice(idx, 1);
  } else {
    pins.push({ from_key: fromKey, from_name: fromName, content: content, original_timestamp: Number(timestamp), pinned_at: Date.now() });
  }
  setMyPins(pins);
  renderPins();
}

// ── Typing Indicator ──
let typingTimers = {};   // key → timeout id
let typingNames = {};    // key → display name
let lastTypingSent = 0;  // throttle outbound typing events

function showTypingIndicator(name) {
  // (Someone I blocked never reaches here: app.js drops their `typing` by key.)
  // Track who is typing, clear after 3 seconds of no updates.
  const key = name;
  typingNames[key] = name;
  clearTimeout(typingTimers[key]);
  typingTimers[key] = setTimeout(() => {
    delete typingNames[key];
    delete typingTimers[key];
    renderTypingIndicator();
  }, 3000);
  renderTypingIndicator();
}

function renderTypingIndicator() {
  const el = document.getElementById('typing-indicator');
  const names = Object.values(typingNames);
  if (names.length === 0) {
    el.textContent = '';
  } else if (names.length === 1) {
    el.textContent = i18n.t('chat.composer.typing_one', { name: names[0] });
  } else if (names.length === 2) {
    el.textContent = i18n.t('chat.composer.typing_two', { first: names[0], second: names[1] });
  } else {
    el.textContent = i18n.t('chat.message_web.typing_several');
  }
}

// ── Image handling ──
function loadImage(placeholder, url) {
  // Replace placeholder with loaded image. Click image to collapse, right-click/long-press for full size.
  const img = document.createElement('img');
  img.className = 'img-loaded';
  img.src = url;
  img.alt = i18n.t('server_settings.page.role_col_image');
  img.title = i18n.t('chat.message_web.picture_hint');
  img.onclick = (e) => {
    e.preventDefault();
    // Collapse back to placeholder.
    const newPlaceholder = document.createElement('span');
    newPlaceholder.className = 'img-placeholder';
    newPlaceholder.innerHTML = hosIcon('image', 14) + ' ' + esc(i18n.t('chat.dm_web.picture_load'));
    newPlaceholder.onclick = () => loadImage(newPlaceholder, url);
    img.replaceWith(newPlaceholder);
    if (window.hosEmoji) hosEmoji.parse(newPlaceholder);
  };
  // Middle-click or Ctrl+click opens in new tab.
  img.onauxclick = (e) => { if (e.button === 1) window.open(url, '_blank'); };
  placeholder.replaceWith(img);
}

// The largest file sent into a private conversation (a DM, a group, the
// scratch pad) until the server has said my own private limit, and the
// fallback for a server's room until it has said my upload limit. The server
// says both in my own peer-list entry: `upload_limit_mb` (my role's limit for
// one file in a room, window.myUploadLimitBytes, 2026-10-10) and
// `private_limit_mb` (my role's largest file in a private conversation,
// window.myPrivateLimitBytes, 2026-10-11, Server Settings > Roles), which the
// server holds an encrypted upload to instead of the room's limit.
const MAX_ATTACHMENT_BYTES = 6 * 1024 * 1024;

/** The most a file may be for where it is going now: the desktop app's attach_send.rs limit_for. */
function attachmentLimit() {
  const known = (n) => Number.isFinite(n) && n > 0;
  // A private conversation: my role's private limit, once the server has said it.
  if (privateConversationNow()) {
    const priv = Number(window.myPrivateLimitBytes);
    return known(priv) ? priv : MAX_ATTACHMENT_BYTES;
  }
  const mine = Number(window.myUploadLimitBytes);
  return known(mine) ? mine : MAX_ATTACHMENT_BYTES;
}

/**
 * POST an upload, saying how much of it has gone (`onProgress(fraction)`, 0 to 1), so a slow phone
 * connection shows it moving rather than one unchanging line (the phone check of 2026-10-12).
 * Answers the way fetch's Response does: ok, status, text(), json(). Without XMLHttpRequest it is
 * plain fetch, with no progress.
 */
function uploadPost(url, body, onProgress) {
  if (typeof XMLHttpRequest !== 'function') return fetch(url, { method: 'POST', body });
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest();
    xhr.open('POST', url);
    if (xhr.upload && onProgress) {
      xhr.upload.onprogress = (e) => { if (e && e.lengthComputable && e.total > 0) onProgress(e.loaded / e.total); };
    }
    xhr.onload = () => {
      const text = xhr.responseText || '';
      resolve({ ok: xhr.status >= 200 && xhr.status < 300, status: xhr.status, text: async () => text, json: async () => JSON.parse(text) });
    };
    xhr.onerror = () => reject(new Error(i18n.t('chat.upload_web.connection_lost')));
    xhr.onabort = () => reject(new Error(i18n.t('chat.upload_web.stopped')));
    xhr.send(body);
  });
}

/** The upload line's words with how much has gone: "Uploading clip.mp4… 42%". */
function uploadingWords(name, fraction) {
  const pct = Math.max(0, Math.min(100, Math.floor((fraction || 0) * 100)));
  return i18n.t('chat.upload_web.uploading_percent', { file: name, percent: pct });
}

/** The upload address with this session's token, or null before the server has sent one: a bare
 *  key proves nothing about the sender and the server no longer takes it (2026-10-11). */
function uploadBaseUrl() {
  if (!myUploadToken) {
    addSystemMessage(i18n.t('chat.attach_send.not_signed_in_yet'));
    return null;
  }
  return `/api/upload?token=${encodeURIComponent(myUploadToken)}`;
}

function attachmentTooLarge(file) {
  const limit = attachmentLimit();
  if (file && file.size > limit) {
    const sizeMB = (file.size / 1024 / 1024).toFixed(1);
    const limitMB = Math.round(limit / 1024 / 1024);
    addSystemMessage(i18n.t(privateConversationNow() ? 'chat.upload_web.too_large_private' : 'chat.upload_web.too_large',
      { file: file.name, size: sizeMB, limit: limitMB }));
    return true;
  }
  return false;
}

// ── Files leave cleaned (2026-10-11) ──
// docs/design/files-showcase.md, "Files on the sender's device and in
// messages, exact", parts 1 to 3. Every file picked, pasted or dropped here,
// in a public room or a private conversation, is cleaned on this device before
// it is uploaded or encrypted (/shared/upload-clean.js over
// /shared/strip-metadata.js): where it was taken and which camera took it are
// removed, unless the person turns off "Remove location and camera details"
// (on by default, remembered on this device; with the protected setup on, it
// is always on and not shown). The attach step (showAttachStep) appears only
// when there is something to say or decide: hidden details found, a file that
// could not be checked (in public it is not sent; in a DM or a group the
// person is asked "Send it anyway?" and its marker says "unchecked": true),
// or, in a DM, that the other person accepts files only from friends (their
// profile's `accepts_files`). A file with nothing hidden in it goes at once.
// "Show the attach button in private conversations" (Files in messages,
// /shared/files-in-messages.js) hides the button in DMs and groups and stops
// a paste or a drop there too.

/** This device's storage, or null. */
function attachStorage() {
  try { return window.localStorage; } catch (e) { return null; }
}

/** Is the protected setup on, on this device? */
function attachProtectedOn() {
  if (typeof protectedIsOn === 'function') return !!protectedIsOn();
  return !!(window.HosUploadClean && HosUploadClean.protectedSetupOn(attachStorage()));
}

/** Does "Show the attach button in private conversations" let a file go in a DM or a group? */
function attachInPrivateAllowed() {
  const F = window.HosFilesInMessages;
  return !F || F.readSettings(attachStorage()).attach !== false;
}

/** Show or hide the attach button for the conversation on screen (Files in messages). */
function updateAttachButton() {
  const btn = document.getElementById('attach-btn');
  if (!btn || !btn.style) return;
  // No files in an organisation's chat yet (rung 3g carries words only): no attach button there.
  if (window.activeOrgChat) { btn.style.display = 'none'; return; }
  const where = privateConversationNow();
  const inPrivate = where.startsWith('dm:') || where.startsWith('group:');
  btn.style.display = inPrivate && !attachInPrivateAllowed() ? 'none' : '';
  if (where.startsWith('dm:')) askAcceptsFiles(where.slice(3));
  // Voice beside it, in a DM or a group only (chat-voice-notes.js, 2026-12-08).
  if (window.HosVoiceNotes) HosVoiceNotes.refreshButton();
}
window.updateAttachButton = updateAttachButton;

// The people whose profile was asked for here, so their `accepts_files` is known when a file is
// sent to them (one ask per person per page).
const acceptsFilesAsked = new Set();

/** The name a profile is asked for and kept under (the member list's name). */
function attachProfileName(key) {
  const p = (typeof peerData !== 'undefined' && peerData) ? peerData[key] : null;
  if (p && p.display_name) return p.display_name;
  return (typeof activeDmPartner !== 'undefined' && activeDmPartner === key && activeDmPartnerName) ? activeDmPartnerName : '';
}

/** Ask the server for this person's profile once, for its `accepts_files` (only with Files in messages loaded). */
function askAcceptsFiles(key) {
  if (!window.HosFilesInMessages || !key || acceptsFilesAsked.has(key)) return;
  const name = attachProfileName(key);
  if (!name) return;
  if (typeof profileCache !== 'undefined' && profileCache && profileCache[name.toLowerCase()]) return;
  if (typeof ws === 'undefined' || !ws || ws.readyState !== 1) return;
  acceptsFilesAsked.add(key);
  const req = { type: 'profile_request', name };
  const pass = typeof friendPassFor === 'function' ? friendPassFor(key) : null;
  if (pass) req.friend_cert = pass;
  ws.send(JSON.stringify(req));
}

/**
 * The attach step's line about the person a DM goes to, from their published `accepts_files`:
 * "Ann accepts files only from friends. ..." when their app will ask them first; null when it
 * opens for them as usual, or their choice is not known yet (it is asked for then).
 */
function acceptsFilesLine(key) {
  const F = window.HosFilesInMessages;
  const known = acceptsFilesKnown(key);
  if (!F || !known) return null;
  return F.senderLine(known.shown, known.value, known.friend);
}

/**
 * What the person a DM goes to published about files: {value ("nobody", "friends" or "anyone"),
 * friend (whether they count me one), shown (their name here)}, or null when it is not known yet
 * (it is asked for then). The device-to-device offer reads it too (chat-file-transfer.js).
 */
function acceptsFilesKnown(key) {
  const F = window.HosFilesInMessages;
  if (!F || !key) return null;
  const name = attachProfileName(key);
  const known = name && typeof profileCache !== 'undefined' && profileCache ? profileCache[name.toLowerCase()] : null;
  if (!known || !F.acceptsFilesOf(known.accepts_files)) {
    askAcceptsFiles(key);
    return null;
  }
  const store = (window.hosDmStore && hosDmStore.ready) ? hosDmStore : null;
  // They count me a friend when we follow each other and they gave me a pass.
  const friend = !!(store && store.isFriendPeer(key) && store.certFor(key));
  const shown = typeof reachDisplayName === 'function' ? reachDisplayName(key) : name;
  return { value: known.accepts_files, friend, shown };
}

/**
 * The attach step: the file (its type's badge, its name and size: "The file", blue), what is hidden
 * in it, the switch and its lines ("Hidden details", green), then the lines about the person it
 * goes to and the buttons, outside the parts. Built with createElement and textContent (the badge
 * is HosFileRisk.badgeHtml, every text in it escaped). Resolves {send, remove}: send false when
 * Cancel was pressed or the file cannot go.
 */
function showAttachStep(o) {
  const C = window.HosUploadClean;
  const W = C.WORDS;
  return new Promise((resolve) => {
    const old = document.getElementById('attach-step-overlay');
    if (old && typeof old.remove === 'function') old.remove();
    const mk = (tag, cls, text) => {
      const el = document.createElement(tag);
      if (cls) el.className = cls;
      if (text != null) el.textContent = text;
      return el;
    };
    const overlay = mk('div', 'profile-modal-overlay open');
    overlay.id = 'attach-step-overlay';
    overlay.style.zIndex = 'var(--z-shade)';
    const card = mk('div', 'profile-modal attach-step');
    card.setAttribute('role', 'dialog');
    // The step's title and its two parts' titles are the desktop app's (src/gui/pages/chat/attach_step.rs).
    card.setAttribute('aria-label', keepT('chat.attach_step.title'));
    card.appendChild(mk('h3', 'attach-step-heading', keepT('chat.attach_step.title')));
    // Two parts in the chat sidebar's colours, darker (/shared/tint-section.css, 2026-10-17; the
    // desktop app's "Send a file", gui/widgets/tint_section.rs): the file, and what is hidden in it.
    const section = (tint, title) => {
      const s = mk('div', 'tint-section tint-' + tint);
      s.appendChild(mk('div', 'tint-section-title', title));
      card.appendChild(s);
      return s;
    };
    const fileSection = section('blue', keepT('chat.attach_step.the_file'));
    const sizeMB = (Number(o.file.size) || 0) / 1024 / 1024;
    const fileRow = mk('div', 'attach-step-file');
    // Its type, just before its name, always (app.js fileBadgeFill): by its name now, then from its
    // first bytes, read on this device, so a file named like a picture over a program's shows red.
    const badge = fileRow.appendChild(mk('span', 'file-badge-slot attach-step-badge'));
    fileRow.appendChild(mk('span', 'attach-step-title', o.file.name));
    fileRow.appendChild(mk('span', 'attach-step-size', sizeMB >= 0.1 ? sizeMB.toFixed(1) + ' MB' : Math.max(1, Math.round((Number(o.file.size) || 0) / 1024)) + ' KB'));
    fileSection.appendChild(fileRow);
    // A picture made at phone size (chat-data-saving.js, 2026-11-30): what it will send, why, and
    // "Send the original" (off where the original is over the limit, saying so).
    let originalBox = null;
    const phoneLines = [];
    if (o.pic) {
      for (const line of HosDataSaving.phoneSizeLines(o.pic)) phoneLines.push(fileSection.appendChild(mk('p', 'attach-step-phone-size', line)));
      if (o.pic.originalTooBig) {
        fileSection.appendChild(mk('p', 'attach-step-phone-size', o.pic.originalTooBig));
      } else {
        const label = mk('label', 'attach-step-switch');
        originalBox = document.createElement('input');
        originalBox.type = 'checkbox';
        originalBox.checked = false;
        originalBox.dataset.attachStep = 'original';
        originalBox.setAttribute('data-i18n-tip', 'attach_shrink.send_original_hint');
        label.setAttribute('data-tip-desc', keepT('attach_shrink.send_original_hint'));
        label.appendChild(originalBox);
        label.appendChild(mk('span', null, keepT('attach_shrink.send_original')));
        fileSection.appendChild(label);
      }
    }
    const atPhoneSize = () => !!o.pic && !(originalBox && originalBox.checked);
    if (typeof fileBadgeFill === 'function') {
      fileBadgeFill(badge, o.file.name, null);
      try {
        if (o.file && typeof o.file.slice === 'function') {
          Promise.resolve(o.file.slice(0, 16).arrayBuffer())
            .then((b) => fileBadgeFill(badge, o.file.name, new Uint8Array(b)))
            .catch(() => { /* not readable: its name's badge stays */ });
        }
      } catch (e) { /* not readable: its name's badge stays */ }
    }
    const details = section('green', keepT('chat.attach_step.hidden_details'));
    // At phone size a new picture is made: none of its hidden details go with it.
    const goneLine = o.pic ? details.appendChild(mk('p', 'attach-step-gone', keepT('attach_shrink.details_gone'))) : null;
    if (o.clean.summary) {
      details.appendChild(mk('p', 'attach-step-summary', o.clean.summary));
      const list = mk('ul', 'attach-step-details');
      for (const d of o.clean.details || []) list.appendChild(mk('li', null, d.words));
      details.appendChild(list);
    }
    let box = null;
    if (o.ctx.protectedOn) {
      details.appendChild(mk('p', 'attach-step-protected', W.protectedLine));
    } else {
      const label = mk('label', 'attach-step-switch');
      box = document.createElement('input');
      box.type = 'checkbox';
      box.checked = o.ctx.remove !== false;
      box.dataset.attachStep = 'remove';
      label.appendChild(box);
      label.appendChild(mk('span', null, W.switchLabel));
      details.appendChild(label);
    }
    const offLine = mk('p', 'attach-step-off', '');
    const said = mk('p', 'attach-step-said', '');
    details.appendChild(offLine);
    details.appendChild(said);
    if (o.extraLine) card.appendChild(mk('p', 'attach-step-recipient', o.extraLine));
    // A file over my private limit in a DM goes device to device (chat-file-transfer.js): why, and
    // that the page must stay open; and, when their published choice means their app will not ask
    // them, that too, with Send off.
    if (o.direct) for (const line of o.direct.lines || []) card.appendChild(mk('p', 'attach-step-direct', line));
    const buttons = mk('div', 'attach-step-buttons');
    const send = mk('button', 'vr-btn attach-step-send', W.send);
    send.type = 'button';
    send.dataset.attachStep = 'send';
    const cancel = mk('button', 'vr-btn attach-step-cancel', W.cancel);
    cancel.type = 'button';
    cancel.dataset.attachStep = 'cancel';
    // A file that could not be cleaned is asked about with "Don't send" first (BUG-260); draw() keeps
    // the order as the switch changes.
    const askingAtFirst = window.HosUploadClean.decide(o.clean, o.ctx).action === 'ask';
    buttons.appendChild(askingAtFirst ? cancel : send);
    buttons.appendChild(askingAtFirst ? send : cancel);
    card.appendChild(buttons);
    overlay.appendChild(card);

    const remove = () => (box ? !!box.checked : true);
    const draw = () => {
      // At phone size the picture is clean by how it was made: the switch and its lines are for
      // the original only.
      const small = atPhoneSize();
      for (const p of phoneLines) p.style.display = small ? '' : 'none';
      if (goneLine) goneLine.style.display = small ? '' : 'none';
      if (box && box.parentNode && box.parentNode.style) box.parentNode.style.display = small ? 'none' : '';
      const d = small ? { action: 'send', words: null } : C.decide(o.clean, Object.assign({}, o.ctx, { remove: remove() }));
      offLine.textContent = !small && !o.ctx.protectedOn && !remove() ? W.switchOffLine : '';
      said.textContent = d.words || '';
      send.textContent = d.action === 'ask' ? W.sendAnyway : W.send;
      // A file that could not be cleaned (BUG-260, the operator 2026-11-06): "Don't send" comes
      // first and holds the focus; "Send anyway" second. Each says what it does.
      if (d.action === 'ask') {
        cancel.textContent = keepT('upload_keep.dont_send');
        cancel.setAttribute('data-tip-desc', keepT('upload_keep.dont_send_hint'));
        send.setAttribute('data-tip-desc', keepT('upload_keep.send_anyway_hint'));
        if (typeof buttons.insertBefore === 'function' && buttons.firstChild !== cancel) buttons.insertBefore(cancel, send);
      } else {
        cancel.textContent = W.cancel;
        if (typeof buttons.insertBefore === 'function' && buttons.firstChild !== send) buttons.insertBefore(send, cancel);
      }
      send.disabled = d.action === 'refuse' || !!(o.direct && o.direct.refuse);
    };
    const done = (yes) => {
      if (typeof overlay.remove === 'function') overlay.remove();
      resolve({ send: !!yes, remove: remove(), original: !atPhoneSize() });
    };
    if (box) box.onchange = draw;
    if (originalBox) originalBox.onchange = draw;
    send.onclick = () => { if (!send.disabled) done(true); };
    cancel.onclick = () => done(false);
    overlay.onclick = (e) => { if (e && e.target === overlay) done(false); };
    draw();
    document.body.appendChild(overlay);
    if (C.decide(o.clean, Object.assign({}, o.ctx, { remove: remove() })).action === 'ask' && typeof cancel.focus === 'function') cancel.focus();
  });
}

/**
 * Clean a file before it leaves and ask what needs asking. `where` is privateConversationNow()'s
 * answer ('' for a public room). Resolves null when the file is not to be sent, else
 * {file, keepMetadata, unchecked}: the file to send (cleaned, or as picked when the person kept
 * the details), whether the upload says keep_metadata=1, and whether its marker says it could not
 * be checked. `opts.direct` ({lines, refuse}): the file goes device to device instead
 * (chat-file-transfer.js offerFileDirect), so the step is always shown, with those lines.
 */
async function prepareAttachment(file, where, opts) {
  const C = window.HosUploadClean;
  if (!C) {
    addSystemMessage(i18n.t('chat.upload_web.no_checker'));
    return null;
  }
  const storage = attachStorage();
  // A public room's file that could not be cleaned is the person's to decide (BUG-260, decide()).
  const ctx = { where: where ? 'private' : 'public', remove: C.removeDetailsChosen(storage), protectedOn: attachProtectedOn() };
  const clean = await C.cleanFile(file);
  const direct = opts && opts.direct ? opts.direct : null;
  // (Device to device, the direct lines say what the recipient's choice means for it.)
  const extraLine = !direct && where && where.startsWith('dm:') ? acceptsFilesLine(where.slice(3)) : null;
  if (!direct && !(opts && opts.pic) && !C.stepNeeded(clean, ctx, extraLine)) {
    const d = C.decide(clean, ctx);
    return d.action === 'send' ? d : null;
  }
  const pic = !direct && opts && opts.pic ? opts.pic : null;
  const choice = await showAttachStep({ file, clean, ctx, extraLine, direct, pic });
  if (!choice || !choice.send) return null;
  // At phone size: the new picture goes, clean by how it was made (chat-data-saving.js).
  if (pic && !choice.original) return { action: 'send', file: pic.file, keepMetadata: false, unchecked: false, words: null };
  if (!ctx.protectedOn) C.rememberRemoveDetails(storage, choice.remove);
  const d = C.decide(clean, Object.assign({}, ctx, { remove: choice.remove }));
  return d.action === 'refuse' ? null : d;
}

/**
 * `file` at phone size when it is a picture worth making smaller (chat-data-saving.js
 * shrinkPicture), with `originalTooBig` set when the original is over `limit`; null otherwise.
 */
async function phoneSizeFor(file, limit) {
  const D = window.HosDataSaving;
  if (!D || !file || !D.mayShrink(file.name, file.size)) return null;
  const pic = await D.shrinkPicture(file);
  if (pic && file.size > limit) {
    pic.originalTooBig = keepT('attach_shrink.original_too_big').replace('{{size}}', D.sizeWords(file.size)).replace('{{limit}}', D.sizeWords(limit));
  }
  return pic;
}

/**
 * The poster picture of a video going to a public room (/shared/video-poster.js HosVideoPoster.make):
 * a JPEG Blob, or null for a file that is not an MP4 or a WebM, a video this browser cannot decode,
 * or a page without the module. Never throws.
 */
async function videoPosterFor(file, name) {
  const V = typeof window !== 'undefined' ? window.HosVideoPoster : null;
  if (!V || typeof V.make !== 'function' || !V.isVideoName(name)) return null;
  try {
    return await V.make(file);
  } catch (e) {
    return null;
  }
}

/** A word by its key (data/i18n/en.json), or the key where no words are loaded. */
function keepT(k) {
  return window.i18n && typeof i18n.t === 'function' ? i18n.t(k) : k;
}

/**
 * The person's signed choice to send `file` with its hidden details (BUG-260;
 * /shared/upload-clean.js keepChoice): the JSON of the upload's `keep` part, or null (said in
 * the conversation) when this identity cannot sign here.
 */
async function chatKeepChoice(file) {
  const C = window.HosUploadClean;
  const sign = (bytes) => (typeof pqSignMessage === 'function' && typeof myDilithiumSecret !== 'undefined' && myDilithiumSecret ? pqSignMessage(myDilithiumSecret, bytes) : null);
  const made = C && typeof C.keepChoice === 'function' ? await C.keepChoice(file, { me: myKey, sign }) : null;
  if (!made) addSystemMessage(keepT('upload_keep.cannot_sign'));
  return made ? made.json : null;
}

/**
 * The server could not remove a file's hidden details (its 422, BUG-260): ask the person, "Don't
 * send" first and holding the focus, "Send anyway" second (/shared/upload-clean.js askSendAnyway,
 * the Files pages' question too since 2026-11-07). Resolves true only on "Send anyway".
 */
function askSendAnyway(name, kind) {
  return window.HosUploadClean.askSendAnyway(document, name, kind);
}

/** What the strip calls a file by its name, for the question's words (a video or a picture). */
function keepKindOf(name) {
  return /\.(mp4|m4v|mov|3gp|webm)$/i.test(String(name || '')) ? 'mp4' : 'jpeg';
}

async function uploadImage(file) {
  // A picture goes at phone size (chat-data-saving.js): its copy is what the limit is held to.
  const pic = await phoneSizeFor(file, attachmentLimit());
  // Client-side size guard: abort before uploading anything over my limit here (attachmentLimit).
  if (attachmentTooLarge(pic ? pic.file : file)) return null;
  // The file's name goes to the server with it: never my recovery phrase
  // (step F, chat-warnings.js).
  if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(file && file.name, i18n.t('upload_keep.not_sent'))) return null;
  // Cleaned on this device first (part 1); a file that could not be checked goes to a room only
  // on the person's "Send anyway", as it is, with their signed choice (BUG-260).
  const ready = await prepareAttachment(file, '', { pic });
  if (!ready) return null;
  // Under the name it goes as (a picture at phone size is a .jpg).
  return uploadPrepared(ready.file && ready.file.name ? ready.file : file, ready);
}

/** Upload `ready` (prepareAttachment's answer for `file`) to the room; its URL, or null. */
async function uploadPrepared(file, ready) {
  const indicator = document.getElementById('upload-indicator');
  indicator.textContent = i18n.t('chat.upload_web.uploading', { file: file.name });
  indicator.style.display = 'block';

  try {
    const formData = new FormData();
    // The person chose to send it with its hidden details (the switch off, or "Send anyway"): their
    // signed choice for this very file goes first, or the server stores nothing (BUG-260).
    if (ready.keepMetadata) {
      const keep = await chatKeepChoice(ready.file);
      if (!keep) return null;
      formData.append('keep', keep);
    }
    // A video's poster picture (2026-11-06, docs/design/media-player.md, "Rung 2: the poster
    // picture"): one small JPEG made here from the file, sent as its own part BEFORE the file, so
    // every card shows it before Play. This is the public room's upload only: a private
    // conversation's file never carries one. None when this browser cannot decode the video.
    const poster = await videoPosterFor(ready.file, file.name);
    if (poster) formData.append('poster', poster, 'poster.jpg');
    formData.append('file', ready.file, file.name);

    // Shared-file library (v0.675): attaching a 3D/model file in chat is an
    // act of publishing (you are handing people a printable/openable design),
    // so those formats are also listed in the public library page. Ordinary
    // chat media (photos, clips, docs) stays unlisted, exactly as before.
    const SHARE_EXTENSIONS = ['blend', 'stl', 'obj', 'gltf', 'glb'];
    const ext = (file.name.split('.').pop() || '').toLowerCase();
    const shareParam = SHARE_EXTENSIONS.includes(ext) ? '&share=1' : '';
    // The person chose to keep the file's hidden details: the server then keeps them too (B4).
    const keepParam = ready.keepMetadata ? '&keep_metadata=1' : '';
    const uploadBase = uploadBaseUrl();
    if (!uploadBase) return null;
    const resp = await uploadPost(uploadBase + shareParam + keepParam, formData, (f) => { indicator.textContent = uploadingWords(file.name, f); });
    // The server could not remove its hidden details (BUG-260): the person decides. "Send anyway"
    // sends the file exactly as it was picked, with their signed choice; "Don't send" sends nothing.
    // Never under the protected setup, whose promise is that a file goes only with its location
    // removed (2026-11-07, BUG-276): the server's words then, as for any other refusal.
    if (resp.status === 422 && !ready.keepMetadata && !attachProtectedOn()) {
      indicator.style.display = 'none';
      if (!await askSendAnyway(file.name, keepKindOf(file.name))) {
        addSystemMessage(keepT('upload_keep.not_sent'));
        return null;
      }
      return uploadPrepared(file, { file, keepMetadata: true, unchecked: false });
    }
    if (!resp.ok) {
      const text = await resp.text();
      // Make error messages more user-friendly
      // The server's own words stay the server's: drawn marked (the owner branch's seventh review,
      // H1 (c)); only the page's own replacements below are drawn in the app's voice.
      let friendly = null;
      if (resp.status === 413 || text.includes('too large')) {
        // The server says the person's own limit in its words (2026-10-10);
        // a refusal from in front of it (an HTML page) gets plain words here.
        const sizeMB = (file.size / 1024 / 1024).toFixed(1);
        friendly = text.includes('your limit on this server') ? null : i18n.t('chat.upload_web.too_large_server', { file: file.name, size: sizeMB });
      } else if (text.includes('Unsupported')) {
        friendly = i18n.t('chat.upload_web.type_not_allowed');
      }
      if (friendly === null) addServerMessage(i18n.t('chat.upload_web.failed', { why: text }));
      else addSystemMessage(i18n.t('chat.upload_web.failed', { why: friendly }));
      return null;
    }

    const data = await resp.json();
    return data.url;
  } catch (e) {
    addSystemMessage(i18n.t('chat.upload_web.failed', { why: e.message }));
    return null;
  } finally {
    indicator.style.display = 'none';
  }
}

// Handle file attachment (📎 button).
// Several chosen together (2026-10-16) go one at a time, each its own message, to the
// conversation they were chosen in: leave it and the rest are not sent, since a file chosen
// for a DM must never land anywhere else (the desktop app's attach_send.rs next_queued).
async function handleFileAttachment(event) {
  const files = Array.from(event.target.files || []);
  event.target.value = ''; // Reset for re-selection
  await sendChosenFiles(files);
}

/**
 * Files chosen together, by the attach button or dropped on the page (2026-10-17): the same
 * path for both, one at a time, each its own message, to the conversation they were chosen in.
 */
async function sendChosenFiles(files) {
  if (!files || !files.length) return;
  const chosenIn = conversationNow();
  for (let i = 0; i < files.length; i++) {
    if (conversationNow() !== chosenIn) {
      addSystemMessage(leftBeforeTheRest(files.length - i));
      return;
    }
    await sendAttachment(files[i]);
  }
}

/** The conversation on screen, private or public: what several files chosen together belong to. */
function conversationNow() {
  return privateConversationNow() || ('channel:' + activeChannel);
}

/** What is said when the person leaves a conversation while files chosen for it are still to go. */
function leftBeforeTheRest(n) {
  return i18n.tn('chat.attach_send.left_before_the_rest', n);
}

/**
 * The private conversation on screen: 'dm:<key>' for a direct message,
 * 'group:<id>' for a P2P group, '' for a public channel.
 */
function privateConversationNow() {
  // The scratch pad is local only: a file there is encrypted like a DM's, and
  // its marker (with the key) is kept in this browser, in the encrypted DM
  // store (app.js scratchPadKeep).
  if (typeof isScratchPad === 'function' && isScratchPad()) return 'scratch';
  if (typeof activeDmPartner !== 'undefined' && activeDmPartner) return 'dm:' + activeDmPartner;
  if (window.activeP2pGroup && window.activeP2pGroup.id) return 'group:' + window.activeP2pGroup.id;
  return '';
}

/**
 * Send a picked, pasted or dropped file to the conversation on screen. In a
 * DM or a P2P group the FILE must be as private as the message (2026-08-24
 * for picked files in a DM; 10k, 2026-10-10, for everything else): it is
 * encrypted on this device, only ciphertext is uploaded, and the marker with
 * its key travels inside the sealed DM or the group's encrypted message. The
 * scratch pad, local only, encrypts it the same way and keeps the marker here.
 * In a public channel, public is public: the plain upload and its address.
 */
async function sendAttachment(file) {
  if (!file) return;
  const where = privateConversationNow();
  if (where) {
    // "Show the attach button in private conversations" turned off: no file goes in a DM or a
    // group, picked, pasted or dropped (the scratch pad stays on this device and keeps it).
    if ((where.startsWith('dm:') || where.startsWith('group:')) && !attachInPrivateAllowed()) {
      addSystemMessage(window.HosFilesInMessages.WORDS.attachOff);
      return;
    }
    await sendEncryptedAttachment(file);
    return;
  }
  const room = conversationNow();
  const url = await uploadImage(file);
  if (!url) return;
  // Another conversation opened while it uploaded: it is not sent there.
  if (conversationNow() !== room) addSystemMessage(i18n.t('chat.upload_web.left_while_uploading'));
  else await window.sendComposedContent(url);
}

/** Encrypt a file, upload the ciphertext, and send it as a marker in the DM or group on screen. */
async function sendEncryptedAttachment(file) {
  // The conversation it goes to, fixed now: never a public channel (the marker
  // holds the key, so it would make the file public).
  const target = privateConversationNow();
  if (!target) return;
  // A picture goes at phone size (chat-data-saving.js, 2026-11-30), and through the server like
  // any small file: its copy is what the limit is held to.
  const pic = await phoneSizeFor(file, attachmentLimit());
  // A file over my role's private limit in a DM never goes to the server's disk: it goes straight
  // to their device once they say yes (device-to-device big files, 2026-10-11,
  // chat-file-transfer.js offerFileDirect). In a group or the scratch pad it is refused with the
  // limit's words (attachmentLimit), which the server holds an encrypted upload to.
  if (!pic && target.startsWith('dm:') && file && file.size > attachmentLimit() && typeof offerFileDirect === 'function') {
    await offerFileDirect(file, target.slice(3));
    return;
  }
  if (attachmentTooLarge(pic ? pic.file : file)) return;
  // The file's name rides in the sealed message: never my recovery phrase
  // (step F, chat-warnings.js).
  if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(file && file.name, i18n.t('upload_keep.not_sent'))) return;
  // A group without its key yet cannot take the message: upload nothing.
  if (target.startsWith('group:') && !(typeof window.p2pGroupCanSend === 'function' && window.p2pGroupCanSend())) return;
  // The scratch pad keeps the marker (the file's key) in the encrypted DM
  // store (10n N8): while that is still loading, upload nothing.
  if (target === 'scratch' && typeof window.scratchPadReady === 'function' && !window.scratchPadReady()) {
    if (typeof SCRATCH_PAD_LOADING === 'string') addSystemMessage(SCRATCH_PAD_LOADING);
    return;
  }
  // This session's token: checked before anything is encrypted or uploaded.
  const uploadBase0 = uploadBaseUrl();
  if (!uploadBase0) return;
  // Cleaned on this device first (part 1): the server only ever receives a sealed blob here, so
  // this is the only place the location can come out. A file that could not be checked goes only
  // on the person's yes, and its marker says so (part 2).
  const ready = await prepareAttachment(file, target, { pic });
  if (!ready) return;
  if (privateConversationNow() !== target) {
    addSystemMessage(i18n.t('chat.upload_web.left_while_preparing'));
    return;
  }
  const sending = ready.file;
  const indicator = document.getElementById('upload-indicator');
  try {
    if (indicator) { indicator.textContent = i18n.t('chat.upload_web.encrypting', { file: file.name }); indicator.style.display = 'block'; }
    // WebCrypto's AES-GCM takes the whole file and gives the whole ciphertext, so while it
    // encrypts the page holds both. After that only one copy is kept at a time (round 3,
    // review 7): the plain bytes are let go before the upload, and the ciphertext once the
    // upload's Blob holds its own copy of it.
    let bytes = new Uint8Array(await sending.arrayBuffer());
    const enc = await pqEncryptFile(bytes);
    bytes = null;
    if (indicator) indicator.textContent = i18n.t('chat.upload_web.uploading', { file: file.name });
    const uploadBase = `${uploadBase0}&encrypted=1`;
    const sealed = new Blob([enc.cipherBytes], { type: 'application/octet-stream' });
    enc.cipherBytes = null;
    const fd = new FormData();
    fd.append('file', sealed, 'attachment.enc');
    const resp = await uploadPost(uploadBase, fd, (f) => { if (indicator) indicator.textContent = uploadingWords(file.name, f); });
    if (!resp.ok) { addServerMessage(i18n.t('chat.upload_web.failed', { why: await resp.text() })); return; } // the server's words, marked (H1 (c))
    const data = await resp.json();
    // The fields in the desktop app's order (src/net/dm_pq.rs DmAttachment), so both apps build
    // the same marker; `unchecked` only when its sender's app could not check it and the person
    // sent it anyway (scripts/tests/fixtures/file-marker-unchecked.json holds both to it).
    const meta = {
      url: data.url,
      k: enc.keyB64,
      n: enc.nonceB64,
      // The name and type it goes as (a picture at phone size is a .jpg).
      name: sending.name || file.name,
      mime: sending.type || file.type || 'application/octet-stream',
      size: sending.size,
    };
    if (ready.unchecked) meta.unchecked = true;
    const marker = pqBuildFileMarker(meta);
    // Another conversation opened while it uploaded: it is not sent there.
    if (privateConversationNow() !== target) {
      addSystemMessage(i18n.t('chat.upload_web.left_while_uploading'));
      return;
    }
    // The scratch pad keeps the marker here and sends nothing.
    if (target === 'scratch') {
      window.scratchPadKeep(marker);
      return;
    }
    // Goes through the exact send path as any message: the DM's seal, or the
    // group's encrypted message (chat-ui.js sendComposedContent).
    await window.sendComposedContent(marker);
  } catch (e) {
    addSystemMessage(i18n.t('chat.upload_web.failed_encrypted', { why: e && e.message }));
  } finally {
    if (indicator) indicator.style.display = 'none';
  }
}

// Paste image from clipboard → upload and send.
document.getElementById('msg-input').addEventListener('paste', async (e) => {
  const items = e.clipboardData?.items;
  if (!items) return;

  for (const item of items) {
    if (item.type.startsWith('image/')) {
      e.preventDefault();
      const file = item.getAsFile();
      if (!file) return;
      // To the conversation in view, never unconditionally to the public
      // channel (privacy fix 2026-07-04), and encrypted in a DM or a group (10k).
      await sendAttachment(file);
      return;
    }
  }
});

// ── Files dragged from the computer onto the page (2026-10-17) ──
// The desktop app's drag and drop, in its words (/shared/drop-overlay.js; the desktop's
// src/gui/pages/chat/attach_send.rs offer_drop). While files are dragged over the page it is
// dimmed with one line saying what a drop will do:
//   - one of this server's channels open: "Drop to upload to Files and post in #global", and the
//     drop opens the upload window (/shared/upload-window.js): the Media page's own Add to Media,
//     every control and check, in a window over the chat, "Also post in chat" ticked for that
//     channel; nothing goes until its Upload (the operator, 2026-10-17: "First window popups with
//     all the controls of what to do with the file ... upon clicking upload it also posts the image
//     with the title and description to the general chat"). A read-only channel the person cannot
//     post in: "Drop to upload to Files", nothing ticked.
//   - a private conversation open (a direct message, a group, the scratch pad, or a room this
//     server does not list): "Drop to send in Ben" (the group's name in a group), and the dropped
//     files take the attach button's own path (sendChosenFiles): one at a time, each its own
//     message, encrypted in a DM or a group. A private conversation's file is never offered to a
//     public upload.
// Where a drop would do nothing, the overlay says "Files cannot be dropped here." and why, and the
// drop does nothing. A dragged link or text is left to the browser.


/**
 * The channel a drop now would upload for and post in: {id, name, postable} when one of this
 * server's channels is open (not a DM, a group, the scratch pad), else null. `postable`: the person
 * may post there (a read-only channel only for an admin, as Add to Media's channel list has it).
 */
function dropChannelNow() {
  if (privateConversationNow()) return null;
  const ch = (typeof channelList !== 'undefined' && Array.isArray(channelList)) ? channelList.find((c) => c.id === activeChannel) : null;
  if (!ch) return null;
  const myRole = (typeof peerData === 'object' && peerData && peerData[myKey] && peerData[myKey].role) || '';
  return { id: ch.id, name: '#' + ch.name, postable: HosChatAccess.mayPost(ch.read_level, ch.post_level, chatRankOf(myKey)) };
}

// The upload window over the chat (/shared/upload-window.js), made the first time a drop opens it.
let chatUploadWindowHost = null;
function chatUploadWindow() {
  if (!chatUploadWindowHost && window.HosUploadWindow) {
    chatUploadWindowHost = window.HosUploadWindow.createHost({
      window,
      document,
      // What the window says while it is closed and an upload carries on in it (published, posted
      // in #global): a notice here.
      onStatus: (text) => { if (typeof addNotice === 'function') addNotice(text, 'green', 10); },
    });
  }
  return chatUploadWindowHost;
}

/** How the chat names the conversation on screen: "#global", the person's name, the group's name. */
function conversationLabel() {
  if (typeof isScratchPad === 'function' && isScratchPad()) return '#scratch-pad';
  if (typeof activeDmPartner !== 'undefined' && activeDmPartner) {
    const known = typeof peerData === 'object' && peerData && peerData[activeDmPartner];
    return (typeof activeDmPartnerName === 'string' && activeDmPartnerName) || (known && known.name) || activeDmPartner.slice(0, 8);
  }
  const group = window.activeP2pGroup;
  if (group && group.id) return group.name || String(group.id).slice(0, 8);
  const ch = (typeof channelList !== 'undefined' && Array.isArray(channelList)) ? channelList.find((c) => c.id === activeChannel) : null;
  return '#' + (ch ? ch.name : activeChannel);
}

/** What a file dropped now would do: {take, line} or {take: false, reason} (drop-overlay.js). */
function chatDropDecision() {
  const D = window.HosDropOverlay;
  const channel = dropChannelNow();
  if (channel && window.HosUploadWindow) {
    // The upload window signs in to this server itself; it needs the identity this browser keeps.
    // This server has not signed you in (or the connection is down).
    if (!myKey) return { take: false, reason: i18n.t('chat.upload_web.drop_not_signed_in') };
    return { take: true, line: channel.postable ? D.uploadAndPostIn(channel.name) : D.WORDS.uploadToFiles };
  }
  const signedIn = identityConfirmed && !!myUploadToken && typeof ws !== 'undefined' && ws && ws.readyState === 1;
  if (!signedIn) return { take: false, reason: i18n.t('chat.upload_web.drop_not_signed_in') };
  const where = privateConversationNow();
  // "Show the attach button in private conversations" turned off: its own words (Files in messages).
  if ((where.startsWith('dm:') || where.startsWith('group:')) && !attachInPrivateAllowed()) {
    return { take: false, reason: window.HosFilesInMessages.WORDS.attachOff };
  }
  return { take: true, line: D.sendIn(conversationLabel()) };
}

/** The dropped files: the upload window over a channel, the private send anywhere else (above). */
function chatDropped(files) {
  const channel = dropChannelNow();
  const host = channel ? chatUploadWindow() : null;
  if (host) {
    host.show(files, channel.postable ? channel.id : '');
    return;
  }
  sendChosenFiles(files);
}

if (window.HosDropOverlay) {
  window.HosDropOverlay.attach({
    window,
    document,
    decide: chatDropDecision,
    onDrop: chatDropped,
  });
}

// ── Thread panel functions ──
let currentThread = null; // { from, timestamp, author, body }

// The words each row of the message list was drawn from (app.js addChatMessage), so a thread
// opened from a reply count that came later (updateThreadBadge) shows its parent as it was
// written, a Media item's address included, not the row's text with the card's address taken
// out of it (2026-10-18).
const threadParentWords = new WeakMap();
function rememberThreadParent(row, body) {
  if (row && typeof row === 'object' && typeof body === 'string') threadParentWords.set(row, body);
}
/** The words a row of the message list was drawn from, or undefined (a private row, a file). */
function drawnWordsOf(row) {
  return row && typeof row === 'object' ? threadParentWords.get(row) : undefined;
}

/**
 * The Media cards a thread message's text gets (2026-10-18), by the message list's own rule
 * (app.js addChatMessage): chat-files-card.js filesCardsPlan, which takes this site's item
 * addresses out of the words and draws no card where the protected setup holds back a picture or
 * file link from someone who is not a friend; none for Heron's lists in #todo, which the list
 * draws as lists. Null when there is no card.
 */
function threadFilesPlan(body, fromKey, author) {
  if (typeof filesCardsPlan !== 'function' || typeof filesCardsPut !== 'function') return null;
  const heronList = activeChannel === 'todo' && !!fromKey && String(fromKey).startsWith('bot_') && (author === 'Heron 🪶' || author === 'Heron');
  if (heronList) return null;
  const plan = filesCardsPlan(body, fromKey);
  return plan && plan.ids && plan.ids.length ? plan : null;
}

/**
 * Put one message at the end of the thread panel `panel` (2026-10-18): its author, time and
 * words, then, as in the message list, a Media item's card just after the words with its address
 * out of them, whether it is open remembered under the list's own key (the sender, the time, the
 * item: a card opened in the list is open here too). A row of its own, so the cards already in the
 * panel keep their buttons (the panel's HTML was written again for each reply, which drew them
 * dead). `m`: {from, author, timestamp, body, parent}. Returns the row.
 */
function putThreadMessage(panel, m) {
  const media = threadFilesPlan(m.body, m.from, m.author);
  const row = document.createElement('div');
  row.className = m.parent ? 'thread-msg thread-parent' : 'thread-msg';
  row.innerHTML = `<span class="thread-msg-author"${HosPersonColor.style(HosPersonColor.hueOfKey(m.from))}>${esc(m.author)}</span>
    <span class="thread-msg-time">${formatTime(m.timestamp)}</span>
    <div class="thread-msg-body">${formatBody(media ? media.words : m.body, m.from)}</div>`;
  panel.appendChild(row);
  if (typeof fillFileCards === 'function') fillFileCards(row);
  if (media) filesCardsPut(row, media.ids, m.from, m.timestamp);
  return row;
}

/** A line of the thread panel's own ("Loading replies...", "No replies yet. Be the first!"). */
function threadNote(panel, text, css, cls) {
  const note = document.createElement('div');
  if (cls) note.className = cls;
  note.style.cssText = css;
  note.textContent = text;
  panel.appendChild(note);
  return note;
}

function openThreadPanel(fromKey, timestamp, author, body) {
  currentThread = { from: fromKey, timestamp: Number(timestamp), author, body };
  const panel = document.getElementById('thread-panel');
  panel.classList.add('open');
  // Show parent message.
  const messagesDiv = document.getElementById('thread-panel-messages');
  messagesDiv.innerHTML = '';
  putThreadMessage(messagesDiv, { from: fromKey, author, timestamp: currentThread.timestamp, body, parent: true });
  threadNote(messagesDiv, i18n.t('chat.thread_web.loading'), 'font-size:0.72rem;color:var(--text-muted);margin-bottom:var(--space-md);');
  // Request thread from server.
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: 'thread_request', from: fromKey, timestamp: Number(timestamp) }));
  }
  document.getElementById('thread-input').focus();
}

function closeThreadPanel() {
  currentThread = null;
  document.getElementById('thread-panel').classList.remove('open');
}

function renderThreadMessages(messages) {
  const messagesDiv = document.getElementById('thread-panel-messages');
  if (!currentThread) return;
  // Replies from someone I blocked are not shown (by key, step C).
  messages = (messages || []).filter((m) => !(m && fromBlockedKey(m.from)));
  // Keep parent, rebuild replies; each with its Media cards, as in the message list.
  messagesDiv.innerHTML = '';
  const t = currentThread;
  putThreadMessage(messagesDiv, { from: t.from, author: t.author, timestamp: t.timestamp, body: t.body, parent: true });
  if (messages.length === 0) {
    threadNote(messagesDiv, i18n.t('chat.thread_web.none'), 'font-size:0.8rem;color:var(--text-muted);padding:var(--space-md);', 'thread-none');
  } else {
    for (const m of messages) {
      putThreadMessage(messagesDiv, { from: m.from, author: m.from_name || i18n.t('chat.thread_web.unknown'), timestamp: m.timestamp, body: m.content });
    }
  }
  messagesDiv.scrollTop = messagesDiv.scrollHeight;
  if (window.hosEmoji) hosEmoji.parse(messagesDiv);
}

async function sendThreadReply() {
  const input = document.getElementById('thread-input');
  const content = input.value.trim();
  if (!content) return;
  // A typed /claim line goes to the server alone, never into the room as a reply (app.js
  // takeTypedClaim; the owner branch's third review, W3: this composer skipped it). The desktop's
  // replies all pass chat.rs send_composed_content, which asks typed_claim first.
  if (typeof takeTypedClaim === 'function' && takeTypedClaim(content)) {
    input.value = '';
    return;
  }
  // The thread and its room as Reply was pressed, whatever is opened while it is checked and signed (BUG-749).
  const thread = currentThread, room = activeChannel;
  if (!ws || ws.readyState !== WebSocket.OPEN || !thread) return;
  // Never my recovery phrase (step F, chat-warnings.js): the reply stays in its box to edit.
  if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(content)) return;
  // /friend-code and /redeem <code> typed here would reach the relay as commands
  // too: they take the buttons' gated paths (chat-social.js), as in the composer.
  const typed = typeof protectedTypedCommand === 'function' ? protectedTypedCommand(content) : null;
  if (typed) {
    input.value = '';
    if (typed.command === 'friend-code') sendFriendCodeRequest();
    else redeemFriendCode(typed.code);
    return;
  }
  // Nor is any other command a reply (chat-my-name.js).
  if (takeWebsiteCommand(content) || await takeRoomCommand(content)) {
    input.value = '';
    return;
  }

  const timestamp = Date.now();

  const msg = {
    type: 'chat',
    from: myKey,
    from_name: myName,
    content: content,
    timestamp: timestamp,
    channel: room,
    reply_to: {
      from: thread.from,
      from_name: thread.author,
      // Never a file's marker, nor any part of one: it holds the file's key (app.js replyQuoteText).
      content: typeof replyQuoteText === 'function' ? replyQuoteText(thread.body) : '',
      timestamp: thread.timestamp,
    },
  };
  // Full-PQ: Dilithium3 `pq_signature` only (no Ed25519 chat sig).
  const pqSig = await pqSignChatMessage(content, timestamp);
  if (pqSig) msg.pq_signature = pqSig;
  ws.send(JSON.stringify(msg));

  // Add to thread panel immediately, as a row of its own (with its Media cards): the rows already
  // there, their cards included, stay as they are.
  if (currentThread === thread) {
    const messagesDiv = document.getElementById('thread-panel-messages');
    const none = typeof messagesDiv.querySelector === 'function' ? messagesDiv.querySelector('.thread-none') : null;
    if (none && typeof none.remove === 'function') none.remove();
    const row = putThreadMessage(messagesDiv, { from: myKey, author: myName, timestamp, body: content });
    messagesDiv.scrollTop = messagesDiv.scrollHeight;
    if (window.hosEmoji) hosEmoji.parse(row);
  }

  // Also add to main chat.
  const key = myKey + ':' + timestamp;
  seenTimestamps.add(key);
  if (activeChannel === room && roomViewOpen()) addChatMessage(myName, content, timestamp, myKey, false, !!pqSig, msg.reply_to, null);

  if (input.value.trim() === content) input.value = '';
}

// Update thread badge count when a new reply arrives.
function updateThreadBadge(parentFrom, parentTimestamp) {
  const parentEl = document.querySelector(`.message[data-from="${parentFrom}"][data-timestamp="${parentTimestamp}"]`);
  if (!parentEl) return;
  let badge = parentEl.querySelector('.thread-badge');
  if (badge) {
    // Increment existing count.
    const text = badge.textContent;
    const match = text.match(/(\d+)/);
    const count = match ? parseInt(match[1]) + 1 : 1;
    badge.innerHTML = hosIcon('chat', 16) + ' ' + esc(i18n.tn('chat.thread_web.replies', count));
  } else {
    // Create new badge.
    badge = document.createElement('div');
    badge.className = 'thread-badge';
    badge.dataset.threadFrom = parentFrom;
    badge.dataset.threadTs = parentTimestamp;
    badge.innerHTML = hosIcon('chat', 16) + ' ' + esc(i18n.tn('chat.thread_web.replies', 1));
    badge.addEventListener('click', (e) => {
      e.stopPropagation();
      // Find parent message content: the words it was drawn from (a Media item's address
      // included, so its card shows in the thread too), else its text as shown.
      const bodyEl = parentEl.querySelector('.body');
      const authorEl = parentEl.querySelector('.author');
      const written = threadParentWords.get(parentEl);
      openThreadPanel(parentFrom, parentTimestamp, authorEl ? authorEl.textContent : i18n.t('chat.thread_web.unknown'), typeof written === 'string' ? written : (bodyEl ? bodyEl.textContent : ''));
    });
    const actions = parentEl.querySelector('.msg-actions');
    if (actions) parentEl.insertBefore(badge, actions);
    else parentEl.appendChild(badge);
  }
}

// Handle thread_input Enter key.
document.getElementById('thread-input').addEventListener('keydown', (e) => {
  if (e.key === 'Enter' && !e.shiftKey) {
    e.preventDefault();
    sendThreadReply();
  }
});

function sendTypingIndicator() {
  // Nothing while the scratch pad is open (10m R10): what is typed there goes
  // to no one, so no one is told someone is typing. Nor in an organisation's chat (rung 3g): the
  // server would learn when its members write.
  if (typeof scratchPadOpen === 'function' && scratchPadOpen()) return;
  if (window.activeOrgChat) return;
  // Throttle: send at most once every 2 seconds.
  const now = Date.now();
  if (now - lastTypingSent < 2000) return;
  if (!ws || ws.readyState !== WebSocket.OPEN) return;
  lastTypingSent = now;
  ws.send(JSON.stringify({ type: 'typing', from: myKey, from_name: myName }));
}
