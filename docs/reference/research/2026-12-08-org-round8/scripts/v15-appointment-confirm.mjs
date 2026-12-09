// v15-appointment-confirm.mjs: a newcomer's confirmation (V7, law LV4) when the turn records the owner's appointment
// of a new keeper (V2), whose past brings entries no page recorded (design v15, V5's world(T); the v14 rules review,
// finding 4).
//
// The model of v14-volume-root-confirm.mjs (one chain, members joining and leaving on pages, entries naming an `after`
// a few pages behind, the clerk recording what reached it), with the owner (member 0) no longer the clerk (member 1),
// so the owner's own entries are support. At the turn, half the histories record an APPOINTMENT turn: the owner
// signs the appointment with its own heads, so its past brings the owner's entries no page recorded (each naming an
// `after` up to the page it had seen, which is support), and in half of those an unrecorded removal of a member X.
// The appointee writes the turn and every later page. On a phone holding the whole book, T's own batch is judged as
// B3 judges a page's batch: the removal applies at T, and the owner's entries support the pages below T.
// For every entry of the new volume (and every new page), the deepest confirmed page is computed three ways:
//   full: B5 over past(e), which holds the old volume and T's batch;
//   v14:  V7 with Sigma as v14 wrote it: members of world(P) (the appointment included, its removal not applied),
//         confirmed_through and the waiting pages' supporters read within H(P);
//   v15:  V7 with Sigma summarising world(T): T's batch judged as B3 judges a page's, confirmed_through and the
//         waiting pages' supporters read within past(T).
// Also counted: entries of the removed X in the new volume that a newcomer and a full phone judge differently (LV10).
// Deterministic (seeded PRNG). Run from the round-eight folder: node scripts/v15-appointment-confirm.mjs
function splitmix32(seed) { let s = seed >>> 0; return () => { s = (s + 0x9e3779b9) >>> 0; let z = s; z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0; z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0; return ((z ^ (z >>> 16)) >>> 0) / 4294967296; }; }

