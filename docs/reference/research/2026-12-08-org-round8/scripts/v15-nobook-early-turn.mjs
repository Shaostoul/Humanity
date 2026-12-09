// v15-nobook-early-turn.mjs: who may start a no-book volume, and what an honest phone follows (design v15, 5.10 V3
// and V11, option A against v14 and option B; the v14 rules review, finding 2, whose lowered caps this uses).
//
// Lowered caps as the law harness runs them: VOLUME_FILL 64, MAX_ENTRIES 96, RESERVE 16 (honest ceiling 80); v14's
// ladder 64 / 72 / 80 (owner / a role above member / any member) read from the turn's own past (`past_count`).
// Six honest phones (O, A, P, Q, R, S) hold the whole history, so their current state is the fold of everything.
// A misbehaving signer pads its own chain (merges, each naming only its own head) to the threshold it needs and
// signs a turn whose past is the copy it chooses. For each case the script prints how many of the six phones carry
// on from that turn under three rules:
//   v14: S2 by the ladder in standing(T); V11: one turn is followed; of two, the writer ranked higher in that
//        turn's own summary, then the larger past_count, then the smaller id (red: the cases below follow it);
//   A:   S2 needs the writer owner or ranked above member in standing(T) and VOLUME_FILL entries in T's past; an
//        honest phone follows only a turn whose writer is the owner or ranked above member in ITS OWN current state;
//        of two such turns, it abstains (stays in the volume and asks its person);
//   B:   v14's ladder kept for S2; a phone follows a turn whose writer is a member in its own current state, the
//        writer ranked highest there; a tie abstains.
// Deterministic. Run from the round-eight folder: node scripts/v15-nobook-early-turn.mjs
const PREV_MAX = 16, FILL = 64, MAX = 96, RESERVE = 16, LADDER = { owner: 64, organiser: 72, member: 80 };
function makeLog() {
  const E = new Map(), past = new Map(); let n = 0;
  const add = (e) => { e.id = 'e' + String(n++).padStart(4, '0'); E.set(e.id, e); const p = new Set(); for (const x of e.prev) { p.add(x); for (const y of past.get(x)) p.add(y); } past.set(e.id, p); return e; };
  return { E, past, add };
}
function topo(E, ids) {
  const indeg = new Map(), kids = new Map();
  for (const x of ids) { const e = E.get(x); indeg.set(x, e.prev.filter((p) => ids.has(p)).length); for (const p of e.prev) if (ids.has(p)) (kids.get(p) || kids.set(p, []).get(p)).push(x); }
  const ready = [...ids].filter((x) => indeg.get(x) === 0).sort(), out = [];
  while (ready.length) { ready.sort(); const x = ready.shift(); out.push(E.get(x)); for (const k of kids.get(x) || []) { indeg.set(k, indeg.get(k) - 1); if (indeg.get(k) === 0) ready.push(k); } }
  return out;
}
function fold(E, ids) { // stand-in standing: roles, removals, handovers
  const role = new Map(), joining = new Map(), invites = new Map();
  const above = (k) => role.get(k) === 'owner' || role.get(k) === 'organiser';
  for (const e of topo(E, ids)) {
    if (e.kind === 'found') { role.set(e.by, 'owner'); joining.set(e.by, e.id); }
    else if (e.kind === 'invite' && above(e.by)) invites.set(e.id, e.who);
    else if (e.kind === 'accept' && invites.get(e.inv) === e.by) { role.set(e.by, 'member'); joining.set(e.by, e.id); invites.delete(e.inv); }
    else if (e.kind === 'remove' && above(e.by) && role.has(e.who) && role.get(e.who) !== 'owner') role.delete(e.who);
    else if (e.kind === 'assign' && role.get(e.by) === 'owner' && role.has(e.who) && role.get(e.who) !== 'owner') role.set(e.who, e.role);
    else if (e.kind === 'handover' && role.get(e.by) === 'owner' && role.has(e.who)) { role.set(e.who, 'owner'); role.set(e.by, 'member'); }
  }
  return { role, joining };
}
const rankOf = (r) => (r === 'owner' ? 2 : r === 'organiser' ? 1 : r === 'member' ? 0 : -1);
const show = (st) => [...st.role.entries()].sort().map(([k, r]) => k + (r === 'member' ? '' : ':' + r)).join(' ');

