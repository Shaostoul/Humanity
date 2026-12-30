/* The Roadmap as a path to fly along (2026-12-25, docs/design/roadmap-flight.md): every item is a world, alive
   when it is finished, half finished while it is built and only lines while it is to come. Press one for its
   plain line, "Read more" for the whole text. The wheel, a drag, the arrow keys and the buttons move along it.

   The app's twin is src/gui/pages/roadmap/fly.rs and paint.rs. The path's numbers are
   /shared/roadmap-flight.js, the sky and the worlds /shared/space.js; the plain list is roadmap-app.js.

   Every world on the page is a button, so the keyboard and a screen reader meet the same path: the Tab key
   stops at the chosen one and the arrow keys go from there. */
(function (root) {
  'use strict';

  /** env = { document, window, t(key, vars), hint(el, key), putIcon(el, name, size), flight, space, file (worlds.json), map, toList() }. */
  function createPath(env) {
    const doc = env.document, win = env.window, T = env.t, F = env.flight;
    const box = doc.getElementById('rm-path');
    const all = F.worlds(env.map);
    const words = (i, which) => T('roadmap.items.' + all[i].item.id + '.' + which);
    const still = () => doc.documentElement.hasAttribute('data-reduced-motion');
    const state = { at: 0, to: 0, chosen: Math.max(0, F.first(all, 1)), open: false, path: null, spare: 0, held: null };
    const shown = new Map(); // a world's number: its button
    const next = all.findIndex((w) => w.part > 1), half = F.first(all, 1);
    let room = { x: 0, y: 0, w: 0, h: 0 }, ticking = false, then = 0;
    const at = {};

    function el(tag, cls, text) {
      const e = doc.createElement(tag);
      if (cls) e.className = cls;
      if (text != null) e.textContent = text;
      return e;
    }
    /** An icon by its name: no words in it. */
    function icon(name, size, cls) {
      const i = el('span', 'hos-i' + (cls ? ' ' + cls : ''));
      i.setAttribute('aria-hidden', 'true');
      env.putIcon(i, name, size);
      return i;
    }
    function button(key, press, more) {
      const b = el('button', 'cut-box cut-button' + (more.filled ? ' filled' : ''));
      b.type = 'button';
      if (more.mark) b.appendChild(more.mark);
      if (more.bare) b.setAttribute('aria-label', T(key)); else b.appendChild(el('span', '', T(key)));
      env.hint(b, key + '_hint');
      b.addEventListener('click', press);
      return b;
    }
    const far = (part) => (part === 0 ? 'alive' : part === 1 ? 'half' : 'lines');

    // ── The parts of the page ──

    function build() {
      box.replaceChildren();
      at.sky = el('canvas', 'rm-sky');
      at.road = el('canvas', 'rm-sky');
      at.ship = el('img', 'rm-ship');
      at.ship.src = env.space.FOLDER + env.file.ship + '.svg';
      at.ship.alt = '';
      at.worlds = el('div', 'rm-worlds');
      at.worlds.setAttribute('role', 'group');
      at.worlds.setAttribute('aria-label', T('roadmap.path_label'));

      at.head = el('header', 'rm-head');
      at.head.appendChild(el('h1', '', T('roadmap.title')));
      const parts = el('div', 'rm-parts');
      F.PARTS.forEach((name, part) => {
        const mark = env.space.world(doc, env.file, 0, far(part));
        const b = button('roadmap.part_' + name, () => flyTo(part), { mark });
        b.dataset.part = name;
        parts.appendChild(b);
      });
      const count = el('div', 'rm-count');
      const done = env.map.summary.done, total = env.map.summary.total;
      const ring = el('span', 'rm-ring');
      ring.style.setProperty('--done', (done / Math.max(1, total)) * 100 + '%');
      count.append(ring, el('span', '', T('roadmap.count', { n: done, total })));
      const list = button('roadmap.as_list', env.toList, { mark: icon('tasklist', 16) });
      list.classList.add('rm-to-list');
      at.head.append(parts, count, list, el('p', 'rm-note', T('roadmap.fly_note')));

      at.card = el('section', 'cut-box rm-chosen');
      at.icon = el('span', 'rm-icon');
      at.words = el('div', 'rm-said');
      at.name = el('h2');
      at.status = el('span', 'rm-status');
      at.line = el('p', 'rm-line');
      at.text = el('div', 'rm-all');
      at.text.tabIndex = 0;
      const top = el('div', 'rm-name');
      top.append(at.name, at.status);
      at.words.append(top, at.line, at.text);
      at.words.setAttribute('aria-live', 'polite');
      at.more = button('roadmap.read_more', () => read(!state.open), { filled: true });
      at.more.classList.add('rm-more');
      const steps = el('div', 'rm-steps');
      steps.append(button('roadmap.back', () => go(state.chosen - 1), { mark: icon('arrow-left', 16), bare: true }), button('roadmap.on', () => go(state.chosen + 1), { mark: icon('arrow-right', 16), bare: true }), at.more);
      at.card.append(at.icon, at.words, steps);
      box.append(at.sky, at.road, at.ship, at.worlds, at.head, at.card);
      listen();
    }

    /** The page's shape: again whenever its room or its words change size. False without room for a path. */
    function layout() {
      const whole = box.getBoundingClientRect(), body = parseFloat(win.getComputedStyle(doc.body).fontSize);
      if (!whole.width) return true;
      box.style.setProperty('--f', Math.min(1.6 * body, Math.max(body, whole.width / 72)) + 'px');
      box.classList.toggle('narrow', whole.width < 58 * body);
      box.classList.toggle('tiny', whole.width < 25 * body);
      // The card is as tall as the longest words need, so that the path keeps its place from world to world.
      const open = state.open;
      read(false);
      at.words.style.minHeight = '';
      let most = 0;
      for (let i = 0; i < all.length; i++) { say(i); most = Math.max(most, at.words.offsetHeight); }
      say(state.chosen);
      at.words.style.minHeight = most + 'px';
      const head = at.head.getBoundingClientRect(), card = at.card.getBoundingClientRect(), gap = body * 0.6;
      room = { x: 0, y: head.bottom - whole.top + gap, w: whole.width, h: card.top - head.bottom - 2 * gap };
      at.card.style.setProperty('--most', whole.bottom - head.bottom - 2 * gap + 'px');
      const had = state.path && state.path.n, path = F.makePath(room.w, room.h, body);
      if (!path) { state.path = null; return false; }
      state.path = path;
      box.style.setProperty('--r', path.radius + 'px');
      box.style.setProperty('--font', path.font + 'px');
      box.classList.toggle('one', path.cols === 1);
      at.worlds.style.top = room.y + 'px';
      at.worlds.style.height = room.h + 'px';
      const ratio = win.devicePixelRatio || 1;
      for (const c of [at.sky, at.road]) {
        c.width = Math.round(whole.width * ratio);
        c.height = Math.round(whole.height * ratio);
        c.getContext('2d').setTransform(ratio, 0, 0, ratio, 0, 0);
      }
      env.space.stars(at.sky.getContext('2d'), whole.width, whole.height, tone('--map-label'));
      if (had !== path.n) { state.to = F.windowAt(path, state.chosen, Math.floor(path.rows / 2), all.length); state.at = state.to; }
      read(open);
      draw();
      return true;
    }
    const tone = (name) => win.getComputedStyle(box).getPropertyValue(name).trim();

    // ── Moving ──

    const last = () => F.last(state.path, all.length);
    function move(to) {
      state.to = Math.min(last(), Math.max(0, Math.round(to)));
      if (still()) state.at = state.to;
      choose(state.chosen);
      if (state.at !== state.to && !ticking) { ticking = true; then = 0; win.requestAnimationFrame(tick); } else draw();
    }
    function tick(now) {
      const dt = then ? Math.min(0.05, (now - then) / 1000) : 1 / 60;
      then = now;
      if (state.held) { ticking = false; return; }
      state.at += (state.to - state.at) * (1 - Math.exp(-9 * dt));
      if (Math.abs(state.to - state.at) < 0.004) state.at = state.to;
      draw();
      if (state.at === state.to) ticking = false; else win.requestAnimationFrame(tick);
    }
    /** To the world `i`, which is chosen. */
    function go(i) {
      state.chosen = Math.min(all.length - 1, Math.max(0, i));
      move(F.show(state.path, state.to, state.chosen, all.length));
    }
    function flyTo(part) {
      const n = state.path.n;
      if (part === 0) {
        const end = all.findIndex((w) => w.part > 0);
        state.chosen = (end < 0 ? all.length : end) - 1;
        return move(state.chosen + 1 - n);
      }
      const i = F.first(all, part);
      if (i < 0) return;
      state.chosen = i;
      move(F.windowAt(state.path, i, Math.floor(state.path.rows / 2), all.length));
    }
    /** `i`, or the nearest world on the page when it was flown past. Another world's text starts closed. */
    function choose(i) {
      const n = state.path ? Math.min(all.length - 1, Math.max(state.to, Math.min(state.to + state.path.n - 1, i))) : i;
      if (n !== state.said) {
        state.said = n;
        read(false);
        at.card.dataset.part = F.PARTS[all[n].part];
        at.icon.replaceChildren(icon(all[n].item.icon, 48));
        say(n);
      }
      state.chosen = n;
    }
    /** The card's name, status and line for the world `i`. */
    function say(i) {
      at.name.textContent = words(i, 'name');
      at.status.textContent = T('roadmap.status_' + all[i].item.status);
      at.line.textContent = words(i, 'line');
    }
    function read(open) {
      state.open = open;
      at.card.classList.toggle('open', open);
      at.more.lastChild.textContent = T(open ? 'roadmap.read_less' : 'roadmap.read_more');
      env.hint(at.more, open ? 'roadmap.read_less_hint' : 'roadmap.read_more_hint');
      at.more.setAttribute('aria-expanded', String(open));
      at.text.replaceChildren();
      if (!open) return;
      const w = all[state.chosen];
      at.text.append(el('p', 'rm-from', [w.theme, w.item.version].filter(Boolean).join(' \u00b7 ')), el('p', '', w.item.text));
    }

    // ── Drawing ──

    function draw() {
      const p = state.path, n = p.n, moved = state.at, seen = new Set();
      const shows = (slot) => Math.max(0, Math.min(1, 1 + slot, n - slot));
      const active = doc.activeElement && doc.activeElement.classList && doc.activeElement.classList.contains('rm-world');
      for (let i = Math.max(0, Math.ceil(moved) - 1); i < all.length && i - moved < n; i++) {
        const slot = i - moved, solid = shows(slot);
        if (solid <= 0) continue;
        seen.add(i);
        const [x, y] = F.place(p, slot), b = shown.get(i) || worldButton(i);
        b.style.transform = 'translate(' + x + 'px,' + y + 'px)';
        b.style.opacity = solid;
        if (p.cols === 1) {
          // On a phone the name stands on the side the world leaves free, and is gone where it crosses over.
          const side = x - room.w / 2, swung = Math.min(1, Math.abs(side) / Math.abs(F.place(p, 0)[0] - room.w / 2));
          b.classList.toggle('left', side < 0);
          b.style.setProperty('--most', room.w / 2 + Math.abs(side) - p.radius * (i === state.chosen ? 1.55 : 1.35) - p.font * 0.4 + 'px');
          b.style.setProperty('--named', swung * swung);
        } else {
          b.style.setProperty('--most', p.step[0] - p.font * 0.6 + 'px');
        }
        const chosen = i === state.chosen;
        b.tabIndex = chosen ? 0 : -1;
        if (chosen) b.setAttribute('aria-current', 'true'); else b.removeAttribute('aria-current');
      }
      if (active && shown.has(state.chosen)) shown.get(state.chosen).focus({ preventScroll: true });
      for (const [i, b] of shown) if (!seen.has(i)) { b.remove(); shown.delete(i); }
      road(shows);
    }

    function worldButton(i) {
      const w = all[i], b = el('button', 'rm-world'), label = el('span', 'cut-box rm-label');
      b.type = 'button';
      b.dataset.part = F.PARTS[w.part];
      label.append(icon(w.item.icon, 48), el('span', '', words(i, 'name')));
      b.append(el('span', 'rm-hit'), env.space.world(doc, env.file, w.part === 1 ? i - half : i, far(w.part)), label);
      b.setAttribute('aria-label', words(i, 'name') + ', ' + T('roadmap.status_' + w.item.status));
      b.addEventListener('click', () => {
        if (state.moved) return;
        if (i === state.chosen) read(!state.open); else go(i);
        const now = shown.get(state.chosen);
        if (now) now.focus({ preventScroll: true });
      });
      // In the path's order, for the Tab key and a screen reader.
      const on = [...shown.keys()].filter((n) => n > i);
      at.worlds.insertBefore(b, on.length ? shown.get(Math.min(...on)) : null);
      shown.set(i, b);
      return b;
    }

    /** The star the path leads to, the road, its arrows, the ship and the marks round the chosen world. */
    function road(shows) {
      const g = at.road.getContext('2d'), p = state.path, n = p.n, r = p.radius, k = r / 86;
      const whole = box.getBoundingClientRect();
      g.clearRect(0, 0, whole.width, whole.height);
      g.save();
      if (p.cols === 1) { g.beginPath(); g.rect(room.x, room.y, room.w, room.h); g.clip(); }
      g.translate(room.x, room.y);
      const end = F.place(p, n);
      env.space.star(g, env.file, Math.min(room.w, Math.max(0, end[0])), Math.min(room.h, Math.max(0, end[1])), p.step[1] * (p.cols === 1 ? 1 : 0.62));
      const inks = F.PARTS.map((name) => tone('--map-road-' + name)), white = tone('--map-label');
      // The road, a wide soft band under a bright line, in pieces that meet behind a world, where no seam shows:
      // one for each colour, and one between two worlds where the one colour runs into the other.
      const cut = [], of = (w) => inks[all[Math.min(all.length - 1, w)].part];
      for (let s = 0; s <= (n + 1) * 20; s++) {
        const slot = s / 20 - 1, world = slot + state.at;
        if (world < -0.5) continue;
        const q = F.place(p, slot), i = Math.max(0, Math.floor(world)), a = of(i), b = of(i + 1), key = a === b ? a : i;
        const now = cut[cut.length - 1];
        if (now) now.line.push(q);
        if (now && now.key === key) continue;
        let ink = a;
        if (a !== b) {
          const from = F.place(p, i + 0.35 - state.at), to = F.place(p, i + 0.65 - state.at);
          ink = g.createLinearGradient(from[0], from[1], to[0], to[1]);
          ink.addColorStop(0, a);
          ink.addColorStop(1, b);
        }
        cut.push({ key, ink, line: [q] });
      }
      for (const [wide, strong] of [[1.5, 0.03], [1.38, 0.03], [1.26, 0.03], [1.14, 0.035], [1.02, 0.035], [0.9, 0.04], [0.78, 0.04], [0.66, 0.045], [0.54, 0.045], [0.42, 0.05], [0.3, 0.05], [0.06, 0.95]]) {
        g.lineWidth = Math.max(2, wide * r);
        g.globalAlpha = strong;
        for (const piece of cut) {
          g.strokeStyle = piece.ink;
          g.beginPath();
          piece.line.forEach((q, i) => (i ? g.lineTo(q[0], q[1]) : g.moveTo(q[0], q[1])));
          g.stroke();
        }
      }
      const ship = next > 0 ? next - 0.5 - state.at : -9, sails = ship > -1 && ship < n;
      g.strokeStyle = white;
      g.lineWidth = Math.max(1.5, 5 * k);
      for (let slot = -0.5 - (state.at % 1); slot < n; slot++) {
        if (slot + state.at <= 0 || (sails && Math.abs(slot - ship) < 0.1)) continue;
        const [x, y, dx, dy] = F.place(p, slot);
        [0.3, 0.6, 0.95].forEach((strong, nth) => {
          const on = k * ((nth - 1) * 30 + 7), tx = x + dx * on, ty = y + dy * on, back = 16 * k, arm = 14 * k;
          g.globalAlpha = strong * shows(slot);
          g.beginPath();
          g.moveTo(tx - dx * back + dy * arm, ty - dy * back - dx * arm);
          g.lineTo(tx, ty);
          g.lineTo(tx - dx * back - dy * arm, ty - dy * back + dx * arm);
          g.stroke();
        });
      }
      const mine = state.chosen - state.at;
      if (mine > -1 && mine < n) {
        const [x, y] = F.place(p, mine);
        g.globalAlpha = shows(mine);
        g.lineWidth = Math.max(2, 4 * k);
        for (let q = 0; q < 4; q++) { g.beginPath(); g.arc(x, y, r * 1.2 * 1.36, (q * Math.PI) / 2 + 0.45, (q * Math.PI) / 2 + 1.12); g.stroke(); }
      }
      if (p.cols === 1) {
        // Down a phone the road comes out of the dark above and goes on into it below.
        const fade = g.createLinearGradient(0, 0, 0, room.h), soft = (1.5 * r) / room.h / 2;
        for (const [stop, ink] of [[0, 'transparent'], [soft, white], [1 - soft, white], [1, 'transparent']]) fade.addColorStop(stop, ink);
        g.globalAlpha = 1;
        g.globalCompositeOperation = 'destination-in';
        g.fillStyle = fade;
        g.fillRect(0, 0, room.w, room.h);
      }
      g.restore();
      at.ship.hidden = !sails;
      if (sails) {
        const [x, y, dx, dy] = F.place(p, ship);
        at.ship.style.transform = 'translate(' + (room.x + x) + 'px,' + (room.y + y) + 'px) translate(-50%,-50%) rotate(' + Math.atan2(dy, dx) + 'rad)';
      }
    }

    // ── The hands on it ──

    function listen() {
      box.addEventListener('wheel', (e) => {
        if (!state.path || e.ctrlKey || at.card.contains(e.target)) return;
        e.preventDefault();
        const d = Math.abs(e.deltaY) >= Math.abs(e.deltaX) ? e.deltaY : e.deltaX;
        // A mouse's notch is 100 or more, or a few lines; a trackpad sends many small ones.
        state.spare += e.deltaMode ? Math.sign(d) : Math.max(-1, Math.min(1, d / 100));
        const whole = Math.trunc(state.spare);
        state.spare -= whole;
        if (whole) move(state.to + whole);
      }, { passive: false });

      box.addEventListener('pointerdown', (e) => {
        state.moved = false;
        if (!state.path || e.button || at.card.contains(e.target) || at.head.contains(e.target)) return;
        const top = box.getBoundingClientRect().top + room.y;
        state.held = { x: e.clientX, y: e.clientY, at: state.at, back: F.runsBack(state.path, e.clientY - top) ? -1 : 1, id: e.pointerId, speed: 0, last: state.at, time: e.timeStamp };
      });
      box.addEventListener('pointermove', (e) => {
        const h = state.held;
        if (!h || e.pointerId !== h.id) return;
        const dx = e.clientX - h.x, dy = e.clientY - h.y;
        if (!state.moved && Math.hypot(dx, dy) < 8) return;
        if (!state.moved) { state.moved = true; box.setPointerCapture(h.id); }
        const across = state.path.cols > 1 && Math.abs(dx) > Math.abs(dy);
        const on = across ? (-h.back * dx) / state.path.step[0] : (-dy / state.path.step[1]) * state.path.cols;
        state.at = Math.min(last(), Math.max(0, h.at + on));
        const dt = Math.max(1, e.timeStamp - h.time);
        h.speed = 0.5 * h.speed + 0.5 * ((state.at - h.last) / dt) * 1000;
        h.last = state.at;
        h.time = e.timeStamp;
        draw();
      });
      const drop = (e) => {
        const h = state.held;
        if (!h || e.pointerId !== h.id) return;
        state.held = null;
        // Let go: on a little, as fast as it went, to a whole world.
        if (state.moved) { move(state.at + (still() ? 0 : h.speed * 0.15)); win.setTimeout(() => { state.moved = false; }, 0); }
      };
      box.addEventListener('pointerup', drop);
      box.addEventListener('pointercancel', drop);

      doc.addEventListener('keydown', (e) => {
        const on = doc.activeElement;
        if (box.hidden || !state.path || e.ctrlKey || e.altKey || e.metaKey || e.shiftKey || e.defaultPrevented) return;
        if (on && on !== doc.body && !(at.worlds.contains(on) || at.card.contains(on))) return;
        if (at.text.contains(on) && e.key !== 'Escape') return; // its own scrolling
        const n = state.path.n, page = n - (state.path.rows > 1 ? state.path.cols : 0);
        const straight = (down) => F.across(state.path, state.to, state.chosen - state.to, down);
        const to = {
          ArrowRight: () => state.chosen + 1, ArrowLeft: () => state.chosen - 1, ArrowDown: () => straight(true), ArrowUp: () => straight(false),
          PageDown: () => state.chosen + page, PageUp: () => state.chosen - page, Home: () => 0, End: () => all.length - 1,
        }[e.key];
        if (to) { e.preventDefault(); go(to()); } else if (e.key === 'Escape' && state.open) { e.preventDefault(); read(false); at.more.focus(); }
      });
      // At the next frame: a page that changes size inside an observer's own call is an error to the browser.
      let queued = false;
      const again = () => { queued = false; if (!box.hidden && !layout()) env.noRoom(); };
      new win.ResizeObserver(() => { if (!queued) { queued = true; win.requestAnimationFrame(again); } }).observe(box);
    }

    build();
    choose(state.chosen);
    return { layout, state, all };
  }

  root.HosRoadmapPath = { createPath };
})(window);
