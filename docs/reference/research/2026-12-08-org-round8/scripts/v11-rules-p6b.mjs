// v11 re-run of v10-rules-p6b.mjs (rules critic, 2026-12-08).
// v10's keeping-entry tag and the pushed-out case: the keeping entry can be a void of a void signed by someone who
// never removed anyone. A removes M (rM); B demotes A unseen (dA: rM voided); owner O demotes B unseen (dB: dA
// voided, rM applies). Every device stores rM, dA, dB in that order, so the newest keeping entry is dB and the row
// is tagged dB. O then pushes dB out of every store with 16 new devices (S3'): dA applies again, rM is voided, M is
// current everywhere; no store holds dB, so every device leaves the row and none renews (up to 187 days).
// With v9's tag (the applied removal, rM) the same push-out leaves a row every device can delete.
// Rules critic, 2026-12-08.
import { world, Relay, device } from './v11-rules-reconcile.mjs';
const BG = ['iA', 'jA', 'gA', 'iB', 'jB', 'gB', 'iM', 'jM'];
const w = world();
w.add('iA', { kind: 'invite', signer: 'O' }); w.add('jA', { kind: 'accept', signer: 'A', invite: 'iA', prev: ['iA'] });
w.add('gA', { kind: 'grant', signer: 'O', target: 'A', prev: ['jA'] }); w.add('iB', { kind: 'invite', signer: 'O', prev: ['gA'] });
w.add('jB', { kind: 'accept', signer: 'B', invite: 'iB', prev: ['iB'] }); w.add('gB', { kind: 'grant', signer: 'O', target: 'B', prev: ['jB'] });
w.add('iM', { kind: 'invite', signer: 'O', prev: ['gB'] }); w.add('jM', { kind: 'accept', signer: 'M', invite: 'iM', prev: ['iM'] });
w.add('rM', { kind: 'remove', signer: 'A', target: 'M', prev: ['jM'] }); w.add('dA', { kind: 'demote', signer: 'B', target: 'A', prev: ['jM'] });
w.add('dB', { kind: 'demote', signer: 'O', target: 'B', prev: ['jM'] });
const res = {};
for (const tagRule of ['v10 keeping entry', 'v9 applied removal']) {
  const relay = new Relay(); const X = device(w, relay, { name: 'X', base: BG }); const Y = device(w, relay, { name: 'Y', base: BG });
  for (const id of ['rM', 'dA', 'dB']) { X.store(id); Y.store(id); }
  if (tagRule === 'v9 applied removal') relay.rows.get('sM').tag = 'rM';
  const tag = relay.rows.get('sM')?.tag; X.cut.delete('dB'); Y.cut.delete('dB');           // O's push-out, on every phone
  const rx = X.reconcile([]), ry = Y.reconcile([]);
  res[tagRule] = { tag, MlostOnX: X.isLost(), MlostOnY: Y.isLost(), Xresult: rx, Yresult: ry, rowPresent: relay.rows.has('sM'), currentMemberRefused: !X.isLost() && relay.rows.has('sM') };
}
console.log(JSON.stringify(res, null, 1));
