// v15-nobook-sigma.mjs: does a no-book turn's summary hold what its writer RECEIVED? (design v15, 5.10 V3 and V5,
// law LV3; the v14 rules review, finding 1, whose 300-group harness this follows in shape)
//
// A model of no-book signing (P1 rule 2) and of the summary's SCOPE, not of every rule: the fold below is a stand-in
// for standing that, like the real one, is a function of the set it folds (a causal order, ties by id). Every member
// is honest. Entries name `prev` as P1 rule 2 says without a book: own heads; the act's targets (an acceptance its
// invitation, a vote its question, a question every current member's joining it would not otherwise hold, a close
// each voter's latest vote, a removal or a role change the target's joining); every close this signer holds and has
// not yet carried on from; over PREV_MAX (16), wrapper merges of 16, as round seven's buildFollowingAll.
// The owner's app then signs the turn T and Sigma = fold(past(T)) is compared with fold(what the owner stores):
//   v14 (red):  T's prev as for any entry: the owner's own heads and the closes it has not carried on from;
//   v15 (A):    T names every head of the volume the owner's phone stores (wrapper merges as rule 2's).
// Part 1: perfect instant delivery (the owner stores everything). Part 2: the owner's phone holds a causally
// closed part (what it had received), so Sigma must equal THAT, not everything the group signed. Part 3: at lowered
// caps a member floods its own chain; S4 would refuse T, so T leaves out the signers with the most entries first.
// Deterministic (seeded PRNG). Run from the round-eight folder: node scripts/v15-nobook-sigma.mjs
function splitmix32(seed) { let s = seed >>> 0; return () => { s = (s + 0x9e3779b9) >>> 0; let z = s; z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0; z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0; return ((z ^ (z >>> 16)) >>> 0) / 4294967296; }; }
const firsts = [1, 2, 3].map((s) => splitmix32(s)().toFixed(6));
console.log('PRNG check (first draw of seeds 1, 2, 3, must differ):', firsts.join(' '), new Set(firsts).size === 3 ? 'ok' : 'SAME');

const PREV_MAX = 16;
const fp = (i) => 'k' + String(i).padStart(2, '0');

