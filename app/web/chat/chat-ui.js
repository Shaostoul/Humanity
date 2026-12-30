// ── chat-ui.js ────────────────────────────────────────────────────────────
// Notifications, sounds, help modal, user context menu, sidebar navigation,
// unread indicators, mobile UX, command palette, search.
// Depends on: app.js globals (ws, myKey, myName, activeChannel, peerData,
//   esc, switchChannel, openDmConversation, sendMessage)
// ─────────────────────────────────────────────────────────────────────────

// Channel property badges, mirror native's channel status icons
// (src/gui/pages/chat.rs paint_eye / paint_federation), muted color, drawn
// after the channel name. Eye = read-only, node-graph = federated.
const CH_BADGE_READONLY = () => '<span class="ch-badge" title="' + esc(i18n.t('chat.channel_list.read_only')) + '"><svg viewBox="0 0 16 16" width="11" height="11" fill="none" stroke="currentColor" stroke-width="1.3"><path d="M1.6 8C3.1 5.1 5.3 3.8 8 3.8s4.9 1.3 6.4 4.2C12.9 10.9 10.7 12.2 8 12.2S3.1 10.9 1.6 8Z"/><circle cx="8" cy="8" r="1.8" fill="currentColor" stroke="none"/></svg></span>';
const CH_BADGE_FEDERATED = () => '<span class="ch-badge" title="' + esc(i18n.t('chat.channel_list.federated_hint')) + '"><svg viewBox="0 0 16 16" width="11" height="11" fill="currentColor"><g stroke="currentColor" stroke-width="1"><line x1="8" y1="8" x2="8" y2="2.8"/><line x1="8" y1="8" x2="3.5" y2="10.6"/><line x1="8" y1="8" x2="12.5" y2="10.6"/></g><circle cx="8" cy="8" r="1.9"/><circle cx="8" cy="2.8" r="1.4"/><circle cx="3.5" cy="10.6" r="1.4"/><circle cx="12.5" cy="10.6" r="1.4"/></svg></span>';
// Mic glyph, native shows a clickable mic at the START of a voice-enabled
// channel row (left of the #), src/gui/pages/chat.rs ~1378 paint_mic. Click =
// join voice for that channel; click again = leave (sends voice_join/voice_leave
// with the channel name, exactly like native). The standalone "Voice Channels"
// section was removed in favour of this per-channel mic.
const MIC_SVG = '<svg viewBox="0 0 16 16" width="11" height="11" fill="none" stroke="currentColor" stroke-width="1.2"><rect x="6" y="1.8" width="4" height="7.2" rx="2" fill="currentColor" stroke="none"/><path d="M4.3 7.4a3.7 3.7 0 007.4 0"/><line x1="8" y1="11.1" x2="8" y2="13.6"/><line x1="5.8" y1="13.6" x2="10.2" y2="13.6"/></svg>';

// Section-header action icons (mirror native draw_*_section header buttons):
// DMs → cog (settings), Groups → plus (create) + arrow (join), Servers → plus
// (add server). Muted; brighten on hover via .uh-act-btn CSS.
const UH_ICON_COG = '<svg viewBox="0 0 16 16" width="13" height="13" fill="currentColor"><path d="M8 5.2a2.8 2.8 0 100 5.6 2.8 2.8 0 000-5.6zm0 4.1a1.3 1.3 0 110-2.6 1.3 1.3 0 010 2.6z"/><path d="M13.5 8c0-.3 0-.6-.05-.9l1.3-1-1.3-2.2-1.5.6a4.6 4.6 0 00-1.5-.9L10.2 1.5h-2.6L7.4 3.1a4.6 4.6 0 00-1.5.9l-1.5-.6-1.3 2.2 1.3 1c-.05.3-.05.6-.05.9s0 .6.05.9l-1.3 1 1.3 2.2 1.5-.6c.45.4.95.7 1.5.9l.2 1.6h2.6l.25-1.6c.55-.2 1.05-.5 1.5-.9l1.5.6 1.3-2.2-1.3-1c.05-.3.05-.6.05-.9z" opacity="0.55"/></svg>';
const UH_ICON_PLUS = '<svg viewBox="0 0 16 16" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"><line x1="8" y1="3.5" x2="8" y2="12.5"/><line x1="3.5" y1="8" x2="12.5" y2="8"/></svg>';
const UH_ICON_ARROW = '<svg viewBox="0 0 16 16" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><line x1="3" y1="8" x2="12" y2="8"/><polyline points="8.5,4.5 12.5,8 8.5,11.5"/></svg>';

// Track which channels we've joined voice on (client-side, mirrors native's
// ch.voice_joined). Sending voice_join/voice_leave matches native's wire format
// exactly; the relay does not yet bridge per-channel audio, that's the WebRTC
// transport track, so today this is the join/leave signal + visual state.
window._voiceJoinedChannels = window._voiceJoinedChannels || new Set();
function toggleChannelVoice(channel) {
  if (!channel) return;
  const joined = window._voiceJoinedChannels.has(channel);
  if (joined) window._voiceJoinedChannels.delete(channel);
  else window._voiceJoinedChannels.add(channel);
  if (typeof ws !== 'undefined' && ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: joined ? 'voice_leave' : 'voice_join', channel }));
  }
  if (typeof renderServerList === 'function') renderServerList();
}

// DM settings (the DMs-section cog): its menu, as the desktop's (chat-dms.js toggleDmSettingsMenu).
// The DM switch in it flips the switch AS THE SERVER HOLDS IT and sends only that switch
// (chat-notify.js toggleDm); before the server has answered it writes nothing (2026-10-30: it sent
// a whole set from this browser's memory, which wiped quiet hours).
window.openDmSettings = function() {
  toggleDmSettingsMenu(document.querySelector('[data-sid="dms"] .uh-act-btn'));
};

// ── Key Bindings ──
document.getElementById('name-input').addEventListener('keydown', (e) => {
  // 'enter': the person's own Enter, the one that may sign up again after an erase (app.js
  // signUpAgainChoice, BUG-135).
  if (e.key === 'Enter') connect('enter');
});

// Enter to send is handled on #msg-input directly (see below).

// ── The third line of the header's and the composer's hints ──
// shell.js shows data-tip-detail under a hint. It has no data-i18n attribute of its own, so the
// words are put on here, by key, and again when the language changes.
function fillTipDetails() {
  const details = {
    'search-toggle': i18n.t('chat.controls.search_detail'),
    'sound-toggle': i18n.t('chat.controls.sounds_detail'),
    'people-toggle': i18n.t('chat.controls.people_detail'),
    'account-toggle': i18n.t('chat.controls.account_detail'),
    'seed-phrase-btn': i18n.t('chat.identity_menu.recovery_detail'),
    'encrypted-backup-btn': i18n.t('chat.identity_menu.backup_detail'),
    'vc-mute-btn': i18n.t('chat.voice_bar.mute_detail'),
    'vc-mode-btn': i18n.t('chat.voice_bar.mode_detail'),
    'left-lock-btn': i18n.t('chat.controls.lock_detail'),
    'right-lock-btn': i18n.t('chat.controls.lock_detail'),
    'cmd-palette-btn': i18n.t('chat.controls.palette_detail'),
    'help-btn': i18n.t('chat.controls.help_detail'),
    'attach-btn': i18n.t('chat.controls.attach_detail'),
    'send-btn': i18n.t('chat.controls.send_detail'),
    'show-identity-btn': i18n.t('chat.devices.show_identity_detail'),
    'link-this-device-btn': i18n.t('chat.devices.link_this_detail'),
  };
  for (const [id, words] of Object.entries(details)) {
    const el = document.getElementById(id);
    if (el) el.setAttribute('data-tip-detail', words);
  }
}
fillTipDetails();
if (typeof window.addEventListener === 'function') window.addEventListener('languagechange', fillTipDetails);

// ── Notifications ──
let windowFocused = document.hasFocus();
let unreadCount = 0;
const originalTitle = document.title;
let titleFlashInterval = null;

function startTitleFlash() {
  if (titleFlashInterval) return;
  titleFlashInterval = setInterval(() => {
    document.title = document.title === originalTitle
      ? i18n.t('chat.tab_title_new', { count: unreadCount })
      : originalTitle;
  }, 2000);
}

function stopTitleFlash() {
  if (titleFlashInterval) {
    clearInterval(titleFlashInterval);
    titleFlashInterval = null;
  }
  document.title = originalTitle;
}

window.addEventListener('focus', () => {
  windowFocused = true;
  unreadCount = 0;
  stopTitleFlash();
});

window.addEventListener('blur', () => {
  windowFocused = false;
});

document.addEventListener('visibilitychange', () => {
  if (!document.hidden) {
    windowFocused = true;
    unreadCount = 0;
    stopTitleFlash();
  } else {
    windowFocused = false;
  }
});

// ── Notification Sounds ──
let audioCtx = null;
let soundEnabled = localStorage.getItem('humanity_sound_enabled') !== 'false';
// The synthesized chime, where a browser cannot play a notice's own sound (chat-notify.js playSound).
const selectedSound = 'chime';

// Loaded from /data/sounds/presets.json at startup. Empty until fetch resolves;
// playNotificationChime() returns silently if the preset isn't loaded yet.
let SOUND_PRESETS = {};
fetch('/data/sounds/presets.json', { cache: 'no-cache' })
  .then(function(r) { return r.ok ? r.json() : null; })
  .then(function(j) { if (j && j.presets) SOUND_PRESETS = j.presets; })
  .catch(function() { /* silent, sounds just won't play */ });

function playNotificationChime() {
  if (!soundEnabled) return;
  try {
    if (!audioCtx) audioCtx = new (window.AudioContext || window.webkitAudioContext)();
    const now = audioCtx.currentTime;
    const preset = SOUND_PRESETS[selectedSound] || SOUND_PRESETS.chime;
    preset.freqs.forEach(([freq, offset]) => {
      const osc = audioCtx.createOscillator();
      const gain = audioCtx.createGain();
      osc.type = preset.type;
      osc.frequency.value = freq;
      gain.gain.setValueAtTime(preset.vol, now + offset);
      gain.gain.exponentialRampToValueAtTime(0.001, now + offset + preset.decay);
      osc.connect(gain);
      gain.connect(audioCtx.destination);
      osc.start(now + offset);
      osc.stop(now + offset + preset.decay);
    });
  } catch (e) { /* Audio not available */ }
}

function toggleSoundMenu() {
  const menu = document.getElementById('sound-menu');
  if (menu.style.display === 'none') {
    renderSoundOptions();
    menu.style.display = 'block';
    // Close on outside click.
    setTimeout(() => document.addEventListener('click', closeSoundMenuOutside), 0);
  } else {
    menu.style.display = 'none';
  }
}
function closeSoundMenuOutside(e) {
  const menu = document.getElementById('sound-menu');
  if (!menu.contains(e.target) && e.target.id !== 'sound-toggle') {
    menu.style.display = 'none';
    document.removeEventListener('click', closeSoundMenuOutside);
  }
}

// ── Account & Identity menu (header popover) ──
// Native parity: the left rail has NO persistent identity header. Profile,
// public key, contact-card share/add, peer sync, key protection, system info,
// and devices live OFF the channel list. Web mirrors this by relocating the
// #my-identity block into this header popover (see relocateIdentityToMenu),
// toggled by #account-toggle. Same open/close + outside-click pattern as the
// sound menu. Must be global (called from inline onclick).
function toggleIdentityMenu() {
  const menu = document.getElementById('identity-menu');
  if (!menu) return;
  if (menu.style.display === 'none' || !menu.style.display) {
    menu.style.display = 'block';
    setTimeout(() => document.addEventListener('click', closeIdentityMenuOutside), 0);
  } else {
    menu.style.display = 'none';
  }
}
function closeIdentityMenuOutside(e) {
  const menu = document.getElementById('identity-menu');
  if (!menu) return;
  // Keep open when the click is inside the menu or on its toggle button.
  if (!menu.contains(e.target) && !e.target.closest('#account-toggle')) {
    menu.style.display = 'none';
    document.removeEventListener('click', closeIdentityMenuOutside);
  }
}
// The sound menu keeps the switch; which sound each kind of notice plays is chosen in Settings >
// Notifications > Sounds (notifications rung 3, the desktop's twin), from the same files the
// desktop plays. The synthesized chime below stays as the sound where a browser cannot play one.
function renderSoundOptions() {
  const container = document.getElementById('sound-options');
  const link = document.createElement('a');
  link.href = '/settings#notifications';
  link.style.cssText = 'font-size:0.75rem;color:var(--text-muted);';
  link.setAttribute('data-i18n', 'notifications.sounds_web_note');
  link.textContent = i18n.t('notifications.sounds_web_note');
  if (window.i18n && window.i18n.hint) window.i18n.hint(link, 'notifications.sound_kind_hint');
  container.replaceChildren(link);
  document.getElementById('sound-enabled').checked = soundEnabled;
}
function toggleSoundEnabled() {
  soundEnabled = document.getElementById('sound-enabled').checked;
  localStorage.setItem('humanity_sound_enabled', soundEnabled);
  // Update the speaker icon (a speaker, since the notices bell sits beside it: notifications rung 2).
  document.getElementById('sound-toggle').textContent = soundEnabled ? '🔊' : '🔇';
}
// Set the initial speaker icon.
document.getElementById('sound-toggle').textContent = soundEnabled ? '🔊' : '🔇';

// A live line or DM that may deserve a notice (2026-10-30, docs/design/notifications.md). The
// title flashes for any line while the tab is behind; a sound or the browser's notice comes only
// for a DM or an @mention, and only as THE rule allows (chat-notify.js, /shared/notify-rules.js,
// the desktop's twin): the synced switches, quiet hours, a muted server, the conversation already
// on screen. The notice says who it is from, never what was said, unless the person chose that in
// Settings. `where`: {conversation: 'dm:<key>', from_friend} for a DM, {room: <channel id>,
// reply_from} for a room line, and `kind` to name one outright (a contact request). A room line
// is a mention when it names me, else a reply when it answers a line of mine (`reply_from`, the
// replied-to line's author), else an ordinary line, which the rule lets through only in a room
// set to every line (notifications rung 2). Whatever the rule lets through also goes in the
// header bell's list (chat-notify.js). A room line's `from_key` is its author's key, so the
// level set on their profile card applies (per-person controls; a DM's conversation names them).
function notifyNewMessage(author, content, isDm, where) {
  where = where || {};
  if (!windowFocused) {
    unreadCount++;
    startTitleFlash();
  }
  if (!window.HosChatNotify || !window.HosNotifyRules) return;
  let kind = where.kind || (isDm ? 'dm' : '');
  if (!kind) {
    // Somebody else's longer name that begins with mine is not me: one this page does not know is asked about.
    if (window.hosMembers) hosMembers.askNames(content);
    if (HosNotifyRules.isMention(content, myName, goesByHere)) kind = 'mention';
    else if (where.reply_from && where.reply_from === myKey) kind = 'reply';
    else kind = 'room_line';
  }
  const room = isDm ? null : (where.room || activeChannel || null);
  const conversation = isDm ? (where.conversation || 'dm:') : (room || '');
  const onScreen = isDm
    ? (!!activeDmPartner && conversation === 'dm:' + activeDmPartner)
    : (!activeDmPartner && !activeGroupId && room === activeChannel);
  const canShow = ('Notification' in window) && Notification.permission === 'granted';
  const d = HosChatNotify.decide(
    { kind: kind, from_me: !!where.from_me, server: HosChatNotify.server(), room: room, conversation: conversation, sender: author, room_name: room || '', text: content, from_friend: !!where.from_friend, from_key: where.from_key || '' },
    { focused: windowFocused, on_screen: onScreen, desktop: canShow, sound: soundEnabled }
  );
  // The kind's own sound (rung 3: Settings > Notifications > Sounds), the chime where it cannot play.
  if (d.sound) HosChatNotify.playSound(d.sound_id);
  if (d.toast && canShow) {
    const n = new Notification(d.title, { body: d.body, icon: '/favicon.png', tag: d.tag });
    // A click brings the tab forward and opens the conversation, the way the bell's list does
    // (rung 2, part 2; the desktop's twin is a click on its operating-system notice).
    n.onclick = () => {
      window.focus();
      n.close();
      HosChatNotify.openEntry({ kind: kind, conversation: conversation, room: room, sender: author });
    };
  }
}

// Notifications are OFFERED, never asked for unprompted (2026-10-12). The chat used to ask the
// browser for notification permission on connect, again on the first click anywhere, and again
// when a message arrived in a background tab. Now, once, a line above the message box offers
// them; the browser asks only after "Turn on" is pressed. Settings > Notifications holds the
// same switch. Already allowed (and not turned off there): subscribe to push.
//
// EVERY LOAD, NOT ONCE EVER (2026-11-06, BUG-255 follow-up). This used to subscribe once, then
// remember it with a `hos_push_subscribed` mark for good. But the server forgets a subscription
// whenever the push service answers 404 or 410, and refuses an endpoint its guard rejects, and a
// browser holding the mark never subscribed again. So once per page load the chat sends the
// browser's current subscription again, signed (subscribeToPush): the server keeps it as it was,
// or takes it back if it had forgotten it. A reconnect within the same load does not send it again.
var pushSentThisLoad = false;
function requestNotifications() {
  if (!('Notification' in window)) return;
  if (Notification.permission === 'granted') {
    if (!pushSentThisLoad && localStorage.getItem('hos_notify_enabled') !== 'false') subscribeToPush();
    return;
  }
  if (Notification.permission === 'default' && !localStorage.getItem('humanity_notif_asked')
      && localStorage.getItem('humanity_onboarding_done')) {
    showNotificationOffer();
  }
}

