// v3-CS: P1 rule 8 (b) "once this phone has held, for CARRY_WAIT (1 hour by its clock) ... an unconfirmed close
// whose electorate includes this member, who is not its closer ... it signs one carry". 64 members, every app
// open (desktops, the organiser's village). The close fans out at the relay's pace (dm_rate.rs: burst 8, then
// 1 a second; a random order, X3's rotation); each phone's hour starts when IT receives the close; a phone
// that has received any carry before its hour is up has a confirmed close and signs nothing. Each carry fans
// out the same way. CHECK = how often an app evaluates rule 8 (0 = continuously). Seeds 1..200.
const N = 64, WAIT = 3600;
function rng(seed) { let s = seed >>> 0; return () => { s = (s * 1664525 + 1013904223) >>> 0; return s / 2 ** 32; }; }
function sendTimes(t0, rand) { // arrival time of a fan-out to the 63 others, in a random order
  const order = [...Array(N).keys()]; for (let i = N - 1; i > 0; i--) { const j = Math.floor(rand() * (i + 1)); [order[i], order[j]] = [order[j], order[i]]; }
  const at = new Map(); let k = 0; for (const p of order) { at.set(p, t0 + (k < 8 ? 0 : k - 7) + rand() * 0.3); k++; } return at;
}
function run(seed, CHECK) {
  const rand = rng(seed);
  const closer = 0; const got = sendTimes(0, rand); got.delete(closer);
  const firstCarry = new Map(); // phone -> time it first received a carry
  const events = []; // [time, phone] fire candidates
  for (const [p, t] of got) { let f = t + WAIT; if (CHECK) f = Math.ceil(f / CHECK) * CHECK + rand() * 0.01; events.push([f, p]); }
  events.sort((a, b) => a[0] - b[0]);
  let carriers = 0; const fired = [];
  for (const [t, p] of events) {
    if ((firstCarry.get(p) ?? Infinity) <= t) continue;
    carriers++; fired.push(t);
    const at = sendTimes(t, rand); at.delete(p);
    for (const [q, tq] of at) if (tq < (firstCarry.get(q) ?? Infinity)) firstCarry.set(q, tq);
  }
  return carriers;
}
for (const CHECK of [0, 10, 60]) {
  const r = []; for (let s = 1; s <= 200; s++) r.push(run(s, CHECK));
  r.sort((a, b) => a - b);
  const mean = r.reduce((a, b) => a + b, 0) / r.length;
  console.log(`rule 8 checked ${CHECK ? 'every ' + CHECK + ' s' : 'continuously'}: carries for ONE close: min ${r[0]}, median ${r[100]}, max ${r[199]}, mean ${mean.toFixed(1)} (design: "one entry per page or close")`);
  console.log(`   each costs a life entry and ${N} notes: about ${(mean * N).toFixed(0)} DMs through the relay, ${mean.toFixed(0)} of the 10,000 entries per close`);
}
