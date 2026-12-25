/**
 * The text pinned at the top of a room (2026-12-24, docs/design/chat-channels.md section 8): what
 * the room is for and how to use it, above its messages, in the chat and in the visitors' read-only
 * view. The website's twin of the desktop app's src/gui/pages/chat/pinned_text.rs.
 *
 * WHAT IS SHOWN: the room's own text (`pinned_text` in the channel list), and in a room without
 * one its newest pinned message with who wrote it. A default channel's text that is still the one
 * it came with is shown in the reader's language, with its glossary terms, by the key
 * `chat.room_text.<id>`; an admin's own words are shown as they wrote them, their web addresses as
 * links. Everything goes in as text, never as markup.
 *
 * FOLDED: a press folds it to one line and another opens it, kept in this browser with the text's
 * fingerprint, so a room's new text is shown open once more. A long text scrolls in a third of the
 * room (messages.css).
 */
(function () {
  'use strict';

  const KEPT = 'humanity_pinned_folded';
  const words = () => window.i18n;

  /** The word key of room `id`'s text when `text` is still ours, else ''. */
  function keyFor(id, text) {
    const key = 'chat.room_text.' + String(id || '').replace(/-/g, '_');
    const en = ((window.HOS_I18N_EN || {}).chat || {}).room_text || {};
    const ours = en[key.slice('chat.room_text.'.length)];
    return text && typeof ours === 'string' && words().plain(ours) === text ? key : '';
  }

  /** Put a room's text into `el`: ours by its key, an admin's own as written, addresses as links. */
  function fill(el, id, text) {
    const key = keyFor(id, text);
    if (key) return words().fill(el, key);
    el.textContent = '';
    const parts = window.HosMessageLinks ? window.HosMessageLinks.parts(String(text || '')) : [String(text || '')];
    for (const p of parts) {
      if (typeof p === 'string') { el.appendChild(document.createTextNode(p)); continue; }
      const a = document.createElement('a');
      a.href = p.url;
      a.target = '_blank';
      a.rel = 'noopener';
      a.textContent = p.words || p.url;
      el.appendChild(a);
      if (p.words) el.appendChild(document.createTextNode(' (' + p.site + ')'));
    }
    return el;
  }

  function foldedRooms() {
    try { const o = JSON.parse(localStorage.getItem(KEPT) || '{}'); return o && typeof o === 'object' ? o : {}; } catch (e) { return {}; }
  }

  /** What stands at the top of room `ch` with these pinned messages: { text, by, more }, or null. */
  function of(ch, pins) {
    const list = pins || [];
    if (ch && ch.pinned_text) return { text: ch.pinned_text, by: '', more: list.length };
    const newest = list[list.length - 1];
    return newest ? { text: String(newest.content || ''), by: String(newest.from_name || ''), more: list.length - 1 } : null;
  }

  /**
   * Draw the strip into `box` for room `ch` (null: no room is open) with its pinned messages;
   * `openPins` opens their list. Drawn again whenever the room, its text or its pins change.
   */
  function draw(box, ch, pins, openPins) {
    if (!box || !words()) return;
    const p = ch ? of(ch, pins) : null;
    box.textContent = '';
    box.hidden = !p;
    if (!p) return;
    const t = (k, v) => words().t(k, v);
    const mark = words().fingerprint(p.text);
    const folded = foldedRooms()[ch.id] === mark;
    box.classList.toggle('folded', folded);
    box.setAttribute('aria-label', t('chat.pinned_text.title'));

    const body = document.createElement('div');
    body.className = 'room-pinned-body';
    if (p.by && !folded) {
      const by = document.createElement('div');
      by.className = 'room-pinned-by';
      by.textContent = t('chat.pinned_text.by', { name: p.by });
      body.appendChild(by);
    }
    const text = document.createElement('div');
    text.className = 'room-pinned-words';
    text.id = 'room-pinned-words';
    fill(text, ch.id, p.text);
    // A text that scrolls can be read with the arrow keys too.
    if (!folded) text.tabIndex = 0;
    body.appendChild(text);
    if (p.more > 0 && !folded) {
      const more = document.createElement('button');
      more.type = 'button';
      more.className = 'hos-button ghost room-pinned-more';
      more.textContent = words().tn('chat.pinned_text.more', p.more);
      words().hint(more, 'chat.pinned_text.more_hint');
      more.addEventListener('click', openPins);
      body.appendChild(more);
    }

    const turn = () => {
      const kept = foldedRooms();
      if (folded) delete kept[ch.id]; else kept[ch.id] = mark;
      try { localStorage.setItem(KEPT, JSON.stringify(kept)); } catch (e) { /* a private window: folded until the page closes is not kept */ }
      draw(box, ch, pins, openPins);
      const again = box.querySelector('.room-pinned-fold');
      if (again) again.focus();
    };
    const fold = document.createElement('button');
    fold.type = 'button';
    fold.className = 'room-pinned-fold';
    fold.setAttribute('aria-expanded', String(!folded));
    fold.setAttribute('aria-controls', 'room-pinned-words');
    fold.setAttribute('aria-label', t('chat.pinned_text.title'));
    words().hint(fold, folded ? 'chat.pinned_text.open_hint' : 'chat.pinned_text.fold_hint');
    const picture = typeof window.hosIcon === 'function' ? window.hosIcon(folded ? 'triangle-right' : 'triangle-down', 12) : '';
    if (picture) fold.innerHTML = picture;
    fold.addEventListener('click', turn);
    // Folded, the line itself opens it too, as the desktop app's.
    if (folded) text.addEventListener('click', turn);
    box.append(body, fold);
    if (window.hosEmoji) window.hosEmoji.parse(text);
  }

  window.HosPinnedText = { keyFor: keyFor, fill: fill, of: of, draw: draw };
})();
