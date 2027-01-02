// The website's Humanity, Mission, Roadmap, Devlog, Rules and Laws look like the app's (2026-12-22,
// docs/design/web-native-parity.md, rung 4). The three pairs share a button in Society's corner since the
// folds (navigation-redesign.md 13.23), so they are seen side by side; each had its own headings, bold
// letters, pills and column. Mission's and Rules' words are held by mission-web and rules-web.test.js.
//
// Run: node --test scripts/tests/society-look-web.test.js
//
// What it proves:
//  1. Each page is in the shared frame, on the shared widgets, with nothing bold; and the drop-down and the
//     progress bar are theme.css's on every page that has one, not a copy.
//  2. On the screen each page's title, words and cards have the app's sizes, colours and column
//     (src/gui/pages/humanity.rs, mission.rs, roadmap.rs, devlog.rs, rules.rs, laws.rs).
//  3. The keyboard stays: folding a theme, filtering the Roadmap, choosing a kind and a category of law.
//  4. A law nobody has checked, where a mistake costs liberty or life, never shows its summary, shut or open.
//  5. A phone holds each page, and each of the Rules' powers is a card there that says who and whether it
//     can be undone.
//
// 2 to 5 run the pages in a headless browser and skip, saying so, where there is none. CI has one.
// HOS_WEB_DIR points 1 at another copy of web/ (used to see it red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const read = (...p) => fs.readFileSync(path.join(WEB, ...p), 'utf8').replace(/\r\n/g, '\n');
const PAGES = ['humanity', 'mission', 'roadmap', 'devlog', 'rules', 'laws'];
const LAWS = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'laws', 'laws.json'), 'utf8'));

// Seen red 2026-12-22 on the website before it (HOS_WEB_DIR): "humanity: the shared page frame".
test('each page has the shared frame and widgets, and nothing bold', () => {
  for (const p of PAGES) {
    const html = read('pages', p + '.html');
    assert.match(html, /id="page-app" class="hos-page dense column"/, p + ': the shared page frame');
    assert.doesNotMatch(html, /font-weight:\s*(500|600|700|800|900|bold)|<strong|<b[ >]/, p + ': nothing bold');
    for (const m of html.replace(/<!--[\s\S]*?-->/g, '').matchAll(/<(button|input|select) [^>]*>/g)) assert.match(m[0], /class="hos-(button|text|select)\b[\s\S]*data-i18n-tip=/, p + ': ' + m[0].slice(0, 90));
  }
  assert.doesNotMatch(read('shared', 'update-card.css'), /font-weight:\s*(500|600|700|800|900|bold)/, 'the update card');
});

// Seen red 2026-12-22 on the website before it (HOS_WEB_DIR): "egui's outline and the small size".
test('the drop-down and the progress bar are the shared ones wherever a page has one', () => {
  const css = read('shared', 'theme.css');
  assert.match(css, /\.hos-select \{[^}]*border: var\(--line-edge\) var\(--line-style\) var\(--text-muted\);[^}]*font-size: var\(--text-sm\);/, "egui's outline and the small size");
  assert.match(css, /\.hos-progress \{ height: 18px;[^}]*var\(--pill-radius\)/, 'widgets::progress_bar, 18 tall with round ends');
  for (const dir of ['pages', 'shared']) {
    for (const f of fs.readdirSync(path.join(WEB, dir)).filter((n) => /\.(html|js|css)$/.test(n))) {
      assert.doesNotMatch(read(dir, f), /\b(side|market|setting)-select\b|files-meter-fill|tier-progress-fill|ms-tile-bar/, f + ' has its own drop-down or bar');
    }
  }
});

