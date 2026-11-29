// ── profile-links.js ──────────────────────────────────────────────────────
// A person's links to their accounts on other sites, and their "I'm live" (2026-11-29,
// docs/design/stream-live-status.md, BUG-436). The website's twin of
// crates/humanity-protocol/src/profile_links.rs, held to the same answers by the shared fixture
// scripts/tests/fixtures/profile-links-v1.json (scripts/tests/profile-links-web.test.js).
//
// THE SHAPE. A profile carries two link sets, each the JSON text of one object:
//   {"links":[{"url":"https://twitch.tv/ann","stream":true},{"url":"https://example.org"}],"live":1764400000000}
// - links: the person's accounts elsewhere, in their order, each an https:// address. Any site at
//   all: the sites in data/social/sites.json are recognised by the address's host (their name and
//   icon are shown), anything else shows as a plain link. "stream": true marks a channel they
//   stream on.
// - live: when they said "I'm live" (Unix milliseconds), left out while they are not; only in a set
//   holding a stream link. Shown for LIVE_SHOWN_FOR_MS from then, so a forgotten switch fades.
//
// WHO SEES WHICH. `socials` is the PUBLIC set (everyone on the server, and the signed copy other
// servers keep: profile-copy.js). `socials_for_friends` is kept for friends: the server shows it only
// to someone holding the person's friendship pass, and it is in no copy. Each link's own Friends
// only box decides which set it goes in; a new link starts as friends only (safe by default).
//
// Sizes are counted as the relay counts them: in UTF-8 bytes. toText writes the keys in the Rust
// order (links, live; url, stream) so both apps write the same bytes for the same set.
//
// A classic script in the browser (window.HosProfileLinks) and a CommonJS module under Node (the
// tests), the way profile-changes.js is. Load before profile-copy.js, which holds a copy's links to
// this shape.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  /** Each link set, in UTF-8 bytes (profile_copy.rs LINKS_MAX_BYTES). */
  const LINKS_MAX_BYTES = 2048;
  /** The longest link, in bytes. */
  const LINK_MAX_BYTES = 256;
  /** The most links one set may hold. */
  const LINKS_MAX_COUNT = 50;
  /** How long a "streaming live now" badge shows after "I'm live": 12 hours. */
  const LIVE_SHOWN_FOR_MS = 12 * 60 * 60 * 1000;
  /** How far ahead of a clock an "I'm live" time may be: an hour (a day until the critic's review of
   *  2026-11-29). A server refuses a save further ahead of its clock; no app shows one. */
  const LIVE_MAX_AHEAD_MS = 60 * 60 * 1000;
  /** The largest "I'm live" time a set may hold: 2^53 - 1, read exactly here and in Rust. */
  const LIVE_MAX = 9007199254740991;

  /** The length of `s` in UTF-8 bytes (a lone surrogate counts as the 3 bytes of its replacement). */
  function utf8Bytes(s) {
    let n = 0;
    for (const ch of String(s)) {
      const cp = ch.codePointAt(0);
      n += cp < 0x80 ? 1 : cp < 0x800 ? 2 : cp < 0x10000 ? 3 : 4;
    }
    return n;
  }

  const isObject = (v) => !!v && typeof v === 'object' && !Array.isArray(v);
  const own = (m, k) => Object.prototype.hasOwnProperty.call(m, k);

  // An ASCII space, line break or other control character, or a character that would break out of
  // an HTML attribute (Rust: is_ascii_whitespace, is_ascii_control, < > " ' ` \).
  const BAD_CHAR = /[\x00-\x20\x7F<>"'`\\]/;
  // Any letter outside plain ASCII (the critic's review of 2026-11-29: a right-to-left mark or a
  // zero-width space showed one address as another, and a Cyrillic "а" made a homograph). A host in
  // another script is kept in its plain form, xn--..., which the add box makes (makeLink).
  const NOT_ASCII = /[^\x00-\x7F]/;

  /** Why one address cannot be a link, as one of refusal's codes, or null. */
  function urlRefusal(url) {
    url = String(url);
    if (utf8Bytes(url) > LINK_MAX_BYTES) return 'link_too_long';
    if (BAD_CHAR.test(url)) return 'link_spaces';
    if (NOT_ASCII.test(url)) return 'link_not_ascii';
    const host = url.startsWith('https://') ? url.slice(8) : '';
    // Something after the scheme starting with a host, and no name or password before the host
    // ("https://google.com@evil.example" goes to evil.example).
    const authority = host.split(/[/?#]/)[0];
    if (host === '' || host.startsWith('/') || authority.includes('@')) return 'link_not_https';
    return null;
  }

  /**
   * Walks a JSON text JSON.parse has accepted: whether an object anywhere names one key twice (keys
   * compared as JSON reads them, escapes and all: JSON.parse keeps the LAST value, so an earlier,
   * unchecked one would be kept as written), and the literal the top-level "live" holds (a number
   * literal, or null). The twin of profile_links.rs NoRepeatedKeys, and how 1.0 or 1e3 is told from 1000.
   */
  function scan(text) {
    let i = 0;
    let depth = 0;
    let repeated = false;
    let liveRaw = null;
    const space = () => { while (i < text.length && ' \t\n\r'.includes(text[i])) i++; };
    const string = () => {
      const start = i;
      i++;
      while (text[i] !== '"') { if (text[i] === '\\') i++; i++; }
      i++;
      return JSON.parse(text.slice(start, i));
    };
    const value = () => {
      space();
      const c = text[i];
      if (c === '{') {
        i++;
        depth++;
        const seen = new Set();
        space();
        if (text[i] === '}') { i++; depth--; return null; }
        for (;;) {
          space();
          const key = string();
          if (seen.has(key)) repeated = true;
          seen.add(key);
          space();
          i++; // the colon
          const raw = value();
          if (depth === 1 && key === 'live') liveRaw = raw;
          space();
          if (text[i] === ',') { i++; continue; }
          i++; // the closing brace
          break;
        }
        depth--;
        return null;
      }
      if (c === '[') {
        i++;
        space();
        if (text[i] === ']') { i++; return null; }
        for (;;) {
          value();
          space();
          if (text[i] === ',') { i++; continue; }
          i++;
          break;
        }
        return null;
      }
      if (c === '"') { string(); return null; }
      const start = i;
      while (i < text.length && !',]} \t\n\r'.includes(text[i])) i++;
      return text.slice(start, i);
    };
    value();
    return { repeated, liveRaw };
  }

  /**
   * Why a server refuses a link set as its stored text, as a code, or null when it keeps it:
   * links_not_object, links_too_long, links_shape, links_too_many, link_too_long, link_spaces,
   * link_not_https, live_without_stream (profile_links.rs `refusal`).
   */
  function refusal(text) {
    text = typeof text === 'string' ? text : '';
    if (utf8Bytes(text) > LINKS_MAX_BYTES) return 'links_too_long';
    let map;
    try { map = JSON.parse(text); } catch (e) { return 'links_not_object'; }
    if (!isObject(map)) return 'links_not_object';
    const scanned = scan(text);
    if (scanned.repeated || Object.keys(map).some((k) => k !== 'links' && k !== 'live')) return 'links_shape';
    let hasStream = false;
    if (own(map, 'links')) {
      const list = map.links;
      if (!Array.isArray(list)) return 'links_shape';
      if (list.length > LINKS_MAX_COUNT) return 'links_too_many';
      for (const link of list) {
        if (!isObject(link)) return 'links_shape';
        if (Object.keys(link).some((k) => k !== 'url' && k !== 'stream')) return 'links_shape';
        if (typeof link.url !== 'string') return 'links_shape';
        if (own(link, 'stream')) {
          if (typeof link.stream !== 'boolean') return 'links_shape';
          if (link.stream) hasStream = true;
        }
        const why = urlRefusal(link.url);
        if (why) return why;
      }
    }
    if (own(map, 'live')) {
      // A whole number from 1 to LIVE_MAX written as one: 1.0, 1e3 and -0 are not (Rust reads them
      // as floats and refuses them).
      const raw = scanned.liveRaw;
      if (!(typeof raw === 'string' && /^[1-9][0-9]*$/.test(raw) && Number(raw) <= LIVE_MAX)) return 'links_shape';
      if (!hasStream) return 'live_without_stream';
    }
    return null;
  }

  /** An empty set. */
  const empty = () => ({ links: [], live: null });

  /**
   * A link set read from its stored text: { links: [{url, stream}], live: number|null }. Text that
   * is not a set (empty, not JSON, the shape before 2026-11-29) reads as an empty set.
   */
  function parse(text) {
    if (isObject(text)) text = JSON.stringify(text);
    if (refusal(text)) return empty();
    const map = JSON.parse(text);
    return {
      links: (map.links || []).map((l) => ({ url: l.url, stream: l.stream === true })),
      live: typeof map.live === 'number' ? map.live : null,
    };
  }

  /** A set as the JSON text both apps send, keys in the Rust order: "{}" when empty. */
  function toText(set) {
    const s = set || {};
    const out = {};
    const links = Array.isArray(s.links) ? s.links : [];
    if (links.length) out.links = links.map((l) => (l.stream ? { url: String(l.url), stream: true } : { url: String(l.url) }));
    if (typeof s.live === 'number' && s.live > 0) out.live = s.live;
    return JSON.stringify(out);
  }

  /** Whether any link in a set is a stream. */
  const hasStream = (set) => !!set && Array.isArray(set.links) && set.links.some((l) => l.stream === true);

  /** Whether an "I'm live" time is further ahead of `nowMs` than an hour: a server refuses to save it. */
  function liveAhead(live, nowMs) {
    return live > nowMs + LIVE_MAX_AHEAD_MS;
  }

  /** Whether an "I'm live" time shows at `nowMs`: said less than 12 hours ago, and not more than an hour ahead. */
  function liveShown(live, nowMs) {
    if (typeof live !== 'number' || !Number.isFinite(live)) return false;
    return !liveAhead(live, nowMs) && Math.max(0, nowMs - live) < LIVE_SHOWN_FOR_MS;
  }

  /** 'link_in_both' when one address is in the public set and the friends' set at once, else null. */
  function bothRefusal(pubText, friendsText) {
    const pub = parse(pubText);
    const friends = parse(friendsText);
    return pub.links.some((l) => friends.links.some((f) => f.url === l.url)) ? 'link_in_both' : null;
  }

  /**
   * The two sets a person's links are saved as: `pairs` is [[{url, stream}, friendsOnly], ...] in
   * their order, `live` their "I'm live" time or null. Returns { public, friends }. The live time
   * goes in the public set when a public link is a stream, else in the friends set when one of
   * those is, else nowhere.
   */
  function split(pairs, live) {
    const pub = empty();
    const friends = empty();
    for (const [link, friendsOnly] of pairs || []) {
      (friendsOnly ? friends : pub).links.push({ url: link.url, stream: link.stream === true });
    }
    if (hasStream(pub)) pub.live = typeof live === 'number' ? live : null;
    else if (hasStream(friends)) friends.live = typeof live === 'number' ? live : null;
    return { public: pub, friends };
  }

  /** A person's links as the two sets hold them: [[{url, stream}, friendsOnly], ...] (public first) and the later live time. */
  function join(pub, friends) {
    const p = pub || empty();
    const f = friends || empty();
    const pairs = (p.links || []).map((l) => [{ url: l.url, stream: l.stream === true }, false])
      .concat((f.links || []).map((l) => [{ url: l.url, stream: l.stream === true }, true]));
    const times = [p.live, f.live].filter((t) => typeof t === 'number');
    return { pairs, live: times.length ? Math.max.apply(null, times) : null };
  }

  /**
   * Two devices' edits of the links put together link by link (the critic's review of 2026-11-29:
   * the website took its whole list over the server's, so a link another device had moved to friends
   * only went public again). Each argument is [publicText, friendsText]: `base` what an edit started
   * from, `local` the edit, `other` what arrived meanwhile. For each address: where the edit put
   * it when the edit moved, added or removed it, else where `other` has it; the live time the same
   * way; `other`'s order, then the edit's new links. Returns [publicText, friendsText]. The twin of
   * profile_links.rs merge_three.
   */
  function mergeThree(base, local, other) {
    const both = (pair) => join(parse(pair[0]), parse(pair[1]));
    const b = both(base);
    const l = both(local);
    const o = both(other);
    // Where one address stands: { friends, stream }, or null when absent.
    const place = (j, url) => {
      const hit = j.pairs.find(([link]) => link.url === url);
      return hit ? { friends: hit[1], stream: hit[0].stream === true } : null;
    };
    const urls = o.pairs.map(([link]) => link.url);
    for (const [link] of l.pairs) if (!urls.includes(link.url)) urls.push(link.url);
    // Each setting on its own, the edit's when it changed it, else the other's (the second critic's
    // review of 2026-11-29: a link was one setting, so marking it a stream on one device undid another
    // device's move to friends only). Added or removed by the edit: the edit's. Changed by the edit and
    // removed by the other: the edit keeps it. Otherwise the other's. The Rust twin is merge_three.
    const pick = (bv, lv, ov) => (lv !== bv ? lv : ov);
    const pairs = [];
    for (const url of urls) {
      const pb = place(b, url);
      const pl = place(l, url);
      const po = place(o, url);
      let chosen;
      if (!!pb !== !!pl) chosen = pl;
      else if (pb && pl && po) chosen = { friends: pick(pb.friends, pl.friends, po.friends), stream: pick(pb.stream, pl.stream, po.stream) };
      else if (pb && pl && (pb.friends !== pl.friends || pb.stream !== pl.stream)) chosen = pl;
      else chosen = po;
      if (chosen) pairs.push([{ url, stream: chosen.stream }, chosen.friends]);
    }
    const live = l.live !== b.live ? l.live : o.live;
    const sets = split(pairs, live);
    return [toText(sets.public), toText(sets.friends)];
  }

  // ── The sites the apps recognise (data/social/sites.json) ──

  /** The sites file read from its text (or its parsed object); throws when a site breaks the file's rules. */
  function parseSites(text) {
    const file = typeof text === 'string' ? JSON.parse(text) : text;
    if (!isObject(file) || !Array.isArray(file.sites)) throw new Error('no "sites" list');
    const seen = new Set();
    const out = [];
    for (const s of file.sites) {
      const str = (v) => (typeof v === 'string' ? v : '');
      if (!str(s.id).trim() || !str(s.name).trim() || !str(s.icon).trim() || !Array.isArray(s.hosts) || !s.hosts.length) {
        throw new Error('site ' + JSON.stringify(s.id) + ': an id, a name, an icon and at least one host are needed');
      }
      if (seen.has(s.id)) throw new Error('site ' + JSON.stringify(s.id) + ' is listed twice');
      seen.add(s.id);
      if (s.link != null && (typeof s.link !== 'string' || !s.link.includes('{handle}') || !s.link.startsWith('https://'))) {
        throw new Error('site ' + JSON.stringify(s.id) + ': its link must start https:// and hold {handle}');
      }
      out.push({ id: s.id, name: s.name, icon: s.icon, hosts: s.hosts.map(String), link: typeof s.link === 'string' ? s.link : null, stream: s.stream === true });
    }
    return out;
  }

  /** The host of an https:// address, ASCII lower case, without a leading "www.": "" when not https://. */
  function hostOf(url) {
    url = String(url == null ? '' : url);
    if (!url.startsWith('https://')) return '';
    const rest = url.slice(8);
    const m = rest.search(/[/?#:]/);
    const host = (m < 0 ? rest : rest.slice(0, m)).replace(/[A-Z]/g, (c) => c.toLowerCase());
    return host.startsWith('www.') ? host.slice(4) : host;
  }

  /** The site an address belongs to (its host, or a domain the host is under), or null for a plain link. */
  function siteFor(url, sites) {
    const host = hostOf(url);
    if (!host) return null;
    return (sites || []).find((s) => s.hosts.some((h) => host === h || host.endsWith('.' + h))) || null;
  }

  /**
   * The link a person means by what they typed in the add box, with the site chosen beside it (or
   * null for any link): { url } or { refusal: code } (a refusal code, or link_needs_whole when the
   * site has no one shape of address and what was typed is not a whole one).
   */
  function makeLink(site, typed) {
    typed = String(typed == null ? '' : typed).trim();
    let url;
    if (typed.includes('://')) {
      url = typed;
    } else if (site && site.link && !typed.includes('/')) {
      const handle = typed.replace(/^@+/, '');
      if (!handle) return { refusal: 'link_needs_whole' };
      url = site.link.split('{handle}').join(handle);
    } else {
      const head = typed.split('/')[0];
      if (head.includes('.') && !head.includes('@') && !head.startsWith('.') && !head.endsWith('.')) url = 'https://' + typed;
      else return { refusal: 'link_needs_whole' };
    }
    // Letters outside ASCII (a host in another script, a word in another language in the path):
    // put in their plain form by the URL parser, the host as xn--..., the rest percent-encoded, as
    // Rust's url crate does (the same WHATWG standard). A host the parser refuses is refused.
    if (NOT_ASCII.test(url)) {
      try { url = new URL(url).href; } catch (e) { return { refusal: 'link_not_ascii' }; }
    }
    const why = urlRefusal(url);
    return why ? { refusal: why } : { url };
  }

  const api = {
    LINKS_MAX_BYTES, LINK_MAX_BYTES, LINKS_MAX_COUNT, LIVE_SHOWN_FOR_MS, LIVE_MAX_AHEAD_MS, LIVE_MAX,
    utf8Bytes, urlRefusal, refusal, parse, toText, hasStream, liveAhead, liveShown, bothRefusal, split, join, mergeThree,
    parseSites, hostOf, siteFor, makeLink,
  };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  if (root) root.HosProfileLinks = api;
})(typeof window !== 'undefined' ? window : null);
