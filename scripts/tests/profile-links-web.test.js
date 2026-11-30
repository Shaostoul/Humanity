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
// that every icon the sites file names is one web/shared/icons.js draws; and the real logos
// (2026-11-29): each link's mark and words against the fixture's `marks` rows, every tile and mark
// one size (the sites file's logo_tile, the desktop's too), and the logos folder holding exactly the
// files the sites file names, each shapes only.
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
  const sites = L.parseSites(SITES_TEXT).sites;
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
  const T = '{"logo_tile":{"tile_px":36,"glyph_px":30,"color":"#FFFFFF"},';
  assert.throws(() => L.parseSites(T + '"sites":[{"id":"a","name":"A","icon":"globe","hosts":["a.ex"]},{"id":"a","name":"B","icon":"globe","hosts":["b.ex"]}]}'), /twice/, 'two sites with one id');
  assert.throws(() => L.parseSites(T + '"sites":[{"id":"a","name":"A","icon":"globe","hosts":["a.ex"],"link":"https://a.ex/me"}]}'), /handle/, 'a link with no {handle}');
  assert.throws(() => L.parseSites(T + '"sites":[{"id":"a","name":"A","icon":"globe","hosts":[]}]}'), /host/, 'a site with no host');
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
  for (const s of L.parseSites(SITES_TEXT).sites) {
    const drawn = new RegExp(`^\\s+'?${s.icon.replace(/[-]/g, '\\-')}'?:\\s*'`, 'm').test(icons);
    assert.ok(drawn, `${s.id}'s icon "${s.icon}" is in web/shared/icons.js`);
  }
});

// ── The real logos (2026-11-29, docs/reference/findings/2026-11-29-brand-logos-for-profile-links.md) ──
//
// RED EVIDENCE (2026-11-29), each broken in a copy of web/ (HOS_WEB_DIR): with the paths check taken
// out of mark(), "each link gets the mark its brand allows" failed on https://www.youtube.com/watch?v=abc
// (actual 'youtube', expected null: the logo drawn on a video); with tileHtml writing the mark at the
// tile's size, "every tile is the same size" failed ("twitch's mark is 30px, not width:36px;..."); with
// rowLabel ignoring no_name, the row https://www.facebook.com/profile.php?id=4 said 'Facebook'
// (expected '').

const BRANDS = path.join(REPO, 'assets', 'icons', 'brands');

test('each link gets the mark its brand allows, and the words beside it (the shared fixture\'s marks)', () => {
  const file = L.parseSites(SITES_TEXT);
  assert.ok(FX.marks.length >= 20, 'the fixture has its rows');
  for (const r of FX.marks) {
    const site = L.siteFor(r.url, file.sites);
    const m = L.mark(r.url, site, file.logoTile);
    assert.equal(m.logo ? m.logo.slug : null, r.logo, `the logo of ${r.url}`);
    assert.equal(m.logo ? null : m.icon, r.icon, `the neutral icon of ${r.url}`);
    assert.equal(m.logo ? null : m.why, r.why, `why ${r.url} has no logo`);
    assert.equal(L.rowLabel(r.url, site, m), r.label, `the words beside ${r.url}`);
  }
  // Facebook's name never stands beside its logo, whatever the address.
  const fb = file.sites.find((s) => s.id === 'facebook');
  for (const url of ['https://www.facebook.com/', 'https://facebook.com/groups/1/', 'https://www.facebook.com/profile.php?id=4']) {
    const m = L.mark(url, fb, file.logoTile);
    assert.ok(m.logo, `Facebook's logo on ${url}`);
    assert.ok(!/facebook/i.test(L.rowLabel(url, fb, m)), `no word Facebook beside its logo: ${url}`);
  }
});

