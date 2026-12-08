// v8 D4/D5 removal rows across the devices of ONE key (Pia: phone, laptop), day by day.
// Relay: one row per serial S (P's pass to M) {kind, until}; repeated revoke moves until (S2); a switch is
// never replaced by a removal (S3); P's pass to M is accepted while d <= passUntil and no row holds S.
// Truth: M's membership events. Each device stores an event on the day its schedule delivers it.
// Policies for removal rows (what a device does when it reads cert_list or stores an event):
//   EVENT   : write on storing a loss, delete on storing a restoration; never reconcile
//   LITERAL : on each read, make the row match this device's state ("exactly while lost in this phone's state")
//   GUARD   : LITERAL, but delete a removal row only if this device holds a loss of M (repair)
//   TAG     : LITERAL, the row names (opaquely) the loss it records; delete only holding that loss and a later restoration
// LITERAL and GUARD also act at once on a change of M's membership in the device's own state.
// READS: 'v8' = read only before minting, renewing or resending M's pass (D5's words); 'open' = every open.
// REACHED: 'v8' = a device writes a removal row only for a pass IT gave that reached M; 'any' = repair.
function run({ name, policy, reads, reached = 'any', events, devices, days = 400 }) {
  const rows = new Map();
  let passUntil = events.passUntil0, wrong = [], minted = new Set(events.mintedBy || ['phone', 'laptop']);
  const revoke = (kind, d, tag) => { const r = rows.get('S'); if (r) { r.until = d + 187; if (kind === 'switch') r.kind = 'switch'; if (tag) r.tag = tag; } else rows.set('S', { kind, until: d + 187, tag }); };
  const st = {}; for (const k of Object.keys(devices)) st[k] = { held: new Set() };
  const stateIn = (held) => { let m = "none"; for (const e of events.list) if (held.has(e.id)) { if (e.loss) m = "lost"; if (e.restore) m = "current"; } return m; };
  const lostIn = (held) => stateIn(held) === "lost";
  const truthS = (d) => { let m = "none"; for (const e of events.list) if (e.d <= d) { if (e.loss) m = "lost"; if (e.restore) m = "current"; } return m; };
  const truth = (d) => truthS(d) === "lost";
  for (let d = 1; d <= days; d++) {
    for (const [s, r] of rows) if (d > r.until) rows.delete(s);
    for (const e of events.list) if (e.d === d && e.switchOff) revoke('switch', d);
    for (const e of events.list) if (e.d === d && e.switchOn) { const r = rows.get('S'); if (r && r.kind === 'switch') rows.delete('S'); }
    for (const [k, dev] of Object.entries(devices)) {
      if (!dev.open(d)) continue;
      const s = st[k], before = lostIn(s.held);
      for (const e of events.list) if (!s.held.has(e.id) && dev.gets(e, d)) s.held.add(e.id);
      const lost = lostIn(s.held), mayWrite = reached === 'any' || minted.has(k);
      const holdsLoss = events.list.some((e) => e.loss && s.held.has(e.id));
      if (policy === 'EVENT') {
        if (!before && lost && mayWrite) revoke('removal', d);
        if (before && !lost) { const r = rows.get('S'); if (r && r.kind === 'removal') rows.delete('S'); }
      }
      const needsPassWork = stateIn(s.held) === "current" && passUntil - d < 90; // renewing (D4); a removed key gets none
      const reads_ = reads === "open" || needsPassWork || (policy !== "EVENT" && before !== lost);
      if (reads_ && policy !== 'EVENT') {
        const r = rows.get('S');
        if (lost && !r && mayWrite) revoke('removal', d, [...events.list].reverse().find((e) => e.loss && s.held.has(e.id)).id);
        if (stateIn(s.held) === "current" && r && r.kind === 'removal' && (policy === 'LITERAL' || (policy === 'GUARD' && holdsLoss) || (policy === 'TAG' && s.held.has(r.tag)))) rows.delete('S');
      }
      if (needsPassWork && !rows.get('S')) { passUntil = d + 180; minted.add(k); }
    }
    const accepted = d <= passUntil && !rows.get('S'), t = truth(d), off = events.offFrom && d >= events.offFrom && (!events.onFrom || d < events.onFrom);
    if ((t || off) && accepted) wrong.push(`${d}:open`); else if (truthS(d) === "current" && !off && rows.get("S")) wrong.push(`${d}:shut`);
  }
  const span = (tag) => { const ds = wrong.filter((w) => w.endsWith(tag)).map((w) => +w.split(':')[0]); return ds.length ? `${ds.length} days (${ds[0]}..${ds[ds.length - 1]})` : 'none'; };
  console.log(`  ${name.padEnd(58)} ${policy.padEnd(7)} reads=${reads.padEnd(4)} reached=${reached.padEnd(3)} removed M accepted: ${span('open')}; current M refused: ${span('shut')}`);
}
const daily = (from, to) => (d) => d >= from && d <= to;
const either = (...fs) => (d) => fs.some((f) => f(d));
const onDay = (x) => (d) => d === x;
const getsAll = (e, d) => d >= e.d;
console.log('W1: phone stores the removal day 100; a laptop last open day 94 opens on day 185 only (a renewal due), before its catch-up brings the removal');
for (const [policy, reads] of [['LITERAL', 'v8'], ['LITERAL', 'open'], ['GUARD', 'v8'], ['GUARD', 'open'], ['EVENT', 'v8']]) run({ name: 'W1 behind device on day 185', policy, reads,
  events: { passUntil0: 180, list: [{ id: 'J0', d: 0, restore: true }, { id: 'L', d: 100, loss: true }] },
  devices: { phone: { open: daily(1, 400), gets: getsAll }, laptop: { open: either(daily(1, 94), onDay(185)), gets: (e, d) => e.id !== 'L' && d >= e.d } } });
