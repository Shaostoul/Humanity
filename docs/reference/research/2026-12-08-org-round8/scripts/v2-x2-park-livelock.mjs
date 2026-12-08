// v2-X2: v2's answer order (asked entries, then what they name directly, then the rest oldest first, up to
// ANSWER_MAX) plus "wants name a parked entry's missing parents" plus parking capped at 4 x ANSWER_MAX per
// sender ("overflow is dropped and asked for again"). A model of exactly those rules, with the told heads
// covering everything the asker stores (the best case for the answerer). The design's progress argument
// ("they are new to the asker by construction, so every such answer moves something") counts objects that
// ARRIVE; this counts objects STORED. A gap deeper than the park, and wider than the want, is never closed:
// the asked ids and their direct parents fill every answer, all parked, the park overflows, and the
// oldest-first part that could be stored never gets a slot.
const C = Number(process.env.C || 64), WANT = 32, PARK = Number(process.env.PARK || 4 * C);
const HEADS_PARKED_ASKED = process.env.REASK === '1'; // ambiguity: is a parked head still "lacked"?
function run(Wd, Dp) {
  // DAG: g0 (held), then Wd chains of depth Dp on g0, then one merge head m on every tip.
  const par = new Map([['g0', []]]); const depth = new Map([['g0', 0]]);
  const tips = [];
  for (let c = 0; c < Wd; c++) { let p = 'g0'; for (let d = 1; d <= Dp; d++) { const id = `c${c}d${d}`; par.set(id, [p]); depth.set(id, d); p = id; } tips.push(p); }
  par.set('m', tips.slice()); depth.set('m', Dp + 1);
  const all = [...par.keys()];
  const stored = new Set(['g0']); const parked = new Set();
  const order = (a, b) => depth.get(a) - depth.get(b) || (a < b ? -1 : 1);
  const pastOf = (ids) => { const out = new Set(); const walk = ids.slice(); while (walk.length) { const x = walk.pop(); if (out.has(x)) continue; out.add(x); walk.push(...par.get(x)); } return out; };
  let windows = 0, arrivedTotal = 0, droppedTotal = 0;
  while (stored.size < all.length && windows < 3000) {
    windows++;
    // A's want: the advertised head if lacked, then missing parents of parked entries (by depth, then id), at most WANT ids.
    const ids = [];
    if (!stored.has('m') && (HEADS_PARKED_ASKED || !parked.has('m'))) ids.push('m');
    const miss = new Set();
    for (const p of parked) for (const q of par.get(p)) if (!stored.has(q) && !parked.has(q)) miss.add(q);
    for (const q of [...miss].sort(order)) { if (ids.length >= WANT) break; if (!ids.includes(q)) ids.push(q); }
    // B's answer: told pasts = everything A stores.
    const told = stored;
    const out = [];
    const add = (x) => { if (out.length < C && !out.includes(x) && !told.has(x)) out.push(x); };
    for (const x of ids) add(x);
    for (const x of ids) for (const q of par.get(x)) add(q);
    for (const x of [...pastOf(ids)].filter((y) => !told.has(y)).sort(order)) add(x);
    arrivedTotal += out.length;
    // A takes: store what can be stored (cascade with the park), park the rest up to PARK, drop overflow.
    for (const x of out) if (!stored.has(x)) parked.add(x);
    let moved = true;
    while (moved) { moved = false; for (const x of [...parked]) if (par.get(x).every((q) => stored.has(q))) { stored.add(x); parked.delete(x); moved = true; } }
    if (parked.size > PARK) { const keep = process.env.KEEP === 'newest' ? [...parked].slice(-PARK) : [...parked].slice(0, PARK); droppedTotal += parked.size - PARK; parked.clear(); keep.forEach((x) => parked.add(x)); }
  }
  return { windows, stored: stored.size, total: all.length, arrivedTotal, droppedTotal, parked: parked.size };
}
console.log('ANSWER_MAX', C, '| park', PARK, 'per sender | want', WANT, 'ids | parked head re-asked:', HEADS_PARKED_ASKED, '| overflow keeps', process.env.KEEP === 'newest' ? 'the newest arrivals' : 'the oldest parked');
for (const [Wd, Dp] of [[1, 1000], [10, 30], [50, 20], [50, 6], [200, 5], [33, 8]]) {
  const r = run(Wd, Dp);
  const done = r.stored === r.total;
  console.log(`gap ${String(Wd).padStart(3)} wide x ${String(Dp).padStart(4)} deep (${r.total - 1} entries): ${done ? 'synced in ' + r.windows + ' windows (' + (r.windows * 10 / 60).toFixed(1) + ' h)' : 'NOT synced after ' + r.windows + ' windows: stored ' + r.stored + ' of ' + r.total + ', parked ' + r.parked + ', arrived ' + r.arrivedTotal + ', dropped ' + r.droppedTotal}`);
}
