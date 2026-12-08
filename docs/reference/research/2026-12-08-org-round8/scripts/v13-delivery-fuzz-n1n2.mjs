// v13 check: v12-delivery-fuzz-n1n2.mjs run on v13-delivery-door.mjs (policies v13 and v13lazy added).
// v12 check: v11-delivery-fuzz-n1n2 on the v12 model. Focused fuzz. Delivery critic, 2026-12-08.
// N1 and N2 as in v10-delivery-fuzz-n1n2. N1x2: N1, then the same laptop (still dark, still not holding L) turns the
// switch off and on again in one short session c2 = c + 1..30, and next opens on a random later day (or never).
// M sends each day with probability p before the reopening, and every day after it.
import { run, daily, held, once, any } from './v13-delivery-door.mjs';
let seed = 99 >>> 0;
const rnd = () => { seed = (seed + 0x6D2B79F5) >>> 0; let x = seed; x = Math.imul(x ^ (x >>> 15), x | 1); x ^= x + Math.imul(x ^ (x >>> 7), x | 61); return ((x ^ (x >>> 14)) >>> 0) / 4294967296; };
const ri = (a, b) => a + Math.floor(rnd() * (b - a + 1));
const all = () => true, J0 = { id: 'J0', d: 0, kind: 'join' };
const pols = (process.argv[2] || 'v10fix,v11,v11stack,v11rearm7').split(',');
for (const fam of ['N1', 'N2', 'N1x2']) for (const p of [0, 0.1, 0.5, 1]) {
  const tally = Object.fromEntries(pols.map((q) => [q, { bad: 0, max: 0, writes: 0 }]));
  for (let i = 0; i < 500; i++) {
    const sendDays = new Set(); for (let d = 1; d <= 420; d++) if (rnd() < p) sendDays.add(d);
    const phoneSession = rnd() < 0.5 ? daily(1, 420) : held(1, 420);
    let cfg;
    if (fam === 'N1' || fam === 'N1x2') { const a = ri(40, 120), b = a + ri(1, 20), c = b + ri(1, 30), c2 = c + ri(1, 30), back = rnd() < 0.3 ? 9999 : ri(c2 + 1, 400);
      const acts = [{ id: 'o1', d: b, act: 'off', by: 'phone' }, { id: 'n1', d: c, act: 'on', by: 'laptop', prev: 'o1' }];
      if (fam === 'N1x2') acts.push({ id: 'o2', d: c2, act: 'off', by: 'laptop', prev: 'n1' }, { id: 'n2', d: c2, act: 'on', by: 'laptop', prev: 'o2' });
      cfg = { mSends: (d) => sendDays.has(d) || d >= c, events: [J0, { id: 'L', d: a, kind: 'loss', past: ['J0'] }], actions: acts,
        devices: { phone: { session: phoneSession, gets: all }, laptop: { session: fam === 'N1' ? any(daily(1, a - 1), once(c, { dark: 'afterReconcile' })) : any(daily(1, a - 1), once(c, { dark: 'afterReconcile' }), once(c2, { dark: 'afterReconcile' }), daily(back, 420)), gets: all } } };
    } else { const a = ri(60, 120), g1 = ri(1, 5), g2 = ri(1, 5), r = a + g1 + g2 + ri(8, 30);
      cfg = { mSends: (d) => sendDays.has(d) || d >= r, events: [J0, { id: 'L1', d: a, kind: 'loss', past: ['J0'] }, { id: 'L2', d: a + g1, kind: 'loss', past: ['J0'] }, { id: 'V1', d: a + g1 + g2, kind: 'void', voids: ['L1'] }],
        devices: { phone: { session: phoneSession, gets: all }, laptop: { session: any(daily(1, a), once(r, { stopAfter: 'V1' })), catchOrder: ['J0', 'L1', 'V1', 'L2'], gets: all } } }; }
    for (const pol of pols) { const res = run({ ...cfg, actions: (cfg.actions || []).map((x) => ({ ...x })) }, pol);
      tally[pol].writes += res.writes; if (res.openDays > 2) { tally[pol].bad++; tally[pol].max = Math.max(tally[pol].max, res.openDays); } } }
  console.log(`${fam.padEnd(4)} p=${String(p).padEnd(3)}: ` + pols.map((q) => `${q} ${tally[q].bad}/500 open >2 d (longest ${tally[q].max})`).join('; '));
}
