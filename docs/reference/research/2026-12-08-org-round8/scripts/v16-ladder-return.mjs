// v16-ladder-return.mjs: does a leader's device that comes back after another leader turned sign a second turn?
// (design v16, P1 rule 13 and law LV8; the v15 rules review, finding 1, whose trace orgrules15-ladder-return.mjs
// and orgrules15-ladder-return-b.mjs this follows in shape, with v15's and v16's rule 13 side by side)
//
// Real caps: VOLUME_FILL 8,192; organisers from 8,704 (+64 each, k = 0 for A, 1 for B); the owner's designated device
// away from entry 7,000. A no-book group: O owns, A and B are organisers, M1 to M4 members. Roles do not change in
// this trace, so the fold is the static role table (every turn writer here is a leader in every phone's state).
// Workers sign merges round-robin, each naming its own head and another worker's (P1 rule 2 with a target), a vote
// every 50th. A phone stores an entry once its whole past is stored (S1); a turn waits for its whole past.
// The returning device fetches its mailbox in folds of `page` entries (a relay page is at most 1 MiB, msg_handlers.rs
// :422, of 65,536-byte notes of about 7 entries: about 105 entries; an X2 answer is ANSWER_MAX 64 entries), in mailbox
// order (what was sent first comes first), or with a member's told seeds first (X1 names the root it follows).
//   v15 rule 13 (red): sign at the threshold unless the device already HOLDS a turn of the volume it would follow.
//   v16 rule 13: sign only once caught up (the mailbox fetch has returned its last page since it connected, and it
//     has asked a member for told seeds and stored the answer), and never while it holds, waits for the past of, or
//     has been told of a turn of volume v whose writer is the owner or above member in its current state; it fetches
//     that turn's past first.
// Cases: (1) the positive control: nobody turned while the owner's device was away; it must still turn (liveness);
// (2) the critic's trace: organiser A turns while the owner's device is away, which then comes back;
// (3) organiser against organiser: the owner's device and A's are away, B turns, and both come back.
// Deterministic. Run from the round-eight folder: node scripts/v16-ladder-return.mjs
const FILL = 8192, ORG_STEP = 512, ORG_STAGGER = 64, ORG_CAP = 9472;
const LEADERS = new Set(['O', 'A', 'B']);
const THRESH = { Olap: FILL, A: Math.min(FILL + ORG_STEP + ORG_STAGGER * 0, ORG_CAP), B: Math.min(FILL + ORG_STEP + ORG_STAGGER * 1, ORG_CAP) };

function run({ rule, page, order, scenario }) {
  const E = []; const heads = new Map();
  const add = (e) => { e.n = E.length; E.push(e); return e; };
  const sign = (by, kind, targets = []) => { const own = heads.has(by) ? [heads.get(by)] : []; const e = add({ kind, by, prev: [...new Set([...own, ...targets])] }); heads.set(by, e.n); return e; };
  const names = ['Olap', 'A', 'B', 'M1', 'M2', 'M3', 'M4'];
  const ph = new Map(names.map((n) => [n, { n, key: n === 'Olap' ? 'O' : n, stored: new Set(), cnt: 0, waiting: [], turns: [], told: [], online: true, catching: false, answered: true, signed: null, followed: null }]));
  const put = (p, e) => { p.stored.add(e.n); if (e.kind === 'turn') p.turns.push(e); else p.cnt++; };
  const store = (p, e) => {
    if (p.stored.has(e.n)) return;
    if (!e.prev.every((x) => p.stored.has(x))) { p.waiting.push(e); return; }
    put(p, e);
    for (let again = true; again;) { again = false; for (let i = 0; i < p.waiting.length; i++) { const w = p.waiting[i]; if (w.prev.every((x) => p.stored.has(x))) { p.waiting.splice(i, 1); put(p, w); again = true; break; } } }
  };
  // a turn is valid (S2) and followed (V3) when its writer is a leader; here every turn writer is, in every state
  const followable = (T) => LEADERS.has(T.by);
  const secondTurns = [];
  function check(p) {
    const held = p.turns.filter(followable);
    const th = THRESH[p.n];
    if (th !== undefined && !p.signed && !p.followed && held.length === 0 && p.cnt >= th) {
      let may = true;
      if (rule === 'v16') {
        const pending = [...p.waiting, ...p.told].some((e) => e.kind === 'turn' && followable(e));
        may = !p.catching && p.answered && !pending;
      }
      if (may) {
        const ids = [...p.stored].filter((x) => E[x].kind !== 'turn'); const named = new Set(); for (const x of ids) for (const y of E[x].prev) named.add(y);
        const T = add({ kind: 'turn', by: p.key, prev: ids.filter((x) => !named.has(x)), at: p.cnt });
        put(p, T); p.signed = T; p.followed = T; // its writer carries on at once (P1 rule 9's redo)
        return T;
      }
    }
    if (!p.followed) { if (held.length === 1) p.followed = held[0]; else if (held.length > 1) p.followed = 'abstains'; }
    return null;
  }
  const deliver = (e) => { for (const p of ph.values()) if (p.online) store(p, e); };
  const workers = ['A', 'B', 'M1', 'M2', 'M3', 'M4', 'O'];
  sign('O', 'found'); for (const w of ['A', 'B', 'M1', 'M2', 'M3', 'M4']) sign(w, 'accept', [0]);
  sign('O', 'assign', [1]); sign('O', 'assign', [2]); const q = sign('A', 'question');
  for (const e of E) deliver(e);
  const away = scenario === 'org-vs-org' ? ['Olap', 'A'] : ['Olap'];
  if (scenario === 'org-vs-org') ph.get('A').online = false;
  const stopAt = scenario === 'nobody-turned' ? 8500 : 12000;
  let first = null;
  for (let i = 0; !first && E.length < stopAt; i++) {
    if (E.length === 7000) ph.get('Olap').online = false;
    const by = workers[i % workers.length]; const other = workers[(i * 3 + 1) % workers.length];
    const targets = by === 'O' ? [heads.get('A')] : other !== by ? [heads.get(other)] : [];
    const e = sign(by, i % 50 === 0 && by !== 'O' ? 'vote' : 'merge', targets); void q;
    deliver(e);
    for (const p of ph.values()) if (p.online && !p.signed) { const T = check(p); if (T) { first = T; deliver(T); for (const r of ph.values()) if (r.online) check(r); break; } }
  }
  // the away devices come back: each fetches its mailbox (everything it missed, in the order it was sent)
  const back = away.map((n) => ph.get(n));
  for (const p of back) { p.online = true; p.catching = true; p.answered = false; p.missing = E.filter((e) => !p.stored.has(e.n)).map((e) => e.n); p.pos = 0; if (order === 'told-first' && first) p.told = [first]; }
  let busy = true;
  while (busy) {
    busy = false;
    for (const p of back) {
      if (p.pos >= p.missing.length) continue;
      busy = true;
      for (const x of p.missing.slice(p.pos, p.pos + page)) store(p, E[x]);
      p.pos += page;
      if (p.pos >= p.missing.length) p.catching = false; // its last page fetched
      const T = check(p);
      if (T) { if (first) secondTurns.push(T); else first = T; for (const r of ph.values()) { if (r === p) continue; if (back.includes(r) && r.catching) r.missing.push(T.n); else if (r.online) store(r, T); } }
    }
  }
  // caught up: each asks a member for told seeds; the answer names the root that member follows, whose past it holds
  for (const p of back) {
    const member = ph.get('M1'); const told = member.followed && member.followed !== 'abstains' ? [member.followed] : [];
    p.told = told; p.answered = true; for (const T of told) store(p, T);
    const T = check(p); if (T) { if (first) secondTurns.push(T); else first = T; for (const r of ph.values()) if (r !== p) store(r, T); }
  }
  for (const p of ph.values()) check(p);
  const where = (p) => (p.followed === 'abstains' ? 'abstains' : p.followed ? 'turn by ' + p.followed.by : 'no turn');
  const ends = new Set([...ph.values()].map(where));
  return { first, secondTurns, ends, where: Object.fromEntries([...ph.values()].map((p) => [p.n, where(p)])) };
}

