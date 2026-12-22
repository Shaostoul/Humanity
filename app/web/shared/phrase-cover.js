/* ── phrase-cover.js ─────────────────────────────────────────────────────────
 * The recovery phrase, and the device-link code that carries the same key,
 * covered until the person shows them (operator, 2026-10-16: livestreamers
 * may reveal their phrase by accident while showing people what first run
 * looks like, and the same for anyone signing up in public).
 *
 * Wherever the 24 words or the code appear, they start covered: in their place
 * the numbers and dots (the code: a blank square), a line saying when it is
 * safe to show them, and one button. While covered the words are not in the
 * page at all (not blurred text a stylesheet could undo, and nothing a screen
 * reader or a page capture could read). They cover themselves again when the
 * browser window loses focus or the tab is hidden (the person switched to
 * their streaming or call app), and each time a window holding them opens.
 * The desktop app does the same (src/gui/widgets/phrase_cover.rs), in the
 * same words.
 *
 * HosPhraseCover.words(host, phrase, opts) and HosPhraseCover.code(host, draw)
 * fill `host` and return { hide(), isShown() }; opts.onChange(shown) follows
 * the words' cover, for a Copy button that must not copy covered words.
 */
(function (root) {
  'use strict';

  /** A word by its key: the page's own i18n, or the English table where there is none (the tests). */
  function say(key, vars) {
    if (root.i18n && typeof root.i18n.t === 'function') return root.i18n.t(key, vars);
    let cur = root.HOS_I18N_EN;
    if (!cur && typeof module === 'object' && module && module.exports) cur = require('../../data/i18n/en.json');
    for (const part of key.split('.')) cur = cur && typeof cur === 'object' ? cur[part] : undefined;
    if (typeof cur !== 'string') return key;
    return cur.replace(/\{\{(\w+)\}\}/g, (m, name) => (vars && vars[name] !== undefined ? String(vars[name]) : m));
  }

  // Each by key (data/i18n/en.json, the desktop app's own where it says the same), read when it is
  // shown, never once at load, so choosing another language changes it.
  const WORDS = Object.freeze({
    get warning() { return say('phrase_cover.warning'); },
    // Held for HOLD_SECONDS, so a stray click never shows them (2026-10-16: "a 3 second hold",
    // like the other hold-to-confirm buttons, /shared/hold-confirm.js).
    get show() { return say('phrase_cover.show'); },
    get hide() { return say('phrase_cover.hide'); },
    get saved() { return say('phrase_cover.saved'); },
    get savedNoted() { return say('phrase_cover.saved_noted'); },
    get coversItself() { return say('phrase_cover.covers_itself'); },
    get codeWarning() { return say('phrase_cover.code_warning'); },
    get showCode() { return say('phrase_cover.show_code'); },
    get holdTip() { return say('phrase_cover.hold_hint'); },
    get holdMissing() { return say('phrase_cover.hold_missing'); },
    get hideCode() { return say('phrase_cover.hide_code'); },
    // As wide as the longest word on the list (8 letters).
    coveredWord: '••••••••', // i18n-exempt: dots in place of a word
    get codeHidden() { return say('phrase_cover.code_hidden'); },
  });

  /** How long a show button is held before it shows. */
  const HOLD_SECONDS = 3;

  const LINE_STYLE = 'font-size:.75rem;line-height:1.5;margin:var(--space-sm) 0;';
  const BUTTON_STYLE = 'border-radius:var(--radius);padding:var(--space-sm) var(--space-xl);font-size:.8rem;cursor:pointer;';

  /**
   * A cover over `host`: `o.covered(body)` draws the covered state, `o.shown(body)` the shown one;
   * `o.say` names its WORDS (read each time it is drawn): the warning, the show and the hide button.
   * Covered first; the button switches; window blur or a hidden tab covers it again.
   */
  function cover(host, o) {
    const doc = host.ownerDocument;
    const win = doc.defaultView || root;
    let up = false;

    function render() {
      host.replaceChildren();
      const body = doc.createElement('div');
      body.className = up ? 'phrase-cover-shown' : 'phrase-cover-covered';
      // In the page before it is drawn: a QR is drawn onto a canvas found by its id.
      host.appendChild(body);
      (up ? o.shown : o.covered)(body);
      const line = doc.createElement('p');
      line.className = 'phrase-cover-line';
      line.textContent = up ? WORDS.coversItself : WORDS[o.say.warning];
      line.style.cssText = LINE_STYLE + (up ? 'color:var(--text-muted);' : 'color:var(--warning);');
      const button = doc.createElement('button');
      button.type = 'button';
      button.className = up ? 'phrase-cover-hide' : 'phrase-cover-show';
      if (up) {
        // Hiding is always safe: one click.
        button.textContent = WORDS[o.say.hide];
        button.style.cssText = BUTTON_STYLE + 'background:none;border:1px solid var(--border);color:var(--text-muted);';
        button.addEventListener('click', () => { up = false; render(); });
      } else {
        // Showing is held for HOLD_SECONDS: the ring fills, letting go early starts over, and a
        // click does nothing (holdToConfirm, /shared/hold-confirm.js, whose CSS draws the ring).
        const ring = doc.createElement('span');
        ring.className = 'hold-confirm-ring';
        ring.setAttribute('aria-hidden', 'true');
        const label = doc.createElement('span');
        label.textContent = WORDS[o.say.show];
        button.append(ring, label);
        button.title = WORDS.holdTip;
        button.style.cssText = BUTTON_STYLE + 'display:inline-flex;align-items:center;gap:8px;background:var(--accent);border:none;color:var(--text-on-accent);font-weight:700;user-select:none;-webkit-user-select:none;touch-action:none;';
        const hold = root.holdToConfirm;
        if (typeof hold === 'function') hold(button, { seconds: HOLD_SECONDS, onConfirm: () => { up = true; render(); } });
        else { button.disabled = true; button.title = WORDS.holdMissing; }
      }
      if (up) host.append(...(o.beside ? [o.beside(doc)] : []), button, line);
      else host.append(line, button);
      // Whatever beside the cover acts on what it covers (a Copy button) follows it.
      if (o.onChange) o.onChange(up);
    }

    function hide() {
      if (!up) return;
      up = false;
      render();
    }
    function detach() {
      win.removeEventListener('blur', onBlur);
      doc.removeEventListener('visibilitychange', onVisibility);
    }
    function onBlur() {
      if (!host.isConnected) return detach();
      hide();
    }
    function onVisibility() {
      if (!host.isConnected) return detach();
      if (doc.visibilityState === 'hidden') hide();
    }
    win.addEventListener('blur', onBlur);
    doc.addEventListener('visibilitychange', onVisibility);
    render();
    return { hide, isShown: () => up };
  }

  /** The 24 words of `phrase`, numbered in as many columns as fit (four on a desktop; on a phone
   *  the fourth ran past the screen's edge, 2026-11-27), covered until Show the words.
   *  `opts.onChange(shown)` is called each time the cover is drawn, covered or shown, the first
   *  time included: a Copy button beside the words is there only while they are shown (BUG-214),
   *  as on the desktop.
   *  Under the shown words stands "I have saved these words": it is how the browser knows the account
   *  is backed up (HosKey.backedUp, /shared/key-store.js; BUG-618), so it is there only while they
   *  can be read. */
  function words(host, phrase, opts) {
    const list = String(phrase || '').trim().split(/\s+/).filter(Boolean);
    const doc = host.ownerDocument;
    const grid = (shown) => (body) => {
      body.style.cssText = 'display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,8.5em),1fr));gap:var(--space-sm);margin:var(--space-lg) 0 var(--space-sm)';
      list.forEach((word, i) => {
        const cell = doc.createElement('div');
        cell.className = 'phrase-cover-cell';
        cell.style.cssText = 'background:var(--bg);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-sm) var(--space-md);display:flex;align-items:baseline;gap:var(--space-sm)';
        const n = doc.createElement('span');
        n.textContent = (i + 1) + '.';
        n.style.cssText = 'font-size:.6rem;color:var(--text-muted);min-width:16px;text-align:right';
        const w = doc.createElement('span');
        w.className = 'phrase-cover-word';
        w.textContent = shown ? word : WORDS.coveredWord;
        w.style.cssText = 'font-size:.84rem;font-weight:600;font-family:monospace;color:' + (shown ? 'var(--accent)' : 'var(--text-muted)');
        cell.append(n, w);
        body.appendChild(cell);
      });
    };
    const beside = (doc) => {
      const key = root.HosKey;
      const line = doc.createElement('div');
      line.className = 'phrase-cover-saved';
      line.style.cssText = LINE_STYLE + 'color:var(--success);';
      if (!key || key.backups().includes('phrase')) {
        line.textContent = key ? WORDS.savedNoted : '';
        return line;
      }
      const b = doc.createElement('button');
      b.type = 'button';
      b.className = 'phrase-cover-save';
      b.textContent = WORDS.saved;
      if (root.i18n) root.i18n.hint(b, 'phrase_cover.saved_hint');
      b.style.cssText = BUTTON_STYLE + 'background:var(--accent);border:none;color:var(--text-on-accent);font-weight:700;';
      b.addEventListener('click', () => { key.backedUp('phrase'); line.replaceChildren(); line.textContent = WORDS.savedNoted; });
      line.appendChild(b);
      return line;
    };
    return cover(host, { covered: grid(false), shown: grid(true), beside, say: { warning: 'warning', show: 'show', hide: 'hide' }, onChange: opts && opts.onChange });
  }

  /** A code that carries the account (the device-link QR and its text), drawn into `body` by
   *  `draw(body)`, covered until Show the code: in its place a blank square. */
  function code(host, draw) {
    const doc = host.ownerDocument;
    const covered = (body) => {
      const square = doc.createElement('div');
      square.className = 'phrase-cover-code-hidden';
      square.textContent = WORDS.codeHidden;
      square.style.cssText = 'width:220px;max-width:100%;aspect-ratio:1;margin:0 auto;display:flex;align-items:center;justify-content:center;background:var(--bg);border:1px dashed var(--border);border-radius:var(--radius);color:var(--text-muted);font-size:.8rem';
      body.appendChild(square);
    };
    return cover(host, { covered, shown: draw, say: { warning: 'codeWarning', show: 'showCode', hide: 'hideCode' } });
  }

  const api = { words, code, WORDS, HOLD_SECONDS };
  root.HosPhraseCover = api;
  if (typeof module === 'object' && module && module.exports) module.exports = api;
})(typeof window !== 'undefined' ? window : globalThis);
