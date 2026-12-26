// make.js: the joined home for ten, seen from above and to scale (2026-12-25; docs/design/joined-homes.md).
//   node make.js            writes 1-glass-street, 2-middle-and-street, 3-all-in-the-middle, 4-below, 5-rooms-for-two and
//                           6-two-bedrooms (.svg, and .png with Chrome or Edge); node make.js 5 only that one
// Metres everywhere. u runs round the ring (left to right, away from Main Street), v along the ship (top to bottom, towards the
// town hall). The plots are the shipped homestead (data/homes/homestead.ron, data/ship/home_pod.ron): its rooms are copied here as RECTS.
'use strict';
const fs = require('fs'), path = require('path'), { spawnSync } = require('child_process');
const COL = 55, PATH = 7.5, HALF = 34, BACK = 34, STREET = 6;
const U = (k) => k * COL + (k > 3 ? PATH : 0);
const S = 19;                                    // pixels a metre in the large drawing
const W = 2560, H = 1440, X0 = 372, Y0 = 118;    // where the large drawing starts
const people = 10;
const GREAT = { u0: 21, u1: 34, deep: 6 + people }; // the shared room: the 13 m between two homes back to back, 6 m and one more a person deep

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;');
const f = (n) => (Math.round(n * 100) / 100).toString();
let seed = 7;
const rnd = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);

// A painter in metres: the view starts at u0, v0 and stands at x0, y0.
function painter(s, u0, v0, x0, y0) {
  const out = [], X = (u) => f(x0 + (u - u0) * s), Y = (v) => f(y0 + (v - v0) * s);
  const p = {
    out, s, X, Y,
    rect(u, v, w, h, fill, o = {}) { out.push(`<rect x="${X(u)}" y="${Y(v)}" width="${f(w * s)}" height="${f(h * s)}" fill="${fill}"${o.r ? ` rx="${f(o.r * s)}"` : ''}${o.stroke ? ` stroke="${o.stroke}" stroke-width="${f((o.sw || 0.1) * s)}"` : ''}${o.dash ? ` stroke-dasharray="${o.dash.map((d) => f(d * s)).join(' ')}"` : ''}${o.a ? ` opacity="${o.a}"` : ''}/>`); },
    circle(u, v, r, fill, o = {}) { out.push(`<circle cx="${X(u)}" cy="${Y(v)}" r="${f(r * s)}" fill="${fill}"${o.stroke ? ` stroke="${o.stroke}" stroke-width="${f((o.sw || 0.08) * s)}"` : ''}${o.a ? ` opacity="${o.a}"` : ''}/>`); },
    line(pts, stroke, w, o = {}) { out.push(`<polyline points="${pts.map(([u, v]) => X(u) + ',' + Y(v)).join(' ')}" fill="none" stroke="${stroke}" stroke-width="${f(w * s)}" stroke-linecap="${o.cap || 'butt'}" stroke-linejoin="round"${o.dash ? ` stroke-dasharray="${o.dash.map((d) => f(d * s)).join(' ')}"` : ''}${o.a ? ` opacity="${o.a}"` : ''}/>`); },
    text(u, v, t, px, o = {}) {
      const at = `x="${X(u)}" y="${Y(v)}"`;
      const lines = String(t).split('\n');
      const body = lines.map((l, i) => `<tspan x="${X(u)}" dy="${i ? px * 1.18 : -(lines.length - 1) * px * 0.59 + px * 0.35}">${esc(l)}</tspan>`).join('');
      out.push(`<text ${at} font-size="${px}" text-anchor="${o.anchor || 'middle'}" fill="${o.fill || '#2b2a28'}" font-weight="${o.bold ? 700 : 500}"${o.halo ? ` paint-order="stroke" stroke="${o.halo}" stroke-width="${px * 0.28}" stroke-linejoin="round"` : ''}${o.turn ? ` transform="rotate(${o.turn} ${X(u)} ${Y(v)})"` : ''}>${body}</text>`);
    },
  };
  return p;
}

const C = { ground: '#86a95f', lawn: '#9abb6c', bed: '#5d7d3c', soil: '#8a6a4b', street: '#c9c2b4', walk: '#dcc9a4', glass: '#d3ebee', glassEdge: '#6f9aa3', wall: '#4a4038', floor: '#e6cfa6', wet: '#b9dbe6', old: '#eadfcb', neu: '#ffe3a8', lift: '#6d6a78', hall: '#fff3d2', court: '#b7cf86', plum: '#8c2f5b' };

function tree(p, u, v, r, blossom) {
  p.circle(u + 0.25, v + 0.3, r, '#3c4f2a', { a: 0.25 });
  for (let i = 0; i < 9; i++) { const a = i * 2.399, d = r * 0.5 * Math.sqrt(i / 4.5); p.circle(u + Math.cos(a) * d, v + Math.sin(a) * d, r * 0.55, blossom ? ['#eab6c6', '#f3cfd9', '#e39db3'][i % 3] : ['#6d9444', '#7da552', '#5f8439'][i % 3]); }
}
function person(p, u, v, tint, chair) {
  if (chair) { p.rect(u - 0.36, v - 0.32, 0.72, 0.72, '#3d4450', { r: 0.12 }); p.rect(u - 0.45, v - 0.3, 0.1, 0.62, '#22262d'); p.rect(u + 0.35, v - 0.3, 0.1, 0.62, '#22262d'); }
  p.circle(u, v, 0.27, tint); p.circle(u, v, 0.15, '#8a5a3c');
}
function bed(p, u, v, turn, w = 1.2) { // the head at (u, v) end; turn 0: feet down, 1: feet right, 2: feet up, 3: feet left
  const l = 2.1, h = turn % 2 === 0;
  const [x, y, bw, bh] = turn === 0 ? [u, v, w, l] : turn === 2 ? [u, v, w, l] : [u, v, l, w];
  p.rect(x, y, bw, bh, '#f7f4ee', { r: 0.12, stroke: '#8a7a68', sw: 0.06 });
  const c = 0.62;
  if (turn === 0) p.rect(x, y + l * (1 - c), bw, l * c, '#7f9fc0', { r: 0.12 });
  if (turn === 2) p.rect(x, y, bw, l * c, '#7f9fc0', { r: 0.12 });
  if (turn === 1) p.rect(x + l * (1 - c), y, l * c, bh, '#7f9fc0', { r: 0.12 });
  if (turn === 3) p.rect(x, y, l * c, bh, '#7f9fc0', { r: 0.12 });
  return h;
}

