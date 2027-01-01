/* shared/lively.js: what CSS alone cannot give the lively controls of lively.css (2027-01-01,
   docs/design/ui-system.md, "Lively controls"), the twins of the app's src/gui/widgets/before_after.rs,
   picture_cards.rs and marked_slider.rs. It wires every one on the page, and those a page hands it later.

   - .hos-before-after: two <img>, two <span> names, an <i> line and an <input type="range"> over it all, which
     makes it work by mouse, finger and keyboard alike. --at is where the line stands.
   - .hos-picture-card, .hos-lit: --px and --py are where the pointer is, for the light that follows it.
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

  function wire(root) {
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
    window.HosLively = { wire: wire };
  }
  if (typeof module !== 'undefined') module.exports = { held: held, nextMark: nextMark, thatFit: thatFit };
})();
