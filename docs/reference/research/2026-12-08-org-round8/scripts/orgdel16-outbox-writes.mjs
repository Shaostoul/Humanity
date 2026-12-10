// orgdel16: what the desktop inviter writes to disk while it streams a join, as the build has it.
// src/engine/org_mail.rs:180-182: `if changed { gs.orgs_page.flush_store(); }` after every pump frame
// that sent (or put back) a delivery; flush (src/gui/orgs_store.rs:400-437) rewrites the WHOLE main
// file (main_text: {"v":2,"outbox":[OutItem::to_json...]}) when the outbox changed, and the WHOLE door
// record when door_edit ran (passes_for calls door_edit for every delivery it builds,
// src/engine/org_door.rs:220), each with write_atomic (sync_all). The JSON shapes are copied from
// OutItem::to_json (src/gui/org_mail.rs:262) and DoorRecord::to_json (src/gui/org_door.rs:158);
// keys are 3,904 hex characters, a pass 4,513 characters (v16-pass-packing's real pass).
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
const KEY = (n) => (n.toString(16).padStart(8, '0')).repeat(488);     // 3,904 hex chars
const ID = (n) => (n.toString(16).padStart(8, '0')).repeat(8);        // 64 hex chars
const PASS = '{"v":1,"aud":"united-humanity.us","serial":"' + 'a'.repeat(32) + '","until":20980,"sig":"' + 'S'.repeat(4412) + '"}';
const ORG = ID(1);
const item = (to, ids) => ({ org: ORG, to, ids });
const mainText = (outbox) => JSON.stringify({ v: 2, outbox });
function doorText(members, orgs) {
  const given = [], held = [];
  for (let o = 0; o < orgs; o++) for (let m = 0; m < members - 1; m++) {
    given.push({ org: ID(100 + o), who: KEY(m + 2), serial: 'b'.repeat(32), until: 20980, pass: PASS, sent_day: 20800, used: true });
    held.push({ org: ID(100 + o), who: KEY(m + 2), serial: 'c'.repeat(32), until: 20980, pass: PASS });
  }
  return JSON.stringify({ v: 1, given, held, off: [], confirmed: [], unswitch: [], owed: [], lost: [], marks: [], forward: [] });
}
function join(entries, members, orgs) {
  const newcomer = KEY(9999);
  const ids = Array.from({ length: entries }, (_, i) => ID(1000 + i));
  const outbox = [];
  for (let i = 0; i < ids.length; i += 7) outbox.push(item(newcomer, ids.slice(i, i + 7)));      // chunked(all ids), CHUNK_IDS 7
  for (let m = 0; m < members - 2; m++) outbox.push(item(KEY(m + 2), [ID(999)]));               // the acceptance to every other member
  const door = doorText(members, orgs).length + 28;                                                // sealed: nonce 12 + tag 16
  let built = 0, batch = 0, mainBytes = 0, doorBytes = 0, writes = 0;
  // The pacer: a burst of 8, then 1 a second; each send is its own pump frame (one delivery a note).
  let t = 0, lastBatch = 0, batchMain = 0, batchWrites = 0;
  const startLen = outbox.length;
  while (outbox.length) {
    outbox.shift();
    const m = mainText(outbox).length + 28;
    mainBytes += m; doorBytes += door; writes += 2;
    if (startLen - outbox.length > 8) t += 1;
    if (t - lastBatch >= 10 || outbox.length === 0) { batchMain += m + door; batchWrites += 2; lastBatch = t; }
  }
  return { entries, members, orgs, items: startLen, firstMain: mainText([...Array(startLen)].map((_, i) => i)).length, startMain: 0, mainBytes, doorBytes, writes, minutes: t / 60, batchBytes: batchMain, batchWrites, door };
}
const fmt = (b) => (b / 1e9 >= 1 ? (b / 1e9).toFixed(2) + ' GB' : (b / 1e6).toFixed(1) + ' MB');
// Positive control: an outbox of one item writes one small main file per send.
{ const r = join(7, 2, 1); console.log(`control: 7 entries, 2 members: ${r.items} item(s), ${r.writes} writes, ${fmt(r.mainBytes + r.doorBytes)} in all`); }
for (const [e, m, o] of [[8200, 64, 1], [10000, 64, 1], [8200, 64, 5], [17700, 64, 1]]) {
  const r = join(e, m, o);
  const ob = JSON.stringify({ v: 2, outbox: [] }).length;
  console.log(`join of ${e} entries, ${m} members, door record for ${o} organisation(s) (${fmt(r.door)} sealed): ${r.items} outbox items, `
    + `${r.writes} fsynced writes over ${r.minutes.toFixed(1)} min: main file ${fmt(r.mainBytes)}, door record ${fmt(r.doorBytes)}, total ${fmt(r.mainBytes + r.doorBytes)}; `
    + `once per 10 s batch instead: ${r.batchWrites} writes, ${fmt(r.batchBytes)}`);
}
// How long one such write holds the frame on this machine (write + fsync + rename, as write_atomic does).
const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'orgdel16-'));
for (const mb of [1, 5, 6.4]) {
  const buf = Buffer.alloc(Math.round(mb * 1e6), 7);
  const times = [];
  for (let i = 0; i < 8; i++) {
    const t0 = process.hrtime.bigint();
    const tmp = path.join(dir, 'f.tmp'); const fd = fs.openSync(tmp, 'w'); fs.writeSync(fd, buf); fs.fsyncSync(fd); fs.closeSync(fd); fs.renameSync(tmp, path.join(dir, 'f'));
    times.push(Number(process.hrtime.bigint() - t0) / 1e6);
  }
  times.sort((a, b) => a - b);
  console.log(`one atomic write of ${mb} MB here: median ${times[4].toFixed(1)} ms, worst ${times[7].toFixed(1)} ms (a frame at 120 fps is 8.3 ms)`);
}
fs.rmSync(dir, { recursive: true, force: true });
