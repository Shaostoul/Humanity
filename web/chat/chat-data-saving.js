// ── chat-data-saving.js ───────────────────────────────────────────────────
// Chat that respects prepaid mobile data (2026-11-30, docs/design/chat-data-saving.md; gaps C7
// of docs/design/mobile-pilot.md). The website's twin of the desktop app's
// src/gui/pages/chat/attach_shrink.rs and attach_mobile_data.rs, with the same numbers and words.
//
// 1. PICTURES AT PHONE SIZE. Before a picture leaves, a new one is drawn on a canvas at most
//    LONG_SIDE (1600) pixels on its longest side and saved as a JPEG at QUALITY (0.8): phone screens
//    are about 720 to 1440 pixels across, so 1600 is still sharp on any of them, and a camera's 4 MB
//    photo comes out near 300 KB. A picture with see-through parts stays a PNG. The attach step
//    says the size it will send, and "Send the original" sends the picture as it was picked. A
//    canvas holds pixels only, so nothing hidden in the original (where it was taken, the camera)
//    goes with the new picture, and the colour profile the browser's encoder adds of its own
//    (Chromium's names Google) is taken out by /shared/strip-metadata.js, as from every file
//    (BUG-477), so the copy carries nothing hidden. The browser applies the camera's "this way
//    up" mark when it decodes (createImageBitmap's imageOrientation 'from-image'), so a sideways
//    photo arrives standing up. Left alone, as on the desktop: anything not a still JPEG, PNG or WebP (an
//    animated one would lose its movement), a picture within phone size whose new copy would not
//    save a quarter, and one bigger than READ_MAX or PIXELS_MAX.
// 2. PICTURES ON MOBILE DATA. Settings, Files in messages, "Pictures on mobile data": Load them,
//    or Tap to load (the default). With Tap to load, while the browser says the connection costs
//    data (the Network Information API: Save-Data turned on, or a cellular connection), every
//    picture waits with its name, its size and a Load button. Where the browser does not say
//    (Safari and Firefox have no such API), pictures load as before: the website cannot tell, and
//    a guess would hide every picture from everyone on Wi-Fi.
//
// Loaded after /shared/strip-metadata.js and before chat-messages.js, chat-dms.js and
// chat-privacy.js, which call it. Node tests run
// its pure parts (scripts/tests/chat-data-saving-web.test.js); the canvas part runs in a real
// browser (scripts/tests/chat-data-saving-browser.test.js).
(function (root) {
  'use strict';

  const LONG_SIDE = 1600;
  const QUALITY = 0.8;
  const READ_MAX = 40 * 1024 * 1024;
  const PIXELS_MAX = 50000000;
  const SETTING_KEY = 'hos_pictures_on_mobile_data';

  const T = (k, v) => {
    const i = root.i18n;
    const words = i && typeof i.t === 'function' ? i.t(k, v) : k;
    return String(words).replace(/\{\{(\w+)\}\}/g, (_, n) => (v && v[n] != null ? String(v[n]) : ''));
  };

  /** What the first bytes say a file is: 'jpeg', 'png', 'webp', 'gif' or 'other'. */
  function sniff(b) {
    if (b.length >= 3 && b[0] === 0xFF && b[1] === 0xD8 && b[2] === 0xFF) return 'jpeg';
    if (b.length >= 4 && b[0] === 0x89 && b[1] === 0x50 && b[2] === 0x4E && b[3] === 0x47) return 'png';
    if (b.length >= 12 && b[0] === 0x52 && b[1] === 0x49 && b[2] === 0x46 && b[3] === 0x46 && b[8] === 0x57 && b[9] === 0x45 && b[10] === 0x42 && b[11] === 0x50) return 'webp';
    if (b.length >= 6 && b[0] === 0x47 && b[1] === 0x49 && b[2] === 0x46) return 'gif';
    return 'other';
  }

  /** Is this PNG or WebP animated (an APNG's acTL chunk, a WebP's ANIM chunk)? */
  function moves(kind, b) {
    const has = (tag) => {
      const t = [...tag].map((c) => c.charCodeAt(0));
      for (let i = 0; i + 4 <= b.length; i++) if (b[i] === t[0] && b[i + 1] === t[1] && b[i + 2] === t[2] && b[i + 3] === t[3]) return true;
      return false;
    };
    if (kind === 'png') return has('acTL');
    if (kind === 'webp') return has('ANIM');
    return false;
  }

  /**
   * A picture's width and height as its own header says, read from the bytes before anything is
   * decoded (2026-11-30 review: the pixel count was checked only after createImageBitmap had
   * decoded the whole picture). A PNG's IHDR, a JPEG's frame header (SOFn), a WebP's VP8, VP8L or
   * VP8X header. Null when the header cannot be read: such a picture is not decoded.
   */
  function headerSize(kind, b) {
    const be16 = (i) => (b[i] << 8) | b[i + 1];
    const le24 = (i) => b[i] | (b[i + 1] << 8) | (b[i + 2] << 16);
    const tag = (i, s) => String.fromCharCode(b[i], b[i + 1], b[i + 2], b[i + 3]) === s;
    if (kind === 'png') {
      if (b.length < 24 || !tag(12, 'IHDR')) return null;
      return { width: ((b[16] << 24) >>> 0) + (b[17] << 16) + (b[18] << 8) + b[19], height: ((b[20] << 24) >>> 0) + (b[21] << 16) + (b[22] << 8) + b[23] };
    }
    if (kind === 'jpeg') {
      let i = 2;
      while (i + 9 <= b.length) {
        if (b[i] !== 0xFF) return null;
        const m = b[i + 1];
        if (m === 0xFF) { i += 1; continue; }
        if (m === 0x01 || (m >= 0xD0 && m <= 0xD8)) { i += 2; continue; }
        if (m >= 0xC0 && m <= 0xCF && m !== 0xC4 && m !== 0xC8 && m !== 0xCC) return { width: be16(i + 7), height: be16(i + 5) };
        if (m === 0xD9 || m === 0xDA) return null;
        i += 2 + be16(i + 2);
      }
      return null;
    }
    if (kind === 'webp' && b.length >= 30) {
      if (tag(12, 'VP8 ')) return { width: (b[26] | (b[27] << 8)) & 0x3FFF, height: (b[28] | (b[29] << 8)) & 0x3FFF };
      if (tag(12, 'VP8L')) return { width: 1 + (b[21] | ((b[22] & 0x3F) << 8)), height: 1 + ((b[22] >> 6) | (b[23] << 2) | ((b[24] & 0x0F) << 10)) };
      if (tag(12, 'VP8X')) return { width: 1 + le24(24), height: 1 + le24(27) };
    }
    return null;
  }

  /** Could a file named `name` of `size` bytes be made smaller (decided before it is read)? */
  function mayShrink(name, size) {
    return Number(size) <= READ_MAX && /\.(jpe?g|png|webp)$/i.test(String(name || ''));
  }

  /** `name` with its extension replaced by `ext`. */
  function renamed(name, ext) {
    const s = String(name || 'picture');
    const dot = s.lastIndexOf('.');
    return (dot > 0 ? s.slice(0, dot) : s) + '.' + ext;
  }

  /** The new picture's size: the original's, fitted within LONG_SIDE, its shape kept. */
  function fitted(w, h) {
    const long = Math.max(w, h);
    if (long <= LONG_SIDE) return { width: w, height: h, resized: false };
    const k = LONG_SIDE / long;
    return { width: Math.max(1, Math.round(w * k)), height: Math.max(1, Math.round(h * k)), resized: true };
  }

  /** Worth sending instead: made smaller in pixels, or at most three quarters of the bytes. */
  function worthIt(resized, outSize, inSize) {
    return resized || outSize * 4 <= inSize * 3;
  }

  /**
   * `file` (a File or Blob with a name) at phone size: {file, width, height, wasWidth, wasHeight,
   * wasSize}, or null when it is left as it is. `env` stands in for the browser in tests
   * ({createImageBitmap, makeCanvas}). Never throws: a picture this browser cannot draw is sent as
   * it was.
   */
  async function shrinkPicture(file, env) {
    try {
      const e = env || {};
      const size = Number(file && file.size) || 0;
      if (!file || size > READ_MAX) return null;
      const bytes = new Uint8Array(await file.arrayBuffer());
      const kind = sniff(bytes);
      if (kind !== 'jpeg' && kind !== 'png' && kind !== 'webp') return null;
      if (moves(kind, bytes)) return null;
      // Its pixels counted from its header, before anything is decoded (a cheap phone's memory).
      const said = headerSize(kind, bytes);
      if (!said || !said.width || !said.height || said.width * said.height > PIXELS_MAX) return null;
      const decode = e.createImageBitmap || root.createImageBitmap;
      if (typeof decode !== 'function') return null;
      const bmp = await decode(file, { imageOrientation: 'from-image' });
      const w = bmp.width;
      const h = bmp.height;
      if (!w || !h || w * h > PIXELS_MAX) return null;
      const fit = fitted(w, h);
      const canvas = e.makeCanvas ? e.makeCanvas(fit.width, fit.height) : makeCanvas(fit.width, fit.height);
      const ctx = canvas.getContext('2d');
      ctx.drawImage(bmp, 0, 0, fit.width, fit.height);
      if (typeof bmp.close === 'function') bmp.close();
      // See-through parts (a sticker, a drawing) keep a PNG; anything else is a JPEG.
      let seeThrough = false;
      if (kind !== 'jpeg') {
        const px = ctx.getImageData(0, 0, fit.width, fit.height).data;
        for (let i = 3; i < px.length; i += 4) if (px[i] < 255) { seeThrough = true; break; }
      }
      const type = seeThrough ? 'image/png' : 'image/jpeg';
      const blob = await toBlob(canvas, type, seeThrough ? undefined : QUALITY);
      if (!blob) return null;
      // The browser's encoder adds a block of its own (BUG-477): Chromium puts its colour profile
      // in every JPEG it saves (Skia's sRGB, whose copyright names Google), which would tell every
      // recipient which browser sent it, and colour profiles go in every format (BUG-442). So the
      // copy goes through the same strip as every file. A copy the strip cannot read through is
      // not sent: the original goes through the attach step, cleaned or asked about as any file.
      const S = stripper();
      if (!S) return null;
      const clean = S.stripFile(new Uint8Array(await blob.arrayBuffer()), type);
      if (clean.unfinished || !worthIt(fit.resized, clean.bytes.length, size)) return null;
      const name = renamed(file.name, seeThrough ? 'png' : 'jpg');
      const out = typeof File === 'function' ? new File([clean.bytes], name, { type }) : Object.assign(new Blob([clean.bytes], { type }), { name });
      return { file: out, width: fit.width, height: fit.height, wasWidth: w, wasHeight: h, wasSize: size };
    } catch (err) {
      return null;
    }
  }

  /** The picture strip: /shared/strip-metadata.js (HosStrip, loaded before this file), a module
   *  under Node. Null on a page without it. */
  function stripper() {
    if (typeof module === 'object' && module && module.exports && typeof require === 'function') return require('../shared/strip-metadata.js');
    return root.HosStrip || null;
  }

  function makeCanvas(w, h) {
    if (typeof root.OffscreenCanvas === 'function') return new root.OffscreenCanvas(w, h);
    const c = root.document.createElement('canvas');
    c.width = w;
    c.height = h;
    return c;
  }

  function toBlob(canvas, type, quality) {
    if (typeof canvas.convertToBlob === 'function') return canvas.convertToBlob({ type, quality });
    return new Promise((resolve) => canvas.toBlob(resolve, type, quality));
  }

  /** A size in plain words (the desktop app's attach_view.rs size_words). */
  function sizeWords(bytes) {
    const n = Number(bytes) || 0;
    // The English is for a page (or a test) with no words loaded.
    if (n < 1024) return root.i18n && typeof root.i18n.tn === 'function' ? root.i18n.tn('files.api.size_bytes', n) : n + ' bytes';
    if (n < 1024 * 1024) return Math.round(n / 1024) + ' KB';
    return (n / 1024 / 1024).toFixed(1) + ' MB';
  }

  /** The attach step's lines for a picture going at phone size. */
  function phoneSizeLines(p) {
    return [
      T('attach_shrink.phone_size', { size: sizeWords(p.file.size), width: p.width, height: p.height, original: sizeWords(p.wasSize) }),
      T('attach_shrink.why', { long: LONG_SIDE }),
    ];
  }

  // ── Pictures on mobile data ──

  /** "Pictures on mobile data" as chosen on this device: 'load' or 'tap' (the default). */
  function setting(storage) {
    try {
      return storage && storage.getItem(SETTING_KEY) === 'load' ? 'load' : 'tap';
    } catch (e) {
      return 'tap';
    }
  }

  function setSetting(storage, value) {
    try {
      if (storage) storage.setItem(SETTING_KEY, value === 'load' ? 'load' : 'tap');
    } catch (e) { /* not kept: the default stands */ }
  }

  /** Does the browser say the connection costs data? Unknown counts as not (the module's words). */
  function metered(nav) {
    const c = nav && nav.connection;
    if (!c) return false;
    return c.saveData === true || c.type === 'cellular';
  }

  /** Do pictures wait for a tap now? */
  function picturesWait(storage, nav) {
    return setting(storage) === 'tap' && metered(nav);
  }

  /** What a picture waiting on mobile data says. `size`: bytes, null when not known (yet). */
  function waitingWords(name, size) {
    return size == null
      ? T('chat.picture_mobile_data_asking', { name })
      : T('chat.picture_mobile_data', { name, size: sizeWords(size) });
  }

  /** A room picture's size, as its server says to a HEAD request; null when it does not say. */
  async function pictureSize(url, fetchFn) {
    try {
      const f = fetchFn || root.fetch;
      const r = await f(url, { method: 'HEAD', credentials: 'same-origin' });
      const n = Number(r && r.headers && r.headers.get('content-length'));
      return r && r.ok && n > 0 ? n : null;
    } catch (e) {
      return null;
    }
  }

  /** The words a room picture's placeholder carries while waiting on mobile data, its size asked once. */
  async function markRoomPicture(el, fetchFn) {
    if (!el || el.dataset.dataSaving) return;
    el.dataset.dataSaving = 'asked';
    const url = el.dataset.imgUrl || '';
    const name = decodeURIComponent(url.split('?')[0].split('/').pop() || 'picture');
    el.textContent = waitingWords(name, null) + ' ' + T('chat.picture_load');
    el.setAttribute('data-tip-desc', T('chat.picture_load_hint'));
    const size = await pictureSize(url, fetchFn);
    el.textContent = waitingWords(name, size) + ' ' + T('chat.picture_load');
  }

  /** While pictures wait, every room picture placeholder put into `box` says so, with its size. */
  function watchRoomPictures(box, storage, nav) {
    if (!box || typeof root.MutationObserver !== 'function') return null;
    const mark = () => {
      if (!picturesWait(storage, nav)) return;
      for (const el of box.querySelectorAll('.img-placeholder[data-img-url]')) markRoomPicture(el);
    };
    const obs = new root.MutationObserver(mark);
    obs.observe(box, { childList: true, subtree: true });
    mark();
    return obs;
  }

  /** The Settings row (chat-privacy.js, Files in messages): `row` and `select` are that box's. */
  function drawSettingRow(box, row, select, storage) {
    const choices = ['load', 'tap'];
    const words = { load: T('chat_data.mobile_data_load'), tap: T('chat_data.mobile_data_tap') };
    const sel = select('pictures_on_mobile_data', T('chat_data.mobile_data_label'), choices, words, setting(storage));
    sel.setAttribute('data-tip-desc', T(setting(storage) === 'load' ? 'chat_data.mobile_data_load_hint' : 'chat_data.mobile_data_tap_hint'));
    sel.onchange = () => {
      setSetting(storage, sel.value);
      sel.setAttribute('data-tip-desc', T(sel.value === 'load' ? 'chat_data.mobile_data_load_hint' : 'chat_data.mobile_data_tap_hint'));
    };
    box.appendChild(row(T('chat_data.mobile_data_label'), sel, T('chat_data.mobile_data_about')));
  }

  const api = {
    LONG_SIDE, QUALITY, READ_MAX, PIXELS_MAX, SETTING_KEY,
    sniff, moves, headerSize, mayShrink, renamed, fitted, worthIt, shrinkPicture, sizeWords, phoneSizeLines,
    setting, setSetting, metered, picturesWait, waitingWords, pictureSize, markRoomPicture, watchRoomPictures, drawSettingRow,
  };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  root.HosDataSaving = api;
})(typeof window !== 'undefined' ? window : globalThis);
