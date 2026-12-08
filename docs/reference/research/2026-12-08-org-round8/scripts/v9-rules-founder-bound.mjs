// v9 Q1/Q5/Q7/row 7/0(e)/9(d): the founder's first-page bound, swept over every (co-founders n, founder's puppet
// co-founders p, honest co-founders still to accept k). Rules critic, 2026-12-08, v9 delta check. Uses the v7 book
// model (v9 changed no book rule). Puppets accept p1 first (so the guard lifts as early as it can), then back p1b.
// The attacker may write p1b himself (O) or through an outside puppet clerk X (B5: "a puppet writer leaves the
// founder in"); the better outcome is reported. Claim under test (Q1): before more than half accepted, the founder
// alone; after, iff p + k >= n/2 ("make at least half"); exactly half of an even number splits.
import { model, analyse } from './critic-orgproto7/v7/v7book.mjs';
const rows = []; let mismatches = 0;
for (let n = 1; n <= 7; n++) for (let p = 0; p <= n; p++) for (let k = 0; k <= n - p; k++) {
  const h = n - p - k; const C = Array.from({ length: n }, (_, i) => 'C' + (i + 1));
  const pup = C.slice(0, p), still = C.slice(p, p + k), hon = C.slice(p + k);
  const outcome = (writer) => {
    const m = model(['O', ...C]);
    m.page('p1', { seq: 1, after: 'F', writer: 'O', joins: ['N'] });
    const ids = ['p1'];
    for (const c of [...pup, ...hon]) { m.entry('acc' + c, { signer: c, after: 'p1' }); ids.push('acc' + c); }
    const accs = ids.filter((x) => x.startsWith('acc')); m.page('p2', { seq: 2, after: 'p1', writer: 'O', prev: accs }); ids.push('p2');
    const guard = analyse(m, ids, { phone: 'N' }).confirmed.p1 === true;
    m.page('p1b', { seq: 1, after: 'F', writer, dev: writer + '#2', joins: writer === 'X' ? ['X'] : ['D'] }); ids.push('p1b');
    if (writer !== 'O') { m.entry('supO', { signer: 'O', after: 'p1b', dev: 'O#2' }); ids.push('supO'); }
    for (const c of still) { m.entry('accb' + c, { signer: c, after: 'p1b' }); ids.push('accb' + c); }
    for (const c of pup) { m.entry('b' + c, { signer: c, after: 'p1b', prev: ['acc' + c] }); ids.push('b' + c); }
    const sups = ids.filter((x) => x === 'supO' || x.startsWith('accb') || /^bC/.test(x)); m.page('rec', { seq: 2, after: 'p1b', writer, dev: writer + '#2', prev: sups }); ids.push('rec');
    const a = analyse(m, ids, { phone: hon[0] || 'N' });
    const res = a.split && a.split.at === 1 ? 'split' : a.canon.includes('p1b') ? 'follow' : 'keep';
    return { guard, res };
  };
  const o = outcome('O'), x = outcome('X'); const order = { keep: 0, split: 1, follow: 2 };
  const best = order[o.res] >= order[x.res] ? o.res : x.res;
  const guard = o.guard;                                     // the guard does not depend on the writer
  const claimed = !guard ? 'follow' : 2 * (p + k) > n ? 'follow' : 2 * (p + k) === n ? 'split' : 'keep';
  if (claimed !== best) mismatches++;
  rows.push({ n, p, k, h, guardLifted: guard, best, claimed, ok: claimed === best });
}
const afterGuard = rows.filter((r) => r.guardLifted);
console.log(JSON.stringify({
  configurations: rows.length, mismatches,
  afterGuard_count: afterGuard.length, afterGuard_attackerWins: afterGuard.filter((r) => r.best !== 'keep').length,
  afterGuard_examples: afterGuard.filter((r) => r.best !== 'keep').slice(0, 8).map((r) => `n${r.n} p${r.p} k${r.k} h${r.h}: ${r.best}`),
  beforeGuard_alwaysFollow: rows.filter((r) => !r.guardLifted).every((r) => r.best === 'follow'), beforeGuard_count: rows.filter((r) => !r.guardLifted).length,
  beforeGuard_exactHalfSplits: rows.filter((r) => !r.guardLifted && r.best === 'split').map((r) => `n${r.n} p${r.p} k${r.k} h${r.h}`),
  honestOnlyAfterGuard_attackerWins: afterGuard.filter((r) => r.p === 0 && r.best !== 'keep').map((r) => `n${r.n} k${r.k} h${r.h}: ${r.best}`),
  firstMismatches: rows.filter((r) => !r.ok).slice(0, 10),
}, null, 1));
