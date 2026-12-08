// v10 check: unchanged C4' membership fact, re-run. N3 is real under C4' (the rules critic's own membership model, copied from critic-orgproto7\v8\v8_rows_relay.mjs):
// organiser A removes M (rM); B, ranked above A, demotes A without seeing rM (dA voids rM); the owner O removes B
// without seeing dA (rB voids dA, so rM applies again). Storing rB turns M from current to lost; rB is not a
// removal of M, not an N5 withdrawal and does not void M's joining: v9's listed write triggers do not fire.
const NEVER_VOID = new Set(['vote', 'accept', 'leave', 'merge', 'carry', 'page', 'decline']);
function world() {
  const E = new Map(); const add = (id, o) => { E.set(id, { id, prev: [], ...o }); return id; };
  const past = (id) => { const s = new Set(); const st = [...E.get(id).prev]; while (st.length) { const x = st.pop(); if (!s.has(x)) { s.add(x); st.push(...E.get(x).prev); } } return s; };
  const voidedIn = (cut) => { let v = new Set(); for (let i = 0; i < 8; i++) { const n = new Set();
      for (const r of cut) { const e = E.get(r); if (!['remove', 'demote'].includes(e.kind) || v.has(r)) continue; const seen = past(r);
        for (const x of cut) { const a = E.get(x); if (a.signer === e.target && x !== r && !seen.has(x) && !NEVER_VOID.has(a.kind)) n.add(x); } }
      if (n.size === v.size && [...n].every((x) => v.has(x))) break; v = n; } return v; };
  const member = (who, cut) => { const v = voidedIn(cut);
    return [...cut].some((a) => { const e = E.get(a); if (e.kind !== 'accept' || e.signer !== who || !cut.has(e.invite) || v.has(e.invite)) return false;
      return ![...cut].some((r) => E.get(r).kind === 'remove' && E.get(r).target === who && !v.has(r) && past(r).has(a)); }); };
  return { E, add, member };
}
const w = world();
w.add('iB', { kind: 'invite', signer: 'O' }); w.add('jB', { kind: 'accept', signer: 'B', invite: 'iB', prev: ['iB'] });
w.add('iA', { kind: 'invite', signer: 'O', prev: ['jB'] }); w.add('jA', { kind: 'accept', signer: 'A', invite: 'iA', prev: ['iA'] });
w.add('iM', { kind: 'invite', signer: 'O', prev: ['jA'] }); w.add('jM', { kind: 'accept', signer: 'M', invite: 'iM', prev: ['iM'] });
w.add('rM', { kind: 'remove', signer: 'A', target: 'M', prev: ['jM'] });
w.add('dA', { kind: 'demote', signer: 'B', target: 'A', prev: ['jM'] });   // has not seen rM
w.add('rB', { kind: 'remove', signer: 'O', target: 'B', prev: ['jM'] });   // has seen neither rM nor dA
const BG = ['iB', 'jB', 'iA', 'jA', 'iM', 'jM'];
let cut = new Set(BG); const seq = [];
seq.push(`start: M ${w.member('M', cut) ? 'current' : 'lost'}`);
for (const id of ['rM', 'dA', 'rB']) { cut.add(id); seq.push(`+${id}: M ${w.member('M', cut) ? 'current' : 'lost'}`); }
console.log(seq.join('  |  '));
const cut2 = new Set([...BG, 'rM', 'dA']); console.log(`a device holding rM and dA but not rB: M ${w.member('M', cut2) ? 'current' : 'lost'} (it holds rM, the loss a row tagged by "the loss entry" names)`);
