// orgdel16: two tabs of the website's Organisations page, one identity, one IndexedDB (no tab lock in
// web/pages/orgs-app.js). Each tab keeps its own in-memory log and its own savedLen, and writes the
// records past its savedLen with the SHIPPED web/shared/org-store.js recordsToSave, whose part names
// are positional (recordName(tag, n), "o:<tag>:<n>"). The store is a Map standing in for the object
// store; putParts is a put per key, as IndexedDB's put is (last writer wins).
import { pathToFileURL } from 'node:url';
import path from 'node:path';
const REPO = process.argv[2];
const st = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-store.js')).href);
const ORG = 'org1';
const tagOf = () => 'tag';
function tab(name) { return { name, logs: { [ORG]: [] }, saved: new Map() }; }
const store = new Map();
function take(t, obj) { if (!t.logs[ORG].includes(obj)) t.logs[ORG].push(obj); }   // org.merge pushes new objects
function save(t) { const p = st.recordsToSave(t.saved, t.logs, tagOf); for (const [k, v] of p.puts) store.set(k, v.sub); t.saved = p.saved; }
function load() { const out = []; for (const k of [...store.keys()].sort()) if (k.startsWith('o:')) out.push(store.get(k)); return out; }
// Positive control: one tab, the same events: everything it holds is stored.
{
  store.clear(); const a = tab('A');
  for (const o of ['F', 'X', 'Y', 'Z']) { take(a, o); save(a); }
  console.log('control, one tab: holds', a.logs[ORG].join(','), '| stored on reload', [...new Set(load())].join(','));
}
// Two tabs. Both hold F, X. Tab A signs Y (saved at once, saveNow); tab B takes Z from a member first,
// then Y's self-copy; tab A then takes Z. Each saves after each change, as the batch would.
store.clear();
const a = tab('A'), b = tab('B');
for (const t of [a, b]) { take(t, 'F'); take(t, 'X'); save(t); }
take(a, 'Y'); save(a);          // A's own act: saveNow
take(b, 'Z'); save(b);          // B: a member's note
take(b, 'Y'); save(b);          // B: Y's self-copy
take(a, 'Z'); save(a);          // A: the member's note
// Both tabs now hold every object; neither ever writes an index it counts as saved again.
console.log('two tabs: A holds', a.logs[ORG].join(','), '| B holds', b.logs[ORG].join(','));
console.log('stored keys:', [...store.entries()].map(([k, v]) => k.slice(-3) + '=' + v).join(' '));
const back = new Set(load());
console.log('a reload of either tab finds', [...back].join(','), '| missing:', ['F', 'X', 'Y', 'Z'].filter((o) => !back.has(o)).join(',') || 'none');
// Keep both tabs open and let more notes come: the hole never heals (each tab writes only past its savedLen).
for (const o of ['P', 'Q']) { take(a, o); save(a); take(b, o); save(b); }
console.log('after two more notes in both tabs, still missing:', ['F', 'X', 'Y', 'Z', 'P', 'Q'].filter((o) => !new Set(load()).has(o)).join(',') || 'none');
