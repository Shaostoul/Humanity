// v16-designated-device.mjs: which device of a person starts new volumes without a book? (design v16, P1 rule 13's
// designated device; the v15 rules review, finding 7)
//
// v15 (red): rule 13 names "the owner's designated device ("Start new volumes on this device", the founder's first
//   device until moved)" and organisers' devices, with no default for an owner after a handover or for an organiser,
//   and no rule for how a move reaches the person's other devices.
// v16: until moved, the device that signed the person's founding (the founder), joining (a member or organiser) or
//   acceptance of the ownership (a new owner) is their designated device. A move is a small record the person's
//   device signs with its identity { org, dev, counter } and sends to the person's other devices by self-copy (T9);
//   each device keeps the record with the highest counter, ties by the smaller dev, so the person's devices agree once
//   each has the same records, whatever order they came in. A restored install (a new install secret, P1 rule 11) is
//   not any record's dev: it asks its person whether to start new volumes on it. The Members page on the person's
//   other devices says when the designated device has signed nothing in the group for 30 days, and offers to move.
// Parts: (1) the positive control: the founder's first device at founding (both rules name it); (2) a handover to
// Ben, no organisers; (3) an organiser; (4) two moves made on two devices near the same time, the records reaching
// three devices in every order: does each device agree on one designated device? (v15 has no rule: modelled as "the
// last move a device heard", the only reading its words allow); (5) a restored install.
// Deterministic. Run from the round-eight folder: node scripts/v16-designated-device.mjs
const perms = (a) => (a.length <= 1 ? [a] : a.flatMap((x, i) => perms([...a.slice(0, i), ...a.slice(i + 1)]).map((p) => [x, ...p])));
function designated(rule, person, records) {
  if (records.length) {
    if (rule === 'v15') return records[records.length - 1].dev; // the last it heard
    return records.slice().sort((a, b) => b.counter - a.counter || (a.dev < b.dev ? -1 : 1))[0].dev;
  }
  if (person.founded) return person.founded; // both: the founder's first device
  if (rule === 'v15') return null; // no default for anyone else
  return person.acceptedOwnership || person.joinedOn || null;
}
let reds = 0, greens = 0, controls = 0;
const Ana = { founded: 'ana-laptop' }, Ben = { joinedOn: 'ben-phone', acceptedOwnership: 'ben-tablet' }, Cara = { joinedOn: 'cara-phone', organiser: true };
console.log('(1) Positive control: Ana founds the group on her laptop');
for (const rule of ['v15', 'v16']) console.log(`  ${rule}: designated device ${designated(rule, Ana, [])}`);
if (designated('v15', Ana, []) === 'ana-laptop' && designated('v16', Ana, []) === 'ana-laptop') controls++;
console.log('\n(2) Ana hands the group to Ben, who joined on his phone and accepted the ownership on his tablet; no organisers');
for (const rule of ['v15', 'v16']) { const d = designated(rule, Ben, []); console.log(`  ${rule}: designated device ${d ?? 'NONE: by the letter no device turns, and a group with no organisers stops at the ceiling'}`); if (rule === 'v15' && !d) reds++; if (rule === 'v16' && d === 'ben-tablet') greens++; }
console.log('\n(3) Cara is made an organiser (she joined on her phone)');
for (const rule of ['v15', 'v16']) { const d = designated(rule, Cara, []); console.log(`  ${rule}: designated device ${d ?? 'NONE (undefined: "organisers\' devices" names no one device, so every device of hers may turn at her rung)'}`); if (rule === 'v15' && !d) reds++; if (rule === 'v16' && d === 'cara-phone') greens++; }
console.log('\n(4) Ben moves the role to his laptop from his phone (counter 1) and, before that self-copy arrives, to his desktop from his tablet (counter 1); later from his laptop to his laptop again (counter 2) in a second run');
for (const [label, recs] of [['two moves, same counter', [{ dev: 'ben-laptop', counter: 1 }, { dev: 'ben-desktop', counter: 1 }]], ['three moves', [{ dev: 'ben-laptop', counter: 1 }, { dev: 'ben-desktop', counter: 1 }, { dev: 'ben-laptop', counter: 2 }]]]) {
  for (const rule of ['v15', 'v16']) {
    let splits = 0, total = 0;
    const orders = perms(recs);
    // three devices, each hearing the records in its own order: every combination of orders
    for (const a of orders) for (const b of orders) for (const c of orders) { total++; const ds = new Set([a, b, c].map((o) => designated(rule, Ben, o))); if (ds.size > 1) splits++; }
    console.log(`  ${label}, ${rule}: the three devices disagree on the designated device (so two of them may each turn) in ${splits} of ${total} delivery orders`);
    if (rule === 'v15' && splits > 0) reds++; if (rule === 'v16' && splits === 0) greens++;
  }
}
console.log('\n(5) Ana restores her identity on a new laptop (a new install secret): no record names it, and her old laptop is gone');
for (const rule of ['v15', 'v16']) console.log(`  ${rule}: ${rule === 'v15' ? 'undefined (the "first device" no longer exists; the group stops if she is the only one who could turn)' : 'the app asks her whether to start new volumes on this device; yes signs a move record (counter above any it holds)'}`);
console.log(`\nSummary: the founding control names the same device under both (${controls} of 1); v15 leaves a device undefined or lets a person's devices disagree in ${reds} of 4 checks; v16 names one device, the same on every device of the person, in ${greens} of 4.`);
