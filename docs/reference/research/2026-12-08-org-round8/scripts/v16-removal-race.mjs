// v16-removal-race.mjs: a removal of an organiser racing that organiser's turn (design v16, 5.4 (x), V11's display
// line, laws L14 and LV13 restated; the v15 rules review, finding 3, whose trace orgrules15-removal-race.mjs this
// re-runs with v15's and v16's words side by side)
//
// Lowered caps as LV8 states them: VOLUME_FILL 64, organisers from 68 plus their place. A no-book group: O owns, A and
// B are organisers, P1 to P4 members. A's designated device reaches its rung and turns, naming every head. The removal
// of A is signed by the owner from its copy (an honest race) or by B after seeing A's turn (on purpose), and reaches
// the remover's phone, B, P3 and P4 before A's turn; A's turn reaches A, P1 and P2 first. Each phone follows a turn
// as V3 says (its writer is the owner or above member in this phone's own current state, judged on storing it), and
// stays with the turn it first carried on from (V11; P1 rule 9 re-signs its open vote at once, which is carrying on).
// B holds A's turn but would not follow it, is past its rung, and turns (v16 rule 13 allows it: A is not above member
// in B's state); under v16 B's turn names no turn.
//   What v15 says on a phone: nothing; it shows the volume it follows.
//   v16's display line: on storing a removal or demotion of the followed turn's writer that the turn did not see, or a
//   second turn it would follow, the app shows, for each turn of volume v it stores, whether its writer is the owner
//   or above member in the fold of everything of volume v it stores, and asks its person; it moves only by "Keep
//   this volume".
// The property checked: two phones holding the same set either follow the same turn, or every phone whose followed
// turn's writer is not the owner or above member in the fold of everything it stores is asked, and every asked phone
// shows the same facts (the fold of one set is one answer). Restated L14: within a volume, phones holding the same set
// show the same result (unchanged); across a turn, once every member follows the same turn.
// Deterministic. Run from the round-eight folder: node scripts/v16-removal-race.mjs
import { makeLog, fold, aboveIn } from './orgrules15-lib.mjs';
const FILL = 64;
function run(variant, words) {
  const { E, add, pastOf } = makeLog();
  const heads = new Map();
  const sign = (by, kind, body = {}, targets = []) => { const own = heads.has(by) ? [heads.get(by)] : []; const e = add({ kind, by, vol: 0, ...body, prev: [...new Set([...own, ...targets])] }); e.pastSet = new Set(); heads.set(by, e.n); return e; };
  sign('O', 'found'); for (const w of ['A', 'B', 'P1', 'P2', 'P3', 'P4']) sign(w, 'accept', {}, [0]);
  sign('O', 'assign', { who: 'A', role: 'organiser' }); sign('O', 'assign', { who: 'B', role: 'organiser' });
  const q = sign('O', 'question');
  const names = ['Oph', 'A', 'B', 'P1', 'P2', 'P3', 'P4'];
  const ph = new Map(names.map((n) => [n, { n, key: n === 'Oph' ? 'O' : n, stored: new Set(), followed: null, asked: null }]));
  const storeAll = (e, who = names) => { for (const n of who) { const p = ph.get(n); if (e.prev.every((x) => p.stored.has(x))) p.stored.add(e.n); else throw new Error('gap ' + n); } };
  for (const e of E) storeAll(e);
  const workers = ['A', 'B', 'P1', 'P2', 'P3', 'P4', 'O'];
  for (let i = 0; E.filter((e) => e.kind !== 'turn').length < 70; i++) { const by = workers[i % 7], o = workers[(i + 3) % 7]; storeAll(sign(by, i < 7 ? 'vote' : 'merge', { q: q.n, choice: ['P1', 'P2', 'A'].includes(by) ? 'yes' : 'no' }, heads.has(o) ? [heads.get(o)] : [])); }
  const isTurn = (x) => E[x].kind === 'turn';
  const headsOfSet = (S, noTurns) => { const keep = [...S].filter((x) => !(noTurns && (isTurn(x) || [...pastOf(x)].some(isTurn)))); const named = new Set(); for (const n of keep) for (const x of E[n].prev) named.add(x); return keep.filter((n) => !named.has(n)); };
  const validA = (T) => { const ps = pastOf(T.n); return aboveIn(fold(E, ps), T.by) && [...ps].filter((x) => !isTurn(x)).length >= FILL; };
  const turnsIn = (p) => [...p.stored].map((x) => E[x]).filter((T) => T.kind === 'turn' && validA(T));
  const follow = (n) => { const p = ph.get(n); if (p.followed) return; const st = fold(E, p.stored); const c = turnsIn(p).filter((T) => aboveIn(st, T.by)); if (c.length === 1) p.followed = c[0]; else if (c.length > 1) p.followed = 'abstains'; };
  // v16's display line, run whenever a phone stores something
  const display = (n) => {
    if (words !== 'v16') return; const p = ph.get(n); const T = p.followed; if (!T || T === 'abstains') return;
    const all = fold(E, new Set([...p.stored].filter((x) => !isTurn(x)))); // the fold of everything of volume v it stores
    const writerGone = !aboveIn(all, T.by); const second = turnsIn(p).some((U) => U !== T && aboveIn(all, U.by));
    if (writerGone || second) p.asked = turnsIn(p).map((U) => `${U.by}'s turn: ${U.by} is ${aboveIn(all, U.by) ? (all.owner === U.by ? 'the owner' : 'an organiser') : (all.role.has(U.by) ? 'a member' : 'not a member')}`).sort().join('; ');
  };
  if (variant !== 'control') {
    const TA = add({ kind: 'turn', by: 'A', vol: 0, prev: headsOfSet(ph.get('A').stored, words === 'v16') });
    const remover = variant === 'honest' ? 'O' : 'B';
    const R = sign(remover, 'remove', { who: 'A' }, [1]);
    const firstT = ['A', 'P1', 'P2'], firstR = ['Oph', 'B', 'P3', 'P4'];
    storeAll(TA, firstT); for (const n of firstT) follow(n);
    storeAll(R, firstR); storeAll(TA, firstR); for (const n of firstR) follow(n);
    const TB = add({ kind: 'turn', by: 'B', vol: 0, prev: headsOfSet(ph.get('B').stored, words === 'v16') });
    storeAll(TB, firstR); for (const n of firstR) follow(n);
    storeAll(R, firstT); storeAll(TB, firstT); for (const n of names) { follow(n); display(n); }
  } else {
    const TA = add({ kind: 'turn', by: 'A', vol: 0, prev: headsOfSet(ph.get('A').stored, words === 'v16') });
    storeAll(TA); for (const n of names) { follow(n); display(n); }
  }
  const sizes = new Set(names.map((n) => [...ph.get(n).stored].sort((a, b) => a - b).join(',')));
  const sameSet = sizes.size === 1;
  const vols = new Set(names.map((n) => (ph.get(n).followed && ph.get(n).followed !== 'abstains' ? ph.get(n).followed.by : String(ph.get(n).followed))));
  const shouldAsk = names.filter((n) => { const p = ph.get(n); const all = fold(E, new Set([...p.stored].filter((x) => !isTurn(x)))); return p.followed && p.followed !== 'abstains' && !aboveIn(all, p.followed.by); });
  const asked = names.filter((n) => ph.get(n).asked);
  const facts = new Set(asked.map((n) => ph.get(n).asked));
  const holds = sameSet && (vols.size === 1 || (shouldAsk.every((n) => asked.includes(n)) && facts.size <= 1));
  return { ph, names, sameSet, vols, asked, facts, holds, n: ph.get('Oph').stored.size };
}
let reds = 0, greens = 0, controls = 0;
for (const [variant, label] of [['control', 'Positive control: no removal; A turns and every phone hears it'], ['honest', 'Honest race: the owner removes organiser A just as A\'s device turns'], ['purpose', 'On purpose: organiser B sees A\'s turn and signs A\'s removal from its own heads, sending it to P3 and P4 first']]) {
  console.log(`\n${label}`);
  for (const words of ['v15', 'v16']) {
    const r = run(variant, words);
    console.log(`  ${words}: every phone stores the same set: ${r.sameSet} (${r.n} objects); volumes followed: ${[...r.vols].map((v) => 'the turn by ' + v).join(' and ')}`);
    for (const n of r.names) { const p = r.ph.get(n); console.log(`     ${n.padEnd(4)} follows ${p.followed === 'abstains' ? 'nothing (abstains)' : p.followed ? 'the turn by ' + p.followed.by : 'nothing'}${p.asked ? '; ASKED, shown: ' + p.asked : ''}`); }
    console.log(`     the property (same set: same turn, or every phone whose turn's writer is gone in its fold is asked, all shown the same facts): ${r.holds ? 'holds' : 'FAILS'}`);
    if (variant === 'control') { if (r.holds && r.vols.size === 1 && r.asked.length === 0) controls++; }
    else { if (words === 'v15' && !r.holds) reds++; if (words === 'v16' && r.holds) greens++; }
  }
}
console.log(`\nSummary: the control holds with nobody asked under both (${controls} of 2); the race fails the property under v15 in ${reds} of 2 variants and holds under v16 in ${greens} of 2. The split itself stays (no rule can order a removal and a turn without a witness of time): it is stated in 5.4 (x), section 9 and Q9, and ends when the asked people choose "Keep this volume".`);
