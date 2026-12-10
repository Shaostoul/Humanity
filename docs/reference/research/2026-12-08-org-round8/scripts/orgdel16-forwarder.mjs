// orgdel16: which forwarder the SHIPPED rule picks for a newcomer's passes and its 7-day resends
// (web/shared/org-door.js forwarder, the twin of src/gui/org_door.rs:650-659; route() in
// web/pages/orgs-app.js and src/engine/org_door.rs:146-160 call it for every pass not sent direct),
// when the inviter has gone offline after the first member answered. The state carries only what
// forwarder reads: the newcomer's acceptance, the invitation it names, the members, and held passes.
import { pathToFileURL } from 'node:url';
import path from 'node:path';
const door = await import(pathToFileURL(path.join(process.argv[2], 'web', 'shared', 'org-door.js')).href);
const k = (n) => new Uint8Array(1952).fill(n);
const hex = (u) => Buffer.from(u).toString('hex');
const [ana, mo, mae, nel] = [k(1), k(2), k(3), k(4)];
const did = (key) => 'did:' + hex(key).slice(0, 8);
const st = {
  did,
  members: new Map([ana, mo, mae, nel].map((x) => [did(x), { key: x }])),
  invites: new Map([['inv-nel', { by: ana, who: nel }]]),
  log: [{ act: { act: 'accept', invite: 'inv-nel' }, actor: nel, refused: null }],
};
const ORG = 'org';
const DAY = 20800;
const rec = door.newRecord();
const hold = (from, until) => rec.held.set(door.pairKey(ORG, hex(from)), { pass: 'p', serial: 's', until });
const name = (h) => ({ [hex(ana)]: 'Ana (inviter, OFFLINE)', [hex(mo)]: 'Mo (answered)', [hex(mae)]: 'Mae', null: 'none' })[h];
hold(ana, DAY + 30);                       // the invitation's 30-day pass
console.log('control, before any member answered: forwarder =', name(door.forwarder(rec, ORG, st, nel, DAY)));
hold(mo, DAY + 180);                       // Mo answered directly; Ana then went offline
for (const d of [0, 7, 14, 21, 28, 30, 31]) {
  console.log(`day +${String(d).padStart(2)} (Nel's resend of its pass for Mae): forwarder =`, name(door.forwarder(rec, ORG, st, nel, DAY + d)));
}
