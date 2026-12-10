// v16-turn-heads.mjs: what may a no-book turn name, of "every head this phone stores"? (design v16, V3 and law
// LV3; the v15 rules review, finding 2, whose trace orgrules15-future-head.mjs part (a) re-runs)
//
// A model of no-book standing, small enough to read: entries carry `by`, `prev`, `at` (created_at) and a kind; the
// fold walks a set in id order (ids are given in creation order, so that order is causal) and judges each entry in
// its OWN past, as standing does: a vote counts when its voter is a member in the vote's own past and in the
// question's electorate (the members in the question's own past, N4); a close counts when its signer is a leader in
// its own past and no applied removal of that signer in the set failed to see it (C4' strong removal: a removal
// voids the removed leader's voidable acts it did not see; votes are never voided, C2'). The state: members and
// roles; each question decided (with the votes the counting closes name) or open (with each electorate member's
// latest vote so far). Sigma is the fold of T's past; the writer's received state is the fold of what it stores.
//   v15 (red):  T names every stored head of the volume and is dated by the newest created_at in its past.
//   rule 4 read as applying to a turn (red): T leaves out heads the count refuses or voids, and heads whose signer
//               is not a current member here, except an electorate member's vote (P1 rule 4's own exception).
//   v16:        T names every stored head of the volume except (a) entries P1 rule 3 forbids building on (dated
//               more than FUTURE_SLACK_MS ahead of this phone's clock) and entries that follow them, and (b) turns:
//               an entry of volume v whose past holds a turn of volume v is malformed (S2), so a turn names no turn;
//               P1 rule 4 does not apply to a turn. T is dated by the newest created_at among what it names.
// Parts: (a) one member's entry dated 2099 (the critic's trace) and a sweep of 300 random groups each with one such
// entry; (b) an organiser's close that the owner's removal of that organiser did not see, so the close is voided,
// and one vote it named is held by nothing else; (c) a removed member's vote from an old copy, on a question whose
// electorate holds them; (d) two turns: B's turn naming A's turn as a head. Deterministic.
// Run from the round-eight folder: node scripts/v16-turn-heads.mjs
const DAY = 86400000, NOW = Date.UTC(2027, 0, 10), SLACK = 10 * 60 * 1000;
function splitmix32(seed) { let s = seed >>> 0; return () => { s = (s + 0x9e3779b9) >>> 0; let z = s; z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0; z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0; return ((z ^ (z >>> 16)) >>> 0) / 4294967296; }; }

