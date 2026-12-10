// orgrules15-removal-race.mjs: option A's following rule reads "this app's own current state" when the turn arrives,
// and V11 keeps a phone with the turn it first carried on from; V10 freezes the old volume. So a removal of the turn's
// writer that crosses the turn in flight splits phones holding the SAME messages, for good (law L14; Q3's accepted
// sentence "Every phone holding the same messages shows the same result once each has carried on from the close").
// Lowered caps as LV8 states them: VOLUME_FILL 64, organisers from 68 plus their place. Deterministic.
import { makeLog, fold, aboveIn } from './orgrules15-lib.mjs';
const FILL = 64;
function run(variant) {
  const { E, add, pastOf } = makeLog();
  const heads = new Map();
  const sign = (by, kind, body = {}, targets = [], vol = 0) => { const own = heads.has(by + vol) ? [heads.get(by + vol)] : []; const e = add({ kind, by, vol, ...body, prev: [...new Set([...own, ...targets])] }); e.pastSet = new Set(); heads.set(by + vol, e.n); return e; };
  sign('O', 'found'); for (const w of ['A', 'B', 'P1', 'P2', 'P3', 'P4']) sign(w, 'accept', {}, [0]);
  sign('O', 'assign', { who: 'A', role: 'organiser' }); sign('O', 'assign', { who: 'B', role: 'organiser' });
  const q = sign('O', 'question');
  const names = ['Oph', 'A', 'B', 'P1', 'P2', 'P3', 'P4'];
  const ph = new Map(names.map((n) => [n, { n, key: n === 'Oph' ? 'O' : n, stored: new Set(), followed: null, carried: false }]));
  const storeAll = (e, who = names) => { for (const n of who) { const p = ph.get(n); if (e.prev.every((x) => p.stored.has(x))) p.stored.add(e.n); else throw new Error('gap ' + n + ' ' + e.id); } };
  for (const e of E) storeAll(e);
  const workers = ['A', 'B', 'P1', 'P2', 'P3', 'P4', 'O'];
  for (let i = 0; E.filter((e) => e.vol === 0).length < 70; i++) { const by = workers[i % 7], o = workers[(i + 3) % 7]; storeAll(sign(by, i < 7 ? 'vote' : 'merge', { q: q.n, choice: ['P1', 'P2', 'A'].includes(by) ? 'yes' : 'no' }, heads.has(o + 0) ? [heads.get(o + 0)] : [])); }
  const headsOfSet = (S) => { const named = new Set(); for (const n of S) for (const x of E[n].prev) named.add(x); return [...S].filter((n) => !named.has(n) && E[n].vol === 0); };
  const validA = (T) => { const ps = pastOf(T.n); return aboveIn(fold(E, ps), T.by) && [...ps].filter((x) => E[x].vol === 0).length >= FILL; };
  const follow = (n) => { const p = ph.get(n); if (p.carried) return; const st = fold(E, p.stored); const c = [...p.stored].map((x) => E[x]).filter((T) => T.kind === 'turn' && validA(T) && aboveIn(st, T.by)); if (c.length === 1) { p.followed = c[0]; p.carried = true; /* re-signs its open vote at once, P1 rule 9 */ } else if (c.length > 1) p.followed = 'abstains'; };
  // A's designated device reaches its rung and turns, naming every head
  const TA = add({ kind: 'turn', by: 'A', vol: 0, prev: headsOfSet(ph.get('A').stored) }); TA.pastSet = new Set();
  // the removal of A: by the owner's phone from its copy (honest race), or by B after seeing T_A, from its own heads
  const remover = variant === 'honest' ? 'O' : 'B';
  const R = sign(remover, 'remove', { who: 'A' }, [1]); // names A's joining
  // delivery: T_A reaches A, P1, P2 first; the removal reaches the remover's own phone, B, P3, P4 first
  const firstT = ['A', 'P1', 'P2'], firstR = ['Oph', 'B', 'P3', 'P4'];
  storeAll(TA, firstT); for (const n of firstT) follow(n);
  storeAll(R, firstR); storeAll(TA, firstR); for (const n of firstR) follow(n);
  // B (rung 69) holds T_A but would not follow it (A removed in its state), its store is past its rung: it turns
  const TB = add({ kind: 'turn', by: 'B', vol: 0, prev: headsOfSet(ph.get('B').stored) }); TB.pastSet = new Set();
  storeAll(TB, firstR); for (const n of firstR) follow(n);
  // everything reaches everyone
  storeAll(R, firstT); storeAll(TB, firstT); for (const n of names) follow(n);
  // the new volumes: in each, the electorate re-signs; the turn writer closes q counting the votes in its volume
  const sameSet = names.every((n) => ph.get(n).stored.size === ph.get('Oph').stored.size && [...ph.get(n).stored].every((x) => ph.get('Oph').stored.has(x)));
  console.log(`\n${variant === 'honest' ? 'Honest race: the owner (on a non-designated phone) removes organiser A just as A\'s device turns' : 'On purpose: organiser B sees A\'s turn and signs A\'s removal from its own heads, sending it to P3 and P4 first'}`);
  console.log(`  every phone stores the same set: ${sameSet} (${ph.get('Oph').stored.size} objects, both turns and the removal)`);
  for (const n of names) { const p = ph.get(n); const T = p.followed; const st = T && T !== 'abstains' ? fold(E, pastOf(T.n)) : null; console.log(`  ${n.padEnd(4)} follows ${T === 'abstains' ? 'nothing (abstains)' : T ? 'the turn by ' + T.by : 'nothing'}${st ? '; in that volume A is ' + (st.role.get('A') || 'not a member') : ''}`); }
  const yesA = ['A', 'P1', 'P2'].length, noB = ['O', 'B', 'P3', 'P4'].length;
  console.log(`  q, closed in each new volume by that volume's writer counting the votes re-signed there (P1 rule 9) plus Σ's: in A's volume the phones show "yes" ${yesA}-0 from re-signed votes (P3, P4, B, O never sign there); in B's volume "no" ${noB}-0. Same messages, two results, for good (V10 freezes the removal out of A's volume).`);
}
run('honest'); run('purpose');
