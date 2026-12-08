// Random two-device schedules against v9 as written and the candidate fixes. Delivery critic, 2026-12-08.
// Each run: J0, then 1-5 membership events on random days 60-220 (a loss; a void of an earlier loss or void, which
// need not have seen it; occasionally a switch off then on by a random device). Devices: reconnect daily, one held
// connection, or sporadic opening; any session may close right after Reconciling or mid catch-up.
import { run } from './v9-delivery-door.mjs';
let seed = (+(process.argv[2] || 7)) >>> 0;
const rnd = () => { seed = (seed + 0x6D2B79F5) >>> 0; let x = seed; x = Math.imul(x ^ (x >>> 15), x | 1); x ^= x + Math.imul(x ^ (x >>> 7), x | 61); return ((x ^ (x >>> 14)) >>> 0) / 4294967296; };
const ri = (a, b) => a + Math.floor(rnd() * (b - a + 1));
const pols = ['v9', 'v9daily', 'A_offered', 'B_catch', 'C_drop'];
const agg = Object.fromEntries(pols.map((p) => [p, { open: 0, shut: 0, maxOpenExcess: 0, maxShutExcess: 0, runsOpenExcess: 0, runsShutExcess: 0, writes: 0, unaware: 0 }]));
const N = +(process.argv[3] || 3000);
const parseDays = (s) => s === 'none' ? 0 : +s.split(' ')[0];
for (let i = 0; i < N; i++) {
  const events = [{ id: 'J0', d: 0, kind: 'join' }]; const n = ri(1, 5); let day = ri(60, 120);
  for (let k = 0; k < n; k++) { day += ri(1, 25); const prior = events.filter((e) => e.kind !== 'join');
    if (!prior.length || rnd() < 0.5) events.push({ id: 'L' + k, d: day, kind: 'loss', past: ['J0'] });
    else events.push({ id: 'V' + k, d: day, kind: 'void', voids: [prior[ri(0, prior.length - 1)].id] }); }
  const mkSession = () => { const kind = ri(0, 2), p = 0.15 + rnd() * 0.7, darkP = rnd() * 0.5, cache = new Map();
    return (d) => { if (kind === 1) return d <= 400 ? { start: 1, end: 400 } : null;
      if (!cache.has(d)) { const open = kind === 0 ? true : rnd() < p; let s = null;
        if (open) { s = { start: d, end: d }; const r = rnd(); if (r < darkP / 2) s.dark = 'afterReconcile'; else if (r < darkP) s.stopAfter = events[ri(1, events.length - 1)].id; }
        cache.set(d, s); } return cache.get(d); }; };
  const actions = []; if (rnd() < 0.3) { const a = ri(60, 200); actions.push({ d: a, act: 'off', by: rnd() < 0.5 ? 'phone' : 'laptop' }, { d: a + ri(1, 40), act: 'on', by: rnd() < 0.5 ? 'phone' : 'laptop' }); }
  const sess = { phone: mkSession(), laptop: mkSession() };
  // freeze the random session draws so every policy sees the same schedule
  for (const k of Object.keys(sess)) { const f = sess[k], memo = []; for (let d = 1; d <= 420; d++) memo[d] = f(d); sess[k] = (d) => memo[d]; }
  const res = {};
  for (const p of pols) { const acts = actions.map((a) => ({ ...a }));
    res[p] = run({ events, actions: acts, mSends: () => true, days: 420,
      devices: { phone: { session: sess.phone, gets: () => true }, laptop: { session: sess.laptop, gets: () => true } } }, p); }
  if (process.env.DBG && parseDays(res.A_offered.open) > parseDays(res.B_catch.open) + 20 && !globalThis.shown) { globalThis.shown = 1; console.log(JSON.stringify({events, actions, A: res.A_offered, B: res.B_catch})); const desc = (k) => { const out = []; for (let d = 55; d <= 260; d++) { const s = sess[k](d); if (s) out.push(d + (s.dark ? 'R' : s.stopAfter ? 'S' + s.stopAfter : '') + (s.start === 1 && s.end === 400 ? 'H' : '')); } return out.slice(0, 80).join(','); }; console.log('phone', desc('phone')); console.log('laptop', desc('laptop')); }
  const minOpen = Math.min(...pols.map((p) => parseDays(res[p].open))), minShut = Math.min(...pols.map((p) => parseDays(res[p].shut)));
  for (const p of pols) { const o = parseDays(res[p].open), s = parseDays(res[p].shut), A = agg[p];
    A.open += o; A.shut += s; A.writes += res[p].writes; A.unaware += res[p].unawareProcessed;
    if (o > minOpen) { A.runsOpenExcess++; A.maxOpenExcess = Math.max(A.maxOpenExcess, o - minOpen); }
    if (s > minShut) { A.runsShutExcess++; A.maxShutExcess = Math.max(A.maxShutExcess, s - minShut); } }
}
console.log(`${N} random schedules (seed ${process.argv[2] || 7}); "excess" = days beyond the best policy on the same schedule`);
for (const p of pols) { const A = agg[p];
  console.log(`  ${p.padEnd(10)} removed M accepted: total ${String(A.open).padStart(6)} d, runs with excess ${String(A.runsOpenExcess).padStart(4)}, max excess ${String(A.maxOpenExcess).padStart(3)} d | current M refused: total ${String(A.shut).padStart(6)} d, runs with excess ${String(A.runsShutExcess).padStart(4)}, max excess ${String(A.maxShutExcess).padStart(3)} d | row writes ${A.writes} | removed-M notes read by an unaware device ${A.unaware}`); }