function makeLog() {
  const E = [], past = [];
  const add = (e) => { e.n = E.length; E.push(e); const p = new Set(); for (const x of e.prev) { p.add(x); for (const y of past[x]) p.add(y); } past.push(p); return e; };
  return { E, past, add };
}
function fold(L, ids) {
  const { E, past } = L; const sorted = [...ids].sort((a, b) => a - b);
  const memo = new Map();
  const membersIn = (n) => { if (memo.has(n)) return memo.get(n); const st = roles(past[n]); memo.set(n, st); return st; };
  function roles(set) { // membership and roles only, in a set (removals and assignments by leaders)
    const role = new Map();
    for (const x of [...set].sort((a, b) => a - b)) { const e = E[x];
      const lead = (k) => role.get(k) === 'owner' || role.get(k) === 'organiser';
      if (e.kind === 'found') role.set(e.by, 'owner');
      else if (e.kind === 'accept') role.set(e.by, 'member');
      else if (e.kind === 'remove' && lead(e.by) && role.has(e.who) && role.get(e.who) !== 'owner') role.delete(e.who);
      else if (e.kind === 'assign' && role.get(e.by) === 'owner' && role.has(e.who)) role.set(e.who, e.role); }
    return role;
  }
  const role = roles(ids);
  const removals = sorted.filter((x) => E[x].kind === 'remove' && (() => { const r = membersIn(x); return (r.get(E[x].by) === 'owner' || r.get(E[x].by) === 'organiser') && r.has(E[x].who); })());
  const voided = (x) => removals.some((r) => E[r].who === E[x].by && !past[r].has(x) && r !== x);
  const q = new Map();
  for (const x of sorted) { const e = E[x];
    if (e.kind === 'question' && membersIn(x).has(e.by)) q.set(x, { electorate: new Set(membersIn(x).keys()), closes: [], votes: new Map() }); }
  for (const x of sorted) { const e = E[x];
    if (e.kind === 'vote') { const Q = q.get(e.q); if (!Q) continue; if (!membersIn(x).has(e.by) || !Q.electorate.has(e.by)) continue; const cur = Q.votes.get(e.by); if (cur === undefined || past[x].has(cur) || (!past[cur].has(x) && x > cur)) Q.votes.set(e.by, x); }
    if (e.kind === 'close') { const Q = q.get(e.q); if (!Q) continue; const r = membersIn(x); const lead = r.get(e.by) === 'owner' || r.get(e.by) === 'organiser'; if (lead && !voided(x)) Q.closes.push(x); } }
  const out = { members: [...role.entries()].sort(), open: [], decided: [] };
  for (const [k, Q] of [...q.entries()].sort((a, b) => a[0] - b[0])) {
    if (Q.closes.length) { const counted = new Set(); for (const c of Q.closes) for (const v of E[c].counted) counted.add(v); out.decided.push([k, Q.closes.slice().sort((a, b) => a - b), [...counted].sort((a, b) => a - b).map((v) => E[v].by + ':' + E[v].choice)]); }
    else out.open.push([k, [...Q.votes.entries()].sort().map(([w, v]) => w + ':' + E[v].choice)]);
  }
  return JSON.stringify(out);
}
function voidedClose(L, ids, x) { // a close voided by an applied removal of its signer that did not see it (C4')
  const { E, past } = L; if (E[x].kind !== 'close') return false;
  return [...ids].some((r) => E[r].kind === 'remove' && E[r].who === E[x].by && !past[r].has(x));
}
const headsOf = (L, S) => { const named = new Set(); for (const x of S) for (const p of L.E[x].prev) named.add(p); return [...S].filter((x) => !named.has(x)); };
const closure = (L, ids) => { const s = new Set(); for (const x of ids) { s.add(x); for (const y of L.past[x]) s.add(y); } return s; };
const rule3ok = (L, ids) => ![...closure(L, ids)].some((x) => L.E[x].at > NOW + SLACK);
function turn(L, stored, variant, writerState) { // returns T's prev (the heads it names) under each variant
  const E = L.E; const isTurn = (x) => E[x].kind === 'turn';
  if (variant === 'v15') return headsOf(L, [...stored]);
  if (variant === 'rule4') { // P1 rule 4 applied to the turn's heads, with its exception for an electorate member's vote
    const curRole = new Map(JSON.parse(writerState).members);
    return headsOf(L, [...stored]).filter((x) => (E[x].kind === 'vote' && E[x].electorate) || (curRole.has(E[x].by) && !voidedClose(L, stored, x)));
  }
  // v16: leave out what rule 3 forbids and what follows it, and turns (an entry whose past holds a turn is malformed)
  const bad = new Set([...stored].filter((x) => isTurn(x) || [x, ...L.past[x]].some((y) => E[y].at > NOW + SLACK || (isTurn(y) && y !== x))));
  return headsOf(L, [...stored].filter((x) => !bad.has(x)));
}
const signTurn = (L, by, prev) => { const T = L.add({ kind: 'turn', by, prev, at: 0 }); T.at = Math.max(0, ...prev.map((x) => L.E[x].at), ...[...L.past[T.n]].map((x) => L.E[x].at)); return T; };

