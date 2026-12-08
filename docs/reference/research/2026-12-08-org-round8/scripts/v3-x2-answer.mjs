// v3-X2: v3's answer rule as worded (section 1.9 X2): "the past of the wanted ids minus the told heads' pasts,
// oldest first in causal order, the wanted ids last, up to ANSWER_MAX (64 entries)". Counts entries STORED.
// Part 1: the v2 review's six shapes with the told set = everything the asker stores (best case), park 256
//         keep-newest. Part 2: the told set as v3 X1 defines it (own head, side top, one head per current
//         member in rotation, at most 32), book mode (members' entries absorb nothing; the keeper's page
//         records them), the asker holding every member entry and lacking only the newest page.
const C = 64, TOLD = 32;
function part1() {
  const out = [];
  for (const [Wd, Dp] of [[1, 1000], [10, 30], [50, 20], [50, 6], [200, 5], [33, 8]]) {
    const par = new Map([['g0', []]]); const depth = new Map([['g0', 0]]); const tips = [];
    for (let c = 0; c < Wd; c++) { let p = 'g0'; for (let d = 1; d <= Dp; d++) { const id = `c${c}d${d}`; par.set(id, [p]); depth.set(id, d); p = id; } tips.push(p); }
    par.set('m', tips.slice()); depth.set('m', Dp + 1);
    const stored = new Set(['g0']); let w = 0;
    const order = (a, b) => depth.get(a) - depth.get(b) || (a < b ? -1 : 1);
    while (stored.size < par.size && w < 3000) {
      w++;
      const want = ['m'];
      const past = new Set(); const st = want.slice(); while (st.length) { const x = st.pop(); if (past.has(x) || stored.has(x)) continue; past.add(x); st.push(...par.get(x)); }
      const ans = [...past].filter((x) => !want.includes(x)).sort(order).concat(want.filter((x) => past.has(x))).slice(0, C);
      for (const x of ans) if (par.get(x).every((q) => stored.has(q))) stored.add(x); // storable on arrival
    }
    out.push(`  gap ${String(Wd).padStart(3)} x ${String(Dp).padStart(4)}: ${stored.size === par.size ? 'synced in ' + w + ' answers' : 'NOT synced'}`);
  }
  return out.join('\n');
}
function part2(N, d) {
  // members M1..M(N-1) (M1 is the keeper K, A is M0); page P0 known to all; each member signs d entries after P0;
  // page P1 records all of them (its past = every member entry + P0). A holds everything but P1.
  const par = new Map([['P0', []]]); const depth = new Map([['P0', 0]]); const signer = new Map([['P0', 'K']]);
  const headOf = new Map();
  for (let i = 0; i < N; i++) { let p = 'P0'; for (let j = 1; j <= d; j++) { const id = `M${i}e${j}`; par.set(id, [p]); depth.set(id, j); signer.set(id, `M${i}`); p = id; } headOf.set(`M${i}`, p); }
  par.set('P1', [...headOf.values()]); depth.set('P1', d + 1); signer.set('P1', 'K');
  const pastOf = (ids) => { const out = new Set(); const st = ids.slice(); while (st.length) { const x = st.pop(); if (out.has(x)) continue; out.add(x); st.push(...par.get(x)); } return out; };
  const stored = new Set([...par.keys()].filter((x) => x !== 'P1'));
  const others = [...headOf.keys()].filter((m) => m !== 'M0');
  let got = false, asks = 0, dupTotal = 0;
  for (asks = 1; asks <= 50 && !got; asks++) {
    // A's told heads: own head, side top (P0), then one head per member in rotation, at most 32 in all.
    const told = [headOf.get('M0'), 'P0'];
    for (let j = 0; told.length < TOLD && j < others.length; j++) told.push(headOf.get(others[(asks * (TOLD - 2) + j) % others.length]));
    const tp = pastOf(told);
    const want = ['P1'];
    const rest = [...pastOf(want)].filter((x) => !tp.has(x) && !want.includes(x)).sort((a, b) => depth.get(a) - depth.get(b) || (a < b ? -1 : 1));
    const ans = rest.concat(want).slice(0, C);
    const dups = ans.filter((x) => stored.has(x)).length; dupTotal += dups;
    if (ans.includes('P1')) got = true;
  }
  return `  ${String(N).padStart(3)} members, ${d} unrecorded entr${d > 1 ? 'ies' : 'y'} each: ${got ? 'page arrives on answer ' + (asks - 1) : 'page NEVER arrives in 50 answers (every answer = 64 duplicates the asker already stores; 0 stored)'}`;
}
console.log('Part 1: the v2 shapes, told = everything stored (best case), answer oldest first, wanted last, 64 a time');
console.log(part1());
console.log('\nPart 2: told heads as X1 defines them (at most 32), book mode, asker lacks only the newest page');
for (const d of [1, 2, 3]) for (const N of [20, 30, 33, 48, 64, 65, 250]) console.log(part2(N, d));
console.log('\n(For contrast: round seven answered the asked id FIRST; here every parent of P1 is stored, so P1 would store on arrival.)');