function run(seed, appointment, removal) {
  const rnd = splitmix32(seed);
  const OWNER = 0, CLERK = 1;
  const pages = [{ k: 0, writer: CLERK, recorded: [], joins: [], leaves: [] }];
  const entries = []; const n0 = 6 + Math.floor(rnd() * 10); let members = new Set(Array.from({ length: n0 }, (_, i) => i)), next = n0;
  const seen = new Map([...members].map((m) => [m, 0]));
  const pendingJoin = [], pendingLeave = [];
  const TURN_AT = 18 + Math.floor(rnd() * 10), LAST = TURN_AT + 1 + 6 + Math.floor(rnd() * 8);
  const c = TURN_AT + 1; let writer = CLERK, appointee = null, X = null;
  for (let k = 1; k <= LAST; k++) {
    for (const mbr of members) {
      if (rnd() < 0.5) seen.set(mbr, Math.min(k - 1, seen.get(mbr) + 1 + Math.floor(rnd() * 2)));
      if (rnd() < 0.45) entries.push({ id: entries.length, by: mbr, after: seen.get(mbr), rec: null });
    }
    if (rnd() < 0.35) pendingJoin.push(next++);
    if (rnd() < 0.25 && members.size > 5) { const arr = [...members].filter((x) => x !== CLERK && x !== OWNER); pendingLeave.push(arr[Math.floor(rnd() * arr.length)]); }
    if (k === c) { // the turn
      const page = { k, writer, recorded: [], joins: [], leaves: [], batch: [] };
      const cands = [...members].filter((x) => x !== OWNER && x !== CLERK);
      if (appointment && cands.length >= 2) {
        appointee = cands[Math.floor(rnd() * cands.length)]; page.writer = appointee;
        // the owner's own heads: its entries no page recorded, each naming an after up to the page it had seen; then
        // (sometimes) an unrecorded removal, then the appointment, naming after the newest page the owner has seen
        const ownSeen = c - 1;
        for (let i = 0, m = 1 + Math.floor(rnd() * 3); i < m; i++) entries.push({ id: entries.length, by: OWNER, after: Math.min(ownSeen, seen.get(OWNER) + 1 + i), rec: null });
        for (const e of entries) if (e.by === OWNER && e.rec === null && e.after < c) page.batch.push(e.id);
        if (removal) { X = cands.filter((x) => x !== appointee)[Math.floor(rnd() * (cands.length - 1))]; }
        const appt = { id: entries.length, by: OWNER, after: ownSeen, rec: null }; entries.push(appt); page.batch.push(appt.id);
      }
      for (const id of page.batch) entries[id].rec = 'T';
      if (X !== null) { page.leaves = [X]; members.delete(X); }
      pages.push(page); writer = page.writer; seen.set(writer, k); continue;
    }
    // the removed X has not heard of its removal (it was never on a page before T): it goes on signing in the new
    // volume, naming the pages it sees; the keeper does not record a non-member's entries
    if (X !== null && k > c && rnd() < 0.6) entries.push({ id: entries.length, by: X, after: Math.max(c, k - 1 - Math.floor(rnd() * 2)), rec: null });
    const page = { k, writer, recorded: [], joins: [], leaves: [] };
    for (const e of entries) if (e.rec === null && e.after < k && rnd() < 0.8 && (k < c ? true : e.after >= c) && !(X !== null && e.by === X && e.after >= c)) { e.rec = k; page.recorded.push(e.id); }
    page.joins = pendingJoin.splice(0); page.leaves = pendingLeave.splice(0).filter((x) => members.has(x) && x !== writer);
    pages.push(page);
    for (const j of page.joins) { members.add(j); seen.set(j, k); }
    for (const l of page.leaves) members.delete(l);
    seen.set(writer, k);
  }
  const memb = [new Set(Array.from({ length: n0 }, (_, i) => i))];
  for (let k = 1; k < pages.length; k++) { const t = new Set(memb[k - 1]); for (const j of pages[k].joins) t.add(j); for (const l of pages[k].leaves) t.delete(l); memb[k] = t; }
  const base = (k, mb = memb) => { const b = new Set(mb[k - 1]); b.delete(pages[k].writer); return b; };
  const H = (k) => { const ids = new Set(); for (let j = 1; j <= k; j++) for (const id of pages[j].recorded) ids.add(id); return ids; };
  const pastT = () => { const s = H(c - 1); for (const id of pages[c].batch || []) s.add(id); return s; };
  function supporters(k, X, pagesIn, mb = memb) { const s = new Set(); for (const id of X) { const e = entries[id]; if (e.after >= k) s.add(e.by); } for (const j of pagesIn) if (j - 1 >= k) s.add(pages[j].writer); void mb; return s; }
  const more = (sup, b) => [...sup].filter((x) => b.has(x)).length * 2 > b.size;
  function fullConfirmed(X, topPage) { const pagesIn = Array.from({ length: topPage }, (_, i) => i + 1); let k = 0; while (k + 1 <= topPage && more(supporters(k + 1, X, pagesIn), base(k + 1))) k++; return k; }
  // two summaries
  function sigma(variant) {
    const scope = variant === 'v15' ? pastT() : H(c - 1);
    const ct = fullConfirmed(scope, c - 1);
    const pend = []; for (let k = ct + 1; k <= c - 1; k++) pend.push({ k, base: base(k), sup: new Set([...supporters(k, scope, Array.from({ length: c - 1 }, (_, i) => i + 1))].filter((x) => base(k).has(x))) });
    const membersT = variant === 'v15' ? memb[c] : memb[c - 1]; // v14: world(P) with the appointment, its removal not applied
    return { ct, pend, membersT };
  }
  const S = { v14: sigma('v14'), v15: sigma('v15') };
  function newcomerConfirmed(Xnew, topPage, s) {
    const mbN = memb.slice(); mbN[c] = s.membersT; for (let k = c + 1; k < pages.length; k++) { const t = new Set(mbN[k - 1]); for (const j of pages[k].joins) t.add(j); for (const l of pages[k].leaves) t.delete(l); mbN[k] = t; }
    const pagesIn = Array.from({ length: topPage - c + 1 }, (_, i) => c + i);
    let k = s.ct;
    for (const p of s.pend) { const sup = new Set([...supporters(p.k, Xnew, pagesIn), ...p.sup]); if (more(sup, p.base)) k = p.k; else return k; }
    while (k + 1 <= topPage && more(supporters(k + 1, Xnew, pagesIn), base(k + 1, mbN))) k++;
    return k;
  }
  const out = { checked: 0, v14: 0, v15: 0, beyond: 0, root: 0, ownerDecides: 0, xDiff14: 0, xDiff15: 0, xEntries: 0 };
  const cases = [];
  const newEntries = entries.filter((e) => e.after >= c && e.rec !== 'T');
  for (const e of newEntries) { const own = entries.filter((x) => x.by === e.by && x.id <= e.id && x.after >= c && x.rec !== 'T').map((x) => x.id); cases.push({ X: new Set([...H(e.after), ...pastT(), ...own]), top: e.after }); }
  for (let j = c; j < pages.length; j++) cases.push({ X: new Set([...H(j), ...pastT()]), top: j });
  for (const { X, top } of cases) {
    const Xnew = new Set([...X].filter((id) => entries[id].after >= c && entries[id].rec !== 'T'));
    const f = fullConfirmed(X, top);
    out.checked++; if (f > S.v15.ct) out.beyond++; if (f >= c) out.root++;
    if (newcomerConfirmed(Xnew, top, S.v14) !== f) out.v14++;
    if (newcomerConfirmed(Xnew, top, S.v15) !== f) out.v15++;
  }
  if (appointment && fullConfirmed(H(c - 1), c - 1) !== fullConfirmed(pastT(), c - 1)) out.ownerDecides++;
  if (X !== null) for (const e of entries) if (e.by === X && e.after >= c) { out.xEntries++; const full = memb[c].has(X), n14 = S.v14.membersT.has(X), n15 = S.v15.membersT.has(X); if (n14 !== full) out.xDiff14++; if (n15 !== full) out.xDiff15++; }
  return out;
}
const firsts = [1, 2, 3].map((s) => splitmix32(s)().toFixed(6));
console.log('PRNG check (first draw of seeds 1, 2, 3, must differ):', firsts.join(' '), new Set(firsts).size === 3 ? 'ok' : 'SAME');
const RUNS = 2000;
for (const [label, appt, rem] of [['plain turns (control)', false, false], ['appointment turns, the owner\'s unrecorded entries in the appointment\'s past', true, false], ['appointment turns with an unrecorded removal of a member X as well', true, true]]) {
  const tot = { checked: 0, v14: 0, v15: 0, beyond: 0, root: 0, ownerDecides: 0, xDiff14: 0, xDiff15: 0, xEntries: 0 }; let h14 = 0, h15 = 0;
  for (let s = 1; s <= RUNS; s++) { const o = run(s * 104729 + (appt ? 7 : 0) + (rem ? 11 : 0), appt, rem); for (const k of Object.keys(tot)) tot[k] += o[k]; if (o.v14) h14++; if (o.v15) h15++; }
  console.log(`\n${label}: ${RUNS} histories, ${tot.checked} (entry, page) checks in the new volume`);
  console.log(`  not vacuous: B5 confirms past confirmed_through in ${tot.beyond} checks and the turn itself in ${tot.root}${appt ? `; the owner's entries in T's batch move confirmed_through in ${tot.ownerDecides} histories` : ''}`);
  console.log(`  v14's Sigma (world(P), supporters within H(P)) differs from B5 over the whole book in ${tot.v14} checks (${h14} histories)`);
  console.log(`  v15's Sigma (world(T), supporters within past(T)) differs in ${tot.v15} checks (${h15} histories)`);
  if (rem) console.log(`  the removed member's new-volume entries: ${tot.xEntries}; judged a member's by a v14 newcomer and not by a full phone: ${tot.xDiff14}; by a v15 newcomer: ${tot.xDiff15}`);
}
