// v14-volume-boundary.mjs: open votes across a turn, against a twin of the same history with no volumes (design v14,
// 5.10 V9 and V10, laws LV6 and LV7). Deterministic (seeded PRNG). Run from the round-eight folder:
//   node scripts/v14-volume-boundary.mjs
//
// Part 1, with a book. Pages every 60 minutes; a page is the witness of time, so a vote counts if first recorded on
// a page dated no later than closes_at (B3), and a voter's later recorded vote replaces the earlier. The volume
// turns at a page time T during the question; the turn records nothing. A vote that reached the clerk by T is in
// the summary (votes so far). A vote signed before its voter heard of the turn and arriving after T is inert; the
// voter's app signs it again in the new volume as soon as it hears of the turn (online: 1 to 4 minutes after T;
// offline: when it next opens), and the clerk's next page records the new one. 15% of votes are followed by the
// voter going offline for 1 to 24 hours. Reds: (r1) the summary without votes so far; (r2) no redo.
// Part 2, without a book: the turn freezes the old volume. A vote signed later from an old copy, dated before the
// deadline (5.4 (vii)), changes a counted result if a later close counts it: in the twin, at any later time; with
// volumes, only while that copy is of the current volume. Red (r3): old-volume entries arriving after the turn
// count as in the twin.
function splitmix32(seed) { let s = seed >>> 0; return () => { s = (s + 0x9e3779b9) >>> 0; let z = s; z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0; z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0; return ((z ^ (z >>> 16)) >>> 0) / 4294967296; }; }
const firsts = [1, 2, 3].map((s) => splitmix32(s)().toFixed(6));
console.log('PRNG check (first draw of seeds 1, 2, 3, must differ):', firsts.join(' '), new Set(firsts).size === 3 ? 'ok' : 'SAME');