// One plot: k its column, odd whether it is of the row turned half round. local (x along, z round) of the home's file to (u, v).
function plot(p, k, odd, o = {}) {
  const R = (x0, z0, x1, z1) => odd ? [U(k) + COL - z1, 2 * HALF - x1, z1 - z0, x1 - x0] : [U(k) + z0, x0, z1 - z0, x1 - x0];
  const P = (x, z) => odd ? [U(k) + COL - z, 2 * HALF - x] : [U(k) + z, x];
  const r = (x0, z0, x1, z1, fill, oo) => { const [u, v, w, h] = R(x0, z0, x1, z1); p.rect(u, v, w, h, fill, oo); return [u, v, w, h]; };
  if (p.s > 6) {
    // the garden: beds in rows, two fruit trees a side, a walk from the street
    r(0, 0, 34, 34, C.lawn);
    r(0, 34, 13, 55, '#a5c274');
    for (let x = 4; x < 24; x += 3.6) for (const [z0, z1] of [[3, 12], [14, 26]]) if (!o.keep || !o.keep(R(x, z0, x + 1.3, z1))) { r(x, z0, x + 1.3, z1, C.soil, { r: 0.15 }); for (let z = z0 + 0.6; z < z1 - 0.3; z += 0.85) { const [u, v] = P(x + 0.65, z); p.circle(u, v, 0.42, ['#6f9a45', '#5f8a3b', '#89ad55'][Math.floor(rnd() * 3)]); } }
    for (const [x, z] of [[27, 5], [27, 13], [30, 24]]) { const [u, v] = P(x, z); if (!o.keep || !o.keep([u - 1.6, v - 1.6, 3.2, 3.2])) tree(p, u, v, 1.6); }
    const [fu, fv, fw, fh] = R(0, 30.2, 29, 31.8); if (!o.noWalk) p.rect(fu, fv, fw, fh, C.walk);
  } else { r(0, 0, 34, 34, C.lawn); r(0, 34, 13, 55, '#a5c274'); }
  const glass = (x0, z0, x1, z1) => { const [u, v, w, h] = r(x0, z0, x1, z1, C.glass, { stroke: C.glassEdge, sw: p.s > 6 ? 0.12 : 0.4 }); if (p.s > 6) { for (let a = u + 1.6; a < u + w - 0.4; a += 1.6) p.line([[a, v + 0.1], [a, v + h - 0.1]], '#a9ccd3', 0.05); for (let i = 0; i < w * h / 3.4; i++) p.circle(u + 0.7 + rnd() * (w - 1.4), v + 0.7 + rnd() * (h - 1.4), 0.28 + rnd() * 0.28, ['#7fae5a', '#6b9a49', '#97bf6b'][i % 3], { a: 0.75 }); } };
  glass(21, 34, 29, 42); glass(21, 42, 34, 55); glass(13, 39, 21, 47); glass(13, 47, 21, 55);
  r(13, 34, 21, 39, '#d8c79a', { stroke: '#8a7a50', sw: p.s > 6 ? 0.1 : 0.3 });
  // the house: living room, wet corner, command corner, lift
  r(29, 34, 34, 42, o.houseFill || C.old, { stroke: C.wall, sw: p.s > 6 ? 0.2 : 0.6 });
  r(28, 42, 31.1, 44.55, C.lift, { stroke: C.wall, sw: p.s > 6 ? 0.15 : 0.4 });
  if (p.s > 6) {
    r(31, 39, 34, 42, C.wet, { stroke: C.wall, sw: 0.1 });
    { const [u, v] = P(29.55, 43.27); p.text(u, v, 'lift', 14, { fill: '#fff' }); }
    { const [u, v] = P(32.5, 40.5); p.text(u, v, 'bath', 13); }
    const [bu, bv] = R(29.2, 34.3, 31.3, 35.5); bed(p, bu, bv, odd ? 2 : 0);
    if (o.coop !== false) { const [u, v] = P(17, 36.5); p.text(u, v, 'hens', 14, { fill: '#5b4c22' }); }
  }
  return { P, R };
}

const wallOf = (p) => ({ stroke: C.wall, sw: p.s > 6 ? 0.22 : 0.5 });
// A bedroom with its bath, 6.5 m deep: 4.5 m wide for one, 6 for two (`beds`: 1, 2 for a wide one, 3 for two single ones); up: its
// garden side is at the top. n: who sleeps there, one number or two.
const WIDE = (beds) => beds === 1 ? 4.5 : 6;
function suite(p, u, v, up, n, beds = 1) {
  const flip = (y, h) => up ? v + y : v + 6.5 - y - h, w = WIDE(beds);
  p.rect(u, v, w, 6.5, C.neu, wallOf(p));
  if (p.s < 6) return;
  p.rect(u + 0.1, flip(3.95, 2.45), 2.5, 2.45, C.wet, { stroke: C.wall, sw: 0.1 });
  p.rect(u + 0.35, flip(5.35, 0.75), 0.5, 0.75, '#fff', { r: 0.1, stroke: '#8a9aa0', sw: 0.04 });
  p.circle(u + 1.85, flip(5.6, 0) , 0.3, '#fff', { stroke: '#8a9aa0', sw: 0.04 });
  if (beds === 1) bed(p, u + 1.65, flip(0.95, 2.1), up ? 2 : 0);
  if (beds === 2) bed(p, u + (w - 1.73) / 2, flip(0.95, 2.1), up ? 2 : 0, 1.73);
  if (beds === 3) for (const x of [1.6, w - 1.6 - 0.9]) bed(p, u + x, flip(0.95, 2.1), up ? 2 : 0, 0.9);
  // a wardrobe in the corner beside the window, one each
  p.rect(u + 0.12, flip(0.12, 0.6), 1.05, 0.6, '#a57f55', { r: 0.05 });
  if (beds > 1) p.rect(u + w - 1.17, flip(0.12, 0.6), 1.05, 0.6, '#a57f55', { r: 0.05 });
  p.rect(u + 1.2, flip(-0.12, 0.24), w - 2.4, 0.24, '#bfe3ea');
  p.rect(u + 3.0 + (w - 4.5) / 2, flip(6.38, 0.24), 1.0, 0.24, C.hall);
  if (p.s < 40) [].concat(n).forEach((who, i) => num(p, u + w - 0.75 - i * 1.4, flip(beds > 1 ? 4.2 : 3.1, 0), who));
}
function num(p, u, v, n, r = 0.62) { p.circle(u, v, r, C.plum, { stroke: '#fff', sw: 0.08 }); p.text(u, v, n, Math.round(r * p.s * 1.25), { fill: '#fff', bold: true }); }

