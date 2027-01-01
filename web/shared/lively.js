/* shared/lively.js: what CSS alone cannot give the lively controls of lively.css (2027-01-01,
   docs/design/ui-system.md, "Lively controls"), the twins of the app's src/gui/widgets/before_after.rs,
   picture_cards.rs and marked_slider.rs. It wires every one on the page, and those a page hands it later.

   - .hos-before-after: two <img>, two <span> names, an <i> line and an <input type="range"> over it all, which
     makes it work by mouse, finger and keyboard alike. --at is where the line stands.
   - .hos-picture-card, .hos-lit: --px and --py are where the pointer is, for the light that follows it.
   - .hos-dial: an <input type="range">, an <output> and a <small> name; data-round makes it a whole turn, data-say
     as below, or "clock" for hours as a time.
   - .hos-sound-meter: a <canvas>; HosLively.meter(canvas, level, on) is told the level each frame.
   - .hos-switch: a <label> round each radio button; the light glides to the one chosen.
   - .hos-ring: HosLively.ring(el, share, words). HosLively.done(el) swells a light round anything, once.
   - .hos-heading-ground: a canvas of soft lights and stars under what is in it, which shift as the pointer moves.
   - HosLively.count(el, to, say): a number that counts up to what it is.
   - .hos-marked-slider: a .hos-slider with a <datalist>; its options are the marks (value, label), the one with
     data-best the best for most people. data-say is the key of the words over the knob, {{n}} the value. */
