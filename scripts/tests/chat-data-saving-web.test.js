// The website's pictures at phone size and pictures on mobile data (2026-11-30,
// docs/design/chat-data-saving.md; the desktop app's twins are src/gui/pages/chat/attach_shrink.rs
// and attach_mobile_data.rs): web/chat/chat-data-saving.js, its parts that need no browser. The
// canvas itself runs in a real browser in scripts/tests/chat-data-saving-browser.test.js.
// Run: node --test scripts/tests/chat-data-saving-web.test.js   (in `just rig-tests`)
// HOS_WEB_DIR points the test at another copy of web/ (used to see each test red).
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const path = require('path');

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, '..', '..', 'web');
const D = require(path.join(WEB, 'chat', 'chat-data-saving.js'));

function storage(v) {
  const m = new Map(v ? [[D.SETTING_KEY, v]] : []);
  return { getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, x) => m.set(k, String(x)) };
}

// ON MOBILE DATA PICTURES WAIT FOR A TAP (the default), AND ONLY THERE. The browser's own word
// decides: Save-Data on, or a cellular connection, is mobile data; Wi-Fi is not; a browser that
// does not say (no Network Information API, as Safari and Firefox) loads as before. "Load them"
// loads on mobile data too. A waiting picture says its name and size.
// Seen red 2026-11-30 with metered() always false: "a phone on mobile data" failed.
test('on mobile data pictures wait for a tap, and only there', () => {
  assert.strictEqual(D.setting(storage()), 'tap', 'Tap to load is the default');
  const cellular = { connection: { type: 'cellular', saveData: false } };
  const saver = { connection: { type: 'wifi', saveData: true } };
  const wifi = { connection: { type: 'wifi', saveData: false } };
  assert.strictEqual(D.picturesWait(storage(), cellular), true, 'a phone on mobile data');
  assert.strictEqual(D.picturesWait(storage(), saver), true, 'Save-Data turned on');
  assert.strictEqual(D.picturesWait(storage(), wifi), false, 'on Wi-Fi they load');
  assert.strictEqual(D.picturesWait(storage(), {}), false, 'a browser that does not say: they load');
  assert.strictEqual(D.picturesWait(storage('load'), cellular), false, 'Load them: they load on mobile data too');
  const s = storage();
  D.setSetting(s, 'load');
  assert.strictEqual(D.setting(s), 'load', 'the choice is kept');
  const words = { 'chat.picture_mobile_data': '{{name}}, {{size}}: not loaded on mobile data.' };
  globalThis.i18n = { t: (k) => words[k] || k };
  try {
    assert.strictEqual(D.waitingWords('beach.jpg', 317 * 1024), 'beach.jpg, 317 KB: not loaded on mobile data.', 'its name and size');
  } finally {
    delete globalThis.i18n;
  }
});

// A ROOM PICTURE'S SIZE IS ASKED OF ITS SERVER WITH ONE HEAD REQUEST (its Content-Length); a
// server that does not say leaves it unknown.
test("a room picture's size is asked with one HEAD request", async () => {
  const asked = [];
  const fetchFn = async (url, o) => { asked.push([url, o.method]); return { ok: true, headers: { get: (h) => (h === 'content-length' ? '2048' : null) } }; };
  assert.strictEqual(await D.pictureSize('/uploads/sunset.jpg', fetchFn), 2048);
  assert.deepStrictEqual(asked, [['/uploads/sunset.jpg', 'HEAD']]);
  assert.strictEqual(await D.pictureSize('/uploads/x.jpg', async () => { throw new Error('offline'); }), null);
});

/** Bytes that start like a kind of picture (for the module's own sniff). */
const PNG = Uint8Array.from([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);
/** A JPEG's first bytes: SOI, a JFIF segment, then its frame header (SOF0) saying `w` x `h`. */
function jpegOf(w, h) {
  return Uint8Array.from([0xFF, 0xD8, 0xFF, 0xE0, 0, 16, 0x4A, 0x46, 0x49, 0x46, 0, 1, 1, 0, 0, 1, 0, 1, 0, 0,
    0xFF, 0xC0, 0, 17, 8, h >> 8, h & 255, w >> 8, w & 255, 3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]);
}
/** A PNG's first bytes: its signature and an IHDR saying `w` x `h`. */
function pngOf(w, h) {
  const be = (n) => [(n >>> 24) & 255, (n >>> 16) & 255, (n >>> 8) & 255, n & 255];
  return Uint8Array.from([...PNG, 0, 0, 0, 13, 0x49, 0x48, 0x44, 0x52, ...be(w), ...be(h), 8, 6, 0, 0, 0, 0, 0, 0, 0]);
}
const JPEG = jpegOf(4000, 3000);
function fileOf(bytes, name, size) {
  return { name, size: size || bytes.length, type: '', arrayBuffer: async () => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) };
}

/** A stand-in browser: the decoded picture is w x h; the canvas saves `outBytes` bytes. */
function env(w, h, outBytes, alpha) {
  const drawn = [];
  return {
    drawn,
    createImageBitmap: async (file, opts) => { drawn.push(['decode', opts && opts.imageOrientation]); return { width: w, height: h, close() {} }; },
    makeCanvas: (cw, ch) => ({
      width: cw, height: ch,
      getContext: () => ({
        drawImage: (b, x, y, dw, dh) => drawn.push(['draw', dw, dh]),
        getImageData: () => ({ data: Uint8Array.from([0, 0, 0, alpha ? 0 : 255]) }),
      }),
      convertToBlob: async (o) => { drawn.push(['save', o.type, o.quality]); return new Blob([new Uint8Array(outBytes)], { type: o.type }); },
    }),
  };
}

