// v14-volume-root-confirm.mjs: a newcomer who holds only the new volume, its turn page and the summary confirms
// exactly the pages that B5 confirms for a phone holding the whole book (design v14, 5.10 V7, law LV4).
//
// A model of B5's confirmation on one chain (no competing pages: E_s is not what this checks). Members join and
// leave on pages, sign entries naming an `after` a few pages behind, and the clerk's pages record what reached
// them. A member SUPPORTS page k when an entry of theirs names an after at or above k (one chain); page k is
// CONFIRMED within X when page k-1 is and the signers in X supporting k are more than half of base(k) (the members
// of the world of page k-1, the writer of k left out). The volume turns at page c (empty, after page c-1). The
// summary holds: the members of world(c-1); confirmed_through (the deepest page confirmed within H(c-1)); and for
// each page above it up to c-1, its base and the supporters H(c-1) already shows. For every entry e of the new
// volume and every page from confirmed_through + 1 up, "confirmed within past(e)" is computed twice:
//   full: B5 over past(e), which holds the old volume;   newcomer: over past(e) cut at the turn, plus the summary.
// Reds: (r1) the summary without the supporters H(c-1) shows; (r2) every waiting page's base taken as the
// summary's members; (r3) the root taken as confirmed on its own support alone, the waiting pages skipped.
// Deterministic (seeded PRNG). Run from the round-eight folder: node scripts/v14-volume-root-confirm.mjs
function splitmix32(seed) { let s = seed >>> 0; return () => { s = (s + 0x9e3779b9) >>> 0; let z = s; z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0; z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0; return ((z ^ (z >>> 16)) >>> 0) / 4294967296; }; }