(function () {
  'use strict';
  var HOLD_PX = 7;
  var KNOB_R = 8;

  /** The value a dragged knob takes: a mark within HOLD_PX of it, else the value itself (marked_slider.rs value_at). */
  function held(value, min, max, long, marks) {
    var best = value, near = HOLD_PX;
    marks.forEach(function (m) {
      var far = Math.abs(m - value) / ((max - min) || 1) * long;
      if (far <= near) { near = far; best = m; }
    });
    return best;
  }

  /** The next mark over (way 1) or under (-1) a value, or the end (marked_slider.rs next_mark). */
  function nextMark(value, way, min, max, step, marks) {
    var beyond = marks.filter(function (m) { return (m - value) * way > step * 0.25; });
    return way > 0 ? Math.min.apply(null, beyond.concat(max)) : Math.max.apply(null, beyond.concat(min));
  }

  /** Which names fit, given where each begins and ends: the best, the first, the last, then the others (that_fit). */
  function thatFit(spans, first, gap) {
    var shown = spans.map(function () { return false; });
    var order = (first >= 0 ? [first] : []).concat([0, spans.length - 1], spans.map(function (_, i) { return i; }));
    order.forEach(function (i) {
      if (!spans[i]) return;
      var free = spans.every(function (s, k) { return !shown[k] || spans[i][1] + gap <= s[0] || s[1] + gap <= spans[i][0]; });
      shown[i] = shown[i] || free;
    });
    return shown;
  }

  function beforeAfter(box) {
    var range = box.querySelector('input[type="range"]');
    var names = box.querySelectorAll(':scope > span');
    function place() {
      var at = (range.value - range.min) / (range.max - range.min);
      box.style.setProperty('--at', at * 100 + '%');
      var x = at * box.clientWidth;
      if (names[0]) names[0].classList.toggle('under', x < names[0].offsetLeft + names[0].offsetWidth + 6);
      if (names[1]) names[1].classList.toggle('under', x > names[1].offsetLeft - 6);
    }
    // A press glides the line there; from the first movement on it is held and follows.
    range.addEventListener('pointermove', function (e) { if (e.buttons) box.classList.add('held'); });
    ['pointerup', 'pointercancel', 'keydown'].forEach(function (k) { range.addEventListener(k, function () { box.classList.remove('held'); }); });
    range.addEventListener('input', place);
    place();
  }

  function markedSlider(box) {
    var range = box.querySelector('input[type="range"]');
    var list = box.querySelector('datalist');
    var options = list ? Array.prototype.slice.call(list.options) : [];
    var min = Number(range.min), max = Number(range.max), step = Number(range.step) || 1;
    var at = options.map(function (o) { return Number(o.value); });
    var best = options.findIndex(function (o) { return o.hasAttribute('data-best'); });
    var share = function (v) { return (v - min) / ((max - min) || 1); };
    var out = document.createElement('output');
    var marks = options.map(function (o, i) {
      var m = document.createElement('span');
      m.className = 'mark' + (i === best ? ' best' : '');
      m.style.setProperty('--m', share(at[i]));
      box.appendChild(m);
      return m;
    });
    var names = options.map(function (o, i) {
      var n = document.createElement('span');
      n.className = 'name' + (i === best ? ' best' : '');
      n.setAttribute('aria-hidden', 'true');
      n.addEventListener('click', function () { set(at[i], true); });
      box.appendChild(n);
      return n;
    });
    box.appendChild(out);
    function long() { return Math.max(1, range.clientWidth - 2 * KNOB_R); }
    function x(v) { return KNOB_R + share(v) * long(); }
    function words(v) {
      var key = box.getAttribute('data-say');
      return key && window.i18n ? window.i18n.t(key, { n: v }) : String(v);
    }
    function draw() {
      var v = Number(range.value);
      if (window.HosWidgets) window.HosWidgets.sliderFill(range);
      out.textContent = words(v);
      var wide = out.offsetWidth;
      out.style.translate = Math.max(0, Math.min(box.clientWidth - wide, x(v) - wide / 2)) + 'px 0';
      range.setAttribute('aria-valuetext', out.textContent);
      marks.forEach(function (m, i) { m.classList.toggle('past', at[i] <= v); });
      names.forEach(function (n, i) { n.classList.toggle('on', Math.abs(at[i] - v) < step / 2); });
    }
    function lay() {
      names.forEach(function (n, i) { n.hidden = false; n.textContent = options[i].label || words(at[i]); });
      var spans = names.map(function (n, i) {
        var wide = n.offsetWidth;
        var from = Math.max(0, Math.min(box.clientWidth - wide, x(at[i]) - wide / 2));
        n.style.left = from + 'px';
        return [from, from + wide];
      });
      thatFit(spans, best, 6).forEach(function (on, i) { names[i].hidden = !on; });
      draw();
    }
    function set(v, tell) {
      range.value = v;
      draw();
      if (tell) range.dispatchEvent(new Event('change', { bubbles: true }));
    }
    var dragging = false;
    range.addEventListener('pointerdown', function () { dragging = true; });
    ['pointerup', 'pointercancel'].forEach(function (k) { range.addEventListener(k, function () { dragging = false; }); });
    range.addEventListener('input', function () {
      if (dragging) range.value = held(Number(range.value), min, max, long(), at);
      draw();
    });
    range.addEventListener('keydown', function (e) {
      if (e.key !== 'PageUp' && e.key !== 'PageDown') return;
      e.preventDefault();
      set(nextMark(Number(range.value), e.key === 'PageUp' ? 1 : -1, min, max, step, at), true);
    });
    if (window.ResizeObserver) new ResizeObserver(lay).observe(box);
    window.addEventListener('languagechange', lay);
    lay();
  }

  var TAU = 2 * Math.PI;
  function still() { return document.documentElement.hasAttribute('data-reduced-motion'); }
  function token(name) { return getComputedStyle(document.documentElement).getPropertyValue(name).trim(); }

  /** A dial's rail: how much of a turn, and where it begins (dial.rs sweep, angle). */
  function angleOf(share, round) { return round ? share * TAU - TAU / 4 : TAU / 4 + TAU / 8 + share * TAU * 0.75; }
  /** How far along the rail a pointer is (dial.rs share_at): over the gap the knob stays at its end. */
  function shareAt(dx, dy, now, round) {
    var turned = Math.atan2(dy, dx) - angleOf(0, round);
    turned = ((turned % TAU) + TAU) % TAU / (round ? TAU : TAU * 0.75);
    if (round) return Math.min(1, turned);
    return turned > 1 || Math.abs(turned - now) > 0.6 ? (now > 0.5 ? 1 : 0) : turned;
  }

  function dial(box) {
    var range = box.querySelector('input[type="range"]'), out = box.querySelector('output');
    var round = box.hasAttribute('data-round');
    var min = Number(range.min), max = Number(range.max), step = Number(range.step) || 1;
    var NS = 'http://www.w3.org/2000/svg', svg = document.createElementNS(NS, 'svg'), part = {};
    svg.setAttribute('viewBox', '0 0 150 150');
    svg.setAttribute('aria-hidden', 'true');
    [['face', 'circle'], ['rail', 'path'], ['halo', 'path'], ['done', 'path'], ['knob', 'circle']].forEach(function (p) {
      part[p[0]] = svg.appendChild(document.createElementNS(NS, p[1]));
      part[p[0]].setAttribute('class', p[0]);
    });
    ['cx', 'cy'].forEach(function (a) { part.face.setAttribute(a, 75); });
    part.face.setAttribute('r', 50);
    box.insertBefore(svg, out);
    function at(share) { var a = angleOf(share, round); return [75 + 63 * Math.cos(a), 75 + 63 * Math.sin(a)]; }
    function arc(to) {
      var d = 'M' + at(0), n = Math.max(1, Math.ceil(to * 24));
      for (var k = 1; k <= n; k++) { var s = to * k / n; d += 'A63 63 0 0 1 ' + at(s); }
      return d;
    }
    part.rail.setAttribute('d', arc(1));
    var shown = null, frame = 0;
    function words(v) {
      var say = box.getAttribute('data-say');
      if (say === 'clock') { var m = Math.round(v * 60) % 1440; return ('0' + Math.floor(m / 60)).slice(-2) + ':' + ('0' + m % 60).slice(-2); }
      return say && window.i18n ? window.i18n.t(say, { n: v }) : String(v);
    }
    function paint() {
      part.halo.setAttribute('d', arc(Math.max(0, shown)));
      part.done.setAttribute('d', arc(Math.max(0, shown)));
      var p = at(shown);
      part.knob.setAttribute('cx', p[0]);
      part.knob.setAttribute('cy', p[1]);
    }
    function go() {
      frame = 0;
      var to = (range.value - min) / (max - min);
      if (round && Math.abs(to - shown) > 0.5) shown += Math.sign(to - shown);
      shown += (to - shown) * (box.classList.contains('held') ? 0.7 : 0.25);
      if (still() || Math.abs(to - shown) < 0.002) shown = to;
      paint();
      if (shown !== to) frame = requestAnimationFrame(go);
    }
    function draw() {
      out.textContent = words(Number(range.value));
      range.setAttribute('aria-valuetext', out.textContent);
      if (shown === null) shown = (range.value - min) / (max - min);
      if (!frame) go();
    }
    function turn(e) {
      var r = box.getBoundingClientRect(), dx = e.clientX - r.left - r.width / 2, dy = e.clientY - r.top - r.height / 2;
      if (Math.hypot(dx, dy) < r.width * 0.1) return;
      var v = min + shareAt(dx, dy, (range.value - min) / (max - min), round) * (max - min);
      v = Math.round((v - min) / step) * step + min;
      range.value = round && v >= max ? min : v;
      range.dispatchEvent(new Event('input', { bubbles: true }));
    }
    box.addEventListener('pointerdown', function (e) { box.setPointerCapture(e.pointerId); range.focus({ focusVisible: false }); turn(e); });
    box.addEventListener('pointermove', function (e) { if (e.buttons) { box.classList.add('held'); turn(e); } });
    ['pointerup', 'pointercancel'].forEach(function (k) { box.addEventListener(k, function () { box.classList.remove('held'); range.dispatchEvent(new Event('change', { bubbles: true })); }); });
    range.addEventListener('input', draw);
    window.addEventListener('languagechange', draw);
    draw();
  }

  /** A sound meter's next state (sound_meter.rs next): up at once, down softly, the loudest held for a second. */
  function meterNext(k, level, now, dt) {
    level = isFinite(level) ? Math.min(1, Math.max(0, level)) : 0;
    var shown = Math.max(level, k.shown - 1.6 * dt);
    if (shown >= k.top) return { shown: shown, top: shown, topAt: now };
    return { shown: shown, top: now - k.topAt > 1 ? Math.max(shown, k.top - 0.8 * dt) : k.top, topAt: k.topAt };
  }

  function meter(canvas, level, on) {
    var now = performance.now() / 1000, was = canvas._hosMeter || { shown: 0, top: 0, topAt: 0, at: now };
    var k = canvas._hosMeter = meterNext(was, on ? level : 0, now, Math.min(0.1, now - was.at));
    k.at = now;
    var ratio = window.devicePixelRatio || 1, w = canvas.clientWidth, h = canvas.clientHeight, c = canvas.getContext('2d');
    if (canvas.width !== Math.round(w * ratio)) { canvas.width = Math.round(w * ratio); canvas.height = Math.round(h * ratio); }
    c.setTransform(ratio, 0, 0, ratio, 0, 0);
    c.clearRect(0, 0, w, h);
    var gap = 2, bars = Math.max(4, Math.floor((w + gap) / 7)), wide = (w + gap) / bars - gap;
    var ink = function (s) { return token(s <= 0.7 ? '--success' : s <= 0.88 ? '--warning' : '--danger'); };
    for (var i = 0; i < bars; i++) {
      c.globalAlpha = 0.35;
      c.fillStyle = token('--slider-track');
      c.fillRect(i * (wide + gap), 0, wide, h);
      c.globalAlpha = Math.min(1, Math.max(0, k.shown * bars - i));
      c.fillStyle = ink((i + 1) / bars);
      c.fillRect(i * (wide + gap), 0, wide, h);
    }
    c.globalAlpha = 1;
    if (k.top > 0.01) { c.fillStyle = ink(k.top); c.fillRect(k.top * w - 2, 0, 2, h); }
    return on || k.top > 0;
  }

  /** A light swells round `el` and goes, once. With Reduce motion on there is none. */
  function done(el) {
    el.classList.remove('hos-done');
    void el.offsetWidth;
    el.classList.add('hos-done');
    el.addEventListener('animationend', function () { el.classList.remove('hos-done'); }, { once: true });
  }

  function ring(el, share, words) {
    var whole = share >= 1, was = el.classList.contains('whole');
    el.style.setProperty('--share', Math.min(1, Math.max(0, share)));
    el.classList.toggle('whole', whole);
    el.textContent = words;
    if (whole && !was && el.hasAttribute('data-seen')) setTimeout(function () { done(el); }, still() ? 0 : 350);
    el.setAttribute('data-seen', '');
  }

  /** A number counts from where it stands to `to` in under a second; `say` makes its words. */
  function count(el, to, say) {
    var at = el._hosCount || 0, last = performance.now();
    el._hosCount = to;
    if (still()) { el.textContent = say(to); return; }
    (function go(now) {
      if (el._hosCount !== to) return;
      at += (to - at) * (1 - Math.exp(-Math.min(50, Math.max(0, now - last)) / 160));
      last = now;
      if (Math.abs(to - at) < 0.002 * Math.max(1, Math.abs(to))) at = to;
      el.textContent = say(at);
      if (at !== to) requestAnimationFrame(go);
    })(last);
  }

  /** A number from 0 to 1 for a star, the app's own (touches.rs of_star), so both grounds have the same stars. */
  function ofStar(k, what) {
    var h = (Math.imul(k, 0x9E3779B9) ^ ((Math.imul(what, 0x85EBCA6B) + 0x12345678) | 0)) >>> 0;
    h = Math.imul(h ^ (h >>> 15), 0x2C1B3C6D) >>> 0;
    h = Math.imul(h ^ (h >>> 12), 0x297A2D39) >>> 0;
    return ((h ^ (h >>> 15)) >>> 0) / 4294967295;
  }

  function headingGround(box) {
    var canvas = document.createElement('canvas'), c = canvas.getContext('2d'), lean = [0, 0], to = [0, 0], frame = 0, words = [];
    canvas.setAttribute('aria-hidden', 'true');
    box.insertBefore(canvas, box.firstChild);
    function paint() {
      var ratio = window.devicePixelRatio || 1, w = box.clientWidth, h = box.clientHeight;
      canvas.width = Math.round(w * ratio);
      canvas.height = Math.round(h * ratio);
      c.setTransform(ratio, 0, 0, ratio, 0, 0);
      [[0.12, 0.2, 26, '--accent', 0.20], [0.55, 1.1, 14, '--info', 0.14], [0.92, 0.1, 40, '--success', 0.10]].forEach(function (l) {
        var r = Math.min(420, Math.max(120, w * 0.3)), x = l[0] * w - lean[0] * l[2], y = l[1] * h - lean[1] * l[2];
        var g = c.createRadialGradient(x, y, 0, x, y, r), ink = token(l[3]);
        [[0, 1], [0.25, 0.5625], [0.5, 0.25], [0.75, 0.0625], [1, 0]].forEach(function (s) { g.addColorStop(s[0], 'color-mix(in srgb, ' + ink + ' ' + 100 * l[4] * s[1] + '%, transparent)'); });
        c.fillStyle = g;
        c.fillRect(0, 0, w, h);
      });
      c.fillStyle = token('--text-strong');
      for (var k = 0; k < 46; k++) {
        var near = ofStar(k, 3), deep = 3 + 12 * near, x0 = ofStar(k, 1) * w, y0 = ofStar(k, 2) * h;
        if (words.some(function (r) { return x0 > r[0] && y0 > r[1] && x0 < r[2] && y0 < r[3]; })) continue;
        c.globalAlpha = 0.18 + 0.45 * near;
        c.beginPath();
        c.arc(ofStar(k, 1) * w - lean[0] * deep, ofStar(k, 2) * h - lean[1] * deep, 0.5 + 0.9 * near * near, 0, TAU);
        c.fill();
      }
      c.globalAlpha = 1;
    }
    /** Where the lines of words are, with room round them: no star stands there, for one beside a letter reads as a comma. */
    function measure() {
      var from = box.getBoundingClientRect(), texts = document.createTreeWalker(box, NodeFilter.SHOW_TEXT), line = document.createRange(), text;
      words = [];
      while ((text = texts.nextNode())) {
        if (!text.data.trim()) continue;
        line.selectNodeContents(text);
        for (var r of line.getClientRects()) words.push([r.left - from.left - 17, r.top - from.top - 17, r.right - from.left + 17, r.bottom - from.top + 17]);
      }
      paint();
    }
    function go() {
      frame = 0;
      var far = 0;
      [0, 1].forEach(function (i) {
        lean[i] = still() || Math.abs(to[i] - lean[i]) < 0.002 ? to[i] : lean[i] + (to[i] - lean[i]) * 0.09;
        far += Math.abs(to[i] - lean[i]);
      });
      paint();
      if (far > 0) frame = requestAnimationFrame(go);
    }
    document.addEventListener('pointermove', function (e) {
      if (still()) return;
      to = [2 * e.clientX / innerWidth - 1, 2 * e.clientY / innerHeight - 1];
      if (!frame) frame = requestAnimationFrame(go);
    }, { passive: true });
    if (window.ResizeObserver) new ResizeObserver(measure).observe(box);
    window.addEventListener('languagechange', measure);
    measure();
  }

  function glide(box) {
    var light = box.appendChild(document.createElement('i'));
    function place() {
      var on = box.querySelector('label:has(:checked)');
      light.style.width = (on ? on.offsetWidth : 0) + 'px';
      light.style.translate = (on ? on.offsetLeft : 0) + 'px 0';
    }
    box.addEventListener('change', place);
    if (window.ResizeObserver) new ResizeObserver(place).observe(box);
    place();
  }

  function wire(root) {
    (root || document).querySelectorAll('.hos-switch:not([data-wired])').forEach(function (b) { b.setAttribute('data-wired', ''); glide(b); });
    (root || document).querySelectorAll('.hos-dial:not([data-wired])').forEach(function (b) { b.setAttribute('data-wired', ''); dial(b); });
    (root || document).querySelectorAll('.hos-heading-ground:not([data-wired])').forEach(function (b) { b.setAttribute('data-wired', ''); headingGround(b); });
    (root || document).querySelectorAll('.hos-before-after:not([data-wired])').forEach(function (b) { b.setAttribute('data-wired', ''); beforeAfter(b); });
    (root || document).querySelectorAll('.hos-marked-slider:not([data-wired])').forEach(function (b) { b.setAttribute('data-wired', ''); markedSlider(b); });
  }

  if (typeof document !== 'undefined') {
    document.addEventListener('pointermove', function (e) {
      var card = e.target && e.target.closest ? e.target.closest('.hos-picture-card, .hos-lit') : null;
      if (!card) return;
      var r = card.getBoundingClientRect();
      card.style.setProperty('--px', (e.clientX - r.left) + 'px');
      card.style.setProperty('--py', (e.clientY - r.top) + 'px');
    }, { passive: true });
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', function () { wire(); });
    else wire();
    window.HosLively = { wire: wire, meter: meter, ring: ring, done: done, count: count };
  }
  if (typeof module !== 'undefined') module.exports = { held: held, nextMark: nextMark, thatFit: thatFit, angleOf: angleOf, shareAt: shareAt, meterNext: meterNext, ofStar: ofStar };
})();
