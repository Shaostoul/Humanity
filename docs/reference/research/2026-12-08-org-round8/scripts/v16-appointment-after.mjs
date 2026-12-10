// v16-appointment-after.mjs: can the owner's app sign the appointment of a new clerk after a full crossing page whose
// keeper stops? (design v16, P1 rule 5's appointment line, V2 and law LV8; the v15 rules review, finding 4)
//
// Real caps: MAX_ENTRIES 10,000, VOLUME_FILL 8,192, RESERVE 512 (honest ceiling 9,488: an honest app never signs an
// entry whose past within the volume holds more). S4 as round seven's store has it (org_store.rs:82 on its branch:
// refused when the past already holds MAX_ENTRIES). Pasts are explicit sets of ids, as in v15-s4-brick.mjs. A book
// group: page P-1 holds 8,000 entries; the crossing page P holds h (its keeper then stops, writing no turn). The owner
// has `own` entries no page recorded (signed naming `after` P-1), and in one variant one more entry naming P. The
// appointment names the appointee's joining (in H(P-1)). The APP builds it, as P1 says:
//   v15 (red): `after` the deepest page (P, rule 1); `prev` own heads, the side top and the target; signed only within
//     rule 5's ceiling and S4 (rule 7's self-check); otherwise the app "waits for the turn (book: the keeper's)".
//   v16: when an entry naming P would pass rule 5's ceiling or S4, the owner's appointment of a new clerk names P's
//     `after` as its own `after` and is exempt from rule 5 (S4 still applies); the appointee's turn [P, appointment]
//     records it (V2), admitted by S4's turn exemption.
// Cases: h = 8,198 (an ordinary crossing page: the positive control, signed under both), 9,487, 9,488 (an honest page
// after a keeper outage) and 10,000 (a misbehaving keeper's, past 9,999). Deterministic.
// Run from the round-eight folder: node scripts/v16-appointment-after.mjs
const MAX = 10000, FILL = 8192, RESERVE = 512, CEIL = MAX - RESERVE;
let n = 0; const id = () => 'e' + n++;
const mk = (kind, prevs, extra = {}) => { const past = new Set(); for (const p of prevs) { past.add(p.id); for (const x of p.past) past.add(x); } return { id: id(), kind, prev: prevs.map((p) => p.id), past, ...extra }; };
const s4 = (e) => (e.kind === 'turn' ? true : e.past.size < MAX); // v15/v16 S4: a book turn is exempt
const b1 = (e, after) => { const full = after.past.size + 1 >= FILL; return e.kind === 'page' ? !full : e.kind === 'turn' ? full : true; };
function chainOf(from, count) { let cur = from; const out = []; for (let i = 0; i < count; i++) { cur = mk('entry', [cur]); out.push(cur); } return { head: cur, out }; }
function book(h) { // root -> entries -> P-1 (holding 8,000) -> more entries -> P (holding h)
  n = 0; const root = mk('root', []);
  const a = chainOf(root, 7998); const join = a.out[10]; // the appointee's joining, early in the volume
  const P1 = mk('page', [a.head], { seq: 40 }); // H(P-1) = 8,000
  const b = chainOf(P1, h - 8001); const P = mk('page', [b.head], { seq: 41, after: P1.id });
  return { root, join, P1, P };
}
function appointment(rule, B, own, namesP) {
  const { P1, P, join } = B;
  let ownHead = P1; for (let i = 0; i < own; i++) ownHead = mk('entry', [ownHead], { after: P1.id }); // unrecorded, naming after P-1
  if (namesP) ownHead = mk('entry', [ownHead, P], { after: P.id }); // one entry naming P, where rule 5 allowed it
  const byRule1 = mk('clerk', [ownHead, P, join], { after: P.id });
  const tooFull = byRule1.past.size > CEIL || !s4(byRule1);
  if (rule === 'v15' || !tooFull) { const ok = byRule1.past.size <= CEIL && s4(byRule1); return { appt: ok ? byRule1 : null, built: byRule1, after: 'P', why: ok ? '' : (byRule1.past.size > CEIL ? 'past rule 5\'s ceiling' : 'refused by S4') }; }
  const appt = mk('clerk', [ownHead, P1, join], { after: P1.id }); // v16: P's after; exempt from rule 5; S4 applies
  return { appt: s4(appt) ? appt : null, built: appt, after: 'P-1', why: s4(appt) ? '' : 'refused by S4' };
}
let reds = 0, greens = 0, controls = 0, cases = 0;
console.log(`Real caps: MAX_ENTRIES ${MAX}, VOLUME_FILL ${FILL}, honest ceiling ${CEIL}; the keeper writes P and stops.`);
for (const h of [8198, 9487, 9488, 10000]) {
  for (const [own, namesP] of [[40, false], [0, true]]) {
    const B = book(h); if (namesP && B.P.past.size + 1 + 1 > CEIL + 1 && h !== 8198) { /* naming P only where rule 5 allowed it */ }
    const allowNamesP = namesP && (B.P.past.size + 1 <= CEIL) && (B.P.past.size + 1 < MAX);
    if (namesP && !allowNamesP) continue;
    const label = `H(P) ${h}${h === 10000 ? ' (past 9,999)' : ''}, the owner's unrecorded entries ${own}${namesP ? ', one entry naming P' : ''}`;
    console.log(`\n${label}:`);
    const out = {};
    for (const rule of ['v15', 'v16']) {
      const B2 = book(h); const r = appointment(rule, B2, own, allowNamesP);
      let turnLine = 'no turn can follow P: the group stops (no keeper, no appointment)';
      let live = false;
      if (r.appt) { const T = mk('turn', [B2.P, r.appt], { seq: 42 }); live = b1(T, B2.P) && s4(T); turnLine = `the appointee's turn [P, appointment] past ${T.past.size}: B1 ${b1(T, B2.P) ? 'valid' : 'invalid'}, S4 ${s4(T) ? 'admitted (the turn exemption)' : 'REFUSED'}, within 2 x MAX_ENTRIES ${T.past.size <= 2 * MAX}`; }
      console.log(`  ${rule}: the app builds the appointment naming after ${r.after}, past ${r.built.past.size}: ${r.appt ? 'SIGNED' : 'not signed (' + r.why + '; the app waits for a turn that never comes)'}; ${turnLine}`);
      out[rule] = live;
    }
    if (h === 8198) { if (out.v15 && out.v16) controls++; }
    else { cases++; if (!out.v15) reds++; if (out.v16) greens++; }
  }
}
console.log(`\nSummary: the ordinary crossing page lets both rules appoint and turn (${controls} of 2 controls); after a full crossing page v15's app cannot appoint in ${reds} of ${cases} cases (it can only where the owner had already named P within the ceiling) and v16's appoints and the appointee turns in ${greens} of ${cases}.`);
