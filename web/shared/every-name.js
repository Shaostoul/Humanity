// EVERY BUTTON'S NAME AT ONCE (docs/design/navigation-redesign.md 13.33, 2026-12-28): the web twin of the desktop's
// src/gui/widgets/hint/every.rs; keep the two in step. shell.js loads it, and label-placer.js, on the first press of
// the question mark at the end of System's column, or of its key ("show-names" in data/keybindings/web.json).
//
// - An icon in a column: its line, as under the pointer (shell.js cornerLine), on two rows at most.
// - An icon in a bar: its name alone, its picture before it, in the bar where that is free, else past the bar's edge.
// - An icon on the page: its name alone beside it, over empty page where there is a choice; one with no free place
//   beside it has none. A name several of them have (Mute room, on every room's row) shows once, at the first in sight
//   with a place, after the names only one has: those are never left out for it (issue 210).
//
// What shows its own word needs nothing. The names take no press, so every button still works. A press anywhere, the
// question mark or the key again, or Escape takes them away; nothing is kept. They show with hints off too: whoever
// presses it asks.
(function (root) {
  'use strict';

  // The desktop's numbers (every.rs): the largest an icon is, between a name and what it stands by, the rows of names
  // under or over a row of icons on the page and past a bar, how far a bar's name moves along at a time.
  var ICON_MOST = 72, GAP = 3, ROWS = 6, BAR_ROWS = 8, STEP = 8;
  // The narrowest what a button does is still worth reading in, two rows of it.
  var FEW = 90;
  // A control with words of its own: two letters together, or one of a script that writes a word in one.
  var WORDS = /\p{L}[\p{L}\p{M}]|\p{Lo}/u, WORDS_OR_NUMBER = /\p{L}[\p{L}\p{M}]|\p{Lo}|\p{N}/u;
  var holder = null, asked = 0;
  // Buttons that show only under the pointer (a room's bell), in sight while their name stands by them.
  var shown = [];
  function hideAgain() { shown.forEach(function (e) { e.style.removeProperty('opacity'); }); shown = []; }

  function el(cls, text) {
    var d = document.createElement('div');
    d.className = cls;
    if (text) d.textContent = text;
    return d;
  }
  function rect(e) { return sides(e.getBoundingClientRect()); }
  // The top bar's bands that show a short word instead of a picture, and the picture each one's name has here.
  var SHORT_WORDS = { '.hos-band-lang': 'translate', '.hos-band-size': 'search', '.hos-band-wip': 'warning' };
  function sides(r) {
    return { x0: r.left, y0: r.top, x1: r.right, y1: r.bottom, w: r.width, h: r.height, cx: r.left + r.width / 2, cy: r.top + r.height / 2 };
  }
  function box(x, y, w, h) { return { x0: x, y0: y, x1: x + w, y1: y + h }; }
  function showing(e) { var r = rect(e); return r.w > 0 && r.h > 0 && getComputedStyle(e).visibility !== 'hidden'; }
  function nameOf(e) {
    return (e.getAttribute('data-tip-title') || e.getAttribute('data-tip') || e.getAttribute('data-native-title') || e.getAttribute('aria-label') || '').trim();
  }

  // The places for the name of an icon in a bar, the nearest first: along the bar toward the window's other end, then so
  // in rows past the bar's edge, then back in those rows.
  function alongABar(wide, at, bar, w, h, fromLeft) {
    var out = [], ys = [at.cy - h / 2], steps = Math.max(0, Math.floor((wide - w) / STEP));
    for (var i = 0; i < BAR_ROWS; i++) ys.push(bar.y0 < at.y1 && bar.top ? bar.y1 + 4 + i * (h + GAP) : bar.y0 - 4 - h - i * (h + GAP));
    var put = function (y, d) { out.push(box(fromLeft ? at.x1 + d : at.x0 - d - w, y, w, h)); };
    ys.forEach(function (y) { for (var k = 0; k <= steps; k++) put(y, GAP + k * STEP); });
    ys.slice(1).forEach(function (y) { for (var k = 0; k <= steps; k++) put(y, -w - k * STEP); });
    return out;
  }

  // The places for the name of an icon on the page, the nearest first: under it, over it, after it, before it, then in
  // further rows under and over it.
  function beside(at, w, h) {
    var xs = [at.cx - w / 2, at.x0, at.x1 - w], y = at.cy - h / 2;
    var row = function (x, k, under) { var d = GAP + k * (h + GAP); return box(x, under ? at.y1 + d : at.y0 - d - h, w, h); };
    var out = [row(xs[0], 0, true), row(xs[0], 0, false), box(at.x1 + GAP, y, w, h), box(at.x0 - GAP - w, y, w, h),
      row(xs[1], 0, true), row(xs[2], 0, true), row(xs[1], 0, false), row(xs[2], 0, false)];
    for (var k = 1; k < ROWS; k++) xs.forEach(function (x) { out.push(row(x, k, true), row(x, k, false)); });
    return out;
  }

  // The icons on the page itself: a control about as large as an icon, with a name and no words, and nothing over it.
  function pageIcons(theirs) {
    return Array.prototype.filter.call(document.querySelectorAll('button, a[href], [role="button"], summary'), function (e) {
      if (theirs(e) || e.closest('[data-no-tip]') || !nameOf(e)) return false;
      var r = rect(e);
      if (!(r.w > 0 && r.h > 0) || Math.max(r.w, r.h) > ICON_MOST || WORDS_OR_NUMBER.test(e.innerText || '')) return false;
      return inSight(e, r);
    });
  }

  // Whether nothing lies over the middle of `r`, a part of `e`.
  function inSight(e, r) {
    var top = document.elementFromPoint(r.cx, r.cy);
    return !!top && (e === top || e.contains(top));
  }

  // Where the words in sight stand, a box to type in too.
  function wordsOf() {
    var out = [], walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT), part = document.createRange();
    var keep = function (e, r) { r = sides(r); if (inSight(e, r)) out.push(r); };
    while (walk.nextNode()) {
      if (!walk.currentNode.data.trim()) continue;
      part.selectNodeContents(walk.currentNode);
      Array.prototype.forEach.call(part.getClientRects(), keep.bind(null, walk.currentNode.parentNode));
    }
    Array.prototype.forEach.call(document.querySelectorAll('input, textarea'), function (e) { keep(e, e.getBoundingClientRect()); });
    return out;
  }

  // The icons with the same name together, those whose name only one has first; each in reading order, one that a
  // column's line lies over after those in sight.
  function byName(icons, lines) {
    var all = [], named = new Map();
    icons.map(function (e) {
      var at = rect(e);
      return { e: e, at: at, name: nameOf(e), under: lines.some(function (l) { return l.x0 < at.cx && at.cx < l.x1 && l.y0 < at.cy && at.cy < l.y1; }) };
    }).sort(function (a, b) { return a.under - b.under || a.at.y0 - b.at.y0 || a.at.x0 - b.at.x0; })
      .forEach(function (i) {
        if (!named.has(i.name)) all.push(named.set(i.name, []).get(i.name));
        named.get(i.name).push(i);
      });
    return all.filter(function (g) { return g.length === 1; }).concat(all.filter(function (g) { return g.length > 1; }));
  }

  function draw() {
    holder.textContent = '';
    hideAgain();
    var wide = document.documentElement.clientWidth, high = root.innerHeight;
    var bars = [document.querySelector('.hub-nav .hos-bar'), document.getElementById('hos-corners-bottom')].filter(Boolean);
    var theirs = function (e) { return e.closest('.hos-col, .hub-nav, #hos-corners-bottom'); };
    // Held a point less apart than the rows stand, so the next row is free.
    var free = new root.HosLabels.LabelPlacer({ x0: 0, y0: 0, x1: wide, y1: high }, GAP - 1);
    var icons = pageIcons(theirs);
    icons.forEach(function (e) { free.reserveExact(rect(e)); });
    var words = wordsOf(), lines = [];

    Array.prototype.forEach.call(document.querySelectorAll('.hos-col'), function (col) {
      var c = rect(col), right = /right$/.test(col.getAttribute('data-corner'));
      // The window's side, its whole height: the columns' alone.
      free.reserveExact({ x0: c.x0, y0: 0, x1: c.x1, y1: high });
      Array.prototype.filter.call(col.children, showing).forEach(function (b) {
        // Its name first, unless it stands on the button already (13.36): the line then says what the button does.
        var word = b.querySelector('.hos-corner-page-word'), said = word && word.offsetWidth > 1;
        var line = el('hos-tip-line hos-tip-col' + (right ? ' hos-tip-right' : '')), at = rect(b);
        if (!said) line.appendChild(document.createElement('b')).textContent = nameOf(b);
        var says = line.appendChild(document.createElement('span'));
        says.textContent = b.getAttribute('data-tip-desc') || '';
        line.style.top = at.y0 + 'px';
        line.style[right ? 'right' : 'left'] = (right ? wide - c.x0 : c.x1) + 'px';
        line.style.maxWidth = 'calc(var(--hos-tip-reach) - ' + Math.round(c.w) + 'px)';
        holder.appendChild(line);
        if (says.scrollHeight > 0 && says.clientWidth < FEW && says.scrollHeight > says.clientHeight) says.remove();
        if (!line.textContent) { line.remove(); return; }
        lines.push(rect(line));
        free.reserveExact(rect(line));
      });
    });

    var pictureOf = function (icon) {
      var i = el('hos-i', '');
      if (window.hosIcon) i.innerHTML = hosIcon(icon, 16);
      return i;
    };
    var put = function (name, places, pictured) {
      var n = el('hos-tip-name', name);
      if (pictured) {
        // As it is drawn on its button (Forward's is Back's, turned round).
        n.insertBefore(pictured.cloneNode(true), n.firstChild).style.transform = getComputedStyle(pictured).transform;
      }
      holder.appendChild(n);
      var r = rect(n), spot = places(Math.ceil(r.w), Math.ceil(r.h));
      if (!spot) { n.remove(); return; }
      n.style.left = spot.x0 + 'px';
      n.style.top = spot.y0 + 'px';
      return spot;
    };
    bars.forEach(function (bar) {
      var b = rect(bar);
      b.top = b.cy < high / 2;
      var held = Array.prototype.filter.call(bar.querySelectorAll('a, button, time, .hos-corner, .hos-band'), function (e) {
        return !e.closest('.hos-col') && showing(e);
      });
      held.forEach(function (e) { free.reserveExact(rect(e)); });
      // From the bar's ends inward, so the names read in the order of their icons.
      // Three bands' own short words ("EN", "100%", "WIP") do not say what they are for.
      var shortOf = function (e) { return Object.keys(SHORT_WORDS).find(function (s) { return e.matches(s); }); };
      var wordless = held.filter(function (e) { return shortOf(e) || e.matches('a, button') && e.querySelector('.hos-i') && nameOf(e) && !WORDS.test(e.innerText || ''); });
      var left = wordless.filter(function (e) { return rect(e).cx < wide / 2; });
      left.concat(wordless.slice(left.length).reverse()).forEach(function (e) {
        var at = rect(e);
        put(nameOf(e), function (w, h) { return free.place(alongABar(wide, at, b, w, h, at.cx < wide / 2)); }, e.querySelector('.hos-i') || pictureOf(SHORT_WORDS[shortOf(e)]));
      });
    });
    var empty = function (r) { return !words.some(function (t) { return t.x0 < r.x1 && r.x0 < t.x1 && t.y0 < r.y1 && r.y0 < t.y1; }); };
    byName(icons, lines).forEach(function (same) {
      var e, at, spot = put(same[0].name, function (w, h) {
        var found = null, look = function (over) {
          return same.some(function (i) { e = i.e; at = i.at; found = free.place(beside(at, w, h).filter(over)); return found; });
        };
        return look(empty) || look(function () { return true; }) ? found : null;
      });
      if (spot && getComputedStyle(e).opacity === '0') { e.style.opacity = 1; shown.push(e); }
      // A row or more away: a line from the icon to its name, under the names it passes.
      var gap = spot ? Math.max(spot.y0 - at.y1, at.y0 - spot.y1) : 0;
      if (gap <= 2 * GAP) return;
      var lead = el('hos-tip-lead');
      lead.style.left = Math.max(spot.x0, Math.min(spot.x1, at.cx)) + 'px';
      lead.style.top = (spot.y0 > at.y1 ? at.y1 : spot.y1) + 'px';
      lead.style.height = gap + 'px';
      holder.insertBefore(lead, holder.firstChild);
    });
  }

  function button() { return document.querySelector('.hos-corner-names'); }
  function on() { return !!holder; }
  // Again where the page has moved under them.
  function again() {
    if (!holder || asked) return;
    asked = requestAnimationFrame(function () { asked = 0; if (holder) draw(); });
  }
  function pressed(e) {
    // The question mark's own press turns them off itself (toggle).
    if (!(e.target && e.target.closest && e.target.closest('.hos-corner-names'))) off();
  }
  function escape(e) {
    // Left to go on: one press closes whatever else is open too (issue 212).
    if (e.key === 'Escape') off();
  }
  function listen(how) {
    document[how]('click', pressed, true);
    document[how]('keydown', escape, true);
    document[how]('scroll', again, true);
    root[how]('resize', again);
  }
  function off() {
    if (!holder) return;
    holder.remove();
    holder = null;
    hideAgain();
    listen('removeEventListener');
    if (button()) button().setAttribute('aria-pressed', 'false');
  }
  function toggle() {
    if (holder) { off(); return; }
    holder = document.body.appendChild(el('hos-every-name'));
    // A screen reader reads each control's own name.
    holder.setAttribute('aria-hidden', 'true');
    if (button()) button().setAttribute('aria-pressed', 'true');
    listen('addEventListener');
    draw();
  }

  root.HosEveryName = { toggle: toggle, off: off, on: on, places: { alongABar: alongABar, beside: beside } };
})(typeof window !== 'undefined' ? window : this);
