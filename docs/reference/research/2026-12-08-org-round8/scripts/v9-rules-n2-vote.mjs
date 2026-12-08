// v9 section 7 choice 2 (N2) says the harm is bandwidth: "D3 drops the notes unread". On the device that has not
// heard of the second removal, M is current, so D3 and 5.7 take M's notes in full. Rules critic, 2026-12-08.
// No book. A removes M (rM1); O, not having seen it, demotes A (dA: rM1 voided) and removes M himself (rM2).
// P's phone Z stores all three (M lost) and wrote the row tagged rM1 when it stored rM1. P's laptop W holds rM1
// and dA, not yet rM2: M current there, it holds the tagged loss, so Reconciling deletes the row and renews (N2).
// M, from a copy without any removal, votes on q (dated before closes_at) and sends it to P through the door.
// P closes q on W. Compare with the row kept (no N2): M's note is refused at the relay; the other members drop
// M's notes (M is lost in their state), so nothing else carries vM to W.
import { world } from './v9-rules-reconcile.mjs';
function run(n2happens) {
  const w = world();
  w.add('iA', { kind: 'invite', signer: 'O' }); w.add('jA', { kind: 'accept', signer: 'A', invite: 'iA', prev: ['iA'] });
  w.add('gA', { kind: 'grant', signer: 'O', target: 'A', prev: ['jA'] }); w.add('iM', { kind: 'invite', signer: 'O', prev: ['gA'] });
  w.add('jM', { kind: 'accept', signer: 'M', invite: 'iM', prev: ['iM'] }); w.add('q', { kind: 'question', signer: 'O', prev: ['jM'] });
  w.add('rM1', { kind: 'remove', signer: 'A', target: 'M', prev: ['q'] }); w.add('dA', { kind: 'demote', signer: 'O', target: 'A', prev: ['q'] });
  w.add('rM2', { kind: 'remove', signer: 'O', target: 'M', prev: ['dA'] }); w.add('vM', { kind: 'vote', signer: 'M', prev: ['q'] });
  const base = ['iA', 'jA', 'gA', 'iM', 'jM', 'q'];
  const W = new Set([...base, 'rM1', 'dA']); const Z = new Set([...base, 'rM1', 'dA', 'rM2']);
  let row = { tag: 'rM1' };
  if (n2happens && w.member('M', W) && W.has(row.tag)) row = null;          // W's Reconciling deletes the row
  const doorOpen = !row;
  // M's note carrying vM: through the door only if open; W's gate takes it iff M is current on W.
  const reachesW = doorOpen; const WtakesIt = reachesW && w.member('M', W); if (WtakesIt) W.add('vM');
  const ZtakesIt = doorOpen && w.member('M', Z);
  // N3: the voter is a member in standing(vote) = the vote's own past; the close on W names the votes it holds.
  const standingOK = w.member('M', new Set([...w.past('vM'), 'vM']));
  const counted = W.has('vM') && standingOK;
  return { rowPresent: !!row, MlostOnZ: !w.member('M', Z), MlostOnW: !w.member('M', W), MlostInTruth: !w.member('M', new Set([...Z, 'rM2'])),
    ZdropsUnread: doorOpen && !ZtakesIt, WstoresAndFoldsRemovedMembersNote: WtakesIt, removedMembersVoteCountedByPsClose: counted };
}
console.log(JSON.stringify({ control_rowKept: run(false), N2_asV9States: run(true) }, null, 1));
