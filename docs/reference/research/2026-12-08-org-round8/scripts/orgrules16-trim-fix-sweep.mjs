// orgrules16-trim-fix-sweep.mjs (v16 rules critic): does the proposed signer-scoped trimming end, and agree with itself,
// on v16-trim-order's own cases (the critic's absorbed flood and the 500 random groups)? Generators copied from
// scripts/v16-trim-order.mjs unchanged; the proposed rule: leave out, one signer at a time, the entries of the signer with
// the most entries no other signer's remaining entry holds (ties by name), only those entries; non-current signers first
// (no removals in these generators, so every signer is current here).
const MAX = 260, FILL = Math.round(260 * 8192 / 10000);
function splitmix32(seed) { let s = seed >>> 0; return () => { s = (s + 0x9e3779b9) >>> 0; let z = s; z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0; z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0; return ((z ^ (z >>> 16)) >>> 0) / 4294967296; }; }
function makeLog(rnd) {
  const E = [], past = [];
  const add = (e) => { e.n = E.length; e.id = rnd ? Math.floor(rnd() * 2 ** 32) : e.n; E.push(e); const p = new Set(); for (const x of e.prev) { p.add(x); for (const y of past[x]) p.add(y); } past.push(p); return e; };
  const head = new Map(), carried = new Map();
  const sign = (by, kind, targets = [], extra = {}, nameCloses = true) => { const own = head.has(by) ? [head.get(by)] : []; const closes = nameCloses ? E.filter((e) => e.kind === 'close' && !(carried.get(by) || new Set()).has(e.n)).map((e) => e.n) : []; const prev = [...new Set([...own, ...targets, ...closes])]; const e = add({ kind, by, prev, ...extra }); head.set(by, e.n); const c = carried.get(by) || new Set(); for (const x of closes) c.add(x); for (const x of past[e.n]) if (E[x].kind === 'close') c.add(x); carried.set(by, c); return e; };
  return { E, past, add, sign, head };
}
const closure = (L, ids) => { const s = new Set(); for (const x of ids) { s.add(x); for (const y of L.past[x]) s.add(y); } return s; };
function trimSigner(L, S0, walk) {
  let S = new Set(walk(S0)); let rounds = 0;
  while (S.size + 1 >= MAX) {
    if (++rounds > 500) return { ends: false, S };
    const by = new Map(); for (const x of walk(S)) { const b = L.E[x].by; if (!by.has(b)) by.set(b, []); by.get(b).push(x); }
    const cands = [...by.keys()].map((b) => { const held = closure(L, [...S].filter((x) => L.E[x].by !== b)); return [b, by.get(b).filter((x) => !held.has(x))]; }).filter(([, u]) => u.length);
    if (!cands.length) return { ends: false, S };
    cands.sort((a, b) => b[1].length - a[1].length || (a[0] < b[0] ? -1 : 1));
    for (const x of cands[0][1]) S.delete(x);
    for (const x of S) for (const p of L.E[x].prev) if (!S.has(p)) return { ends: false, S, broken: true }; // closure check
  }
  return { ends: true, S };
}
const fwd = (S) => [...S].sort((a, b) => a - b), rev = (S) => [...S].sort((a, b) => b - a);
{ // the critic's absorbed flood
  const L = makeLog(); const { sign, E } = L; const members = ['M1', 'M2', 'M3', 'M4', 'M5'];
  const f = sign('O', 'found'); for (const w of ['A', 'F', ...members]) sign(w, 'accept', [f.n]);
  const q = sign('A', 'question'); for (let i = 0; i < 150; i++) sign('F', 'merge');
  const votes = ['F', 'A', ...members].map((w) => sign(w, 'vote', [q.n])); const close = sign('A', 'close', votes.map((v) => v.n));
  for (let r = 0; r < 25; r++) for (const w of ['A', ...members]) sign(w, 'merge');
  const stored = new Set(E.map((e) => e.n)); const r = trimSigner(L, stored, fwd);
  console.log(`absorbed flood: ${r.ends ? 'ends' : 'DOES NOT END'}, past ${r.S.size} (FILL ${FILL}), F's entries kept ${[...r.S].filter((x) => E[x].by === 'F').length}, honest left out ${[...stored].filter((x) => !r.S.has(x) && E[x].by !== 'F').length}, close ${r.S.has(close.n) ? 'kept' : 'left out'}`);
}
{
  let over = 0, ends = 0, same = 0, closed = 0; const RUNS = 500;
  for (let s = 1; s <= RUNS; s++) {
    const rnd = splitmix32(s * 104729); const L = makeLog(rnd); const { sign, E } = L;
    const people = ['O', 'A', 'M1', 'M2', 'M3', 'M4', 'M5', 'F1', 'F2', 'F3'];
    const f = sign('O', 'found'); for (const w of people.slice(1)) sign(w, 'accept', [f.n]);
    const nf = 1 + Math.floor(rnd() * 3); const floods = people.slice(7, 7 + nf); let qs = [];
    while (E.length < 300 + Math.floor(rnd() * 60)) {
      const r = rnd();
      if (r < 0.3) { const F = floods[Math.floor(rnd() * floods.length)]; for (let i = 0; i < 1 + Math.floor(rnd() * 12); i++) sign(F, 'merge', [], {}, false); }
      else if (r < 0.4) qs.push(sign(people[Math.floor(rnd() * 7)], 'question').n);
      else if (r < 0.55 && qs.length) { const qq = qs[Math.floor(rnd() * qs.length)]; sign(people[Math.floor(rnd() * people.length)], 'vote', [qq], {}, false); }
      else if (r < 0.62) { const vs = E.filter((e) => e.kind === 'vote').slice(-8).map((e) => e.n); if (vs.length) sign(rnd() < 0.5 ? 'O' : 'A', 'close', vs); }
      else { const w = people[Math.floor(rnd() * 7)]; const o = people[Math.floor(rnd() * people.length)]; sign(w, 'merge', L.head.has(o) ? [L.head.get(o)] : []); }
    }
    const stored = new Set(E.map((e) => e.n)); if (stored.size + 1 < MAX) continue; over++;
    const x = trimSigner(L, stored, fwd), y = trimSigner(L, stored, rev);
    if (x.ends) ends++; if (!x.broken) closed++;
    if (x.S.size === y.S.size && [...x.S].every((z) => y.S.has(z))) same++;
  }
  console.log(`500 random groups: ${over} passed MAX; the signer-scoped rule ends in ${ends}, leaves a closed set in ${closed}, and gives the same set walked in reverse in ${same}`);
}
