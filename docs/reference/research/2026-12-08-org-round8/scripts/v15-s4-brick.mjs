// v15-s4-brick.mjs: can a keeper who fills its crossing page to the brim make the turn impossible? (design v15, S4's
// turn exemption, V1, V2 and law LV8's negative test; the v14 rules review, finding 3)
//
// Real caps: MAX_ENTRIES 10,000, VOLUME_FILL 8,192, RESERVE 512 (honest ceiling 9,488). S4 as round seven's store
// has it (crates/humanity-protocol/src/org_store.rs:82 on its branch, commit f466b3ba7: `if past >= max_entries`):
// an entry whose past within its volume already holds MAX_ENTRIES is not admitted. Pasts are explicit sets of ids.
// B1 (v14): a page that is not a turn and whose `after` holds VOLUME_FILL entries of its volume is invalid.
// Cases: an honest crossing page (H(P) = 9,488) and a misbehaving keeper's (past 9,999, so H(P) = 10,000); for each,
// the next ordinary page, an ordinary entry naming `after` P, the keeper's turn [P], and the new keeper's turn
// [P, the owner's appointment], the appointment carrying 40 of the owner's entries no page recorded.
//   v14 S4 (red): no exemption.   v15 S4: a turn is exempt; its past is H(P) plus at most the appointment's past,
//   each of which S4 admitted, so it is at most 2 x MAX_ENTRIES.
// Deterministic. Run from the round-eight folder: node scripts/v15-s4-brick.mjs
const MAX_ENTRIES = 10000, VOLUME_FILL = 8192, RESERVE = 512;
let n = 0; const id = () => 'e' + n++;
const entry = (kind, prev, past, extra = {}) => ({ id: id(), kind, prev, past, ...extra });
const withPast = (kind, prevEntries, extra) => { const past = new Set(); for (const p of prevEntries) { past.add(p.id); for (const x of p.past) past.add(x); } return entry(kind, prevEntries.map((p) => p.id), past, extra); };
function admitS4(e, rule) { if (rule === 'v15' && e.kind === 'turn') return true; return e.past.size < MAX_ENTRIES; }
function validB1(e, after) { const full = after.past.size + 1 >= VOLUME_FILL; if (e.kind === 'page') return !full; if (e.kind === 'turn') return full; return true; }

function crossing(pastSize) { // a chain of volume entries (the root counts as one), then the crossing page P recording them
  n = 0; const root = entry('root', [], new Set()); let chain = [root];
  // build pastSize - 1 entries in a few long chains, then P names their heads
  const heads = []; let cur = root, made = 1;
  while (made < pastSize) { const e = withPast('entry', [cur]); made++; cur = e; if (made % 2500 === 0) { heads.push(cur); cur = root; } }
  heads.push(cur);
  const P = withPast('page', heads, { seq: 41 });
  void chain; return { root, P };
}
function caseRun(label, pastSize) {
  const { root, P } = crossing(pastSize);
  const Hp = P.past.size + 1;
  const nextPage = withPast('page', [P], { seq: 42 });
  const ordinary = withPast('vote', [P], { after: P.id });
  const T = withPast('turn', [P], { seq: 42 });
  // the owner's appointment, signed with its own heads: 40 of its entries no page recorded. It names `after` P when
  // S4 admits that (P1 rule 7's self-check); after a full P every entry naming P is refused, so the owner's admitted
  // entries, and the appointment, name a page below P (here the root, which P holds)
  const base = admitS4(withPast('entry', [P]), 'v14') ? P : root;
  let ownerHead = withPast('entry', [base]); for (let i = 1; i < 40; i++) ownerHead = withPast('entry', [ownerHead]);
  const appt = withPast('clerk', [ownerHead], { after: base.id });
  const T2 = withPast('turn', [P, appt], { seq: 42 });
  console.log(`\n${label}: P's past ${P.past.size}, H(P) ${Hp}; S4 admits P: ${admitS4(P, 'v14')}`);
  console.log(`  (the owner's appointment names after ${base === P ? 'P' : 'a page below P'}; its past ${appt.past.size}; S4 admits it: ${admitS4(appt, 'v14')})`);
  for (const [what, e] of [['the next ordinary page after P', nextPage], ['an ordinary entry naming after P', ordinary], ['the keeper\'s turn [P]', T], ['the new keeper\'s turn [P, appointment]', T2]]) {
    const b1 = validB1(e, P);
    console.log(`  ${what.padEnd(40)} past ${String(e.past.size).padStart(6)}: B1 ${b1 ? 'valid' : 'invalid'}; v14 S4 ${admitS4(e, 'v14') ? 'admitted' : 'REFUSED'}; v15 S4 ${admitS4(e, 'v15') ? 'admitted' : 'REFUSED'}`);
  }
  const bound = Hp + appt.past.size + 1;
  console.log(`  the exemption's bound: the turn's past ${T2.past.size} <= H(P) + the appointment's past + 1 = ${bound} <= 2 x MAX_ENTRIES (${2 * MAX_ENTRIES}): ${T2.past.size <= bound && bound <= 2 * MAX_ENTRIES}`);
  const anyway = (rule) => [T, T2].some((t) => validB1(t, P) && admitS4(t, rule)) || validB1(nextPage, P) && admitS4(nextPage, rule);
  console.log(`  something can follow P on its chain: v14 ${anyway('v14') ? 'yes' : 'NO (the chain is bricked; only a competing page at P\'s number, needing more than half of its base to tap Keep)'}; v15 ${anyway('v15') ? 'yes' : 'NO'}`);
  // the next volume: its first entry counts the root as one entry of its past within its volume
  const first = { past: new Set([T.id]) };
  console.log(`  the next volume's first entry: past within its volume ${first.past.size}, admitted ${first.past.size < MAX_ENTRIES}`);
}
console.log(`Real caps: MAX_ENTRIES ${MAX_ENTRIES}, VOLUME_FILL ${VOLUME_FILL}, RESERVE ${RESERVE} (honest ceiling ${MAX_ENTRIES - RESERVE})`);
caseRun('Positive control, an honest crossing page', MAX_ENTRIES - RESERVE - 1);
caseRun('A misbehaving keeper fills the crossing page to MAX_ENTRIES - 1', MAX_ENTRIES - 1);
