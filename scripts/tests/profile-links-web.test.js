// A person's links and their "I'm live", the website's half (2026-11-29,
// docs/design/stream-live-status.md, BUG-436): web/shared/profile-links.js, the twin of
// crates/humanity-protocol/src/profile_links.rs.
//
// Run: node --test scripts/tests/profile-links-web.test.js
//
// What it proves: the website gives every answer of the shared fixture
// scripts/tests/fixtures/profile-links-v1.json (refusals, generated limits, which site an address
// belongs to, the link a typed name makes, when "I'm live" shows, how links split into the public
// and the friends set) against the shipped data/social/sites.json, the same rows the Rust
// `the_shared_fixture_holds` and `the_sites_file_reads_and_recognises_addresses` read; that its
// limits are the Rust constants (read out of the .rs files, the profile-copy-web.test.js way); and
// that every icon the sites file names is one web/shared/icons.js draws.
//
// HOS_WEB_DIR points the checks at another copy of web/ (used to see each one red).
//
// RED EVIDENCE (2026-11-29): with the "live_without_stream" check taken out of refusal(), "every
// refusal of the fixture" failed on the row {"links":[{"url":"https://example.org"}],"live":...}
// (null against 'live_without_stream'); with hostOf() not lower-casing the host, "which site an
// address belongs to" failed on https://TWITCH.TV/ann (null against 'twitch'). (Keeping a leading
// "www." fails nothing: www.twitch.tv is under twitch.tv, so the subdomain rule finds it anyway.)
// The critic's review (2026-11-29), each broken in a copy of web/ (HOS_WEB_DIR): with scan() never
// marking a repeated key, the row {"links":[{"url":"javascript:alert(1)"}],"links":[...]} was kept;
// with the live literal allowed any digits, dots and exponents, "live":0 was kept; with the ASCII
// rule taken out, https://аpple.com/x (a Cyrillic "а") was kept; with mergeThree taking this
// device's whole list, "the critic's case" (Facebook moved to friends only elsewhere) failed; with
// liveAhead allowing a day, the hour-ahead rows of live_shown and live_ahead failed. The second
// critic's review (2026-11-29): against the mergeThree that took a link's place as one setting,
// "the second critic's case" of merge_three failed (Twitch public again, the move to friends only
// undone by the stream mark).

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const REPO = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(REPO, 'web');
const L = require(path.join(WEB, 'shared', 'profile-links.js'));
const FX = JSON.parse(fs.readFileSync(path.join(REPO, 'scripts', 'tests', 'fixtures', 'profile-links-v1.json'), 'utf8'));
const SITES_TEXT = fs.readFileSync(path.join(REPO, 'data', 'social', 'sites.json'), 'utf8');
const RUST_LINKS = fs.readFileSync(path.join(REPO, 'crates', 'humanity-protocol', 'src', 'profile_links.rs'), 'utf8');
const RUST_COPY = fs.readFileSync(path.join(REPO, 'crates', 'humanity-protocol', 'src', 'profile_copy.rs'), 'utf8');

/** A Rust `pub const NAME: ... = <value>;` as a number: products of numbers and other constants. */
function rustNumber(name) {
  const src = new RegExp(`pub const ${name}:`).test(RUST_LINKS) ? RUST_LINKS : RUST_COPY;
  const m = src.match(new RegExp(`pub const ${name}: [^=]+= ([^;]+);`));
  assert.ok(m, `a Rust file defines ${name}`);
  const v = m[1].trim().replace(/^crate::profile_copy::/, '');
  return v.split('*').map((t) => t.trim()).reduce((acc, t) => acc * (/^[0-9_]+$/.test(t) ? Number(t.replace(/_/g, '')) : rustNumber(t)), 1);
}

/** A set of `links` links, each `url` (or an address of `url_bytes` bytes), as a generated row asks. */
function generated(row) {
  let url = row.url;
  if (typeof row.url_bytes === 'number') {
    const head = 'https://a.example/';
    url = head + 'x'.repeat(row.url_bytes - head.length);
  }
  return L.toText({ links: Array.from({ length: row.links }, () => ({ url, stream: false })), live: null });
}

test('the limits are the relay\'s, and the fixture names them', () => {
  for (const [name, key] of [
    ['LINKS_MAX_BYTES', 'links_max_bytes'], ['LINK_MAX_BYTES', 'link_max_bytes'], ['LINKS_MAX_COUNT', 'links_max_count'],
    ['LIVE_SHOWN_FOR_MS', 'live_shown_for_ms'], ['LIVE_MAX_AHEAD_MS', 'live_max_ahead_ms'], ['LIVE_MAX', 'live_max'],
  ]) {
    const rust = rustNumber(name);
    assert.equal(L[name], rust, `${name} is the Rust constant`);
    assert.equal(L[name], FX.limits[key], `${name} is the fixture's ${key}`);
  }
});