function showNotificationOffer() {
  if (document.getElementById('notif-offer-banner')) return;
  const inputArea = document.getElementById('input-area');
  if (!inputArea || !inputArea.parentNode) return;
  const banner = document.createElement('div');
  banner.id = 'notif-offer-banner';
  banner.style.cssText = 'padding:var(--space-md) var(--space-xl);border-top:var(--line);background:var(--bg-panel,#141414);display:flex;align-items:center;gap:var(--space-lg);flex-wrap:wrap;flex-shrink:0;';
  const words = document.createElement('span');
  words.style.cssText = 'font-size:0.85rem;flex:1 1 14rem;';
  words.textContent = i18n.t('chat.notify_offer.ask');
  const yes = document.createElement('button');
  yes.textContent = i18n.t('onboarding.stay_on');
  yes.style.cssText = 'background:var(--accent);border:none;color:var(--bg,#000);padding:var(--space-sm) var(--space-xl);border-radius:var(--radius);cursor:pointer;font-size:0.82rem;font-weight:600;';
  const no = document.createElement('button');
  no.textContent = i18n.t('calls.mic_not_now');
  no.style.cssText = 'background:none;border:var(--line);color:var(--text-muted);padding:var(--space-sm) var(--space-xl);border-radius:var(--radius);cursor:pointer;font-size:0.82rem;';
  yes.onclick = function() {
    localStorage.setItem('humanity_notif_asked', '1');
    banner.remove();
    Notification.requestPermission().then(function(result) {
      if (result === 'granted') {
        localStorage.setItem('hos_notify_enabled', 'true');
        subscribeToPush();
        addSystemMessage(i18n.t('chat.notify_offer.on'));
      } else {
        addSystemMessage(i18n.t('chat.notify_offer.refused'));
      }
    });
  };
  no.onclick = function() {
    localStorage.setItem('humanity_notif_asked', '1');
    banner.remove();
    addSystemMessage(i18n.t('chat.notify_offer.off'));
  };
  banner.append(words, yes, no);
  inputArea.parentNode.insertBefore(banner, inputArea);
}

// What a person reads when the server will not keep their push subscription, by the reason it
// answers (src/relay/outbound.rs Refusal::reason and push_routes.rs; BUG-255): the
// notification service has to be on the public internet, over https.
var PUSH_REFUSED_WORDS = {
  too_long: 'notifications.push_refused_too_long',
  not_web_address: 'notifications.push_refused_not_web_address',
  not_https: 'notifications.push_refused_not_https',
  userinfo: 'notifications.push_refused_userinfo',
  address: 'notifications.push_refused_address',
  private: 'notifications.push_refused_private',
  unknown_name: 'notifications.push_refused_unknown_name',
  keys: 'notifications.push_refused_keys',
  clock: 'notifications.push_refused_clock'
};

// Subscribe to WebPush via the relay's VAPID key. The request is signed over everything the
// server keeps (BUG-255): `push_subscribe\n{endpoint}\n{p256dh}\n{auth}` then `\n{timestamp}`
// (pqSignMyRequest, a signed request), so a captured request cannot be replayed with another endpoint. The words
// are pinned in scripts/tests/fixtures/push-signing-v1.json (scripts/tests/push-subscribe-web.test.js).
function subscribeToPush() {
  if (!('serviceWorker' in navigator) || !('PushManager' in window)) return;
  if (!myIdentity || !myIdentity.canSign) return;
  pushSentThisLoad = true;

  fetch('/api/vapid-public-key')
    .then(function(r) { return r.json(); })
    .then(function(data) {
      if (!data.key) return;
      // Convert base64url to Uint8Array for applicationServerKey.
      var raw = atob(data.key.replace(/-/g, '+').replace(/_/g, '/'));
      var arr = new Uint8Array(raw.length);
      for (var i = 0; i < raw.length; i++) arr[i] = raw.charCodeAt(i);

      // The browser's subscription for this server's key: the one it already holds, or a new one.
      // One made under an older key of this server (its key file was replaced) makes subscribe
      // fail, so that one is dropped and a new one made.
      return navigator.serviceWorker.ready.then(function(reg) {
        var options = { userVisibleOnly: true, applicationServerKey: arr };
        return reg.pushManager.subscribe(options).catch(function() {
          return reg.pushManager.getSubscription().then(function(old) {
            return (old ? old.unsubscribe() : Promise.resolve()).then(function() {
              return reg.pushManager.subscribe(options);
            });
          });
        });
      });
    })
    .then(function(sub) {
      if (!sub) return;
      var keys = sub.toJSON().keys;
      // Signed so the server knows whose subscription this is, and that this endpoint and these
      // keys are the ones that person gave (full-PQ: Dilithium3).
      // A signed request (pq.js: hum/request/v2, the server's address, the purpose, the time), never a chat line's shape.
      var ts = pqRequestTimestamp();
      var purpose = 'push_subscribe\n' + sub.endpoint + '\n' + keys.p256dh + '\n' + keys.auth;
      return pqSignMyRequest(purpose, ts).then(function(sig) {
        if (!sig) return null;
        return fetch('/api/push/subscribe', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({
            key: myIdentity.publicKeyHex,
            endpoint: sub.endpoint,
            p256dh: keys.p256dh,
            auth: keys.auth,
            timestamp: ts,
            sig: sig
          })
        });
      });
    })
    .then(function(resp) {
      if (!resp) return;
      if (resp.ok) {
        console.log('Push subscription registered');
        return;
      }
      // Refused: say why in plain words, by key. The next load sends it again.
      return resp.json().catch(function() { return {}; }).then(function(answer) {
        var reason = answer && typeof answer.reason === 'string' ? answer.reason : '';
        var key = Object.prototype.hasOwnProperty.call(PUSH_REFUSED_WORDS, reason)
          ? PUSH_REFUSED_WORDS[reason] : 'notifications.push_refused_other';
        if (window.i18n) addSystemMessage(window.i18n.t(key));
        console.warn('Push subscribe refused:', reason);
      });
    })
    .catch(function(e) {
      console.warn('Push subscribe failed:', e);
    });
}

// Hook into message rendering to trigger notifications and update last-seen.
const _origHandleMessage = handleMessage;
handleMessage = function(msg) {
  _origHandleMessage(msg);
  if (msg.type === 'chat') {
    // Update last-seen timestamp.
    localStorage.setItem('humanity_last_seen', String(msg.timestamp));
    // Notify if from someone else.
    if (msg.from !== myKey) {
      const replyFrom = msg.reply_to && typeof msg.reply_to.from === 'string' ? msg.reply_to.from : null;
      notifyNewMessage(resolveSenderName(msg.from_name, msg.from) || i18n.t('chat.incoming.someone'), msg.content, false, { room: msg.channel, reply_from: replyFrom, from_key: msg.from });
    }
  } else if (msg.type === 'federated_chat' && window.HosChatNotify) {
    // A shared room's line from a linked server (notifications rung 2): live only, never one a
    // link re-sent while catching up (older than FEDERATED_LIVE_MS), never from someone I
    // blocked (`from_key`, the author's key the relay carries since 2026-10-22).
    const fromKey = typeof msg.from_key === 'string' ? msg.from_key : '';
    const fresh = Number(msg.timestamp) > 0 && Date.now() - Number(msg.timestamp) <= HosChatNotify.FEDERATED_LIVE_MS;
    const blocked = fromKey && typeof isBlockedKey === 'function' && isBlockedKey(fromKey);
    if (fresh && !blocked && msg.content && fromKey !== myKey) {
      const who = (msg.from_name || '') + (msg.server_name ? ' (' + msg.server_name + ')' : '');
      notifyNewMessage(who, msg.content, false, { room: msg.channel || activeChannel, from_key: fromKey });
    }
  }
};

// ── Auto-resize textarea to fit content ──
// Grows with the content up to ~45% of the viewport so a whole multi-paragraph
// post is visible while you write and proofread it, instead of the old 150px
// cap that scrolled a long post inside a cramped box. Past that it scrolls
// (overflow-y:auto in inputs.css) so it can never eat the whole window.
function autoResizeTextarea(el) {
  el.style.height = 'auto';
  const cap = Math.round(window.innerHeight * 0.45);
  el.style.height = Math.min(el.scrollHeight, cap) + 'px';
}

// ── Enter to send + Shift+Enter for newline + typing indicator ──
document.getElementById('msg-input').addEventListener('keydown', (e) => {
  if (e.key === 'Enter' && !e.shiftKey) {
    e.preventDefault();
    sendMessage();
  } else {
    // Any other key → send typing indicator (throttled).
    sendTypingIndicator();
  }
});

// Auto-resize + character counter on input.
// The limit is the one the relay applies, its role's own (2026-10-24): the relay says it on
// sign-in (`my_limits`, and again with any `chat_refused` for length). Until it has, the old
// guess (2,000; 10,000 for an admin) stands. An unverified account's is 280, which the page did
// not know, so a long line looked fine until the relay refused it.
let myMaxChars = 0;
function setMyMaxChars(n) {
  const v = Number(n);
  if (v > 0) {
    myMaxChars = v;
    const input = document.getElementById('msg-input');
    if (input) { updateCharCounter(Array.from(input.value).length); showOverLimit(input); }
  }
}
function getMaxMsgLength() {
  // A room's own longest line (GitHub #85, 2026-12-21: #feedback's is 10,000, so a first-time
  // visitor can send several paragraphs) replaces my role's there: the channel list names it.
  const room = (typeof channelList !== 'undefined' && Array.isArray(channelList) && typeof activeChannel !== 'undefined')
    ? channelList.find(function (c) { return c && c.id === activeChannel; }) : null;
  const own = room ? Number(room.max_chars) : 0;
  if (own > 0) return own;
  if (myMaxChars > 0) return myMaxChars;
  const myRole = (peerData[myKey] && peerData[myKey].role) ? peerData[myKey].role : '';
  return HosRoles.isAdminRole(myRole) ? 10000 : 2000;
}
const MAX_MSG_LENGTH = 2000; // default, updated dynamically

// Lines the server measures: a room's. Not a private message, a group's or the scratch pad's,
// whose words are sealed or never sent, and the limit is not theirs (the desktop app's
// line_limit.rs `measured`). The highlight and the counter show only here.
function lineLimitApplies() {
  if (typeof activeDmPartner !== 'undefined' && activeDmPartner) return false;
  if (typeof activeGroupId !== 'undefined' && activeGroupId) return false;
  if (typeof window !== 'undefined' && window.activeP2pGroup) return false;
  return !(typeof isScratchPad === 'function' && isScratchPad());
}

// Characters past the limit, shown as they are typed (operator, 2026-10-24: "highlight the
// character spots that go beyond the character limit have their background highlight dark red
// and the text change from white to red"): the shared mirror (shared/over-limit.js), against the
// relay's own limit for my lines, in rooms only.
function showOverLimit(input) {
  return hosOverLimit(input, lineLimitApplies() ? getMaxMsgLength() : Infinity);
}
document.getElementById('msg-input').addEventListener('input', (e) => {
  autoResizeTextarea(e.target);
  updateCharCounter(Array.from(e.target.value).length); // characters, as the server counts
  showOverLimit(e.target);
});

function updateCharCounter(len) {
  const counter = document.getElementById('char-counter');
  const limit = getMaxMsgLength();
  // Show counter when within 200 chars of limit, where a limit applies.
  if (lineLimitApplies() && len > limit - 200) {
    counter.style.display = 'block';
    counter.textContent = `${len} / ${limit}`;
    counter.className = len > limit ? 'over' : len > limit - 100 ? 'warn' : '';
  } else {
    counter.style.display = 'none';
  }
}

// ── Signing status on the entry screen ──
// Chat messages are signed with Dilithium3 (ML-DSA-65, pq.js, pure JavaScript), whether or not
// the browser has WebCrypto Ed25519 (BUG-106).
// This line used to say "Ed25519 signatures enabled", or that messages would NOT be signed
// without Ed25519: both untrue since v0.262 (2026-10-12). What signing does need is a secure
// page (https or localhost), where the browser's crypto.subtle exists.
(() => {
  const el = document.getElementById('crypto-status');
  if (!el) return;
  if (window.isSecureContext && window.crypto && window.crypto.subtle) {
    el.textContent = i18n.t('chat.login.signs_ok');
    el.style.color = 'var(--success)';
  } else {
    el.textContent = i18n.t('chat.login.signs_no');
    el.style.color = 'var(--warning)';
  }
})();

// Fetch and display server-wide message/user stats in the header bar.
async function updateStats() {
  try {
    const resp = await fetch('/api/stats');
    const data = await resp.json();
    document.getElementById('stats').textContent =
      i18n.t('chat.header_stats', { messages: data.total_messages, online: data.connected_peers });
  } catch (e) { /* ignore, stats are cosmetic */ }
}

// Update stats every 30s.
setInterval(updateStats, 30000);

// ── Help Modal ──
function toggleHelpModal() {
  document.getElementById('help-modal-overlay').classList.toggle('open');
}
function closeHelpModal(e) {
  // Only close if clicking the overlay background.
  if (e.target === document.getElementById('help-modal-overlay')) {
    document.getElementById('help-modal-overlay').classList.remove('open');
  }
}

// ── Role badge helper ──
// The letter beside the name of whoever has a role, and what it means under the pointer. The app's twin
// is src/gui/widgets/role_badge.rs (docs/design/roles-system.md, "Badges").
/** The roles every server has, with the name a fresh server gives each. The owner is no row of its list. */
const ROLES_KNOWN = new Map([['owner', 'Owner'], ['admin', 'Admin'], ['mod', 'Moderator'], ['verified', 'Verified'], ['donor', 'Donor']]);
/** The server's own list of roles (`role_list`): the name and the colour an admin gave each. */
let serverRoles = new Map();

/** What `role`'s badge is: its letter, its words and its colour ('' for the theme's); null for whoever has none. */
function roleBadgeOf(role) {
  const name = String(role == null ? '' : role).trim().toLowerCase();
  const id = name === 'moderator' ? 'mod' : name;
  if (['', 'member', 'user', 'unverified', 'muted'].includes(id)) return null;
  const listed = serverRoles.get(id);
  const label = (listed && listed.label) || ROLES_KNOWN.get(id);
  if (!label) return null;
  const words = ROLES_KNOWN.get(id) === label ? i18n.t('chat.role_badge.' + id) : i18n.t('chat.role_badge.own', { role: label });
  return { id, letter: Array.from(label)[0].toUpperCase(), words, color: (listed && listed.color) || '' };
}

/** Black or white, whichever reads better on "#rrggbb" (the app's Theme::ink_on). */
function inkOnHex(hex) {
  const part = (at) => { const c = parseInt(hex.slice(at, at + 2), 16) / 255; return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; };
  const l = 0.2126 * part(1) + 0.7152 * part(3) + 0.0722 * part(5);
  return 1.05 / (l + 0.05) >= (l + 0.05) / 0.05 ? '#fff' : '#000';
}

/** That badge as an element, for a line already drawn; null for whoever has none. */
function roleBadgeElement(role) {
  const badge = roleBadgeOf(role);
  if (!badge) return null;
  const el = document.createElement('span');
  el.className = 'role-badge' + (ROLES_KNOWN.has(badge.id) ? ' role-' + badge.id : '');
  el.title = badge.words;
  el.textContent = badge.letter;
  if (badge.color) { el.style.background = badge.color; el.style.color = inkOnHex(badge.color); }
  return el;
}

/** The same as markup, '' for whoever has none. */
function roleBadge(role) {
  const badge = roleBadgeOf(role);
  if (!badge) return '';
  const known = ROLES_KNOWN.has(badge.id) ? ' role-' + badge.id : '';
  const painted = badge.color ? ` style="background:${badge.color};color:${inkOnHex(badge.color)}"` : '';
  return `<span class="role-badge${known}" title="${esc(badge.words)}"${painted}>${esc(badge.letter)}</span>`;
}

/** `role_list`: the server's roles, asked for at the sign-in and sent again when an admin changes one. */
function onRoleList(msg) {
  const rows = (Array.isArray(msg.roles) ? msg.roles : []).filter((r) => r && typeof r.id === 'string');
  serverRoles = new Map(rows.map((r) => [r.id, {
    label: typeof r.label === 'string' ? r.label.trim() : '',
    // Six hex digits or nothing: it goes into a style.
    color: /^#[0-9a-f]{6}$/i.test(r.color) ? r.color : '',
  }]));
  if (typeof roleBadgesChanged === 'function') roleBadgesChanged();
  if (typeof renderPresenceSidebarForActiveContext === 'function') renderPresenceSidebarForActiveContext();
}

/** Returns a LIVE badge if the user is streaming live now (they said so under 12 hours ago, 2026-11-29). */
function streamingBadge(isLive) {
  if (!isLive) return '';
  const t = (k) => (window.i18n && typeof i18n.t === 'function' ? i18n.t(k) : k);
  return '<span class="role-badge role-streaming" title="' + hosEsc(t('profile_links.live_now')) + '">' + hosEsc(t('profile_links.badge')) + '</span>';
}

// ── User Context Menu ──
let ctxMenuTarget = null; // { name, publicKey, message } (message: the post or group message the menu was opened on)
const ctxMenu = document.getElementById('user-context-menu');

/**
 * Point the menu's actions (blockFromCtx, dmFromCtx, followFromCtx, ctxCommand
 * and the rest) at a person without opening the menu: the voice modal
 * (chat-voice-modal.js withTarget) reuses them this way. `ctxMenuTarget` is a
 * `let` of this script, not a property of window, so setting
 * window.ctxMenuTarget from another script never reached it.
 */
function setCtxMenuTarget(name, publicKey) {
  ctxMenuTarget = publicKey ? { name, publicKey, message: null } : null;
}
window.setCtxMenuTarget = setCtxMenuTarget;

