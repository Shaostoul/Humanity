// Hour-level check of v11's "mark on drop, write at the next read" against v10's write on drop, for a note that
// reaches the device that knows LIVE, during a session, after that session's read on connecting (the day model
// cannot show it: it hands every note over at the mailbox step, before the read). Rules critic, 2026-12-08.
// The device that has not heard deletes the row at hour 0 (day 0, 08:30). The removed member M sends a change at
// 08:40 and then every 6 hours. The device that knows opens for one hour at 08:00 every `gap` days (connect:
// mailbox, then read), or holds one connection with its daily read at 07:00. No batch falls due.
const run = (gap, heldConn, rule) => {
  const del = 8.5, sends = []; for (let t = 8 + 40 / 60; t < 24 * 30; t += 6) sends.push(t);
  const online = (t) => heldConn ? true : (Math.floor(t / 24) % gap === 0 && (t % 24) >= 8 && (t % 24) < 9);
  const reads = (t) => heldConn ? (t % 24 === 7) : (Math.floor(t / 24) % gap === 0 && t % 24 === 8);   // whole hours
  let marked = false, written = null, waiting = [];
  for (let m = Math.round(del * 60); m < 24 * 60 * 30 && written === null; m++) { const t = m / 60;
    for (const s of sends) if (Math.abs(s - t) < 1e-9) waiting.push(s);
    const connectRead = Number.isInteger(t) && reads(t);
    if (online(t) && waiting.length) { waiting = []; if (rule === 'v10') { written = t; break; } marked = true; }   // drop (mailbox or live)
    if (connectRead && marked) { written = t; break; } }
  return written === null ? 'never' : `${(written - del).toFixed(1)} h`;
};
for (const gap of [1, 3, 7]) console.log(`device that knows opens 1 h every ${gap} day(s): door reopened for v10 ${run(gap, false, 'v10').padStart(7)}, v11 ${run(gap, false, 'v11').padStart(7)}`);
console.log(`device that knows holds one connection, daily read 07:00:   door reopened for v10 ${run(1, true, 'v10').padStart(7)}, v11 ${run(1, true, 'v11').padStart(7)}`);
