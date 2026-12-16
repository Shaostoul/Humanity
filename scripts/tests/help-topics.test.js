// Every page has its help written (2026-12-16): data/help/topics.json is the guidance both apps show
// for the page you are on (the desktop's Menu > Help, src/gui/pages/menu/mod.rs `help_chapter`, and
// the website's help panel in web/shared/shell.js and its Menu page, web/pages/menu-app.js). Until
// this date only 13 of about 45 pages had any, and the rest said "Nothing is written about that page
// yet" on both apps.
//
// Run: node --test scripts/tests/help-topics.test.js
//
// What it proves:
//  1. Every page in data/gui/navigation.json that is built (a category, an item without `new` or a
//     `new` one the website has, or an `outside` entry with words of its own) has at least one topic on the desktop, by the same rule
//     src/gui/widgets/help_modal.rs `topics_for_page` uses (the page's name lower-cased, or its
//     `native_pages` alias), and on the website, by its address. NOT_WRITTEN_YET lists the pages
//     still without; it may only shrink: a page taken off it must have its topic.
//  2. Every topic a page names exists, and every alias points at a route that has topics (the
//     desktop's own test, `every_native_page_alias_points_at_real_topics`, holds the same rule).
//  3. Every topic has a title and at least one paragraph, and no paragraph uses an em dash
//     (CLAUDE.md's writing style; the words people read).

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const HELP = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'help', 'topics.json'), 'utf8'));
const NAV = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'gui', 'navigation.json'), 'utf8'));
const DISPATCH = fs.readFileSync(path.join(ROOT, 'src', 'gui', 'dispatch.rs'), 'utf8');

/** Pages whose help is not written yet: the list only shrinks. */
const NOT_WRITTEN_YET = new Set(['web /ops', 'web /widgets', 'web /download']);

/** The desktop page id (`page` in navigation.json) to its GuiPage variant name, read from dispatch.rs `page_id`. */
function variants() {
  const map = new Map();
  for (const m of DISPATCH.matchAll(/GuiPage::(\w+)\s*=>\s*"(\w+)"/g)) map.set(m[2], m[1]);
  return map;
}

function entries() {
  const out = [];
  for (const c of NAV.categories) {
    out.push(c);
    for (const i of c.items || []) if (!i.new) out.push(i);
    // A planned (`new`) page the website already has: its website half needs help too.
    for (const i of c.items || []) if (i.new && typeof i.web === 'string') out.push({ ...i, page: null });
  }
  for (const o of NAV.outside || []) if (o.label) out.push(o);
  return out;
}

function hasTopics(route) {
  const ids = HELP.pages[route] || [];
  return ids.some((id) => HELP.topics[id]);
}

test('every built page has help on the desktop and on the website', () => {
  const v = variants();
  const missing = [];
  const covered = new Set();
  for (const e of entries()) {
    if (e.page && e.page !== 'none' && !e.web_only) {
      const name = v.get(e.page);
      assert.ok(name, `navigation.json page \`${e.page}\` (entry ${e.id}) is not in dispatch.rs page_id`);
      const route = (HELP.native_pages || {})[name] || '/' + name.toLowerCase();
      const who = 'desktop ' + name;
      if (hasTopics(route)) covered.add(who);
      else if (!NOT_WRITTEN_YET.has(who)) missing.push(`${who} (route ${route})`);
    }
    if (typeof e.web === 'string') {
      const route = e.web.split('#')[0];
      const who = 'web ' + route;
      if (hasTopics(route)) covered.add(who);
      else if (!NOT_WRITTEN_YET.has(who)) missing.push(who);
    }
  }
  assert.deepStrictEqual(missing, [], 'pages with no help topic: write one in data/help/topics.json');
  const stale = [...NOT_WRITTEN_YET].filter((w) => covered.has(w));
  assert.deepStrictEqual(stale, [], 'these have help now: take them off NOT_WRITTEN_YET');
});

test('every topic a page names exists, and every alias has topics', () => {
  for (const [route, ids] of Object.entries(HELP.pages)) {
    for (const id of ids) assert.ok(HELP.topics[id], `pages["${route}"] names topic "${id}", which is not in topics`);
  }
  for (const [page, route] of Object.entries(HELP.native_pages || {})) {
    assert.ok(hasTopics(route), `native_pages.${page} -> ${route}, which has no topic`);
  }
});

test('every topic has a title and words, written without em dashes', () => {
  for (const [id, t] of Object.entries(HELP.topics)) {
    assert.ok(typeof t.title === 'string' && t.title.length, `topic ${id} has no title`);
    assert.ok(Array.isArray(t.body) && t.body.length, `topic ${id} has no paragraphs`);
    for (const p of t.body) assert.ok(!p.includes('—'), `topic ${id} has an em dash: ${p.slice(0, 60)}`);
  }
});
