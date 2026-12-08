// v13 check: v12-delivery-fuzz.mjs run on v13-delivery-door.mjs (policies v13 and v13lazy added).
// v12 check: v11-delivery-fuzz on the v12 model. Random two-device schedules. Delivery critic, 2026-12-08.
// As v10-delivery-fuzz (J0, 1-5 events: losses and voids of earlier losses or voids, to any depth; daily, held or
// sporadic devices; sessions closing after Reconciling or mid catch-up), plus: argv[4] = 'twice' adds, in the runs
// that toggle a switch, a second off/on cycle by random devices (v10's fuzz had one cycle only, so it could not see
// a second reopening).
import { run } from './v13-delivery-door.mjs';
let seed = (+(process.argv[2] || 7)) >>> 0;
const rnd = () => { seed = (seed + 0x6D2B79F5) >>> 0; let x = seed; x = Math.imul(x ^ (x >>> 15), x | 1); x ^= x + Math.imul(x ^ (x >>> 7), x | 61); return ((x ^ (x >>> 14)) >>> 0) / 4294967296; };
const ri = (a, b) => a + Math.floor(rnd() * (b - a + 1));
const pols = (process.argv[5] || 'v9,v10fix,v11,v11stack,v11rearm7').split(',');
const twice = process.argv[4] === 'twice';
const agg = Object.fromEntries(pols.map((p) => [p, { open: 0, shut: 0, maxOpenExcess: 0, maxShutExcess: 0, runsOpenExcess: 0, runsShutExcess: 0, writes: 0, deletes: 0, reads: 0, unaware: 0, worst: '' }]));
const N = +(process.argv[3] || 3000);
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
  const dev = () => (rnd() < 0.5 ? 'phone' : 'laptop');
  const actions = []; if (rnd() < 0.3) { const a = ri(60, 200), b = a + ri(1, 40); actions.push({ id: 'o1', d: a, act: 'off', by: dev() }, { id: 'n1', d: b, act: 'on', by: dev(), prev: 'o1' });
    if (twice) { const c = b + ri(0, 30), e = c + ri(0, 10); actions.push({ id: 'o2', d: c, act: 'off', by: dev(), prev: 'n1' }, { id: 'n2', d: e, act: 'on', by: dev(), prev: 'o2' }); } }
  const sess = { phone: mkSession(), laptop: mkSession() };
  for (const k of Object.keys(sess)) { const f = sess[k], memo = []; for (let d = 1; d <= 420; d++) memo[d] = f(d); sess[k] = (d) => memo[d]; }
  const res = {};
  for (const p of pols) res[p] = run({ events, actions: actions.map((a) => ({ ...a })), mSends: () => true, days: 420,
      devices: { phone: { session: sess.phone, gets: () => true }, laptop: { session: sess.laptop, gets: () => true } } }, p);
  const minOpen = Math.min(...pols.map((p) => res[p].openDays)), minShut = Math.min(...pols.map((p) => res[p].shutDays));
  for (const p of pols) { const o = res[p].openDays, s = res[p].shutDays, A = agg[p];
    A.open += o; A.shut += s; A.writes += res[p].writes; A.deletes += res[p].deletes; A.reads += res[p].reads; A.unaware += res[p].unawareProcessed;
    if (o > minOpen) { A.runsOpenExcess++; if (o - minOpen > A.maxOpenExcess) { A.maxOpenExcess = o - minOpen; A.worst = `run ${i}: ${JSON.stringify(events.map((e) => e.id + '@' + e.d + (e.voids ? '>' + e.voids : '')))} ${JSON.stringify(actions)}`; } }
    if (s > minShut) { A.runsShutExcess++; A.maxShutExcess = Math.max(A.maxShutExcess, s - minShut); } }
}
console.log(`${N} random schedules (seed ${process.argv[2] || 7}${twice ? ', second switch cycle' : ''}); "excess" = days beyond the best policy on the same schedule`);
for (const p of pols) { const A = agg[p];
  console.log(`  ${p.padEnd(10)} removed M accepted: total ${String(A.open).padStart(6)} d, runs with excess ${String(A.runsOpenExcess).padStart(4)}, max excess ${String(A.maxOpenExcess).padStart(3)} d | current M refused: total ${String(A.shut).padStart(5)} d, runs with excess ${String(A.runsShutExcess).padStart(3)}, max ${String(A.maxShutExcess).padStart(3)} d | writes ${A.writes} deletes ${A.deletes} reads ${A.reads} | unaware read ${A.unaware}`);
  if (A.worst && process.argv[6] === 'worst') console.log(`      worst: ${A.worst}`); }