function run(seed) {
  const rnd = splitmix32(seed);
  const pages = [{ k: 0, writer: 0, recorded: [], joins: [], leaves: [] }]; // page 0 = the founding, always confirmed
  const entries = []; const n0 = 6 + Math.floor(rnd() * 10); let members = new Set(Array.from({ length: n0 }, (_, i) => i)), next = n0;
  const seen = new Map([...members].map((m) => [m, 0])); // the newest page each member has seen
  const pendingJoin = [], pendingLeave = [];
  const TURN_AT = 18 + Math.floor(rnd() * 10), LAST = TURN_AT + 1 + 6 + Math.floor(rnd() * 8);
  let clerk = 0;
  for (let k = 1; k <= LAST; k++) {
    // between pages: members sign entries; some learn of newer pages
    for (const mbr of members) {
      if (rnd() < 0.5) seen.set(mbr, Math.min(k - 1, seen.get(mbr) + 1 + Math.floor(rnd() * 2)));
      if (rnd() < 0.45) entries.push({ id: entries.length, by: mbr, after: seen.get(mbr), rec: null });
    }
    if (rnd() < 0.35) pendingJoin.push(next++);
    if (rnd() < 0.25 && members.size > 4) { const arr = [...members].filter((x) => x !== clerk); pendingLeave.push(arr[Math.floor(rnd() * arr.length)]); }
    const page = { k, writer: clerk, recorded: [], joins: [], leaves: [] };
    if (k === TURN_AT + 1) { pages.push(page); seen.set(clerk, k); continue; } // the turn: records nothing
    // the clerk records what reached it (entries naming an after below this page), and the membership changes
    for (const e of entries) if (e.rec === null && e.after < k && rnd() < 0.8 && (k <= TURN_AT || e.after > TURN_AT)) { e.rec = k; page.recorded.push(e.id); }
    page.joins = pendingJoin.splice(0); page.leaves = pendingLeave.splice(0).filter((x) => members.has(x));
    pages.push(page);
    for (const j of page.joins) { members.add(j); seen.set(j, k); }
    for (const l of page.leaves) members.delete(l);
    seen.set(clerk, k);
  }
  // entries of the old volume signed after the crossing page and never recorded stay inert (rec null); entries naming
  // an after at or above the turn belong to the new volume
  const c = TURN_AT + 1;
  // membership in the world of page k: the founding's members, then each page's joins and leaves up to k
  const memb = [new Set(Array.from({ length: n0 }, (_, i) => i))];
  for (let k = 1; k < pages.length; k++) { const t = new Set(memb[k - 1]); for (const j of pages[k].joins) t.add(j); for (const l of pages[k].leaves) t.delete(l); memb[k] = t; }
  const base = (k) => { const b = new Set(memb[k - 1]); b.delete(pages[k].writer); return b; };
  const H = (k) => { const ids = new Set(); for (let j = 1; j <= k; j++) for (const id of pages[j].recorded) ids.add(id); return ids; };
  // support for page k within X: signers of entries in X naming an after >= k, and writers of pages in X above k
  function supporters(k, X, pagesIn) { const s = new Set(); for (const id of X) { const e = entries[id]; if (e.after >= k) s.add(e.by); } for (const j of pagesIn) if (j - 1 >= k) s.add(pages[j].writer); return s; }
  const more = (sup, b) => [...sup].filter((x) => b.has(x)).length * 2 > b.size;
  function fullConfirmed(X, topPage) { // B5 over X (entry ids) plus pages 1..topPage: returns the deepest confirmed page
    const pagesIn = Array.from({ length: topPage }, (_, i) => i + 1); let k = 0;
    while (k + 1 <= topPage && more(supporters(k + 1, X, pagesIn), base(k + 1))) k++;
    return k;
  }
  const Hc1 = H(c - 1);
  const ct = fullConfirmed(Hc1, c - 1);
  const sigma = { members: memb[c - 1], ct, pending: [] };
  for (let k = ct + 1; k <= c - 1; k++) sigma.pending.push({ k, base: base(k), sup: new Set([...supporters(k, Hc1, Array.from({ length: c - 1 }, (_, i) => i + 1))].filter((x) => base(k).has(x))) });
  function newcomerConfirmed(Xnew, topPage, variant) { // Xnew: entry ids of the new volume; pages c..topPage held
    const pagesIn = Array.from({ length: topPage - c + 1 }, (_, i) => c + i);
    let k = ct;
    if (variant === 'r3') { k = c - 1; } else {
      for (const p of sigma.pending) {
        const b = variant === 'r2' ? (() => { const s = new Set(sigma.members); s.delete(pages[p.k].writer); return s; })() : p.base;
        const sup = new Set([...supporters(p.k, Xnew, pagesIn), ...(variant === 'r1' ? [] : p.sup)]);
        if (more(sup, b)) k = p.k; else return k;
      }
    }
    while (k + 1 <= topPage && more(supporters(k + 1, Xnew, pagesIn), base(k + 1))) k++;
    return k;
  }
  // every entry of the new volume (and every new page) as e: its past
  const out = { checked: 0, same: 0, r1: 0, r2: 0, r3: 0, beyond: 0, root: 0, pendingMax: sigma.pending.length, churn: 0 };
  const newEntries = entries.filter((e) => e.after >= c);
  const cases = [];
  for (const e of newEntries) { const own = entries.filter((x) => x.by === e.by && x.id <= e.id && x.after >= c).map((x) => x.id); cases.push({ X: new Set([...H(e.after), ...own]), top: e.after }); }
  for (let j = c; j < pages.length; j++) cases.push({ X: H(j), top: j });
  for (const { X, top } of cases) {
    const Xnew = new Set([...X].filter((id) => entries[id].after >= c));
    const f = fullConfirmed(X, top), n = newcomerConfirmed(Xnew, top);
    out.checked++; if (f === n) out.same++; if (f > ct) out.beyond++; if (f >= c) out.root++;
    if (newcomerConfirmed(Xnew, top, 'r1') !== f) out.r1++;
    if (newcomerConfirmed(Xnew, top, 'r2') !== f) out.r2++;
    if (newcomerConfirmed(Xnew, top, 'r3') !== f) out.r3++;
  }
  for (let k = 1; k < c; k++) if (pages[k].joins.length || pages[k].leaves.length) out.churn++;
  return out;
}
const firsts = [1, 2, 3].map((s) => splitmix32(s)().toFixed(6));
console.log('PRNG check (first draw of seeds 1, 2, 3, must differ):', firsts.join(' '), new Set(firsts).size === 3 ? 'ok' : 'SAME');
const RUNS = 2000; const tot = { checked: 0, same: 0, r1: 0, r2: 0, r3: 0, beyond: 0, root: 0 }; let runsR1 = 0, runsR2 = 0, runsR3 = 0, pmax = 0, psum = 0;
for (let s = 1; s <= RUNS; s++) { const o = run(s * 104729); for (const k of Object.keys(tot)) tot[k] += o[k]; if (o.r1) runsR1++; if (o.r2) runsR2++; if (o.r3) runsR3++; pmax = Math.max(pmax, o.pendingMax); psum += o.pendingMax; }
console.log(`\n${RUNS} histories with members joining and leaving on pages; ${tot.checked} (entry, page) checks in the new volume`);
console.log(`waiting pages listed in the summary: ${(psum / RUNS).toFixed(1)} on average, ${pmax} at most`);
console.log(`not vacuous: B5 confirms past confirmed_through in ${tot.beyond} checks, and the turn page itself in ${tot.root}`);
console.log(`newcomer rule (summary with bases and supporters) equals B5 over the whole book: ${tot.same} of ${tot.checked}`);
console.log(`red r1, no supporters in the summary:            differs in ${tot.r1} checks (${runsR1} histories)`);
console.log(`red r2, every base taken as the summary's members: differs in ${tot.r2} checks (${runsR2} histories)`);
console.log(`red r3, the root confirmed on its own support:     differs in ${tot.r3} checks (${runsR3} histories)`);
