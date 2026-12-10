// orgrules15-dispute-stop.mjs: V3's S2 clause "(during an ownership dispute, whoever owned before it)" against the
// following rule ("its writer is the owner, or holds a role ranked above member, in this app's own current state"),
// P1 rule 13 (only "the owner's designated device" and organisers' devices turn) and V6 (Σ's owner or above member).
// Q5's double handover (Ana hands to Ben, then from an old copy to her second account Ana2) in a no-book group with no
// organisers: H3 makes it a dispute (nobody owns, the giver a plain member, takers keep their rank), which lasts while
// a self-owned taker refuses to decline (5.4 (iii)); Q5: "meanwhile nobody can appoint or remove organisers".
import { makeLog, fold, aboveIn } from './orgrules15-lib.mjs';
const { E, add, pastOf } = makeLog(); const heads = new Map();
const sign = (by, kind, body = {}, targets = [], from = null) => { const own = from !== null ? [from] : heads.has(by) ? [heads.get(by)] : []; const e = add({ kind, by, vol: 0, ...body, prev: [...new Set([...own, ...targets])] }); e.pastSet = pastOf(e.n); heads.set(by, e.n); return e; };
sign('Ana', 'found'); for (const w of ['Ben', 'Ana2', 'Cara', 'Dev']) sign(w, 'accept', {}, [0]);
const oldCopy = heads.get('Ana');
const h1 = sign('Ana', 'handover', { who: 'Ben' });
const h2 = sign('Ana', 'handover', { who: 'Ana2' }, [], oldCopy); // from an old copy: does not see h1
for (let i = 0; i < 70; i++) sign(['Ben', 'Cara', 'Dev', 'Ana2'][i % 4], 'merge', {}, [heads.get(['Ben', 'Cara', 'Dev', 'Ana2'][(i + 1) % 4])]);
const all = new Set(E.map((e) => e.n)); const st = fold(E, all);
console.log(`state on every phone: dispute ${st.dispute}, owner ${st.owner}, organisers ${[...st.role.entries()].filter(([, r]) => r === 'organiser').length}; the giver before the dispute: Ana`);
const T = add({ kind: 'turn', by: 'Ana', vol: 0, prev: [...all].filter((n) => !E.some((e) => e.prev.includes(n))) });
const sT = fold(E, pastOf(T.n));
const s2 = aboveIn(sT, 'Ana') || (sT.dispute && 'Ana' === 'Ana'); // V3's S2: owner/above member, or during a dispute whoever owned before it
console.log(`a turn by Ana (who owned before the dispute): S2 ${s2 ? 'VALID (the dispute clause)' : 'refused'}; followed by a phone whose state has Ana ${aboveIn(st, 'Ana') ? 'owner or above member' : 'a plain member'}: ${aboveIn(st, 'Ana') ? 'yes' : 'NO'}`);
for (const who of ['Ben', 'Ana2', 'Cara', 'Dev']) console.log(`  ${who}: P1 rule 13 signs a turn on its device: ${who === st.owner || st.role.get(who) === 'organiser' ? 'yes' : 'no'}`);
console.log('So no device signs a turn and no phone would follow one; honest apps stop at the ceiling (P1 rule 5) and stay stopped while Ana2 never declines. The S2 clause admits a turn nothing signs or follows.');
