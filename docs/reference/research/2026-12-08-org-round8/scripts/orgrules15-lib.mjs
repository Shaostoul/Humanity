// orgrules15-lib.mjs: a small no-book model for the v15 option-A traces (rules critic, round eight v15).
// Entries are created in order, so creation order (id) is a topological order and a fold that walks a set by id is a
// function of the set. The fold is a stand-in for standing: roles, removals, handovers (two concurrent completions by
// one giver are a dispute: nobody owns, the giver is a plain member, takers keep their rank, H2/H3).
export const REAL = { FILL: 8192, MAX: 10000, RESERVE: 512, ORG_STEP: 512, ORG_STAGGER: 64, ORG_CAP: 9472 };
export function makeLog() {
  const E = []; // index = numeric id
  const add = (e) => { e.n = E.length; e.id = 'e' + String(e.n).padStart(6, '0'); E.push(e); return e; };
  const pastOf = (n) => { const seen = new Set(), st = [...E[n].prev]; while (st.length) { const x = st.pop(); if (seen.has(x)) continue; seen.add(x); for (const p of E[x].prev) st.push(p); } return seen; };
  return { E, add, pastOf };
}
// fold over a set of numeric ids (volume 0 only): roles and ownership
export function fold(E, ids) {
  const role = new Map(), done = new Map(); let owner = null, dispute = false, before = null;
  const sorted = [...ids].filter((n) => E[n].vol === 0).sort((a, b) => a - b);
  for (const n of sorted) {
    const e = E[n];
    const above = (k) => k === owner || role.get(k) === 'organiser';
    if (e.kind === 'found') { owner = e.by; role.set(e.by, 'member'); }
    else if (e.kind === 'accept') role.set(e.by, 'member');
    else if (e.kind === 'remove' && above(e.by) && e.who !== owner && role.has(e.who)) role.delete(e.who);
    else if (e.kind === 'assign' && e.by === owner && role.has(e.who)) role.set(e.who, e.role);
    else if (e.kind === 'handover') {
      const prior = done.get(e.by);
      if (prior !== undefined && !e.pastSet.has(prior)) { dispute = true; owner = null; } // a second completion that did not see the first
      else if (e.by === owner && role.has(e.who)) { before = owner; owner = e.who; if (role.get(e.who) === 'organiser') role.set(e.who, 'member'); }
      done.set(e.by, n);
    }
  }
  return { role, owner, dispute, before };
}
export const aboveIn = (st, k) => k === st.owner || st.role.get(k) === 'organiser';
