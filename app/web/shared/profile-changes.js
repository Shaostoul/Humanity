// Profile changes made in this browser and not yet on the server (2026-10-11, BUG-195 and its
// review). A classic script in the browser (window.HosProfileChanges) and a CommonJS module under
// Node (the tests).
//
// The server saves a profile update WHOLE: a field left out is saved empty. And the person may
// edit their profile on several devices (the desktop app, another browser). So this browser never
// pushes its stored profile as it stands. It remembers WHICH fields were changed here
// ("bio", "socials", "privacy:directory", ...), sends those on top of the server's own copy of the
// profile (heard on connect), and forgets a change only once the server's copy carries it. Until
// 2026-10-11 every connect pushed the stored profile, undoing changes made elsewhere; the first fix
// counted a change as sent the moment it left, so a save the server turned down (an http:// link,
// a handle it refuses) was lost when the server's older copy came back.
//
// Used by: web/pages/profile.html (a save records what it changed), web/chat/chat-privacy.js (a
// privacy level records the directory choice), web/chat/chat-profile.js (the merge, the push and
// the confirmation).

(function (root) {
  'use strict';

  /** Where the list of changed fields is kept (localStorage). */
  const KEY = 'humanity_profile_changes';
  /** The text fields of the network profile, as the stored profile names them. */
  const TEXT_FIELDS = ['bio', 'avatar_url', 'banner_url', 'pronouns', 'location', 'website'];

  const str = (v) => (v == null ? '' : String(v)).trim();
  const obj = (v) => (v && typeof v === 'object' && !Array.isArray(v) ? v : {});
  /** The profile's two link sets (2026-11-29, /shared/profile-links.js): the public `socials` and
   *  the friends-only `socials_for_friends`, each stored as an object. Tracked LINK BY LINK and
   *  SETTING BY SETTING, the way each privacy word is: a change is "link:<address>" (the link added
   *  or removed), "link-friends:<address>" (moved between public and friends only),
   *  "link-stream:<address>" (marked a stream or not) or "links:live" (I'm live turned on or off).
   *  Until the critic's review of 2026-11-29 the two sets were two whole fields, so a waiting change
   *  to one (I'm live, say) put this browser's whole list over the server's; until the second
   *  critic's review a link's place was one setting, so marking it a stream here undid another
   *  device's move to friends only. The same rule as /shared/profile-links.js mergeThree. */
  const LINK_FIELDS = ['socials', 'socials_for_friends'];
  const LINK_PREFIX = 'link:';
  const FRIENDS_PREFIX = 'link-friends:';
  const STREAM_PREFIX = 'link-stream:';
  const LIVE_FIELD = 'links:live';
  const isLinkChange = (f) => f === LIVE_FIELD || f.startsWith(LINK_PREFIX) || f.startsWith(FRIENDS_PREFIX) || f.startsWith(STREAM_PREFIX);

  /** The link rules (/shared/profile-links.js), looked up when needed: loaded beside this file on
   *  the pages that edit links; under Node, required. Null on a page without them, where link
   *  changes are neither recorded nor merged. */
  function linkRules() {
    if (root && root.HosProfileLinks) return root.HosProfileLinks;
    if (typeof require === 'function') { try { return require('./profile-links.js'); } catch (e) { return null; } }
    return null;
  }

  /** Where each link of a stored profile stands: address -> { friends, stream }; the addresses in
   *  order, public first; the live time. */
  function placesOf(p, L) {
    const j = L.join(L.parse(obj(obj(p).socials)), L.parse(obj(obj(p).socials_for_friends)));
    const at = new Map();
    for (const [link, friendsOnly] of j.pairs) at.set(link.url, { friends: friendsOnly, stream: link.stream === true });
    return { at, order: j.pairs.map(([link]) => link.url), live: j.live };
  }

  /** One link change's value in a set of places, as text, to compare: "" when the link is absent. */
  function placeValue(at, field) {
    const url = field.slice(field.indexOf(':') + 1);
    const p = at.get(url);
    if (!p) return '';
    if (field.startsWith(FRIENDS_PREFIX)) return p.friends ? 'f' : 'p';
    if (field.startsWith(STREAM_PREFIX)) return p.stream ? 's' : '-';
    return 'here';
  }

  /** Two link sets are the same when they hold the same links in the same places and the same live
   *  time (an object's key order and the list's order aside). */
  function sameSocials(a, b) {
    const L = linkRules();
    if (!L) return JSON.stringify(obj(a)) === JSON.stringify(obj(b));
    const x = placesOf({ socials: a }, L);
    const y = placesOf({ socials: b }, L);
    if (x.live !== y.live || x.at.size !== y.at.size) return false;
    for (const [url, place] of x.at) {
      const other = y.at.get(url);
      if (!other || other.friends !== place.friends || other.stream !== place.stream) return false;
    }
    return true;
  }

  /** The fields that differ between two stored profiles: text fields by name, each link by address
   *  ("link:<address>" added or removed, "link-friends:<address>" and "link-stream:<address>" a
   *  setting changed), the live time ("links:live"), and each privacy key as "privacy:<key>". */
  function changedFields(before, after) {
    const b = obj(before);
    const a = obj(after);
    const out = [];
    for (const k of TEXT_FIELDS) if (str(b[k]) !== str(a[k])) out.push(k);
    const L = linkRules();
    if (L) {
      const pb = placesOf(b, L);
      const pa = placesOf(a, L);
      for (const url of new Set(pb.order.concat(pa.order))) {
        const x = pb.at.get(url);
        const y = pa.at.get(url);
        if (!x !== !y) out.push(LINK_PREFIX + url);
        else if (x && y) {
          if (x.friends !== y.friends) out.push(FRIENDS_PREFIX + url);
          if (x.stream !== y.stream) out.push(STREAM_PREFIX + url);
        }
      }
      if (pb.live !== pa.live) out.push(LIVE_FIELD);
    }
    const bp = obj(b.privacy);
    const ap = obj(a.privacy);
    for (const k of new Set(Object.keys(bp).concat(Object.keys(ap)))) {
      if (str(bp[k]) !== str(ap[k])) out.push('privacy:' + k);
    }
    return out;
  }

  function read(storage) {
    try {
      const v = JSON.parse((storage && storage.getItem(KEY)) || '[]');
      return Array.isArray(v) ? v.filter((x) => typeof x === 'string') : [];
    } catch (e) { return []; }
  }

  function write(storage, fields) {
    try {
      const list = Array.from(new Set(fields));
      if (list.length) storage.setItem(KEY, JSON.stringify(list));
      else storage.removeItem(KEY);
    } catch (e) { /* this browser keeps nothing */ }
  }

  /** Record that `fields` were changed here (added to those still waiting). */
  function add(storage, fields) {
    write(storage, read(storage).concat(fields || []));
  }

  /** A bio as the server keeps it: everything from a "<" to the next ">" taken out, and every ">"
   *  (src/relay/handlers/profile.rs, the profile save's clean-up). Without this a bio holding
   *  "<3" or ">" never matched the server's copy and stayed waiting for good, going back over
   *  bios saved on other devices (the web review of 2026-10-11). */
  function tidyBio(text) {
    let out = '';
    let inTag = false;
    for (const ch of String(text == null ? '' : text)) {
      if (ch === '<') inTag = true;
      else if (ch === '>') inTag = false;
      else if (!inTag) out += ch;
    }
    return out;
  }

  /** The value of one field id in a stored profile, as the server would keep it. */
  function valueOf(p, field) {
    if (field.startsWith('privacy:')) return str(obj(obj(p).privacy)[field.slice(8)]);
    if (isLinkChange(field)) {
      const L = linkRules();
      if (!L) return '';
      const at = placesOf(p, L);
      return field === LIVE_FIELD ? at.live : placeValue(at.at, field);
    }
    if (field === 'bio') return str(tidyBio(obj(p).bio));
    return str(obj(p)[field]);
  }

  function sameValue(field, x, y) {
    return x === y;
  }

  /** The stored profile to keep: the server's copy (`server`, already in the stored shape), with
   *  each field changed here taken from `local`, and every other key of `local` (a draft note,
   *  anything that is not part of the network profile) kept. */
  function merge(server, local, fields) {
    const l = obj(local);
    const s = obj(server);
    const out = Object.assign({}, l, s, {
      socials: Object.assign({}, obj(s.socials)),
      socials_for_friends: Object.assign({}, obj(s.socials_for_friends)),
      privacy: Object.assign({}, obj(s.privacy)),
    });
    const linkChanges = new Set();
    for (const f of fields || []) {
      if (f.startsWith('privacy:')) {
        const k = f.slice(8);
        const v = obj(l.privacy)[k];
        if (v === undefined || v === '') delete out.privacy[k];
        else out.privacy[k] = v;
      } else if (isLinkChange(f)) {
        linkChanges.add(f);
      } else {
        out[f] = l[f] == null ? '' : l[f];
      }
    }
    // The links: the server's, with each link added or removed here as this browser has it, and
    // each setting changed here (friends only, a stream) taken from here on its own; a link whose
    // setting changed here and which the server no longer has stays, as this browser has it (the
    // rule /shared/profile-links.js mergeThree follows). The live time, when that changed here, as
    // this browser has it. The server's order, then the links added here.
    const L = linkRules();
    if (L && linkChanges.size) {
      const ps = placesOf(s, L);
      const pl = placesOf(l, L);
      const has = (prefix, url) => linkChanges.has(prefix + url);
      const settingChanged = (url) => has(FRIENDS_PREFIX, url) || has(STREAM_PREFIX, url);
      const ours = (url) => has(LINK_PREFIX, url) || (settingChanged(url) && !ps.at.has(url));
      const order = ps.order.slice();
      for (const url of pl.order) if (ours(url) && order.indexOf(url) < 0) order.push(url);
      const pairs = [];
      for (const url of order) {
        let place;
        if (ours(url)) place = pl.at.get(url);
        else {
          const there = ps.at.get(url);
          const here = pl.at.get(url);
          place = there && {
            friends: here && has(FRIENDS_PREFIX, url) ? here.friends : there.friends,
            stream: here && has(STREAM_PREFIX, url) ? here.stream : there.stream,
          };
        }
        if (place) pairs.push([{ url, stream: place.stream }, place.friends]);
      }
      const live = linkChanges.has(LIVE_FIELD) ? pl.live : ps.live;
      const sets = L.split(pairs, live);
      out.socials = JSON.parse(L.toText(sets.public));
      out.socials_for_friends = JSON.parse(L.toText(sets.friends));
    }
    return out;
  }

  /** The changes still waiting once the server's copy has come: those it does not carry yet. */
  function stillWaiting(server, local, fields) {
    return (fields || []).filter((f) => !sameValue(f, valueOf(server, f), valueOf(local, f)));
  }

  const api = { KEY, TEXT_FIELDS, LINK_FIELDS, changedFields, read, write, add, merge, stillWaiting, tidyBio, sameSocials };
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.HosProfileChanges = api;
})(typeof window !== 'undefined' ? window : null);
