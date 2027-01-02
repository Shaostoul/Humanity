// A thing's spec sheet on the website (web/shared/spec-sheet.js, docs/design/spec-sheets.md, rung 1), as the desktop's
// (src/gui/widgets/spec_sheet_tests.rs): the mothership's, opened from the Colony page. That its numbers are the app's
// is crates/humanity-systems/src/ship_sheet_tests.rs, which writes web/shared/sheets/.
//
//   node --test scripts/tests/spec-sheet-web.test.js
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const ROOT = path.join(__dirname, '..', '..');
const { value } = require(path.join(ROOT, 'web', 'shared', 'spec-sheet.js'));
const MV = require(path.join(ROOT, 'web', 'shared', 'model-view.js'));
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const { findBrowser } = require(path.join(ROOT, 'scripts', 'browser-webrtc.js'));
const skip = findBrowser() ? false : 'no Chrome, Edge or Chromium installed';
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const SHEET = JSON.parse(fs.readFileSync(path.join(ROOT, 'web', 'shared', 'sheets', 'ship.json'), 'utf8'));
const word = (key) => key.split('.').reduce((o, k) => o && o[k], EN);
const t = (key, vars) => String(word(key)).replace(/\{\{(\w+)\}\}/g, (_, k) => vars[k]);

test('1. every row says its number in words, with nothing left to fill in', () => {
  const rows = SHEET.groups.flatMap((g) => g.rows);
  assert.ok(rows.length > 20, rows.length + ' rows');
  for (const r of rows) {
    for (const key of [r.label, r.hint, r.name || r.unit]) assert.strictEqual(typeof word(key), 'string', 'no words for ' + key);
    assert.doesNotMatch(value(r, t), /\{\{|undefined|null|NaN/, r.label);
  }
});

test('2. the website reads the model the app wrote: the hull as long as the sheet says, the leaves 31 km across', () => {
  const file = fs.readFileSync(path.join(ROOT, 'web', 'shared', 'sheets', 'ship.glb'));
  const model = MV.parseModel('sheet.glb', file.buffer.slice(file.byteOffset, file.byteOffset + file.byteLength));
  // The hull is what lies within 2.4 km of the middle line; the open armor and the leaves stand out farther, and before the bow.
  const at = model.positions;
  let [bow, stern] = [-Infinity, Infinity];
  for (let i = 0; i < at.length; i += 3) {
    if (Math.hypot(at[i + 1], at[i + 2]) < 2400) [bow, stern] = [Math.max(bow, at[i]), Math.min(stern, at[i])];
  }
  const long = (bow - stern) / 1000;
  const said = Number(SHEET.groups[0].rows.find((r) => r.label === 'sheets.ship.length').n);
  assert.ok(Math.abs(long - said) < 0.01, `the hull is ${long} km long, the sheet says ${said}`);
  const across = (model.bounds.max[1] - model.bounds.min[1]) / 1000;
  assert.ok(across > 29 && across < 33, `the leaves are ${across} km across (GitHub issue 220: they were not on it)`);
});

/** Run in the page: open the sheet and use it, the way a person does. */
async function USE() {
  const until = async (what, ready) => {
    for (let i = 0; i < 2400; i++) {
      const got = ready();
      if (got) return got;
      await new Promise((r) => setTimeout(r, 50));
    }
    throw new Error('never came: ' + what);
  };
  const $ = (s) => document.querySelector(s);
  const button = await until('the button', () => { const b = $('#colony-sheet:not([hidden]) button'); return b && $('#game-cards').children.length ? b : null; });
  const open = HosModelView.open;
  let view = null;
  HosModelView.open = (...a) => (view = open(...a));
  button.focus();
  button.click();
  const canvas = await until('the ship', () => { const c = $('.spec-sheet canvas'); return c && c.style.display === 'block' && c.width > 1 ? c : $('.model-view-message') && /3D/.test($('.model-view-message').textContent) ? 'no graphics' : null; });
  await until('the rows', () => $('.spec-sheet-row'));
  const rows = () => document.querySelectorAll('.spec-sheet-row').length;
  const box = (s) => $(s).getBoundingClientRect();
  const out = { short: rows(), graphics: canvas !== 'no graphics' };
  const panel = box('.spec-sheet-panel'), picture = box('.spec-sheet-picture'), list = box('.spec-sheet-rows');
  out.inside = panel.left >= 0 && panel.right <= innerWidth && panel.top >= 0 && panel.bottom <= innerHeight;
  out.beside = picture.right <= list.left;
  out.over = picture.bottom <= list.top + 1;
  out.wide = $('.spec-sheet-rows').scrollWidth - $('.spec-sheet-rows').clientWidth;
  if (out.graphics) {
    const before = view.camera().yaw;
    canvas.focus();
    canvas.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true, cancelable: true }));
    out.turned = document.activeElement === canvas && view.camera().yaw !== before;
  }
  $('.spec-sheet-rows > .hos-button').click();
  out.long = rows();
  document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
  out.closed = !$('.spec-sheet') && document.activeElement === button;
  return out;
}

test('3. drawn: the button opens it, the model beside or over the rows, an arrow key turns it, Escape closes it', { skip }, async () => {
  const server = await PW.serve(), browser = await PW.openBrowser(), said = {};
  try {
    await Promise.all([[1920, 1080], [412, 915]].map(async ([width, height]) => {
      const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
      const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
      await browser.cdp('Page.enable', {}, sessionId);
      await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: width < 800 }, sessionId);
      const loaded = new Promise((r) => setTimeout(r, 1500));
      await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/colony` }, sessionId);
      await loaded;
      said[width] = await PW.run(browser.cdp, sessionId, USE);
    }));
  } finally { await browser.close(); server.close(); }
  const all = SHEET.groups.flatMap((g) => g.rows);
  for (const [width, got] of Object.entries(said)) {
    const at = `at ${width}: ${JSON.stringify(got)}`;
    assert.strictEqual(got.short, all.filter((r) => !r.more).length, 'the short list ' + at);
    assert.strictEqual(got.long, all.length, 'every row ' + at);
    assert.ok(got.inside && got.closed && got.wide <= 0, at);
    assert.ok(width > 800 ? got.beside : got.over, 'the model and the rows ' + at);
    if (got.graphics) assert.ok(got.turned, 'an arrow key turned nothing ' + at);
  }
});