function showUserContextMenu(e, name, publicKey, message) {
  e.preventDefault();
  e.stopPropagation();
  ctxMenuTarget = { name, publicKey, message: message || null };

  // Role lookups
  const targetPeer = peerData[publicKey] || {};
  const targetRole = targetPeer.role || 'user';
  const myRole = (peerData[myKey] && peerData[myKey].role) || 'user';
  // The owner manages members as an admin does (the relay checks admin or owner for
  // each of these commands, as the voice modal does; /shared/roles.js).
  const amMod   = HosRoles.isStaffRole(myRole);
  const amAdmin  = HosRoles.isAdminRole(myRole);

  // Color-coded ctx-item: user=default, mod=green left border, admin=blue, danger=red
  const ci = (onclick, label, tier) => {
    const borderStyle = {
      mod:    'border-left:3px solid var(--success);padding-left:9px;',
      admin:  'border-left:3px solid var(--info);padding-left:9px;',
      danger: 'border-left:3px solid var(--danger);padding-left:9px;color:var(--danger);',
    }[tier] || '';
    // handler-exempt: every caller below passes a constant handler, never data.
    return '<div class="ctx-item" style="' + borderStyle + '" ' + hosOn.attr('click', onclick) + '>' + label + '</div>'; // handler-exempt
  };

  // Role badge for target user header.
  // Badge text stays #fff (white on a saturated colored badge, legible in both
  // light and dark themes); theme.css has no "always-white" token, so it is kept.
  const roleWord = {
    owner: '<span style="font-size:0.68rem;background:var(--badge-owner);color:#fff;padding:1px 5px;border-radius:var(--radius-sm);margin-left:4px;">' + esc(i18n.t('chat.user_menu.badge_owner')) + '</span>',
    admin: '<span style="font-size:0.68rem;background:var(--info);color:#fff;padding:1px 5px;border-radius:var(--radius-sm);margin-left:4px;">' + esc(i18n.t('chat.user_menu.badge_admin')) + '</span>',
    mod:   '<span style="font-size:0.68rem;background:var(--success);color:#fff;padding:1px 5px;border-radius:var(--radius-sm);margin-left:4px;">' + esc(i18n.t('chat.user_menu.badge_mod')) + '</span>',
  }[targetRole] || '<span style="font-size:0.68rem;background:var(--border);color:var(--text-muted);padding:1px 5px;border-radius:var(--radius-sm);margin-left:4px;">' + esc(i18n.t('chat.user_menu.badge_user')) + '</span>';

  const isBot = publicKey && publicKey.startsWith('bot_');
  let html = '';

  if (isBot) {
    html += '<div class="ctx-item" style="font-weight:bold;color:var(--accent);pointer-events:none">\uD83E\uDD16 ' + esc(name) + '</div>';
    html += '<div class="ctx-sep"></div>';
    html += ci("botCommand('status')", '\uD83D\uDCCA ' + esc(i18n.t('chat.user_menu.bot_status')), 'user');
    html += ci("botCommand('summary')", '\uD83D\uDCDD ' + esc(i18n.t('chat.user_menu.bot_summary')), 'user');
    html += ci("botCommand('tasks')", '\uD83D\uDCCB ' + esc(i18n.t('chat.user_menu.bot_tasks')), 'user');
    html += ci("botCommand('help')", '\u2753 ' + esc(i18n.t('menu.help')), 'user');
  } else {
    // Header with name + role badge
    html += '<div class="ctx-item" style="font-weight:600;pointer-events:none;padding-bottom:var(--space-xs);">' + esc(name) + roleWord + '</div>';
    html += '<div class="ctx-sep"></div>';
    html += ci("viewProfileFromCtx()", '\uD83D\uDC64 ' + esc(i18n.t('chat.left_panel.view_profile')), 'user');
    html += ci("copyPublicKey()", '\uD83D\uDCCB ' + esc(i18n.t('chat.user_menu.copy_key')), 'user');
    if (name !== myName) {
      // Block goes by key, beside Report (step C). While someone is blocked the
      // menu offers Unblock and no Follow: following them is undone by the block.
      const blocked = typeof isBlockedKey === 'function' && isBlockedKey(publicKey);
      html += ci("dmFromCtx()", '\uD83D\uDCAC ' + esc(i18n.t('chat.user_menu.dm')), 'user');
      if (typeof myFollowing !== 'undefined' && myFollowing.has(publicKey)) {
        html += ci("followFromCtx(false)", '\u274C ' + esc(i18n.t('chat.card.unfollow')), 'user');
      } else if (!blocked) {
        html += ci("followFromCtx(true)", '\uD83D\uDC41\uFE0F ' + esc(i18n.t('chat.user_menu.follow')), 'user');
      }
      if (blocked) {
        html += ci("unblockFromCtx()", '\u2705 ' + esc(i18n.t('chat.blocking.unblock')), 'user');
      } else {
        html += ci("blockFromCtx()", '\uD83D\uDEAB ' + esc(i18n.t('chat.block')), 'user');
      }
      html += ci("reportUser()", '\uD83D\uDEA9 ' + esc(i18n.t('chat.report')), 'danger');
      if (amMod) {
        html += '<div class="ctx-sep"></div>';
        html += '<div class="ctx-item" style="font-size:0.68rem;color:var(--success);pointer-events:none;">\u2014 ' + esc(i18n.t('chat.user_menu.mod_actions')) + ' \u2014</div>';
        html += ci("ctxCommand('/kick')", '\uD83D\uDC62 ' + esc(i18n.t('chat.modals.kick')), 'mod');
        html += ci("ctxCommand('/mute')", '\uD83D\uDD07 ' + esc(i18n.t('chat.modals.mute')), 'mod');
        html += ci("ctxCommand('/ban')", '\uD83D\uDEB7 ' + esc(i18n.t('chat.modals.ban')), 'danger');
      }
      if (amAdmin) {
        html += '<div class="ctx-item" style="font-size:0.68rem;color:var(--info);pointer-events:none;padding-top:var(--space-sm);">\u2014 ' + esc(i18n.t('chat.user_menu.admin_actions')) + ' \u2014</div>';
        html += ci("ctxCommand('/verify')", '\u2736 ' + esc(i18n.t('chat.modals.verify')), 'admin');
        html += ci("ctxCommand('/mod')", '\u2B06\uFE0F ' + esc(i18n.t('chat.user_menu.promote')), 'admin');
        html += ci("ctxCommand('/unmod')", '\u2B07\uFE0F ' + esc(i18n.t('chat.user_menu.demote')), 'admin');
        html += ci("ctxCommand('/unban')", '\uD83D\uDD13 ' + esc(i18n.t('server_settings.page.unban')), 'admin');
        // 10i: never for a moderator, never on an admin's or the owner's row.
        if (adminEraseOfferedFor(publicKey)) {
          html += ci("adminEraseFromCtx()", '\uD83D\uDDD1\uFE0F ' + esc(ADMIN_ERASE_LABEL), 'danger');
        }
      }
    }
  }

  ctxMenu.innerHTML = html;
  if (window.hosEmoji) hosEmoji.parse(ctxMenu);

  const menuH = amAdmin ? 380 : amMod ? 300 : 220;
  const x = Math.min(e.clientX, window.innerWidth - 180);
  const y = Math.min(e.clientY, window.innerHeight - menuH);
  ctxMenu.style.left = x + 'px';
  ctxMenu.style.top = y + 'px';
  ctxMenu.classList.add('open');
}

function hideContextMenu() {
  ctxMenu.classList.remove('open');
  ctxMenuTarget = null;
}

function copyPublicKey() {
  if (ctxMenuTarget && ctxMenuTarget.publicKey) {
    navigator.clipboard.writeText(ctxMenuTarget.publicKey).then(() => {
      addSystemMessage(i18n.t('chat.user_menu.key_copied'));
    }).catch(() => {
      addSystemMessage(i18n.t('chat.user_menu.key_copy_failed'));
    });
  }
  hideContextMenu();
}

function ctxCommand(cmd) {
  if (!ctxMenuTarget) { console.warn('[ctxCommand] ctxMenuTarget is null'); return; }
  if (!ws || ws.readyState !== WebSocket.OPEN) { console.warn('[ctxCommand] WebSocket not open'); return; }
  const msg = `${cmd} ${ctxMenuTarget.name}`;
  const timestamp = Date.now();
  ws.send(JSON.stringify({
    type: 'chat',
    from: myKey,
    from_name: myName,
    content: msg,
    timestamp: timestamp,
    channel: activeChannel,
  }));
  hideContextMenu();
}

function botCommand(cmd) {
  if (!ctxMenuTarget || !ws || ws.readyState !== WebSocket.OPEN) return;
  const content = `@Heron /${cmd}`;
  const timestamp = Date.now();
  ws.send(JSON.stringify({
    type: 'chat',
    from: myKey,
    from_name: myName,
    content: content,
    timestamp: timestamp,
    channel: activeChannel,
  }));
  hideContextMenu();
}

// Report opens the Report dialog (chat-reports.js, step D): by key, with the
// post (or the group message) the menu was opened on as evidence, or none when
// it was opened on the member list.
function reportUser() {
  if (!ctxMenuTarget) return;
  const t = ctxMenuTarget;
  hideContextMenu();
  if (typeof openReportDialog !== 'function') return;
  const message = t.message || null;
  const context = message ? (message.group ? 'group' : 'post') : 'profile';
  openReportDialog({ target: t.publicKey, name: t.name, context, message });
}

// Block and Unblock act on the person's key (chat-privacy.js blockKey, step C).
function blockFromCtx() {
  if (!ctxMenuTarget) return;
  const key = ctxMenuTarget.publicKey;
  hideContextMenu();
  if (typeof blockKey === 'function') blockKey(key);
}

function unblockFromCtx() {
  if (!ctxMenuTarget) return;
  const key = ctxMenuTarget.publicKey;
  hideContextMenu();
  if (typeof unblockKey === 'function') unblockKey(key);
}

// ── Erase their data (10i, docs/design/blocking-and-safe-mode.md) ──
// An admin or the owner erases everything this server stores about a member,
// from the member menu above and the voice modal (chat-voice-modal.js). The
// rules and the words are /shared/admin-erase.js, and the relay checks every
// rule again. The confirm says what the erase does and does not do, and its
// Erase button is enabled only while the typed name, trimmed, is exactly their
// registered name. The relay answers `admin_erase_done` (app.js calls
// showAdminEraseReceipt) or refuses with a notice in the chat.
let adminEraseDialog = null; // { target, name, typed } while the confirm is open
let adminEraseUi = null;     // the drawn overlay and its input, button and error line

/** Is "Erase their data" offered to me on this person's row? */
function adminEraseOfferedFor(key) {
  if (typeof adminEraseOffered !== 'function') return false;
  const peers = (typeof peerData !== 'undefined' && peerData) ? peerData : {};
  const myRole = (peers[myKey] && peers[myKey].role) || window.myPeerRole || '';
  const targetRole = (key && peers[key] && peers[key].role) || '';
  return adminEraseOffered({ myRole, myKey, targetKey: key, targetRole });
}

function adminEraseFromCtx() {
  if (!ctxMenuTarget) return;
  const t = ctxMenuTarget;
  hideContextMenu();
  openAdminEraseDialog({ target: t.publicKey, name: t.name });
}

/** Take the dialog off the screen (the state stays as the caller leaves it). */
function adminEraseTakeDown() {
  if (adminEraseUi && adminEraseUi.overlay && typeof adminEraseUi.overlay.remove === 'function') adminEraseUi.overlay.remove();
  adminEraseUi = null;
}

function closeAdminEraseDialog() {
  adminEraseDialog = null;
  adminEraseTakeDown();
}

/** A themed overlay and card, built with createElement (no inline handlers). */
function adminEraseCard(title) {
  adminEraseTakeDown();
  const overlay = document.createElement('div');
  overlay.id = 'admin-erase-overlay';
  overlay.className = 'profile-modal-overlay open';
  overlay.style.zIndex = 'var(--z-shade)';
  overlay.addEventListener('click', (e) => { if (e && e.target === overlay) closeAdminEraseDialog(); });
  const card = document.createElement('div');
  card.className = 'profile-modal';
  card.setAttribute('role', 'dialog');
  card.setAttribute('aria-label', title);
  overlay.appendChild(card);
  const h2 = document.createElement('h2');
  h2.textContent = title;
  h2.style.margin = '0 0 var(--space-md)';
  card.appendChild(h2);
  if (document.body) document.body.appendChild(overlay);
  adminEraseUi = { overlay, card };
  return card;
}

function adminEraseButtonRow(card) {
  const row = document.createElement('div');
  row.style.cssText = 'display:flex;flex-wrap:wrap;justify-content:flex-end;gap:var(--space-sm);margin-top:var(--space-lg);';
  card.appendChild(row);
  return row;
}

function adminEraseShowError(text) {
  if (!adminEraseUi || !adminEraseUi.error) return;
  adminEraseUi.error.textContent = text;
  adminEraseUi.error.style.display = text ? 'block' : 'none';
}

/**
 * Open the confirm for this person ({ target, name }). Nothing opens unless
 * I may erase their data (adminEraseOffered).
 */
function openAdminEraseDialog(opts) {
  const o = opts || {};
  if (!o.target || !adminEraseOfferedFor(o.target)) return null;
  const peers = (typeof peerData !== 'undefined' && peerData) ? peerData : {};
  const p = peers[o.target] || {};
  // The name the relay holds them under (the member list's), else the menu's.
  const name = String(p.display_name || p.name || o.name || '');
  if (!name) { addSystemMessage(i18n.t('chat.admin_erase.no_name')); return null; }
  const st = { target: o.target, name, typed: '' };
  adminEraseDialog = st;

  const card = adminEraseCard(ADMIN_ERASE_LABEL);
  const what = document.createElement('p');
  what.className = 'admin-erase-what';
  what.textContent = adminEraseConfirmText(name);
  what.style.cssText = 'color:var(--text);font-size:var(--text-sm);line-height:1.45;margin:0;overflow-wrap:anywhere;';
  card.appendChild(what);

  const label = document.createElement('label');
  label.textContent = ADMIN_ERASE_TYPE_LABEL;
  label.htmlFor = 'admin-erase-name';
  card.appendChild(label);
  const input = document.createElement('input');
  input.type = 'text';
  input.id = 'admin-erase-name';
  input.autocomplete = 'off';
  input.spellcheck = false;
  input.setAttribute('aria-label', ADMIN_ERASE_TYPE_LABEL);
  input.style.boxSizing = 'border-box';
  card.appendChild(input);

  const error = document.createElement('p');
  error.className = 'admin-erase-error';
  error.setAttribute('role', 'alert');
  error.style.cssText = 'display:none;color:var(--danger);font-size:var(--text-sm);margin:var(--space-sm) 0 0;';
  card.appendChild(error);

  const row = adminEraseButtonRow(card);
  const cancel = document.createElement('button');
  cancel.className = 'vr-btn';
  cancel.textContent = i18n.t('common.cancel');
  cancel.style.fontSize = '0.8rem';
  cancel.addEventListener('click', () => closeAdminEraseDialog());
  row.appendChild(cancel);
  const send = document.createElement('button');
  send.className = 'vr-btn admin-erase-send';
  send.textContent = ADMIN_ERASE_BUTTON;
  send.disabled = true;
  send.style.cssText = 'font-size:0.8rem;color:var(--danger);';
  send.addEventListener('click', () => submitAdminEraseDialog());
  row.appendChild(send);

  Object.assign(adminEraseUi, { input, send, error });
  // Enabled only while the typed name matches exactly.
  input.addEventListener('input', () => {
    st.typed = String(input.value == null ? '' : input.value);
    send.disabled = !adminEraseNameMatches(st.typed, st.name);
    adminEraseShowError('');
  });
  input.addEventListener('keydown', (e) => {
    if (e && e.key === 'Enter' && !send.disabled) { e.preventDefault(); submitAdminEraseDialog(); }
  });
  if (typeof input.focus === 'function') { try { input.focus(); } catch (e) { /* not focusable yet */ } }
  return st;
}

/** Send the erase when the typed name matches; true when the frame went out. */
function submitAdminEraseDialog() {
  const st = adminEraseDialog;
  if (!st) return false;
  if (adminEraseUi && adminEraseUi.input && typeof adminEraseUi.input.value === 'string') st.typed = adminEraseUi.input.value;
  const frame = adminEraseFrame(st.target, st.typed, st.name);
  if (!frame) { adminEraseShowError(i18n.t('chat.admin_erase.name_mismatch', { name: st.name })); return false; }
  if (typeof ws === 'undefined' || !ws || ws.readyState !== WebSocket.OPEN) {
    adminEraseShowError(i18n.t('chat.admin_erase.not_connected'));
    return false;
  }
  ws.send(JSON.stringify(frame));
  closeAdminEraseDialog();
  adminEraseAsk(st.name, st.target);
  addSystemMessage(i18n.t('chat.admin_erase.asked', { name: shownName(st.name) }));
  return true;
}

/**
 * The erases this admin asked for and has no receipt for yet, one per member: the name typed (the
 * relay's receipt carries it back as `name`) -> { target, at }. One slot for every member until
 * round 10 (the owner branch's ninth review): a receipt answered whichever ask came last, whoever it
 * named. The desktop app's twin is src/net/admin_erase.rs `AdminEraseUi::asked`.
 */
const adminEraseAsks = new Map();
/** How long an ask waits for its receipt (ms): the relay answers in seconds. */
const ADMIN_ERASE_RECEIPT_WAIT_MS = 10 * 60 * 1000;

/** Note an erase asked for: `name` as typed (it matched exactly), `target` their key. Asking again
 *  for the same member replaces that member's ask; asks for others stay. */
function adminEraseAsk(name, target) {
  for (const [n, a] of adminEraseAsks) if (a.target === target) adminEraseAsks.delete(n);
  adminEraseAsks.set(String(name || '').trim(), { target: String(target || ''), at: Date.now() });
}

/**
 * `admin_erase_done`: the receipt, in the chat and in a dialog, ONLY for an erase this admin asked
 * for, matched by the member's name and using up that member's ask alone (one receipt per ask), and
 * as the SERVER'S words, marked "From this server:", with its name shown only when honest and its
 * labels only when they are a table's name (the owner branch's eighth review, H1: a relay's unasked
 * frame drew its own sentence in the app's voice and a dialog).
 */