// The shared middle on column k: the great room, the kitchen, the side rooms.
function middle(p, k) {
  const b = U(k), gu = b + GREAT.u0, gw = GREAT.u1 - GREAT.u0, d = GREAT.deep, top = BACK - d / 2;
  p.rect(gu - 10, 24, 10, 7.6, C.neu, wallOf(p));                  // kitchen
  p.rect(gu - 10 - 2.5, 31.6, 12.5, 2.4, C.hall, wallOf(p));
  p.rect(gu, top, gw, d, C.neu, wallOf(p));                        // the great room
  p.rect(gu + gw, 34, 20.5, 2.4, C.hall, wallOf(p));
  const rooms = [['quiet\nroom', 5.5], ['hall and\nchairs', 3.5], ['bath\nwith a\nhoist', 3.5], ['laundry', 3.5], ['guest', 4.5]];
  let u = gu + gw;
  const at = {};
  for (const [name, w] of rooms) { p.rect(u, 36.4, w, 6.6, name.startsWith('bath') ? C.wet : C.neu, wallOf(p)); at[name] = u; if (p.s > 6) p.text(u + w / 2, name === 'guest' ? 41.7 : 39.6, name, 15, { bold: true }); u += w; }
  if (p.s < 6) return;
  // openings: the kitchen to the great room, the glass doors to both gardens, the houses' own front doors
  p.rect(gu - 0.14, 25.2, 0.28, 5.2, C.neu); p.rect(gu - 0.14, 31.8, 0.28, 2, C.neu); p.rect(gu + gw - 0.14, 34.2, 0.28, 2, C.neu);
  p.rect(gu + 1.2, top - 0.12, gw - 5, 0.24, '#bfe3ea'); p.rect(gu + 3.5, top + d - 0.12, gw - 5, 0.24, '#bfe3ea');
  p.rect(gu - 0.14, 35.9, 0.28, 1.1, C.hall); p.rect(gu + gw - 0.14, 31, 0.28, 1.1, C.hall);
  // kitchen: counters round three sides, an island with a low half
  p.rect(gu - 9.8, 24.2, 9.0, 0.65, '#b98f5f'); p.rect(gu - 9.8, 24.2, 0.65, 5.6, '#b98f5f'); p.rect(gu - 7.2, 27.3, 4.6, 1.2, '#cfa878', { r: 0.08, stroke: '#8a6a45', sw: 0.05 });
  p.rect(gu - 6.3, 24.27, 0.9, 0.5, '#e9f1f3', { r: 0.08 }); p.rect(gu - 4, 24.27, 0.75, 0.5, '#33363b', { r: 0.05 }); p.rect(gu - 9.73, 26.6, 0.5, 0.75, '#33363b', { r: 0.05 });
  p.text(gu - 5, 30.2, 'kitchen', 17, { bold: true });
  // the table for sixteen
  const tu = gu + 6, tv = 30.4;
  for (let i = 0; i < 7; i++) for (const s of [-1, 1]) p.rect(tu - 3.35 + i * 1.02, tv + s * 0.98 - 0.22, 0.46, 0.44, '#7d5a3a', { r: 0.1 });
  p.rect(tu - 4.35, tv - 0.23, 0.44, 0.46, '#7d5a3a', { r: 0.1 }); p.rect(tu + 3.9, tv - 0.23, 0.44, 0.46, '#7d5a3a', { r: 0.1 });
  p.rect(tu - 3.6, tv - 0.6, 7.2, 1.2, '#a8733f', { r: 0.2, stroke: '#6d4a28', sw: 0.06 });
  p.text(tu, tv, 'table for sixteen', 15, { fill: '#fff', bold: true });
  // the living half: sofas round a stove
  const su = gu + 6.5, sv = 37.9;
  p.circle(su, sv, 3.0, '#c98f6b', { a: 0.55 }); p.circle(su, sv, 2.3, '#dcab86', { a: 0.6 });
  p.rect(su - 2, sv + 2.05, 4, 0.95, '#5f7f8f', { r: 0.25 }); p.rect(su - 3.7, sv - 1.4, 0.95, 2.8, '#5f7f8f', { r: 0.25 }); p.rect(su + 2.75, sv - 1.4, 0.95, 2.8, '#5f7f8f', { r: 0.25 });
  p.circle(su, sv, 0.6, '#3b3f45'); p.circle(su, sv, 0.33, '#f3a24a');
  p.text(su, sv - 2.55, 'the great room, 13 x 16 m', 18, { bold: true });
  // side rooms' things
  const q = at['quiet\nroom']; p.rect(q + 0.2, 42.2, 5.1, 0.45, '#8f6a45'); p.rect(q + 0.5, 37.1, 1, 1, '#5f7f8f', { r: 0.2 }); p.rect(q + 3.9, 37.1, 1, 1, '#5f7f8f', { r: 0.2 });
  const g = at.guest; bed(p, g + 0.5, 37.2, 0, 1.6);
  for (let i = 0; i < 2; i++) p.rect(at['hall and\nchairs'] + 0.3 + i * 1.6, 41.4, 1.1, 1.2, '#3d4450', { r: 0.15 });
  person(p, tu - 2.1, tv - 1.0, '#c0563f'); person(p, tu + 1, tv + 1.0, '#3f7ea6'); person(p, tu + 3.0, tv - 1.05, '#d8a23a', true); person(p, su - 1, sv + 2.4, '#7a9a4a'); person(p, gu - 4.6, 26.4, '#a85a8a');
}

// The glass street from column a to column b along the backs, but where the middle of column m stands; it changes sides between two homes.
function street(p, a, b, m) {
  const o = wallOf(p), g = (u, v, w, h) => p.rect(u, v, w, h, C.hall, { stroke: C.glassEdge, sw: p.s > 6 ? 0.14 : 0.5 });
  const parts = [];
  for (let k = a; k <= b; k++) {
    const s = U(k), from = k === a ? 13 : 0, to = k === b ? 42 : 55;
    if (k === m) { if (k > a) parts.push([s + 2.4, 31.6, 21 - 12.5 - 2.4, 2.4]); if (k < b) parts.push([s + 54.5, 34, 0.5, 2.4]); }
    else { parts.push([s + (from || 2.4), 31.6, 26.3 - (from || 2.4), 2.4], [s + 26.3, 31.6, 2.4, 4.8], [s + 28.7, 34, to - 28.7, 2.4]); }
    if (k > a) parts.push([s, 31.6, 2.4, 4.8]);
    if (k === 4) parts.push([s - PATH, 34, PATH, 2.4]);
  }
  for (const q of parts) g(...q);
  for (const [u, v, w, h] of parts) p.rect(u + 0.07, v + 0.07, w - 0.14, h - 0.14, C.hall);
  if (p.s > 6) for (const [u, v, w, h] of parts) if (w > 3) { for (let x = u + 1.5; x < u + w - 0.6; x += 3) p.rect(x, v + (v > 33 ? h - 0.62 : 0.12), 1.4, 0.5, '#8a6a4b', { r: 0.1 }) || p.circle(x + 0.4, v + (v > 33 ? h - 0.37 : 0.37), 0.3, '#6b9a49') || p.circle(x + 1, v + (v > 33 ? h - 0.37 : 0.37), 0.3, '#e0708a'); }
  return o;
}