// ---- the log: entries, memoised pasts ----
function makeLog() {
  const E = new Map(), past = new Map(); let n = 0;
  const add = (e) => { e.id = 'e' + String(n++).padStart(5, '0'); E.set(e.id, e); const p = new Set(); for (const x of e.prev) { p.add(x); for (const y of past.get(x)) p.add(y); } past.set(e.id, p); return e; };
  return { E, past, add };
}
// sign with wrapper merges as buildFollowingAll: while more than PREV_MAX, a merge of the first 16 takes their place
function signFollowing(log, by, prevIds, body) {
  const left = [...new Set(prevIds)].sort(); const made = [];
  while (left.length > PREV_MAX) { const m = log.add({ kind: 'merge', by, prev: left.splice(0, PREV_MAX) }); made.push(m); left.push(m.id); }
  const e = log.add({ ...body, by, prev: left }); made.push(e); return made;
}
function topo(E, ids) { // Kahn over the set, ties by id: a function of the set
  const indeg = new Map(), kids = new Map();
  for (const x of ids) { const e = E.get(x); indeg.set(x, e.prev.filter((p) => ids.has(p)).length); for (const p of e.prev) if (ids.has(p)) (kids.get(p) || kids.set(p, []).get(p)).push(x); }
  const ready = [...ids].filter((x) => indeg.get(x) === 0).sort(), out = [];
  while (ready.length) { ready.sort(); const x = ready.shift(); out.push(E.get(x)); for (const k of kids.get(x) || []) { indeg.set(k, indeg.get(k) - 1); if (indeg.get(k) === 0) ready.push(k); } }
  return out;
}
function fold(E, ids) { // stand-in standing: membership, roles, invitations, questions, votes, closes
  const st = { role: new Map(), joining: new Map(), invites: new Map(), q: new Map() };
  const above = (k) => st.role.get(k) === 'owner' || st.role.get(k) === 'organiser';
  for (const e of topo(E, ids)) {
    switch (e.kind) {
      case 'found': st.role.set(e.by, 'owner'); st.joining.set(e.by, e.id); break;
      case 'invite': if (above(e.by)) st.invites.set(e.id, { who: e.who, used: false }); break;
      case 'accept': { const i = st.invites.get(e.inv); if (i && !i.used && i.who === e.by) { i.used = true; st.role.set(e.by, 'member'); st.joining.set(e.by, e.id); } break; }
      case 'remove': if (above(e.by) && st.role.has(e.who) && st.role.get(e.who) !== 'owner') { st.role.delete(e.who); st.joining.delete(e.who); } break;
      case 'assign': if (st.role.get(e.by) === 'owner' && st.role.has(e.who) && st.role.get(e.who) !== 'owner') st.role.set(e.who, e.role); break;
      case 'question': if (st.role.has(e.by)) st.q.set(e.id, { votes: new Map(), closed: null }); break;
      case 'vote': { const q = st.q.get(e.q); if (q && !q.closed && st.role.has(e.by)) q.votes.set(e.by, e.choice); break; }
      case 'close': { const q = st.q.get(e.q); if (q && !q.closed && above(e.by)) q.closed = { by: e.by, counted: e.counted.slice().sort().join(',') }; break; }
      default: break; // merge, turn: inert
    }
  }
  return st;
}
const sorted = (m) => [...m.entries()].sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0));
function canonical(st) {
  return JSON.stringify({ members: sorted(st.role), invites: sorted(st.invites).filter(([, i]) => !i.used).map(([k]) => k),
    open: sorted(st.q).filter(([, q]) => !q.closed).map(([k, q]) => [k, sorted(q.votes)]), decided: sorted(st.q).filter(([, q]) => q.closed).map(([k, q]) => [k, q.closed.counted]) });
}
function compare(a, b, tally) { // a = the writer's received state, b = Sigma
  for (const [k] of a.role) if (!b.role.has(k)) tally.dropped++;
  for (const [k] of b.role) if (!a.role.has(k)) tally.back++;
  for (const [k, r] of a.role) if (b.role.has(k) && b.role.get(k) !== r) tally.roles++;
  for (const [k, q] of a.q) if (!q.closed) { tally.open++; const bq = b.q.get(k); if (!bq) { tally.openMissing++; tally.votesNoQuestion += q.votes.size; } for (const [v, c] of q.votes) { tally.votes++; if (!bq || bq.votes.get(v) !== c) tally.votesMissing++; } }
  for (const [k, q] of a.q) if (q.closed) { const bq = b.q.get(k); if (!bq || !bq.closed) tally.decidedMissing++; }
  return canonical(a) !== canonical(b);
}

