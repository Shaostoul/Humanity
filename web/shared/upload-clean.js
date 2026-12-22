// ── upload-clean.js ───────────────────────────────────────────────────────
// Cleaning a file on the sender's own device before it leaves (2026-10-11,
// docs/design/files-showcase.md, "Files on the sender's device and in
// messages, exact", parts 1 and 2; the operator's answers 4 and 5).
//
// Every upload path on the website runs a picked, pasted or dropped file
// through cleanFile() before anything is uploaded or encrypted: the chat's
// attach button, paste and drop, in public rooms and in private
// conversations (chat-messages.js), and Add to Media (pages/files-app.js).
// The cleaning itself is /shared/strip-metadata.js (HosStrip, the port of the
// relay's own Rust strips, held to them byte for byte by its test); this file
// is what the pages need around it:
//
//   - reading the file: pictures whole; a video in the MP4 family whole up to
//     64 MB, and above that by its box headers only (the movie index and the
//     few boxes that can hold a location are read, the frames never are), so a
//     video of several GB is cleaned without holding it in memory. The bytes
//     that come out are the same either way (scripts/tests/upload-clean-web.test.js);
//   - the one switch, "Remove location and camera details", on by default and
//     remembered on this device as the last choice (localStorage, in
//     try/catch); with the protected setup on it is always on and not shown;
//   - what happens to a file that could not be checked (the strip stopped
//     early, a picture it could not walk, a file whose bytes are not what its
//     name says, or a HEIC or AVIF photo, which this port cannot clean yet):
//     for a public place (a room, Add to Files, Shared Files, an item's Edit)
//     the person is asked "Send it anyway, or don't send?", "Don't send" first
//     (keepAnswers, askSendAnyway), and "Send anyway" sends it exactly as
//     picked with their signed choice (keepChoice; BUG-260, BUG-264); in a DM
//     or a group they are asked "Send it anyway?", and on yes the file's
//     marker says `"unchecked": true` so the recipient sees one line; with the
//     protected setup on it is not sent at all;
//   - the words.
//
// When the person keeps the details (the switch off), nothing is cleaned and
// the upload says `keep_metadata=1`, so the relay skips its own strip too
// (B4). When they are removed, the relay strips a public upload again with
// the same rules, which changes nothing.
//
// A classic script in the browser (HosUploadClean lands on window; load it
// after /shared/strip-metadata.js), a CommonJS module under Node.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  const S = (typeof module === 'object' && module && module.exports && typeof require === 'function')
    ? require('./strip-metadata.js')
    : root.HosStrip;

  const MIB = 1024 * 1024;
  // The switch's last choice on this device: '0' keeps the details, anything else removes them.
  const REMOVE_DETAILS_KEY = 'hos_remove_file_details';
  // Where the protected setup is kept (/shared/protected.js PROTECTED_STORAGE_KEY; a test holds
  // the two names together). Read here the way protected.js reads it, because the Media page does
  // not load protected.js.
  const PROTECTED_STORAGE_KEY = 'humanity_protected_setup';
  // A video in the MP4 family up to this is read whole; above it, by its box headers.
  const WHOLE_MAX = 64 * MIB;
  // The most of a picture read to clean it: the relay's own picture cap.
  const PICTURE_MAX = 64 * MIB;
  // A movie index, a top-level `meta` or a `uuid` box is read whole for the walk up to this.
  const BOX_READ_MAX = 256 * MIB;
  // The first bytes read to tell what a file is.
  const HEAD_BYTES = 4096;
  // The top-level boxes copied whole for the walk: everything the relay's walk reads at the top
  // level (`ftyp` for the brands, `moov`, `meta`, `uuid`). Every other box is stood in for by an
  // empty box of the same name, which the walk steps over exactly as it steps over the real one.
  const COPIED = new Set(['ftyp', 'moov', 'meta', 'uuid']);
  // The relay's limit on box headers read (strip-metadata.js MAX_BOXES).
  const MAX_TOP_BOXES = (S && S.MAX_BOXES) || 1000000;

  const SAY = (S && S.SAY) || {};

  /** A word by its key: the page's own i18n, or the English table where there is none (the tests). */
  function say(key, vars) {
    if (root.i18n && typeof root.i18n.t === 'function') return root.i18n.t(key, vars);
    let cur = root.HOS_I18N_EN;
    if (!cur && typeof module === 'object' && module && module.exports) cur = require('../../data/i18n/en.json');
    for (const part of key.split('.')) cur = cur && typeof cur === 'object' ? cur[part] : undefined;
    if (typeof cur !== 'string') return key;
    return cur.replace(/\{\{(\w+)\}\}/g, (m, name) => (vars && vars[name] !== undefined ? String(vars[name]) : m));
  }

  // Each by key (data/i18n/en.json, the desktop app's own where it says the same), read when it is
  // shown, never once at load, so choosing another language changes it.
  const WORDS = Object.freeze({
    get switchLabel() { return say('files_policy.switch_label'); },
    get switchOffLine() { return say('files_policy.switch_off_line'); },
    get protectedLine() { return say('files_policy.protected_every_file'); },
    // Answer 5's question, in a DM or a group.
    get askPrivate() { return say('files_policy.send_anyway'); },
    get askPrivateHeif() { return say('files_policy.send_anyway_heif'); },
    get protectedRefused() { return say('files_policy.protected_refused'); },
    // The line under a file whose marker says `"unchecked": true`, for whoever opens it.
    get recipientLine() { return say('files_policy.unchecked_line'); },
    get tooLarge() { return say('files_policy.picture_too_large'); },
    get boxTooLarge() { return say('files_policy.video_part_too_large'); },
    get videoTooLarge() { return say('files_policy.video_too_large'); },
    get unreadable() { return say('files_policy.unreadable'); },
    get checkerMissing() { return say('chat.upload_web.no_checker'); },
    get send() { return say('chat.send'); },
    get sendAnyway() { return say('upload_keep.send_anyway'); },
    get cancel() { return say('common.cancel'); },
  });

  // ── The switch and the protected setup ─────────────────────────────────

  /** Does this device remove the details (the switch's last choice, on by default)? */
  function removeDetailsChosen(storage) {
    try {
      return !(storage && storage.getItem(REMOVE_DETAILS_KEY) === '0');
    } catch (e) {
      return true;
    }
  }

  /** Remember the switch as the last choice on this device. */
  function rememberRemoveDetails(storage, on) {
    try {
      if (storage) storage.setItem(REMOVE_DETAILS_KEY, on ? '1' : '0');
      return true;
    } catch (e) {
      return false;
    }
  }

  /**
   * Is the protected setup on, on this device? The rule of /shared/protected.js
   * protectedStateRead: nothing kept, or a setup that says it is off, is off;
   * anything else kept counts as on (fail closed); storage that cannot be read
   * counts as nothing kept.
   */
  function protectedSetupOn(storage) {
    let raw = null;
    try { raw = storage ? storage.getItem(PROTECTED_STORAGE_KEY) : null; } catch (e) { return false; }
    if (raw == null || raw === '') return false;
    let v = null;
    try { v = JSON.parse(raw); } catch (e) { v = null; }
    return !(v && typeof v === 'object' && v.on === false);
  }

  // ── Reading the file ───────────────────────────────────────────────────

  /** Bytes a..b of a File or Blob. */
  async function readRange(file, a, b) {
    const part = file.slice(a, b);
    return new Uint8Array(await part.arrayBuffer());
  }

  function be32(b, i) { return b[i] * 0x1000000 + ((b[i + 1] << 16) | (b[i + 2] << 8) | b[i + 3]); }
  function name4(b, i) { return String.fromCharCode(b[i], b[i + 1], b[i + 2], b[i + 3]); }
  function asciiBytes(s) { return Uint8Array.from(s, (c) => c.charCodeAt(0) & 0xff); }

  /**
   * A big video read by its top-level box headers, in the relay walk's own terms
   * (strip-metadata.js boxHeader): the stand-in it builds is a file the walk
   * reads exactly as it reads the whole one. Each top-level box the walk looks
   * into (`ftyp`, `moov`, `meta`, `uuid`) is copied whole; every other box (the
   * frames in `mdat`, `free`, `wide`) becomes an empty box of the same name. A
   * header whose size makes no sense ends the walk at the top level in the
   * whole file, so its first bytes (at most 16) end the stand-in too, where they
   * make no sense either; the bytes after them are never walked, as in the whole
   * file. Returns {bytes, segments, tail} or {tooLarge}.
   *   segments: [{orig, syn, len}] each box copied whole (orig and syn its start
   *             in the file and in the stand-in);
   *   tail:     where the walk stopped in the file (its end when it read through).
   */
  async function standIn(file, boxReadMax) {
    const size = file.size;
    const boxMax = Number.isFinite(boxReadMax) ? boxReadMax : BOX_READ_MAX;
    const parts = [];
    const segments = [];
    let synLen = 0;
    const push = (bytes) => { parts.push(bytes); synLen += bytes.length; };
    let pos = 0;
    let boxes = 0;
    while (pos < size) {
      if (boxes >= MAX_TOP_BOXES) break;
      boxes++;
      const room = size - pos;
      if (room < 8) {
        // Too little room for a box: the walk stops here without a word, so the stand-in carries
        // the same few bytes.
        push(await readRange(file, pos, size));
        pos = size;
        break;
      }
      const head = await readRange(file, pos, pos + Math.min(room, 16));
      const size32 = be32(head, 0);
      let boxSize;
      let bad = false;
      if (size32 === 0) {
        boxSize = room;
      } else if (size32 === 1) {
        if (room < 16) bad = true;
        else {
          const hi = be32(head, 8);
          const lo = be32(head, 12);
          const large = hi * 4294967296 + lo;
          if ((hi === 0 && lo < 16) || large > room) bad = true;
          boxSize = large;
        }
      } else if (size32 < 8) {
        bad = true;
      } else {
        boxSize = size32;
      }
      if (!bad && boxSize > room) bad = true;
      if (bad) {
        // The walk ends at this header in the whole file; these bytes make it end here too.
        push(head);
        break;
      }
      const nm = name4(head, 4);
      if (COPIED.has(nm)) {
        if (boxSize > boxMax) return { tooLarge: true };
        const whole = await readRange(file, pos, pos + boxSize);
        segments.push({ orig: pos, syn: synLen, len: boxSize });
        push(whole);
      } else {
        // An empty box of the same name: stepped over by the walk, as the real one is.
        const stand = new Uint8Array(8);
        stand[3] = 8;
        stand.set(asciiBytes(nm), 4);
        push(stand);
      }
      pos += boxSize;
    }
    const bytes = new Uint8Array(synLen);
    let at = 0;
    for (const p of parts) { bytes.set(p, at); at += p.length; }
    return { bytes, segments, tail: pos };
  }

  /**
   * The cleaned file from a stand-in's result: each box copied whole comes from the cleaned
   * stand-in (a video's strip never changes a length), everything else from the file itself.
   */
  function fromStandIn(file, sin, cleanedStandIn) {
    const parts = [];
    let pos = 0;
    for (const s of sin.segments) {
      if (s.orig > pos) parts.push(file.slice(pos, s.orig));
      parts.push(cleanedStandIn.subarray(s.syn, s.syn + s.len));
      pos = s.orig + s.len;
    }
    if (pos < file.size) parts.push(file.slice(pos, file.size));
    return parts;
  }

  /** A File holding `parts`, with the original's name, type and date. */
  function sameNamedFile(file, parts) {
    const FileCtor = root.File;
    const type = file.type || '';
    if (typeof FileCtor === 'function') {
      return new FileCtor(parts, file.name, { type, lastModified: file.lastModified });
    }
    const blob = new root.Blob(parts, { type });
    blob.name = file.name;
    blob.lastModified = file.lastModified;
    return blob;
  }

  /**
   * Clean a picked, pasted or dropped file. Never throws. Returns:
   *   original   the file as picked
   *   cleaned    what to send when the details are removed (the original itself when nothing
   *              changed, or for a file that could not be checked and is sent anyway)
   *   changed    `cleaned` differs from the original
   *   kind       what the bytes are (strip-metadata.js words: 'jpeg', 'png', 'webp', 'gif',
   *              'mp4', 'heif', 'webm', 'other')
   *   summary    the attach step's sentence ("This photo says where it was taken and which
   *              camera took it."), or null when nothing was found
   *   details    [{key, words}] the plain-word details behind it
   *   unchecked  it could not be checked: where it was taken may still be in it
   *   heif       a HEIC or AVIF photo (which this port cannot clean yet)
   *   serverCleans a video too big to read here (a WebM over WHOLE_MAX, an MP4 with a box over
   *              BOX_READ_MAX): the relay's own strip reads it in place at any size, so for a
   *              public place it goes for the server to clean (decide; the seam review, BUG-478)
   *   reason     the plain sentence why it could not be checked, or null
   * `opts.wholeMax` overrides WHOLE_MAX, `opts.boxReadMax` BOX_READ_MAX (tests).
   */
  async function cleanFile(file, opts) {
    const o = opts || {};
    const wholeMax = Number.isFinite(o.wholeMax) ? o.wholeMax : WHOLE_MAX;
    const out = {
      original: file, cleaned: file, changed: false, kind: 'other', summary: null, details: [],
      unchecked: false, heif: false, serverCleans: false, reason: null,
    };
    if (!S) {
      out.unchecked = true;
      out.reason = WORDS.checkerMissing;
      return out;
    }
    try {
      const size = Number(file && file.size) || 0;
      const head = await readRange(file, 0, Math.min(size, HEAD_BYTES));
      const kind = S.sniffKind(head);
      const claimed = S.claimedKind(file);
      out.kind = kind;
      const take = (r, d) => {
        if (d) {
          out.summary = d.summary;
          out.details = d.details;
        }
        out.unchecked = !!r.unfinished;
        out.reason = r.unfinished ? r.untouchedReason : null;
        if (r.kind === 'heif') out.kind = 'heif';
      };

      // A picture, a GIF among them since 2026-11-07 (BUG-263: its comments and XMP removed), and a
      // TIFF or DNG since 2026-12-08 (a camera raw file built on TIFF cleaned in part, and said so).
      if (kind === 'jpeg' || kind === 'png' || kind === 'webp' || kind === 'gif' || kind === 'tiff') {
        if (size > PICTURE_MAX) {
          out.unchecked = true;
          out.reason = WORDS.tooLarge;
          return out;
        }
        const bytes = await readRange(file, 0, size);
        const r = S.stripFile(bytes, file);
        take(r, S.describe(bytes, file));
        if (r.changed) {
          out.cleaned = sameNamedFile(file, [r.bytes]);
          out.changed = true;
        }
        return out;
      }

      if (kind === 'mp4') {
        let r;
        let d;
        let parts = null;
        if (size <= wholeMax) {
          const bytes = await readRange(file, 0, size);
          r = S.stripFile(bytes, file);
          d = S.describe(bytes, file);
          if (r.changed) parts = [r.bytes];
        } else {
          const sin = await standIn(file, o.boxReadMax);
          if (sin.tooLarge) {
            out.unchecked = true;
            out.serverCleans = true;
            out.reason = WORDS.boxTooLarge;
            return out;
          }
          r = S.stripFile(sin.bytes, file);
          d = S.describe(sin.bytes, file);
          if (r.changed) parts = fromStandIn(file, sin, r.bytes);
        }
        take(r, d);
        // A HEIC or AVIF photo (no movie in it), or a file NAMED as one in the same family: the
        // web cannot clean those yet (no HEIF strip on the web), so it counts as could not be
        // checked, and nothing of the video strip is applied to it.
        if (out.kind === 'heif' || claimed === 'heif') {
          out.kind = 'heif';
          out.heif = true;
          out.unchecked = true;
          out.reason = SAY.heif || WORDS.askPrivateHeif;
          return out;
        }
        if (parts) {
          out.cleaned = sameNamedFile(file, parts);
          out.changed = true;
        }
        return out;
      }

      // A WebM (2026-12-08): read whole up to the same size as a video in the MP4 family, and cleaned
      // (its date, title, programs and tags). A bigger one could not be checked on this device; the
      // relay's own WebM strip reads it in place at any size, so a public one goes for it to clean.
      if (kind === 'webm') {
        if (size > wholeMax) {
          out.unchecked = true;
          out.serverCleans = true;
          out.reason = WORDS.videoTooLarge;
          return out;
        }
        const bytes = await readRange(file, 0, size);
        const r = S.stripFile(bytes, file);
        take(r, S.describe(bytes, file));
        if (r.changed) {
          out.cleaned = sameNamedFile(file, [r.bytes]);
          out.changed = true;
        }
        return out;
      }

      // Anything else is left as it is (a BMP, a document); a camera raw file in a maker's own format,
      // or a file NAMED as a picture or a video whose bytes are not one, could not be checked.
      const r = S.stripFile(head, file);
      take(r, null);
      return out;
    } catch (e) {
      out.cleaned = file;
      out.changed = false;
      out.unchecked = true;
      out.reason = WORDS.unreadable;
      return out;
    }
  }

  // ── What to do with it ─────────────────────────────────────────────────

  /**
   * What a cleaned file's send looks like, for where it is going:
   *   ctx.where      'public' (a room, the Files pages: Add to Files, Shared Files, an item's Edit)
   *                  or 'private' (a DM, a group, the scratch pad)
   *   ctx.remove     the switch (ignored with the protected setup on)
   *   ctx.protectedOn the protected setup is on
   * Returns:
   *   action        'send' (go), 'ask' (a file that could not be checked: send only on the
   *                 person's "Send anyway") or 'refuse' (never sent: the protected setup)
   *   file          what to send (for 'ask', what "Send anyway" sends)
   *   keepMetadata  the upload says keep_metadata=1, with the person's signed choice (keepChoice)
   *   unchecked     the marker says "unchecked": true (a private file, on its asked yes)
   *   words         the question or the refusal, or null
   */
  function decide(c, ctx) {
    const x = ctx || {};
    const protectedOn = !!x.protectedOn;
    const remove = protectedOn || x.remove !== false;
    if (!remove) return { action: 'send', file: c.original, keepMetadata: true, unchecked: false, words: null };
    if (!c.unchecked) return { action: 'send', file: c.cleaned, keepMetadata: false, unchecked: false, words: null };
    const why = c.reason || WORDS.unreadable;
    if (protectedOn) return { action: 'refuse', file: null, keepMetadata: false, unchecked: false, words: say('files.web.two_sentences', { first: why, second: WORDS.protectedRefused }) };
    // A file for a public place that could not be cleaned is the person's to decide (2026-11-06,
    // BUG-260; the operator: "can we have an option to send or refuse?"), "Don't send" first: in
    // the chat since then, and on the Files pages since 2026-11-07 (BUG-264; "Let's do that."),
    // which until then refused it and pointed at the switch. On "Send anyway" it goes exactly as
    // it is, with their signed choice to keep its details (keepChoice below); the server stores
    // nothing of the kind without it.
    // A HEIC or AVIF photo for a PUBLIC place: the relay cleans HEIF stills itself (since
    // 2026-10-11, strip_heif_metadata.rs), but only once it has arrived, and this page cannot clean
    // one before it leaves (no HEIF strip on the web yet). Until 2026-12-08 it went without a word;
    // now the person is told before it is sent, and on "Send anyway" it goes for the server to
    // clean, never with a choice to keep its details.
    if (c.heif && x.where !== 'private') {
      return { action: 'ask', file: c.original, keepMetadata: false, unchecked: false, words: T('upload_keep.question_heif') };
    }
    // A video too big to read here (a WebM over WHOLE_MAX, an MP4 with a location-holding box over
    // BOX_READ_MAX) for a PUBLIC place: the relay's own strip reads it in place at any size. Until
    // 2026-12-09 (the seam review, BUG-478) "Send anyway" sent it with keep_metadata and the signed
    // keep choice, so the relay skipped that strip and it was published with where it was filmed;
    // now, like a HEIC, it goes for the server to clean, never with a choice to keep its details.
    if (c.serverCleans && x.where !== 'private') {
      return { action: 'ask', file: c.original, keepMetadata: false, unchecked: false, words: T('upload_keep.question_video_server') };
    }
    if (x.where !== 'private') {
      return { action: 'ask', file: c.original, keepMetadata: true, unchecked: false, words: askWords(c.kind) };
    }
    return {
      action: 'ask', file: c.cleaned, keepMetadata: false, unchecked: true,
      words: c.heif ? WORDS.askPrivateHeif : WORDS.askPrivate,
    };
  }

  /**
   * Does the attach step need to be shown before this file goes? Only when there is something to
   * say or decide: hidden details found (the switch), a file that could not be checked (the
   * question or the refusal), or a line about the recipient (`extraLine`). A file with nothing
   * in it goes at once, as before.
   */
  function stepNeeded(c, ctx, extraLine) {
    const x = ctx || {};
    if (extraLine) return true;
    if (c.unchecked && (x.protectedOn || x.remove !== false)) return true;
    if (c.summary && !x.protectedOn) return true;
    return false;
  }

  // ── Could not be cleaned: the question, and the signed choice to send anyway (BUG-260) ──

  /** A word by its key (data/i18n/en.json), or the key itself where no words are loaded. */
  const T = (k) => (root.i18n && typeof root.i18n.t === 'function' ? root.i18n.t(k) : k);

  /** The question for a file of `kind` (strip-metadata.js words) that could not be cleaned. */
  function askWords(kind) {
    return T(kind === 'mp4' || kind === 'webm' ? 'upload_keep.question_video' : 'upload_keep.question_picture');
  }

  /**
   * The two answers to "Send it anyway, or don't send?", made in `doc` (BUG-260): `no` ("Don't
   * send", which goes first and takes the focus) and `yes` ("Send anyway"), each with its words and
   * its hint by key (`data-tip-desc`, the website's hint), and `data-keep-ask` saying which. The
   * chat's question and the Files pages' (Add to Files, Shared Files, an item's Edit) draw these
   * same two (2026-11-07, BUG-264). `cls`: {no, yes}, each page's own button classes.
   */
  function keepAnswers(doc, cls) {
    const c = cls || {};
    const make = (words, hint, which, className) => {
      const b = doc.createElement('button');
      b.type = 'button';
      b.className = className || '';
      b.textContent = T(words);
      b.setAttribute('data-tip-desc', T(hint));
      b.dataset.keepAsk = which;
      return b;
    };
    return {
      no: make('upload_keep.dont_send', 'upload_keep.dont_send_hint', 'dont-send', c.no),
      yes: make('upload_keep.send_anyway', 'upload_keep.send_anyway_hint', 'send-anyway', c.yes),
    };
  }

  /**
   * The question in a window of its own, over the page in `doc` (the chat's, when the server answers
   * 422; an item's Edit form, for a file added to it): the file's name, the question for its `kind`,
   * "Don't send" first and holding the focus, "Send anyway" second. Resolves true only on "Send
   * anyway"; "Don't send" or a click beside the window resolves false. `words`, when given, is the
   * question instead (decide()'s own, such as a HEIC's before it leaves, 2026-12-08).
   */
  function askSendAnyway(doc, name, kind, words) {
    return new Promise((resolve) => {
      const mk = (tag, cls, text) => {
        const el = doc.createElement(tag);
        if (cls) el.className = cls;
        if (text != null) el.textContent = text;
        return el;
      };
      const overlay = mk('div', 'profile-modal-overlay open');
      overlay.id = 'keep-ask-overlay';
      overlay.style.zIndex = 'var(--z-shade)';
      const card = mk('div', 'profile-modal attach-step');
      card.setAttribute('role', 'dialog');
      card.setAttribute('aria-label', T('upload_keep.title'));
      card.appendChild(mk('h3', 'attach-step-heading', T('upload_keep.title')));
      card.appendChild(mk('p', 'attach-step-title', name));
      card.appendChild(mk('p', 'attach-step-said', words || askWords(kind)));
      const buttons = mk('div', 'attach-step-buttons');
      const a = keepAnswers(doc, { no: 'vr-btn attach-step-cancel', yes: 'vr-btn attach-step-send' });
      buttons.appendChild(a.no);
      buttons.appendChild(a.yes);
      card.appendChild(buttons);
      overlay.appendChild(card);
      const done = (answer) => {
        if (typeof overlay.remove === 'function') overlay.remove();
        resolve(!!answer);
      };
      a.no.onclick = () => done(false);
      a.yes.onclick = () => done(true);
      overlay.onclick = (e) => { if (e && e.target === overlay) done(false); };
      doc.body.appendChild(overlay);
      if (typeof a.no.focus === 'function') a.no.focus();
    });
  }

  /** The domain the choice to keep a file's hidden details is signed under (the relay's KEEP_DOMAIN). */
  const KEEP_DOMAIN = 'hum/upload-keep/v1';
  /** An upload's answer that means "its hidden details could not be removed" (the relay's CANNOT_CLEAN). */
  const CANNOT_CLEAN_STATUS = 422;
  /** The form part that carries the choice, before the file's (the relay's KEEP_FIELD). */
  const KEEP_FIELD = 'keep';
  const HASH_SLICE = 8 * MIB;
  // BLAKE3 under Node (the browser's HosBlake3 is read when a choice is made: blake3.js may load after this file).
  const NODE_B3 = (typeof module === 'object' && module && module.exports && typeof require === 'function') ? require('./blake3.js') : null;

  /** The text the choice signs: `hum/upload-keep/v1\n{key}\n{BLAKE3 hex}\n{ms}`, as the relay checks it. */
  function keepText(me, blake3Hex, ts) {
    return KEEP_DOMAIN + '\n' + me + '\n' + String(blake3Hex).toLowerCase() + '\n' + ts;
  }

  /** BLAKE3 of a Blob or bytes, lowercase hex, read a slice at a time (a video can be a GB). */
  async function blake3HexOf(file, B3) {
    if (!B3 || typeof B3.create !== 'function') return null;
    const h = B3.create();
    if (file instanceof Uint8Array) {
      h.update(file);
    } else {
      const size = Number(file.size) || 0;
      for (let at = 0; at < size; at += HASH_SLICE) {
        h.update(new Uint8Array(await file.slice(at, Math.min(size, at + HASH_SLICE)).arrayBuffer()));
      }
    }
    return B3.toHex(h.digest());
  }

  /**
   * The person's signed choice to send `file` with its hidden details: {json, blake3, ts}, json
   * being what goes in the upload's `keep` part (or the resumable start's `keep`), or null when the
   * identity cannot sign here. `ids`: {me, sign: async (Uint8Array) => Uint8Array | null, blake3
   * (HosBlake3; window's by default), now (ms; Date.now by default)}.
   */
  async function keepChoice(file, ids) {
    if (!ids || !ids.me || typeof ids.sign !== 'function' || !file) return null;
    const hex = await blake3HexOf(file, ids.blake3 || root.HosBlake3 || NODE_B3);
    if (!hex) return null;
    const ts = typeof ids.now === 'function' ? ids.now() : Date.now();
    const sig = await ids.sign(new TextEncoder().encode(keepText(ids.me, hex, ts)));
    if (!sig || !sig.length) return null;
    let bin = '';
    for (let i = 0; i < sig.length; i++) bin += String.fromCharCode(sig[i]);
    const b64 = typeof btoa === 'function' ? btoa(bin) : Buffer.from(bin, 'binary').toString('base64');
    return { json: JSON.stringify({ ts, sig: b64 }), blake3: hex, ts };
  }

  const api = {
    REMOVE_DETAILS_KEY, PROTECTED_STORAGE_KEY, WHOLE_MAX, PICTURE_MAX, BOX_READ_MAX, WORDS,
    removeDetailsChosen, rememberRemoveDetails, protectedSetupOn, cleanFile, decide, stepNeeded,
    standIn, askWords, keepAnswers, askSendAnyway, KEEP_DOMAIN, KEEP_FIELD, CANNOT_CLEAN_STATUS, keepText, blake3HexOf, keepChoice,
  };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.HosUploadClean = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
