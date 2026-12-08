// N4b: the quorum base's slow path at its worst: P members who joined in a line, then an admin asks Q questions
// each from the old view (following only the admin's own acceptance, so the members are not in any question's
// electorate but all of them are in the cut of what does not follow it). baseOfQ then checks every member in
// every question: Q x P membership reads. Valid entries throughout (an organiser asking from an old view is
// allowed; N4 is exactly the rule about it).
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
const P = Number(process.env.P || 2500), Q = Number(process.env.Q || 4900);
const o = person(1), adm = person(2);
const f = await org.buildFounding({ name: 'Barangay hall', about: '', directory: 'members', roles: book.roles, decisions: kinds }, { authorPublicKey: o.pub, sign: o.sign, blake3, createdAt: T0 });
const subs = [f.submission]; let clock = T0; let last = [];
const sign = async (who, act, prev) => { clock += 1000; const b = await org.buildEntry(f.objectId, act, { authorPublicKey: who.pub, sign: who.sign, blake3, createdAt: clock, prev: prev ?? last }); subs.push(b.submission); if (!prev) last = [b.objectId]; return b.objectId; };
const ainv = await sign(o, { act: 'invite', who: adm.pub, role: 'admin', until: clock + 365 * DAY });
const aacc = await sign(adm, { act: 'accept', invite: ainv });
for (let i = 0; i < P; i++) { const inv = await sign(o, { act: 'invite', who: person(100 + i).pub, role: 'member', until: clock + 365 * DAY }); await sign(person(100 + i), { act: 'accept', invite: inv }); }
const lineEnd = subs.length;
const fold = async (label, s) => { const t = performance.now(); const r = await org.fold(f.objectId, s, deps); const ms = performance.now() - t; console.log(label.padEnd(64), 'entries', s.length - 1, '| whole', ms.toFixed(0), 'ms | rules', org.lastFold.rulesMs.toFixed(0), 'ms'); return r.state; };
await fold(`${P} members in a line`, subs);
for (let k = 0; k < Q && subs.length < org.MAX_ENTRIES; k++) await sign(adm, { act: 'propose', motion: { kind: 'everyday', title: 'Q' + k, body: '', closesAt: clock + 30 * DAY } }, [aacc]);
const st = await fold(`plus ${subs.length - lineEnd} questions by an admin, each from the old view`, subs);
const p = [...st.proposals.values()][0];
console.log('a question: electorate', p.electorate.size, '| quorum base', p.base);
