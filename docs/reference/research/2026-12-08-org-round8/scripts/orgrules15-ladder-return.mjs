// orgrules15-ladder-return.mjs: under option A, the owner's designated device is away while the group passes the
// organisers' rung; organiser A turns (the design's positive control, v15-nobook-early-turn case 1). Then the owner's
// device comes back and catches up page by page (a relay page is at most 1 MiB, msg_handlers.rs:422, of 65,536-byte
// notes of about 7 entries: about 105 entries; an X2 answer is ANSWER_MAX 64 entries). S1 makes A's turn wait for its
// whole past (8,704+ entries), so the owner's device crosses VOLUME_FILL first. P1 rule 13 as written ("No app signs a
// turn of a volume it already HOLDS a turn of that it would follow") lets it sign a second turn.
// Real caps. Deterministic.
import { REAL, makeLog, fold, aboveIn } from './orgrules15-lib.mjs';
const { FILL, ORG_STEP } = REAL;
function run({ page, fix, orgsAway }) {
  const L = makeLog(); const { E, add, pastOf } = L;
  const heads = new Map(); // signer -> own head (numeric)
  const sign = (by, kind, body = {}, targets = []) => { const own = heads.has(by) ? [heads.get(by)] : []; const e = add({ kind, by, vol: 0, ...body, prev: [...new Set([...own, ...targets])] }); e.pastSet = new Set(); heads.set(by, e.n); return e; };
  sign('O', 'found');
  for (const w of ['A', 'B', 'M1', 'M2', 'M3', 'M4']) sign(w, 'accept', {}, [0]);
  sign('O', 'assign', { who: 'A', role: 'organiser' }); sign('O', 'assign', { who: 'B', role: 'organiser' });
  const q = sign('A', 'question');
  // phones: the owner's designated device, A, B, members; each stores what it receives once its prev are stored (S1)
  const names = ['Olap', 'A', 'B', 'M1', 'M2', 'M3', 'M4'];
  const ph = new Map(names.map((n) => [n, { n, key: n === 'Olap' ? 'O' : n, stored: new Set(), cnt: 0, waiting: [], told: [], turnSigned: null, followed: null, carried: false, online: true }]));
  const store = (p, e) => { if (p.stored.has(e.n)) return; if (e.prev.every((x) => p.stored.has(x))) { p.stored.add(e.n); if (e.vol === 0 && e.kind !== 'turn') p.cnt++; let again = true; while (again) { again = false; for (let i = 0; i < p.waiting.length; i++) { const w = p.waiting[i]; if (w.prev.every((x) => p.stored.has(x))) { p.waiting.splice(i, 1); p.stored.add(w.n); if (w.vol === 0 && w.kind !== 'turn') p.cnt++; again = true; break; } } } } else p.waiting.push(e); };
  const turnsHeld = (p) => [...p.stored].filter((n) => E[n].kind === 'turn').map((n) => E[n]);
  const validA = (T) => { const ps = pastOf(T.n); const st = fold(E, ps); const c = [...ps].filter((x) => E[x].vol === 0).length; return aboveIn(st, T.by) && c >= FILL; };
  const followable = (p, T) => validA(T) && aboveIn(fold(E, p.stored), T.by);
  const orgThreshold = (k) => Math.min(FILL + ORG_STEP + 64 * k, REAL.ORG_CAP);
  function check(p) { // rule 13 then following
    const st = fold(E, p.stored);
    const held = turnsHeld(p).filter((T) => followable(p, T));
    const waitingFollowable = [...p.waiting, ...p.told].filter((e) => e.kind === 'turn' && aboveIn(st, e.by));
    let threshold = null;
    if (p.n === 'Olap' && st.owner === 'O') threshold = FILL;
    else if (p.n !== 'Olap' && st.role.get(p.key) === 'organiser') { const orgs = [...st.role.entries()].filter(([, r]) => r === 'organiser').map(([k]) => k).sort(); threshold = orgThreshold(orgs.indexOf(p.key)); }
    if (threshold !== null && !p.turnSigned && held.length === 0 && p.cnt >= threshold && !(fix && waitingFollowable.length)) {
      const hs = [...p.stored].filter((n) => E[n].vol === 0 && E[n].kind !== 'turn'); const named = new Set(); for (const n of hs) for (const x of E[n].prev) named.add(x);
      const T = add({ kind: 'turn', by: p.key, vol: 0, prev: hs.filter((n) => !named.has(n)), at: p.cnt }); T.pastSet = new Set();
      p.turnSigned = T; p.stored.add(T.n); p.followed = T; p.carried = true; // the writer re-signs its open vote at once (P1 rule 9)
      return T;
    }
    if (!p.carried) { const c = turnsHeld(p).filter((T) => followable(p, T)); if (c.length === 1) { p.followed = c[0]; p.carried = true; } else if (c.length > 1) p.followed = 'abstains'; }
    return null;
  }
  const deliverAll = (e) => { for (const p of ph.values()) if (p.online) store(p, e); };
  // the volume: Olap goes away at 7,000; others sign merges round-robin, each naming its head and another's
  const workers = ['A', 'B', 'M1', 'M2', 'M3', 'M4', 'O'];
  for (const e of E) deliverAll(e);
  for (const n of orgsAway) ph.get(n).online = false;
  let i = 0; let TA = null;
  while (!TA) {
    if (E.length === 7000) ph.get('Olap').online = false;
    const by = workers[i % workers.length]; const other = workers[(i * 3 + 1) % workers.length];
    const e = by === 'O' ? sign('O', 'merge', {}, heads.has('A') ? [heads.get('A')] : []) : sign(by, i % 50 === 0 ? 'vote' : 'merge', { q: q.n }, heads.has(other) && other !== by ? [heads.get(other)] : []);
    deliverAll(e); i++;
    for (const p of ph.values()) if (p.online) { const T = check(p); if (T) { TA = T; deliverAll(T); for (const r of ph.values()) if (r.online) check(r); } }
    if (E.length > 12000) break;
  }
  // the owner's device returns: told seeds first (X1 names the root it follows), then the backlog page by page
  const O = ph.get('Olap'); O.online = true; O.told = TA ? [TA] : [];
  const missing = E.filter((e) => !O.stored.has(e.n)).map((e) => e.n);
  let TO = null;
  for (let s = 0; s < missing.length; s += page) { for (const n of missing.slice(s, s + page)) store(O, E[n]); const T = check(O); if (T) TO = T; }
  check(O);
  return { TA, TO, O, ph };
}
console.log('Real caps: VOLUME_FILL 8,192; organisers from 8,704 (+64 each); the owner\'s designated device away from entry 7,000.');
for (const [label, orgsAway] of [['Owner away; organiser A turns', []], ['Owner and organiser A away; organiser B turns; then A returns as well (A not modelled returning)', ['A']]]) {
  console.log(`\n${label}`);
  for (const page of [64, 105, 256, 511, 1024, 100000]) {
    for (const fix of [false, true]) {
      const r = run({ page, fix, orgsAway });
      const where = (p) => (p.followed === 'abstains' ? 'abstains' : p.followed ? 'turn by ' + p.followed.by + (p.carried ? '' : ' (not yet carried on)') : 'no turn');
      const online = [...r.ph.values()].filter((p) => p.n !== 'Olap' && !orgsAway.includes(p.n));
      console.log(`  catch-up in folds of ${String(page).padStart(6)} entries, rule 13 ${fix ? 'with the proposed line' : 'as written'}: first turn by ${r.TA ? r.TA.by + ' at ' + r.TA.at + ' stored' : 'none'}; the owner's device ${r.TO ? 'SIGNS A SECOND TURN at ' + r.TO.at + ' stored' : 'signs none'} and ends in: ${where(r.O)}; the online phones: ${online.map(where).join(', ')}`);
    }
  }
}
