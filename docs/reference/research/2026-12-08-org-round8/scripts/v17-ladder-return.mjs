// v17-ladder-return.mjs: when may a returning leader's device sign a no-book turn? (design v17, P1 rule 13's caught-up
// line and what blocks it; the v16 rules review, finding 2, and its note that v16-ladder-return.mjs never ran the
// 10-minute fallback and modelled "told" as holding the turn object, where X1 tells only a root id).
//
// The device D is a leader's designated device whose stored count of volume v has reached its threshold. It may sign
// only when "caught up" and not blocked; otherwise it asks members, one ask at a time in the order their passes arrived,
// an online member answering in a minute, a silent one skipped after 10 minutes for the rest of the run (X2, R-g).
// v16 (rule 13 as written): caught up once, since it connected: its mailbox fetch returned its last page, and it asked a
//   member for told seeds and stored the answer's turns with their pasts, or 10 minutes passed with no member
//   answering; never while it holds, waits for the past of, or has been told of a turn of volume v whose writer is the
//   owner or above member, and it fetches that turn's past first (no bound). Told seeds carry root ids only, so "told
//   of a turn whose writer is ..." has two readings, both run: v16/id-blocks (a root known only by its id blocks until
//   the turn is held) and v16/id-free (it does not block).
// v17: caught up is judged when signing: within the last 20 minutes its mailbox fetch returned its last page and, after
//   it, it asked a member for told seeds and stored the answer (the ids, not the turns), or 10 minutes passed with no
//   member answering. (The critic's wording, a fetch within the last 10 minutes and 10 minutes of silence after the ask,
//   cannot both hold: run as written, case (2) never turns; v17 widens the window to 20.) Blocks:
//   (1) a turn of volume v it holds or parks whose writer is a leader in its current state, until its past is stored,
//   or every member it can reach was asked for the missing entries and none sent them (then the app shows "[writer]
//   started a new volume whose history has not reached anyone" and goes on; another turn of volume v by that writer
//   whose past is missing does not block again); (2) a root of volume v+1 known only by its id (a told seed's root, or
//   the `vol` of an entry it holds or parks), until it holds that turn (then (1), judged by its writer) or every member
//   it can reach was asked for it and none sent it.
// Cases: (1) control, nobody turned, members online; (2) the fallback, nobody turned, every member offline; (3) the
// critic's v15 trace in mailbox order (organiser A turned; D must follow A's turn, v16's green, kept); (4) the phantom
// turn: organiser Z's turn names an entry Z never sends; (4b) Z sends a new phantom turn every 5 minutes; (5) a member
// tells a root id that does not exist; (6) the owner away more than 7 days: A's turn expired from D's mailbox (D7),
// v+1 entries naming it are parked, and the first member asked is behind; (7) the latch: D connected for 3 days,
// outside the fan-out of A's turn, reaches its threshold now. Time in minutes; 30 days simulated.
// Deterministic. Run from the round-eight folder: node scripts/v17-ladder-return.mjs
const LIMIT = 30 * 24 * 60;
function sim(ruleIn, sc) {
  const W = ruleIn === 'critic' ? 10 : 20; const rule = ruleIn === 'critic' ? 'v17' : ruleIn; // critic: the line as worded, a fetch within 10 minutes
  const members = sc.members.map((m) => ({ ...m }));
  const turns = sc.turns;                       // id -> { writer, leader, phantom }
  const real = Object.entries(turns).filter(([, t]) => !t.phantom && t.leader).map(([id]) => id);
  const held = new Map();                       // id -> { pastStored }
  const known = new Set();                      // root ids known only by id
  const cleared = new Set(), clearedWriters = new Set(), skipped = new Set();
  let answerRoot = null; let lastFetch = sc.connectedSince ?? null, seedsAt = sc.connectedSince ?? null, seedsAskedAt = null, seedsAnswered = false, latched = sc.connectedSince != null;
  const notices = [];
  const deliver = (t) => { for (const it of sc.mailbox) if ((it.at ?? 0) === t) { if (it.turn) held.set(it.turn, { pastStored: false }); if (it.vplus) known.add(it.vplus); } };
  let ask = null; // { what, id, idx, startedAt }
  const asked = (what, id) => ask && ask.what === what && ask.id === id;
  const queue = [];
  const want = (what, id) => { if (!asked(what, id) && !queue.some((q) => q.what === what && q.id === id)) queue.push({ what, id }); };
  const limit = sc.limit || LIMIT;
  for (let t = 0; t <= limit; t++) {
    deliver(t);
    for (const [id, h] of held) if (known.has(id)) known.delete(id);
    // the fetch: v17 fetches whenever its last fetch is older than 10 minutes and it would sign; v16 once at return
    if (rule === 'v17' && (lastFetch === null || t - lastFetch > W || (W === 10 && t - lastFetch >= 10))) { lastFetch = t; seedsAnswered = false; seedsAskedAt = null; want('seeds'); }
    if (rule !== 'v17' && lastFetch === null) { lastFetch = t; want('seeds'); }
    // what to ask for
    for (const [id, h] of held) { const T = turns[id]; if (T.leader && !h.pastStored && !cleared.has(id) && !(rule === 'v17' && clearedWriters.has(T.writer) && sc.sameWriterClause !== false)) want('past', id); }
    for (const id of known) if (!cleared.has(id)) want('turn', id);
    // run the current ask
    if (!ask && queue.length) { ask = { ...queue.shift(), idx: 0, startedAt: t }; if (ask.what === 'seeds') seedsAskedAt = t; }
    if (ask) {
      while (ask.idx < members.length && skipped.has(members[ask.idx].name)) ask.idx++;
      if (ask.idx >= members.length) { // a round with no member sending it
        if (ask.what === 'seeds') { /* nobody answered: caught up by the 10-minute clause below */ }
        else if (rule === 'v17') { cleared.add(ask.id); if (ask.what === 'past') { clearedWriters.add(turns[ask.id].writer); notices.push(`${turns[ask.id].writer} started a new volume whose history has not reached anyone (minute ${t})`); } }
        else { ask = { ...ask, idx: 0, startedAt: t }; skipped.clear(); } // v16: no bound; it asks again
        if (ask && ask.idx >= members.length) ask = null;
      } else {
        const m = members[ask.idx]; const on = typeof m.online === 'function' ? m.online(t) : m.online;
        if (on && t - ask.startedAt >= 1) {
          let ok = false;
          if (ask.what === 'seeds') { seedsAnswered = true; seedsAt = t; const r = m.seeds === 'current' ? (sc.newestRoot || null) : m.seeds === 'stale' ? null : m.seeds; answerRoot = r; if (r && !held.has(r)) known.add(r); ok = true; }
          else if (ask.what === 'turn') { if ((m.holds || []).includes(ask.id) && turns[ask.id]) { held.set(ask.id, { pastStored: false }); known.delete(ask.id); ok = true; } }
          else if (ask.what === 'past') { if (!turns[ask.id].phantom && (m.holds || []).includes(ask.id)) { held.get(ask.id).pastStored = true; ok = true; } }
          if (ok) ask = null; else { ask.idx++; ask.startedAt = t; }
        } else if (!on && t - ask.startedAt >= 10) { skipped.add(m.name); ask.idx++; ask.startedAt = t; }
      }
    }
    // a turn it would follow, held with its past: it follows (no turn of its own)
    const followable = [...held].find(([id, h]) => turns[id].leader && h.pastStored && !turns[id].phantom);
    if (followable) return { follows: followable[0], t, notices, second: false };
    // caught up?
    let caught;
    if (rule === 'v17') caught = lastFetch !== null && (W === 10 ? t - lastFetch < 10 : t - lastFetch <= W) && seedsAskedAt !== null && seedsAskedAt >= lastFetch && ((seedsAnswered && seedsAt >= seedsAskedAt) || (!seedsAnswered && t - seedsAskedAt >= 10));
    else {
      if (!latched) {
        const answerTurnsStored = !answerRoot || (held.has(answerRoot) && held.get(answerRoot).pastStored); // v16: the answer's turns stored with their pasts
        latched = (seedsAnswered && answerTurnsStored) || (!seedsAnswered && seedsAskedAt !== null && t - seedsAskedAt >= 10);
      }
      caught = latched;
    }
    // blocked?
    let blocked = false;
    for (const [id, h] of held) { const T = turns[id]; if (!T.leader || h.pastStored) continue; if (rule === 'v17') { if (!cleared.has(id) && !(clearedWriters.has(T.writer) && sc.sameWriterClause !== false)) blocked = true; } else blocked = true; }
    for (const id of known) { if (rule === 'v17') { if (!cleared.has(id)) blocked = true; } else if (rule === 'v16/id-blocks') blocked = true; }
    if (caught && !blocked) return { turns: true, t, notices, second: real.length > 0 };
  }
  return { never: true, notices, limit };
}
const say = (r) => r.follows ? `follows ${r.follows}'s turn at minute ${r.t} (no turn of its own)` : r.turns ? (r.second ? `SIGNS A SECOND TURN at minute ${r.t} (a leader's turn existed that it would follow)` : `turns at minute ${r.t}`) : `NEVER TURNS in ${(r.limit / 1440).toFixed(0)} days (the group stops at its ceiling)`;
const M = (name, extra = {}) => ({ name, online: true, seeds: 'current', holds: [], ...extra });
const cases = [
  { label: '(1) Positive control: nobody turned while D was away; members online', kind: 'live', sc: { members: [M('M1'), M('M2'), M('M3')], turns: {}, mailbox: [] } },
  { label: '(2) Positive control for the fallback: nobody turned; every member offline', kind: 'live', sc: { members: [M('M1', { online: false }), M('M2', { online: false }), M('M3', { online: false })], turns: {}, mailbox: [] } },
  { label: '(3) The critic\'s v15 trace, mailbox order: organiser A turned while D was away; A\'s turn is in D\'s mailbox', kind: 'follow', sc: { members: [M('M1', { holds: ['A'] }), M('M2', { holds: ['A'] })], turns: { A: { writer: 'A', leader: true } }, mailbox: [{ turn: 'A' }], newestRoot: 'A' } },
  { label: '(4) Phantom turn: organiser Z\'s turn names an entry Z never sends; nobody else turned', kind: 'live', sc: { members: [M('M1'), M('M2'), M('M3'), M('M4'), M('M5'), M('Z', { online: false })], turns: { Z1: { writer: 'Z', leader: true, phantom: true } }, mailbox: [{ turn: 'Z1' }] } },
  { label: '(4b) The same, Z online and sending a new phantom turn every 5 minutes for 3 days', kind: 'live', sc: { members: [M('M1'), M('M2'), M('M3'), M('M4'), M('M5'), M('Z')], turns: Object.fromEntries(Array.from({ length: 864 }, (_, i) => ['Z' + i, { writer: 'Z', leader: true, phantom: true }])), mailbox: Array.from({ length: 864 }, (_, i) => ({ turn: 'Z' + i, at: i * 5 })), limit: 3 * 24 * 60 } },
  { label: '(5) A member tells a root id that does not exist (the first member asked)', kind: 'live', sc: { members: [M('M1', { seeds: 'X-fake' }), M('M2'), M('M3')], turns: {}, mailbox: [] } },
  { label: '(6) The owner away 8 days: A\'s turn expired from D\'s mailbox (D7), v+1 entries naming it parked; the first member asked is behind', kind: 'follow', sc: { members: [M('M1', { seeds: 'stale' }), M('M2', { holds: ['A'] }), M('M3', { holds: ['A'] })], turns: { A: { writer: 'A', leader: true } }, mailbox: [{ vplus: 'A' }], newestRoot: 'A' } },
  { label: '(6b) The same, the first member asked offline', kind: 'follow', sc: { members: [M('M1', { online: false }), M('M2', { holds: ['A'] }), M('M3', { holds: ['A'] })], turns: { A: { writer: 'A', leader: true } }, mailbox: [{ vplus: 'A' }], newestRoot: 'A' } },
  { label: '(7) The latch: D connected 3 days ago (caught up then), outside the fan-out of A\'s turn signed a day ago, reaches its threshold now', kind: 'follow', sc: { members: [M('M1', { holds: ['A'] }), M('M2', { holds: ['A'] })], turns: { A: { writer: 'A', leader: true } }, mailbox: [], newestRoot: 'A', connectedSince: -3 * 24 * 60 } },
];
let controls = 0, red = 0, green = 0, redCases = 0;
for (const c of cases) {
  console.log(`\n${c.label}`);
  const rs = {};
  for (const rule of ['v16/id-blocks', 'v16/id-free', 'v17']) { rs[rule] = sim(rule, c.sc); console.log(`  ${rule.padEnd(13)}: ${say(rs[rule])}${rs[rule].notices.length ? '; shown: "' + rs[rule].notices[0].replace(/ \(minute.*/, '') + '"' : ''}`); }
  const good = (r) => (c.kind === 'live' ? r.turns && !r.second : !!r.follows);
  if (c.label.startsWith('(1)') || c.label.startsWith('(2)') || c.label.startsWith('(3)')) { if (Object.values(rs).every(good)) controls++; }
  else { redCases++; if (!good(rs['v16/id-blocks']) || !good(rs['v16/id-free'])) red++; if (good(rs.v17)) green++; }
  if (c.label.startsWith('(2)')) console.log(`  the critic\'s wording (a fetch within the last 10 minutes, and 10 minutes since the ask with no answer): ${say(sim('critic', c.sc))}`);
  if (c.label.startsWith('(4b)')) { const lit = sim('v17', { ...c.sc, sameWriterClause: false }); console.log(`  v17 without "does not block again" (the critic's line alone): ${say(lit)}`); }
}
console.log(`\nSummary: the controls (nobody turned, members online; every member offline, the 10-minute fallback; the critic's v15 trace) hold under every rule (${controls} of 3); v16 fails under at least one reading of a bare id in ${red} of ${redCases} cases (phantom and fake root under both readings, the 8-day absence under "id-free", the latch under both); v17 turns or follows correctly in ${green} of ${redCases}.`);