function showAdminEraseReceipt(msg) {
  if (typeof adminEraseReceiptText !== 'function') return;
  for (const [n, a] of adminEraseAsks) if (Date.now() - a.at > ADMIN_ERASE_RECEIPT_WAIT_MS) adminEraseAsks.delete(n);
  const name = String((msg && msg.name) || '').trim();
  if (!adminEraseAsks.has(name)) {
    console.warn('admin_erase_done: dropped, no erase of a member by that name was asked for from this page.');
    return;
  }
  adminEraseAsks.delete(name);
  const text = i18n.t('chat.from_server', { text: serverWords(adminEraseReceiptText(msg)) });
  addServerMessage(adminEraseReceiptText(msg));
  adminEraseDialog = null;
  const card = adminEraseCard(adminErasePartial(msg) ? i18n.t('chat.status.erase_unfinished') : i18n.t('chat.admin_erase.done_title'));
  const p = document.createElement('p');
  p.className = 'admin-erase-receipt';
  p.textContent = text;
  p.style.cssText = 'color:var(--text);font-size:var(--text-sm);line-height:1.45;margin:0;overflow-wrap:anywhere;';
  card.appendChild(p);
  const row = adminEraseButtonRow(card);
  const close = document.createElement('button');
  close.className = 'vr-btn';
  close.textContent = i18n.t('common.close');
  close.style.fontSize = '0.8rem';
  close.addEventListener('click', () => closeAdminEraseDialog());
  row.appendChild(close);
}

function followFromCtx(doFollow) {
  if (!ctxMenuTarget) return;
  const pk = ctxMenuTarget.publicKey;
  hideContextMenu();
  // Follows removal (2026-08-24): sealed control message, no server edge.
  if (typeof setFollowLocal === 'function') setFollowLocal(pk, doFollow);
}

function dmFromCtx() {
  if (!ctxMenuTarget) return;
  const name = ctxMenuTarget.name;
  const pk = ctxMenuTarget.publicKey;
  hideContextMenu();
  // No-gatekeeper default (2026-09-06): opening a DM is never gated. This
  // used to demand the admin-granted "verified" role AND an existing
  // friendship, so a new member could not write to anybody. The relay's
  // knock budget (a capped number of messages per day to people who have
  // not befriended you) is the abuse ceiling; it does not need an
  // operator in the loop, and it is enforced server-side either way.
  openDmConversation(pk, name);
}

function viewProfileFromCtx() {
  if (!ctxMenuTarget) return;
  const name = ctxMenuTarget.name;
  const pk = ctxMenuTarget.publicKey;
  hideContextMenu();
  requestViewProfile(name, pk);
}

// Close context menu on click outside.
document.addEventListener('click', (e) => {
  if (!ctxMenu.contains(e.target)) hideContextMenu();
});

/** The menu of the member `person` ({id, name, public_key}): the list has no whole keys, so for somebody this page has
 *  not come across it opens once the server has said theirs (chat-members.js). */
function openMemberMenu(e, person) {
  e.preventDefault();
  e.stopPropagation();
  if (person.public_key) { showUserContextMenu(e, person.name, person.public_key); return; }
  hosMembers.keyOf(person.id).then((key) => { if (key) showUserContextMenu(e, person.name, key); });
}

/** Follow, or stop following, whoever goes by `name` on this server. */
async function followByName(name, on) {
  const key = await hosMembers.keyOfName(name);
  if (key) setFollowLocal(key, on);
  else addSystemMessage(i18n.t('chat.composer_note.user_not_found', { name }));
}

// Event delegation for peer list context menu clicks. The native browser/Tauri right-click menu
// stays out of the list, so the custom action menu works on right-click too.
for (const press of ['click', 'contextmenu']) {
  document.getElementById('peer-list').addEventListener(press, function(e) {
    const peerEl = e.target.closest('.peer[data-username]');
    if (peerEl) openMemberMenu(e, { id: peerEl.dataset.id, name: peerEl.dataset.username, public_key: peerEl.dataset.pubkey });
  });
}

// Store peer data (with roles) for context menu lookups.
peerData = peerData || {};

// Profile system -> see chat-profile.js; the block list -> chat-privacy.js (step C)

// ── Import file handler (login screen) ──
// The hidden #import-file-input on the login screen (index.html) points here.
// It no longer owns a modal of its own: it parses the picked file and hands it
// to the ONE restore surface (openLoginRestoreModal below), opened on its
// "Backup file" tab. Plain and passphrase-encrypted backups both land there, so
// there is a single place where the user sees what is about to become their
// identity on this device, with a Cancel.
async function handleImportFile(event) {
  const file = event.target.files[0];
  if (!file) return;
  const errEl = document.getElementById('login-error');
  try {
    const jsonData = JSON.parse(await file.text());
    if (errEl) { errEl.textContent = ''; errEl.style.display = 'none'; }
    openLoginRestoreModal({ tab: 'file', backup: jsonData, fileName: file.name });
  } catch (e) {
    if (errEl) {
      errEl.textContent = i18n.t('identity.restore.import_failed_why', { error: e.message });
      errEl.style.display = 'block';
    }
  }
  // Reset file input so the same file can be re-selected
  event.target.value = '';
}

/** Complete import: update state and connect. */
function finishImport(identity) {
  document.getElementById('name-input').value = identity.name;
  myIdentity = identity;
  myKey = identity.publicKeyHex;
  myName = identity.name;
  addSystemMessage(i18n.t('identity.restore.imported'));
  connect();
}

// ── Restore your identity (login screen) ─────────────────────────────────────
// ONE surface, two methods. This used to be two modals that asked for different
// halves of the same question ("how do you want to prove this identity is
// yours?"): a recovery-phrase modal, and a passphrase modal that only appeared when
// an encrypted backup file happened to be picked (and was the last chat modal
// still painted in hardcoded hex). They are one tabbed modal now:
//
//   Recovery phrase  -> restoreIdentityFromMnemonic()  (the 24 BIP39 words)
//   Backup file  -> importIdentityBackup()         (plain OR encrypted .json)
//
// NO KEY HANDLING LIVES HERE. Both tabs call the SAME crypto.js functions the
// old modals called, with the same arguments. This code only collects input,
// shape-checks it (via the shared normalizeMnemonicInput in crypto.js, so the
// word rules cannot drift between restore surfaces), and reports errors.
// Secrets are never logged, never put in the URL, and never written anywhere
// except through those existing crypto.js paths.
//
// Styling is 100% theme tokens (data/gui/theme.ron -> theme.css). No hex.

/**
 * Open the restore modal.
 * @param {object} [opts]
 * @param {'seed'|'file'} [opts.tab='seed'] - Tab to open on.
 * @param {object} [opts.backup]   - Already-parsed backup JSON, pre-staged on the
 *                                   file tab (the login screen's Import button
 *                                   parses the file, then hands it over).
 * @param {string} [opts.fileName] - Its filename, echoed back so the user can
 *                                   confirm they picked the right file.
 * @param {string} [opts.words]    - A recovery phrase to fill in (the Recovery page's
 *                                   hand-over, takeRecoveredPhrase below).
 * @param {string} [opts.name]     - The name to fill in with it.
 */
function openLoginRestoreModal(opts) {
  opts = opts || {};

  // Only ever one restore surface on screen.
  const existing = document.getElementById('login-restore-overlay');
  if (existing) existing.remove();

  // The staged backup lives in this closure for the life of the modal: not in
  // localStorage, not on window, and gone the moment the modal closes.
  let stagedBackup = opts.backup || null;
  let stagedFileName = opts.fileName || '';

  const overlay = document.createElement('div');
  overlay.id = 'login-restore-overlay';
  overlay.style.cssText = 'position:fixed;inset:0;background:var(--bg-modal);z-index:var(--z-shade);display:flex;align-items:center;justify-content:center;padding:var(--space-xl);box-sizing:border-box;';
  overlay.innerHTML = `
    <style>
      #login-restore-overlay [hidden] { display: none !important; }
      #login-restore-overlay .lr-card {
        background: var(--bg-secondary);
        border: var(--line);
        border-radius: var(--radius-lg);
        padding: var(--space-2xl);
        width: 100%;
        max-width: 540px;
        max-height: 90vh;
        overflow-y: auto;
        color: var(--text);
        box-sizing: border-box;
      }
      #login-restore-overlay h2 {
        font-size: var(--text-base);
        font-weight: 700;
        color: var(--accent);
        margin: 0 0 var(--space-sm);
      }
      #login-restore-overlay .lr-sub {
        font-size: var(--text-sm);
        color: var(--text-muted);
        line-height: 1.5;
        margin: 0 0 var(--space-xl);
      }
      #login-restore-overlay .lr-tabs {
        display: flex;
        gap: var(--space-sm);
        border-bottom: var(--line);
        margin-bottom: var(--space-xl);
      }
      #login-restore-overlay .lr-tab {
        background: none;
        border: none;
        border-bottom: 2px solid transparent;
        margin-bottom: -1px;
        color: var(--text-muted);
        font: inherit;
        font-size: var(--text-sm);
        padding: var(--space-md) var(--space-lg);
        cursor: pointer;
      }
      #login-restore-overlay .lr-tab:hover { color: var(--text); }
      #login-restore-overlay .lr-tab[aria-selected="true"] {
        color: var(--accent);
        border-bottom-color: var(--accent);
        font-weight: 700;
      }
      #login-restore-overlay .lr-field { margin-bottom: var(--space-lg); }
      #login-restore-overlay label {
        display: block;
        font-size: var(--text-sm);
        color: var(--text-muted);
        margin-bottom: var(--space-sm);
      }
      #login-restore-overlay input[type="text"],
      #login-restore-overlay input[type="password"],
      #login-restore-overlay input[type="file"],
      #login-restore-overlay textarea {
        width: 100%;
        background: var(--bg-input);
        border: var(--line);
        border-radius: var(--radius);
        padding: var(--space-md) var(--space-lg);
        color: var(--text);
        font-size: var(--text-sm);
        outline: none;
        box-sizing: border-box;
      }
      #login-restore-overlay input[type="file"] { color: var(--text-muted); cursor: pointer; }
      #login-restore-overlay textarea {
        font-family: 'Courier New', monospace;
        line-height: 1.6;
        resize: vertical;
      }
      #login-restore-overlay input:focus,
      #login-restore-overlay textarea:focus { border-color: var(--border-focus); }
      #login-restore-overlay .lr-pass-wrap { position: relative; }
      #login-restore-overlay .lr-pass-wrap input { padding-right: var(--space-3xl); }
      #login-restore-overlay .lr-reveal {
        position: absolute;
        right: var(--space-sm);
        top: 50%;
        transform: translateY(-50%);
        background: none;
        border: none;
        color: var(--text-muted);
        font: inherit;
        font-size: var(--text-xs);
        padding: var(--space-xs) var(--space-sm);
        cursor: pointer;
      }
      #login-restore-overlay .lr-reveal:hover { color: var(--text); }
      #login-restore-overlay .lr-hint {
        font-size: var(--text-xs);
        color: var(--text-muted);
        margin-top: var(--space-sm);
        line-height: 1.5;
      }
      #login-restore-overlay .lr-hint.ok { color: var(--success); }
      #login-restore-overlay .lr-msg {
        font-size: var(--text-sm);
        color: var(--danger);
        min-height: 1.2em;
        margin-bottom: var(--space-lg);
        line-height: 1.5;
      }
      #login-restore-overlay .lr-actions {
        display: flex;
        gap: var(--space-lg);
        justify-content: flex-end;
      }
      #login-restore-overlay .lr-btn {
        background: none;
        border: var(--line);
        color: var(--text-muted);
        border-radius: var(--radius);
        padding: var(--space-md) var(--space-xl);
        font: inherit;
        font-size: var(--text-sm);
        cursor: pointer;
      }
      #login-restore-overlay .lr-btn:hover { color: var(--text); border-color: var(--border-focus); }
      #login-restore-overlay .lr-btn-primary {
        background: var(--accent);
        border-color: var(--accent);
        color: var(--text-on-accent);
        font-weight: 700;
      }
      #login-restore-overlay .lr-btn-primary:hover {
        background: var(--accent-hover);
        border-color: var(--accent-hover);
        color: var(--text-on-accent);
      }
      #login-restore-overlay .lr-btn[disabled] { opacity: var(--off-solid); cursor: default; }
      #login-restore-overlay :focus-visible {
        outline: 2px solid var(--accent);
        outline-offset: 2px;
      }
    </style>
    <div class="lr-card" role="dialog" aria-modal="true" aria-labelledby="lr-title">
      <h2 id="lr-title">🔑 ${esc(i18n.t('identity.restore.title'))}</h2>
      <p class="lr-sub">
        ${esc(i18n.t('identity.restore.intro'))}
      </p>

      <div class="lr-tabs" role="tablist" aria-label="${esc(i18n.t('identity.restore.method_label'))}">
        <button type="button" class="lr-tab" id="lr-tab-seed" role="tab"
          aria-selected="true" aria-controls="lr-panel-seed">🔑 ${esc(i18n.t('identity.restore.tab_phrase'))}</button>
        <button type="button" class="lr-tab" id="lr-tab-file" role="tab"
          aria-selected="false" aria-controls="lr-panel-file" tabindex="-1">💾 ${esc(i18n.t('identity.restore.tab_file'))}</button>
      </div>

      <section id="lr-panel-seed" role="tabpanel" aria-labelledby="lr-tab-seed">
        <div class="lr-field">
          <label for="lr-name">${esc(i18n.t('chat.modals.display_name'))}</label>
          <input id="lr-name" type="text" placeholder="${esc(i18n.t('chat.login.name_placeholder'))}" autocomplete="off" maxlength="160">
        </div>
        <div class="lr-field">
          <label for="lr-words">${esc(i18n.t('identity.restore.phrase_label'))}</label>
          <textarea id="lr-words" rows="3" placeholder="${esc(i18n.t('identity.restore.phrase_placeholder'))}"
            autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false"
            aria-describedby="lr-word-count"></textarea>
          <div id="lr-word-count" class="lr-hint" aria-live="polite">${esc(i18n.t('identity.restore.words_typed', { count: 0, total: MNEMONIC_WORD_COUNT }))}</div>
        </div>
        <div id="lr-seed-msg" class="lr-msg" role="status" aria-live="polite"></div>
        <div class="lr-actions">
          <button type="button" class="lr-btn" data-lr-close>${esc(i18n.t('common.cancel'))}</button>
          <button type="button" class="lr-btn lr-btn-primary" id="lr-seed-submit">${esc(i18n.t('identity.restore.recover_button'))}</button>
        </div>
      </section>

      <section id="lr-panel-file" role="tabpanel" aria-labelledby="lr-tab-file" hidden>
        <div class="lr-field">
          <label for="lr-file">${esc(i18n.t('identity.restore.file_label'))}</label>
          <input id="lr-file" type="file" accept=".json,application/json" aria-describedby="lr-file-name">
          <div id="lr-file-name" class="lr-hint" aria-live="polite"></div>
        </div>
        <div class="lr-field" id="lr-pass-field">
          <label for="lr-pass">${esc(i18n.t('identity.restore.passphrase'))}</label>
          <div class="lr-pass-wrap">
            <input id="lr-pass" type="password" placeholder="${esc(i18n.t('identity.restore.passphrase'))}" autocomplete="off" data-secret-field="own"
              autocorrect="off" autocapitalize="off" spellcheck="false" aria-describedby="lr-pass-hint">
            <button type="button" class="lr-reveal" id="lr-pass-toggle"
              aria-pressed="false" aria-label="${esc(i18n.t('identity.restore.show_passphrase'))}">${esc(i18n.t('secret_field.show'))}</button>
          </div>
          <div id="lr-pass-hint" class="lr-hint">${esc(i18n.t('identity.restore.passphrase_note'))}</div>
        </div>
        <div id="lr-file-msg" class="lr-msg" role="status" aria-live="polite"></div>
        <div class="lr-actions">
          <button type="button" class="lr-btn" data-lr-close>${esc(i18n.t('common.cancel'))}</button>
          <button type="button" class="lr-btn lr-btn-primary" id="lr-file-submit">${esc(i18n.t('identity.restore.decrypt_button'))}</button>
        </div>
      </section>
    </div>
  `;
  document.body.appendChild(overlay);

  // Scope every lookup to the overlay: ids stay local to this modal and can
  // never collide with the other identity modals (chat-profile.js).
  const el = (id) => overlay.querySelector('#' + id);

  // ── Close (Cancel button, backdrop click, Escape) ──
  function onKeydown(e) { if (e.key === 'Escape') closeModal(); }
  function closeModal() {
    document.removeEventListener('keydown', onKeydown);
    overlay.remove();
  }
  document.addEventListener('keydown', onKeydown);
  overlay.addEventListener('click', (e) => { if (e.target === overlay) closeModal(); });
  overlay.querySelectorAll('[data-lr-close]').forEach((b) => b.addEventListener('click', closeModal));

  // ── Tabs (WAI-ARIA tab pattern: click, plus Left/Right arrows) ──
  const tabs = { seed: el('lr-tab-seed'), file: el('lr-tab-file') };
  const panels = { seed: el('lr-panel-seed'), file: el('lr-panel-file') };

  function showTab(which, focusTheTab) {
    ['seed', 'file'].forEach((key) => {
      const on = key === which;
      tabs[key].setAttribute('aria-selected', on ? 'true' : 'false');
      tabs[key].tabIndex = on ? 0 : -1;
      panels[key].hidden = !on;
    });
    if (focusTheTab) { tabs[which].focus(); return; }
    // Land on the first control the user actually needs to fill in.
    if (which === 'seed') el('lr-words').focus();
    else (stagedBackup ? el('lr-pass') : el('lr-file')).focus();
  }
  tabs.seed.addEventListener('click', () => showTab('seed'));
  tabs.file.addEventListener('click', () => showTab('file'));
  overlay.querySelector('.lr-tabs').addEventListener('keydown', (e) => {
    if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
    e.preventDefault();
    showTab(tabs.seed.getAttribute('aria-selected') === 'true' ? 'file' : 'seed', true);
  });

  // ── Method 1: 24-word recovery phrase ──
  const wordsEl = el('lr-words');
  const wordCountEl = el('lr-word-count');
  const seedBtn = el('lr-seed-submit');
  const seedMsg = el('lr-seed-msg');

  // Live word counter, shares the SAME normalizer the submit path uses, so what
  // the counter calls "24 / 24" is exactly what gets submitted.
  wordsEl.addEventListener('input', () => {
    const shape = normalizeMnemonicInput(wordsEl.value);
    wordCountEl.textContent = i18n.t('identity.restore.words_typed', { count: shape.wordCount, total: MNEMONIC_WORD_COUNT });
    wordCountEl.classList.toggle('ok', shape.ok);
  });

  // Carry over whatever name the user already typed on the login screen.
  const loginNameInput = document.getElementById('name-input');
  if (loginNameInput && loginNameInput.value.trim()) {
    el('lr-name').value = loginNameInput.value.trim();
  }
  // Handed over by the Recovery page (web/pages/recovery.html, 2026-10-21): the words its
  // trusted people helped rebuild on this new device, and the name the account was found by.
  if (opts.name) el('lr-name').value = opts.name;
  if (opts.words) {
    wordsEl.value = opts.words;
    wordsEl.dispatchEvent(new Event('input'));
  }

  async function doSeedRecover() {
    const name = HosNames.tidy(el('lr-name').value);
    const shape = normalizeMnemonicInput(wordsEl.value);
    const refused = HosNames.check(name);
    el('lr-name').value = name;

    if (refused) {
      seedMsg.textContent = i18n.t('names.refused.' + refused);
      return;
    }
    // The same words as shape.error (crypto.js normalizeMnemonicInput), by key.
    if (!shape.ok) { seedMsg.textContent = i18n.t('identity.restore.word_count', { total: MNEMONIC_WORD_COUNT, count: shape.wordCount }); return; }

    seedBtn.disabled = true;
    seedBtn.textContent = i18n.t('identity.restore.recovering');
    seedMsg.textContent = '';

    try {
      // crypto.js checks the BIP39 checksum, rebuilds the 32-byte identity seed, and
      // keeps it in this browser (web/shared/key-store.js).
      await restoreIdentityFromMnemonic(shape.mnemonic);

      // Name goes back into the login input so connect() picks it up.
      localStorage.setItem('humanity_name', name);
      if (loginNameInput) loginNameInput.value = name;

      closeModal();
      connect();
    } catch (e) {
      const isChecksum = /checksum/i.test(e.message || '');
      seedMsg.textContent = isChecksum
        ? i18n.t('identity.restore.phrase_wrong')
        : (e.message || i18n.t('identity.restore.recover_failed'));
      seedBtn.disabled = false;
      seedBtn.textContent = i18n.t('identity.restore.recover_button');
    }
  }
  seedBtn.addEventListener('click', doSeedRecover);
  wordsEl.addEventListener('keydown', (e) => { if (e.key === 'Enter' && e.ctrlKey) doSeedRecover(); });

  // ── Method 2: backup file (plain or passphrase-encrypted) ──
  const fileEl = el('lr-file');
  const fileNameEl = el('lr-file-name');
  const passField = el('lr-pass-field');
  const passEl = el('lr-pass');
  const passToggle = el('lr-pass-toggle');
  const fileMsg = el('lr-file-msg');
  const fileBtn = el('lr-file-submit');

  // Reflect the staged file back at the user: which file, whether it is
  // encrypted (so a passphrase is required), and who it will sign them in as.
  // textContent everywhere: a hostile backup file cannot inject markup here.
  function renderStagedFile() {
    if (!stagedBackup) {
      fileNameEl.textContent = '';
      fileNameEl.classList.remove('ok');
      passField.hidden = false;
      fileBtn.textContent = i18n.t('identity.restore.decrypt_button');
      return;
    }
    const encrypted = !!stagedBackup.encrypted;
    const label = stagedFileName || i18n.t('identity.restore.tab_file');
    if (encrypted) {
      fileNameEl.textContent = i18n.t('identity.restore.file_encrypted', { file: label });
      fileNameEl.classList.remove('ok');
      fileBtn.textContent = i18n.t('identity.restore.decrypt_button');
    } else {
      fileNameEl.textContent = stagedBackup.name
        ? i18n.t('identity.restore.file_ready_as', { file: label, name: stagedBackup.name })
        : i18n.t('identity.restore.file_ready', { file: label });
      fileNameEl.classList.add('ok');
      fileBtn.textContent = i18n.t('identity.restore.import_button');
    }
    passField.hidden = !encrypted;
  }

  fileEl.addEventListener('change', async () => {
    const f = fileEl.files && fileEl.files[0];
    if (!f) return;
    fileMsg.textContent = '';
    try {
      stagedBackup = JSON.parse(await f.text());
      stagedFileName = f.name;
    } catch (e) {
      stagedBackup = null;
      stagedFileName = '';
      fileMsg.textContent = i18n.t('identity.restore.not_json');
    }
    renderStagedFile();
  });

  passToggle.addEventListener('click', () => {
    const wasHidden = passEl.type === 'password';
    passEl.type = wasHidden ? 'text' : 'password';
    passToggle.textContent = wasHidden ? i18n.t('secret_field.hide') : i18n.t('secret_field.show');
    passToggle.setAttribute('aria-pressed', wasHidden ? 'true' : 'false');
    passToggle.setAttribute('aria-label', wasHidden ? i18n.t('identity.restore.hide_passphrase') : i18n.t('identity.restore.show_passphrase'));
    passEl.focus();
  });

  async function doFileImport() {
    if (!stagedBackup) { fileMsg.textContent = i18n.t('identity.restore.choose_file'); return; }
    const encrypted = !!stagedBackup.encrypted;
    const passphrase = passEl.value;
    if (encrypted && !passphrase) {
      fileMsg.textContent = i18n.t('identity.restore.passphrase_needed');
      return;
    }

    const restoreLabel = fileBtn.textContent;
    fileBtn.disabled = true;
    fileBtn.textContent = encrypted ? i18n.t('identity.restore.decrypting') : i18n.t('identity.restore.importing');
    fileMsg.textContent = '';

    try {
      // Unchanged crypto path, and the one entry point that already handles BOTH
      // shapes: an encrypted bundle (PBKDF2 600k -> AES-256-GCM, needs the
      // passphrase) and a plain JSON backup (delegates to importIdentityFromJSON).
      const identity = await importIdentityBackup(stagedBackup, passphrase || undefined);
      HosKey.backedUp('file');
      closeModal();
      finishImport(identity);
    } catch (e) {
      fileMsg.textContent = e.message || i18n.t('identity.restore.import_failed');
      fileBtn.disabled = false;
      fileBtn.textContent = restoreLabel;
    }
  }
  fileBtn.addEventListener('click', doFileImport);
  passEl.addEventListener('keydown', (e) => { if (e.key === 'Enter') doFileImport(); });

  renderStagedFile();
  showTab(opts.tab === 'file' ? 'file' : 'seed');
}