let reds = 0, greens = 0;
// ---- (a) the critic's trace, and a sweep ----
{
  const L = makeLog(); const head = new Map(); const sign = (by, at, targets = [], kind = 'merge', extra = {}) => { const own = head.has(by) ? [head.get(by)] : []; const e = L.add({ kind, by, at, prev: [...own, ...targets], ...extra }); head.set(by, e.n); return e; };
  sign('O', NOW - 60 * DAY, [], 'found'); for (const w of ['A', 'M', 'P']) sign(w, NOW - 59 * DAY, [0], 'accept');
  for (let i = 0; i < 40; i++) sign(['O', 'A', 'P'][i % 3], NOW - 50 * DAY + i * DAY, [head.get(['O', 'A', 'P'][(i + 1) % 3])]);
  const control = new Set(L.E.map((e) => e.n));
  const ef = sign('M', Date.UTC(2099, 0, 1));
  const stored = new Set(L.E.map((e) => e.n));
  console.log('(a) One member\'s entry dated 2099-01-01, stored by every phone (no store rule reads dates, C1)');
  for (const [label, S] of [['positive control, without that entry', control], ['with it', stored]]) {
    for (const v of ['v15', 'v16']) { const prev = turn(L, S, v); const ok = rule3ok(L, prev); const T = signTurn(L, 'O', prev); const at = new Date(T.at).toISOString().slice(0, 10);
      console.log(`  ${label.padEnd(36)} ${v}: the turn is dated ${at}; an honest app may sign it under rule 3: ${ok ? 'yes' : 'NO'}${ok ? '' : ' (and signed anyway, every honest entry of the new volume is forbidden until 2099)'}`);
      if (S === stored && v === 'v15' && !ok) reds++; if (S === stored && v === 'v16' && ok) greens++; }
  }
  void ef;
  // the sweep: random groups (joins, questions, votes, closes by organisers, removals), one member's entry dated a year
  // to 70 years ahead naming its own head, then more honest activity that never builds on it (rule 3)
  let forbid15 = 0, allow16 = 0, sigmaEq = 0; const RUNS = 300;
  for (let s = 1; s <= RUNS; s++) {
    const rnd = splitmix32(s * 7919); const G = makeLog(); const h = new Map(); let t = NOW - 90 * DAY;
    const sg = (by, targets, kind, extra = {}) => { t += Math.floor(rnd() * 3600000); const own = h.has(by) ? [h.get(by)] : []; const e = G.add({ kind, by, at: t, prev: [...new Set([...own, ...targets])], ...extra }); h.set(by, e.n); return e; };
    sg('k0', [], 'found'); const joins = new Map([['k0', 0]]);
    for (let i = 1; i <= 6; i++) joins.set('k' + i, sg('k' + i, [0], 'accept').n);
    sg('k0', [joins.get('k1')], 'assign', { who: 'k1', role: 'organiser' });
    let qs = []; const steps = 60 + Math.floor(rnd() * 40); let future = null; const avoid = new Set();
    for (let i = 0; i < steps; i++) {
      const who = 'k' + Math.floor(rnd() * 7); const r = rnd();
      const tgt = (ids) => ids.filter((x) => !avoid.has(x));
      if (i === Math.floor(steps / 2) && !future) { const m = 'k' + (2 + Math.floor(rnd() * 5)); future = sg(m, [], 'merge'); future.at = NOW + Math.floor((1 + rnd() * 70) * 365 * DAY); avoid.add(future.n); h.set(m, future.n); continue; }
      if (h.get(who) !== undefined && avoid.has(h.get(who))) continue; // the future-dated member's own chain stops: honest apps never build on it
      if (r < 0.15) qs.push(sg(who, [], 'question').n);
      else if (r < 0.6 && qs.length) { const qq = qs[Math.floor(rnd() * qs.length)]; sg(who, [qq], 'vote', { q: qq, choice: Math.floor(rnd() * 3) }); }
      else if (r < 0.7 && qs.length) { const qq = qs[Math.floor(rnd() * qs.length)]; const votes = G.E.filter((e) => e.kind === 'vote' && e.q === qq).map((e) => e.n); sg(rnd() < 0.5 ? 'k0' : 'k1', tgt(votes), 'close', { q: qq, counted: tgt(votes) }); }
      else sg(who, tgt([h.get('k' + Math.floor(rnd() * 7))].filter((x) => x !== undefined)), 'merge');
    }
    const st = new Set(G.E.map((e) => e.n));
    if (!rule3ok(G, turn(G, st, 'v15'))) forbid15++;
    const p16 = turn(G, st, 'v16'); if (rule3ok(G, p16)) allow16++;
    const kept = closure(G, p16); const T = signTurn(G, 'k0', p16);
    const excluded = new Set([...st].filter((x) => [x, ...G.past[x]].some((y) => G.E[y].at > NOW + SLACK)));
    if (fold(G, closure(G, [T.n])) === fold(G, new Set([...st].filter((x) => !excluded.has(x)))) && kept.size === st.size - excluded.size) sigmaEq++;
  }
  console.log(`  sweep of ${RUNS} random groups (questions, votes, closes, one member's entry dated 1 to 70 years ahead): v15's turn is forbidden by rule 3 in ${forbid15}; v16's is allowed in ${allow16}, and its Sigma equals the fold of what the writer stores less that entry and what follows it in ${sigmaEq}`);
  if (forbid15 === RUNS) reds++; if (allow16 === RUNS && sigmaEq === RUNS) greens++;
}
// ---- (b) a voided close holding a vote nothing else holds; (c) a removed member's old-copy vote ----
{
  console.log('\n(b) An organiser\'s close that the owner\'s removal of that organiser did not see (the close is voided, so the question is open again), and (c) a removed member\'s vote from an old copy');
  const L = makeLog(); const head = new Map(); let t = NOW - 30 * DAY;
  const sign = (by, kind, targets = [], extra = {}, from) => { t += 3600000; const own = from !== undefined ? [from] : head.has(by) ? [head.get(by)] : []; const e = L.add({ kind, by, at: t, prev: [...new Set([...own, ...targets])], ...extra }); head.set(by, e.n); return e; };
  sign('O', 'found'); const j = {}; for (const w of ['D', 'V', 'X', 'M']) j[w] = sign(w, 'accept', [0]).n;
  sign('O', 'assign', [j.D], { who: 'D', role: 'organiser' });
  const q1 = sign('M', 'question', [j.D, j.V, j.X]); const q2 = sign('M', 'question');
  const oCopy = head.get('O'); // the owner's copy before the close
  const vV = sign('V', 'vote', [q1.n], { q: q1.n, choice: 1 }); // V votes and signs nothing more
  const vM = sign('M', 'vote', [q1.n], { q: q1.n, choice: 2 });
  const c = sign('D', 'close', [vV.n, vM.n], { q: q1.n, counted: [vV.n, vM.n] });
  const xCopy = head.get('X'); // X's copy before its removal
  sign('O', 'remove', [j.D], { who: 'D' }, oCopy); // the owner removes D from a copy that does not hold the close: the close is voided
  sign('O', 'remove', [j.X], { who: 'X' }); // X is removed
  sign('X', 'vote', [q2.n], { q: q2.n, choice: 0, electorate: true }, xCopy); // X votes on q2 from a copy before its removal: valid in its own standing; X is in q2's electorate
  sign('M', 'merge'); // M carries on; honest apps never name the voided close (rule 4), so it stays a head, with V's vote under it
  const stored = new Set(L.E.map((e) => e.n)); const recv = fold(L, stored);
  console.log(`  the writer's received state: ${recv}`);
  for (const v of ['rule4', 'v16']) { const prev = turn(L, stored, v, recv); const T = signTurn(L, 'O', prev); const sigma = fold(L, closure(L, [T.n]).add(T.n)); const eq = sigma === fold(L, closure(L, prev));
    const same = fold(L, closure(L, prev)) === recv;
    console.log(`  ${v === 'rule4' ? 'rule 4 applied to the turn (red)' : 'v16 (rule 4 does not apply)   '}: T names ${prev.length} heads${prev.includes(c.n) ? ', the voided close among them' : ', not the voided close'}; Sigma equals the received state: ${same ? 'yes' : 'NO'}${same ? '' : ' (' + fold(L, closure(L, prev)) + ')'}`);
    void eq; if (v === 'rule4' && !same) reds++; if (v === 'v16' && same) greens++; }
  console.log('  (V\'s vote on the reopened question is held only by the voided close; X\'s old-copy vote is kept either way, by rule 4\'s exception for an electorate member\'s vote)');
}
// ---- (d) a turn naming another turn ----
{
  console.log('\n(d) Organiser B holds A\'s turn but would not follow it (A removed in B\'s state) and turns');
  const L = makeLog(); const head = new Map(); let t = NOW - 10 * DAY;
  const sign = (by, kind, targets = [], extra = {}) => { t += 60000; const own = head.has(by) ? [head.get(by)] : []; const e = L.add({ kind, by, at: t, prev: [...new Set([...own, ...targets])], ...extra }); head.set(by, e.n); return e; };
  sign('O', 'found'); for (const w of ['A', 'B', 'P']) sign(w, 'accept', [0]);
  for (let i = 0; i < 12; i++) sign(['A', 'B', 'P', 'O'][i % 4], 'merge', [head.get(['A', 'B', 'P', 'O'][(i + 1) % 4])]);
  const TA = signTurn(L, 'A', headsOf(L, L.E.map((e) => e.n)));
  sign('O', 'remove', [1], { who: 'A' });
  const stored = new Set(L.E.map((e) => e.n));
  for (const v of ['v15', 'v16']) { const prev = turn(L, stored, v); const T = signTurn(L, 'B', prev); const holds = L.past[T.n].has(TA.n);
    console.log(`  ${v}: B's turn names ${prev.length} heads; its past holds A's turn: ${holds ? 'YES (an entry of B\'s volume then carries on from both turns, so "the turn it first carried on from" is undefined)' : 'no'}`);
    if (v === 'v15' && holds) reds++; if (v === 'v16' && !holds) greens++; }
}
console.log(`\nSummary: v15 (or rule 4 read onto the turn) red in ${reds} of 4 checks; v16 green in ${greens} of 4.`);