// The bedrooms beside a court, 18 m of them on column k: top side (even plot) or bottom. `rooms`: the beds of each (`suite`).
const SINGLES = [1, 1, 1, 1];
const sleepIn = (beds) => beds === 1 ? 1 : 2;
function wing(p, k, bottom, first, rooms = SINGLES) {
  const b = U(k), mu = (u) => bottom ? 2 * b + 55 - u : u, mv = (v) => bottom ? 68 - v : v;
  const r = (u0, v0, u1, v1, fill, o) => p.rect(Math.min(mu(u0), mu(u1)), Math.min(mv(v0), mv(v1)), u1 - u0, v1 - v0, fill, o);
  const e = b + 34, s = e - 2.1 - 18;
  r(s, 15, e - 2.1, bottom ? 25 : 24, C.court); if (!bottom) r(b + 21, 24, e - 2.1, 26, C.court);
  if (p.s > 6) {
    for (let i = 0; i < 26; i++) p.circle(mu(s + 0.8 + rnd() * 16.4), mv(15.7 + rnd() * 1.1 + (i % 2 ? 0 : 6.3)), 0.2 + rnd() * 0.2, ['#e0708a', '#f2d06b', '#fff', '#b58ad0'][i % 4]);
    r(s + 1, 19.2, e - 3, 20.6, C.walk);
    tree(p, mu(s + 5), mv(17.6), 1.5, true); tree(p, mu(s + 13.2), mv(22.3), 1.5);
    for (const x of [2.2, 9.2]) { r(s + x, 21.6, s + x + 2.6, 22.8, '#a57f55', { r: 0.1 }); for (let i = 0; i < 4; i++) p.circle(mu(s + x + 0.4 + i * 0.6), mv(22.2), 0.34, '#6b9a49'); }
    p.text(mu(s + 9.6), mv(19.9), 'planted court', 16, { bold: true });
  }
  r(s, 12.9, e, 15, C.hall, { stroke: C.glassEdge, sw: p.s > 6 ? 0.14 : 0.4 });
  r(e - 2.1, 12.9, e, 26, C.hall, { stroke: C.glassEdge, sw: p.s > 6 ? 0.14 : 0.4 });
  if (p.s > 6) r(s + 0.1, 13, e - 0.1, 14.9, C.hall);
  let u = s, n = first;
  for (const beds of rooms) { const w = WIDE(beds), who = Array.from({ length: sleepIn(beds) }, () => n++); suite(p, bottom ? mu(u + w) : u, bottom ? mv(12.9) : 6.4, !bottom, who.reverse(), beds); u += w; }
  if (p.s > 6) { r(e - 1.6, 12.8, e - 0.5, 13.1, C.floor); r(e - 1.7, 0, e - 0.4, 12.8, C.walk); person(p, mu(e - 8), mv(13.9), '#3f7ea6', true); person(p, mu(s + 7), mv(20), '#d8a23a'); }
}

// ------------------------------------------------------------------ how far it is from each bed to the table
const TABLE = (m) => [U(m) + 27, 30.4];
const len = (pts) => pts.slice(1).reduce((n, q, i) => n + Math.abs(q[0] - pts[i][0]) + Math.abs(q[1] - pts[i][1]), 0);
function walkFromHouse(m, k, odd) {
  const [tu, tv] = TABLE(m), hu = U(k) + (odd ? 17 : 38), hv = odd ? 36.5 : 31.5;
  if (k === m) return len([[hu, hv], [odd ? U(m) + 21 : U(m) + 34, hv], [tu, tv]]);
  let changes = 0; // each home passed on the way costs a change of sides, 2.4 m
  const [a, b] = [Math.min(hu, tu), Math.max(hu, tu)];
  for (let j = 0; j < 5; j++) { for (const c of [U(j) + 27.5, U(j)]) if (c > a + 0.1 && c < b - 0.1 && !(j === m && c > U(m))) changes++; }
  return Math.abs(hu - tu) + changes * 2.4 + Math.abs(hv - 34) + 2;
}
function walkFromSuite(m, bottom, i, rooms = SINGLES) {
  const s = U(m) + 34 - 2.1 - 18 + rooms.slice(0, i).reduce((n, b) => n + WIDE(b), 0) + WIDE(rooms[i]) / 2 + 0.35, e = U(m) + 33; const [, tv] = TABLE(m);
  return bottom ? len([[s, 9.5], [s, 14], [e, 14], [e, 26]]) + 11.6 + 6 : len([[s, 9.5], [s, 14], [e, 14], [e, tv], [U(m) + 31, tv]]);
}

// ------------------------------------------------------------------ the sheets
const LAYOUTS = [
  { file: '1-glass-street', title: 'Joined home, layout 1: ten small houses on a glass street', m: 2, street: [0, 4], wings: [],
    say: 'Everybody keeps a whole house of their own. A warm, planted walk under glass joins all ten to the shared rooms in the middle.',
    points: ['Most privacy, and the easiest to leave:', 'a door is shut and the house is whole.', 'The longest way to the table.', 'It crosses the public path once.'] },
  { file: '2-middle-and-street', title: 'Joined home, layout 2: four bedrooms in the middle, six houses beside them', m: 1, street: [0, 2], wings: [false],
    say: 'Whoever wants the shortest ways sleeps next to the kitchen. The others keep a small house, joined by the glass street.',
    points: ['Short ways for those who need them,', 'a house of their own for those who want it.', 'More bedrooms can be added later.', 'Four houses stay free: guests, a studio.'] },
  { file: '3-all-in-the-middle', title: 'Joined home, layout 3: one house round two courts', m: 1, street: null, wings: [false, true],
    say: 'Everybody sleeps close to the kitchen: eight bedrooms round two planted courts, and the two houses that touch the great room.',
    points: ['The shortest ways for everybody,', 'and the least walking for one who helps.', 'The least privacy.', 'Eight houses stay free, ready to go back to.'] },
];
// Layout 2 again, for people of whom some share a room.
const FOR_TWO = { file: '5-rooms-for-two', title: 'Joined home, layout 2 with rooms for two: three bedrooms in the middle, four houses beside them', m: 1, street: [0, 2], wings: [false], rooms: [2, 2, 3],
  say: 'The same 18 m beside the planted court as three bedrooms for two. One of them is drawn with two single beds.',
  points: ['Six people next to the kitchen instead', 'of four, and the same building.', 'A room for two can be a room for one.', 'Six houses stay free: guests, a studio.'] };
