// v3-B1h: the same model as v3-b1-ring-drain.mjs with NO colluders (K=0): an honest organiser O posts BURST
// changes each morning (a cart-day schedule); V opens the app only after VOFF days and then votes.
// v3-B1: v3's absorption bound (P1 rule 2) and daily carry (rule 8 c), modelled exactly as worded, with k
// plain members in a ring ("two keys feeding each other"). No book (every honest entry absorbs).
// Rules implemented (section 1.10 of org-round8-design.md v3):
//  - brings in: entries of a candidate's past the entry being built would not otherwise hold (own heads,
//    targets).  carried on from: some entry by ANOTHER signer has it in its past (store-wide).
//  - rule 2 targets: together bring in at most OWN_UNSEEN_MAX (128) of any one signer; a vote whose
//    question would break it leaves it out ("this vote carries too much history to be counted").
//  - rule 2 optional absorption: each current member's deepest stored entry (one per member), in rotation
//    order, taken while everything optional together brings in at most ABSORB (16) of any one signer.
//  - rule 8 (c): another current member with entries no other member has carried on from, when no carry
//    naming them is dated within the last day -> one carry naming each such member's deepest entry within
//    rule 2's bound. At most one carry an hour per phone. Who carries: the first phone to open (O, the
//    organiser's always-on desktop, then W, then V; carries are seen by the next phone at once, the
//    design's best case: no storm).
// The colluders, each hour, extend the ring (X, Y, X, Y ... each entry following the previous) so that its
// tip is by a colluder no carry named within the last day (they read every carry: they are members).
// At the end of each day O asks a question; V and W try to vote on it.
// Env: K (colluders, default 2; 0 = control), DAYS (default 3), VOFF (days V is offline at the start).
const BURST = Number(process.env.BURST || 0); const K = Number(process.env.K ?? 2), DAYS = Number(process.env.DAYS || 3), VOFF = Number(process.env.VOFF || 0);
const OU = 128, ABSORB = 16, HOUR = 1, DAY = 24;
const E = new Map(); let seq = 0;
function sign(signer, prev, at, kind = 'entry', targets = []) {
  const id = `${signer}${++seq}`;
  const past = new Set([id]); let depth = 0;
  for (const p of prev) { for (const x of E.get(p).past) past.add(x); depth = Math.max(depth, E.get(p).depth + 1); }
  E.set(id, { id, signer, prev, past, at, kind, targets, depth });
  return id;
}
const honest = ['O', 'W', 'V'];
const coll = Array.from({ length: K }, (_, i) => 'X' + i);
const members = [...honest, ...coll];
const g = sign('O', [], 0, 'founding');
const heads = new Map(); // signer -> own head (one device each)
for (const m of members) heads.set(m, sign(m, [g], 0, 'join'));
const hold = (s) => E.get(heads.get(s)).past;
const bySigner = (set) => { const c = new Map(); for (const x of set) { const s = E.get(x).signer; c.set(s, (c.get(s) || 0) + 1); } return c; };
const over = (set, cap) => [...bySigner(set).values()].some((n) => n > cap);
function carriedOn(id) { const s = E.get(id).signer; for (const f of E.values()) if (f.signer !== s && f.past.has(id)) return true; return false; }
const ofSigner = (m) => [...E.values()].filter((e) => e.signer === m).sort((a, b) => b.depth - a.depth || (a.id < b.id ? -1 : 1));
// Build an honest entry by `s` at `at` with explicit targets (already bound-checked) plus optional absorption.
function honestEntry(s, at, kind, targets) {
  const base = new Set(hold(s)); for (const t of targets) for (const x of E.get(t).past) base.add(x);
  const opt = []; const optIn = new Set();
  for (const m of members) { if (m === s) continue; const d = ofSigner(m)[0]; if (!d || base.has(d.id)) continue;
    const add = new Set(optIn); for (const x of d.past) if (!base.has(x)) add.add(x);
    if (!over(add, ABSORB)) { opt.push(d.id); for (const x of add) optIn.add(x); } }
  const id = sign(s, [heads.get(s), ...targets, ...opt], at, kind, targets);
  heads.set(s, id); return { id, opt: opt.length };
}
const named = (m, t) => [...E.values()].some((e) => e.kind === 'carry' && e.at > t - DAY && e.targets.some((x) => E.get(x).signer === m));
function carry(P, t) {
  const quals = members.filter((m) => m !== P && !named(m, t) && ofSigner(m).some((e) => !carriedOn(e.id)));
  if (!quals.length) return null;
  const base = new Set(hold(P)); const taken = []; const inSet = new Set();
  for (const m of quals) for (const e of ofSigner(m)) {
    if (base.has(e.id) || inSet.has(e.id)) break;
    const add = new Set(inSet); for (const x of e.past) if (!base.has(x)) add.add(x);
    if (!over(add, OU)) { taken.push(e.id); for (const x of add) inSet.add(x); break; }
  }
  if (!taken.length) return null;
  const r = honestEntry(P, t, 'carry', taken);
  return { id: r.id, names: taken.map((x) => E.get(x).signer), brought: inSet.size };
}
function extendRing(t) {
  if (!K) return;
  const fresh = coll.filter((c) => !named(c, t));
  if (!fresh.length) return;
  // enough new ring entries that a carry can take a full 128 of every colluder, ending on a fresh colluder
  let tip = heads.get(coll[0]); for (const c of coll) if (E.get(heads.get(c)).depth > E.get(tip).depth) tip = heads.get(c);
  const n = OU * K + K; let i = 0; let who = E.get(tip).signer;
  const order = () => coll[(coll.indexOf(who) + 1) % K];
  while (i < n || who !== fresh[0]) { who = order(); tip = sign(who, [tip, heads.get(who)], t); heads.set(who, tip); i++; }
}
const lines = [];
const ringIn = (s) => { const c = bySigner(hold(s)); return coll.reduce((a, x) => a + (c.get(x) || 0), 0); };
for (let day = 0; day < DAYS; day++) {
  for (let h = 1; h <= 24; h++) {
    const t = day * DAY + h;
    extendRing(t);
    if (BURST && h === 9) for (let b = 0; b < BURST; b++) honestEntry('O', t, 'listing', []);
    for (const P of honest) { if (P === 'V' && day < VOFF) continue; const c = carry(P, t); if (c) lines.push(`  day ${day + 1} h${String(h).padStart(2)}: ${P} carries, naming ${c.names.join('+')}, brings in ${c.brought}`); }
  }
  const q = honestEntry('O', day * DAY + 24, 'question', []).id;
  const votes = [];
  for (const v of ['W', 'V']) {
    if (v === 'V' && day < VOFF) { votes.push(`V offline`); continue; }
    const add = new Set(); for (const x of E.get(q).past) if (!hold(v).has(x)) add.add(x);
    const c = bySigner(add); const worst = Math.max(0, ...c.values());
    const counted = worst <= OU;
    if (counted) honestEntry(v, day * DAY + 24, 'vote', [q]); else honestEntry(v, day * DAY + 24, 'vote', []);
    votes.push(`${v}'s vote ${counted ? 'counted' : 'NOT COUNTED'} (O's question brings in up to ${worst} of one signer, bound ${OU})`);
  }
  lines.push(`end of day ${day + 1}: ring entries in each honest past: O ${ringIn('O')}, W ${ringIn('W')}, V ${ringIn('V')} | past sizes O ${hold('O').size}, W ${hold('W').size}, V ${hold('V').size} | ${votes.join('; ')}`);
}
console.log(`O posts ${BURST} changes each morning; k = ${K} colluding plain members in a ring${K ? '' : ' (control: none)'}; ${DAYS} days; V offline for the first ${VOFF} day(s)`);
console.log(lines.join('\n'));
const perDay = ringIn('O') / DAYS;
console.log(`ring entries entering O's history per day: ${perDay.toFixed(0)} (v3 section 6 (g): "at most 128 a day ... Two members feeding each other add nothing except through targets")`);
if (K) console.log(`days for the ring alone to bring O's history to MAX_ENTRIES - RESERVE (9,488): ${(9488 / perDay).toFixed(1)}`);
