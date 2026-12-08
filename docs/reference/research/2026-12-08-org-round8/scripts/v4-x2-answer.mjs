// v4-X2: v4 X1/X2 as worded: the asker tells its S3' seeds for current members (+ side top); the answer is the
// past of the wanted ids minus the pasts of the told seeds THE ANSWERER HOLDS, oldest first, wanted last, at
// most 64. Part 2: v3-x2's book shape (asker lacks only the newest page). Part 3: no book, the answerer is
// behind the asker on some members (it lacks their newest entries, which the asker holds), and holds a close
// naming every member's vote that the asker lacks. Count of answers until the close is stored.
const C = 64;
function pastOf(par, ids) { const out = new Set(); const st = ids.slice(); while (st.length) { const x = st.pop(); if (out.has(x)) continue; out.add(x); st.push(...par.get(x)); } return out; }
function answer(par, depth, wanted, toldHeld) {
  const tp = pastOf(par, toldHeld);
  const rest = [...pastOf(par, wanted)].filter((x) => !tp.has(x) && !wanted.includes(x)).sort((a, b) => depth.get(a) - depth.get(b) || (a < b ? -1 : 1));
  return rest.concat(wanted).slice(0, C);
}
function part2(N, d) {
  const par = new Map([['P0', []]]); const depth = new Map([['P0', 0]]); const heads = [];
  for (let i = 0; i < N; i++) { let p = 'P0'; for (let j = 1; j <= d; j++) { const id = `M${i}e${j}`; par.set(id, [p]); depth.set(id, j); p = id; } heads.push(p); }
  par.set('P1', heads.slice()); depth.set('P1', d + 1);
  const ans = answer(par, depth, ['P1'], [...heads, 'P0']); // told seeds = every member's seed; the answerer holds them all
  return `  ${String(N).padStart(3)} members, ${d} unrecorded each: ${ans.includes('P1') ? 'page arrives on answer 1 (' + ans.length + ' sent)' : 'page NOT in the answer'}`;
}
function part3(N, behind, extra) {
  // q (question), each member's vote v_i on q, a close c naming every vote. Then `extra` newer entries per member
  // (each following that member's vote). Asker A holds q, all votes, and the newer entries; lacks c.
  // Answerer B holds q, votes, c; of the newer entries it holds those of members >= behind (it is behind on the first `behind`).
  const par = new Map([['g', []], ['q', ['g']]]); const depth = new Map([['g', 0], ['q', 1]]); const votes = []; const seedA = [];
  for (let i = 0; i < N; i++) { const v = `v${i}`; par.set(v, ['q', 'g']); depth.set(v, 2); votes.push(v); let p = v; for (let j = 1; j <= extra; j++) { const id = `n${i}_${j}`; par.set(id, [p]); depth.set(id, 2 + j); p = id; } seedA.push(p); }
  par.set('c', votes.slice()); depth.set('c', 3 + extra);
  const bHolds = new Set(['g', 'q', 'c', ...votes]); for (let i = behind; i < N; i++) for (let j = 1; j <= extra; j++) bHolds.add(`n${i}_${j}`);
  const toldHeld = [...seedA, 'q'].filter((x) => bHolds.has(x));
  const ans = answer(par, depth, ['c'], toldHeld);
  const dups = ans.filter((x) => x !== 'c').length;
  return `  ${N} voters, answerer behind on ${String(behind).padStart(2)} of them: ${ans.includes('c') ? 'close arrives (' + dups + ' duplicates first)' : 'close NOT in the answer: ' + dups + ' duplicates the asker already stores fill all 64'}`;
}
console.log('Part 2 (v3-x2 part 2 shape, told seeds):');
for (const d of [1, 2, 3]) for (const N of [20, 64, 250]) console.log(part2(N, d));
console.log('\nPart 3 (no book; the answerer lacks some of the asker\'s seeds, so it cannot subtract their pasts):');
for (const N of [64, 250]) for (const behind of [10, 40, 63, 64]) if (behind <= N) console.log(part3(N, behind, 1));
console.log('\nPart 3 with the asker asking the next member on completion: the close arrives from the first member that holds');
console.log('every one of the asker\'s seeds it would otherwise resend; with members behind on 64 or more voters, none does yet.');