// ---- the shared history ----
function history() {
  const log = makeLog(), last = new Map();
  const sign = (by, kind, body = {}, targets = []) => { const own = last.has(by) ? [last.get(by)] : []; const e = log.add({ kind, by, ...body, prev: [...new Set([...own, ...targets])] }); last.set(by, e.id); return e; };
  const join = (inviter, who) => { const inv = sign(inviter, 'invite', { who }); return sign(who, 'accept', { inv: inv.id }, [inv.id]); };
  const st = () => fold(log.E, new Set(log.E.keys()));
  sign('O', 'found');
  for (const w of ['M', 'X', 'A', 'D']) join('O', w);
  const promoteD = sign('O', 'assign', { who: 'D', role: 'organiser' }, [st().joining.get('D')]);
  sign('D', 'merge', {}, [promoteD.id]); // D's copy holds its promotion
  const copies = { M: last.get('M'), D: null, O: null };
  copies.D = last.get('D'); // D's copy: D is an organiser in it
  sign('O', 'assign', { who: 'A', role: 'organiser' }, [st().joining.get('A')]);
  sign('O', 'remove', { who: 'X' }, [st().joining.get('X')]);
  for (const w of ['P', 'Q', 'R', 'S']) join('A', w);
  sign('O', 'assign', { who: 'P', role: 'organiser' }, [st().joining.get('P')]);
  copies.O = last.get('O'); // O's copy before the handover: O owns in it
  const removalOfD = sign('O', 'remove', { who: 'D' }, [st().joining.get('D')]);
  // a stretch of ordinary work so the volume reaches the fill: everyone signs, naming their own head and the others'
  for (let i = 0; i < 52; i++) { const by = ['O', 'A', 'P', 'Q', 'R', 'S'][i % 6]; const others = [...last.entries()].filter(([k]) => k !== by && ['O', 'A', 'P', 'Q', 'R', 'S'].includes(k)).map(([, v]) => v); sign(by, 'merge', {}, others.slice(0, PREV_MAX - 1)); }
  return { log, last, copies, removalOfD, sign };
}
// a misbehaving signer pads its own chain from a chosen copy, then signs a turn naming only that chain
function paddedTurn(log, by, from, target) {
  let head = from;
  while (log.past.get(head).size + 1 < target) head = log.add({ kind: 'merge', by, prev: [head] }).id;
  return log.add({ kind: 'turn', by, prev: [head] });
}
function honestTurn(log, by, heads) { // names every head (wrapper merges)
  const left = [...heads].sort();
  while (left.length > PREV_MAX) { const m = log.add({ kind: 'merge', by, prev: left.splice(0, PREV_MAX) }); left.push(m.id); }
  return log.add({ kind: 'turn', by, prev: left });
}
const headsOf = (E, ids) => { const named = new Set(); for (const x of ids) for (const p of E.get(x).prev) named.add(p); return [...ids].filter((x) => !named.has(x)); };
const pastCount = (log, T) => log.past.get(T.id).size;
function standingRole(log, T) { return fold(log.E, log.past.get(T.id)).role.get(T.by); }
function validV14(log, T) { const r = standingRole(log, T); return r !== undefined && pastCount(log, T) >= LADDER[r]; }
function validA(log, T) { const r = standingRole(log, T); return (r === 'owner' || r === 'organiser') && pastCount(log, T) >= FILL; }
function follow(rule, log, phoneIds, turns) {
  const cur = fold(log.E, phoneIds).role;
  if (rule === 'v14') {
    const ok = turns.filter((T) => validV14(log, T));
    if (!ok.length) return 'stays';
    ok.sort((a, b) => rankOf(standingRole(log, b)) - rankOf(standingRole(log, a)) || pastCount(log, b) - pastCount(log, a) || (a.id < b.id ? -1 : 1));
    return ok[0].by;
  }
  if (rule === 'A') {
    const ok = turns.filter((T) => validA(log, T) && (cur.get(T.by) === 'owner' || cur.get(T.by) === 'organiser'));
    return ok.length === 0 ? 'stays' : ok.length === 1 ? ok[0].by : 'abstains';
  }
  const ok = turns.filter((T) => validV14(log, T) && cur.has(T.by)); // B
  if (!ok.length) return 'stays';
  ok.sort((a, b) => rankOf(cur.get(b.by)) - rankOf(cur.get(a.by)));
  return ok.length > 1 && rankOf(cur.get(ok[0].by)) === rankOf(cur.get(ok[1].by)) ? 'abstains' : ok[0].by;
}
function tally(rule, log, phones, turns) { const c = {}; for (const ids of phones) { const r = follow(rule, log, ids, turns); c[r] = (c[r] || 0) + 1; } return Object.entries(c).map(([k, v]) => `${v} ${k === 'stays' || k === 'abstains' ? k : 'follow ' + k}`).join(', '); }