const line = (r) => `first turn by ${r.first ? r.first.by + ' at ' + r.first.at + ' stored' : 'none'}; ` +
  (r.secondTurns.length ? 'SECOND TURN' + (r.secondTurns.length > 1 ? 'S' : '') + ' by ' + r.secondTurns.map((t) => t.by + ' at ' + t.at).join(', ') : 'no second turn') +
  `; phones end in: ${r.ends.size === 1 ? 'one volume (' + [...r.ends][0] + ')' : 'SPLIT: ' + Object.entries(r.where).map(([k, v]) => k + ' ' + v).join(', ')}`;
let controlFails = 0, v15Reds = 0, greens = 0;
console.log('Real caps: VOLUME_FILL 8,192; organisers A from 8,704, B from 8,768; the owner\'s designated device away from entry 7,000.');
console.log('\n(1) Positive control: nobody reaches an organiser\'s rung while the owner\'s device is away (the group stops at 8,500 entries); it comes back');
for (const rule of ['v15', 'v16']) for (const page of [105, 100000]) {
  const r = run({ rule, page, order: 'mailbox', scenario: 'nobody-turned' });
  const ok = r.first && r.first.by === 'O' && r.secondTurns.length === 0 && r.ends.size === 1;
  console.log(`  ${rule}, folds of ${String(page).padStart(6)}: ${line(r)} -> ${ok ? 'the owner turns (live)' : 'FAILS the control'}`);
  if (!ok) controlFails++;
}
for (const [label, scenario] of [['(2) The critic\'s trace: organiser A turns while the owner\'s device is away; the owner\'s device comes back', 'organiser-turns'], ['(3) Organiser against organiser: the owner\'s device and A\'s are away, B turns; both come back', 'org-vs-org']]) {
  console.log('\n' + label);
  for (const order of ['mailbox', 'told-first']) for (const page of [64, 105, 256, 511, 1024, 100000]) {
    const out = {};
    for (const rule of ['v15', 'v16']) { const r = run({ rule, page, order, scenario }); out[rule] = r; }
    const red = out.v15.secondTurns.length > 0, green = out.v16.secondTurns.length === 0 && out.v16.ends.size === 1;
    if (red) v15Reds++; if (green) greens++; else console.log('  !! v16 FAILS here');
    console.log(`  ${order.padEnd(10)} folds of ${String(page).padStart(6)}: v15 ${line(out.v15)}`);
    console.log(`  ${''.padEnd(10)} ${''.padStart(15)}  v16 ${line(out.v16)}`);
  }
}
console.log(`\nSummary: the positive control turns under both rules in ${4 - controlFails} of 4 runs; v15 signs a second turn in ${v15Reds} of 24 runs of cases (2) and (3); v16 signs none, and every phone ends in one volume, in ${greens} of 24.`);