const FONT = "font-family=\"'Segoe UI', Arial, sans-serif\"";

function sheet(L) {
  seed = 7;
  const m = L.m, u0 = U(m) + 27.5 - (W - X0 - 24) / S / 2, v0 = -0.7;
  const p = painter(S, u0, v0, X0, Y0), o = p.out;
  p.rect(u0, v0, (W - X0 - 24) / S, 70, C.street);
  const takes = (rects) => ([u, v, w, h]) => rects.some(([a, b, c, d]) => u < a + c && u + w > a && v < b + d && v + h > b);
  const b = U(m), built = [[b + 8, 23, 14, 11], [b + 21, 24, 13, 20], [b + 33, 34, 22, 10]];
  if (L.wings.includes(false)) built.push([b + 13, 5.5, 21, 21]);
  if (L.wings.includes(true)) built.push([b + 21, 41, 21, 21.5]);
  const keep = takes(built);
  for (let k = 0; k < 5; k++) for (const odd of [false, true]) { const wing = k === m && L.wings.includes(odd); plot(p, k, odd, { keep, noWalk: wing }); }
  if (u0 + 114 > 220) p.rect(220, v0, PATH, 70, C.street);
  if (L.street) street(p, L.street[0], L.street[1], m);
  // numbers: the suites first, then the houses, nearest first
  const beds = [];
  const rooms = L.rooms || SINGLES, inWing = rooms.reduce((n, b) => n + sleepIn(b), 0);
  L.wings.forEach((bottom, w) => { wing(p, m, bottom, 1 + w * inWing, rooms); rooms.forEach((b, i) => { for (let j = 0; j < sleepIn(b); j++) beds.push({ n: beds.length + 1, d: walkFromSuite(m, bottom, i, rooms), suite: [m, bottom, i] }); }); });
  middle(p, m);
  const houses = [];
  for (let k = 0; k < 5; k++) for (const odd of [false, true]) houses.push({ k, odd, d: walkFromHouse(m, k, odd) });
  houses.sort((x, y) => x.d - y.d);
  for (const h of houses.slice(0, people - beds.length)) beds.push({ n: beds.length + 1, d: h.d, house: h });
  for (const q of beds) if (q.house) { const { k, odd } = q.house; const [u, v] = odd ? [U(k) + 18.2, 35.5] : [U(k) + 36.8, 32.5]; num(p, u, v, q.n); }
  for (const h of houses.slice(people - L.wings.length * inWing)) { const [u, v] = h.odd ? [U(h.k) + 18.2, 36.6] : [U(h.k) + 36.8, 31.4]; p.text(u, v, 'free', 15, { bold: true, fill: C.plum }); }
  if (L.street) for (const du of [-27, 40]) p.text(U(m) + du, du < 0 ? 30.9 : 33.2, '', 14);
  const lab = (u, v, t) => p.text(u, v, t, 17, { bold: true, halo: '#f4f1e6' });
  if (L.street) { lab(U(m) - 40, 30.7, 'the glass street'); lab(U(m) + 70, 30.7, 'the glass street'); }
  if (!L.wings.includes(false)) lab(U(m) + 13, 13.2, 'garden');
  if (!L.wings.includes(true)) lab(U(m) + 43, 52.5, 'garden');
  lab(U(m) + 49, 27.5, 'greenhouse'); lab(U(m) + 6.5, 40.5, 'greenhouse');
  // frame, scale, neighbours
  const clip = `<clipPath id="c"><rect x="${X0}" y="${Y0}" width="${W - X0 - 24}" height="${H - Y0 - 24}" rx="10"/></clipPath>`;
  const main = `<g clip-path="url(#c)">${o.join('')}</g>`;
  const q = painter(S, 0, 0, W - 24 - 20 * S - 26, H - 62), bar = q.out;
  bar.push(`<rect x="${f(+q.X(0) - 16)}" y="${f(+q.Y(0) - 34)}" width="${20 * S + 32}" height="58" rx="8" fill="#fffdf6" opacity="0.92"/>`);
  for (let i = 0; i < 4; i++) q.rect(i * 5, 0, 5, 0.45, i % 2 ? '#fff' : '#2b2a28', { stroke: '#2b2a28', sw: 0.05 });
  q.text(0, -0.75, '0', 17, { anchor: 'start' }); q.text(10, -0.75, '10', 17); q.text(20, -0.75, '20 m', 17, { anchor: 'end' });
  // the ten plots, small and on end: u downwards
  const s = 3.62, kx = 52, ky = Y0 + 34, small = painter(s, 0, 0, 0, 0);
  small.rect(-3, -STREET, 288.5, 68 + 2 * STREET, C.street);
  for (let k = 0; k < 5; k++) for (const odd of [false, true]) plot(small, k, odd);
  for (let k = 1; k < 5; k++) small.line([[U(k), 0], [U(k), 68]], '#6d8a48', 0.5); small.line([[0, 34], [282.5, 34]], '#6d8a48', 0.5);
  if (L.street) street(small, L.street[0], L.street[1], m);
  L.wings.forEach((bottom, w) => wing(small, m, bottom, 1 + w * inWing, rooms));
  middle(small, m);
  const turned = `<g transform="translate(${kx + 68 * s},${ky}) rotate(90)">${small.out.join('')}</g>`;
  const at = (u, v) => [kx + 68 * s - v * s, ky + u * s];
  const marks = [];
  for (const b2 of beds) if (b2.house) { const { k, odd } = b2.house, [x, y] = at(U(k) + (odd ? 17 : 38), odd ? 36.5 : 31.5); marks.push(`<circle cx="${f(x)}" cy="${f(y)}" r="11" fill="${C.plum}" stroke="#fff" stroke-width="1.5"/><text x="${f(x)}" y="${f(y + 5)}" font-size="14" font-weight="700" fill="#fff" text-anchor="middle">${b2.n}</text>`); const right = !odd, tx = right ? x + 16 : x - 16; marks.push(`<text x="${f(tx)}" y="${f(y + 6)}" font-size="17" font-weight="700" fill="#2b2a28" paint-order="stroke" stroke="#f4f1e6" stroke-width="5" text-anchor="${right ? 'start' : 'end'}">${Math.round(b2.d)} m</text>`); }
  const [hx, hy] = at(0, 68);
  const far = Math.max(...beds.map((x) => x.d)), mean = beds.reduce((n, x) => n + x.d, 0) / beds.length;
  const suites = beds.filter((x) => x.suite);
  const lost = (() => { const t = L.wings.includes(false) ? 1 : 0, bt = L.wings.includes(true) ? 1 : 0; return [10 * 7.6 + 12.5 * 2.4 + 13 * 8 + t * (18 * 6.5 + 20.1 * 2.1 + 11 * 2.1), 20.5 * 9 + 13 * 8 + bt * (18 * 6.5 + 20.1 * 2.1 + 11 * 2.1)]; })();
  const foot = [...L.points, ...(L.rooms || !L.wings.length ? [] : ['A bedroom here is for one; three for', 'two fit in place of four.']), '', `From bed to table: ${Math.round(Math.min(...beds.map((x) => x.d)))} to ${Math.round(far)} m,`, `${Math.round(mean)} m on average.`];
  const kyEnd = ky + 288 * s;
  const left = `<text x="24" y="${Y0 + 20}" font-size="17" font-weight="700" fill="#2b2a28">The ten plots, and the way to the table</text>` + turned + marks.join('') +
    `<text x="${kx + 34 * s}" y="${f(ky + 8.6)}" font-size="0" />` +
    foot.map((t, i) => `<text x="24" y="${f(kyEnd + 26 + i * 21)}" font-size="16.5" font-weight="${i >= foot.length - 2 ? 700 : 500}" fill="#2b2a28">${esc(t)}</text>`).join('');
  void hx; void hy;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" ${FONT}><defs>${clip}</defs><rect width="${W}" height="${H}" fill="#f4f1e6"/>` +
    `<text x="24" y="52" font-size="38" font-weight="700" fill="#2b2a28">${esc(L.title)}</text><text x="24" y="90" font-size="23" fill="#4a463f">${esc(L.say)}</text>` + main + bar.join('') + left + '</svg>';
  return { svg, beds, far, mean, lost, suites };
}

