// ── files-names.js ────────────────────────────────────────────────────────
// What the Files page calls a file, its kind and its labels (2026-12-22, out of files-app.js,
// which keeps using them under the same names): the kinds file read, a kind in words, an item's
// stored file name, its title or the next best name, the name a download is saved under, its
// labels in the server's words, whether it is on a featured shelf, and the item an address names.
//
// A classic script in the browser (FilesNames on window), loaded before files-app.js; a CommonJS
// module under Node, where files-app.js requires it and the files-web tests run it.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  // The page's words by key, through files-edit.js, which loads before this script.
  const wordsOf = (key, vars) => (typeof module === 'object' && module && module.exports ? require('./files-edit.js') : root.FilesEdit).words(key, vars);

  // ── The kinds (data/files/kinds.json) ──

  /** The kinds file read into [{id, label, one, mark}]; an empty list when it is not one. */
  function parseKinds(data) {
    const list = data && Array.isArray(data.kinds) ? data.kinds : [];
    return list
      .filter((k) => k && typeof k.id === 'string' && k.id.trim() && typeof k.label === 'string' && k.label.trim())
      .map((k) => ({
        id: k.id,
        label: k.label,
        one: typeof k.one === 'string' && k.one ? k.one : k.label,
        mark: typeof k.mark === 'string' && k.mark ? k.mark : 'page',
      }));
  }

  /** A kind in words, from the kinds file: as one, as many, and its mark. A kind it does not list reads as the server named it. */
  function kindWords(kind, kinds) {
    const k = (Array.isArray(kinds) ? kinds : []).find((x) => x.id === kind);
    if (k) return { one: k.one, many: k.label, mark: k.mark };
    return { one: String(kind || ''), many: String(kind || ''), mark: 'page' };
  }

  /** The stored file name from an upload's address ("/uploads/x.png" is "x.png"). */
  function storedName(url) {
    const s = String(url || '');
    return s.startsWith('/uploads/') ? s.slice('/uploads/'.length) : s;
  }

  /**
   * The item's stored file name, which every write on an item names (the
   * relay's W5): the item's `filename` when the server's answer carries one,
   * else the name in its /uploads/ address. '' when neither says it (a
   * members-only item's address is its number, not its file).
   */
  function itemFileName(item) {
    const bare = (s) => (/^[^/\\]+$/.test(s) && s !== '.' && s !== '..' ? s : '');
    if (item && typeof item.filename === 'string' && item.filename) return bare(storedName(item.filename.trim()));
    const url = String((item && item.url) || '');
    return url.startsWith('/uploads/') ? bare(storedName(url)) : '';
  }

  /** What an item is called: its title, else its file's name, else its kind. */
  function itemName(item, kinds) {
    if (item && typeof item.title === 'string' && item.title.trim()) return item.title.trim();
    if (item && typeof item.original_name === 'string' && item.original_name.trim()) return item.original_name.trim();
    const url = String((item && item.url) || '');
    if (url.startsWith('/uploads/')) return storedName(url);
    return kindWords(item && item.kind, kinds).one || wordsOf('files.web.this_item');
  }

  /** The name a downloaded file is saved under: the uploader's own name for it, else its stored name. */
  function downloadName(item, kinds) {
    if (item && typeof item.original_name === 'string' && item.original_name.trim()) return item.original_name.trim();
    return itemFileName(item) || itemName(item, kinds);
  }

  /** An item's labels as the server describes them, in its order; an unknown id as itself. */
  function labelsOf(item, labels) {
    const ids = Array.isArray(item && item.labels) ? item.labels : [];
    const known = Array.isArray(labels) ? labels : [];
    return ids.map((id) => known.find((l) => l && l.id === id) || { id, label: id, desc: '' });
  }

  /**
   * Whether an item is on a featured shelf (round 5: the relay sends "main", "category" or
   * "none"; it was a bool).
   */
  function isFeatured(item) {
    return !!item && (item.featured === 'main' || item.featured === 'category');
  }

  /** The item an address names: /files/<n> is item n (3.6, the shape nginx sends to the relay); else null. */
  function itemIdOf(path) {
    const m = /^\/files\/(\d{1,15})$/.exec(String(path || ''));
    return m ? Number(m[1]) : null;
  }

  const api = { parseKinds, kindWords, storedName, itemFileName, itemName, downloadName, labelsOf, isFeatured, itemIdOf };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.FilesNames = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
