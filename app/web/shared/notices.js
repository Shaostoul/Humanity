/* notices.js: the pop-up notices, a short line that says something happened ("Copied", "Could not
 * save"), gone by itself. The web twin of the desktop app's src/gui/widgets/toasts.rs
 * (docs/design/navigation-redesign.md 13.27, 2026-12-23).
 *
 *   hosNotice(words, kind)      kind: 'success' (2.6 s), 'info' (12 s, one to read), 'error' (12 s)
 *
 * WITH THE FOUR CORNERS THEY COME OUT FROM UNDER THE BELL (the operator: "Oh, what if we have the
 * notifications cascade off to the left of the WIP button?"; the bell and the language button stand between
 * it and them since the same evening, 13.28). The newest slides out from under the bell along the top bar, each older one is pushed further left, and as one goes the rest close up, so a
 * notice covers nothing of the page. The bar's empty middle (shell.js .hos-bar-gap) is the room. One that
 * does not fit on a line there (a long one, a narrow window) stands under the bar at the same end, wrapped.
 *
 * ELSEWHERE (another top bar, a phone) they stack upward from the bottom middle, above what stands there.
 *
 * A notice takes NO CLICK: it lies over the page for a moment, and a press goes to what is under it
 * (BUG-316 in the app). Screen readers read it (role=status). The words are set as text, never markup.
 * The page's script gives the words, by their key: this file has none of its own.
 *
 * Use it instead of the browser's own alert(), which stops the page until it is pressed.
 */
