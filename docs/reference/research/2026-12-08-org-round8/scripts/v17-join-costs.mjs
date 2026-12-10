// v17-join-costs.mjs: section 6's join rows at about 6 entries a note (design v17, D6, D9, X0, X2, section 6, Q8; the v16
// delivery review, finding 7). v16's rows assumed 7 entries a note (1,176 notes for a typical join, 100 to 116 MiB); the
// real entries of scripts/tests/fixtures/org-log-v1.json carry 7,444 to 10,068 bytes (mean 8,533) against a note's
// 53,000 (orgdel16-chunk-fit), so a note carries 6 typical entries, and a delivery chunked at 7 ids splits into two
// notes in 18 of 18 windows. v17: deliveries are chunked by bytes, about 6 typical entries a note.
// Rates: v13's measured 1.05 s a note from an idle inviter, 3.99 s from a busy one, and its offline rates (31 minutes
// and 3.2 hours per 1,429 notes); bytes on the wire per note from orgdel16-chunk-fit's frames at 6 a delivery (168 MiB
// for 10,000 entries, 1,667 notes: about 103 KiB a note). The summary at 64 members is 4 parts (v15-volume-costs).
// Run from the round-eight folder: node scripts/v17-join-costs.mjs
const NOTE_S = (25 * 60) / 1429, BUSY_S = (95 * 60) / 1429, OFF6_S = (31 * 60) / 1429, OFF1_S = (3.2 * 3600) / 1429;
const WIRE_MIB = 168 / 1667, DAY_MIB = 192, PARTS64 = 4, CHECK_MS = 2.33;
const notes = (entries, per, parts = PARTS64) => Math.ceil(entries / per) + parts;
const row = (label, n, extra = '') => console.log(`  ${label.padEnd(66)} ${String(n).padStart(5)} notes, about ${(n * WIRE_MIB).toFixed(0)} MiB, ${(n * NOTE_S / 60).toFixed(1)} min idle, ${(n * BUSY_S / 60).toFixed(0)} min busy${extra}`);
console.log('Positive control: one entry is one note at any packing:', notes(1, 7, 0), notes(1, 6, 0), notes(1, 1, 0));
console.log('\nv16\'s section 6 (7 a note) against the build as it shipped (a delivery of 7 ids splits into two notes) and v17 (by bytes, 6 a note):');
const typ = 8192 + 6;
console.log(`  a typical join from a turn (${typ} entries and the summary): v16 says ${notes(typ, 7)} notes; as built ${Math.ceil(typ / 7) * 2 + PARTS64} notes; v17 ${notes(typ, 6)}`);
console.log('\nv17\'s rows (section 6):');
row('typical: from the newest turn, the crossing page 6 over the fill', notes(typ, 6), `; checks ${((typ + 1) * CHECK_MS / 1000).toFixed(1)} s`);
row('mid-volume (4,096 entries)', notes(4096, 6));
row('after a keeper outage: the crossing page holds 9,488 entries', notes(9488, 6));
const unrec = notes(9488 + 64 * 128, 6);
row('and every member\'s 128 unrecorded entries (S4b\') since the turn', unrec, `; ${Math.ceil(unrec * WIRE_MIB / DAY_MIB)} days from one inviter at ${DAY_MIB} MiB a day`);
const full = notes(10000, 6, 0);
row('a full 10,000-entry log ("Check the whole history" per 10,000)', full, `; ${full * WIRE_MIB <= DAY_MIB ? 'within' : 'past'} one day's ${DAY_MIB} MiB`);
console.log(`  inviter offline after the first answers, typical join: ${(notes(typ, 6) * OFF6_S / 60).toFixed(0)} min with six answerers, ${(notes(typ, 6) * OFF1_S / 3600).toFixed(1)} hours with one`);
const vol = notes(8192, 6, 0), years = 12;
console.log(`  whole history per earlier volume (Q8's alternative): ${vol} notes, about ${(vol * WIRE_MIB).toFixed(0)} MiB; ${years} volumes ${(years * vol * NOTE_S / 3600).toFixed(1)} hours of sending, ${(years * vol * WIRE_MIB / 1024).toFixed(2)} GiB, ${(years * vol * WIRE_MIB / DAY_MIB).toFixed(1)} days from one inviter`);
console.log(`  a newcomer's own passes to 63 members, about 6 a note: ${Math.ceil(63 / 6)} notes to the forwarder`);
const v16typ = notes(typ, 7), built = Math.ceil(typ / 7) * 2 + PARTS64, v17typ = notes(typ, 6);
console.log(`\nSummary: v16's typical join (${v16typ} notes) is ${((built / v16typ - 1) * 100).toFixed(0)}% short of the build at 7 ids a delivery (${built}); v17's ${v17typ} notes at 6 a note agree with orgdel16-chunk-fit's 1,367 packed by bytes (plus the summary's ${PARTS64} parts).`);