const GAP = 60;
const pageAtOrAfter = (t) => Math.ceil(t / GAP) * GAP;
function book(seed, variant) {
  const rnd = splitmix32(seed);
  const N = 30, closesAt = GAP * (6 + Math.floor(rnd() * 42)) + Math.floor(rnd() * GAP); // 6 to 48 hours
  const T = GAP * (1 + Math.floor(rnd() * Math.floor(closesAt / GAP))); // the turn, at a page time before the deadline
  const prop = 1 + Math.floor(rnd() * 4); // minutes for an online app to hear of the turn
  let diff = 0, inert = 0, redone = 0, offlineLate = 0, resultSame = true;
  const tw = [0, 0, 0], vo = [0, 0, 0];
  for (let v = 0; v < N; v++) {
    // this voter's votes, in signing order; going offline after a vote pushes the next one past the gap
    const votes = []; let t = 0;
    for (let i = 0, k = rnd() < 0.3 ? 2 : 1; i < k; i++) {
      const s = Math.max(t, Math.floor(rnd() * (closesAt + 120))), d = Math.floor(rnd() * 4), off = rnd() < 0.15 ? 60 + Math.floor(rnd() * 23 * 60) : 0;
      votes.push({ s, arrive: s + d, back: s + d + off, choice: Math.floor(rnd() * 3) }); t = s + d + off + 1;
    }
    votes.sort((x, y) => x.s - y.s);
    // when this voter's app hears of the turn: at T + prop, or when it comes back if it is offline then
    let heard = T + prop; for (const x of votes) if (x.back > x.arrive && x.arrive < heard && heard < x.back) heard = x.back;
    // the twin: each vote first recorded on the page at or after it arrives; the latest on-time one counts
    let twinVote; for (const x of votes) if (pageAtOrAfter(x.arrive) <= closesAt) twinVote = x;
    // with the volume
    const eff = [];
    const pre = votes.filter((x) => x.s < heard), post = votes.filter((x) => x.s >= heard);
    for (const x of pre) if (x.arrive <= T && variant !== 'r1') eff.push({ s: x.s, page: pageAtOrAfter(x.arrive), choice: x.choice });
    const last = pre[pre.length - 1];
    let redoMissed = false;
    const redoDelay = Math.floor(rnd() * 3); // drawn for every voter, so every variant sees the same history
    if (last && last.arrive > T) {
      inert++;
      if (variant !== 'r2') {
        redone++; const page = Math.max(pageAtOrAfter(heard + redoDelay), T + GAP);
        eff.push({ s: heard - 0.5, page, choice: last.choice });
        if (page > closesAt && pageAtOrAfter(last.arrive) <= closesAt) redoMissed = true;
      }
    }
    for (const x of post) eff.push({ s: x.s, page: Math.max(pageAtOrAfter(x.arrive), T + GAP), choice: x.choice });
    eff.sort((x, y) => x.s - y.s);
    let volVote; for (const x of eff) if (x.page <= closesAt) volVote = x;
    const tc = twinVote ? twinVote.choice : -1, vc = volVote ? volVote.choice : -1;
    if (tc >= 0) tw[tc]++; if (vc >= 0) vo[vc]++;
    if (tc !== vc) { diff++; if (redoMissed && heard > T + prop) offlineLate++; }
  }
  resultSame = tw.join() === vo.join();
  return { diff, inert, redone, lost: offlineLate, resultSame };
}
const RUNS = 3000;
for (const variant of ['design', 'r1', 'r2']) {
  let diffRuns = 0, diffVoters = 0, inert = 0, redone = 0, lost = 0, resultDiff = 0;
  for (let s = 1; s <= RUNS; s++) { const o = book(s * 7907, variant); if (o.diff) diffRuns++; diffVoters += o.diff; inert += o.inert; redone += o.redone; lost += o.lost; if (!o.resultSame) resultDiff++; }
  const label = { design: 'v14 as designed', r1: 'red r1, summary without votes so far', r2: 'red r2, no redo' }[variant];
  console.log(`\nPart 1 (book), ${label}: ${RUNS} questions of 30 voters`);
  console.log(`  boundary votes (signed before hearing of the turn, arriving after it): ${inert}; signed again: ${redone}`);
  console.log(`  a voter's counted vote differs from the twin in ${diffRuns} questions (${diffVoters} voters); the tally differs in ${resultDiff}`);
  if (variant === 'design') console.log(`  every difference is a boundary vote whose voter went offline before hearing of the turn and came back after the deadline's last page: ${lost} of ${diffVoters}`);
}

// ---- Part 2: without a book, the freeze ----
function nobook(seed, variant) {
  const rnd = splitmix32(seed);
  const T = 100 + Math.floor(rnd() * 400), horizon = T + 1000; // the turn, then later time
  let twinChanged = 0, volChanged = 0;
  for (let i = 0; i < 20; i++) { // late votes from old copies, each dated before its question's deadline, signed at time s
    const s = Math.floor(rnd() * horizon), copyTime = Math.floor(rnd() * s), closedLater = rnd() < 0.5; // a later close counts it in the twin
    if (!closedLater) continue;
    twinChanged++;
    const copyIsCurrentVolume = s < T || copyTime >= T; // signed before the turn, or from a copy that already holds the turn
    if (copyIsCurrentVolume || variant === 'r3') volChanged++;
  }
  return { twinChanged, volChanged };
}
let tw = 0, vo = 0, voR = 0;
for (let s = 1; s <= RUNS; s++) { const a = nobook(s * 6151, 'design'), b = nobook(s * 6151, 'r3'); tw += a.twinChanged; vo += a.volChanged; voR += b.volChanged; }
console.log(`\nPart 2 (no book): ${RUNS} histories, late votes from old copies that a later close counts`);
console.log(`  change a counted result in the twin: ${tw}; with volumes: ${vo} (the rest were signed from a copy of a volume already turned, and count nowhere)`);
console.log(`  red r3, old-volume entries arriving after the turn count: ${voR} (the twin's ${tw})`);