(function () {
  'use strict';
  if (window.hosNotice) return;

  var LIFE = { success: 2600, info: 12000, error: 12000 };
  var ICON = { success: 'check', info: 'info', error: 'warning' };
  var MOVE = 220;   // how long one takes to slide out, and the rest to close up after one, in ms
  var GAP = 4;      // between two
  var SIDE = 16;    // the room one keeps from the page's sides
  var MOST = 7;     // more than this at once: the oldest goes

  var css = [
    // Over everything, as in the app (layer 1), and never in the way of a press.
    '#hos-notices{position:fixed;inset:0;z-index:var(--z-tooltip);pointer-events:none;}',
    '.hos-notice{position:fixed;display:flex;align-items:center;gap:9px;box-sizing:border-box;font-size:var(--text-base);line-height:1.3;transition:opacity .22s,width .22s cubic-bezier(.22,1,.36,1),right .22s cubic-bezier(.22,1,.36,1);}',
    '.hos-notice.success{--notice:var(--success);}.hos-notice.info{--notice:var(--accent);}.hos-notice.error{--notice:var(--danger);}',
    '.hos-notice-icon{display:inline-flex;flex:none;}',
    // In the bar: both ends lean as System's section does (shell.js .hos-band-wip), edged in the kind's
    // colour round a dark shade of it. --lean is the bar's height.
    '.hos-notice.in-bar{overflow:hidden;white-space:nowrap;padding:0;color:var(--text-strong);background:var(--notice);clip-path:polygon(0 0,calc(100% - var(--lean)) 0,100% 100%,var(--lean) 100%);}',
    '.hos-notice.in-bar::before{content:"";position:absolute;inset:0;background:color-mix(in srgb,var(--notice) 32%,var(--bg));clip-path:polygon(2.4px 1px,calc(100% - var(--lean) - .4px) 1px,calc(100% - 2.4px) calc(100% - 1px),calc(var(--lean) + .4px) calc(100% - 1px));}',
    '.hos-notice.in-bar>*{position:relative;}',
    '.hos-notice.in-bar .hos-notice-icon{margin-left:calc(var(--lean) + 14px);color:color-mix(in srgb,var(--notice) 75%,var(--text-strong));}',
    // In a box of its own.
    '.hos-notice.boxed{padding:9px 14px;max-width:min(760px,calc(100vw - 2 * ' + SIDE + 'px));overflow-wrap:anywhere;white-space:pre-line;color:var(--text);background:var(--bg-card);border:1.5px solid var(--notice);border-radius:var(--radius);}',
    '.hos-notice.boxed .hos-notice-icon{color:var(--notice);}',
    // (Reduce Motion stills them with everything else: theme.css, [data-reduced-motion].)
  ].join('\n');

  var list = [];    // {el, words, kind, going, timer}, the oldest first
  var box = null;

  function holder() {
    if (box && box.isConnected) return box;
    var style = document.createElement('style');
    style.textContent = css;
    document.head.appendChild(style);
    box = document.createElement('div');
    box.id = 'hos-notices';
    box.setAttribute('role', 'status');
    document.body.appendChild(box);
    window.addEventListener('resize', place);
    return box;
  }

  /** The top bar's empty middle, or null where there is none (another top bar, a phone, before the bar is drawn). */
  function room() {
    if (document.documentElement.getAttribute('data-topbar') !== 'corners') return null;
    var gap = document.querySelector('.hub-nav .hos-bar-gap'), bar = gap && gap.closest('.hos-bar');
    var g = gap && gap.getBoundingClientRect(), b = bar && bar.getBoundingClientRect();
    return b && b.height ? { left: g.left, right: g.right, top: b.top, height: b.height } : null;
  }

  // Every notice where it stands now, the newest first. One that is going takes no room, so the rest close up.
  function place() {
    if (!box) return;
    var seen = document.documentElement.clientWidth, bar = room();
    var pageRight = seen - parseFloat(getComputedStyle(document.body).paddingRight || 0);
    var right = bar ? bar.right - GAP : 0, under = bar ? bar.top + bar.height + 2 * GAP : 0;
    list.slice().reverse().forEach(function (n) {
      var el = n.el;
      if (!bar) return;
      if (n.going && !el.classList.contains('in-bar')) return;
      el.style.setProperty('--lean', bar.height + 'px');
      // From its left slant to its right one along the bar's top edge: the lean, 14 px, the icon and
      // the words, 14 px (toasts.rs beside_bell).
      var wide = bar.height + 14 + n.line + 14;
      if (n.going || (n.fits && right - wide >= bar.left)) {
        el.className = 'hos-notice in-bar ' + n.kind;
        el.style.left = el.style.bottom = '';
        el.style.top = bar.top + 'px';
        el.style.height = bar.height + 'px';
        el.style.right = (seen - right - bar.height) + 'px';
        el.style.width = (n.going || n.fresh ? bar.height : wide + bar.height) + 'px';
        if (!n.going) right -= wide + GAP;
      } else {
        el.className = 'hos-notice boxed ' + n.kind;
        el.style.left = el.style.bottom = el.style.width = el.style.height = '';
        el.style.top = under + 'px';
        el.style.right = (seen - pageRight + SIDE) + 'px';
        under += el.offsetHeight + GAP;
      }
    });
    if (bar) return;
    // From the bottom middle up, the oldest lowest.
    var up = 48;
    list.forEach(function (n) {
      if (n.going) return;
      var el = n.el;
      el.className = 'hos-notice boxed ' + n.kind;
      el.style.top = el.style.width = el.style.height = el.style.right = '';
      el.style.bottom = 'calc(var(--hos-bottom-h, 0px) + ' + up + 'px)';
      el.style.left = Math.max(SIDE, Math.round((seen - el.offsetWidth) / 2)) + 'px';
      up += el.offsetHeight + GAP;
    });
  }

  function drop(n) {
    if (n.going) return;
    n.going = true;
    clearTimeout(n.timer);
    n.el.style.opacity = '0';
    place();
    setTimeout(function () {
      n.el.remove();
      list = list.filter(function (o) { return o !== n; });
      place();
    }, MOVE);
  }

  window.hosNotice = function (words, kind) {
    words = String(words == null ? '' : words).trim();
    if (!words) return;
    kind = LIFE[kind] ? kind : 'info';
    var host = holder();
    // The same words are never there twice: said again, they are the newest, with their time started over.
    list.filter(function (n) { return n.words === words; }).forEach(function (n) {
      clearTimeout(n.timer);
      n.el.remove();
      list.splice(list.indexOf(n), 1);
    });
    while (list.length >= MOST) list.shift().el.remove();

    var el = document.createElement('div'), icon = document.createElement('span'), text = document.createElement('span');
    icon.className = 'hos-notice-icon';
    icon.setAttribute('aria-hidden', 'true');
    // A drawing from data/gui/icons/ by its name, made by icons.js: no words in it.
    if (window.hosIcon) icon.innerHTML = hosIcon(ICON[kind], 20);
    text.textContent = words;
    el.append(icon, text);
    // How wide the icon and the words are on one line.
    el.className = 'hos-notice in-bar ' + kind;
    host.appendChild(el);
    var n = { el: el, words: words, kind: kind, going: false, fits: !/\n/.test(words), line: Math.ceil(text.getBoundingClientRect().right - icon.getBoundingClientRect().left), fresh: true };
    list.push(n);
    // At the bell first, then out from under it.
    place();
    void el.offsetWidth;
    n.fresh = false;
    place();
    n.timer = setTimeout(function () { drop(n); }, LIFE[kind]);
  };
})();