/**
 * The login screen's "Restore from recovery phrase" button (index.html) calls this.
 * It is simply the recovery-phrase door into the one restore modal above.
 */
function openLoginSeedRecovery() {
  openLoginRestoreModal({ tab: 'seed' });
}

/**
 * Recovery through trusted people (2026-10-21): the Recovery page rebuilds the recovery phrase on
 * a new device from the pieces trusted people sent, then hands it here in this tab's
 * sessionStorage, so the one restore surface above restores the account. Read once and removed
 * at once; the person still presses "Recover and connect".
 */
function takeRecoveredPhrase() {
  let words = null;
  let name = '';
  try {
    words = sessionStorage.getItem('hum_restore_words');
    name = sessionStorage.getItem('hum_restore_name') || '';
    sessionStorage.removeItem('hum_restore_words');
    sessionStorage.removeItem('hum_restore_name');
  } catch (_) { /* no session storage: nothing was handed over */ }
  if (words) openLoginRestoreModal({ tab: 'seed', words, name });
  else openRestoreFromAddress();
}

/**
 * /chat#restore (2026-12-19): the front door's "Restore from recovery phrase" opens the restore
 * form at once, for someone whose key is not in this browser yet. Until then that link went to the
 * Identity page, which could look a DID up but never restore anything. The address is cleaned so a
 * reload does not open it again; a browser that already holds a key connects as before.
 */
function restoreWanted(hash, savedName) {
  return hash === '#restore' && !savedName;
}
function openRestoreFromAddress() {
  let saved = null;
  try { saved = localStorage.getItem('humanity_name'); } catch (_) { /* storage blocked: nobody saved */ }
  if (!restoreWanted(location.hash, saved)) return;
  try { history.replaceState(null, '', location.pathname + location.search); } catch (_) { /* the hash stays */ }
  openLoginSeedRecovery();
}
if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', takeRecoveredPhrase);
else takeRecoveredPhrase();

/**
 * A command the website itself does (data/chat_commands.json, the website group), done, with the
 * message box emptied. True when the line was one. Every composer asks this, whatever is open.
 */
function takeWebsiteCommand(val) {
  const input = document.getElementById('msg-input');
  // The help window lists every command, laid out; a server's own answer is one long line, since
  // nothing it writes may start a line (addServerMessage). It is asked only while the list is missing.
  if (HosChatCommands.typed(val) === '/help' && !isScratchPad() && HosChatCommands.onTheServer('/help')) {
    input.value = '';
    document.getElementById('help-modal-overlay').classList.add('open');
    return true;
  }
  if (val === '/profile') {
    input.value = '';
    openEditProfileModal();
    return true;
  }
  if (val === '/export' && !isScratchPad()) { // the scratch pad's own /export copies its notes
    input.value = '';
    downloadIdentityBackup(myName);
    return true;
  }
  // Security & recovery, always available (mirrors the Account & Identity menu in
  // the header). Reuses the existing modals in chat-profile.js; the /recovery reveal
  // goes through the same confirm guard as the menu button.
  if (val === '/recovery') {
    input.value = '';
    confirmRevealSeedPhrase();
    return true;
  }
  if (val === '/backup') {
    input.value = '';
    openEncryptedBackupModal();
    return true;
  }
  if (val === '/blocklist') {
    input.value = '';
    showBlockList();
    return true;
  }
  // /report <name> opens the Report dialog (chat-reports.js, step D); /reports
  // opens the Reports view for admins and mods (anyone else's goes to the
  // relay, which says no).
  if (val.startsWith('/report ') && typeof reportByName === 'function') {
    const name = val.substring(8).trim();
    if (name) {
      input.value = '';
      reportByName(name);
      return true;
    }
  }
  if (val === '/reports' && typeof reportsAmStaff === 'function' && reportsAmStaff()) {
    input.value = '';
    openReportsView();
    return true;
  }
  // Held copies (hide and keep, chat-held.js): admins only; it says so to anyone else.
  if (val === '/held' && typeof window.openHeldView === 'function') {
    input.value = '';
    window.openHeldView();
    return true;
  }
  // /block and /unblock resolve the name through the member list to a key
  // (chat-privacy.js blockByName, step C); the list never holds names.
  if (val.startsWith('/block ') && !val.startsWith('/blocklist')) {
    const name = val.substring(7).trim();
    if (name) {
      input.value = '';
      blockByName(name);
      return true;
    }
  }
  if (val.startsWith('/unblock ')) {
    const name = val.substring(9).trim();
    if (name) {
      input.value = '';
      unblockByName(name);
      return true;
    }
  }
  if (val.startsWith('/follow ') && !val.startsWith('/follow-')) {
    const name = val.substring(8).trim();
    if (name) {
      input.value = '';
      followByName(name, true);
      return true;
    }
  }
  if (val.startsWith('/unfollow ')) {
    const name = val.substring(10).trim();
    if (name) {
      input.value = '';
      followByName(name, false);
      return true;
    }
  }
  return false;
}

// The composer: a claim, then the website's own commands, then wherever the message goes.
const _origSendMessage2 = sendMessage;
sendMessage = async function() {
  const input = document.getElementById('msg-input');
  const val = input.value.trim();
  // A typed /claim, with or without a code, before ANY routing: the server alone, never the DM or
  // group on screen (app.js takeTypedClaim, the owner review's finding 6). /claim alone opens Claim
  // ownership.
  if (takeTypedClaim(val)) {
    input.value = '';
    input.style.height = 'auto';
    return;
  }
  if (takeWebsiteCommand(val)) return;
  // Group or DM view: route through the single content-routing authority
  // (sendComposedContent) so a typed message and a file attachment follow
  // the EXACT same path. The DM/group send logic (incl. Kyber E2EE fail-
  // closed, friend/verify gating, the 2000-char plaintext cap) lives there,
  // once, so it can never drift from the attachment path (privacy bug
  // 2026-07-04). Input is cleared only on a successful send.
  if (activeGroupId || activeDmPartner) {
    if (val && !stopPrivateCommand(val)) {
      const ok = await sendComposedContent(val);
      // Sent: out of the box, unless something else has been typed there since.
      if (ok && input.value.trim() === val) { input.value = ''; input.style.height = 'auto'; }
    }
    return;
  }
  // /friend-code and /redeem <code> make a friend. In a public channel, where
  // the relay would act on them as typed, they go through the same paths as
  // the buttons (chat-social.js), so with the protected setup on, typing one
  // asks for the PIN as the button does (10h; they used to go straight to the
  // relay as a chat command, round the lock).
  if (!window.activeP2pGroup && !window.activeOrgChat && !(typeof isScratchPad === 'function' && isScratchPad())
      && typeof protectedTypedCommand === 'function') {
    const typed = protectedTypedCommand(val);
    if (typed) {
      input.value = '';
      input.style.height = 'auto';
      if (typed.command === 'friend-code') sendFriendCodeRequest();
      else redeemFriendCode(typed.code);
      return;
    }
  }
  await _origSendMessage2();
};

// Single routing authority for composed content -- a typed message OR an
// uploaded file URL. Sends to whatever target is in view: group, DM (E2EE,
// fail-closed), or the public channel. Both sendMessage() and the file
// attachment handlers (chat-messages.js) go through here, so an attachment
// can never leak into the public channel while a DM/group is open (privacy
// bug fixed 2026-07-04: attach/paste/drop used to always post a public
// `chat` while echoing into the DM pane, so it looked private and was not).
// Returns true if it sent, false if blocked (permissions, no key, too long).
//
// Partners we have already explained the introduction-request cap to, so the
// note appears once per conversation per session rather than on every send.
const knockNoticeShown = new Set();
async function sendComposedContent(content) {
  if (!content) return false;
  // Where it goes is settled here, before anything is waited for: whatever is opened meanwhile, it goes
  // where it was written, or nowhere (BUG-749), and it is drawn there alone.
  const group = window.activeP2pGroup, peer = activeDmPartner, peerName = activeDmPartnerName, room = activeChannel;
  // A /claim line never goes to a person or group, whoever asked to send it (finding 6).
  if (takeTypedClaim(content)) return true;
  // An organisation's chat (rung 3g, chat/chat-orgs.js), FAIL CLOSED: its own sealed lines, never the
  // public channel underneath it, and words only (no file's marker: files there are not built yet).
  if (window.activeOrgChat) {
    if (content.startsWith('[[hum:') || typeof window.sendToOrgChat !== 'function') return false;
    return !!(await window.sendToOrgChat(content));
  }
  // A P2P group's messages are posted over the web API, not this socket; a DM written while it is
  // closed waits in the outbox (chat-outbox.js, below).
  const socketOpen = !!ws && ws.readyState === WebSocket.OPEN;
  if (!group && !peer && !socketOpen) return false;
  // Never my recovery phrase (step F, chat-warnings.js): a DM or a post is
  // stopped before anything is built, and the text stays in the composer.
  if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(content)) return false;

  // P2P group view -> the group's encrypted message, FAIL CLOSED: never the
  // public channel underneath it. A typed message reaches the group through
  // chat-groups-p2p.js's composer patch; this is for what the attachment
  // paths send (a file's [[hum:file:v1]] marker, 10k), which used to fall
  // through to the public post below.
  if (group) {
    if (typeof window.sendToActiveP2pGroup !== 'function') return false;
    return !!(await window.sendToActiveP2pGroup(content, group));
  }
  if (!peer && (!ws || ws.readyState !== WebSocket.OPEN)) return false;

  // DM view -> Kyber E2EE, FAIL CLOSED. Never transmit plaintext to the
  // relay and never fall back to a public channel. Mirrors the text-DM path.
  if (peer) {
    // Nothing goes to somebody I blocked: writing to them starts with Unblock (the desktop's build_dm_puts).
    if (typeof isBlockedKey === 'function' && isBlockedKey(peer)) {
      addSystemMessage(i18n.t('chat.safety.blocked_first'));
      return false;
    }
    // Writing to someone who has not befriended you depends on THEIR "who
    // can reach me" setting (step B, 2026-10-09), which is theirs to know:
    // if they take messages from anyone, it is a "knock", capped per day by
    // the relay; if not, the relay refuses it and chat-privacy.js offers a
    // contact request. We say so once per partner, then get out of the way.
    if (typeof isFriend === 'function' && !isFriend(peer)
        && !knockNoticeShown.has(peer)) {
      knockNoticeShown.add(peer);
      addSystemMessage(i18n.t('chat.composer_note.not_friend_yet'));
    }
    const DM_PLAINTEXT_MAX = 2000;
    if (content.length > DM_PLAINTEXT_MAX) {
      addSystemMessage(i18n.t('chat.composer_note.too_long', { count: content.length, limit: DM_PLAINTEXT_MAX }));
      return false;
    }
    // Their Kyber768 key, only from a key card checked here (2026-10-22): when
    // none is pinned yet their card is asked for and waited on; when there is
    // still none, say which of the three it is (chat-key-cards.js).
    let peerKyber = getPeerEcdhPublic(peer);
    if (!peerKyber && typeof hosKeyCards !== 'undefined') peerKyber = await hosKeyCards.ensure(peer);
    if (!peerKyber) {
      if (typeof hosKeyCards !== 'undefined') hosKeyCards.say(peer);
      else addSystemMessage(i18n.t('chat.dm_not_sent_no_checked_key'));
      return false;
    }
    // Sealed-sender v2: the sender's identity travels Dilithium-signed
    // INSIDE the ciphertext. Two deposits — the recipient's copy and our
    // self-copy (so our other devices can fetch sent history). The relay
    // stores neither with a sender.
    const sentTs = Date.now();
    const built = await pqBuildDmPuts(content, peer, sentTs);
    if (!built) {
      addSystemMessage(i18n.t('chat.composer_note.sealing_not_ready'));
      return false;
    }
    // Kept sealed in the outbox with our copy in the local store (chat-outbox.js, 2026-11-30): it
    // goes now when the socket is open, after any written before, or waits ("Waiting to send")
    // and goes when the connection returns. The relay echo of the self-copy dedupes against the
    // stored copy via the inner signature.
    const kept = !!window.hosOutbox && await hosOutbox.keepDm(peer, built);
    if (!kept) {
      // No store to keep it in yet: sent as before (signed in), or not at all.
      if (!socketOpen || !ws._identityAccepted) return false;
      ws.send(JSON.stringify(built.recipientPut));
      ws.send(JSON.stringify(built.selfPut));
    }
    // A DM carries no reply: the reply bar, if one was open, has done its job
    // here and never goes on to a post anywhere else (app.js).
    if (typeof clearReplyTarget === 'function') clearReplyTarget();
    if (activeDmPartner === peer) addDmMessage(myName, content, sentTs, myKey, peer, true);
    if (kept) {
      hosOutbox.flush(null, { pressed: true }); // once signed in, at the relay's pace (chat-outbox.js)
      hosOutbox.showDm(peer, sentTs);
    }
    upsertDmConversation(peer, peerName || (peerData[peer]?.display_name || shortKey(peer)), content, sentTs, false);
    return true;
  }

  // A file's marker holds the key that opens the file: it is never posted in a
  // public channel, even if the view changed while it was on its way (10k).
  if (typeof content === 'string' && content.startsWith('[[hum:file:')) {
    addSystemMessage(i18n.t('upload_keep.not_sent'));
    return false;
  }

  // Channel view -> public Dilithium-signed chat with local echo.
  const timestamp = Date.now();
  const msg = { type: 'chat', from: myKey, from_name: myName, content, timestamp, channel: room };
  const pqSig = await pqSignChatMessage(content, timestamp);
  if (pqSig) msg.pq_signature = pqSig;
  ws.send(JSON.stringify(msg));
  seenTimestamps.add(myKey + ':' + timestamp);
  if (activeChannel === room && roomViewOpen()) addChatMessage(myName, content, timestamp, myKey, false, !!pqSig);
  return true;
}
window.sendComposedContent = sendComposedContent;

