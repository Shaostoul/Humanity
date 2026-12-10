// orgrules15-two-turns-order.mjs: "two valid turns make every phone wait and ask" (v15's checklist item 2; Q9's
// checked line "two honest turns at once: every phone waits and asks under A"). V11 as written abstains only on a
// phone that "carried on from neither", and P1 rule 9 makes a phone that follows a turn re-sign its open votes "at
// once", which is carrying on. v15-nobook-early-turn case 5 hands BOTH turns to all six phones at the same instant,
// so it cannot see a phone that heard one turn first. Here each phone hears each turn in its sender's fan-out order
// (X3: own changes to every member, T8's 1 DM a second after a burst of 8) or, if closed, on its next opening.
// Monte Carlo, seeded.
function rng(seed) { let s = seed >>> 0; return () => { s = (s + 0x6d2b79f5) >>> 0; let t = s; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }
const N = 64, RUNS = 2000;
function sendTime(i) { return i < 8 ? 0 : i - 8; } // seconds after signing, the i-th recipient in rotation
for (const [gap, openShare, voteShare] of [[0, 0.3, 0.5], [60, 0.3, 0.5], [600, 0.3, 0.5], [0, 0.1, 0.2], [3600, 0.5, 0.8]]) {
  const r = rng(gap * 7 + Math.round(openShare * 100) + Math.round(voteShare * 1000)); let inO = 0, inA = 0, abst = 0;
  for (let run = 0; run < RUNS; run++) {
    const orderO = [...Array(N).keys()].sort(() => r() - 0.5), orderA = [...Array(N).keys()].sort(() => r() - 0.5);
    for (let p = 0; p < N; p++) {
      const open = r() < openShare; const nextOpen = open ? 0 : r() * 86400; // a closed app hears both on its next opening
      const tO = Math.max(sendTime(orderO.indexOf(p)), nextOpen), tA = Math.max(gap + sendTime(orderA.indexOf(p)), nextOpen);
      const hasVote = r() < voteShare; const act = hasVote ? 0 : (open ? r() * 3 * 86400 : nextOpen + r() * 3 * 86400); // carry on at once (rule 9) or at its next act
      const first = Math.min(tO, tA), second = Math.max(tO, tA);
      const carriesAt = first + (hasVote ? 0 : Math.max(0, act - first));
      if (tO === tA || carriesAt >= second) abst++; else if (tO < tA) inO++; else inA++;
    }
  }
  const tot = N * RUNS;
  console.log(`second turn ${String(gap).padStart(4)} s after the first; ${Math.round(openShare * 100)}% of apps open; ${Math.round(voteShare * 100)}% with an open vote to re-sign: carried on in the owner's volume ${(100 * inO / tot).toFixed(1)}%, in the organiser's ${(100 * inA / tot).toFixed(1)}%, abstaining and asked ${(100 * abst / tot).toFixed(1)}%`);
}
