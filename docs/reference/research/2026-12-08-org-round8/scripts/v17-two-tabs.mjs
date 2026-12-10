// v17-two-tabs.mjs: does the website's stored copy keep every object when two tabs are open? (design v17, section 6's
// website store, D10; the v16 delivery review, finding 2, whose trace orgdel16-two-tabs.mjs ran the shipped
// recordsToSave.) A model of the naming rule, not the shipped code: the store is a Map standing in for IndexedDB, a put
// per key (last writer wins), each tab with its own in-memory log and its own count of what it saved.
// v16 (as built): an object's record is named by its position in this tab's log ("o:<tag>:<n>"); the state record
//   (outbox, pins) is written whole by whichever tab saves last.
// v17: an object's record is named by its object id, so a put is idempotent and two tabs never overwrite each other's
//   objects; and only the tab holding the Web Locks lock "orgs:<identity>" runs the organisations engine and writes the
//   state record (another tab shows "open in another tab" with a button to move it here, which waits for the lock).
// Run from the round-eight folder: node scripts/v17-two-tabs.mjs
function run(rule, tabsN) {
  const store = new Map(); let lockHolder = null;
  const tabs = Array.from({ length: tabsN }, (_, i) => ({ name: 'AB'[i], log: [], saved: 0, outbox: [] }));
  const runs = (t) => rule === 'v16' || (lockHolder ??= t.name) === t.name;    // v17: the first tab takes the lock
  const take = (t, o) => { if (!runs(t)) return; if (!t.log.includes(o)) t.log.push(o); };
  const queue = (t, item) => { if (!runs(t)) return; t.outbox.push(item); };
  const save = (t) => {
    if (!runs(t)) return;
    if (rule === 'v16') { for (let n = t.saved; n < t.log.length; n++) store.set('o:' + String(n).padStart(9, '0'), t.log[n]); t.saved = t.log.length; }
    else for (const o of t.log) store.set('o:' + o, o);
    store.set('state', JSON.stringify(t.outbox));
  };
  const [a, b] = tabs;
  for (const t of tabs) { take(t, 'F'); take(t, 'X'); save(t); }
  take(a, 'Y'); queue(a, 'Y to members'); save(a);                     // A signs Y (saved at once)
  if (b) { take(b, 'Z'); queue(b, 'pass to Nel'); save(b); take(b, 'Y'); save(b); }   // B takes Z, then Y's self-copy
  take(a, 'Z'); save(a);                                               // A takes Z
  const objects = new Set([...store].filter(([k]) => k.startsWith('o:')).map(([, v]) => v));
  const outbox = JSON.parse(store.get('state'));
  return { missing: ['F', 'X', 'Y', 'Z'].filter((o) => !objects.has(o)), outbox, idle: b && !runs(b) };
}
const c16 = run('v16', 1), c17 = run('v17', 1), r16 = run('v16', 2), r17 = run('v17', 2);
const f = (r) => `objects missing on reload: ${r.missing.join(', ') || 'none'}; stored outbox: ${r.outbox.join(', ') || 'empty'}${r.idle ? ' (tab B showed "open in another tab")' : ''}`;
console.log(`(1) Positive control, one tab: v16 ${f(c16)}; v17 ${f(c17)}`);
console.log(`(2) Two tabs (A signs Y; B takes Z, then Y's self-copy; A takes Z): v16 ${f(r16)}; v17 ${f(r17)}`);
const control = !c16.missing.length && !c17.missing.length, red = r16.missing.length > 0 || !r16.outbox.includes('Y to members') || !r16.outbox.includes('pass to Nel'), green = !r17.missing.length && r17.outbox.includes('Y to members');
console.log(`\nSummary: control ${control ? 'holds' : 'FAILS'}; v16 loses an object or an outbox item with two tabs: ${red ? 'yes (red)' : 'no'}; v17 keeps every object and the writing tab's outbox: ${green ? 'yes (green)' : 'NO'}.`);