// ---- a random honest group, every member's phone holding everything at once ----
function group(seed, flood = 0) {
  const rnd = splitmix32(seed), log = makeLog(); const { E, past } = log;
  const last = new Map(); // each signer's own head (own entries name own heads, so there is one)
  const signed = (made) => { for (const m of made) last.set(m.by, m.id); return made[made.length - 1]; };
  const found = signed([log.add({ kind: 'found', by: fp(0), prev: [] })]);
  let next = 1; const all = () => new Set(E.keys());
  const holds = (by, ids) => { const p = new Set(); const h = last.get(by); if (h) { p.add(h); for (const y of past.get(h)) p.add(y); } for (const x of ids) { p.add(x); for (const y of past.get(x)) p.add(y); } return p; };
  const uncarriedCloses = (by, base) => [...E.values()].filter((e) => e.kind === 'close' && !base.has(e.id)).map((e) => e.id);
  function act(by, body, targets) {
    const own = last.get(by) ? [last.get(by)] : [];
    const base = holds(by, targets);
    return signed(signFollowing(log, by, [...own, ...targets, ...uncarriedCloses(by, base)], body));
  }
  const steps = 110 + Math.floor(rnd() * 80);
  for (let s = 0; s < steps; s++) {
    const st = fold(E, all()); const mem = [...st.role.keys()].sort();
    const above = mem.filter((k) => st.role.get(k) !== 'member');
    const by = mem[Math.floor(rnd() * mem.length)]; const r = rnd();
    const openQ = [...st.q.entries()].filter(([, q]) => !q.closed);
    if (r < 0.14 || mem.length < 4) { // an owner or organiser brings someone in; the newcomer accepts at once
      const inviter = above[Math.floor(rnd() * above.length)], who = fp(next++);
      const inv = act(inviter, { kind: 'invite', who }, []);
      act(who, { kind: 'accept', inv: inv.id }, [inv.id]);
    } else if (r < 0.20 && mem.length > 5) {
      const remover = above[Math.floor(rnd() * above.length)], cands = mem.filter((k) => st.role.get(k) === 'member');
      if (cands.length) { const who = cands[Math.floor(rnd() * cands.length)]; act(remover, { kind: 'remove', who }, [st.joining.get(who)]); }
    } else if (r < 0.27) {
      const cands = mem.filter((k) => st.role.get(k) !== 'owner');
      if (cands.length) { const who = cands[Math.floor(rnd() * cands.length)]; act(fp(0), { kind: 'assign', who, role: rnd() < 0.6 ? 'organiser' : 'member' }, [st.joining.get(who)]); }
    } else if (r < 0.35) { // a question names every current member's joining it would not otherwise hold
      const base = holds(by, []); const need = mem.map((k) => st.joining.get(k)).filter((j) => j && !base.has(j));
      act(by, { kind: 'question' }, need);
    } else if (r < 0.43 && openQ.length && above.length) { // an organiser closes a question, naming each voter's latest vote
      const [qid, q] = openQ[Math.floor(rnd() * openQ.length)]; const closer = above[Math.floor(rnd() * above.length)];
      const votes = [...E.values()].filter((e) => e.kind === 'vote' && e.q === qid);
      const latest = new Map(); for (const v of votes) { const cur = latest.get(v.by); if (!cur || past.get(v.id).has(cur.id)) latest.set(v.by, v); }
      const named = [...latest.values()].map((v) => v.id);
      if (named.length) act(closer, { kind: 'close', q: qid, counted: named }, named);
    } else if (openQ.length) {
      const [qid] = openQ[Math.floor(rnd() * openQ.length)]; act(by, { kind: 'vote', q: qid, choice: Math.floor(rnd() * 3) }, [qid]);
    }
  }
  for (let i = 0; i < flood; i++) act(fp(1) === fp(0) ? fp(2) : fp(1), { kind: 'merge' }, []); // a member's own chain (part 3)
  return { log, found, last };
}
const headsOf = (E, ids) => { const named = new Set(); for (const x of ids) for (const p of E.get(x).prev) named.add(p); return [...ids].filter((x) => !named.has(x)).sort(); };
function turnPast(log, stored, maxEntries, trimmed) { // the set T's past will be: what this phone stores, less what S4 forces out
  const { E, past } = log;
  let S = new Set(stored);
  for (;;) {
    const heads = headsOf(E, S);
    const merges = heads.length <= PREV_MAX ? 0 : Math.ceil((heads.length - PREV_MAX) / (PREV_MAX - 1));
    if (!maxEntries || S.size + merges < maxEntries) return { heads, S };
    // S4 would refuse T: leave out the entries of the signer with the most entries that no other signer's entry holds
    const count = new Map(); for (const x of S) { const b = E.get(x).by; if (!trimmed.has(b)) count.set(b, (count.get(b) || 0) + 1); }
    const heavy = [...count.entries()].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))[0][0];
    trimmed.add(heavy);
    const keep = new Set(); for (const x of S) if (E.get(x).by !== heavy) { keep.add(x); for (const y of past.get(x)) keep.add(y); }
    S = keep;
  }
}
function sigmaOf(log, owner, prevIds, maxEntries, trimmed) { // prevIds: T's prev as the variant names it (v15: every head)
  const left = maxEntries ? turnPast(log, new Set([...prevIds].flatMap((x) => [x, ...log.past.get(x)])), maxEntries, trimmed).heads : prevIds;
  const made = signFollowing(log, owner, left, { kind: 'turn' }); const T = made[made.length - 1];
  const scope = new Set(log.past.get(T.id)); return { T, st: fold(log.E, scope), scope };
}
const blank = () => ({ dropped: 0, back: 0, roles: 0, open: 0, openMissing: 0, votes: 0, votesMissing: 0, votesNoQuestion: 0, decidedMissing: 0 });
function report(label, runs, diff, t, against = "the writer's received state") {
  console.log(`  ${label}: Sigma differs from ${against} in ${diff} of ${runs} groups`);
  console.log(`     joined members dropped ${t.dropped}, removed members back ${t.back}, roles differing ${t.roles}; open questions missing ${t.openMissing} of ${t.open};`);
  console.log(`     votes on open questions missing ${t.votesMissing} of ${t.votes} (${t.votesNoQuestion} on questions Sigma does not list); decided questions missing ${t.decidedMissing}`);
}