// ── Sidebar Tab Navigation ──
// Federated servers cache (fetched from API).
var federatedServers = [];
var federatedServersFetched = false;
// One request at a time, and after a failure a wait before asking again (2026-10-09). A
// failed fetch used to leave federatedServersFetched false, and the redraw it triggered
// fetched again at once, so a 404 or an unreachable server became thousands of requests
// (found by the Block build's test, which looped on it). The wait starts at 30 s and doubles
// to at most 10 minutes; a success resets it.
var federatedFetchInFlight = false;
var federatedRetryAt = 0;
var federatedRetryMs = 30000;

(function initSidebarTabs() {
  const SIDEBAR_TAB_KEY = 'humanity_sidebar_tab';
  const SERVER_ORDER_KEY = 'humanity_server_order';
  const SERVER_COLLAPSE_KEY = 'humanity_server_collapsed';

  // Tab click handler via event delegation, register FIRST before anything that might throw
  document.getElementById('sidebar-tabs').addEventListener('click', function(e) {
    const tab = e.target.closest('.sidebar-tab');
    if (!tab) return;
    const tabName = tab.getAttribute('data-tab');
    if (tabName) switchSidebarTab(tabName, true);
  });

  // Restore saved tab
  const savedTab = localStorage.getItem(SIDEBAR_TAB_KEY) || 'servers';
  try { switchSidebarTab(savedTab, false); } catch(e) { console.warn('Sidebar init error:', e); }

  function switchSidebarTab(tabName, save) {
    // Update tab buttons
    document.querySelectorAll('#sidebar-tabs .sidebar-tab').forEach(btn => {
      btn.classList.toggle('active', btn.getAttribute('data-tab') === tabName);
    });
    // Update tab content panels
    document.querySelectorAll('.sidebar-tab-content').forEach(panel => {
      panel.classList.toggle('active', panel.id === 'tab-' + tabName);
    });
    if (save) localStorage.setItem(SIDEBAR_TAB_KEY, tabName);
    // Render the active tab's content
    if (tabName === 'servers') renderServerList();
    if (tabName === 'dms') renderDmList();
    if (typeof renderPresenceSidebarForActiveContext === 'function') {
      renderPresenceSidebarForActiveContext();
    }
  }
  window.switchSidebarTab = switchSidebarTab;

  function initUnifiedLeftSidebar() {
    const tabs = document.getElementById('sidebar-tabs');
    const tabServers = document.getElementById('tab-servers');
    const tabGroups = document.getElementById('tab-groups');
    const tabDms = document.getElementById('tab-dms');
    const sidebar = document.getElementById('sidebar');
    if (!tabs || !tabServers || !tabGroups || !tabDms || !sidebar) return;

    tabs.style.display = 'none';

    let unified = document.getElementById('sidebar-unified-left');
    if (!unified) {
      unified = document.createElement('div');
      unified.id = 'sidebar-unified-left';
      unified.className = 'sidebar-unified-left';
      tabs.insertAdjacentElement('afterend', unified);
    }

    // Header = a flex row: a [collapse toggle button] + an optional [action
    // icons] span. Buttons are siblings (not nested) so the markup is valid and
    // each gets its own click. Mirrors native draw_*_section header buttons:
    // the words by key with the count (chat.left_panel.dms_section, "DMs ({{count}})"),
    // the triangle before them drawn by sidebar.css (open or collapsed), each
    // button named and hinted by key as the desktop's (2026-12-19, rung 2).
    const T = (k, vars) => (window.i18n ? window.i18n.t(k, vars) : k);
    const mkSection = (id, label, panel, actions) => {
      const wrap = document.createElement('div');
      wrap.className = 'unified-section';
      wrap.dataset.sid = id;
      const head = document.createElement('div');
      head.className = 'unified-header';
      const toggle = document.createElement('button');
      toggle.className = 'uh-toggle';
      toggle.type = 'button';
      toggle.textContent = label;
      toggle.setAttribute('aria-expanded', 'true');
      toggle.setAttribute('data-tip-desc', T('chat.page.section_arrow_hint'));
      toggle.onclick = () => {
        wrap.classList.toggle('collapsed');
        refreshUnifiedLeftHeaderCounts();
      };
      head.appendChild(toggle);
      if (actions && actions.length) {
        const act = document.createElement('span');
        act.className = 'uh-actions';
        for (const a of actions) {
          const b = document.createElement('button');
          b.className = 'uh-act-btn';
          b.type = 'button';
          b.setAttribute('aria-label', a.title);
          b.setAttribute('data-tip-title', a.title);
          b.setAttribute('data-tip-desc', a.hint);
          b.innerHTML = a.icon;
          b.onclick = (e) => { e.stopPropagation(); try { a.onClick(); } catch (err) { console.error(err); } };
          act.appendChild(b);
        }
        head.appendChild(act);
      }
      const body = document.createElement('div');
      body.className = 'unified-body';
      body.appendChild(panel);
      panel.classList.add('force-show');
      wrap.appendChild(head);
      wrap.appendChild(body);
      return wrap;
    };

    // Native-parity section header actions:
    //   DMs    → cog (DM settings: toggle DM notification mute)
    //   Groups → + (create group), → (join by invite)
    //   Servers→ + (add server)
    const dmActions = [
      { title: T('chat.left_panel.dm_settings'), hint: T('chat.left_panel.dm_settings_hint'), icon: UH_ICON_COG, onClick: () => window.openDmSettings && window.openDmSettings() },
    ];
    const groupActions = [
      { title: T('chat.modals.create_group_title'), hint: T('chat.left_panel.create_group_hint'), icon: UH_ICON_PLUS, onClick: () => window.promptCreateGroup && window.promptCreateGroup() },
      { title: T('chat.modals.join_group_title'), hint: T('chat.left_panel.join_group_hint'), icon: UH_ICON_ARROW, onClick: () => window.promptJoinGroup && window.promptJoinGroup() },
    ];
    const serverActions = [
      { title: T('chat.modals.add_server_title'), hint: T('chat.left_panel.add_server_hint'), icon: UH_ICON_PLUS, onClick: () => window.promptAddServer && window.promptAddServer() },
    ];

    // The desktop's order: DMs, Groups, Servers (left_panel.rs draw_left_panel; the Commons sits
    // between Groups and Servers there, and needs two of your servers, which a website is not).
    if (!unified.querySelector('[data-sid="dms"]')) unified.appendChild(mkSection('dms', T('chat.left_panel.dms_section', { count: 0 }), tabDms, dmActions));
    if (!unified.querySelector('[data-sid="groups"]')) unified.appendChild(mkSection('groups', T('chat.left_panel.groups_section', { count: 0 }), tabGroups, groupActions));
    if (!unified.querySelector('[data-sid="servers"]')) unified.appendChild(mkSection('servers', T('chat.left_panel.servers_section', { count: 0 }), tabServers, serverActions));

    // ── Scratchpad: standalone top row (native parity) ──
    // Native (`draw_left_panel`) renders a "# scratchpad" row at the very TOP
    // of the left rail, above DMs/Groups/Servers, for a local-only workspace
    // not attached to any server/group/DM. Web previously nested its
    // `__scratch__` channel INSIDE the Humanity server's channel list (so it
    // vanished when that server collapsed). Promote it to a peer top row here;
    // the in-server copy is removed in renderServerList to avoid duplication.
    let scratchRow = document.getElementById('unified-scratch-row');
    if (!scratchRow) {
      scratchRow = document.createElement('button');
      scratchRow.id = 'unified-scratch-row';
      scratchRow.type = 'button';
      scratchRow.className = 'unified-scratch-row';
      // The desktop's words (left_panel.rs draw_scratchpad_row, by key since rung 2). Its hint is the
      // website's own: here a file in the scratch pad is stored sealed on the server (as app.js
      // SCRATCH_PAD_NOTE says, 10m R10), so the desktop's "never sent to a server" would not be true.
      scratchRow.textContent = i18n.t('chat.left_panel.scratchpad');
      scratchRow.setAttribute('data-tip-desc', i18n.t('chat.scratch_pad.row_hint'));
      scratchRow.onclick = function() {
        if (typeof switchChannel === 'function') switchChannel('__scratch__');
      };
      unified.insertBefore(scratchRow, unified.firstChild);
    }
    // The Notices' row just under it (chat-notify.js mountRow, 2026-12-18): a place in the list, as
    // the desktop's left_panel.rs draws notices.rs draw_row after the scratch pad's.
    if (window.HosChatNotify && window.HosChatNotify.mountRow) window.HosChatNotify.mountRow(scratchRow);
    // Keep the row's active highlight in sync with the current context.
    function refreshScratchActive() {
      const isScratch = !(window.HosChatNotify && window.HosChatNotify.noticesOpen && window.HosChatNotify.noticesOpen())
        && (typeof activeChannel !== 'undefined' && activeChannel === '__scratch__')
        && !(typeof activeDmPartner !== 'undefined' && activeDmPartner)
        && !(typeof activeGroupId !== 'undefined' && activeGroupId);
      scratchRow.classList.toggle('active', !!isScratch);
    }
    window.refreshScratchActive = refreshScratchActive;
    // Wrap switchChannel once so every context change refreshes the highlight
    // (channel-list re-render handles the in-list items; this top row is
    // outside that container, so it needs its own sync hook).
    if (!window.__scratchRowWrapped && typeof switchChannel === 'function') {
      const _origSwitchForScratch = switchChannel;
      switchChannel = function(id) {
        _origSwitchForScratch(id);
        try { refreshScratchActive(); } catch (e) {}
      };
      window.__scratchRowWrapped = true;
    }
    refreshScratchActive();

    function refreshUnifiedLeftHeaderCounts() {
      // As the desktop counts them (left_panel.rs): its servers (this one and each linked one the
      // list shows; the protected setup hides those), its groups, its conversations.
      const fedHidden = typeof protectedHidesRooms === 'function' && protectedHidesRooms();
      const serverCount = 1 + (fedHidden ? 0 : (federatedServers || []).length);
      const groupCount = (window._p2pGroups || []).length;
      const dmCount = (dmConversations || []).length;
      const mapping = {
        servers: { key: 'chat.left_panel.servers_section', count: serverCount },
        groups: { key: 'chat.left_panel.groups_section', count: groupCount },
        dms: { key: 'chat.left_panel.dms_section', count: dmCount },
      };
      unified.querySelectorAll('.unified-section[data-sid]').forEach(sec => {
        const sid = sec.getAttribute('data-sid');
        // Update only the collapse-toggle's label, the action icons live in a
        // sibling .uh-actions span and must not be clobbered. The triangle is the
        // stylesheet's (.collapsed turns it), as the desktop paints its own.
        const head = sec.querySelector('.unified-header .uh-toggle') || sec.querySelector('.unified-header');
        if (!head || !mapping[sid]) return;
        head.textContent = T(mapping[sid].key, { count: mapping[sid].count });
        head.setAttribute('aria-expanded', sec.classList.contains('collapsed') ? 'false' : 'true');
      });
    }
    window.refreshUnifiedLeftHeaderCounts = refreshUnifiedLeftHeaderCounts;

    // In unified mode, always render all sections; external tab switch calls expand relevant section only.
    window.switchSidebarTab = function(tabName, save) {
      if (tabName === 'servers') renderServerList();
      if (tabName === 'dms') renderDmList();
      if (typeof renderGroupsTab === 'function') renderGroupsTab();
      const sec = unified.querySelector(`[data-sid="${tabName}"]`);
      if (sec) sec.classList.remove('collapsed');
      if (typeof renderPresenceSidebarForActiveContext === 'function') renderPresenceSidebarForActiveContext();
      if (typeof refreshUnifiedLeftHeaderCounts === 'function') refreshUnifiedLeftHeaderCounts();
      if (save) localStorage.setItem(SIDEBAR_TAB_KEY, tabName);
    };

    refreshUnifiedLeftHeaderCounts();
  }

  function initPanelResizers() {
    const sidebar = document.getElementById('sidebar');
    const right = document.getElementById('right-sidebar');
    const leftResizer = document.getElementById('left-resizer');
    const rightResizer = document.getElementById('right-resizer');
    const leftLockBtn = document.getElementById('left-lock-btn');
    const rightLockBtn = document.getElementById('right-lock-btn');
    if (!sidebar || !right || !leftResizer || !rightResizer) return;

    const lk = JSON.parse(localStorage.getItem('humanity-panel-locks') || '{"left":false,"right":false}');
    const widths = JSON.parse(localStorage.getItem('humanity-panel-widths') || '{}');
    if (widths.left) sidebar.style.width = `${Math.max(150, Math.min(420, widths.left))}px`;
    if (widths.right) right.style.width = `${Math.max(180, Math.min(460, widths.right))}px`;

    function applyLockUI() {
      if (leftLockBtn) {
        leftLockBtn.textContent = lk.left ? '🔒' : '🔓';
        leftLockBtn.classList.toggle('locked', !!lk.left);
      }
      if (rightLockBtn) {
        rightLockBtn.textContent = lk.right ? '🔒' : '🔓';
        rightLockBtn.classList.toggle('locked', !!lk.right);
      }
    }
    applyLockUI();

    window.togglePanelLock = function(side) {
      if (side !== 'left' && side !== 'right') return;
      lk[side] = !lk[side];
      localStorage.setItem('humanity-panel-locks', JSON.stringify(lk));
      applyLockUI();
    };

    function attachDrag(handle, side) {
      let dragging = false;
      handle.addEventListener('mousedown', (e) => {
        if (lk[side]) return;
        e.preventDefault();
        dragging = true;
      });
      window.addEventListener('mouseup', () => { dragging = false; });
      window.addEventListener('mousemove', (e) => {
        if (!dragging) return;
        if (side === 'left') {
          const w = Math.max(150, Math.min(420, e.clientX));
          sidebar.style.width = `${w}px`;
          widths.left = w;
        } else {
          const w = Math.max(180, Math.min(460, window.innerWidth - e.clientX));
          right.style.width = `${w}px`;
          widths.right = w;
        }
        localStorage.setItem('humanity-panel-widths', JSON.stringify(widths));
      });
    }

    attachDrag(leftResizer, 'left');
    attachDrag(rightResizer, 'right');
  }

  setTimeout(initUnifiedLeftSidebar, 0);
  setTimeout(initPanelResizers, 0);

  // Web-native parity (Track W): the native chat puts streaming/studio on
  // the RIGHT for streamers, not the left. The static markup still has the
  // studio panel inside the left #sidebar; relocate it at runtime to the
  // TOP of the right rail (above the people/friends list), matching the
  // parity design. Runtime move (vs HTML cut-paste) keeps it reversible
  // and preserves every studio control's id/handler, the element just
  // changes parent. Mirrors how initUnifiedLeftSidebar restructures the
  // left rail. See docs/design/web-native-parity.md and docs/design/studio-watch.md ("The first
  // vision (2026-05-20)").
  function relocateStudioToRightRail() {
    const studio = document.getElementById('stream-studio-panel');
    const rightRail = document.getElementById('right-sidebar');
    if (!studio || !rightRail) return;
    // Already moved? (idempotent, init can run more than once.)
    if (studio.parentElement === rightRail) return;
    rightRail.insertBefore(studio, rightRail.firstChild);
  }
  setTimeout(relocateStudioToRightRail, 0);
  window.relocateStudioToRightRail = relocateStudioToRightRail;

  // Web-native parity (Track W): native's left rail starts clean (scratchpad →
  // DMs → Groups → Servers) with NO persistent identity header. Web's
  // #my-identity block sat at the top of the left #sidebar; relocate it at
  // runtime into the header #identity-menu popover (toggled by #account-toggle),
  // keeping every control's id/handler intact, same runtime-move approach as
  // relocateStudioToRightRail. Graceful: if this never runs, the block simply
  // stays in the sidebar. See docs/design/web-native-parity.md (parity step 1).
  function relocateIdentityToMenu() {
    const block = document.getElementById('my-identity');
    const menu = document.getElementById('identity-menu');
    if (!block || !menu) return;
    if (menu.contains(block)) return; // already moved (idempotent)
    block.style.marginBottom = '0'; // shed sidebar spacing inside the popover
    menu.appendChild(block);
  }
  setTimeout(relocateIdentityToMenu, 0);
  window.relocateIdentityToMenu = relocateIdentityToMenu;

  // ── Server List Rendering ──
  function getServerOrder() {
    try {
      const order = JSON.parse(localStorage.getItem(SERVER_ORDER_KEY));
      if (Array.isArray(order)) return order;
    } catch(_) {}
    return null;
  }

  function getCollapsedServers() {
    try {
      const c = JSON.parse(localStorage.getItem(SERVER_COLLAPSE_KEY));
      if (Array.isArray(c)) return new Set(c);
    } catch(_) {}
    return new Set();
  }

  function saveCollapsedServers(set) {
    localStorage.setItem(SERVER_COLLAPSE_KEY, JSON.stringify([...set]));
  }

  // (moved above initSidebarTabs)

  /** Fetch the federated server list once; true when it arrived (see the note at federatedRetryAt). */
  async function fetchFederatedServers() {
    if (federatedFetchInFlight || Date.now() < federatedRetryAt) return false;
    federatedFetchInFlight = true;
    try {
      const resp = await fetch('/api/federation/servers');
      if (resp.ok) {
        federatedServers = await resp.json();
        federatedServersFetched = true;
        federatedRetryMs = 30000;
        return true;
      }
    } catch (e) {
      console.warn('Failed to fetch federated servers:', e);
    } finally {
      federatedFetchInFlight = false;
    }
    federatedRetryAt = Date.now() + federatedRetryMs;
    federatedRetryMs = Math.min(federatedRetryMs * 2, 600000);
    return false;
  }

  function renderServerList() {
    const container = document.getElementById('server-list');
    if (!container) return;

    // Fetch federated servers if not yet loaded.
    if (!federatedServersFetched) {
      // Redraw only when the list actually arrived: redrawing after a failure is what
      // used to start the next request straight away.
      fetchFederatedServers().then((arrived) => { if (arrived) renderServerList(); });
    }

    // Current server (always first, highlighted).
    const collapsed = getCollapsedServers();
    const isCollapsed = collapsed.has('Humanity');
    const myRoleCh = (window.myPeerRole || '').toLowerCase();

    // Every channel renders as a normal row, mirrors native, where
    // #announcements is just a read-only channel, not a separate widget, and
    // #local is a row like the others (2026-11-02, docs/design/chat-channels.md
    // section 5: the name above them folds the list, as on the desktop).
    // Property badges after the name match native's channel status icons
    // (src/gui/pages/chat.rs ~1027): eye = read-only, node-graph = federated,
    // both drawn in muted color.
    // With the protected setup on, only read-only rooms are listed, and one line
    // says the rest are hidden (10h, /shared/protected.js).
    const rooms = (typeof protectedChannelsShown === 'function' && typeof protectedCurrent === 'function')
      ? protectedChannelsShown(channelList, protectedCurrent())
      : { shown: channelList, hidden: 0 };
    const roomsHiddenHtml = rooms.hidden && typeof protectedRoomsHiddenHtml === 'function' ? protectedRoomsHiddenHtml() : '';
    const channelsHtml = HosRoomHeadings.grouped(rooms.shown).map(({ room: ch, heading }) => {
      // The heading this room is the first under (/shared/room-headings.js; the desktop's chat/headings.rs).
      const headingHtml = heading ? `<div class="room-heading">${esc(HosRoomHeadings.words(heading))}</div>` : '';
      const isActive = ch.id === activeChannel && !activeDmPartner && !activeGroupId;
      const title = ch.description ? ` title="${esc(ch.description)}"` : '';
      // The read level's badge first (chat-access.md 6.1, app.js chatLevelBadgeHtml), then eye and node-graph.
      const badges = chatLevelBadgeHtml(ch) + (HosChatAccess.staffOnly(ch) ? CH_BADGE_READONLY() : '') + (ch.federated ? CH_BADGE_FEDERATED() : '');
      // Mic sits LEFT of the # (native order: mic, cog, #name). Clickable -
      // joins/leaves the REAL relay voice room for the channel. "joined" reflects
      // the actual mesh connection (_currentRoomId), not the old dead per-channel
      // toggle. (v0.481: collapsed the two voice systems into one.)
      // Voice is per-channel (v0.493): the room id IS this text channel's id, so
      // match the live roster + join by id (not by name).
      const vc = (window._voiceChannels || []).find(c => String(c.id) === String(ch.id));
      const voiceJoined = String(ch.id) === String(window._currentRoomId);
      // Every room keeps the voice column (BUG-242, as the desktop's room row,
      // src/gui/pages/chat/channel_row.rs): a room without voice has it empty, so a
      // voice mark never pushes one room's name sideways. Only the mic is .ch-mic,
      // which the click handler joins or leaves with; a click on an empty slot opens
      // the room like the rest of the row.
      // No mic on a channel I may not read: its voice room is not mine to join either (2026-12-22). The
      // server's list has the rooms that are (vc); my role says so sooner when it has just changed.
      const micHtml = ch.voice_enabled && (vc || HosChatAccess.mayRead(ch.read_level, chatRankOf(myKey)))
        ? `<span class="ch-voice-slot ch-mic${voiceJoined ? ' joined' : ''}" data-voice-channel="${esc(ch.id)}" title="${esc(voiceJoined ? i18n.t('chat.channel_list.leave_voice') : i18n.t('chat.channel_list.join_voice'))}">${MIC_SVG}</span>`
        : '<span class="ch-voice-slot" aria-hidden="true"></span>';
      const cogHtml = HosRoles.isStaffRole(myRoleCh) ?`<span class="channel-cog" data-cog-type="text" data-cog-id="${esc(ch.id)}" data-cog-name="${esc(ch.name)}">⚙️</span>` : '';
      // Live voice roster under the channel: who is connected to voice here
      // (from the relay's voice_channel_list broadcast). (v0.481)
      const vpHtml = (vc && vc.participants) ? vc.participants.map(p => {
        const isMe = p.public_key === myKey;
        const nm = esc(p.display_name || i18n.t('chat.left_panel.voice_unnamed')) + (isMe ? '  ' + esc(i18n.t('chat.left_panel.voice_you')) : '');
        return `<div class="vr-participant${isMe ? ' vr-self' : ''}" data-participant-key="${esc(p.public_key)}" data-participant-name="${esc(p.display_name || i18n.t('chat.left_panel.voice_unnamed_player'))}">${nm}</div>`;
      }).join('') : '';
      // .srv-chan suppresses the auto "# " ::before so the mic can sit before the
      // hash; the hash is rendered as part of the label instead. .in-voice marks
      // the channel whose voice you are currently connected to.
      // The room's bell (notifications rung 2, chat-notify.js): Mute room and its level, as the
      // desktop's right-click; a right-click on the row opens the same menu.
      const roomBell = window.HosChatNotify ? HosChatNotify.roomBellHtml(ch.id) : '';
      return `${headingHtml}<div class="channel-item srv-chan${isActive ? ' active' : ''}${voiceJoined ? ' in-voice' : ''}"${title} data-channel-id="${esc(ch.id)}">${micHtml}${cogHtml}<span class="ch-label"># ${esc(ch.name)}</span>${badges}${roomBell}</div>${vpHtml}`;
    }).join('');

    // Text channel create button (admin/mod only)
    let createChannelBtn = '';
    if (HosRoles.isStaffRole(myRoleCh)) {
      createChannelBtn = '<div style="padding:var(--space-xs) 0;"><button class="vr-btn" data-action="create-text-channel" style="width:100%;margin-top:var(--space-xs);font-size:0.7rem;">' + esc(i18n.t('chat.channel_list.create')) + '</button></div>';
    }

    // Native parity: there is NO standalone "Voice Channels" section. Voice is
    // surfaced as a mic indicator on each voice-enabled text channel row above
    // (CH_ICON_VOICE), mirroring native's draw_servers_section. The old
    // window._voiceChannels rooms UI was removed here in v0.290.x.

    // Scratch-pad moved to a standalone top row in the unified left sidebar
    // (see initUnifiedLeftSidebar → #unified-scratch-row) to match native,
    // which renders it above DMs/Groups/Servers. No longer nested here.

    let html = `<div class="server-group${isCollapsed ? ' collapsed' : ''}" data-server="Humanity">
      <div class="server-group-header" data-server-toggle="Humanity" data-i18n-tip="chat.server_row_hint" data-tip-desc="${esc(window.i18n ? i18n.t('chat.server_row_hint') : '')}">
        <span class="collapse-arrow" aria-hidden="true"></span>
        <span class="srv-dot srv-dot-up" aria-hidden="true"></span>
        <span class="srv-name">${esc(location.host || 'united-humanity.us')}</span>
        ${window.HosChatNotify ? HosChatNotify.bellHtml() : ''}
      </div>
      <div class="server-group-channels">${channelsHtml}${roomsHiddenHtml}${createChannelBtn}</div>
    </div>`;

    // Federated servers. Each leads to another server's public rooms, so the
    // protected setup hides them with this server's (10h). Each is a server row
    // under this one, as the desktop lists every server you know in one Servers
    // section (left_panel.rs draw_server_row, 2026-12-19 rung 2): the triangle's
    // place left blank (its rooms are on its own website), the link dot green
    // while it answers, its name; its trust tier and state in its title.
    const fedHidden = typeof protectedHidesRooms === 'function' && protectedHidesRooms();
    if (federatedServers.length > 0 && !fedHidden) {
      const linkedHint = window.i18n ? i18n.t('chat.linked_server_hint') : '';
      for (const s of federatedServers) {
        const fedLive = (window._federationStatus || {})[s.server_id];
        const up = !!(fedLive && fedLive.connected) || s.status === 'online';
        html += `<div class="server-group collapsed" data-server="${esc(s.name)}">
          <div class="server-group-header" data-federated-url="${esc(s.url)}" title="${esc(i18n.t('chat.server_list.tier', { tier: s.trust_tier, status: linkStatusWord(s.status) }))}\n${esc(s.url)}" data-tip-desc="${esc(linkedHint)}">
            <span class="collapse-arrow collapse-blank" aria-hidden="true"></span>
            <span class="srv-dot${up ? ' srv-dot-up' : ''}" aria-hidden="true"></span>
            <span class="srv-name">${esc(s.name)}</span>
          </div>
        </div>`;
      }
    }

    // Add Server button (only show for admins).
    // Adding a server is the Servers heading's +, as on the desktop (initUnifiedLeftSidebar
    // serverActions); the list holds no second button for it (2026-12-19, rung 2).
    container.innerHTML = html;
    if (window.hosEmoji) hosEmoji.parse(container);
    if (typeof renderUnreadDots === 'function') renderUnreadDots();
    if (typeof window.refreshUnifiedLeftHeaderCounts === 'function') window.refreshUnifiedLeftHeaderCounts();
  }
  window.renderServerList = renderServerList;

  // Federation Phase 2: track live connection status.
  window._federationStatus = {};
  window.updateFederationStatus = function(servers) {
    for (const s of servers) {
      window._federationStatus[s.server_id] = s;
    }
    renderServerList();
  };
  window.switchSidebarTab = switchSidebarTab;

  /** A linked server's state as the server sends it, in words; one not known here as it came. */
  function linkStatusWord(status) {
    return status === 'online' ? i18n.t('chat.online') : status === 'offline' ? i18n.t('chat.page.offline') : status;
  }

  // Prompt to add a federated server via /server-add command.
  async function promptAddServer() {
    const url = prompt(i18n.t('chat.server_list.ask_url'));
    if (!url) return;
    const name = prompt(i18n.t('chat.server_list.ask_name')) || '';
    const cmd = name ? `/server-add ${url} ${name}` : `/server-add ${url}`;
    // Never my recovery phrase (step F, chat-warnings.js).
    if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops(cmd, i18n.t('chat.server_list.not_added'))) return;
    // Send the command as a chat message (the server intercepts slash commands).
    if (ws && ws.readyState === WebSocket.OPEN) {
      const msg = { type: 'chat', content: cmd, timestamp: Date.now(), channel: activeChannel || 'global' };
      ws.send(JSON.stringify(msg));
    }
    // Refresh after a delay to pick up the new server.
    setTimeout(() => { federatedServersFetched = false; federatedRetryAt = 0; renderServerList(); }, 3000);
  }
  window.promptAddServer = promptAddServer;

  // Event delegation for server list interactions
  document.getElementById('server-list').addEventListener('click', function(e) {
    // Federated server click, navigate to it.
    const fedHeader = e.target.closest('[data-federated-url]');
    if (fedHeader) {
      const url = fedHeader.getAttribute('data-federated-url');
      // Only a web address opens: a linked server's stored address comes from another server, so
      // a javascript: or data: one must never reach window.open (found 2026-10-12, lane 1F).
      let web = null;
      try { const u = new URL(url); if (u.protocol === 'https:' || u.protocol === 'http:') web = u.href; } catch (_) { web = null; }
      if (web && confirm(i18n.t('chat.server_list.confirm_switch', { server: web }))) {
        window.open(web, '_blank', 'noopener,noreferrer');
      }
      return;
    }
    // Voice roster participant click: open the per-user controls (v0.484).
    // Prefers the dedicated voice modal (chat-voice-modal.js) once loaded, and
    // falls back to the existing per-user context menu.
    const vp = e.target.closest('.vr-participant');
    if (vp) {
      const key = vp.getAttribute('data-participant-key');
      const name = vp.getAttribute('data-participant-name') || i18n.t('chat.left_panel.voice_unnamed_player');
      if (key) {
        if (typeof openVoiceUserModal === 'function') openVoiceUserModal(name, key);
        else if (typeof showUserContextMenu === 'function') showUserContextMenu(e, name, key);
      }
      return;
    }
    // Toggle server collapse
    const toggle = e.target.closest('[data-server-toggle]');
    if (toggle) {
      const serverName = toggle.getAttribute('data-server-toggle');
      const group = toggle.closest('.server-group');
      const collapsed = getCollapsedServers();
      if (group.classList.contains('collapsed')) {
        group.classList.remove('collapsed');
        collapsed.delete(serverName);
      } else {
        group.classList.add('collapsed');
        collapsed.add(serverName);
      }
      saveCollapsedServers(collapsed);
      return;
    }
    // Channel mic: join/leave the REAL relay voice room for this channel (don't
    // switch to it). v0.481: repointed from the dead per-channel toggle
    // (toggleChannelVoice / voice_join, which the relay never handled) to the
    // live mesh join/leave, so clicking the mic actually connects you.
    const micEl = e.target.closest('.ch-mic');
    if (micEl) {
      // data-voice-channel is now the text channel's id (voice is per-channel,
      // v0.493): join/leave that channel's voice directly, no name lookup.
      const vch = micEl.getAttribute('data-voice-channel');
      if (vch && typeof joinVoiceRoom === 'function' && typeof leaveVoiceRoom === 'function') {
        if (String(vch) === String(window._currentRoomId)) leaveVoiceRoom();
        else joinVoiceRoom(vch);
      }
      return;
    }
    // Channel click (skip if clicking the settings cog)
    if (e.target.closest('.channel-cog')) return;
    const chItem = e.target.closest('.channel-item');
    if (chItem) {
      const channelId = chItem.getAttribute('data-channel-id');
      if (channelId) switchChannel(channelId);
      return;
    }
    // Voice channel actions (event delegation, no inline onclick)
    const actionBtn = e.target.closest('[data-action]');
    if (actionBtn) {
      const action = actionBtn.getAttribute('data-action');
      if (action === 'vc-join') {
        const vcId = actionBtn.getAttribute('data-vc-id');
        if (vcId) joinVoiceRoom(vcId);
      } else if (action === 'vc-leave') {
        leaveVoiceRoom();
      } else if (action === 'vc-create') {
        createVoiceRoom();
      } else if (action === 'create-text-channel') {
        const name = prompt(i18n.t('chat.channel_list.ask_name'));
        if (name && name.trim()) {
          if (!ws || ws.readyState !== WebSocket.OPEN) {
            addNotice(i18n.t('chat.channel_list.create_offline'), 'red', 8);
            return;
          }
          const normalized = name.trim().replace(/^#/, '').toLowerCase();
          if (!/^[a-z0-9_-]{1,24}$/.test(normalized)) {
            addSystemMessage(i18n.t('chat.channel_list.name_rule'));
          } else {
            const cmd = '/channel-create ' + normalized;
            if (!beginChannelAdminCmd('create')) return;
            addSystemMessage(i18n.t('chat.channel_list.creating', { name: normalized }));
            // Route admin channel-management commands through #global for consistent server handling.
            sendChatCommand(cmd, 'global').then(ok => { if (!ok) failChannelAdminCmd(i18n.t('chat.channel_list.create_failed')); }).catch(console.error);
          }
        }
      }
      return;
    }
  });
})();

