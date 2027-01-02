// Per-user voice control modal (v0.484). Opened by clicking a person in a voice
// channel roster. Three role-tiered sections:
//   STANDARD (red, anyone, local only): per-user Volume 0 to 200 percent, local
//     Mute, Squelch (noise gate), plus View Profile, Direct Message, Follow,
//     Block, Report.
//   MOD (green, mod and admin, affects the user for everyone): Text mute, Kick
//     from server. (Server voice-mute and Disconnect-from-voice arrive with the
//     relay handlers; shown disabled until then.)
//   ADMIN (blue, admin and owner, heavy or permanent): Ban, Unban, Game ban, Verify,
//     Promote to Mod, Demote, and Erase their data (10i; not on an admin's or the
//     owner's row).
//
// The audio controls drive a per-peer Web Audio gain graph set up at the voice
// mesh ontrack site (chat-voice-rooms.js calls window.setupPeerAudio). The
// moderation and admin actions reuse the existing per-user functions (they act
// on chat-ui.js's menu target, which withTarget sets before calling through
// window.setCtxMenuTarget). CSP-safe: all DOM is
// built with createElement and addEventListener, no inline handlers. No em dashes.

(function () {
  'use strict';

  // ---- Per-peer audio graph (called from chat-voice-rooms.js ontrack) ----

  function peerPrefKey(key) { return 'humanity-vc-peer-' + key; }

  function loadPeerPrefs(key) {
    var d = { volume: 100, muted: false, squelch: false, squelchThreshold: 12 };
    try {
      var raw = localStorage.getItem(peerPrefKey(key));
      if (raw) { var p = JSON.parse(raw); Object.assign(d, p); }
    } catch (e) { /* defaults */ }
    return d;
  }
  function savePeerPrefs(key) {
    var pa = (window._peerAudio || {})[key];
    if (!pa) return;
    try {
      localStorage.setItem(peerPrefKey(key), JSON.stringify({
        volume: pa.volume, muted: pa.muted, squelch: pa.squelch, squelchThreshold: pa.squelchThreshold,
      }));
    } catch (e) { /* storage full or disabled */ }
  }

  // Build (or rebuild) the gain graph for a peer and apply its saved prefs.
  window.setupPeerAudio = function (peerKey, audioEl, stream) {
    window._peerAudio = window._peerAudio || {};
    var prefs = loadPeerPrefs(peerKey);
    var entry = { audioEl: audioEl, gain: null, analyser: null, gated: false,
                  volume: prefs.volume, muted: prefs.muted,
                  squelch: prefs.squelch, squelchThreshold: prefs.squelchThreshold };
    try {
      var ctx = HosCallSound.context();
      if (ctx.state === 'suspended') { ctx.resume().catch(function () {}); }
      var src = ctx.createMediaStreamSource(stream);
      var gain = ctx.createGain();
      var analyser = ctx.createAnalyser();
      analyser.fftSize = 256;
      src.connect(gain);
      src.connect(analyser); // tap for squelch level, does not affect output
      gain.connect(HosCallSound.way(ctx));
      entry.gain = gain;
      entry.analyser = analyser;
      // Play through the gain graph and mute the element so we do not double
      // play, BUT only while the AudioContext is actually running. If the
      // browser keeps it suspended (autoplay policy), leave the element audible
      // so voice is never lost, and re-mute once a user gesture resumes it.
      var syncMuteToCtx = function () {
        var running = ctx.state === 'running';
        audioEl.muted = running; // element silent only when the gain graph is live
        if (!running) {
          ctx.resume().catch(function () {});
        }
      };
      syncMuteToCtx();
      setTimeout(syncMuteToCtx, 600);
      if (!window._voiceCtxGestureHooked) {
        window._voiceCtxGestureHooked = true;
        var resumeAll = function () {
          if (window._voiceAudioCtx) window._voiceAudioCtx.resume().catch(function () {});
          var all = window._peerAudio || {};
          Object.keys(all).forEach(function (k) {
            var p = all[k];
            if (p.gain && window._voiceAudioCtx && window._voiceAudioCtx.state === 'running' && p.audioEl) {
              p.audioEl.muted = true;
            }
          });
        };
        document.addEventListener('click', resumeAll);
        document.addEventListener('touchstart', resumeAll);
      }
    } catch (e) {
      console.warn('Per-peer gain graph unavailable, using element volume', e);
      // Fallback: element only (caps at 100 percent, no squelch).
    }
    window._peerAudio[peerKey] = entry;
    HosCallSound.playOn(audioEl);
    applyPeerGain(peerKey);
    ensureSquelchPoll();
  };

  window.teardownAllPeerAudio = function () {
    var all = window._peerAudio || {};
    Object.keys(all).forEach(function (k) {
      var pa = all[k];
      try { if (pa.gain) pa.gain.disconnect(); } catch (e) {}
      try { if (pa.analyser) pa.analyser.disconnect(); } catch (e) {}
    });
    window._peerAudio = {};
  };

  // How loud one person is: their own Volume, times how loud everything is here (chat-voice-sound.js).
  function applyPeerGain(peerKey) {
    var pa = (window._peerAudio || {})[peerKey];
    if (!pa) return;
    var loud = (pa.volume / 100) * HosCallSound.loud();
    var g = pa.muted ? 0 : loud;
    if (pa.squelch && pa.gated) g = 0;
    if (pa.gain) {
      pa.gain.gain.value = g;
    } else if (pa.audioEl) {
      pa.audioEl.muted = pa.muted;
      pa.audioEl.volume = Math.min(1, Math.max(0, loud));
    }
  }
  HosCallSound.changed(function () { Object.keys(window._peerAudio || {}).forEach(applyPeerGain); });

  // One shared poll gates squelched peers below their threshold.
  function ensureSquelchPoll() {
    if (window._squelchPollTimer) return;
    window._squelchPollTimer = setInterval(function () {
      var all = window._peerAudio || {};
      var any = false;
      Object.keys(all).forEach(function (k) {
        var pa = all[k];
        if (!pa.squelch || !pa.analyser) return;
        any = true;
        var buf = new Uint8Array(pa.analyser.frequencyBinCount);
        pa.analyser.getByteFrequencyData(buf);
        var sum = 0;
        for (var i = 0; i < buf.length; i++) sum += buf[i];
        var avg = sum / buf.length;
        var gated = avg < pa.squelchThreshold;
        if (gated !== pa.gated) { pa.gated = gated; applyPeerGain(k); }
      });
      if (!any) { clearInterval(window._squelchPollTimer); window._squelchPollTimer = null; }
    }, 80);
  }

  // ---- The modal ----

  function myRole() {
    var r = (typeof peerData !== 'undefined' && peerData[myKey] && peerData[myKey].role) ||
            window.myPeerRole || '';
    return String(r).toLowerCase();
  }

  // Reused per-user actions act on chat-ui.js's menu target; set it through the
  // setter chat-ui exposes, then call. (Setting window.ctxMenuTarget, as this
  // did until 2026-10-09, never reached chat-ui's `let ctxMenuTarget`, so
  // Block, Unblock, Follow, Direct message and the moderation actions here did
  // nothing.)
  function withTarget(name, key, fn) {
    if (typeof window.setCtxMenuTarget !== 'function') {
      console.warn('voice modal action failed: the user menu (chat-ui.js) is not loaded');
      return;
    }
    window.setCtxMenuTarget(name, key);
    try { fn(); } catch (e) { console.warn('voice modal action failed', e); }
  }

  function row(parent, label, tier, onClick, opts) {
    opts = opts || {};
    var b = document.createElement('button');
    b.className = 'vmodal-action vmodal-' + tier + (opts.danger ? ' vmodal-danger' : '');
    b.textContent = label;
    if (opts.disabled) {
      b.disabled = true;
      if (opts.title) b.title = opts.title;
    } else {
      b.addEventListener('click', onClick);
    }
    parent.appendChild(b);
    return b;
  }

  /** This window's own words (chat.voice_person in data/i18n/en.json). */
  function T(key) { return i18n.t('chat.voice_person.' + key); }

  function section(parent, title, tierClass) {
    var s = document.createElement('div');
    s.className = 'vmodal-section ' + tierClass;
    var h = document.createElement('h3');
    h.textContent = title;
    s.appendChild(h);
    parent.appendChild(s);
    return s;
  }

  window.openVoiceUserModal = function (name, key) {
    if (!key) return;
    var existing = document.getElementById('voiceuser-overlay');
    if (existing) existing.remove();

    var overlay = document.createElement('div');
    overlay.id = 'voiceuser-overlay';
    overlay.className = 'profile-modal-overlay open';

    var modal = document.createElement('div');
    modal.className = 'profile-modal vmodal';
    overlay.appendChild(modal);

    var close = document.createElement('button');
    close.className = 'close-btn';
    close.setAttribute('aria-label', i18n.t('common.close'));
    close.innerHTML = '&times;';
    close.addEventListener('click', closeVoiceUserModal);
    modal.appendChild(close);

    var h2 = document.createElement('h2');
    h2.textContent = name || T('user');
    modal.appendChild(h2);

    var isMe = key === myKey;
    var role = myRole();
    var amMod = HosRoles.isStaffRole(role);
    var amAdmin = HosRoles.isAdminRole(role);

    // STANDARD (red): local audio + personal actions.
    var std = section(modal, i18n.t('chat_find.you'), 'vmodal-tier-standard');
    if (!isMe) {
      var pa = (window._peerAudio || {})[key] || loadPeerPrefs(key);
      // Volume 0 to 200 percent.
      var vWrap = document.createElement('div');
      vWrap.className = 'vmodal-slider';
      var vLabel = document.createElement('label');
      vLabel.textContent = T('volume');
      var vVal = document.createElement('span');
      vVal.className = 'vmodal-val';
      vVal.textContent = (pa.volume || 100) + '%';
      var slider = document.createElement('input');
      slider.type = 'range'; slider.min = '0'; slider.max = '200'; slider.step = '5';
      slider.value = String(pa.volume != null ? pa.volume : 100);
      slider.addEventListener('input', function () {
        var v = parseInt(slider.value, 10);
        vVal.textContent = v + '%';
        var e = (window._peerAudio || {})[key];
        if (e) { e.volume = v; applyPeerGain(key); savePeerPrefs(key); }
        else { persistOnly(key, { volume: v }); }
      });
      vWrap.appendChild(vLabel); vWrap.appendChild(slider); vWrap.appendChild(vVal);
      std.appendChild(vWrap);
      // Mute (local) toggle.
      toggleRow(std, T('mute'), !!pa.muted, function (on) {
        var e = (window._peerAudio || {})[key];
        if (e) { e.muted = on; applyPeerGain(key); savePeerPrefs(key); }
        else { persistOnly(key, { muted: on }); }
      });
      // Squelch toggle.
      toggleRow(std, T('squelch'), !!pa.squelch, function (on) {
        var e = (window._peerAudio || {})[key];
        if (e) { e.squelch = on; e.gated = false; applyPeerGain(key); savePeerPrefs(key); ensureSquelchPoll(); }
        else { persistOnly(key, { squelch: on }); }
      });
      if (!(window._peerAudio || {})[key]) {
        var note = document.createElement('p');
        note.className = 'vmodal-note';
        note.textContent = T('audio_note');
        std.appendChild(note);
      }
      row(std, T('view_profile'), 'tier-standard', function () { withTarget(name, key, function () { if (typeof requestViewProfile === 'function') requestViewProfile(name, key); else if (typeof viewProfileFromCtx === 'function') viewProfileFromCtx(); }); });
      row(std, T('direct_message'), 'tier-standard', function () { closeVoiceUserModal(); withTarget(name, key, function () { if (typeof dmFromCtx === 'function') dmFromCtx(); else if (typeof openDmConversation === 'function') openDmConversation(key, name); }); });
      // Follow / Unfollow: same wording + state as the right-side user list and
      // the right-click menu (operator: keep terminology consistent).
      var isFollowing = (typeof myFollowing !== 'undefined' && myFollowing.has(key));
      row(std, i18n.t(isFollowing ? 'chat.card.unfollow' : 'chat.follow_web.follow'), 'tier-standard', function () { withTarget(name, key, function () { if (typeof followFromCtx === 'function') followFromCtx(!isFollowing); }); });
      var blocked = (typeof isBlockedKey === 'function' && isBlockedKey(key));
      row(std, i18n.t(blocked ? 'chat.blocking.unblock' : 'chat.block'), 'tier-standard', function () { withTarget(name, key, function () { if (blocked) { if (typeof unblockFromCtx === 'function') unblockFromCtx(); } else { if (typeof blockFromCtx === 'function') blockFromCtx(); } }); }, { danger: !blocked });
      // Report opens the Report dialog by key, as a profile report (chat-reports.js, step D).
      row(std, i18n.t('chat.report'), 'tier-standard', function () { closeVoiceUserModal(); if (typeof openReportDialog === 'function') openReportDialog({ target: key, name: name, context: 'profile' }); }, { danger: true });
    } else {
      var meNote = document.createElement('p');
      meNote.className = 'vmodal-note';
      meNote.textContent = T('this_is_you');
      std.appendChild(meNote);
    }

    // MOD (green): server moderation.
    if (amMod && !isMe) {
      var mod = section(modal, i18n.t('chat.modals.moderation'), 'vmodal-tier-mod');
      row(mod, T('voice_mute'), 'tier-mod', null, { disabled: true, title: T('later') });
      row(mod, T('voice_disconnect'), 'tier-mod', null, { disabled: true, title: T('later') });
      row(mod, T('text_mute'), 'tier-mod', function () { withTarget(name, key, function () { if (typeof ctxCommand === 'function') ctxCommand('/mute'); }); });
      row(mod, T('kick'), 'tier-mod', function () { closeVoiceUserModal(); withTarget(name, key, function () { if (typeof ctxCommand === 'function') ctxCommand('/kick'); }); }, { danger: true });
    }

    // ADMIN (blue): heavy or permanent.
    if (amAdmin && !isMe) {
      var adm = section(modal, i18n.t('chat.modals.admin'), 'vmodal-tier-admin');
      var banNote = document.createElement('p');
      banNote.className = 'vmodal-note';
      banNote.textContent = T('ban_note');
      adm.appendChild(banNote);
      row(adm, T('ban_chat'), 'tier-admin', function () { closeVoiceUserModal(); withTarget(name, key, function () { if (typeof ctxCommand === 'function') ctxCommand('/ban'); }); }, { danger: true });
      row(adm, T('unban_chat'), 'tier-admin', function () { withTarget(name, key, function () { if (typeof ctxCommand === 'function') ctxCommand('/unban'); }); });
      row(adm, T('game_ban'), 'tier-admin', function () { closeVoiceUserModal(); if (typeof sendGameBan === 'function') sendGameBan(key, ''); }, { danger: true });
      row(adm, i18n.t('chat.modals.verify'), 'tier-admin', function () { withTarget(name, key, function () { if (typeof ctxCommand === 'function') ctxCommand('/verify'); }); });
      row(adm, i18n.t('server_settings.page.promote_mod'), 'tier-admin', function () { withTarget(name, key, function () { if (typeof ctxCommand === 'function') ctxCommand('/mod'); }); });
      row(adm, T('demote'), 'tier-admin', function () { withTarget(name, key, function () { if (typeof ctxCommand === 'function') ctxCommand('/unmod'); }); });
      // 10i: erase everything this server stores about them (chat-ui.js opens the confirm).
      // Never on an admin's or the owner's row (/shared/admin-erase.js).
      if (typeof adminEraseOfferedFor === 'function' && adminEraseOfferedFor(key)) {
        row(adm, ADMIN_ERASE_LABEL, 'tier-admin', function () { closeVoiceUserModal(); if (typeof openAdminEraseDialog === 'function') openAdminEraseDialog({ target: key, name: name }); }, { danger: true });
      }
    }

    overlay.addEventListener('click', function (e) { if (e.target === overlay) closeVoiceUserModal(); });
    document.body.appendChild(overlay);
  };

  function persistOnly(key, patch) {
    var cur = loadPeerPrefs(key);
    Object.assign(cur, patch);
    try { localStorage.setItem(peerPrefKey(key), JSON.stringify(cur)); } catch (e) {}
  }

  function toggleRow(parent, label, on, onChange) {
    var wrap = document.createElement('label');
    wrap.className = 'vmodal-toggle';
    var cb = document.createElement('input');
    cb.type = 'checkbox';
    cb.checked = !!on;
    cb.addEventListener('change', function () { onChange(cb.checked); });
    var txt = document.createElement('span');
    txt.textContent = label;
    wrap.appendChild(cb); wrap.appendChild(txt);
    parent.appendChild(wrap);
  }

  function closeVoiceUserModal() {
    var o = document.getElementById('voiceuser-overlay');
    if (o) o.remove();
  }
  window.closeVoiceUserModal = closeVoiceUserModal;
})();