// ---- Part 1: perfect instant delivery ----
const RUNS = 300;
let d14 = 0, dA = 0, merges = 0, entries = 0; const t14 = blank(), tA = blank();
for (let s = 1; s <= RUNS; s++) {
  for (const variant of ['v14', 'A']) {
    const g = group(s * 7919); const { E, past } = g.log; const stored = new Set(E.keys()); const recv = fold(E, stored);
    const owner = fp(0), own = [g.last.get(owner)], ownPast = new Set([own[0], ...past.get(own[0])]);
    const closes = [...stored].filter((x) => E.get(x).kind === 'close' && !ownPast.has(x));
    const prevIds = variant === 'v14' ? [...own, ...closes] : headsOf(E, stored);
    const before = E.size; const { st } = sigmaOf(g.log, owner, prevIds); if (variant === 'A') { merges += E.size - before - 1; entries += before; }
    if (variant === 'v14') { if (compare(recv, st, t14)) d14++; } else if (compare(recv, st, tA)) dA++;
  }
}
console.log(`\nPart 1, perfect instant delivery, all honest: ${RUNS} random groups (${(entries / RUNS).toFixed(0)} entries on average; members joining, removed, given roles; questions, votes, closes)`);
report('red, v14 (T names the owner\'s own heads and the closes it has not carried on from)', RUNS, d14, t14);
report('v15 (A) (T names every head the owner\'s phone stores)', RUNS, dA, tA);
console.log(`     wrapper merges the v15 turn needed: ${(merges / RUNS).toFixed(1)} a group on average`);

