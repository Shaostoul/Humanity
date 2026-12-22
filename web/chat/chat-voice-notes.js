// ── chat-voice-notes.js ───────────────────────────────────────────────────
// Voice messages in the website chat (2026-12-08, docs/design/voice-messages.md; the village
// pilot's gap C4, docs/design/mobile-pilot.md). The website's twin of the desktop and phone app's
// src/gui/pages/chat/voice_note.rs, with the same rules (data/chat/voice_messages.json, fetched;
// BUILT_IN below until it is in) and the same words (data/i18n/en.json, `voice_note.*`).
//
// - THE VOICE BUTTON (#voice-btn, beside Attach), in a direct message or a group only, where files
//   are sealed. Hold it while you speak and let go to send; slide further than
//   `slide_cancel_points` from where the press began and letting go throws it away (sliding back
//   sends again). A press shorter than `tap_ms`, or Enter or Space on the focused button, records
//   without holding instead, for people who cannot hold: Voice again, or the bar's Send, sends it,
//   and Cancel throws it away. The same on a phone's touch screen (chat-phone.js lays the button
//   in the composer's row: phone.css).
// - THE RECORDER: the browser's own microphone (getUserMedia, with its echo cancelling and noise
//   suppression, one channel) into MediaRecorder as `audio/webm;codecs=opus` at the bitrate of the
//   level chosen in Settings > Files in messages. A browser whose MediaRecorder cannot record that
//   says so (`voice_note.web_cannot_record`) and sends nothing else: never AAC, never a format the
//   desktop app cannot play. The microphone not allowed, or none found, is said in words too.
// - THE RECORDING BAR (#voice-note-bar, over the box you type in): how long of how long, the
//   microphone's level, and what letting go will do; Send and Cancel when it records without
//   holding. After it, one line about the last voice message (too short, too big, waiting for the
//   file before it, sending).
// - SENDING: the WebM recording is rewrapped into Ogg Opus (/shared/ogg-opus.js webmToOgg: the
//   browser's own Opus packets, never re-encoded), checked (shorter than `min_ms`: too short; more
//   than this person's private-file limit with the seal's 16 bytes, or than the rules' cap: too
//   big), then sent exactly as any private file: encrypted on this device with a fresh key
//   (crypto.js pqEncryptFile), uploaded with `encrypted=1`, and its key sent inside the sealed DM
//   or the group's encrypted message as a `[[hum:file:v1]]` marker carrying `"voice":{"ms":N}`
//   (crypto.js pqBuildVoiceMarker; pqBuildDmPuts flags the DM's put `voice_message`, so the relay
//   holds the recipient's own voice-message row). Leaving the conversation or a call starting
//   throws a recording away; reaching the longest sends it and says so.
// - THE PLAYER ROW (drawPlayer, under a voice message, drawn by chat-dms.js hydratePrivateFile):
//   Play or Pause, how far it has played (click or tap along the bar to jump there; the arrow keys
//   on it), its length and who sent it. Nothing is fetched until Play: then it is fetched and
//   opened as any private file (chat-dms.js openPrivateFile: this device's kept copy first), read
//   with the strict reader, and played by an <audio> element when the browser plays Ogg Opus, else
//   decoded with WebCodecs' AudioDecoder and played through WebAudio, else the words saying this
//   browser cannot play it. One plays at a time.
//
// No speech-to-text and nothing that needs a model: the sound only.
//
// Loaded after /shared/ogg-opus.js and before app.js, chat-messages.js, chat-dms.js and
// chat-privacy.js, which call it. A classic script in the browser (HosVoiceNotes lands on window),
// a CommonJS module under Node: scripts/tests/voice-note-web.test.js runs its parts with stand-ins
// (fake timers, a fake MediaRecorder serving a real Chrome recording); private-files-web.test.js
// runs it inside the whole chat.
(function (root) {
  'use strict';

  const DATA_URL = '/data/chat/voice_messages.json';
  /** The rules until /data/chat/voice_messages.json is in (the test holds the two the same). */
  const BUILT_IN = Object.freeze({
    max_seconds: 300,
    max_bytes_per_second: 3400,
    min_ms: 700,
    tap_ms: 350,
    slide_cancel_points: 72,
    default_level: 'smaller',
    levels: Object.freeze([
      Object.freeze({ id: 'smaller', bitrate_bps: 12000, label_key: 'voice_note.level_smaller', hint_key: 'voice_note.level_smaller_hint' }),
      Object.freeze({ id: 'clearer', bitrate_bps: 16000, label_key: 'voice_note.level_clearer', hint_key: 'voice_note.level_clearer_hint' }),
    ]),
  });
  /** What sealing adds to the file the server holds (AES-GCM's tag). */
  const SEAL_BYTES = 16;
  /** What an Ogg page costs a second beyond the packets (src/net/voice_note.rs OGG_BYTES_PER_SECOND). */
  const OGG_BYTES_PER_SECOND = 80;
  /** How much longer than the longest a received voice message may be and still play (PLAY_SLACK_MS). */
  const PLAY_SLACK_MS = 2000;
  /** How long a line about the last voice message stays (one about a file still going stays until it has gone). */
  const LINE_MS = 10000;
  /** How often the bar is drawn again while recording, and a player's bar while playing. */
  const TICK_MS = 100;
  /** After a hold ends, the click the browser sends for the same press is not a new tap. */
  const SWALLOW_CLICK_MS = 600;
  /** Where this browser keeps the chosen level (beside "Pictures on mobile data", chat-data-saving.js). */
  const LEVEL_KEY = 'hos_voice_level';
  /** The one type the website records. */
  const RECORD_TYPE = 'audio/webm;codecs=opus';
  /** The one type every voice message is, asked of the browser before anything is fetched. */
  const PLAY_TYPE = 'audio/ogg; codecs=opus';

  const T = (k, v) => {
    const i = root.i18n;
    const words = i && typeof i.t === 'function' ? i.t(k, v) : k;
    return String(words).replace(/\{\{(\w+)\}\}/g, (_, n) => (v && v[n] != null ? String(v[n]) : ''));
  };

  let nodeOgg = null;
  /** /shared/ogg-opus.js: the page's, or under Node the module beside this one. */
  function ogg() {
    if (root.HosOggOpus) return root.HosOggOpus;
    if (!nodeOgg && typeof require === 'function') nodeOgg = require('../shared/ogg-opus.js');
    return nodeOgg;
  }

  // ── The rules ──

  /** A rules file, checked as the desktop's parse_rules checks it; null when it is not one. */
  function rulesFrom(raw) {
    const r = raw && typeof raw === 'object' ? raw : null;
    if (!r || !Array.isArray(r.levels) || !r.levels.length) return null;
    const whole = (n, lo, hi) => Number.isInteger(n) && n >= lo && n <= hi;
    if (!whole(r.max_seconds, 1, 3600) || !whole(r.max_bytes_per_second, 1, 1e9) || !whole(r.min_ms, 0, 1e9)) return null;
    if (r.min_ms >= r.max_seconds * 1000 || !whole(r.tap_ms, 1, 2000)) return null;
    if (!(typeof r.slide_cancel_points === 'number' && r.slide_cancel_points > 0 && Number.isFinite(r.slide_cancel_points))) return null;
    const seen = new Set();
    for (const l of r.levels) {
      const named = (s) => typeof s === 'string' && s.trim() !== '';
      if (!l || !named(l.id) || !named(l.label_key) || !named(l.hint_key) || seen.has(l.id)) return null;
      if (!whole(l.bitrate_bps, 6000, 32000) || Math.floor(l.bitrate_bps / 8) + OGG_BYTES_PER_SECOND > r.max_bytes_per_second) return null;
      seen.add(l.id);
    }
    if (!seen.has(r.default_level)) return null;
    return r;
  }

  let rules = BUILT_IN;
  /** The rules in force: the data file's once it is in, else the built-in copy. */
  function currentRules() { return rules; }

  /** Ask for /data/chat/voice_messages.json once (the built-in copy stands if it cannot be read). */
  function loadRules(fetchFn) {
    const f = fetchFn || root.fetch;
    if (typeof f !== 'function') return Promise.resolve(rules);
    return Promise.resolve()
      .then(() => f(DATA_URL))
      .then((resp) => (resp && resp.ok ? resp.json() : null))
      .then((json) => { const r = rulesFrom(json); if (r) rules = r; return rules; })
      .catch(() => rules);
  }

  const maxMs = (r) => r.max_seconds * 1000;
  /** The biggest a voice message file may be: the longest at max_bytes_per_second. */
  const maxBytes = (r) => r.max_seconds * r.max_bytes_per_second;
  /** The level named `id`, or the default for an empty or unknown one. */
  function levelOf(r, id) {
    return r.levels.find((l) => l.id === id) || r.levels.find((l) => l.id === r.default_level) || r.levels[0];
  }
  /** About how many kilobytes a minute at this level costs, the pages counted (Level::kb_per_minute). */
  const kbPerMinute = (l) => Math.floor(((Math.floor(l.bitrate_bps / 8) + OGG_BYTES_PER_SECOND) * 60 + 500) / 1000);

  /** The level this browser records at (the rules' default until one is chosen). */
  function readLevelSetting(storage, r) {
    let id = '';
    try { id = storage ? storage.getItem(LEVEL_KEY) || '' : ''; } catch (e) { id = ''; }
    return levelOf(r || rules, id).id;
  }
  function writeLevelSetting(storage, id) {
    try { if (storage) storage.setItem(LEVEL_KEY, String(id)); return true; } catch (e) { return false; }
  }

  // ── Words ──

  /** "1:05": minutes and seconds (the desktop's video_view::clock). */
  function clock(ms) {
    const s = Math.max(0, Math.floor((Number(ms) || 0) / 1000));
    return Math.floor(s / 60) + ':' + String(s % 60).padStart(2, '0');
  }
  /** A size in words, as the desktop's attach_view::size_words says it. */
  function sizeWords(n) {
    n = Math.max(0, Math.floor(Number(n) || 0));
    // The English is for a page (or a test) with no words loaded.
    if (n < 1024) return root.i18n && typeof root.i18n.tn === 'function' ? root.i18n.tn('files.api.size_bytes', n) : n + ' bytes';
    if (n < 1024 * 1024) return Math.floor((n + 512) / 1024) + ' KB';
    return (n / (1024 * 1024)).toFixed(1) + ' MB';
  }

  /** Is a voice message offered in the conversation `where` ('dm:<key>', 'group:<id>', 'scratch', '')? */
  function offeredHere(where) {
    const w = String(where || '');
    return w.startsWith('dm:') || w.startsWith('group:');
  }

  /** Can this browser record the one format both apps play? */
  function canRecord(MR, getUserMedia) {
    try {
      return typeof MR === 'function' && typeof MR.isTypeSupported === 'function' && !!MR.isTypeSupported(RECORD_TYPE) && typeof getUserMedia === 'function';
    } catch (e) {
      return false;
    }
  }

  /** The words for a microphone that could not be opened: what is needed, what is wrong, that typing works. */
  function micErrorWords(e) {
    const name = e && e.name;
    if (name === 'NotAllowedError' || name === 'SecurityError') return T('voice_note.web_mic_denied');
    if (name === 'NotFoundError' || name === 'OverconstrainedError' || name === 'DevicesNotFoundError') return T('voice_note.web_no_mic');
    return T('voice_note.no_mic', { reason: String((e && (e.message || e.name)) || e || '') });
  }

  /**
   * How this browser plays a voice message: 'audio' (an <audio> element plays Ogg Opus), 'webcodecs'
   * (WebCodecs' AudioDecoder decodes Opus, WebAudio plays it), or null (neither: the words say so,
   * and nothing is fetched).
   */
  function playWay(env) {
    try {
      const probe = env.canPlayType ? env.canPlayType(PLAY_TYPE) : '';
      if (probe === 'probably' || probe === 'maybe') return 'audio';
    } catch (e) { /* asked below */ }
    if (typeof env.AudioDecoder === 'function' && typeof env.EncodedAudioChunk === 'function' && typeof env.AudioContext === 'function') return 'webcodecs';
    return null;
  }

  // ── The recorder ──

  /**
   * The Voice button's rules and the recording's life, apart from the page so a test can drive
   * them. `env`: now(), setInterval(fn, ms), clearInterval(id), conversationNow(), callActive(),
   * getUserMedia(constraints), MediaRecorder, AudioContext (optional, for the level), Blob,
   * rules(), level() (the chosen level's id), attachmentLimit(), uploadBusy(),
   * sendVoice(target, oggBytes, ms) (resolves null when sent, else the words why not),
   * notice(words) (a line in the chat for a conversation no longer on screen), render(view).
   * Every field is read when it is used, so a page or a test may change one at any time.
   */
  function createRecorder(env) {
    let active = null;   // the recording being made now
    let finishing = null; // a recording told to stop, its file being finished
    let waiting = null;  // {target, bytes, ms}: finished, waiting for the file before it
    let sending = false; // a voice message's upload is on its way
    let line = null;     // {target, words, warn, sticky, at}
    let swallowUntil = 0;
    let timer = null;

    const R = () => env.rules();

    function view() {
      const here = env.conversationNow();
      const a = active && active.target === here ? active : null;
      return {
        recording: a ? {
          elapsedMs: a.startedAt == null ? 0 : Math.max(0, env.now() - a.startedAt),
          maxMs: maxMs(R()),
          hearing: a.startedAt != null,
          level: a.level || 0,
          mode: a.mode,
          slidAway: a.slidAway,
        } : null,
        line: line && line.target === here ? { words: line.words, warn: line.warn } : null,
      };
    }
    function render() { if (typeof env.render === 'function') env.render(view()); }
    function wake() { if (!timer) timer = env.setInterval(tick, TICK_MS); }
    function rest() {
      if (timer && !active && !finishing && !waiting && !sending && !line) {
        env.clearInterval(timer);
        timer = null;
      }
    }
    function say(target, words, warn) {
      line = { target, words, warn: !!warn, sticky: false, at: env.now() };
      wake();
      render();
    }
    function saySticky(target, words) {
      line = { target, words, warn: false, sticky: true, at: env.now() };
      wake();
      render();
    }

    /** Let go of the microphone and the level meter. */
    function release(a) {
      try { if (a.stream && typeof a.stream.getTracks === 'function') for (const t of a.stream.getTracks()) t.stop(); } catch (e) { /* already stopped */ }
      try { if (a.ctx && typeof a.ctx.close === 'function') a.ctx.close(); } catch (e) { /* already closed */ }
      a.stream = null;
      a.ctx = null;
      a.analyser = null;
    }

    /** The microphone's level, read from the WebAudio analyser when the browser has one. */
    function meter(a) {
      const AC = env.AudioContext;
      if (typeof AC !== 'function' || !a.stream) return;
      try {
        a.ctx = new AC();
        const source = a.ctx.createMediaStreamSource(a.stream);
        a.analyser = a.ctx.createAnalyser();
        a.analyser.fftSize = 1024;
        source.connect(a.analyser);
        a.samples = new Float32Array(a.analyser.fftSize);
      } catch (e) {
        a.analyser = null;
      }
    }
    function readMeter(a) {
      if (!a.analyser) return;
      try {
        a.analyser.getFloatTimeDomainData(a.samples);
        let sum = 0;
        for (let i = 0; i < a.samples.length; i++) sum += a.samples[i] * a.samples[i];
        a.level = Math.min(1, Math.sqrt(sum / a.samples.length) * 4);
      } catch (e) { /* no level: the meter stays */ }
    }

    /** Start recording in the conversation on screen. */
    async function start(mode, origin) {
      const target = env.conversationNow();
      line = null;
      if (!offeredHere(target) || finishing) { render(); return; }
      if (env.callActive()) { say(target, T('voice_note.in_call'), true); return; }
      if (!canRecord(env.MediaRecorder, env.getUserMedia)) { say(target, T('voice_note.web_cannot_record'), true); return; }
      const a = { target, mode, origin, at: env.now(), slidAway: false, chunks: [], startedAt: null, level: 0, rec: null };
      active = a;
      wake();
      render();
      let stream;
      try {
        stream = await env.getUserMedia({ audio: { echoCancellation: true, noiseSuppression: true, channelCount: 1 } });
      } catch (e) {
        if (active === a) active = null;
        if (!a.cancelled) say(target, micErrorWords(e), true);
        else render();
        return;
      }
      a.stream = stream;
      if (active !== a) {
        // Let go (or slid away, or the conversation left) while the microphone was opening.
        release(a);
        if (a.stopped) say(target, T('voice_note.too_short'), false);
        else render();
        return;
      }
      let rec;
      try {
        const MR = env.MediaRecorder;
        rec = new MR(stream, { mimeType: RECORD_TYPE, audioBitsPerSecond: levelOf(R(), env.level()).bitrate_bps });
      } catch (e) {
        active = null;
        release(a);
        say(target, T('voice_note.web_cannot_record'), true);
        return;
      }
      a.rec = rec;
      rec.ondataavailable = (ev) => { if (ev && ev.data && ev.data.size) a.chunks.push(ev.data); };
      meter(a);
      try {
        rec.start();
      } catch (e) {
        active = null;
        release(a);
        say(target, T('voice_note.web_cannot_record'), true);
        return;
      }
      a.startedAt = env.now();
      render();
    }

    /** Stop the recording on screen and send it once its file is made. */
    function stop(reachedMax) {
      const a = active;
      if (!a) return;
      active = null;
      if (!a.rec) {
        // The microphone is still opening: nothing was recorded (said once it opens).
        a.stopped = true;
        render();
        return;
      }
      finishing = { target: a.target };
      a.rec.onstop = () => {
        const BlobCtor = env.Blob || root.Blob;
        const blob = new BlobCtor(a.chunks, { type: RECORD_TYPE });
        a.chunks = [];
        release(a);
        blob.arrayBuffer().then(
          (buf) => { finishing = null; finished(a.target, new Uint8Array(buf), !!reachedMax); },
          () => { finishing = null; say(a.target, T('voice_note.web_cannot_record'), true); },
        );
      };
      try { a.rec.stop(); } catch (e) { a.rec.onstop(); }
      render();
    }

    /** Stop the recording on screen and throw it away: nothing is said, nothing is sent. */
    function discard() {
      const a = active;
      if (!a) return;
      active = null;
      a.cancelled = true;
      if (a.rec) {
        a.rec.ondataavailable = null;
        a.rec.onstop = () => release(a);
        try { a.rec.stop(); } catch (e) { release(a); }
      }
      a.chunks = [];
      render();
    }

    /** A recording finished: too short, too big, waiting for the file before it, or sent. */
    function finished(target, webm, reachedMax) {
      const r = R();
      let out;
      try {
        out = ogg().webmToOgg(webm);
      } catch (e) {
        say(target, T('voice_note.web_cannot_record'), true);
        return;
      }
      if (out.ms < r.min_ms) { say(target, T('voice_note.too_short'), false); return; }
      const limit = Number(env.attachmentLimit()) || 0;
      const size = out.bytes.length;
      if (size + SEAL_BYTES > limit || size > maxBytes(r)) {
        const cap = Math.min(limit, maxBytes(r));
        say(target, T('voice_note.too_large', { size: sizeWords(size), limit: sizeWords(cap) }), true);
        return;
      }
      if (sending || env.uploadBusy()) {
        waiting = { target, bytes: out.bytes, ms: out.ms };
        saySticky(target, T('voice_note.waiting'));
        return;
      }
      sendNow(target, out.bytes, out.ms);
      if (reachedMax) say(target, T('voice_note.max_reached', { max: clock(maxMs(r)) }), false);
    }

    /** Send a finished recording now, into the conversation it was made for and nowhere else. */
    function sendNow(target, bytes, ms) {
      if (env.conversationNow() !== target) {
        if (typeof env.notice === 'function') env.notice(T('voice_note.web_left'));
        return;
      }
      sending = true;
      saySticky(target, T('voice_note.sending'));
      const done = (why) => {
        sending = false;
        if (line && line.sticky && line.target === target) line = null;
        if (why) say(target, String(why), true);
        else render();
        rest();
      };
      Promise.resolve()
        .then(() => env.sendVoice(target, bytes, ms))
        .then((why) => done(why || null), () => done(T('voice_note.web_not_sent')));
    }

    /** Every TICK_MS while anything is going on: the module docs' list. */
    function tick() {
      const here = env.conversationNow();
      // A recording ends when its conversation is no longer open, or a call takes the microphone.
      if (active && (active.target !== here || env.callActive())) discard();
      // One that reached its longest is sent as it is.
      if (active && active.startedAt != null && env.now() - active.startedAt >= maxMs(R())) stop(true);
      if (active) readMeter(active);
      // One waiting for the file before it.
      if (waiting && !sending && !env.uploadBusy()) {
        const w = waiting;
        waiting = null;
        if (line && line.sticky && line.target === w.target) line = null;
        sendNow(w.target, w.bytes, w.ms);
      }
      if (line && !line.sticky && env.now() - line.at > LINE_MS) line = null;
      render();
      rest();
    }

    // The button's events. `p`: {x, y, button}.
    function pointerDown(p) {
      const here = env.conversationNow();
      if (active && active.target === here) return; // recording without holding: its click ends it
      if (p && p.button != null && p.button !== 0) return;
      start('hold', { x: Number(p && p.x) || 0, y: Number(p && p.y) || 0 });
    }
    function pointerMove(p) {
      const a = active;
      if (!a || a.mode !== 'hold' || !a.origin) return;
      const far = Math.hypot((Number(p && p.x) || 0) - a.origin.x, (Number(p && p.y) || 0) - a.origin.y) > R().slide_cancel_points;
      if (far !== a.slidAway) {
        a.slidAway = far;
        render();
      }
    }
    function pointerUp() {
      const a = active;
      if (!a || a.mode !== 'hold') return;
      swallowUntil = env.now() + SWALLOW_CLICK_MS;
      if (env.now() - a.at < R().tap_ms) {
        // A tap, not a hold: it records on without holding until Voice, Send or Cancel.
        a.mode = 'tap';
        render();
      } else if (a.slidAway) {
        discard();
      } else {
        stop(false);
      }
    }
    function pointerCancel() {
      if (active && active.mode === 'hold') {
        swallowUntil = env.now() + SWALLOW_CLICK_MS;
        discard();
      }
    }
    /** A click: Enter or Space on the focused button, or the click a pointer press ends with. */
    function click() {
      if (env.now() < swallowUntil) {
        swallowUntil = 0;
        return;
      }
      const here = env.conversationNow();
      if (active && active.target === here) {
        if (active.mode === 'tap') stop(false);
        return;
      }
      start('tap', null);
    }

    return {
      pointerDown, pointerMove, pointerUp, pointerCancel, click,
      send: () => stop(false),
      cancel: discard,
      tick,
      view,
      /** What it is doing, for the tests: 'idle', 'hold', 'tap', 'finishing', 'waiting' or 'sending'. */
      state() {
        if (active) return active.mode;
        if (finishing) return 'finishing';
        if (waiting) return 'waiting';
        if (sending) return 'sending';
        return 'idle';
      },
    };
  }

  // ── The player row ──

  let nowPlaying = null; // the player playing now: one at a time

  /** Mix an AudioData's channels to one, as 32-bit floats. */
  function monoOf(data) {
    const n = data.numberOfFrames;
    const ch = Math.max(1, data.numberOfChannels || 1);
    const out = new Float32Array(n);
    const plane = new Float32Array(n);
    for (let c = 0; c < ch; c++) {
      data.copyTo(plane, { planeIndex: c, format: 'f32-planar' });
      for (let i = 0; i < n; i++) out[i] += plane[i] / ch;
    }
    return out;
  }

  /** Decode a read voice message (readOggOpus's answer) with WebCodecs: its sound, 48 kHz mono, pre-skip trimmed. */
  async function decodeWebCodecs(s, env) {
    const parts = [];
    let failed = null;
    const dec = new env.AudioDecoder({
      output: (data) => { try { parts.push(monoOf(data)); } finally { if (data && typeof data.close === 'function') data.close(); } },
      error: (e) => { failed = e || new Error('it could not be decoded'); },
    });
    dec.configure({ codec: 'opus', sampleRate: 48000, numberOfChannels: s.head.channels });
    let t = 0;
    for (const p of s.packets) {
      dec.decode(new env.EncodedAudioChunk({ type: 'key', timestamp: Math.round(t * 1e6 / 48000), data: p }));
      t += ogg().packetSamples(p) || 0;
    }
    await dec.flush();
    try { dec.close(); } catch (e) { /* closed */ }
    if (failed) throw failed;
    const total = parts.reduce((n, a) => n + a.length, 0);
    const want = s.head.preSkip + s.samples;
    if (total < want) throw new Error('it holds less sound than it says');
    const all = new Float32Array(total);
    let at = 0;
    for (const a of parts) { all.set(a, at); at += a.length; }
    return all.subarray(s.head.preSkip, want);
  }

  /** A sound an <audio> element plays from the file's own bytes. */
  function audioSound(bytes, env, onEnded) {
    const el = env.doc.createElement('audio');
    const BlobCtor = env.Blob || root.Blob;
    const url = env.URL.createObjectURL(new BlobCtor([bytes], { type: 'audio/ogg' }));
    el.preload = 'auto';
    el.src = url;
    el.onended = () => onEnded();
    return {
      play(from) { try { el.currentTime = from; } catch (e) { /* at the start */ } return Promise.resolve(el.play()); },
      pause() { el.pause(); },
      seek(s) { try { el.currentTime = s; } catch (e) { /* not seekable yet */ } },
      position() { return Number(el.currentTime) || 0; },
    };
  }

  /** A sound WebAudio plays from decoded samples. */
  function bufferSound(pcm, env, onEnded) {
    const ctx = new env.AudioContext();
    const buf = ctx.createBuffer(1, pcm.length, 48000);
    buf.copyToChannel(pcm, 0);
    let node = null;
    let startedAt = 0;
    let pos = 0;
    const halt = () => {
      if (!node) return;
      node.onended = null;
      try { node.stop(); } catch (e) { /* stopped */ }
      node = null;
    };
    return {
      play(from) {
        halt();
        pos = from;
        node = ctx.createBufferSource();
        node.buffer = buf;
        node.connect(ctx.destination);
        node.onended = () => { node = null; pos = 0; onEnded(); };
        startedAt = ctx.currentTime - from;
        node.start(0, from);
        return Promise.resolve(typeof ctx.resume === 'function' ? ctx.resume() : null);
      },
      pause() { pos = this.position(); halt(); },
      seek(s) { pos = s; if (node) this.play(s); },
      position() { return node ? ctx.currentTime - startedAt : pos; },
    };
  }

  /** The page's own pieces the player uses (a test gives its own). */
  function browserPlayerEnv() {
    const doc = root.document;
    return {
      doc,
      Blob: root.Blob,
      URL: root.URL,
      AudioDecoder: root.AudioDecoder,
      EncodedAudioChunk: root.EncodedAudioChunk,
      AudioContext: root.AudioContext || root.webkitAudioContext,
      canPlayType: (type) => {
        try { const a = doc.createElement('audio'); return typeof a.canPlayType === 'function' ? a.canPlayType(type) : ''; } catch (e) { return ''; }
      },
      setInterval: (f, ms) => root.setInterval(f, ms),
      clearInterval: (id) => root.clearInterval(id),
    };
  }

  /** Empty an element (replaceChildren where the browser has it). */
  function empty(box) {
    if (typeof box.replaceChildren === 'function') box.replaceChildren();
    else box.textContent = '';
  }

  /**
   * Draw a voice message's player into `box` (createElement and textContent only). `opts`: {meta,
   * ms, sender, open(maxBytes) -> Promise<Blob|null>}. Nothing is fetched until Play.
   */
  function drawPlayer(box, opts, envIn) {
    const env = envIn || browserPlayerEnv();
    const doc = env.doc;
    const r = rules;
    const total = Math.max(0, Number(opts.ms) || 0) / 1000;
    empty(box);
    box.className = 'voice-note';

    const from = doc.createElement('div');
    from.className = 'voice-note-from';
    from.textContent = T('voice_note.player_label', { name: opts.sender });
    const row = doc.createElement('div');
    row.className = 'voice-note-row';
    const playBtn = doc.createElement('button');
    playBtn.type = 'button';
    playBtn.className = 'voice-note-play';
    const track = doc.createElement('div');
    track.className = 'voice-note-track';
    track.setAttribute('role', 'slider');
    track.setAttribute('tabindex', '0');
    track.setAttribute('aria-label', T('voice_note.player_label', { name: opts.sender }));
    track.setAttribute('aria-valuemin', '0');
    track.setAttribute('aria-valuemax', String(Math.round(total * 1000)));
    track.setAttribute('data-tip-desc', T('voice_note.progress_hint'));
    const done = doc.createElement('div');
    done.className = 'voice-note-done';
    track.appendChild(done);
    const time = doc.createElement('span');
    time.className = 'voice-note-time';
    const status = doc.createElement('div');
    status.className = 'voice-note-status';
    status.setAttribute('aria-live', 'polite');
    row.appendChild(playBtn);
    row.appendChild(track);
    row.appendChild(time);
    box.appendChild(from);
    box.appendChild(row);
    box.appendChild(status);

    const me = { load: 'idle', playing: false, pos: 0, sound: null, timer: null };
    const say = (key, warn) => {
      status.textContent = key ? T(key) : '';
      status.classList.toggle('voice-note-failed', !!warn);
    };
    const draw = () => {
      const pos = me.sound && me.playing ? me.sound.position() : me.pos;
      const frac = total > 0 ? Math.max(0, Math.min(1, pos / total)) : 0;
      done.style.width = (frac * 100).toFixed(1) + '%';
      track.setAttribute('aria-valuenow', String(Math.round(pos * 1000)));
      track.setAttribute('aria-valuetext', clock(pos * 1000) + ' / ' + clock(total * 1000));
      time.textContent = clock(pos * 1000) + ' / ' + clock(total * 1000);
      playBtn.textContent = T(me.playing ? 'voice_note.pause' : 'voice_note.play');
      playBtn.setAttribute('data-tip-desc', T(me.playing ? 'voice_note.pause_hint' : 'voice_note.play_hint'));
      playBtn.setAttribute('aria-pressed', me.playing ? 'true' : 'false');
    };
    const watch = (on) => {
      if (on && !me.timer && env.setInterval) me.timer = env.setInterval(draw, TICK_MS);
      if (!on && me.timer) { env.clearInterval(me.timer); me.timer = null; }
    };
    const ended = () => {
      me.playing = false;
      me.pos = 0;
      watch(false);
      if (nowPlaying === me) nowPlaying = null;
      draw();
    };
    me.pause = () => {
      if (!me.playing) return;
      me.playing = false;
      if (me.sound) { me.pos = me.sound.position(); me.sound.pause(); }
      watch(false);
      if (nowPlaying === me) nowPlaying = null;
      draw();
    };
    const failed = (key) => {
      me.load = 'failed';
      me.playing = false;
      watch(false);
      if (nowPlaying === me) nowPlaying = null;
      say(key || 'voice_note.cannot_play', true);
      draw();
    };

    /** Fetch, open, read and make ready to play: once, on the first Play. */
    async function load() {
      // Bigger than any voice message may be: never fetched.
      if ((Number(opts.meta && opts.meta.size) || 0) > maxBytes(r) + SEAL_BYTES) return failed();
      const way = playWay(env);
      if (!way) return failed('voice_note.web_cannot_play');
      me.load = 'fetching';
      say('voice_note.opening', false);
      let bytes = null;
      try {
        const blob = await opts.open(maxBytes(r));
        if (!blob) return failed();
        bytes = new Uint8Array(await blob.arrayBuffer());
        const s = ogg().readOggOpus(bytes, maxBytes(r));
        if (s.ms > maxMs(r) + PLAY_SLACK_MS) return failed();
        me.sound = way === 'audio' ? audioSound(bytes, env, ended) : bufferSound(await decodeWebCodecs(s, env), env, ended);
      } catch (e) {
        return failed();
      }
      me.load = 'ready';
      say('', false);
      return true;
    }

    const toggle = async () => {
      if (me.playing) { me.pause(); return; }
      // One voice message plays at a time.
      if (nowPlaying && nowPlaying !== me && typeof nowPlaying.pause === 'function') nowPlaying.pause();
      nowPlaying = me;
      me.playing = true;
      draw();
      if (me.load !== 'ready') {
        if (me.load === 'fetching') return;
        const ok = await load();
        if (ok !== true || !me.playing) return;
      }
      try {
        await me.sound.play(me.pos);
        watch(true);
      } catch (e) {
        failed('voice_note.web_cannot_play');
      }
      draw();
    };
    const seekTo = (s) => {
      me.pos = Math.max(0, Math.min(total, s));
      if (me.sound && me.playing) me.sound.seek(me.pos);
      draw();
    };

    playBtn.onclick = (e) => {
      if (e && typeof e.stopPropagation === 'function') e.stopPropagation();
      toggle();
    };
    track.onclick = (e) => {
      if (e && typeof e.stopPropagation === 'function') e.stopPropagation();
      const rect = typeof track.getBoundingClientRect === 'function' ? track.getBoundingClientRect() : null;
      if (!rect || !(rect.width > 0)) return;
      seekTo(((Number(e && e.clientX) || 0) - rect.left) / rect.width * total);
    };
    track.onkeydown = (e) => {
      const key = e && e.key;
      const step = { ArrowLeft: -5, ArrowDown: -5, ArrowRight: 5, ArrowUp: 5 }[key];
      if (step == null && key !== 'Home' && key !== 'End') return;
      if (typeof e.preventDefault === 'function') e.preventDefault();
      const at = me.sound && me.playing ? me.sound.position() : me.pos;
      seekTo(key === 'Home' ? 0 : key === 'End' ? total : at + step);
    };
    draw();
    return { toggle, seekTo, state: () => ({ load: me.load, playing: me.playing, pos: me.pos }) };
  }

  /**
   * A voice message not downloaded (Files in messages): `words` (who sent it and why it waits),
   * and, when `onAccept` is given, one press to let this one in. Without it (Never on the sender's
   * profile card) the line alone.
   */
  function drawAsk(box, words, onAccept, envIn) {
    const doc = (envIn && envIn.doc) || root.document;
    empty(box);
    box.className = 'voice-note voice-note-waiting';
    if (typeof onAccept !== 'function') {
      const lineEl = doc.createElement('div');
      lineEl.className = 'voice-note-from';
      lineEl.textContent = words;
      box.appendChild(lineEl);
      return;
    }
    const ask = doc.createElement('button');
    ask.type = 'button';
    ask.className = 'voice-note-ask';
    ask.setAttribute('data-tip-desc', T('voice_note.accept'));
    const first = doc.createElement('span');
    first.className = 'voice-note-ask-words';
    first.textContent = words;
    const second = doc.createElement('span');
    second.className = 'voice-note-ask-accept';
    second.textContent = T('voice_note.accept');
    ask.appendChild(first);
    ask.appendChild(second);
    ask.onclick = (e) => {
      if (e && typeof e.stopPropagation === 'function') e.stopPropagation();
      onAccept();
    };
    box.appendChild(ask);
  }

  // ── Settings > Files in messages ──

  /**
   * The level row, beside "Pictures on mobile data" (chat-privacy.js drawFilesInMessages passes its
   * own `row` and `select` makers): each level by name, its hint, and what a minute of each costs.
   */
  function drawSettingRow(box, row, select, storage) {
    const r = rules;
    const choices = r.levels.map((l) => l.id);
    const words = {};
    for (const l of r.levels) words[l.id] = T(l.label_key);
    const sel = select('voice_level', T('voice_note.level_title'), choices, words, readLevelSetting(storage, r));
    const hint = () => sel.setAttribute('data-tip-desc', T(levelOf(r, sel.value).hint_key));
    hint();
    sel.onchange = () => {
      writeLevelSetting(storage, sel.value);
      hint();
    };
    const sizes = r.levels.map((l) => T('voice_note.kb_per_minute', { name: T(l.label_key), kb: kbPerMinute(l) }));
    box.appendChild(row(T('voice_note.level_title'), sel, sizes.reduce((first, second) => T('common.two_sentences', { first, second }), T('voice_note.level_intro'))));
  }

  // ── The page ──

  /** The page's storage, or null. */
  function storage() {
    try { return root.localStorage || null; } catch (e) { return null; }
  }

  /**
   * Send a finished voice message as any private file (chat-messages.js sendEncryptedAttachment's
   * sealed path): encrypted here with a fresh key, uploaded with encrypted=1 under the neutral name
   * every sealed upload has, its marker sent through the conversation's own send path. Resolves
   * null when it went, else the words why not.
   */
  async function sendVoiceOnPage(target, bytes, ms) {
    // This session's upload token: uploadBaseUrl says itself when the server has not sent one.
    const base = typeof uploadBaseUrl === 'function' ? uploadBaseUrl() : null;
    if (!base) return T('voice_note.web_not_sent');
    // A group without its key yet cannot take the message: nothing is uploaded.
    if (target.startsWith('group:') && !(typeof root.p2pGroupCanSend === 'function' && root.p2pGroupCanSend())) return T('voice_note.web_not_sent');
    const enc = await pqEncryptFile(bytes);
    const fd = new FormData();
    fd.append('file', new Blob([enc.cipherBytes], { type: 'application/octet-stream' }), 'attachment.enc');
    enc.cipherBytes = null;
    const resp = typeof uploadPost === 'function'
      ? await uploadPost(base + '&encrypted=1', fd, null)
      : await root.fetch(base + '&encrypted=1', { method: 'POST', body: fd });
    if (!resp || !resp.ok) {
      // The server's words, marked as the server's (app.js addServerMessage).
      if (resp && typeof addServerMessage === 'function') {
        try { addServerMessage(await resp.text()); } catch (e) { /* said below */ }
      }
      return T('voice_note.web_not_sent');
    }
    const data = await resp.json();
    const marker = pqBuildVoiceMarker({ url: data.url, k: enc.keyB64, n: enc.nonceB64, size: bytes.length }, ms);
    // Another conversation opened while it uploaded: it is not sent there.
    if ((typeof privateConversationNow === 'function' ? privateConversationNow() : '') !== target) return T('voice_note.web_left');
    await root.sendComposedContent(marker);
    return null;
  }

  /** Draw the recording bar (#voice-note-bar) from the recorder's view. */
  function renderBar(v) {
    const doc = root.document;
    if (!doc || typeof doc.getElementById !== 'function') return;
    const bar = doc.getElementById('voice-note-bar');
    const btn = doc.getElementById('voice-btn');
    const rec = v.recording;
    if (btn) {
      btn.classList.toggle('recording', !!rec);
      btn.setAttribute('aria-pressed', rec ? 'true' : 'false');
    }
    if (!bar || typeof bar.querySelector !== 'function') return;
    bar.hidden = !rec && !v.line;
    const part = (cls) => bar.querySelector('.' + cls);
    const recEl = part('voice-note-rec');
    if (recEl) recEl.hidden = !rec;
    if (rec) {
      const clockEl = part('voice-note-clock');
      if (clockEl) clockEl.textContent = rec.hearing ? T('voice_note.recording', { time: clock(rec.elapsedMs), max: clock(rec.maxMs) }) : T('voice_note.starting');
      const lit = part('voice-note-lit');
      if (lit && lit.style) lit.style.width = Math.round(Math.sqrt(Math.max(0, Math.min(1, rec.level))) * 100) + '%';
      const sayEl = part('voice-note-say');
      const held = rec.mode === 'hold';
      if (sayEl) {
        sayEl.textContent = T(held ? (rec.slidAway ? 'voice_note.release_cancels' : 'voice_note.hold_line') : 'voice_note.tap_line');
        sayEl.classList.toggle('warn', held && rec.slidAway);
      }
      const send = part('voice-note-send');
      const cancel = part('voice-note-cancel');
      if (send) send.hidden = held;
      if (cancel) cancel.hidden = held;
    }
    const lineEl = part('voice-note-line');
    if (lineEl) {
      lineEl.hidden = !!rec || !v.line;
      lineEl.textContent = !rec && v.line ? v.line.words : '';
      lineEl.classList.toggle('warn', !!(v.line && v.line.warn));
    }
  }

  /** The recorder's pieces on this page (a test may change any of them on HosVoiceNotes.env). */
  function pageEnv() {
    const nav = root.navigator;
    const media = nav && nav.mediaDevices;
    return {
      now: () => Date.now(),
      setInterval: (f, ms) => root.setInterval(f, ms),
      clearInterval: (id) => root.clearInterval(id),
      conversationNow: () => (typeof privateConversationNow === 'function' ? privateConversationNow() : ''),
      callActive: () => (typeof callState !== 'undefined' && callState !== 'idle') || !!root._currentRoomId,
      getUserMedia: media && typeof media.getUserMedia === 'function' ? (c) => media.getUserMedia(c) : null,
      MediaRecorder: typeof root.MediaRecorder === 'function' ? root.MediaRecorder : null,
      AudioContext: root.AudioContext || root.webkitAudioContext || null,
      Blob: root.Blob,
      rules: currentRules,
      level: () => readLevelSetting(storage()),
      attachmentLimit: () => (typeof attachmentLimit === 'function' ? attachmentLimit() : 6 * 1024 * 1024),
      // The chat's one upload slot: a file still going shows the upload line.
      uploadBusy: () => {
        const ind = root.document && typeof root.document.getElementById === 'function' ? root.document.getElementById('upload-indicator') : null;
        return !!(ind && ind.style && ind.style.display === 'block');
      },
      sendVoice: sendVoiceOnPage,
      notice: (words) => { if (typeof addSystemMessage === 'function') addSystemMessage(words); },
      render: renderBar,
    };
  }

  /** Show the Voice button only where a voice message can go (chat-messages.js updateAttachButton calls this). */
  function refreshButton() {
    const doc = root.document;
    const btn = doc && typeof doc.getElementById === 'function' ? doc.getElementById('voice-btn') : null;
    if (!btn) return false;
    const shown = offeredHere(typeof privateConversationNow === 'function' ? privateConversationNow() : '');
    btn.hidden = !shown;
    return shown;
  }

  /** Wire the Voice button and the bar's Send and Cancel to the recorder. */
  function wire(recorder) {
    const doc = root.document;
    if (!doc || typeof doc.getElementById !== 'function') return;
    const btn = doc.getElementById('voice-btn');
    if (!btn || typeof btn.addEventListener !== 'function') return;
    const at = (e) => ({ x: Number(e && e.clientX) || 0, y: Number(e && e.clientY) || 0, button: e ? e.button : 0 });
    btn.addEventListener('pointerdown', (e) => {
      if (e && e.button != null && e.button !== 0) return;
      // Held on this button wherever the pointer goes, so letting go anywhere is heard.
      try { if (e && e.pointerId != null && typeof btn.setPointerCapture === 'function') btn.setPointerCapture(e.pointerId); } catch (err) { /* no capture */ }
      recorder.pointerDown(at(e));
    });
    btn.addEventListener('pointermove', (e) => recorder.pointerMove(at(e)));
    btn.addEventListener('pointerup', () => recorder.pointerUp());
    btn.addEventListener('pointercancel', () => recorder.pointerCancel());
    btn.addEventListener('click', () => recorder.click());
    // A long press on a phone opens no menu: it records.
    btn.addEventListener('contextmenu', (e) => { if (e && typeof e.preventDefault === 'function') e.preventDefault(); });
    const bar = doc.getElementById('voice-note-bar');
    if (bar && typeof bar.querySelector === 'function') {
      const send = bar.querySelector('.voice-note-send');
      const cancel = bar.querySelector('.voice-note-cancel');
      if (send && typeof send.addEventListener === 'function') send.addEventListener('click', () => recorder.send());
      if (cancel && typeof cancel.addEventListener === 'function') cancel.addEventListener('click', () => recorder.cancel());
    }
    refreshButton();
  }

  const env = pageEnv();
  const recorder = createRecorder(env);

  const api = {
    DATA_URL, BUILT_IN, SEAL_BYTES, OGG_BYTES_PER_SECOND, PLAY_SLACK_MS, LINE_MS, TICK_MS, LEVEL_KEY, RECORD_TYPE, PLAY_TYPE,
    rulesFrom, loadRules, currentRules, maxMs, maxBytes, levelOf, kbPerMinute, readLevelSetting, writeLevelSetting,
    clock, sizeWords, offeredHere, canRecord, micErrorWords, playWay,
    createRecorder, drawPlayer, drawAsk, drawSettingRow, refreshButton, renderBar,
    env, recorder,
  };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  root.HosVoiceNotes = api;

  // On the page: the rules, and the button wired.
  if (root.document && typeof root.document.getElementById === 'function' && !(typeof module !== 'undefined' && module.exports)) {
    loadRules();
    wire(recorder);
  }
})(typeof window !== 'undefined' ? window : globalThis);
