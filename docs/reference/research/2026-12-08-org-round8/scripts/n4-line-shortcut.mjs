// N4: org-decision.js `baseOfQ` takes the fast path only while every entry from the question's place on
// follows EVERY entry before it (`lineFrom`, computed from the end of the record backwards, stopping at the
// first entry that does not). One entry concurrent with the last one (two people acting at the same time,
// the most ordinary thing in a village; or one sibling by any member on purpose) turns it off for every
// question, and each question then walks the whole record and re-reads membership. The cost test's shape
// (org-cost-web.test.js test 2, "questions after each joining", the 3,333-question shape) is a single line,
// so it can never see this.
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
const REPO = process.env.REPO || 'C:/Humanity/.claude/worktrees/agent-a767f697d305a0043';
const imp = (p) => import(pathToFileURL(path.join(REPO, ...p.split('/'))).href);
const noble = await imp('web/shared/vendor/noble-pq.bundle.js');
const org = await imp('web/shared/org-log.js');
const decision = await imp('web/shared/org-decision.js');
const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
const deps = { blake3, pqVerify: async () => true };
const book = org.roleBookFrom(JSON.parse(fs.readFileSync(path.join(REPO, 'data', 'orgs', 'roles.json'), 'utf8')));
const kinds = decision.foundingKinds(decision.decisionBookFrom(JSON.parse(fs.readFileSync(path.join(REPO, 'data', 'orgs', 'decisions.json'), 'utf8'))));
const T0 = 1800000000000, DAY = 86400000;
const FAKE = new Uint8Array(3309).fill(5);
const person = (n) => { const pub = new Uint8Array(1952).fill(9); pub[0] = (n >> 8) & 255; pub[1] = n & 255; return { pub, sign: async () => FAKE }; };
const o = person(1);
const f = await org.buildFounding({ name: 'Barangay hall', about: '', directory: 'members', roles: book.roles, decisions: kinds }, { authorPublicKey: o.pub, sign: o.sign, blake3, createdAt: T0 });
const subs = [f.submission]; let clock = T0; let last = []; const ids = [];
const sign = async (who, act, prev) => { clock += 1000; const b = await org.buildEntry(f.objectId, act, { authorPublicKey: who.pub, sign: who.sign, blake3, createdAt: clock, prev: prev ?? last }); subs.push(b.submission); if (!prev) last = [b.objectId]; ids.push(b.objectId); return b.objectId; };
const N = Number(process.env.N || 3333);
let i = 0;
while (i < N && subs.length + 3 <= org.MAX_ENTRIES - 2) {
  const inv = await sign(o, { act: 'invite', who: person(100 + i).pub, role: 'member', until: clock + 365 * DAY });
  await sign(person(100 + i), { act: 'accept', invite: inv });
  await sign(o, { act: 'propose', motion: { kind: 'everyday', title: 'Q', body: '', closesAt: clock + DAY } });
  i++;
}
const time = async (label, s) => { const t = performance.now(); const r = await org.fold(f.objectId, s, deps); const ms = performance.now() - t; console.log(label.padEnd(60), 'entries', s.length - 1, '| whole', ms.toFixed(0), 'ms | rules', org.lastFold.rulesMs.toFixed(0), 'ms | questions', r.state.proposals.size); return r.state; };
const a = await time(`the cost test's single line (${i} questions)`, subs);
// One member's listing following the entry BEFORE the last one: concurrent with the last question only.
const m = person(100);
const sib = (await org.buildEntry(f.objectId, { act: 'listing', name: 'at the same time', level: 'members' }, { authorPublicKey: m.pub, sign: m.sign, blake3, createdAt: clock + 500, prev: [ids[ids.length - 2]] })).submission;
const b = await time('the same plus ONE entry concurrent with the last', [...subs, sib]);
const same = [...a.proposals.values()].every((p) => b.proposals.get(p.id) && b.proposals.get(p.id).base === p.base);
console.log('every quorum base unchanged by the sibling:', same);
