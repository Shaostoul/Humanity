// Focused fuzz of the reopened-door families under v10 as written vs v10fix. Delivery critic, 2026-12-08.
// N1 family: loss L on day a; the knowing phone (daily or held) stores it; the phone switches the org off on day b;
// the laptop, away from a-1, opens on day c, turns it back on and closes before catching up.
// N2 family: L1, L2 concurrent, V1 voids L1; the laptop holds L1 only, returns and deletes before storing L2.
// M sends on each day with probability p (p = 0 means nothing before the reopening is ever dropped).
import { run, daily, held, once, any } from './v10-delivery-door.mjs';
let seed = 99 >>> 0;
const rnd = () => { seed = (seed + 0x6D2B79F5) >>> 0; let x = seed; x = Math.imul(x ^ (x >>> 15), x | 1); x ^= x + Math.imul(x ^ (x >>> 7), x | 61); return ((x ^ (x >>> 14)) >>> 0) / 4294967296; };
const ri = (a, b) => a + Math.floor(rnd() * (b - a + 1));
const all = () => true, J0 = { id: 'J0', d: 0, kind: 'join' };
const days = (s) => s === 'none' ? 0 : +s.split(' ')[0];
for (const fam of ['N1', 'N2']) for (const p of [0, 0.1, 0.5, 1]) {
  const tally = { v10: { bad: 0, max: 0 }, v10fix: { bad: 0, max: 0 } };
  for (let i = 0; i < 500; i++) {
    const sendDays = new Set(); for (let d = 1; d <= 420; d++) if (rnd() < p) sendDays.add(d);
    const mSends = (d) => sendDays.has(d) || (d >= 300);  // after the reopening M always sends (so the harm shows)
    const phoneSession = rnd() < 0.5 ? daily(1, 420) : held(1, 420);
    let cfg;
    if (fam === 'N1') { const a = ri(40, 120), b = a + ri(1, 20), c = b + ri(1, 30);
      cfg = { mSends: (d) => sendDays.has(d) || d >= c, events: [J0, { id: 'L', d: a, kind: 'loss', past: ['J0'] }],
        actions: [{ d: b, act: 'off', by: 'phone' }, { d: c, act: 'on', by: 'laptop' }],
        devices: { phone: { session: phoneSession, gets: all }, laptop: { session: any(daily(1, a - 1), once(c, { dark: 'afterReconcile' })), gets: all } } };
    } else { const a = ri(60, 120), g1 = ri(1, 5), g2 = ri(1, 5), r = a + g1 + g2 + ri(8, 30);
      cfg = { mSends: (d) => sendDays.has(d) || d >= r, events: [J0, { id: 'L1', d: a, kind: 'loss', past: ['J0'] }, { id: 'L2', d: a + g1, kind: 'loss', past: ['J0'] }, { id: 'V1', d: a + g1 + g2, kind: 'void', voids: ['L1'] }],
        devices: { phone: { session: phoneSession, gets: all }, laptop: { session: any(daily(1, a), once(r, { stopAfter: 'V1' })), catchOrder: ['J0', 'L1', 'V1', 'L2'], gets: all } } };
    }
    for (const pol of ['v10', 'v10fix']) { const res = run(JSON.parse(JSON.stringify({})) && { ...cfg, actions: (cfg.actions || []).map((x) => ({ ...x })) }, pol);
      const o = days(res.open); const baseline = fam === 'N1' ? 0 : 0; if (o > 2) { tally[pol].bad++; tally[pol].max = Math.max(tally[pol].max, o); } } }
  console.log(`${fam}, M sends with p=${p} before the reopening: v10 as written ${tally.v10.bad}/500 runs open more than 2 days (longest ${tally.v10.max}); v10fix ${tally.v10fix.bad}/500 (longest ${tally.v10fix.max})`);
}
