// Pictures at phone size in a REAL browser (2026-11-30, docs/design/chat-data-saving.md): the
// website's web/chat/chat-data-saving.js shrinkPicture run in a headless Chromium on its own
// canvas, the way a phone's browser runs it. A 4000 x 3000 JPEG carrying a real phone's Exif
// segment (tests/fixtures/describe/jpeg-phone.jpg: where it was taken and which camera) comes back
// 1600 x 1200 with no Exif segment and nothing for the describe (/shared/strip-metadata.js) to
// say; a photo whose camera mark says "turn it a quarter" comes back standing up.
//
// Boots a browser, so it is left out of `just rig-tests` (scripts/test-discovery.json says why).
// Run: node --test scripts/tests/chat-data-saving-browser.test.js
// The browser and its server follow scripts/phone-web.js (127.0.0.1 only, a fresh profile in the
// temp folder, every process gone at the end). HOS_WEB_DIR is not read: it serves this checkout.
//
// Seen red 2026-11-30 against a shrinkPicture that sent the original's bytes ("the location tag is
// gone" failed: the Exif segment was still there). Red again on main 2026-12-09 (BUG-477): Chromium's
// canvas puts its own colour profile (Skia's sRGB, copyright Google) in every JPEG it saves, and the
// describe called it "Other hidden details"; the copy now goes through the strip.
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));

/** The Exif segment (APP1, its marker and length included) of a JPEG. */
function app1Of(jpeg) {
  let i = 2;
  while (i + 4 <= jpeg.length && jpeg[i] === 0xFF) {
    const len = jpeg.readUInt16BE(i + 2);
    if (jpeg[i + 1] === 0xE1) return jpeg.subarray(i, i + 2 + len);
    i += 2 + len;
  }
  throw new Error('no Exif segment');
}

/** An Exif segment holding only the camera's "this way up" mark. */
function orientationSegment(o) {
  const tiff = Buffer.from([0x4D, 0x4D, 0, 0x2A, 0, 0, 0, 8, 0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, o, 0, 0, 0, 0, 0, 0]);
  const payload = Buffer.concat([Buffer.from('Exif\0\0', 'binary'), tiff]);
  const head = Buffer.from([0xFF, 0xE1, 0, 0]);
  head.writeUInt16BE(payload.length + 2, 2);
  return Buffer.concat([head, payload]);
}

/** Run in the page: load the two scripts, make each photo, shrink it, and say what came back. */
async function IN_PAGE(arg) {
  const load = (src) => new Promise((ok, bad) => { const s = document.createElement('script'); s.src = src; s.onload = ok; s.onerror = () => bad(new Error(src)); document.head.appendChild(s); });
  await load('/shared/strip-metadata.js');
  await load('/chat/chat-data-saving.js');
  const b64 = (s) => Uint8Array.from(atob(s), (c) => c.charCodeAt(0));
  async function jpeg(w, h) {
    const c = new OffscreenCanvas(w, h);
    const g = c.getContext('2d');
    const img = g.createImageData(w, h);
    for (let i = 0; i < img.data.length; i += 4) {
      const p = i / 4;
      const grain = (p * 2654435761 >>> 13) & 31;
      img.data[i] = ((p % w) * 200 / w) + grain; img.data[i + 1] = (Math.floor(p / w) * 200 / h) + grain; img.data[i + 2] = 90 + grain; img.data[i + 3] = 255;
    }
    g.putImageData(img, 0, 0);
    return new Uint8Array(await (await c.convertToBlob({ type: 'image/jpeg', quality: 0.95 })).arrayBuffer());
  }
  const withSegment = (j, seg) => { const o = new Uint8Array(j.length + seg.length); o.set(j.subarray(0, 2), 0); o.set(seg, 2); o.set(j.subarray(2), 2 + seg.length); return o; };
  const has = (b, t) => { const n = [...t].map((ch) => ch.charCodeAt(0)); for (let i = 0; i + n.length <= b.length; i++) { let ok = true; for (let k = 0; k < n.length; k++) if (b[i + k] !== n[k]) { ok = false; break; } if (ok) return true; } return false; };
  const out = {};
  const photo = withSegment(await jpeg(4000, 3000), b64(arg.exif));
  out.originalSays = HosStrip.describe(photo, 'IMG_0001.JPG').details.length;
  const p = await HosDataSaving.shrinkPicture(new File([photo], 'IMG_0001.JPG', { type: 'image/jpeg' }));
  const bytes = new Uint8Array(await p.file.arrayBuffer());
  const back = await createImageBitmap(p.file);
  Object.assign(out, { width: p.width, height: p.height, drawnW: back.width, drawnH: back.height, name: p.file.name, type: p.file.type, size: bytes.length, wasSize: photo.length, exif: has(bytes, 'Exif'), icc: has(bytes, 'ICC_PROFILE'), says: HosStrip.describe(bytes, p.file.name).details.length });
  const side = withSegment(await jpeg(3000, 2000), b64(arg.turn));
  const q = await HosDataSaving.shrinkPicture(new File([side], 'side.jpg', { type: 'image/jpeg' }));
  out.side = [q.width, q.height];
  return out;
}

test('a phone photo goes at phone size without where it was taken, in a real browser', async () => {
  const exif = app1Of(fs.readFileSync(path.join(ROOT, 'tests', 'fixtures', 'describe', 'jpeg-phone.jpg'))).toString('base64');
  const turn = orientationSegment(6).toString('base64');
  const server = await PW.serve();
  const browser = await PW.openBrowser();
  assert.ok(browser, 'a Chromium browser to run in (Chrome or Edge; HOS_BROWSER names another)');
  try {
    const origin = `http://127.0.0.1:${server.address().port}`;
    const { targetInfos } = await browser.cdp('Target.getTargets');
    const target = targetInfos.find((t) => t.type === 'page');
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId: target.targetId, flatten: true });
    await browser.cdp('Page.enable', {}, sessionId);
    await browser.cdp('Runtime.enable', {}, sessionId);
    await browser.cdp('Page.navigate', { url: origin + '/robots.txt' }, sessionId);
    await new Promise((r) => setTimeout(r, 500));
    const r = await PW.run(browser.cdp, sessionId, IN_PAGE, { exif, turn });
    assert.ok(r.originalSays > 0, 'test setup: the original says where it was taken');
    assert.strictEqual(r.exif, false, 'the location tag is gone: no Exif segment');
    assert.strictEqual(r.icc, false, "the browser's own colour profile is gone too (BUG-477)");
    assert.strictEqual(r.says, 0, 'nothing hidden for the describe to say');
    assert.deepStrictEqual([r.width, r.height, r.drawnW, r.drawnH], [1600, 1200, 1600, 1200], 'its longest side is 1600');
    assert.deepStrictEqual([r.name, r.type], ['IMG_0001.jpg', 'image/jpeg']);
    assert.ok(r.size * 4 < r.wasSize, `a small part of the original: ${r.size} of ${r.wasSize}`);
    assert.strictEqual(r.side[1], 1600, 'a photo taken sideways arrives standing up');
    assert.ok(r.side[0] < r.side[1], `standing up: ${r.side}`);
  } finally {
    if (browser) await browser.close();
    server.close();
  }
});
