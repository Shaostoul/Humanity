// v9 D5 Reconciling: "once per connection, after fetching its mailbox, and again before each batch of mints,
// renewals, resends, removal rows or deletions". Q6/section 9 say a stale row "stays until a device that holds the
// undoing connects". A desktop that is ALREADY connected (D5 itself names "a weeks-long desktop connection") and
// has no batch due does not read again. Rules critic, 2026-12-08. Day-level model of one member M of issuer P.
// X: P's desktop, connected all the time. Y: P's phone. rM (A removes M) day 10; dA (voids rM) day 12.
// Y, closed days 1-19, opens day 20 for a moment: its mailbox still holds a late copy of rM (sent day 15 by a slow
// sender) but dA (sent day 12) has expired (org mail 7 days), so Y stores rM only, finds no row (X deleted it on
// day 12), writes one, and closes before its catch-up brings dA. Y stays closed.
function run({ dailyRead, otherBatchEvery = 0 }) {
  let row = null; let until = 0; let used = false; let refused = 0; let firstRefused = null, lastRefused = null;
  const xRead = (day) => { if (row && row.tag === 'rM') { row = null; } };   // X holds rM and dA: M current, holds the tag: delete
  for (let day = 1; day <= 400; day++) {
    // X's events
    if (day === 10) { row = { tag: 'rM', until: day + 187 }; }                 // X stores rM: writes
    if (day === 12) { xRead(day); until = day + 180; used = false; }          // X stores dA: reconcile, delete, renew
    // Y's one moment
    if (day === 20 && !row) row = { tag: 'rM', until: day + 187 };            // Y stores rM only: writes, closes
    // relay drops a row at its org_until
    if (row && day > row.until) row = null;
    // X's reads: per connection (none: always connected), per batch, and optionally daily
    const renewDue = until - day < 90; const resendDue = !used && (day - 12) % 7 === 0 && day > 12; const otherBatch = otherBatchEvery && day % otherBatchEvery === 0;
    if (dailyRead || renewDue || resendDue || otherBatch) { xRead(day); if (renewDue && !row) { until = day + 180; used = false; } }
    // M sends a note each day; it gets through if the pass is live and no row
    const open = until >= day && !row; if (open && !used) used = true;
    if (!open && day >= 13 && day < 300) { refused++; firstRefused ??= day; lastRefused = day; }
  }
  return { currentMemberRefusedDays: refused, firstRefused, lastRefused };
}
console.log(JSON.stringify({
  v9_asWritten_quietOrg: run({ dailyRead: false }),
  v9_asWritten_otherBatchesWeekly: run({ dailyRead: false, otherBatchEvery: 7 }),
  withDailyRead: run({ dailyRead: true }),
}, null, 1));
