// ── page-guide.js ─────────────────────────────────────────
// EVERY PAGE'S GUIDE, ON THE PAGE (2026-12-24, docs/design/page-guides.md), the web twin of the desktop
// app's src/gui/widgets/page_guide.rs. The operator: "Does everything have their guide/tutorial built
// into them? I imagine most should be always visible since we have so much screen real estate."
//
// The words are the page's topics in /data/help/topics.json (what the help panel shows); how much room
// they take and which pages start folded are /data/help/page_guides.json. Both are the app's files.
//
// WHERE IT STANDS (`place`, the app's rule; the side and over hang from the right edge in page-guide.css): in the empty strip right of a one-column page's column,
// which never moves for it; else down the right side of the page while the page keeps `least_page`;
// else folded, and over the page's right side when the person opens it there. Not on a phone, not on
// the front door, not in the chat box, not on a page with no topic.
//
// Open or folded is kept in this browser for each page (localStorage `hos_page_guides`), but not for a
// guide opened over a page. With storage refused it still opens and folds.
//
// The Guide button in the top bar calls hosPageGuide.press(). A classic script in the browser, a
// CommonJS module under Node (the tests).
// ───────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  const KEPT = 'hos_page_guides';

  /** Where a guide stands. `room` is the page's own { left, right } in the window; `column` a one-column
      page's { right }, else null; `open` the person's choice or the page's start; `over` opened over it. */
  function place(sizes, room, column, open, over) {
    if (open) {
      if (column) {
        const left = column.right + sizes.gap;
        if (left + sizes.width + sizes.gap <= room.right) return { kind: 'strip', left: left };
      } else if (room.right - room.left - sizes.width - sizes.gap >= sizes.least_page) {
        return { kind: 'side' };
      }
    }
    if (over) return { kind: 'over' };
    return { kind: 'folded' };
  }

  /** The page's address as topics.json writes it. */
  function route(pathname) {
    const p = pathname.replace(/\/index\.html$/, '/').replace(/\.html$/, '').replace(/(.)\/$/, '$1');
    return p === '' ? '/' : p;
  }

  if (typeof module === 'object' && module && module.exports) {
    module.exports = { place, route };
    return;
  }

  const doc = root.document, html = doc.documentElement;
  let sizes = null, topics = [], page = '', over = false, seen = { kind: 'folded' }, fits = false, box = null, queued = false;

  const say = (key) => (root.i18n ? root.i18n.t(key) : key);
  function kept() {
    try { return JSON.parse(root.localStorage.getItem(KEPT)) || {}; } catch (e) { return {}; }
  }
  function keep(open) {
    try { root.localStorage.setItem(KEPT, JSON.stringify(Object.assign(kept(), { [page]: open }))); } catch (e) { choice = open; }
  }
  let choice = null; // this visit's choice, when the browser keeps nothing
  function wanted() {
    const k = kept()[page];
    return typeof k === 'boolean' ? k : choice !== null ? choice : !sizes.start_folded.includes(page);
  }

  function el(tag, cls, text) {
    const n = doc.createElement(tag);
    if (cls) n.className = cls;
    if (text) n.textContent = text;
    return n;
  }

  /** The guide's box, once: its name and Fold, then the topics. */
  function build() {
    box = el('aside', 'page-guide');
    box.id = 'page-guide';
    box.setAttribute('aria-label', say('page_guide.label'));
    const head = el('div', 'page-guide-head');
    head.appendChild(el('span', '', say('page_guide.label')));
    const fold = el('button', 'hos-button ghost', say('page_guide.fold'));
    fold.type = 'button';
    fold.setAttribute('data-tip', say('page_guide.fold'));
    fold.setAttribute('data-tip-desc', say('page_guide.fold_hint'));
    fold.addEventListener('click', press);
    head.appendChild(fold);
    box.appendChild(head);
    for (const t of topics) {
      box.appendChild(el('h2', '', t.title));
      for (const p of t.body || []) {
        const line = el('p');
        // topics.json is this site's own file; its few tags are drawn as the help panel draws them.
        line.innerHTML = p;
        box.appendChild(line);
      }
    }
    doc.body.appendChild(box);
  }

  /** Work out the place again and stand the guide there. */
  function lay() {
    queued = false;
    if (!topics.length) return;
    const css = getComputedStyle(html), n = (v) => parseFloat(css.getPropertyValue(v)) || 0;
    const wide = html.clientWidth;
    const room = { left: n('--hos-side-l'), right: wide - n('--hos-side-r') };
    const frame = doc.querySelector('.hos-page.column');
    const column = frame && { right: frame.getBoundingClientRect().right - parseFloat(getComputedStyle(frame).paddingRight) };
    const phone = root.matchMedia('(max-width: 768px)').matches;
    seen = phone ? { kind: 'folded' } : place(sizes, room, column, wanted(), over);
    fits = !phone && place(sizes, room, column, true, false).kind !== 'folded';
    if (seen.kind !== 'folded' && !box) build();
    html.dataset.guide = seen.kind;
    if (box) {
      box.hidden = seen.kind === 'folded';
      const nav = doc.querySelector('.hub-nav');
      const top = nav ? nav.getBoundingClientRect().bottom : 0;
      // What stands along the window's foot: the bottom two corners' bar, and the footer while it is open.
      const below = Array.from(doc.querySelectorAll('.site-footer, #hos-corners-bottom')).filter((e) => e.offsetHeight && getComputedStyle(e).position === 'fixed');
      const bottom = Math.max(0, ...below.map((e) => innerHeight - e.getBoundingClientRect().top));
      box.style.setProperty('--guide-top', Math.max(0, top) + 'px');
      box.style.setProperty('--guide-bottom', bottom + 'px');
      box.style.setProperty('--guide-left', (seen.left || 0) + 'px');
      html.style.setProperty('--guide-width', sizes.width + 'px');
      html.style.setProperty('--guide-room', sizes.width + sizes.gap + 'px');
    }
    root.dispatchEvent(new CustomEvent('hos-page-guide', { detail: seen.kind }));
  }
  function again() {
    if (!queued) { queued = true; root.requestAnimationFrame(lay); }
  }

  /** The Guide button's press: folds a guide that shows, opens one that does not. */
  function press() {
    if (!topics.length) return;
    if (seen.kind === 'strip' || seen.kind === 'side') keep(false);
    else if (seen.kind === 'over') over = false;
    else if (fits) keep(true);
    else over = true;
    lay();
  }

  root.hosPageGuide = { press: press, has: () => topics.length > 0, shows: () => seen.kind !== 'folded' };

  const read = (file) => root.fetch('/data/help/' + file, { cache: 'no-cache' }).then((r) => (r.ok ? r.json() : Promise.reject(new Error(file + ': HTTP ' + r.status))));
  page = route(root.location.pathname);
  if (page === '/' || html.hasAttribute('data-in-chat-box')) return;
  Promise.all([read('page_guides.json'), read('topics.json')])
    .then(([s, t]) => Promise.all([s, root.i18n && root.i18n.texts ? root.i18n.texts('help/topics.json', t) : t]))
    .then(([s, t]) => {
      sizes = s;
      topics = ((t.pages || {})[page] || []).map((id) => t.topics[id]).filter(Boolean);
      lay();
      root.addEventListener('resize', again);
      new ResizeObserver(again).observe(doc.body);
    })
    .catch((e) => console.warn('[HOS] This page\'s guide could not be read:', e));
})(typeof window === 'object' ? window : globalThis);