test('every tile is the same size, logo or neutral icon, the mark the same size in its middle, as the desktop draws it', () => {
  const file = L.parseSites(SITES_TEXT);
  const tile = file.logoTile;
  // The neutral icons are web/shared/icons.js's; here a stand-in that draws one at the size asked.
  global.hosIcon = (name, px) => `<svg data-name="${name}" width="${px}" height="${px}"></svg>`;
  try {
    const px = (v) => `${v}px`;
    let logos = 0;
    for (const s of file.sites) {
      const url = `https://${s.hosts[0]}${s.logo && s.logo.paths.length ? s.logo.paths[0] : '/'}ann`;
      const m = L.mark(url, s, tile);
      const html = L.tileHtml(m, tile, s.name);
      const outer = html.match(/^<span class="logo-tile[^"]*"[^>]* style="([^"]*)"/);
      assert.ok(outer, `${s.id}'s tile is one span with a style`);
      assert.ok(outer[1].includes(`width:${px(tile.tile_px)};height:${px(tile.tile_px)}`), `${s.id}'s tile is ${tile.tile_px}px square: ${outer[1]}`);
      assert.ok(outer[1].includes(`margin-right:${px(L.textGap(tile))}`), `${s.id}'s words stand half a mark from the mark`);
      assert.ok(html.includes(`aria-label="${s.name}"`), `${s.id}'s tile carries the site's name for a screen reader`);
      if (m.logo) {
        const glyph = html.match(/class="logo-tile-glyph" style="([^"]*)"/);
        assert.ok(glyph && glyph[1].includes(`width:${px(tile.glyph_px)};height:${px(tile.glyph_px)}`), `${s.id}'s mark is ${tile.glyph_px}px, not ${glyph && glyph[1]}`);
        assert.ok(glyph[1].includes(`background-color:${s.logo.color}`), `${s.id}'s mark is drawn in ${s.logo.color}`);
        assert.ok(outer[1].includes(`background:${tile.color}`), `${s.id}'s tile is ${tile.color}`);
        assert.ok(glyph[1].includes(`url(${L.BRANDS_PATH}${s.logo.slug}.svg)`), `${s.id}'s mark is its own file`);
        assert.ok(fs.existsSync(path.join(BRANDS, `${s.logo.slug}.svg`)), `${s.id}'s file is in assets/icons/brands/`);
        logos++;
      } else {
        assert.ok(html.includes(`width="${tile.glyph_px}" height="${tile.glyph_px}"`), `${s.id}'s neutral icon is ${tile.glyph_px}px`);
      }
    }
    assert.ok(logos >= 15, `the logos were drawn: ${logos}`);
    // The tile the desktop draws: the same file, so the same sizes (src/gui/widgets/logo_tile.rs, and
    // the Rust test every_mark_takes_the_same_tile); here its numbers, and the space it keeps.
    assert.deepEqual([tile.tile_px, tile.glyph_px, L.padding(tile), L.textGap(tile)], [36, 30, 3, 12], 'the tile both apps draw');
  } finally {
    delete global.hosIcon;
  }
});

test('a tile is safe markup whatever it is handed (inner-html-web.test.js counts tileHtml as a producer of known markup)', () => {
  const evil = '"><img src=x data-on-error=1>&\'';
  const tile = { tile_px: 36, glyph_px: 30, color: 'red;background:url(https://evil.example)' };
  const logo = L.tileHtml({ logo: { slug: '../x"><b', color: '#000;mask:url(https://evil.example)' } }, tile, evil);
  const neutral = L.tileHtml({ icon: evil, why: null }, tile, evil);
  for (const html of [logo, neutral]) {
    assert.ok(!html.includes('<img') && !html.includes('<b') && !html.includes('evil.example'), `nothing handed in becomes markup or a fetch: ${html}`);
    assert.equal((html.match(/</g) || []).length, (html.match(/>/g) || []).length, 'every tag closes');
    assert.equal(html.match(/<span/g).length, html.match(/<\/span>/g).length, 'only its own spans');
  }
});

test('the logos folder holds exactly the files the sites file names, each shapes only', () => {
  const pack = require(path.join(REPO, 'scripts', 'lib', 'emoji-pack.js'));
  const file = L.parseSites(SITES_TEXT);
  const named = file.sites.filter((s) => s.logo).map((s) => s.logo.slug).sort();
  const files = fs.readdirSync(BRANDS).filter((f) => f.endsWith('.svg')).map((f) => f.slice(0, -4)).sort();
  assert.deepEqual(files, named, 'every file is a logo a site names, and every logo has its file');
  for (const f of files) {
    assert.deepEqual(pack.checkSvg(fs.readFileSync(path.join(BRANDS, `${f}.svg`), 'utf8')), [], `${f}.svg holds shapes only`);
  }
});

test('the logo rules refuse a broken file, as the desktop\'s do', () => {
  const file = (tile, site) => `{"logo_tile":${tile},"sites":[{"id":"a","name":"A","icon":"globe","hosts":["a.ex"]${site}}]}`;
  const good = '{"tile_px":36,"glyph_px":30,"color":"#FFFFFF"}';
  assert.doesNotThrow(() => L.parseSites(file(good, ',"logo":{"slug":"a1","color":"#00AAff"}')), 'a good logo');
  for (const [site, why] of [
    [',"logo":{"slug":"A","color":"#000000"}', 'a slug in capitals'],
    [',"logo":{"slug":"../x","color":"#000000"}', 'a slug that is a path'],
    [',"logo":{"slug":"a","color":"red"}', 'a colour by name'],
    [',"logo":{"slug":"a","color":"#000000"},"logo_withheld":"k"', 'a logo and a reason for none'],
    [',"logo":{"slug":"a","color":"#000000","paths":["/@"]}', 'paths without their words'],
  ]) {
    assert.throws(() => L.parseSites(file(good, site)), Error, why);
  }
  for (const tile of ['{"tile_px":35,"glyph_px":30,"color":"#FFFFFF"}', '{"tile_px":20,"glyph_px":30,"color":"#FFFFFF"}', '{"tile_px":36,"glyph_px":0,"color":"#FFFFFF"}']) {
    assert.throws(() => L.parseSites(file(tile, '')), /logo_tile/, `the tile ${tile}`);
  }
});