// ── Mobile Sidebar Management ──
function isMobile() {
  return window.innerWidth <= 640;
}

function toggleSidebar(sidebarId) {
  const sidebar = document.getElementById(sidebarId);
  const overlay = document.getElementById('sidebar-overlay');
  const otherSidebar = sidebarId === 'sidebar'
    ? document.getElementById('right-sidebar')
    : document.getElementById('sidebar');

  // Close the other sidebar first.
  otherSidebar.classList.remove('open');

  if (sidebar.classList.contains('open')) {
    sidebar.classList.remove('open');
    overlay.classList.remove('open');
  } else {
    sidebar.classList.add('open');
    if (isMobile()) overlay.classList.add('open');
  }
}

function closeSidebars() {
  document.getElementById('sidebar').classList.remove('open');
  document.getElementById('right-sidebar').classList.remove('open');
  document.getElementById('sidebar-overlay').classList.remove('open');
}

// Close sidebars when tapping the overlay backdrop.
document.getElementById('sidebar-overlay').addEventListener('click', closeSidebars);

// ── Close sidebar on channel select (mobile) ──
// Patch switchChannel to close sidebar on mobile.
const _origSwitchChannel = switchChannel;
switchChannel = function(channelId) {
  // Clear unread for this channel.
  clearUnread(channelId);
  _origSwitchChannel(channelId);
  if (isMobile()) closeSidebars();
};

