// v6 D4 + X2: a newcomer joining a 10,000-entry group of 63 other members, K of them online, the inviter
// streaming oldest first (1 note a second, 7 entries a note) and going offline LEAVE_S seconds after the
// first member answers (section 6: "Inviter offline after the first answers").
// v6 rules modelled: the newcomer mints only for a member once that member's joining is in its stored
// (oldest-first) prefix; the pass goes through a forwarder (the inviter, else a member connected both ways),
// FWD_S seconds; an online member answers directly, FWD_S seconds; X2: one ask at a time to connected
// members in the order their passes arrived, 64 entries an answer, 512 per answerer per 10 minutes, each
// answer costing 1 s + T8 beyond the burst + 4 x FOLD_S. JOIN=wave: every member joined in the first 200
// entries (a group founded whole); JOIN=grown: joinings spread evenly through the history.
// D3=literal: v6 D3 as worded ("on a device not yet a member there, from its inviter or its forwarder"),
// so members' direct passes and answers to the joining device are dropped.
const E = 10000, M = 63, PER = 64, CAP = 512, WIN = 600, NOTE = 7;
const FOLD_S = Number(process.env.FOLD_S || 1), FWD_S = Number(process.env.FWD_S || 6), LEAVE_S = Number(process.env.LEAVE_S || 0);
const ansTime = (n) => 1 + Math.max(0, Math.ceil(n / NOTE) - 8) + 4 * FOLD_S;
function run(K, join, d3literal, seedIn) {
  let seed = seedIn; const rnd = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
  const pos = Array.from({ length: M }, () => (join === 'wave' ? Math.floor(rnd() * 200) : Math.floor(rnd() * E)));
  const online = new Set(); while (online.size < K) online.add(Math.floor(rnd() * M));
  let have = 0, t = 0, inviterUntil = Infinity;
  if (d3literal) { // the inviter leaves when it would have under v6 read as 5.7 says; no member answer ever arrives
    const first = Math.min(...[...online].map((i) => Math.ceil((pos[i] + 1) / NOTE) + FWD_S)); inviterUntil = first + LEAVE_S; }
  const minted = new Set(), connectAt = new Map(), order = [], st = new Map();
  const prove = () => { for (let i = 0; i < M; i++) if (!minted.has(i) && pos[i] < have) { minted.add(i); if (online.has(i) && !d3literal) connectAt.set(i, t + FWD_S); } };
  const settle = () => { for (const [i, at] of connectAt) if (at <= t && !order.includes(i)) { order.push(i); st.set(i, { at: -1e9, n: 0 }); if (inviterUntil === Infinity) inviterUntil = at + LEAVE_S; } };
  // Inviter streaming
  while (have < E && t < inviterUntil) { t += 1; have = Math.min(E, have + NOTE); prove(); settle(); }
  // After the inviter: X2 gathering from connected members
  let i = 0;
  while (have < E && t < 7 * 24 * 3600) {
    settle();
    if (order.length === 0) { const nxt = Math.min(...[...connectAt.values()].filter((a) => a > t)); if (!isFinite(nxt)) return { t: Infinity, have }; t = nxt; continue; }
    const j = order[i % order.length]; i++;
    const s = st.get(j); if (t - s.at >= WIN) { s.at = t; s.n = 0; }
    const room = CAP - s.n;
    if (room <= 0) { if (order.every((x) => CAP - st.get(x).n <= 0 && t - st.get(x).at < WIN)) { const pending = [...connectAt.values()].filter((a) => a > t); t = Math.min(...order.map((x) => st.get(x).at + WIN), ...pending); } continue; }
    const n = Math.min(PER, room, E - have); s.n += n; have += n; t += ansTime(n); prove();
  }
  return { t, have };
}
const fmt = (r) => (r.have < E ? `STALLED at ${r.have} entries` : r.t >= 3600 ? `${(r.t / 3600).toFixed(1)} h` : `${Math.round(r.t / 60)} min`);
console.log(`LEAVE_S=${LEAVE_S} after the first answer, FWD_S=${FWD_S}, FOLD_S=${FOLD_S}; median of 101 seeds (worst in brackets)`);
for (const join of ['wave', 'grown']) for (const K of [1, 6, 20]) {
  const rs = Array.from({ length: 101 }, (_, s) => run(K, join, false, 1000 + s)).sort((a, b) => (a.have - b.have) || (b.t - a.t)).reverse();
  const lit = run(K, join, true, 1000);
  const med = rs[50], worst = rs[100];
  console.log(`  JOIN=${join.padEnd(5)} K=${String(K).padStart(2)} online: ${fmt(med).padStart(9)} (worst ${fmt(worst)}) | D3 literal: ${fmt(lit)}`);
}
console.log('v6 section 6 / Q4: about 31 minutes with six online, 3.2 hours with one (G\v5-x2-offline rule A, every online member connected from the start).');
