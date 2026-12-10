// v17-outbox-writes.mjs: what the desktop writes to disk while it streams a join (design v17, section 6's store lines,
// D10; the v16 delivery review, finding 3, whose orgdel16-outbox-writes.mjs measured the build). Byte counts only, no
// disk writes; the JSON shapes and sizes are orgdel16-outbox-writes.mjs's (keys of 3,904 hex characters, a pass of
// 4,513 characters, the door record holding one given and one held pass per member).
// v16 (as built): one outbox item per delivery of 7 ids; after every send the whole state record (the outbox) and the
//   whole door record are rewritten and fsynced.
// v17: the outbox holds a join as one stream item per newcomer (recipient, organisation, next position); the state
//   record is saved after a 2-second quiet spell and at most 10 seconds after the first change, never per send; the door
//   record is written only when its content changed (a forwarded pass, a switch row), not on every delivery.
// A join streams 1 note a second after a burst of 8 (the pacer). Run: node scripts/v17-outbox-writes.mjs
const KEY = (n) => n.toString(16).padStart(8, '0').repeat(488), ID = (n) => n.toString(16).padStart(8, '0').repeat(8);
const PASS = '{"v":1,"aud":"united-humanity.us","serial":"' + 'a'.repeat(32) + '","until":20980,"sig":"' + 'S'.repeat(4412) + '"}';
const ORG = ID(1), SEAL = 28;
const doorLen = (members) => JSON.stringify({ v: 1, given: Array.from({ length: members - 1 }, (_, m) => ({ org: ORG, who: KEY(m + 2), serial: 'b'.repeat(32), until: 20980, pass: PASS, sent_day: 20800, used: true })), held: Array.from({ length: members - 1 }, (_, m) => ({ org: ORG, who: KEY(m + 2), serial: 'c'.repeat(32), until: 20980, pass: PASS })), off: [], confirmed: [], unswitch: [], owed: [], lost: [], marks: [], forward: [] }).length + SEAL;
function v16(entries, members) {
  const out = []; const nc = KEY(9999);
  for (let i = 0; i < entries; i += 7) out.push({ org: ORG, to: nc, ids: Array.from({ length: Math.min(7, entries - i) }, (_, k) => ID(1000 + i + k)) });
  for (let m = 0; m < members - 2; m++) out.push({ org: ORG, to: KEY(m + 2), ids: [ID(999)] });
  const door = doorLen(members); let bytes = 0, writes = 0, t = 0; const n0 = out.length;
  while (out.length) { out.shift(); bytes += JSON.stringify({ v: 2, outbox: out }).length + SEAL + door; writes += 2; if (n0 - out.length > 8) t++; }
  return { bytes, writes, minutes: t / 60, items: n0 };
}
function v17(entries, members, doorChanges = 2) {
  const fan = Array.from({ length: members - 2 }, (_, m) => ({ org: ORG, to: KEY(m + 2), ids: [ID(999)] }));
  const notes = Math.ceil(entries / 6) + fan.length; let t = 0, bytes = 0, writes = 0, firstChange = null, lastChange = null, sent = 0;
  const state = () => JSON.stringify({ v: 2, outbox: [...fan.slice(Math.min(fan.length, sent)), ...(sent < notes ? [{ org: ORG, to: KEY(9999), stream: true, next: Math.max(0, sent - fan.length) }] : [])] }).length + SEAL;
  for (let s = 0; s < notes; s++) {
    sent++; if (s >= 8) t++; if (firstChange === null) firstChange = t; lastChange = t;
    if (t - firstChange >= 10) { bytes += state(); writes++; firstChange = null; }
  }
  bytes += state(); writes++;                                         // the quiet spell after the last send
  bytes += doorChanges * doorLen(members); writes += doorChanges;     // the door record: a forwarded pass, a switch row
  return { bytes, writes, minutes: t / 60, items: fan.length + 1 };
}
const fmt = (b) => (b >= 1e9 ? (b / 1e9).toFixed(2) + ' GB' : (b / 1e6).toFixed(1) + ' MB');
const c16 = v16(7, 2), c17 = v17(7, 2, 0);
console.log(`(1) Positive control: 7 entries, 2 members: v16 ${c16.items} item, ${c16.writes} writes, ${fmt(c16.bytes)}; v17 ${c17.items} item, ${c17.writes} write, ${fmt(c17.bytes)}`);
let red = 0, green = 0, n = 0;
for (const [e, m] of [[8200, 64], [10000, 64], [17700, 64]]) {
  const a = v16(e, m), b = v17(e, m); n++;
  console.log(`(${n + 1}) A join of ${e} entries to a group of ${m}: v16 ${a.items} outbox items, ${a.writes} fsynced writes over ${a.minutes.toFixed(1)} min, ${fmt(a.bytes)}; v17 ${b.items} items (one stream item and the acceptance to ${m - 2} members), ${b.writes} writes over ${b.minutes.toFixed(1)} min, ${fmt(b.bytes)}`);
  if (a.bytes > 1e9) red++; if (b.bytes < 50e6 && b.writes <= Math.ceil(b.minutes * 6) + 4) green++;
}
console.log(`\nSummary: the control writes a few kilobytes under both; v16 writes more than 1 GB per join in ${red} of ${n} joins; v17 writes under 50 MB, at most one state write per 10 seconds, in ${green} of ${n}.`);