const exe = ['C:/Program Files/Google/Chrome/Application/chrome.exe', 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', 'C:/Program Files/Microsoft/Edge/Application/msedge.exe'].find((e) => fs.existsSync(e));
function save(name, svg) {
  const file = path.join(__dirname, name + '.svg'); fs.writeFileSync(file, svg);
  if (!exe) return;
  const profile = path.join(require('os').tmpdir(), 'joined-home-profile');
  spawnSync(exe, ['--headless=new', '--disable-gpu', '--hide-scrollbars', `--user-data-dir=${profile}`, `--window-size=${W},${H}`, `--screenshot=${file.replace(/\.svg$/, '.png')}`, `file:///${file.replace(/\\/g, '/')}`], { timeout: 60000, windowsHide: true });
}
// ------------------------------------------------------------------ the garage and the workshop below, the same for all three
function car(p, u, v, tint, right) { // 4.6 by 1.85 m, its nose to the right or the left
  p.rect(u, v, 4.6, 1.85, tint, { r: 0.45, stroke: '#2f3238', sw: 0.06 });
  p.rect(u + (right ? 2.75 : 1.0), v + 0.22, 0.85, 1.41, '#26323c', { r: 0.2 }); p.rect(u + (right ? 0.75 : 3.3), v + 0.25, 0.55, 1.35, '#26323c', { r: 0.15 });
}
function below() {
  seed = 7;
  const m = 1, u0 = U(m) + 27.5 - (W - X0 - 24) / S / 2, v0 = -0.7, wide = (W - X0 - 24) / S;
  const p = painter(S, u0, v0, X0, Y0);
  const floor = '#c4c4c0', strip = '#efe3c8';
  p.rect(u0, v0, wide, 70, floor);
  for (const v of [17.2, 43.5]) { p.rect(u0, v, wide, 7.3, '#8f9296'); p.line([[u0, v + 3.65], [u0 + wide, v + 3.65]], '#f3efe2', 0.12, { dash: [2, 2] }); }
  p.rect(u0, 24.5, wide, 19, strip);
  for (const v of [24.5, 43.5]) p.line([[u0, v], [u0 + wide, v]], C.wall, 0.3);
  const label = (u, v, t, px = 19) => p.text(u, v, t, px, { bold: true, halo: '#f4f1e6' });
  const doors = [];
  for (let k = -1; k < 4; k++) {
    doors.push([U(k) + 27.5, 24.5], [U(k) + 27.5, 43.5]);
    // cars between one plot's pod and the next plot's, noses to the lane in the middle
    const tints = ['#b5483a', '#3c6e9e', '#d8d3c6', '#4f7d55', '#d29a3a', '#5a5f68', '#8f5a86', '#e6e2d6'];
    for (let i = 0; i < 4; i++) { const u = U(k) + 48.8 + 1.0 + i * 2.75; if ((i + k) % 5 !== 1) { p.out.push('<g transform="rotate(90 ' + p.X(u + 0.93) + ' ' + p.Y(26 + 2.3) + ')">'); car(p, u + 0.93 - 2.3, 26 + 2.3 - 0.93, tints[(i * 3 + k + 8) % 8], true); p.out.push('</g>'); } p.line([[u - 0.45, 25], [u - 0.45, 30.3]], '#fff', 0.1); if ((i * 2 + k) % 4 !== 3) { p.out.push('<g transform="rotate(-90 ' + p.X(u + 0.93) + ' ' + p.Y(42 - 2.3) + ')">'); car(p, u + 0.93 - 2.3, 42 - 2.3 - 0.93, tints[(i * 5 + k + 11) % 8], true); p.out.push('</g>'); } p.line([[u - 0.45, 37.7], [u - 0.45, 43]], '#fff', 0.1); }
  }
  // the pods, each still its home's own: its machines along the walls, its lift
  for (let k = -1; k < 4; k++) for (const odd of [false, true]) {
    const Q = (x0, z0, x1, z1) => odd ? [U(k) + COL - z1, 68 - x1, z1 - z0, x1 - x0] : [U(k) + z0, x0, z1 - z0, x1 - x0];
    const r = (a, b, c, d, fill, o) => { const [u, v, w, h] = Q(a, b, c, d); p.rect(u, v, w, h, fill, o); return [u + w / 2, v + h / 2]; };
    r(26, 38, 34, 46, C.old, { stroke: C.wall, sw: 0.25 });
    r(27.25, 46, 31.15, 48.8, '#a9b4b8', { stroke: C.wall, sw: 0.2 });
    { const [u, v] = r(28, 42, 31.1, 44.55, C.lift, { stroke: C.wall, sw: 0.15 }); p.text(u, v, 'lift', 14, { fill: '#fff' }); }
    r(26.3, 38.3, 27.2, 40.6, '#7c8a94'); r(27.6, 38.3, 29.9, 39.2, '#a57f55'); r(30.4, 38.3, 31.6, 39.2, '#5f7f8f'); r(32.8, 38.4, 33.7, 41, '#6b8f9c');
    { const [u, v] = Q(32.2, 45.6, 32.4, 45.8); void u; void v; }
    { const [u, v, w, h] = Q(26, 38, 34, 46); p.text(u + (odd ? w * 0.68 : w * 0.3), v + (odd ? h * 0.3 : h * 0.62), 'pod', 16, { bold: true }); }
  }
  for (const [u, v] of doors) { p.rect(u - 3.5, v - 0.22, 7, 0.44, '#e2b04a'); }
  // the workshop under the great room
  const w0 = U(m) + 17.5;
  p.rect(w0 + 1, 26, 8, 1.1, '#a57f55', { r: 0.1 }); p.rect(w0 + 11, 26, 2.2, 1.6, '#54616b', { r: 0.1 }); p.rect(w0 + 14.5, 26, 3, 1.4, '#6f7f8b', { r: 0.1 });
  p.rect(w0 + 3, 31.4, 5.4, 1.5, '#b98f5f', { r: 0.1 }); p.rect(w0 + 11, 31.4, 5.4, 1.5, '#b98f5f', { r: 0.1 });
  p.rect(w0 + 1, 40.9, 6, 1.1, '#7c8a94', { r: 0.1 }); p.rect(w0 + 9.5, 40.2, 3.4, 1.8, '#4f7d6a', { r: 0.1 }); p.rect(w0 + 15, 40.6, 3.6, 1.4, '#a57f55', { r: 0.1 });
  person(p, w0 + 5, 30.8, '#3f7ea6'); person(p, w0 + 13, 33.5, '#c0563f', true); person(p, w0 + 6, 39.8, '#d8a23a');
  label(U(m) + 27.5, 35.8, 'the workshop, 21 x 19 m', 21);
  p.text(U(m) + 27.5, 37.3, 'right under the great room', 16);
  // a mech being built, and room for the next big thing
  const b0 = U(2) + 23.4;
  p.rect(b0 - 3, 29.4, 6, 2.2, '#c99a3c', { r: 0.5 }); p.rect(b0 - 1.4, 28.2, 2.8, 4.6, '#a97f2c', { r: 0.6 }); p.circle(b0, 30.5, 0.9, '#33404a'); p.rect(b0 - 3.4, 27.2, 1.5, 3.2, '#7f8890', { r: 0.4 }); p.rect(b0 + 1.9, 27.2, 1.5, 3.2, '#7f8890', { r: 0.4 });
  label(b0, 36.4, 'room for\nsomething big', 19);
  const c0 = U(0) + 31.6;
  for (let i = 0; i < 4; i++) { p.rect(c0 - 5 + i * 2.8, 26.2, 1.7, 0.6, ['#3c6e9e', '#b5483a', '#4f7d55'][i % 3], { r: 0.25 }); p.rect(c0 - 5 + i * 2.8, 27.6, 1.7, 0.6, ['#d29a3a', '#5a5f68', '#8f5a86'][i % 3], { r: 0.25 }); }
  p.rect(c0 - 5, 40.6, 5, 1.3, '#8a6a4b', { r: 0.1 }); p.rect(c0 + 1.5, 40.6, 5, 1.3, '#8a6a4b', { r: 0.1 });
  label(c0, 34.6, 'bicycles\nand stores', 19);
  for (const k of [0, 1]) label(U(k) + 55, 34, 'cars', 19);
  label(U(m) - 12, 22.8, 'the hall road, open to everybody', 18); label(U(m) + 62, 45.4, 'the hall road, open to everybody', 18);
  label(U(m) + 27.5, 8, 'the hangar, shared with the neighbors across the street', 21); label(U(m) + 27.5, 60, 'the hangar, shared with the neighbors across the street', 21);
  for (const [k, v, t] of [[0, 8.5, '#dfe3e6'], [2, 57.5, '#cfd9de']]) { const u = k ? 112 : 38; p.out.push('<g opacity="0.95">'); p.rect(u - 7, v - 1.5, 15, 3, t, { r: 1.4, stroke: '#7a848b', sw: 0.12 }); p.rect(u - 2.5, v - 6, 4, 12, t, { r: 0.8, stroke: '#7a848b', sw: 0.12 }); p.rect(u - 7.6, v - 2.8, 1.8, 5.6, t, { r: 0.4, stroke: '#7a848b', sw: 0.12 }); p.rect(u + 5, v - 0.8, 2, 1.6, '#26323c', { r: 0.6 }); p.out.push('</g>'); }
  const clip = '<clipPath id="c"><rect x="' + X0 + '" y="' + Y0 + '" width="' + (W - X0 - 24) + '" height="' + (H - Y0 - 24) + '" rx="10"/></clipPath>';
  const q = painter(S, 0, 0, W - 24 - 20 * S - 26, H - 62);
  q.out.push('<rect x="' + f(+q.X(0) - 16) + '" y="' + f(+q.Y(0) - 34) + '" width="' + (20 * S + 32) + '" height="58" rx="8" fill="#fffdf6" opacity="0.92"/>');
  for (let i = 0; i < 4; i++) q.rect(i * 5, 0, 5, 0.45, i % 2 ? '#fff' : '#2b2a28', { stroke: '#2b2a28', sw: 0.05 });
  q.text(0, -0.75, '0', 17, { anchor: 'start' }); q.text(10, -0.75, '10', 17); q.text(20, -0.75, '20 m', 17, { anchor: 'end' });
  const words = ['Eighteen meters under the gardens.', 'Each home keeps its own pod', '(machines, stores, shelter) and its lift.', '', 'The walls between them go,', 'and the space between the pods', 'becomes one long garage:', '19 m wide, 13 m tall.', '', 'Everything is on one level:', 'the lift, the workshop, the cars.', '', 'The yellow doors are 7 m wide', 'and 9.5 m tall, enough for a mech.', '', 'It is the same for all three', 'layouts above.'];
  const left = words.map((t, i) => '<text x="24" y="' + (Y0 + 30 + i * 27) + '" font-size="18" font-weight="500" fill="#2b2a28">' + esc(t) + '</text>').join('');
  return '<svg xmlns="http://www.w3.org/2000/svg" width="' + W + '" height="' + H + '" viewBox="0 0 ' + W + ' ' + H + '" ' + FONT + '><defs>' + clip + '</defs><rect width="' + W + '" height="' + H + '" fill="#f4f1e6"/>' +
    '<text x="24" y="52" font-size="38" font-weight="700" fill="#2b2a28">Joined home, below: one long garage and workshop</text><text x="24" y="90" font-size="23" fill="#4a463f">Ten lifts come down into it. The workshop stands right under the great room, so the way down is the shortest from there.</text>' +
    '<g clip-path="url(#c)">' + p.out.join('') + '</g>' + q.out.join('') + left + '</svg>';
}

// ------------------------------------------------------------------ the two bedrooms, close by
function bedrooms() {
  const s = 104, top = 250, sheets = [];
  const say = (x, y, t, px = 19, o = {}) => sheets.push(`<text x="${f(x)}" y="${f(y)}" font-size="${px}" font-weight="${o.bold ? 700 : 500}" text-anchor="${o.anchor || 'middle'}" fill="${o.fill || '#2b2a28'}">${esc(t)}</text>`);
  const room = (x, beds, title, area, who) => {
    const w = WIDE(beds), p = painter(s, 0, 0, x, top);
    p.rect(-0.6, -0.8, w + 1.2, 0.8, C.court); p.rect(-0.6, 6.5, w + 1.2, 1.5, C.hall);
    suite(p, 0, 0, true, who, beds);
    // lamps beside each head, the door to the garden, the hoist's rail, a wheelchair's turning circle
    const heads = beds === 1 ? [2.25] : beds === 2 ? [w / 2 - 0.42, w / 2 + 0.42] : [1.6 + 0.45, w - 1.6 - 0.45];
    const lamps = beds === 1 ? [1.42] : beds === 2 ? [w / 2 - 1.2, w / 2 + 1.2] : [w / 2];
    for (const u of lamps) { p.rect(u - 0.2, 2.62, 0.4, 0.4, '#a57f55', { r: 0.05 }); p.circle(u, 2.82, 0.12, '#ffd77a', { stroke: '#b98f3a', sw: 0.02 }); }
    const rail = [[heads[0], 1.2], [heads[heads.length - 1], 1.2], [heads[heads.length - 1], 3.45], [1.3, 3.45], [1.3, 5.9]];
    p.line(beds === 1 ? [[heads[0], 1.2], [heads[0], 3.45], [1.3, 3.45], [1.3, 5.9]] : [[heads[0], 3.45], ...rail], C.plum, 0.05, { dash: [0.18, 0.1] });
    const beside = beds === 1 ? 0.88 : beds === 2 ? 1.12 : 0.86;
    for (const u of [beside, w - beside]) p.circle(u, 1.95, 0.75, 'none', { stroke: '#3f7ea6', sw: 0.035 });
    p.circle(w - 1.05, 4.75, 0.75, 'none', { stroke: '#3f7ea6', sw: 0.035 });
    person(p, w - 1.05, 4.75, '#3f7ea6', true);
    // measures
    const measure = (u0, u1, v, t) => { p.line([[u0, v], [u1, v]], '#2b2a28', 0.02); for (const u of [u0, u1]) p.line([[u, v - 0.08], [u, v + 0.08]], '#2b2a28', 0.02); p.text((u0 + u1) / 2, v - 0.16, t, 17, { bold: true, halo: '#fff7e2' }); };
    if (beds === 1) { measure(0.11, 1.65, 2.95, '1.5 m'); measure(2.85, w - 0.11, 2.95, '1.5 m'); }
    if (beds === 2) { measure(0.11, (w - 1.73) / 2, 3.25, '2 m'); measure((w + 1.73) / 2, w - 0.11, 3.25, '2 m'); }
    if (beds === 3) { measure(0.11, 1.6, 2.95, '1.5 m'); measure(2.5, w - 2.5, 1.0, '1 m'); measure(w - 1.6, w - 0.11, 2.95, '1.5 m'); }
    p.text(1.95, 4.45, 'bath', 19, { bold: true }); p.text(w / 2, -0.45, 'its own door to the garden', 18); p.text(w / 2, 7.2, 'the hall to the kitchen', 18);
    sheets.push(p.out.join(''));
    say(x + w * s / 2, top - 122, title, 25, { bold: true }); say(x + w * s / 2, top - 96, area, 18, { fill: '#4a463f' });
  };
  room(211, 1, 'For one', '4.5 x 6.5 m', 1);
  room(890, 2, 'For two, a wide bed', '6 x 6.5 m', [1, 2]);
  room(1725, 3, 'For two, two single beds', '6 x 6.5 m', [1, 2]);
  const lines = [
    ['#3f7ea6', 'A wheelchair turns inside a circle of 1.5 m: beside the door, and on both sides of the bed, in every room.'],
    [C.plum, 'The rail of a hoist, from over the bed into the bath. In a room for two it runs over both sides.'],
    ['#a57f55', 'In a room for two each has a wardrobe and a lamp of their own, so one can read while the other sleeps.'],
    [C.neu, 'Eighteen meters beside a court are four rooms for one, three for two, or two for two and one for one.'],
  ];
  lines.forEach(([c, t], i) => { sheets.push(`<circle cx="227" cy="${1137 + i * 44}" r="10" fill="${c}" stroke="#4a4038" stroke-width="1.5"/>`); say(253, 1144 + i * 44, t, 23, { anchor: 'start' }); });
  say(211, 1356, 'Each of the two keeps a home of their own as well. Whoever moves out again wakes there, and their things go with them.', 23, { anchor: 'start', bold: true });
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" ${FONT}><rect width="${W}" height="${H}" fill="#f4f1e6"/><text x="24" y="52" font-size="38" font-weight="700" fill="#2b2a28">Joined home: a bedroom for one and a bedroom for two</text>` + sheets.join('') + '</svg>';
}

const only = process.argv[2];
const wanted = (file) => require.main === module && (!only || file.startsWith(only));
if (wanted('4-below')) save('4-below', below());
if (wanted('6-two-bedrooms')) save('6-two-bedrooms', bedrooms());
for (const L of [...LAYOUTS, FOR_TWO].filter((l) => wanted(l.file))) { const r = sheet(L); save(L.file, r.svg); console.log(L.file, r.beds.map((b) => `${b.n}:${Math.round(b.d)}`).join(' '), 'mean', r.mean.toFixed(0), 'taken from the two middle gardens', r.lost.map((x) => x.toFixed(0)).join(' and '), 'm2'); }
module.exports = { below, bedrooms, sheet, LAYOUTS, FOR_TWO, painter, plot, U, C, W, H, FONT, save, num, person, esc, f };
