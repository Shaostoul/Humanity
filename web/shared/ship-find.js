// FIND AND DIRECTIONS ABOARD for the web Maps page's ship plan (Maps increment 4, rung 1,
// docs/design/maps-zoom-to-anything.md, "Increment 4: finding your way aboard"): the web twin of
// the app's Find box and Directions (src/gui/pages/maps/search.rs).
//
// It reads /data/maps/ship_find.json, which the APP writes from the shipped ship by its own rules
// (crates/humanity-ship/src/finds.rs for what can be found, crates/humanity-ship/src/route.rs for
// the ways; the test `the_web_ship_plan_finds_are_current` keeps it current), because the web
// cannot read the RON the ship is made of nor build its navigation meshes. The file carries every
// find, the ways (a node at every door's steps and at every find a walk reaches, and an edge for
// every walk between two of them: through a door, straight across an open place, round the walls
// and furniture of a walled one) and the app's own answers, which scripts/tests/ship-find-web.test.js
// holds this file to.
//
// The web is not the game, so it cannot know where you stand: a walk starts from a find you pick
// ("From"), your home unless you pick another.
//
// Coordinates are SHIP metres, as in /shared/ship-plan.js: x across, z along the ship, y up.
(function (root) {
  'use strict';

  /** A walk shorter than this, metres, is no walk: you are there (search.rs ARRIVED_M). */
  const ARRIVED_M = 2.0;

  function dist3(a, b) {
    return Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
  }

  /** The finds `query` lists, best first, at most `most` (finds.rs `search`): every word of the
   *  query, case aside, in the find's name or its other words; a name that starts with the query
   *  first, then a name holding it, then the rest; among equals the nearer to `near` ([x, y, z]),
   *  else by name. An empty query lists nothing. */
  function search(finds, query, near, most) {
    const q = String(query || '').trim().toLowerCase();
    if (!q) return [];
    const words = q.split(/\s+/);
    const hits = [];
    for (const f of finds) {
      const name = f.name.toLowerCase();
      const all = name + ' ' + f.also.toLowerCase();
      if (!words.every((w) => all.includes(w))) continue;
      const rank = name.startsWith(q) ? 0 : name.includes(q) ? 1 : 2;
      hits.push([rank, near ? dist3(near, f.at) : 0, f]);
    }
    hits.sort((a, b) => a[0] - b[0] || a[1] - b[1] || (a[2].name < b[2].name ? -1 : a[2].name > b[2].name ? 1 : 0));
    return hits.slice(0, most).map((h) => h[2]);
  }

  /** The shortest walk over the ways from node `from` to node `target` (or to any node of
   *  `place`, when it is not null): Dijkstra, as route.rs `Ways::route`. Returns {length_m, legs:
   *  [[place index, metres], ...], line: [[x, z], ...]} or null. */
  function shortest(sf, from, target, place) {
    const n = sf.nodes.length;
    const adj = Array.from({ length: n }, () => []);
    sf.edges.forEach((e, i) => { adj[e[0]].push(i); adj[e[1]].push(i); });
    const done = (k) => (place === null ? k === target : sf.nodes[k][3] === place);
    const dist = new Array(n).fill(Infinity);
    const came = new Array(n).fill(-1);
    const closed = new Array(n).fill(false);
    dist[from] = 0;
    let end = -1;
    for (;;) {
      let k = -1;
      for (let i = 0; i < n; i++) if (!closed[i] && dist[i] < Infinity && (k < 0 || dist[i] < dist[k])) k = i;
      if (k < 0) break;
      if (done(k)) { end = k; break; }
      closed[k] = true;
      for (const i of adj[k]) {
        const e = sf.edges[i];
        const next = e[0] === k ? e[1] : e[0];
        const nd = dist[k] + e[2];
        if (nd < dist[next]) { dist[next] = nd; came[next] = i; }
      }
    }
    if (end < 0) return null;
    const path = [];
    for (let at = end; came[at] >= 0;) {
      const e = sf.edges[came[at]];
      path.push(came[at]);
      at = e[0] === at ? e[1] : e[0];
    }
    path.reverse();
    const line = [[sf.nodes[from][0], sf.nodes[from][2]]];
    const legs = [];
    let cursor = from;
    for (const i of path) {
      const e = sf.edges[i];
      const forward = e[0] === cursor;
      const pts = [];
      for (let j = 0; j < e[4].length; j += 2) pts.push([e[4][j], e[4][j + 1]]);
      if (!forward) pts.reverse();
      line.push(...pts.slice(1));
      cursor = forward ? e[1] : e[0];
      // A door's metres count to the place it leads into.
      const p = e[3] >= 0 ? e[3] : sf.nodes[cursor][3];
      if (legs.length && legs[legs.length - 1][0] === p) legs[legs.length - 1][1] += e[2];
      else legs.push([p, e[2]]);
    }
    return { length_m: dist[end], legs, line };
  }

  /** THE WAY from find `from` to find `to` (search.rs `directions`): a walk {length_m, legs, line},
   *  or {not: key} saying why there is none (the key of its words). */
  function directions(sf, from, to) {
    if (to.node === null || to.node === undefined) return { not: 'maps.find.below' };
    if (from.node === null || from.node === undefined) return { not: 'maps.find.not_on_deck' };
    const here = sf.nodes[from.node][3];
    const place = to.whole_place ? sf.nodes[to.node][3] : null;
    if (place !== null && place === here) return { not: 'maps.find.arrived' };
    const r = shortest(sf, from.node, to.node, place);
    if (!r) return { not: 'maps.find.no_way' };
    if (r.length_m < ARRIVED_M) return { not: 'maps.find.arrived' };
    return r;
  }

  /** A distance as a person reads it (search.rs `distance_words`): kilometres to one place, a
   *  half rounded up. `t(key, vars)` gives the words. */
  function distanceWords(t, m) {
    return m < 1000 ? t('maps.find.distance_m', { m: Math.round(m) }) : t('maps.find.distance_km', { km: (Math.round(m / 100) / 10).toFixed(1) });
  }

  /** A walk's length and its minutes on foot (search.rs `walk_words`). */
  function walkWords(t, sf, m) {
    const minutes = Math.ceil(m / sf.walk_mps / 60);
    return minutes <= 1 ? t('maps.find.walk_short', { distance: distanceWords(t, m) }) : t('maps.find.walk', { distance: distanceWords(t, m), minutes });
  }

  /** What a result row says beside the name (finds.rs `Find::kind_words`): the kind, and the place
   *  it stands in when it has one. */
  function kindWords(t, f) {
    const kind = t('maps.find.kind_' + f.kind);
    return f.place ? t('maps.find.kind_in', { kind, place: f.place }) : kind;
  }

  /** The finds a walk can start from: every one a walk reaches, your home first, then by name. */
  function starts(sf) {
    return sf.finds
      .filter((f) => f.node !== null && f.node !== undefined)
      .sort((a, b) => (b.id === sf.home) - (a.id === sf.home) || (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
  }

  /** Draw the walk (`way`, from `directions`) and a pin at `find` on the plan's canvas, with the
   *  plan's view ({cx, cz, scale, w, h}); `colours` = {accent, halo, label}. */
  function draw(ctx, view, way, find, colours) {
    const sx = (x) => view.w / 2 + (x - view.cx) * view.scale;
    const sz = (z) => view.h / 2 + (z - view.cz) * view.scale;
    if (way && way.line && way.line.length >= 2) {
      for (const [width, colour] of [[7, colours.halo], [4, colours.accent]]) {
        ctx.lineWidth = width;
        ctx.strokeStyle = colour;
        ctx.lineJoin = 'round';
        ctx.beginPath();
        way.line.forEach((p, i) => (i ? ctx.lineTo(sx(p[0]), sz(p[1])) : ctx.moveTo(sx(p[0]), sz(p[1]))));
        ctx.stroke();
      }
    }
    if (find) {
      const x = sx(find.at[0]), y = sz(find.at[2]);
      ctx.fillStyle = colours.accent;
      ctx.beginPath();
      ctx.arc(x, y, 7, 0, Math.PI * 2);
      ctx.fill();
      ctx.lineWidth = 2;
      ctx.strokeStyle = colours.halo;
      ctx.beginPath();
      ctx.arc(x, y, 10, 0, Math.PI * 2);
      ctx.stroke();
      ctx.font = '12px sans-serif';
      ctx.textAlign = 'left';
      ctx.textBaseline = 'middle';
      ctx.fillStyle = colours.halo;
      for (const [dx, dy] of [[-1, 0], [1, 0], [0, -1], [0, 1]]) ctx.fillText(find.name, x + 14 + dx, y + dy);
      ctx.fillStyle = colours.label;
      ctx.fillText(find.name, x + 14, y);
    }
  }

  /** Fetch what the app wrote (/data/maps/ship_find.json). */
  function load() {
    return fetch('/data/maps/ship_find.json')
      .then((r) => (r.ok ? r.json() : Promise.reject(new Error(`ship_find.json: ${r.status}`))))
      .then((data) => (root.i18n && root.i18n.texts ? root.i18n.texts('maps/ship_find.json', data) : data));
  }

  const api = { search, shortest, directions, distanceWords, walkWords, kindWords, starts, draw, load, ARRIVED_M };
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = api;
  } else {
    root.HosShipFind = api;
  }
})(typeof window !== 'undefined' ? window : this);
