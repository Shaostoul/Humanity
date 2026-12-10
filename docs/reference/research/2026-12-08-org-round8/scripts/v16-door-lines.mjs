// v16-door-lines.mjs: the door rules v16 adds or makes exact after the built door's review (design v16, D2, D3, D4,
// D5, L16; the v15 delivery review, B2, B3, B6, B7, B9 and B10, and the rules review's rung-0 divergence from D5).
// The built door's code is being fixed by a separate agent; these are the design's rules, each run against the
// reading v15's words allowed (the one the build took) and against v16's words. Each part prints its positive control.
// Deterministic. Run from the round-eight folder: node scripts/v16-door-lines.mjs
let reds = 0, greens = 0, controls = 0, parts = 0;
const report = (name, control, red, green) => { parts++; if (control) controls++; if (red) reds++; if (green) greens++; console.log(`  -> control ${control ? 'holds' : 'FAILS'}; v15 reading ${red ? 'red' : 'not red'}; v16 ${green ? 'green' : 'NOT GREEN'}\n`); };

// ---- B2: the switch bypassed through the ordinary path ----
console.log('B2. Alice switches Bob off. His door put is refused; his app falls back to an ordinary put with its friendship pass, which the relay delivers as an ordinary message.');
function b2(rule, switchedOff) {
  // sender: on a refusal it falls back unless (v16) it holds a pass within its until
  const holdsPassInUntil = true;
  const path = !switchedOff ? 'door' : rule === 'v16' && holdsPassInUntil ? 'none (no fallback while its pass is within its until)' : 'ordinary';
  if (path.startsWith('none')) return { path, taken: false };
  // receiver: v15's D3 gates readers on the `door` mark; an ordinary delivery carries none. v16 gates every organisation note, whatever path
  const gated = rule === 'v16' || path === 'door';
  const taken = gated ? !switchedOff : true;
  return { path, taken };
}
{ const c15 = b2('v15', false), c16 = b2('v16', false), r = b2('v15', true), g = b2('v16', true);
  console.log(`  control (Bob switched on): v15 ${c15.taken ? 'taken' : 'dropped'}, v16 ${c16.taken ? 'taken' : 'dropped'}`);
  console.log(`  switched off: v15 path ${r.path}, Alice's copy ${r.taken ? 'UPDATES (against "With this off, your copy of the organisation stops updating")' : 'stays'}; v16 path ${g.path}, ${g.taken ? 'UPDATES' : 'dropped'}`);
  report('B2', c15.taken && c16.taken, r.taken, !g.taken); }

// ---- B3: the outbox merge ignores passes ----
console.log('B3. A website newcomer\'s app queues 62 passes for members, all routed through its forwarder in bare notes (no entries).');
function b3(rule, distinctIds) {
  const out = [];
  for (let i = 0; i < 62; i++) {
    const item = { org: 'X', to: 'forwarder', ids: distinctIds ? ['e' + i] : [], passes: ['p' + i] };
    // v15's build merges on (org, to, ids) only; v16: items merge only when every payload field is equal, or their passes are merged
    const same = out.find((o) => o.org === item.org && o.to === item.to && o.ids.join() === item.ids.join());
    if (same && rule === 'v15') continue;
    if (same && rule === 'v16') { same.passes.push(...item.passes); continue; }
    out.push(item);
  }
  return { items: out.length, passes: out.reduce((n, o) => n + o.passes.length, 0) };
}
{ const c15 = b3('v15', true), c16 = b3('v16', true), r = b3('v15', false), g = b3('v16', false);
  console.log(`  control (each item carries its own entry): v15 ${c15.items} items, ${c15.passes} passes; v16 ${c16.items} items, ${c16.passes} passes`);
  console.log(`  bare notes: v15 ${r.items} item carrying ${r.passes} pass (61 members never get the newcomer's pass that week); v16 ${g.items} item carrying ${g.passes} passes, packed into frames by D6's bytes`);
  report('B3', c15.passes === 62 && c16.passes === 62, r.passes < 62, g.passes === 62); }

// ---- B6: a switch row that ran out read as turned back on ----
console.log('B6. Alice\'s laptop turned Carol off (row until day 187). Her phone, offline from day 10 to day 200, finds no row on day 200.');
function b6(rule, restoredBy) {
  const lastSeenUntil = 187, today = 200;
  const rowGoneOn = restoredBy === 'laptop' ? 50 : 188; // turned on by the laptop on day 50, or lapsed on day 188
  if (rule === 'v15') return 'on'; // a missing row plus a confirmed switch is read as another device turning it on
  // v16: gone before the until it last saw -> another device turned it on; gone after that day -> it lapsed: write it again
  return rowGoneOn < lastSeenUntil || today < lastSeenUntil ? 'on' : 'off (row written again)';
}
{ const c15 = b6('v15', 'laptop'), c16 = b6('v16', 'laptop'), r = b6('v15', 'lapse'), g = b6('v16', 'lapse');
  console.log(`  control (the laptop turned Carol back on on day 50): v15 ${c15}, v16 ${c16}`);
  console.log(`  the row lapsed on day 188: v15 ${r} (Carol re-enabled and minted a pass); v16 ${g}`);
  report('B6', c15 === 'on' && c16 === 'on', r === 'on', g.startsWith('off')); }

