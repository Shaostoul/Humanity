// v17-dispute-turn.mjs: who starts no-book volumes while ownership is disputed? (design v17, V3's validity and following
// rules, V6, P1 rule 13, B2, Q10; the v16 rules review, finding 4, and its note that v16-dispute-turn.mjs case 4 wrote
// the dispute's end straight into the state instead of storing a decline).
// H3: two concurrent completions by one giver are a dispute (nobody owns; takers keep their rank), ending when all but
// one taker decline; K5: a completion is voided by an applied removal of its taker that the completion did not see.
// Rules compared (who counts as a leader for turns during a dispute; owner and organisers count as always):
//   v15: nobody else (the group without organisers stops: the v15 review's finding 5);
//   v16: the giver ("whoever owned before it"), with no membership check;
//   Q10 option 1: the giver, while a current member (v16 with the critic's clause);
//   Q10 option 2 (recommended, written into v17): the takers, while current members, the giver not;
//   Q10 option 3: nobody (as v15).
// Rule 13's thresholds at lowered caps: the owner's designated device at FILL 64; organisers from 68 plus 4 a place;
// the giver (v16, option 1) at 64; takers (option 2) at 64 plus 4 a place among the takers. The honest ceiling here is
// 120 entries: a group nobody can turn stops there. Every state is the fold of stored entries, declines and removals
// included (no state is written by hand).
// Cases: (1) control, one handover; (2) an honest double handover (Ana to Ben, and from an old copy to Cara); (3) the
// critic's trace: Ana to Ben, then from an old copy to her own second account Ana2, who never declines; (4) the same with
// organiser Dev, who removes Ana; (5) the dispute of (3) ended by Ana2's decline, stored as an entry; (6) organiser Dev
// removes Ana2 instead (K5 voids that completion); (7) Ana2 leaves during the dispute.
// Deterministic. Run from the round-eight folder: node scripts/v17-dispute-turn.mjs
const FILL = 64, ORG = 68, STEP = 4, CEIL = 120;
function makeLog() {
  const E = [];
  const add = (e) => { e.n = E.length; const p = new Set(); for (const x of e.prev) { p.add(x); for (const y of E[x].past) p.add(y); } e.past = p; E.push(e); return e; };
  const heads = new Map();
  const sign = (by, kind, body = {}, targets = [], from) => { const own = from !== undefined ? (from === null ? [] : [from]) : heads.has(by) ? [heads.get(by)] : []; const e = add({ by, kind, ...body, prev: [...new Set([...own, ...targets])] }); heads.set(by, e.n); return e; };
  return { E, sign, heads };
}
// the fold of a set (ids in creation order, a topological order)
function fold(E, ids) {
  const S = [...ids].sort((a, b) => a - b);
  const role = new Map(); let owner = null; const done = new Map(); let dispute = null; // { giver, takers: Set, comps: Map who->n }
  // K5: completions voided by an applied removal of their taker that they did not see
  const standingOwner = (n) => { let o = null; for (const x of [...E[n].past].sort((a, b) => a - b)) { const e = E[x]; if (e.kind === 'found') o = e.by; else if (e.kind === 'handover' && e.by === o) o = e.who; } return o; };
  const above = (n, k) => { const o = standingOwner(n); if (k === o) return true; for (const x of E[n].past) { const e = E[x]; if (e.kind === 'assign' && e.who === k && e.role === 'organiser') return true; } return false; };
  const voided = new Set();
  for (const c of S) { const e = E[c]; if (e.kind !== 'handover') continue; for (const r of S) { const f = E[r]; if (f.kind === 'remove' && f.who === e.who && !e.past.has(r) && above(r, f.by)) voided.add(c); } }
  for (const n of S) {
    const e = E[n]; const isAbove = (k) => k === owner || role.get(k) === 'organiser';
    if (e.kind === 'found') { owner = e.by; role.set(e.by, 'member'); }
    else if (e.kind === 'accept') role.set(e.by, 'member');
    else if (e.kind === 'assign' && e.by === owner && role.has(e.who)) role.set(e.who, e.role);
    else if (e.kind === 'remove' && isAbove(e.by) && e.who !== owner && role.has(e.who)) { role.delete(e.who); if (dispute) dispute.takers.delete(e.who); }
    else if (e.kind === 'leave' && role.has(e.by) && e.by !== owner) { role.delete(e.by); if (dispute) dispute.takers.delete(e.by); }
    else if (e.kind === 'handover' && !voided.has(n)) {
      const prior = done.get(e.by);
      if (prior !== undefined && !e.past.has(prior) && role.has(e.who)) { dispute = { giver: e.by, takers: new Set([E[prior].who, e.who]) }; owner = null; }
      else if (e.by === owner && role.has(e.who)) owner = e.who;
      done.set(e.by, n);
    } else if (e.kind === 'decline' && dispute && dispute.takers.has(e.by)) dispute.takers.delete(e.by);
    if (dispute && dispute.takers.size === 1) { owner = [...dispute.takers][0]; dispute = null; }
    if (dispute && dispute.takers.size === 0) { owner = dispute.giver; dispute = null; }
  }
  return { role, owner, dispute };
}
const RULES = ['v15', 'v16', 'opt1', 'opt2', 'opt3'];
const NAMES = { v15: 'v15', v16: 'v16', opt1: 'Q10 option 1 (the giver, while a member)', opt2: 'Q10 option 2, v17 (the takers, while members)', opt3: 'Q10 option 3 (nobody)' };
function threshold(rule, st, k) {
  if (k === st.owner) return FILL;
  const orgs = [...st.role.entries()].filter(([, r]) => r === 'organiser').map(([w]) => w).sort();
  if (orgs.includes(k)) return ORG + STEP * orgs.indexOf(k);
  if (st.dispute) {
    if ((rule === 'v16' && st.dispute.giver === k) || (rule === 'opt1' && st.dispute.giver === k && st.role.has(k))) return FILL;
    if (rule === 'opt2') { const t = [...st.dispute.takers].filter((w) => st.role.has(w)).sort(); if (t.includes(k)) return FILL + STEP * t.indexOf(k); }
  }
  return null;
}
function run(rule, build) {
  const G = makeLog(); const people = build(G);
  let T = null;
  for (let i = 0; !T && i < 400; i++) {
    const count = G.E.length; const st = fold(G.E, G.E.map((e) => e.n));
    const ready = people.map((k) => [k, threshold(rule, st, k)]).filter(([, th]) => th !== null && count >= th).sort((a, b) => a[1] - b[1]);
    if (ready.length) { T = { by: ready[0][0], at: count }; break; }
    if (count >= CEIL) break;
    const w = ['M1', 'M2', 'M3'][i % 3]; G.sign(w, 'merge');
  }
  const st = fold(G.E, G.E.map((e) => e.n));
  const leaders = people.filter((k) => threshold(rule, st, k) !== null);
  return { T, st, leaders, count: G.E.length };
}
function base(G, extra = []) {
  const f = G.sign('Ana', 'found'); for (const w of ['Ben', 'Ana2', 'Cara', 'Dev', 'M1', 'M2', 'M3', ...extra]) G.sign(w, 'accept', {}, [f.n]);
}
const cases = [
  { label: '(1) Positive control: Ana hands the group to Ben; no dispute, no organisers', build: (G) => { base(G); G.sign('Ana', 'handover', { who: 'Ben' }); return ['Ana', 'Ben', 'Ana2', 'Cara', 'Dev']; } },
  { label: '(2) An honest double handover: Ana to Ben, and from an old copy on her phone to Cara; no organisers', build: (G) => { base(G); const old = G.heads.get('Ana'); G.sign('Ana', 'handover', { who: 'Ben' }); G.sign('Ana', 'handover', { who: 'Cara' }, [], old); return ['Ana', 'Ben', 'Ana2', 'Cara', 'Dev']; } },
  { label: '(3) The critic\'s trace: Ana to Ben, then from an old copy to Ana2, her own second account, which never declines; no organisers', build: (G) => { base(G); const old = G.heads.get('Ana'); G.sign('Ana', 'handover', { who: 'Ben' }); G.sign('Ana', 'handover', { who: 'Ana2' }, [], old); return ['Ana', 'Ben', 'Ana2', 'Cara', 'Dev']; } },
  { label: '(4) The same with Dev an organiser, who removes Ana (the giver) for misbehaving', build: (G) => { base(G); G.sign('Ana', 'assign', { who: 'Dev', role: 'organiser' }); const old = G.heads.get('Ana'); G.sign('Ana', 'handover', { who: 'Ben' }); G.sign('Ana', 'handover', { who: 'Ana2' }, [], old); G.sign('Dev', 'remove', { who: 'Ana' }); return ['Ana', 'Ben', 'Ana2', 'Cara', 'Dev']; } },
  { label: '(5) The dispute of (3) ended by Ana2\'s decline, stored as an entry', build: (G) => { base(G); const old = G.heads.get('Ana'); G.sign('Ana', 'handover', { who: 'Ben' }); G.sign('Ana', 'handover', { who: 'Ana2' }, [], old); G.sign('Ana2', 'decline'); return ['Ana', 'Ben', 'Ana2', 'Cara', 'Dev']; } },
  { label: '(6) The dispute of (3) with organiser Dev, who removes Ana2 (K5 voids that completion)', build: (G) => { base(G); G.sign('Ana', 'assign', { who: 'Dev', role: 'organiser' }); const old = G.heads.get('Ana'); G.sign('Ana', 'handover', { who: 'Ben' }); G.sign('Ana', 'handover', { who: 'Ana2' }, [], old); G.sign('Dev', 'remove', { who: 'Ana2' }); return ['Ana', 'Ben', 'Ana2', 'Cara', 'Dev']; } },
  { label: '(7) The dispute of (3); Ana2 leaves the group', build: (G) => { base(G); const old = G.heads.get('Ana'); G.sign('Ana', 'handover', { who: 'Ben' }); G.sign('Ana', 'handover', { who: 'Ana2' }, [], old); G.sign('Ana2', 'leave'); return ['Ana', 'Ben', 'Ana2', 'Cara', 'Dev']; } },
];
const out = {};
for (const c of cases) {
  console.log(`\n${c.label}`);
  const r0 = run('v16', c.build); const d = r0.st.dispute;
  console.log(`  the fold on every phone: ${d ? `disputed (giver ${d.giver}, takers ${[...d.takers].join(' and ')})` : `owner ${r0.st.owner}`}`);
  out[c.label.slice(0, 3)] = {};
  for (const rule of RULES) {
    const r = run(rule, c.build); out[c.label.slice(0, 3)][rule] = r;
    console.log(`  ${NAMES[rule].padEnd(46)}: ${r.T ? `${r.T.by}'s device turns at ${r.T.at} entries and every phone follows` : `nobody can turn: the group STOPS at its ceiling (${r.count})`}; who can start volumes now: ${r.leaders.join(', ') || 'nobody'}`);
  }
}
// what each rule gives in volume v+1, where Sigma carries the dispute (case 3)
console.log('\nIn volume v+1 of case (3), Sigma carrying the dispute (giver Ana, takers Ben and Ana2): who can start volumes');
for (const rule of RULES) { const r = out['(3)'][rule]; const L = r.leaders.filter((k) => k !== 'Dev'); console.log(`  ${NAMES[rule].padEnd(46)}: ${L.join(', ') || 'nobody (the group stops at each volume\'s ceiling until a taker declines)'}${L.includes('Ben') ? '' : '; Ben, the real new owner, is locked out'}`); }
let controls = 0, reds = 0, greens = 0;
const turnsBy = (c, rule, who) => out[c][rule].T && out[c][rule].T.by === who;
if (RULES.every((r) => turnsBy('(1)', r, 'Ben'))) controls++;
if (RULES.filter((r) => r !== 'v15' && r !== 'opt3').every((r) => turnsBy('(5)', r, 'Ben'))) controls++;
// reds on v16: the removed giver still turns (4); Ben locked out across volumes (3). Greens on v17 (option 2): neither.
if (turnsBy('(4)', 'v16', 'Ana')) reds++; if (!turnsBy('(4)', 'opt2', 'Ana') && out['(4)'].opt2.T) greens++;
if (!out['(3)'].v16.leaders.includes('Ben')) reds++; if (out['(3)'].opt2.leaders.includes('Ben') && out['(3)'].opt2.T) greens++;
if (out['(2)'].opt2.T && out['(3)'].opt2.T) greens++;                            // never stops under option 2
if (!out['(7)'].opt2.leaders.includes('Ana2') && out['(7)'].opt2.T) greens++;  // a taker who left no longer leads
console.log(`\nSummary: controls (one handover; the dispute ended by a decline stored as an entry) hold (${controls} of 2); v16 red in ${reds} of 2 (the giver removed by an organiser still turns first and is followed; in the critic's trace Ben is locked out of starting volumes for as long as the dispute lasts); v17 (Q10 option 2) green in ${greens} of 4 (the removed giver does not turn; Ben can start volumes; a group with no organisers never stops; a taker who left no longer leads). Option 3 stops cases (2) and (3) until a taker declines; option 1 keeps Ben locked out in (3): the costs Q10 puts to the operator.`);
