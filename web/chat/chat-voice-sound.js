// How a call sounds on this device (Settings > Sound, kept as `humanity_settings`): how loud everything is, which speaker or
// headphones play it, and how loud others hear you. Until 2027-01-01 a call read none of the three, and the Volume of a voice
// room turned a sound nobody heard (docs/BUGS.md, "a speaker and a loudness that no call used").
//   HosCallSound.loud()          what everybody's voice is multiplied by: the dial for everything times the room's own Volume
//   HosCallSound.hear(element)   an audio element that plays somebody by itself: its loudness and its speaker, kept in step
//   HosCallSound.room(share)     the room's own Volume, 0 to 1, until the page is left
//   HosCallSound.playOn(what)    plays an audio element or an AudioContext on the speaker chosen
//   HosCallSound.way(ctx)        where a voice is sent to be heard: the speakers, or the speaker chosen where the browser
//                                cannot move a whole AudioContext to it (Firefox)
//   HosCallSound.mic(asked)      opens the microphone, as loud as chosen; a stream like getUserMedia's
//   HosCallSound.changed(fn)     calls fn when the loudness changes, in this tab or in Settings in another

(function () {
  'use strict';

  var room = 1, told = [], heard = [], mic = null, away = null;

  function kept() { return window.hosSettings ? window.hosSettings.load() : {}; }
  /** A share kept as a percentage, 1 where nothing sensible is kept: a voice is never lost to a broken setting. */
  function share(percent, most) {
    var n = percent === '' || percent === null ? NaN : Number(percent);
    return Number.isFinite(n) ? Math.min(most, Math.max(0, n / 100)) : 1;
  }
  function everything() { return share(kept()['speaker-vol'], 1); }
  function loud() { return everything() * room; }
  function gain() { return share(kept()['mic-gain'], 2); }
  function speaker() { return String(kept()['speaker-device'] || ''); }

  function playOn(what) {
    if (!what || typeof what.setSinkId !== 'function') return;
    var id = speaker();
    if ((what.sinkId || '') === id) return;
    // A speaker that was unplugged: the sound stays on the one in use.
    Promise.resolve(what.setSinkId(id)).catch(function () {});
  }

  function hear(element) {
    if (!heard.includes(element)) heard.push(element);
    element.volume = everything();
    playOn(element);
  }

  function way(ctx) {
    if (typeof ctx.setSinkId === 'function') { playOn(ctx); return ctx.destination; }
    if (!speaker() || typeof HTMLMediaElement.prototype.setSinkId !== 'function') return ctx.destination;
    if (!away) {
      away = { to: ctx.createMediaStreamDestination(), heard: new Audio() };
      away.heard.srcObject = away.to.stream;
    }
    playOn(away.heard);
    away.heard.play().catch(function () {});
    return away.to;
  }

  /** The context the voices are played through, one for the page (chat-voice-modal.js uses it too). */
  function context() {
    return window._voiceAudioCtx || (window._voiceAudioCtx = new (window.AudioContext || window.webkitAudioContext)());
  }

  async function open(asked) {
    var raw = await navigator.mediaDevices.getUserMedia({ audio: asked, video: false });
    if (gain() === 1) return raw;
    try {
      var ctx = context();
      // A browser that keeps the sound waiting for a press would send silence: then the microphone as it is.
      await Promise.race([ctx.resume(), new Promise(function (r) { setTimeout(r, 400); })]);
      if (ctx.state !== 'running') return raw;
      var from = ctx.createMediaStreamSource(raw), turned = ctx.createGain(), to = ctx.createMediaStreamDestination();
      turned.gain.value = gain();
      from.connect(turned);
      turned.connect(to);
      var track = to.stream.getAudioTracks()[0], stop = track.stop.bind(track);
      track.stop = function () {
        stop();
        raw.getTracks().forEach(function (t) { t.stop(); });
        from.disconnect();
        turned.disconnect();
        if (mic === turned) mic = null;
      };
      mic = turned;
      return to.stream;
    } catch (e) {
      console.warn('The microphone is sent as it is:', e);
      return raw;
    }
  }

  function again() {
    if (mic) mic.gain.value = gain();
    playOn(window._voiceAudioCtx);
    if (away) playOn(away.heard);
    heard = heard.filter(function (e) { return e.isConnected; });
    heard.forEach(hear);
    told.forEach(function (fn) { fn(); });
  }
  window.addEventListener('storage', function (e) {
    if (e.key === null || e.key === (window.HOS_STORAGE_KEY || 'humanity_settings')) again();
  });

  window.HosCallSound = {
    loud: loud,
    hear: hear,
    playOn: playOn,
    way: way,
    context: context,
    mic: open,
    room: function (now) { room = Math.min(1, Math.max(0, Number(now) || 0)); again(); },
    changed: function (fn) { told.push(fn); },
  };
})();