test('every refusal of the fixture, and every generated limit', () => {
  for (const [text, want] of FX.refusals) {
    assert.equal(L.refusal(text), want, `refusal of ${JSON.stringify(text)}`);
  }
  for (const row of FX.generated_refusals) {
    assert.equal(L.refusal(generated(row)), row.want, row.about);
  }
});

test('which site an address belongs to, and the link a typed name makes', () => {
  const sites = L.parseSites(SITES_TEXT);
  assert.ok(sites.some((s) => s.id === 'twitch' && s.stream), 'Twitch is a stream site');
  for (const [url, want] of FX.site_for) {
    const s = L.siteFor(url, sites);
    assert.equal(s ? s.id : null, want, `the site of ${url}`);
  }
  for (const [id, typed, want] of FX.make_link) {
    const site = sites.find((s) => s.id === id) || null;
    assert.ok(id === '' || site, `the fixture names a site the file has: ${id}`);
    const got = L.makeLink(site, typed);
    assert.equal(got.url || got.refusal, want, `${JSON.stringify(typed)} with ${JSON.stringify(id)}`);
  }
  assert.throws(() => L.parseSites('{"sites":[{"id":"a","name":"A","icon":"globe","hosts":["a.ex"]},{"id":"a","name":"B","icon":"globe","hosts":["b.ex"]}]}'), /twice/, 'two sites with one id');
  assert.throws(() => L.parseSites('{"sites":[{"id":"a","name":"A","icon":"globe","hosts":["a.ex"],"link":"https://a.ex/me"}]}'), /handle/, 'a link with no {handle}');
  assert.throws(() => L.parseSites('{"sites":[{"id":"a","name":"A","icon":"globe","hosts":[]}]}'), /host/, 'a site with no host');
});

test('when "I\'m live" shows, and how links split into the two sets', () => {
  for (const [at, now, want] of FX.live_shown) {
    assert.equal(L.liveShown(at, now), want, `live ${at} at ${now}`);
  }
  for (const c of FX.split) {
    const { public: pub, friends } = L.split(c.links, c.live);
    assert.equal(L.toText(pub), c.public, c.about);
    assert.equal(L.toText(friends), c.friends, c.about);
    assert.equal(L.refusal(L.toText(pub)), null, `a split set is one a server keeps: ${c.about}`);
    assert.equal(L.refusal(L.toText(friends)), null, `a split set is one a server keeps: ${c.about}`);
  }
});

test('an hour ahead, a link in both sets, and two devices\' edits put together link by link', () => {
  for (const [live, now, want] of FX.live_ahead) {
    assert.equal(L.liveAhead(live, now), want, `live ${live} ahead of ${now}`);
  }
  for (const [pub, friends, want] of FX.both_refusal) {
    assert.equal(L.bothRefusal(pub, friends), want, `${pub} with ${friends}`);
  }
  for (const c of FX.merge_three) {
    assert.deepEqual(L.mergeThree(c.base, c.local, c.other), c.want, c.about);
  }
});

test('a set round-trips, join gives back each link with its choice, and a bad text reads as empty', () => {
  const pairs = [[{ url: 'https://twitch.tv/ann', stream: true }, false], [{ url: 'https://example.org', stream: false }, true]];
  const { public: pub, friends } = L.split(pairs, 1764400000000);
  assert.deepEqual(L.parse(L.toText(pub)), pub);
  assert.deepEqual(L.parse(L.toText(friends)), friends);
  const back = L.join(L.parse(L.toText(pub)), L.parse(L.toText(friends)));
  assert.deepEqual(back.pairs, pairs);
  assert.equal(back.live, 1764400000000);
  for (const bad of ['', 'not json', '{"github":"ann"}', '{"links":[{"url":"http://a.example"}]}', undefined]) {
    assert.deepEqual(L.parse(bad), { links: [], live: null }, `${JSON.stringify(bad)} reads as no links`);
  }
  // The Rust key order (links before live, url before stream), whatever order the set was built in.
  assert.equal(L.toText({ live: 5, links: [{ stream: true, url: 'https://a.example' }] }), '{"links":[{"url":"https://a.example","stream":true}],"live":5}');
});

test('every icon the sites file names is one the website draws', () => {
  const icons = fs.readFileSync(path.join(WEB, 'shared', 'icons.js'), 'utf8');
  for (const s of L.parseSites(SITES_TEXT)) {
    const drawn = new RegExp(`^\\s+'?${s.icon.replace(/[-]/g, '\\-')}'?:\\s*'`, 'm').test(icons);
    assert.ok(drawn, `${s.id}'s icon "${s.icon}" is in web/shared/icons.js`);
  }
});