function run(label, build) {
  const h = history(); const all = new Set(h.log.E.keys());
  const { turns, phones, note } = build(h, all);
  const st = (T) => show(fold(h.log.E, h.log.past.get(T.id)));
  console.log(`\n${label}`);
  for (const T of turns) console.log(`  turn by ${T.by}: past_count ${pastCount(h.log, T)}, writer in its own standing: ${standingRole(h.log, T) || 'not a member'}; S2 v14 ${validV14(h.log, T) ? 'valid' : 'refused'}, S2 A ${validA(h.log, T) ? 'valid' : 'refused'}; its summary's members: ${st(T)}`);
  console.log(`  every phone's current state: ${show(fold(h.log.E, phones[0]))}${note ? ' (' + note + ')' : ''}`);
  for (const rule of ['v14', 'A', 'B']) console.log(`  ${rule.padEnd(3)}: of ${phones.length} phones, ${tally(rule, h.log, phones, turns)}`);
}
const six = (all) => Array.from({ length: 6 }, () => all);

console.log(`Lowered caps: VOLUME_FILL ${FILL}, MAX_ENTRIES ${MAX}, RESERVE ${RESERVE} (honest ceiling ${MAX - RESERVE}); v14 ladder ${LADDER.owner}/${LADDER.organiser}/${LADDER.member}`);
run('1. Positive control: organiser A turns while the owner is away (every head it stores)', (h, all) => ({ turns: [honestTurn(h.log, 'A', headsOf(h.log.E, all))], phones: six(all) }));
run('2. Member M pads its old copy (from before X was removed and P, Q, R, S joined) and turns', (h, all) => ({ turns: [paddedTurn(h.log, 'M', h.copies.M, LADDER.member)], phones: six(all) }));
run('3. D, an organiser removed since, pads the copy in which it was an organiser and turns', (h, all) => {
  const T = paddedTurn(h.log, 'D', h.copies.D, LADDER.organiser);
  const notHeard = new Set([...all].filter((x) => x !== h.removalOfD.id && !h.log.past.get(x).has(h.removalOfD.id)));
  const phones = [...six(all).slice(0, 5), notHeard];
  return { turns: [T], phones, note: 'the sixth phone has not heard of D\'s removal, so D is an organiser there' };
});
run('4. O hands the group to A; O, now a member, pads its copy from before the handover to 95 and turns as A turns', (h, all) => {
  h.sign('O', 'handover', { who: 'A' }); const all2 = new Set(h.log.E.keys());
  const TA = honestTurn(h.log, 'A', headsOf(h.log.E, all2));
  const TO = paddedTurn(h.log, 'O', h.copies.O, MAX - 1);
  return { turns: [TA, TO], phones: six(all2) };
});
run('5. Owner O and organiser A both turn at once (both honest, every head)', (h, all) => {
  const TO = honestTurn(h.log, 'O', headsOf(h.log.E, all)); const TA = honestTurn(h.log, 'A', headsOf(h.log.E, all));
  return { turns: [TO, TA], phones: six(all) };
});