console.log('W2: laptop stores the removal day 100 and its voiding day 110; the phone opens day 131 only and stores the removal, not yet the voiding');
for (const [policy, reads] of [['EVENT', 'v8'], ['LITERAL', 'v8'], ['LITERAL', 'open'], ['GUARD', 'open']]) run({ name: 'W2 late learner on day 131', policy, reads,
  events: { passUntil0: 180, list: [{ id: 'J0', d: 0, restore: true }, { id: 'L', d: 100, loss: true }, { id: 'V', d: 110, restore: true }] },
  devices: { laptop: { open: daily(1, 400), gets: getsAll }, phone: { open: either(daily(1, 94), onDay(131)), gets: (e, d) => e.id === 'L' ? d >= 100 : d < 95 && d >= e.d } } });
console.log('F1: M joins day 50 while the phone is closed (45-59); the laptop (open 46-51) gives M the pass; M removed day 55; laptop closed until day 250');
for (const reached of ['v8', 'any']) run({ name: 'F1 pass given by the other device', policy: 'GUARD', reads: 'open', reached,
  events: { passUntil0: 0, mintedBy: [], list: [{ id: 'J', d: 50, restore: true }, { id: 'L', d: 55, loss: true }] },
  devices: { phone: { open: either(daily(1, 44), daily(60, 400)), gets: getsAll }, laptop: { open: either(daily(46, 51), daily(250, 400)), gets: getsAll } } });
console.log('S3 restore: M removed day 50; whole organisation switched off day 60 (the row becomes a switch), back on day 70');
for (const [policy, reads] of [['EVENT', 'v8'], ['GUARD', 'v8'], ['GUARD', 'open']]) run({ name: 'S3 switch over a removal, then turned back on', policy, reads,
  events: { passUntil0: 170, list: [{ id: 'J0', d: 0, restore: true }, { id: 'L', d: 50, loss: true }, { id: 'X', d: 60, switchOff: true }, { id: 'Y', d: 70, switchOn: true }], offFrom: 60, onFrom: 70 },
  devices: { phone: { open: daily(1, 400), gets: getsAll } } });
console.log('R2: removed (L1, day 100), the removal voided (V1, day 110), removed again (L2, day 150); the laptop, last open day 140, opens day 200 only, without L2');
for (const [policy, reads] of [['GUARD', 'v8'], ['GUARD', 'open'], ['TAG', 'v8']]) run({ name: 'R2 second removal, laptop behind on it', policy, reads,
  events: { passUntil0: 180, list: [{ id: 'J0', d: 0, restore: true }, { id: 'L1', d: 100, loss: true }, { id: 'V1', d: 110, restore: true }, { id: 'L2', d: 150, loss: true }] },
  devices: { phone: { open: daily(1, 400), gets: getsAll }, laptop: { open: either(daily(1, 140), onDay(200)), gets: (e, d) => e.id !== 'L2' && d >= e.d } } });
