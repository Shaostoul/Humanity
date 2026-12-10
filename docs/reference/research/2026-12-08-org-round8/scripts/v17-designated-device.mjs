// v17-designated-device.mjs: do a leader's devices agree on which one starts no-book volumes? (design v17, P1 rule 13's
// designated device, LV13; the v16 rules review, finding 6, and its note that v16-designated-device.mjs handed every
// move record to every device, where v16 sends it once, by a self-copy that expires after 7 days and is never resent.)
// v16: a move record ("this device starts volumes now", counter one above the highest it holds) is sent once to the
//   person's other devices by a self-copy kept 7 days; a device offline all 7 days never gets it; a restored install
//   holds no record and signs counter 1. Each device takes the record with the highest counter it holds (ties by the
//   smaller device id) and believes itself designated if that record names it.
// v17: the move record is an organisation entry (`start_volumes {dev, counter}`), stored and relayed like every entry
//   (members hold it, Sigma lists each leader's designated device and counter), so a device that comes online gets
//   every record signed before it, within a day; a restored install fetches the log or joins from the newest turn
//   before it asks the person "start new volumes on this device?", and yes signs a counter above the highest it then holds.
// A day-by-day model of one leader with three devices (laptop online most days, phone every day, tablet rarely), moves
// on random days by a random online device to itself, and in some runs a restore that replaces the laptop. Each day,
// the devices online that believe themselves designated are counted: two or more means two volumes could start.
// Parts: (1) control, every device online every day, no restore; (2) the schedules above, no restore; (3) with a
// restore on a random day; 500 runs of 60 days each, the same random schedules for both rules.
// Deterministic. Run from the round-eight folder: node scripts/v17-designated-device.mjs
function splitmix32(seed) { let s = seed >>> 0; return () => { s = (s + 0x9e3779b9) >>> 0; let z = s; z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0; z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0; return ((z ^ (z >>> 16)) >>> 0) / 4294967296; }; }
const DAYS = 60;
function schedule(seed, mode) {
  const rnd = splitmix32(seed); const p = mode === 'control' ? { laptop: 1, phone: 1, tablet: 1, restored: 1 } : { laptop: 0.7, phone: 1, tablet: 0.08, restored: 0.9 };
  const on = {}; for (const d of Object.keys(p)) on[d] = Array.from({ length: DAYS }, () => rnd() < p[d]);
  const moves = []; for (let day = 0; day < DAYS; day++) if (rnd() < 0.12) moves.push(day);
  const restoreDay = mode === 'restore' ? 10 + Math.floor(rnd() * 40) : null;
  const pick = Array.from({ length: DAYS }, () => rnd());
  return { on, moves, restoreDay, pick };
}
function run(rule, sc) {
  const alive = (d, day) => (d === 'laptop' ? sc.restoreDay === null || day < sc.restoreDay : d === 'restored' ? sc.restoreDay !== null && day >= sc.restoreDay : true);
  const devs = ['laptop', 'phone', 'tablet', 'restored'];
  const held = Object.fromEntries(devs.map((d) => [d, []]));
  const all = [];                                            // every record signed: { dev, counter, day }
  const best = (recs) => recs.reduce((b, r) => (!b || r.counter > b.counter || (r.counter === b.counter && r.dev < b.dev) ? r : b), null);
  const sign = (d, day) => { const top = best(held[d]); const r = { dev: d, counter: (top ? top.counter : 0) + 1, day }; held[d].push(r); all.push(r); };
  sign('laptop', -1); held.phone.push(all[0]); held.tablet.push(all[0]);   // the founding device, known to all three
  let badDays = 0;
  for (let day = 0; day < DAYS; day++) {
    const online = devs.filter((d) => alive(d, day) && sc.on[d][day]);
    if (sc.restoreDay === day && online.includes('restored')) {
      if (rule === 'v17') for (const r of all) if (!held.restored.includes(r)) held.restored.push(r); // fetched first
      sign('restored', day);                                               // yes: start volumes on this device
    }
    if (sc.moves.includes(day) && online.length) { const d = online[Math.floor(sc.pick[day] * online.length)]; sign(d, day); }
    // delivery (the day's own records included: a device online the same day learns of a move within minutes)
    for (const d of online) for (const r of all) if (!held[d].includes(r)) {
      if (rule === 'v17') held[d].push(r);                                 // an organisation entry: stored and relayed
      else if (day - r.day <= 7 && r.dev !== d) held[d].push(r);           // v16: a self-copy kept 7 days, sent once
    }
    const believers = online.filter((d) => { const b = best(held[d]); return b && b.dev === d; });
    if (believers.length >= 2) badDays++;
  }
  return badDays;
}
let reds = 0, greens = 0, control = false;
for (const [mode, label] of [['control', '(1) Positive control: every device online every day, no restore'], ['plain', '(2) Laptop online 70% of days, phone every day, tablet 8%; moves on 12% of days; no restore'], ['restore', '(3) The same, and the laptop replaced by a restored install on a random day']]) {
  const res = { v16: { runs: 0, days: 0 }, v17: { runs: 0, days: 0 } };
  for (let s = 1; s <= 500; s++) { const sc = schedule(s * 2654435761, mode); for (const rule of ['v16', 'v17']) { const b = run(rule, sc); if (b) { res[rule].runs++; res[rule].days += b; } } }
  console.log(`\n${label} (500 runs of ${DAYS} days)`);
  for (const rule of ['v16', 'v17']) console.log(`  ${rule}: two or more devices believe themselves designated on some day in ${res[rule].runs} runs (${res[rule].days} device-days in all)`);
  if (mode === 'control') control = res.v16.runs === 0 && res.v17.runs === 0;
  else { if (res.v16.runs > 0) reds++; if (res.v17.runs === 0) greens++; }
}
console.log(`\nSummary: the control agrees under both (${control ? 'yes' : 'NO'}); v16 lets two devices of one person each start a volume in ${reds} of 2 parts; v17 in none (${greens} of 2 green).`);