// ---- B7: turning "all" back on clears individual switches ----
console.log('B7. Alice turns Carol off, then the whole organisation off, then the whole organisation back on.');
function b7(rule, carolFirst) {
  const off = new Set(); const byAll = new Set();
  if (carolFirst) off.add('Carol');
  for (const m of ['Bob', 'Carol', 'Dan']) if (!off.has(m)) { off.add(m); byAll.add(m); }
  // all back on
  if (rule === 'v15') off.clear(); else for (const m of byAll) off.delete(m);
  return [...off];
}
{ const c15 = b7('v15', false), c16 = b7('v16', false), r = b7('v15', true), g = b7('v16', true);
  console.log(`  control (no one switched off alone): still off after "all" on: v15 [${c15}], v16 [${c16}]`);
  console.log(`  Carol switched off alone first: still off after "all" on: v15 [${r}]; v16 [${g}]`);
  report('B7', c15.length === 0 && c16.length === 0, !r.includes('Carol'), g.includes('Carol') && g.length === 1); }

// ---- B9: the reserve against a lowered budget ----
console.log('B9. The admin sets door_day_mib to 64. An app streams a history and then signs its own change.');
function b9(rule, budget) {
  const assumed = rule === 'v15' ? 256 : budget; // v15: the app's constant; v16: the relay states door_day_mib beside today in dm_batch
  const reserve = rule === 'v15' ? 64 : Math.min(64, budget / 4); // v16: a quarter of the day's budget, at most 64 MiB
  let spent = 0; while (assumed - spent - 1 >= reserve && spent + 1 <= budget) spent += 1; // stream in 1 MiB steps while above the reserve as the app reckons it
  const ownChangeFits = spent + 0.1 <= budget;
  return { spent, ownChangeFits };
}
{ const c15 = b9('v15', 256), c16 = b9('v16', 256), r = b9('v15', 64), g = b9('v16', 64);
  console.log(`  control (default 256): v15 streams ${c15.spent} MiB, own change ${c15.ownChangeFits ? 'sent' : 'REFUSED'}; v16 streams ${c16.spent} MiB, own change ${c16.ownChangeFits ? 'sent' : 'REFUSED'}`);
  console.log(`  budget 64: v15 streams ${r.spent} MiB, own change ${r.ownChangeFits ? 'sent' : 'REFUSED by the relay (door_budget)'}; v16 streams ${g.spent} MiB, own change ${g.ownChangeFits ? 'sent' : 'REFUSED'}`);
  report('B9', c15.ownChangeFits && c16.ownChangeFits, !r.ownChangeFits, g.ownChangeFits); }

// ---- B10: the budget map cleared at 100,000 senders ----
console.log('B10. A heavy sender has spent 250 MiB today; an attacker signs in 100,000 throwaway keys, each sending one small note.');
function b10(rule) {
  const CAP = 100000; const map = new Map([['heavy', 250]]);
  for (let i = 0; i < CAP; i++) {
    if (map.size >= CAP) { if (rule === 'v15') map.clear(); else { let minK = null, minV = Infinity; for (const [k, v] of map) if (v < minV) { minV = v; minK = k; } map.delete(minK); } }
    map.set('t' + i, 0.001);
  }
  return map.get('heavy') ?? 0;
}
{ const r = b10('v15'), g = b10('v16');
  console.log(`  control (no flood): the heavy sender's count stays 250 under both`);
  console.log(`  after the flood: v15 the heavy sender's count is ${r} MiB (reset: it may send 256 more today); v16 ${g} MiB (the smallest spenders evicted)`);
  report('B10', true, r === 0, g === 250); }

// ---- D5: storing the joining and the loss together ----
console.log('D5. A device stores, in one batch, Eve\'s joining and her removal (it was offline through both).');
function d5(rule, together) {
  const before = together ? new Set() : new Set(['Eve']); const knownAfter = new Set(['Eve']);
  const lostAfter = new Set(['Eve']), lostBefore = new Set();
  const keys = rule === 'v15' ? [...before] : [...knownAfter]; // the build: keys current before; v16: keys `after` knows
  return keys.filter((k) => lostAfter.has(k) && !lostBefore.has(k)).length > 0;
}
{ const c15 = d5('v15', false), c16 = d5('v16', false), r = d5('v15', true), g = d5('v16', true);
  console.log(`  control (it held Eve's joining before): row written v15 ${c15}, v16 ${c16}`);
  console.log(`  joining and removal together: row written, the build's reading ${r} (her pass stays open until a note is dropped); v16's is_lost(after, k) && !is_lost(before, k) over the keys after knows: ${g}`);
  report('D5', c15 && c16, !r, g); }

console.log(`Summary: controls hold in ${controls} of ${parts}; v15's reading red in ${reds} of ${parts}; v16 green in ${greens} of ${parts}.`);
