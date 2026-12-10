// v17-door-lines.mjs: rung 0's door lines that v17 changes (design v17, D4, D5, X3, D10; the v16 delivery review,
// findings 1, 4, 5, 9, 12 and 13). Models of the rules, not the shipped code (the door's code is being fixed to these
// lines separately; orgdel16-*.mjs ran the shipped code and are kept as the record of what v16's build did).
// Each part: a positive control, v16's line (or the build that followed it) red, v17's line green.
// Deterministic. Run from the round-eight folder: node scripts/v17-door-lines.mjs
let controls = 0, reds = 0, greens = 0, parts = 0;
const report = (name, control, red, green, detail) => { parts++; if (control) controls++; if (red) reds++; if (green) greens++; console.log(`\n${name}\n${detail}\n  control ${control ? 'holds' : 'FAILS'}; v16 ${red ? 'red' : 'not red'}; v17 ${green ? 'green' : 'NOT green'}`); };

// 1. The forwarder (finding 1). Nel joins; Mo answers Nel directly; the inviter Ana goes offline right after Mo's first
// answer (mid-settle, the D10 test v17 adds). Nel's passes for Mae and Kit go through a forwarder; Nel resends every 7
// days. v16 (as built): the inviter whenever this device holds the inviter's pass (30 days, the invitation's pass);
// v17: the inviter only until a member who holds my pass has answered me; then that member, rotating on each resend
// among those who have.
{
  const sim = (rule, anaOnline) => {
    const answered = ['Mo']; const reached = { Mae: null, Kit: null }; let rot = 0;
    for (let day = 0; day <= 60; day++) {
      if (day % 7 !== 0) continue;                                    // a send and each weekly resend
      let fwd;
      if (rule === 'v16') fwd = day <= 30 ? 'Ana' : answered[0];
      else fwd = answered.length ? answered[rot++ % answered.length] : 'Ana';
      const online = fwd === 'Ana' ? anaOnline : true;
      if (online) for (const k of Object.keys(reached)) if (reached[k] === null) { reached[k] = day; if (!answered.includes(k)) answered.push(k); }
    }
    return reached;
  };
  const c16 = sim('v16', true), c17 = sim('v17', true), r16 = sim('v16', false), r17 = sim('v17', false);
  const fmt = (r) => Object.entries(r).map(([k, v]) => `${k} ${v === null ? 'NEVER in 60 days' : 'day ' + v}`).join(', ');
  report('1. The forwarder: the inviter offline right after the first answer (D4, D10)', c16.Mae === 0 && c17.Mae === 0, r16.Mae === null || r16.Mae > 7, r17.Mae !== null && r17.Mae <= 7,
    `  inviter online (control): v16 ${fmt(c16)}; v17 ${fmt(c17)}\n  inviter offline: v16 ${fmt(r16)} (Ana is the forwarder until her pass runs out on day 30); v17 ${fmt(r17)}`);
}
// 2. Refusals (finding 4). A forwarded note to Mae is refused: reach, rate, door_budget, other (Mae's mailbox
// unwritable for 2 days, or a mute), or size. v16 (as built): only reach, rate and door_budget put the passes back;
// v17: any refusal but its size. Days until Mae holds Nel's pass (retries daily once put back; Nel resends weekly).
{
  const sim = (rule, reason, clearsOn) => {
    const putBack = rule === 'v17' ? reason !== 'size' : ['reach', 'rate', 'door_budget'].includes(reason);
    for (let day = 0; day <= 60; day++) { const tryNow = day === 0 || (putBack && day > 0) || day % 7 === 0; if (tryNow && day >= clearsOn) return day; }
    return null;
  };
  const c16 = sim('v16', 'reach', 2), c17 = sim('v17', 'reach', 2), r16 = sim('v16', 'other', 2), r17 = sim('v17', 'other', 2);
  report('2. Refusals put passes back (D4)', c16 === 2 && c17 === 2, r16 !== 2, r17 === 2,
    `  "reach" for 2 days (control): v16 day ${c16}, v17 day ${c17}\n  "other" (mailbox unwritable) for 2 days: v16 ${r16 === null ? 'never' : 'day ' + r16} (dropped; waits for Nel's weekly resend); v17 day ${r17}`);
}
// 3. One streaming device and the relay's count (finding 5). The relay's door budget is 256 MiB a day per key; D4's
// reserve stops histories at 192 so own changes keep 64. A typical join is 138 MiB (v17-join-costs).
// v16 (as built): every device of the inviter that folds the acceptance streams it, each reckoning its own count in
// memory (the website's never saved). v17: the device that signed the invitation streams it (another only if that
// device signed nothing for a day), and the reserve is reckoned from the key's spent bytes the relay states.
{
  const BUDGET = 256, RESERVE_AT = 192, JOIN = 138;
  const sim = (rule, devices, joins, reloadBetween) => {
    let relaySpent = 0; const local = devices.map(() => 0); let complete = 0, refusedOwn = false, wasted = 0;
    for (let j = 0; j < joins; j++) {
      const streamers = rule === 'v17' ? [0] : devices.map((_, i) => i);
      if (reloadBetween && j > 0) local.fill(0);
      let delivered = 0;
      for (const d of streamers) {
        const seen = rule === 'v17' ? relaySpent : local[d];
        const may = Math.max(0, Math.min(JOIN, RESERVE_AT - seen, BUDGET - relaySpent));
        relaySpent += may; local[d] += may; if (d !== streamers[0]) wasted += may; delivered = Math.max(delivered, may);
      }
      if (delivered >= JOIN) complete++;
    }
    if (relaySpent + 1 > BUDGET) refusedOwn = true;
    return { complete, relaySpent, refusedOwn, wasted };
  };
  const c16 = sim('v16', ['laptop'], 1, false), c17 = sim('v17', ['laptop'], 1, false);
  const a16 = sim('v16', ['laptop', 'phone'], 1, false), a17 = sim('v17', ['laptop', 'phone'], 1, false);
  const b16 = sim('v16', ['tab'], 2, true), b17 = sim('v17', ['tab'], 2, true);
  const f = (r) => `joins completed ${r.complete}, key's bytes today ${r.relaySpent} MiB${r.wasted ? `, ${r.wasted} MiB sent twice` : ''}, own changes ${r.refusedOwn ? 'REFUSED (budget gone)' : 'still go'}`;
  report('3. One streaming device; the reserve from the relay\'s count (X3, D4)', c16.complete === 1 && c17.complete === 1, a16.wasted > 0 || b16.refusedOwn, a17.wasted === 0 && !a17.refusedOwn && !b17.refusedOwn,
    `  one device, one join (control): v16 ${f(c16)}; v17 ${f(c17)}\n  two devices online at the acceptance: v16 ${f(a16)}; v17 ${f(a17)}\n  the website reloaded between two joins in a day: v16 ${f(b16)}; v17 ${f(b17)} (the second join waits for tomorrow)`);
}
// 4. The "all" switch (finding 9). v16: "all" off is a switch on this device only; the relay matches withdrawals by
// pass serial, so members' passes stay valid and their notes arrive, count against their budgets, and are dropped by the
// gate. v17: turning "all" off also writes each member's switch row (withdrawals the relay enforces), marked as from
// "all", and turning "all" back on deletes those rows, keeping a member who was off by name.
{
  const sim = (rule) => {
    const members = ['Mo', 'Mae', 'Kit']; const byName = new Set(['Kit']); const rows = new Map([['Kit', 'name']]);
    let allOff = true; if (rule === 'v17') for (const m of members) if (!rows.has(m)) rows.set(m, 'all');
    const relayRefuses = members.filter((m) => rows.has(m));
    allOff = false; if (rule === 'v17') for (const [m, why] of [...rows]) if (why === 'all') rows.delete(m);
    const afterOn = members.filter((m) => rows.has(m) || (allOff && byName.has(m)));
    return { relayRefuses, afterOn };
  };
  const r16 = sim('v16'), r17 = sim('v17');
  report('4. The "all" switch writes rows the relay can enforce (D5)', r17.afterOn.join() === 'Kit' && r16.afterOn.join() === 'Kit', r16.relayRefuses.length < 3, r17.relayRefuses.length === 3,
    `  "all" off: the relay refuses notes from v16 ${r16.relayRefuses.join(', ') || 'only'} (by-name rows only), v17 ${r17.relayRefuses.join(', ')}\n  "all" back on (control: Kit, off by name, stays off): v16 off ${r16.afterOn.join(', ')}; v17 off ${r17.afterOn.join(', ')}`);
}
// 5. The day boundary (finding 12). A pass is good through its `until` day; the relay accepts until == today.
// v16 (as built): a reach refusal on the pass's last day reads as "ran out" (until <= today); v17: until < today.
{
  const ranOut = (rule, until, today) => (rule === 'v17' ? until < today : until <= today);
  const c = !ranOut('v16', 10, 9) && !ranOut('v17', 10, 9), r = ranOut('v16', 10, 10), g = !ranOut('v17', 10, 10) && ranOut('v17', 10, 11);
  report('5. The day boundary (D2, D4)', c, r, g, `  until day 10, today 9 (control): neither ran out; today 10: v16 ${r ? 'ran out (the note goes the ordinary way)' : 'good'}, v17 ${!ranOut('v17', 10, 10) ? 'good' : 'ran out'}; today 11: v17 ran out`);
}
// 6. D5's lapse rule in the other direction (finding 13). A device away 90 days or more sees a switch row that its
// person turned on again from another device after re-withdrawing; it cannot tell a deliberate turn-on from a lapse
// and writes the row again (the safe direction: the member stays switched off until the person turns them on again).
// v16's D5 did not say so; v17 says it. A statement, no rule change: the model prints what happens.
{
  const away = 95, rowWrittenAgain = away >= 90;
  report('6. D5 states the safe direction of the lapse rule', true, true, rowWrittenAgain,
    `  a device away ${away} days: it writes the row again (${rowWrittenAgain ? 'yes' : 'no'}); the person sees "switched off from your other device" and turns the member on again; v16's D5 was silent (red as a missing line)`);
}
console.log(`\nSummary: controls hold in ${controls} of ${parts}; v16 red in ${reds} of ${parts}; v17 green in ${greens} of ${parts}.`);