let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** `page` at `width`, its server answers the test's own. Returns run(fn, arg) in the page. */
async function open(page, width) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  const release = (n, signed) => ({ id: n, version: '0.' + n + '.0', title: 'Update ' + n, at: Date.now() - n * 3600000, url: 'https://github.com/Shaostoul/Humanity/releases/tag/v0.' + n + '.0', signed });
  const answers = {
    '/api/civilization': {
      population: { total_members: 12, online_now: 3, new_this_week: 2 }, social: { total_dms: 0 }, activity: { most_active_channel: 'global', peak_online: 9 },
      infrastructure: { channels: 7, voice_channels: 1, projects: 4, total_messages: 40, messages_today: 5 },
      economy: { active_listings: 6, total_reviews: 0 }, resources: { total_tasks: 60, tasks_completed: 30, tasks_in_progress: 2, tasks_open: 28 },
    },
    '/api/releases': { releases: [release(3, true), release(2, false), release(1, false)], next: 1 },
  };
  const source = `(() => { const real = window.fetch, own = ${JSON.stringify(answers)};
    localStorage.setItem('hos_roadmap_list', '1'); // the Roadmap's list; its path: roadmap-path-web.test.js
    localStorage.setItem('humanity_place', 'silverdale'); // somebody who chose their place, so Laws has its laws: chosen-place-web.test.js
    window.fetch = (u, i) => { const p = new URL(u, location.href).pathname; return own[p] ? Promise.resolve(new Response(JSON.stringify(own[p]), { status: 200, headers: { 'content-type': 'application/json' } })) : real(u, i); }; })()`;
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/${page}` }, sessionId);
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  const ready = { humanity: '.hum-card', mission: '.ms-activity', roadmap: '.tier-header', devlog: ['.update-card', '.follow-bar a'], rules: '#server-operator-notices > span', laws: '.law-row' }[page];
  await run(async (sel) => { // each part comes with its own answer
    for (let i = 0; i < 1200 && ![].concat(sel).every((s) => document.querySelector(s)); i++) await new Promise((r) => setTimeout(r, 100));
    await document.fonts.ready;
    // What the checks read: an element's own look, the theme's sizes and colours, what is bold, the widest right edge.
    const probe = (css, prop) => { const p = document.createElement('p'); p.style.cssText = css; document.body.append(p); const v = getComputedStyle(p)[prop]; p.remove(); return v; };
    window.look = (s) => { const e = document.querySelector(s); if (!e) throw new Error('no ' + s); const c = getComputedStyle(e), r = e.getBoundingClientRect(); return { size: c.fontSize, hue: c.color, ground: c.backgroundColor, edge: c.borderTopColor, wide: Math.round(r.width), tall: Math.round(r.height), left: Math.round(r.left) }; };
    window.theme = () => ({
      size: Object.fromEntries(['sm', 'base', 'xl', '3xl'].map((n) => [n, probe(`font-size:var(--text-${n})`, 'fontSize')])),
      hue: Object.fromEntries(['text', 'text-secondary', 'text-muted', 'accent', 'text-on-accent', 'success', 'warning', 'info', 'danger', 'bg-card'].map((n) => [n, probe(`color:var(--${n})`, 'color')])),
    });
    window.bold = () => [...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth && e.textContent && parseInt(getComputedStyle(e).fontWeight, 10) > 400).map((e) => e.tagName + '.' + e.className);
    window.widest = () => Math.max(document.documentElement.scrollWidth, ...[...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth).map((e) => Math.ceil(e.getBoundingClientRect().right)));
    window.held = () => (document.activeElement === document.body ? 'nothing' : document.activeElement.textContent.trim());
  }, ready);
  return run;
}

// Seen red 2026-12-22 with the cards' names at the body size: "Humanity: the sizes".
test("Humanity's and Mission's titles, lines and cards have the app's sizes and colours", { skip }, async () => {
  const h = await (await open('humanity', 1280))(() => ({ ...theme(), title: look('h1'), badge: look('.hum-badge'), line: look('.hum-mission'), about: look('.hum-about'), name: look('.hum-name'), desc: look('.hum-desc'), icon: !!document.querySelector('.hum-badge svg'), bold: bold() }));
  assert.deepEqual([h.line.size, h.about.size, h.name.size, h.desc.size], [h.size.xl, h.size.sm, h.size.xl, h.size.base], 'Humanity: the sizes');
  assert.ok(Math.abs(parseFloat(h.title.size) - parseFloat(h.size['3xl']) * 1.3) < 0.1, 'Humanity: the title 1.3 times the title size');
  assert.deepEqual([h.line.hue, h.about.hue, h.name.hue, h.desc.hue], [h.hue.accent, h.hue['text-secondary'], h.hue.accent, h.hue['text-secondary']], 'Humanity: the colours');
  assert.deepEqual([h.badge.wide, h.badge.tall, h.badge.ground, h.icon], [36, 36, h.hue.accent, true], 'Humanity: the badge');
  assert.deepEqual(h.bold, [], 'Humanity: nothing bold');

  const m = await (await open('mission', 1280))(() => ({ ...theme(), start: look('.ms-accent'), head: look('.ms-accent h2'), quiet: look('.hos-card.soft'), words: look('.hos-card.soft p:not(.ms-vow)'), vow: look('.ms-vow'), chip: look('.ms-chips li'), tile: look('.ms-tile'), value: look('.ms-tile-value'), up: look('.ms-tile-trend'), bar: look('.hos-progress'), part: look('.hos-progress > *'), end: look('.ms-together'), icon: !!document.querySelector('.ms-badge svg'), bold: bold() }));
  assert.deepEqual([m.start.edge, m.head.hue, m.head.size], [m.hue.accent, m.hue.accent, m.size.xl], 'Mission: Start here edged and headed in the accent');
  assert.ok(m.start.wide < 700, 'Mission: Start here as wide as its words: ' + m.start.wide);
  assert.deepEqual([m.quiet.wide, m.quiet.edge, m.words.size, m.words.hue], [860, 'rgba(0, 0, 0, 0)', m.size.base, m.hue['text-secondary']], "Mission: the long words in the page's column, with no edge");
  assert.deepEqual([m.vow.size, m.vow.hue], [m.size.base, m.hue.text], "Mission: a card's first line in his own words, brighter");
  assert.deepEqual([m.chip.size, m.value.size, m.value.hue, m.up.hue], [m.size.sm, m.size['3xl'], m.hue.accent, m.hue.success], 'Mission: the chips and the live numbers');
  assert.deepEqual([m.bar.tall, m.part.ground, Math.round((m.part.wide / m.bar.wide) * 100)], [18, m.hue.accent, 50], 'Mission: half the tasks done, half the bar');
  assert.deepEqual([m.icon, m.bold], [true, []], 'Mission: its badge, and nothing bold');
});

// Seen red 2026-12-22 with the filters made anew at a press: "the keyboard stays on the filter".
test("the Roadmap and the Devlog have the app's sizes and colours, and the keyboard stays", { skip }, async () => {
  const r = await (await open('roadmap', 1280))(() => {
    const d = { ...theme(), title: look('h1'), intro: look('.rm-intro'), done: look('#overview-done'), bar: look('#overview-progress'), now: look('.rm-now h2'), place: look('.rm-place'), theme: look('.tier-header'), pct: look('.rm-pill.part'), item: look('.rm-open'), line: look('.rm-item .rm-line'), pill: look('.rm-pill.building'), lead: look('.rm-ver.lead'), first: look('#filter-bar > [aria-selected="true"]'), bold: bold() };
    const words = () => document.querySelectorAll('.rm-card:not(.rm-now) .rm-pill:not(.part)').length;
    const head = document.querySelector('.tier-header');
    d.all = words(); head.focus(); head.click();
    d.fold = [held(), head.getAttribute('aria-expanded'), head.closest('.rm-card').querySelectorAll('.rm-item').length, words() < d.all];
    const next = document.querySelector('[data-filter="next"]'); next.focus(); next.click();
    d.filter = [held(), next.getAttribute('aria-selected'), [...document.querySelectorAll('#tiers-container .rm-card:not(.rm-now) .rm-pill:not(.part)')].every((e) => e.classList.contains('next')), !!document.querySelector('.rm-recent')];
    return d;
  });
  assert.deepEqual([r.title.size, r.intro.size, r.done.size, r.now.size, r.theme.size, r.item.size, r.line.size], [r.size.xl, r.size.sm, r.size.sm, r.size.xl, r.size.xl, r.size.base, r.size.base], 'Roadmap: the sizes');
  assert.deepEqual([r.place.hue, r.pct.hue, r.pill.hue, r.line.hue, r.lead.hue], [r.hue.accent, r.hue.accent, r.hue.warning, r.hue['text-secondary'], r.hue.accent], 'Roadmap: the colours');
  assert.deepEqual([r.bar.tall, r.bar.wide, r.first.ground], [18, 480, r.hue.accent], "Roadmap: the app's bar, and All chosen");
  assert.deepEqual(r.fold, [r.fold[0], 'false', 0, true], 'a folded theme shows no items');
  assert.match(r.fold[0], /%$/, "the keyboard stays on the theme's title");
  assert.deepEqual(r.filter, ['Next', 'true', true, false], 'the keyboard stays on the filter, which shows that status alone');
  assert.deepEqual(r.bold, [], 'Roadmap: nothing bold');

  const d = await (await open('devlog', 1280))(() => ({ ...theme(), title: look('h1'), note: look('.devlog-note'), follow: look('.follow-bar a'), ver: look('.update-card-ver'), name: look('.update-card-title'), link: look('.update-card-link'), more: look('#devlog-more'), cards: document.querySelectorAll('.update-card').length, across: new Set([...document.querySelectorAll('.update-card')].map((e) => e.getBoundingClientRect().top)).size, bold: bold() }));
  assert.deepEqual([d.title.size, d.note.size, d.ver.size, d.name.size, d.link.size, d.more.size], [d.size.xl, d.size.sm, d.size.sm, d.size.base, d.size.sm, d.size.base], 'Devlog: the sizes');
  assert.deepEqual([d.note.hue, d.follow.hue, d.ver.hue, d.cards, d.across], [d.hue['text-muted'], d.hue.accent, d.hue.accent, 3, 1], 'Devlog: the colours, and three cards across');
  assert.deepEqual(d.bold, [], 'Devlog: nothing bold');
});

// Seen red 2026-12-22 with an unchecked law's summary in its row: "never its summary".
test("the Rules and the Laws have the app's sizes and colours; an unchecked law keeps its summary back", { skip }, async () => {
  const r = await (await open('rules', 1280))(() => ({ ...theme(), title: look('h1'), head: look('h2'), rule: look('.rule h3'), words: look('.rule p'), note: look('.updated'), hard: look('.callout.hard'), bar: getComputedStyle(document.querySelector('.callout.hard')).borderLeftColor, gap: getComputedStyle(document.querySelector('.callout:not(.hard)')).borderLeftColor, table: look('.powers td'), who: look('.powers-head').wide, bold: bold() }));
  assert.deepEqual([r.title.size, r.head.size, r.rule.size, r.words.size, r.note.size, r.table.size], [r.size.xl, r.size.xl, r.size.base, r.size.base, r.size.sm, r.size.sm], 'Rules: the sizes');
  assert.deepEqual([r.rule.hue, r.words.hue, r.note.hue, r.bar, r.gap], [r.hue.text, r.hue['text-muted'], r.hue['text-muted'], r.hue.danger, r.hue.warning], 'Rules: the colours');
  assert.deepEqual([r.head.wide, r.hard.wide, r.who, r.bold], [860, 860, 0, []], "Rules: the page's one column (theme.ron column_width), the table's own heads, nothing bold");

  const gated = LAWS.rules.filter((x) => x.risk_class === 'liberty_or_life' && !(x.verified && x.verified.on));
  assert.ok(gated.length >= 2, 'laws.json has laws nobody has checked');
  const l = await (await open('laws', 1280))((secret) => {
    const d = { ...theme(), title: look('h1'), warn: look('#laws-warning'), where: look('.laws-where'), box: look('#laws-search'), place: look('.jur-header'), kind: look('.kind-chip.base'), real: look('.kind-chip.real'), name: look('.law-title'), cat: look('.law-cat'), start: look('.law-preview'), bold: bold() };
    const tab = (sel, i) => { const b = document.querySelectorAll(sel + ' > [role="tab"]')[i]; b.focus(); b.click(); return [held(), b.getAttribute('aria-selected'), document.querySelectorAll('.law-row').length]; };
    const all = document.querySelectorAll('.law-row').length;
    d.said = document.getElementById('laws-warning').innerText;
    d.rows = [document.getElementById('laws-filters').offsetHeight];
    document.getElementById('laws-filter').click();
    d.rows.push(document.getElementById('laws-filters').offsetHeight > 20);
    document.querySelectorAll('.law-row').forEach((e) => { e.open = true; });
    const text = document.getElementById('laws-list').textContent;
    d.leaks = secret.filter((s) => text.includes(s));
    d.shown = document.querySelectorAll('.law-gated').length;
    d.kinds = [all, tab('#laws-kind-tabs', 2), document.querySelectorAll('.kind-chip.base').length];
    d.rows.push(document.getElementById('laws-filters').offsetHeight);
    document.getElementById('laws-filter').click();
    d.cats = [tab('#laws-categories', 1)];
    document.getElementById('laws-filter').click();
    d.cats.push(tab('#laws-categories', 1));
    document.getElementById('laws-show-all').click();
    d.back = [held(), document.querySelectorAll('.law-row').length];
    const q = document.getElementById('laws-search'); q.value = 'no law says this'; q.dispatchEvent(new Event('input', { bubbles: true }));
    d.none = document.getElementById('laws-list').textContent;
    return d;
  }, gated.map((x) => x.summary));
  assert.deepEqual([l.title.size, l.warn.size, l.place.size, l.name.size, l.cat.size, l.start.size, l.kind.size], [l.size.xl, l.size.sm, l.size.base, l.size.base, l.size.sm, l.size.sm, l.size.sm], 'Laws: the sizes');
  assert.match(l.said, /^Summaries, not the law itself, and not legal advice\./, 'Laws: the warning always stands there');
  assert.deepEqual([l.warn.hue, l.kind.hue, l.real.hue, l.name.hue, l.cat.hue, l.start.hue], [l.hue.text, l.hue.accent, l.hue.success, l.hue.text, l.hue['text-muted'], l.hue['text-secondary']], 'Laws: the colours');
  assert.ok(l.where.wide < 700, 'Laws: Your place as wide as its words: ' + l.where.wide);
  assert.equal(l.box.wide, 280, 'Laws: the search box');
  assert.deepEqual(l.leaks, [], 'an unchecked law where a mistake costs liberty or life: never its summary');
  assert.ok(l.shown >= 2, 'it says why instead');
  assert.deepEqual([l.kinds[1][0], l.kinds[1][1], l.kinds[1][2] < l.kinds[0], l.kinds[2]], ['Filter: Real laws', 'true', true, 0], 'a kind shows that kind alone, and the button that names it has the keyboard');
  assert.deepEqual(l.rows, [0, true, 0], 'no filter in the way until Filter is pressed (2027-01-01), and choosing one closes them');
  assert.deepEqual(l.back, ['Filter', l.kinds[0]], 'Show all takes them off');
  assert.deepEqual([l.cats[0][0], l.cats[0][1], l.cats[0][2] < l.kinds[1][2], l.cats[1]], ['Filter: Real laws, ' + LAWS.categories[0], 'true', true, ['Filter: Real laws', 'false', l.kinds[1][2]]], 'a category chosen again is let go');
  assert.ok(l.none.length > 5 && !/undefined/.test(l.none), 'nothing found says so');
  assert.deepEqual(l.bold, [], 'Laws: nothing bold');
});

// Seen red 2026-12-22 with the powers left a table: "a power is a card".
test('a phone holds each page, and each power is a card that says who and whether it can be undone', { skip }, async () => {
  for (const p of PAGES) {
    const run = await open(p, 412);
    const wide = await run(() => { document.querySelectorAll('details').forEach((e) => { e.open = true; }); return widest(); });
    assert.ok(wide <= 413, p + ' within the phone: ' + wide);
    if (p !== 'rules') continue;
    const card = await run(() => { const row = document.querySelector('.powers tbody tr'); return { shown: getComputedStyle(row).display, words: row.innerText.replace(/\s+/g, ' ') }; });
    assert.equal(card.shown, 'block', 'a power is a card');
    assert.match(card.words, /^Kick Who: Moderator .* Reversible: Yes/, 'which says who and whether it can be undone');
  }
});
