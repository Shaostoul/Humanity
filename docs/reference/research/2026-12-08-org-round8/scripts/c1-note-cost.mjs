// C1': what ONE ordinary note from a current member costs a phone holding a big log (the website): one store
// and one fold of the whole log, every note, live (orgs-app.js takeLive takes each DM alone; the desktop's
// screens_dm takes each DM alone too). A want's answer is up to 256 such notes.
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
const REPO = process.env.REPO || 'C:/Humanity/.claude/worktrees/agent-a767f697d305a0043';
const imp = (p) => import(pathToFileURL(path.join(REPO, ...p.split('/'))).href);
const noble = await imp('web/shared/vendor/noble-pq.bundle.js');
const org = await imp('web/shared/org-log.js');
const om = await imp('web/shared/org-mail.js');
const decision = await imp('web/shared/org-decision.js');
const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
const deps = { blake3, pqVerify: async () => true };
const book = org.roleBookFrom(JSON.parse(fs.readFileSync(path.join(REPO, 'data', 'orgs', 'roles.json'), 'utf8')));
const kinds = decision.foundingKinds(decision.decisionBookFrom(JSON.parse(fs.readFileSync(path.join(REPO, 'data', 'orgs', 'decisions.json'), 'utf8'))));
const T0 = 1800000000000, DAY = 86400000, MIN = 60000;
const FAKE = new Uint8Array(3309).fill(5);
const person = (n) => { const pub = new Uint8Array(1952).fill(9); pub[0] = (n >> 8) & 255; pub[1] = n & 255; return { pub, sign: async () => FAKE }; };
const o = person(1);
const f = await org.buildFounding({ name: 'Village', about: '', directory: 'members', roles: book.roles, decisions: kinds }, { authorPublicKey: o.pub, sign: o.sign, blake3, createdAt: T0 });
const subs = [f.submission]; let clock = T0; let last = [];
const sign = async (who, act) => { clock += 1000; const b = await org.buildEntry(f.objectId, act, { authorPublicKey: who.pub, sign: who.sign, blake3, createdAt: clock, prev: last }); subs.push(b.submission); last = [b.objectId]; return b.objectId; };
const people = Array.from({ length: 49 }, (_, n) => person(100 + n));
for (const p of people) { const inv = await sign(o, { act: 'invite', who: p.pub, role: 'member', until: clock + 365 * DAY }); await sign(p, { act: 'accept', invite: inv }); }
const SIZES = (process.env.SIZES || '2500,5000,9900').split(',').map(Number);
let qid = null;
for (const size of SIZES) {
  while (subs.length - 1 < size - 1) {
    if ((subs.length % 52) === 0 || !qid) qid = await sign(o, { act: 'propose', motion: { kind: 'everyday', title: 'Q', body: '', closesAt: clock + 365 * DAY } });
    else await sign(people[subs.length % 49], { act: 'vote', proposal: qid, choice: 'yes' });
  }
  const log = subs.slice();
  const view = (await org.fold(f.objectId, log, deps)).state;
  // One member's vote, built on the log's head.
  const v = await org.buildEntry(f.objectId, { act: 'vote', proposal: qid, choice: 'no' }, { authorPublicKey: people[0].pub, sign: people[0].sign, blake3, createdAt: clock + 500, prev: last });
  let t = performance.now();
  const r = await om.takeNotes(f.objectId, log, [{ from: people[0].pub, objects: [v.submission] }], [], o.pub, clock + 1000, deps, view);
  const ms = performance.now() - t;
  t = performance.now(); await org.store(f.objectId, log, deps); const sMs = performance.now() - t;
  console.log(`log of ${size} entries: one member's one-vote note took ${ms.toFixed(0)} ms (stores ${r.stores}, folds ${r.folds}, merged ${r.merged}); a store alone ${sMs.toFixed(0)} ms`);
}
