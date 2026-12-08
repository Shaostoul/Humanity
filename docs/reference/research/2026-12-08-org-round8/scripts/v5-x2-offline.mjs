// Inviter offline after the introduction: how long a newcomer takes to gather a 10,000-entry log from
// k online members out of 63, under the answerer limits v5 X2 states (ANSWER_MAX 64 entries an answer;
// round seven's ANSWER_PER_PERSON_MAX 512 objects to one asker per ASK_TTL_MS, kept per (answerer,
// asker) in the answerer's `answered`, org_mail.rs:520-522 and 869-915 on the round-seven branch), T8
// (burst 8, then 1 note a second per sender; 7 entries a note) and a round trip of 1 s plus the asker's
// fold (FOLD_S, X4: the next fold no sooner than 4 x the last). Asker rules compared:
//  A  v5's sentence read generously: one ask at a time, the next ONLINE member as soon as an answer is
//     stored (the asker somehow knows who is online).
//  B  v5's sentence read literally: one ask at a time, rotation over all 63; an ask to an offline member
//     is given up after ASK_TTL_MS (10 min, round seven's soft-ask expiry).
//  P  ask every member at once each round (no rotation): online answerers send the SAME oldest entries.
//  C  round seven's asker kept (A3/A7: an id asked again only after 10 min, first try 1 person then 2,
//     3 tries then give_up), new tries started by fresh fan-out notes from online members (RATE an hour).
//  D  round seven's `wants` as it is: returns nothing while the asker is not a member in its OWN stored
//     state (org_mail.rs `if view.member(me).is_none()`), which a newcomer is until its acceptance's whole
//     past is stored (S1): no asks at all.
const E = 10000, PER = 64, CAP = 512, WIN = 600, NOTE = 7, M = 63;
const FOLD_S = Number(process.env.FOLD_S || 1), RATE = Number(process.env.RATE || 2.7);
const ansTime = (n) => { const notes = Math.ceil(n / NOTE); return 1 + Math.max(0, notes - 8) + Math.max(FOLD_S, 4 * FOLD_S); };
function capOk(st, t) { if (t - st.at >= WIN) { st.at = t; st.n = 0; } return CAP - st.n; }
function runA(k, literal) {
  const online = new Set(Array.from({ length: k }, (_, i) => Math.floor(i * M / k)));
  const st = Array.from({ length: M }, () => ({ at: -1e9, n: 0 }));
  let have = 0, t = 0, i = 0;
  while (have < E && t < 48 * 3600) {
    let j = i % M; i++;
    if (!literal) { while (!online.has(j)) { j = i % M; i++; } }
    if (!online.has(j)) { t += WIN; continue; }
    const room = capOk(st[j], t);
    if (room <= 0) { // every online member capped: wait for the earliest window to reopen
      const next = Math.min(...[...online].map((x) => st[x].at + WIN)); if (next > t) t = next; continue;
    }
    const n = Math.min(PER, room, E - have); st[j].n += n; have += n; t += ansTime(n);
  }
  return t;
}
function runP(k) {
  const st = Array.from({ length: k }, () => ({ at: -1e9, n: 0 }));
  let have = 0, t = 0;
  while (have < E && t < 48 * 3600) {
    const rooms = st.map((s) => capOk(s, t)); const best = Math.max(...rooms);
    if (best <= 0) { t = Math.min(...st.map((s) => s.at + WIN)); continue; }
    const n = Math.min(PER, best, E - have); st.forEach((s, x) => { s.n += Math.min(n, rooms[x]); }); have += n; t += ansTime(n);
  }
  return t;
}
function runC(k) {
  // Tries for the current wanted set: at t0 (namer, online by assumption), t0+10 min (2 random), t0+20
  // (2 random); then give_up until the next fresh note restarts the cycle.
  let have = 0, t = 0, nextFresh = 0; let seed = 7; const rnd = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
  const st = Array.from({ length: M }, () => ({ at: -1e9, n: 0 }));
  const onl = (x) => x < k;
  while (have < E && t < 7 * 24 * 3600) {
    const cycleStart = nextFresh; nextFresh += 3600 / RATE; t = Math.max(t, cycleStart);
    const tries = [[Math.floor(rnd() * k)], [Math.floor(rnd() * M), Math.floor(rnd() * M)], [Math.floor(rnd() * M), Math.floor(rnd() * M)]];
    for (let tr = 0; tr < 3 && have < E; tr++) {
      const at = cycleStart + tr * WIN; if (at >= nextFresh) break; t = Math.max(t, at);
      const got = tries[tr].filter(onl).map((x) => Math.min(PER, capOk(st[x], t)));
      tries[tr].filter(onl).forEach((x, z) => { st[x].n += got[z]; });
      const n = Math.min(Math.max(0, ...got), E - have); have += n; t += n ? ansTime(n) : 0; // both send the same oldest
    }
  }
  return { t, have };
}
const fmt = (s) => (s >= 48 * 3600 ? 'over 48 h' : s >= 3600 ? `${(s / 3600).toFixed(1)} h` : `${Math.round(s / 60)} min`);
console.log(`FOLD_S=${FOLD_S} (desktop target; website after rung 1: FOLD_S=2), fresh notes ${RATE}/h for rule C`);
for (const k of [1, 6, 20, 63]) {
  const c = runC(k);
  console.log(`k=${String(k).padStart(2)} online: A ${fmt(runA(k, false)).padStart(9)} | B ${fmt(runA(k, true)).padStart(9)} | P ${fmt(runP(k)).padStart(9)} | C ${c.have >= E ? fmt(c.t) : `${c.have} of ${E} entries after 7 days`} | D never (no asks)`);
}
console.log('v5 section 6 and Q4 say: about 35 minutes with six members online, about 3 hours with one.');
