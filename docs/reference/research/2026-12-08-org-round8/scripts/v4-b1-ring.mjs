// v4-B1: v3-b1-ring-drain's ring, under v4's rules as worded (section 5.9), both modes.
//  NO BOOK: prev = own heads + the act's targets + "the closes this phone holds and has not yet carried on
//   from"; no optional absorption; no rule 8 (c); rule 8 carries only closes. Rule 6: an act whose targets
//   bring in more than 5% of the remaining life is signed only if the person agrees (modelled: they refuse,
//   except in variant COUNT=1, where the closer taps "Count" on a colluder's heavy vote once, on day 2).
//  BOOK: prev = own heads + side top + targets. The clerk (O, always on) writes a page each hour when something
//   waits, recording each current member's latest entry whose unrecorded part fits RECORD_DAY (128 of any one
//   member's entries a day, by the clerk's clock), votes first. S4b': no entry holds more than 128 of its own
//   signer's entries that its after page does not hold (the ring regrows 128 per colluder after each page).
// The colluders X0..X(k-1) feed each other as in v3-b1 (each ring entry follows the previous). Each evening O
// asks a question; W and V vote (V after VOFF days offline). Env: MODE=nobook|book, K, DAYS, VOFF, BURST, COUNT.
const MODE = process.env.MODE || 'nobook', K = Number(process.env.K ?? 2), DAYS = Number(process.env.DAYS || 5);
const VOFF = Number(process.env.VOFF || 0), BURST = Number(process.env.BURST || 0), COUNT = process.env.COUNT === '1';
const LIFE = 9488, OUR = 128, RECORD_DAY = 128;
const E = new Map(); let seq = 0;
function sign(signer, prev, at, kind = 'entry', extra = {}) {
  const id = `${signer}${++seq}`; const past = new Set([id]);
  for (const p of new Set(prev)) for (const x of E.get(p).past) past.add(x);
  E.set(id, { id, signer, prev, past, at, kind, ...extra }); return id;
}
const honest = ['O', 'W', 'V']; const coll = Array.from({ length: K }, (_, i) => 'X' + i); const members = [...honest, ...coll];
const g = sign('O', [], 0, 'founding'); const heads = new Map(); const joining = new Map();
for (const m of members) { const j = sign(m, [g], 0, 'join'); heads.set(m, j); joining.set(m, j); }
let side = g; // book: the side top
const hold = (s) => E.get(heads.get(s)).past;
const cnt = (set, who) => { let n = 0; for (const x of set) if (E.get(x).signer === who) n++; return n; };
const ringIn = (set) => coll.reduce((a, c) => a + cnt(set, c), 0);
const carriedClose = new Map(honest.map((h) => [h, new Set()]));
const closes = [];
const lines = []; let asked = 0;
function honestEntry(s, at, kind, targets, extra = {}) {
  const prev = [heads.get(s), ...targets];
  if (MODE === 'book') prev.push(side);
  else for (const c of closes) if (!carriedClose.get(s).has(c)) prev.push(c);
  // rule 6 on targets (and, separately reported, on the closes named)
  const base = new Set(hold(s)); if (MODE === 'book') for (const x of E.get(side).past) base.add(x);
  const bring = new Set(); for (const t of prev) for (const x of E.get(t).past) if (!base.has(x)) bring.add(x);
  const share = bring.size / Math.max(1, LIFE - hold(s).size);
  const id = sign(s, prev, at, kind, extra); heads.set(s, id);
  if (MODE !== 'book') for (const c of closes) carriedClose.get(s).add(c);
  return { id, bring: bring.size, share };
}
function extendRing(t) { // the ring regrows: 128 new entries of every colluder (S4b' allows 128 unrecorded each)
  if (!K) return;
  let tip = heads.get(coll[0]); for (const c of coll) if (E.get(heads.get(c)).at >= E.get(tip).at) tip = heads.get(c);
  for (let i = 0; i < OUR * K; i++) { const who = coll[i % K]; tip = sign(who, MODE === 'book' ? [tip, heads.get(who), side] : [tip, heads.get(who)], t); heads.set(who, tip); }
}
const recordedToday = new Map();
function page(t) {
  const day = Math.floor(t / 24); if (recordedToday.day !== day) { recordedToday.clear(); recordedToday.day = day; }
  const sideP = E.get(side).past; const take = [];
  const order = members.filter((m) => m !== 'O').sort((a, b) => (E.get(heads.get(b)).kind === 'vote') - (E.get(heads.get(a)).kind === 'vote'));
  for (const m of order) {
    const h = heads.get(m); if (sideP.has(h)) continue;
    const add = [...E.get(h).past].filter((x) => !sideP.has(x));
    const per = new Map(); for (const x of add) { const s = E.get(x).signer; per.set(s, (per.get(s) || 0) + 1); }
    if ([...per].every(([s, n]) => (recordedToday.get(s) || 0) + n <= RECORD_DAY)) { take.push(h); for (const [s, n] of per) recordedToday.set(s, (recordedToday.get(s) || 0) + n); }
  }
  if (!take.length) return;
  side = sign('O', [heads.get('O'), side, ...take], t, 'page'); heads.set('O', side);
}
for (let day = 0; day < DAYS; day++) {
  for (let h = 1; h <= 24; h++) {
    const t = day * 24 + h;
    if (h === 2) extendRing(t);
    if (BURST && h === 9) for (let b = 0; b < BURST; b++) honestEntry('O', t, 'listing', []);
    if (MODE === 'book') page(t);
    if (h === 23 && MODE !== 'book') { // O closes yesterday's question; a colluder's heavy vote is listed apart
      const q = [...E.values()].filter((e) => e.kind === 'question').pop();
      if (q) { const votes = [...E.values()].filter((e) => e.kind === 'vote' && e.prev.includes(q.id)).map((e) => e.id);
        let heavy = null; if (K) heavy = sign(coll[0], [heads.get(coll[0]), q.id], t, 'vote');
        const counted = COUNT && day === 1 && heavy ? [...votes, heavy] : votes;
        const c = honestEntry('O', t, 'close', counted); closes.push(c.id);
        if (COUNT && day === 1) lines.push(`  day ${day + 1}: O taps "Count" on X0's heavy vote (it brings in ${c.bring} entries, ${(100 * c.share).toFixed(0)}% of O's remaining life)`); }
    }
  }
  const q = honestEntry('O', day * 24 + 24, 'question', []).id;
  const votes = [];
  for (const v of ['W', 'V']) {
    if (v === 'V' && day < VOFF) { votes.push('V offline'); continue; }
    const r = honestEntry(v, day * 24 + 24, 'vote', [q]);
    if (r.share > 0.05) asked++;
    votes.push(`${v}'s vote ${r.share > 0.05 ? 'ASKED (rule 6: brings in ' + r.bring + ', ' + (100 * r.share).toFixed(0) + '% of life)' : 'counted, brings in ' + r.bring}`);
  }
  lines.push(`end of day ${day + 1}: ring entries in honest pasts O ${ringIn(hold('O'))}, W ${ringIn(hold('W'))}, V ${ringIn(hold('V'))} | ${votes.join('; ')}`);
}
console.log(`MODE ${MODE}, k = ${K} colluders, ${DAYS} days, V offline ${VOFF} day(s), O posts ${BURST} each morning${COUNT ? ', closer taps Count once' : ''}`);
console.log(lines.join('\n'));
const per = ringIn(hold('O')) / DAYS;
console.log(`ring entries entering O's history per day: ${per.toFixed(0)}${per ? '; with section 6 case (a) at 108 a day, life ' + ((9488 - 128) / (108 + per)).toFixed(0) + ' days instead of 87' : ''}`);
