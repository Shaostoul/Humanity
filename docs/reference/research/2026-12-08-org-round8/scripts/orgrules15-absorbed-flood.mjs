// orgrules15-absorbed-flood.mjs: V3's S4 trimming ("leaves out the entries of the signer with the most entries in that
// set that no other signer's kept entry holds, and repeats") against a flood that honest entries HOLD. v15-nobook-sigma
// part 3 appends the flooder's chain after all other activity, so no other signer's entry ever holds it, and reports
// "that member alone left out, no other signer's entry missing". Here the flooder votes after its chain; an organiser's
// close names each voter's latest vote (P1 rule 2), and every member's next entry names the close it has not carried on
// from (rule 2), so the chain is in honest pasts. The owner's designated device comes back to a store past the cap in one
// fold. Trimming implemented exactly as v15-nobook-sigma.mjs's turnPast (each signer once, heaviest first), and the
// literal reading (re-pick the heaviest signer each round) is checked for progress. Lowered caps as that script: MAX 260.
const MAX = 260, FILL = Math.round(260 * 8192 / 10000), PREV_MAX = 16;
const E = [], past = [];
const add = (e) => { e.n = E.length; E.push(e); const p = new Set(); for (const x of e.prev) { p.add(x); for (const y of past[x]) p.add(y); } past.push(p); return e; };
const head = new Map(), carried = new Map();
const sign = (by, kind, targets = [], extra = {}) => { const own = head.has(by) ? [head.get(by)] : []; const closes = E.filter((e) => e.kind === 'close' && !(carried.get(by) || new Set()).has(e.n)).map((e) => e.n); const prev = [...new Set([...own, ...targets, ...closes])]; const e = add({ kind, by, prev, ...extra }); head.set(by, e.n); const c = carried.get(by) || new Set(); for (const x of closes) c.add(x); for (const x of past[e.n]) if (E[x].kind === 'close') c.add(x); carried.set(by, c); return e; };
const members = ['M1', 'M2', 'M3', 'M4', 'M5'];
const f = sign('O', 'found'); for (const w of ['A', 'F', ...members]) sign(w, 'accept', [f.n]);
const q = sign('A', 'question');
for (let i = 0; i < 150; i++) sign('F', 'merge');
const votes = ['F', 'A', ...members].map((w) => sign(w, 'vote', [q.n]));
sign('A', 'close', votes.map((v) => v.n));
for (let r = 0; r < 25; r++) for (const w of ["A", ...members]) sign(w, "merge");
const maxHonestPast = Math.max(...E.filter((e) => e.by !== "F").map((e) => past[e.n].size + 1));
console.log(`largest honest entry past ${maxHonestPast} (each under MAX, so S4 admitted every one)`);
const stored = new Set(E.map((e) => e.n));
const headsOf = (S) => { const named = new Set(); for (const x of S) for (const p of E[x].prev) named.add(p); return [...S].filter((x) => !named.has(x)); };
const closure = (ids) => { const s = new Set(); for (const x of ids) { s.add(x); for (const y of past[x]) s.add(y); } return s; };
console.log(`stored ${stored.size} entries (flooder F ${E.filter((e) => e.by === 'F').length}); FILL ${FILL}, MAX ${MAX}; F's chain held by the close and by every member's later entries: ${members.every((m) => past[head.get(m)].has(votes[0].n))}`);
// v15-nobook-sigma's turnPast: each signer at most once, heaviest by total count first
let S = new Set(stored); const trimmed = [];
while (S.size + 1 >= MAX) {
  const count = new Map(); for (const x of S) { const b = E[x].by; if (!trimmed.includes(b)) count.set(b, (count.get(b) || 0) + 1); }
  if (!count.size) break;
  const heavy = [...count.entries()].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))[0][0]; trimmed.push(heavy);
  S = closure([...S].filter((x) => E[x].by !== heavy));
  console.log(`  leave out ${heavy}'s unheld entries: T's past now ${S.size}`);
}
const honestOut = [...stored].filter((x) => !S.has(x) && E[x].by !== 'F');
console.log(`turnPast's reading: signers left out ${trimmed.join(', ')}; F's entries still in T's past ${[...S].filter((x) => E[x].by === 'F').length}; honest entries left out ${honestOut.length} (the close ${S.has(E.find((e) => e.kind === 'close').n) ? 'kept' : 'LEFT OUT'}); T's past ${S.size} ${S.size >= FILL ? '>=' : '<'} VOLUME_FILL ${FILL}${S.size >= FILL ? '' : ': the device "signs nothing yet" (V3)'}`);
// the literal reading: the signer with the most entries is F every round, and none of F's entries is unheld
const unheldF = [...stored].filter((x) => E[x].by === 'F' && ![...stored].some((y) => E[y].by !== 'F' && past[y].has(x)));
console.log(`literal reading: the heaviest signer is F every round and F has ${unheldF.length} entries no other signer's entry holds, so each round leaves out nothing and the rule never ends`);
// the cheapest sound cut for comparison: leave out heads with the largest pasts first
let H = headsOf(stored), S2 = new Set(stored); const cut = [];
while (S2.size + 1 >= MAX) { H.sort((a, b) => past[b].size - past[a].size || a - b); cut.push(H.shift()); S2 = closure(H); }
console.log(`for comparison, leaving out the heads with the largest pasts until S4 admits: ${cut.length} heads left out, T's past ${S2.size}, honest entries left out ${[...stored].filter((x) => !S2.has(x) && E[x].by !== 'F').length}`);