// A PHONE PHOTO GOES AT PHONE SIZE: decoded the way up its camera said, drawn at most 1600 on its
// longest side, saved as a JPEG at quality 0.8, and what goes is the CANVAS's picture (pixels only,
// so nothing hidden in the original rides along), named .jpg. A picture already within phone size
// whose copy would not save a quarter goes as it is; so does a GIF, an animated PNG, and anything
// that is not a picture. A picture with see-through parts stays a PNG.
// Seen red 2026-11-30 with worthIt() always true: "a small picture is left as it is" failed.
test('a phone photo goes at phone size, as the canvas drew it', async () => {
  const photo = fileOf(JPEG, 'IMG_0001.JPG', 4 * 1024 * 1024);
  const e = env(4000, 3000, 300 * 1024);
  const p = await D.shrinkPicture(photo, e);
  assert.ok(p, 'made smaller');
  assert.deepStrictEqual([p.width, p.height, p.wasWidth, p.wasHeight, p.wasSize], [1600, 1200, 4000, 3000, 4 * 1024 * 1024]);
  assert.deepStrictEqual(e.drawn, [['decode', 'from-image'], ['draw', 1600, 1200], ['save', 'image/jpeg', 0.8]], 'turned as its camera said, drawn at phone size, a JPEG at 0.8');
  assert.strictEqual(p.file.size, 300 * 1024, "what goes is the canvas's picture");
  assert.strictEqual(p.file.name, 'IMG_0001.jpg');
  assert.strictEqual(p.file.type, 'image/jpeg');

  assert.strictEqual(await D.shrinkPicture(fileOf(jpegOf(800, 600), 'small.jpg', 400 * 1024), env(800, 600, 350 * 1024)), null, 'a small picture is left as it is');
  assert.ok(await D.shrinkPicture(fileOf(jpegOf(800, 600), 'small.jpg', 400 * 1024), env(800, 600, 200 * 1024)), 'but a copy half its size goes');
  assert.strictEqual(await D.shrinkPicture(fileOf(Uint8Array.from([0x47, 0x49, 0x46, 0x38, 0x39, 0x61]), 'wave.gif'), env(2000, 2000, 10)), null, 'a GIF may move');
  const apng = new Uint8Array([...PNG, 0, 0, 0, 8, 0x61, 0x63, 0x54, 0x4C]);
  assert.strictEqual(await D.shrinkPicture(fileOf(apng, 'moving.png'), env(2000, 2000, 10)), null, 'an animated PNG keeps its movement');
  assert.strictEqual(await D.shrinkPicture(fileOf(Uint8Array.from([0x25, 0x50, 0x44, 0x46]), 'notes.pdf'), env(1, 1, 1)), null, 'not a picture');
  const sticker = await D.shrinkPicture(fileOf(pngOf(2400, 2400), 'sticker.png', 3 * 1024 * 1024), env(2400, 2400, 900 * 1024, true));
  assert.strictEqual(sticker.file.type, 'image/png', 'see-through parts: still a PNG');
  assert.strictEqual(sticker.file.name, 'sticker.png');
  assert.ok(D.mayShrink('IMG_0001.JPG', 7 * 1024 * 1024) && !D.mayShrink('a.jpg', D.READ_MAX + 1) && !D.mayShrink('a.gif', 1) && !D.mayShrink('a.pdf', 1));
});

// A PICTURE'S PIXELS ARE COUNTED FROM ITS HEADER BEFORE IT IS DECODED (2026-11-30 review): a file of
// a few hundred bytes can say it is 20000 x 20000 (400 megapixels, 1.6 GB once the browser decodes
// it). It is never handed to createImageBitmap; it goes as it is. A header that cannot be read is
// not decoded either. The header is read right for each kind (a PNG's IHDR, a JPEG's frame header
// after other segments, a WebP's VP8X).
// Seen red 2026-11-30 against the pictures as merged (b81e0e848): "never decoded" failed (the
// whole file went to createImageBitmap first).
test("a picture's pixels are counted from its header before it is decoded", async () => {
  for (const [bytes, name] of [[pngOf(20000, 20000), 'huge.png'], [jpegOf(20000, 20000), 'huge.jpg'], [Uint8Array.from([0xFF, 0xD8, 0xFF, 0xE0, 0, 16]), 'no-header.jpg']]) {
    const e = env(20000, 20000, 10);
    assert.strictEqual(await D.shrinkPicture(fileOf(bytes, name, 5 * 1024 * 1024), e), null, name + ': left as it is');
    assert.deepStrictEqual(e.drawn, [], name + ': never decoded');
  }
  assert.deepStrictEqual(D.headerSize('png', pngOf(4000, 3000)), { width: 4000, height: 3000 });
  assert.deepStrictEqual(D.headerSize('jpeg', jpegOf(1600, 1200)), { width: 1600, height: 1200 });
  const vp8x = Uint8Array.from([0x52, 0x49, 0x46, 0x46, 0, 0, 0, 0, 0x57, 0x45, 0x42, 0x50, 0x56, 0x50, 0x38, 0x58, 10, 0, 0, 0, 0, 0, 0, 0, 0x9F, 0x0F, 0, 0xB7, 0x0B, 0, 0, 0]);
  assert.deepStrictEqual(D.headerSize('webp', vp8x), { width: 4000, height: 3000 });
});
