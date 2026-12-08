// v8 D5 places: removal rows arrive at r a day; a new row pushes out the oldest removal row at 4,096.
// A removed member's pass, last renewed when under 90 days remained, has until in [h+90, h+180] (h = the day
// the row is written; renewal stops then). An evicted row whose pass is still live reopens that door.
let seed = 7; const rnd = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
for (const r of [10, 22, 23, 30, 50, 100, 400]) {
  const q = []; let ev = 0, live = 0, maxLeft = 0, sumLeft = 0;
  for (let d = 0; d < 720; d++) {
    while (q.length && q[0].rowUntil < d) q.shift();
    for (let i = 0; i < r; i++) {
      if (q.length >= 4096) { const o = q.shift(); ev++; const left = o.passUntil - d; if (left >= 0) { live++; sumLeft += left; maxLeft = Math.max(maxLeft, left); } }
      q.push({ rowUntil: d + 187, passUntil: d + 90 + Math.floor(rnd() * 91) });
    }
  }
  console.log(`  ${String(r).padStart(3)} removal rows a day: ${ev} evicted, ${live} with a live pass${live ? ` (door reopened ${Math.round(sumLeft / live)} days on average, ${maxLeft} at most)` : ''}`);
}
