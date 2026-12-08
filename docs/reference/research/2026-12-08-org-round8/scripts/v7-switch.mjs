// v7 D5/NB3/R-e: the relay's org rows as the switch for every device of a key, day by day.
// Relay: rows serial -> {kind, until}; cert_revoke sets until = today + 187; at most CAP org rows at once.
// REFRESH=1: a repeated cert_revoke moves `until` to today + 187 (what "withdraws it again" needs);
// REFRESH=0: the existing withdraw_friend_cert path (friend_passes.rs:107-113) answers AlreadyWithdrawn and
// changes nothing. KEEP_SWITCH=1: a `removal` revoke never turns a `switch` row into a `removal` row.
// Devices: before minting, renewing or resending a device asks cert_check; a row found teaches it the switch;
// a device that knows of a switch row withdraws again when under 90 days remain; an app seeing a member join
// again deletes a `removal` row. Bo is a member whose pass Ana's devices give; Bo's pass is accepted at the
// relay while its until >= today and no row holds its serial.
const REFRESH = process.env.REFRESH !== '0', KEEP = process.env.KEEP_SWITCH !== '0', CAP = 4096;
function relay() {
  const rows = new Map();
  return {
    rows,
    purge(d) { for (const [s, r] of rows) if (d > r.until) rows.delete(s); },
    revoke(s, kind, d) {
      const r = rows.get(s);
      if (r) { if (REFRESH) r.until = d + 187; if (kind === 'switch' || !KEEP) r.kind = kind; return 'again'; }
      if (rows.size >= CAP) return 'TooMany';
      rows.set(s, { kind, until: d + 187 }); return 'recorded';
    },
    check(s) { return rows.get(s) || null; },
    restore(s) { rows.delete(s); },
  };
}
function scenario(name, days, events) {
  const R = relay();
  const dev = { phone: { knows: false, last: 180 }, laptop: { knows: false, last: 180 }, tablet: { knows: false, last: 180 } };
  let boUntil = 180, member = true, reopened = null;
  for (let d = 1; d <= days; d++) {
    R.purge(d);
    for (const e of events.filter((x) => x.d === d)) {
      if (e.switchOff) { dev[e.switchOff].knows = true; R.revoke('S', 'switch', d); }
      if (e.removed) { member = false; for (const k of Object.keys(dev)) if (e.removed.includes(k)) R.revoke('S', 'removal', d); }
      if (e.rejoin) { member = true; const r = R.check('S'); if (r && r.kind === 'removal') R.restore('S'); }
    }
    for (const [k, v] of Object.entries(dev)) {
      const open = events.some((x) => x.open === k && d >= x.from && d <= x.to);
      if (!open) continue;
      const r = R.check('S');
      if (r && r.kind === 'switch') v.knows = true;
      if (v.knows) { if (!r || r.until - d < 90) R.revoke('S', 'switch', d); continue; }
      if (member && !r && boUntil - d < 90) { boUntil = d + 180; } // renew and deliver (resend until used)
    }
    const accepted = d <= boUntil && !R.check('S');
    if (accepted && dev.phone.knows && reopened === null) reopened = d;
  }
  console.log(`  ${name}: ${reopened === null ? "Bo stays refused for the whole run" : `Bo's notes ACCEPTED again from day ${reopened}`}`);
}
const all = (k, from, to) => ({ open: k, from, to });
console.log(`REFRESH=${REFRESH ? 1 : 0} KEEP_SWITCH=${KEEP ? 1 : 0}`);
// T1: the v6 trace (must-show): phone switches day 100; laptop closed days 95-130, open otherwise.
scenario('T1 the must-show trace (phone daily; laptop closed 95-130)', 500,
  [{ d: 100, switchOff: 'phone' }, all('phone', 1, 500), all('laptop', 1, 94), all('laptop', 131, 500)]);
// T2: a third device closed days 95-300, the phone open every day: needs the re-withdraw to refresh `until`.
scenario('T2 phone daily, tablet closed 95-300', 500,
  [{ d: 100, switchOff: 'phone' }, all('phone', 1, 500), all('tablet', 1, 94), all('tablet', 301, 500)]);
// T2b: the knowing phone opens every 60 days (inside Q6's "at least every three months"); a tablet that never
// checked opens day 300. Without the refresh the row dies on day 288 although the phone re-withdrew on days 220 and 280.
scenario('T2b phone opens every 60 days, tablet opens 300', 500,
  [{ d: 100, switchOff: 'phone' }, all('phone', 1, 100), ...[160, 220, 280, 340, 400, 460].map((x) => all('phone', x, x)), all('tablet', 1, 94), all('tablet', 300, 500)]);
// T3: switched off day 10; removed day 50 (the laptop, unaware, writes the removal row); rejoins day 80.
scenario('T3 switch day 10, removal day 50, rejoin day 80, laptop unaware', 400,
  [{ d: 10, switchOff: 'phone' }, { d: 50, removed: ['laptop'] }, { d: 80, rejoin: true }, all('phone', 1, 9), all('phone', 200, 400), all('laptop', 60, 400)]);
// T4: no device that knows opens within 187 days: the phone closed 101-400, the laptop opens day 300.
scenario('T4 phone closed 101-400 (stated limit), laptop opens 300', 500,
  [{ d: 100, switchOff: 'phone' }, all('phone', 1, 100), all('phone', 401, 500), all('laptop', 300, 500)]);
