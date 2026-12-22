// chat-commands.js: the commands a person can type in the chat, from the one list both apps and the
// server read (data/chat_commands.json; 2026-12-21, GitHub #91). The help window, Settings' list and
// the scratch pad's /help are drawn from it, and it says what counts as a command: five hand-kept
// lists had drifted apart, offering /me, /nick and /bio, which did not exist. The Rust twin is
// crates/humanity-core/src/chat_commands.rs.
//
// A classic script in the browser (window.HosChatCommands) and a CommonJS module under Node
// (scripts/tests/chat-commands-web.test.js).
(function (root) {
  'use strict';

  const URL_OF_LIST = '/data/chat_commands.json';
  let groups = null;
  let asking = null;

  function words(key) {
    const i = root && root.i18n;
    return i && typeof i.t === 'function' ? i.t(key) : key;
  }

  /** The command a typed line starts with, in lower case, or null when the line is words: a slash
   *  and something after it, with no second slash and no dot, so a path (/uploads/a.png) is words. */
  function typed(line) {
    const first = String(line == null ? '' : line).trim().split(/\s+/)[0];
    return /^\/[^\/.]+$/.test(first) ? first.toLowerCase() : null;
  }

  /** The groups, asked for once; an empty list when they cannot be had, and the next call asks again. */
  function load() {
    if (groups) return Promise.resolve(groups);
    if (!asking) {
      asking = fetch(URL_OF_LIST, { cache: 'no-cache' })
        .then((r) => (r.ok ? r.json() : Promise.reject(new Error('HTTP ' + r.status))))
        .then((j) => {
          if (!j || !Array.isArray(j.groups)) throw new Error('not a list of commands');
          groups = j.groups;
          return groups;
        })
        .catch((e) => { console.warn('The list of commands did not load:', e); asking = null; return []; });
    }
    return asking;
  }

  /** Whether the server answers `cmd`: true or false once the list is here, null before. */
  function onTheServer(cmd) {
    if (!groups) return null;
    return groups.some((g) => g.runs === 'server' && g.commands.some((c) => c.cmd === cmd));
  }

  /** The commands that run in `where` as lines of text. */
  function lines(where) {
    return (groups || []).filter((g) => g.runs === where)
      .flatMap((g) => g.commands.map((c) => (c.cmd + ' ' + c.args).trim() + ': ' + words(c.does)));
  }

  /** Every group into `el`, a heading and its commands each, as text (the args hold < and >).
   *  `rowClass` is the page's own class for a line. */
  async function fill(el, rowClass) {
    if (!el) return;
    const all = await load();
    const doc = el.ownerDocument;
    const out = [];
    for (const g of all) {
      const title = doc.createElement('h4');
      title.textContent = words(g.title);
      out.push(title);
      for (const c of g.commands) {
        const row = doc.createElement('div');
        row.className = rowClass;
        const code = doc.createElement('code');
        code.textContent = (c.cmd + ' ' + c.args).trim();
        row.append(code, ' ' + words(c.does));
        out.push(row);
      }
    }
    if (!out.length) {
      const none = doc.createElement('p');
      none.textContent = words('chat.commands.list_failed');
      out.push(none);
    }
    el.replaceChildren(...out);
  }

  const api = { typed, load, onTheServer, lines, fill };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else {
    root.HosChatCommands = api;
    // A page with a place for the list has it filled; every page with this script has it at hand.
    const start = () => {
      const place = root.document.querySelector('[data-chat-commands]');
      if (place) fill(place, 'cmd');
      else load();
    };
    if (root.document.readyState === 'loading') root.document.addEventListener('DOMContentLoaded', start);
    else start();
  }
})(typeof window !== 'undefined' ? window : globalThis);