// ── Unread Indicators ──
// Track unread state and per-channel message counts.
var unreadChannels = new Set();
window.unreadChannelCounts = window.unreadChannelCounts || {};

function markUnread(channelId) {
  if (channelId === activeChannel) return; // Don't mark current channel.
  unreadChannels.add(channelId);
  window.unreadChannelCounts[channelId] = (window.unreadChannelCounts[channelId] || 0) + 1;
  renderUnreadDots();
}

function clearUnread(channelId) {
  unreadChannels.delete(channelId);
  delete window.unreadChannelCounts[channelId];
  renderUnreadDots();
}

function renderUnreadDots() {
  document.querySelectorAll('.channel-item').forEach(el => {
    // Get the channel id from data attribute or the click handler (its text, from safe-markup.js:
    // the attribute itself holds only a token).
    let chId = el.getAttribute('data-channel-id');
    if (!chId) {
      const onclick = (window.hosOn && hosOn.handlerOf(el, 'click')) || '';
      const match = onclick.match(/switchChannel\((['"])([^'"]+)\1\)/);
      if (!match) return;
      chId = match[2];
    }

    // Remove existing dot.
    const existingDot = el.querySelector('.unread-dot');
    if (existingDot) existingDot.remove();
    el.classList.remove('has-unread');

    if (unreadChannels.has(chId)) {
      el.classList.add('has-unread');
      const dot = document.createElement('span');
      dot.className = 'unread-dot';
      el.appendChild(dot);
    }
  });
  // The chat button's dot follows (chat-notify.js renderCounts, 2026-12-18).
  if (window.HosChatNotify && window.HosChatNotify.refreshCounts) window.HosChatNotify.refreshCounts();
}

// Hook into handleMessage to track unread for other channels.
const _origHandleMessage2 = handleMessage;
handleMessage = function(msg) {
  // Intercept chat messages for other channels BEFORE the original handler skips them.
  if (msg.type === 'chat') {
    const msgChannel = msg.channel || 'global';
    if (msgChannel !== activeChannel) {
      markUnread(msgChannel);
    }
  }
  _origHandleMessage2(msg);
};

// ── Improved Context Menu Positioning ──
// Patch showUserContextMenu to prevent overflow on mobile.
const _origShowCtxMenu = showUserContextMenu;
showUserContextMenu = function(e, name, publicKey, message) {
  _origShowCtxMenu(e, name, publicKey, message);
  // Reposition if overflowing.
  const menu = document.getElementById('user-context-menu');
  const rect = menu.getBoundingClientRect();
  const vw = window.innerWidth;
  const vh = window.innerHeight;

  if (rect.right > vw) {
    menu.style.left = Math.max(4, vw - rect.width - 8) + 'px';
  }
  if (rect.bottom > vh) {
    menu.style.top = Math.max(4, vh - rect.height - 8) + 'px';
  }
  if (rect.left < 0) {
    menu.style.left = '4px';
  }
  if (rect.top < 0) {
    menu.style.top = '4px';
  }
};

// ── Mobile: Tap message to show/hide action buttons ──
if ('ontouchstart' in window || navigator.maxTouchPoints > 0) {
  document.getElementById('messages').addEventListener('click', function(e) {
    const msgEl = e.target.closest('.message:not(.system)');
    if (!msgEl) return;
    // Don't interfere with button clicks, links, quotes, images.
    if (e.target.closest('button, a, .quote-block, .img-placeholder, .img-loaded, .reaction-badge')) return;
    // A mouse on a touch-screen laptop has the Þ and the right-click menu; only a finger or a
    // pen brings up the touch bar (a click event says which made it where the browser knows).
    if (e.pointerType === 'mouse') return;

    // Toggle mobile-selected on this message, deselect others.
    const wasSelected = msgEl.classList.contains('mobile-selected');
    document.querySelectorAll('.message.mobile-selected').forEach(m => m.classList.remove('mobile-selected'));
    if (!wasSelected) {
      msgEl.classList.add('mobile-selected');
    }
  });
}

// ── Improved Timestamp: "Yesterday" format ──
// Override formatTime to show "Yesterday HH:MM" for yesterday's messages.
formatTime = function(ts) {
  const d = new Date(ts);
  const now = new Date();
  const time = d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });

  // Same day.
  if (d.toDateString() === now.toDateString()) {
    return time;
  }

  // Yesterday.
  const yesterday = new Date(now);
  yesterday.setDate(yesterday.getDate() - 1);
  if (d.toDateString() === yesterday.toDateString()) {
    return i18n.t('chat.yesterday_at', { time });
  }

  // Same year.
  if (d.getFullYear() === now.getFullYear()) {
    return d.toLocaleDateString([], { month: 'short', day: 'numeric' }) + ' ' + time;
  }

  // Different year.
  return d.toLocaleDateString([], { month: 'short', day: 'numeric', year: 'numeric' }) + ' ' + time;
};

// (The emoji strip that opened above a message's right edge, and its phone
// version here, were replaced on 2026-10-22 by the expanded timestamp pill,
// view/pillPopup.js, native's pill_expand. It opens under the pill on a phone.)

/* ── Command Palette ──
 *
 * Categories + items live in /data/commands.json (loaded at startup into
 * CMD_PALETTE_DATA). Items with action_id dispatch through CMD_PALETTE_ACTIONS.
 * Items with nav_url navigate the page. Categories with requires_role are
 * gated to mod/admin.
 */
let CMD_PALETTE_DATA = { categories: [] };
const CMD_PALETTE_ACTIONS = {
  sendFriendCodeRequest: function() { sendFriendCodeRequest(); },
  toggleSearch:          function() { toggleSearch(); },
  openServerStats:       function() { window.open('/info', '_blank'); },
  openGameAdmin:         function() { if (typeof openGameAdminModal === 'function') openGameAdminModal(); },
  openFleetLedger:       function() { if (typeof openFleetLedger === 'function') openFleetLedger(); },
  // Where you live on this server's ship, and choosing a home there (chat-home.js, ship homes 6).
  openWhereYouLive:      function() { if (typeof openWhereYouLive === 'function') openWhereYouLive(); },
  // The Reports view (chat-reports.js, step D). The Moderation section's View
  // Reports item sends /reports, which opens it too (sendMessage above).
  openReports:           function() { if (typeof openReportsView === 'function') openReportsView(); },
  // Claim ownership (chat-owner.js): the claim code from the server's own log, while it has no owner.
  openOwnerClaim:        function() { if (typeof window.openOwnerClaim === 'function') window.openOwnerClaim(); },
};
let cmdPaletteEnglish = null;
fetch('/data/commands.json', { cache: 'no-cache' })
  .then(function(r) { return r.ok ? r.json() : null; })
  .then(function(j) { if (j && Array.isArray(j.categories)) { cmdPaletteEnglish = j; return cmdPaletteInLanguage(); } })
  .catch(function() { /* silent, palette will be empty on first open */ });

/** The palette's words in the person's language (data/i18n/<code>/commands.json, laid over the
 *  English): read once the file is here, and again when another language is chosen. */
function cmdPaletteInLanguage() {
  if (!cmdPaletteEnglish) return Promise.resolve();
  return i18n.texts('commands.json', JSON.parse(JSON.stringify(cmdPaletteEnglish)))
    .then(function(j) { CMD_PALETTE_DATA = j; });
}
if (typeof window.addEventListener === 'function') window.addEventListener('languagechange', cmdPaletteInLanguage);

function getCmdPaletteItems() {
const myRole = (typeof peerData !== 'undefined' && typeof myKey !== 'undefined' && peerData[myKey] && peerData[myKey].role) ? peerData[myKey].role : '';
const isMod = HosRoles.isStaffRole(myRole);
const isAdmin = HosRoles.isAdminRole(myRole);

return CMD_PALETTE_DATA.categories
  .filter(function(cat) {
    if (!cat.requires_role) return true;
    if (cat.requires_role === 'mod') return isMod;
    if (cat.requires_role === 'admin') return isAdmin;
    return false;
  })
  .map(function(cat) {
    return {
      name: cat.name,
      items: cat.items.map(function(item) {
        // Hydrate action_id / nav_url into runtime action callbacks.
        var hydrated = Object.assign({}, item);
        if (item.action_id && CMD_PALETTE_ACTIONS[item.action_id]) {
          hydrated.action = CMD_PALETTE_ACTIONS[item.action_id];
        } else if (item.nav_url) {
          var url = item.nav_url;
          hydrated.action = function() { location.href = url; };
        }
        return hydrated;
      }),
    };
  });
}

function renderCmdPalette() {
const el = document.getElementById('cmd-palette');
const cats = getCmdPaletteItems();
let html = '';
cats.forEach(function(cat) {
  html += '<div class="cp-category">' + esc(cat.name) + '</div>';
  cat.items.forEach(function(item, i) {
    html += '<div class="cp-item" data-cat="' + esc(cat.name) + '" data-idx="' + i + '">' +
      '<span class="cp-icon">' + item.icon + '</span>' +
      '<span class="cp-label">' + esc(item.label) + '</span>' +
      '<span class="cp-desc">' + esc(item.desc) + '</span></div>';
  });
});
el.innerHTML = html;

el.querySelectorAll('.cp-item').forEach(function(row) {
  row.addEventListener('click', function() {
    const catName = row.dataset.cat;
    const idx = parseInt(row.dataset.idx);
    const cat = cats.find(function(c) { return c.name === catName; });
    if (!cat) return;
    const item = cat.items[idx];
    if (!item) return;
    closeCmdPalette();
    if (item.action) { item.action(); return; }
    const input = document.getElementById('msg-input');
    if (item.prefill) {
      input.value = item.cmd;
      input.focus();
      input.setSelectionRange(item.cmd.length, item.cmd.length);
    } else {
      input.value = item.cmd;
      sendMessage();
    }
  });
});
}

function toggleCmdPalette() {
const overlay = document.getElementById('cmd-palette-overlay');
if (overlay.classList.contains('open')) {
  closeCmdPalette();
} else {
  renderCmdPalette();
  // Position palette above input area
  const btn = document.getElementById('cmd-palette-btn');
  const palette = document.getElementById('cmd-palette');
  const inputArea = document.getElementById('input-area');
  const rect = inputArea.getBoundingClientRect();
  palette.style.bottom = (window.innerHeight - rect.top + 4) + 'px';
  palette.style.left = Math.max(4, rect.left) + 'px';
  overlay.classList.add('open');
}
}

function closeCmdPalette() {
document.getElementById('cmd-palette-overlay').classList.remove('open');
}

// Escape to close command palette
document.addEventListener('keydown', function(e) {
if (e.key === 'Escape') {
  const overlay = document.getElementById('cmd-palette-overlay');
  if (overlay && overlay.classList.contains('open')) { closeCmdPalette(); e.stopPropagation(); }
}
}, true);

/* ── User Status ── */
window.setMyStatus = function(status) {
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: 'set_status', status, text: '' }));
    document.querySelectorAll('.status-option').forEach(el => {
      el.classList.toggle('active', el.dataset.status === status);
    });
  }
};

window.clearMyStatus = function() {
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: 'set_status', status: 'online', text: '' }));
    document.querySelectorAll('.status-option').forEach(el => el.classList.remove('active'));
  }
};

/* ── Message Search ── */
(function() {
let searchTimer = null;
let lastSearchTime = 0;

// Searched in this browser as you type (chat-local-search.js, C12, 2026-12-08); a room's server is
// asked only in a room and only on Enter or "Search on the server" (doSearch), never as you type.
const localSearch = () => window.hosLocalSearch || null;
const asksServer = () => !!localSearch() && localSearch().scope() === 'server' && localSearch().inRoom();

window.toggleSearch = function() {
  const bar = document.getElementById('search-bar');
  bar.classList.toggle('open');
  if (bar.classList.contains('open')) {
    if (localSearch()) localSearch().opened();
    document.getElementById('search-input').focus();
  } else {
    closeSearch();
  }
};

window.closeSearch = function() {
  const bar = document.getElementById('search-bar');
  bar.classList.remove('open');
  document.getElementById('search-input').value = '';
  document.getElementById('search-from').value = '';
  document.getElementById('search-results').innerHTML = '';
  document.getElementById('search-results').classList.remove('open');
  document.getElementById('search-count').textContent = '';
  if (localSearch()) localSearch().closed();
};

/** A room's search, asked of its server: only when that is chosen, in a room (asksServer). */
async function doSearch() {
  if (!asksServer()) return;
  const query = document.getElementById('search-input').value.trim();
  const fromUser = document.getElementById('search-from').value.trim();
  if (query.length < 2) {
    document.getElementById('search-results').innerHTML = '';
    document.getElementById('search-results').classList.remove('open');
    document.getElementById('search-count').textContent = '';
    return;
  }
  // Rate limit client-side
  const now = Date.now();
  if (now - lastSearchTime < 2000) return;
  lastSearchTime = now;

  const msg = { type: 'search', query: query };
  if (typeof currentChannel !== 'undefined' && currentChannel) {
    // Don't filter by channel, search all. User can filter from dropdown later.
  }
  if (fromUser) msg.from = fromUser;
  // Never my recovery phrase (step F, chat-warnings.js): a search goes to the server too.
  if (typeof recoveryPhraseGuardStops === 'function' && await recoveryPhraseGuardStops([query, fromUser], i18n.t('chat.search_results.not_searched'))) return;
  if (typeof ws !== 'undefined' && ws && ws.readyState === 1) {
    ws.send(JSON.stringify(msg));
  }
}

document.getElementById('search-input').addEventListener('input', function() {
  clearTimeout(searchTimer);
  if (localSearch() && !asksServer()) searchTimer = setTimeout(() => localSearch().search(true), 120);
});
document.getElementById('search-input').addEventListener('keydown', function(e) {
  if (e.key === 'Escape') closeSearch();
  if (e.key === 'Enter') { clearTimeout(searchTimer); if (asksServer()) doSearch(); else if (localSearch()) localSearch().search(true); }
});
['search-scope', 'search-accents'].forEach(function(id) {
  const box = document.getElementById(id);
  if (box) box.addEventListener('change', function() { if (localSearch()) { localSearch().showScope(); localSearch().search(true); } });
});
const askButton = document.getElementById('search-ask-server');
if (askButton) askButton.addEventListener('click', function() { lastSearchTime = 0; doSearch(); });

function renderSearchResults(data) {
  const container = document.getElementById('search-results');
  const countEl = document.getElementById('search-count');
  if (!data.results || data.results.length === 0) {
    container.innerHTML = '<div style="padding:12px;color:var(--text-muted);text-align:center;">' + esc(i18n.t('chat.search_results.none')) + '</div>';
    container.classList.add('open');
    countEl.textContent = i18n.tn('chat.search_results.count', 0);
    return;
  }
  countEl.textContent = i18n.tn('chat.search_results.count', data.total);
  const query = data.query.toLowerCase();
  container.innerHTML = data.results.map(r => {
    const time = new Date(r.timestamp).toLocaleString();
    // Highlight match in content
    const escaped = r.content.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;');
    const highlighted = escaped.replace(new RegExp('(' + query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + ')', 'gi'), '<mark>$1</mark>');
    // Truncate content preview
    const preview = highlighted.length > 300 ? highlighted.substring(0, 300) + '…' : highlighted;
    return '<div class="search-result" data-channel="' + esc(r.channel || '') + '" data-timestamp="' + esc(r.timestamp) + '">' +
      '<div class="sr-meta"><span class="sr-author"' + HosPersonColor.style(HosPersonColor.hueOfKey(r.from)) + '>' + esc(r.from_name || i18n.t('chat.message.author_unknown')) + '</span>' +
      '<span class="sr-channel">#' + esc(r.channel || '?') + '</span>' +
      '<span class="sr-time">' + time + '</span></div>' +
      '<div class="sr-body">' + preview + '</div></div>';
  }).join('');
  container.classList.add('open');

  // Click handler for results
  container.querySelectorAll('.search-result').forEach(el => {
    el.addEventListener('click', function() {
      const ch = this.dataset.channel;
      const ts = parseInt(this.dataset.timestamp);
      if (ch && ch !== 'DM' && typeof switchChannel === 'function') {
        switchChannel(ch);
      }
      closeSearch();
      // Try to scroll to message near that timestamp
      setTimeout(() => {
        const msgs = document.querySelectorAll('.message');
        let closest = null, closestDiff = Infinity;
        msgs.forEach(m => {
          const mts = parseInt(m.dataset.timestamp || '0');
          const diff = Math.abs(mts - ts);
          if (diff < closestDiff) { closestDiff = diff; closest = m; }
        });
        if (closest) closest.scrollIntoView({ behavior: 'smooth', block: 'center' });
      }, 500);
    });
  });
}

// Monkey-patch handleMessage for search_results
const _origHandleMessageSearch = handleMessage;
handleMessage = function(msg) {
  if (msg.type === 'search_results') {
    renderSearchResults(msg);
  } else {
    _origHandleMessageSearch(msg);
  }
};
})();

// ── Sidebar initial render ──
// Populate the unified right sidebar sections (Friends/Groups/Servers) immediately on load
// so the colored boxes are visible even before any WebSocket data arrives.
setTimeout(function() {
  if (typeof renderUnifiedRightSidebar === 'function') {
    renderUnifiedRightSidebar();
  }
  // Also ensure server channel list section is populated if channelList was already received.
  if (typeof renderServerList === 'function') renderServerList();
}, 250);
