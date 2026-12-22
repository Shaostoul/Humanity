// ── files-space.js ────────────────────────────────────────────────────────
// The Files page's words for sizes and space (2026-10-20, out of files-app.js, which keeps
// using them under the same names): a size as people read it, what is left of a person's
// share of the server's file space, why a file was not uploaded (over the role's largest file,
// the person's share or the whole space, alone or with the others chosen with it), the admins'
// meter, and when an upload allowance resets. The desktop app's words are the same (its
// src/gui/pages/files/api.rs); files-add.js is handed these by files-app.js.
//
// A classic script in the browser (FilesSpace on window), loaded before files-app.js; a
// CommonJS module under Node, where files-app.js requires it and the files-web tests run it.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  // Words by key (data/i18n/en.json): files-edit.js's helpers.
  const { words, wordsN } = typeof module === 'object' && module && module.exports ? require('./files-edit.js') : root.FilesEdit;

  const MIB = 1024 * 1024;
  function oneDecimal(x) {
    return x.toFixed(1).replace(/\.0$/, '');
  }

  /** Bytes as people read them: "412 MB", "12.4 GB", "50 GB", "900 KB". */
  function sizeWords(bytes) {
    const b = Math.max(0, Number(bytes) || 0);
    if (b >= 1024 * MIB) return words('files.api.size_gb', { n: oneDecimal(b / (1024 * MIB)) });
    if (b >= MIB) return words('files.api.size_mb', { n: b / MIB >= 100 ? String(Math.round(b / MIB)) : oneDecimal(b / MIB) });
    if (b >= 1024) return words('files.api.size_kb', { n: Math.round(b / 1024) });
    return wordsN('files.api.size_bytes', b);
  }

  /** "You have 412 MB of your 512 MB left". */
  function shareLeftWords(usedBytes, shareBytes) {
    const left = Math.max(0, shareBytes - usedBytes);
    return words('files.api.share_line', { left: sizeWords(left), share: sizeWords(shareBytes) });
  }

  /** The stop when a file is bigger than what is left of the person's share, else null. */
  function shareStop(file, usedBytes, shareBytes) {
    if (!file || !Number.isFinite(shareBytes) || shareBytes <= 0 || !Number.isFinite(usedBytes)) return null;
    const left = Math.max(0, shareBytes - usedBytes);
    if (file.size <= left) return null;
    return words('files.web.space.over_share', { name: file.name, size: sizeWords(file.size), left: sizeWords(left), share: sizeWords(shareBytes) });
  }

  /** The stop when a file is over the role's largest Media file on this server (0: none), else null. */
  function limitStop(file, limitBytes) {
    if (!file || !Number.isFinite(limitBytes) || limitBytes <= 0 || file.size <= limitBytes) return null;
    return words('files.web.space.over_role_limit', { name: file.name, size: sizeWords(file.size), limit: sizeWords(limitBytes) });
  }

  /** Several files going up together (2026-10-16): the stop when all of them together are more
   *  than what is left of the person's share or of the server's Media space, else null. Each file
   *  on its own is checked as one is. The desktop app's words (api.rs room_problem_together). */
  function togetherStop(files, usedBytes, shareBytes, budgetLeft) {
    if (!files || files.length < 2) return null;
    const total = files.reduce((n, f) => n + ((f && f.size) || 0), 0);
    if (Number.isFinite(shareBytes) && shareBytes > 0 && Number.isFinite(usedBytes)) {
      const left = Math.max(0, shareBytes - usedBytes);
      if (total > left) {
        return words('files.api.together_over_share', { count: files.length, total: sizeWords(total), left: sizeWords(left) });
      }
    }
    if (Number.isFinite(budgetLeft) && budgetLeft >= 0 && total > budgetLeft) {
      return words('files.api.together_over_space', { count: files.length, total: sizeWords(total), left: sizeWords(budgetLeft) });
    }
    return null;
  }

  /** What the Add to Files form says above the further files chosen with the first (each on its own row, with its type's badge). */
  const moreLead = () => words('files.add.more_lead');
  /** The same in one line. */
  function moreWords(more) {
    return moreLead() + ' ' + more.map((m) => words('files.web.name_size_brackets', { name: m.name, size: sizeWords(m.size) })).join(words('common.list_separator'));
  }

  /** The stop when a file is bigger than what is left of the whole Media space, else null. */
  function budgetStop(file, leftBytes) {
    if (!file || !Number.isFinite(leftBytes) || leftBytes < 0 || file.size <= leftBytes) return null;
    return words('files.web.space.over_space', { name: file.name, size: sizeWords(file.size), left: sizeWords(leftBytes) });
  }

  /** The admins' meter: "12.4 GB of 50 GB used". */
  function meterWords(usedBytes, budgetBytes) {
    return words('files.api.meter', { used: sizeWords(usedBytes), budget: sizeWords(budgetBytes) });
  }

  /** The meter's own line for what the server keeps (inside "used", in nobody's share). */
  function keptMeterWords(keptBytes) {
    return words('files.web.space.kept', { size: sizeWords(keptBytes) });
  }

  /** When an upload allowance resets, in this device's own time, or ''. */
  function resetsWords(ms) {
    const n = Number(ms);
    if (!Number.isFinite(n) || n <= 0) return '';
    let when = '';
    try { when = new Date(n).toLocaleString(undefined, { weekday: 'short', hour: 'numeric', minute: '2-digit' }); } catch (e) { when = ''; }
    if (!when) { try { when = new Date(n).toISOString().slice(0, 16).replace('T', ' ') + ' UTC'; } catch (e) { when = ''; } }
    return when ? words('files.web.space.resets', { when }) : '';
  }

  const api = { sizeWords, shareLeftWords, shareStop, limitStop, togetherStop, get MORE_LEAD() { return moreLead(); }, moreWords, budgetStop, meterWords, keptMeterWords, resetsWords };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.FilesSpace = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
