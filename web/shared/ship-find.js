// FIND AND DIRECTIONS ABOARD for the web Maps page's ship plan (Maps increment 4, rungs 1 and 2,
// docs/design/maps-zoom-to-anything.md, "Increment 4: finding your way aboard"): the web twin of
// the app's Find box and Directions (src/gui/pages/maps/search.rs, directions.rs).
//
// It reads /data/maps/ship_find.json, which the APP writes from the shipped ship by its own rules
// (crates/humanity-ship/src/finds.rs for what can be found, crates/humanity-ship/src/route.rs for
// the ways; the test `the_web_ship_plan_finds_are_current` keeps it current), because the web
// cannot read the RON the ship is made of nor build its navigation meshes. The file carries every
// find, the ways (a node at every door's steps, in every lift's car at each stop, at every stair's
// and ladder's two ends and at every find a way reaches; and an edge for every way between two of
// them: through a door, straight across an open floor, round the walls and furniture of a walled
// one, up a stair, or riding a lift or a tram) and the app's own answers, which
// scripts/tests/ship-find-web.test.js holds this file to.
//
// The file's shapes: a node is [x, y, z, place, floor]; an edge is [a, b, metres on foot, by, [x, z,
// x, z, ...]], with its seconds last when it is not gone at the walking pace (BY below); a place has
// its floors, each with its level's ordinal and words.
//
// The web is not the game, so it cannot know where you stand: a walk starts from a find you pick
// ("From"), your home unless you pick another.
//
// Coordinates are SHIP metres, as in /shared/ship-plan.js: x across, z along the ship, y up.
(function (root) {
  'use strict';

  // Letters without case or accents: the app's own rule (/shared/text-find.js, loaded before this one).
  const TextFind = typeof module !== 'undefined' && module.exports ? require('./text-find.js') : root.HosTextFind;
  const plain = (s) => TextFind.fold(s, true).text;

  /** A walk to a point shorter than this, metres, is no walk: you are there; in a whole place you are
   *  there when you stand in it (directions.rs ARRIVED_M). */
  const ARRIVED_M = 2.0;

  /** How an edge is gone (route.rs `By`): on foot across a floor, on foot through a door, by lift,
   *  by stairs, by ladder, by tram. */
  const BY = { across: 0, door: 1, lift: 2, stairs: 3, ladder: 4, tram: 5 };

  function dist3(a, b) {
    return Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
  }

  /** The finds `query` lists, best first, at most `most` (finds.rs `search`): every word of the
   *  query, case and accents aside ("cafe" finds "Café"), in the find's name or its other words; a name that starts with the query
   *  first, then a name holding it, then the rest; a park or a commons across Main Street, one of several
   *  with a number, after the places with the word for a name of their own; among equals the nearer to
   *  `near` ([x, y, z]), else by name; of two that read the same, as two lifts side by side, the first. An empty query lists nothing. */
  function search(finds, query, near, most) {
    const q = plain(String(query || '').trim());
    if (!q) return [];
    const words = q.split(/\s+/);
    const hits = [];
    for (const f of finds) {
      const name = plain(f.name);
      const all = name + ' ' + plain(f.also);
      if (!words.every((w) => all.includes(w))) continue;
      const numbered = f.id.startsWith('plot:');
      const rank = name.startsWith(q) && !numbered ? 0 : name.includes(q) ? 1 : 2;
      hits.push([rank * 2 + (numbered ? 1 : 0), near ? dist3(near, f.at) : 0, f]);
    }
    hits.sort((a, b) => a[0] - b[0] || a[1] - b[1] || (a[2].name < b[2].name ? -1 : a[2].name > b[2].name ? 1 : 0));
    const listed = new Set();
    return hits.map((h) => h[2]).filter((f) => {
      const words = f.name + '\n' + f.place;
      return !listed.has(words) && listed.add(words);
    }).slice(0, most);
  }

  /** An edge's seconds: its own, else its metres at the walking pace. */
  const edgeSeconds = (sf, e) => (e.length > 5 ? e[5] : e[2] / sf.walk_mps);

  /** The quickest way from node `from` to node `target` (or to any node of `place`, when it is not
   *  null): Dijkstra over the seconds, as route.rs `Ways::route`. On an open floor every node is joined
   *  to every other by a straight line, which no edge of the file says. Returns {from_place, length_m: the metres
   *  on foot, time_s, rides: [BY.lift, BY.tram] or either or neither, legs: [{by, place, floor, up, m, s}, ...], line: [[x, z, level], ...]} or
   *  null. */
  function quickest(sf, from, target, place) {
    const n = sf.nodes.length;
    const adj = Array.from({ length: n }, () => []);
    sf.edges.forEach((e) => { adj[e[0]].push(e); adj[e[1]].push(e); });
    // The nodes on each open floor, by place and floor.
    const spot = (k) => sf.nodes[k][3] + ':' + sf.nodes[k][4];
    const open = new Map();
    for (let k = 0; k < n; k++) {
      if (!sf.places[sf.nodes[k][3]].floors[sf.nodes[k][4]].open) continue;
      if (!open.has(spot(k))) open.set(spot(k), []);
      open.get(spot(k)).push(k);
    }
    const straight = (a, b) => {
      const [p, q] = [sf.nodes[a], sf.nodes[b]];
      return [a, b, Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]), BY.across, [p[0], p[2], q[0], q[2]]];
    };
    const done = (k) => (place === null ? k === target : sf.nodes[k][3] === place);
    const dist = new Array(n).fill(Infinity);
    // The edge each was reached by, and whether that was straight across an open floor.
    const came = new Array(n).fill(null);
    const crossed = new Array(n).fill(false);
    const closed = new Array(n).fill(false);
    dist[from] = 0;
    let end = -1;
    for (;;) {
      let k = -1;
      for (let i = 0; i < n; i++) if (!closed[i] && dist[i] < Infinity && (k < 0 || dist[i] < dist[k])) k = i;
      if (k < 0) break;
      if (done(k)) { end = k; break; }
      closed[k] = true;
      const reach = (next, e, across) => {
        const nd = dist[k] + edgeSeconds(sf, e);
        if (nd < dist[next]) { dist[next] = nd; came[next] = e; crossed[next] = across; }
      };
      for (const e of adj[k]) reach(e[0] === k ? e[1] : e[0], e, false);
      // From a node that was itself reached straight across, none on that floor is any nearer.
      if (!crossed[k]) for (const next of open.get(spot(k)) || []) if (next !== k) reach(next, straight(k, next), true);
    }
    if (end < 0) return null;
    const path = [];
    for (let at = end; came[at];) {
      const e = came[at];
      path.push(e);
      at = e[0] === at ? e[1] : e[0];
    }
    path.reverse();
    const levelOf = (k) => sf.places[sf.nodes[k][3]].floors[sf.nodes[k][4]].level;
    const line = [[sf.nodes[from][0], sf.nodes[from][2], levelOf(from)]];
    const legs = [];
    let length_m = 0;
    let cursor = from;
    for (const e of path) {
      const forward = e[0] === cursor;
      const pts = [];
      for (let j = 0; j < e[4].length; j += 2) pts.push([e[4][j], e[4][j + 1]]);
      if (!forward) pts.reverse();
      const was = cursor;
      cursor = forward ? e[1] : e[0];
      // The first half of a way's points stand on the level it leaves, the rest on the one it ends
      // on: a ride's two ends, a flight's step and foot below, its head and step above.
      pts.forEach((p, j) => j && line.push([p[0], p[1], levelOf(2 * j >= pts.length ? cursor : was)]));
      length_m += e[2];
      // Where it ends: a door's metres count to the place it leads into, so a walk goes on in one
      // leg until it changes place or floor.
      const [, y, , at, floor] = sf.nodes[cursor];
      const by = e[3] === BY.door ? BY.across : e[3];
      const last = legs[legs.length - 1];
      if (by === BY.across && last && last.by === by && last.place === at && last.floor === floor) {
        last.m += e[2];
        last.s += edgeSeconds(sf, e);
      } else {
        legs.push({ by, place: at, floor, up: by !== BY.across && y > sf.nodes[was][1], m: e[2], s: edgeSeconds(sf, e) });
      }
    }
    return { from_place: sf.nodes[from][3], length_m, time_s: dist[end], rides: [BY.lift, BY.tram].filter((by) => legs.some((l) => l.by === by)), legs, line };
  }

  /** THE WAY from find `from` to find `to` (directions.rs `directions`): a way as `quickest` gives it,
   *  or {not: key} saying why there is none (the key of its words). */
  function directions(sf, from, to) {
    if (to.node === null || to.node === undefined) return { not: 'maps.find.below' };
    if (from.node === null || from.node === undefined) return { not: 'maps.find.not_on_deck' };
    const here = sf.nodes[from.node][3];
    const place = to.whole_place ? sf.nodes[to.node][3] : null;
    if (place !== null && place === here) return { not: 'maps.find.arrived' };
    const r = quickest(sf, from.node, to.node, place);
    if (!r) return { not: 'maps.find.no_way' };
    if (place === null && r.length_m < ARRIVED_M && !r.rides.length) return { not: 'maps.find.arrived' };
    return r;
  }

  /** A distance as a person reads it (directions.rs `distance_words`): kilometres to one place, a
   *  half rounded up. `t(key, vars)` gives the words. */
  function distanceWords(t, m) {
    return m < 1000 ? t('maps.find.distance_m', { m: Math.round(m) }) : t('maps.find.distance_km', { km: (Math.round(m / 100) / 10).toFixed(1) });
  }

  /** A way's metres on foot and its minutes, naming what it rides and nothing it does not: a lift, a
   *  tram or both (directions.rs `walk_words`). */
  function walkWords(t, way) {
    const distance = distanceWords(t, way.length_m);
    const minutes = Math.ceil(way.time_s / 60);
    const lift = way.rides.includes(BY.lift);
    if (way.rides.includes(BY.tram)) return t(lift ? 'maps.find.walk_tram' : 'maps.find.walk_tram_only', { distance, minutes });
    const key = lift ? 'maps.find.walk_lift' : 'maps.find.walk';
    return minutes <= 1 ? t(key + '_short', { distance }) : t(key, { distance, minutes });
  }

  /** What a person reads for one leg (directions.rs `leg_words`): a walk by its place, and by its level
   *  too on a floor over the place's first; a ride or a climb by where it ends, the level inside one
   *  place, else the place. `from` is the place index the leg starts in. */
  function legWords(t, sf, leg, from) {
    const place = sf.places[leg.place];
    const level = place.floors[leg.floor].words;
    const distance = distanceWords(t, leg.m);
    if (leg.by === BY.across) {
      return t('maps.find.leg', { place: leg.floor === 0 ? place.words : t('maps.find.on_level', { place: place.words, level }), distance });
    }
    const to = leg.place === from ? level : place.words;
    const way = leg.up ? '_up' : '_down';
    if (leg.by === BY.tram) return t('maps.find.tram', { place: to, minutes: Math.ceil(leg.s / 60) });
    if (leg.by === BY.lift) return t('maps.find.lift' + way, { place: to, seconds: Math.ceil(leg.s) });
    return t('maps.find.' + (leg.by === BY.stairs ? 'stairs' : 'ladder') + way, { place: to, distance });
  }

  /** Every leg of a way in words, in order. */
  function legsWords(t, sf, way) {
    return way.legs.map((l, i) => legWords(t, sf, l, i ? way.legs[i - 1].place : way.from_place));
  }

  /** A way's line in runs, [[full, [[x, z], ...]], ...]: full when both ends of a stretch are on the
   *  level `shown` (its ordinal). Consecutive runs share the point they meet at (directions.rs
   *  `route_runs`). */
  function runs(line, shown) {
    const out = [];
    for (let i = 1; i < line.length; i++) {
      const [a, b] = [line[i - 1], line[i]];
      const full = a[2] === shown && b[2] === shown;
      const last = out[out.length - 1];
      if (last && last[0] === full) last[1].push([b[0], b[1]]);
      else out.push([full, [[a[0], a[1]], [b[0], b[1]]]]);
    }
    return out;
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

  /** The starts as a list to choose from, [{id, name}]: a name two of them share says where each one
   *  stands. Two that still read the same are a station's pair of lifts, 2.5 m apart: one is listed. */
  function startNames(t, sf) {
    const all = starts(sf), seen = new Set();
    const shared = new Set(all.map((f) => f.name).filter((n) => seen.size === seen.add(n).size));
    const listed = new Set();
    return all
      .map((f) => ({ id: f.id, name: shared.has(f.name) && f.place ? t('maps.find.kind_in', { kind: f.name, place: f.place }) : f.name }))
      .filter((f) => listed.size !== listed.add(f.name).size);
  }

  /** Draw the way (`way`, from `directions`) and a pin at `find` on the plan's canvas, with the
   *  plan's view ({cx, cz, scale, w, h}) and the level it shows (its ordinal): the part on that level
   *  full, the rest faint and thin; `colours` = {accent, halo, label}. */
  function draw(ctx, view, way, find, colours, shown) {
    const sx = (x) => view.w / 2 + (x - view.cx) * view.scale;
    const sz = (z) => view.h / 2 + (z - view.cz) * view.scale;
    for (const [full, pts] of way && way.line ? runs(way.line, shown) : []) {
      for (const [width, colour, alpha] of full ? [[7, colours.halo, 1], [4, colours.accent, 1]] : [[2, colours.accent, 0.45]]) {
        ctx.globalAlpha = alpha;
        ctx.lineWidth = width;
        ctx.strokeStyle = colour;
        ctx.lineJoin = 'round';
        ctx.beginPath();
        pts.forEach((p, i) => (i ? ctx.lineTo(sx(p[0]), sz(p[1])) : ctx.moveTo(sx(p[0]), sz(p[1]))));
        ctx.stroke();
      }
      ctx.globalAlpha = 1;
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

  /** Where `draw` puts the chosen place's dot and its name, [x0, y0, x1, y1] each: the plan writes no room's name there. Until 2026-12-31 "The
   *  square" and "The town centre" ran into one another (GitHub issue 209). */
  function boxes(ctx, view, find) {
    if (!find) return [];
    const x = view.w / 2 + (find.at[0] - view.cx) * view.scale, y = view.h / 2 + (find.at[2] - view.cz) * view.scale;
    ctx.font = '12px sans-serif';
    return [[x - 12, y - 12, x + 12, y + 12], [x + 13, y - 9, x + 15 + ctx.measureText(find.name).width, y + 9]];
  }

  /** Fetch what the app wrote (/data/maps/ship_find.json). */
  function load() {
    return fetch('/data/maps/ship_find.json')
      .then((r) => (r.ok ? r.json() : Promise.reject(new Error(`ship_find.json: ${r.status}`))))
      .then((data) => (root.i18n && root.i18n.texts ? root.i18n.texts('maps/ship_find.json', data) : data));
  }

  const api = { search, quickest, directions, distanceWords, walkWords, legsWords, kindWords, starts, startNames, runs, draw, boxes, load, ARRIVED_M, BY };
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = api;
  } else {
    root.HosShipFind = api;
  }
})(typeof window !== 'undefined' ? window : this);
