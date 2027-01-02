// ── stuff-store.js ────────────────────────────────────────────────────────
// Your stuff (docs/design/stuff.md rung 1, 2026-12-10): the website's twin of
// the desktop app's src/gui/stuff_store.rs. The same record, the same limits,
// the same rules.
//
// - Kept in this browser only, never sent: IndexedDB `humanity_stuff`, store
//   `parts`, one record per identity keyed by SHA-256 of `<identity>\nstuff`,
//   its body AES-256-GCM (a fresh random 96-bit IV per save) under HKDF-SHA-256
//   of the seed with the info `hum/stuff-web/v1` (/shared/pq-relay-auth.js
//   getPqStuffKey). docs/reference/cryptography.md, "Your stuff".
// - How a list is read, merged between two open pages and written, and what happens to one that does
//   not open: /shared/sealed-list.js, which this page loads first.
//
// A classic script in the browser (its names land on window.HosStuff), a
// CommonJS module under Node (scripts/tests/stuff-web.test.js).
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';
  const L = typeof module !== 'undefined' && module.exports ? require('./sealed-list.js') : root.HosSealedList;

  // The limits (src/gui/stuff_store.rs).
  const NAME_MAX = 120;
  const MODEL_MAX = 60;
  const PLACE_MAX = 120;
  const LENT_MAX = 120;
  const NOTES_MAX = 2000;
  const COUNT_MAX = 1000000;
  const VERSION = 1;

  /** Words kept: no control characters (notes keep line breaks and tabs), at most `max` characters. */
  function clean(text, max, lines) {
    const out = [];
    for (const ch of String(text == null ? '' : text)) {
      const c = ch.codePointAt(0);
      const control = c < 0x20 || (c >= 0x7f && c < 0xa0);
      if (control && !(lines && (ch === '\n' || ch === '\t'))) continue;
      out.push(ch);
      if (out.length >= max) break;
    }
    return out.join('');
  }

  const isId = (id) => typeof id === 'string' && /^[0-9a-f]{32}$/.test(id);

  const newId = L.newId;

  function nowSecs() {
    return Math.floor(Date.now() / 1000);
  }

  /** A new item named `name`, one of it, at `now` (seconds). */
  function newItem(name, now) {
    const at = now == null ? nowSecs() : now;
    return { id: newId(), name: clean(name, NAME_MAX, false), model: '', count: 1, place: '', runs_out: false, lent_to: '', notes: '', created_at: at, updated_at: at };
  }

  /** The item as it may be kept, or null when its id is not one. */
  function clamped(item) {
    if (!item || !isId(item.id)) return null;
    let count = item.count === undefined ? 1 : Math.floor(Number(item.count));
    if (!Number.isFinite(count)) count = 1;
    count = Math.max(0, Math.min(COUNT_MAX, count));
    return {
      id: item.id,
      name: clean(item.name, NAME_MAX, false),
      model: clean(item.model, MODEL_MAX, false),
      count,
      place: clean(item.place, PLACE_MAX, false),
      runs_out: item.runs_out === true,
      lent_to: clean(item.lent_to, LENT_MAX, false),
      notes: clean(item.notes, NOTES_MAX, true),
      created_at: Number(item.created_at) || 0,
      updated_at: Number(item.updated_at) || 0,
    };
  }

  /** The item as the file writes it: the fields in order, empty ones left out (the desktop's bytes). */
  function written(item) {
    const out = { id: item.id, name: item.name };
    if (item.model) out.model = item.model;
    if (item.count !== 1) out.count = item.count;
    if (item.place) out.place = item.place;
    if (item.runs_out) out.runs_out = true;
    if (item.lent_to) out.lent_to = item.lent_to;
    if (item.notes) out.notes = item.notes;
    out.created_at = item.created_at;
    out.updated_at = item.updated_at;
    return out;
  }

  /** Does the item hold `needleLower` in any of its words? */
  function matches(item, needleLower) {
    if (!needleLower) return true;
    return [item.name, item.model, item.place, item.lent_to, item.notes].some((w) => String(w || '').toLowerCase().includes(needleLower));
  }

  /** Does the filter (`all`, `lasts`, `runs_out`, `lent`) keep the item? */
  function keeps(filter, item) {
    if (filter === 'lasts') return !item.runs_out;
    if (filter === 'runs_out') return !!item.runs_out;
    if (filter === 'lent') return String(item.lent_to || '').trim() !== '';
    return true;
  }

  /** Every distinct place, in the order first seen, case ignored; empty ones left out. */
  function places(items) {
    const seen = [];
    for (const it of items) {
      const p = String(it.place || '').trim();
      if (p && !seen.some((s) => s.toLowerCase() === p.toLowerCase())) seen.push(p);
    }
    return seen;
  }

  /** The shown items grouped by place: [[place, [item...]]...], each place in the order first seen, '' last. */
  function groups(items, placeOf) {
    const out = [];
    for (const it of items) {
      const p = String((placeOf ? placeOf(it) : it.place) || '').trim();
      let g = out.find(([q]) => q.toLowerCase() === p.toLowerCase());
      if (!g) { g = [p, []]; out.push(g); }
      g[1].push(it);
    }
    return out.filter(([p]) => p).concat(out.filter(([p]) => !p));
  }

  /** The record's body, as sealed. */
  function body(items) {
    return { v: VERSION, items: items.map(written) };
  }

  /** The items a body holds, each clamped; null when it is not a body of this version. */
  function itemsOf(b) {
    if (!b || typeof b !== 'object' || b.v !== VERSION || !Array.isArray(b.items)) return null;
    return b.items.map(clamped).filter(Boolean);
  }

  /** Your stuff's encrypted record for identity `me` (sealed-list.js says what it can do). `key`: getPqStuffKey. */
  const openStore = (me, key, idb) => L.openList({ db: 'humanity_stuff', name: 'stuff', me, key, idb, body, itemsOf });

  const api = {
    NAME_MAX, MODEL_MAX, PLACE_MAX, LENT_MAX, NOTES_MAX, COUNT_MAX, VERSION,
    clean, isId, newId, newItem, clamped, written, matches, keeps, places, groups, body, itemsOf, openStore,
  };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else root.HosStuff = api;
})(typeof window !== 'undefined' ? window : globalThis);