// ---- Part 2: the writer holds only what it received ----
let dRecv = 0, dAll = 0, missingAll = 0; const tR = blank(), tAll = blank();
for (let s = 1; s <= RUNS; s++) {
  const g = group(s * 7919 + 17); const { E, past } = g.log; const rnd = splitmix32(s * 31 + 5);
  const ids = [...E.keys()].sort(), cut = Math.floor(ids.length * (0.6 + 0.3 * rnd()));
  const want = new Set([...ids.slice(0, cut), ...ids.slice(cut).filter(() => rnd() < 0.4)]);
  const stored = new Set(); for (const x of ids) if (want.has(x) && E.get(x).prev.every((p) => stored.has(p))) stored.add(x); // causally closed
  if (!stored.has(g.last.get(fp(0)))) { /* the owner signs from what it stores: its own chain is always held (S3'') */ for (const x of [g.last.get(fp(0)), ...past.get(g.last.get(fp(0)))]) stored.add(x); for (const x of [...stored]) for (const y of past.get(x)) stored.add(y); }
  missingAll += E.size - stored.size;
  const recv = fold(E, stored), everything = fold(E, new Set(E.keys()));
  const { st } = sigmaOf(g.log, fp(0), headsOf(E, stored));
  if (compare(recv, st, tR)) dRecv++;
  if (compare(everything, st, tAll)) dAll++;
}
console.log(`\nPart 2, the owner's phone holds a causally closed part (${(missingAll / RUNS).toFixed(0)} entries a group not yet received, on average):`);
report('v15 (A) against what the owner had RECEIVED', RUNS, dRecv, tR);
report('v15 (A) against everything the group signed (stated: what the writer had not received is left out, and its signers\' apps sign it again)', RUNS, dAll, tAll, 'everything the group signed');

// ---- Part 3: S4 at lowered caps, one member's flood ----
const MAX = 260; let trimRuns = 0, onlyFlooder = 0, honestMissing = 0, admitted = 0, othersDiffer = 0, leftOut = 0, fullRed = 0, ownActs = 0;
const withoutSigner = (st, b) => { const c = { role: new Map([...st.role].filter(([k]) => k !== b)), joining: st.joining, invites: new Map([...st.invites].filter(([, i]) => i.who !== b)), q: new Map([...st.q].map(([k, q]) => [k, { closed: q.closed, votes: new Map([...q.votes].filter(([v]) => v !== b)) }])) }; return c; };
for (let s = 1; s <= 100; s++) {
  const g = group(s * 104729, 160); const { E } = g.log; const stored = new Set(E.keys());
  const flooder = fp(1); const trimmed = new Set();
  const recv = fold(E, stored);
  const { scope } = sigmaOf(g.log, fp(0), headsOf(E, stored), MAX, trimmed);
  if (trimmed.size) trimRuns++; if (trimmed.size === 1 && trimmed.has(flooder)) onlyFlooder++;
  if (scope.size < MAX) admitted++;
  for (const x of stored) { if (E.get(x).by !== flooder && !scope.has(x)) honestMissing++; if (E.get(x).by === flooder && !scope.has(x)) leftOut++; }
  if (canonical(withoutSigner(recv, flooder)) !== canonical(withoutSigner(fold(E, scope), flooder))) { othersDiffer++; if ([...stored].some((x) => E.get(x).by === flooder && !scope.has(x) && ['remove', 'close', 'assign', 'question', 'invite'].includes(E.get(x).kind))) ownActs++; }
  const g2 = group(s * 104729, 160); const all2 = new Set(g2.log.E.keys());
  const { scope: s2 } = sigmaOf(g2.log, fp(0), headsOf(g2.log.E, all2)); if (s2.size >= MAX) fullRed++;
}
console.log(`
Part 3, S4 at a lowered MAX_ENTRIES of ${MAX}: 100 groups, member ${fp(1)} adds 160 entries of its own chain`);
console.log(`  red, T naming every head with nothing left out: S4 refuses T in ${fullRed} of 100`);
console.log(`  v15: T would hold MAX_ENTRIES or more in ${trimRuns} of 100; the signers left out were ${fp(1)} alone in ${onlyFlooder}; T admitted by S4 in ${admitted} of 100`);
console.log(`  ${fp(1)}'s entries left out: ${(leftOut / 100).toFixed(0)} a group on average; entries of other signers missing from T's past: ${honestMissing}`);
console.log(`  Sigma differs from the received state in anything beyond ${fp(1)}'s own membership, invitation and votes in ${othersDiffer} of 100;`);
console.log(`  in ${ownActs} of those, acts ${fp(1)} itself signed (a removal, an invitation, a close, a question) are among its left-out entries; its app lists them to sign again`);
